//! **内置包**：装好 `zl` 就自带的包，物化到 `$ZL_HOME/packages/`（类似 npm 的全局包）。
//!
//! 做法与运行时源码一致（`zl-rt` 把 `zl_rt_bare.c` 等 `include_str!` 进二进制）：包的内容
//! **就是仓库里的那些文件**，编译进二进制，因此"自带"不依赖发行包里是否拷了目录。
//!
//! 为什么主流探针必须自带：烧写是"第一次上板"就会用到的动作。如果它要求用户先写一个包、
//! 再声明依赖，那等于把门槛设在了最不该设的地方。ST-Link / J-Link / CMSIS-DAP 属于
//! "装上就该能用"的一类；**自定义探针**仍然走同一套包机制（写一个 `kind = "probe"` 的包即可）。

use std::path::Path;

/// 一个内置包：名字 + 若干文件（相对路径, 内容）。
pub struct Builtin {
    /// 包名（`命名空间/名字`）。
    pub name: &'static str,
    /// 文件表。
    pub files: &'static [(&'static str, &'static str)],
}

/// 内置探针包（`packages/probe/**` 是唯一来源，这里只是把内容嵌进二进制）。
pub const BUILTIN_PROBES: &[Builtin] = &[
    Builtin {
        name: "zhul/stlink",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/stlink/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/stlink/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/stlink/README.md"),
            ),
        ],
    },
    Builtin {
        name: "zhul/jlink",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/jlink/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/jlink/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/jlink/README.md"),
            ),
        ],
    },
    Builtin {
        name: "zhul/probe-rs",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/probe-rs/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/probe-rs/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/probe-rs/README.md"),
            ),
        ],
    },
    Builtin {
        name: "zhul/dap",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/dap/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/dap/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/dap/README.md"),
            ),
        ],
    },
    // 串口引导后端（R4）：`backend = "serial-bootloader"`，动作由 `zl` 自己实现。
    // **不嵌 `vendor/*.md`**（那是 60 KB + 832 KB 的研究资料，运行时用不到）：
    // 物化出来的包里只有包元数据 + README + SOURCE，逐帧依据仍在仓库的同名目录下。
    Builtin {
        name: "zhul/stm32-an3155",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/stm32-an3155/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/stm32-an3155/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/stm32-an3155/README.md"),
            ),
            (
                "SOURCE",
                include_str!("../../../packages/probe/zhul/stm32-an3155/SOURCE"),
            ),
        ],
    },
    // UF2 拖入后端（R5）：`backend = "uf2"`（RP2040 / RP2350），动作同样由 `zl` 自己实现 ——
    // 把产物打成 `.uf2`，剩下的"拖进 BOOTSEL 盘"由用户与 ROM 引导完成。
    // 同样**不嵌 `vendor/`**（那是上游规范与官方工具的原文，用来复核事实，运行时用不到）。
    Builtin {
        name: "zhul/uf2",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/uf2/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/uf2/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/uf2/README.md"),
            ),
            (
                "SOURCE",
                include_str!("../../../packages/probe/zhul/uf2/SOURCE"),
            ),
        ],
    },
    // ESP32-C3 的 ROM 串口引导（R15）：`backend = "serial-bootloader"` + `protocol = "esp-rom"`，
    // 动作同样由 `zl` 自己实现（SLIP 帧 + SYNC/FLASH_*，逐帧照 espressif/esptool v4.8.1 的原文）。
    // 同样**不嵌 `vendor/`**（那是 20 万字节的上游原文，用来离线复核事实，运行时用不到）。
    Builtin {
        name: "zhul/esp32c3-serial",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/esp32c3-serial/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/esp32c3-serial/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/esp32c3-serial/README.md"),
            ),
            (
                "SOURCE",
                include_str!("../../../packages/probe/zhul/esp32c3-serial/SOURCE"),
            ),
        ],
    },
    // GD32VF103 的系统存储器串口引导（2026-10-19）：`backend = "serial-bootloader"` + 缺省协议
    // `an3155` —— 帧与 ST 那条逐条同构（同步 7F/79、命令码 + 它的反码、79/1F、XOR 校验和、
    // 31 写块、44 擦除、21 跳转），差异只在设备声明的命令表与收尾方式，**实现一行没改**。
    // 同样**不嵌 `vendor/`**（那是厂商手册与 AN 的原文摘录，用来离线复核事实，运行时用不到）。
    Builtin {
        name: "zhul/gd32vf103-usart",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/gd32vf103-usart/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/gd32vf103-usart/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/gd32vf103-usart/README.md"),
            ),
            (
                "SOURCE",
                include_str!("../../../packages/probe/zhul/gd32vf103-usart/SOURCE"),
            ),
        ],
    },
    // WCH 的 ISP 串口下载（R15 家族）：`backend = "serial-bootloader"` + `protocol = "wch-isp"`，
    // 动作同样由 `zl` 自己实现（`57 AB` 请求帧 / `55 AA` 应答帧 + `0xA1`..`0xAB` 命令码，
    // 逐帧照 ch32-rs/wchisp 的原文，另有第二份独立实现交叉核对）。
    // 同样**不嵌 `vendor/`**（那是上游原文，用来离线复核事实，运行时用不到）。
    Builtin {
        name: "zhul/wch-isp",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/wch-isp/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/wch-isp/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/wch-isp/README.md"),
            ),
            (
                "SOURCE",
                include_str!("../../../packages/probe/zhul/wch-isp/SOURCE"),
            ),
        ],
    },
    // STC8H 板载 USB-ISP（`backend = "usb-hid"` + `protocol = "stc-usb"`）：字节走 HID 64 B
    // 报告，协议逐字段照 stc8usb.py v0.2（MIT，见包 `SOURCE` 与 `vendor/`）。
    // 与上面几条同理**不嵌 `vendor/`**（那是 MIT 原文件，用来离线复核事实，运行时用不到）。
    Builtin {
        name: "zhul/stc-usb-isp",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/stc-usb-isp/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/stc-usb-isp/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/stc-usb-isp/README.md"),
            ),
            (
                "SOURCE",
                include_str!("../../../packages/probe/zhul/stc-usb-isp/SOURCE"),
            ),
        ],
    },
    // AVR 的 STK500(v1) 串口烧写（Optiboot / Arduino UNO）：帧与逐字节校验都在
    // `crates/zl-probe/src/avr_stk500.rs`，每型号事实在芯片包的 `[boot.stk500]`。
    // 与上面几条同理**不嵌 `vendor/`**（avrdude / Optiboot / avr-libc 的原文只用来核对事实）。
    Builtin {
        name: "zhul/avr-stk500",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/avr-stk500/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/avr-stk500/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/avr-stk500/README.md"),
            ),
            (
                "SOURCE",
                include_str!("../../../packages/probe/zhul/avr-stk500/SOURCE"),
            ),
        ],
    },
    // STC8H8K64U 的**串口** ISP（`backend = "serial-bootloader"` + `protocol = "stc-isp"`）：
    // 协议照手册 §8.2（印刷 p.797-799），帧与逐帧断言在 `crates/zl-stc-isp`。
    // 与上面几条同理**不嵌 `vendor/`**（手册摘录只用来离线复核事实）。
    Builtin {
        name: "zhul/stc-isp",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/stc-isp/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/stc-isp/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/stc-isp/README.md"),
            ),
            (
                "SOURCE",
                include_str!("../../../packages/probe/zhul/stc-isp/SOURCE"),
            ),
        ],
    },
    // ESP32-C6 的 ROM 串口下载（`backend = "serial-bootloader"` + `protocol = "esp-rom"`）：
    // 与 C3 同后端不同型号（C6 额外声明 `read`），每型号事实在芯片包的 `[boot.esp-rom]`。
    Builtin {
        name: "zhul/esp32c6-serial",
        files: &[
            (
                "zl.toml",
                include_str!("../../../packages/probe/zhul/esp32c6-serial/zl.toml"),
            ),
            (
                "probe.toml",
                include_str!("../../../packages/probe/zhul/esp32c6-serial/probe.toml"),
            ),
            (
                "README.md",
                include_str!("../../../packages/probe/zhul/esp32c6-serial/README.md"),
            ),
            (
                "SOURCE",
                include_str!("../../../packages/probe/zhul/esp32c6-serial/SOURCE"),
            ),
        ],
    },
];

