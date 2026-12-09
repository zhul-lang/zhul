//! **STC ISP 串口烧写后端**（`backend = "serial-bootloader"` + `protocol = "stc-isp"`），
//! 帧格式逐字节照 **STC8H 系列技术手册**（第 8 章，印刷页 p.797-805；全文入库的 SHA-256
//! 见 `packages/probe/zhul/stc-isp/SOURCE`）。
//!
//! 与 `zl-probe-core` 的 `serial_bootloader`（STM32 AN3155）、`zl-esp-rom`（ESP32-C3）、
//! `zl-wch-isp`（WCH）的关系：**命令面与报告完全一样**（`spec/probes.md` §1），差别只有
//! "线上跑的是哪套帧格式"。于是同一个 `backend` 取值下现在有四个 `protocol`：`an3155`
//! （缺省，STM32）、`esp-rom`、`wch-isp` 与 `stc-isp`（本 crate）。
//!
//! ## 协议事实与出处（**每个字节都点名页码**）
//!
//! 手册页码口径：**印刷页码**（PDF 页序 − 37，见 `SOURCE`）。原文入库摘录在
//! `packages/probe/zhul/stc-isp/vendor/stc8h-isp-8.md`（逐页带 `===== 印刷页 N =====`）。
//!
//! | 事实 | 值 | 出处 |
//! | --- | --- | --- |
//! | 握手：主机反复发 `7F`，目标回一个数据包 | `0x7F` | §8.3 参考代码 p.803（`UartSend(0x7f)`） |
//! | 握手应答的数据包 `data[0]` | `0x50`（`data[4]` 作为下一条命令的参数 1） | §8.3 p.803（`RxBuffer[0] == 0x50`、`arg = RxBuffer[4]`） |
//! | 包络 | `46 B9` ＋ 方向 ＋ `len`(u16 大端) ＋ data ＋ 校验和(u16 大端) ＋ `16` | §8.3 p.803（`CommSend`）；`len = size + 6` |
//! | 方向字节 | 主机→芯片 `6A`；芯片→主机 `68` | §8.3 p.801（接收状态机 `0x68`）/ p.803（发送 `0x6a`） |
//! | 校验和 | `方向 + len_hi + len_lo + Σdata`（u16 回绕，**大端**） | §8.3 p.803（`sum = size + 6 + 0x6a;` 再逐字节加）与 p.801（接收端 `RecvSum = 0x68 + dat`） |
//! | `01` 设最高波特率 | data = `01 arg 40 重装高 重装低 00 00 97`（8 字节） | §8.2 p.797 流程图（命令 `01H`、参数 3/4 = 重装数）+ §8.3 p.803（8 字节实际取值） |
//! | 重装数公式 | `65536 - (FUSER/baud + 2)/4`，`FUSER = 24000000` | §8.3 p.799（`RL(n)`、`#define FUSER 24000000L`） |
//! | `05` 准备编程 | data = `05 00 00 5A A5`（5 字节） | §8.2 p.797 流程图 + §8.3 p.804 |
//! | `03` 擦除 Flash | data = `03 00 00 5A A5`（5 字节） | §8.2 p.797 流程图 + §8.3 p.804 |
//! | `22` 写用户代码（**第一块**） | data = `22 地址高 地址低 5A A5 代码…`（≤ 128 代码字节） | §8.2 p.798 流程图 + §8.3 p.804（`if (cnt >= 128) break;`） |
//! | `02` 写用户代码（**后续块**） | data = `02 地址高 地址低 5A A5 代码…`；响应必须是 `02 54`（`'T'`） | §8.3 p.804-805（每块末尾 `TxBuffer[0] = 0x02;`；响应 `RxBuffer[0] == 0x02 && RxBuffer[1] == 'T'`） |
//! | 串口帧格式 | **8 位数据 + 1 位偶校验**（8E1） | §8.3 p.799（`SCON = 0xd0;` 注释「串口数据模式必须为 8 位数据+1位偶检验」、`TB8 = P`） |
//! | 握手波特率 / 下载波特率 | 2400 / 115200 | §8.3 p.799（`MINBAUD 2400L` / `MAXBAUD 115200L`） |
//! | 进下载模式的顺序 | **先执行 Download（主机开始握手），再给目标上电/硬件复位** | §8.1 p.795（「ISP下载需要对目标进行硬件复位」）+ §8.3 p.799（「必须要执行了 Download 代码之后, 才能给目标芯片上电」） |
//!
//! ## 与第二实现（stcgal）的**逐条**交叉核对
//!
//! `grigorig/stcgal` 的 `stcgal/protocols.py`（commit 见 `SOURCE`，只作交叉核对、不作
//! 构建依赖）在下面这些点上与手册**一致**：包络 `46 B9 6A/68 … 16`、16 位大端和校验
//! （`sum(packet[2:-3]) & 0xffff`）、`len = payload + 6`、`0x22` 只用于第一块而后续块用
//! `0x02`（`packet = bytes([0x22]) if i == 0 else bytes([0x02])`）、写块 128 字节、
//! 串口 **8E1**（`PARITY_EVEN`）。
//!
//! 有**两处**第二实现更"多"、而手册参考代码没写，本 crate **不跟**（也不假装它不存在）：
//!
//! 1. stcgal 对 BSL ≥ 7.2 在全部写完后多发一个 `07` 收尾包；手册参考代码没有这一步
//!    ⇒ 本 crate 按手册**不发** `07`，报告里 `finishPacket = false` 写明；
//! 2. stcgal 把每块补齐到 128 字节；手册参考代码按实际字节数发（`CommSend(cnt + offset)`）
//!    ⇒ 本 crate 按手册发短块，报告里 `padded = 0`。
//!
//! 这两条都**没有真板验证**（本机没有 STC8H 板）—— 见报告里的 `verifiedOnHardware = false`。
//!
//! ## 三条硬规矩（与全仓库一致）
//!
//! * **不猜**：每型号事实（握手/下载波特率、写块大小、ISP 时钟、串口引脚、进法）全部来自
//!   芯片包的 `[boot.stc-isp]`；拿不到就点名 `E9320` + `missing = boot.stc-isp`；
//! * **不静默**：协议层每条异常路径都带码 + 稳定 `detail.reason`（`timeout` / `framing` /
//!   `checksum` / `unexpected-byte` / `locked` / `io`）；
//! * **每帧可查**：[`Isp::frames`] 记下**线上**的每一个字节，报告里给 `result.frames`。
//!
//! ## 如实标注的边界
//!
//! * **读不回来**：这套 ISP 协议没有"读 Flash"的命令 ⇒ 本后端**不做** `verify` / `read`，
//!   问就是 `E9320`（`missing = "stc-isp-readback"`），**绝不**把"写命令返回 OK"说成读回对账；
//! * **没有真板**：本机没有 STC8H8K64U 板、没有 USB-TTL 冷启动开关 ⇒ 所有真机项写"未验证"。

