//! **STC8H 板载 USB-ISP 烧写后端**（`backend = "usb-hid"` + `protocol = "stc-usb"`）。
//!
//! 这块板（STC8H8K64U 最小系统）的唯一下载口是**芯片内置的 USB Bootloader**：Mac 上枚举成
//! HID 设备 `USB-ISP`（`34BF:1001`，接口类 `0x03`，端点 `0x84 IN` / `0x04 OUT`，各 64 B）。
//! 本 crate 是它的**主机侧协议 + macOS IOKit 传输**，与 `zl-stc-isp`（串口 ISP）并列：
//! 命令面、报告、错误码都同一套，差别只有"字节从哪条线出去"。
//!
//! ## 协议出处与许可（**MIT，必须署名**）
//!
//! 帧格式、命令码与**每个命令的 data 布局**逐字段来自下面这份**社区**实现（STC 官方只公开了
//! VID `0x34BF`，**没有**公开 bootloader 的 PID 与主机侧帧格式 —— 见 `docs/15` §S68.3）：
//!
//! | 项 | 值 |
//! | --- | --- |
//! | 文件 | `stc8usb.py` **v0.2**（`USD Programming Tool for STC8H8KxxU`） |
//! | 作者 | **Stefan Wagner（wagiminator）** |
//! | 仓库 | <https://github.com/wagiminator/MCU-Flash-Tools>（文件 `stc8usb.py`） |
//! | 固定 commit | `f72f516c37895aad7adcd208f30416ef45e7a214` |
//! | 文件 SHA-256 | `3490bc647f7da238ebfcdc60128377fb4e2a483450f1094a31b736441bc1f4b7` |
//! | 许可证 | **MIT License**（`LICENSE` SHA-256 `fb35acd344f33080e37caf3309eea6d230cb2dc651ba73e46c122bda795c72e7`） |
//!
//! 本 crate 是**按协议事实独立重写的 Rust 实现**（不复制、不翻译它的 Python 代码，也不做
//! 构建依赖），出处、许可证与逐条事实见探针包
//! `packages/probe/zhul/stc-usb-isp/SOURCE`；MIT 的署名要求在该文件与本节同时满足。
//! 参考实现的原文件入库在 `packages/probe/zhul/stc-usb-isp/vendor/stc8usb.py`（逐字节相同，
//! 先核 SHA-256 再用），它的 MIT 许可证全文在 `vendor/stc8usb-LICENSE`。
//!
//! ## 协议（每个常量都指名参考实现的函数/行）
//!
//! | 事实 | 值 | 出处（`stc8usb.py` v0.2） |
//! | --- | --- | --- |
//! | HID 报告 | **64 B**，短帧补 `0x00` | `STC_HID_SIZE = 64`、`paddata(block, STC_HID_SIZE, 0x00)` |
//! | 包络 | `46 B9` ＋ code(1) ＋ size(2, **大端**) ＋ data ＋ parity(2, 大端) ＋ `16` | `transmit()`，`size = len(data) + 6` |
//! | 方向字节 code | 主机→芯片 `6A`；芯片→主机 `68` | `STC_TX_CODE = 0x6a` / `STC_RX_CODE = 0x68` |
//! | parity | `code + size_hi + size_lo + Σdata`（u16 回绕，**大端**） | `transmit()`：`parity = STC_TX_CODE + (size >> 8) + (size & 0xff)` 再逐字节加 |
//! | 应答载荷 | `reply[5 : size-1]`（长度 `size - 6`） | `receive()` |
//! | `INIT 0x00` | data = `00`（1 B） | `connect()`：`transmit([STC_CMD_INIT])` |
//! | `BAUD_SET 0x01` | data = `01 00 00 00 00 00 00 80`（8 B，dummy） | `connect()` |
//! | `BAUD_CHECK 0x05` | data = `05 00 00 5A A5`（5 B） | `connect()` |
//! | `ERASE 0x03` | data = `03 00 00 5A A5`（5 B），应答 `data[0] == 03` | `erase()` |
//! | `WRITE 0x32` / `WRITE_CONT 0x02` | data = `32|02 地址高 地址低 5A A5 代码…`（≤128 B 代码），应答 `data[0] == 02` | `writeflash()` |
//! | `OPTIONS 0x04` | data = `04 00 00 5A A5` ＋ 24 B ＋ 频率(4, 大端) ＋ trim(3) ＋ 9 B | `setfreq()` |
//! | `EXIT 0xFF` | data = `FF`（1 B），**不等应答**（参考实现发完就关设备） | `disconnect()` |
//! | 芯片 ID | INIT 应答 `data[20..22]`（大端）；`0xF784` = STC8H8K64U | `connect()`：`int.from_bytes(reply[20:22])` |
//! | FOSC | INIT 应答 `data[1..5]`（大端，`0xFFFFFFFF` = 未校准） | `connect()` |
//! | 版本 | INIT 应答 `data[17]`（`高4.低4`）、`data[18]`（字母）、`data[22] & 0x0F` | `connect()` |
//! | 写块 | 先把镜像补 `0xFF` 到 **128 B**，再按 ≤128 B 分块 | `writeflash()`：`paddata(data, STC_PAGE_SIZE, 0xff)` |
//! | `OPTIONS` 的两个常量块 | 24 B / 9 B（见 [`OPTIONS_BLOCK1`] / [`OPTIONS_BLOCK2`]） | `STC_BLOCK_OPTIONS1/2` |
//! | 选项字节快照 | INIT 应答 `data[9..12] + data[15..17]` | 镜像 v0.1（`cw1997/MCU-Flash-Tools`）的 `self.options` |
//!
//! ## 真机交叉验证（**就是我们自己采到的字节，不是抄的**）
//!
//! 2026-10-20 用 `tools/probe-stc-usb-isp --init` 在同一台 Mac 上采到：
//!
//! * 请求：`46 B9 6A 00 07 00 00 71 16`（补 0 到 64 B）；
//! * 应答：`46 B9 68 00 3C … 17 4B 16 00 00`（64 B 报告，帧本体 62 B）。
//!
//! 本 crate 的 [`checksum`] 用**双向**验证过：请求侧 `6A + 00 + 07 + 00 = 0x0071` 与线上
//! `00 71` 一致；应答侧 `68 + 00 + 3C + Σ54 B = 0x174B` 与线上 `17 4B` 一致。两个固定向量
//! 都进了单元测试（[`tests::init_request_matches_hardware_bytes`] /
//! [`tests::init_reply_parses_and_checksums_like_hardware`]），**不是**"按实现抄一份"。
//!
//! ## 三条硬规矩
//!
//! * **不猜**：命令的 data 布局只从上面那份参考实现逐字段抄；参考实现没有的命令（读 Flash）
//!   本 crate **不编** —— 见下面的"不能做的事"；
//! * **不静默**：每条异常路径都带码 + 稳定 `detail.reason`（`no-device` / `open-failed` /
//!   `timeout` / `framing` / `length` / `checksum` / `unexpected-byte` / `chip-id-mismatch` / `io`）；
//! * **每帧可查**：[`Isp::frames`] 记下线上每一帧的**帧本体**字节与它占几个 64 B 报告，
//!   报告里给 `result.frames` / `rawRequest` / `rawResponse`。
//!
//! ## 不能做的事（如实写，不假装）
//!
//! * **这套协议没有"读 Flash"的命令**。参考实现 v0.2 的 8 条命令里没有读，第二实现
//!   （`grigorig/stcgal`，GPL-3.0，只作交叉核对）也没有 —— ⇒ 本后端**不做逐字节读回比对**，
//!   `verify` 是"应答全对 + 芯片身份复核"，报告里 `readbackChecked = false`
//!   **明写**，绝不把"写命令返回 `02`"说成"读回一致"。
//! * **不发 `OPTIONS 0x04`**：写选项字节会改时钟/复位脚/加密位，改错会锁芯片。本 crate 只有
//!   [`options_payload`] 这个**纯函数**（为了把布局入库并加断言），**任何会话都不会调用它**；
//!   报告固定 `optionsTouched = false`。
//! * **只烧应用区**：`03` 是整片用户 Flash 擦除（参考实现 `erase()`），不碰选项字节、不碰
//!   bootloader 区（那在芯片固化 ROM 里）。
//!
//! ## 失败不会变砖
//!
//! 这套 Bootloader 在芯片的**系统 ROM** 里，主机侧任何失败都只是"这一次没写进去"：
//! 拔掉 USB → **P3.2 接地 + 重新上电**（冷启动）就重新进 ISP（STC8H 手册 §5.1.2，
//! PDF p.150 / 印刷 p.128）。所以本后端在**中途失败时不发 `EXIT`** —— 让芯片留在 ISP 里，
//! 用户可以立刻重来，而不是去跑一个写了一半的程序。

