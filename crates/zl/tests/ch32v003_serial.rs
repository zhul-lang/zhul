//! **CH32V003 的 `[boot.wch-isp]`**：芯片包字段、`--dry-run` 形状、以及「不许套用 CH59x」的断言。
//!
//! 与 `ch592f_serial.rs`（CH59x 那 16 条）**同一个命令面、同一份 `Report`**，但每型号事实完全不同：
//!
//! | 事实 | CH592F | CH32V003F4P6 | 出处 |
//! | --- | --- | --- | --- |
//! | `device_type` | `0x22` | **`0x21`** | `wchisp devices/0x21-CH32V00x.yaml` |
//! | `chip_id` | `0x92` | **`0x30`** | 同上（`variants` 里的 CH32V003F4P6） |
//! | 下载引脚 | `PB22` 接地 | **没有**（`FLASH_STATR.MODE` + 软复位 / 冷上电） | WCH RM V1.6 §16.3.4 + 官方评估板说明书 V1.3 §3.3 |
//! | 串口 | UART1 `PA9/PA8` | **USART1 `PD5/PD6`** | 官方评估板说明书 V1.3 §3.3 p.7 |
//! | CodeFlash 起点 | `0x00000000` | **`0x08000000`**（16 KB） | RM V1.6 §1.2.1 + `ch32v00x.h` 的 `FLASH_BASE` |
//!
//! 这三条断言对应任务的三件事：①字段真的能被 `zl-pkg` 读出来；②`--dry-run` 的端口/波特率/
//! 写块数/地址范围对得上这颗芯片；③**`chip_id` 不是 CH591/CH592 的**（混型号就是烧错芯片）。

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

/// 真实的 `wch/ch32v003` 芯片包（**被测对象**）。
fn ch32v003_chip() -> PathBuf {
    workspace_root().join("packages/chip/wch/ch32v003")
}

/// 真实的板级包（应用只写板卡；芯片事实经板级包传递，`spec/packages.md` §3）。
fn board_pkg() -> PathBuf {
    workspace_root().join("packages/board/wch/ch32v003f4p6_evt")
}

/// 对照物：CH59x 的芯片包（断言两个包的每型号标识**不相同**）。
fn ch592f_chip() -> PathBuf {
    workspace_root().join("packages/chip/wch/ch592f")
}

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/ch32v003-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    root
}

fn probe_str() -> String {
    probe_dir().to_str().unwrap().to_string()
}

/// 这个路径上的串口设备**不可能存在**（`--dry-run` 用不到它，但参数面要求给）。
const NO_PORT: &str = "/dev/cu.zl-no-such-port";

/// 真板端口：用 `ZL_CH32V003_PORT` 给（用户插上板子之后设它）。
fn real_port() -> Option<String> {
    std::env::var("ZL_CH32V003_PORT").ok()
}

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

fn result_str<'a>(json: &'a Json, key: &str) -> &'a str {
    json.get("result")
        .and_then(|r| r.get(key))
        .and_then(Json::as_str)
        .unwrap_or("(没有该字段)")
}

fn result_int(json: &Json, key: &str) -> i64 {
    match json.get("result").and_then(|r| r.get(key)) {
        Some(Json::Num(n)) => *n as i64,
        other => panic!("result.{key} 应是整数，实际 {other:?}"),
    }
}

fn code_of(json: &Json) -> &str {
    json.get("error")
        .and_then(|e| e.get("code"))
        .and_then(Json::as_str)
        .unwrap_or("(没有 error)")
}

fn json_bool(v: &Json) -> Option<bool> {
    match v {
        Json::Bool(b) => Some(*b),
        _ => None,
    }
}