use std::time::Duration;

use zl_diag::Diagnostic;

pub mod run;
pub use run::run;

use zl_probe_core::backend::Key;
use zl_probe_core::report::{ErrInfo, ErrKind, Value};
use zl_probe_core::serial_bootloader::{
    Frame, SerialTransport, Transport, TransportError, hex, op_failed,
};

/// 后端注册表键：`backend = "serial-bootloader"` + `protocol = "stc-isp"`。
pub const KEY: Key = Key::new("serial-bootloader", "stc-isp");

// ───────────────────────────── 协议常量（每条都有页码） ─────────────────────────────

/// 包络起始字（手册 §8.3 p.803：`UartSend(0x46); UartSend(0xb9);`）。
pub const PACKET_START: [u8; 2] = [0x46, 0xB9];
/// 主机→芯片的方向字节（手册 §8.3 p.803：`UartSend(0x6a);`）。
pub const DIR_HOST: u8 = 0x6A;
/// 芯片→主机的方向字节（手册 §8.3 p.801：接收状态机 `if (dat != 0x68)`）。
pub const DIR_MCU: u8 = 0x68;
/// 包络结束字节（手册 §8.3 p.803：`UartSend(0x16);`）。
pub const PACKET_END: u8 = 0x16;
/// 握手字节（手册 §8.3 p.803：`UartSend(0x7f);`）。
pub const SYNC: u8 = 0x7F;
/// 握手应答的数据包首字节（手册 §8.3 p.803：`if (RxBuffer[0] == 0x50) break;`）。
pub const STATUS_MAGIC: u8 = 0x50;
/// `01`：设置最高波特率（手册 §8.2 p.797 流程图）。
pub const CMD_SET_BAUD: u8 = 0x01;
/// `05`：准备编程（手册 §8.2 p.797 流程图）。
pub const CMD_PREPARE: u8 = 0x05;
/// `03`：擦除 Flash（手册 §8.2 p.797 流程图）。
pub const CMD_ERASE: u8 = 0x03;
/// `22`：写用户代码的**第一块**（手册 §8.2 p.798 流程图）。
pub const CMD_WRITE: u8 = 0x22;
/// `02`：写用户代码的**后续块**，同时也是写应答的首字节（手册 §8.3 p.804-805）。
pub const CMD_WRITE_CONT: u8 = 0x02;
/// `5A A5`：`05` / `03` / `22` / `02` 命令的参数标志（手册 §8.2 p.797-798）。
pub const FLAG: [u8; 2] = [0x5A, 0xA5];
/// 一条 `22` / `02` 写命令能带的最大代码字节数（手册 §8.3 p.804：`if (cnt >= 128) break;`）。
pub const MAX_CHUNK: usize = 128;
/// 握手波特率（手册 §8.3 p.799：`#define MINBAUD 2400L`）。
pub const HANDSHAKE_BAUD: u32 = 2400;
/// 下载波特率（手册 §8.3 p.799：`#define MAXBAUD 115200L`）。
pub const DEFAULT_BAUD: u32 = 115_200;
/// ISP 参考代码里目标芯片的工作频率（手册 §8.3 p.799：`#define FUSER 24000000L`）。
pub const ISP_CLOCK_HZ: u32 = 24_000_000;
/// 串口帧格式：8 位数据 + 1 位偶校验（手册 §8.3 p.799：`SCON = 0xd0;` + `TB8 = P;`）。
pub const FRAME: &str = "8E1";
/// 写命令的应答第二字节（手册 §8.3 p.805：`RxBuffer[1] == 'T'`）。
pub const ACK_WRITE: u8 = b'T';
/// 芯片处于"已加密/锁定"时 `05` 的应答首字节（第二实现 stcgal 的 `0x0f`；手册未写）。
pub const LOCKED: u8 = 0x0F;
/// 单次握手的等待上限（手册参考代码每 10 ms 发一次 `7F`）。
pub const HANDSHAKE_TIMEOUT: Duration = Duration::from_millis(50);
/// 两次 `7F` 之间的间隔（手册 §8.3 p.803：`DelayXms(10)`）。
pub const HANDSHAKE_GAP: Duration = Duration::from_millis(10);
/// 一条普通命令的等待上限（手册参考代码用 20 ms 超时；真串口留足余量）。
pub const COMMAND_TIMEOUT: Duration = Duration::from_millis(1000);
/// 擦除的等待上限（手册参考代码 `TimeOut = 100` ≈ 100 ms；真串口留足余量）。
pub const ERASE_TIMEOUT: Duration = Duration::from_millis(2000);
/// 写一块的等待上限（手册参考代码 20 ms；真串口留足余量）。
pub const WRITE_TIMEOUT: Duration = Duration::from_millis(1000);
/// 默认的握手尝试次数（100 × 50 ms ≈ 5 s，够用户完成一次上电/复位）。
pub const HANDSHAKE_ATTEMPTS: usize = 100;

