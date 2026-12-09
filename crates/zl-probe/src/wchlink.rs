//! **自研 WCH-Link 后端**（`backend = "wchlink"`，探针协议见 [`spec/probes.md`](../../../spec/probes.md) §6.11）。
//!
//! 为什么不走 `probe-rs`：`probe-rs` 0.32 的 WCH-Link 后端在 `GetProbeInfo` 上要求
//! **≥3 字节**的版本负载（`src/probe/wlink/commands.rs:110-120`），而老款 WCH-Link
//! （CH549，固件 2.x 早期）只回 **2 字节** `82 0D 02 <major> <minor>` ⇒ 直接
//! `Invalid payload`（`ch32-rs/wlink` issue #68 的同一台设备、同一串号 `0001A0000001`）。
//! 本模块**自己解析**这个 2 字节版本，并把帧格式、命令码、版本语义逐条钉在代码里。
//!
//! 事实来源（URL + ref + SHA-256 见 `packages/probe/zhul/wchlink/SOURCE`）：
//!
//! * `ch32-rs/wlink`（MIT OR Apache-2.0，commit `626d11a2…`）：
//!   `src/commands/mod.rs`、`src/commands/control.rs`、`src/probe.rs`、
//!   `src/operations.rs`、`src/flash_op.rs`；
//! * `probe-rs` 0.32 的 `src/probe/wlink/`（同一套帧，但版本负载判据更严）；
//! * `ch32-rs/wlink` issue #68（老固件 2 字节版本的**实测原始收发**）。
//!
//! 边界（**实测前不假装**）：
//!
//! * 老款 CH549 变体**不支持 CH32V003**：`wlink` 的
//!   `WchLinkVariant::support_chip` 明确把 `CH32V003` 从 CH549 排除
//!   （`src/probe.rs:74-88`）；issue #42 的实测也是 "CH549 ... CH32V003 ... currently
//!   not supported"。所以本后端的 `flash` / `verify` 在 CH549 上会在**动任何目标芯片之前**
//!   点名 `E9320`（`missing = wch-link-ch32v003`），并把探针回的**原始版本字节**贴出来。
//! * 数据传输端点（`0x02`/`0x82`）与 `flash_op` 只在 WCH-LinkE/LinkW 上验证过；
//!   老款是否具备这两个端点，**以真机描述符为准**（`examples/wchlink_forensics.rs` 打印）。

// 既有布局：本文件的 `#[cfg(test)] mod tests` 在文件中段，后面还有私有辅助函数。
// clippy 1.98 的 `items_after_test_module` 只影响 lint、不影响行为；这里显式放行
// （不改 WCH-Link 的任何逻辑，避免为了一个 lint 搬动上千行代码）。
#![allow(clippy::items_after_test_module)]

use std::fmt;
use std::time::Duration;

use nusb::MaybeFuture;
use nusb::descriptors::TransferType;
use nusb::transfer::{Buffer, Bulk, In, Out};

use zl_diag::Diagnostic;
use zl_pkg::probe::Probe;

use crate::report::{ErrInfo, ErrKind, Report, Value};
use crate::session::{Request, hex_upper};

/// 后端注册表键：`backend = "wchlink"`（不分协议，用缺省值）。
pub const KEY: zl_probe_core::backend::Key =
    zl_probe_core::backend::Key::new("wchlink", zl_probe_core::backend::DEFAULT_PROTOCOL);

/// USB 厂商号（`wlink` 的 `probe::VENDOR_ID`）。
pub const VENDOR_ID: u16 = 0x1a86;
/// USB 产品号（`wlink` 的 `probe::PRODUCT_ID`）。
pub const PRODUCT_ID: u16 = 0x8010;

/// 命令端点 OUT（`wlink` 的 `probe::ENDPOINT_OUT`）。
pub const ENDPOINT_OUT: u8 = 0x01;
/// 命令端点 IN（`wlink` 的 `probe::ENDPOINT_IN`）。
pub const ENDPOINT_IN: u8 = 0x81;
/// 数据端点 OUT（`wlink` 的 `probe::DATA_ENDPOINT_OUT`）。
pub const DATA_ENDPOINT_OUT: u8 = 0x02;
/// 数据端点 IN（`wlink` 的 `probe::DATA_ENDPOINT_IN`）。
pub const DATA_ENDPOINT_IN: u8 = 0x82;

/// 请求帧头（`wlink` `commands/mod.rs:17-23`：`to_raw()` 的 `bytes[0]`）。
pub const REQUEST_MAGIC: u8 = 0x81;
/// 成功应答帧头（`wlink` `commands/mod.rs:37`）。
pub const RESPONSE_MAGIC: u8 = 0x82;
/// 错误应答帧头（与请求同为 `0x81`；`wlink` `commands/mod.rs:30`）。
pub const ERROR_MAGIC: u8 = 0x81;

/// 命令码 `0x01`：设置写入/读取的地址与长度（`wlink` `commands/mod.rs:109-125`）。
pub const CMD_SET_MEMORY_REGION: u8 = 0x01;
/// 命令码 `0x02`：Program（擦除/写 Flash/读内存，子命令见 [`Program`]）。
pub const CMD_PROGRAM: u8 = 0x02;
/// 命令码 `0x03`：设置读内存区域（`wlink` `commands/mod.rs:127-143`）。
pub const CMD_SET_READ_REGION: u8 = 0x03;
/// 命令码 `0x06`：Flash 读写保护（`wlink` `commands/mod.rs:194-240`）。
pub const CMD_CONFIG_CHIP: u8 = 0x06;
/// 命令码 `0x0b`：复位（`wlink` `commands/mod.rs:280-298`）。
pub const CMD_RESET: u8 = 0x0b;
/// 命令码 `0x0c`：设置芯片族与速度（`wlink` `commands/control.rs` / `commands/mod.rs:337`）。
pub const CMD_SET_SPEED: u8 = 0x0c;
/// 命令码 `0x0d`：控制（版本/连接芯片/结束，`wlink` `commands/control.rs`）。
pub const CMD_CONTROL: u8 = 0x0d;
/// 控制子命令 `0x01`：`GetProbeInfo`（`wlink` `commands/control.rs:7-14`）。
pub const CONTROL_GET_PROBE_INFO: u8 = 0x01;
/// 控制子命令 `0x02`：`AttachChip`（`wlink` `commands/control.rs:139-146`）。
pub const CONTROL_ATTACH_CHIP: u8 = 0x02;
/// 控制子命令 `0xff`：`OptEnd`（`wlink` `commands/control.rs:210-217`）。
pub const CONTROL_DETACH: u8 = 0xff;

/// `Program` 子命令（`wlink` `commands/mod.rs:149-190`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Program {
    /// 擦除整片 CodeFlash。
    EraseFlash = 0x01,
    /// 开始写 Flash（数据从数据端点流进来）。
    WriteFlash = 0x02,
    /// 写 Flash 并校验（`wlink` 的 `WriteFlashAndVerify`）。
    WriteFlashAndVerify = 0x04,
    /// 把 `flash_op` 小系统程序写进 SRAM。
    WriteFlashOp = 0x05,
    /// `flash_op` 写完后提交（应答必须是 `0x07`）。
    CommitFlashOp = 0x07,
    /// 结束 Program 流程。
    End = 0x08,
    /// 开始读内存。
    ReadMemory = 0x0c,
}

impl Program {
    /// 子命令字节。
    pub fn byte(self) -> u8 {
        self as u8
    }
}

/// 复位方式（`wlink` `commands/mod.rs:280-298`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Reset {
    /// `QuitReset`：复位并运行（wlink 的 `soft_reset`）。
    Soft = 0x01,
    /// 芯片复位（`wlink` 的 `Reset::Chip`）。
    Chip = 0x02,
    /// 普通复位。
    Normal = 0x03,
}

impl Reset {
    /// 复位子命令字节。
    pub fn byte(self) -> u8 {
        self as u8
    }
}

/// WCH-Link 的联网速度档（`wlink` `commands/mod.rs:300-320`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Speed {
    /// 6 MHz（wlink 缺省）。
    High = 0x01,
    /// 4 MHz。
    Medium = 0x02,
    /// 400 kHz。
    Low = 0x03,
}

