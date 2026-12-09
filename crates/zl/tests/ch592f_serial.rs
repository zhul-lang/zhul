//! **WCH ISP 串口烧写后端**（`backend = "serial-bootloader"` + `protocol = "wch-isp"`）的命令面断言。
//!
//! 逐帧字节的断言在 `crates/zl-probe/src/wch_isp.rs`（假传输注入 + **按文档手算的固定向量**，
//! 协议层完全脱离硬件）；这里验的是 **CLI 这一层**：能力矩阵、`--dry-run` 真的没开串口、
//! **动手之前的顺序**（`--port` → 波特率 → 芯片事实 → Flash 范围 → 产物）、点名报错与退出码、
//! json/text 同源、`PATH` 清空也照跑（**零 host 工具**），以及**真端口上的只读握手**。
//!
//! **真板未验证**：本机没有 CH592F 板子（`zl probe list --format json` 的
//! `result.serialPorts` 里没有 WCH 的串口设备）⇒「PB22 接地进 BootLoader」「串口握手」
//! 「真烧一个镜像」都**没有在真机上跑过**。真端口那条测试在 `ZL_CH592_PORT` 没给时
//! **如实跳过并打印原因**（不假装跑过）。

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
    workspace_root().join("packages/probe/zhul/wch-isp")
}

/// 真实的 `wch/ch592f` 芯片包（带 `[boot.wch-isp]`）。
fn ch592f_chip() -> PathBuf {
    workspace_root().join("packages/chip/wch/ch592f")
}

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/ch592f-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    root
}

fn probe_str() -> String {
    probe_dir().to_str().unwrap().to_string()
}

/// 这个路径上的串口设备**不可能存在**（测试要在任何机器上稳定复现"打不开"）。
const NO_PORT: &str = "/dev/cu.zl-no-such-port";

/// 真板端口：用 `ZL_CH592_PORT` 给（用户插上板子之后设它）。
fn real_port() -> Option<String> {
    std::env::var("ZL_CH592_PORT").ok()
}

/// 真端口同一时刻只让一条测试用。
static REAL_PORT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn run_json(dir: &Path, home: &Path, args: &[&str]) -> (i32, Json, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("json");
    let out = Command::new(zl())
        .args(&a)
        .env("ZL_HOME", home)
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

fn run_text(dir: &Path, home: &Path, args: &[&str]) -> (i32, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("text");
    let out = Command::new(zl())
        .args(&a)
        .env("ZL_HOME", home)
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

/// 造一个工程：`[dependencies]` 指向给定的包目录，并放一个 `app.bin`。
fn project_with(tag: &str, deps: &[PathBuf], image: &[u8]) -> (PathBuf, PathBuf, PathBuf) {
    let root = fresh(tag);
    let mut deps_toml = String::new();
    for (i, d) in deps.iter().enumerate() {
        let name = package_name(d).unwrap_or_else(|| format!("acme/dep{i}"));
        deps_toml.push_str(&format!("\"{name}\" = {{ path = \"{}\" }}\n", d.display()));
    }
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/ch592f-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"WCH ISP 串口下载断言\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n{deps_toml}"
        ),
    )
    .unwrap();
    std::fs::write(root.join("src/main.zl"), "state S = { n: u16 = 0 }\n").unwrap();
    let bin = root.join("app.bin");
    std::fs::write(&bin, image).unwrap();
    let home = root.join("home");
    (root, home, bin)
}

fn package_name(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("zl.toml")).ok()?;
    for line in text.lines() {
        let t = line.trim();
        if let Some(v) = t.strip_prefix("name") {
            let v = v.trim_start_matches([' ', '=']).trim();
            if let Some(v) = v.strip_prefix('"') {
                return v.split('"').next().map(str::to_string);
            }
        }
    }
    None
}

/// 造一个**临时芯片包**（可以故意不给 `[boot.wch-isp]`）。
fn temp_chip(tag: &str, boot_isp: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/ch592f-chip-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("chip.toml"),
        format!(
            "[chip]\nname = \"acme/{tag}\"\ntarget = \"zhul/rv32imac\"\ncpu = \"rv32imac\"\n\
             flash_origin = 0x00000000\nflash_len = 458752\n\
             ram_origin = 0x20000000\nram_len = 26624\n\n\
             [pin.pa4]\nport = \"A\"\nbit = 4\ncaps = [\"Gpio.Output\"]\n\n{boot_isp}"
        ),
    )
    .unwrap();
    dir
}