// ───────────────────────────── 帧构造 / 解析 ─────────────────────────────

/// 16 位大端校验和：`方向 + len_hi + len_lo + Σdata`（u16 回绕）。
///
/// 出处：手册 §8.3 p.803 的 `sum = size + 6 + 0x6a;`（`size + 6` 就是 `len`）再逐字节加
/// `TxBuffer[i]`；接收端 p.801 的 `RecvSum = 0x68 + dat` 同理。
pub fn checksum(dir: u8, payload: &[u8]) -> u16 {
    let len = (payload.len() + 6) as u16;
    let mut sum = u32::from(dir) + u32::from(len >> 8) + u32::from(len & 0xFF);
    for &b in payload {
        sum += u32::from(b);
    }
    (sum & 0xFFFF) as u16
}

/// 造一个完整数据包：`46 B9 方向 len(大端) data 校验和(大端) 16`。
///
/// 主机帧用 [`DIR_HOST`]，测试夹具的芯片帧用 [`DIR_MCU`]。
pub fn packet(dir: u8, payload: &[u8]) -> Vec<u8> {
    let len = (payload.len() + 6) as u16;
    let sum = checksum(dir, payload);
    let mut out = Vec::with_capacity(payload.len() + 8);
    out.extend_from_slice(&PACKET_START);
    out.push(dir);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(&sum.to_be_bytes());
    out.push(PACKET_END);
    out
}

/// 帧解析失败的原因（每一项都对应一个可复核的字节位置）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameError {
    /// 起始字不是 `46 B9`（或缺少 `68` 方向字节）。
    Start,
    /// 方向字节不是 [`DIR_MCU`]。
    Direction(u8),
    /// `len` 小于 6（连自己都装不下）。
    Length(u16),
    /// 结束字节不是 `16`。
    End(u8),
    /// 校验和不符。
    Checksum {
        /// 按定义算出来的值。
        want: u16,
        /// 线上实际收到的值。
        got: u16,
    },
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrameError::Start => write!(f, "起始字不是 46 B9"),
            FrameError::Direction(b) => write!(f, "方向字节不是 68（收到 {b:02X}）"),
            FrameError::Length(n) => write!(f, "长度字段 {n} 小于 6"),
            FrameError::End(b) => write!(f, "结束字节不是 16（收到 {b:02X}）"),
            FrameError::Checksum { want, got } => {
                write!(f, "校验和不符：期望 {want:04X}，收到 {got:04X}")
            }
        }
    }
}

/// 解析一个**完整的**芯片→主机数据包，返回 data 部分（不含方向/长度/校验/结束）。
///
/// 允许省略 `46 B9`、只以 `68` 开头的应答（第二实现 stcgal 对部分 BSL 的兼容做法；
/// 手册参考代码里的接收状态机同样从 `46` 开始）。
pub fn parse_packet(bytes: &[u8]) -> Result<Vec<u8>, FrameError> {
    let (dir, len_at) = if bytes.first() == Some(&DIR_MCU) {
        (bytes[0], 1)
    } else {
        if bytes.len() < 3 || bytes[0] != PACKET_START[0] || bytes[1] != PACKET_START[1] {
            return Err(FrameError::Start);
        }
        (bytes[2], 3)
    };
    if dir != DIR_MCU {
        return Err(FrameError::Direction(dir));
    }
    if bytes.len() < len_at + 2 {
        return Err(FrameError::Length(0));
    }
    let len = u16::from_be_bytes([bytes[len_at], bytes[len_at + 1]]);
    if len < 6 {
        return Err(FrameError::Length(len));
    }
    let total = len_at + 2 + (len as usize - 3);
    if bytes.len() < total {
        return Err(FrameError::Length(len));
    }
    let payload = bytes[len_at + 2..len_at + 2 + (len as usize - 6)].to_vec();
    let sum_at = len_at + 2 + (len as usize - 6);
    let got = u16::from_be_bytes([bytes[sum_at], bytes[sum_at + 1]]);
    let want = checksum(DIR_MCU, &payload);
    if got != want {
        return Err(FrameError::Checksum { want, got });
    }
    if bytes[total - 1] != PACKET_END {
        return Err(FrameError::End(bytes[total - 1]));
    }
    Ok(payload)
}

/// `01` 命令的 data：`01 arg 40 重装高 重装低 00 00 97`（手册 §8.3 p.803 的 8 字节）。
///
/// `arg` 是握手应答的 `data[4]`（p.803 的 `arg = RxBuffer[4]`）；`reload` 由
/// [`reload_for`] 按 `FUSER/baud` 算（p.799 的 `RL(n)`）。
pub fn set_baud_payload(arg: u8, reload: u16) -> Vec<u8> {
    let [hi, lo] = reload.to_be_bytes();
    vec![CMD_SET_BAUD, arg, 0x40, hi, lo, 0x00, 0x00, 0x97]
}