impl Speed {
    /// 档位字节。
    pub fn byte(self) -> u8 {
        self as u8
    }
}

/// WCH-Link 硬件变体（`wlink` `probe.rs:22-60`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    /// WCH-Link-CH549（第一代；**不支持 CH32V003**）。
    Ch549,
    /// WCH-LinkE-CH32V305。
    ECh32v305,
    /// WCH-LinkS-CH32V203。
    SCh32v203,
    /// WCH-LinkW-CH32V208。
    WCh32v208,
    /// 固件报了本仓库不认识的值 —— **原样保留**，不猜。
    Unknown(u8),
}

impl Variant {
    /// 从 `GetProbeInfo` 的第 3 个负载字节解析（`wlink` `probe.rs:41-51`）。
    pub fn from_u8(value: u8) -> Variant {
        match value {
            1 => Variant::Ch549,
            2 | 0x12 => Variant::ECh32v305,
            3 => Variant::SCh32v203,
            5 | 0x85 => Variant::WCh32v208,
            other => Variant::Unknown(other),
        }
    }

    /// 规范里的名字。
    pub fn name(self) -> &'static str {
        match self {
            Variant::Ch549 => "WCH-Link-CH549",
            Variant::ECh32v305 => "WCH-LinkE-CH32V305",
            Variant::SCh32v203 => "WCH-LinkS-CH32V203",
            Variant::WCh32v208 => "WCH-LinkW-CH32V208",
            Variant::Unknown(_) => "WCH-Link-unknown",
        }
    }

    /// 这个变体**能不能**碰 CH32V003。
    ///
    /// 出处：`wlink` `src/probe.rs:74-88` 的 `support_chip` —— CH549 明确排除
    /// `CH32V003`（以及 CH32X035 / CH643）。`ch32-rs/wlink` issue #42 的实测：
    /// 第一代 CH549 "I want to flash a CH32V003, which is currently not supported"。
    pub fn supports_ch32v003(self) -> bool {
        !matches!(self, Variant::Ch549)
    }
}

impl fmt::Display for Variant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Variant::Unknown(v) => write!(f, "WCH-Link-unknown(0x{v:02x})"),
            other => f.write_str(other.name()),
        }
    }
}

/// `GetProbeInfo` 的解析结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeInfo {
    /// 版本主字节（原始值，不是十进制版本号）。
    pub major: u8,
    /// 版本次字节。
    pub minor: u8,
    /// 硬件变体；老固件只回 2 字节负载时按 `wlink` 的口径记为 CH549。
    pub variant: Variant,
    /// 探针回的**原始负载**（逐字节，报告里要贴）。
    pub raw_payload: Vec<u8>,
}

impl ProbeInfo {
    /// 从 `GetProbeInfo` 的 **PAYLOAD** 解析。
    ///
    /// 这是本后端与 `probe-rs` 的关键差异：`probe-rs` 要求 `len >= 3`，老固件的
    /// `02 01`（2 字节）直接 `Invalid payload`；这里按 `wlink` 的语义接受 2 字节，
    /// 变体缺省为 [`Variant::Ch549`]（`wlink` `commands/control.rs:186-205`）。
    pub fn from_payload(payload: &[u8]) -> Result<ProbeInfo, Error> {
        if payload.len() < 2 {
            return Err(Error::Length {
                header: 2,
                actual: payload.len(),
                raw: payload.to_vec(),
            });
        }
        let variant = if payload.len() >= 3 {
            Variant::from_u8(payload[2])
        } else {
            Variant::Ch549
        };
        Ok(ProbeInfo {
            major: payload[0],
            minor: payload[1],
            variant,
            raw_payload: payload.to_vec(),
        })
    }

    /// `wlink` 的**单调版本码**（`commands/control.rs:34-66`）：
    /// `packed = 16*major + minor`；`packed < 0x30` 时取 `10*major + minor`，否则 `packed - 12`。
    pub fn version_code(&self) -> u16 {
        let packed = 16 * u16::from(self.major) + u16::from(self.minor);
        if packed < 0x30 {
            10 * u16::from(self.major) + u16::from(self.minor)
        } else {
            packed - 12
        }
    }

    /// 人读版本（`wlink` `display_version`：两个半字节）。
    pub fn display_version(&self) -> (u16, u16) {
        let packed = 16 * u16::from(self.major) + u16::from(self.minor);
        (packed >> 4, packed & 0xF)
    }

    /// `vX.Y`（`wlink` 的显示口径）。
    pub fn display(&self) -> String {
        let (major, minor) = self.display_version();
        format!("v{major}.{minor}")
    }

    /// 原始负载的十六进制（报告用）。
    pub fn raw_hex(&self) -> String {
        hex_upper(&self.raw_payload)
    }
}

/// 探针回的错误原因（`81 <reason> <len> <payload>`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nack {
    /// 原因字节（`0x55` = 协议拒绝，见 `wlink` `commands/mod.rs:33-36`）。
    pub reason: u8,
    /// 原因负载。
    pub payload: Vec<u8>,
    /// 整帧原始字节。
    pub raw: Vec<u8>,
}

/// 协议/传输错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// 打不开设备（`E9321`）。
    Open(String),
    /// USB 传输失败（`E9322` + `reason = io`）。
    Io(String),
    /// 应答不足 3 字节（`E9322` + `reason = timeout`）。
    NotEnough {
        /// 实收字节数。
        got: usize,
        /// 至少需要多少。
        need: usize,
    },
    /// 首字节不是 `0x81`/`0x82`（`E9322` + `reason = unexpected-byte`）。
    InvalidHeader {
        /// 实收首字节。
        first: u8,
        /// 整帧原始字节。
        raw: Vec<u8>,
    },
    /// 帧头声明长度与实际长度不符（`E9322` + `reason = length`）。
    Length {
        /// 帧头声明。
        header: usize,
        /// 实际。
        actual: usize,
        /// 整帧原始字节。
        raw: Vec<u8>,
    },
    /// 探针回 NACK（`E9322` + `reason = nack`）。
    Nack(Nack),
    /// 本后端/本固件不支持（`E9320` + `missing`）。
    Unsupported {
        /// 给人看的一句话。
        what: String,
        /// 稳定的 `missing` 取值。
        missing: &'static str,
        /// 可操作的下一步。
        note: String,
    },
    /// 目标芯片回的值与请求不符（`E9322` + `reason = chip-id` 或 `unexpected-byte`）。
    Target {
        /// 稳定的 `reason`。
        reason: &'static str,
        /// 给人看的说明。
        detail: String,
        /// 原始字节（有就贴）。
        raw: Vec<u8>,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Open(e) => write!(f, "打不开 WCH-Link：{e}"),
            Error::Io(e) => write!(f, "USB 传输失败：{e}"),
            Error::NotEnough { got, need } => {
                write!(f, "探针应答不足（收到 {got} 字节，至少要 {need}）")
            }
            Error::InvalidHeader { first, raw } => write!(
                f,
                "探针应答首字节是 0x{first:02x}，不是 0x81/0x82（原始 {}）",
                hex_upper(raw)
            ),
            Error::Length {
                header,
                actual,
                raw,
            } => write!(
                f,
                "应答帧头声明 {header} 字节负载，实际 {actual}（原始 {}）",
                hex_upper(raw)
            ),
            Error::Nack(n) => write!(
                f,
                "探针回 NACK：reason=0x{:02x} payload={}（原始 {}）",
                n.reason,
                hex_upper(&n.payload),
                hex_upper(&n.raw)
            ),
            Error::Unsupported { what, .. } => f.write_str(what),
            Error::Target { detail, .. } => f.write_str(detail),
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    /// 映射成命令面的点名错误。
    pub fn into_err_info(self) -> ErrInfo {
        match self {
            Error::Open(e) => {
                let mut d = Diagnostic::new("E9321")
                    .arg("backend", "wchlink")
                    .note(format!(
                        "WCH-Link（{VENDOR_ID:04x}:{PRODUCT_ID:04x}）打不开：{e}。\
                         检查 USB 线（要数据线）、`--serial` 是否指对；\
                         Linux 还要 udev 规则。"
                    ));
                d = d.arg("enumerated", enumerated_note());
                ErrInfo::from_diagnostic(ErrKind::HardwareAbsent, d)
            }
            Error::Io(e) => op_failed("io", format!("USB 传输失败：{e}"), Vec::new()),
            Error::NotEnough { got, need } => op_failed(
                "timeout",
                format!("探针没答够：收到 {got} 字节，至少要 {need}（读超时？）"),
                Vec::new(),
            ),
            Error::InvalidHeader { first, raw } => op_failed(
                "unexpected-byte",
                format!("应答首字节 0x{first:02x} 不是 0x81/0x82"),
                raw,
            )
            .with_detail("got", Value::str(format!("0x{first:02x}"))),
            Error::Length {
                header,
                actual,
                raw,
            } => op_failed(
                "length",
                format!("应答帧头声明 {header} 字节负载，实际 {actual}"),
                raw,
            ),
            Error::Nack(n) => op_failed(
                "nack",
                format!(
                    "探针拒绝（reason=0x{:02x}，payload={}）",
                    n.reason,
                    hex_upper(&n.payload)
                ),
                n.raw.clone(),
            )
            .with_detail("reasonByte", Value::str(format!("0x{:02x}", n.reason))),
            Error::Unsupported {
                what,
                missing,
                note,
            } => {
                let d = Diagnostic::new("E9320")
                    .arg("what", "wchlink")
                    .note(format!("{what}\n{note}"));
                ErrInfo::from_diagnostic(ErrKind::BackendUnsupported, d)
                    .with_detail("missing", Value::str(missing))
            }
            Error::Target {
                reason,
                detail,
                raw,
            } => op_failed(reason, detail, raw),
        }
    }
}