use std::time::Duration;

use zl_diag::Diagnostic;

pub mod hex;
pub mod run;

#[cfg(target_os = "macos")]
pub mod iohid;

pub use run::run;

use zl_probe_core::backend::Key;
use zl_probe_core::report::{ErrInfo, ErrKind, Value};

/// 后端注册表键：`backend = "usb-hid"` + `protocol = "stc-usb"`。
pub const KEY: Key = Key::new("usb-hid", "stc-usb");

// ───────────────────────────── 协议常量 ─────────────────────────────

/// STC 的 USB VID（USB-IF 分配，STC8H 手册 §24.3 PDF p.930：十进制 13503 = `0x34BF`；
/// 参考实现 `STC_VID = 0x34bf`；真机 `ioreg` / `hidutil` 实测一致）。
pub const VID: u16 = 0x34BF;
/// bootloader 的 PID（参考实现 `STC_PID = 0x1001`；STC 官方**没有**公开，真机实测 `34BF:1001`）。
pub const PID: u16 = 0x1001;
/// USB HID 报告长度（参考实现 `STC_HID_SIZE = 64`；真机描述符 `wMaxPacketSize=64`）。
pub const REPORT_SIZE: usize = 64;
/// 包络起始字（参考实现 `STC_PREFIX = 0x46`，第二字节 `PREFIX ^ 0xFF`）。
pub const PREFIX: [u8; 2] = [0x46, 0xB9];
/// 主机→芯片的方向字节（参考实现 `STC_TX_CODE = 0x6a`）。
pub const DIR_HOST: u8 = 0x6A;
/// 芯片→主机的方向字节（参考实现 `STC_RX_CODE = 0x68`）。
pub const DIR_MCU: u8 = 0x68;
/// 包络结束字节（参考实现 `STC_SUFFIX = 0x16`）。
pub const SUFFIX: u8 = 0x16;
/// `5A`：写/擦命令参数里的分隔字节（参考实现 `STC_BREAK`，第二字节是它的反码 `A5`）。
pub const BREAK: u8 = 0x5A;
/// `INIT 0x00`：识别芯片（返回芯片 ID / FOSC / 版本 / 选项字节快照）。
pub const CMD_INIT: u8 = 0x00;
/// `BAUD_SET 0x01`：参考实现发的是 dummy（`… 0x80`），本后端**照发**（见 [`Isp::handshake`]）。
pub const CMD_BAUD_SET: u8 = 0x01;
/// `WRITE_CONT 0x02`：写块命令，也是**写应答的 `data[0]`**。
pub const CMD_WRITE_CONT: u8 = 0x02;
/// `ERASE 0x03`：擦除（参考实现是整片用户 Flash）。
pub const CMD_ERASE: u8 = 0x03;
/// `OPTIONS 0x04`：写选项字节。**本后端绝不发**（见模块头）。
pub const CMD_OPTIONS: u8 = 0x04;
/// `BAUD_CHECK 0x05`：参考实现握手时发一次，本后端**照发**（见 [`Isp::handshake`]）。
pub const CMD_BAUD_CHECK: u8 = 0x05;
/// `WRITE 0x32`：**第一块**写命令（注意不是串口 ISP 的 `0x22`）。
pub const CMD_WRITE: u8 = 0x32;
/// `EXIT 0xFF`：让芯片离开 ISP、跑用户程序（参考实现发完就关设备，不等应答）。
pub const CMD_EXIT: u8 = 0xFF;

/// 一条写命令最多带的代码字节数（参考实现 `STC_PAGE_SIZE = 128`）。
pub const PAGE_SIZE: usize = 128;
/// 镜像补齐用的填充字节（参考实现 `paddata(data, STC_PAGE_SIZE, 0xff)`）。
pub const PAD_BYTE: u8 = 0xFF;
/// 一条普通命令的等待上限（参考实现 `STC_TIMEOUT = 1000` ms）。
pub const COMMAND_TIMEOUT: Duration = Duration::from_millis(1000);
/// 擦除的等待上限（整片擦，留足余量）。
pub const ERASE_TIMEOUT: Duration = Duration::from_millis(3000);
/// 写一块的等待上限（参考实现用同一个 1000 ms）。
pub const WRITE_TIMEOUT: Duration = Duration::from_millis(1000);
/// 轮询设备的间隔（`--dry-run` 之外，`open` 之前的有界等待用）。
pub const POLL_INTERVAL: Duration = Duration::from_millis(100);
/// 默认等设备出现的上限（用户可能刚好没进下载模式）。
pub const DEFAULT_POLL: Duration = Duration::from_millis(1500);

/// `OPTIONS` 的第一段（参考实现 `STC_BLOCK_OPTIONS1`，24 B）。
///
/// **只用于断言布局**：本后端不发 `OPTIONS`（见模块头），这个常量入库是为了
/// "布局可复核"，而不是"准备写它"。
pub const OPTIONS_BLOCK1: [u8; 24] = [
    0xFF, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0xFF,
];
/// `OPTIONS` 的第二段（参考实现 `STC_BLOCK_OPTIONS2`，9 B）。
pub const OPTIONS_BLOCK2: [u8; 9] = [0xFF, 0xFF, 0xFF, 0xFF, 0x3E, 0xBF, 0xAF, 0xF7, 0xFE];

// ───────────────────────────── 芯片表（参考实现 STC_DEVICES） ─────────────────────────────

/// 一颗芯片的静态事实（全部来自参考实现 `STC_DEVICES` 的表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Device {
    /// INIT 应答里的芯片 ID（大端 16 位）。
    pub id: u16,
    /// 型号名。
    pub name: &'static str,
    /// 用户 Flash 字节数（参考实现 `flash_size`；STC8H8K64U = 65024 = `0xFE00`）。
    pub flash_size: u32,
}

/// 参考实现认识的全部型号（`STC_DEVICES`，5 条，顺序照原文件）。
pub const DEVICES: [Device; 5] = [
    Device {
        id: 0xF781,
        name: "STC8H8K16U",
        flash_size: 16384,
    },
    Device {
        id: 0xF782,
        name: "STC8H8K32U",
        flash_size: 32768,
    },
    Device {
        id: 0xF783,
        name: "STC8H8K60U",
        flash_size: 61440,
    },
    Device {
        id: 0xF784,
        name: "STC8H8K64U",
        flash_size: 65024,
    },
    Device {
        id: 0xF785,
        name: "STC8H8K48U",
        flash_size: 49152,
    },
];

/// 本探针包**只服务**的那颗芯片：STC8H8K64U（真机 INIT 应答 `F7 84` 实测）。
pub const TARGET: Device = Device {
    id: 0xF784,
    name: "STC8H8K64U",
    flash_size: 65024,
};

