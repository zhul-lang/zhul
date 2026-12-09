//! **串口自检工具的断言**：`tools/uart-selftest.py` 的解析/CRC/判据在**夹具串口**上真跑。
//!
//! 为什么用 PTY 夹具而不是 mock：工具本身走的是真实的 `termios` 代码路径（打开
//! slave、raw 8N1、select/read/write），夹具只在 PTY 的 master 端扮演板子。于是
//! 「丢 1 字节 ⇒ 报第几字节」「CRC 错 ⇒ 报」「超时 ⇒ 报」「递增断 ⇒ 报」这些判据
//! 是被**同一条代码路径**验证的；真板只是把 PTY 换成 `/dev/cu.usbserial-*`。
//!
//! 这组测试**不需要硬件**，也不依赖 pyserial（工具是纯 termios）。夹具清单见
//! `tools/uart-selftest.py --list-fixtures`。

use std::path::PathBuf;
use std::process::Command;

use zl_json::Json;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn script() -> PathBuf {
    workspace_root().join("tools/uart-selftest.py")
}

/// 跑一个夹具，返回（退出码、JSON、stdout+stderr）。
fn run_fixture(fixture: &str, extra: &[&str]) -> (i32, Json, String) {
    let out = Command::new("python3")
        .arg(script())
        .args(["--fixture", fixture, "--json"])
        .args(extra)
        .output()
        .unwrap_or_else(|e| panic!("跑 python3 tools/uart-selftest.py 失败：{e}"));
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let combined = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    let doc = zl_json::parse(&stdout).unwrap_or_else(|e| {
        panic!("`uart-selftest.py --fixture {fixture}` 的 stdout 不是合法 JSON（{e}）：\n{stdout}\n{combined}")
    });
    (out.status.code().unwrap_or(-1), doc, combined)
}

fn check_ok(doc: &Json, name: &str) -> bool {
    doc.arr_at("checks")
        .unwrap_or_else(|| panic!("JSON 里没有 checks 数组：{}", doc.to_text()))
        .iter()
        .find(|c| c.str_at("name") == Some(name))
        .and_then(|c| c.bool_at("ok"))
        .unwrap_or_else(|| panic!("checks 里没有 `{name}`：{}", doc.to_text()))
}

fn first_error(doc: &Json) -> &Json {
    doc.arr_at("errors")
        .and_then(|a| a.first())
        .unwrap_or_else(|| panic!("应当有 errors：{}", doc.to_text()))
}

/// 正常回显：6 轮全部逐字节一致，统计字段齐全。
#[test]
fn echo_ok_fixture_passes() {
    let (code, doc, out) = run_fixture("echo-ok", &["--rounds", "6"]);
    assert_eq!(code, 0, "正常回显应当退出 0：{out}");
    assert_eq!(doc.str_at("mode"), Some("echo"));
    assert_eq!(doc.bool_at("ok"), Some(true));
    assert_eq!(
        doc.get("stats").and_then(|s| s.int_at("rounds_ok")),
        Some(6)
    );
    assert_eq!(
        doc.get("stats").and_then(|s| s.int_at("lost_bytes")),
        Some(0)
    );
    assert!(check_ok(&doc, "rounds"), "rounds 检查应当通过：{out}");
    assert!(check_ok(&doc, "crc16"), "crc16 检查应当通过：{out}");
}

/// 第 3 轮丢第 8 个字节 ⇒ 报轮号 2（0 基）、丢 1 B、偏移 7。
#[test]
fn echo_drop_one_reports_round_offset_and_count() {
    let (code, doc, out) = run_fixture("echo-drop-one", &["--rounds", "6"]);
    assert_eq!(code, 1, "丢字节必须退出非 0：{out}");
    assert_eq!(doc.bool_at("ok"), Some(false));
    let stats = doc.get("stats").expect("stats");
    assert_eq!(stats.int_at("lost_bytes"), Some(1), "{out}");
    assert_eq!(stats.int_at("rounds_ok"), Some(5), "{out}");
    assert_eq!(stats.int_at("timeouts"), Some(1), "{out}");
    let err = first_error(&doc);
    assert_eq!(err.str_at("kind"), Some("short-read"));
    assert_eq!(err.int_at("round"), Some(2), "第 3 轮（0 基 2）：{out}");
    assert_eq!(
        err.int_at("offset"),
        Some(7),
        "第 8 个字节（0 基 7）：{out}"
    );
    assert_eq!(err.int_at("lost_bytes"), Some(1));
    assert!(!check_ok(&doc, "lost-bytes"));
}