/// `05` 命令的 data：`05 00 00 5A A5`（手册 §8.2 p.797 流程图 + §8.3 p.804）。
pub fn prepare_payload() -> Vec<u8> {
    vec![CMD_PREPARE, 0x00, 0x00, FLAG[0], FLAG[1]]
}

/// `03` 命令的 data：`03 00 00 5A A5`（手册 §8.2 p.797 流程图 + §8.3 p.804）。
pub fn erase_payload() -> Vec<u8> {
    vec![CMD_ERASE, 0x00, 0x00, FLAG[0], FLAG[1]]
}

/// 写一块用户代码的 data：`cmd 地址高 地址低 5A A5 代码…`。
///
/// `cmd` 是 [`CMD_WRITE`]（第一块）或 [`CMD_WRITE_CONT`]（后续块）；
/// 手册 §8.2 p.798 与 §8.3 p.804-805。
pub fn write_payload(cmd: u8, addr: u16, code: &[u8]) -> Vec<u8> {
    let [hi, lo] = addr.to_be_bytes();
    let mut out = Vec::with_capacity(5 + code.len());
    out.extend_from_slice(&[cmd, hi, lo, FLAG[0], FLAG[1]]);
    out.extend_from_slice(code);
    out
}

/// 串口重装数：`65536 - (FUSER/baud + 2)/4`（手册 §8.3 p.799 的 `RL(n)`）。
///
/// 返回 `None` 表示这个波特率在 16 位定时器上装不下（不静默截断）。
pub fn reload_for(clock_hz: u32, baud: u32) -> Option<u16> {
    if baud == 0 {
        return None;
    }
    let div = clock_hz / baud;
    let reload = 65536u32.checked_sub((div + 2) / 4)?;
    u16::try_from(reload).ok()
}

// ───────────────────────────── 传输层 ─────────────────────────────

/// 本协议额外需要"换波特率"：握手 2400 → 下载 115200（手册 p.799）。
///
/// 共享层的 [`Transport`] 只有读写；STC 的波特率切换是**协议步骤**（收到 `01` 应答之后），
/// 所以在这里加一层，而不是改所有后端的传输契约。
pub trait StcTransport: Transport {
    /// 把这条线的波特率改成 `baud`（真串口走 `set_baud_rate`，夹具只记录）。
    fn change_baud(&mut self, baud: u32) -> Result<(), TransportError>;
}

impl StcTransport for SerialTransport {
    fn change_baud(&mut self, baud: u32) -> Result<(), TransportError> {
        SerialTransport::set_baud(self, baud).map_err(TransportError::Io)
    }
}

// ───────────────────────────── 协议层 ─────────────────────────────

/// 一条 STC ISP 会话（协议状态机）。
///
/// 所有公开动作都按手册顺序发帧；每个动作失败都带 `detail.reason`。**不跳过握手**：
/// 没有 `50` 应答就不发后面任何一条命令。
pub struct Isp<T: StcTransport> {
    link: T,
    sent: Vec<u8>,
    received: Vec<u8>,
    frames: Vec<Frame>,
    baud: u32,
}

impl<T: StcTransport> Isp<T> {
    /// 用一条传输建一个会话（此时还没有握手）。
    pub fn new(link: T) -> Isp<T> {
        Isp {
            link,
            sent: Vec::new(),
            received: Vec::new(),
            frames: Vec::new(),
            baud: HANDSHAKE_BAUD,
        }
    }

    /// 本会话**发往设备**的全部字节（按顺序）。
    pub fn sent(&self) -> &[u8] {
        &self.sent
    }

    /// 本会话从设备收到的全部字节。
    pub fn received(&self) -> &[u8] {
        &self.received
    }

    /// 逐帧字节账（报告与断言都用它）。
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

    /// 当前波特率（握手 2400 / 切换后 115200）。
    pub fn baud(&self) -> u32 {
        self.baud
    }

    /// 取回底层传输（测试夹具用它检查换波特率的时机）。
    pub fn into_inner(self) -> T {
        self.link
    }

    /// **握手**：反复发 `7F`，直到收到 `data[0] == 0x50` 的数据包（手册 §8.3 p.803）。
    ///
    /// 返回整个 status data（`data[4]` 是 `01` 命令的参数 1）。`attempts` 次都没应答
    /// ⇒ `reason = timeout`；收到别的首字节 ⇒ `reason = unexpected-byte`（不对着猜）。
    pub fn handshake(&mut self, attempts: usize) -> Result<Vec<u8>, ErrInfo> {
        for attempt in 0..attempts.max(1) {
            self.frames.push(Frame {
                name: format!("sync[{attempt}]"),
                sent: Vec::new(),
                received: Vec::new(),
            });
            self.record_sent(&[SYNC]);
            self.link
                .write_all(&[SYNC])
                .map_err(|e| transport_error("handshake", e))?;
            match self.read_packet(HANDSHAKE_TIMEOUT)? {
                Some(payload) => {
                    if payload.first() != Some(&STATUS_MAGIC) {
                        let got = payload.first().copied().unwrap_or(0);
                        return Err(op_failed(
                            "handshake",
                            "unexpected-byte",
                            format!(
                                "握手应答的 data[0] 期望 50（手册 §8.3 p.803），实际收到 {got:02X} —— \
                                 目标不在 ISP 下载模式，或串口帧格式不是 8E1（手册 p.799）"
                            ),
                        )
                        .with_detail("got", Value::str(format!("0x{got:02X}"))));
                    }
                    if payload.len() < 5 {
                        return Err(op_failed(
                            "handshake",
                            "short-status",
                            format!(
                                "握手应答只有 {} 字节，取不到 data[4]（手册 §8.3 p.803 的 \
                                 `arg = RxBuffer[4]`）",
                                payload.len()
                            ),
                        )
                        .with_detail("bytes", Value::int(payload.len() as i64)));
                    }
                    return Ok(payload);
                }
                None => std::thread::sleep(HANDSHAKE_GAP),
            }
        }
        Err(op_failed(
            "handshake",
            "timeout",
            format!(
                "{attempts} 次 7F 都没有应答 —— 目标不在 ISP 下载模式。手册要求**先执行 \
                 Download（主机开始握手）、再给目标上电或硬件复位**（§8.1 p.795、§8.3 p.799）；\
                 串口必须是 8E1（p.799），主机 RX 接目标 TxD、TX 接目标 RxD"
            ),
        ))
    }

