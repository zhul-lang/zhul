//! 联合带载荷：构造 `Lux(7)` 与绑定分支 `Lux(v) => v`（自研后端本轮补上）。
//!
//! 布局是 `{ u32 tag; payload }`：构造 = 判别值写 @0、载荷写 @4；
//! 分支匹配到带载荷的变体时，把载荷读进绑定名（分支体里当普通局部用）。
//!
//! 块分支体（`Heating(t) => { state.n = t }`）现在也能用了 —— 修的是**定型**：
//! MIR 的 `literal()` 在 HIR 没给类型时，改用**字面量自己的后缀**兜底。
//! 块分支体里的**类型检查**也修好了（矩阵 `lang.arm-body-typecheck`）：
//! HIR 的 `stmt_ty` 以前没有 `K::Block` 分支 —— 块里的语句一句都没被定型，
//! 于是类型错误要么漏检、要么以「字面量」这种绕的方式暴露。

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
    let root = workspace_root().join(format!("target/zl-e2e/union-payload-{tag}"));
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

/// 自研后端跑 `bench()`。
fn native(src: &str, tag: &str) -> (bool, String) {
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
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 构造 + 绑定分支（u16 载荷）。
#[test]
fn construct_and_bind_a_u16_payload() {
    let (ok, out) = native(
        "type Reading = Lux(u16) | NoData\n\
         state S = { r: Reading = NoData }\n\
         fn bench() -> u16 {\n  state.r = Lux(7u16)\n  match state.r {\n    Lux(v) => v\n    NoData => 0u16\n  }\n}\n",
        "u16",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=7"), "载荷应读回 7：{out}");
}

/// 无载荷分支仍然正确（`NoData`）。
#[test]
fn payloadless_arm_still_works() {
    let (ok, out) = native(
        "type Reading = Lux(u16) | NoData\n\
         state S = { r: Reading = NoData }\n\
         fn bench() -> u16 {\n  match state.r {\n    Lux(v) => v\n    NoData => 0u16\n  }\n}\n",
        "nodata",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=0"), "未构造时走 NoData：{out}");
}

/// 有符号载荷：`Val(-5i16)` → -5（按项目的打印约定显示为 32 位视图）。
#[test]
fn signed_payload_round_trips() {
    let (ok, out) = native(
        "type R = Val(i16) | None_\n\
         state S = { r: R = None_ }\n\
         fn bench() -> i16 {\n  state.r = Val(-5i16)\n  match state.r {\n    Val(v) => v\n    None_ => 0i16\n  }\n}\n",
        "i16",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=4294967291"), "-5 的 32 位视图：{out}");
}

/// 宿主档（clang）同样：载荷穿过 match 绑定。
#[test]
fn host_path_also_binds_the_payload() {
    let dir = fresh("host");
    std::fs::write(
        dir.join("main.zl"),
        "type Reading = Lux(u16) | NoData\n\
         state S = {\n  n: u16 = 0\n  r: Reading = NoData\n}\n\
         fn f() {\n  state.r = Lux(7u16)\n  state.n = match state.r {\n    Lux(v) => v\n    NoData => 0u16\n  }\n}\n\
         every 1ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "main.zl"]);
    assert!(ok, "{out}");
    assert!(out.contains("n=7"), "宿主档载荷应为 7：{out}");
}

/// 带载荷的变体当**普通值**用（例如作实参）：明确报错，不静默丢载荷。
#[test]
fn payload_variant_as_a_plain_value_is_rejected() {
    let dir = fresh("as-value");
    std::fs::write(
        dir.join("main.zl"),
        "type R = Val(u16) | None_\nstate S = { n: u16 = 0 }\n\
         fn take(x: u16) -> u16 { x }\n\
         fn f() { state.n = take(Val(3u16)) }\n\
         every 1ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["build", "main.zl"]);
    assert!(!ok, "载荷变体不能当整数用：{out}");
    assert!(out.contains("error[E3001]"), "应报类型不符：{out}");
}

/// **块分支体**（`A => { state.n = 1u16 }`）—— 两个后端都要能用。
///
/// 真因不在 MIR 而在定型：HIR 有条路径不给分支体里的字面量记录类型，
/// MIR 拿不到类型就报「字面量」。修法是让 MIR 的 `literal()` 用**字面量自己的后缀**兜底。
#[test]
fn block_arm_bodies_work() {
    let (ok, out) = native(
        "type L = A | B\nstate S = { m: L = A, n: u16 = 0 }\n\
         fn bench() -> u16 {\n  match state.m {\n    A => { state.n = 1u16 }\n    B => { state.n = 2u16 }\n  }\n  state.n\n}\n",
        "block-arm",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=1"), "块分支里的赋值应生效：{out}");

    // 带载荷 + 块分支（状态机最常见的写法）
    let (ok, out) = native(
        "type St = Idle | Heating(u16)\nstate S = { s: St = Idle, n: u16 = 0 }\n\
         fn bench() -> u16 {\n  state.s = Heating(12u16)\n\
         \x20 match state.s {\n    Idle => { state.n = 0u16 }\n    Heating(t) => { state.n = t }\n  }\n  state.n\n}\n",
        "block-arm-payload",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=12"), "载荷应经块分支写回：{out}");

    // 宿主档
    let dir = fresh("block-arm-host");
    std::fs::write(
        dir.join("main.zl"),
        "type L = A | B\nstate S = { m: L = A, n: u16 = 0 }\n\
         fn f() {\n  match state.m {\n    A => { state.n = 1u16 }\n    B => { state.n = 2u16 }\n  }\n}\n\
         every 1ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["build", "--run", "--ticks", "1", "main.zl"]);
    assert!(ok, "{out}");
    assert!(out.contains("n=1"), "宿主档块分支：{out}");
}

/// 块分支体里的类型错误：`zl check` 就要报 `E3001`，而且**指向那个字面量**。
///
/// 以前这里 `check` 报「无问题」（HIR 的 `stmt_ty` 没有 `K::Block` 分支，
/// 块里的语句一句都没定型）；修好后 `build` 也不该再报那句绕的「字面量」。
#[test]
fn type_errors_inside_block_arms_are_caught_by_check() {
    let dir = fresh("arm-typecheck");
    std::fs::write(
        dir.join("main.zl"),
        "type L = A | B\nstate S = { m: L = A, n: u16 = 0 }\n\
         fn f() {\n  match state.m {\n    A => { state.n = true }\n    B => { state.n = 2u16 }\n  }\n}\n\
         every 1ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "块分支里的类型错误应被 check 抓到：{out}");
    assert!(out.contains("E3001"), "应报类型不匹配：{out}");
    assert!(
        out.contains("main.zl:5"),
        "应指向那一行（5 行是 A 分支体里的赋值）：{out}"
    );
    assert!(!out.contains("字面量"), "不该再报那句绕的「字面量」：{out}");
}

/// 赋值**不是表达式**：以赋值结尾的块类型是 `Void`（各分支体因此彼此一致）。
#[test]
fn assignment_ending_blocks_are_void() {
    let dir = fresh("assign-void");
    std::fs::write(
        dir.join("main.zl"),
        "state S = { n: u16 = 0, b: bool = false }\n\
         fn f() {\n  match state.b {\n    true => { state.n = 1u16 }\n    false => { state.n = 2u16 }\n  }\n}\n\
         every 1ms { f() }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(ok, "两个分支都以赋值结尾，类型都是 Void，应无问题：{out}");
}