fn assert_named(json: &Json, code: &str, kind: &str, what: &str) {
    assert_eq!(code_of(json), code, "{what}：应报 {code}");
    assert_eq!(kind_of(json), kind, "{what}：detail.kind 应为 {kind}");
    assert_eq!(json.get("ok").and_then(json_bool), Some(false));
}

fn code_of(json: &Json) -> &str {
    json.get("error")
        .and_then(|e| e.get("code"))
        .and_then(Json::as_str)
        .unwrap_or("(没有 error)")
}

fn kind_of(json: &Json) -> &str {
    json.get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.get("kind"))
        .and_then(Json::as_str)
        .unwrap_or("(没有 kind)")
}

fn detail_str<'a>(json: &'a Json, key: &str) -> &'a str {
    json.get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.get(key))
        .and_then(Json::as_str)
        .unwrap_or("(没有该字段)")
}

fn result_str<'a>(json: &'a Json, key: &str) -> &'a str {
    json.get("result")
        .and_then(|r| r.get(key))
        .and_then(Json::as_str)
        .unwrap_or("(没有该字段)")
}

fn json_bool(v: &Json) -> Option<bool> {
    match v {
        Json::Bool(b) => Some(*b),
        _ => None,
    }
}

/// `error.detail.notes[]` 拼成一段文本（给人看的那几句）。
fn notes_text(json: &Json) -> String {
    json.get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.get("notes"))
        .and_then(json_arr)
        .map(|a| {
            a.iter()
                .filter_map(Json::as_str)
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn json_arr(v: &Json) -> Option<&Vec<Json>> {
    match v {
        Json::Arr(a) => Some(a),
        _ => None,
    }
}

/// flash 的公共参数（dry-run 形态）。
fn flash_args<'a>(bin: &'a str, probe: &'a str) -> Vec<&'a str> {
    vec![
        "probe",
        "flash",
        bin,
        "--probe",
        probe,
        "--port",
        NO_PORT,
        "--dry-run",
    ]
}

// ───────────────────────── ① dry-run 与同源 ─────────────────────────

/// `--dry-run` 的计划必须**逐帧写清**（A1/A7/A3/A4/A5/A6 都在），而且**没有 error**
/// （"不开串口也能成功"是可执行断言 —— 硬件不在也能跑）。
#[test]
fn dry_run_plan_names_every_frame_and_opens_no_port() {
    let (root, home, bin) = project_with("dry", &[ch592f_chip()], &[0x11u8; 1024]);
    let probe = probe_str();
    let args = flash_args(bin.to_str().unwrap(), &probe);
    let (rc, json, out) = run_json(&root, &home, &args);
    assert_eq!(rc, 0, "{out}");
    assert_eq!(json.get("ok").and_then(json_bool), Some(true), "{out}");
    assert_eq!(result_str(&json, "protocol"), "wch-isp");
    assert_eq!(
        json.get("result")
            .and_then(|r| r.get("dryRun"))
            .and_then(json_bool),
        Some(true)
    );
    let plan = result_str(&json, "plan");
    for want in [
        "IDENTIFY A1",
        "READ_CONFIG A7",
        "ISP_KEY A3",
        "ERASE A4",
        "PROGRAM A5",
        "VERIFY A6",
    ] {
        assert!(plan.contains(want), "计划里少了 `{want}`：{plan}");
    }
    assert!(plan.contains("PB22"), "计划要写清进下载模式的引脚：{plan}");
    assert!(plan.contains("不跳转"), "flash 不跳转这件事要写清：{plan}");
    // 芯片事实来自芯片包（不是猜的）
    assert_eq!(result_str(&json, "downloadPin"), "PB22");
    assert_eq!(result_str(&json, "txPin"), "PA9");
    assert_eq!(result_str(&json, "rxPin"), "PA8");
    assert_eq!(result_str(&json, "variant"), "CH592");
    assert_eq!(
        json.get("target")
            .and_then(|t| t.get("chip"))
            .and_then(Json::as_str),
        Some("wch/ch592f")
    );
}

/// json/text **同一份报告**（成功与失败两条路径都要对得上）。
#[test]
fn json_and_text_come_from_the_same_report() {
    let (root, home, bin) = project_with("same", &[ch592f_chip()], &[0x11u8; 512]);
    let probe = probe_str();
    let args = flash_args(bin.to_str().unwrap(), &probe);
    let (rc, _json, _) = run_json(&root, &home, &args);
    assert_eq!(rc, 0);
    let (rc2, text) = run_text(&root, &home, &args);
    assert_eq!(rc2, rc, "两种格式的退出码必须一样");
    for line in [
        "probe=zhul/wch-isp",
        "backend=serial-bootloader",
        "present=false",
        "capability=flash",
        "ok=true",
        "target chip=wch/ch592f",
        "protocol=wch-isp",
        "port=/dev/cu.zl-no-such-port",
    ] {
        assert!(text.contains(line), "text 里少了 `{line}`：\n{text}");
    }

    // 失败路径（缺 --port ⇒ 用法错 E9309）
    let bad = [
        "probe",
        "flash",
        bin.to_str().unwrap(),
        "--probe",
        probe.as_str(),
    ];
    let (rc, json, _) = run_json(&root, &home, &bad);
    assert_eq!(rc, 2);
    let (rc2, text) = run_text(&root, &home, &bad);
    assert_eq!(rc2, 2);
    assert_eq!(code_of(&json), "E9309");
    assert!(text.contains("error[E9309]"), "{text}");
    assert!(text.contains("kind=usage"), "{text}");
}

// ───────────────────────── ② 点名报错 ─────────────────────────

/// **缺 `--port` ⇒ 用法错 `E9309`**（退出码 2），动手之前就拒。
#[test]
fn missing_port_is_a_usage_error() {
    let (root, home, bin) = project_with("noport", &[ch592f_chip()], &[0x11u8; 64]);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
        ],
    );
    assert_eq!(rc, 2, "{out}");
    assert_named(&json, "E9309", "usage", "缺 --port");
}