    /// `01`：设最高波特率，然后把这条线切到 `baud`（手册 §8.2 p.797 + §8.3 p.803）。
    ///
    /// 返回实际写进 `01` 的重装数（报告里给 `reload`）。
    pub fn set_baud(&mut self, status: &[u8], clock_hz: u32, baud: u32) -> Result<u16, ErrInfo> {
        let arg = status.get(4).copied().ok_or_else(|| {
            op_failed(
                "set-baud",
                "short-status",
                "握手应答不足 5 字节，取不到 `01` 的参数 1（手册 §8.3 p.803）".to_string(),
            )
        })?;
        let reload = reload_for(clock_hz, baud).ok_or_else(|| {
            op_failed(
                "set-baud",
                "baud-range",
                format!(
                    "波特率 {baud} 在 {clock_hz} Hz 下装不进 16 位重装数 \
                     （公式见手册 §8.3 p.799 的 `RL(n)`）"
                ),
            )
        })?;
        let payload = set_baud_payload(arg, reload);
        let resp = self.command("set-baud", &payload, COMMAND_TIMEOUT)?;
        match resp.first().copied() {
            Some(CMD_SET_BAUD) => {}
            Some(LOCKED) => return Err(locked("set-baud")),
            other => return Err(unexpected("set-baud", CMD_SET_BAUD, other.unwrap_or(0))),
        }
        self.link
            .change_baud(baud)
            .map_err(|e| transport_error("set-baud", e))?;
        self.baud = baud;
        Ok(reload)
    }

    /// `05`：准备编程（手册 §8.2 p.797 + §8.3 p.804）。
    pub fn prepare(&mut self) -> Result<(), ErrInfo> {
        let resp = self.command("prepare", &prepare_payload(), COMMAND_TIMEOUT)?;
        match resp.first().copied() {
            Some(CMD_PREPARE) => Ok(()),
            Some(LOCKED) => Err(locked("prepare")),
            other => Err(unexpected("prepare", CMD_PREPARE, other.unwrap_or(0))),
        }
    }

    /// `03`：擦除 Flash（手册 §8.2 p.797 + §8.3 p.804）。
    pub fn erase(&mut self) -> Result<(), ErrInfo> {
        let resp = self.command("erase", &erase_payload(), ERASE_TIMEOUT)?;
        match resp.first().copied() {
            Some(CMD_ERASE) => Ok(()),
            Some(LOCKED) => Err(locked("erase")),
            other => Err(unexpected("erase", CMD_ERASE, other.unwrap_or(0))),
        }
    }

    /// 逐块写用户代码：**第一块 [`CMD_WRITE`]，后续块 [`CMD_WRITE_CONT`]**。
    ///
    /// 每块最多 `chunk` 字节（不能超过 [`MAX_CHUNK`]，手册 §8.3 p.804）；每块的应答必须是
    /// `02 54`（`'T'`，手册 §8.3 p.805）。**不补 `0x00`**：手册参考代码按实际字节数发。
    pub fn write_flash(&mut self, addr: u16, data: &[u8], chunk: usize) -> Result<usize, ErrInfo> {
        let chunk = chunk.clamp(1, MAX_CHUNK);
        let mut written = 0usize;
        for (i, code) in data.chunks(chunk).enumerate() {
            let offset = (i * chunk) as u32;
            let at = u32::from(addr) + offset;
            let at = u16::try_from(at).map_err(|_| {
                op_failed(
                    "write",
                    "addr-range",
                    format!("写入地址 0x{at:04X} 超过 8051 的 16 位程序空间"),
                )
            })?;
            let cmd = if i == 0 { CMD_WRITE } else { CMD_WRITE_CONT };
            let payload = write_payload(cmd, at, code);
            let name = format!("write[{i}]@0x{at:04X}");
            let resp = self.command(&name, &payload, WRITE_TIMEOUT)?;
            if resp.first() != Some(&CMD_WRITE_CONT) || resp.get(1) != Some(&ACK_WRITE) {
                let got = resp
                    .iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                return Err(op_failed(
                    "write",
                    "unexpected-byte",
                    format!("{name} 的应答期望 `02 54`（'T'，手册 §8.3 p.805），实际收到 [{got}]"),
                ));
            }
            written += code.len();
        }
        Ok(written)
    }