/// CRC 字节被改坏 ⇒ 必须点名 `crc`，并给出期望/实际的 CRC。
#[test]
fn echo_corrupt_crc_is_reported_as_crc_error() {
    let (code, doc, out) = run_fixture("echo-corrupt-crc", &["--rounds", "6"]);
    assert_eq!(code, 1, "CRC 错必须退出非 0：{out}");
    let stats = doc.get("stats").expect("stats");
    assert_eq!(stats.int_at("crc_errors"), Some(1), "{out}");
    assert_eq!(stats.int_at("bad_bytes"), Some(1), "{out}");
    let err = first_error(&doc);
    assert_eq!(err.str_at("kind"), Some("crc"), "{out}");
    assert_eq!(err.bool_at("crc_ok"), Some(false));
    assert_eq!(err.int_at("offset"), Some(63));
    assert!(!check_ok(&doc, "crc16"));
}

/// 一整轮不应答 ⇒ `timeout`、丢 64 B。
#[test]
fn echo_timeout_is_reported() {
    let (code, doc, out) = run_fixture("echo-timeout", &["--rounds", "6"]);
    assert_eq!(code, 1, "超时必须退出非 0：{out}");
    let stats = doc.get("stats").expect("stats");
    assert_eq!(stats.int_at("timeouts"), Some(1), "{out}");
    assert_eq!(stats.int_at("lost_bytes"), Some(64), "{out}");
    let err = first_error(&doc);
    assert_eq!(err.str_at("kind"), Some("timeout"));
    assert_eq!(err.int_at("round"), Some(1));
    assert!(!check_ok(&doc, "timeouts"));
}

/// 节拍流 n 跳过 5 ⇒ `sequence` 检查失败；抖动本身仍应判「稳」。
#[test]
fn stream_gap_is_reported_as_sequence_violation() {
    let (code, doc, out) = run_fixture("stream-gap", &["--duration", "1.2"]);
    assert_eq!(code, 1, "递增断必须退出非 0：{out}");
    let stats = doc.get("stats").expect("stats");
    assert_eq!(stats.int_at("sequence_gaps"), Some(1), "{out}");
    assert_eq!(stats.int_at("v_mismatches"), Some(0));
    assert_eq!(
        stats.bool_at("timing_ok"),
        Some(true),
        "抖动本身不大：{out}"
    );
    assert!(!check_ok(&doc, "sequence"));
    assert!(check_ok(&doc, "jitter"), "递增断不应误报抖动：{out}");
    let err = first_error(&doc);
    assert_eq!(err.str_at("kind"), Some("sequence"));
    assert_eq!(err.int_at("expected"), Some(5));
    assert_eq!(err.int_at("actual"), Some(6));
}

/// 间隔 10/400 ms 交替 ⇒ 抖动 std 远超 100 ms 阈值。
#[test]
fn stream_jitter_is_reported() {
    let (code, doc, out) = run_fixture("stream-jitter", &["--duration", "1.5"]);
    assert_eq!(code, 1, "抖动大必须退出非 0：{out}");
    let stats = doc.get("stats").expect("stats");
    let stdev = stats
        .get("interval_stdev_ms")
        .and_then(|v| match v {
            Json::Num(n) => Some(*n),
            _ => None,
        })
        .expect("interval_stdev_ms");
    assert!(
        stdev > 100.0,
        "抖动 std 应当 > 100 ms（实际 {stdev}）：{out}"
    );
    assert!(!check_ok(&doc, "jitter"));
}

