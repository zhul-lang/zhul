//! 时间字面量 `Duration`（`100ms` / `1s` / `500us`）。
//!
//! 表示是**毫秒整数**（`u32`），不需要 FPU —— 所以两个后端都能做。
//! 本轮修掉的坑：`const_value` 少一个 `K::Duration` 分支，于是
//! `t: Duration = 0ms` 被报成「非常量的状态初值」，**两个后端都编不过**
//! （表达式位置一直是对的，只有常量折叠这条支路漏了）。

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
    let root = workspace_root().join(format!("target/zl-e2e/duration-{tag}"));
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

/// 自研后端跑 `bench()`（毫秒值直接能从 r0 读出来）。
fn native_value(src: &str, tag: &str) -> String {
    let dir = fresh(tag);
    std::fs::write(dir.join("main.zl"), src).unwrap();
    let out = Command::new(zl())
        .args([
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--backend",
            "zl",
            "--stats",
            "main.zl",
        ])
        .env("ZL_STATS_MAX_STEPS", "200000")
        .current_dir(&dir)
        .output()
        .expect("运行 zl build");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
    text
}

/// 各单位换算与加法：`1s + 500ms = 1500`。
#[test]
fn units_and_arithmetic() {
    let out = native_value(
        "state S = { t: Duration = 0ms }\n\
         fn bench() -> Duration {\n  state.t = 1s + 500ms\n  state.t\n}\n",
        "arith",
    );
    assert!(out.contains("r0=1500"), "1s + 500ms 应为 1500：{out}");
}

/// **状态初值里的时间字面量**（本轮修的那条）——两个后端都要能编。
#[test]
fn duration_in_a_state_initializer() {
    let out = native_value(
        "state S = { t: Duration = 250ms }\nfn bench() -> Duration { state.t }\n",
        "init-native",
    );
    assert!(out.contains("r0=250"), "初值应为 250：{out}");

    let dir = fresh("init-host");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { t: Duration = 250ms }\nfn f() { state.t = state.t +% 250ms }\nevery 1ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "main.zl"]);
    assert!(ok, "{out}");
    assert!(out.contains("t=500"), "250+250 应为 500：{out}");
}

/// 亚毫秒向下截断（`500us` → `0ms`）——表示就是毫秒整数，这条要钉住。
#[test]
fn sub_millisecond_truncates() {
    let out = native_value(
        "state S = { t: Duration = 100ms }\nfn bench() -> Duration {\n  state.t = 500us\n  state.t\n}\n",
        "truncate",
    );
    assert!(out.contains("r0=0"), "500us 截断到 0ms：{out}");
}

/// 比较：`100ms > 50ms`。
#[test]
fn comparison_works() {
    let out = native_value(
        "state S = { n: u16 = 0 }\n\
         fn bench() -> u16 {\n  let a: Duration = 100ms\n  if a > 50ms {\n    state.n = 1u16\n  }\n  state.n\n}\n",
        "compare",
    );
    assert!(out.contains("r0=1"), "100ms > 50ms 应为真：{out}");
}

/// 真机档（clang）也能编：`Duration` 就是 `u32` 毫秒。
#[test]
fn bare_metal_builds() {
    let dir = fresh("bare");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { t: Duration = 0ms }\n\
         every 100ms {\n  state.t = state.t +% 100ms\n}\n",
    )
    .unwrap();
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "main.zl"],
    );
    assert!(ok, "真机档应能编 Duration：{out}");
    assert!(out.contains("Flash"), "{out}");
}