/// 造一个工程：`[dependencies]` 指向给定的包，并放一个 `app.bin`。
fn project_with(tag: &str, dep: &Path, image: &[u8]) -> (PathBuf, PathBuf, PathBuf) {
    let root = fresh(tag);
    let name = package_name(dep).expect("依赖包名");
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/ch32v003-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"CH32V003 的 WCH ISP 断言\"\nlicense = \"MIT OR Apache-2.0\"\n\
             zl = \">=0.3.0\"\n\n[dependencies]\n\"{name}\" = {{ path = \"{}\" }}\n",
            dep.display()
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

// ───────────── ① 芯片包字段真的能被 `zl-pkg` 读出来（不靠猜、不套别的型号）─────────────

/// `[boot.wch-isp]` 的每个字段都读得出来，而且**值是 CH32V003 的**。
#[test]
fn zl_pkg_reads_every_field_of_boot_wch_isp() {
    let chip = zl_pkg::load_chip(&ch32v003_chip()).expect("读 wch/ch32v003 芯片包");
    assert_eq!(chip.name, "wch/ch32v003");
    assert_eq!(
        chip.flash,
        (0x0800_0000, 16 * 1024),
        "CodeFlash 16 KB @ 0x08000000"
    );
    let boot = chip
        .boot_isp
        .expect("芯片包必须有 [boot.wch-isp]（否则 E9320 + missing=boot.wch-isp）");
    assert_eq!(boot.mcu_type, 0x11, "CH32V00x 家族的 mcu_type");
    assert_eq!(boot.device_type, 0x21, "device_type = mcu_type + 0x10");
    assert_eq!(boot.chip_id, 0x30, "CH32V003F4P6 的 chip_id");
    assert_eq!(boot.variant, "CH32V003F4P6");
    // 这颗**没有下载引脚**：字段如实写「无」，不拿 CH592 的 PB22 顶
    assert_eq!(boot.download_pin, "无", "CH32V003 没有下载引脚");
    assert_eq!(
        boot.reset_pin, "PD7",
        "外部复位脚（RM V1.6 §16.5 的 RST_MODE）"
    );
    assert_eq!(boot.serial_port, "USART1");
    assert_eq!(boot.serial_tx, "PD5");
    assert_eq!(boot.serial_rx, "PD6");
    assert!(
        boot.is_complete(),
        "字段齐不齐由 ChipBootIsp::is_complete 判"
    );
    // 出处与进法必须写在包里（空 = 数字就是猜的）
    assert!(
        boot.activation.contains("FLASH_STATR.MODE"),
        "activation：{}",
        boot.activation
    );
    assert!(
        boot.activation.contains("PD5"),
        "activation 要点名串口：{}",
        boot.activation
    );
    assert!(
        boot.source.contains("0x21-CH32V00x.yaml"),
        "source：{}",
        boot.source
    );
    assert!(
        boot.source.contains("1009b9ca"),
        "source 要带 YAML 的 SHA-256：{}",
        boot.source
    );
}

/// **③ 不许套用 CH59x 的标识**：CH32V003 的 `chip_id`/`device_type` 与 CH591/CH592 都不同。
#[test]
fn chip_id_and_device_type_are_not_ch59x() {
    let v003 = zl_pkg::load_chip(&ch32v003_chip())
        .unwrap()
        .boot_isp
        .unwrap();
    let ch592 = zl_pkg::load_chip(&ch592f_chip()).unwrap().boot_isp.unwrap();
    // YAML 的 variants 里 CH591 = 0x91、CH592 = 0x92
    for ch59x in [0x91u8, 0x92] {
        assert_ne!(
            v003.chip_id, ch59x,
            "CH32V003 不许用 CH59x 的 chip_id 0x{ch59x:02X}"
        );
    }
    assert_ne!(
        v003.device_type, 0x22,
        "CH32V003 不是 CH59x 家族（device_type 0x22）"
    );
    assert_ne!(
        v003.mcu_type, 0x12,
        "CH32V003 不是 CH59x 家族（mcu_type 0x12）"
    );
    // 两个真实包互相之间也不能撞（撞了就是抄数值）
    assert_ne!(v003.chip_id, ch592.chip_id);
    assert_ne!(v003.device_type, ch592.device_type);
    // 串口引脚同样不共用（CH592 = PA9/PA8，CH32V003 = PD5/PD6）
    assert_ne!(
        (v003.serial_tx.as_str(), v003.serial_rx.as_str()),
        (ch592.serial_tx.as_str(), ch592.serial_rx.as_str()),
    );
    // 15 个字段里除了 mcu_type/device_type 这类家族号，取值必须整体不同
    assert_ne!(v003.download_pin, ch592.download_pin);
}

// ───────────── ② `--dry-run` 的形状（端口 / 波特率 / 写块数 / 地址范围）─────────────

/// 2128 B 的产物（= `examples/blink-v003` 的 `app.bin` 大小）在 dry-run 下的**每一格数字**。
#[test]
fn dry_run_shape_for_the_16k_chip() {
    let image = vec![0xA5u8; 2128];
    let (root, home, bin) = project_with("dry", &board_pkg(), &image);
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
            "--dry-run",
        ],
    );
    assert_eq!(rc, 0, "{out}");
    assert_eq!(json.get("ok").and_then(json_bool), Some(true), "{out}");
    // 端口 / 波特率 / 帧格式
    assert_eq!(result_str(&json, "port"), NO_PORT);
    assert_eq!(result_int(&json, "baud"), 115200);
    assert_eq!(result_str(&json, "frame"), "8N1");
    assert_eq!(result_str(&json, "protocol"), "wch-isp");
    // 写块数：2128 B / 56 B = 38 块，末块正好 56 B ⇒ padded = 0
    assert_eq!(result_int(&json, "chunks"), 38, "2128 / 56 = 38 块");
    assert_eq!(result_int(&json, "padded"), 0, "56 × 38 = 2128，不用补");
    assert_eq!(result_int(&json, "bytes"), 2128);
    // 地址范围：ISP 的地址是**片内偏移**（0 = CodeFlash 起点 = CPU 侧 0x08000000）
    assert_eq!(result_str(&json, "addr"), "0x00000000");
    // 每型号事实（来自芯片包，不是猜的）
    assert_eq!(result_str(&json, "variant"), "CH32V003F4P6");
    assert_eq!(result_str(&json, "downloadPin"), "无");
    assert_eq!(result_str(&json, "resetPin"), "PD7");
    assert_eq!(result_str(&json, "peripheral"), "USART1");
    assert_eq!(result_str(&json, "txPin"), "PD5");
    assert_eq!(result_str(&json, "rxPin"), "PD6");
    assert_eq!(result_int(&json, "deviceType"), 0x21);
    assert_eq!(result_int(&json, "expectedChipId"), 0x30);
    assert_eq!(
        json.get("target")
            .and_then(|t| t.get("chip"))
            .and_then(Json::as_str),
        Some("wch/ch32v003")
    );
    // 计划文本：帧序列 + 这颗芯片的擦除/写块数 + 片内偏移 + **不许出现 CH59x 的引脚**
    let plan = result_str(&json, "plan");
    for want in [
        "IDENTIFY A1",
        "READ_CONFIG A7",
        "ISP_KEY A3",
        "ERASE A4（8 个扇区 × 1024 B）",
        "PROGRAM A5 ×38",
        "VERIFY A6 ×38",
        "片内偏移",
        "PD5(TX)/PD6(RX)",
        "FLASH_STATR.MODE",
    ] {
        assert!(plan.contains(want), "计划里少了 `{want}`：{plan}");
    }
    for never in ["PB22", "PA9", "PA8"] {
        assert!(
            !plan.contains(never),
            "计划里出现了 CH59x 的 `{never}`（每型号事实不许串台）：{plan}"
        );
    }
}

