//! 只读数组形参（决策 1 路线 A 的第一步）。
//!
//! 传的是调用方那份数组的引用（零拷贝），但被调方**不能写** ——
//! 写不了就没有别名导致的写冲突，于是「受限引用」不需要完整的借用检查。
//! `inout`（可写引用）是路线的第二步，现在**明确拒绝**而不是悄悄当只读。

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
    let root = workspace_root().join(format!("target/zl-e2e/array-param-{tag}"));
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

fn host_value(src: &str, tag: &str) -> String {
    let dir = fresh(tag);
    std::fs::write(dir.join("main.zl"), src).unwrap();
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "main.zl"]);
    assert!(ok, "{out}");
    out
}

#[test]
fn passes_a_state_array_field() {
    let out = host_value(
        "state S = { n: u16 = 0, buf: u16[3] = [10u16, 20u16, 30u16] }\n\
         fn total(a: u16[3]) -> u16 { a[0] +% a[1] +% a[2] }\n\
         fn f() { state.n = total(state.buf) }\n\
         every 1ms { f() }\n",
        "state-field",
    );
    assert!(out.contains("n=60"), "传 state 数组字段应为 60：{out}");
}

#[test]
fn passes_a_local_array_and_a_literal() {
    let out = host_value(
        "state S = { n: u16 = 0 }\n\
         fn total(a: u16[3]) -> u16 { a[0] +% a[1] +% a[2] }\n\
         fn f() { let b: u16[3] = [1u16, 2u16, 3u16]\n  state.n = total(b) }\n\
         every 1ms { f() }\n",
        "local",
    );
    assert!(out.contains("n=6"), "传局部数组应为 6：{out}");

    let out = host_value(
        "state S = { n: u16 = 0 }\n\
         fn total(a: u16[3]) -> u16 { a[0] +% a[1] +% a[2] }\n\
         fn f() { state.n = total([1u16, 2u16, 3u16]) }\n\
         every 1ms { f() }\n",
        "literal",
    );
    assert!(out.contains("n=6"), "传字面量应为 6：{out}");
}

/// 只读：写数组形参要**明确报错**，而不是悄悄写进调用方的数组（那才是别名事故）。
#[test]
fn writing_to_an_array_parameter_is_rejected() {
    let dir = fresh("readonly");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { buf: u16[3] = [1u16, 2u16, 3u16] }\n\
         fn bad(a: u16[3]) { a[0] = 9u16 }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "写数组形参应报错：{out}");
    assert!(out.contains("只读"), "应说清是只读的：{out}");
    assert!(out.contains("inout"), "应指出下一步是什么：{out}");
}

/// `inout`：可写引用 —— 被调方写进去，调用方**看得见**。
#[test]
fn inout_writes_back_to_the_caller() {
    let out = host_value(
        "state S = { n: u16 = 0, buf: u16[3] = [1u16, 2u16, 3u16] }\n\
         fn fill(inout a: u16[3]) { a[0] = 9u16 }\n\
         fn f() { fill(state.buf)\n  state.n = state.buf[0] }\n\
         every 1ms { f() }\n",
        "inout-host",
    );
    assert!(out.contains("n=9"), "写回应可见（n=9）：{out}");

    // 自研后端同值（数组形参在那里是指针，写穿指针）
    let dir = fresh("inout-native");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { buf: u16[3] = [1u16, 2u16, 3u16] }\n\
         fn fill(inout a: u16[3]) { a[0] = 9u16 }\n\
         fn bench() -> u16 { fill(state.buf)\n  state.buf[0] }\n",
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
    assert!(out.status.success(), "{text}");
    assert!(text.contains("r0=9"), "自研后端写回也应为 9：{text}");
}

