//! **STC8H 板载 USB-ISP 后端**（`backend = "usb-hid"` + `protocol = "stc-usb"`）的宿主级断言。
//!
//! 逐帧字节的断言在 `crates/zl-stc-usb/src/lib.rs`（假 HID 传输注入 + **真机 INIT 请求/应答
//! 的固定向量**，协议层完全脱离硬件）；HEX 解析的断言在 `crates/zl-stc-usb/src/hex.rs`；
//! 这里验的是 **CLI 这一层**：能力矩阵、`--dry-run` 真的不开 USB（没有板子也能成功）、
//! 产物/范围/能力三种点名报错、json/text 同源。
//!
//! **不跑非 dry-run 的路径**：本机可能正接着真板，`flash` 不 dry-run 会真的擦写芯片。
//! 真板那一条在 `docs/15` §S69 里贴原始收发，不进自动测试。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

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

/// 探针包目录（走 `--probe <目录>`，不依赖 `$ZL_HOME`）。
fn probe_dir() -> PathBuf {
    workspace_root().join("packages/probe/zhul/stc-usb-isp")
}

/// `blink8051` 的 79 B HEX（`cargo run -p zl-cgen-8051 --example blink8051` 的 `:` 行）。
const BLINK: &str = "\
:10000000020030000000000000000002004C000070
:1000100000000000000000000000000000000000E0
:1000200000000000000000000000000000000000D0
:100030004392015391FE5389F0438E80758CA275D3
:0F0040008A40D28CD2A9D2AFD29080FEC2903229
:00000001FF
";

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/stc-usb-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn write_hex(dir: &Path, text: &str) -> PathBuf {
    let p = dir.join("app.hex");
    std::fs::write(&p, text).unwrap();
    p
}

fn run_json(dir: &Path, args: &[&str]) -> (i32, Json, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("json");
    let out = Command::new(zl())
        .args(&a)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let combined = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    let v = zl_json::parse(&stdout).unwrap_or_else(|e| {
        panic!(
            "`zl {}` 的 stdout 不是合法 JSON（{e}）：\n{stdout}",
            args.join(" ")
        );
    });
    (out.status.code().unwrap_or(-1), v, combined)
}

fn run_text(dir: &Path, args: &[&str]) -> (i32, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("text");
    let out = Command::new(zl())
        .args(&a)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

fn s<'a>(v: &'a Json, key: &str) -> &'a str {
    v.str_at(key)
        .unwrap_or_else(|| panic!("缺字段 {key}: {v:?}"))
}

fn result(v: &Json) -> &Json {
    v.get("result").expect("缺 result")
}

fn err_code(v: &Json) -> &str {
    v.get("error").and_then(|e| e.str_at("code")).unwrap_or("")
}

fn probe_str() -> String {
    probe_dir().to_str().unwrap().to_string()
}

