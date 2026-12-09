//! 社区包标准（`spec/packages.md`）的校验器。
//!
//! 这里是**唯一实现**：`zl pkg check`、仓库门禁 `tools/check-packages.py` 都走它，
//! 保证"文档说的规则"与"实际检查"不会分叉。
//!
//! 每条规则对应一个错误码（见 `spec/diagnostics.json`）：
//! `E9140` 缺必填字段 / `E9141` 命名不合规 / `E9142` 版本非法 / `E9143` 未知种类 /
//! `E9144` 必备文件缺失 / `E9145` `chip.toml` 缺字段 / `E9146` 依赖声明非法 /
//! `E9147` 工具链版本不兼容 / `E9148` `SOURCE` 缺来源或许可证 / `E9149` 保留名。

use std::path::{Path, PathBuf};

use zl_diag::Diagnostic;

use crate::{Chip, Manifest, parse_manifest};

/// 合法包种类（`spec/packages.md` §1）。
/// 加新种类时**三处都要改**：这里、`spec/packages.md` §1 的表、`tools/check-packages.py`
/// 的 F 层（种类与目录段一致，它按 §1 的表解析允许值，不另抄一份列表）。
pub const KINDS: &[&str] = &[
    "chip", "board", "platform", "driver", "lib", "protocol", "sim", "probe", "target", "app",
];

/// 保留命名空间：官方专用。
pub const RESERVED_NAMESPACES: &[&str] = &["zhul"];

