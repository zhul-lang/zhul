//! **`test` 块直接读 `state.<字段>`**（task-81，S7 收口）的可执行验收。
//!
//! 历史：`docs/14` 决策 5 曾写「`test` 块里直接读 `state.x` 报『跨模块引用』，用只读访问器绕」；
//! 实际实现里 `test` 块早已按**普通 MIR 函数**降级（`zl-mir` 的 `lower_test`），`state` 访问与
//! 生产函数同一条路径 ⇒ 直接读写都通。本文件把这件事实**钉住**（不是"改了几行代码"，
//! 是"回归锁 + 文档对齐"），并覆盖边界：嵌套字段、数组元素、写 state、缺字段错误码、
//! 以及 `test` 作用域之外的 `state` 规则不变。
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

fn fixture(tag: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/test-state-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/test-state-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n"
        ),
    )
    .expect("写 zl.toml");
    dir
}

fn write(dir: &Path, src: &str) -> PathBuf {
    let p = dir.join("main.zl");
    std::fs::write(&p, src).expect("写源文件");
    p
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

/// **L1 只读**：test 块直接读 `state.<字段>`（含嵌套记录字段、数组元素），宿主 `zl test` 真跑。
#[test]
fn test_block_reads_state_fields_directly() {
    let dir = fixture("read");
    write(
        &dir,
        "type Inner = { a: u16, b: u16 }\n\
         type Outer = { i: Inner, k: u8 }\n\n\
         state S = {\n\
         \x20 n: u16 = 7\n\
         \x20 buf: u8[3] = [1u8, 2u8, 3u8]\n\
         \x20 o: Outer = Outer(i = Inner(a = 11u16, b = 22u16), k = 9u8)\n\
         }\n\n\
         fn main() {}\n\n\
         test \"直接读 state：标量\" {\n\
         \x20 assert state.n == 7u16\n\
         }\n\n\
         test \"直接读 state：数组元素\" {\n\
         \x20 assert state.buf[1] == 2u8\n\
         \x20 assert state.buf[2] == 3u8\n\
         }\n\n\
         test \"直接读 state：嵌套记录字段\" {\n\
         \x20 assert state.o.i.a == 11u16\n\
         \x20 assert state.o.i.b == 22u16\n\
         \x20 assert state.o.k == 9u8\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "test 块直接读 state 应真跑通过：{out}");
    assert!(out.contains("全部 3 个测试通过"), "{out}");
}

/// **写 state 的现有语义**（不改）：test 块里允许写（`state` 是单例、测试之间保留），
/// 且写入对**后续测试可见**（这是 `zl test` 已有语义，本任务不动它，只钉住不静默）。
#[test]
fn test_block_state_writes_keep_existing_shared_state_semantics() {
    let dir = fixture("write");
    write(
        &dir,
        "state S = { n: u16 = 0 }\n\n\
         fn main() {}\n\n\
         test \"先写\" {\n\
         \x20 state.n = 42u16\n\
         \x20 assert state.n == 42u16\n\
         }\n\n\
         test \"后读（同一个 state 单例）\" {\n\
         \x20 assert state.n == 42u16\n\
         }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "test 块写 state 的既有语义应保持：{out}");
    assert!(out.contains("全部 2 个测试通过"), "{out}");
}

/// **错误路径不变**：`state.<不存在字段>` 仍报 `E2001`（带字段清单提示），
/// 不会因为"test 里放开了读"而变成静默 0 / 别的错误码。
#[test]
fn missing_state_field_still_e2001_in_test_block() {
    let dir = fixture("missing");
    write(
        &dir,
        "state S = { n: u16 = 1 }\n\nfn main() {}\n\n\
         test \"坏字段\" { assert state.nope == 1u16 }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(!ok, "读不存在的 state 字段应当编译失败：{out}");
    assert!(out.contains("E2001"), "应仍报 E2001：{out}");
    assert!(
        out.contains("state") && out.contains("n"),
        "提示里应列出 state 的字段：{out}"
    );
}

/// **生产代码规则不变**：非 test 代码里 `state` 规则与原来一样（这里用「非 test 用 `bind`」
/// 与「test 外 `state` 可读」两条既有断言各钉一下，防止本任务把 `in_test` 开关改宽）。
#[test]
fn production_state_rules_unchanged() {
    let dir = fixture("prod");
    // 非 test 代码读 state（普通函数）——既有语义，仍应通过
    write(
        &dir,
        "state S = { n: u16 = 5 }\n\n\
         fn current() -> u16 { state.n }\n\n\
         fn main() {}\n\n\
         test \"访问器仍可用\" { assert current() == 5u16 }\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "生产函数读 state 的既有语义应保持：{out}");

    // 非 test 代码写 `bind` ⇒ 仍 E2005（`in_test` 开关没被放宽）
    write(
        &dir,
        "periph led: Gpio.Output\n\nfn main() {\n  bind led = FakeGpio()\n}\n",
    );
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "非 test 里 bind 仍应被点名：{out}");
    assert!(out.contains("E2005"), "应仍报 E2005：{out}");
}
