//! **GD32VF103 的串口引导探针**（`zhul/gd32vf103-usart`）在 CLI 这一层的断言。
//!
//! 逐帧字节的断言在 `crates/zl-probe-core/src/serial_bootloader.rs`（假传输注入，协议层脱离
//! 硬件；其中 `enter_skips_identify_commands_the_device_does_not_declare` 就是 GD 那种
//! **命令表里没有 0x01/0x02** 的引导程序）。这里验的是 **CLI 与包配置这一层**：
//!
//! * 探针包的能力矩阵与后端取值（复用 `serial-bootloader` + `an3155`，不新造协议）；
//! * `--dry-run` 真的从**芯片包** `[boot.uart]` 读型号事实（USART0 / PA9 / PA10 / 8E1），
//!   而且**不开串口**；
//! * 动手之前的顺序与点名错误（`E9309` / `E9320` / `E9304` / `E9321`）。
//!
//! **真板用例在 `ZL_GD32VF103_PORT` 没给时如实跳过并打印原因**（不假装跑过）：
//! 进引导要手动把 BOOT0 拉高后复位（GD32VF103 User Manual Rev1.5 §1.4 Table 1-3 p.29），
//! 软件做不到这一步 —— 步骤写在 `packages/probe/zhul/gd32vf103-usart/README.md` 与
//! `tools/gd32vf103-enter-boot.py` 的提示里。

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

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/gd32vf103-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 跑一次 `zl`（`--format json` 追加在末尾），返回（退出码, JSON, stdout+stderr）。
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

/// 这个路径上的串口设备**不可能存在**（测试要在任何机器上稳定复现"打不开"）。
const NO_PORT: &str = "/dev/cu.zl-no-such-port";

/// GD32VF103CBT6 的真实芯片包（带 `[boot.uart]` 引导条件）。
fn gd32_chip() -> PathBuf {
    workspace_root().join("packages/chip/gigadevice/gd32vf103cbt6")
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

/// 造一个工程：`[dependencies]` 指向某个芯片包目录，并放一个 bin 产物。
fn project(tag: &str, chip_dir: &Path, bin_len: usize) -> (PathBuf, PathBuf, PathBuf) {
    let root = fresh(tag);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/gd32vf103-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"GD32VF103 串口引导断言\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\"{}\" = {{ path = \"{}\" }}\n",
            package_name(chip_dir).unwrap_or_else(|| "acme/chip".to_string()),
            chip_dir.display()
        ),
    )
    .unwrap();
    std::fs::write(root.join("src/main.zl"), "state S = { n: u16 = 0 }\n").unwrap();
    let bin = root.join("app.bin");
    std::fs::write(&bin, vec![0xAAu8; bin_len]).unwrap();
    let home = root.join("home");
    (root, home, bin)
}

/// 造一个临时芯片包（用来验"拿不到事实就点名"的两条路）。
fn temp_chip(tag: &str, extra: &str) -> PathBuf {
    let dir = fresh(&format!("chip-{tag}")).join("chip");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("chip.toml"),
        format!(
            "[chip]\nname = \"acme/{tag}\"\ntarget = \"zhul/rv32imac\"\ncpu = \"rv32imac\"\n\
             flash_origin = 0x08000000\n{extra}ram_origin = 0x20000000\nram_len = 32768\n\n\
             [pin.pa9]\nport = \"A\"\nbit = 9\ncaps = [\"Gpio.Output\"]\n"
        ),
    )
    .unwrap();
    dir
}

fn code_of(json: &Json) -> &str {
    json.get("error")
        .and_then(|e| e.str_at("code"))
        .unwrap_or("(没有 error)")
}

fn detail_of<'a>(json: &'a Json, key: &str) -> &'a str {
    json.get("error")
        .and_then(|e| e.get("detail"))
        .and_then(|d| d.str_at(key))
        .unwrap_or("(没有该字段)")
}

/// 我们这颗芯片包的 `[boot.uart]` 里写的是 GD32VF103 的**官方事实**，不是套用 STM32 的。
const GD32_FACTS: &[(&str, &str)] = &[
    ("peripheral", "USART0"),
    ("txPin", "PA9"),
    ("rxPin", "PA10"),
    ("frame", "8E1"),
];

