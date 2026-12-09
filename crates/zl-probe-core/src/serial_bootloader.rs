//! **STM32 系统存储器串口引导**后端（`backend = "serial-bootloader"`），协议逐帧照
//! ST **AN3155**《USART protocol used in the STM32 bootloader》。
//!
//! 与 `zl-probe` 的 `native`（USB/SWD 原生后端）的关系：**命令面与报告完全一样**
//! （[`spec/probes.md`](../../../spec/probes.md) §1），差别只有"字节从哪条线出去"。
//! 本模块只做两件事：
//!
//! 1. **协议层**：[`Bootloader`] —— 所有字节与应答都按 AN3155 实现，每个函数上方注明
//!    **页码**（随包资料 `packages/probe/zhul/stm32-an3155/vendor/an3155.md`）；
//! 2. **传输层**：[`Transport`] —— 真串口（[`SerialTransport`]）与**假串口**
//!    （测试里的脚本化传输）走同一个接口，因此协议层能**脱离硬件**逐字节断言。
//!
//! 三条硬规矩（与全仓库一致）：
//!
//! * **不猜**：某型号的引导条件（哪条 USART、哪两个引脚、BOOT 怎么拉）是**每型号**事实，
//!   以 ST **AN2606** 为准、写在芯片包的 `[boot.uart]` 里；拿不到就**点名报错**，
//!   绝不套用别的型号（见 `crates/zl/src/probe.rs` 的前置校验）；
//! * **不静默**：协议层每一条异常路径都带码 + `detail.reason`（`timeout` / `nack` /
//!   `unexpected-byte` / `checksum` / `chip-id` …），脚本按它分支；
//! * **每帧可查**：[`Bootloader::frames`] 记下发出去的**每一个字节**，报告里给
//!   `result.frames`（长帧显式截断并写清总字节数）。
//!
//! 用到的 AN3155 事实（页码=随包 `vendor/an3155.md` 的页脚）：
//!
//! | 事实 | 出处 |
//! | --- | --- |
//! | 主机先发 `0x7F` 同步帧（8 位、偶校验、1 停止位），设备回 `0x79` | §1 Figure 1（p.5） |
//! | 每条命令 = 命令码 + 它的反码（XOR = 0xFF） | §Protection（p.8）第 2 条 |
//! | 校验和 = 已发字节的 XOR，整体 XOR 结果为 0x00 | §Protection（p.8）第 1 条 |
//! | `ACK = 0x79` / `NACK = 0x1F` | §Protection（p.8） |
//! | 串口参数 1200…115200（实测上下限） | §2.1 / §2.2（p.6） |
//! | `Get` / `Get Version` / `Get ID` | §3.1（p.9）/ §3.2（p.12）/ §3.3（p.14） |
//! | `Read Memory` / `Go` / `Write Memory` | §3.4（p.15）/ §3.5（p.18）/ §3.6（p.20） |
//! | `Erase` / `Extended Erase` | §3.7（p.23）/ §3.8（p.26） |
//! | 写块上限 256 字节；`N+1` 必须是 4 的倍数 | §3.6（p.20）与 Figure 12 脚注 2（p.21） |
//! | `Erase` 与 `Extended Erase` **互斥**（设备只会认一个） | Table 2 脚注 4（p.7） |

use std::time::Duration;

use zl_diag::Diagnostic;

use crate::report::{ErrInfo, ErrKind, Value};

/// 同步帧（AN3155 §1 Figure 1，p.5）。
pub const SYNC: u8 = 0x7F;
/// `Get`（AN3155 Table 2，p.7）。
pub const CMD_GET: u8 = 0x00;
/// `Get Version`（AN3155 Table 2，p.7）。
pub const CMD_GET_VERSION: u8 = 0x01;
/// `Get ID`（AN3155 Table 2，p.7）。
pub const CMD_GET_ID: u8 = 0x02;
/// `Read Memory`（AN3155 Table 2，p.7）。
pub const CMD_READ_MEMORY: u8 = 0x11;
/// `Go`（AN3155 Table 2，p.7）。
pub const CMD_GO: u8 = 0x21;
/// `Write Memory`（AN3155 Table 2，p.7）。
pub const CMD_WRITE_MEMORY: u8 = 0x31;
/// `Erase`（AN3155 Table 2，p.7）。
pub const CMD_ERASE: u8 = 0x43;
/// `Extended Erase`（AN3155 Table 2，p.7）。
pub const CMD_EXTENDED_ERASE: u8 = 0x44;
/// 应答：接受（AN3155 §Protection，p.8）。
pub const ACK: u8 = 0x79;
/// 应答：丢弃（AN3155 §Protection，p.8）。
pub const NACK: u8 = 0x1F;
/// 单次 `Write Memory` / `Read Memory` 的最大字节数（AN3155 §3.6 p.20、§3.4 p.15）。
pub const MAX_CHUNK: usize = 256;
/// 默认波特率：115200 —— AN3155 §2.2（p.6）的实测最高值。
pub const DEFAULT_BAUD: u32 = 115_200;
/// 后端注册表键：`backend = "serial-bootloader"` + 缺省协议 `an3155`（STM32）。
pub const KEY: crate::backend::Key =
    crate::backend::Key::new("serial-bootloader", crate::backend::DEFAULT_PROTOCOL);
/// 单次读的等待上限（设备不说话就是"没进引导"）。
pub const READ_TIMEOUT: Duration = Duration::from_millis(1000);

// ───────────────────────────── 传输层 ─────────────────────────────

/// 传输层失败：**超时**与**传输出错**分开 —— 前者是"设备没答"，后者是"这条线用不了"。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    /// 在期限内没拿到足够字节（`got` 是实际拿到多少，便于点名"应答长度不足"）。
    Timeout {
        /// 想要的字节数。
        wanted: usize,
        /// 实际拿到的字节数。
        got: usize,
    },
    /// 打开 / 读写这条线本身失败。
    Io(String),
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransportError::Timeout { wanted, got } => {
                write!(f, "期限内只收到 {got}/{wanted} 个字节")
            }
            TransportError::Io(m) => write!(f, "{m}"),
        }
    }
}

/// **字节传输抽象**：真串口与假串口走同一个接口 —— 协议层因此能脱离硬件单测。
///
/// 语义约定（真串口与假的都必须满足，测试才代表真设备）：
/// * [`Transport::read_exact`] 要么填满 `buf` 返回 `Ok`，要么返回
///   [`TransportError::Timeout`] 并如实报告收到多少（**不许**填一半当成功）；
/// * [`Transport::write_all`] 返回 `Ok` 表示这一串字节已交给这条线。
pub trait Transport {
    /// 发一串字节。
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError>;
    /// 读满 `buf.len()` 个字节（超时按 [`TransportError::Timeout`] 报，含实收字节数）。
    fn read_exact(&mut self, buf: &mut [u8], timeout: Duration) -> Result<(), TransportError>;
}

/// 真串口传输（`serialport` crate，MIT/Apache-2.0）。
///
/// 串口参数按 **AN2606 Table 45（p.116）**：`USART1` 一旦初始化就是 **8 位、偶校验、
/// 1 停止位**；AN3155 §1（p.5）也明说同步帧 `0x7F` 带偶校验位。所以这里**显式**配
/// 8E1 + 无流控，不依赖系统默认值。
pub struct SerialTransport {
    port: Box<dyn serialport::SerialPort>,
}

impl SerialTransport {
    /// 打开串口（8E1、无流控）。失败由调用方转成 `E9321`（探针不在）。
    pub fn open(port: &str, baud: u32) -> Result<SerialTransport, String> {
        Self::open_parity(port, baud, serialport::Parity::Even)
    }

    /// 打开串口（**8N1**、无流控）—— ESP32-C3 的 ROM 引导与内置 USB Serial/JTAG 都是 8N1
    /// （与 STM32 AN3155 的 8E1 不同：帧格式是**每协议**的事实，见 `esp_rom` 的模块头）。
    pub fn open_8n1(port: &str, baud: u32) -> Result<SerialTransport, String> {
        Self::open_parity(port, baud, serialport::Parity::None)
    }

    /// 打开串口（8 数据位、1 停止位、无流控；校验位由调用方定）。
    pub fn open_parity(
        port: &str,
        baud: u32,
        parity: serialport::Parity,
    ) -> Result<SerialTransport, String> {
        let sp = serialport::new(port, baud)
            .data_bits(serialport::DataBits::Eight)
            .parity(parity)
            .stop_bits(serialport::StopBits::One)
            .flow_control(serialport::FlowControl::None)
            .timeout(READ_TIMEOUT)
            .open()
            .map_err(|e| format!("打不开串口 `{port}`：{e}"))?;
        Ok(SerialTransport { port: sp })
    }

    /// 置 DTR（ESP32-C3 的进下载模式复位序列要用它，见 `zl-esp-rom` 的 `usb_jtag_serial_reset`）。
    pub fn set_dtr(&mut self, level: bool) -> Result<(), String> {
        self.port
            .write_data_terminal_ready(level)
            .map_err(|e| format!("置 DTR={} 失败：{e}", u8::from(level)))
    }

    /// 置 RTS。
    pub fn set_rts(&mut self, level: bool) -> Result<(), String> {
        self.port
            .write_request_to_send(level)
            .map_err(|e| format!("置 RTS={} 失败：{e}", u8::from(level)))
    }

    /// 改波特率（STC ISP 的握手 2400 → 下载 115200，见 `zl-stc-isp` 的模块头）。
    ///
    /// 只改这条已打开的线，不重开设备；`serialport` 的 `set_baud_rate` 是标准做法。
    pub fn set_baud(&mut self, baud: u32) -> Result<(), String> {
        self.port
            .set_baud_rate(baud)
            .map_err(|e| format!("把串口波特率改成 {baud} 失败：{e}"))
    }