/// `E9322`：动手之后失败（`spec/probes.md` §5 的稳定 `reason`）。
fn op_failed(reason: &'static str, message: String, raw: Vec<u8>) -> ErrInfo {
    let d = Diagnostic::new("E9322")
        .arg("what", "wchlink")
        .note(message);
    let mut e = ErrInfo::from_diagnostic(ErrKind::OperationFailed, d)
        .with_detail("reason", Value::str(reason))
        .with_detail("backend", Value::str("wchlink"));
    if !raw.is_empty() {
        e = e.with_detail("raw", Value::str(hex_upper(&raw)));
    }
    e
}

/// 枚举结果的一句话（`E9321` 的 `detail.enumerated`）。
fn enumerated_note() -> String {
    let all = list_devices();
    if all.is_empty() {
        "（USB 上没有 1a86:8010）".to_string()
    } else {
        all.iter()
            .map(|d| d.summary())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// 一个枚举到的 WCH-Link（**不打开**）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    /// 序列号（拿不到就是 `None`）。
    pub serial: Option<String>,
    /// 产品串（如 `WCH-Link`）。
    pub product: Option<String>,
    /// `bcdDevice`（USB 设备版本；与固件版本**不是**一回事）。
    pub device_version: u16,
}

impl Device {
    /// 人读一行。
    pub fn summary(&self) -> String {
        format!(
            "wchlink {} {:04x}:{:04x} serial={} bcdDevice=0x{:04x}",
            self.product.as_deref().unwrap_or("-"),
            VENDOR_ID,
            PRODUCT_ID,
            self.serial.as_deref().unwrap_or("-"),
            self.device_version
        )
    }
}

/// 枚举本机所有 `1a86:8010`（**不打开、不 claim**）。
pub fn list_devices() -> Vec<Device> {
    let Ok(devices) = nusb::list_devices().wait() else {
        return Vec::new();
    };
    devices
        .filter(|d| d.vendor_id() == VENDOR_ID && d.product_id() == PRODUCT_ID)
        .map(|d| Device {
            serial: d.serial_number().map(str::to_string),
            product: d.product_string().map(str::to_string),
            device_version: d.device_version(),
        })
        .collect()
}

/// `present` 判定：USB 上有没有匹配的 WCH-Link（`spec/probes.md` §6.3）。
///
/// `--serial` 给了就要求序列号完全一致；不给就取枚举到的第一台。
pub fn present(_probe: &Probe, serial: Option<&str>) -> (bool, Option<String>) {
    let all = list_devices();
    let found = all
        .iter()
        .find(|d| serial.is_none_or(|want| d.serial.as_deref() == Some(want)))
        .or_else(|| all.first());
    match found {
        Some(d) => (
            serial.is_none_or(|want| d.serial.as_deref() == Some(want)),
            d.serial.clone(),
        ),
        None => (false, None),
    }
}

/// 命令收发的最小传输层（真机是 USB；测试是内存里的假探针）。
pub trait Transport {
    /// 发一帧命令。
    fn write_command(&mut self, frame: &[u8]) -> Result<(), Error>;
    /// 收一帧命令应答；返回实际字节数。
    fn read_command(&mut self, buf: &mut [u8]) -> Result<usize, Error>;
    /// 往数据端点写一块（≤64 B）。
    fn write_data(&mut self, data: &[u8]) -> Result<(), Error>;
    /// 从数据端点读满 `buf.len()`。
    fn read_data(&mut self, buf: &mut [u8]) -> Result<usize, Error>;
}

/// 真机传输：`nusb` + interface 0 的批量端点。
pub struct UsbTransport {
    /// 保持 `Device` 活着（`Interface` 是它的子对象）。
    _device: nusb::Device,
    /// interface 0（WCH-LinkE 的 vendor-specific 复合接口）。
    interface: nusb::Interface,
    /// 端点表（描述符里真的有的那些）。
    endpoints: Vec<u8>,
}

impl fmt::Debug for UsbTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UsbTransport")
            .field("endpoints", &self.endpoints)
            .finish()
    }
}