/// `zl probe list`：这个包是**内置**的，后端复用 `serial-bootloader`，能力是那六个。
#[test]
fn list_reports_the_gd32_probe_and_its_matrix() {
    let dir = fresh("list");
    let home = dir.join("home");
    let (code, json, out) = run_json(&dir, &home, &["probe", "list"]);
    assert_eq!(code, 0, "{out}");
    let entry = json
        .get("result")
        .and_then(|r| r.arr_at("probes"))
        .and_then(|ps| {
            ps.iter()
                .find(|p| p.str_at("name") == Some("zhul/gd32vf103-usart"))
        })
        .unwrap_or_else(|| panic!("探针 zhul/gd32vf103-usart 不在列表里：{out}"));
    assert_eq!(
        entry.str_at("backend"),
        Some("serial-bootloader"),
        "后端应复用串口引导（不新造后端）：{out}"
    );
    let caps: Vec<&str> = entry
        .arr_at("capabilities")
        .expect("能力矩阵")
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    for want in ["flash", "verify", "reset", "erase", "read", "write"] {
        assert!(caps.contains(&want), "应支持 {want}：{caps:?}");
    }
    for absent in ["halt", "run", "step", "regs", "bp", "debug"] {
        assert!(
            !caps.contains(&absent),
            "ROM 引导没有 {absent}：不许声明（问到就 E9308）：{caps:?}"
        );
    }
    // 没给 `--port` 时 `present` 一律 false（spec/probes.md §6.3），serial 为 null
    assert_eq!(entry.bool_at("present"), Some(false), "{out}");
    assert_eq!(entry.get("serial"), Some(&Json::Null), "{out}");
}

/// `--dry-run`：型号事实**从芯片包 `[boot.uart]` 读**（USART0 / PA9 / PA10 / 8E1），
/// 产物地址来自 `flash_origin`，而且**真的不开串口**（`--port` 指向一个不存在的设备也成功）。
#[test]
fn dry_run_uses_the_chip_packages_boot_facts() {
    let (root, home, bin) = project("dry", &gd32_chip(), 512);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/gd32vf103-usart",
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(code, 0, "dry-run 不该因为没硬件而失败：{out}");
    let r = json.get("result").expect("result");
    assert_eq!(r.bool_at("dryRun"), Some(true), "{out}");
    for (key, want) in GD32_FACTS {
        assert_eq!(
            r.str_at(key),
            Some(*want),
            "dry-run 的 result.{key} 应来自芯片包 [boot.uart]（GD32VF103 的事实）：{out}"
        );
    }
    assert_eq!(r.int_at("baud"), Some(115_200), "缺省波特率：{out}");
    let source = r.str_at("chipFactsSource").unwrap_or("");
    for want in ["GD32VF103 User Manual Rev1.5", "AN027", "缺口"] {
        assert!(
            source.contains(want),
            "出处里应点名 `{want}`（带页码与缺口说明）：{source}"
        );
    }
    let plan = r.str_at("plan").unwrap_or("");
    for want in ["0x08000000", "31 CE", "512"] {
        assert!(plan.contains(want), "计划里应有 `{want}`：{plan}");
    }
    assert!(
        json.get("target").and_then(|t| t.str_at("chip")) == Some("gigadevice/gd32vf103cbt6"),
        "芯片包要认出来：{out}"
    );
    // dry-run 没有真跑的痕迹
    assert!(r.get("frames").is_none(), "dry-run 不该有帧账：{out}");
    assert!(
        r.get("sentBytes").is_none(),
        "dry-run 不该有 sentBytes：{out}"
    );
}

/// 缺 `--port` 是**用法错** `E9309`（退出码 2），不是"硬件不在"。
#[test]
fn missing_port_is_a_usage_error() {
    let (root, home, bin) = project("noport", &gd32_chip(), 64);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/gd32vf103-usart",
        ],
    );
    assert_eq!(code, 2, "{out}");
    assert_eq!(code_of(&json), "E9309", "{out}");
    assert!(out.contains("--port"), "要点名缺的是 --port：{out}");
}

/// 芯片包**没有 `[boot.uart]`** ⇒ 点名 `E9320` + `missing = boot.uart`（不套用 STM32 的引脚）。
#[test]
fn missing_boot_facts_are_pointed_out_by_name() {
    let chip = temp_chip("noboot", "flash_len = 131072\n");
    let (root, home, bin) = project("noboot", &chip, 64);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/gd32vf103-usart",
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(
        code, 5,
        "后端不为这个型号做这个动作应是 5（不是硬件不在的 3）：{out}"
    );
    assert_eq!(code_of(&json), "E9320", "{out}");
    assert_eq!(detail_of(&json, "missing"), "boot.uart", "{out}");
    assert_eq!(detail_of(&json, "chip"), "acme/noboot", "{out}");
    assert!(
        out.contains("AN2606"),
        "要点出事实来源（ST AN2606 的每型号事实）：{out}"
    );
    assert!(
        json.arr_at("steps").map(|a| a.is_empty()).unwrap_or(false),
        "动手之前就停了：steps 应为空：{out}"
    );
}

