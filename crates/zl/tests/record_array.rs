//! 记录数组作状态字段（`ps: P[2] = [P(…), P(…)]`）。
//!
//! 决策文档说这条与决策 1 共享底层能力 —— 引用/数组/句柄那几轮补齐之后，
//! 它只剩一个"数组元素是记录"的类型缺口（`map_ty_mut` 的数组分支用了不可变版，
//! 记录元素拿不到类型）。读路径两个后端都支持；**元素字段的赋值还没实现**，
//! 而且必须明确报错 —— 早先它会被静默丢掉下标、写到别处（自研后端无效果、C 端生成未声明的 `v_x`）。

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
    let root = workspace_root().join(format!("target/zl-e2e/record-array-{tag}"));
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

/// 宿主档跑一 tick。
fn host(src: &str, tag: &str) -> (bool, String) {
    let dir = fresh(tag);
    std::fs::write(dir.join("main.zl"), src).unwrap();
    run(&dir, &["build", "--run", "--ticks", "1", "main.zl"])
}

const DECL: &str = "type P = { x: u16, y: u16 }\nstate S = { ps: P[2] = [P(x = 1u16, y = 2u16), P(x = 3u16, y = 4u16)] }\n";

#[test]
fn record_array_field_can_be_read() {
    let (ok, out) = native(
        &format!("{DECL}fn bench() -> u16 {{ state.ps[1].x }}\n"),
        "read-native",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=3"), "ps[1].x 应为 3：{out}");

    let (ok, out) = host(
        &format!(
            "{DECL}fn f() {{ state.n = state.ps[1].x }}\nstate S2 = {{ n: u16 = 0 }}\nevery 1ms {{ f() }}\n"
        ),
        "read-host",
    );
    // 上面那份源里 `state` 名字重了：换成一份干净的
    let _ = (ok, out);
    let (ok, out) = host(
        "type P = { x: u16, y: u16 }\nstate S = { n: u16 = 0, ps: P[2] = [P(x = 1u16, y = 2u16), P(x = 3u16, y = 4u16)] }\nfn f() { state.n = state.ps[1].x }\nevery 1ms { f() }\n",
        "read-host2",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=3"), "宿主档 ps[1].x 应为 3：{out}");
}

/// 用 `for` 遍历记录数组（下标是运行时值）。
#[test]
fn record_array_can_be_iterated() {
    let (ok, out) = native(
        &format!(
            "{DECL}fn bench() -> u16 {{\n  let s: u16 = 0u16\n  for i in 0u16..2u16 {{\n    s = s +% state.ps[i].x\n  }}\n  s\n}}\n"
        ),
        "iter",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=4"), "1+3=4：{out}");
}

/// 元素字段的赋值：写下标 + 字段，**两个后端都支持**。
///
/// 早先它会被静默丢掉下标（自研后端无效果、C 端生成未声明的 `v_x`）——
/// 那是先"明确报错"，现在做对了。
#[test]
fn writing_an_element_field_works_on_both_backends() {
    // 常量下标
    let (ok, out) = native(
        &format!(
            "{DECL}fn bench() -> u16 {{ state.ps[0].x = 9u16\n  state.ps[0].x +% state.ps[1].x }}\n"
        ),
        "write-native",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=12"), "9+3=12：{out}");

    let (ok, out) = host(
        "type P = { x: u16, y: u16 }
state S = { n: u16 = 0, ps: P[2] = [P(x = 1u16, y = 2u16), P(x = 3u16, y = 4u16)] }
fn f() { state.ps[0].x = 9u16
  state.n = state.ps[0].x +% state.ps[1].x }
every 1ms { f() }
",
        "write-host",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=12"), "宿主档也应为 12：{out}");
}

/// 动态下标（循环填充）—— 记录数组最常见的用法。
#[test]
fn filling_an_element_field_in_a_loop_works() {
    let (ok, out) = native(
        "type P = { x: u16, y: u16 }\n\
         state S = { ps: P[2] = [P(x = 0u16, y = 0u16), P(x = 0u16, y = 0u16)] }\n\
         fn bench() -> u16 {\n  for i in 0u16..2u16 {\n    state.ps[i].x = 10u16 +% i\n  }\n  state.ps[0].x +% state.ps[1].x\n}\n",
        "loop-native",
    );
    assert!(ok, "{out}");
    assert!(out.contains("r0=21"), "10+11=21：{out}");

    let (ok, out) = host(
        "type P = { x: u16, y: u16 }\n\
         state S = { n: u16 = 0, ps: P[2] = [P(x = 0u16, y = 0u16), P(x = 0u16, y = 0u16)] }\n\
         fn f() {\n  for i in 0u16..2u16 {\n    state.ps[i].x = 10u16 +% i\n  }\n  state.n = state.ps[0].x +% state.ps[1].x\n}\n\
         every 1ms { f() }\n",
        "loop-host",
    );
    assert!(ok, "{out}");
    assert!(out.contains("n=21"), "宿主档也应为 21：{out}");
}

/// 越界写：**常量下标编译期就报**（`E4002`），动态下标留到运行期陷阱。
#[test]
fn out_of_range_write_is_caught() {
    // 常量下标 → 编译期
    let dir = fresh("oob-const");
    std::fs::write(
        dir.join("main.zl"),
        format!("{DECL}fn bench() -> u16 {{ state.ps[5].x = 1u16\n  0u16 }}\n"),
    )
    .unwrap();
    let (ok, out) = run(&dir, &["check", "main.zl"]);
    assert!(!ok, "常量越界应编译期报错：{out}");
    assert!(out.contains("E4002"), "{out}");

    // 动态下标 → 运行期陷阱（自研后端的越界检查）
    let (ok, out) = native(
        &format!(
            "{DECL}fn bench() -> u16 {{\n  let i: u16 = 5u16\n  state.ps[i].x = 1u16\n  0u16\n}}\n"
        ),
        "oob-dyn",
    );
    assert!(ok, "构建应成功（陷阱在运行期）");
    assert!(
        out.contains("超过") || out.contains("trap"),
        "动态越界写应落陷阱：{out}"
    );
}

/// 数组长度不符 / 元素类型不符，仍按老规矩报错。
#[test]
fn wrong_element_count_is_rejected() {
    let dir = fresh("count");
    std::fs::write(
        dir.join("main.zl"),
        "type P = { x: u16, y: u16 }\nstate S = { ps: P[2] = [P(x = 1u16, y = 2u16)] }\n",
    )
    .unwrap();
    let (ok, out) = run(&dir, &["build", "main.zl"]);
    assert!(!ok, "元素个数不符应报错：{out}");
    assert!(
        out.contains("error[E3001]"),
        "应说清期望几个、实际几个：{out}"
    );
}