/// `inout` 里既能读也能写（读到的必须是写之前的最新值）。
#[test]
fn inout_reads_and_writes() {
    let out = host_value(
        "state S = { n: u16 = 0, buf: u16[3] = [1u16, 2u16, 3u16] }\n\
         fn bump(inout a: u16[3]) { a[0] = a[0] +% 10u16 }\n\
         fn f() { bump(state.buf)\n  state.n = state.buf[0] }\n\
         every 1ms { f() }\n",
        "inout-rw",
    );
    assert!(out.contains("n=11"), "读改写应为 11：{out}");
}

/// 别名：同一次调用里，被写成 `inout` 的数组不能被别的实参同时访问。
#[test]
fn aliasing_the_same_array_in_one_call_is_rejected() {
    let dir = fresh("alias");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { buf: u16[3] = [1u16, 2u16, 3u16] }\n\
         fn add(a: u16[3], inout b: u16[3]) -> u16 { a[0] +% b[0] }\n\
         fn f() { state.buf[0] = add(state.buf, state.buf) }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "同一数组既读又写应报错：{out}");
    assert!(out.contains("别名"), "应说清是别名问题：{out}");
    assert!(out.contains("state.buf"), "应指名是哪个数组：{out}");
}

/// 不同的数组各传一处 → 合法（别把保守规则做成"一律拒绝"）。
#[test]
fn different_arrays_are_fine() {
    let out = host_value(
        "state S = { n: u16 = 0, a: u16[3] = [1u16, 2u16, 3u16], b: u16[3] = [10u16, 20u16, 30u16] }\n\
         fn add(x: u16[3], inout y: u16[3]) -> u16 { y[0] = y[0] +% x[0]\n  y[0] }\n\
         fn f() { state.n = add(state.a, state.b) }\n\
         every 1ms { f() }\n",
        "inout-two",
    );
    assert!(out.contains("n=11"), "10+1=11：{out}");
}

/// `inout` 只能用于数组（现在还没有别的引用类型）。
#[test]
fn inout_on_a_scalar_is_rejected() {
    let dir = fresh("inout-scalar");
    std::fs::write(dir.join("main.zl"), "fn f(inout x: u16) { x = 1u16 }\n").unwrap();
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "inout 用在标量上应报错：{out}");
    assert!(out.contains("E3001"), "{out}");
}

/// 真机档（clang）也要能编：数组形参在 C 里退化成指针，正好是我们要的零拷贝。
#[test]
fn bare_metal_build_works() {
    let dir = fresh("bare");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { n: u16 = 0, buf: u16[3] = [1u16, 2u16, 3u16] }\n\
         fn total(a: u16[3]) -> u16 { a[0] +% a[1] +% a[2] }\n\
         every 1ms { state.n = total(state.buf) }\n",
    )
    .unwrap();
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "main.zl"],
    );
    assert!(ok, "真机档应能构建：{out}");
    assert!(out.contains("Flash"), "应有资源报告：{out}");
}

/// 自研后端现在也支持数组形参（"按地址索引"已实现）：传的是地址，被调方从槽里取指针再索引。
#[test]
fn native_backend_supports_array_parameters() {
    let dir = fresh("zl-backend");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { buf: u16[3] = [10u16, 20u16, 30u16] }\n\
         fn total(a: u16[3]) -> u16 { a[0] +% a[1] +% a[2] }\n\
         fn bench() -> u16 { total(state.buf) }\n",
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
    assert!(out.status.success(), "自研后端应支持数组形参：{text}");
    assert!(text.contains("r0=60"), "结果应为 60：{text}");
}

/// 数组字面量作实参：自研后端还没有"临时数组"的落脚点 → 明确报错（不静默）。
#[test]
fn native_backend_rejects_an_array_literal_argument() {
    let dir = fresh("zl-literal");
    std::fs::write(
        dir.join("main.zl"),
        "fn total(a: u16[3]) -> u16 { a[0] }\nfn bench() -> u16 { total([1u16, 2u16, 3u16]) }\n",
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
    assert!(!ok, "应报错：{out}");
    assert!(out.contains("字面量"), "应说清是字面量：{out}");
    assert!(out.contains("let"), "应给出可行的替代写法：{out}");
}