    /// 发一条命令并读它的应答 data。
    fn command(
        &mut self,
        name: &str,
        payload: &[u8],
        timeout: Duration,
    ) -> Result<Vec<u8>, ErrInfo> {
        let frame = packet(DIR_HOST, payload);
        self.frames.push(Frame {
            name: name.to_string(),
            sent: Vec::new(),
            received: Vec::new(),
        });
        self.record_sent(&frame);
        self.link
            .write_all(&frame)
            .map_err(|e| transport_error(name, e))?;
        self.read_packet(timeout)?.ok_or_else(|| {
            op_failed(
                name,
                "timeout",
                format!(
                    "{name}：等了 {} ms 没有应答（手册 §8.3 p.803 的 CommSend 之后要等数据包）",
                    timeout.as_millis()
                ),
            )
        })
    }

    /// 读一个数据包；超时返回 `Ok(None)`（只有握手能把它当"再发一次"）。
    fn read_packet(&mut self, timeout: Duration) -> Result<Option<Vec<u8>>, ErrInfo> {
        let mut first = [0u8; 1];
        match self.link.read_exact(&mut first, timeout) {
            Ok(()) => {}
            Err(TransportError::Timeout { .. }) => return Ok(None),
            Err(e) => return Err(transport_error("read", e)),
        }
        self.record_received(&first);
        let mut head = Vec::new();
        let dir = if first[0] == DIR_MCU {
            head.push(DIR_MCU);
            DIR_MCU
        } else {
            if first[0] != PACKET_START[0] {
                return Err(framing(
                    "read",
                    format!("起始字节不是 46（收到 {:02X}）", first[0]),
                ));
            }
            head.push(first[0]);
            let mut b = [0u8; 1];
            self.read_byte(&mut b, timeout)?;
            head.push(b[0]);
            if b[0] != PACKET_START[1] {
                return Err(framing(
                    "read",
                    format!("起始字不是 46 B9（第二字节 {:02X}）", b[0]),
                ));
            }
            let mut d = [0u8; 1];
            self.read_byte(&mut d, timeout)?;
            head.push(d[0]);
            d[0]
        };
        if dir != DIR_MCU {
            return Err(framing(
                "read",
                format!("方向字节不是 68（收到 {dir:02X}）"),
            ));
        }
        let mut len_bytes = [0u8; 2];
        self.read_byte(&mut len_bytes[0..1], timeout)?;
        self.read_byte(&mut len_bytes[1..2], timeout)?;
        head.extend_from_slice(&len_bytes);
        let len = u16::from_be_bytes(len_bytes);
        if len < 6 {
            return Err(framing("read", format!("长度字段 {len} 小于 6")));
        }
        let rest_len = len as usize - 3;
        let mut rest = vec![0u8; rest_len];
        for b in rest.iter_mut() {
            self.read_byte(std::slice::from_mut(b), timeout)?;
        }
        head.extend_from_slice(&rest);
        let payload = parse_packet(&head).map_err(|e| match e {
            FrameError::Checksum { want, got } => op_failed(
                "read",
                "checksum",
                format!(
                    "read：数据包校验和不符（期望 {want:04X}，收到 {got:04X}；手册 §8.3 p.803）"
                ),
            )
            .with_detail("want", Value::str(format!("0x{want:04X}")))
            .with_detail("got", Value::str(format!("0x{got:04X}"))),
            other => framing("read", other.to_string()),
        })?;
        Ok(Some(payload))
    }

    fn read_byte(&mut self, buf: &mut [u8], timeout: Duration) -> Result<(), ErrInfo> {
        self.link
            .read_exact(buf, timeout)
            .map_err(|e| transport_error("read", e))?;
        self.record_received(buf);
        Ok(())
    }

    fn record_sent(&mut self, bytes: &[u8]) {
        self.sent.extend_from_slice(bytes);
        if let Some(f) = self.frames.last_mut() {
            f.sent.extend_from_slice(bytes);
        }
    }

    fn record_received(&mut self, bytes: &[u8]) {
        self.received.extend_from_slice(bytes);
        if let Some(f) = self.frames.last_mut() {
            f.received.extend_from_slice(bytes);
        }
    }
}

fn transport_error(what: &str, e: TransportError) -> ErrInfo {
    match e {
        TransportError::Timeout { wanted, got } => op_failed(
            what,
            "timeout",
            format!("{what}：期限内只收到 {got}/{wanted} 个字节"),
        ),
        TransportError::Io(m) => op_failed(what, "io", format!("{what}：{m}")),
    }
}

fn framing(what: &str, note: String) -> ErrInfo {
    op_failed(what, "framing", format!("{what}：{note}"))
}

fn unexpected(what: &str, want: u8, got: u8) -> ErrInfo {
    op_failed(
        what,
        "unexpected-byte",
        format!("{what}：应答首字节期望 {want:02X}，实际收到 {got:02X}"),
    )
    .with_detail("got", Value::str(format!("0x{got:02X}")))
}

fn locked(what: &str) -> ErrInfo {
    op_failed(
        what,
        "locked",
        format!(
            "{what}：目标回 0F（已加密/锁定）。第二实现 stcgal 把 `05` 的 0F 解释为 \
             `MCU is locked`；手册参考代码没有这一条 —— 需要先擦除/解锁再试"
        ),
    )
}

/// 把一次会话的逐帧字节账写进报告（与另三条串口线同一份形状）。
pub fn report_frames(report: &mut zl_probe_core::report::Report, isp: &Isp<SerialTransport>) {
    report.set(
        "frames",
        Value::List(isp.frame_summaries().into_iter().map(Value::str).collect()),
    );
    report.set("sentBytes", Value::int(isp.sent().len() as i64));
    report.set("receivedBytes", Value::int(isp.received().len() as i64));
    report.set("rawRequest", Value::str(isp.sent_hex()));
    report.set("rawResponse", Value::str(isp.received_hex()));
}

