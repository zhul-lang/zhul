//! **STC ISP 串口烧写后端**（`backend = "serial-bootloader"` + `protocol = "stc-isp"`）的命令面断言。
//!
//! 逐帧字节的断言在 `crates/zl-stc-isp/src/lib.rs`（假传输注入 + **按手册手算的固定向量**，
//! 协议层完全脱离硬件）；这里验的是 **CLI 这一层**：能力矩阵、`--dry-run` 真的没开串口、
//! 动手之前的顺序、点名报错与退出码、json/text 同源、`PATH` 清空也照跑（**零 host 工具**）。
//!
//! **真板未验证**：本机没有 STC8H8K64U 板、没有 USB-TTL 冷启动开关 ⇒「先 Download 再上电」
//! 「真串口握手」「真烧一个镜像」都**没有在真机上跑过**（报告 `verifiedOnHardware = false`）。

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
    workspace_root().join("packages/probe/zhul/stc-isp")
}

/// 真实的 `stc/stc8h8k64u` 芯片包（带 `[boot.stc-isp]`）。
fn stc_chip() -> PathBuf {
    workspace_root().join("packages/chip/stc/stc8h8k64u")
}

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/stc-isp-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    root
}

fn probe_str() -> String {
    probe_dir().to_str().unwrap().to_string()
}

/// 这个路径上的串口设备**不可能存在**（测试要在任何机器上稳定复现"打不开"）。
const NO_PORT: &str = "/dev/cu.zl-no-such-port";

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
            "[package]\nname = \"acme/stc-isp-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"STC ISP 串口下载断言\"\nlicense = \"MIT OR Apache-2.0\"\n\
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

/// 造一个**临时芯片包**：故意不给 `[boot.stc-isp]`。
fn temp_chip_without_boot(tag: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/stc-isp-chip-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("chip.toml"),
        "[chip]\nname = \"acme/noboot\"\ntarget = \"stc/mcs51\"\ncpu = \"mcs51\"\n\
         flash_origin = 0x0000\nflash_len = 65536\nram_origin = 0x0000\nram_len = 256\n\n\
         [pin.p1_0]\nport = \"1\"\nbit = 0\ncaps = [\"Gpio.Output\"]\n",
    )
    .unwrap();
    dir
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
        .unwrap_or("(没有 detail)")
}

fn result_int(json: &Json, key: &str) -> i64 {
    json.get("result")
        .and_then(|r| r.int_at(key))
        .unwrap_or_else(|| panic!("result.{key} 不是整数：{json:?}"))
}

fn result_str<'a>(json: &'a Json, key: &str) -> &'a str {
    json.get("result")
        .and_then(|r| r.str_at(key))
        .unwrap_or_else(|| panic!("result.{key} 不是字符串：{json:?}"))
}

/// `--dry-run`：计划里的端口/波特率/页大小/地址**全部来自芯片包**，且真没开串口。
#[test]
fn dry_run_plan_comes_from_the_chip_package() {
    let (root, home, _bin) = project_with("dry", &[stc_chip()], &[2, 0, 0x80, 0xFE]);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            "app.bin",
            "--probe",
            &probe_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(code, 0, "dry-run 必须成功：{out}\n{json:?}");
    assert_eq!(result_str(&json, "protocol"), "stc-isp");
    assert_eq!(result_str(&json, "frame"), "8E1");
    assert_eq!(result_str(&json, "port"), NO_PORT);
    assert_eq!(result_int(&json, "baud"), 115_200);
    assert_eq!(result_int(&json, "handshakeBaud"), 2_400);
    assert_eq!(result_int(&json, "pageSize"), 128);
    assert_eq!(result_int(&json, "flashLen"), 65_536);
    assert_eq!(result_int(&json, "bytes"), 4);
    assert_eq!(result_str(&json, "reload"), "0xFFCC");
    assert_eq!(result_str(&json, "addr"), "0x00000000");
    let plan = result_str(&json, "plan");
    assert!(plan.contains("P3.0"), "计划里要写芯片包的 RX 引脚：{plan}");
    assert!(plan.contains("P3.1"), "计划里要写芯片包的 TX 引脚：{plan}");
    assert!(plan.contains("握手 2400"), "计划里要写握手波特率：{plan}");
    // `--dry-run` 连串口都不打开 ⇒ present 必须是 false（不假装探针在）。
    assert_eq!(
        json.get("probe").and_then(|p| p.bool_at("present")),
        Some(false),
        "dry-run 不许打开串口：{json:?}"
    );
}

/// **计划数字真的来自芯片包**：换一份 `[boot.stc-isp]`（64 B 写块 / 57600）计划就跟着变。
///
/// 这条是对"不许硬编码"的可执行证据：`reload = 65536 − (24000000/57600 + 2)/4 = 0xFF98`。
#[test]
fn plan_numbers_track_the_chip_package_not_hardcoded() {
    let chip = workspace_root().join("target/zl-e2e/stc-isp-chip-custom");
    let _ = std::fs::remove_dir_all(&chip);
    std::fs::create_dir_all(&chip).unwrap();
    std::fs::write(
        chip.join("chip.toml"),
        "[chip]\nname = \"acme/stc-custom\"\ntarget = \"stc/mcs51\"\ncpu = \"mcs51\"\n\
         flash_origin = 0x0000\nflash_len = 65536\nram_origin = 0x0000\nram_len = 256\n\n\
         [pin.p1_0]\nport = \"1\"\nbit = 0\ncaps = [\"Gpio.Output\"]\n\n\
         [boot.stc-isp]\npage_size = 64\nhandshake_baud = 2400\nbaud = 57600\n\
         isp_clock_hz = 24000000\nflash_origin = 0x0000\nserial_tx = \"P3.1\"\nserial_rx = \"P3.0\"\n\
         activation = \"先 Download 再上电\"\nsource = \"夹具：只为证明计划来自芯片包\"\n",
    )
    .unwrap();
    let (root, home, _bin) = project_with("custom", &[chip], &[0u8; 100]);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            "app.bin",
            "--probe",
            &probe_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(code, 0, "{out}\n{json:?}");
    assert_eq!(result_int(&json, "pageSize"), 64);
    assert_eq!(result_int(&json, "baud"), 57_600);
    assert_eq!(result_int(&json, "chunks"), 2);
    assert_eq!(result_str(&json, "reload"), "0xFF98");
    assert!(
        result_str(&json, "plan").contains("每块 ≤64 B"),
        "计划要跟着芯片包的页面大小走：{}",
        result_str(&json, "plan")
    );
}

