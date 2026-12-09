//! 整数字面量：`0x` / `0b` / `_` / 类型后缀在**表达式位置**的解析。
//!
//! 为什么单开一条：`state` 初值走的是一条解析路径，**表达式位置**走的是另一条
//! （`zl-mir::parse_int_literal`）。后者曾经从位置 0 找第一个字母来决定"后缀从哪开始" ——
//! 而 `0xFFFF` 的 `x`、`0b1010` 的 `b` 都是**字母**，于是 body 被截成 `"0"`：
//! 十六进制/二进制字面量在表达式位置**被静默算成 0**。已有的 `lex.number-literals`
//! 断言只覆盖 `state` 初值，照不到这里 —— 所以这条断言必须**真的跑起来比对数值**。

use std::path::PathBuf;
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

fn host_value(src: &str, tag: &str) -> String {
    let dir = workspace_root().join(format!("target/zl-e2e/int-literals-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.zl"), src).unwrap();
    let out = Command::new(zl())
        .args(["build", "--run", "--ticks", "1", "main.zl"])
        .current_dir(&dir)
        .output()
        .expect("运行 zl");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
    text
}

/// 表达式位置（函数体里的赋值）的四种写法都要**算对**，不是"能编译"。
#[test]
fn hex_binary_underscore_and_suffix_literals_are_parsed_in_expressions() {
    let out = host_value(
        "state S = { a: u16 = 0, b: u16 = 0, c: u16 = 0, d: u16 = 0, e: u32 = 0 }\n\
         fn f() {\n  state.a = 0xFFFFu16\n  state.b = 0b10101010u16\n  state.c = 0x00FFu16\n\
         \x20 state.d = 1_000u16\n  state.e = 0x1_0000u32\n}\n\
         every 1ms { f() }\n",
        "expr",
    );
    assert!(out.contains("a=65535"), "0xFFFFu16 应为 65535：{out}");
    assert!(out.contains("b=170"), "0b10101010u16 应为 170：{out}");
    assert!(out.contains("c=255"), "0x00FFu16 应为 255：{out}");
    assert!(out.contains("d=1000"), "1_000u16 应为 1000：{out}");
    assert!(
        out.contains("e=65536"),
        "0x1_0000u32 应为 65536（进制与下划线一起用）：{out}"
    );
}

/// 十六进制里的 A–F 是**数字**，不能被当后缀起点；大小写前缀都认。
#[test]
fn hex_digits_that_look_like_suffixes_are_still_digits() {
    let out = host_value(
        "state S = { a: u16 = 0, b: u16 = 0, c: u16 = 0, d: u16 = 0 }\n\
         fn f() {\n  state.a = 0xABCDu16\n  state.b = 0XFFu16\n  state.c = 0b1111u16\n  state.d = 0xFFu16\n}\n\
         every 1ms { f() }\n",
        "hex-letters",
    );
    assert!(out.contains("a=43981"), "0xABCDu16 应为 43981：{out}");
    assert!(out.contains("b=255"), "0XFFu16 应为 255：{out}");
    assert!(out.contains("c=15"), "0b1111u16 应为 15：{out}");
    assert!(out.contains("d=255"), "0xFFu16 应为 255：{out}");
}
