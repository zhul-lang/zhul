//! `break` / `continue`：两个后端语义一致。
//!
//! 注意 `for` + `continue` 这条：**递增步必须照跑** —— 所以 `for` 没有脱糖成 `while`
//! （`while` 没有"递增"这个概念，`continue` 一旦跳到循环顶就会跳过递增 → 死循环）。
//! C 后端直接用 C 的 `for`，自研后端用显式标签把 `continue` 指向递增步。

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
    let root = workspace_root().join(format!("target/zl-e2e/break-continue-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 自研后端跑 `bench()`（不经任务，所以无界循环也能测）。
fn native(dir: &Path, src: &str) -> (bool, String) {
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

/// 宿主档跑一 tick。
fn host(dir: &Path, src: &str) -> (bool, String) {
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

fn check(dir: &Path, src: &str) -> (bool, String) {
    std::fs::write(dir.join("main.zl"), src).unwrap();
    let out = Command::new(zl())
        .args(["check", "main.zl"])
        .current_dir(dir)
        .output()
        .expect("运行 zl check");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn native_value(src: &str, tag: &str) -> String {
    let (ok, out) = native(&fresh(tag), src);
    assert!(ok, "{out}");
    out
}

#[test]
fn for_break_stops_the_loop() {
    // 0+1+2 = 3（i == 3 时跳出）
    let out = native_value(
        "state S = { n: u16 = 0 }\nfn bench() -> u16 {\n  for i in 0u16..10u16 {\n    if i == 3u16 { break }\n    state.n = state.n +% i\n  }\n  state.n\n}\n",
        "for-break",
    );
    assert!(out.contains("r0=3"), "for+break 应为 3：{out}");
}

/// 关键语义：`continue` **不能跳过 for 的递增步**（否则死循环）。
#[test]
fn for_continue_still_runs_the_increment() {
    // 跳过奇数 → 0+2+4 = 6
    let out = native_value(
        "state S = { n: u16 = 0 }\nfn bench() -> u16 {\n  for i in 0u16..5u16 {\n    if i % 2u16 == 1u16 { continue }\n    state.n = state.n +% i\n  }\n  state.n\n}\n",
        "for-continue",
    );
    assert!(
        out.contains("r0=6"),
        "for+continue 应为 6（递增必须照跑）：{out}"
    );

    // 宿主档同值
    let (ok, out) = host(
        &fresh("for-continue-host"),
        "state S = { n: u16 = 0 }\nfn f() {\n  for i in 0u16..5u16 {\n    if i % 2u16 == 1u16 { continue }\n    state.n = state.n +% i\n  }\n}\nevery 1ms { f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=6"), "宿主档也应为 6：{out}");
}

#[test]
fn while_break_and_continue() {
    let out = native_value(
        "state S = { n: u16 = 0 }\nfn bench() -> u16 {\n  while state.n < 100u16 {\n    state.n = state.n +% 7\n    if state.n > 20u16 { break }\n  }\n  state.n\n}\n",
        "while-break",
    );
    assert!(out.contains("r0=21"), "while+break 应为 21：{out}");

    // 只累加奇数：1+3+5 = 9
    let out = native_value(
        "state S = { n: u16 = 0 }\nfn bench() -> u16 {\n  let i: u16 = 0\n  while i < 6u16 {\n    i = i +% 1\n    if i % 2u16 == 0u16 { continue }\n    state.n = state.n +% i\n  }\n  state.n\n}\n",
        "while-continue",
    );
    assert!(out.contains("r0=9"), "while+continue 应为 9：{out}");
}

#[test]
fn loop_break_works() {
    let out = native_value(
        "state S = { n: u16 = 0 }\nfn bench() -> u16 {\n  loop {\n    state.n = state.n +% 1\n    if state.n == 3u16 { break }\n  }\n  state.n\n}\n",
        "loop-break",
    );
    assert!(out.contains("r0=3"), "loop+break 应为 3：{out}");
}

#[test]
fn inner_break_only_leaves_the_inner_loop() {
    // 外层 3 次 × 内层 2 次 = 6
    let out = native_value(
        "state S = { n: u16 = 0 }\nfn bench() -> u16 {\n  for i in 0u16..3u16 {\n    for j in 0u16..10u16 {\n      if j == 2u16 { break }\n      state.n = state.n +% 1\n    }\n  }\n  state.n\n}\n",
        "nested",
    );
    assert!(out.contains("r0=6"), "内层 break 只跳内层：{out}");
}

#[test]
fn break_outside_a_loop_is_rejected() {
    let (ok, out) = check(&fresh("outside"), "fn f() {\n  break\n}\n");
    assert!(!ok, "循环外 break 应报错：{out}");
    assert!(out.contains("E2001"), "应报 E2001：{out}");

    let (ok, out) = check(&fresh("outside-c"), "fn f() {\n  continue\n}\n");
    assert!(!ok, "循环外 continue 应报错：{out}");
}

/// `match` 生成的 C `switch` 会**吃掉** `break`：`for { match … { A => { break } } }`
/// 以前只跳出 match、循环继续跑（静默算错 —— 整段"边读边判"的代码都会算多/读多）。
///
/// 这条**两个后端都跑**：自研后端本来就按自己的循环标签跳（一直是对的），
/// C 后端改成 `switch` 里用 `goto` 跳循环出口。断言是**结果值**，不是"能编译"。
#[test]
fn break_inside_a_match_arm_leaves_the_loop() {
    // i = 0,1,2 累加 → 3；i == 3 时 break（在 match 分支里）
    // 用 `state` 的**联合字段**做判别式：自研后端第一片只支持这种 match（与 break 无关的既有边界）
    let src = "type Go = Yes | No\n\
               state S = { n: u16 = 0, go: Go = Yes }\n\
               fn bench() -> u16 {\n  for i in 0u16..10u16 {\n    match state.go {\n      Yes => {\n        if i == 3u16 { break }\n        state.n = state.n +% 1\n      }\n      No => {\n        state.n = state.n +% 100\n      }\n    }\n  }\n  state.n\n}\n";
    let out = native_value(src, "match-break");
    assert!(
        out.contains("r0=3"),
        "match 里的 break 应跳出循环（3）：{out}"
    );

    // 宿主档同值（C 后端 + 真的跑一遍）
    let (ok, out) = host(
        &fresh("match-break-host"),
        "type Go = Yes | No\n\
         state S = { n: u16 = 0, go: Go = Yes }\n\
         fn f() {\n  for i in 0u16..10u16 {\n    match state.go {\n      Yes => {\n        if i == 3u16 { break }\n        state.n = state.n +% 1\n      }\n      No => {\n        state.n = state.n +% 100\n      }\n    }\n  }\n}\n\
         every 1ms { f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=3"), "宿主档也应为 3：{out}");
}

/// `break` / `continue` 是**上下文关键字**：别处仍能当标识符。
#[test]
fn break_and_continue_are_context_keywords() {
    let (ok, out) = host(
        &fresh("ctx"),
        "state S = { n: u16 = 0 }\nfn f() {\n  let break_: u16 = 2u16\n  let continue_: u16 = 3u16\n  state.n = break_ +% continue_\n}\nevery 1ms { f() }\n",
    );
    assert!(ok, "别处用同名标识符应合法：{out}");
    assert!(out.contains("n=5"), "{out}");
}
