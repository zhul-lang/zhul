//! 记录字段默认值：`type P = { x: i16 = 5 }` 之后 `P()` 能构造。
//!
//! 规范 `spec/type-system.md` 早就写了这个语法，但实现一直报 `E3001 缺失字段` ——
//! 这属于「规范与实现不一致」，不是待决策项。这里把规则钉住：
//! 默认值**必须是编译期字面量常量**（否则 `E3021`），缺了没有默认值的字段仍然 `E3001`。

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
    let root = workspace_root().join(format!("target/zl-e2e/record-defaults-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 宿主档跑一 tick，返回打印出来的 state 行。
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

/// 只做检查（不需要后端支持），返回是否成功与输出。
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
fn all_defaults_and_partial_defaults() {
    let dir = fresh("values");

    // 全默认构造
    let (ok, out) = run_host(
        &dir,
        "type P = { x: i16 = 5, y: i16 = 7 }\nstate S = { p: P = P() }\n",
    );
    assert!(ok, "P() 应当可用：{out}");
    assert!(out.contains("p.x=5"), "x 应取默认值 5：{out}");
    assert!(out.contains("p.y=7"), "y 应取默认值 7：{out}");

    // 部分字段显式给出，其余取默认
    let (ok, out) = run_host(
        &dir,
        "type P = { x: i16 = 5, y: i16 = 7 }\nstate S = { p: P = P(y = 1i16) }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("p.x=5"), "没给的字段取默认：{out}");
    assert!(out.contains("p.y=1"), "给了的字段用给的值：{out}");

    // 布尔默认值
    let (ok, out) = run_host(
        &dir,
        "type F = { flag: bool = true }\nstate S = { f: F = F() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("flag=1"), "布尔默认值应生效：{out}");

    // 负整数默认值（i16 的 -3 在 32 位视图里是 0xFFFFFFFD）
    let (ok, out) = run_host(
        &dir,
        "type P = { x: i16 = -3, y: i16 = 0 }\nstate S = { p: P = P() }\n",
    );
    assert!(ok, "{out}");
    assert!(
        out.contains("p.x=4294967293"),
        "负默认值应折成 i16 的 -3：{out}"
    );
}

#[test]
fn construction_inside_a_function_also_uses_defaults() {
    let dir = fresh("in-fn");
    let (ok, out) = run_host(
        &dir,
        "type P = { x: i16 = 5, y: i16 = 7 }\n\
         state S = { p: P = P() }\n\
         fn reset() {\n  state.p = P(y = 2i16)\n}\n\
         every 1ms { reset() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("p.x=5"), "函数体内构造也要用默认值：{out}");
    assert!(out.contains("p.y=2"), "{out}");
}

#[test]
fn missing_field_without_default_is_still_an_error() {
    let dir = fresh("missing");
    let (ok, out) = check(
        &dir,
        "type P = { x: i16, y: i16 = 7 }\nstate S = { p: P = P(y = 1i16) }\n",
    );
    assert!(!ok, "缺没有默认值的字段仍应报错：{out}");
    assert!(out.contains("E3001"), "应报 E3001：{out}");
    assert!(
        out.contains("没有默认值的字段"),
        "提示应说明是「没有默认值的字段」：{out}"
    );
}

#[test]
fn non_literal_default_is_rejected_with_a_clear_code() {
    let dir = fresh("nonliteral");
    let (ok, out) = check(
        &dir,
        "type P = { x: i16 = 1i16 + 2i16 }\nstate S = { p: P = P() }\n",
    );
    assert!(!ok, "非字面量默认值应报错：{out}");
    assert!(out.contains("E3021"), "应报 E3021：{out}");
    assert!(
        out.contains("编译期常量"),
        "错误里应说明默认值必须是编译期常量：{out}"
    );
}

#[test]
fn explicit_fields_still_work() {
    let dir = fresh("explicit");
    let (ok, out) = run_host(
        &dir,
        "type P = { x: i16 = 5, y: i16 = 7 }\nstate S = { p: P = P(x = 1i16, y = 2i16) }\n",
    );
    assert!(ok, "{out}");
    assert!(
        out.contains("p.x=1") && out.contains("p.y=2"),
        "显式字段应覆盖默认值：{out}"
    );
}

/// 自研后端的**运行期**记录构造：`state.p = P(x = 3)`（省略的字段取默认值）。
///
/// 自研后端里记录没有"寄存器里的值"，落点就是内存 ——
/// 所以构造一个记录 = 往那块内存的字段位置写。初值路径早就支持，
/// 这轮补的是**运行期赋值**（此前报"暂不支持该表达式 RecordLit"）。
#[test]
fn native_backend_supports_runtime_record_construction() {
    let dir = fresh("native-construct");
    std::fs::write(
        dir.join("main.zl"),
        "type P = { x: u16, y: u16 = 7u16 }\n\
         state S = { p: P = P(x = 0u16, y = 0u16) }\n\
         fn bench() -> u16 {\n  state.p = P(x = 3u16)\n  state.p.y +% state.p.x\n}\n",
    )
    .unwrap();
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
    assert!(out.status.success(), "运行期记录构造应能编译：{text}");
    assert!(text.contains("r0=10"), "默认值 7 + 写的 3 = 10：{text}");
}

/// 嵌套记录构造（`O(first = 1, inner = I(a = 9))`）逐层写下去。
#[test]
fn nested_record_construction_works_on_both_backends() {
    let src = "type I = { a: u16 }\ntype O = { first: u16, inner: I }\n\
               state S = { o: O = O(first = 0u16, inner = I(a = 0u16)) }\n\
               fn bench() -> u16 {\n  state.o = O(first = 1u16, inner = I(a = 9u16))\n  state.o.inner.a\n}\n";
    let dir = fresh("native-nested");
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
    assert!(text.contains("r0=9"), "嵌套构造应写到内层字段：{text}");

    // 宿主档同样
    let dir = fresh("host-nested");
    std::fs::write(
        dir.join("main.zl"),
        "type I = { a: u16 }\ntype O = { first: u16, inner: I }\n\
         state S = { n: u16 = 0, o: O = O(first = 0u16, inner = I(a = 0u16)) }\n\
         fn f() {\n  state.o = O(first = 1u16, inner = I(a = 9u16))\n  state.n = state.o.inner.a +% state.o.first\n}\n\
         every 1ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run_host(
        &dir,
        "type I = { a: u16 }\ntype O = { first: u16, inner: I }\nstate S = { n: u16 = 0, o: O = O(first = 0u16, inner = I(a = 0u16)) }\nfn f() {\n  state.o = O(first = 1u16, inner = I(a = 9u16))\n  state.n = state.o.inner.a +% state.o.first\n}\nevery 1ms { f() }\n",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=10"), "宿主档 9+1=10：{out}");
}
