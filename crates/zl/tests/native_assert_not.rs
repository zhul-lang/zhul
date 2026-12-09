//! `~`（按位取反）与 `assert` / `panic` 在两个后端上的行为。
//!
//! - `~`：只作用于整数，**按目标类型的宽度**取反（C 的整型提升必须显式截断，否则 u8 会翻出 32 位）；
//! - `assert`：为假就落陷阱（宿主档 panic 非零退出；自研后端跳陷阱、解释器步数超限）；
//! - `panic`：自研后端**跳陷阱但不输出消息**（没有运行时串口），这是它与宿主档的已知差异。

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
    let root = workspace_root().join(format!("target/zl-e2e/native-ops-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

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
        // 落陷阱的用例不必真的跑到 5000 万步：把上限压到 20 万，测试快得多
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

#[test]
fn bitwise_not_respects_the_target_width() {
    // u16：~0 = 65535；u8：~0 = 255（不能翻出 32 位的高位）
    let (ok, out) = host(
        &fresh("not-u16"),
        "state S = { n: u16 = 0 }\nfn f() -> u16 { ~0u16 }\nevery 1ms { state.n = f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=65535"), "~0u16 应为 65535：{out}");

    let (ok, out) = host(
        &fresh("not-u8"),
        "state S = { n: u8 = 0 }\nfn f() -> u8 { ~0u8 }\nevery 1ms { state.n = f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=255"), "~0u8 应为 255（按 u8 宽度）：{out}");

    // 自研后端同样的值
    let (ok, out) = native(&fresh("not-native"), "fn bench() -> u16 { ~0u16 }\n");
    assert!(ok, "{out}");
    assert!(out.contains("r0=65535"), "自研后端 ~0u16 应为 65535：{out}");
}

#[test]
fn bitwise_not_rejects_bool_with_a_clear_error() {
    // `not` 是逻辑非、`~` 是按位取反 —— 一个符号一种语义，不重叠
    let (ok, out) = check(
        &fresh("not-bool"),
        "state S = { b: bool = false }\nfn f(x: bool) -> bool { ~x }\n",
    );
    assert!(!ok, "~ 作用于 bool 应报错：{out}");
    assert!(out.contains("E3001"), "应报类型错误：{out}");
}

#[test]
fn assert_passes_and_traps_on_the_native_backend() {
    let (ok, out) = native(
        &fresh("assert-ok"),
        "fn bench() -> u16 {\n  let a: u16 = 7u16\n  assert a > 0u16\n  a\n}\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=7"), "成立的断言应继续执行：{out}");

    let (ok, out) = native(
        &fresh("assert-fail"),
        "fn bench() -> u16 {\n  let a: u16 = 0u16\n  assert a > 0u16\n  a\n}\n",
    );
    assert!(ok, "构建应成功（陷阱在运行期）");
    assert!(
        out.contains("超过"),
        "不成立的断言应落陷阱（解释器步数超限）：{out}"
    );
}

#[test]
fn assert_works_in_loops() {
    let (ok, out) = native(
        &fresh("assert-loop"),
        "state S = { n: u16 = 0 }\nfn bench() -> u16 {\n  for i in 0u16..4u16 {\n    state.n = state.n +% i\n    assert state.n < 100u16\n  }\n  state.n\n}\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=6"), "循环里逐次断言应通过：{out}");
}

#[test]
fn panic_traps_on_the_native_backend() {
    let (ok, out) = native(
        &fresh("panic"),
        "fn bench() -> u16 {\n  panic \"boom\"\n  1u16\n}\n",
    );
    assert!(ok, "构建应成功");
    assert!(out.contains("超过"), "panic 应落陷阱：{out}");

    // 宿主档 panic 会打出消息并非零退出
    let (ok, out) = host(
        &fresh("panic-host"),
        "state S = { n: u16 = 0 }\nfn f() { panic \"boom\" }\nevery 1ms { f() }\n",
    );
    assert!(!ok, "宿主档 panic 应非零退出：{out}");
    assert!(out.contains("boom"), "宿主档应打出消息：{out}");
}
