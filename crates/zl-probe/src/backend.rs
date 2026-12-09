//! **后端注册表的装配点**：把 `probe.toml` 的 `(backend, protocol)` 接到具体实现。
//!
//! 机制（[`Registry`] / [`Key`] / [`Entry`] / [`Handler`]）在 [`zl_probe_core::backend`] 里；本模块只做两件事：
//!
//! 1. 定义 [`Implementation`] —— `zl` 用来分发的**闭集标签**（每个变体对应一个 crate/模块）；
//! 2. [`builtin()`] —— 把内核自带的后端与四个独立 crate 的实现**登记**进同一张表。
//!
//! 为什么实现 crate 不自己登记：厂商 crate 只导出自己的 [`Key`]（例如 [`zl_uf2::KEY`]），
//! 登记集中在**组合根**（本 crate）。于是依赖方向始终是
//! `厂商 crate → zl-probe-core`、`zl-probe → 厂商 crate`，**没有环**；
//! 而 `zl` 不再写死 `match backend { … }`，只查这张表（见 `crates/zl/src/probe.rs`）。
//!
//! 加一个后端 = 加一个独立 crate + 在 [`builtin`] 里加一行；`zl` 的命令面、报告、错误码不动。

use std::sync::OnceLock;

pub use zl_probe_core::backend::{DEFAULT_PROTOCOL, Entry, Handler, Key, Registry};

/// `zl` 用来分发的标签：一个变体 = 一个实现 crate/模块。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Implementation {
    /// 本机 USB 原生后端（`zl-probe` 的 `native`，`probe-rs` 库）。
    Native,
    /// ST AN3155 串口引导（`zl-probe-core` 的 `serial_bootloader`，缺省协议）。
    An3155,
    /// UF2 拖入（`zl-uf2`）。
    Uf2,
    /// ESP32-C3 ROM 串口下载（`zl-esp-rom`）。
    EspRom,
    /// WCH ISP 串口下载（`zl-wch-isp`）。
    WchIsp,
    /// 自研 WCH-Link 后端（`zl-probe` 的 `wchlink`，自己解 USB 批量帧）。
    WchLink,
    /// AVR 的 STK500(v1) 串口烧写（`zl-probe` 的 `avr_stk500`，自己拼帧、自己核校验）。
    AvrStk500,
    /// STC ISP 串口下载（`zl-stc-isp`，`46 B9` 包络 + `7F` 握手 + `01/05/03/22/02`）。
    StcIsp,
    /// **STC8H 板载 USB-ISP**（`zl-stc-usb`，`backend = "usb-hid"` + `protocol = "stc-usb"`）：
    /// 同一个 `46 B9` 包络，但走 **USB HID 64 B 报告**、命令是 `00/03/32/02/FF`
    /// （参考实现 `stc8usb.py` v0.2，MIT）。
    StcUsb,
}

impl Implementation {
    /// 实现的名字（诊断/测试用；与 [`Entry::implementation`] 同源）。
    pub fn as_str(self) -> &'static str {
        match self {
            Implementation::Native => "zl-probe::native",
            Implementation::An3155 => "zl-probe-core::serial_bootloader",
            Implementation::Uf2 => "zl-uf2",
            Implementation::EspRom => "zl-esp-rom",
            Implementation::WchIsp => "zl-wch-isp",
            Implementation::WchLink => "zl-probe::wchlink",
            Implementation::AvrStk500 => "zl-probe::avr_stk500",
            Implementation::StcIsp => "zl-stc-isp",
            Implementation::StcUsb => "zl-stc-usb",
        }
    }
}

impl Handler for Implementation {
    fn implementation(self) -> &'static str {
        self.as_str()
    }
}