impl UsbTransport {
    /// 打开（按序列号筛选；`None` = 第一台）。
    pub fn open(serial: Option<&str>) -> Result<UsbTransport, Error> {
        let infos: Vec<_> = nusb::list_devices()
            .wait()
            .map_err(|e| Error::Open(e.to_string()))?
            .filter(|d| d.vendor_id() == VENDOR_ID && d.product_id() == PRODUCT_ID)
            .collect();
        let info = infos
            .iter()
            .find(|d| serial.is_none_or(|want| d.serial_number() == Some(want)))
            .or_else(|| infos.first())
            .ok_or_else(|| {
                Error::Open(format!(
                    "USB 上没有 {VENDOR_ID:04x}:{PRODUCT_ID:04x}（枚举到 {} 台同族）",
                    infos.len()
                ))
            })?;
        let device = info.open().wait().map_err(|e| Error::Open(e.to_string()))?;
        let interface = device
            .claim_interface(0)
            .wait()
            .map_err(|e| Error::Open(format!("claim interface 0 失败：{e}")))?;

        let endpoints: Vec<u8> = interface
            .descriptor()
            .map(|d| {
                d.endpoints()
                    .filter(|ep| ep.transfer_type() == TransferType::Bulk)
                    .map(|ep| ep.address())
                    .collect()
            })
            .unwrap_or_default();

        for ep in [
            ENDPOINT_OUT,
            ENDPOINT_IN,
            DATA_ENDPOINT_OUT,
            DATA_ENDPOINT_IN,
        ] {
            if !endpoints.contains(&ep) {
                return Err(Error::Unsupported {
                    what: format!(
                        "WCH-Link 缺少批量端点 0x{ep:02x}（描述符里只有 {}）",
                        endpoints
                            .iter()
                            .map(|e| format!("0x{e:02x}"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    missing: "usb-endpoint",
                    note: "老款 WCH-Link 可能只暴露命令端点（0x01/0x81）；\
                           数据端点 0x02/0x82 是 WCH-LinkE/LinkW 的烧写路径。\
                           用 `cargo run -p zl-probe --example wchlink_forensics` 打印完整描述符。"
                        .to_string(),
                });
            }
        }

        Ok(UsbTransport {
            _device: device,
            interface,
            endpoints,
        })
    }

    /// 描述符里的端点表（诊断用）。
    pub fn endpoints(&self) -> &[u8] {
        &self.endpoints
    }

    fn endpoint_out(&self, addr: u8) -> Result<nusb::Endpoint<Bulk, Out>, Error> {
        self.interface
            .endpoint::<Bulk, Out>(addr)
            .map_err(|e| Error::Io(format!("取端点 0x{addr:02x} 失败：{e}")))
    }

    fn endpoint_in(&self, addr: u8) -> Result<nusb::Endpoint<Bulk, In>, Error> {
        self.interface
            .endpoint::<Bulk, In>(addr)
            .map_err(|e| Error::Io(format!("取端点 0x{addr:02x} 失败：{e}")))
    }
}

impl Transport for UsbTransport {
    fn write_command(&mut self, frame: &[u8]) -> Result<(), Error> {
        let mut ep = self.endpoint_out(ENDPOINT_OUT)?;
        ep.transfer_blocking(frame.to_vec().into(), COMMAND_TIMEOUT)
            .into_result()
            .map_err(|e| Error::Io(format!("写命令端点失败：{e}")))?;
        Ok(())
    }

    fn read_command(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        let mut ep = self.endpoint_in(ENDPOINT_IN)?;
        let done = ep.transfer_blocking(Buffer::new(buf.len()), COMMAND_TIMEOUT);
        let got = done
            .into_result()
            .map_err(|e| Error::Io(format!("读命令端点失败：{e}")))?;
        let n = got.len().min(buf.len());
        buf[..n].copy_from_slice(&got[..n]);
        Ok(n)
    }

    fn write_data(&mut self, data: &[u8]) -> Result<(), Error> {
        let mut ep = self.endpoint_out(DATA_ENDPOINT_OUT)?;
        ep.transfer_blocking(data.to_vec().into(), DATA_TIMEOUT)
            .into_result()
            .map_err(|e| Error::Io(format!("写数据端点失败：{e}")))?;
        Ok(())
    }

    fn read_data(&mut self, buf: &mut [u8]) -> Result<usize, Error> {
        let mut ep = self.endpoint_in(DATA_ENDPOINT_IN)?;
        let done = ep.transfer_blocking(Buffer::new(buf.len()), DATA_TIMEOUT);
        let got = done
            .into_result()
            .map_err(|e| Error::Io(format!("读数据端点失败：{e}")))?;
        let n = got.len().min(buf.len());
        buf[..n].copy_from_slice(&got[..n]);
        Ok(n)
    }
}

/// 命令超时（`wlink` `usb_device.rs` 缺省 5000 ms；命令帧通常 100 ms 内回，
/// 这里取 1000 ms 以容忍老固件；超时后按 `E9322 + reason = timeout` 点名）。
pub const COMMAND_TIMEOUT: Duration = Duration::from_millis(1000);
/// 数据端点超时（写 1 KB 块 + 等芯片回 4 字节）。
pub const DATA_TIMEOUT: Duration = Duration::from_millis(5000);
/// 复位后等待（`wlink` protocol.md：`0x0b 0x01` 之后 300 ms）。
pub const RESET_DELAY: Duration = Duration::from_millis(300);

/// 组一帧请求：`0x81 CMD LEN PAYLOAD`（`wlink` `commands/mod.rs:17-23`）。
pub fn frame(command: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 3);
    out.push(REQUEST_MAGIC);
    out.push(command);
    out.push(payload.len() as u8);
    out.extend_from_slice(payload);
    out
}

/// 一帧成功应答。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// 应答里的命令码（`raw[1]`）。
    pub command: u8,
    /// 负载（`raw[3..3+len]`）。
    pub payload: Vec<u8>,
    /// 整帧原始字节（报告里要贴）。
    pub raw: Vec<u8>,
}

impl Response {
    /// 解析 `0x82 CMD LEN PAYLOAD`；`0x81` 一律当 NACK。
    ///
    /// **与 `probe-rs` 的区别**：这里只要求 `raw.len() >= 3`，并**严格**要求
    /// `raw.len() == 3 + len`（多一个字节就是 [`Error::Length`]，不静默截断）；
    /// 负载本身可以是 0..=255 字节（老固件的版本负载只有 2 字节）。
    pub fn parse(raw: &[u8]) -> Result<Response, Error> {
        if raw.len() < 3 {
            return Err(Error::NotEnough {
                got: raw.len(),
                need: 3,
            });
        }
        let command = raw[1];
        let len = usize::from(raw[2]);
        if raw.len() != len + 3 {
            return Err(Error::Length {
                header: len,
                actual: raw.len().saturating_sub(3),
                raw: raw.to_vec(),
            });
        }
        match raw[0] {
            RESPONSE_MAGIC => Ok(Response {
                command,
                payload: raw[3..].to_vec(),
                raw: raw.to_vec(),
            }),
            ERROR_MAGIC => Err(Error::Nack(Nack {
                reason: command,
                payload: raw[3..].to_vec(),
                raw: raw.to_vec(),
            })),
            first => Err(Error::InvalidHeader {
                first,
                raw: raw.to_vec(),
            }),
        }
    }
}

/// 一次命令收发（测试里可以直接建一个假 `Transport` 驱动它）。
pub struct WchLink<T: Transport> {
    transport: T,
    /// 探针信息（`get_info` 之后才有）。
    pub info: Option<ProbeInfo>,
    /// 收发流水（`result.frames` 的来源；上限 [`MAX_FRAMES`] 条）。
    pub log: Vec<String>,
}

/// 流水上限（报告不无限膨胀；超出部分显式写 `…`）。
pub const MAX_FRAMES: usize = 64;

impl<T: Transport> WchLink<T> {
    /// 用给定传输层建一个会话。
    pub fn new(transport: T) -> WchLink<T> {
        WchLink {
            transport,
            info: None,
            log: Vec::new(),
        }
    }

    /// 发一帧命令并解析应答。
    pub fn command(&mut self, command: u8, payload: &[u8]) -> Result<Response, Error> {
        let tx = frame(command, payload);
        self.note(format!(
            "TX {} {}",
            hex_upper(&tx),
            describe_command(command, payload)
        ));
        self.transport.write_command(&tx)?;
        let mut buf = [0u8; 256];
        let n = self.transport.read_command(&mut buf)?;
        let rx = &buf[..n];
        self.note(format!("RX {}", hex_upper(rx)));
        Response::parse(rx)
    }

    fn note(&mut self, line: String) {
        if self.log.len() < MAX_FRAMES {
            self.log.push(line);
        } else if self.log.len() == MAX_FRAMES {
            self.log.push("…（更多帧已截断）".to_string());
        }
    }

    /// `GetProbeInfo`（`0x0d/0x01`）。
    pub fn get_info(&mut self) -> Result<ProbeInfo, Error> {
        let resp = self.command(CMD_CONTROL, &[CONTROL_GET_PROBE_INFO])?;
        let info = ProbeInfo::from_payload(&resp.payload)?;
        self.info = Some(info.clone());
        Ok(info)
    }

    /// `SetSpeed`（`0x0c`：芯片族 + 速度档）。
    pub fn set_speed(&mut self, chip_family: u8, speed: Speed) -> Result<(), Error> {
        let resp = self.command(CMD_SET_SPEED, &[chip_family, speed.byte()])?;
        expect_len(&resp, 1)
    }

    /// `AttachChip`（`0x0d/0x02`）：返回（芯片族, chip_id）。
    pub fn attach_chip(&mut self) -> Result<(u8, u32), Error> {
        let resp = self.command(CMD_CONTROL, &[CONTROL_ATTACH_CHIP])?;
        if resp.payload.len() != 5 {
            return Err(Error::Length {
                header: 5,
                actual: resp.payload.len(),
                raw: resp.raw.clone(),
            });
        }
        let family = resp.payload[0];
        let chip_id = u32::from_be_bytes([
            resp.payload[1],
            resp.payload[2],
            resp.payload[3],
            resp.payload[4],
        ]);
        Ok((family, chip_id))
    }

    /// 设置写区域（`0x01`：起始地址 + 长度，u32 大端）。
    pub fn set_write_region(&mut self, address: u32, len: u32) -> Result<(), Error> {
        let mut p = Vec::with_capacity(8);
        p.extend_from_slice(&address.to_be_bytes());
        p.extend_from_slice(&len.to_be_bytes());
        expect_len(&self.command(CMD_SET_MEMORY_REGION, &p)?, 0)
    }