/// **范围检查按 16 KB 的窗口比**（不是按 `0x08000000 + 16384` —— 那样 128 MB 都能过）。
#[test]
fn range_check_uses_the_16k_window_not_the_cpu_base() {
    // 恰好 16 KB：能过，而且 16384 = 56×292 + 32 ⇒ 293 块（末块 32 B 已是 8 的倍数）
    let (root, home, bin) = project_with("range-ok", &board_pkg(), &vec![0x5Au8; 16384]);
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
            "--dry-run",
        ],
    );
    assert_eq!(rc, 0, "16 KB 正好填满窗口，dry-run 应成功：{out}");
    assert_eq!(result_int(&json, "chunks"), 293);
    assert_eq!(
        result_int(&json, "padded"),
        0,
        "56×292 + 32，32 已是 8 的倍数"
    );

    // 16 KB + 8 B：越界 ⇒ E9304（以前按 flash_origin+flash_len 比，这条会**静默放行**）
    let (root, home, bin) = project_with("range-bad", &board_pkg(), &vec![0x5Au8; 16384 + 8]);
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
            "--dry-run",
        ],
    );
    assert_eq!(rc, 1, "{out}");
    assert_eq!(code_of(&json), "E9304");
    assert_eq!(
        json.get("error")
            .and_then(|e| e.get("detail"))
            .and_then(|d| d.get("kind"))
            .and_then(Json::as_str),
        Some("artifact-outside-flash")
    );
}