/// 系统里现在有没有 `34BF:1001`（`zl probe list` 的 `present` 字段用）。
///
/// **只枚举，不打开**：打开是 [`iohid::Transport::open`] 的事，这里不抢设备。
/// 非 macOS 恒为 `false`（本后端只有 macOS 的 HID 路径）。
pub fn present() -> bool {
    #[cfg(target_os = "macos")]
    {
        iohid::present(VID, PID)
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// 按芯片 ID 查型号（不在表里返回 `None`，调用方点名，不猜）。
pub fn device(id: u16) -> Option<&'static Device> {
    DEVICES.iter().find(|d| d.id == id)
}

/// 型号名；不认识就写 `未知型号（0x????）`（**不编**）。
pub fn device_name(id: u16) -> String {
    match device(id) {
        Some(d) => d.name.to_string(),
        None => format!("未知型号（0x{id:04X}）"),
    }
}

// ───────────────────────────── 帧编码 / 解析 ─────────────────────────────

/// 16 位大端校验和：`code + size_hi + size_lo + Σdata`（u16 回绕），`size = data.len() + 6`。
///
/// 出处：参考实现 `transmit()` 的
/// `parity = STC_TX_CODE + (size >> 8) + (size & 0xff)` 再逐字节加 data。
/// **线上双向验证**：真机 INIT 请求 `6A + 00 + 07 + 00 = 0x0071`（线上 `00 71`）、
/// 真机 INIT 应答 `68 + 00 + 3C + Σ54 B = 0x174B`（线上 `17 4B`）。
pub fn checksum(dir: u8, data: &[u8]) -> u16 {
    let size = (data.len() + 6) as u16;
    let mut sum = u32::from(dir) + u32::from(size >> 8) + u32::from(size & 0xFF);
    for &b in data {
        sum += u32::from(b);
    }
    (sum & 0xFFFF) as u16
}

/// 造一帧主机→芯片的**帧本体**（不含补到 64 B 的 `0x00`）：
/// `46 B9 6A size(大端) data parity(大端) 16`。
pub fn frame(data: &[u8]) -> Vec<u8> {
    frame_with(DIR_HOST, data)
}

/// 造一帧指定方向的本体（测试夹具用它造芯片→主机的帧）。
pub fn frame_with(dir: u8, data: &[u8]) -> Vec<u8> {
    let size = (data.len() + 6) as u16;
    let sum = checksum(dir, data);
    let mut out = Vec::with_capacity(data.len() + 8);
    out.extend_from_slice(&PREFIX);
    out.push(dir);
    out.extend_from_slice(&size.to_be_bytes());
    out.extend_from_slice(data);
    out.extend_from_slice(&sum.to_be_bytes());
    out.push(SUFFIX);
    out
}

/// 把帧本体补到 64 B 的整数倍（补 `0x00`），返回**要发的 HID 报告个数**。
///
/// 为什么不是"一帧就是一个报告"：参考实现里一条 128 B 的写命令是
/// `3 + 2 + 128 + 2 + 1 = 136` B，再补到 192 B（3 个 64 B 报告）——
/// 也就是说**大帧本来就跨多个 HID 报告**，设备侧按 `size` 字段重组。
/// 真机描述符的 `wMaxPacketSize = 64` 与我们实测的 `in=64 out=64` 也印证这一点。
pub fn pad_frame(frame: &[u8]) -> Vec<u8> {
    let reports = frame.len().div_ceil(REPORT_SIZE);
    let mut out = vec![0u8; reports * REPORT_SIZE];
    out[..frame.len()].copy_from_slice(frame);
    out
}

/// 应答解析失败的原因（每一条都点名到字节位置）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplyError {
    /// 起始字不是 `46 B9`。
    Prefix {
        /// 实际收到的两个字节（不足补 0）。
        got: [u8; 2],
    },
    /// 方向字节不是 `68`。
    Direction {
        /// 实际收到的方向字节。
        got: u8,
    },
    /// `size` 小于 6（连自己的包络都装不下）或大于报告长度。
    Length {
        /// 线上 `size` 字段。
        size: u16,
        /// 收到多少字节可用。
        have: usize,
    },
    /// 结束字节不是 `16`。
    Suffix {
        /// 线上实际字节。
        got: u8,
    },
    /// 校验和不符。
    Checksum {
        /// 按定义算出来的值。
        want: u16,
        /// 线上实际收到的值。
        got: u16,
    },
}

impl std::fmt::Display for ReplyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReplyError::Prefix { got } => {
                write!(f, "起始字不是 46 B9（收到 {:02X} {:02X}）", got[0], got[1])
            }
            ReplyError::Direction { got } => write!(f, "方向字节不是 68（收到 {got:02X}）"),
            ReplyError::Length { size, have } => write!(
                f,
                "size 字段 {size} 不合法（合法范围 6..={}，收到 {have} B）",
                have.saturating_sub(2)
            ),
            ReplyError::Suffix { got } => write!(f, "结束字节不是 16（收到 {got:02X}）"),
            ReplyError::Checksum { want, got } => {
                write!(f, "校验和不符：期望 {want:04X}，收到 {got:04X}")
            }
        }
    }
}

/// 一条芯片→主机的应答（**帧本体**，不含补到 64 B 的 `0x00`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// 方向字节（正常是 [`DIR_MCU`]）。
    pub code: u8,
    /// 载荷（长度 = `size - 6`）。
    pub data: Vec<u8>,
    /// 帧本体（长度 = `size + 2`）。
    pub raw: Vec<u8>,
    /// 线上 `size` 字段。
    pub size: u16,
}

/// 解析一个 64 B 输入报告（允许尾部有 `0x00` 补齐）。
pub fn parse_reply(report: &[u8]) -> Result<Reply, ReplyError> {
    if report.len() < 5 || report[0] != PREFIX[0] || report[1] != PREFIX[1] {
        let mut got = [0u8; 2];
        got[0] = report.first().copied().unwrap_or(0);
        got[1] = report.get(1).copied().unwrap_or(0);
        return Err(ReplyError::Prefix { got });
    }
    if report[2] != DIR_MCU {
        return Err(ReplyError::Direction { got: report[2] });
    }
    let size = u16::from_be_bytes([report[3], report[4]]);
    let total = size as usize + 2;
    if size < 6 || total > report.len() {
        return Err(ReplyError::Length {
            size,
            have: report.len(),
        });
    }
    let payload = &report[5..5 + (size as usize - 6)];
    let got = u16::from_be_bytes([report[size as usize - 1], report[size as usize]]);
    let want = checksum(DIR_MCU, payload);
    if got != want {
        return Err(ReplyError::Checksum { want, got });
    }
    let suffix = report[size as usize + 1];
    if suffix != SUFFIX {
        return Err(ReplyError::Suffix { got: suffix });
    }
    Ok(Reply {
        code: report[2],
        data: payload.to_vec(),
        raw: report[..total].to_vec(),
        size,
    })
}

// ───────────────────────────── 命令载荷（逐字段照参考实现） ─────────────────────────────

/// `INIT 0x00` 的 data：`00`（1 B）。
pub fn init_payload() -> Vec<u8> {
    vec![CMD_INIT]
}

/// `BAUD_SET 0x01` 的 data：`01 00 00 00 00 00 00 80`（8 B，参考实现的 dummy）。
///
/// **会发**（由 [`Isp::handshake`] 发，与参考实现 `connect()` 同序）：真机上"只发 INIT
/// 就 ERASE"收不到应答，见 `docs/15` §S69。
pub fn baud_set_payload() -> Vec<u8> {
    vec![CMD_BAUD_SET, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80]
}

/// `BAUD_CHECK 0x05` 的 data：`05 00 00 5A A5`（5 B）。**会发**（同 [`Isp::handshake`]）。
pub fn baud_check_payload() -> Vec<u8> {
    vec![CMD_BAUD_CHECK, 0x00, 0x00, BREAK, BREAK ^ 0xFF]
}

/// `ERASE 0x03` 的 data：`03 00 00 5A A5`（5 B）。整片用户 Flash。
pub fn erase_payload() -> Vec<u8> {
    vec![CMD_ERASE, 0x00, 0x00, BREAK, BREAK ^ 0xFF]
}

/// 写一块的 data：`cmd 地址高 地址低 5A A5 代码…`。
///
/// `cmd` 是 [`CMD_WRITE`]（第一块）或 [`CMD_WRITE_CONT`]（后续块）。
pub fn write_payload(cmd: u8, addr: u16, code: &[u8]) -> Vec<u8> {
    let [hi, lo] = addr.to_be_bytes();
    let mut out = Vec::with_capacity(5 + code.len());
    out.extend_from_slice(&[cmd, hi, lo, BREAK, BREAK ^ 0xFF]);
    out.extend_from_slice(code);
    out
}

/// `EXIT 0xFF` 的 data：`FF`（1 B）。
pub fn exit_payload() -> Vec<u8> {
    vec![CMD_EXIT]
}

/// `OPTIONS 0x04` 的 data（**本后端绝不发**，只为布局可复核）：
/// `04 00 00 5A A5` ＋ 24 B ＋ 频率(4, 大端) ＋ trim(3) ＋ 9 B。
pub fn options_payload(freq_hz: u32, trim: [u8; 3]) -> Vec<u8> {
    let mut out = Vec::with_capacity(45);
    out.extend_from_slice(&[CMD_OPTIONS, 0x00, 0x00, BREAK, BREAK ^ 0xFF]);
    out.extend_from_slice(&OPTIONS_BLOCK1);
    out.extend_from_slice(&freq_hz.to_be_bytes());
    out.extend_from_slice(&trim);
    out.extend_from_slice(&OPTIONS_BLOCK2);
    out
}

/// 把镜像补到 [`PAGE_SIZE`] 的整数倍（补 [`PAD_BYTE`]），与参考实现的 `paddata` 一致。
pub fn pad_image(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    if !out.is_empty() && out.len() % PAGE_SIZE != 0 {
        out.resize(out.len().div_ceil(PAGE_SIZE) * PAGE_SIZE, PAD_BYTE);
    }
    out
}

/// 计划里的一帧（`--dry-run` 与真跑**共用**同一份 [`SessionPlan`]，不两处各写一套）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFrame {
    /// 帧名（`init` / `erase` / `write[3]@0x0180` / `exit`）。
    pub name: String,
    /// data 布局（payload）。
    pub payload: Vec<u8>,
    /// 帧本体（含包络、校验和）。
    pub frame: Vec<u8>,
    /// 这条帧占几个 64 B HID 报告。
    pub reports: usize,
}