/// 芯片包没有 Flash 范围 ⇒ `E9304`（串口引导**不跳过**范围检查，退出码 1）。
#[test]
fn unknown_flash_range_is_pointed_out() {
    let chip = temp_chip(
        "norange",
        "[boot.uart]\nperipheral = \"USART0\"\nrx_pin = \"PA10\"\ntx_pin = \"PA9\"\n\
         activation = \"BOOT0=1, BOOT1=0\"\nframe = \"8E1\"\nsource = \"acme 手册\"\n",
    );
    let (root, home, bin) = project("norange", &chip, 64);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/gd32vf103-usart",
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(code, 1, "{out}");
    assert_eq!(code_of(&json), "E9304", "{out}");
    assert!(out.contains("flash_origin"), "要点名缺的是范围：{out}");
}

/// 串口打不开 ⇒ `E9321`（`hardware-absent`，退出码 3），`steps[]` 里留下失败那一步。
#[test]
fn port_that_cannot_be_opened_is_hardware_absent() {
    let (root, home, bin) = project("noport_open", &gd32_chip(), 64);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/gd32vf103-usart",
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(code, 3, "{out}");
    assert_eq!(code_of(&json), "E9321", "{out}");
    assert_eq!(detail_of(&json, "port"), NO_PORT, "{out}");
    let failed: Vec<&str> = json
        .arr_at("steps")
        .map(|a| {
            a.iter()
                .filter(|s| s.bool_at("ok") == Some(false))
                .filter_map(|s| s.str_at("step"))
                .collect()
        })
        .unwrap_or_default();
    assert_eq!(failed, vec!["open-port"], "失败的那一步要留在流水里：{out}");
}

/// 真板端口：用 `ZL_GD32VF103_PORT` 给（用户把 BOOT0 拉高并复位之后设它）。
fn real_port() -> Option<String> {
    std::env::var("ZL_GD32VF103_PORT").ok()
}

/// 真端口同一时刻只让一条测试用。
static REAL_PORT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// **真板用例（只读）**：握手 + `Get` + `Read Memory` 读回 16 字节。
///
/// 没设 `ZL_GD32VF103_PORT` 就**跳过并打印原因** —— 进引导要人手拉 BOOT0，
/// CI 与没插板子的机器上这条路径不该红。
#[test]
fn real_board_handshake_is_read_only_and_gated_by_env() {
    let Some(port) = real_port() else {
        println!(
            "未设置 ZL_GD32VF103_PORT，跳过真板用例：进引导要手动把 BOOT0 拉高后复位\
             （GD32VF103 User Manual Rev1.5 §1.4 Table 1-3 p.29；步骤见 tools/gd32vf103-enter-boot.py）"
        );
        return;
    };
    let _guard = REAL_PORT_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let (root, home, _bin) = project("real", &gd32_chip(), 16);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "read",
            "--probe",
            "zhul/gd32vf103-usart",
            "--port",
            &port,
            "--addr",
            "0x08000000",
            "--len",
            "16",
        ],
    );
    assert_eq!(code, 0, "真板读回应成功（芯片在引导里吗？）：{out}");
    let r = json.get("result").expect("result");
    let frames: Vec<&str> = r
        .arr_at("frames")
        .map(|a| a.iter().filter_map(|f| f.as_str()).collect())
        .unwrap_or_default();
    assert!(
        frames.contains(&"sync: 7F"),
        "帧账里应有同步帧（原始字节）：{frames:?}"
    );
    assert!(
        r.int_at("sentBytes").unwrap_or(0) > 0,
        "真板确实发过字节（同步帧 + Get 至少 3 个）：{out}"
    );
    println!("真板原始帧账：{frames:?}");
    println!(
        "真板发了 {} 字节、收了 {} 字节；原始 JSON：{out}",
        r.int_at("sentBytes").unwrap_or(0),
        r.int_at("receivedBytes").unwrap_or(0)
    );
}