    /// 清输入缓冲（`loader.py:534-536` 的 `flush_input`；每次 `SYNC` 之前都做一次）。
    pub fn flush_input(&mut self) -> Result<(), String> {
        self.port
            .clear(serialport::ClearBuffer::Input)
            .map_err(|e| format!("清输入缓冲失败：{e}"))
    }
}

impl Transport for SerialTransport {
    fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
        use std::io::Write;
        self.port
            .write_all(bytes)
            .map_err(|e| TransportError::Io(format!("写串口失败：{e}")))?;
        self.port
            .flush()
            .map_err(|e| TransportError::Io(format!("刷新串口失败：{e}")))
    }

    fn read_exact(&mut self, buf: &mut [u8], timeout: Duration) -> Result<(), TransportError> {
        use std::io::Read;
        self.port
            .set_timeout(timeout)
            .map_err(|e| TransportError::Io(format!("设超时失败：{e}")))?;
        let mut got = 0usize;
        while got < buf.len() {
            match self.port.read(&mut buf[got..]) {
                Ok(0) => break,
                Ok(n) => got += n,
                Err(e) if e.kind() == std::io::ErrorKind::TimedOut => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(TransportError::Io(format!("读串口失败：{e}"))),
            }
        }
        if got == buf.len() {
            Ok(())
        } else {
            Err(TransportError::Timeout {
                wanted: buf.len(),
                got,
            })
        }
    }
}

/// 本机可用的串口设备（`zl probe list` 用它提示候选口；拿不到就是空表，不猜）。
pub fn ports() -> Vec<String> {
    let mut out: Vec<String> = serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .map(|p| p.port_name)
        .collect();
    out.sort();
    out
}

/// `present` 的判定（`spec/probes.md` §6.3）：**`--port` 给的设备打得开**才算在。
///
/// 串口设备没有"序列号"可读 ⇒ `serial` 一律 `None`（**拿不到就是不知道**，不编）。
pub fn present(port: Option<&str>) -> (bool, Option<String>) {
    match port {
        Some(p) => (SerialTransport::open(p, DEFAULT_BAUD).is_ok(), None),
        None => (false, None),
    }
}

// ───────────────────────────── 点名错误 ─────────────────────────────

/// `E9322` 操作失败 + **稳定的** `detail.reason`（脚本按它分支，不解析中文）。
pub fn op_failed(what: &str, reason: &str, note: String) -> ErrInfo {
    let d = Diagnostic::new("E9322").arg("what", what).note(note);
    ErrInfo::from_diagnostic(ErrKind::OperationFailed, d)
        .with_detail("reason", Value::str(reason))
        .with_detail("what", Value::str(what))
}

/// `E9321` 探针不在：串口打不开（不存在 / 被别的进程占用 / 权限）。
pub fn hardware_absent(port: &str, note: String) -> ErrInfo {
    let d = Diagnostic::new("E9321").note(note);
    ErrInfo::from_diagnostic(ErrKind::HardwareAbsent, d)
        .with_detail("port", Value::str(port))
        .with_detail("backend", Value::str("serial-bootloader"))
}

/// `E9320` 该后端不做这个动作（这里是"拿不到该型号的引导依据"）。
pub fn backend_unsupported(note: String, missing: &str, chip: &str) -> ErrInfo {
    let d = Diagnostic::new("E9320")
        .arg("what", "serial-bootloader")
        .note(note);
    ErrInfo::from_diagnostic(ErrKind::BackendUnsupported, d)
        .with_detail("missing", Value::str(missing))
        .with_detail("chip", Value::str(chip))
}

/// 打不开串口 → `E9321`（`--port` 指的设备不可用）。
pub fn open_port(port: &str, baud: u32) -> Result<SerialTransport, ErrInfo> {
    SerialTransport::open(port, baud).map_err(|e| {
        hardware_absent(
            port,
            format!(
                "{e}；串口引导需要：① 按芯片包 `[boot.uart]` 的 activation 让芯片停在引导里\
                 （STM32 型号是 BOOT0=1 且 BOOT1=0 后复位：AN2606 Table 2 Pattern 1，p.34）；\
                 ② 主机 RX 接芯片的 txPin、TX 接芯片的 rxPin、共地（引脚取自芯片包 `[boot.uart]`；\
                 STM32 型号是 PA9(TX)/PA10(RX)：AN2606 Table 45，p.116）；\
                 ③ `--port` 指对设备（`zl probe list` 的 result.serialPorts 是候选）。"
            ),
        )
    })
}

// ───────────────────────────── 协议层 ─────────────────────────────

/// **同步那一步的结果**（[`Bootloader::sync`] 的返回值）。
///
/// ST 的引导每次都回 `ACK`（`Fresh`）；GD32VF103 在一次复位周期里**只认第一次** `0x7F`，
/// 之后回 `NACK`（`AlreadySynchronized`）或者干脆把 `0x7F` 当命令码存着等反码（同样按
/// `AlreadySynchronized` 处理，见 [`Bootloader::sync`] 的注释与实测原始字节）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sync {
    /// 设备回了 `ACK(0x79)`：这一次 `0x7F` 就是同步帧（AN3155 §1 Figure 1，p.5）。
    Fresh,
    /// 设备回了 `NACK(0x1F)`：它**已经在引导里且同步过了**，`0x7F` 不在它的命令表里
    /// （AN228 §3 p.7：命令表里没有的命令一律回 NACK）。
    AlreadySynchronized,
}

/// 设备一个字都没回 → `reason=timeout`（点名"不在引导里/线序或波特率不对"）。
fn silence(what: &str) -> ErrInfo {
    op_failed(
        what,
        "timeout",
        format!(
            "{what}：等了 {} ms 只收到 0/1 个字节 —— 设备不在串口引导里、\
             或者线序/波特率不对（进引导与帧格式取自芯片包 `[boot.uart]` 的 activation 与 frame、以及 source；STM32 型号是 BOOT0=1 + BOOT1=0 后复位、8E1：AN2606 Table 45 p.116）",
            READ_TIMEOUT.as_millis()
        ),
    )
}

/// 期望 `ACK` 却收到别的字节 → `reason=unexpected-byte`（并给出实收值）。
fn unexpected_byte(what: &str, b: u8) -> ErrInfo {
    op_failed(
        what,
        "unexpected-byte",
        format!(
            "{what}：期望 ACK(0x79)，实际收到 0x{b:02X} —— 应答错位（多半是上一次命令没读干净，\
             或波特率偏差；AN3155 §Protection p.8）"
        ),
    )
    .with_detail("got", Value::str(format!("0x{b:02X}")))
}

/// 一条命令的字节账：**发出去的每一个字节** + 收到的应答字节。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// 命令名（`sync` / `get` / `write-memory[3]` …）。
    pub name: String,
    /// 发往设备的字节（原样，未截断）。
    pub sent: Vec<u8>,
    /// 这条命令期间从设备收到的字节。
    pub received: Vec<u8>,
}

impl Frame {
    /// 报告里的写法：**长帧显式截断**（带 `…` 与总字节数），不假装它很短。
    pub fn summary(&self) -> String {
        format!("{}: {}", self.name, hex_short(&self.sent))
    }
}

/// 十六进制写法；超过 64 字节时截断，并写清总长（截断可见，不静默）。
pub fn hex_short(bytes: &[u8]) -> String {
    if bytes.len() <= 64 {
        return hex(bytes);
    }
    let head = hex(&bytes[..8]);
    let tail = hex(&bytes[bytes.len() - 4..]);
    format!("{head} … {tail}（共 {} B）", bytes.len())
}

/// 十六进制（大写、空格分隔）。
pub fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// 把字节切成 AN3155 的写块：每块 ≤ [`MAX_CHUNK`]（§3.6 p.20「最大 256 字节」），
/// **最后一块补 `0xFF` 到 4 的倍数** —— Figure 12 脚注 2（p.21）要求 `N+1` 是 4 的倍数，
/// 而 `0xFF` 正是擦除态，所以补出来的字节不改变 Flash 内容。
pub fn write_plan(data: &[u8]) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    for chunk in data.chunks(MAX_CHUNK) {
        let mut c = chunk.to_vec();
        while c.len() % 4 != 0 {
            c.push(0xFF);
        }
        out.push(c);
    }
    out
}

/// 已发字节的 XOR 校验和（AN3155 §Protection 第 1 条，p.8）。
fn xor(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |a, b| a ^ b)
}

/// 一条串口引导会话（协议层状态机）。
///
/// 每个公开动作都**先** [`Bootloader::enter`]（同步 → `Get` → `Get ID` → `Get Version`）：
/// 命令面因此与"设备现在是不是在引导里"解耦 —— 不在引导里就是超时点名，
/// 而不是发一堆字节出去然后猜。
pub struct Bootloader<T: Transport> {
    link: T,
    sent: Vec<u8>,
    received: Vec<u8>,
    frames: Vec<Frame>,
    version: Option<u8>,
    commands: Vec<u8>,
    chip_id: Option<u16>,
    sync_mode: Option<Sync>,
}

/// 首个不一致的字节：（地址, 期望值, 实际值）。
pub type Mismatch = (u64, u8, u8);

