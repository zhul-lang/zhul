//! **串口引导后端**（`backend = "serial-bootloader"`，STM32 AN3155）的命令面断言。
//!
//! 逐帧字节的断言在 `crates/zl-probe/src/serial_bootloader.rs`（假传输注入，协议层脱离硬件）；
//! 这里验的是 **CLI 这一层**：能力矩阵、`present` 判定、**动手前的顺序**（`--port` → 芯片事实 →
//! Flash 范围 → 才开串口）、点名错误与退出码、`--dry-run` 真的没开串口。
//!
//! 真板（USB-TTL + BOOT0=1）**未验证：缺 USB-TTL** —— 见 `tools/probe-serial-check.sh`
//! 与 `packages/probe/zhul/stm32-an3155/README.md`。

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
    let root = workspace_root().join(format!("target/zl-e2e/serial-{tag}"));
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

/// 造一个工程：`[dependencies]` 指向某个芯片包目录，并放一个 bin 产物。
fn project(tag: &str, chip_dir: &Path, bin_len: usize) -> (PathBuf, PathBuf, PathBuf) {
    let root = fresh(tag);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/serial\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"串口引导断言\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"{}\" = {{ path = \"{}\" }}\n",
            chip_name(chip_dir).as_deref().unwrap_or("acme/chip"),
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

/// 芯片包的 `[chip] name`（读不出就 None）。
fn chip_name(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("chip.toml")).ok()?;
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

/// 造一个临时芯片包（用来验"拿不到事实就点名"的两条路）。
///
/// **标签必须与 `project` 的标签不同**：`project` 会清空 `serial-<标签>` 目录，
/// 用同一个标签就把刚造好的芯片包一起删了（那样测的就成了"没有芯片包"）。
fn temp_chip(tag: &str, extra: &str) -> PathBuf {
    let dir = fresh(tag).join("chip");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("chip.toml"),
        format!(
            "[chip]\nname = \"acme/{tag}\"\ntarget = \"thumbv7m-none-eabi\"\ncpu = \"cortex-m3\"\n\
             flash_origin = 0x08000000\n{extra}ram_origin = 0x20000000\nram_len = 20480\n\n\
             [pin.pa0]\nport = \"A\"\nbit = 0\ncaps = [\"Gpio.Output\"]\n"
        ),
    )
    .unwrap();
    dir
}

/// F103 的真实芯片包（带 `[boot.uart]` 引导条件）。
fn f103_chip() -> PathBuf {
    workspace_root().join("packages/chip/st/stm32f103c8t6")
}

/// `result.probes[]` 里某个探针。
fn probe_entry(json: &Json, name: &str) -> Json {
    json.get("result")
        .and_then(|r| r.arr_at("probes"))
        .unwrap_or_else(|| panic!("result.probes 必须是数组：{json:?}"))
        .iter()
        .find(|p| p.str_at("name") == Some(name))
        .cloned()
        .unwrap_or_else(|| panic!("探针 {name} 不在列表里：{json:?}"))
}

/// `zl probe list`：串口引导是**内置包**，后端/能力矩阵/`present` 都按契约给。
#[test]
fn list_reports_the_serial_probe_and_its_matrix() {
    let dir = fresh("list");
    let home = dir.join("home");
    let (code, json, out) = run_json(&dir, &home, &["probe", "list"]);
    assert_eq!(code, 0, "{out}");
    let p = probe_entry(&json, "zhul/stm32-an3155");
    assert_eq!(p.str_at("backend"), Some("serial-bootloader"), "{out}");
    let caps: Vec<&str> = p
        .arr_at("capabilities")
        .expect("能力矩阵")
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    for want in ["flash", "verify", "reset", "erase", "read", "write"] {
        assert!(caps.contains(&want), "串口引导应支持 {want}：{caps:?}");
    }
    for absent in ["halt", "run", "step", "regs", "bp", "debug"] {
        assert!(
            !caps.contains(&absent),
            "ROM 引导没有 `{absent}`：不许声明（应点名 E9308）：{caps:?}"
        );
    }
    // `present`：没给 `--port` 就是 `false`（判定口径 spec/probes.md §6.3），且 serial 为 null
    assert_eq!(
        p.bool_at("present"),
        Some(false),
        "没给 --port 时不在：{out}"
    );
    assert_eq!(
        p.get("serial"),
        Some(&Json::Null),
        "串口设备没有序列号：{out}"
    );
    // 候选串口列表要在（`--port` 要指一个）；拿不到就是空表，不猜
    assert!(
        json.get("result")
            .and_then(|r| r.arr_at("serialPorts"))
            .is_some(),
        "应给出 result.serialPorts（可为空表）：{out}"
    );
}

