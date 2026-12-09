//! **Wokwi 交付物**的交接断言（`wokwi/` 目录）。
//!
//! 这一层回答的问题不是"语言对不对"，而是**"拿去 Wokwi 跑的那份东西，是不是我们以为的那份"**：
//!
//! 1. `wokwi.toml` 指向的固件真的存在，且形状符合产物契约（向量表首字 = 初始栈顶、
//!    复位入口带 Thumb 位且在 Flash 内、HEX 与 BIN 逐字节一致、ELF 入口与向量表一致、
//!    `e_machine` 是 Arm、体积装得下 64 KiB Flash）；
//! 2. `diagram.json` 用的是**官方板卡的真实引脚名**（`A9`/`B10`… 而不是 `PA9`），
//!    串口监视器接在 USART1 的 TX/RX 上，**按键接在 PA0 与 GND 之间**（S28 修好的输入读
//!    要有一条真能按下去的通路：固件声明的脚必须与接线一致）；
//! 3. `fw/PROVENANCE.txt`（由 `wokwi/stm32f103c8-bluepill/build.sh` 写）里的源码 SHA-256
//!    与**现在的** `examples/wokwi-bluepill/main.zl` 一致 —— 防"改了源码忘了重建交付物，
//!    Wokwi 上跑的还是旧固件"这种只有上板才发现的漂移；
//! 4. 这个示例**真的能构建到真机档**（不是"只放进 `examples/` 目录的样品"）。
//!
//! **不在这里做**的事：真正让仿真器上电跑一次（那需要 `WOKWI_CLI_TOKEN`，也不该由门禁联网）。
//! "Wokwi 里能不能起来"永远是**未验证**，直到有人在 Wokwi 上点一次。

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn handoff_dir() -> PathBuf {
    workspace_root().join("wokwi/stm32f103c8-bluepill")
}

fn wokwi_toml() -> (PathBuf, String, String) {
    let dir = handoff_dir();
    let text = std::fs::read_to_string(dir.join("wokwi.toml")).expect("读 wokwi.toml");
    let root = zl_pkg::parse_toml(&text).expect("wokwi.toml 应能解析");
    let w = root.get("wokwi").expect("wokwi.toml 应有 [wokwi] 段");
    assert_eq!(
        w.get("version").and_then(|v| v.as_int()),
        Some(1),
        "[wokwi] version 应为 1（官方文档的字段）"
    );
    let firmware = w
        .get("firmware")
        .and_then(|v| v.as_str())
        .expect("[wokwi] 应有 firmware")
        .to_string();
    let elf = w
        .get("elf")
        .and_then(|v| v.as_str())
        .expect("[wokwi] 应有 elf")
        .to_string();
    // 官方文档：路径相对 wokwi.toml 所在目录，且必须用正斜杠（反斜杠在别的平台会断）
    for p in [&firmware, &elf] {
        assert!(
            !p.contains('\\'),
            "wokwi.toml 的路径不能用反斜杠（官方文档明确要求）：{p}"
        );
        assert!(
            !Path::new(p).is_absolute(),
            "wokwi.toml 的路径应相对 wokwi.toml：{p}"
        );
    }
    (dir, firmware, elf)
}