impl<T: Transport> Bootloader<T> {
    /// 用一条传输建一个会话。
    pub fn new(link: T) -> Bootloader<T> {
        Bootloader {
            link,
            sent: Vec::new(),
            received: Vec::new(),
            frames: Vec::new(),
            version: None,
            commands: Vec::new(),
            chip_id: None,
            sync_mode: None,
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

    /// 协议版本（`Get` / `Get Version` 的应答）。
    pub fn version(&self) -> Option<u8> {
        self.version
    }

    /// `Get` 报的命令码表（用来决定 `Erase` / `Extended Erase` —— 两者互斥，p.7 脚注 4）。
    pub fn commands(&self) -> &[u8] {
        &self.commands
    }

    /// 设备自己报的芯片 ID（`Get ID` 的 PID，MSB 先）。
    pub fn chip_id(&self) -> Option<u16> {
        self.chip_id
    }

    /// 这次进引导时**同步那一步是怎么过的**（`None` = 还没同步过）。
    pub fn sync_mode(&self) -> Option<Sync> {
        self.sync_mode
    }

    /// 设备报的命令表里有没有这条命令。
    pub fn supports(&self, cmd: u8) -> bool {
        self.commands.contains(&cmd)
    }

    /// 逐帧摘要（报告 `result.frames`）。
    pub fn frame_summaries(&self) -> Vec<String> {
        self.frames.iter().map(Frame::summary).collect()
    }

    // ── 记账与收发原语 ──

    fn begin(&mut self, name: impl Into<String>) {
        self.frames.push(Frame {
            name: name.into(),
            sent: Vec::new(),
            received: Vec::new(),
        });
    }

    fn record_sent(&mut self, bytes: &[u8]) {
        self.sent.extend_from_slice(bytes);
        if let Some(f) = self.frames.last_mut() {
            f.sent.extend_from_slice(bytes);
        }
    }

    fn record_got(&mut self, bytes: &[u8]) {
        self.received.extend_from_slice(bytes);
        if let Some(f) = self.frames.last_mut() {
            f.received.extend_from_slice(bytes);
        }
    }

    /// 写一串字节（失败点名 `E9322` / `reason=io`）。
    fn wr(&mut self, bytes: &[u8], what: &str) -> Result<(), ErrInfo> {
        self.link.write_all(bytes).map_err(|e| {
            op_failed(
                what,
                "io",
                format!("写 {what} 的第 {} 个字节时传输层失败：{e}", self.sent.len()),
            )
        })?;
        self.record_sent(bytes);
        Ok(())
    }

    /// 读满 `n` 个字节（不足即点名：`reason=timeout`，并如实报告收到多少）。
    fn rd(&mut self, n: usize, what: &str) -> Result<Vec<u8>, ErrInfo> {
        let mut buf = vec![0u8; n];
        if let Err(e) = self.link.read_exact(&mut buf, READ_TIMEOUT) {
            let got = match &e {
                TransportError::Timeout { got, .. } => *got,
                TransportError::Io(_) => 0,
            };
            self.record_got(&buf[..got.min(n)]);
            return Err(match e {
                TransportError::Timeout { wanted, got } => op_failed(
                    what,
                    "timeout",
                    format!(
                        "{what}：等了 {} ms 只收到 {got}/{wanted} 个字节 —— 设备不在串口引导里、\
                         或者线序/波特率不对（进引导与帧格式取自芯片包 `[boot.uart]` 的 activation 与 frame、以及 source；STM32 型号是 BOOT0=1 + BOOT1=0 后复位、8E1：AN2606 Table 45 p.116）",
                        READ_TIMEOUT.as_millis()
                    ),
                ),
                TransportError::Io(m) => op_failed(what, "io", format!("{what}：读串口失败：{m}")),
            });
        }
        self.record_got(&buf);
        Ok(buf)
    }

    /// 读 **1 个字节**：超时返回 `None`（不报错），其余传输错误照旧点名 `reason=io`。
    ///
    /// 为什么单独一个原语：**同步**那一步要把"超时"和"NACK"分开判（见 [`Bootloader::sync`]），
    /// 而 [`Bootloader::rd`] 把超时直接变成了错误。
    fn try_read_one(&mut self, what: &str) -> Result<Option<u8>, ErrInfo> {
        let mut buf = [0u8; 1];
        match self.link.read_exact(&mut buf, READ_TIMEOUT) {
            Ok(()) => {
                self.record_got(&buf);
                Ok(Some(buf[0]))
            }
            Err(TransportError::Timeout { got, .. }) => {
                self.record_got(&buf[..got.min(1)]);
                Ok(None)
            }
            Err(TransportError::Io(m)) => {
                Err(op_failed(what, "io", format!("{what}：读串口失败：{m}")))
            }
        }
    }

    /// 等一个 `ACK`（收到 `NACK` → `reason=nack`；收到别的字节 → `reason=unexpected-byte`）。
    fn expect_ack(&mut self, what: &str) -> Result<(), ErrInfo> {
        let b = self.rd(1, what)?[0];
        if b == ACK {
            return Ok(());
        }
        if b == NACK {
            return Err(op_failed(
                what,
                "nack",
                format!(
                    "{what}：设备回 NACK(0x1F) —— 命令被拒绝（地址非法 / 读保护 / 该命令不支持；\
                     AN3155 §Protection p.8）"
                ),
            )
            .with_detail("got", Value::str("0x1F")));
        }
        Err(unexpected_byte(what, b))
    }

    /// 发一条命令的"命令码 + 反码"（AN3155 §Protection 第 2 条，p.8）。
    fn cmd(&mut self, code: u8, what: &str) -> Result<(), ErrInfo> {
        self.wr(&[code, !code], what)
    }

    // ── 各命令（每条都注明 AN3155 的页码） ──

    /// **同步**：主机发 `0x7F`，设备回 `0x79`（AN3155 §1 Figure 1，p.5）。
    ///
    /// 返回**这次到底是同步上了、还是本来就已经同步过**（[`Sync`]）—— 后者在 ST 的引导上
    /// 见不到（它每次都回 ACK），但在 **GD32VF103 上实测到两种表现**（原始字节见
    /// `docs/15` §S58、`spec/probes.md` §6.10）：
    ///
    /// * `0x7F` 回 **`NACK(0x1F)`**：一次电源/复位周期里 `0x7F` **只认第一次**，之后设备把
    ///   `0x7F` 当成"不认识的命令"回 NACK（AN228 §3 p.7 的原文就是这个规则：命令表里没有的
    ///   命令一律 NACK，而 GD 的命令表里**没有** `0x7F`）—— 这时**不需要也做不到**再同步，
    ///   直接往下发命令即可（实测：紧接着 `00 FF` 能拿到完整的 `Get` 应答）；
    /// * **超时（一个字节都没回）**：设备把单个 `0x7F` 当成**命令码的第一个字节**存着等反码
    ///   （实测：紧接着再发一个 `0x7F` 凑成一对 → 回 NACK，之后命令正常）。所以这里**补发
    ///   一个 `0x7F` 把半帧冲掉**，再判：有 NACK ⇒ 已同步；还是超时 ⇒ 真的不在引导里（报错）。
    ///
    /// 为什么把这两种情况算成功：它们都是"设备活着、在引导里、而且已经能收命令"的**确定证据**
    /// （NACK 本身就是一个合法应答字节）；报告里的帧账仍然把 `sync: 7F` 与实收字节都记下来，
    /// 不是静默。
    pub fn sync(&mut self) -> Result<Sync, ErrInfo> {
        self.begin("sync");
        self.wr(&[SYNC], "sync")?;
        if let Some(b) = self.try_read_one("sync")? {
            return match b {
                ACK => Ok(Sync::Fresh),
                NACK => Ok(Sync::AlreadySynchronized),
                _ => Err(unexpected_byte("sync", b)),
            };
        }
        // 超时：多半是"已同步的引导把 0x7F 当命令码存着"。补发同一个字节凑完这一对，
        // 让设备把缓冲清干净（它会回 NACK：0x7F 不在命令表里）。
        self.wr(&[SYNC], "sync")?;
        match self.try_read_one("sync")? {
            Some(ACK) => Ok(Sync::Fresh),
            Some(NACK) => Ok(Sync::AlreadySynchronized),
            Some(b) => Err(unexpected_byte("sync", b)),
            None => Err(silence("sync")),
        }
    }

    /// **`Get`**（AN3155 §3.1 Figure 3，p.9-10）：`0x00 0xFF` → ACK → `N` →
    /// `N+1` 字节（第 1 个是协议版本，其后是支持的**命令码**）→ ACK。
    pub fn get(&mut self) -> Result<(), ErrInfo> {
        self.begin("get");
        self.cmd(CMD_GET, "get")?;
        self.expect_ack("get")?;
        let n = self.rd(1, "get")?[0] as usize;
        let data = self.rd(n + 1, "get")?;
        self.expect_ack("get")?;
        self.version = Some(data[0]);
        self.commands = data[1..].to_vec();
        Ok(())
    }

    /// **`Get ID`**（AN3155 §3.3 Figure 6，p.14）：`0x02 0xFD` → ACK → `N` →
    /// `N+1` 字节 PID（第 1 个是 MSB、第 2 个是 LSB）→ ACK。
    pub fn get_id(&mut self) -> Result<(), ErrInfo> {
        self.begin("get-id");
        self.cmd(CMD_GET_ID, "get-id")?;
        self.expect_ack("get-id")?;
        let n = self.rd(1, "get-id")?[0] as usize;
        let data = self.rd(n + 1, "get-id")?;
        self.expect_ack("get-id")?;
        if data.len() < 2 {
            return Err(op_failed(
                "get-id",
                "length",
                format!("get-id：PID 至少 2 字节，设备只给了 {}", data.len()),
            ));
        }
        self.chip_id = Some(u16::from_be_bytes([data[0], data[1]]));
        Ok(())
    }

    /// **`Get Version`**（AN3155 §3.2 Figure 5，p.12-13）：`0x01 0xFE` → ACK →
    /// 3 字节（版本 + 两个兼容占位 0x00）→ ACK。
    pub fn get_version(&mut self) -> Result<(), ErrInfo> {
        self.begin("get-version");
        self.cmd(CMD_GET_VERSION, "get-version")?;
        self.expect_ack("get-version")?;
        let data = self.rd(3, "get-version")?;
        self.expect_ack("get-version")?;
        self.version = Some(data[0]);
        Ok(())
    }

    /// **`Read Memory`**（AN3155 §3.4 Figure 8/9，p.15-17，一次 ≤ [`MAX_CHUNK`]）：
    /// 主机发 `0x11 0xEE` → 等 ACK → 发 4 字节地址（MSB 先）+ XOR → 等 ACK →
    /// 发 `N`(= 字节数-1) + 它的反码（p.15 Byte 8/9 的"checksum"）→ 等 ACK →
    /// 收 `N+1` 字节数据。
    ///
    /// **注意方向**：`N` 与它的反码是**主机发出去**的（p.15："The host sends bytes to the STM32
    /// as follows … Byte 8: The number of bytes to be read – 1 … Byte 9: Checksum"），
    /// 设备只回 ACK 再送数据 —— 把这两个字节当成设备回的，整条读路径都会错位。
    pub fn read_memory(&mut self, addr: u32, len: usize) -> Result<Vec<u8>, ErrInfo> {
        if len == 0 || len > MAX_CHUNK {
            return Err(op_failed(
                "read-memory",
                "length",
                format!(
                    "read-memory：一次读 1..={MAX_CHUNK} 字节（AN3155 §3.4 p.15 的 N ≤ 255），收到 {len}"
                ),
            ));
        }
        self.begin(format!("read-memory 0x{addr:08X} {len} B"));
        self.cmd(CMD_READ_MEMORY, "read-memory")?;
        self.expect_ack("read-memory")?;
        let a = addr.to_be_bytes();
        let mut f = a.to_vec();
        f.push(xor(&a));
        self.wr(&f, "read-memory")?;
        self.expect_ack("read-memory")?;
        // Byte 8/9：N 与它的反码（XOR = 0xFF）—— 由**主机**发出，作为这一段的校验。
        let n = (len - 1) as u8;
        self.wr(&[n, !n], "read-memory")?;
        self.expect_ack("read-memory")?;
        self.rd(len, "read-memory")
    }

    /// **`Write Memory`**（AN3155 §3.6 Figure 12/13，p.20-23，一次 ≤ [`MAX_CHUNK`]）：
    /// `0x31 0xCE` → ACK → 4 字节地址（MSB 先）+ XOR → ACK →
    /// `N`(= 字节数-1) → `N+1` 字节数据 → XOR(`N`, 数据…) → ACK。
    pub fn write_memory(&mut self, addr: u32, data: &[u8]) -> Result<(), ErrInfo> {
        if data.is_empty() || data.len() > MAX_CHUNK {
            return Err(op_failed(
                "write-memory",
                "length",
                format!(
                    "write-memory：一次写 1..={MAX_CHUNK} 字节（AN3155 §3.6 p.20），收到 {}",
                    data.len()
                ),
            ));
        }
        if data.len() % 4 != 0 {
            return Err(op_failed(
                "write-memory",
                "not-multiple-of-4",
                format!(
                    "write-memory：N+1 = {} 不是 4 的倍数（AN3155 Figure 12 脚注 2，p.21）—— \
                     擦写产物时用 serial_bootloader::write_plan 补齐（补 0xFF = 擦除态）",
                    data.len()
                ),
            ));
        }
        self.begin(format!("write-memory 0x{addr:08X} {} B", data.len()));
        self.cmd(CMD_WRITE_MEMORY, "write-memory")?;
        self.expect_ack("write-memory")?;
        let a = addr.to_be_bytes();
        let mut f = a.to_vec();
        f.push(xor(&a));
        self.wr(&f, "write-memory")?;
        self.expect_ack("write-memory")?;
        let n = (data.len() - 1) as u8;
        let mut payload = Vec::with_capacity(data.len() + 2);
        payload.push(n);
        payload.extend_from_slice(data);
        payload.push(xor(&payload));
        self.wr(&payload, "write-memory")?;
        self.expect_ack("write-memory")
    }

    /// **整片擦除**：设备认 `Extended Erase` 就用它（`0x44`：`0xFF 0xFF` + 校验 `0x00`，
    /// §3.8 p.26-28），否则用 `Erase`（`0x43`：`0xFF 0x00` + 校验 `0xFF`，§3.7 p.23-25）。
    ///
    /// 两条命令**互斥**（Table 2 脚注 4，p.7），选哪条由 `Get` 报的命令表决定 —— 不猜。
    /// 返回实际用的命令名。
    pub fn erase_all(&mut self) -> Result<&'static str, ErrInfo> {
        if self.supports(CMD_EXTENDED_ERASE) {
            self.begin("erase-all(extended 0x44)");
            self.cmd(CMD_EXTENDED_ERASE, "erase")?;
            self.expect_ack("erase")?;
            // 0xFFFF = 全局整片擦除，校验和在特殊擦除时是 0x00（§3.8 p.26）。
            self.wr(&[0xFF, 0xFF, 0x00], "erase")?;
            self.expect_ack("erase")?;
            Ok("extended-erase")
        } else if self.supports(CMD_ERASE) {
            self.begin("erase-all(0x43)");
            self.cmd(CMD_ERASE, "erase")?;
            self.expect_ack("erase")?;
            // 0xFF = 全局擦除，下一字节 0x00，校验和 = XOR(0xFF, 0x00) = 0xFF（§3.7 p.23-25）。
            self.wr(&[0xFF, 0x00, 0xFF], "erase")?;
            self.expect_ack("erase")?;
            Ok("erase")
        } else {
            Err(op_failed(
                "erase",
                "no-erase-command",
                format!(
                    "erase：设备的 `Get` 命令表里既没有 Erase(0x43) 也没有 Extended Erase(0x44) \
                     —— 这条命令表是 {:02X?}；不猜、不换别的动作",
                    self.commands
                ),
            ))
        }
    }

    /// **`Go`**（AN3155 §3.5 Figure 10/11，p.18-20）：`0x21 0xDE` → ACK →
    /// 4 字节地址（MSB 先）+ XOR → ACK → 设备跳到该地址。
    pub fn go(&mut self, addr: u32) -> Result<(), ErrInfo> {
        self.begin(format!("go 0x{addr:08X}"));
        self.cmd(CMD_GO, "go")?;
        self.expect_ack("go")?;
        let a = addr.to_be_bytes();
        let mut f = a.to_vec();
        f.push(xor(&a));
        self.wr(&f, "go")?;
        self.expect_ack("go")
    }

    /// **这次进引导时没发的识别命令**（设备的 `Get` 命令表里没有它）。
    ///
    /// 只有 `get-id`(0x02) 与 `get-version`(0x01) 会被跳过：它们是**识别**用的，不是烧写
    /// 必需的；而"命令表里没有的命令一律回 NACK"是这些引导程序的共同语义（ST AN3155
    /// §Protection p.8 的 NACK、GD **AN228 §3 p.7** 的原文："The bootloader will response
    /// a NACK byte, when the received CODE is not one listed in the above table"）。
    ///
    /// **不静默**：跳过了谁由这个方法说出来；报告里对应的 `result.chipId` 就是空
    /// （拿不到就是不知道，不编一个），帧账里也没有那一帧。
    pub fn skipped(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if !self.supports(CMD_GET_ID) {
            out.push("get-id");
        }
        if !self.supports(CMD_GET_VERSION) {
            out.push("get-version");
        }
        out
    }

    /// **进入引导**：同步 → `Get` →（`Get ID` → `Get Version`，只对设备声明过的发问），
    /// 并（给了期望 ID 时）核对设备报的 PID。
    ///
    /// **为什么按 `Get` 的命令表决定发不发那两条**：它们是**识别**命令，不是烧写必需的，
    /// 而不同引导程序的命令表并不一样 —— ST 的 F10xxx 报 11 条（含 `0x01`/`0x02`，
    /// AN3155 Table 2 p.7），GD 的报 10 条（`00 11 21 31 44 63 73 82 92 06`，**没有**
    /// `0x01`/`0x02`，GD **AN228 Table 3-1 p.7** 与 Figure 4-2 的应答 p.10）。
    /// 命令表里没有的命令，引导程序回 `NACK`（AN228 §3 p.7），于是"照发"会让整条
    /// 烧写路径在**识别**这一步就断掉 —— 这与本文件对待 `Erase`/`Extended Erase`
    /// 的态度是同一条规矩（Table 2 脚注 4 p.7：按设备报的命令表选，**不猜**）。
    ///
    /// 期望 ID 来自**芯片包**（`[boot.uart] id`，来源 AN2606 Table 226 p.518）：
    /// 对不上就是"这块板子不是包声明的那个型号"，引导条件（USART/引脚）也就不适用 ——
    /// 点名 `reason=chip-id` 而不是继续按错的型号烧。设备没报 ID（表里没这条）就不校验
    /// （拿不到就是不知道）。
    pub fn enter(&mut self, expect_id: Option<u16>) -> Result<(), ErrInfo> {
        self.sync_mode = Some(self.sync()?);
        self.get()?;
        if self.supports(CMD_GET_ID) {
            self.get_id()?;
        }
        if self.supports(CMD_GET_VERSION) {
            self.get_version()?;
        }
        if let (Some(expect), Some(got)) = (expect_id, self.chip_id)
            && expect != got
        {
            return Err(op_failed(
                "get-id",
                "chip-id",
                format!(
                    "get-id：芯片包声明 PID = 0x{expect:04X}，设备报的是 0x{got:04X} —— \
                     引导条件（USART/引脚/BOOT）是**每型号**事实（AN2606），不套用到别的型号"
                ),
            )
            .with_detail("expected", Value::str(format!("0x{expect:04X}")))
            .with_detail("got", Value::str(format!("0x{got:04X}"))));
        }
        Ok(())
    }

    /// **烧写全流程**：进入引导 → 整片擦除 → 按 [`write_plan`] 分块写。
    ///
    /// **不**在末尾跳转（跳转是 `Go`，对应 `reset` 能力）—— 这样 `verify` 能在同一次
    /// 引导会话里接着读回，也符合 `spec/probes.md` §8 对 `flash`（"擦除需要的区域并写入产物"）
    /// 与 `reset`（"复位并运行"）的分工。
    pub fn flash_image(
        &mut self,
        addr: u32,
        data: &[u8],
        expect_id: Option<u16>,
    ) -> Result<&'static str, ErrInfo> {
        if data.is_empty() {
            return Err(op_failed(
                "flash",
                "length",
                "flash：产物是空的，没什么可写（不许报成功）".to_string(),
            ));
        }
        self.enter(expect_id)?;
        let erase = self.erase_all()?;
        let mut offset = 0u32;
        for chunk in write_plan(data) {
            self.write_memory(addr + offset, &chunk)?;
            offset += chunk.len() as u32;
        }
        Ok(erase)
    }