    /// 设置读区域（`0x03`：起始地址 + 长度，u32 大端）。
    pub fn set_read_region(&mut self, address: u32, len: u32) -> Result<(), Error> {
        let mut p = Vec::with_capacity(8);
        p.extend_from_slice(&address.to_be_bytes());
        p.extend_from_slice(&len.to_be_bytes());
        expect_len(&self.command(CMD_SET_READ_REGION, &p)?, 0)
    }

    /// Program 子命令（`0x02`）。
    pub fn program(&mut self, op: Program) -> Result<Response, Error> {
        self.command(CMD_PROGRAM, &[op.byte()])
    }

    /// 擦除整片 CodeFlash（`0x02/0x01`），随后重新 attach（`wlink` `erase_flash`）。
    pub fn erase_flash(&mut self) -> Result<(), Error> {
        expect_len(&self.program(Program::EraseFlash)?, 0)?;
        // wlink 在擦除后重新 AttachChip；失败就点名，不静默继续。
        let _ = self.attach_chip()?;
        Ok(())
    }

    /// 读一块内存：`0x03` 设区域 → `0x02/0x0c` → 数据端点读回 → 每 4 字节翻转
    /// （`wlink` `operations.rs:332-368`：芯片按字回，字节序要翻）。
    pub fn read_memory(&mut self, address: u32, len: u32) -> Result<Vec<u8>, Error> {
        let rounded = len.div_ceil(4) * 4;
        self.set_read_region(address, rounded)?;
        expect_len(&self.program(Program::ReadMemory)?, 0)?;
        let mut out = vec![0u8; rounded as usize];
        let n = self.transport.read_data(&mut out)?;
        if n != rounded as usize {
            return Err(Error::NotEnough {
                got: n,
                need: rounded as usize,
            });
        }
        for chunk in out.chunks_exact_mut(4) {
            chunk.reverse();
        }
        out.truncate(len as usize);
        Ok(out)
    }

    /// 复位（`0x0b`）。
    pub fn reset(&mut self, kind: Reset) -> Result<(), Error> {
        expect_len(&self.command(CMD_RESET, &[kind.byte()])?, 0)?;
        if kind == Reset::Soft {
            std::thread::sleep(RESET_DELAY);
        }
        Ok(())
    }

    /// `OptEnd`（`0x0d/0xff`）：结束会话，让目标恢复运行。
    pub fn detach(&mut self) -> Result<(), Error> {
        expect_len(&self.command(CMD_CONTROL, &[CONTROL_DETACH])?, 0)
    }

    /// 读保护查询（`0x06/0x01`）：`0x01` 保护、`0x02` 未保护。
    pub fn check_read_protect(&mut self) -> Result<u8, Error> {
        let r = self.command(CMD_CONFIG_CHIP, &[0x01])?;
        expect_byte(&r)
    }

    /// 解除读保护（`0x06/0x02`）。
    pub fn unprotect(&mut self) -> Result<(), Error> {
        expect_len(&self.command(CMD_CONFIG_CHIP, &[0x02])?, 0)
    }
}

fn describe_command(command: u8, payload: &[u8]) -> &'static str {
    match (command, payload.first().copied()) {
        (CMD_CONTROL, Some(CONTROL_GET_PROBE_INFO)) => "GetProbeInfo",
        (CMD_CONTROL, Some(CONTROL_ATTACH_CHIP)) => "AttachChip",
        (CMD_CONTROL, Some(CONTROL_DETACH)) => "OptEnd",
        (CMD_SET_SPEED, _) => "SetSpeed",
        (CMD_RESET, Some(0x01)) => "Reset(QuitReset)",
        (CMD_PROGRAM, Some(0x01)) => "EraseFlash",
        (CMD_PROGRAM, Some(0x05)) => "WriteFlashOp",
        (CMD_PROGRAM, Some(0x07)) => "CommitFlashOp",
        (CMD_PROGRAM, Some(0x02)) => "WriteFlash",
        (CMD_PROGRAM, Some(0x08)) => "EndProgram",
        (CMD_PROGRAM, Some(0x0c)) => "ReadMemory",
        (CMD_CONFIG_CHIP, Some(0x01)) => "CheckReadProtect",
        (CMD_CONFIG_CHIP, Some(0x02)) => "Unprotect",
        _ => "command",
    }
}

fn expect_len(resp: &Response, len: usize) -> Result<(), Error> {
    if resp.payload.len() == len {
        Ok(())
    } else {
        Err(Error::Length {
            header: len,
            actual: resp.payload.len(),
            raw: resp.raw.clone(),
        })
    }
}

fn expect_byte(resp: &Response) -> Result<u8, Error> {
    if resp.payload.len() == 1 {
        Ok(resp.payload[0])
    } else {
        Err(Error::Length {
            header: 1,
            actual: resp.payload.len(),
            raw: resp.raw.clone(),
        })
    }
}

/// CH32V003 的 CodeFlash 起始地址（`wlink` `lib.rs` 的 `code_flash_start`）。
pub const CH32V003_FLASH_ORIGIN: u32 = 0x0800_0000;
/// CH32V003 的 CodeFlash 容量：**16 KiB**（芯片包 `wch/ch32v003` 的 `flash_len`；
/// `wchisp` 的 `devices/0x21-CH32V00x.yaml` 也是 `16384`）。
pub const CH32V003_FLASH_LEN: u32 = 16 * 1024;
/// CH32V003 的芯片族号（`wlink` `RiscvChip::CH32V003 = 0x09`）。
pub const CH32V003_FAMILY: u8 = 0x09;
/// CH32V003 的数据包长（`wlink` `lib.rs:434-440`：CH32V003 = 64）。
pub const CH32V003_DATA_PACKET: usize = 64;
/// CH32V003 的 `fastprogram` 块长（`wlink` `lib.rs:462-469`：CH32V003 = 1024）。
pub const CH32V003_WRITE_PACK: usize = 1024;

/// WCH-Link 写 Flash 前要塞进 SRAM 的 `flash_op` 小系统程序（498 B）。
///
/// **逐字节来自** `ch32-rs/wlink` `src/flash_op.rs:350-385`（`pub const CH32V003: [u8; 498]`，
/// MIT OR Apache-2.0，commit `626d11a2…`；副本与 SHA-256 见包的 `SOURCE`）。
/// 这是一个跑在 CH32V003 SRAM 里的 RV32EC 程序：WCH-Link 把待写数据从 USB 收进来，
/// 由它去操作 Flash 控制器（本后端不自己猜 Flash 寄存器序列）。
pub const CH32V003_FLASH_OP: [u8; 498] = include!("wchlink_ch32v003_flash_op.in");

/// 把待写数据切成 `fastprogram` 块（CH32V003：1024 B/块），每块再按 64 B 包发给数据端点，
/// **最后不足 64 B 的包补 `0xFF`**（`wlink` `probe.rs:250-276` 的 `write_data_with_progress`）。
pub fn data_packets(data: &[u8]) -> Vec<Vec<u8>> {
    let mut packets = Vec::new();
    for chunk in data.chunks(CH32V003_WRITE_PACK) {
        for packet in chunk.chunks(CH32V003_DATA_PACKET) {
            let mut p = packet.to_vec();
            if p.len() < CH32V003_DATA_PACKET {
                p.resize(CH32V003_DATA_PACKET, 0xFF);
            }
            packets.push(p);
        }
    }
    packets
}