/// ROM 引导没有调试通道：要 `regs` 必须**点名**能力缺失（并列出它有什么）。
#[test]
fn debug_capabilities_are_pointed_out_as_absent() {
    let dir = fresh("nocaps");
    let home = dir.join("home");
    let (code, json, out) = run_json(
        &dir,
        &home,
        &["probe", "regs", "--probe", "zhul/stm32-an3155"],
    );
    assert_eq!(code, 5, "能力不支持应是 5：{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9308"), "{out}");
    let d = e.get("detail").expect("detail");
    assert_eq!(d.str_at("kind"), Some("capability-not-supported"));
    assert_eq!(d.str_at("want"), Some("regs"));
    let have: Vec<&str> = d
        .arr_at("have")
        .expect("detail.have")
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    assert!(have.contains(&"flash"), "要列出它有什么：{have:?}");
    assert!(!have.contains(&"regs"), "{have:?}");
}

/// 不给 `--port` 是**用法错误**（`E9309`，退出码 2）：串口引导没有"默认串口"这种东西。
#[test]
fn missing_port_is_a_usage_error() {
    let (root, home, bin) = project("noport", &f103_chip(), 512);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/stm32-an3155",
        ],
    );
    assert_eq!(code, 2, "用法错应是 2：{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9309"), "{out}");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("kind")),
        Some("usage"),
        "{out}"
    );
}

/// **Flash 范围检查先于开串口**：产物越界时报 `E9304`（而不是"串口打不开"）——
/// 这就是"串口这边显式报 E9304、不跳过范围检查"的可执行证据。
#[test]
fn flash_range_is_checked_before_the_port_is_opened() {
    let (root, home, bin) = project("range", &f103_chip(), 70 * 1024);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            NO_PORT,
            "--addr",
            "0x08000000",
            "--dry-run",
        ],
    );
    assert_eq!(code, 1, "越界应是退出码 1：{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9304"), "{out}");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("kind")),
        Some("artifact-outside-flash"),
        "{out}"
    );
    // 用的是芯片包的真实容量（64 KB ⇒ 末地址 0x08010000），不是默认值
    let d = e.get("detail").expect("detail");
    assert_eq!(d.str_at("origin"), Some("0x08000000"), "{out}");
    assert_eq!(d.str_at("end"), Some("0x08010000"), "{out}");
    assert_eq!(d.str_at("len"), Some("71680 B"), "{out}");
    // 而且**没有开过串口**（没有 open-port 这一步）
    assert!(
        !out.contains("open-port"),
        "范围检查失败之前不许去开串口：{out}"
    );
}

/// 芯片包**没有 Flash 范围**（`flash_len = 0`）时也要报 `E9304`：不跳过、不猜容量。
#[test]
fn unknown_flash_range_is_pointed_out_instead_of_skipped() {
    let chip = temp_chip(
        "chip-norange",
        "flash_len = 0\n\n[boot.uart]\nperipheral = \"USART9\"\nrx_pin = \"PB0\"\ntx_pin = \"PB1\"\n\
         activation = \"BOOT0=1\"\nframe = \"8E1\"\nbaud_min = 1200\nbaud_max = 115200\n\
         source = \"测试用假事实\"\n",
    );
    let (root, home, bin) = project("norange", &chip, 512);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(code, 1, "{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9304"), "{out}");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("kind")),
        Some("artifact-outside-flash"),
        "{out}"
    );
    assert!(out.contains("不跳过"), "要说清为什么：{out}");
}