/// 官方包白名单：使用 `zhul/` 命名空间的**已发布官方包**。
///
/// 新增官方包时在这里登记（`tools/check-packages.py` 会交叉核对，
/// 避免"代码里白名单"与"仓库里真有这个包"脱节）。
pub const OFFICIAL_PACKAGES: &[&str] = &[
    "zhul/bluepill",
    "zhul/ssd1306",
    // 时序器件（第 2 批，2026-10-18）：舵机与单线 RGB LED
    "zhul/sg90",   // SG90 舵机（角度↔脉宽 + 50Hz 占空比量化）
    "zhul/ws2812", // WS2812B（SPI 3 位编码 + 临界区整帧 + 复位）
    // 元器件驱动（第 1 批，2026-10-17）：**官方维护**、但名字仍按厂商命名空间写
    // （与 `atmel/at24c02c` 一致：命名空间 = 器件的厂商，不是发布者）。
    // 登记在这里 = 「装上就该能用」的那一类：包门禁逐字节断言 + 真机档能出 ELF。
    "maxim/ds3231",       // I²C RTC（BCD 时间读写）
    "maxim/ds18b20",      // 1-Wire 温度计（CRC8 + 暂存器解码；位时序待微秒延时）
    "invensense/mpu6050", // I²C 六轴 IMU（WHO_AM_I 校验 + 14 字节块读）
    "bosch/bme280",       // I²C 温湿压（手册 §4.2.3 整数补偿）
    // 奥松温湿度（单总线）：一个包管 DHT11 与 DHT22，型号是参数
    "aosong/dht", // 起始/响应/40 位脉宽解码 + 校验和 + TOO_SOON 不阻塞
    // 超声测距（第 4 批，2026-10-18）：ElecFreaks 的 HC-SR04 手册（通用 HC-SR04 模块）
    "elecfreaks/hc_sr04", // 触发 10µs 高电平 + ECHO 高电平宽度 ÷ 58 ⇒ 毫米整数 + 具名失败
    // 旋转编码器（第 4 批，2026-10-18）：ALPS EC11E 类（两相 A/B + 3ms 去抖）
    "alps/rotary_encoder", // A 上升沿时 B 的电平定方向 + 抖动也计数 + 轮询式 delta
    "solomon/ssd1306",     // I²C OLED（命令表 + 5×7 字库）
    "winbond/w25q64",      // SPI NOR Flash（JEDEC ID + 页写/扇区擦 + 有界 BUSY 等待）
    // 协议库（packages/protocol/…）：纯解析、不碰硬件（GPS 与北斗共用同一个 NMEA 解析器）。
    // 种类是 lib；命名空间用 zhul/（NMEA 没有器件厂商，它本身就是协议标准）。
    "zhul/nmea", // NMEA 0183：帧/校验和/talker 无关的 GGA·RMC·GSA·GSV + ddmm.mmmm 定点换算
    // GNSS 模块驱动：一个包管两家厂商（u-blox NEO-6M + 中科微 ATGM336H）——
    // 按「命名空间 = 器件厂商」的规则它没有一个厂商可写，所以用官方的 zhul/。
    "zhul/gps", // 逐字节 feed + 语义 Fix + 最近有效定位/超时判据
    // LoRa（第 2 批，2026-10-18）：协议层纯计算 + SX1278 驱动。
    // 命名空间用 zhul/：协议库不属于某个器件厂商；驱动绑的是 Semtech 的芯片型号。
    "zhul/sx127x", // SX1276/77/78/79 的 LoRa 寄存器层（频率/带宽/SF/CR/功率编码 + 状态机 + DIO/IRQ）
    "zhul/sx1278", // SX1278 LoRa 驱动（SPI 逐字节事务 + 有界等待 + 具名超时/CRC）
    // NFC（第 3 批，2026-10-18）：MFRC522 协议层 + 驱动。
    // 协议库绑的是 NXP 的芯片（寄存器/命令/帧），命名空间用 nxp/；
    // 驱动是模块语义（初始化/认证/读写/HALT），用官方 zhul/（与 sx1278 同一处理）。
    "nxp/mfrc522", // MFRC522 寄存器层与帧层（SPI 地址字节 + CRC-A + PICC 状态机 + 自检表）
    "zhul/mfrc522", // MFRC522 驱动（SPI 逐字节事务 + REQA/ANTICOLL/SELECT + MIFARE 认证/读写）
    // 板级包：本机实验板（ESP32-C6 + CH343，16 MiB Flash）—— 只装**实测**的两条板级事实，
    // 名字用 `zhul/` 是因为「板名/丝印未知」，不冒充任何厂商板型（见该包 SOURCE）。
    "zhul/esp32c6_ch343_16mb",
    // 烧写探针（packages/probe/…）：把「下载到开发板」做成包 —— ST-Link / J-Link / DAP 各是一个包
    "zhul/stlink",
    "zhul/jlink",
    "zhul/dap",
    // 自研本机后端（probe-rs 库直接走 USB）：同一套命令面的另一种实现
    "zhul/probe-rs",
    "zhul/stm32-an3155",
    // GD32VF103 的系统存储器串口引导（GD 的 USART ISP）：**复用同一个 an3155 后端**，
    // 帧与 ST 那条逐条同构（同步 7F/79、命令码 + 它的反码、79/1F、XOR 校验和、31/44/21），
    // 差异只在设备声明的命令表（GD 不报 0x01/0x02）以及与 BOOT0 拉低后复位这条收尾
    "zhul/gd32vf103-usart",
    "zhul/esp32c3-serial",
    // ESP32-C6（CH343/USB-TTL）：**同一个 esp-rom 后端**，差别只有「哪一种口 + 哪一套复位序列」
    // （外置 USB-TTL 走 `ClassicReset`，芯片内置 USB-JTAG 走 `USBJTAGSerialReset`）。
    "zhul/esp32c6-serial",
    "zhul/wch-isp",
    // STC 那条线：自己拼 ISP 帧（不依赖 STC-ISP / AiCube-ISP / sdcc）
    "zhul/stc-isp",
    // STC8H 板载 USB-ISP：HID 64 B 报告 + 同一套 46 B9 包络（不依赖 STC-ISP 软件）
    "zhul/stc-usb-isp",
    // AVR 那条线：自己拼 STK500 v1 帧（不依赖 avrdude / avr-gcc）
    "zhul/avr-stk500",
    "zhul/uf2",
    // 指令集（packages/target/…）：主流核心默认可用，社区可加自己的
    "zhul/cortex-m0",
    "zhul/cortex-m0plus",
    "zhul/cortex-m3",
    "zhul/cortex-m4",
    "zhul/cortex-m4f",
    "zhul/cortex-m7",
    "zhul/cortex-m33",
    "zhul/cortex-m23",
    "zhul/cortex-m55",
    "zhul/rv32imc",
    "zhul/rv32ec",
    "zhul/rv32imac",
    // 8 位 AVR（avr5）= ATmega328P / Arduino UNO；自研后端直接出机器码与 Intel HEX
    "zhul/avr",
    "espressif/xtensa-lx7",
    "espressif/esp32s3",
    "espressif/esp32s3_n16r8",
    "stc/mcs51",
];