    /// **读回逐字节比对**（`verify` 能力）：进入引导后按 ≤256 字节分块读回，与自己手里的
    /// 产物逐字节比。返回（不一致字节数, 首个不一致的（地址, 期望, 实际））。
    pub fn verify_image(
        &mut self,
        addr: u32,
        data: &[u8],
        expect_id: Option<u16>,
    ) -> Result<(usize, Option<Mismatch>), ErrInfo> {
        if data.is_empty() {
            return Err(op_failed(
                "verify",
                "length",
                "verify：产物是空的，没有可比对的数据".to_string(),
            ));
        }
        self.enter(expect_id)?;
        let mut got: Vec<u8> = Vec::with_capacity(data.len());
        let mut offset = 0usize;
        while offset < data.len() {
            let n = (data.len() - offset).min(MAX_CHUNK);
            let part = self.read_memory(addr + offset as u32, n)?;
            got.extend_from_slice(&part);
            offset += n;
        }
        Ok(crate::verify::compare_readback(
            &[(u64::from(addr), data.to_vec())],
            &[(u64::from(addr), got)],
        ))
    }

    /// **整段读内存**（`read` 能力）：按 ≤256 字节分块。
    pub fn read_image(
        &mut self,
        addr: u32,
        len: u32,
        expect_id: Option<u16>,
    ) -> Result<Vec<u8>, ErrInfo> {
        if len == 0 {
            return Err(op_failed(
                "read",
                "length",
                "read：长度是 0，没有可读的字节".to_string(),
            ));
        }
        self.enter(expect_id)?;
        let mut out: Vec<u8> = Vec::with_capacity(len as usize);
        let mut offset = 0u32;
        while offset < len {
            let n = ((len - offset) as usize).min(MAX_CHUNK);
            out.extend_from_slice(&self.read_memory(addr + offset, n)?);
            offset += n as u32;
        }
        Ok(out)
    }