impl PlannedFrame {
    /// 造一帧计划（唯一实现）。
    pub fn new(name: impl Into<String>, payload: Vec<u8>) -> PlannedFrame {
        let frame = frame(&payload);
        let reports = frame.len().div_ceil(REPORT_SIZE);
        PlannedFrame {
            name: name.into(),
            payload,
            frame,
            reports,
        }
    }

    /// 计划行：`名字：帧 N B / 报告 M 个 / 校验和 XXXX / 前 8 字节…`。
    pub fn line(&self) -> String {
        let head = self
            .frame
            .iter()
            .take(8)
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ");
        format!(
            "{}：帧 {} B / HID 报告 {} 个 / 校验和 {:02X}{:02X} / 开头 {}…",
            self.name,
            self.frame.len(),
            self.reports,
            self.frame[self.frame.len() - 3],
            self.frame[self.frame.len() - 2],
            head
        )
    }
}

/// 一次烧写的**帧计划**（`INIT → ERASE → WRITE… → EXIT`，与参考实现的顺序逐条对齐）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionPlan {
    /// 起始地址。
    pub addr: u16,
    /// 镜像原始字节数（补 `FF` 之前）。
    pub image_bytes: usize,
    /// 补齐后的字节数（`PAGE_SIZE` 的整数倍）。
    pub padded_bytes: usize,
    /// 写块大小。
    pub chunk: usize,
    /// 逐帧计划（含 INIT / ERASE / EXIT）。
    pub frames: Vec<PlannedFrame>,
}

impl SessionPlan {
    /// 写块数（不含 INIT/ERASE/EXIT）。
    pub fn blocks(&self) -> usize {
        self.frames
            .iter()
            .filter(|f| f.name.starts_with("write"))
            .count()
    }

    /// 一份人读的计划文本（`--dry-run` 与报告 `result.plan` 共用）。
    pub fn text(&self) -> String {
        format!(
            "usb-hid 34BF:1001（HID 64 B 报告）→ 00 INIT 识别（校验芯片 ID）→ 01 BAUD_SET + 05 BAUD_CHECK\
             （参考实现的握手）→ 03 擦除整片用户 Flash → {} 块 WRITE（每块 ≤{} B，共 {} B：镜像 {} B + \
             补 FF {} B）@0x{:04X} → FF EXIT 让芯片运行；共 {} 帧 / {} 个 HID 报告",
            self.blocks(),
            self.chunk,
            self.padded_bytes,
            self.image_bytes,
            self.padded_bytes - self.image_bytes,
            self.addr,
            self.frames.len(),
            self.frames.iter().map(|f| f.reports).sum::<usize>()
        )
    }
}

/// 造帧计划：`INIT` → `ERASE` → 逐块 `WRITE`（第一块 `0x32`，其后 `0x02`）→ `EXIT`。
///
/// 空镜像：只有 `INIT` / `ERASE` / `EXIT`（擦除动作）。写块大小夹在 `1..=PAGE_SIZE`。
pub fn session_plan(addr: u16, image: &[u8], chunk: usize) -> SessionPlan {
    let chunk = chunk.clamp(1, PAGE_SIZE);
    let padded = pad_image(image);
    let mut frames = vec![
        PlannedFrame::new("init", init_payload()),
        // 参考实现的 `connect()` 在 INIT 之后**总是**发这两帧（dummy BAUD_SET + BAUD_CHECK），
        // 然后才 erase/write。真机上"只发 INIT 就 ERASE"会**收不到应答**（见 docs/15 §S69），
        // 所以本后端照参考实现发，不省。
        PlannedFrame::new("baud-set", baud_set_payload()),
        PlannedFrame::new("baud-check", baud_check_payload()),
        PlannedFrame::new("erase", erase_payload()),
    ];
    let mut at = u32::from(addr);
    for (i, block) in padded.chunks(chunk).enumerate() {
        let cmd = if i == 0 { CMD_WRITE } else { CMD_WRITE_CONT };
        let name = format!("write[{i}]@0x{at:04X}");
        frames.push(PlannedFrame::new(
            name,
            write_payload(cmd, at as u16, block),
        ));
        at += block.len() as u32;
    }
    frames.push(PlannedFrame::new("exit", exit_payload()));
    SessionPlan {
        addr,
        image_bytes: image.len(),
        padded_bytes: padded.len(),
        chunk,
        frames,
    }
}

// ───────────────────────────── 传输层 ─────────────────────────────

/// 传输层失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    /// 期限内没有输入报告（设备在，但没应答）。
    Timeout {
        /// 等了多久（毫秒）。
        ms: u64,
    },
    /// 枚举里没有这个设备 / 打开失败 / 被独占。
    Absent(String),
    /// 发/收报告时的系统错误（原文）。
    Io(String),
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransportError::Timeout { ms } => write!(f, "{ms} ms 内没有输入报告"),
            TransportError::Absent(m) => write!(f, "{m}"),
            TransportError::Io(m) => write!(f, "{m}"),
        }
    }
}

/// **HID 传输**：发一个 64 B 输出报告、收一个 64 B 输入报告。
///
/// 协议层只认这个接口，所以帧编码/命令序列可以**脱离硬件**逐字节断言
/// （宿主级测试注入 [`FakeHid`]）。macOS 的真实实现在 [`iohid`] 模块。
pub trait HidTransport {
    /// 发一个 64 B 输出报告（第 0 字节是报告数据，不是 report ID）。
    fn write_report(&mut self, report: &[u8; REPORT_SIZE]) -> Result<(), TransportError>;
    /// 收一个 64 B 输入报告；超时返回 [`TransportError::Timeout`]。
    fn read_report(&mut self, timeout: Duration) -> Result<[u8; REPORT_SIZE], TransportError>;
}

/// 线上的一帧（请求/应答**都记**，报告 `result.frames` 用它）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// 帧名（`init` / `erase` / `write[0]@0x0000` / `exit`）。
    pub name: String,
    /// 发出去的帧本体（**不含**补到 64 B 的 `0x00`）。
    pub sent: Vec<u8>,
    /// 收到的应答帧本体（不等应答的命令为空）。
    pub received: Vec<u8>,
    /// 这条请求占了几个 64 B 报告。
    pub reports: usize,
}

impl Frame {
    /// 一行摘要（报告/断言共用）。
    pub fn summary(&self) -> String {
        let rx = if self.received.is_empty() {
            "（不等应答）".to_string()
        } else {
            format!("{} B", self.received.len())
        };
        format!(
            "{}：tx {} B / {} 个报告 / rx {}",
            self.name,
            self.sent.len(),
            self.reports,
            rx
        )
    }
}

/// 一条 STC USB-ISP 会话（协议状态机）。
///
/// **顺序**与参考实现一致：`INIT`（识别）→ `ERASE` → 逐块 `WRITE` → `EXIT`。
/// 中途失败**不发 `EXIT`**（让芯片留在 ISP 里，冷启动可重来，见模块头）。
pub struct Isp<T: HidTransport> {
    link: T,
    sent: Vec<u8>,
    received: Vec<u8>,
    frames: Vec<Frame>,
    info: Option<DeviceInfo>,
}

/// INIT 应答解出来的芯片信息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    /// 芯片 ID（应答 `data[20..22]`，大端）。
    pub id: u16,
    /// 型号名（[`device_name`]，不认识就写"未知型号"）。
    pub name: String,
    /// USER-IRC 频率（应答 `data[1..5]`，大端；`0xFFFFFFFF` = 未校准）。
    pub fosc_hz: u32,
    /// 版本字节（应答 `data[17]`）。
    pub version: u8,
    /// 版本字母（应答 `data[18]`，通常是 `'U'`）。
    pub version_letter: char,
    /// 版本第三段（应答 `data[22] & 0x0F`）。
    pub version_patch: u8,
    /// 选项字节快照（应答 `data[9..12] + data[15..17]`，**只读**）。
    pub options: Vec<u8>,
    /// INIT 应答的完整载荷（报告里给原文）。
    pub payload: Vec<u8>,
}

impl DeviceInfo {
    /// 版本串，形状照参考实现 `'%d.%d.%d%c'`：`7.4.12U`。
    pub fn version_string(&self) -> String {
        format!(
            "{}.{}.{}{}",
            self.version >> 4,
            self.version & 0x0F,
            self.version_patch,
            self.version_letter
        )
    }

    /// FOSC 的文字写法（未校准要如实写）。
    pub fn fosc_string(&self) -> String {
        if self.fosc_hz == 0xFFFF_FFFF {
            "未校准（0xFFFFFFFF）".to_string()
        } else {
            format!("{} Hz", self.fosc_hz)
        }
    }
}