/// 官方包白名单。
pub fn official_packages() -> Vec<&'static str> {
    OFFICIAL_PACKAGES.to_vec()
}

/// 保留包名：与关键字/内建函数/标准库类型冲突，容易让人误解。
pub const RESERVED_NAMES: &[&str] = &[
    "state",
    "type",
    "fn",
    "let",
    "const",
    "pub",
    "import",
    "match",
    "if",
    "else",
    "while",
    "loop",
    "every",
    "after",
    "interrupt",
    "critical",
    "assert",
    "panic",
    "min",
    "max",
    "clamp",
    "abs",
    "now",
    "step",
    "barrier",
    "gpio",
    "pwm",
    "adc",
    "uart",
    "i2c",
    "spi",
    "can",
];

/// 校验结果：诊断 + 清单（便于调用方继续用）。
pub struct Report {
    /// 诊断（空表示合规）。
    pub diagnostics: Vec<Diagnostic>,
    /// 解析出的清单。
    pub manifest: Manifest,
    /// 包目录。
    pub dir: PathBuf,
}

impl Report {
    /// 是否合规。
    pub fn is_ok(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

fn field_missing(dir: &Path, field: &str, hint: &str) -> Diagnostic {
    Diagnostic::new("E9140")
        .arg("field", field)
        .note(format!("{}：{hint}", dir.join("zl.toml").display()))
}

/// 语义化版本校验（`MAJOR.MINOR.PATCH`，可带 `-pre`/`+build`）。
pub fn is_semver(v: &str) -> bool {
    let core = v.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    parts
        .iter()
        .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

/// 单个名字段（不含命名空间）是否合规：`^[a-z][a-z0-9_-]{1,63}$`。
pub fn is_valid_short_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    (2..=64).contains(&name.chars().count())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// 包名 / 命名空间是否合规：`namespace/name`，两段都是 `^[a-z][a-z0-9_-]{1,63}$`。
///
/// `kind = "app"` 允许**裸名**（见 `spec/packages.md` §2）：终端产品不必被依赖，
/// 强制加命名空间只会给写应用的人添麻烦。
pub fn is_valid_package_name_for(name: &str, kind: &str) -> bool {
    if kind == "app" && !name.contains('/') {
        return is_valid_short_name(name);
    }
    is_valid_package_name(name)
}

/// 包名 / 命名空间是否合规（非 app 的严格规则）。
pub fn is_valid_package_name(name: &str) -> bool {
    let Some((ns, n)) = name.split_once('/') else {
        return false;
    };
    let shape = |s: &str, allow_dot: bool| {
        let mut chars = s.chars();
        match chars.next() {
            Some(c) if c.is_ascii_lowercase() => {}
            _ => return false,
        }
        if !(2..=64).contains(&s.chars().count()) {
            return false;
        }
        s.chars().all(|c| {
            c.is_ascii_lowercase()
                || c.is_ascii_digit()
                || c == '-'
                || c == '_'
                || (allow_dot && c == '.')
        })
    };
    // 命名空间允许 `.`（反向域名写法 `dev.example.mysensor`），名字不允许
    shape(ns, true) && shape(n, false)
}

/// 工具链版本是否满足要求。
///
/// 支持 `>=x.y.z`、`>x.y.z`、`<=x.y.z`、`<x.y.z`、`=x.y.z`、`^x.y.z`（同 major）、
/// `~x.y.z`（同 major.minor）、`x.y.*`，以及用逗号连接的多条（全部满足）。
/// 空要求视为满足。
pub fn version_satisfies(requirement: &str, current: &str) -> bool {
    let req = requirement.trim();
    if req.is_empty() {
        return true;
    }
    let Some(cur) = parse_version(current) else {
        return true; // 当前版本都解析不了就不拦人
    };
    req.split(',').all(|clause| {
        let clause = clause.trim();
        if clause.is_empty() {
            return true;
        }
        if let Some(want) = clause.strip_prefix(">=") {
            parse_version(want).map(|w| cur >= w).unwrap_or(true)
        } else if let Some(want) = clause.strip_prefix("<=") {
            parse_version(want).map(|w| cur <= w).unwrap_or(true)
        } else if let Some(want) = clause.strip_prefix('>') {
            parse_version(want).map(|w| cur > w).unwrap_or(true)
        } else if let Some(want) = clause.strip_prefix('<') {
            parse_version(want).map(|w| cur < w).unwrap_or(true)
        } else if let Some(want) = clause.strip_prefix('^') {
            // cargo 语义：major>0 时允许 minor/patch 上升；major=0 时锁 minor；
            // 0.0.x 时连 patch 都锁住。
            match parse_version(want) {
                Some(w) if w.0 > 0 => cur.0 == w.0 && cur >= w,
                Some(w) if w.1 > 0 => cur.0 == 0 && cur.1 == w.1 && cur >= w,
                Some(w) => cur == w,
                None => true,
            }
        } else if let Some(want) = clause.strip_prefix('~') {
            match parse_version(want) {
                Some(w) => cur.0 == w.0 && cur.1 == w.1 && cur >= w,
                None => true,
            }
        } else if let Some(prefix) = clause.strip_suffix(".*") {
            match parse_version(&format!("{prefix}.0")) {
                Some(w) => cur.0 == w.0 && cur.1 == w.1,
                None => true,
            }
        } else if let Some(want) = clause.strip_prefix('=') {
            parse_version(want).map(|w| cur == w).unwrap_or(true)
        } else {
            // 裸版本号：按 `>=` 理解（社区习惯），避免因为写法不同就把人拦下
            parse_version(clause).map(|w| cur >= w).unwrap_or(true)
        }
    })
}

/// 解析版本用于**比较**：允许两段写法（`0.3` 视作 `0.3.0`），
/// 因为版本要求里 `<0.3` 这种写法很常见。包自己的 `version` 字段仍要求三段（见 [`is_semver`]）。
fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let core = v.trim().split(['-', '+']).next()?;
    let parts: Vec<&str> = core.split('.').collect();
    if parts.is_empty() || parts.len() > 3 {
        return None;
    }
    let major = parts[0].parse().ok()?;
    let minor = parts.get(1).map(|p| p.parse().ok()).unwrap_or(Some(0))?;
    let patch = parts.get(2).map(|p| p.parse().ok()).unwrap_or(Some(0))?;
    Some((major, minor, patch))
}

/// 校验一个包目录。`toolchain_version` 是当前 `zl` 版本（比对 `zl` 字段）。
pub fn validate_package(dir: &Path, toolchain_version: &str) -> Report {
    let manifest_path = dir.join("zl.toml");
    let text = std::fs::read_to_string(&manifest_path).unwrap_or_default();
    let mut diagnostics = Vec::new();

    if !manifest_path.is_file() {
        let mut d = Diagnostic::new("E9144").arg("path", "zl.toml");
        d = d.note(format!("{}：每个包都要有 zl.toml", dir.display()));
        diagnostics.push(d);
        return Report {
            diagnostics,
            manifest: Manifest::default(),
            dir: dir.to_path_buf(),
        };
    }

    let manifest = match parse_manifest(&text) {
        Ok(m) => m,
        Err(e) => {
            diagnostics.push(
                Diagnostic::new("E9140")
                    .arg("field", "清单语法")
                    .note(format!("{}：{e}", manifest_path.display())),
            );
            return Report {
                diagnostics,
                manifest: Manifest::default(),
                dir: dir.to_path_buf(),
            };
        }
    };

    // E9140 必填字段
    for (field, value, hint) in [
        (
            "name",
            &manifest.name,
            "写成 `命名空间/名字`，例如 `zhul/bluepill`",
        ),
        ("version", &manifest.version, "语义化版本，例如 `0.1.0`"),
        ("kind", &manifest.kind, "见 spec/packages.md §1 的种类表"),
        (
            "description",
            &manifest.description,
            "一句话说明这个包是什么",
        ),
        (
            "license",
            &manifest.license,
            "SPDX 表达式，例如 `MIT OR Apache-2.0`",
        ),
        ("zl", &manifest.zl, "所需工具链版本，例如 `>=0.3.0`"),
    ] {
        if value.trim().is_empty() {
            diagnostics.push(field_missing(dir, field, hint));
        }
    }
    if manifest.kind == "chip" && manifest.target.trim().is_empty() {
        diagnostics.push(field_missing(dir, "target", "chip 包必须写目标三元组"));
    }
    // `[flash]`（板级 Flash 器件容量）：只有 board 包能写，且**容量与出处缺一不可** ——
    // "板载几 MB"是硬件事实，没出处的数字后面会被范围检查当成真事实用上。
    if let Some(f) = &manifest.flash {
        if manifest.kind != "board" {
            diagnostics.push(Diagnostic::new("E9140").arg("field", "flash").note(format!(
                "{}：`[flash]` 只对 `kind = \"board\"` 有意义（当前 kind = \"{}\"）—— \
                 器件容量是板级事实，芯片包写的是**映射窗口**，两者不能混",
                manifest_path.display(),
                manifest.kind
            )));
        }
        if f.len == 0 {
            diagnostics.push(field_missing(
                dir,
                "flash.len",
                "板载 Flash 容量（字节），例如 0x400000",
            ));
        }
        if f.source.trim().is_empty() {
            diagnostics.push(field_missing(
                dir,
                "flash.source",
                "写清这个容量从哪来（厂商 wiki / 数据手册 + 章节）",
            ));
        }
    }

    // E9142 版本
    if !manifest.version.trim().is_empty() && !is_semver(&manifest.version) {
        diagnostics.push(
            Diagnostic::new("E9142")
                .arg("version", manifest.version.clone())
                .note(format!("{}", manifest_path.display())),
        );
    }

    // E9143 种类
    let kind_ok = KINDS.contains(&manifest.kind.as_str());
    if !manifest.kind.trim().is_empty() && !kind_ok {
        diagnostics.push(
            Diagnostic::new("E9143")
                .arg("kind", manifest.kind.clone())
                .note(format!("可用种类：{}", KINDS.join(" / "))),
        );
    }

    // E9141 命名与目录一致
    if !manifest.name.trim().is_empty() {
        if !is_valid_package_name_for(&manifest.name, &manifest.kind) {
            diagnostics.push(
                Diagnostic::new("E9141")
                    .arg(
                        "detail",
                        format!("`{}` 不是 `命名空间/名字`", manifest.name),
                    )
                    .note("两段都用小写字母开头，只含小写字母/数字/`-`/`_`，长度 2–64"),
            );
        } else if !manifest.name.is_empty() {
            let n = manifest
                .name
                .split_once('/')
                .map(|(_, n)| n)
                .unwrap_or(manifest.name.as_str());
            let dir_name = dir.file_name().and_then(|s| s.to_str()).unwrap_or("");
            // 只在**标准布局**下强制"目录名 = 名字"：父目录就是命名空间时
            // （`packages/<kind>/<命名空间>/<名字>/`）。包放在别处（CI 临时目录、
            // monorepo 里的任意子目录）不该因为路径而失败。
            let parent_name = dir
                .parent()
                .and_then(|p| p.file_name())
                .and_then(|s| s.to_str())
                .unwrap_or("");
            let standard_layout = manifest
                .name
                .split_once('/')
                .map(|(ns, _)| parent_name == ns)
                .unwrap_or(true);
            if standard_layout && !dir_name.is_empty() && dir_name != n {
                diagnostics.push(
                    Diagnostic::new("E9141")
                        .arg(
                            "detail",
                            format!("目录名 `{dir_name}` 与包名 `{n}` 不一致"),
                        )
                        .note(format!(
                            "{}：标准布局下目录名应与名字一致（父目录 `{parent_name}` 正是命名空间）",
                            dir.display()
                        )),
                );
            }
        }
    }

    // E9149 保留名
    let (ns_opt, n) = match manifest.name.split_once('/') {
        Some((ns, n)) => (Some(ns), n),
        None => (None, manifest.name.as_str()),
    };
    if ns_opt.is_some() || !manifest.name.is_empty() {
        if ns_opt.is_some_and(|ns| {
            RESERVED_NAMESPACES.contains(&ns)
                && !official_packages().contains(&manifest.name.as_str())
        }) {
            diagnostics.push(
                Diagnostic::new("E9149")
                    .arg("name", manifest.name.clone())
                    .note("`zhul/` 保留给官方包；社区请用自有命名空间（反向域名或组织名）"),
            );
        }
        if RESERVED_NAMES.contains(&n) {
            diagnostics.push(
                Diagnostic::new("E9149")
                    .arg("name", n)
                    .note("该名字与关键字/内建函数/标准库类型冲突，用户会误以为它是语言的一部分"),
            );
        }
    }

    // E9147 工具链版本要求
    if !manifest.zl.trim().is_empty() && !version_satisfies(&manifest.zl, toolchain_version) {
        diagnostics.push(
            Diagnostic::new("E9147")
                .arg("required", manifest.zl.clone())
                .arg("current", toolchain_version),
        );
    }

    // E9144 必备文件（按 kind）
    if kind_ok {
        match manifest.kind.as_str() {
            "chip" => {
                require_file(dir, "chip.toml", &mut diagnostics);
                require_file(dir, "SOURCE", &mut diagnostics);
                // E9148 SOURCE 内容
                if let Ok(src) = std::fs::read_to_string(dir.join("SOURCE")) {
                    let has_license =
                        src.contains("许可证") || src.to_lowercase().contains("license");
                    let has_source = src.contains("来源") || src.to_lowercase().contains("source");
                    if !has_license || !has_source {
                        diagnostics.push(Diagnostic::new("E9148").note(format!(
                            "{}：需要写清「来源」与「许可证」（见 spec/packages.md §5）",
                            dir.join("SOURCE").display()
                        )));
                    }
                }
            }
            // app 的入口由命令行给出（`zl build <文件>`），清单里不写入口——
            // 所以不强制 `src/main.zl`：多示例共用一个清单是常见且合理的写法。
            // 可复用的包则必须有 `src/lib.zl`：那是别人 `import` 的入口。
            "app" => {}
            // 探针包是**纯数据的工具描述**：没有 `src/`，也没有 ZL 代码，
            // 必备的是 `probe.toml`（字段校验见 E9301–E9306 与 spec/packages.md §4.1）。
            "probe" => {
                require_file(dir, "probe.toml", &mut diagnostics);
                require_file(dir, "README.md", &mut diagnostics);
            }
            // 指令集包同样是**纯数据**：没有 `src/`，必备 `target.toml` 与说明
            "target" => {
                require_file(dir, "target.toml", &mut diagnostics);
                require_file(dir, "README.md", &mut diagnostics);
            }
            _ => {
                require_file(dir, "src/lib.zl", &mut diagnostics);
            }
        }
    }

    // E9145 chip.toml 关键字段
    if manifest.kind == "chip" {
        let chip_path = dir.join("chip.toml");
        if chip_path.is_file() {
            match crate::load_chip(dir) {
                Ok(chip) => {
                    let mut missing = Vec::new();
                    if chip.target.trim().is_empty() {
                        missing.push("target");
                    }
                    if chip.cpu.trim().is_empty() {
                        missing.push("cpu");
                    }
                    if chip.flash.1 == 0 {
                        missing.push("flash_len");
                    }
                    if chip.ram.1 == 0 {
                        missing.push("ram_len");
                    }
                    for f in missing {
                        diagnostics.push(
                            Diagnostic::new("E9145")
                                .arg("field", f)
                                .note(format!("{}", chip_path.display())),
                        );
                    }
                    let _: &Chip = &chip;
                }
                Err(e) => {
                    let hint = if e.contains("[pin.") {
                        "芯片包至少要有一个 `[pin.*]` 段：板卡包要靠它做引脚能力检查"
                    } else {
                        "chip.toml 结构见 spec/packages.md §4"
                    };
                    diagnostics.push(
                        Diagnostic::new("E9145")
                            .arg("field", "chip.toml 内容")
                            .note(format!("{}：{e}；{hint}", chip_path.display())),
                    );
                }
            }
        }
    }

    // E9146 依赖声明
    for dep in &manifest.deps {
        if dep.path.as_os_str().is_empty() {
            // 只写 `version`：意思是「用已安装的（zl_deps 或全局）里匹配这个版本的那个包」。
            // 注册表还没实现，所以**解析不到才算错**——解析得到且版本满足就是合法声明。
            if let Some(req) = &dep.version {
                if dep.git.is_none() {
                    let dir = crate::resolve_dep_dir(dep, dir, dir);
                    match dir {
                        Some(d) => match crate::install::load_manifest(&d) {
                            Ok(m) if version_satisfies(req, &m.version) => continue,
                            Ok(m) => diagnostics.push(
                                Diagnostic::new("E9130").note(format!(
                                    "`{}` 需要 {req}，已安装的是 {}；一个包只能有一个版本",
                                    dep.name, m.version
                                )),
                            ),
                            Err(e) => diagnostics.push(
                                Diagnostic::new("E9146").arg("detail", e),
                            ),
                        },
                        None => diagnostics.push(
                            Diagnostic::new("E9146")
                                .arg(
                                    "detail",
                                    format!("`{}` 还没装（需要 {req}）", dep.name),
                                )
                                .note(
                                    "跑 `zl pkg install`（项目）或 `zl pkg install -g`（全局）；\n从注册表按名字安装尚未实现",
                                ),
                        ),
                    }
                    continue;
                }
            }
            let what = if dep.version.is_some() {
                "版本依赖（注册表）尚未实现"
            } else {
                "git 依赖尚未实现"
            };
            diagnostics.push(
                Diagnostic::new("E9146")
                    .arg("detail", format!("`{}`：{what}", dep.name))
                    .note("当前只支持 `path`；将来会支持从注册表按 version 解析"),
            );
            continue;
        }
        let target = dir.join(&dep.path);
        let target_manifest = target.join("zl.toml");
        if !target_manifest.is_file() {
            diagnostics.push(Diagnostic::new("E9146").arg(
                "detail",
                format!(
                    "`{}` 指向的目录里没有 zl.toml：{}",
                    dep.name,
                    target.display()
                ),
            ));
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&target_manifest) {
            if let Ok(m) = parse_manifest(&text) {
                if !m.name.is_empty() && m.name != dep.name {
                    diagnostics.push(Diagnostic::new("E9146").arg(
                        "detail",
                        format!(
                            "依赖名 `{}` 与目标包清单里的名字 `{}` 不一致",
                            dep.name, m.name
                        ),
                    ));
                }
            }
        }
    }

    // keyword 数量上限（软规则，用同一条码但说明清楚）
    if manifest.keywords.len() > 5 {
        diagnostics.push(Diagnostic::new("E9141").arg(
            "detail",
            format!("keywords 有 {} 个（上限 5）", manifest.keywords.len()),
        ));
    }

    Report {
        diagnostics,
        manifest,
        dir: dir.to_path_buf(),
    }
}

fn require_file(dir: &Path, rel: &str, out: &mut Vec<Diagnostic>) {
    if !dir.join(rel).is_file() {
        out.push(
            Diagnostic::new("E9144")
                .arg("path", rel)
                .note(format!("{}：该种类的包必须有这个文件", dir.display())),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_rules() {
        assert!(is_semver("0.1.0"));
        assert!(is_semver("1.2.3-rc.1"));
        assert!(is_semver("1.2.3+build.5"));
        assert!(!is_semver("1.2"));
        assert!(!is_semver("v1.2.3"));
        assert!(!is_semver("1.2.x"));
    }

    #[test]
    fn name_rules() {
        assert!(is_valid_package_name("zhul/bluepill"));
        assert!(is_valid_package_name("github-acme/ssd1306"));
        assert!(is_valid_package_name("dev.example.mysensor/adc-16"));
        assert!(!is_valid_package_name("bluepill")); // 缺命名空间
        assert!(!is_valid_package_name("Zhul/Bluepill")); // 大写
        assert!(!is_valid_package_name("zhul/")); // 空名字
        assert!(!is_valid_package_name("z/ab")); // 命名空间太短
    }

    #[test]
    fn version_requirements() {
        assert!(version_satisfies(">=0.3.0", "0.3.0"));
        assert!(version_satisfies(">=0.3.0", "0.4.1"));
        assert!(!version_satisfies(">=0.4.0", "0.3.0"));
        assert!(version_satisfies("^0.3.0", "0.3.9"));
        assert!(!version_satisfies("^0.3.0", "0.4.0"));
        assert!(version_satisfies("^0.3.0", "0.3.0"));
        assert!(!version_satisfies("^0.0.7", "0.0.8"));
        assert!(version_satisfies("^1.2.0", "1.9.0"));
        assert!(!version_satisfies("^1.2.0", "2.0.0"));
        assert!(version_satisfies("~0.3.1", "0.3.5"));
        assert!(!version_satisfies("~0.3.1", "0.4.0"));
        assert!(version_satisfies("0.3.*", "0.3.7"));
        assert!(!version_satisfies("0.3.*", "0.4.0"));
        assert!(version_satisfies(">=0.2, <0.4", "0.3.0"));
        assert!(!version_satisfies(">=0.2, <0.3", "0.3.0"));
        assert!(version_satisfies("", "0.3.0")); // 没写要求就不拦
    }
}