    /// **整段写内存**（`write` 能力）：按 ≤256 字节分块；长度必须是 4 的倍数
    /// （AN3155 Figure 12 脚注 2，p.21）—— 这是协议约束，**不替用户补字节**。
    pub fn write_image(
        &mut self,
        addr: u32,
        data: &[u8],
        expect_id: Option<u16>,
    ) -> Result<(), ErrInfo> {
        if data.is_empty() {
            return Err(op_failed(
                "write",
                "length",
                "write：没有要写的字节".to_string(),
            ));
        }
        if data.len() % 4 != 0 {
            return Err(op_failed(
                "write",
                "not-multiple-of-4",
                format!(
                    "write：{} 字节不是 4 的倍数（AN3155 Figure 12 脚注 2，p.21 要求 N+1 是 4 的倍数）\
                     —— 想要补齐就用 `zl flash`（它按擦除态 0xFF 补齐）",
                    data.len()
                ),
            ));
        }
        self.enter(expect_id)?;
        let mut offset = 0u32;
        for chunk in data.chunks(MAX_CHUNK) {
            self.write_memory(addr + offset, chunk)?;
            offset += chunk.len() as u32;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **脚本化假传输**：应答就是预先排好的一串字节，读多少取多少；取不够 = 超时/短应答。
    /// 发出去的每一个字节都记在 `tx` 里 —— 逐帧断言靠它。
    struct FakeLink {
        rx: Vec<u8>,
        pos: usize,
        tx: Vec<u8>,
    }

    impl FakeLink {
        fn new(rx: Vec<u8>) -> FakeLink {
            FakeLink {
                rx,
                pos: 0,
                tx: Vec::new(),
            }
        }
    }

    impl Transport for FakeLink {
        fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
            self.tx.extend_from_slice(bytes);
            Ok(())
        }

        fn read_exact(&mut self, buf: &mut [u8], _timeout: Duration) -> Result<(), TransportError> {
            let avail = self.rx.len() - self.pos;
            if avail < buf.len() {
                let got = avail;
                buf[..got].copy_from_slice(&self.rx[self.pos..]);
                self.pos = self.rx.len();
                return Err(TransportError::Timeout {
                    wanted: buf.len(),
                    got,
                });
            }
            buf.copy_from_slice(&self.rx[self.pos..self.pos + buf.len()]);
            self.pos += buf.len();
            Ok(())
        }
    }

    /// **会先超时一次**的假传输：第一次 `read_exact` 直接报超时（模拟"设备把 0x7F 存着等反码"），
    /// 之后按脚本给字节 —— 专门用来验同步帧的"半帧"路径。
    struct LazyLink {
        rx: Vec<u8>,
        pos: usize,
        reads: usize,
        tx: Vec<u8>,
    }

    impl LazyLink {
        fn new(rx: Vec<u8>) -> LazyLink {
            LazyLink {
                rx,
                pos: 0,
                reads: 0,
                tx: Vec::new(),
            }
        }
    }

    impl Transport for LazyLink {
        fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
            self.tx.extend_from_slice(bytes);
            Ok(())
        }

        fn read_exact(&mut self, buf: &mut [u8], _timeout: Duration) -> Result<(), TransportError> {
            self.reads += 1;
            if self.reads == 1 {
                return Err(TransportError::Timeout {
                    wanted: buf.len(),
                    got: 0,
                });
            }
            let avail = self.rx.len() - self.pos;
            if avail < buf.len() {
                return Err(TransportError::Timeout {
                    wanted: buf.len(),
                    got: 0,
                });
            }
            buf.copy_from_slice(&self.rx[self.pos..self.pos + buf.len()]);
            self.pos += buf.len();
            Ok(())
        }
    }

    /// 一个会话（应答脚本已排好）。
    fn session(rx: Vec<u8>) -> Bootloader<FakeLink> {
        Bootloader::new(FakeLink::new(rx))
    }

    /// 已发字节的 XOR（测试里**独立**算一遍，不调实现里的 `xor`）。
    fn cks(bytes: &[u8]) -> u8 {
        let mut a = 0u8;
        for b in bytes {
            a ^= *b;
        }
        a
    }

    /// F103 这颗（引导 V2.2）的 `Get` 应答：ACK + N=0x0B + 版本 + 11 个命令码 + ACK。
    ///
    /// 第 10 个命令码是 **0x43（Erase）而不是 0x44**：AN3155 Table 2 脚注 4（p.7）说两者互斥；
    /// AN2606 Table 46（p.117）说 STM32F10xxx 的引导是 V2.2（用 `Erase`）。
    fn f103_get() -> Vec<u8> {
        let mut v = vec![ACK, 0x0B, 0x22];
        v.extend_from_slice(&[
            CMD_GET,
            CMD_GET_VERSION,
            CMD_GET_ID,
            CMD_READ_MEMORY,
            CMD_GO,
            CMD_WRITE_MEMORY,
            CMD_ERASE,
            0x63,
            0x73,
            0x82,
            0x92,
        ]);
        v.push(ACK);
        v
    }

    /// `Get ID` 应答：ACK + N=0x01 + PID 0x0410（AN2606 Table 226 p.518：F10xxx Medium-density）+ ACK。
    fn f103_id() -> Vec<u8> {
        vec![ACK, 0x01, 0x04, 0x10, ACK]
    }

    /// `Get Version` 应答：ACK + 版本 + 两个兼容 0x00 + ACK（§3.2 p.13）。
    fn version_resp() -> Vec<u8> {
        vec![ACK, 0x22, 0x00, 0x00, ACK]
    }

    /// 一次完整的进入引导（sync + get + get-id + get-version）的应答流。
    fn enter_stream() -> Vec<u8> {
        let mut v = vec![ACK];
        v.extend_from_slice(&f103_get());
        v.extend_from_slice(&f103_id());
        v.extend_from_slice(&version_resp());
        v
    }

    /// **同步帧就是 `7F` 一个字节**，且设备回 `79` 才算过（AN3155 §1 p.5）。
    #[test]
    fn sync_sends_exactly_7f() {
        let mut bl = session(vec![ACK]);
        bl.sync().expect("同步应成功");
        assert_eq!(bl.sent(), &[0x7F], "发往设备的第一个字节必须只有 7F");
        assert_eq!(bl.received(), &[0x79]);
        assert_eq!(bl.frames()[0].summary(), "sync: 7F");
    }

    /// `Get` 的字节：`00 FF`，并按「N + N+1 字节 + ACK」收（§3.1 Figure 3 p.9-10）。
    /// 命令表里是 **0x43**（Erase），不是 0x44 —— F103 引导 V2.2 的事实。
    #[test]
    fn get_sends_00ff_and_learns_the_command_table() {
        let mut bl = session(f103_get());
        bl.get().expect("Get 应成功");
        assert_eq!(bl.sent(), &[0x00, 0xFF], "Get = 命令码 + 反码");
        assert_eq!(bl.version(), Some(0x22));
        assert!(bl.supports(CMD_ERASE), "命令表里应有 0x43");
        assert!(
            !bl.supports(CMD_EXTENDED_ERASE),
            "F103 的引导是 V2.2：命令表里没有 0x44（Erase / Extended Erase 互斥，p.7 脚注 4）"
        );
        assert_eq!(bl.commands().len(), 11, "N=11 表示后面跟 11 个命令码");
    }

