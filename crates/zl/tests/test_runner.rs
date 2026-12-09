//! `zl test`：把 `test "名称" { … }` 块编译成宿主档程序并真跑一遍。
//!
//! 设计（也是这份测试钉住的语义）：
//! - 宿主档真跑（不是静态检查），断言失败会让进程非零退出；
//! - **逐条打印名称再执行** —— 所以失败时最后打印的那条就是失败项；
//! - 同一个进程里顺序执行，`state` 在测试之间**保留**（测试可以观察前一个测试留下的状态）。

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
    let root = workspace_root().join(format!("target/zl-e2e/test-runner-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn run_test(dir: &Path, src: &str) -> (bool, String) {
    std::fs::write(dir.join("main.zl"), src).unwrap();
    let out = Command::new(zl())
        .args(["test", "main.zl"])
        .current_dir(dir)
        .output()
        .expect("运行 zl test");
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
fn runs_all_tests_and_shares_state_between_them() {
    let dir = fresh("pass");
    let (ok, out) = run_test(
        &dir,
        "state S = { n: u16 = 0 }\n\
         fn bump() -> u16 {\n  state.n = state.n +% 1\n  state.n\n}\n\
         test \"第一次加一\" {\n  assert bump() == 1u16\n}\n\
         test \"第二次加一\" {\n  assert bump() == 2u16\n}\n\
         test \"状态在测试之间保留\" {\n  assert state.n == 2u16\n}\n",
    );
    assert!(ok, "全部通过时应成功：{out}");
    assert!(out.contains("[1/3] 第一次加一"), "应逐条打印名称：{out}");
    assert!(out.contains("[3/3] 状态在测试之间保留"), "{out}");
    assert!(out.contains("全部 3 个测试通过"), "应有汇总：{out}");
}

#[test]
fn failing_assert_exits_nonzero_and_names_the_test() {
    let dir = fresh("fail");
    let (ok, out) = run_test(
        &dir,
        "fn f() -> u16 { 1u16 }\n\
         test \"先通过的\" {\n  assert f() == 1u16\n}\n\
         test \"应当失败\" {\n  assert f() == 2u16\n}\n",
    );
    assert!(!ok, "断言失败时进程应非零退出：{out}");
    // 逐条打印的意义：最后出现的名字就是失败项
    assert!(out.contains("[1/2] 先通过的"), "{out}");
    assert!(out.contains("[2/2] 应当失败"), "{out}");
    assert!(
        !out.contains("全部 2 个测试通过"),
        "不应出现通过汇总：{out}"
    );
}

#[test]
fn no_tests_is_reported_clearly() {
    let dir = fresh("none");
    let (ok, out) = run_test(
        &dir,
        "state S = { n: u16 = 0 }\nevery 1ms { state.n = state.n +% 1 }\n",
    );
    assert!(ok, "没有测试不算失败：{out}");
    assert!(out.contains("没有找到 test 块"), "应明确说明：{out}");
}

/// 测试名会成为 printf 的参数（不是格式串），含 `%` 也不能出问题。
#[test]
fn test_name_with_percent_is_safe() {
    let dir = fresh("percent");
    let (ok, out) = run_test(
        &dir,
        "fn f() -> u16 { 1u16 }\n\ntest \"100% 覆盖\" {\n  assert f() == 1u16\n}\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("100% 覆盖"), "名字应原样打印：{out}");
}