/// 一次 `write_flash` 的账（报告与断言都用它）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteSummary {
    /// 镜像原始字节数。
    pub image_bytes: usize,
    /// 补齐后写进去的字节数（`PAGE_SIZE` 的整数倍）。
    pub padded_bytes: usize,
    /// 块数。
    pub blocks: usize,
    /// 每块的 `(地址, 长度, 命令字节)`。
    pub chunks: Vec<(u16, usize, u8)>,
}

impl<T: HidTransport> Isp<T> {
    /// 用一条传输建一个会话（此时还没有 INIT）。
    pub fn new(link: T) -> Isp<T> {
        Isp {
            link,
            sent: Vec::new(),
            received: Vec::new(),
            frames: Vec::new(),
            info: None,
        }
    }

    /// 本会话**发往设备**的全部帧本体字节（按顺序，不含补齐）。
    pub fn sent(&self) -> &[u8] {
        &self.sent
    }

    /// 本会话从设备收到的全部应答帧本体字节。
    pub fn received(&self) -> &[u8] {
        &self.received
    }

    /// 逐帧字节账。
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// 逐帧摘要（报告 `result.frames`）。
    pub fn frame_summaries(&self) -> Vec<String> {
        self.frames.iter().map(Frame::summary).collect()
    }

    /// 已发字节的十六进制写法（报告 `rawRequest`）。
    pub fn sent_hex(&self) -> String {
        hex(&self.sent)
    }

    /// 已收字节的十六进制写法（报告 `rawResponse`）。
    pub fn received_hex(&self) -> String {
        hex(&self.received)
    }

    /// INIT 之后解出来的芯片信息。
    pub fn info(&self) -> Option<&DeviceInfo> {
        self.info.as_ref()
    }

    /// 取回底层传输（测试夹具用它检查发出去的每一个报告）。
    pub fn into_inner(self) -> T {
        self.link
    }

    /// `INIT 0x00`：识别芯片。
    ///
    /// `expect` 给了就**必须**相等（本后端传 [`TARGET`] 的 `0xF784`）；不等 ⇒
    /// `E9321` + `reason = chip-id-mismatch`，`detail` 里给期望、实际、型号名。
    /// 应答太短 ⇒ `reason = length`；不是 `46 B9 68` / 校验和错 / 结束字节错 ⇒ `reason = framing`
    /// 或 `reason = checksum`。
    pub fn init(&mut self, expect: Option<u16>) -> Result<DeviceInfo, ErrInfo> {
        let reply = self.transact("init", &init_payload(), COMMAND_TIMEOUT)?;
        let data = &reply.data;
        // 参考实现要读 data[22]，所以 < 23 字节就没法完整解码（芯片 ID 在 20..22）。
        if data.len() < 22 {
            return Err(op_failed(
                "init",
                "length",
                format!(
                    "INIT 应答载荷只有 {} B，取不到 data[20..22] 的芯片 ID（参考实现 stc8usb.py \
                     `connect()` 读的是 reply[20:22]）",
                    data.len()
                ),
            )
            .with_detail("bytes", Value::int(data.len() as i64)));
        }
        let id = u16::from_be_bytes([data[20], data[21]]);
        if let Some(want) = expect
            && id != want
        {
            return Err(chip_mismatch(want, id));
        }
        let fosc_hz = u32::from_be_bytes([data[1], data[2], data[3], data[4]]);
        let version = data[17];
        let version_letter = if data[18].is_ascii_graphic() {
            data[18] as char
        } else {
            '?'
        };
        let version_patch = data.get(22).copied().unwrap_or(0) & 0x0F;
        let mut options = Vec::new();
        if data.len() >= 17 {
            options.extend_from_slice(&data[9..12]);
            options.extend_from_slice(&data[15..17]);
        }
        let info = DeviceInfo {
            id,
            name: device_name(id),
            fosc_hz,
            version,
            version_letter,
            version_patch,
            options,
            payload: data.clone(),
        };
        self.info = Some(info.clone());
        Ok(info)
    }

    /// `BAUD_SET 0x01`（dummy）。**只由 [`Isp::handshake`] 调用**，与参考实现 `connect()` 同序。
    pub fn baud_set(&mut self) -> Result<Reply, ErrInfo> {
        self.transact("baud-set", &baud_set_payload(), COMMAND_TIMEOUT)
    }

    /// `BAUD_CHECK 0x05`。**只由 [`Isp::handshake`] 调用**。
    pub fn baud_check(&mut self) -> Result<Reply, ErrInfo> {
        self.transact("baud-check", &baud_check_payload(), COMMAND_TIMEOUT)
    }

    /// 进入可编程状态：`BAUD_SET` + `BAUD_CHECK`（参考实现 `connect()` 里 INIT 之后的固定两步）。
    ///
    /// 为什么不能省：2026-10-20 的真板上**只发 INIT 之后直接 `ERASE` 收不到应答**，
    /// 芯片随后还掉出了下载模式（见 `docs/15` §S69 的现场记录）；参考实现从来都是先发这两帧。
    /// 两帧的应答参考实现**只看有没有、不看内容**，本方法同样只校验帧本身（`46 B9 68` +
    /// 校验和 + `16`），不发明新的判据。
    pub fn handshake(&mut self) -> Result<(), ErrInfo> {
        self.baud_set()?;
        self.baud_check()?;
        Ok(())
    }

    /// `ERASE 0x03`：擦除（整片用户 Flash）。
    ///
    /// 应答 `data[0]` 必须是 `03`（参考实现 `erase()`：`reply[0] != STC_CMD_ERASE` ⇒ 失败）。
    pub fn erase(&mut self) -> Result<(), ErrInfo> {
        let reply = self.transact("erase", &erase_payload(), ERASE_TIMEOUT)?;
        match reply.data.first().copied() {
            Some(CMD_ERASE) => Ok(()),
            other => Err(unexpected("erase", CMD_ERASE, other)),
        }
    }

    /// 逐块写：**第一块 `0x32`，后续块 `0x02`**，地址大端、块间地址递增。
    ///
    /// 镜像先补 `0xFF` 到 [`PAGE_SIZE`]，再按 `chunk`（夹在 `1..=PAGE_SIZE`）分块；
    /// 每块应答的 `data[0]` 必须是 `02`（参考实现 `writeflash()`：
    /// `reply[0] != STC_CMD_WRITE_CONT` ⇒ 失败）。
    pub fn write_flash(
        &mut self,
        addr: u16,
        data: &[u8],
        chunk: usize,
    ) -> Result<WriteSummary, ErrInfo> {
        let chunk = chunk.clamp(1, PAGE_SIZE);
        let padded = pad_image(data);
        let mut at = u32::from(addr);
        let mut chunks = Vec::new();
        for (i, block) in padded.chunks(chunk).enumerate() {
            let at16 = u16::try_from(at).map_err(|_| {
                op_failed(
                    "write",
                    "addr-range",
                    format!("写入地址 0x{at:04X} 超过 8051 的 16 位程序空间"),
                )
            })?;
            let cmd = if i == 0 { CMD_WRITE } else { CMD_WRITE_CONT };
            let name = format!("write[{i}]@0x{at:04X}");
            let reply = self.transact(&name, &write_payload(cmd, at16, block), WRITE_TIMEOUT)?;
            match reply.data.first().copied() {
                Some(CMD_WRITE_CONT) => {}
                other => return Err(unexpected(&name, CMD_WRITE_CONT, other)),
            }
            chunks.push((at16, block.len(), cmd));
            at += block.len() as u32;
        }
        Ok(WriteSummary {
            image_bytes: data.len(),
            padded_bytes: padded.len(),
            blocks: chunks.len(),
            chunks,
        })
    }

    /// `EXIT 0xFF`：让芯片离开 ISP、跑用户程序。参考实现**不等应答**，这里也不等。
    pub fn exit(&mut self) -> Result<(), ErrInfo> {
        self.send_only("exit", &exit_payload())
    }