/// 造一个 `E9320`（该后端不做这个动作）—— 给 `run` 的"没有读回命令"用。
pub fn unsupported(note: String, missing: &str) -> ErrInfo {
    let d = Diagnostic::new("E9320").arg("what", "stc-isp").note(note);
    ErrInfo::from_diagnostic(ErrKind::BackendUnsupported, d)
        .with_detail("missing", Value::str(missing))
        .with_detail("backend", Value::str("serial-bootloader"))
        .with_detail("protocol", Value::str("stc-isp"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn reason(e: &ErrInfo) -> Option<&str> {
        match e.detail.get("reason") {
            Some(Value::Str(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    // ── 固定向量：**按手册手算**（算法写在注释里，不从实现抄） ──

    /// `05` 的包：data = `05 00 00 5A A5`，len = 5 + 6 = 11 = `00 0B`，
    /// 校验和 = 6A + 00 + 0B + 05 + 00 + 00 + 5A + A5 = 0x0179。
    #[test]
    fn prepare_packet_is_byte_for_byte_documented() {
        let want = vec![
            0x46, 0xB9, 0x6A, 0x00, 0x0B, 0x05, 0x00, 0x00, 0x5A, 0xA5, 0x01, 0x79, 0x16,
        ];
        assert_eq!(packet(DIR_HOST, &prepare_payload()), want);
    }

    /// 芯片 status 应答（夹具值）：data = `50 00 00 36 01 64`，len = 6 + 6 = 12 = `00 0C`，
    /// 校验和 = 68 + 00 + 0C + 50 + 00 + 00 + 36 + 01 + 64 = 0x015F。
    #[test]
    fn status_packet_with_mcu_direction_checksums_over_0x68() {
        let data = [0x50, 0x00, 0x00, 0x36, 0x01, 0x64];
        let want = vec![
            0x46, 0xB9, 0x68, 0x00, 0x0C, 0x50, 0x00, 0x00, 0x36, 0x01, 0x64, 0x01, 0x5F, 0x16,
        ];
        assert_eq!(packet(DIR_MCU, &data), want);
        assert_eq!(parse_packet(&want).unwrap(), data);
    }

    /// `01` 的 data 是 8 字节：`01 arg 40 重装高 重装低 00 00 97`（手册 §8.3 p.803）。
    #[test]
    fn set_baud_payload_has_the_eight_documented_bytes() {
        assert_eq!(
            set_baud_payload(0x01, 0xFFCC),
            vec![0x01, 0x01, 0x40, 0xFF, 0xCC, 0x00, 0x00, 0x97]
        );
    }

    /// 重装数：24 MHz / 115200 → 65536 − (208 + 2)/4 = 65536 − 52 = 65484 = 0xFFCC。
    #[test]
    fn reload_matches_the_manual_formula() {
        assert_eq!(reload_for(24_000_000, 115_200), Some(0xFFCC));
        assert_eq!(reload_for(24_000_000, 0), None);
    }

    /// 第二块起的命令字节是 `02`，地址大端、`5A A5`、代码原样跟在后面。
    #[test]
    fn continuation_write_payload_uses_0x02_and_big_endian_address() {
        assert_eq!(
            write_payload(CMD_WRITE_CONT, 0x1234, &[0xAA, 0xBB]),
            vec![0x02, 0x12, 0x34, 0x5A, 0xA5, 0xAA, 0xBB]
        );
    }

    /// 校验和不符必须点名 `checksum`，不能把坏帧当应答。
    #[test]
    fn bad_checksum_is_named_not_accepted() {
        let mut p = packet(DIR_MCU, &[0x50, 0x00, 0x00, 0x36, 0x01, 0x64]);
        let n = p.len();
        p[n - 2] ^= 0xFF;
        match parse_packet(&p) {
            Err(FrameError::Checksum { .. }) => {}
            other => panic!("期望 checksum 错误，得到 {other:?}"),
        }
    }

    // ── 夹具：一条脚本化的 MCU 传输（记录主机字节与换波特率，按顺序回包） ──

    #[derive(Default)]
    struct FakeMcu {
        responses: VecDeque<Vec<u8>>,
        rx: Vec<u8>,
        sent: Vec<u8>,
        bauds: Vec<u32>,
    }

    impl FakeMcu {
        fn new(responses: Vec<Vec<u8>>) -> FakeMcu {
            FakeMcu {
                responses: responses.into(),
                ..FakeMcu::default()
            }
        }
    }

    impl Transport for FakeMcu {
        fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
            self.sent.extend_from_slice(bytes);
            if bytes == [SYNC] {
                self.bauds.push(HANDSHAKE_BAUD);
            }
            if let Some(r) = self.responses.pop_front() {
                self.rx.extend_from_slice(&r);
            }
            Ok(())
        }

        fn read_exact(&mut self, buf: &mut [u8], _timeout: Duration) -> Result<(), TransportError> {
            if self.rx.len() < buf.len() {
                return Err(TransportError::Timeout {
                    wanted: buf.len(),
                    got: self.rx.len(),
                });
            }
            for (i, b) in buf.iter_mut().enumerate() {
                *b = self.rx[i];
            }
            self.rx.drain(..buf.len());
            Ok(())
        }
    }

    impl StcTransport for FakeMcu {
        fn change_baud(&mut self, baud: u32) -> Result<(), TransportError> {
            self.bauds.push(baud);
            Ok(())
        }
    }

    /// 一条完整会话：7F 握手 → 01 换波特率 → 05 → 03 → 22/02 两块。
    ///
    /// 断言**主机发出去的每一个字节**，以及换波特率的时机（收到 01 应答之后）。
    #[test]
    fn full_flash_session_sends_documented_frames_in_order() {
        let status = packet(DIR_MCU, &[0x50, 0x00, 0x00, 0x36, 0x01, 0x64]);
        let ack01 = packet(DIR_MCU, &[0x01]);
        let ack05 = packet(DIR_MCU, &[0x05]);
        let ack03 = packet(DIR_MCU, &[0x03]);
        let ackw = packet(DIR_MCU, &[0x02, b'T']);
        let fake = FakeMcu::new(vec![status, ack01, ack05, ack03, ackw.clone(), ackw]);
        let mut isp = Isp::new(fake);
        let s = isp.handshake(1).unwrap();
        assert_eq!(s[4], 0x01);
        let reload = isp.set_baud(&s, 24_000_000, 115_200).unwrap();
        assert_eq!(reload, 0xFFCC);
        isp.prepare().unwrap();
        isp.erase().unwrap();
        let data = [0x02, 0x00, 0x80, 0xFE];
        isp.write_flash(0x0000, &data, 128).unwrap();

        let mut want = vec![SYNC];
        want.extend_from_slice(&packet(DIR_HOST, &set_baud_payload(0x01, 0xFFCC)));
        want.extend_from_slice(&packet(DIR_HOST, &prepare_payload()));
        want.extend_from_slice(&packet(DIR_HOST, &erase_payload()));
        want.extend_from_slice(&packet(DIR_HOST, &write_payload(CMD_WRITE, 0x0000, &data)));
        assert_eq!(isp.sent(), want.as_slice());
        // 2400 只在握手时用过；收到 01 应答之后才切到 115200
        assert_eq!(isp.baud(), 115_200);
        assert_eq!(
            isp.frames()
                .iter()
                .map(|f| f.name.as_str())
                .collect::<Vec<_>>(),
            vec!["sync[0]", "set-baud", "prepare", "erase", "write[0]@0x0000"]
        );
        assert_eq!(isp.into_inner().bauds, vec![HANDSHAKE_BAUD, 115_200]);
    }

    /// 第二块必须用 `02`，且地址 = 起始地址 + 128（手册 §8.3 p.804-805）。
    #[test]
    fn second_chunk_uses_command_0x02_and_the_next_address() {
        let status = packet(DIR_MCU, &[0x50, 0, 0, 0, 0x7F, 0]);
        let ack01 = packet(DIR_MCU, &[0x01]);
        let ackw = packet(DIR_MCU, &[0x02, b'T']);
        let fake = FakeMcu::new(vec![status, ack01, ackw.clone(), ackw]);
        let mut isp = Isp::new(fake);
        let s = isp.handshake(1).unwrap();
        isp.set_baud(&s, 24_000_000, 115_200).unwrap();
        let data = vec![0xAA; MAX_CHUNK + 3];
        isp.write_flash(0x0000, &data, MAX_CHUNK).unwrap();
        let frames: Vec<&[u8]> = isp
            .frames()
            .iter()
            .filter(|f| f.name.starts_with("write"))
            .map(|f| f.sent.as_slice())
            .collect();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0][5], CMD_WRITE);
        assert_eq!(frames[1][5], CMD_WRITE_CONT);
        assert_eq!(&frames[1][6..8], &[0x00, 0x80]);
        // 第二块只有 3 字节：payload = 5 + 3，整包 = payload + 8 = 16。
        assert_eq!(frames[1].len(), 8 + 5 + 3);
    }

    /// 握手一个字节都不回 ⇒ `reason = timeout`，且不假装换过波特率。
    #[test]
    fn silent_handshake_names_timeout() {
        let fake = FakeMcu::new(vec![]);
        let mut isp = Isp::new(fake);
        let e = isp.handshake(2).unwrap_err();
        assert_eq!(reason(&e), Some("timeout"));
        assert!(isp.sent().iter().all(|b| *b == SYNC));
        assert_eq!(isp.into_inner().bauds, vec![HANDSHAKE_BAUD, HANDSHAKE_BAUD]);
    }

    /// 线上收到坏校验和 ⇒ `reason = checksum`（不是"没收到"、也不是当成正常应答）。
    #[test]
    fn corrupted_response_is_named_checksum() {
        let mut status = packet(DIR_MCU, &[0x50, 0x00, 0x00, 0x36, 0x01, 0x64]);
        let n = status.len();
        status[n - 2] ^= 0xFF;
        let fake = FakeMcu::new(vec![status]);
        let mut isp = Isp::new(fake);
        let e = isp.handshake(1).unwrap_err();
        assert_eq!(reason(&e), Some("checksum"), "{e:?}");
    }

    /// 写应答不是 `02 54` ⇒ 点名 `unexpected-byte`（不把"别的包"当成功）。
    #[test]
    fn write_nack_is_named() {
        let status = packet(DIR_MCU, &[0x50, 0, 0, 0, 0x7F, 0]);
        let ack01 = packet(DIR_MCU, &[0x01]);
        let bad = packet(DIR_MCU, &[0x02, 0x00]);
        let fake = FakeMcu::new(vec![status, ack01, bad]);
        let mut isp = Isp::new(fake);
        let s = isp.handshake(1).unwrap();
        isp.set_baud(&s, 24_000_000, 115_200).unwrap();
        let e = isp.write_flash(0, &[1, 2], MAX_CHUNK).unwrap_err();
        assert_eq!(reason(&e), Some("unexpected-byte"));
    }
}