/// V 不等于 n%100 ⇒ `v-value` 检查失败。
#[test]
fn stream_bad_v_is_reported() {
    let (code, doc, out) = run_fixture("stream-badv", &["--duration", "1.2"]);
    assert_eq!(code, 1, "V 错必须退出非 0：{out}");
    assert_eq!(
        doc.get("stats").and_then(|s| s.int_at("v_mismatches")),
        Some(1)
    );
    assert!(!check_ok(&doc, "v-value"));
}

/// 适配器回环：全部 256 个字节值 + 递增计数 + CRC 原样返回。
#[test]
fn loopback_ok_fixture_passes() {
    let (code, doc, out) = run_fixture("loopback-ok", &[]);
    assert_eq!(code, 0, "回环应当退出 0：{out}");
    assert_eq!(doc.str_at("mode"), Some("loopback"));
    let stats = doc.get("stats").expect("stats");
    assert_eq!(stats.int_at("bytes_sent"), Some(514));
    assert_eq!(stats.int_at("bytes_received"), Some(514));
    assert_eq!(stats.bool_at("all_256_values_received"), Some(true));
}

/// 回环里第 101 个字节被改坏 ⇒ 报索引 101、期望/实际。
#[test]
fn loopback_corrupt_reports_first_mismatch_index() {
    let (code, doc, out) = run_fixture("loopback-corrupt", &[]);
    assert_eq!(code, 1, "回环不一致必须退出非 0：{out}");
    assert_eq!(
        doc.get("stats").and_then(|s| s.int_at("mismatched_bytes")),
        Some(1)
    );
    let err = first_error(&doc);
    assert_eq!(err.str_at("kind"), Some("mismatch"));
    assert_eq!(err.int_at("index"), Some(101), "{out}");
    assert_eq!(err.int_at("expected"), Some(101));
    assert_eq!(err.int_at("actual"), Some(100));
}

/// JSON 形状稳定（CI 依赖这些键）。
#[test]
fn json_shape_is_stable() {
    let (_, doc, out) = run_fixture("echo-ok", &["--rounds", "2"]);
    for key in [
        "tool", "schema", "mode", "port", "fixture", "baud", "ok", "checks", "stats", "errors",
    ] {
        assert!(doc.get(key).is_some(), "JSON 顶层缺 `{key}`：{out}");
    }
    assert_eq!(doc.str_at("tool"), Some("uart-selftest"));
    assert_eq!(doc.int_at("schema"), Some(1));
    assert_eq!(doc.str_at("fixture"), Some("echo-ok"));
    let checks = doc.arr_at("checks").expect("checks");
    assert!(!checks.is_empty());
    for c in checks {
        assert!(c.str_at("name").is_some(), "check 缺 name：{out}");
        assert!(c.bool_at("ok").is_some(), "check 缺 ok：{out}");
        assert!(c.str_at("detail").is_some(), "check 缺 detail：{out}");
    }
    let stats = doc.get("stats").expect("stats");
    for key in [
        "rounds_expected",
        "rounds_ok",
        "lost_bytes",
        "bad_bytes",
        "timeouts",
        "crc_errors",
        "throughput_bps",
    ] {
        assert!(stats.get(key).is_some(), "stats 缺 `{key}`：{out}");
    }
}

/// `--encoding hex-line`（C 后端的 `take_line` 路径）也能逐字节/CRC 校验。
#[test]
fn hex_line_encoding_roundtrips() {
    let (code, doc, out) = run_fixture(
        "echo-ok",
        &["--rounds", "3", "--encoding", "hex-line", "--bytes", "16"],
    );
    assert_eq!(code, 0, "hex-line 回显应当退出 0：{out}");
    assert_eq!(doc.str_at("encoding"), Some("hex-line"));
    let stats = doc.get("stats").expect("stats");
    assert_eq!(stats.int_at("rounds_ok"), Some(3));
    assert_eq!(stats.int_at("lost_bytes"), Some(0));
    assert!(check_ok(&doc, "rounds"));
    assert!(check_ok(&doc, "crc16"));
}