/// 没有 `--port`：用法错 `E9309`（先校验命令面，再去碰硬件）。
#[test]
fn missing_port_is_usage_error_e9309() {
    let (root, home, _bin) = project_with("noport", &[stc_chip()], &[0]);
    let (code, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            "app.bin",
            "--probe",
            &probe_str(),
            "--dry-run",
        ],
    );
    assert_eq!(code, 2, "用法错退出码 2");
    assert_eq!(code_of(&json), "E9309");
    assert_eq!(kind_of(&json), "usage");
}

/// 串口不存在：`E9321` / `hardware-absent`，提示里带**这颗芯片**的进法与引脚。
#[test]
fn absent_port_names_hardware_absent_and_chip_entry_steps() {
    let (root, home, _bin) = project_with("noport2", &[stc_chip()], &[0]);
    let (code, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            "app.bin",
            "--probe",
            &probe_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(code, 3, "探针不在退出码 3");
    assert_eq!(code_of(&json), "E9321");
    assert_eq!(kind_of(&json), "hardware-absent");
    let notes = json
        .get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.get("notes"))
        .map(|n| format!("{n:?}"))
        .unwrap_or_default();
    assert!(
        notes.contains("P3.0") && notes.contains("P3.1"),
        "提示里要有芯片包的串口引脚：{notes}"
    );
    assert!(
        notes.contains("Download"),
        "提示里要有『先 Download 再上电』的进法：{notes}"
    );
}

/// 芯片包没有 `[boot.stc-isp]`：`E9320` + `missing = boot.stc-isp`，**不套用别的型号**。
#[test]
fn chip_without_boot_facts_is_named_not_defaulted() {
    let chip = temp_chip_without_boot("noboot");
    let (root, home, _bin) = project_with("noboot", &[chip], &[0]);
    let (code, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            "app.bin",
            "--probe",
            &probe_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(code, 5, "缺事实是后端不支持，退出码 5");
    assert_eq!(code_of(&json), "E9320");
    assert_eq!(kind_of(&json), "backend-unsupported");
    assert_eq!(detail_str(&json, "missing"), "boot.stc-isp");
}

/// 产物越过 Flash 末尾：`E9304`（范围检查**不跳过**，即使只是 dry-run）。
#[test]
fn artifact_outside_flash_is_e9304() {
    let (root, home, bin) = project_with("range", &[stc_chip()], &[0]);
    // 64 KiB Flash：从 0 起写 65537 字节必然越界（写成稀疏文件不占空间）。
    let f = std::fs::File::create(&bin).unwrap();
    f.set_len(65_537).unwrap();
    drop(f);
    let (code, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "flash",
            "app.bin",
            "--probe",
            &probe_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(code, 1);
    assert_eq!(code_of(&json), "E9304");
    assert_eq!(kind_of(&json), "artifact-outside-flash");
}

/// 能力矩阵：STC ISP 没有 `verify`（没有读 Flash 的命令）⇒ `E9308`，不静默换动作。
#[test]
fn verify_is_not_a_capability_e9308() {
    let (root, home, _bin) = project_with("verify", &[stc_chip()], &[0]);
    let (code, json, _) = run_json(
        &root,
        &home,
        &[
            "probe",
            "verify",
            "app.bin",
            "--probe",
            &probe_str(),
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(code, 5);
    assert_eq!(code_of(&json), "E9308");
    assert_eq!(kind_of(&json), "capability-not-supported");
}

/// `PATH` 清空也照跑（**零 host 工具**：不调用 STC-ISP / sdcc / 任何命令）。
#[test]
fn dry_run_works_with_empty_path() {
    let (root, home, _bin) = project_with("nopath", &[stc_chip()], &[1, 2, 3]);
    let out = Command::new(zl())
        .args([
            "probe",
            "flash",
            "app.bin",
            "--probe",
            &probe_str(),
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
    assert!(out.status.success(), "PATH 清空也必须成功：{stdout}");
    let json = zl_json::parse(&stdout).unwrap();
    assert_eq!(result_int(&json, "bytes"), 3);
}

/// text 与 json 同源：text 里也有同一句"将执行"。
#[test]
fn text_output_carries_the_same_plan() {
    let (root, home, _bin) = project_with("text", &[stc_chip()], &[1, 2, 3]);
    let (code, out) = run_text(
        &root,
        &home,
        &[
            "probe",
            "flash",
            "app.bin",
            "--probe",
            &probe_str(),
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("将执行："), "{out}");
    assert!(out.contains("8E1"), "{out}");
    assert!(out.contains("22 写唯一一块"), "{out}");
}