/// 交付物里的固件必须是**能上电启动**的形状 —— 这条按 `spec/abi-and-targets.md` §1.1 的契约核。
#[test]
fn wokwi_handoff_firmware_is_a_bootable_stm32_image() {
    let (dir, firmware, elf_rel) = wokwi_toml();
    let hex_path = dir.join(&firmware);
    let elf_path = dir.join(&elf_rel);
    let bin_path = dir.join("fw/app.bin");
    for p in [&hex_path, &elf_path, &bin_path] {
        assert!(p.is_file(), "wokwi.toml 指向的固件不存在：{}", p.display());
        assert!(
            std::fs::metadata(p).expect("metadata").len() > 0,
            "固件为空：{}",
            p.display()
        );
    }
    assert!(
        firmware.ends_with(".hex"),
        "这里选 .hex 是有理由的（HEX 自带地址，装载地址不可能被猜错）：{firmware}"
    );

    let bin = std::fs::read(&bin_path).expect("读 app.bin");
    assert!(bin.len() >= 8, "app.bin 太小，装不下向量表");
    let sp = u32::from_le_bytes([bin[0], bin[1], bin[2], bin[3]]);
    let reset = u32::from_le_bytes([bin[4], bin[5], bin[6], bin[7]]);
    // STM32F103C8T6：20 KiB RAM，栈从 RAM 末尾向下长；复位入口是 Thumb 地址
    assert_eq!(sp, 0x2000_5000, "向量表首字应是初始栈顶（RAM 末尾）");
    assert_eq!(sp % 8, 0, "按 AAPCS 栈顶应 8 字节对齐");
    assert_eq!(reset & 1, 1, "复位入口必须是 Thumb 地址（bit0 = 1）");
    let reset_addr = reset & !1;
    assert!(
        (0x0800_0000..0x0800_0000 + 64 * 1024).contains(&reset_addr),
        "复位入口应落在 64 KiB Flash 内，实际 {reset_addr:#010x}"
    );
    assert!(
        bin.len() <= 64 * 1024,
        "镜像装不下 STM32F103C8 的 64 KiB Flash：{} B",
        bin.len()
    );

    // HEX 读回来必须与 BIN 逐字节相同、基址是 Flash 起始（只断言"文件在"是不够的）
    let hex_text = std::fs::read_to_string(&hex_path).expect("读 app.hex");
    let (base, back) = zl_link::artifacts::hex_to_bin(&hex_text).expect("app.hex 应能解析");
    assert_eq!(base, 0x0800_0000, "HEX 的起始地址应是 Flash 起始");
    assert_eq!(back, bin, "HEX 读回来应与 BIN 逐字节相同");

    // ELF：Arm + 入口与向量表一致（两个格式指的是同一次启动）
    let elf_bytes = std::fs::read(&elf_path).expect("读 app.elf");
    let machine = u16::from_le_bytes([elf_bytes[18], elf_bytes[19]]);
    assert_eq!(machine, 40, "STM32F103C8 是 Arm（e_machine 应为 40）");
    let entry = zl_link::entry_point(&elf_bytes).expect("ELF 应有入口点");
    assert_eq!(entry, reset, "ELF 入口应与 app.bin 的向量表入口一致");

    let o = zl_link::parse_elf(&elf_bytes).expect("应能解析 app.elf");
    assert!(
        o.sections
            .iter()
            .any(|s| s.name == ".isr_vector" && s.size >= 64),
        "应有 .isr_vector 节（Cortex-M3 的最小向量表）"
    );
    assert!(
        o.undefined.is_empty(),
        "交付固件不该留未定义符号（-nostdlib 下最容易漏）：{:?}",
        o.undefined
    );
}