    /// `Get ID` 的字节 `02 FD`；PID 按 MSB 先 → `0x0410`（§3.3 p.14 + AN2606 Table 226 p.518）。
    #[test]
    fn get_id_sends_02fd_and_reads_pid_msb_first() {
        let mut bl = session(f103_id());
        bl.get_id().expect("Get ID 应成功");
        assert_eq!(bl.sent(), &[0x02, 0xFD]);
        assert_eq!(
            bl.chip_id(),
            Some(0x0410),
            "byte3=0x04(MSB) byte4=0x10(LSB)"
        );
    }

    /// `Get Version` 的字节 `01 FE`（§3.2 p.12），后面收 3 字节 + ACK。
    #[test]
    fn get_version_sends_01fe() {
        let mut bl = session(version_resp());
        bl.get_version().expect("Get Version 应成功");
        assert_eq!(bl.sent(), &[0x01, 0xFE]);
        assert_eq!(bl.version(), Some(0x22));
    }

    /// **`Write Memory` 的逐字节断言**（§3.6 p.20-23）：
    /// `31 CE` → `08 00 00 00 08` → `FF` + 256 字节数据 + XOR 校验。
    #[test]
    fn write_memory_frame_bytes_are_exact() {
        let data: Vec<u8> = (0..MAX_CHUNK).map(|i| i as u8).collect();
        // 三次 ACK：命令、地址、数据+校验
        let mut bl = session(vec![ACK, ACK, ACK]);
        bl.write_memory(0x0800_0000, &data).expect("写应成功");

        let mut want: Vec<u8> = vec![0x31, 0xCE]; // 命令码 + 反码
        want.extend_from_slice(&[0x08, 0x00, 0x00, 0x00, 0x08]); // 地址 + XOR(地址)
        want.push(0xFF); // N = 256-1
        want.extend_from_slice(&data);
        // 校验和 = XOR(N, 数据…) —— 测试里独立算（0x00..=0xFF 全异或 = 0x00）
        want.push(0xFF ^ cks(&data));
        assert_eq!(cks(&data), 0x00, "0..=255 的异或独立真值");
        assert_eq!(bl.sent(), want.as_slice(), "Write Memory 的每一个字节");
    }

    /// **`Go` 的逐字节断言**（§3.5 p.18-20）：`21 DE` + 地址 + XOR。
    #[test]
    fn go_frame_bytes_are_exact() {
        let mut bl = session(vec![ACK, ACK]);
        bl.go(0x0800_0000).expect("Go 应成功");
        assert_eq!(
            bl.sent(),
            &[0x21, 0xDE, 0x08, 0x00, 0x00, 0x00, 0x08],
            "Go = 21 DE + 地址(MSB 先) + XOR(地址)"
        );
    }

    /// **`Read Memory` 的逐字节断言**（§3.4 p.15）：
    /// `11 EE` → 地址 + XOR → `N` + `N` 的反码 → 数据。
    #[test]
    fn read_memory_frame_bytes_are_exact() {
        // ACK(命令) + ACK(地址) + ACK(长度+校验) + 数据字节
        let rx = vec![ACK, ACK, ACK, 0xDE, 0xAD, 0xBE, 0xEF];
        let mut bl = session(rx);
        let got = bl.read_memory(0x0800_0000, 4).expect("读应成功");
        assert_eq!(got, vec![0xDE, 0xAD, 0xBE, 0xEF]);
        // 0x11 0xEE + 地址 4 字节 + XOR + (4-1)=0x03 + ~0x03=0xFC
        assert_eq!(
            bl.sent(),
            &[0x11, 0xEE, 0x08, 0x00, 0x00, 0x00, 0x08, 0x03, 0xFC],
            "Read Memory = 11 EE + 地址 + XOR + (N, ~N)"
        );
    }

    /// **`Erase`（0x43）整片擦除**：`43 BC FF 00 FF`（§3.7 p.23-25：0xFF = 全局，校验 XOR）。
    #[test]
    fn erase_all_uses_0x43_when_the_device_reports_it() {
        let mut rx = f103_get();
        rx.extend_from_slice(&[ACK, ACK]); // 命令 ACK + 擦除完成 ACK
        let mut bl = session(rx);
        bl.get().expect("Get 应成功");
        let which = bl.erase_all().expect("擦除应成功");
        assert_eq!(which, "erase");
        assert_eq!(bl.sent(), &[0x00, 0xFF, 0x43, 0xBC, 0xFF, 0x00, 0xFF]);
    }

    /// **`Extended Erase`（0x44）整片擦除**：`44 BB FF FF 00`（§3.8 p.26-28：0xFFFF = 全局，
    /// 特殊擦除的校验和是 0x00）。用来证明"设备报 0x44 时走另一条路"，不是只有 0x43 一条。
    #[test]
    fn erase_all_uses_0x44_when_the_device_reports_it() {
        let mut get = vec![ACK, 0x0A, 0x40];
        get.extend_from_slice(&[
            CMD_GET,
            CMD_GET_VERSION,
            CMD_GET_ID,
            CMD_READ_MEMORY,
            CMD_GO,
            CMD_WRITE_MEMORY,
            CMD_EXTENDED_ERASE,
            0x50,
            0x63,
            0x73,
        ]);
        get.push(ACK);
        let mut rx = get;
        rx.extend_from_slice(&[ACK, ACK]);
        let mut bl = session(rx);
        bl.get().expect("Get 应成功");
        assert!(bl.supports(CMD_EXTENDED_ERASE));
        let which = bl.erase_all().expect("擦除应成功");
        assert_eq!(which, "extended-erase");
        assert_eq!(bl.sent(), &[0x00, 0xFF, 0x44, 0xBB, 0xFF, 0xFF, 0x00]);
    }

    /// 命令表里既没有 0x43 也没有 0x44：**点名**，不静默换动作。
    #[test]
    fn erase_without_an_erase_command_is_pointed_out() {
        let mut get = vec![ACK, 0x02, 0x31, CMD_GET, CMD_GO];
        get.push(ACK);
        let mut bl = session(get);
        bl.get().expect("Get 应成功");
        let e = bl.erase_all().expect_err("没有擦除命令就该报错");
        assert_eq!(e.code, "E9322");
        assert_eq!(
            e.detail.get("reason"),
            Some(&Value::str("no-erase-command")),
            "{:?}",
            e.detail
        );
        assert_eq!(e.kind, ErrKind::OperationFailed);
    }

    /// **写块计划**：≤256 B/块；最后一块按 4 的倍数补 `0xFF`（Figure 12 脚注 2，p.21）。
    #[test]
    fn write_plan_chunks_and_pads_with_the_erased_value() {
        assert_eq!(write_plan(&[]), Vec::<Vec<u8>>::new(), "空产物没有块");
        assert_eq!(write_plan(&[0xAA; 256]).len(), 1, "256 B 正好一块");
        let two = write_plan(&[0xAA; 300]);
        assert_eq!(two.len(), 2, "300 B 分两块");
        assert_eq!(two[0].len(), 256);
        assert_eq!(two[1].len(), 44, "44 = 300-256 已是 4 的倍数，不补");
        let padded = write_plan(&[0xAA; 250]);
        assert_eq!(padded.len(), 1);
        assert_eq!(padded[0].len(), 252, "250 → 补到 252");
        assert_eq!(&padded[0][250..], &[0xFF, 0xFF], "补的是擦除态 0xFF");
        assert_eq!(&padded[0][..250], &[0xAA; 250], "原有字节一个都不许动");
    }

    /// **烧写全流程的字节序列**（一条会话走完：同步 → Get → Get ID → Get Version → 擦除 →
    /// 分块写）：把发出去的**整串字节**与手算的期望值逐字节比。
    #[test]
    fn flash_image_sends_the_expected_byte_stream() {
        let data: Vec<u8> = (0..300u32).map(|i| (i % 251) as u8).collect();
        let mut rx = enter_stream();
        rx.extend_from_slice(&[ACK, ACK]); // 擦除：命令 ACK + 完成 ACK
        // 两块写：每块三次 ACK
        rx.extend_from_slice(&[ACK, ACK, ACK, ACK, ACK, ACK]);
        let mut bl = session(rx);
        let erase = bl
            .flash_image(0x0800_0000, &data, Some(0x0410))
            .expect("全流程应成功");
        assert_eq!(erase, "erase", "F103 的命令表只有 0x43");

        let mut want: Vec<u8> = Vec::new();
        want.push(SYNC); // 7F
        want.extend_from_slice(&[0x00, 0xFF]); // Get
        want.extend_from_slice(&[0x02, 0xFD]); // Get ID
        want.extend_from_slice(&[0x01, 0xFE]); // Get Version
        want.extend_from_slice(&[0x43, 0xBC, 0xFF, 0x00, 0xFF]); // 整片擦除
        // 第 1 块：地址 0x08000000 + 256 B（N=0xFF，校验 = 0xFF XOR 数据）
        want.extend_from_slice(&[0x31, 0xCE, 0x08, 0x00, 0x00, 0x00, 0x08, 0xFF]);
        want.extend_from_slice(&data[..256]);
        want.push(0xFF ^ cks(&data[..256]));
        // 第 2 块：地址 0x08000100 + 44 B（N=0x2B，地址 XOR = 08^00^01^00 = 09）
        want.extend_from_slice(&[0x31, 0xCE, 0x08, 0x00, 0x01, 0x00, 0x09, 0x2B]);
        want.extend_from_slice(&data[256..]);
        want.push(0x2B ^ cks(&data[256..]));
        assert_eq!(
            bl.sent(),
            want.as_slice(),
            "整条烧写会话发出去的字节（{} B）",
            bl.sent().len()
        );
        assert_eq!(bl.chip_id(), Some(0x0410));
        assert_eq!(
            bl.frames().len(),
            7,
            "sync / get / get-id / get-version / erase / 写两块 = 7 帧"
        );
        // 帧摘要里能看出发出去的字节（长帧截断但写清总长）
        let s = bl.frame_summaries().join(" | ");
        for want in [
            "sync: 7F",
            "get: 00 FF",
            "get-id: 02 FD",
            "get-version: 01 FE",
            "erase-all(0x43): 43 BC FF 00 FF",
            "write-memory 0x08000100 44 B: 31 CE 08 00 01 00 09 2B",
            "共 265 B",
        ] {
            assert!(s.contains(want), "帧摘要里应有 `{want}`：{s}");
        }
    }