/// 芯片包**没有 `[boot.uart]`**（拿不到该型号的引导条件）⇒ 点名 `E9320`
/// 并说明缺什么 —— **绝不套用别的型号**（这正是"每型号事实"那条规矩）。
#[test]
fn missing_boot_facts_are_pointed_out_by_name() {
    let chip = temp_chip("chip-noboot", "flash_len = 65536\n");
    let (root, home, bin) = project("noboot", &chip, 512);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(code, 5, "后端不为这个型号做这个动作应是 5：{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9320"), "{out}");
    let d = e.get("detail").expect("detail");
    assert_eq!(d.str_at("kind"), Some("backend-unsupported"), "{out}");
    assert_eq!(d.str_at("missing"), Some("boot.uart"), "{out}");
    assert_eq!(d.str_at("chip"), Some("acme/chip-noboot"), "{out}");
    assert!(out.contains("AN2606"), "要点出事实来源：{out}");
}

/// 串口打不开 ⇒ `E9321` + `hardware-absent`（退出码 3），且**断在哪一步**看得见。
#[test]
fn port_that_cannot_be_opened_is_hardware_absent() {
    let (root, home, bin) = project("absent", &f103_chip(), 512);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(code, 3, "串口不在应是退出码 3：{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9321"), "{out}");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("kind")),
        Some("hardware-absent"),
        "{out}"
    );
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("port")),
        Some(NO_PORT),
        "{out}"
    );
    assert_eq!(
        json.get("probe").and_then(|p| p.bool_at("present")),
        Some(false),
        "打不开就是不在：{out}"
    );
    // 断了的那一步留在流水里（`spec/probes.md` §8：不假装什么都没发生）
    let steps: Vec<(&str, bool)> = json
        .arr_at("steps")
        .expect("steps")
        .iter()
        .filter_map(|s| {
            s.str_at("step")
                .map(|n| (n, s.bool_at("ok").unwrap_or(true)))
        })
        .collect();
    assert!(
        steps.contains(&("open-port", false)),
        "应记下失败的那一步：{steps:?}"
    );
}

/// `erase --addr/--len`（按页擦）要**页号**，而页大小是数据手册事实、芯片包没有 ⇒ 点名 `E9320`。
#[test]
fn erase_with_a_range_is_pointed_out_as_unsupported() {
    let (root, home, _bin) = project("erase-range", &f103_chip(), 512);
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "probe",
            "erase",
            "--addr",
            "0x08000000",
            "--len",
            "0x400",
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            NO_PORT,
        ],
    );
    assert_eq!(code, 5, "{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9320"), "{out}");
    let d = e.get("detail").expect("detail");
    assert_eq!(d.str_at("kind"), Some("backend-unsupported"), "{out}");
    assert_eq!(d.str_at("missing"), Some("flash_page_len"), "{out}");
    assert!(out.contains("不猜"), "要说清为什么不猜页大小：{out}");
}