/// **没有芯片包 ⇒ `E9320` + `missing = chip-package`**（每型号事实拿不到就不猜）。
#[test]
fn no_chip_package_names_chip_package() {
    let (root, home, bin) = project_with("nochip", &[], &[0x11u8; 64]);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 5, "{out}");
    assert_named(&json, "E9320", "backend-unsupported", "没有芯片包");
    assert_eq!(detail_str(&json, "missing"), "chip-package");
}

/// **芯片包没有 `[boot.wch-isp]` ⇒ `E9320` + `missing = boot.wch-isp`**（不套用别的型号）。
#[test]
fn chip_without_boot_wch_isp_is_named() {
    let chip = temp_chip("noboot", "");
    let (root, home, bin) = project_with("noboot", &[chip], &[0x11u8; 64]);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 5, "{out}");
    assert_named(&json, "E9320", "backend-unsupported", "缺 [boot.wch-isp]");
    assert_eq!(detail_str(&json, "missing"), "boot.wch-isp");
    let notes = notes_text(&json);
    assert!(
        notes.contains("boot.wch-isp") || notes.contains("每型号"),
        "{notes}"
    );
}

/// **端口打不开 ⇒ `E9321` + `kind = hardware-absent`**（退出码 3），并给出可操作步骤
/// （PB22 接地 → 上电/复位 → 松开）。
#[test]
fn unreachable_port_names_hardware_absent_with_the_pb22_steps() {
    let (root, home, bin) = project_with("noport2", &[ch592f_chip()], &[0x11u8; 64]);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 3, "{out}");
    assert_named(&json, "E9321", "hardware-absent", "端口不在");
    assert_eq!(detail_str(&json, "port"), NO_PORT);
    let notes = notes_text(&json);
    assert!(notes.contains("PB22"), "提示要给可操作步骤：{notes}");
    assert!(notes.contains("上电"), "提示要给可操作步骤：{notes}");
}

/// **产物必须存在且是 `.bin`**（`E9303`）。
#[test]
fn artifact_must_exist_and_be_a_bin() {
    let (root, home, bin) = project_with("artifact", &[ch592f_chip()], &[0x11u8; 64]);
    let probe = probe_str();
    // 后缀不对：把 app.bin 换成 app.elf
    let elf = bin.with_extension("elf");
    std::fs::write(&elf, [0x7Fu8, b'E', b'L', b'F']).unwrap();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            elf.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 1, "{out}");
    assert_named(&json, "E9303", "artifact-missing", "后缀不对");
    assert_eq!(detail_str(&json, "want"), "bin");
    // 文件不存在
    let missing = root.join("nope.bin");
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            missing.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 1, "{out}");
    assert_named(&json, "E9303", "artifact-missing", "产物不存在");
}