/// 把内置探针包物化到 `home/packages/<命名空间>/<名字>/`。
///
/// 只写**内容不同**的文件（重复调用是幂等的），返回实际写入的包名。
pub fn install_builtin_probes(home: &Path) -> Result<Vec<String>, String> {
    let mut written = Vec::new();
    for b in BUILTIN_PROBES {
        let (ns, name) = b
            .name
            .split_once('/')
            .ok_or_else(|| format!("内置包名不合法：{}", b.name))?;
        let dir = home.join("packages").join(ns).join(name);
        std::fs::create_dir_all(&dir).map_err(|e| format!("建目录 {} 失败：{e}", dir.display()))?;
        let mut touched = false;
        for (rel, content) in b.files {
            let path = dir.join(rel);
            let same = std::fs::read_to_string(&path)
                .map(|old| old == *content)
                .unwrap_or(false);
            if !same {
                std::fs::write(&path, content)
                    .map_err(|e| format!("写 {} 失败：{e}", path.display()))?;
                touched = true;
            }
        }
        if touched {
            written.push(b.name.to_string());
        }
    }
    Ok(written)
}

/// 内置包里有没有这个名字。
pub fn has_builtin(name: &str) -> bool {
    BUILTIN_PROBES.iter().any(|b| b.name == name)
}