/// 写 Flash 并收每块 4 字节状态（`wlink` `operations.rs:305-325`）。
///
/// 状态必须是 `41 01 01 04`（`rxbuf[3] == 0x04`）；别的值按 [`Error::Target`] 点名。
pub fn write_flash<T: Transport>(
    link: &mut WchLink<T>,
    address: u32,
    data: &[u8],
) -> Result<(), Error> {
    link.set_write_region(address, data.len() as u32)?;
    link.program(Program::WriteFlashOp)?;
    for packet in data_packets(&CH32V003_FLASH_OP) {
        link.transport.write_data(&packet)?;
    }
    let commit = link.program(Program::CommitFlashOp)?;
    let got = expect_byte(&commit)?;
    if got != 0x07 {
        return Err(Error::Target {
            reason: "unexpected-byte",
            detail: format!("flash_op 提交应答是 0x{got:02x}，期望 0x07"),
            raw: commit.raw,
        });
    }
    link.program(Program::WriteFlash)?;
    for packet in data_packets(data) {
        link.transport.write_data(&packet)?;
        let mut status = [0u8; 4];
        let n = link.transport.read_data(&mut status)?;
        if n != 4 {
            return Err(Error::NotEnough { got: n, need: 4 });
        }
        if status[3] != 0x04 {
            return Err(Error::Target {
                reason: "unexpected-byte",
                detail: format!("写块状态字是 {}，期望末字节 0x04", hex_upper(&status)),
                raw: status.to_vec(),
            });
        }
    }
    link.program(Program::End)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_bytes_match_wlink() {
        assert_eq!(frame(CMD_CONTROL, &[0x01]), vec![0x81, 0x0d, 0x01, 0x01]);
        assert_eq!(frame(CMD_CONTROL, &[0x02]), vec![0x81, 0x0d, 0x01, 0x02]);
        assert_eq!(
            frame(CMD_SET_SPEED, &[0x09, 0x01]),
            vec![0x81, 0x0c, 0x02, 0x09, 0x01]
        );
        assert_eq!(frame(CMD_PROGRAM, &[0x01]), vec![0x81, 0x02, 0x01, 0x01]);
        assert_eq!(frame(CMD_RESET, &[0x01]), vec![0x81, 0x0b, 0x01, 0x01]);
        assert_eq!(
            frame(
                CMD_SET_MEMORY_REGION,
                &[0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x50]
            ),
            vec![
                0x81, 0x01, 0x08, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x50
            ]
        );
    }

    #[test]
    fn two_byte_version_is_accepted() {
        // issue #68 的原始应答：`82 0d 02 02 01`（老固件 v2.1）。
        let r = Response::parse(&[0x82, 0x0d, 0x02, 0x02, 0x01]).unwrap();
        assert_eq!(r.payload, vec![0x02, 0x01]);
        let info = ProbeInfo::from_payload(&r.payload).unwrap();
        assert_eq!(info.major, 2);
        assert_eq!(info.minor, 1);
        assert_eq!(info.variant, Variant::Ch549);
        assert_eq!(info.display(), "v2.1");
        assert_eq!(info.version_code(), 21);
        assert_eq!(info.raw_hex(), "0201");
    }

    #[test]
    fn four_byte_version_parses_variant() {
        // issue #27 的 2.12 原始应答：`82 0d 04 02 0c 01 00`（variant 0x01 = CH549）。
        let r = Response::parse(&[0x82, 0x0d, 0x04, 0x02, 0x0c, 0x01, 0x00]).unwrap();
        let info = ProbeInfo::from_payload(&r.payload).unwrap();
        assert_eq!(info.display(), "v2.12");
        assert_eq!(info.variant, Variant::Ch549);
        // issue #27 的 WCH-LinkE：`82 0d 04 02 0a 12 00`（0x12 归一到 ECh32v305）。
        let e = ProbeInfo::from_payload(&[0x02, 0x0a, 0x12, 0x00]).unwrap();
        assert_eq!(e.variant, Variant::ECh32v305);
        assert_eq!(e.display_version(), (2, 10));
    }

    #[test]
    fn nack_is_named() {
        // `81 55 01 01`：wlink 的 Protocol(0x55) 错误帧。
        let e = Response::parse(&[0x81, 0x55, 0x01, 0x01]).unwrap_err();
        match e {
            Error::Nack(n) => {
                assert_eq!(n.reason, 0x55);
                assert_eq!(n.payload, vec![0x01]);
                assert_eq!(n.raw, vec![0x81, 0x55, 0x01, 0x01]);
            }
            other => panic!("期望 NACK，得到 {other:?}"),
        }
    }

    #[test]
    fn length_mismatch_is_named_not_silently_truncated() {
        let e = Response::parse(&[0x82, 0x0d, 0x04, 0x02, 0x01]).unwrap_err();
        assert!(matches!(
            e,
            Error::Length {
                header: 4,
                actual: 2,
                ..
            }
        ));
        // 多出来的尾巴也不接受（参考实现同样要求 `len == resp[3..].len()`）。
        let e = Response::parse(&[0x82, 0x0d, 0x02, 0x02, 0x01, 0x00]).unwrap_err();
        assert!(matches!(
            e,
            Error::Length {
                header: 2,
                actual: 3,
                ..
            }
        ));
    }

    #[test]
    fn invalid_header_is_named() {
        let e = Response::parse(&[0x55, 0x0d, 0x00]).unwrap_err();
        assert!(matches!(e, Error::InvalidHeader { first: 0x55, .. }));
        let e = Response::parse(&[0x82, 0x0d]).unwrap_err();
        assert!(matches!(e, Error::NotEnough { got: 2, need: 3 }));
    }

    #[test]
    fn ch32v003_range_and_packets() {
        assert_eq!(CH32V003_FLASH_LEN, 16 * 1024);
        assert_eq!(CH32V003_FLASH_ORIGIN, 0x0800_0000);
        let data = vec![0xAAu8; 2128];
        let packets = data_packets(&data);
        assert_eq!(packets.len(), 34); // 1024+1024+80 → 16+16+2 个 64 B 包
        assert!(packets.iter().all(|p| p.len() == 64));
        assert_eq!(packets[33][..16], [0xAA; 16]);
        assert!(packets[33][16..].iter().all(|&b| b == 0xFF), "末包补 0xFF");
    }

    #[test]
    fn ch32v003_flash_op_is_the_reference_blob() {
        assert_eq!(CH32V003_FLASH_OP.len(), 498);
        // wlink `src/flash_op.rs:352` 的头 8 字节。
        assert_eq!(
            &CH32V003_FLASH_OP[..8],
            &[0x11, 0x11, 0x22, 0xcc, 0x26, 0xca, 0x02, 0xc8]
        );
    }

    #[test]
    fn ch549_is_named_as_not_supporting_ch32v003() {
        let info = ProbeInfo::from_payload(&[0x02, 0x01]).unwrap();
        assert!(!info.variant.supports_ch32v003());
        let e = Error::Unsupported {
            what: "CH549 不支持 CH32V003".into(),
            missing: "wch-link-ch32v003",
            note: "换 WCH-LinkE".into(),
        };
        let info = e.into_err_info();
        assert_eq!(
            info.detail.get("missing"),
            Some(&Value::str("wch-link-ch32v003"))
        );
    }

    #[test]
    fn version_code_matches_wlink_formula() {
        // wlink `commands/control.rs:52-66`：2.15 → 35；3.0（原始 2.16）→ 36；3.6（原始 2.22）→ 42。
        let mk = |major, minor| ProbeInfo {
            major,
            minor,
            variant: Variant::ECh32v305,
            raw_payload: vec![major, minor],
        };
        assert_eq!(mk(2, 15).version_code(), 35);
        assert_eq!(mk(2, 16).display_version(), (3, 0));
        assert_eq!(mk(2, 16).version_code(), 36);
        assert_eq!(mk(2, 22).display_version(), (3, 6));
        assert_eq!(mk(2, 22).version_code(), 42);
    }
}

// ─────────────────────── 命令面：`zl probe <能力>` 的实现 ───────────────────────

/// 执行一次 WCH-Link 动作（`zl` 只负责把命令面事实递进来）。
///
/// 顺序（每步都进 `report.steps`）：产物/范围预检 → `--dry-run` 到此为止（**不打开 USB**）
/// → 打开设备 → `GetProbeInfo`（贴**原始版本字节**）→ 变体/固件支持检查（CH549 不支持
/// CH32V003 ⇒ `E9320`）→ attach → 擦/写/读回/复位。
pub fn run(
    req: &Request<'_>,
    probe: &Probe,
    chip: Option<&crate::facts::ChipInfo>,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    let (present, serial) = present(probe, req.serial);
    report.probe.present = present;
    report.probe.serial = serial.clone();
    report.target.chip = req
        .chip
        .map(str::to_string)
        .or_else(|| chip.map(|c| c.name.clone()));
    report.target.core = chip.and_then(|c| c.cpu.clone());
    report.set("backend", Value::str("wchlink"));
    report.set("protocol", Value::str("wch-link-usb-bulk"));
    report.set(
        "probeModel",
        Value::str("WCH-Link（自研协议，不经 probe-rs）"),
    );

    match req.cap {
        "flash" => flash(req, chip, report),
        "verify" => verify(req, chip, report),
        "erase" => erase(req, chip, report),
        "reset" => reset(req, report),
        other => Err(Error::Unsupported {
            what: format!("wchlink 后端不实现能力 `{other}`"),
            missing: "capability",
            note:
                "能力面只有 flash / verify / reset / erase；halt/run/step/regs/bp/read/write/debug \
                   不声明（WCH-Link 的公开命令面里没有这些语义的安全实现）。"
                    .to_string(),
        }
        .into_err_info()),
    }
}