    /// 发一帧并读一帧应答。
    fn transact(
        &mut self,
        name: &str,
        payload: &[u8],
        timeout: Duration,
    ) -> Result<Reply, ErrInfo> {
        self.send_only(name, payload)?;
        let report = match self.link.read_report(timeout) {
            Ok(r) => r,
            Err(TransportError::Timeout { ms }) => {
                return Err(op_failed(
                    name,
                    "timeout",
                    format!(
                        "{name}：等了 {ms} ms 没有输入报告 —— 设备在、但没应答这条命令。\
                         检查它是不是还在下载模式（P3.2 接地 + 重新上电）"
                    ),
                )
                .with_detail("timeoutMs", Value::int(ms as i64)));
            }
            Err(TransportError::Io(m)) => {
                return Err(op_failed(name, "io", format!("{name}：{m}")));
            }
            Err(TransportError::Absent(m)) => {
                return Err(op_failed(name, "no-device", format!("{name}：{m}")));
            }
        };
        let reply = parse_reply(&report).map_err(|e| match e {
            ReplyError::Checksum { want, got } => op_failed(
                name,
                "checksum",
                format!(
                    "{name}：应答校验和不符（期望 {want:04X}，收到 {got:04X}；\
                     算法见 stc8usb.py 的 `transmit()`）"
                ),
            )
            .with_detail("want", Value::str(format!("0x{want:04X}")))
            .with_detail("got", Value::str(format!("0x{got:04X}"))),
            ReplyError::Length { size, have } => op_failed(
                name,
                "length",
                format!("{name}：应答 size 字段 {size} 与收到的 {have} B 不符（参考实现 `receive()` 要求整 64 B）"),
            )
            .with_detail("size", Value::int(i64::from(size)))
            .with_detail("have", Value::int(have as i64)),
            other => op_failed(name, "framing", format!("{name}：{other}")),
        })?;
        if let Some(f) = self.frames.last_mut() {
            f.received = reply.raw.clone();
        }
        self.received.extend_from_slice(&reply.raw);
        Ok(reply)
    }

    /// 只发不收（`EXIT` 用）。
    fn send_only(&mut self, name: &str, payload: &[u8]) -> Result<(), ErrInfo> {
        let body = frame(payload);
        let reports = body.len().div_ceil(REPORT_SIZE);
        self.frames.push(Frame {
            name: name.to_string(),
            sent: body.clone(),
            received: Vec::new(),
            reports,
        });
        self.sent.extend_from_slice(&body);
        for chunk in body.chunks(REPORT_SIZE) {
            let mut report = [0u8; REPORT_SIZE];
            report[..chunk.len()].copy_from_slice(chunk);
            self.link
                .write_report(&report)
                .map_err(|e| transport_error(name, e))?;
        }
        Ok(())
    }
}

fn transport_error(what: &str, e: TransportError) -> ErrInfo {
    match e {
        TransportError::Timeout { ms } => {
            op_failed(what, "timeout", format!("{what}：{ms} ms 内没有输入报告"))
                .with_detail("timeoutMs", Value::int(ms as i64))
        }
        TransportError::Absent(m) => op_failed(what, "no-device", format!("{what}：{m}")),
        TransportError::Io(m) => op_failed(what, "io", format!("{what}：{m}")),
    }
}

/// 写命令的应答不是 `02` ⇒ `reason = unexpected-byte`（**不把别的包当成功**）。
fn unexpected(what: &str, want: u8, got: Option<u8>) -> ErrInfo {
    let got = got.unwrap_or(0);
    op_failed(
        what,
        "unexpected-byte",
        format!(
            "{what}：应答 data[0] 期望 {want:02X}，实际收到 {got:02X}\
             （参考实现 stc8usb.py 对 ERASE/WRITE 的应答首字节逐条判等）"
        ),
    )
    .with_detail("want", Value::str(format!("0x{want:02X}")))
    .with_detail("got", Value::str(format!("0x{got:02X}")))
}

/// 芯片 ID 不符：`E9321` + `reason = chip-id-mismatch`（点名期望/实际/型号）。
fn chip_mismatch(want: u16, got: u16) -> ErrInfo {
    let d = Diagnostic::new("E9321")
        .arg("what", format!("chip-id-mismatch 0x{got:04X}"))
        .note(format!(
            "芯片 ID 不符：期望 0x{want:04X}（{}），实际 0x{got:04X}（{}）。本探针包只服务 \
             STC8H8K64U；别的型号要各写一个包（参考实现 stc8usb.py 的 `STC_DEVICES` 表里有 \
             5 个 ID，但它们的 Flash 大小与引脚不同，不套用）。**一个字节都没写进 Flash。**",
            device_name(want),
            device_name(got)
        ));
    ErrInfo::from_diagnostic(ErrKind::HardwareAbsent, d)
        .with_detail("reason", Value::str("chip-id-mismatch"))
        .with_detail("expected", Value::str(format!("0x{want:04X}")))
        .with_detail("got", Value::str(format!("0x{got:04X}")))
        .with_detail("expectedChip", Value::str(device_name(want)))
        .with_detail("gotChip", Value::str(device_name(got)))
        .with_detail("backend", Value::str("usb-hid"))
        .with_detail("protocol", Value::str("stc-usb"))
}

/// 造一个带 `reason` 的失败（**唯一实现**：本 crate 每条异常都走它）。
pub fn op_failed(what: &str, reason: &str, note: String) -> ErrInfo {
    let d = Diagnostic::new("E9322").arg("what", what).note(note);
    ErrInfo::from_diagnostic(ErrKind::OperationFailed, d)
        .with_detail("reason", Value::str(reason))
        .with_detail("backend", Value::str("usb-hid"))
        .with_detail("protocol", Value::str("stc-usb"))
}

/// 设备不在 / 打不开：`E9321`（硬件不在，退出码 3）。
pub fn hardware_absent(reason: &str, note: String, detail: &[(&str, Value)]) -> ErrInfo {
    let d = Diagnostic::new("E9321").arg("what", reason).note(note);
    let mut e = ErrInfo::from_diagnostic(ErrKind::HardwareAbsent, d)
        .with_detail("reason", Value::str(reason))
        .with_detail("backend", Value::str("usb-hid"))
        .with_detail("protocol", Value::str("stc-usb"));
    for (k, v) in detail {
        e = e.with_detail(k, v.clone());
    }
    e
}

/// 该动作本后端不做：`E9320`（退出码 5）。
pub fn unsupported(note: String, missing: &str) -> ErrInfo {
    let d = Diagnostic::new("E9320").arg("what", "stc-usb").note(note);
    ErrInfo::from_diagnostic(ErrKind::BackendUnsupported, d)
        .with_detail("missing", Value::str(missing))
        .with_detail("backend", Value::str("usb-hid"))
        .with_detail("protocol", Value::str("stc-usb"))
}

/// 十六进制（大写、空格分隔）。
pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// 把一次会话的逐帧字节账写进报告（与另外几条探针线同一份形状）。
pub fn report_frames<T: HidTransport>(report: &mut zl_probe_core::report::Report, isp: &Isp<T>) {
    report.set(
        "frames",
        Value::List(isp.frame_summaries().into_iter().map(Value::str).collect()),
    );
    report.set(
        "frameHex",
        Value::List(
            isp.frames()
                .iter()
                .map(|f| {
                    Value::str(format!(
                        "{} tx=[{}] rx=[{}]",
                        f.name,
                        hex(&f.sent),
                        hex(&f.received)
                    ))
                })
                .collect(),
        ),
    );
    report.set("sentBytes", Value::int(isp.sent().len() as i64));
    report.set("receivedBytes", Value::int(isp.received().len() as i64));
    report.set("rawRequest", Value::str(isp.sent_hex()));
    report.set("rawResponse", Value::str(isp.received_hex()));
}

/// 一个宿主级假设备：按脚本回包，并记下**主机发出去的每一个 64 B 报告**。
///
/// 为什么放在公开 API 里：`zl` 的端到端测试与 `--dry-run` 之外的宿主断言都要用它，
/// 而"协议层能脱离硬件逐字节断言"是本 crate 的设计目标（见模块头）。
#[derive(Debug, Default)]
pub struct FakeHid {
    /// 脚本化的应答（每个元素是一个 64 B 报告）。
    pub replies: std::collections::VecDeque<[u8; REPORT_SIZE]>,
    /// 主机发出来的每一个报告（按顺序；**含 0x00 补齐**）。
    pub written: Vec<[u8; REPORT_SIZE]>,
}

impl FakeHid {
    /// 用脚本建一个假设备。
    pub fn new(replies: Vec<[u8; REPORT_SIZE]>) -> FakeHid {
        FakeHid {
            replies: replies.into(),
            written: Vec::new(),
        }
    }

    /// 造一个真机形状的应答报告（帧本体 + 0x00 补齐）。
    pub fn reply(data: &[u8]) -> [u8; REPORT_SIZE] {
        let body = frame_with(DIR_MCU, data);
        let mut report = [0u8; REPORT_SIZE];
        report[..body.len()].copy_from_slice(&body);
        report
    }

    /// 主机发出去的**帧本体**（去掉每条报告尾部的 0x00 补齐？不：这里原样给报告字节）。
    pub fn written_hex(&self) -> Vec<String> {
        self.written.iter().map(|r| hex(r)).collect()
    }
}