/// `diagram.json` 的零件与引脚名必须与官方板卡一致（引脚名写错是"看起来对、实际没接上"的典型）。
#[test]
fn wokwi_diagram_uses_official_bluepill_part_and_pin_names() {
    let text =
        std::fs::read_to_string(handoff_dir().join("diagram.json")).expect("读 diagram.json");
    assert!(
        text.contains("\"board-stm32-bluepill\""),
        "电路里的板子类型应是官方零件名 board-stm32-bluepill"
    );

    // 板卡合法引脚名：来自官方板卡定义（wokwi-boards 的 boards/stm32-bluepill/board.json，
    // 也是 `wokwi-cli lint` 报错时列出的那一份）。**不是** `PA9` 这种芯片脚名。
    let valid: BTreeSet<&str> = [
        "3V3.1", "3V3.2", "5V.1", "A0", "A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "A9",
        "A10", "A11", "A12", "A15", "B0", "B1", "B3", "B4", "B5", "B6", "B7", "B8", "B9", "B10",
        "B11", "B12", "B13", "B14", "B15", "C13", "C14", "C15", "GND.1", "GND.2", "GND.3", "R",
        "VBAT",
    ]
    .into_iter()
    .collect();

    // diagram.json 里形如 "mcu:A9" 的字符串就是连接端点
    let endpoints: Vec<&str> = text
        .split('"')
        .filter(|s| s.contains(':') && !s.contains(' ') && !s.contains('\n'))
        .collect();
    let mut board_pins = 0usize;
    let mut monitor = BTreeSet::new();
    for e in &endpoints {
        if let Some(pin) = e.strip_prefix("mcu:") {
            board_pins += 1;
            assert!(
                valid.contains(pin),
                "引脚名 `{pin}` 不在官方板卡的合法引脚里（芯片脚名 PA9 之类会被 Wokwi 判非法）"
            );
        } else if let Some(rest) = e.strip_prefix("$serialMonitor:") {
            monitor.insert(rest.to_string());
        }
    }
    assert!(
        board_pins >= 4,
        "至少要接 USART1 的 TX/RX 与外接 LED 两处，实际只有 {board_pins} 个板卡端点"
    );
    // 串口监视器：官方接法是 TX→RX、RX→TX（交叉）
    assert!(
        endpoints.contains(&"mcu:A9") && endpoints.contains(&"mcu:A10"),
        "串口心跳要在 PA9(TX)/PA10(RX) 上，才能被 $serialMonitor 收到"
    );
    assert!(
        monitor.contains("RX") && monitor.contains("TX"),
        "$serialMonitor 的 RX 与 TX 都要接上（官方接法是交叉：TX→RX、RX→TX）"
    );
    assert!(
        text.contains("\"serialMonitor\""),
        "应显式配置 serialMonitor（本交付物设成 always，让你一按下就看到串口）"
    );

    // ── 按键（S28 的端到端闭环）：PA0 → 按键 → GND ──
    // 为什么必须在这里核：固件里 `periph btn: Gpio.InputPullUp on board.btn1`
    // （板级包把它绑到芯片的 PA0），**只有**接线也是 A0 时才按得动。引脚写错不会让任何
    // 编译或门禁变红 —— 只会在 Wokwi 里"按了没反应"。
    assert!(
        text.contains("\"wokwi-pushbutton\""),
        "电路里应有按键（wokwi-pushbutton）：S28（输入读）需要一条真能按下去的通路"
    );
    assert!(
        endpoints.contains(&"mcu:A0"),
        "按键应接在 PA0（板级包 board.btn1 的芯片脚）上"
    );
    assert!(
        text.contains("\"btn1:1\"") && text.contains("\"btn1:2\""),
        "按键两端都要接：一端 PA0、一端 GND（按下 = 把上拉脚拉到低）"
    );
    assert!(
        text.contains("\"mcu:GND.2\"") || text.contains("\"mcu:GND.3\""),
        "按键另一端要真的接到 GND（否则按下没有低电平）"
    );
}

/// 固件与**源码**必须同源：源码里读按键，交付的固件才可能读按键（S28 的端到端闭环）。
///
/// 为什么单独一条：`fw/` 是**生成物**，改了源码忘了重建，Wokwi 上跑的还是旧固件 ——
/// 现象会像"S28 没修好"，其实只是固件没更新。SHA-256 那条能发现"源码变了"，
/// 这一条能发现"源码里根本没有输入读"（那时 SHA 对得上也没意义）。
#[test]
fn wokwi_example_reads_the_button_it_wires_up() {
    let root = workspace_root();
    let src =
        std::fs::read_to_string(root.join("examples/wokwi-bluepill/main.zl")).expect("读示例源码");
    assert!(
        src.contains("periph btn: Gpio.InputPullUp on board.btn1"),
        "示例应把按键声明成上拉输入：board.btn1（PA0）\n{src}"
    );
    assert!(
        src.contains("btn.is_low()"),
        "示例应真的读按键（`is_low()` = 读 IDR 的那条路径）\n{src}"
    );
    // 板级包把 btn1 绑在哪个芯片脚上（接线要按它来）——单一来源在板级包，不在这里抄
    let board = std::fs::read_to_string(root.join("packages/board/zhul/bluepill/src/lib.zl"))
        .expect("读板级包");
    assert!(
        board.contains("pub periph btn1: Gpio.InputPullUp on chip.pa0"),
        "板级包应把 btn1 绑到芯片 PA0（Wokwi 电路里的 A0 就是它）\n{board}"
    );
}