fn flash(
    req: &Request<'_>,
    chip: Option<&crate::facts::ChipInfo>,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    let (path, data) = req.require_bin(
        "WCH-Link 只烧 `.bin`（地址来自芯片包）",
        "先 `zl build` 出 app.bin 再指过来",
    )?;
    let (origin, flash_len) = target_facts(req, chip, &data)?;
    report.set("artifact", Value::str(path.display().to_string()));
    report.set("bytes", Value::int(data.len() as i64));
    report.set("addr", Value::str(format!("0x{origin:08X}")));

    if req.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set(
            "plan",
            Value::str(format!(
                "WCH-Link 自研协议：flash {} 字节 → 0x{origin:08X}（CH32V003，擦整片 + 写 + 校验）；\
                 烧完自动 reset-run",
                data.len()
            )),
        );
        report.set("afterFlash", Value::str("reset-run"));
        report.set("leftHalted", Value::bool(false));
        report.step("dry-run", true, 0);
        if req.text {
            println!(
                "将执行：WCH-Link 自研协议 flash {} 字节 → 0x{origin:08X}（CH32V003，擦整片 + 写 + 校验）；\
                 烧完自动 reset-run",
                data.len()
            );
        }
        return Ok(());
    }

    let mut link = open_link(req, report)?;
    let info = link.get_info().map_err(|e| e.into_err_info())?;
    publish_info(report, &info);
    check_variant(&info)?;

    let result = (|| -> Result<(), ErrInfo> {
        let t = std::time::Instant::now();
        attach_ch32v003(&mut link).map_err(|e| e.into_err_info())?;
        report.step("attach-chip", true, ms(t));

        let t = std::time::Instant::now();
        let protect = link.check_read_protect().map_err(|e| e.into_err_info())?;
        report.set("readProtect", Value::str(protect_name(protect)));
        if protect == 0x01 {
            link.unprotect().map_err(|e| e.into_err_info())?;
            link.attach_chip().map_err(|e| e.into_err_info())?;
        }
        report.step("check-protect", true, ms(t));

        let t = std::time::Instant::now();
        link.erase_flash().map_err(|e| e.into_err_info())?;
        report.step("erase-flash", true, ms(t));

        let t = std::time::Instant::now();
        write_flash(&mut link, origin, &data).map_err(|e| e.into_err_info())?;
        report.step("write-flash", true, ms(t));

        let t = std::time::Instant::now();
        link.reset(Reset::Soft).map_err(|e| e.into_err_info())?;
        report.step("reset-run", true, ms(t));
        report.set("afterFlash", Value::str("reset-run"));
        report.set("leftHalted", Value::bool(false));
        report.set("flashLen", Value::int(i64::from(flash_len)));
        report.set("pageSize", Value::int(CH32V003_DATA_PACKET as i64));
        report.set("writePack", Value::int(CH32V003_WRITE_PACK as i64));
        Ok(())
    })();

    finish(link, report, result)
}

fn verify(
    req: &Request<'_>,
    chip: Option<&crate::facts::ChipInfo>,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    let (path, want) = req.require_bin(
        "WCH-Link 只比对 `.bin`（地址来自芯片包）",
        "先 `zl build` 出 app.bin 再指过来",
    )?;
    let (origin, flash_len) = target_facts(req, chip, &want)?;
    report.set("artifact", Value::str(path.display().to_string()));
    report.set("bytes", Value::int(want.len() as i64));
    report.set("addr", Value::str(format!("0x{origin:08X}")));
    report.set("flashLen", Value::int(i64::from(flash_len)));

    if req.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set(
            "plan",
            Value::str(format!(
                "WCH-Link 自研协议：读回 0x{origin:08X} 起 {} 字节，逐字节比对 app.bin",
                want.len()
            )),
        );
        report.step("dry-run", true, 0);
        if req.text {
            println!(
                "将执行：WCH-Link 自研协议 verify 0x{origin:08X} 起 {} 字节（读回逐字节比对）",
                want.len()
            );
        }
        return Ok(());
    }

    let mut link = open_link(req, report)?;
    let info = link.get_info().map_err(|e| e.into_err_info())?;
    publish_info(report, &info);
    check_variant(&info)?;

    let result = (|| -> Result<(), ErrInfo> {
        let t = std::time::Instant::now();
        attach_ch32v003(&mut link).map_err(|e| e.into_err_info())?;
        report.step("attach-chip", true, ms(t));

        let t = std::time::Instant::now();
        let got = link
            .read_memory(origin, want.len() as u32)
            .map_err(|e| e.into_err_info())?;
        report.step("verify-readback", true, ms(t));

        let (mismatches, first_bad) = crate::verify::compare_readback(
            &[(u64::from(origin), want.clone())],
            &[(u64::from(origin), got)],
        );
        report.set("mismatches", Value::int(mismatches as i64));
        report.set("readbackChecked", Value::bool(true));
        report.set("verifyMethod", Value::str("wch-link-readback"));

        let t = std::time::Instant::now();
        let _ = link.reset(Reset::Soft);
        report.step("reset-run", true, ms(t));
        report.set("leftHalted", Value::bool(false));

        if let Some((addr, expect, actual)) = first_bad {
            return Err(op_failed(
                "unexpected-byte",
                format!(
                    "读回有 {mismatches} 个字节与产物不一致（首个 0x{addr:08X}：期望 {expect:02X}，实际 {actual:02X}）"
                ),
                Vec::new(),
            )
            .with_detail("mismatches", Value::int(mismatches as i64))
            .with_detail(
                "firstMismatch",
                Value::str(format!("0x{addr:08X}: want {expect:02X}, got {actual:02X}")),
            ));
        }
        Ok(())
    })();

    finish(link, report, result)
}

fn erase(
    req: &Request<'_>,
    chip: Option<&crate::facts::ChipInfo>,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    let (origin, flash_len) = target_facts(req, chip, &[])?;
    report.set("addr", Value::str(format!("0x{origin:08X}")));
    report.set("flashLen", Value::int(i64::from(flash_len)));

    if req.addr.is_some() || req.len.is_some() {
        return Err(Error::Unsupported {
            what: "WCH-Link 不支持按范围擦除（`--addr` / `--len`）".to_string(),
            missing: "erase-range",
            note: "协议里只有整片 `EraseFlash`（0x02/0x01）；按范围擦需要页大小这个数据手册事实，\
                   本后端不猜。去掉 `--addr/--len` 就是整片擦。"
                .to_string(),
        }
        .into_err_info());
    }

    if req.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set(
            "plan",
            Value::str("WCH-Link 自研协议：整片擦除 CH32V003 CodeFlash"),
        );
        report.step("dry-run", true, 0);
        if req.text {
            println!("将执行：WCH-Link 自研协议 erase（整片 CodeFlash）");
        }
        return Ok(());
    }

    let mut link = open_link(req, report)?;
    let info = link.get_info().map_err(|e| e.into_err_info())?;
    publish_info(report, &info);
    check_variant(&info)?;

    let result = (|| -> Result<(), ErrInfo> {
        let t = std::time::Instant::now();
        attach_ch32v003(&mut link).map_err(|e| e.into_err_info())?;
        link.erase_flash().map_err(|e| e.into_err_info())?;
        link.reset(Reset::Soft).map_err(|e| e.into_err_info())?;
        report.step("erase-flash", true, ms(t));
        report.set("leftHalted", Value::bool(false));
        Ok(())
    })();

    finish(link, report, result)
}