/// `--dry-run`：4 帧 / 1 块 / 128 B，且**真的没开 USB**（任何机器都成功）。
#[test]
fn dry_run_plans_six_frames_and_never_opens_usb() {
    let dir = fresh("dry");
    let hex = write_hex(&dir, BLINK);
    let (code, v, out) = run_json(
        &dir,
        &[
            "probe",
            "flash",
            hex.to_str().unwrap(),
            "--probe",
            &probe_str(),
            "--dry-run",
        ],
    );
    assert_eq!(code, 0, "dry-run 必须成功（不碰硬件）：\n{out}");
    let r = result(&v);
    assert!(v.bool_at("ok").unwrap_or(false), "{out}");
    assert_eq!(s(r, "protocol"), "stc-usb");
    assert_eq!(s(r, "backend"), "usb-hid");
    assert_eq!(s(r, "vid"), "0x34BF");
    assert_eq!(s(r, "pid"), "0x1001");
    assert_eq!(s(r, "addr"), "0x0000");
    assert_eq!(r.int_at("imageBytes"), Some(79));
    assert_eq!(r.int_at("bytes"), Some(128), "补 FF 到 128 B");
    assert_eq!(r.int_at("chunks"), Some(1));
    assert_eq!(r.int_at("hidReportSize"), Some(64));
    assert_eq!(
        r.bool_at("optionsTouched"),
        Some(false),
        "绝不发 OPTIONS 0x04"
    );
    assert_eq!(
        r.bool_at("readbackChecked"),
        Some(false),
        "协议没有读回 ⇒ 不许写成 true"
    );
    assert_eq!(
        r.bool_at("verifiedOnHardware"),
        Some(false),
        "dry-run 没碰硬件"
    );
    let plan = r.arr_at("framePlan").expect("缺 framePlan");
    assert_eq!(
        plan.len(),
        6,
        "INIT / BAUD_SET / BAUD_CHECK / ERASE / WRITE[0] / EXIT"
    );
    let names: Vec<String> = plan
        .iter()
        .map(|x| {
            x.as_str()
                .unwrap_or("")
                .split('：')
                .next()
                .unwrap_or("")
                .to_string()
        })
        .collect();
    assert_eq!(
        names,
        vec![
            "init",
            "baud-set",
            "baud-check",
            "erase",
            "write[0]@0x0000",
            "exit"
        ]
    );
    assert!(
        s(r, "plan").contains("共 6 帧 / 8 个 HID 报告"),
        "{}",
        s(r, "plan")
    );
    assert!(s(r, "plan").contains("镜像 79 B + 补 FF 49 B"));
    // 真机 INIT 请求与 ERASE/EXIT 的帧本体（与协议层固定向量同源）
    let hexes = r.arr_at("frameHex").expect("缺 frameHex");
    assert_eq!(
        hexes[0].as_str().unwrap(),
        "init = [46 B9 6A 00 07 00 00 71 16]"
    );
    assert_eq!(
        hexes[1].as_str().unwrap(),
        "baud-set = [46 B9 6A 00 0E 01 00 00 00 00 00 00 80 00 F9 16]"
    );
    assert_eq!(
        hexes[2].as_str().unwrap(),
        "baud-check = [46 B9 6A 00 0B 05 00 00 5A A5 01 79 16]"
    );
    assert_eq!(
        hexes[3].as_str().unwrap(),
        "erase = [46 B9 6A 00 0B 03 00 00 5A A5 01 77 16]"
    );
    assert!(
        hexes[4].as_str().unwrap().contains("32 00 00 5A A5"),
        "第一块命令是 0x32：{}",
        hexes[4].as_str().unwrap()
    );
    assert_eq!(
        hexes[5].as_str().unwrap(),
        "exit = [46 B9 6A 00 07 FF 01 70 16]"
    );
}

/// text 与 json 同源：计划行与帧行都打印出来。
#[test]
fn dry_run_text_prints_the_same_plan() {
    let dir = fresh("text");
    let hex = write_hex(&dir, BLINK);
    let (code, out) = run_text(
        &dir,
        &[
            "probe",
            "flash",
            hex.to_str().unwrap(),
            "--probe",
            &probe_str(),
            "--dry-run",
        ],
    );
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("将执行：usb-hid 34BF:1001"), "{out}");
    assert!(out.contains("init：帧 9 B"), "{out}");
    assert!(
        out.contains("write[0]@0x0000：帧 141 B / HID 报告 3 个"),
        "{out}"
    );
    assert!(out.contains("exit：帧 9 B"), "{out}");
}

