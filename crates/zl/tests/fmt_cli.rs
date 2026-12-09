//! `zl fmt` CLI 集成测试（幂等性、`--check`、`--stdout`、多文件、安全网拒绝写回）。

use std::path::PathBuf;
use std::process::Command;

fn zl_bin() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "zl-fmt-cli-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn fmt_in_place_is_idempotent_and_check_passes() {
    let dir = temp_dir("idempotent");
    let file = dir.join("sample.zl");
    let messy =
        "fn main() {\n      let x: u8 = 1\n\n\n  if x == 1 {\n          let y = x + 1\n    }\n}\n";
    std::fs::write(&file, messy).expect("write messy");

    // 1. 首次 --check 必须返回 1 且指出文件路径
    let check_before = Command::new(zl_bin())
        .args(["fmt", "--check"])
        .arg(&file)
        .output()
        .expect("run zl fmt --check");
    assert_eq!(check_before.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&check_before.stderr);
    assert!(
        stderr.contains("sample.zl"),
        "expected file path in stderr, got: {stderr}"
    );
    // --check 不应修改原文件
    assert_eq!(std::fs::read_to_string(&file).expect("read"), messy);

    // 2. 原地格式化
    let fmt1 = Command::new(zl_bin())
        .args(["fmt"])
        .arg(&file)
        .output()
        .expect("run zl fmt");
    assert!(
        fmt1.status.success(),
        "zl fmt failed: {}",
        String::from_utf8_lossy(&fmt1.stderr)
    );
    let after1 = std::fs::read_to_string(&file).expect("read after1");
    assert_eq!(
        after1,
        "fn main() {\n  let x: u8 = 1\n\n  if x == 1 {\n    let y = x + 1\n  }\n}\n"
    );

    // 3. 再次格式化必须幂等（format(format(x)) == format(x)）
    let fmt2 = Command::new(zl_bin())
        .args(["fmt"])
        .arg(&file)
        .output()
        .expect("run zl fmt second time");
    assert!(fmt2.status.success());
    let after2 = std::fs::read_to_string(&file).expect("read after2");
    assert_eq!(after1, after2);

    // 4. 已格式化文件上 --check 返回 0
    let check_after = Command::new(zl_bin())
        .args(["fmt", "--check"])
        .arg(&file)
        .output()
        .expect("run zl fmt --check after");
    assert_eq!(check_after.status.code(), Some(0));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fmt_stdout_prints_formatted_without_modifying_file() {
    let dir = temp_dir("stdout");
    let file = dir.join("out.zl");
    let messy = "fn f() {\n      let a = 1\n}\n";
    std::fs::write(&file, messy).expect("write");

    let out = Command::new(zl_bin())
        .args(["fmt", "--stdout"])
        .arg(&file)
        .output()
        .expect("run zl fmt --stdout");
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "fn f() {\n  let a = 1\n}\n"
    );
    // 原文件未被修改
    assert_eq!(std::fs::read_to_string(&file).expect("read"), messy);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fmt_supports_multiple_files() {
    let dir = temp_dir("multi");
    let f1 = dir.join("a.zl");
    let f2 = dir.join("b.zl");
    std::fs::write(&f1, "fn a() {\n    let x = 1\n}\n").expect("write f1");
    std::fs::write(&f2, "fn b() {\n      let y = 2\n}\n").expect("write f2");

    let res = Command::new(zl_bin())
        .args(["fmt"])
        .arg(&f1)
        .arg(&f2)
        .output()
        .expect("run zl fmt multi");
    assert!(res.status.success());
    assert_eq!(
        std::fs::read_to_string(&f1).expect("read f1"),
        "fn a() {\n  let x = 1\n}\n"
    );
    assert_eq!(
        std::fs::read_to_string(&f2).expect("read f2"),
        "fn b() {\n  let y = 2\n}\n"
    );

    let check = Command::new(zl_bin())
        .args(["fmt", "--check"])
        .arg(&f1)
        .arg(&f2)
        .output()
        .expect("run zl fmt --check multi");
    assert_eq!(check.status.code(), Some(0));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fmt_refuses_write_on_token_mismatch() {
    let dir = temp_dir("mismatch");
    let file = dir.join("token_mismatch.zl");
    // 行首含非 ASCII 空白（\u{3000}）：词法器将其视为非 trivia 的 Error token，
    // 而 trim_start 会将其剥离，导致格式化前后非 trivia token 序列不一致，触发安全网拦截。
    let src = "fn f() {\n\u{3000}let x = 1\n}\n";
    std::fs::write(&file, src).expect("write");

    let res = Command::new(zl_bin())
        .args(["fmt"])
        .arg(&file)
        .output()
        .expect("run zl fmt on token mismatch");
    assert_eq!(
        res.status.code(),
        Some(1),
        "token mismatch must exit non-zero, stderr: {}",
        String::from_utf8_lossy(&res.stderr)
    );
    let stderr = String::from_utf8_lossy(&res.stderr);
    assert!(
        stderr.contains("token"),
        "expected token mismatch message in stderr, got: {stderr}"
    );
    // 必须拒绝写回：文件内容保持原样
    assert_eq!(std::fs::read_to_string(&file).expect("read"), src);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fmt_handles_missing_file_and_bad_usage() {
    let missing = Command::new(zl_bin())
        .args(["fmt", "/nonexistent/path/to/no_such_file.zl"])
        .output()
        .expect("run zl fmt missing");
    assert_eq!(missing.status.code(), Some(1));

    let no_args = Command::new(zl_bin())
        .args(["fmt"])
        .output()
        .expect("run zl fmt no args");
    assert_eq!(no_args.status.code(), Some(2));

    let conflict = Command::new(zl_bin())
        .args(["fmt", "--check", "--stdout", "a.zl"])
        .output()
        .expect("run zl fmt conflict");
    assert_eq!(conflict.status.code(), Some(2));
}