/// `--dry-run` 把**将要发的帧**写进计划，而且**连串口都不开**（同一台机器、同一条命令，
/// 差别只有 `--dry-run`：一个成功、一个必须报"串口不在"）。
#[test]
fn dry_run_plans_the_frames_and_does_not_open_the_port() {
    let (root, home, bin) = project("dry", &f103_chip(), 512);
    let base = [
        "flash",
        bin.to_str().unwrap(),
        "--probe",
        "zhul/stm32-an3155",
        "--port",
        NO_PORT,
    ];
    let mut dry = base.to_vec();
    dry.push("--dry-run");
    let (code, json, out) = run_json(&root, &home, &dry);
    assert_eq!(code, 0, "dry-run 不该因为没硬件而失败：{out}");
    let r = json.get("result").expect("result");
    assert_eq!(r.bool_at("dryRun"), Some(true), "{out}");
    assert_eq!(r.str_at("protocol"), Some("AN3155"), "{out}");
    assert_eq!(r.str_at("peripheral"), Some("USART1"), "{out}");
    assert_eq!(r.str_at("txPin"), Some("PA9"), "{out}");
    assert_eq!(r.str_at("rxPin"), Some("PA10"), "{out}");
    assert_eq!(r.str_at("frame"), Some("8E1"), "{out}");
    assert_eq!(r.int_at("baud"), Some(115_200), "{out}");
    let plan = r.str_at("plan").unwrap_or("");
    for want in [
        "同步 7F",
        "Get 00 FF",
        "Get ID 02 FD",
        "31 CE",
        "0x08000000",
    ] {
        assert!(plan.contains(want), "计划里应有 `{want}`：{plan}");
    }
    // dry-run **没有**真跑的痕迹（没有帧账、没有发出去的字节数）
    assert!(r.get("frames").is_none(), "dry-run 不该有帧账：{out}");
    assert!(
        r.get("sentBytes").is_none(),
        "dry-run 不该有 sentBytes：{out}"
    );

    // 去掉 --dry-run：必须报"串口不在"（差别就是「没动手」）
    let (code2, json2, out2) = run_json(&root, &home, &base);
    assert_eq!(code2, 3, "{out2}");
    assert_eq!(
        json2.get("error").and_then(|e| e.str_at("code")),
        Some("E9321"),
        "{out2}"
    );
    assert_ne!(code, code2, "dry-run 成功、真跑必须失败");
}

/// 串口引导是 ROM **按字节**写：只吃 `.bin`（elf/hex 由构建侧产出 bin）。
#[test]
fn only_bin_artifacts_are_accepted() {
    let (root, home, _bin) = project("artifact", &f103_chip(), 512);
    let elf = workspace_root().join("wokwi/stm32f103c8-bluepill/fw/app.elf");
    std::fs::read(&elf).unwrap_or_else(|e| panic!("读夹具 {}：{e}", elf.display()));
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            elf.to_str().unwrap(),
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            NO_PORT,
            "--dry-run",
        ],
    );
    assert_eq!(code, 1, "产物格式不符应是 1：{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9303"), "{out}");
    let d = e.get("detail").expect("detail");
    assert_eq!(d.str_at("want"), Some("bin"), "{out}");
    assert_eq!(d.str_at("got"), Some("elf"), "{out}");
}

/// `--baud`：AN3155 §2（p.6）的实测范围是 1200…115200 —— 超范围是**用法错误** `E9309`，
/// 范围内的档（9600）要真的进计划。
#[test]
fn baud_is_checked_against_the_an3155_range() {
    let (root, home, bin) = project("baud", &f103_chip(), 512);
    let (code, _json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            NO_PORT,
            "--baud",
            "500000",
            "--dry-run",
        ],
    );
    assert_eq!(code, 2, "超出波特率范围是用法错：{out}");
    assert!(out.contains("E9309"), "{out}");
    assert!(
        out.contains("超出 AN3155 §2（p.6）的实测范围 1200..115200"),
        "要点出实测上下限与来源：{out}"
    );

    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            bin.to_str().unwrap(),
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            NO_PORT,
            "--baud",
            "9600",
            "--dry-run",
        ],
    );
    assert_eq!(code, 0, "9600 在范围内，dry-run 应成功：{out}");
    let r = json.get("result").expect("result");
    assert_eq!(r.int_at("baud"), Some(9600), "{out}");
    assert!(
        r.str_at("plan").unwrap_or("").contains("9600 8E1"),
        "计划里要用上这个波特率与帧格式（8E1，AN2606 Table 45 p.116）：{out}"
    );
}