/// 坏校验和：点名 `E9303`，消息里有**行号**与"Intel HEX"。
#[test]
fn corrupted_hex_checksum_is_named_with_the_line() {
    let dir = fresh("badhex");
    let bad = BLINK.replacen(
        "020030000000000000000002004C000070",
        "020030000000000000000002004C000071",
        1,
    );
    let hex = write_hex(&dir, &bad);
    let (code, v, out) = run_json(
        &dir,
        &[
            "probe",
            "flash",
            hex.to_str().unwrap(),
            "--probe",
            &probe_str(),
            "--dry-run",
        ],
    );
    assert_eq!(code, 1, "产物格式错误退出码 1：\n{out}");
    assert_eq!(err_code(&v), "E9303");
    // 码表的 message 是通用的（`E9303` = "产物与探针要求的格式不符"），**具体原因在 notes**。
    let msg = v
        .get("error")
        .and_then(|e| e.str_at("message"))
        .unwrap_or("");
    assert!(msg.contains("产物与探针要求的格式不符"), "{msg}");
    let notes = v
        .get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.arr_at("notes"))
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default();
    assert!(notes.contains("Intel HEX"), "要点名格式：{notes}");
    assert!(notes.contains("第 1 行"), "要点名行号：{notes}");
    assert!(notes.contains("校验和不符"), "要点名校验和：{notes}");
}

/// 越界：`--addr 0xFE00` 再加 128 B 就超过 65024 ⇒ `E9304`，不烧。
#[test]
fn outside_flash_is_named_not_skipped() {
    let dir = fresh("range");
    let hex = write_hex(&dir, BLINK);
    let (code, v, out) = run_json(
        &dir,
        &[
            "probe",
            "flash",
            hex.to_str().unwrap(),
            "--probe",
            &probe_str(),
            "--dry-run",
            "--addr",
            "0xFE00",
        ],
    );
    assert_eq!(code, 1, "{out}");
    assert_eq!(err_code(&v), "E9304");
}

/// 能力矩阵：`erase` 不在这个包的能力里 ⇒ `E9308` + 列出它有什么（不静默换动作）。
#[test]
fn unsupported_capability_is_named_with_the_have_list() {
    let dir = fresh("caps");
    let hex = write_hex(&dir, BLINK);
    let (code, v, out) = run_json(
        &dir,
        &[
            "probe",
            "erase",
            hex.to_str().unwrap(),
            "--probe",
            &probe_str(),
        ],
    );
    assert_eq!(code, 5, "能力不支持退出码 5：\n{out}");
    assert_eq!(err_code(&v), "E9308");
    let have = v
        .get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.arr_at("have"))
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .collect::<Vec<_>>()
                .join(",")
        })
        .unwrap_or_default();
    assert_eq!(have, "flash,reset,verify");
}

/// 缺产物 ⇒ `E9303`（不是 panic，也不是"跳过"）。
#[test]
fn missing_artifact_is_named() {
    let dir = fresh("missing");
    let (code, v, out) = run_json(
        &dir,
        &[
            "probe",
            "flash",
            dir.join("nope.hex").to_str().unwrap(),
            "--probe",
            &probe_str(),
            "--dry-run",
        ],
    );
    assert_eq!(code, 1, "{out}");
    assert_eq!(err_code(&v), "E9303");
}

/// `verify --dry-run`：同一份帧计划、`readbackChecked=false`、不打开 USB。
#[test]
fn verify_dry_run_uses_the_same_plan_and_says_no_readback() {
    let dir = fresh("verify");
    let hex = write_hex(&dir, BLINK);
    let (code, v, out) = run_json(
        &dir,
        &[
            "probe",
            "verify",
            hex.to_str().unwrap(),
            "--probe",
            &probe_str(),
            "--dry-run",
        ],
    );
    assert_eq!(code, 0, "{out}");
    let r = result(&v);
    assert_eq!(r.bool_at("readbackChecked"), Some(false));
    assert_eq!(r.arr_at("framePlan").map(|a| a.len()), Some(6));
}

/// `reset --dry-run`：只有 INIT + EXIT 两帧。
#[test]
fn reset_dry_run_has_init_and_exit() {
    let dir = fresh("reset");
    let (code, v, out) = run_json(
        &dir,
        &["probe", "reset", "--probe", &probe_str(), "--dry-run"],
    );
    assert_eq!(code, 0, "{out}");
    let plan = result(&v).arr_at("framePlan").expect("缺 framePlan");
    assert_eq!(plan.len(), 2);
    assert!(plan[0].as_str().unwrap().starts_with("init："));
    assert!(plan[1].as_str().unwrap().starts_with("exit："));
}