    /// **`0x7F` 被回 NACK ⇒ 设备已经同步过了**（GD32VF103 实测：
    /// `docs/15` §S58.5 的原始字节 `7F → 1F`，紧接着 `00 FF` 能拿到完整 `Get` 应答）。
    ///
    /// 依据：AN228 §3（p.7）原文「The bootloader will response a NACK byte, when the received
    /// CODE is not one listed in the above table」，而 GD 的命令表里**没有** `0x7F`
    /// （AN228 Table 3-1 p.7）。所以 NACK 是**合法应答**，不是"设备不在"。
    #[test]
    fn nack_on_sync_means_the_device_is_already_synchronized() {
        // NACK（sync 的应答）+ 一个完整的 Get 应答：证明 NACK 之后**照常**发命令
        let mut rx = vec![NACK];
        rx.extend_from_slice(&f103_get());
        let mut bl = session(rx);
        let how = bl.sync().expect("NACK 表示已同步，不是错误");
        assert_eq!(how, Sync::AlreadySynchronized);
        assert_eq!(bl.sent(), &[0x7F], "只发一个 7F，不重试");
        bl.get().expect("已同步的设备对 00 FF 有完整应答");
        assert_eq!(bl.sent(), &[0x7F, 0x00, 0xFF]);
        assert_eq!(bl.version(), Some(0x22));
    }

    /// **同步帧的"半帧"路径**：第一次读超时（设备把 `0x7F` 当命令码存着等反码），
    /// 补发的第二个 `0x7F` 凑成一对 → 设备回 `NACK` ⇒ 判为**已同步**，继续往下走。
    ///
    /// 这是 GD32VF103 上实测到的第二种表现（`docs/15` §S58.5：单个 `7F` 静默、
    /// 再发一个 `7F` 就回 `1F`）；[`LazyLink`] 就是照这个顺序脚本化的。
    #[test]
    fn a_lone_7f_that_times_out_is_flushed_with_a_second_one() {
        let mut bl = Bootloader::new(LazyLink::new(vec![NACK]));
        let how = bl.sync().expect("补发一个 7F 之后拿到 NACK ⇒ 已同步");
        assert_eq!(how, Sync::AlreadySynchronized);
        assert_eq!(bl.sent(), &[0x7F, 0x7F], "超时后补发同一个字节冲掉半帧");
        assert_eq!(
            bl.received(),
            &[NACK],
            "实收字节要留在账上（不是静默当成成功）"
        );
    }

    /// **超时**：设备一个字都不回（补发一个 `0x7F` 也没人理）→ 点名 `reason=timeout`。
    #[test]
    fn silence_is_a_pointed_timeout() {
        let mut bl = session(Vec::new());
        let e = bl.sync().expect_err("没应答就该报超时");
        assert_eq!(e.code, "E9322");
        assert_eq!(e.detail.get("reason"), Some(&Value::str("timeout")));
        assert_eq!(e.detail.get("what"), Some(&Value::str("sync")));
        assert_eq!(
            bl.sent(),
            &[0x7F, 0x7F],
            "超时后补发一个 0x7F 冲半帧，仍然没人回 ⇒ 报超时"
        );
    }

    /// 同步时收到**既不是 ACK 也不是 NACK** 的字节 ⇒ 仍然点名 `unexpected-byte`
    /// （不许把"别的字节"当成"已同步"）。
    #[test]
    fn a_wrong_byte_on_sync_is_still_an_error() {
        let mut bl = session(vec![0x00]);
        let e = bl.sync().expect_err("不是 ACK/NACK 就要报错");
        assert_eq!(e.code, "E9322");
        assert_eq!(e.detail.get("reason"), Some(&Value::str("unexpected-byte")));
        assert_eq!(e.detail.get("got"), Some(&Value::str("0x00")));
    }

    /// **应答长度不足**：`Get` 只回了 ACK + N，后面的版本/命令码没来 → `reason=timeout`，
    /// 且报出收到多少（不许把半截应答当完整应答）。
    #[test]
    fn short_response_is_pointed_out_with_the_counts() {
        let mut bl = session(vec![ACK, 0x0B]);
        let e = bl.get().expect_err("应答不足必须报错");
        assert_eq!(e.code, "E9322");
        assert_eq!(e.detail.get("reason"), Some(&Value::str("timeout")));
        assert!(
            e.notes.iter().any(|n| n.contains("只收到 0/12")),
            "要点明实收字节数：{:?}",
            e.notes
        );
    }

    /// **应答错位**：期望 ACK 却收到别的字节 → `reason=unexpected-byte` 并给出实收值。
    #[test]
    fn wrong_ack_byte_is_pointed_out_as_misalignment() {
        let mut bl = session(vec![0x00]);
        let e = bl.sync().expect_err("不是 ACK 就要报错");
        assert_eq!(e.code, "E9322");
        assert_eq!(e.detail.get("reason"), Some(&Value::str("unexpected-byte")));
        assert_eq!(e.detail.get("got"), Some(&Value::str("0x00")));
    }

    /// **校验和**：主机发出去的每个带校验的包，**整体 XOR 必须是 0x00**
    /// （AN3155 §Protection 第 1 条，p.8："By XOR-ing all received bytes (data plus checksum),
    /// the result at the end of the packet must be 0x00"）。
    ///
    /// 覆盖主机发的四类包：地址包、写数据包、读长度对（`N` + 反码）、擦除包。
    /// 数值都用**手算的独立真值**，不调实现里的函数。
    #[test]
    fn every_host_packet_xors_to_zero() {
        // 地址包：08 00 00 00 + XOR = 08
        assert_eq!(cks(&[0x08, 0x00, 0x00, 0x00, 0x08]), 0, "地址包");
        // 写数据包：N + 数据 + 校验（N=0xFF，数据 00..FF ⇒ 校验 0x00）
        let data: Vec<u8> = (0u8..=255).collect();
        let mut pkt = vec![0xFFu8];
        pkt.extend_from_slice(&data);
        pkt.push(0xFF ^ cks(&data));
        assert_eq!(cks(&pkt), 0, "写数据包");
        // 读长度的 (N, ~N)：两个字节的 XOR 必须是 0xFF
        for len in [1usize, 4, 255, 256] {
            let n = (len - 1) as u8;
            assert_eq!(n ^ !n, 0xFF, "{len} 字节的 (N, ~N)");
            assert_eq!(
                cks(&[n, !n]),
                0xFF,
                "这两个字节的异或是 0xFF（p.15 Byte 8/9）"
            );
        }
        // 擦除包：Erase 0x43 的 FF 00 FF / Extended Erase 0x44 的 FF FF 00
        assert_eq!(cks(&[0xFF, 0x00, 0xFF]), 0, "Erase 0x43 整片擦除");
        assert_eq!(cks(&[0xFF, 0xFF, 0x00]), 0, "Extended Erase 0x44 整片擦除");
    }

    /// **设备拒收**（NACK）：线上校验和/地址只要不对，设备就是回 NACK —— 这条路径要点名，
    /// 且**把已发出的字节留在账上**（不假装什么都没发生）。
    #[test]
    fn device_rejecting_a_write_packet_is_pointed_out_as_nack() {
        // 前两次 ACK（命令、地址），第三次对"数据+校验"回 NACK
        let mut bl = session(vec![ACK, ACK, NACK]);
        let e = bl
            .write_memory(0x0800_0000, &[0x11, 0x22, 0x33, 0x44])
            .expect_err("设备 NACK 就要报错");
        assert_eq!(e.code, "E9322");
        assert_eq!(e.detail.get("reason"), Some(&Value::str("nack")));
        assert_eq!(e.detail.get("what"), Some(&Value::str("write-memory")));
        assert_eq!(
            bl.sent(),
            &[
                0x31, 0xCE, // 命令
                0x08, 0x00, 0x00, 0x00, 0x08, // 地址 + 校验
                // N=3 + 数据 + XOR(03,11,22,33,44)：03^11=12, ^22=30, ^33=03, ^44=47
                0x03, 0x11, 0x22, 0x33, 0x44, 0x47
            ],
            "NACK 之前发出去的字节要如实留在账上"
        );
    }

    /// **芯片 ID 对不上**：点名 `reason=chip-id`（不拿别的型号的引导条件硬烧）。
    #[test]
    fn chip_id_mismatch_is_pointed_out() {
        let mut bl = session(enter_stream());
        let e = bl.enter(Some(0x0414)).expect_err("ID 不同就该报错");
        assert_eq!(e.code, "E9322");
        assert_eq!(e.detail.get("reason"), Some(&Value::str("chip-id")));
        assert_eq!(e.detail.get("expected"), Some(&Value::str("0x0414")));
        assert_eq!(e.detail.get("got"), Some(&Value::str("0x0410")));
    }