/// `--chip` 只是显示名：给 `CH592` 也不会换来 CH59x 的 `chip_id`（混型号报告看得出来）。
#[test]
fn chip_override_does_not_swap_the_chip_id() {
    let (root, home, bin) = project_with("override", &board_pkg(), &[0u8; 64]);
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
            "--chip",
            "CH592",
            "--dry-run",
        ],
    );
    assert_eq!(rc, 0, "{out}");
    assert_eq!(result_int(&json, "expectedChipId"), 0x30, "{out}");
    assert_eq!(result_int(&json, "deviceType"), 0x21, "{out}");
    assert_eq!(result_str(&json, "chipOverride"), "CH592");
    assert!(
        out.contains("只作显示"),
        "要给一句「--chip 只作显示」：{out}"
    );
}

// ───────────── ③ 真板只读握手（没给端口就跳过并打印原因）─────────────

/// **真端口上的只读握手**（不写 Flash）：`IDENTIFY` 认芯片 → `READ_CONFIG` 拿 UID/BTVER。
///
/// 断言 `chip_id = 0x30 / device_type = 0x21` —— 这是「板上那颗真的是 CH32V003F4P6」的
/// 唯一硬证据（也顺手证明没有套用 CH59x 的 0x92/0x22）。
#[test]
fn real_port_read_only_handshake() {
    use zl_probe::wch_isp;

    let Some(port) = real_port() else {
        eprintln!(
            "未验证：没有给 ZL_CH32V003_PORT ⇒ 真端口只读握手**没跑**。插上 CH32V003F4P6-EVT-R0 \
             并让芯片停在 BootLoader 之后：\
             ZL_CH32V003_PORT=/dev/cu.usbserial-XXXX cargo test -p zl --test ch32v003_serial"
        );
        return;
    };
    // 端口是外部设备节点（tty）：只能判断"在不在"，没有可读回的内容 —— 它只是跳过闸门。
    // 真断言在下面（chip_id / device_type 与配置字都读回来核对）。
    let port_present = Path::new(&port).exists(); // 弱断言-可接受：外部端口在不在（跳过闸门）
    if !port_present {
        eprintln!("未验证：端口 {port} 不在（插上 USB-TTL 或改 ZL_CH32V003_PORT 再跑）");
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
        .connect(Some((0x30, 0x21)))
        .expect("认芯片（CH32V003F4P6 = chip_id 0x30 / device_type 0x21）");
    eprintln!(
        "chip_id = 0x{:02X}，device_type = 0x{:02X}",
        id.chip_id, id.device_type
    );
    let cfg = isp.read_config(wch_isp::CFG_MASK_ALL).expect("读配置");
    eprintln!(
        "UID = {}",
        cfg.uid()
            .unwrap_or_default()
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    eprintln!("原始发包 = {}", isp.sent_hex());
    eprintln!("原始收包 = {}", isp.received_hex());
    let names: Vec<&str> = isp.frames().iter().map(|f| f.name.as_str()).collect();
    for n in &names {
        assert!(
            *n == "identify" || *n == "read-config",
            "只读握手阶段出现了别的动作：{names:?}"
        );
    }
    assert_eq!(id.chip_id, 0x30);
    assert_eq!(id.device_type, 0x21);
}
