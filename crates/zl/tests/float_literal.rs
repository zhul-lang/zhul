//! 浮点字面量：C 后端要**保住小数**，自研后端要**明确拒绝**。
//!
//! 真 bug（本轮抓到）：MIR 的 `Const` 只有整型，浮点字面量被 `as i128` **静默截断** ——
//! `1.5` 变成 `1.0f`，于是 `if f > 1.4` 判断错，而整条链路一声不吭。
//! 现在 `Const::Float` 单独一个变体；自研后端没有 FPU，遇到 f32 明确报 `E8002`。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn zl() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/float-literal-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 小数必须**真的保留**：`1.5` 与 `1.4`/`1.6` 的比较能区分出它。
///
/// 截断成 `1.0` 时 `f > 1.4` 为假 → `n` 会是 0（这正是旧行为）。
#[test]
fn fractional_part_is_preserved() {
    let dir = fresh("fraction");
    std::fs::write(
        dir.join("main.zl"),
        "state S = {\n  n: u16 = 0\n  f: f32 = 0.0\n}\n\
         fn f() {\n  state.f = 1.5\n  state.n = 0u16\n\
         \x20 if state.f > 1.4 {\n    state.n = 1u16\n  }\n\
         \x20 if state.f > 1.6 {\n    state.n = 2u16\n  }\n}\n\
         every 1ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "main.zl"]);
    assert!(ok, "{out}");
    assert!(out.contains("n=1"), "1.4 < 1.5 < 1.6 应得 n=1：{out}");
    // 状态打印对浮点要用 %g（用 %u 打浮点是未定义行为）
    assert!(out.contains("f=1.5"), "浮点应原样打印：{out}");
}

/// 状态初值里的浮点常量也要保住（`= 0.25`）。
#[test]
fn float_state_initializer_keeps_its_value() {
    let dir = fresh("init");
    std::fs::write(
        dir.join("main.zl"),
        "state S = {\n  n: u16 = 0\n  f: f32 = 0.25\n}\n\
         fn f() {\n  if state.f < 0.5 {\n    state.n = 1u16\n  }\n}\n\
         every 1ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "main.zl"]);
    assert!(ok, "{out}");
    assert!(out.contains("n=1"), "0.25 < 0.5 应得 n=1：{out}");
    assert!(out.contains("f=0.25"), "{out}");
}

/// 自研后端：没有 FPU → 明确拒绝，**绝不**静默按整数处理。
#[test]
fn native_backend_rejects_floats_with_a_reason() {
    let dir = fresh("native");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { f: f32 = 1.5 }\nfn bench() -> f32 { state.f }\n",
    )
    .unwrap();
    let (ok, out) = run(
        &dir,
        &[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--backend",
            "zl",
            "main.zl",
        ],
    );
    assert!(!ok, "自研后端应拒绝浮点：{out}");
    assert!(out.contains("浮点"), "应点名是浮点：{out}");
    assert!(out.contains("FPU"), "应说明原因（没有 FPU）：{out}");
}

/// 无 FPU 的真机档目标上，浮点程序在**编译前**就被拦下（`E9312`）。
///
/// 这条测试原来钉的是"链接期报 `undefined symbol: __aeabi_fcmpgt`" —— 那是**旧行为**，
/// 也是本项目最反对的形态（报错离真因很远）。现在改成编译前点名：
/// 目标没有 FPU、要么换硬浮点目标、要么改用整数/定点。
/// 硬浮点目标上的浮点覆盖在 `crates/zl/tests/targets.rs`。
#[test]
fn bare_metal_floats_are_rejected_before_linking() {
    let dir = fresh("bare");
    std::fs::write(
        dir.join("main.zl"),
        "state S = {\n  n: u16 = 0\n  f: f32 = 1.5\n}\n\
         fn f() {\n  if state.f > 1.0 {\n    state.n = 1u16\n  }\n}\n\
         every 100ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "main.zl"],
    );
    assert!(!ok, "无 FPU 目标上浮点应被拦下：{out}");
    assert!(out.contains("E9312"), "应给专门的码：{out}");
    assert!(
        out.contains("cortex-m4f"),
        "应给出替代做法（换硬浮点目标）：{out}"
    );
    assert!(
        !out.contains("__aeabi_"),
        "不该拖到链接期才报（那正是以前的问题）：{out}"
    );
}
