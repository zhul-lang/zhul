//! 受限 `for`：`for i in 起点..终点 { … }`（整数**半开**区间）。
//!
//! 它是**语法糖**：MIR 里脱糖成 `let i = 起点; while i < 终点 { body; i = i +% 1 }`，
//! 所以两个后端自动都支持；语法糖的语义也只有一处定义。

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
    let root = workspace_root().join(format!("target/zl-e2e/for-loop-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn run_host(dir: &Path, src: &str) -> (bool, String) {
    std::fs::write(dir.join("main.zl"), src).unwrap();
    let out = Command::new(zl())
        .args(["build", "--run", "--ticks", "1", "main.zl"])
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

fn run_zl_backend(dir: &Path, src: &str) -> (bool, String) {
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
        .current_dir(dir)
        .output()
        .expect("运行 zl build");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

#[test]
fn sums_a_half_open_range() {
    let dir = fresh("sum");
    // 0+1+…+7 = 28；半开区间所以不含 8
    let (ok, out) = run_host(
        &dir,
        "state S = { n: u16 = 0 }\n\
         fn f() {\n  for i in 0u16..8u16 {\n    state.n = state.n +% i\n  }\n}\n\
         every 1ms { f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=28"), "半开区间求和应为 28：{out}");
}

#[test]
fn empty_range_runs_zero_times() {
    let dir = fresh("empty");
    let (ok, out) = run_host(
        &dir,
        "state S = { n: u16 = 0 }\n\
         fn f() {\n  for i in 0u16..0u16 {\n    state.n = state.n +% 1\n  }\n}\n\
         every 1ms { f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=0"), "空区间不该执行循环体：{out}");
}

#[test]
fn loop_variable_is_an_ordinary_local() {
    let dir = fresh("mutate");
    // 体里把 i 也加一 —— 与 C 的 for 一致：迭代次数随之减半（0、2 → 两次）
    let (ok, out) = run_host(
        &dir,
        "state S = { n: u16 = 0 }\n\
         fn f() {\n  for i in 0u16..4u16 {\n    state.n = state.n +% 1\n    i = i +% 1\n  }\n}\n\
         every 1ms { f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=2"), "改循环变量应影响迭代：{out}");
}

#[test]
fn nested_loops_work() {
    let dir = fresh("nested");
    let (ok, out) = run_host(
        &dir,
        "state S = { n: u16 = 0 }\n\
         fn f() {\n  for i in 0u16..3u16 {\n    for j in 0u16..2u16 {\n      state.n = state.n +% 1\n    }\n  }\n}\n\
         every 1ms { f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=6"), "嵌套 3×2 应为 6：{out}");
}

#[test]
fn redeclaring_the_loop_variable_is_rejected() {
    let dir = fresh("shadow");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { n: u16 = 0 }\nfn f() {\n  for i in 0u16..4u16 {\n    let i: u16 = 1u16\n  }\n}\n",
    )
    .unwrap();
    let out = Command::new(zl())
        .args(["check", "main.zl"])
        .current_dir(&dir)
        .output()
        .expect("运行 zl check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.status.success(), "体里重名应报错：{text}");
    assert!(text.contains("E2002"), "应报重复定义：{text}");
}

#[test]
fn for_is_a_context_keyword_not_a_reserved_word() {
    let dir = fresh("ctx");
    // `for` 只在 `for IDENT in` 形状下是关键字；别处仍能当标识符
    let (ok, out) = run_host(
        &dir,
        "state S = { n: u16 = 0 }\n\
         fn f() {\n  let for_: u16 = 3u16\n  state.n = state.n +% for_\n}\n\
         every 1ms { f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=3"), "{out}");
}

#[test]
fn the_native_backend_gets_it_for_free() {
    let dir = fresh("zl-backend");
    // 脱糖在 MIR：自研后端不必单独实现，直接用解释器验证结果
    let (ok, out) = run_zl_backend(
        &dir,
        "state S = { n: u16 = 0 }\n\
         fn bench() -> u16 {\n  let s: u16 = 0u16\n  for i in 1u16..5u16 {\n    s = s +% i\n  }\n  state.n = s\n  s\n}\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=10"), "1+2+3+4 应为 10：{out}");
}