/// 交付物不能"跑着旧固件"：固件与源码必须同源（`build.sh` 写的 PROVENANCE 与当前源码对账）。
#[test]
fn wokwi_handoff_firmware_matches_the_source_it_was_built_from() {
    let dir = handoff_dir();
    let prov = std::fs::read_to_string(dir.join("fw/PROVENANCE.txt"))
        .expect("缺 fw/PROVENANCE.txt：先跑 wokwi/stm32f103c8-bluepill/build.sh");
    let get = |key: &str| -> String {
        prov.lines()
            .find_map(|l| l.strip_prefix(&format!("{key} = ")))
            .unwrap_or_else(|| panic!("PROVENANCE.txt 缺 {key}：\n{prov}"))
            .trim()
            .to_string()
    };
    let get_num = |key: &str| -> u64 { get(key).parse().expect("应是整数") };

    // 源码同源（SHA-256 逐字节）
    let src_rel = get("source");
    let src_path = workspace_root().join(&src_rel);
    let src = std::fs::read(&src_path).expect("读示例源码");
    // PROVENANCE 里是小写十六进制（Python 的 hashlib 口径），不是 `zl.lock` 的 `sha256-…` 口径
    let want: String = zl_pkg::sha256::digest(&src)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        get("source_sha256"),
        want,
        "fw/ 里的固件不是由现在的 {src_rel} 编出来的（改了源码就要重跑 build.sh）"
    );
    assert_eq!(get_num("source_bytes"), src.len() as u64);

    // 固件大小与记录一致
    let bin = std::fs::read(dir.join("fw/app.bin")).expect("读 fw/app.bin");
    assert_eq!(get_num("app_bin_bytes"), bin.len() as u64);
    assert_eq!(
        get_num("app_elf_bytes"),
        std::fs::metadata(dir.join("fw/app.elf"))
            .expect("metadata")
            .len()
    );

    // 记录里的向量表 / 机器类型与二进制本身一致（防"PROVENANCE 是手写的老数字"）
    let sp = u32::from_le_bytes([bin[0], bin[1], bin[2], bin[3]]);
    let reset = u32::from_le_bytes([bin[4], bin[5], bin[6], bin[7]]);
    assert_eq!(get("vector_sp"), format!("0x{sp:08X}"));
    assert_eq!(get("vector_reset"), format!("0x{reset:08X}"));
    let elf = std::fs::read(dir.join("fw/app.elf")).expect("读 fw/app.elf");
    assert_eq!(
        get_num("elf_machine"),
        u16::from_le_bytes([elf[18], elf[19]]) as u64
    );
    assert_eq!(get("wokwi_toml_firmware"), "fw/app.hex");
    assert_eq!(get("wokwi_toml_elf"), "fw/app.elf");
}

/// 交付示例必须**真的能构建到真机档**：`examples/` 里的东西不许是"只放着的样品"。
///
/// 只用 README 里同一条真实命令（`zl build --release --target thumbv7m-none-eabi`），
/// 并且断言产物形状 —— 不断言"与 `fw/` 逐字节相同"：那会让不同 clang 版本的贡献者
/// 被一条与交付物正确性无关的断言卡住（交付物与源码同源由上面那条 SHA-256 断言负责）。
#[test]
fn wokwi_example_builds_for_the_bare_target() {
    // **X1**：自己的构建目录（`docs/22` §5 X1）。
    let e2e = common::e2e_dir("wokwi-handoff-build");
    let out = Command::new(env!("CARGO_BIN_EXE_zl"))
        .args([
            "build",
            "--release",
            "--target",
            "thumbv7m-none-eabi",
            "examples/wokwi-bluepill/main.zl",
        ])
        .current_dir(&e2e)
        .output()
        .expect("运行 zl build");
    assert!(
        out.status.success(),
        "示例应能构建到真机档：{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let dir = e2e.join("target/zl-build/thumbv7m-release-wokwi-bluepill-main");
    for name in ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"] {
        let p = dir.join(name);
        assert!(
            std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0) > 0,
            "缺产物 {name}（或为空）：{}",
            p.display()
        );
    }
    let bin = std::fs::read(dir.join("app.bin")).expect("读 app.bin");
    let sp = u32::from_le_bytes([bin[0], bin[1], bin[2], bin[3]]);
    let reset = u32::from_le_bytes([bin[4], bin[5], bin[6], bin[7]]);
    assert_eq!(sp, 0x2000_5000, "刚构建出来的镜像也该是 RAM 末尾作栈顶");
    assert_eq!(reset & 1, 1, "刚构建出来的复位入口也该是 Thumb 地址");
}