/// **产物超出 CodeFlash ⇒ `E9304`**（范围检查不跳过；CH592F 的用户区是 448 KiB）。
#[test]
fn artifact_outside_codeflash_is_named() {
    let big = vec![0x11u8; 458752 + 8];
    let (root, home, bin) = project_with("range", &[ch592f_chip()], &big);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 1, "{out}");
    assert_named(&json, "E9304", "artifact-outside-flash", "越界");
}

/// **探针没声明的能力 ⇒ `E9308`**（退出码 5），而且**不是 panic**、不动硬件。
#[test]
fn undeclared_capability_is_named() {
    let (root, home, _bin) = project_with("caps", &[ch592f_chip()], &[0u8; 4]);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "halt",
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(rc, 5, "{out}");
    assert_named(&json, "E9308", "capability-not-supported", "halt 没声明");
}

/// **`--baud` 非 115200 ⇒ 点名 `E9320` + `missing = set-baud-reopen`**：
/// `SET_BAUD` 的帧有断言，但"切完重开串口"**真机未验证** ⇒ 不静默假装切成功。
#[test]
fn baud_switch_is_named_not_faked() {
    let (root, home, bin) = project_with("baud", &[ch592f_chip()], &[0x11u8; 64]);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
            "--baud",
            "1000000",
        ],
    );
    assert_eq!(rc, 5, "{out}");
    assert_named(&json, "E9320", "backend-unsupported", "--baud 非 115200");
    assert_eq!(detail_str(&json, "missing"), "set-baud-reopen");
}

/// **按范围擦 ⇒ `E9320` + `missing = range-erase`**（协议里没有"从哪个扇区开始"），
/// 而且 `--dry-run` 也必须点名 —— 不能打印一个做不到的计划。
#[test]
fn erase_by_range_is_named_even_in_dry_run() {
    let (root, home, _bin) = project_with("erase", &[ch592f_chip()], &[0u8; 4]);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "erase",
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
            "--addr",
            "0x1000",
            "--dry-run",
        ],
    );
    assert_eq!(rc, 5, "{out}");
    assert_named(&json, "E9320", "backend-unsupported", "按范围擦");
    assert_eq!(detail_str(&json, "missing"), "range-erase");
}

/// **整片擦除**（不带 `--addr/--len`）在 dry-run 下给出计划（不打开串口）。
#[test]
fn erase_all_dry_run_gives_a_plan() {
    let (root, home, _bin) = project_with("eraseall", &[ch592f_chip()], &[0u8; 4]);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "erase",
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(rc, 0, "{out}");
    assert_eq!(json.get("ok").and_then(json_bool), Some(true), "{out}");
    assert!(result_str(&json, "plan").contains("ERASE A4"), "{out}");
}