    /// **GD32VF103 那样的命令表**（没有 `0x01`/`0x02`）：识别命令**不发**，其余照旧。
    ///
    /// 依据：GD **AN228 Table 3-1 p.7** 的命令表与 **p.10** 的 `Get` 应答 —— 10 条命令
    /// `00 11 21 31 44 63 73 82 92 06`，**没有** `Get Version 0x01`、**没有** `Get ID 0x02`；
    /// 且 **§3 p.7** 明说表里没有的命令一律回 `NACK`。所以这里断言两件事：
    /// ① 发出去的字节只有 `7F` 与 `00 FF`（**绝不发** `01 FE` / `02 FD`）；
    /// ② `skipped()` 把跳过的两条点名，`chip_id()` 是 `None`（拿不到就是不知道）。
    #[test]
    fn enter_skips_identify_commands_the_device_does_not_declare() {
        // Get 应答：ACK + N=0x0A + 版本 0x40 + 10 条命令 + ACK（AN228 p.10 的逐字节）
        let mut get = vec![ACK, 0x0A, 0x40];
        get.extend_from_slice(&[
            CMD_GET,
            CMD_READ_MEMORY,
            CMD_GO,
            CMD_WRITE_MEMORY,
            CMD_EXTENDED_ERASE,
            0x63,
            0x73,
            0x82,
            0x92,
            0x06,
        ]);
        get.push(ACK);
        let mut rx = vec![ACK]; // 同步帧的应答
        rx.extend_from_slice(&get);
        let mut bl = session(rx);
        // 给了期望 ID 也不该报错：设备压根没报 ID ⇒ 不校验（不是"对上了"，是"没得比"）
        bl.enter(Some(0x0410))
            .expect("表里没有 0x02 就不发，不该断在这里");
        assert_eq!(
            bl.sent(),
            &[SYNC, 0x00, 0xFF],
            "只发同步帧与 Get；Get Version / Get ID 一个字节都不许发"
        );
        assert_eq!(bl.chip_id(), None, "设备没报 PID ⇒ 就是 None，不编");
        assert_eq!(
            bl.version(),
            Some(0x40),
            "版本仍然来自 Get（它本来就回版本字节）"
        );
        assert_eq!(bl.skipped(), vec!["get-id", "get-version"]);
        assert_eq!(
            bl.frames().len(),
            2,
            "帧账里只有 sync 与 get 两帧（跳过的不是帧）"
        );
        assert_eq!(bl.frame_summaries(), vec!["sync: 7F", "get: 00 FF"]);
        assert!(bl.supports(CMD_EXTENDED_ERASE), "这条表里有 0x44");
        assert!(!bl.supports(CMD_ERASE), "这条表里没有 0x43");
    }

    /// **反证（零行为变化）**：命令表里有 `0x01`/`0x02` 时，两条识别命令照发 ——
    /// STM32F10xxx 的引导（AN3155 Table 2 p.7，11 条命令）就是这一种。
    #[test]
    fn enter_still_asks_for_id_and_version_when_the_table_has_them() {
        let mut bl = session(enter_stream());
        bl.enter(Some(0x0410)).expect("F103 的表里有 0x01/0x02");
        assert_eq!(
            bl.sent(),
            &[SYNC, 0x00, 0xFF, 0x02, 0xFD, 0x01, 0xFE],
            "顺序不变：sync → Get → Get ID → Get Version"
        );
        assert_eq!(bl.skipped(), Vec::<&'static str>::new());
        assert_eq!(bl.chip_id(), Some(0x0410));
        assert_eq!(bl.frames().len(), 4);
    }

    /// 表里只有 `0x01`（没有 `0x02`）：只跳过 Get ID，Get Version 照发。
    #[test]
    fn enter_skips_only_the_command_that_is_missing() {
        // N=0x02 ⇒ 后面 3 个字节：版本 0x22 + 2 条命令（00 / 01）
        let mut get = vec![ACK, 0x02, 0x22];
        get.extend_from_slice(&[CMD_GET, CMD_GET_VERSION]);
        get.push(ACK);
        let mut rx = vec![ACK]; // 同步帧的应答
        rx.extend_from_slice(&get);
        rx.extend_from_slice(&version_resp()); // Get Version：ACK + 3 字节 + ACK
        let mut bl = session(rx);
        bl.enter(None).expect("表里有 0x01 就该发 Get Version");
        assert_eq!(bl.sent(), &[SYNC, 0x00, 0xFF, 0x01, 0xFE]);
        assert_eq!(bl.skipped(), vec!["get-id"]);
    }

    /// 写长度不是 4 的倍数：点名（**不替用户补字节**，补字节是 `flash` 的事）。
    #[test]
    fn write_length_must_be_a_multiple_of_four() {
        let mut bl = session(Vec::new());
        let e = bl
            .write_memory(0x0800_0000, &[0u8; 6])
            .expect_err("6 不是 4 的倍数");
        assert_eq!(
            e.detail.get("reason"),
            Some(&Value::str("not-multiple-of-4"))
        );
        assert!(bl.sent().is_empty(), "报错发生在动手之前");
    }

    /// 读回比对全流程：与产物**逐字节相同** ⇒ 0 处不一致；改一个字节 ⇒ 报出地址与两个字节。
    #[test]
    fn verify_image_compares_byte_by_byte() {
        let data: Vec<u8> = (0..300u32).map(|i| (i % 7) as u8).collect();
        // 读回一块的应答：命令ACK + 地址ACK + (N, ~N) + ACK + 数据
        // 读的应答流：命令 ACK + 地址 ACK + 长度 ACK + 数据（Figure 8，p.16）
        let read_back = |part: &[u8]| {
            let mut v = vec![ACK, ACK, ACK];
            v.extend_from_slice(part);
            v
        };

        let mut rx = enter_stream();
        rx.extend_from_slice(&read_back(&data[..256]));
        rx.extend_from_slice(&read_back(&data[256..]));
        let mut bl = session(rx);
        let (n, first) = bl
            .verify_image(0x0800_0000, &data, Some(0x0410))
            .expect("读回应成功");
        assert_eq!((n, first), (0, None), "完全一致时不许报不一致");

        // 第 2 块的第 3 个字节取反 ⇒ 首处不一致 = 0x08000102
        let mut p2 = data[256..].to_vec();
        p2[2] ^= 0xFF;
        let mut rx = enter_stream();
        rx.extend_from_slice(&read_back(&data[..256]));
        rx.extend_from_slice(&read_back(&p2));
        let mut bl = session(rx);
        let (n, first) = bl
            .verify_image(0x0800_0000, &data, Some(0x0410))
            .expect("读回应成功（不一致由返回值表达）");
        assert_eq!(n, 1, "只改了一个字节就是一处分歧");
        assert_eq!(
            first,
            Some((0x0800_0102, data[258], p2[2])),
            "首个不一致要给出地址与期望/实际两个字节"
        );
    }

    /// `read` / `reset`（Go）两条能力的字节：整段读按 ≤256 分块；`Go` 用应用基址。
    #[test]
    fn read_image_chunks_and_go_uses_the_app_base() {
        let data: Vec<u8> = vec![0x5A; 300];
        // 读的应答流：命令 ACK + 地址 ACK + 长度 ACK + 数据（Figure 8，p.16）
        let read_back = |part: &[u8]| {
            let mut v = vec![ACK, ACK, ACK];
            v.extend_from_slice(part);
            v
        };
        let mut rx = enter_stream();
        rx.extend_from_slice(&read_back(&data[..256]));
        rx.extend_from_slice(&read_back(&data[256..]));
        let mut bl = session(rx);
        let got = bl
            .read_image(0x0800_0000, 300, Some(0x0410))
            .expect("读应成功");
        assert_eq!(got, data);
        // 第二块的地址 = 0x08000100 ⇒ 11 EE 08 00 01 00 09（XOR = 09）
        let sent = bl.sent();
        assert!(
            sent.windows(9)
                .any(|w| w == [0x11, 0xEE, 0x08, 0x00, 0x01, 0x00, 0x09, 0x2B, 0xD4]),
            "第二块读的地址 / 长度 / 校验对不上：{:02X?}",
            sent
        );

        let mut bl = session(enter_stream_with(&[ACK, ACK]));
        bl.go(0x0800_0000).expect("Go 应成功");
        assert!(
            bl.sent()
                .ends_with(&[0x21, 0xDE, 0x08, 0x00, 0x00, 0x00, 0x08]),
            "Go 帧：{:02X?}",
            bl.sent()
        );
    }

    /// 进入引导的应答流 + 追加的应答。
    fn enter_stream_with(extra: &[u8]) -> Vec<u8> {
        let mut v = enter_stream();
        v.extend_from_slice(extra);
        v
    }

    /// 空产物：**报错**，不许假装烧成功（两个入口各一条）。
    #[test]
    fn empty_images_are_rejected() {
        let mut bl = session(Vec::new());
        assert_eq!(
            bl.flash_image(0x0800_0000, &[], None)
                .expect_err("空产物")
                .detail
                .get("reason"),
            Some(&Value::str("length"))
        );
        let mut bl2 = session(Vec::new());
        assert_eq!(
            bl2.verify_image(0x0800_0000, &[], None)
                .expect_err("空产物")
                .detail
                .get("reason"),
            Some(&Value::str("length"))
        );
    }

    /// 串口引导的协议常量与 AN3155 的表格一致（改了这里就得改规范，测试盯住）。
    #[test]
    fn protocol_constants_match_an3155() {
        assert_eq!(
            (
                SYNC,
                CMD_GET,
                CMD_GET_VERSION,
                CMD_GET_ID,
                CMD_READ_MEMORY,
                CMD_GO,
                CMD_WRITE_MEMORY,
                CMD_ERASE,
                CMD_EXTENDED_ERASE,
                ACK,
                NACK
            ),
            (
                0x7F, 0x00, 0x01, 0x02, 0x11, 0x21, 0x31, 0x43, 0x44, 0x79, 0x1F
            ),
            "AN3155 Table 2（p.7）与 §Protection（p.8）"
        );
        assert_eq!(MAX_CHUNK, 256, "AN3155 §3.6（p.20）：最大 256 字节");
        assert_eq!(DEFAULT_BAUD, 115_200, "AN3155 §2.2（p.6）：实测最高 115200");
    }
}