impl HidTransport for FakeHid {
    fn write_report(&mut self, report: &[u8; REPORT_SIZE]) -> Result<(), TransportError> {
        self.written.push(*report);
        Ok(())
    }

    fn read_report(&mut self, _timeout: Duration) -> Result<[u8; REPORT_SIZE], TransportError> {
        self.replies
            .pop_front()
            .ok_or(TransportError::Timeout { ms: 1 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reason(e: &ErrInfo) -> Option<&str> {
        match e.detail.get("reason") {
            Some(Value::Str(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    /// **真机 INIT 请求**：就是我们自己的只读工具在真板上发出去的那 9 个字节。
    ///
    /// 手算：`size = 1 + 6 = 7`，parity = `6A + 00 + 07 + 00 = 0x0071` ⇒ `00 71`。
    #[test]
    fn init_request_matches_hardware_bytes() {
        let want = vec![0x46, 0xB9, 0x6A, 0x00, 0x07, 0x00, 0x00, 0x71, 0x16];
        assert_eq!(frame(&init_payload()), want);
        assert_eq!(checksum(DIR_HOST, &init_payload()), 0x0071);
    }

    /// **真机 INIT 应答**（2026-10-20 采到的 64 B 报告）：解析、核校验和、取芯片 ID / FOSC / 版本。
    ///
    /// 手算：`size = 0x003C = 60`，载荷 `54 B`，parity = `68 + 00 + 3C + Σ54 B = 0x174B`。
    #[test]
    fn init_reply_parses_and_checksums_like_hardware() {
        let report = hardware_init_report();
        let reply = parse_reply(&report).expect("真机应答必须能解析");
        assert_eq!(reply.size, 60);
        assert_eq!(reply.code, DIR_MCU);
        assert_eq!(reply.data.len(), 54);
        assert_eq!(reply.raw.len(), 62, "帧本体 = size + 2");
        assert_eq!(&reply.raw[..5], &[0x46, 0xB9, 0x68, 0x00, 0x3C]);
        assert_eq!(&reply.raw[59..], &[0x17, 0x4B, 0x16]);
        assert_eq!(
            u16::from_be_bytes([reply.data[20], reply.data[21]]),
            0xF784,
            "芯片 ID = STC8H8K64U"
        );
        assert_eq!(
            u32::from_be_bytes([reply.data[1], reply.data[2], reply.data[3], reply.data[4]]),
            11_059_200,
            "FOSC = 11059200 Hz"
        );
        assert_eq!(reply.data[17], 0x74);
        assert_eq!(reply.data[18], b'U');
        assert_eq!(checksum(DIR_MCU, &reply.data), 0x174B);
    }

    /// 真机 INIT 应答走一遍 `Isp::init`：芯片 ID 通过、字段都解出来。
    #[test]
    fn init_with_expected_chip_id_succeeds_on_hardware_bytes() {
        let fake = FakeHid::new(vec![hardware_init_report()]);
        let mut isp = Isp::new(fake);
        let info = isp.init(Some(TARGET.id)).unwrap();
        assert_eq!(info.id, 0xF784);
        assert_eq!(info.name, "STC8H8K64U");
        assert_eq!(info.fosc_string(), "11059200 Hz");
        assert_eq!(info.version_string(), "7.4.12U");
        assert_eq!(info.options, vec![0xFF, 0xFF, 0xFF, 0xF7, 0xFE]);
        assert_eq!(isp.frames().len(), 1);
        assert_eq!(isp.frames()[0].reports, 1);
        // 主机只发了一个 64 B 报告，前 9 个字节就是真机那 9 个字节。
        let fake = isp.into_inner();
        assert_eq!(fake.written.len(), 1);
        assert_eq!(&fake.written[0][..9], &frame(&init_payload())[..]);
        assert!(fake.written[0][9..].iter().all(|b| *b == 0), "补 0 到 64 B");
    }

    /// **芯片 ID 0xF783（STC8H8K60U）必须点名报错**，且一个写命令都不发。
    #[test]
    fn wrong_chip_id_is_named_and_nothing_is_written() {
        let mut report = [0u8; REPORT_SIZE];
        let body = frame_with(DIR_MCU, &hw_payload(0xF783));
        report[..body.len()].copy_from_slice(&body);
        let fake = FakeHid::new(vec![report]);
        let mut isp = Isp::new(fake);
        let e = isp.init(Some(TARGET.id)).unwrap_err();
        assert_eq!(e.code, "E9321");
        assert_eq!(reason(&e), Some("chip-id-mismatch"));
        assert_eq!(
            e.detail.get("got").and_then(|v| match v {
                Value::Str(s) => Some(s.as_str()),
                _ => None,
            }),
            Some("0xF783")
        );
        assert_eq!(
            e.detail.get("gotChip").and_then(|v| match v {
                Value::Str(s) => Some(s.as_str()),
                _ => None,
            }),
            Some("STC8H8K60U")
        );
        // 只发过 INIT，没有 ERASE/WRITE。
        let fake = isp.into_inner();
        assert_eq!(fake.written.len(), 1);
        assert_eq!(fake.written[0][2], DIR_HOST);
        assert_eq!(fake.written[0][5], CMD_INIT);
    }

    /// 擦除命令的 data 布局与应答判定（`03 00 00 5A A5`，应答 `data[0] == 03`）。
    #[test]
    fn erase_payload_and_nack() {
        assert_eq!(
            erase_payload(),
            vec![0x03, 0x00, 0x00, 0x5A, 0xA5],
            "参考实现 erase(): transmit([STC_CMD_ERASE, 0, 0, STC_BREAK, STC_BREAK ^ 0xff])"
        );
        let ok = FakeHid::new(vec![FakeHid::reply(&[CMD_ERASE])]);
        Isp::new(ok).erase().expect("03 应答必须通过");
        let bad = FakeHid::new(vec![FakeHid::reply(&[0x00])]);
        let e = Isp::new(bad).erase().unwrap_err();
        assert_eq!(reason(&e), Some("unexpected-byte"));
        assert_eq!(e.code, "E9322");
    }

    /// 79 B 的 blink8051：补齐到 128 B ⇒ **1 块**，命令 `0x32`，地址 0x0000；
    /// 帧序列是 INIT、ERASE、WRITE[0]、EXIT（与参考实现同序）。
    #[test]
    fn blink8051_plan_has_one_write_block_then_exit() {
        let image = crate::hex::parse(BLINK).unwrap();
        let plan = session_plan(0, &image.bytes, PAGE_SIZE);
        assert_eq!(plan.image_bytes, 79);
        assert_eq!(plan.padded_bytes, 128);
        assert_eq!(plan.blocks(), 1);
        assert_eq!(
            plan.frames
                .iter()
                .map(|f| f.name.as_str())
                .collect::<Vec<_>>(),
            vec![
                "init",
                "baud-set",
                "baud-check",
                "erase",
                "write[0]@0x0000",
                "exit"
            ]
        );
        let write = &plan.frames[4];
        assert_eq!(write.frame[5], CMD_WRITE);
        assert_eq!(&write.frame[6..8], &[0x00, 0x00], "地址大端");
        assert_eq!(&write.frame[8..10], &[0x5A, 0xA5]);
        assert_eq!(write.payload.len(), 5 + 128);
        // 帧本体 = 3 + 2 + (5+128) + 2 + 1 = 141？—— 不对：3 + 2 + 133 + 2 + 1 = 141。
        assert_eq!(write.frame.len(), 141);
        assert_eq!(write.reports, 3, "141 B 要 3 个 64 B 报告");
        // 补 FF：镜像占前 79 字节，其余 49 字节是 0xFF。
        assert_eq!(&write.payload[5..5 + 79], &image.bytes[..]);
        assert!(write.payload[5 + 79..].iter().all(|b| *b == 0xFF));
        assert_eq!(plan.frames.last().unwrap().frame[5], CMD_EXIT);
    }

    /// 128 B 的镜像正好一块；129 B 必须变成两块，第二块命令 `0x02`、地址 `0x0080`。
    #[test]
    fn block_boundary_uses_0x02_and_next_address() {
        let one = session_plan(0, &[0xAA; 128], PAGE_SIZE);
        assert_eq!(one.blocks(), 1);
        let two = session_plan(0, &[0xAA; 129], PAGE_SIZE);
        assert_eq!(two.blocks(), 2);
        assert_eq!(two.padded_bytes, 256);
        let f0 = &two.frames[4];
        let f1 = &two.frames[5];
        assert_eq!(f0.frame[5], CMD_WRITE);
        assert_eq!(f1.frame[5], CMD_WRITE_CONT);
        assert_eq!(&f1.frame[6..8], &[0x00, 0x80]);
        assert_eq!(two.frames.last().unwrap().frame[5], CMD_EXIT);
    }

    /// 写应答不是 `02` ⇒ `reason = unexpected-byte`，**不把 NACK 当成功**。
    #[test]
    fn write_nack_is_named() {
        let fake = FakeHid::new(vec![FakeHid::reply(&[0x00])]);
        let mut isp = Isp::new(fake);
        let e = isp.write_flash(0, &[0xAA; 4], PAGE_SIZE).unwrap_err();
        assert_eq!(reason(&e), Some("unexpected-byte"));
    }

    /// 设备不应答 ⇒ `reason = timeout`，且**不会**自动补发、不会假装写过。
    #[test]
    fn silent_device_is_named_timeout() {
        let fake = FakeHid::new(vec![]);
        let mut isp = Isp::new(fake);
        let e = isp.init(Some(TARGET.id)).unwrap_err();
        assert_eq!(reason(&e), Some("timeout"));
        assert_eq!(isp.frames().len(), 1);
        assert_eq!(isp.into_inner().written.len(), 1, "只发了 INIT，没有重试");
    }

    /// 坏校验和 ⇒ `reason = checksum`（不是"没收到"）。
    #[test]
    fn corrupted_reply_is_named_checksum() {
        let mut report = hardware_init_report();
        report[60] ^= 0xFF;
        let fake = FakeHid::new(vec![report]);
        let mut isp = Isp::new(fake);
        let e = isp.init(Some(TARGET.id)).unwrap_err();
        assert_eq!(reason(&e), Some("checksum"));
    }

    /// 应答太短（`size = 6`，载荷 0 B）⇒ `reason = length`（不是 panic、不是当成功）。
    #[test]
    fn short_reply_is_named_length() {
        let mut report = [0u8; REPORT_SIZE];
        let body = frame_with(DIR_MCU, &[]);
        assert_eq!(body.len(), 8);
        report[..body.len()].copy_from_slice(&body);
        let fake = FakeHid::new(vec![report]);
        let mut isp = Isp::new(fake);
        let e = isp.init(Some(TARGET.id)).unwrap_err();
        assert_eq!(reason(&e), Some("length"));
    }

    /// `OPTIONS 0x04` 的布局：5 + 24 + 4 + 3 + 9 = 45 B —— **只断言，不发**。
    #[test]
    fn options_layout_is_documented_but_never_sent() {
        let p = options_payload(24_000_000, [0x48, 0x20, 0x01]);
        assert_eq!(p.len(), 45);
        assert_eq!(&p[..5], &[0x04, 0x00, 0x00, 0x5A, 0xA5]);
        assert_eq!(&p[5..29], &OPTIONS_BLOCK1);
        assert_eq!(&p[29..33], &24_000_000u32.to_be_bytes());
        assert_eq!(&p[33..36], &[0x48, 0x20, 0x01]);
        assert_eq!(&p[36..], &OPTIONS_BLOCK2);
        // 任何计划里都不许出现 0x04 这个命令字节（`OPTIONS`）。
        let plan = session_plan(0, &[0xAA; 200], PAGE_SIZE);
        for f in &plan.frames {
            assert_ne!(f.frame[5], CMD_OPTIONS, "{} 居然要发 OPTIONS", f.name);
        }
    }

    /// `BAUD_SET` / `BAUD_CHECK` 的布局照参考实现，**而且真的在计划里**（真机教训）。
    #[test]
    fn baud_payloads_match_reference_layout_and_are_part_of_the_plan() {
        assert_eq!(
            baud_set_payload(),
            vec![0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80]
        );
        assert_eq!(baud_check_payload(), vec![0x05, 0x00, 0x00, 0x5A, 0xA5]);
        let plan = session_plan(0, &[0xAA; 4], PAGE_SIZE);
        assert_eq!(plan.frames[1].frame[5], CMD_BAUD_SET);
        assert_eq!(plan.frames[2].frame[5], CMD_BAUD_CHECK);
        // `05 00 00 5A A5` 的帧本体：size = 11，parity = 6A+0B+05+5A+A5 = 0x0179。
        assert_eq!(
            plan.frames[2].frame,
            vec![
                0x46, 0xB9, 0x6A, 0x00, 0x0B, 0x05, 0x00, 0x00, 0x5A, 0xA5, 0x01, 0x79, 0x16
            ]
        );
    }

    /// 完整握手：INIT 之后 `BAUD_SET` → `BAUD_CHECK` 都必须收到应答，否则点名。
    #[test]
    fn handshake_sends_baud_set_then_baud_check() {
        let fake = FakeHid::new(vec![
            hardware_init_report(),
            FakeHid::reply(&[CMD_BAUD_SET]),
            FakeHid::reply(&[CMD_BAUD_CHECK]),
        ]);
        let mut isp = Isp::new(fake);
        isp.init(Some(TARGET.id)).unwrap();
        isp.handshake().unwrap();
        let names: Vec<&str> = isp.frames().iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["init", "baud-set", "baud-check"]);
        assert_eq!(isp.frames()[1].sent[5], CMD_BAUD_SET);
        assert_eq!(isp.frames()[2].sent[5], CMD_BAUD_CHECK);
    }

    /// 握手任何一帧没应答 ⇒ `reason = timeout`（不跳过、不假装进可编程状态）。
    #[test]
    fn handshake_timeout_is_named() {
        let fake = FakeHid::new(vec![hardware_init_report()]);
        let mut isp = Isp::new(fake);
        isp.init(Some(TARGET.id)).unwrap();
        let e = isp.handshake().unwrap_err();
        assert_eq!(reason(&e), Some("timeout"));
    }

    /// 补齐与 64 B 报告切分：141 B 的写帧 = 64 + 64 + 13（尾部补 0）。
    #[test]
    fn padded_frame_splits_into_64_byte_reports() {
        let plan = session_plan(0, &[0xAA; 79], PAGE_SIZE);
        let write = &plan.frames[4];
        let padded = pad_frame(&write.frame);
        assert_eq!(padded.len(), 192);
        assert_eq!(padded.len() / REPORT_SIZE, write.reports);
        assert_eq!(&padded[..write.frame.len()], &write.frame[..]);
        assert!(padded[write.frame.len()..].iter().all(|b| *b == 0));
    }

    /// 型号表：5 条，`0xF784` = STC8H8K64U / 65024 B；不认识的 ID 不猜型号。
    #[test]
    fn device_table_is_the_reference_table() {
        assert_eq!(DEVICES.len(), 5);
        assert_eq!(device(0xF784).unwrap().name, "STC8H8K64U");
        assert_eq!(device(0xF784).unwrap().flash_size, 65024);
        assert_eq!(device(0xF783).unwrap().name, "STC8H8K60U");
        assert_eq!(device_name(0x1234), "未知型号（0x1234）");
        assert!(device(0x1234).is_none());
    }

    /// 真机 INIT 应答的 64 B 报告（原样，**没有编辑过**）。
    fn hardware_init_report() -> [u8; REPORT_SIZE] {
        let bytes = [
            0x46u8, 0xB9, 0x68, 0x00, 0x3C, 0x00, 0x00, 0xA8, 0xC0, 0x00, 0x26, 0x20, 0x02, 0xFF,
            0xFF, 0xFF, 0xFF, 0x3E, 0xBF, 0xAF, 0xF7, 0xFE, 0x74, 0x55, 0x00, 0xF7, 0x84, 0x0C,
            0x8A, 0xC5, 0x26, 0x47, 0x1E, 0x20, 0x1C, 0x19, 0x01, 0x00, 0x00, 0xFE, 0x04, 0xA6,
            0x26, 0x03, 0x13, 0x91, 0x10, 0x78, 0xAC, 0xE5, 0x43, 0x55, 0x72, 0x9C, 0xA5, 0xF8,
            0x00, 0xE5, 0x24, 0x17, 0x4B, 0x16, 0x00, 0x00,
        ];
        assert_eq!(bytes.len(), REPORT_SIZE);
        bytes
    }

    /// 用真机 ID 造一份 INIT 应答载荷（只改芯片 ID 的 2 个字节）。
    fn hw_payload(id: u16) -> Vec<u8> {
        let report = hardware_init_report();
        let reply = parse_reply(&report).unwrap();
        let mut data = reply.data;
        data[20..22].copy_from_slice(&id.to_be_bytes());
        data
    }

    /// blink8051 的 79 B HEX（`zl-cgen-8051 --example blink8051` 的输出）。
    const BLINK: &str = "\
:10000000020030000000000000000002004C000070
:1000100000000000000000000000000000000000E0
:1000200000000000000000000000000000000000D0
:100030004392015391FE5389F0438E80758CA275D3
:0F0040008A40D28CD2A9D2AFD29080FEC2903229
:00000001FF
";
}