/// 内置后端注册表（进程内只装配一次）。
///
/// 登记的九个键**一个都不能少**：少一个 ⇒ 对应 `probe.toml` 在运行时点名
/// `E9320`（"没有注册实现"），而不会静默回退到缺省协议。
pub fn builtin() -> &'static Registry<Implementation> {
    static REGISTRY: OnceLock<Registry<Implementation>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut r = Registry::new();
        r.register(Entry::new(crate::native::KEY, Implementation::Native));
        r.register(Entry::new(
            crate::serial_bootloader::KEY,
            Implementation::An3155,
        ));
        r.register(Entry::new(crate::uf2::KEY, Implementation::Uf2));
        r.register(Entry::new(crate::esp_rom::KEY, Implementation::EspRom));
        r.register(Entry::new(crate::wch_isp::KEY, Implementation::WchIsp));
        r.register(Entry::new(crate::wchlink::KEY, Implementation::WchLink));
        r.register(Entry::new(
            crate::avr_stk500::KEY,
            Implementation::AvrStk500,
        ));
        r.register(Entry::new(crate::stc_isp::KEY, Implementation::StcIsp));
        r.register(Entry::new(crate::stc_usb::KEY, Implementation::StcUsb));
        r
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 每个键逐个可解析，且标签与实现名对得上（`probe.toml` 的取值就是键）。
    #[test]
    fn every_builtin_backend_resolves_to_its_implementation() {
        let r = builtin();
        for (backend, protocol, want) in [
            ("probe-rs", DEFAULT_PROTOCOL, Implementation::Native),
            ("serial-bootloader", "an3155", Implementation::An3155),
            ("uf2", DEFAULT_PROTOCOL, Implementation::Uf2),
            ("serial-bootloader", "esp-rom", Implementation::EspRom),
            ("serial-bootloader", "wch-isp", Implementation::WchIsp),
            ("wchlink", DEFAULT_PROTOCOL, Implementation::WchLink),
            ("serial-bootloader", "stk500", Implementation::AvrStk500),
            ("serial-bootloader", "stc-isp", Implementation::StcIsp),
            ("usb-hid", "stc-usb", Implementation::StcUsb),
        ] {
            let e = r
                .resolve(backend, protocol)
                .unwrap_or_else(|| panic!("`{backend}`/`{protocol}` 必须已注册"));
            assert_eq!(e.handler, want, "`{backend}`/`{protocol}` 的实现");
            assert_eq!(
                e.implementation(),
                want.as_str(),
                "实现名要与标签一致：`{backend}`/`{protocol}`"
            );
        }
        assert_eq!(r.len(), 9, "内置后端恰好九条（多一条少一条都要在这里说清）");
    }

    /// 表里没有的组合**点名**（`None`），绝不回退到缺省协议。
    #[test]
    fn unknown_combinations_are_named_not_defaulted() {
        let r = builtin();
        assert!(r.resolve("uf2", "esp-rom").is_none(), "非串口后端没有协议");
        assert!(r.resolve("probe-rs", "wch-isp").is_none());
        assert!(r.resolve("serial-bootloader", "nope").is_none());
        assert!(r.resolve("nope", DEFAULT_PROTOCOL).is_none());
    }

    /// 键集合排序稳定，便于诊断逐项对账。
    #[test]
    fn keys_are_stable() {
        assert_eq!(
            builtin().keys(),
            vec![
                Key::new("probe-rs", DEFAULT_PROTOCOL),
                Key::new("serial-bootloader", "an3155"),
                Key::new("serial-bootloader", "esp-rom"),
                Key::new("serial-bootloader", "stc-isp"),
                Key::new("serial-bootloader", "stk500"),
                Key::new("serial-bootloader", "wch-isp"),
                Key::new("uf2", DEFAULT_PROTOCOL),
                Key::new("usb-hid", "stc-usb"),
                Key::new("wchlink", DEFAULT_PROTOCOL),
            ]
        );
    }

    /// `zl-pkg` 认的每个后端取值都在表里（两边取值漂移会在这里红）。
    #[test]
    fn registry_covers_every_package_backend_value() {
        use zl_pkg::probe::{Backend, Protocol};
        for backend in [
            Backend::ProbeRs,
            Backend::SerialBootloader,
            Backend::Uf2,
            Backend::WchLink,
            Backend::UsbHid,
        ] {
            let protocols: &[Protocol] = match backend {
                Backend::SerialBootloader => &[
                    Protocol::An3155,
                    Protocol::EspRom,
                    Protocol::WchIsp,
                    Protocol::Stk500,
                    Protocol::StcIsp,
                ],
                Backend::UsbHid => &[Protocol::StcUsb],
                _ => &[Protocol::An3155],
            };
            for protocol in protocols {
                assert!(
                    builtin()
                        .resolve(backend.as_str(), protocol.as_str())
                        .is_some(),
                    "`{}/{}` 没有注册实现",
                    backend.as_str(),
                    protocol.as_str()
                );
            }
        }
    }
}