/// **读 DataFlash**（只读能力）在 dry-run 下也给出计划；缺长度 ⇒ 用法错。
#[test]
fn read_data_flash_plan_and_missing_length() {
    let (root, home, _bin) = project_with("read", &[ch592f_chip()], &[0u8; 4]);
    let probe = probe_str();
    let (rc, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "read",
            "0",
            "32",
            "--probe",
            probe.as_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(rc, 0, "{out}");
    let plan = result_str(&json, "plan");
    assert!(plan.contains("DATA_READ AB"), "{plan}");
    assert!(plan.contains("DataFlash"), "要说清只读 DataFlash：{plan}");
}

/// **本后端零 host 工具依赖**：把 `PATH` 清空也得照跑（`E9301` 在这条路径上**不存在** ——
/// 与其编一个假依赖，不如把"不发外部命令"钉成断言）。
#[test]
fn the_backend_needs_no_host_tool_at_all() {
    let (root, home, bin) = project_with("notool", &[ch592f_chip()], &[0x11u8; 512]);
    let probe = probe_str();
    let out = Command::new(zl())
        .args([
            "probe",
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            &probe,
            "--port",
            NO_PORT,
            "--dry-run",
            "--format",
            "json",
        ])
        .env("ZL_HOME", &home)
        .env("PATH", "")
        .current_dir(&root)
        .output()
        .expect("运行 zl");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert_eq!(
        out.status.code(),
        Some(0),
        "PATH 清空后 dry-run 仍必须成功：{stdout}"
    );
    let v = zl_json::parse(&stdout).expect("合法 JSON");
    assert_eq!(v.bool_at("ok"), Some(true));
}

/// **`zl probe list` 里看得到这个探针**（内置包真的物化出来了），能力矩阵也对得上。
#[test]
fn the_probe_is_listed_with_its_capabilities() {
    let (root, home, _bin) = project_with("list", &[ch592f_chip()], &[0u8; 4]);
    let (rc, json, _) = run_json(&root, &home, &["probe", "list"]);
    assert_eq!(rc, 0);
    let probes = json
        .get("result")
        .and_then(|r| r.get("probes"))
        .and_then(json_arr)
        .expect("result.probes");
    let me = probes
        .iter()
        .find(|p| p.get("name").and_then(Json::as_str) == Some("zhul/wch-isp"))
        .unwrap_or_else(|| panic!("probe list 里没有 zhul/wch-isp：{probes:?}"));
    assert_eq!(
        me.get("backend").and_then(Json::as_str),
        Some("serial-bootloader")
    );
    let caps: Vec<&str> = me
        .get("capabilities")
        .and_then(json_arr)
        .unwrap()
        .iter()
        .filter_map(Json::as_str)
        .collect();
    assert_eq!(
        caps,
        vec!["erase", "flash", "read", "reset", "verify"],
        "能力矩阵要恰好是声明的那五个（多了就是静默扩权，少了就是漏声明）"
    );
}

// ───────────────────────── ③ 真端口只读握手 ─────────────────────────

/// **真端口上的只读握手**（不写 Flash）：有界重试的 `IDENTIFY` → `READ_CONFIG`（拿 UID/BTVER）。
///
/// 端口没给或不在时**如实跳过并打印原因**（不假装跑过）。跑通时把**原始收发字节**打出来 ——
/// 那是"协议真的通"的证据（也是汇报里"真端口原始收发字节"那一栏）。
#[test]
fn real_port_read_only_handshake() {
    use zl_probe::wch_isp;

    let Some(port) = real_port() else {
        eprintln!(
            "未验证：没有给 ZL_CH592_PORT（本机没有 CH592F 板子）⇒ 真端口只读握手**没跑**。\
             插上板子、按 README §1 进 BootLoader 之后：\
             ZL_CH592_PORT=/dev/tty.usbserial-XXXX cargo test -p zl --test ch592f_serial"
        );
        return;
    };
    // 端口是外部设备节点（tty）：只能判断"在不在"，没有可读回的内容 —— 它只是跳过闸门。
    // 真断言在下面（帧名只允许 identify / read-config，芯片 ID 与配置字都读回来核对）。
    let port_present = Path::new(&port).exists(); // 弱断言-可接受：外部端口在不在（跳过闸门）
    if !port_present {
        eprintln!("未验证：端口 {port} 不在（插上板子或改 ZL_CH592_PORT 再跑）");
        return;
    }
    let _guard = REAL_PORT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let link = match wch_isp::open_port(&port, wch_isp::DEFAULT_BAUD) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("未验证：打开 {port} 失败 —— {e:?}（谁在占着它？）");
            return;
        }
    };
    let mut isp = wch_isp::Isp::new(link);
    let id = isp
        .connect(Some((0x92, 0x22)))
        .expect("进下载模式并认芯片（PB22 接地 → 上电/复位 → 松开）");
    eprintln!(
        "chip_id = 0x{:02X}，device_type = 0x{:02X}",
        id.chip_id, id.device_type
    );
    let cfg = isp.read_config(wch_isp::CFG_MASK_ALL).expect("读配置");
    let uid = cfg.uid().unwrap_or_default();
    eprintln!(
        "UID = {}",
        uid.iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    eprintln!("配置字 = {}", cfg.words_hex());
    eprintln!("原始发包 = {}", isp.sent_hex());
    eprintln!("原始收包 = {}", isp.received_hex());
    // 只读：到目前为止的帧只可能是 identify / read-config
    let names: Vec<&str> = isp.frames().iter().map(|f| f.name.as_str()).collect();
    for n in &names {
        assert!(
            *n == "identify" || *n == "read-config",
            "只读握手阶段出现了别的动作：{names:?}"
        );
    }
    assert_eq!(id.device_type, 0x22, "CH59x 家族的 device_type 应为 0x22");
}