fn reset(req: &Request<'_>, report: &mut Report) -> Result<(), ErrInfo> {
    if req.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set(
            "plan",
            Value::str("WCH-Link 自研协议：Reset(QuitReset) 复位并运行"),
        );
        report.step("dry-run", true, 0);
        if req.text {
            println!("将执行：WCH-Link 自研协议 reset（0x0b/0x01，复位并运行）");
        }
        return Ok(());
    }

    let mut link = open_link(req, report)?;
    let info = link.get_info().map_err(|e| e.into_err_info())?;
    publish_info(report, &info);

    let result = (|| -> Result<(), ErrInfo> {
        let t = std::time::Instant::now();
        link.reset(Reset::Soft).map_err(|e| e.into_err_info())?;
        report.step("reset-run", true, ms(t));
        report.set("reset", Value::str("run"));
        report.set("leftHalted", Value::bool(false));
        Ok(())
    })();

    finish(link, report, result)
}

/// 打开设备、登记一步 `open-probe`。
fn open_link(req: &Request<'_>, report: &mut Report) -> Result<WchLink<UsbTransport>, ErrInfo> {
    let t = std::time::Instant::now();
    let transport = UsbTransport::open(req.serial).map_err(|e| {
        report.step("open-probe", false, ms(t));
        e.into_err_info()
    })?;
    report.step("open-probe", true, ms(t));
    Ok(WchLink::new(transport))
}

/// 把版本/型号写进报告（**原始字节**必须能看见）。
fn publish_info(report: &mut Report, info: &ProbeInfo) {
    let mut map = std::collections::BTreeMap::new();
    map.insert("major".to_string(), Value::int(i64::from(info.major)));
    map.insert("minor".to_string(), Value::int(i64::from(info.minor)));
    map.insert("display".to_string(), Value::str(info.display()));
    map.insert(
        "versionCode".to_string(),
        Value::int(i64::from(info.version_code())),
    );
    map.insert("variant".to_string(), Value::str(info.variant.name()));
    map.insert(
        "variantByte".to_string(),
        Value::str(match info.variant {
            Variant::Unknown(v) => format!("0x{v:02x}"),
            _ => "0x01".to_string(),
        }),
    );
    map.insert("rawPayload".to_string(), Value::str(info.raw_hex()));
    report.set("probeInfo", Value::Map(map));
    report.set("firmware", Value::str(info.display()));
    report.set("versionRaw", Value::str(info.raw_hex()));
    report.set("variant", Value::str(info.variant.name()));
}

/// CH549 不支持 CH32V003 ⇒ **动目标之前**点名；错误里贴原始版本字节。
fn check_variant(info: &ProbeInfo) -> Result<(), ErrInfo> {
    if info.variant.supports_ch32v003() {
        return Ok(());
    }
    Err(Error::Unsupported {
        what: format!(
            "{}（固件 {}，原始版本字节 {}）不支持 CH32V003",
            info.variant,
            info.display(),
            info.raw_hex()
        ),
        missing: "wch-link-ch32v003",
        note: "出处：ch32-rs/wlink 的 `WchLinkVariant::support_chip` 明确把 CH32V003 从 \
               CH549 排除（src/probe.rs:74-88）；issue #42 的实测也是第一代 CH549 \
               \"CH32V003 ... currently not supported\"。升级 CH549 固件也**不会**补上这条\
               （wlink 最新代码仍然排除）；换 WCH-LinkE / WCH-LinkW，或改用 SWIO bit-bang \
               编程器（例如 ch32v003fun 的 Pico/ESP32 方案）。目标芯片没有被写过。"
            .to_string(),
    }
    .into_err_info())
}

/// `SetSpeed` + `AttachChip`，NACK 重试（`wlink` `operations.rs:39-73` 的 4 次）。
fn attach_ch32v003(link: &mut WchLink<UsbTransport>) -> Result<(u8, u32), Error> {
    link.set_speed(CH32V003_FAMILY, Speed::High)?;
    let mut last = None;
    for attempt in 0..4 {
        match link.attach_chip() {
            Ok((family, chip_id)) => {
                if family != CH32V003_FAMILY {
                    return Err(Error::Target {
                        reason: "chip-id",
                        detail: format!(
                            "探针报的芯片族是 0x{family:02x}（chip_id=0x{chip_id:08X}），\
                             不是 CH32V003 的 0x{CH32V003_FAMILY:02x}"
                        ),
                        raw: vec![family],
                    });
                }
                return Ok((family, chip_id));
            }
            Err(e) => {
                last = Some(e);
                if attempt < 3 {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }
    }
    Err(last.unwrap_or(Error::NotEnough { got: 0, need: 1 }))
}

/// 目标事实：只支持 CH32V003（16 KiB @ 0x08000000），事实来自芯片包；
/// 拿不到芯片包就点名，不猜。
fn target_facts(
    req: &Request<'_>,
    chip: Option<&crate::facts::ChipInfo>,
    data: &[u8],
) -> Result<(u32, u32), ErrInfo> {
    let chip = chip.ok_or_else(|| {
        Error::Unsupported {
            what: "没有芯片包：WCH-Link 的 Flash 范围检查不能跳过".to_string(),
            missing: "chip-package",
            note: "在 `zl.toml` 的依赖里加 `wch/ch32v003`（或板级包 \
                   `wch/ch32v003f4p6_evt`），让 `--chip` 落到这颗芯片上。"
                .to_string(),
        }
        .into_err_info()
    })?;
    if !chip.name.to_ascii_lowercase().contains("ch32v003")
        && !req
            .chip
            .is_some_and(|c| c.to_ascii_lowercase().contains("ch32v003"))
    {
        return Err(Error::Unsupported {
            what: format!(
                "WCH-Link 后端只有 CH32V003 的 `flash_op`（本包已按 CH32V003 固定），目标却是 {}",
                chip.name
            ),
            missing: "wch-link-flash-op",
            note: "别的 WCH 芯片需要各自的 `flash_op` 小系统程序；本后端不套用 CH32V003 的。"
                .to_string(),
        }
        .into_err_info());
    }
    if chip.len == 0 {
        return Err(Error::Unsupported {
            what: format!("芯片包 `{}` 没有声明 `flash_len`", chip.name),
            missing: "chip-package",
            note: "没有 Flash 范围就不做写入（E9304 的意义就是不跳过范围检查）。".to_string(),
        }
        .into_err_info());
    }
    let origin = req.addr.unwrap_or(chip.origin);
    if origin != CH32V003_FLASH_ORIGIN {
        return Err(Error::Unsupported {
            what: format!(
                "WCH-Link 的 CH32V003 `flash_op` 只覆盖 0x{CH32V003_FLASH_ORIGIN:08X} 起；\
                 请求的是 0x{origin:08X}"
            ),
            missing: "wch-link-flash-op-alt",
            note: "wlink 还有一份 `CH32V003_ALT`（0x0000_0000 起），本后端未入库；\
                   地址改用 0x0800_0000，或补入库那份 blob。"
                .to_string(),
        }
        .into_err_info());
    }
    if !data.is_empty() {
        let end = u64::from(origin) + data.len() as u64;
        let limit = u64::from(chip.origin) + u64::from(chip.len);
        if end > limit || u64::from(origin) < u64::from(chip.origin) {
            return Err(crate::session::outside_flash(format!(
                "产物 {} 字节写到 0x{origin:08X} 会越过芯片 Flash 窗口 \
                 0x{:08X}..0x{limit:08X}（{} 字节）",
                data.len(),
                chip.origin,
                chip.len
            )));
        }
    }
    Ok((origin, chip.len))
}

/// 收尾：流水写进 `result.frames`，尽力 `OptEnd`（失败只记 `detachError`，不覆盖主结果）。
fn finish(
    mut link: WchLink<UsbTransport>,
    report: &mut Report,
    result: Result<(), ErrInfo>,
) -> Result<(), ErrInfo> {
    report.set(
        "frames",
        Value::List(link.log.iter().cloned().map(Value::str).collect()),
    );
    match link.detach() {
        Ok(()) => report.set("detached", Value::bool(true)),
        Err(e) => report.set("detachError", Value::str(e.to_string())),
    }
    result
}

fn protect_name(byte: u8) -> &'static str {
    match byte {
        0x01 => "read-protected",
        0x02 => "read-unprotected",
        _ => "unknown",
    }
}

fn ms(t: std::time::Instant) -> u64 {
    t.elapsed().as_millis() as u64
}
