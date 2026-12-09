//! **ESP32-C3 ROM 串口引导后端**（`backend = "serial-bootloader"` + `protocol = "esp-rom"`），
//! 协议逐帧照 **espressif/esptool** 的原文（入库副本见
//! `packages/probe/zhul/esp32c3-serial/vendor/`，逐文件 URL + ref + SHA-256 记在同目录 `SOURCE`）。
//!
//! 与 `zl-probe` 的 `serial_bootloader`（STM32 AN3155）的关系：**命令面与报告完全一样**
//! （[`spec/probes.md`](../../../spec/probes.md) §1），差别只有"线上跑的是哪套帧格式"。
//! 于是同一个 `backend` 取值下有两个 `protocol`：`an3155`（缺省，STM32）与 `esp-rom`（ESP32-C3）。
//!
//! ## 协议事实与出处（**每个魔数/字段都点名了文件与行**，不许凭记忆）
//!
//! ref = `espressif/esptool` tag **v4.8.1**（commit `8567885ff1e8549439e55a188a3ee3cbdf1d495b`）；
//! 下面"文件:行"都指入库副本（`vendor/esptool-*`）里的行号。
//!
//! | 事实 | 值 | 出处 |
//! | --- | --- | --- |
//! | 帧定界符 SLIP END | `0xC0` | `loader.py:416-421`（`write`）、`loader.py:1596-1610`（`slip_reader`） |
//! | 转义符 SLIP ESC / ESC_END / ESC_ESC | `0xDB` / `0xDC` / `0xDD` | 同上 |
//! | 转义顺序 | 先把 `0xDB`→`0xDB 0xDD`，再把 `0xC0`→`0xDB 0xDC` | `loader.py:416-417` |
//! | 命令帧 | `<BBHI>`：`0x00`＋`op`＋`len(data)`＋`chk`，紧跟 data | `loader.py:481` |
//! | 应答帧 | `<BBHI>`：`resp`(必须 ==1)＋`op_ret`＋`len_ret`＋`val`，data 从第 8 字节起 | `loader.py:492-495` |
//! | 状态字长度 | 2 字节（ESP32-C3 继承 ESP32 的 `STATUS_BYTES_LENGTH`） | `loader.py:284` |
//! | 校验和 | 初值 `0xEF`，逐字节 XOR | `loader.py:265`（`ESP_CHECKSUM_MAGIC`）、`loader.py:436-441` |
//! | `SYNC` | `0x08`；载荷 `07 07 12 20` ＋ `0x55`×32；随后再读 **7** 个空命令的应答 | `loader.py:223`、`loader.py:538-549` |
//! | `READ_REG` / `WRITE_REG` | `0x0A`（data = `<I` addr）/ `0x09`（data = `<IIII` addr,value,mask,delay_us） | `loader.py:225/224`、`loader.py:799-822` |
//! | `FLASH_BEGIN` | `0x02`；`<IIII` erase_size, num_blocks, **`0x400`**, offset；**SUPPORTS_ENCRYPTED_FLASH 且非 stub 时再补 4 字节 `0`** | `loader.py:217`、`loader.py:894-922`；`targets/esp32c3.py` 的 `SUPPORTS_ENCRYPTED_FLASH = True` |
//! | `FLASH_DATA` | `0x03`；`<IIII` len, seq, 0, 0 ＋ data；`chk` = 数据字节的 XOR | `loader.py:218`、`loader.py:923-942` |
//! | `FLASH_END` | `0x04`；`<I` `int(not reboot)`（⇒ 不重启写 `1`） | `loader.py:219`、`loader.py:970-974` |
//! | **`SPI_ATTACH`** | `0x0D`；`<I` value ＋ `is_legacy`(1) ＋ 3 个 `0`（**ROM 模式 8 字节**）。**`--no-stub` 烧写前必须显式发它**，否则 ROM 沉默（本仓库实测：不发它 `FLASH_BEGIN 0x02` 与 `READ_FLASH_SLOW 0x0E` **都不应答**，芯片要复位才恢复） | `loader.py:229`、`loader.py:1253-1266`；`__init__.py:885-890`（`elif args.no_stub:` → comment "ROM loader doesn't enable flash unless we explicitly do it" → `esp.flash_spi_attach(0)`） |
//! | `READ_FLASH_SLOW` | `0x0E`；`<II` offset, block_len；**每块 ≤64 字节**，应答总是 64 字节缓冲 | `loader.py:230`、`targets/esp32.py:392-424` |
//! | `GET_SECURITY_INFO` | `0x14`，无载荷；应答 `<IBBBBBBBBII` = flags, flash_crypt_cnt, 7×key_purposes, chip_id, api_version | `loader.py:238`、`loader.py:993-1004` |
//! | 芯片识别魔数寄存器 | `0x40001000`（`CHIP_DETECT_MAGIC_REG_ADDR`） | `loader.py:275` |
//! | ESP32-C3 的魔数 | `0x6921506F` / `0x1B31506F` / `0x4881606F` / `0x4361606F`（eco1+2 / eco3 / eco6 / eco7） | `targets/esp32c3.py`（`CHIP_DETECT_MAGIC_VALUE`） |
//! | ESP32-C3 的 `IMAGE_CHIP_ID` | `5`（与 `zl_esp_image::image::C3_CHIP_ID` 同一个来源） | `targets/esp32c3.py`（`IMAGE_CHIP_ID = 5`） |
//! | 写块尺寸 | `FLASH_WRITE_SIZE = 0x400` | `loader.py:255` |
//! | 末块补齐 | **每块都写满 `0x400`**，最后一块补 `0xFF`（擦除态） | `cmds.py:651-657`（`write_flash` 的 `Pad the last block`） |
//! | 4 字节对齐 | 写之前 `pad_to(image, 4)`，补齐字节同样是 `0xFF` | `cmds.py:582`；`util.py:52-57`（`pad_to` 的 `pad_character=b"\xFF"`） |
//! | 非对齐地址 | ROM 不能写非对齐地址 ⇒ 地址向下对齐到 **4096（`FLASH_SECTOR_SIZE`）** 并在前面补 `0xFF` | `cmds.py:587-591`；`loader.py:267`（`FLASH_SECTOR_SIZE = 0x1000`） |
//! | 擦除范围 | `get_erase_size()` 返回**原样 size** ⇒ `flash_begin(size, offset)` 先把这段擦掉 | `targets/esp32.py:330`、`loader.py:901` |
//! | 擦除超时 | `timeout_per_mb(30 s/MB, size)`（下限取 3 s） | `loader.py:90`、`loader.py:105-111`、`loader.py:903-907` |
//! | 连接重试 | 复位后最多 **5** 次 sync（每次先 flush、间隔 50 ms）；整轮再多试 | `loader.py:632-641`、`loader.py:98`（`DEFAULT_CONNECT_ATTEMPTS = 7`） |
//! | 命令应答读取上限 | 最多 100 个包（丢弃 `resp != 1` / `len < 8` / `op_ret != op` 的） | `loader.py:487-499` |
//! | **USB Serial/JTAG 的复位序列** | `RTS=0,DTR=0`(idle,100 ms) → `DTR=1`(IO0) ,`RTS=0`,100 ms → `RTS=1`(Reset),`DTR=0`,`RTS=1`,100 ms → `DTR=0`,`RTS=0` | `reset.py:110-131`（`USBJTAGSerialReset`） |
//! | **硬复位（跑应用）** | `RTS=1`（EN→LOW）→ 100 ms → `RTS=0` | `reset.py:133-152`（`HardReset`） |
//! | USB-JTAG-Serial 的判据 | 读 `UARTDEV_BUF_NO = 0x3FCDF07C`，取低 8 位；`== 3` ⇒ 走的是内置 USB Serial/JTAG | `targets/esp32c3.py`（`UARTDEV_BUF_NO` / `UARTDEV_BUF_NO_USB_JTAG_SERIAL`）、`loader.py:1017-1025` |
//! | **USB-JTAG-Serial 下要关看门狗** | 写 `RTC_CNTL_WDTWPROTECT(0x60008000+0xA8)=0x50D83AA1`、`WDTCONFIG0(…+0x90)=0`、WPROTECT=0；再写 `SWD_WPROTECT(…+0xB0)=0x8F1D312A`、`SWD_CONF(…+0xAC) \|= 1<<31`、WPROTECT=0 | `targets/esp32c3.py` 的 `disable_watchdogs` |
//! | USB-JTAG-Serial 的 USB PID | `0x1001`（ESP32-C3 的 CDC 端点） | `loader.py:297`（`USB_JTAG_SERIAL_PID`） |
//!
//! 三条硬规矩（与全仓库一致）：
//!
//! * **不猜**：芯片标识（魔数 + `GET_SECURITY_INFO` 的 chip_id）与**包声明的**对不上就点名
//!   `reason = chip-id`，绝不"试试看"继续烧；
//! * **不静默**：每条异常路径都带码 + 稳定 `detail.reason`（`timeout` / `download-mode` /
//!   `chip-id` / `checksum` / `unexpected-byte` / `length` / `io`）；
//! * **每帧可查**：[`Rom::frames`] 记下**线上**的每一个字节（SLIP 转义后的），报告里给
//!   `result.frames`（长帧显式截断并写清总字节数）。
//!
//! **未验证（如实标注）**：真板只跑过"进下载模式 + 只读识别 + 真烧一次 + 读回逐字节对账"
//! （见 `crates/zl/tests/esp32c3_serial.rs`）；**"烧完复位真的跑起我们的 app"未验证** ——
//! 我们的应用镜像缺少引导链（见 `spec/packages.md` §4.5 的三层表）。

use std::time::Duration;

use zl_diag::Diagnostic;

use zl_probe_core::backend::Key;
use zl_probe_core::report::{ErrInfo, ErrKind, Value};
use zl_probe_core::serial_bootloader::{
    Frame, SerialTransport, Transport, TransportError, hardware_absent, hex, hex_short, op_failed,
};

/// 后端注册表键：`backend = "serial-bootloader"` + `protocol = "esp-rom"`。
///
/// 缺省协议是 `an3155`（STM32），所以这里必须**显式**给出 `esp-rom` —— 少写就等于
/// 把 ESP 的帧发到 STM32 的会话里（注册表按键精确匹配，绝不回退缺省）。
pub const KEY: Key = Key::new("serial-bootloader", "esp-rom");

/// SLIP 定界符（`loader.py:416-421`）。
pub const SLIP_END: u8 = 0xC0;
/// SLIP 转义符（`loader.py:416-417`）。
pub const SLIP_ESC: u8 = 0xDB;
/// SLIP 转义：`0xC0`（`loader.py:416-421`）。
pub const SLIP_ESC_END: u8 = 0xDC;
/// SLIP 转义：`0xDB`（`loader.py:416-421`）。
pub const SLIP_ESC_ESC: u8 = 0xDD;
/// 校验和初值（`loader.py:265` 的 `ESP_CHECKSUM_MAGIC`）。
pub const CHECKSUM_MAGIC: u8 = 0xEF;
/// 写块尺寸（`loader.py:255` 的 `FLASH_WRITE_SIZE`）。
pub const FLASH_WRITE_SIZE: u32 = 0x400;
/// 最小擦除单位（`loader.py:267` 的 `FLASH_SECTOR_SIZE`）。
pub const FLASH_SECTOR_SIZE: u32 = 0x1000;
/// 一次 `READ_FLASH_SLOW` 能读的最大字节数（`targets/esp32.py:392` 的 `BLOCK_LEN = 64`）。
pub const READ_FLASH_BLOCK: usize = 64;
/// `SYNC`（`loader.py:223`）。
pub const OP_SYNC: u8 = 0x08;
/// `FLASH_BEGIN`（`loader.py:217`）。
pub const OP_FLASH_BEGIN: u8 = 0x02;
/// `FLASH_DATA`（`loader.py:218`）。
pub const OP_FLASH_DATA: u8 = 0x03;
/// `FLASH_END`（`loader.py:219`）。
pub const OP_FLASH_END: u8 = 0x04;
/// `WRITE_REG`（`loader.py:224`）。
pub const OP_WRITE_REG: u8 = 0x09;
/// `READ_REG`（`loader.py:225`）。
pub const OP_READ_REG: u8 = 0x0A;
/// `SPI_ATTACH`（`loader.py:229`）—— **ROM 模式必须显式发它**：ROM 不会自己使能 Flash。
pub const OP_SPI_ATTACH: u8 = 0x0D;
/// `READ_FLASH_SLOW`（`loader.py:230`）。
pub const OP_READ_FLASH_SLOW: u8 = 0x0E;
/// `GET_SECURITY_INFO`（`loader.py:238`）。
pub const OP_GET_SECURITY_INFO: u8 = 0x14;
/// ROM 应答里的"无效命令"标记（`loader.py:250`）。
pub const ROM_INVALID_RECV_MSG: u8 = 0x05;
/// `SYNC` 载荷的前 4 字节（`loader.py:539`）。
pub const SYNC_HEAD: [u8; 4] = [0x07, 0x07, 0x12, 0x20];
/// `SYNC` 载荷里 `0x55` 的个数（`loader.py:539` 的 `32 * b"\x55"`）。
pub const SYNC_FILL: usize = 32;
/// `SYNC` 之后再读几个空命令的应答（`loader.py:547` 的 `range(7)`）。
pub const SYNC_TAIL: usize = 7;
/// 单条命令的等待上限（`loader.py:80` 的 `timeout = 3` 秒）。
pub const DEFAULT_TIMEOUT: Duration = Duration::from_millis(3000);
/// `SYNC` 的等待上限（`loader.py:86` 的 `sync_timeout = 0.1` 秒）。
pub const SYNC_TIMEOUT: Duration = Duration::from_millis(100);
/// 复位后单轮 sync 的次数（`loader.py:632` 的 `for _ in range(5)`）。
pub const SYNC_ATTEMPTS: usize = 5;
/// 整轮复位 + sync 的尝试次数（`loader.py:98` 的 `DEFAULT_CONNECT_ATTEMPTS = 7`）。
pub const CONNECT_ATTEMPTS: usize = 7;
/// 单条命令最多读几个应答包（`loader.py:491` 的 `range(100)`）。
pub const MAX_RESPONSE_PACKETS: usize = 100;
/// 一个 SLIP 包的长度上限（防呆：真包最大也就是 0x400 数据 + 12 字节头 + 转义余量）。
pub const MAX_PACKET: usize = 0x1200;
/// 应答尾部的状态字长度（`loader.py:284` 的 `STATUS_BYTES_LENGTH = 2`）。
pub const STATUS_BYTES_LEN: usize = 2;
/// 芯片识别魔数寄存器地址（`loader.py:275`）。
pub const CHIP_DETECT_MAGIC_REG_ADDR: u32 = 0x4000_1000;
/// ESP32-C3 的四组魔数（`targets/esp32c3.py` 的 `CHIP_DETECT_MAGIC_VALUE`）。
pub const ESP32C3_MAGICS: [u32; 4] = [0x6921_506F, 0x1B31_506F, 0x4881_606F, 0x4361_606F];
/// `UARTDEV_BUF_NO` 变量地址（`targets/esp32c3.py`）。
pub const UARTDEV_BUF_NO: u32 = 0x3FCD_F07C;
/// 该变量的值为 3 时表示走的是内置 USB Serial/JTAG（`targets/esp32c3.py`）。
pub const UARTDEV_BUF_NO_USB_JTAG_SERIAL: u32 = 3;
/// USB Serial/JTAG 的 USB PID（`loader.py:297`）——**信息性**：macOS 的 `/dev/tty.usbmodem*`
/// 名字里带的是"接口号"（实测 `3101`），不是 PID；所以判定串口形态走上面的寄存器，不靠名字猜。
pub const USB_JTAG_SERIAL_PID: u16 = 0x1001;

// RTC_CNTL 看门狗寄存器（`targets/esp32c3.py` 的 `disable_watchdogs`）。
/// `RTCCNTL_BASE_REG`（`targets/esp32c3.py`）。
pub const RTCCNTL_BASE_REG: u32 = 0x6000_8000;
/// `RTC_CNTL_WDTWPROTECT_REG`。
pub const RTC_CNTL_WDTWPROTECT_REG: u32 = RTCCNTL_BASE_REG + 0x00A8;
/// `RTC_CNTL_WDT_WKEY`。
pub const RTC_CNTL_WDT_WKEY: u32 = 0x50D8_3AA1;
/// `RTC_CNTL_WDTCONFIG0_REG`。
pub const RTC_CNTL_WDTCONFIG0_REG: u32 = RTCCNTL_BASE_REG + 0x0090;
/// `RTC_CNTL_SWD_WPROTECT_REG`。
pub const RTC_CNTL_SWD_WPROTECT_REG: u32 = RTCCNTL_BASE_REG + 0x00B0;
/// `RTC_CNTL_SWD_WKEY`。
pub const RTC_CNTL_SWD_WKEY: u32 = 0x8F1D_312A;
/// `RTC_CNTL_SWD_CONF_REG`。
pub const RTC_CNTL_SWD_CONF_REG: u32 = RTCCNTL_BASE_REG + 0x00AC;
/// `RTC_CNTL_SWD_AUTO_FEED_EN`。
pub const RTC_CNTL_SWD_AUTO_FEED_EN: u32 = 1 << 31;

// ───────────────────────────── SLIP 编解码 ─────────────────────────────

/// SLIP 转义**载荷本体**（不含首尾 `0xC0`）——逐字节照 `loader.py:416-417` 的
/// `packet.replace(b"\xdb", b"\xdb\xdd").replace(b"\xc0", b"\xdb\xdc")`：
/// **顺序不能反**（先转义 `0xDB`，再转义 `0xC0`），否则新引入的 `0xDB` 会被再转一次。
pub fn slip_escape(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 8);
    for b in payload {
        match *b {
            SLIP_ESC => out.extend_from_slice(&[SLIP_ESC, SLIP_ESC_ESC]),
            SLIP_END => out.extend_from_slice(&[SLIP_ESC, SLIP_ESC_END]),
            other => out.push(other),
        }
    }
    out
}

/// 一个**完整的** SLIP 帧：`0xC0` ＋ 转义后的载荷 ＋ `0xC0`（`loader.py:414-421`）。
pub fn slip_encode(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 8);
    out.push(SLIP_END);
    out.extend_from_slice(&slip_escape(payload));
    out.push(SLIP_END);
    out
}

/// 解一个**去掉首尾定界符**的 SLIP 载荷；转义非法或混进 `0xC0` 一律点名（不猜、不吞）。
pub fn slip_decode(body: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(body.len());
    let mut it = body.iter();
    while let Some(b) = it.next() {
        match *b {
            SLIP_ESC => match it.next().copied() {
                Some(SLIP_ESC_END) => out.push(SLIP_END),
                Some(SLIP_ESC_ESC) => out.push(SLIP_ESC),
                Some(other) => {
                    return Err(format!("非法的 SLIP 转义：0xDB 0x{other:02X}"));
                }
                None => return Err("SLIP 载荷以 0xDB 结尾（转义不完整）".to_string()),
            },
            SLIP_END => return Err("SLIP 载荷里出现了未转义的 0xC0".to_string()),
            other => out.push(other),
        }
    }
    Ok(out)
}

// ───────────────────────────── 帧构造 ─────────────────────────────

/// 数据字节的 XOR 校验和（`loader.py:436-441`：初值 [`CHECKSUM_MAGIC`]）。
pub fn checksum(data: &[u8]) -> u8 {
    checksum_with(data, CHECKSUM_MAGIC)
}

/// 带初值的 XOR 校验和（`loader.py:436` 的 `checksum(data, state=ESP_CHECKSUM_MAGIC)`）。
pub fn checksum_with(data: &[u8], state: u8) -> u8 {
    data.iter().fold(state, |a, b| a ^ b)
}

/// **命令帧本体**（未做 SLIP 转义的字节）：`<BBHI>` `0x00 op len chk` ＋ data（`loader.py:481`）。
///
/// `chk` 在线上是 **4 字节小端**（`<I`）—— 写成 1 字节会让整条命令错位（这条正是本模块的
/// 逐字节断言抓出来的真缺陷）。
pub fn command_frame(op: u8, data: &[u8], chk: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + data.len());
    out.push(0x00);
    out.push(op);
    out.extend_from_slice(&(data.len() as u16).to_le_bytes());
    out.extend_from_slice(&u32::from(chk).to_le_bytes());
    out.extend_from_slice(data);
    out
}

/// `SYNC` 的载荷（`loader.py:539`：`b"\x07\x07\x12\x20" + 32 * b"\x55"`）。
pub fn sync_payload() -> Vec<u8> {
    let mut out = SYNC_HEAD.to_vec();
    out.extend(std::iter::repeat_n(0x55u8, SYNC_FILL));
    out
}

/// 一个已解析的应答帧（`loader.py:492-495`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// 操作码回显（`op_ret`）。
    pub op: u8,
    /// 头部里的 `val` 字段（`READ_REG` 的结果就在这里）。
    pub val: u32,
    /// 头部之后的数据（**不含**尾部的状态字）。
    pub data: Vec<u8>,
}

// ───────────────────────────── 传输层扩展 ─────────────────────────────

/// ESP 后端需要的**控制线**与**清缓冲**：真串口与假串口走同一个接口（因此复位序列也能脱离硬件断言）。
pub trait EspTransport: Transport {
    /// 置 DTR（`reset.py` 的 `_setDTR`）。
    fn set_dtr(&mut self, level: bool) -> Result<(), String>;
    /// 置 RTS（`reset.py` 的 `_setRTS`）。
    fn set_rts(&mut self, level: bool) -> Result<(), String>;
    /// 清输入缓冲（`loader.py:534-536` 的 `flush_input`）。
    fn flush_input(&mut self) -> Result<(), String>;
    /// 睡一会儿（复位序列里的 `time.sleep(...)`）；单测用假传输时是空操作。
    fn sleep(&mut self, d: Duration);
}

impl EspTransport for SerialTransport {
    fn set_dtr(&mut self, level: bool) -> Result<(), String> {
        self.set_dtr(level)
    }

    fn set_rts(&mut self, level: bool) -> Result<(), String> {
        self.set_rts(level)
    }

    fn flush_input(&mut self) -> Result<(), String> {
        SerialTransport::flush_input(self)
    }

    fn sleep(&mut self, d: Duration) {
        std::thread::sleep(d);
    }
}

/// 打开一个串口（8N1 —— ESP32-C3 的 USB Serial/JTAG 与 ROM 引导都用 8N1；
/// 与 STM32 的 8E1 不同：那是 AN3155 §1 p.5 的**每协议**事实）。
pub fn open_port(port: &str, baud: u32) -> Result<SerialTransport, ErrInfo> {
    SerialTransport::open_8n1(port, baud).map_err(|e| {
        hardware_absent(
            port,
            format!(
                "{e}；ESP32-C3 的 ROM 串口引导需要：① `--port` 指对设备（内置 USB Serial/JTAG 在 \
                 macOS 上叫 /dev/tty.usbmodem*，免驱；`zl probe list` 的 result.serialPorts 是候选）；\
                 ② 板子插在 USB 上且没被别的程序（Luatools / idf.py monitor / 串口助手）占用；\
                 ③ 经典款（板上焊了 CH343 USB-TTL 的版本）要先装 CH343 驱动才有串口（合宙官方 wiki「特别注意」）。"
            ),
        )
    })
}

// ───────────────────────────── 复位序列 ─────────────────────────────

/// **USB Serial/JTAG 的进下载模式复位序列**：逐字照 `reset.py:110-131`（`USBJTAGSerialReset`）。
///
/// 每一步都记进返回的步骤表（报告里能看见到底按了什么），失败点名 `E9322` + `reason = io`。
pub fn usb_jtag_serial_reset<T: EspTransport>(link: &mut T) -> Result<Vec<String>, ErrInfo> {
    let mut steps: Vec<String> = Vec::new();
    let set = |link: &mut T, steps: &mut Vec<String>, dtr: Option<bool>, rts: Option<bool>| {
        // 顺序照原文：先 RTS 后 DTR（`reset.py:118-119`），其余每一步的先后也不许换
        if let Some(v) = rts {
            link.set_rts(v)
                .map_err(|e| op_failed("download-mode", "io", format!("置 RTS={v} 失败：{e}")))?;
            steps.push(format!("RTS={}", if v { 1 } else { 0 }));
        }
        if let Some(v) = dtr {
            link.set_dtr(v)
                .map_err(|e| op_failed("download-mode", "io", format!("置 DTR={v} 失败：{e}")))?;
            steps.push(format!("DTR={}", if v { 1 } else { 0 }));
        }
        Ok::<(), ErrInfo>(())
    };

    // self._setRTS(False); self._setDTR(False)  # Idle
    set(link, &mut steps, Some(false), Some(false))?;
    link.sleep(Duration::from_millis(100));
    steps.push("等待 100 ms".to_string());
    // self._setDTR(True)  # Set IO0
    set(link, &mut steps, Some(true), None)?;
    // self._setRTS(False)
    set(link, &mut steps, None, Some(false))?;
    link.sleep(Duration::from_millis(100));
    steps.push("等待 100 ms".to_string());
    // self._setRTS(True)  # Reset（原文注释：Calls inverted to go through (1,1) instead of (0,0)）
    set(link, &mut steps, None, Some(true))?;
    // self._setDTR(False)
    set(link, &mut steps, Some(false), None)?;
    // self._setRTS(True)  # RTS set as Windows only propagates DTR on RTS setting
    set(link, &mut steps, None, Some(true))?;
    link.sleep(Duration::from_millis(100));
    steps.push("等待 100 ms".to_string());
    // self._setDTR(False); self._setRTS(False)  # Chip out of reset
    set(link, &mut steps, Some(false), Some(false))?;
    Ok(steps)
}

/// **经典复位序列**（`reset.py:86-99` 的 `ClassicReset`）：**外置 USB-TTL**（CH343/CP210x/FTDI）
/// 的板子把 `DTR→IO0`、`RTS→EN`，靠这两根控制线把芯片带进下载模式。
///
/// 什么时候用它：芯片包的 `[boot.esp-rom]` 里 `usb_serial_jtag = false`（即"烧写口不是芯片
/// 内置的 USB Serial/JTAG"）。C3 那块板是内置 USB-JTAG，走 [`usb_jtag_serial_reset`]；
/// **C6 的 CH343 板子必须走这一条** —— 两套序列的 RTS/DTR 次序不同，套错的后果是
/// "SYNC 一直没应答"（看起来像板子没进下载模式）。
///
/// 逐步照原文（`reset.py:86-99`，`reset_delay` 缺省 `DEFAULT_RESET_DELAY = 0.05`）：
/// `DTR=0`（IO0=HIGH）→ `RTS=1`（EN=LOW，芯片在复位）→ 100 ms → `DTR=1`（IO0=LOW）→
/// `RTS=0`（EN=HIGH，出复位）→ 50 ms → `DTR=0`（IO0=HIGH，结束）。
pub fn classic_reset<T: EspTransport>(link: &mut T) -> Result<Vec<String>, ErrInfo> {
    let mut steps: Vec<String> = Vec::new();
    // self._setDTR(False)  # IO0=HIGH
    link.set_dtr(false)
        .map_err(|e| op_failed("download-mode", "io", format!("置 DTR=0 失败：{e}")))?;
    steps.push("DTR=0（IO0=HIGH）".to_string());
    // self._setRTS(True)  # EN=LOW, chip in reset
    link.set_rts(true)
        .map_err(|e| op_failed("download-mode", "io", format!("置 RTS=1 失败：{e}")))?;
    steps.push("RTS=1（EN=LOW，芯片在复位）".to_string());
    link.sleep(Duration::from_millis(100));
    steps.push("等待 100 ms（reset.py:91）".to_string());
    // self._setDTR(True)  # IO0=LOW
    link.set_dtr(true)
        .map_err(|e| op_failed("download-mode", "io", format!("置 DTR=1 失败：{e}")))?;
    steps.push("DTR=1（IO0=LOW）".to_string());
    // self._setRTS(False)  # EN=HIGH, chip out of reset
    link.set_rts(false)
        .map_err(|e| op_failed("download-mode", "io", format!("置 RTS=0 失败：{e}")))?;
    steps.push("RTS=0（EN=HIGH，出复位）".to_string());
    link.sleep(Duration::from_millis(50));
    steps.push("等待 50 ms（reset.py:96 的 reset_delay 缺省 0.05）".to_string());
    // self._setDTR(False)  # IO0=HIGH, done
    link.set_dtr(false)
        .map_err(|e| op_failed("download-mode", "io", format!("置 DTR=0 失败：{e}")))?;
    steps.push("DTR=0（IO0=HIGH，结束）".to_string());
    Ok(steps)
}

/// **硬复位**（`reset.py:133-152` 的 `HardReset`，`uses_usb=False` 档）：`RTS=1`（EN→LOW）
/// → 100 ms → `RTS=0`。用于 `reset` 能力（"复位并运行"）。
///
/// **如实标注**：esptool 的 troubleshooting 文档写着，走 USB Serial/JTAG 时这个复位
/// **只触发核复位、不会重新采样 boot 拉脚** ⇒ 若之前是**手动**进的下载模式，
/// 复位后芯片可能仍停在下载模式（`vendor/esptool-troubleshooting.html` 的
/// "Leaving Download Mode in USB-Serial/JTAG Mode" 一节）。报告里会写清这一点，
/// 并提示用户按板上的 RST/EN 键或重新插拔。
pub fn hard_reset<T: EspTransport>(link: &mut T) -> Result<Vec<String>, ErrInfo> {
    let mut steps = Vec::new();
    link.set_rts(true)
        .map_err(|e| op_failed("reset", "io", format!("置 RTS=1（EN→LOW）失败：{e}")))?;
    steps.push("RTS=1（EN→LOW）".to_string());
    link.sleep(Duration::from_millis(100));
    link.set_rts(false)
        .map_err(|e| op_failed("reset", "io", format!("置 RTS=0（EN→HIGH）失败：{e}")))?;
    steps.push("等待 100 ms".to_string());
    steps.push("RTS=0（EN→HIGH）".to_string());
    Ok(steps)
}

// ───────────────────────────── 协议层 ─────────────────────────────

/// 一个芯片标识（`GET_SECURITY_INFO` 的应答，`loader.py:993-1004`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityInfo {
    /// `flags`（`<I`）。
    pub flags: u32,
    /// `flash_crypt_cnt`（1 字节）。
    pub flash_crypt_cnt: u8,
    /// 7 个 `key_purposes`。
    pub key_purposes: [u8; 7],
    /// `chip_id`（`<I`；ESP32-C3 = 5）。
    pub chip_id: u32,
    /// `api_version`（`<I`）。
    pub api_version: u32,
}

/// 认出来的芯片身份（魔数 + 安全信息 + 用哪条控制台）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// `CHIP_DETECT_MAGIC_REG_ADDR` 的值。
    pub magic: u32,
    /// `GET_SECURITY_INFO` 的 `chip_id`。
    pub chip_id: u32,
    /// `GET_SECURITY_INFO` 的 `api_version`。
    pub api_version: u32,
    /// `UARTDEV_BUF_NO` 的低 8 位（3 = 内置 USB Serial/JTAG）。
    pub uart_no: u32,
    /// 是否走内置 USB Serial/JTAG。
    pub usb_jtag_serial: bool,
}

/// 首个不一致的字节：（Flash 偏移, 期望值, 实际值）。
pub type Mismatch = (u32, u8, u8);

/// 一次真烧的账（报告用它，**写多少说多少**）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashReport {
    /// 实际写进去的字节数（含 4 字节对齐补齐、4096 对齐前缀、末块 `0xFF` 补齐）。
    pub written: usize,
    /// 线路上的数据块个数（`FLASH_BEGIN` 报的 `num_blocks`）。
    pub blocks: u32,
    /// 产物原始长度。
    pub artifact: usize,
    /// 4 字节对齐后的长度（`cmds.py:582`）。
    pub padded4: usize,
    /// 4096 对齐前缀的字节数（`cmds.py:587-591`；`0` 表示地址本来就对齐）。
    pub prefix: usize,
    /// 这次擦写覆盖的 Flash 起始偏移（4096 对齐后）。
    pub base: u32,
    /// 这次擦写覆盖的字节数。
    pub span: usize,
}

/// 一条 ESP ROM 会话（协议层状态机）。
///
/// 公开动作分三层，**顺序固定**（与 esptool 的 `connect` 一致）：
/// ① [`Rom::connect`]（复位 + `SYNC`，有界重试）→ ② [`Rom::identify`]（魔数 + 安全信息 +
/// 控制台形态，与本包声明的对不上就点名）→ ③ 具体动作（`flash_image` / `verify_image` /
/// `read_flash` / `hard_reset`）。
pub struct Rom<T: EspTransport> {
    link: T,
    sent: Vec<u8>,
    received: Vec<u8>,
    frames: Vec<Frame>,
    /// 最后一个探测到的 `UARTDEV_BUF_NO`。
    uart_no: Option<u32>,
    /// `disable_watchdogs` 是否真的写过寄存器（只有 USB-JTAG-Serial 才写）。
    watchdogs_disabled: bool,
}

impl<T: EspTransport> Rom<T> {
    /// 用一条传输建一个会话。
    pub fn new(link: T) -> Rom<T> {
        Rom {
            link,
            sent: Vec::new(),
            received: Vec::new(),
            frames: Vec::new(),
            uart_no: None,
            watchdogs_disabled: false,
        }
    }

    /// 取回底层传输（测试与 `probe.rs` 都要在会话前/后碰控制线）。
    pub fn transport(&mut self) -> &mut T {
        &mut self.link
    }

    /// 本会话**发往设备**的全部字节（含 SLIP 定界与转义，按顺序）。
    pub fn sent(&self) -> &[u8] {
        &self.sent
    }

    /// 本会话从设备收到的全部字节。
    pub fn received(&self) -> &[u8] {
        &self.received
    }

    /// 收到的字节的十六进制写法（报告里贴原始响应）。
    pub fn received_hex(&self) -> String {
        hex(&self.received)
    }

    /// 发出去的字节的十六进制写法（含 SLIP 定界与转义）。
    pub fn sent_hex(&self) -> String {
        hex(&self.sent)
    }

    /// 逐帧字节账（报告与断言都用它）。
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// 逐帧摘要（报告 `result.frames`）。
    pub fn frame_summaries(&self) -> Vec<String> {
        self.frames.iter().map(Frame::summary).collect()
    }

    /// `UARTDEV_BUF_NO` 的低 8 位（没读过就是 `None`）。
    pub fn uart_no(&self) -> Option<u32> {
        self.uart_no
    }

    /// 是否真的关过看门狗。
    pub fn watchdogs_disabled(&self) -> bool {
        self.watchdogs_disabled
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

    /// 读 1 个字节（不足即点名 `reason=timeout`，并如实报告等的是哪一步）。
    fn rd1(&mut self, what: &str, timeout: Duration) -> Result<u8, ErrInfo> {
        let mut buf = [0u8; 1];
        if let Err(e) = self.link.read_exact(&mut buf, timeout) {
            let got = match &e {
                TransportError::Timeout { got, .. } => *got,
                TransportError::Io(_) => 0,
            };
            self.record_got(&buf[..got.min(1)]);
            return Err(match e {
                TransportError::Timeout { .. } => op_failed(
                    what,
                    "timeout",
                    format!(
                        "{what}：等了 {} ms 没收到设备的应答 —— 芯片不在 ROM 下载模式、\
                         或者 `--port` 指错了设备、或者串口被别的程序占用",
                        timeout.as_millis()
                    ),
                ),
                TransportError::Io(m) => op_failed(what, "io", format!("{what}：读串口失败：{m}")),
            });
        }
        self.record_got(&buf);
        Ok(buf[0])
    }

    /// 读一个完整的 SLIP 包（首字节 `0xC0` 之前的多余字节**如实记下**并跳过，与
    /// `loader.py:1596-1604` 的 `slip_reader` 同口径：不是在等包头的字节就丢掉）。
    fn read_packet(&mut self, what: &str, timeout: Duration) -> Result<Vec<u8>, ErrInfo> {
        // 找包头
        let mut skipped: Vec<u8> = Vec::new();
        loop {
            let b = self.rd1(what, timeout)?;
            if b == SLIP_END {
                break;
            }
            skipped.push(b);
            if skipped.len() > MAX_PACKET {
                return Err(op_failed(
                    what,
                    "unexpected-byte",
                    format!(
                        "{what}：等了 {} 个字节都没等到 SLIP 包头 0xC0（收到的是 {}）—— \
                         多半是波特率/设备不对，或者线上有别的程序在说话",
                        skipped.len(),
                        hex_short(&skipped)
                    ),
                )
                .with_detail("got", Value::str(hex_short(&skipped))));
            }
        }
        // 读包体
        let mut body: Vec<u8> = Vec::new();
        loop {
            let b = self.rd1(what, timeout)?;
            if b == SLIP_END {
                break;
            }
            body.push(b);
            if body.len() > MAX_PACKET {
                return Err(op_failed(
                    what,
                    "length",
                    format!("{what}：SLIP 包超过 {MAX_PACKET} 字节还没有结束定界符"),
                ));
            }
        }
        slip_decode(&body).map_err(|e| {
            op_failed(
                what,
                "unexpected-byte",
                format!(
                    "{what}：SLIP 载荷解不开：{e}（原始字节 {}）",
                    hex_short(&body)
                ),
            )
            .with_detail("got", Value::str(hex_short(&body)))
        })
    }

    /// 发一条命令并读它的应答（`loader.py:443-499` 的 `command`）——**不查状态字**。
    ///
    /// esptool 的层次是：`command()` 只管收发与"这条应答是不是这条命令的"，`check_command()`
    /// 才查应答尾部的 2 字节状态字。**这个区分是真的**：`SYNC` 的应答数据是 4 字节
    /// `00 00 xx xx`（尾部不是状态字！），只有 `check_command` 系列才会有状态字。本仓库实测：
    /// 把 `SYNC` 的应答也按"尾部 2 字节 = 状态字"去判，会得到**假失败**
    /// （把 `00 00 02 2F` 的 `02 2F` 当成错误码），并让后续命令错位。
    fn command(
        &mut self,
        op: u8,
        data: &[u8],
        chk: u8,
        name: &str,
        timeout: Duration,
    ) -> Result<Response, ErrInfo> {
        let frame = command_frame(op, data, chk);
        let wire = slip_encode(&frame);
        self.begin(name);
        self.wr(&wire, name)?;
        for _ in 0..MAX_RESPONSE_PACKETS {
            let p = self.read_packet(name, timeout)?;
            if p.len() < 8 {
                continue;
            }
            if p[0] != 1 {
                continue;
            }
            let op_ret = p[1];
            let len_ret = u16::from_le_bytes([p[2], p[3]]);
            let val = u32::from_le_bytes([p[4], p[5], p[6], p[7]]);
            let body = p[8..].to_vec();
            if op_ret == op {
                return Ok(Response {
                    op: op_ret,
                    val,
                    data: body,
                });
            }
            if len_ret as usize == body.len()
                && body.len() >= 2
                && body[0] != 0
                && body[1] == ROM_INVALID_RECV_MSG
            {
                return Err(op_failed(
                    name,
                    "command-not-supported",
                    format!(
                        "{name}：ROM 回了 0x05（`ROM_INVALID_RECV_MSG`，`loader.py:250`）—— \
                         这条命令这颗芯片的 ROM 不支持"
                    ),
                ));
            }
        }
        Err(op_failed(
            name,
            "timeout",
            format!(
                "{name}：看了 {MAX_RESPONSE_PACKETS} 个应答包都没有一条是这条命令的\
                 （设备在说话，但回的不是它）"
            ),
        ))
    }

    /// **`check_command`**（`loader.py:501-532`）：在 [`Rom::command`] 之上查尾部 2 字节状态字。
    ///
    /// 与 esptool 同口径：数据不足 2 字节报 `length`；`status[0] != 0` 报 `status`（带原始两字节）；
    /// 否则把状态字去掉，返回剩下的数据（`read_flash` 就是靠这一步拿到 64 字节）。
    fn check_command(
        &mut self,
        op: u8,
        data: &[u8],
        chk: u8,
        name: &str,
        timeout: Duration,
    ) -> Result<Response, ErrInfo> {
        let r = self.command(op, data, chk, name, timeout)?;
        if r.data.len() < STATUS_BYTES_LEN {
            return Err(op_failed(
                name,
                "length",
                format!(
                    "{name}：应答只有 {} 字节，连 {STATUS_BYTES_LEN} 字节状态字都不够\
                     （`STATUS_BYTES_LENGTH`，`loader.py:284`）",
                    r.data.len()
                ),
            ));
        }
        let cut = r.data.len() - STATUS_BYTES_LEN;
        let status = &r.data[cut..];
        if status[0] != 0 {
            return Err(op_failed(
                name,
                "status",
                format!(
                    "{name}：ROM 报错 status = 0x{:02X} 0x{:02X}（`loader.py:511-520` 的\
                     `byte(status_bytes, 0) != 0`）",
                    status[0], status[1]
                ),
            )
            .with_detail("status", Value::str(hex(status))));
        }
        Ok(Response {
            op: r.op,
            val: r.val,
            data: r.data[..cut].to_vec(),
        })
    }

    // ── SYNC / 连接 ──

    /// **`SYNC`**（`loader.py:538-549`）：`08` + `07 07 12 20` + `0x55`×32（校验和 0），
    /// 然后**再读 7 个空命令的应答**并丢弃。返回第一个应答的 `val`。
    ///
    /// 注意 `SYNC` 的应答**没有状态字**（数据是 4 字节 `00 00 xx xx`）：走 [`Rom::command`]，
    /// **不走** [`Rom::check_command`]（`loader.py:538` 就是直接调 `self.command(...)`）。
    pub fn sync(&mut self) -> Result<u32, ErrInfo> {
        let data = sync_payload();
        let r = self.command(OP_SYNC, &data, 0, "sync", SYNC_TIMEOUT)?;
        for i in 0..SYNC_TAIL {
            self.begin(format!("sync-tail[{i}]"));
            let _ = self.read_packet("sync", SYNC_TIMEOUT)?;
        }
        Ok(r.val)
    }

    /// **进下载模式并同步**：复位序列（[`usb_jtag_serial_reset`]）+ 有界重试的 `SYNC`。
    ///
    /// 重试口径照 esptool：一轮复位后最多 [`SYNC_ATTEMPTS`] 次 sync（每次先清输入缓冲、
    /// 间隔 50 ms），整轮最多 [`CONNECT_ATTEMPTS`] 次（`loader.py:590-641`）。
    /// **全失败就点名 `E9322` + `reason = download-mode`**，并在提示里给可操作的手动步骤。
    ///
    /// **等价于 [`Rom::connect_with`]`(true)`**：保留这条是为了不动既有调用方/测试
    /// （C3 那块板是内置 USB Serial/JTAG）。**外置 USB-TTL（CH343 等）的板子要传 `false`**。
    pub fn connect(&mut self) -> Result<Vec<String>, ErrInfo> {
        self.connect_with(true)
    }

    /// 同 [`Rom::connect`]，但**由芯片包的 `[boot.esp-rom].usb_serial_jtag` 选择复位序列**：
    ///
    /// * `true` ⇒ [`usb_jtag_serial_reset`]（`reset.py:110-131`，内置 USB-JTAG 的次序）；
    /// * `false` ⇒ [`classic_reset`]（`reset.py:86-99`，CH343/CP210x 这类 USB-TTL 的次序）。
    ///
    /// 为什么必须按型号选：两套序列的 `RTS`/`DTR` 先后不同，套错就是"板子根本没被复位进
    /// 下载模式"（真板上表现为 SYNC 全部超时），而那正是最难分辨的一类失败。
    pub fn connect_with(&mut self, usb_serial_jtag: bool) -> Result<Vec<String>, ErrInfo> {
        let mut steps: Vec<String> = Vec::new();
        let mut last: Option<ErrInfo> = None;
        let mut tail = Vec::new();
        let what = if usb_serial_jtag {
            "内置 USB Serial/JTAG 复位序列（`reset.py:110-131`）"
        } else {
            "经典 DTR/RTS 复位序列（`reset.py:86-99`，外置 USB-TTL）"
        };
        for attempt in 0..CONNECT_ATTEMPTS {
            let s = if usb_serial_jtag {
                usb_jtag_serial_reset(&mut self.link)?
            } else {
                classic_reset(&mut self.link)?
            };
            if attempt == 0 {
                tail = s;
            }
            for _ in 0..SYNC_ATTEMPTS {
                let _ = self.link.flush_input();
                match self.sync() {
                    Ok(_) => {
                        steps.extend(tail);
                        steps.push(format!("SYNC 成功（第 {} 轮复位后）", attempt + 1));
                        return Ok(steps);
                    }
                    Err(e) => {
                        last = Some(e);
                        self.link.sleep(Duration::from_millis(50));
                    }
                }
            }
        }
        Err(op_failed(
            "download-mode",
            "download-mode",
            format!(
                "发了 {CONNECT_ATTEMPTS} 轮「{what}，\
                 共 {SYNC_ATTEMPTS}×{CONNECT_ATTEMPTS} 次 SYNC）都没等到 ROM 应答 —— 芯片没进下载模式。\
                 最后一次的错误是：{}。**手动进下载模式**：按住板上的 BOOT 键不放 → 点一下 RST 键 → \
                 再松开 BOOT（esp-idf 文档的步骤：`vendor/esptool-troubleshooting.html`、\
                 `vendor/espidf-establish-serial.html`），然后立刻重跑本命令；\
                 若仍不行：确认 `--port` 是对的设备、没有别的程序（idf.py monitor / 串口助手）占着它、\
                 并且用的是能传数据的 USB 线；也记得看 `result.resetSteps`（复位序列到底按了什么）。",
                last.map(|e| e.notes.join("；"))
                    .unwrap_or_else(|| "(没有错误)".to_string())
            ),
        ))
    }

    // ── 寄存器 / 识别 ──

    /// **`READ_REG`**（`loader.py:799-811`）：`0A` + `<I` addr → 应答头部的 `val`。
    pub fn read_reg(&mut self, addr: u32) -> Result<u32, ErrInfo> {
        let name = format!("read-reg 0x{addr:08X}");
        // esptool 的 `read_reg` 用 `command()`（**不**走 check_command），自己查 `data[0] != 0`
        //（`loader.py:799-811`：`if byte(data, 0) != 0: raise`）
        let r = self.command(OP_READ_REG, &addr.to_le_bytes(), 0, &name, DEFAULT_TIMEOUT)?;
        if r.data.first().copied().unwrap_or(0) != 0 {
            return Err(op_failed(
                &name,
                "status",
                format!(
                    "{name}：读寄存器失败（`loader.py:803-807` 的 `byte(data, 0) != 0`），\
                     应答数据 = {}",
                    hex_short(&r.data)
                ),
            )
            .with_detail("status", Value::str(hex_short(&r.data))));
        }
        Ok(r.val)
    }

    /// **`WRITE_REG`**（`loader.py:813-822`）：`09` + `<IIII` addr, value, mask, delay_us。
    pub fn write_reg(
        &mut self,
        addr: u32,
        value: u32,
        mask: u32,
        delay_us: u32,
    ) -> Result<(), ErrInfo> {
        let name = format!("write-reg 0x{addr:08X}");
        let mut data = Vec::with_capacity(16);
        data.extend_from_slice(&addr.to_le_bytes());
        data.extend_from_slice(&value.to_le_bytes());
        data.extend_from_slice(&mask.to_le_bytes());
        data.extend_from_slice(&delay_us.to_le_bytes());
        self.check_command(OP_WRITE_REG, &data, 0, &name, DEFAULT_TIMEOUT)?;
        Ok(())
    }

    /// **`GET_SECURITY_INFO`**（`loader.py:993-1004`，`<IBBBBBBBBII` 共 20 字节 + 2 字节状态字）。
    pub fn get_security_info(&mut self) -> Result<SecurityInfo, ErrInfo> {
        let r = self.check_command(
            OP_GET_SECURITY_INFO,
            &[],
            0,
            "get-security-info",
            DEFAULT_TIMEOUT,
        )?;
        if r.data.len() < 20 {
            return Err(op_failed(
                "get-security-info",
                "length",
                format!(
                    "get-security-info：应答数据 {} 字节，`<IBBBBBBBBII` 要 20 字节\
                     （`loader.py:993-1004`）",
                    r.data.len()
                ),
            ));
        }
        let d = &r.data;
        let mut key_purposes = [0u8; 7];
        key_purposes.copy_from_slice(&d[5..12]);
        Ok(SecurityInfo {
            flags: u32::from_le_bytes([d[0], d[1], d[2], d[3]]),
            flash_crypt_cnt: d[4],
            key_purposes,
            chip_id: u32::from_le_bytes([d[12], d[13], d[14], d[15]]),
            api_version: u32::from_le_bytes([d[16], d[17], d[18], d[19]]),
        })
    }

    /// **认芯片**：魔数（`0x40001000`）必须在 [`ESP32C3_MAGICS`] 里、`GET_SECURITY_INFO` 的
    /// `chip_id` 必须等于芯片包声明的值，否则点名 `reason = chip-id`（**不套用别的型号**）。
    ///
    /// 顺带读一次 `UARTDEV_BUF_NO`（`targets/esp32c3.py`）判断是不是走内置 USB Serial/JTAG。
    /// **识别芯片**（默认口径 = ESP32-C3 的魔数表，保留给既有调用方/测试）。
    ///
    /// 真正的判据来自芯片包的 `[boot.esp-rom]`（`magic` / `chip_id`）—— 用
    /// [`Rom::identify_with`]。魔数与 `chip_id` **每型号不同**（C3 = 5、C6 = 13），
    /// 写死一张表就等于"把 C3 的事实套到别的型号上"。
    pub fn identify(&mut self, expect_chip_id: u16) -> Result<Identity, ErrInfo> {
        self.identify_with(&ESP32C3_MAGICS, expect_chip_id)
    }

    /// 同 [`Rom::identify`]，但**魔数表由调用方给**（= 芯片包 `[boot.esp-rom].magic`）。
    pub fn identify_with(
        &mut self,
        expect_magics: &[u32],
        expect_chip_id: u16,
    ) -> Result<Identity, ErrInfo> {
        let magic = self.read_reg(CHIP_DETECT_MAGIC_REG_ADDR)?;
        let sec = self.get_security_info()?;
        let uart_no = self.read_reg(UARTDEV_BUF_NO)? & 0xFF;
        self.uart_no = Some(uart_no);
        if !expect_magics.contains(&magic) {
            return Err(op_failed(
                "identify",
                "chip-id",
                format!(
                    "identify：0x{CHIP_DETECT_MAGIC_REG_ADDR:08X} 读到 0x{magic:08X}，不在芯片包声明的\
                     魔数表里（{:08X?}）—— 这块板子不是包声明的型号，\
                     烧写偏移与复位序列也就不适用；**不猜、不套用别的型号**",
                    expect_magics
                ),
            )
            .with_detail("magic", Value::str(format!("0x{magic:08X}")))
            .with_detail("expected", Value::str(hex_join(expect_magics))));
        }
        if sec.chip_id != u32::from(expect_chip_id) {
            return Err(op_failed(
                "identify",
                "chip-id",
                format!(
                    "identify：`GET_SECURITY_INFO` 报 chip_id = {}，芯片包声明的是 {expect_chip_id}\
                     （芯片包 `[boot.esp-rom].chip_id`）—— 不继续烧",
                    sec.chip_id
                ),
            )
            .with_detail("chipId", Value::str(sec.chip_id.to_string()))
            .with_detail("expected", Value::str(expect_chip_id.to_string())));
        }
        Ok(Identity {
            magic,
            chip_id: sec.chip_id,
            api_version: sec.api_version,
            uart_no,
            usb_jtag_serial: uart_no == UARTDEV_BUF_NO_USB_JTAG_SERIAL,
        })
    }

    /// **USB-JTAG-Serial 下关看门狗**（`targets/esp32c3.py` 的 `disable_watchdogs`）：
    /// 走内置 USB Serial/JTAG 时 RTC WDT 与 SWD 看门狗不会被复位，烧写中途可能把板子复位。
    /// 只有确认 `UARTDEV_BUF_NO == 3` 才写 —— 别的形态下这几个寄存器写下去是**没有依据**的。
    pub fn disable_watchdogs(&mut self) -> Result<bool, ErrInfo> {
        if self.uart_no != Some(UARTDEV_BUF_NO_USB_JTAG_SERIAL) {
            return Ok(false);
        }
        self.write_reg(RTC_CNTL_WDTWPROTECT_REG, RTC_CNTL_WDT_WKEY, 0xFFFF_FFFF, 0)?;
        self.write_reg(RTC_CNTL_WDTCONFIG0_REG, 0, 0xFFFF_FFFF, 0)?;
        self.write_reg(RTC_CNTL_WDTWPROTECT_REG, 0, 0xFFFF_FFFF, 0)?;
        self.write_reg(RTC_CNTL_SWD_WPROTECT_REG, RTC_CNTL_SWD_WKEY, 0xFFFF_FFFF, 0)?;
        let cur = self.read_reg(RTC_CNTL_SWD_CONF_REG)?;
        self.write_reg(
            RTC_CNTL_SWD_CONF_REG,
            cur | RTC_CNTL_SWD_AUTO_FEED_EN,
            0xFFFF_FFFF,
            0,
        )?;
        self.write_reg(RTC_CNTL_SWD_WPROTECT_REG, 0, 0xFFFF_FFFF, 0)?;
        self.watchdogs_disabled = true;
        Ok(true)
    }

    // ── Flash：写、读、对账 ──

    /// **`SPI_ATTACH`**（`loader.py:1253-1266`；`__init__.py:885-890` 的 `--no-stub` 分支）：
    /// **ROM 不会自己使能 Flash**，必须先发这条命令（价值 0 = 默认 SPI 脚映射）。
    ///
    /// 线上字节：`0D` ＋ `<I` value ＋ `is_legacy`(1 字节 0) ＋ 3 个 `0`（ROM 模式 8 字节；
    /// stub 模式是 4 字节 —— 我们只走 ROM）。
    pub fn spi_attach(&mut self, hspi_arg: u32) -> Result<(), ErrInfo> {
        let mut arg = hspi_arg.to_le_bytes().to_vec();
        arg.extend_from_slice(&[0u8, 0, 0, 0]); // is_legacy = 0（`loader.py:1258-1262`）
        self.check_command(
            OP_SPI_ATTACH,
            &arg,
            0,
            &format!("spi-attach 0x{hspi_arg:08X}"),
            DEFAULT_TIMEOUT,
        )?;
        Ok(())
    }

    /// **`FLASH_BEGIN`**（`loader.py:894-922`）：先把 `erase_size` 这段擦掉，再准备收块。
    ///
    /// 参数 `<IIII` = `erase_size, num_blocks, 0x400, offset`；ESP32-C3 的
    /// `SUPPORTS_ENCRYPTED_FLASH = True` 且这里不是 stub ⇒ **再补 4 字节 `0`**
    /// （`begin_rom_encrypted=False`）。返回 `num_blocks`。
    pub fn flash_begin(&mut self, size: u32, offset: u32) -> Result<u32, ErrInfo> {
        let num_blocks = size.div_ceil(FLASH_WRITE_SIZE);
        let mut params = Vec::with_capacity(20);
        params.extend_from_slice(&size.to_le_bytes());
        params.extend_from_slice(&num_blocks.to_le_bytes());
        params.extend_from_slice(&FLASH_WRITE_SIZE.to_le_bytes());
        params.extend_from_slice(&offset.to_le_bytes());
        // 只有"支持加密烧写 且 不是 stub"才多这 4 字节（`loader.py:912-916`）
        params.extend_from_slice(&0u32.to_le_bytes());
        let timeout = erase_timeout(size);
        self.check_command(
            OP_FLASH_BEGIN,
            &params,
            0,
            &format!("flash-begin 0x{offset:08X} {size} B"),
            timeout,
        )?;
        Ok(num_blocks)
    }

    /// **`FLASH_DATA`**（`loader.py:923-942`）：`03` + `<IIII` len, seq, 0, 0 + data，
    /// 校验和 = 数据字节的 XOR。失败重试 [`crate::WRITE_BLOCK_ATTEMPTS`] 次。
    pub fn flash_block(&mut self, data: &[u8], seq: u32) -> Result<(), ErrInfo> {
        let mut head = Vec::with_capacity(16);
        head.extend_from_slice(&(data.len() as u32).to_le_bytes());
        head.extend_from_slice(&seq.to_le_bytes());
        head.extend_from_slice(&0u32.to_le_bytes());
        head.extend_from_slice(&0u32.to_le_bytes());
        head.extend_from_slice(data);
        let chk = checksum(data);
        let name = format!("flash-data#{seq} {} B", data.len());
        let mut last: Option<ErrInfo> = None;
        for attempt in (0..WRITE_BLOCK_ATTEMPTS).rev() {
            match self.check_command(OP_FLASH_DATA, &head, chk, &name, DEFAULT_TIMEOUT) {
                Ok(_) => return Ok(()),
                Err(e) => {
                    last = Some(e);
                    if attempt > 0 {
                        self.link.sleep(Duration::from_millis(50));
                    }
                }
            }
        }
        Err(last
            .unwrap_or_else(|| op_failed(&name, "io", "写块失败（没有更细的原因）".to_string())))
    }

    /// **`FLASH_END`**（`loader.py:970-974`）：`04` + `<I` `int(not reboot)`。
    ///
    /// **参数的含义以实测为准（本仓库在真板上量过，见 `packages/probe/zhul/esp32c3-serial/SOURCE`
    /// 的"实测"一节）**：在本机的 ESP32-C3 上，
    ///
    /// * 参数字节 `0` ⇒ 芯片**留在下载模式**（紧接着还能 `SYNC` 成功）；
    /// * 参数字节 `1` ⇒ 芯片**离开下载模式、跑用户代码**（紧接着 `SYNC` 不通，线上能看到 ROM 打印的
    ///   `user code done` 与随后的 panic 转储）。
    ///
    /// 也就是说这颗 ROM 的取值与 esptool 的**参数命名**相反（esptool 的
    /// `flash_finish(reboot=False)` 发 `int(not reboot)` = `1`；我们实测它会把芯片带出下载模式）。
    /// 帧的字节布局照原文不动，**取值由调用方用 [`FlashFinish`] 显式表达** —— 这样"想在写完之后
    /// 接着读回对账"与"想立刻跑用户代码"是两件写明的事，而不是一个会看错的布尔。
    pub fn flash_finish(&mut self, reboot: bool) -> Result<(), ErrInfo> {
        let pkt = u32::from(!reboot).to_le_bytes();
        self.check_command(OP_FLASH_END, &pkt, 0, "flash-end", DEFAULT_TIMEOUT)?;
        Ok(())
    }

    /// **烧写一个镜像**：4 字节对齐补齐 → 4096 对齐前缀 → `FLASH_BEGIN`（含擦除）→
    /// 逐块 `FLASH_DATA`（每块写满 `0x400`，末块补 `0xFF`）→ `FLASH_END`（取值见 [`finish`]）。
    ///
    /// 返回的 [`FlashReport`] 把"写多少"逐项摊开（对齐补了几字节、前缀几字节、块数）。
    ///
    /// [`finish`]: FlashFinish
    pub fn flash_image(
        &mut self,
        offset: u32,
        artifact: &[u8],
        finish: FlashFinish,
    ) -> Result<FlashReport, ErrInfo> {
        if artifact.is_empty() {
            return Err(op_failed(
                "flash",
                "length",
                "flash：产物是空的，没什么可写（不许报成功）".to_string(),
            ));
        }
        let (base, payload, padded4, prefix) = prepare_write(offset, artifact);
        let report = FlashReport {
            written: 0, // 下面回填
            blocks: payload.len().div_ceil(FLASH_WRITE_SIZE as usize) as u32,
            artifact: artifact.len(),
            padded4,
            prefix,
            base,
            span: payload.len(),
        };
        self.flash_begin(payload.len() as u32, base)?;
        for (seq, chunk) in payload.chunks(FLASH_WRITE_SIZE as usize).enumerate() {
            let mut block = chunk.to_vec();
            // 末块补 0xFF 写满（`cmds.py:651-653` 的 "Pad the last block"）
            block.resize(FLASH_WRITE_SIZE as usize, 0xFF);
            self.flash_block(&block, seq as u32)?;
        }
        match finish {
            // 参数 0：实测留在下载模式（可以接着读回对账）
            FlashFinish::StayInDownloadMode => self.flash_finish(true)?,
            // 参数 1：实测离开下载模式、跑用户代码（= esptool write_flash 末尾发的那个值）
            FlashFinish::RunUserCode => self.flash_finish(false)?,
        }
        Ok(FlashReport {
            written: payload.len(),
            ..report
        })
    }

    /// **跑用户代码**（`esptool run` 的做法：`cmd_run` → `esp.run(reboot=True)` →
    /// `cmds.py:735` 的 `flash_begin(0, 0)` ＋ `flash_finish(...)`）：一个**空**的 flash 会话，
    /// 只为了让 ROM 去执行 Flash 里的用户代码。返回实际发出去的 `FLASH_END` 参数（报告里要写清）。
    pub fn run_user_code(&mut self) -> Result<u32, ErrInfo> {
        self.flash_begin(0, 0)?;
        // 实测：参数 1 = 跑用户代码（见 `flash_finish` 的说明）
        self.flash_finish(false)?;
        Ok(1)
    }

    /// **`READ_FLASH_SLOW`**（`targets/esp32.py:392-424`）：`0E` + `<II` offset, block_len，
    /// 一次最多 64 字节；应答总是 64 字节缓冲，只取前 `block_len` 个字节。
    pub fn read_flash(&mut self, offset: u32, len: usize) -> Result<Vec<u8>, ErrInfo> {
        let mut out: Vec<u8> = Vec::with_capacity(len);
        while out.len() < len {
            let want = READ_FLASH_BLOCK.min(len - out.len());
            let mut data = Vec::with_capacity(8);
            data.extend_from_slice(&(offset + out.len() as u32).to_le_bytes());
            data.extend_from_slice(&(want as u32).to_le_bytes());
            let name = format!("read-flash 0x{:08X} {want} B", offset + out.len() as u32);
            let r = self.check_command(OP_READ_FLASH_SLOW, &data, 0, &name, DEFAULT_TIMEOUT)?;
            if r.data.len() < want {
                return Err(op_failed(
                    "read-flash",
                    "length",
                    format!(
                        "read-flash：要 {want} 字节，设备只给了 {} 字节（串口出错？）",
                        r.data.len()
                    ),
                ));
            }
            out.extend_from_slice(&r.data[..want]);
        }
        Ok(out)
    }

    /// **读回逐字节对账**：把某个偏移上的字节读回来，与手里的产物逐字节比
    /// （比对由 [`zl_probe_core::verify::compare_readback`] 这一处实现，多个后端共用）。
    pub fn verify_image(
        &mut self,
        offset: u32,
        artifact: &[u8],
    ) -> Result<(usize, Option<Mismatch>), ErrInfo> {
        if artifact.is_empty() {
            return Err(op_failed(
                "verify",
                "length",
                "verify：产物是空的，没有可比对的数据".to_string(),
            ));
        }
        let (base, payload, _, _) = prepare_write(offset, artifact);
        let got = self.read_flash(base, payload.len())?;
        let (n, first) = zl_probe_core::verify::compare_readback(
            &[(u64::from(base), payload.clone())],
            &[(u64::from(base), got)],
        );
        Ok((n, first.map(|(addr, want, g)| (addr as u32, want, g))))
    }
}

/// **烧完之后要不要把芯片带出下载模式**（详见 [`Rom::flash_finish`] 的"实测"说明）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashFinish {
    /// `FLASH_END` 的参数发 **0**：实测芯片**留在下载模式** —— 想在同一次会话里接着
    /// `READ_FLASH_SLOW` 读回逐字节对账就用它。
    StayInDownloadMode,
    /// `FLASH_END` 的参数发 **1**：实测芯片**离开下载模式、跑用户代码**
    /// （与 esptool 的 `write_flash` 末尾同值）。
    RunUserCode,
}

/// 一次写块的最大重试次数（`loader.py:100` 的 `write_block_attempts = 3`）。
pub const WRITE_BLOCK_ATTEMPTS: usize = 3;

/// 擦除时间的等待上限：`timeout_per_mb(30 s/MB, size)`，下限 [`DEFAULT_TIMEOUT`]
/// （`loader.py:90/105-111`、`loader.py:903-907`）。
pub fn erase_timeout(size: u32) -> Duration {
    let per_mb = Duration::from_secs_f64(30.0 * (size as f64) / 1_048_576.0);
    if per_mb > DEFAULT_TIMEOUT {
        per_mb
    } else {
        DEFAULT_TIMEOUT
    }
}

/// 把产物整理成"真正要写进 Flash 的字节"（三条规则都有出处）：
///
/// 1. `pad_to(image, 4)`（`cmds.py:582`；补齐字节 `0xFF`，`util.py:52-57`）；
/// 2. 地址向下对齐到 4096，前面补 `0xFF`（`cmds.py:587-591`，ROM 不能写非对齐地址）；
/// 3. 每块的补齐发生在 [`Rom::flash_image`] 里（末块补满 `0x400`，`cmds.py:651-653`）。
///
/// 返回（对齐后的起始偏移, 要写的字节, 4 字节对齐后的长度, 前缀字节数）。
pub fn prepare_write(offset: u32, artifact: &[u8]) -> (u32, Vec<u8>, usize, usize) {
    let mut padded = artifact.to_vec();
    while padded.len() % 4 != 0 {
        padded.push(0xFF);
    }
    let padded4 = padded.len();
    let bytes_over = (offset % FLASH_SECTOR_SIZE) as usize;
    let base = offset - bytes_over as u32;
    if bytes_over == 0 {
        (base, padded, padded4, 0)
    } else {
        let mut out = vec![0xFFu8; bytes_over];
        out.extend_from_slice(&padded);
        (base, out, padded4, bytes_over)
    }
}

/// 从 `app.espimage.bin` 的头部读 `chip_id`（偏移 **12**，2 字节小端）。
///
/// 头部布局的唯一来源是本仓库自己的生成器 `zl_link::image`（`crates/zl-link/src/image.rs`
/// 的 `HEADER_LEN = 8 + 16` 与扩展头 `[4:6] chip_id`），它又与 esptool 的
/// `bin_image.py` 逐字段对照过；所以"这个产物是不是给 ESP32-C3 的"可以直接问它。
/// 首字节不是 [`zl_esp_image::image::ESP_IMAGE_MAGIC`] 或长度不足就是 `None`。
pub fn image_chip_id(bytes: &[u8]) -> Option<u16> {
    if bytes.len() < 16 || bytes[0] != zl_esp_image::image::ESP_IMAGE_MAGIC {
        return None;
    }
    Some(u16::from_le_bytes([bytes[12], bytes[13]]))
}

/// 十六进制（`0x…`、空格分隔）。
fn hex_join(values: &[u32]) -> String {
    values
        .iter()
        .map(|v| format!("0x{v:08X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// 十六进制（大写、空格分隔）——给测试与报告贴原始字节用（内部唯一实现是 [`hex`]）。
pub fn hex_for_tests(bytes: &[u8]) -> String {
    hex(bytes)
}

/// 报告里"进下载模式失败了"的那条诊断要用到的构造（`probe.rs` 与单测共用一处）。
pub fn download_mode_failed(note: String) -> ErrInfo {
    let d = Diagnostic::new("E9322")
        .arg("what", "download-mode")
        .note(note);
    ErrInfo::from_diagnostic(ErrKind::OperationFailed, d)
        .with_detail("reason", Value::str("download-mode"))
}

/// 默认波特率：ESP32-C3 的 ROM 自适配，115200 是 esptool 的缺省（`loader.py:258`）。
pub const ROM_BAUD: u32 = 115_200;

// ─────────────────── 命令面：ESP32-C3 ROM 串口引导（Step 3 / A27 从 `zl` 搬来）───────────────────
//
// 这一段的判据与措辞**逐字**从 `crates/zl/src/probe.rs` 搬来，只换了「参数从哪来」
// （`Args` → [`Request`]）与「共享小工具在哪」（`zl` 的私有函数 → `zl_probe_core::session`）。
// 内核（`zl`）不再认识 ESP 的任何一条规则：它只查注册表、按标签分发。

use std::path::Path;

use zl_probe_core::facts::{self, ChipInfo};
use zl_probe_core::report::Report;
use zl_probe_core::serial_bootloader;
use zl_probe_core::session::{self, Request};

/// **ESP8266（ESP-12E）的 ROM 串口下载**：SYNC → 识别 → FLASH_BEGIN/DATA → `RTS` 硬复位。
///
/// 与下面 ESP32-C3 那条共用 SLIP/命令帧/校验和/传输层，但芯片事实不同（ESP8266 的 ROM
/// **没有** `SPI_ATTACH`、擦除大小要按 bootloader 的 bug 绕、`FLASH_BEGIN` 没有加密标志字、
/// **非数据命令的帧头 `chk` 必须是 0**、**ROM 模式不发 `FLASH_END`**），逐条出处见模块头。
///
/// 2026-10-23 真板整机通（ESP-12E：SYNC 到 7 个 tail 包、魔数 `0xFFF0C101`、
/// 烧写后串口 2 s 读到 145 行自证短语 `ZL8266-ALIVE`），证据见 `docs/15` §S73 与
/// `docs/19` §6.1；示例 `examples/esp8266_uart_alive.rs` / `examples/esp8266_blink.rs`。
pub mod esp8266;

// ─────────────────── ESP32-C3 的 ROM 串口引导（`protocol = "esp-rom"`，R15）───────────────────

/// 待烧的**分区表**计划：`--partition-table` 给出来的那 0xC00 字节 + 它的来路/摘要。
///
/// 为什么要有这个东西：C6 的 `factory` 分区在出厂表里只有 1 MiB，而带蓝牙的镜像已经
/// 1037840 B —— 想装下 Thread / Zigbee 就必须**先把分区表换掉**。所以"烧应用"这件事
/// 多了一个可选的一半：分区表。三件事必须一起进报告（不然"烧过"没法复核）：
/// ① 表从哪来（`auto` = 芯片包 `[boot.idf.partition.*]` 打包；否则是文件路径）；
/// ② 烧到哪个偏移；③ 字节的 SHA-256 / 表里写的 MD5 / 每一条条目。
#[derive(Debug)]
struct PartitionTablePlan {
    /// 来路（报告字段 `partitionTableSource`）。
    source: String,
    /// 烧到 Flash 哪个偏移（芯片包 `[boot.idf] partition_table_offset`）。
    offset: u32,
    /// 表字节（`0xC00`；与 `gen_esp32part.py` 同格式：条目 + MD5 条目 + `0xFF` 补齐）。
    bytes: Vec<u8>,
    /// 表字节的 SHA-256（`zl_pkg::sha256`，与全仓库同一个实现）。
    sha256: String,
    /// **表里写的** MD5（独立解析回来读的，不是打包时的中间量）。
    md5: String,
    /// 每条条目的可读摘要（报告字段 `partitionTableEntries`）。
    entries: Vec<String>,
}

/// 解析 `--partition-table` 的两种取值，并做**动手之前**的全部交叉核对。
///
/// 判据（任一条不满足就点名拒绝，绝不"先烧了再说"）：
/// 1. 芯片包有 `[boot.idf]`（表的偏移与条目是**芯片事实**，不许写在这里）；
/// 2. `auto` ⇒ 按 `[boot.idf.partition.*]` 打包（`pack_partition_table`，与
///    `gen_esp32part.py` 逐字节同口径）；否则 ⇒ 读文件并**独立解析**它（魔数 `0x50AA` +
///    MD5 条目 + `0xFFFF` 结束标记，`esp_partition_table_verify()` 的同一条判据）；
/// 3. 表不得超过 `partition_table_flash_size`（一个扇区）；
/// 4. 表里那条 `app` 分区的偏移必须等于 `[boot.esp-rom] app_offset`（**烧写偏移与分区表
///    必须是同一个数**，否则烧完引导去别处找应用 —— "能烧但跑不起来"）；
/// 5. app 分区装得下产物（这条正是 1 MiB 那个坑的护栏）。
fn partition_table_plan(
    spec: &str,
    chip: &ChipInfo,
    boot: &zl_pkg::ChipBootEsp,
    artifact_len: usize,
    flash_len: u32,
    partitions_csv: Option<&str>,
) -> Result<PartitionTablePlan, ErrInfo> {
    use zl_esp_image::boot_chain::{
        PART_TABLE_MAX_LEN, PART_TYPE_APP, Partition, PartitionRules, pack_partition_table,
        parse_partition_table,
    };

    let Some(idf) = chip.boot_idf.as_ref() else {
        return Err(serial_bootloader::backend_unsupported(
            format!(
                "芯片包 `{}` 没有 `[boot.idf]` 段 —— 分区表的偏移、占多大、条目表都是**芯片事实**\
                 （`spec/packages.md` §4.8），本后端拿不到就不猜",
                chip.name
            ),
            "boot.idf",
            &chip.name,
        ));
    };
    let Some(pt_offset) = idf.partition_table_offset else {
        return Err(serial_bootloader::backend_unsupported(
            format!(
                "芯片包 `{}` 的 `[boot.idf]` 缺 `partition_table_offset` —— 分区表在 Flash 哪个\
                 偏移是芯片事实（C6 = 0x8000），不写就不烧",
                chip.name
            ),
            "boot.idf",
            &chip.name,
        ));
    };
    if idf.partition_table_flash_size == 0 {
        return Err(serial_bootloader::backend_unsupported(
            format!(
                "芯片包 `{}` 的 `[boot.idf]` 缺 `partition_table_flash_size` —— 表占几个字节\
                 （C6 = 0x1000，一个擦除扇区）决定「能写多大」，不写就不烧",
                chip.name
            ),
            "boot.idf",
            &chip.name,
        ));
    }

    // ① `auto`：默认按芯片包条目打包；给了 `--partitions <csv>` 就用那份自定义表
    //    （解析器与 `zl build --partitions` 是**同一个** `parse_partition_csv`）。
    let (source, bytes) = if spec == "auto" {
        let custom_table: Option<(String, Vec<u8>)> = if let Some(csv_path) = partitions_csv {
            let text = std::fs::read_to_string(csv_path).map_err(|e| {
                session::err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[("path", csv_path)],
                    Some(format!("读不了 `--partitions` 给的文件 `{csv_path}`：{e}")),
                )
            })?;
            let parts = zl_esp_image::boot_chain::parse_partition_csv(&text).map_err(|e| {
                session::err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[("path", csv_path)],
                    Some(format!(
                        "`--partitions` 的 CSV 解析失败：{e}\n  = note: 格式与 \
                         `gen_esp32part.py` 的 CSV 相同（`name, type, subtype, offset, size`）"
                    )),
                )
            })?;
            // 与 `zl build --partitions` 用**同一个**布局校验（不压表 / 不重叠 / 不越界）
            zl_esp_image::boot_chain::validate_partition_layout(
                &parts,
                pt_offset,
                idf.partition_table_flash_size,
                flash_len,
            )
            .map_err(|e| {
                session::err(
                    ErrKind::ProbePackageInvalid,
                    "E9307",
                    &[("csv", csv_path)],
                    Some(format!("`--partitions {csv_path}` 的布局不合格：{e}")),
                )
            })?;
            let rules = PartitionRules {
                app_align: idf.app_align,
                data_align: idf.data_align,
            };
            let bytes = pack_partition_table(&parts, &rules).map_err(|e| {
                session::err(
                    ErrKind::ProbePackageInvalid,
                    "E9307",
                    &[("csv", csv_path)],
                    Some(format!("按 `--partitions {csv_path}` 打不出分区表：{e}")),
                )
            })?;
            Some((
                format!("auto（`--partitions {csv_path}` 的自定义表）"),
                bytes,
            ))
        } else {
            None
        };
        if let Some(custom) = custom_table {
            custom
        } else {
            if idf.partitions.is_empty() {
                return Err(serial_bootloader::backend_unsupported(
                    format!(
                        "芯片包 `{}` 的 `[boot.idf.partition.*]` 一条条目都没有 —— \
                     `--partition-table auto` 没有东西可打包",
                        chip.name
                    ),
                    "boot.idf.partition",
                    &chip.name,
                ));
            }
            let mut parts: Vec<Partition> = Vec::new();
            for p in &idf.partitions {
                // `size` 省略 = 吃"器件容量 − 偏移"（只有 app 条目能这样写，与 C3 同一条规矩）
                let size = match p.size {
                    Some(s) => s,
                    None => {
                        if p.offset >= flash_len {
                            return Err(session::err(
                                ErrKind::ArtifactOutsideFlash,
                                "E9304",
                                &[
                                    ("partition", &p.name),
                                    ("offset", &format!("0x{:08X}", p.offset)),
                                    ("flashLen", &format!("0x{flash_len:08X}")),
                                ],
                                Some(format!(
                                    "芯片包里分区 `{}` 的偏移 0x{:X} 已经不小于板载 Flash 0x{flash_len:X}\
                                 （板级包的 `[flash] len`）—— 它没写 `size`，要按「剩余全部」算就得更小",
                                    p.name, p.offset
                                )),
                            ));
                        }
                        flash_len - p.offset
                    }
                };
                parts.push(Partition::new(&p.name, &p.kind, p.subtype, p.offset, size));
            }
            let rules = PartitionRules {
                app_align: idf.app_align,
                data_align: idf.data_align,
            };
            let bytes = pack_partition_table(&parts, &rules).map_err(|e| {
                session::err(
                    ErrKind::ProbePackageInvalid,
                    "E9307",
                    &[("chip", &chip.name)],
                    Some(format!(
                        "按芯片包 `{}` 的 `[boot.idf.partition.*]` 打不出分区表：{e}\n  \
                     = note: 打包器与 `gen_esp32part.py` 逐字节同口径（`zl-esp-image` 的 \
                     `pack_partition_table`），报错的就是 `gen_esp32part.py` 也会拒的表",
                        chip.name
                    )),
                )
            })?;
            (
                format!(
                    "auto（芯片包 `{}` 的 [boot.idf.partition.*] 打包）",
                    chip.name
                ),
                bytes,
            )
        }
    } else {
        // ② 文件：读 → **独立解析**（魔数/MD5/结束标记一条都不少）
        let path = Path::new(spec);
        if !path.is_file() {
            return Err(session::err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[("path", spec)],
                Some(format!(
                    "`--partition-table {spec}` 给的文件不存在（也可以给 `auto`，按芯片包的\
                     `[boot.idf.partition.*]` 现场打包）"
                )),
            ));
        }
        let bytes = std::fs::read(path).map_err(|e| {
            session::err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[("path", spec)],
                Some(format!("读不了分区表文件 `{spec}`：{e}")),
            )
        })?;
        // 校验放在下面对所有来源统一做（`parse_partition_table` 那一步），这里只留来路
        (spec.to_string(), bytes)
    };

    // ③ 长度上限：一个扇区
    if bytes.len() > idf.partition_table_flash_size as usize {
        return Err(session::err(
            ErrKind::ArtifactOutsideFlash,
            "E9304",
            &[
                ("partitionTableBytes", &bytes.len().to_string()),
                (
                    "region",
                    &format!("0x{pt_offset:08X}+0x{:X}", idf.partition_table_flash_size),
                ),
            ],
            Some(format!(
                "分区表 {} 字节，超过芯片包声明的分区表区 0x{:X}（`[boot.idf] \
                 partition_table_flash_size`，C6 = 一个擦除扇区 0x1000）—— 写过去会盖掉后面的分区",
                bytes.len(),
                idf.partition_table_flash_size
            )),
        ));
    }
    // `MAX_PARTITION_LENGTH = 0xC00` 之后的那一段（最多到扇区尾 0x1000）引导**不读**，
    // 只允许是擦除态 `0xFF`。允许它存在是因为真板 dump 回来的 0x8000 那一格是整扇区
    // 4096 字节（`zl probe read --addr 0x8000 --len 0x1000`）：拿这份 dump 原样写回去
    // 必须能过 —— 这正好是"备份 → 恢复"那条路。
    if bytes.len() > PART_TABLE_MAX_LEN && bytes[PART_TABLE_MAX_LEN..].iter().any(|b| *b != 0xFF) {
        let at = PART_TABLE_MAX_LEN
            + bytes[PART_TABLE_MAX_LEN..]
                .iter()
                .position(|b| *b != 0xFF)
                .unwrap_or(0);
        return Err(session::err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[
                ("partitionTableBytes", &bytes.len().to_string()),
                ("firstNonFF", &format!("0x{at:04X}")),
            ],
            Some(format!(
                "分区表 {} 字节，而 `MAX_PARTITION_LENGTH = {PART_TABLE_MAX_LEN:#X}` 之后\
                 （0x{PART_TABLE_MAX_LEN:04X} 起）只能是擦除态 0xFF；这份数据在 0x{at:04X} \
                 有非 0xFF 字节 —— 引导不读那一段，写进去要么是藏了东西、要么是文件不对\
                 （整扇区的 dump 是允许的：0xC00 之后全是 0xFF 即可）",
                bytes.len()
            )),
        ));
    }

    // ④ 独立解析（烧之前的**唯一**判据来源；`auto` 打出来的表也走这里 —— 打包器写错就当场露）
    let parsed = parse_partition_table(&bytes).map_err(|e| {
        session::err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[("want", "partition-table"), ("got", "invalid")],
            Some(format!(
                "`{source}` 不是合法的 IDF 分区表：{e}\n  \
                 = note: 判据与 `flash_partitions.c` 的 `esp_partition_table_verify()` 同一条\
                 （每条魔数 0x50AA、`EB EB` 条目第 16 字节起是它之前全部表数据的 MD5、\
                 `0xFFFF` 结束标记）"
            )),
        )
    })?;

    // ⑤ app 条目的偏移必须与 `[boot.esp-rom] app_offset` 一致
    let Some(app) = parsed.parts.iter().find(|p| p.ptype == PART_TYPE_APP) else {
        return Err(session::err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[("want", "一条 type=app 的条目"), ("got", "0 条")],
            Some(format!(
                "`{source}` 里没有 `type = \"app\"` 的分区 —— 二级引导没有应用可找"
            )),
        ));
    };
    if app.offset != boot.app_offset {
        return Err(session::err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[
                ("want", &format!("app @ 0x{:08X}", boot.app_offset)),
                ("got", &format!("app @ 0x{:08X}", app.offset)),
            ],
            Some(format!(
                "`{source}` 的 app 分区在 0x{:X}，而芯片包 `[boot.esp-rom] app_offset` 是 \
                 0x{:X} —— **烧写偏移与分区表必须是同一个数**，否则烧完引导去别处找应用\
                 （就是「能烧但跑不起来」）",
                app.offset, boot.app_offset
            )),
        ));
    }

    // ⑥ 装得下产物（1 MiB 那个坑的护栏：不合就现在拒，不浪费一次擦写）
    if artifact_len > 0 && artifact_len > app.size as usize {
        return Err(session::err(
            ErrKind::ArtifactOutsideFlash,
            "E9304",
            &[
                ("partition", "app"),
                ("partitionSize", &format!("0x{:08X}", app.size)),
                ("artifactBytes", &artifact_len.to_string()),
            ],
            Some(format!(
                "产物 {artifact_len} B，而 `{source}` 给 app 分区的大小只有 0x{:X} B —— \
                 装不下。把 `[boot.idf.partition.{}]` 的 `size` 放大（这块板子 16 MiB，\
                 app 从 0x{:X} 起最多能到 0x{:X}）再打包",
                app.size, app.label, app.offset, flash_len
            )),
        ));
    }

    let sha256 = zl_pkg::sha256::digest_hex(&bytes);
    let entries = parsed
        .parts
        .iter()
        .map(|p| {
            format!(
                "{} {}@0x{:08X}+0x{:X}",
                p.label,
                if p.ptype == PART_TYPE_APP {
                    "app"
                } else {
                    "data"
                },
                p.offset,
                p.size
            )
        })
        .collect();
    Ok(PartitionTablePlan {
        source,
        offset: pt_offset,
        bytes,
        sha256,
        md5: zl_esp_image::boot_chain::hex(&parsed.md5),
        entries,
    })
}

/// `backend = "serial-bootloader"` + `protocol = "esp-rom"`：**ESP32-C3 的 ROM 下载协议**。
///
/// 与 AN3155（STM32，留在 `zl-probe-core`）、WCH ISP（`zl-wch-isp`，独立 crate）**共用同一套命令面、
/// 同一份 `Report`、同一批错误码**，差别只有线上跑的帧格式（SLIP ＋ ESP 命令，见
/// [`crate`] 的模块头那张出处表）。
///
/// 动手之前的顺序（一条都不能少）：
/// ① `--port` 给了没有（用法错 `E9309`）→ ② 芯片包的 `[boot.esp-rom]`（缺就 `E9320`）
/// → ③ **板级包**的 `[flash] len`（缺就 `E9304`，**不跳过范围检查、不猜容量**）
/// → ④ `--baud` 在允许范围 → ⑤ 产物存在、是 `.bin`、**且是给这颗芯片的 ESP 应用镜像**
/// （首字节 `0xE9` ＋ 偏移 12 的 `chip_id` 与芯片包声明一致，否则 `E9303`）
/// → ⑥ Flash 范围 → ⑦ `--dry-run` 到此为止（**连串口都不打开**）→ ⑧ 才开串口。
pub fn run(
    req: &Request<'_>,
    chip: Option<&ChipInfo>,
    manifest: Option<&Path>,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    let cap_name = req.cap;
    // 串口设备没有序列号可读：`serial` 一律 null（**拿不到就是不知道**，不编）
    report.probe.serial = None;
    report.probe.present = serial_bootloader::present(req.port).0;

    // ① 端口
    let Some(port) = req.port.map(str::to_string) else {
        return Err(session::diag_usage(
            "ESP32-C3 的 ROM 串口引导需要 --port <串口设备>",
            Some(
                "内置 USB Serial/JTAG 在 macOS 上叫 /dev/tty.usbmodem*（免驱），\
                 例如 --port /dev/tty.usbmodem3101；`zl probe list --format json` 的 \
                 result.serialPorts 是候选口。经典款（板上 CH343 USB-TTL）要先装 CH343 驱动。"
                    .to_string(),
            ),
        ));
    };
    if req.serial.is_some() {
        eprintln!(
            "提示：串口引导用 `--port` 选串口设备，`--serial` 不适用（串口设备没有序列号）—— 已忽略。"
        );
    }

    // ② 芯片事实：ESP ROM 下载协议的**每型号**条件（esptool 的 targets/loader）
    let Some(chip) = chip else {
        return Err(serial_bootloader::backend_unsupported(
            "没有找到芯片包（当前目录的清单里没有 chip.toml 依赖）：ESP ROM 下载协议的**每型号**\
             事实（烧写偏移、芯片识别魔数、chip_id、走不走内置 USB Serial/JTAG）来自 espressif/esptool \
             的 targets/esp32c3.py —— 拿不到就不猜、不套用别的型号。先在清单里依赖这颗芯片的包。"
                .to_string(),
            "chip-package",
            "(未知)",
        ));
    };
    report.target.chip = Some(chip.name.clone());
    report.target.core = chip.cpu.clone();
    let Some(boot) = chip.boot_esp.clone().filter(|b| b.is_complete()) else {
        let have = match &chip.boot_esp {
            Some(b) => format!(
                "现有字段：app_offset=0x{:X} magic_reg=0x{:X} magic={:?} chip_id={} source={:?}",
                b.app_offset, b.magic_reg, b.magic, b.chip_id, b.source
            ),
            None => "芯片包里没有 [boot.esp-rom] 段".to_string(),
        };
        return Err(serial_bootloader::backend_unsupported(
            format!(
                "芯片包 `{}` 没有可用的 `[boot.esp-rom]`（ESP ROM 下载协议的每型号事实）：{have} —— \
                 这些数字来自 espressif/esptool（loader.py:275、targets/esp32c3.py），\
                 本后端拿不到就不猜、不套用别的型号。补齐后再跑。",
                chip.name
            ),
            "boot.esp-rom",
            &chip.name,
        ));
    };
    report.set("romFactsSource", Value::str(boot.source.clone()));
    if let Some(over) = req.chip {
        // `--chip` 只是显示名：每型号事实来自芯片包，绝不用它去换一套偏移/魔数
        report.set("chipOverride", Value::str(over));
        eprintln!(
            "提示：`--chip {over}` 只作显示；ESP ROM 下载协议的事实来自芯片包 `{}` 的 [boot.esp-rom]（不套用别的型号）。",
            chip.name
        );
    }
    report.step("check-chip-facts", true, 0);

    // ③ 板级 Flash 器件容量（写入范围检查的唯一依据）——**拿不到就不放行**
    let board = facts::board_flash_of(manifest);
    let Some(board) = board.filter(|b| b.len > 0) else {
        return Err(session::outside_flash(
            "板级包没有声明 `[flash] len`（板载 Flash **器件**容量）：ESP32-C3 裸片里没有 Flash，\
             容量是**板级**事实；芯片包的 flash_len 是 IROM **映射窗口**（0x42000000..0x42800000），\
             拿它当器件容量就会放行越界写入 ⇒ 范围检查**不跳过、不猜容量**；\
             在有来源的板级包里加一段 `[flash] len = 0x…`（例：packages/board/air2m/core_esp32c3）"
                .to_string(),
        ));
    };
    report.set("flashLen", Value::int(board.len as i64));
    report.set("flashLenSource", Value::str(board.source.clone()));

    // ④ 波特率：ROM 会**自动适配**（`loader.py:257-258`），所以范围放宽到常见档位；
    //    超出范围仍是用法错（不静默钳制）。
    let baud = req.baud.unwrap_or(crate::ROM_BAUD);
    if !(1200..=921_600).contains(&baud) {
        return Err(session::diag_usage(
            &format!("--baud {baud} 超出 ESP ROM 引导的允许范围 1200..921600"),
            Some(
                "ROM 的自动波特率检测在这个区间内；缺省 115200（esptool 的缺省，loader.py:258）"
                    .to_string(),
            ),
        ));
    }

    // ⑤ 产物：`flash` / `verify` 吃 `.bin`，而且**必须是给这颗芯片的 ESP 应用镜像**
    let mut offset = req.addr.unwrap_or(boot.app_offset);
    let mut artifact: Vec<u8> = Vec::new();
    // `read`（`READ_FLASH_SLOW 0x0E`，只读）：`--addr` 与 `--len` 都是必填 —— 地址给错了
    // 就是把别人的分区当分区表 dump 出来，所以**没有缺省值可猜**。
    let mut read_span: Option<(u32, u32)> = None;
    if cap_name == "read" {
        let Some(addr) = req.addr else {
            return Err(session::diag_usage(
                "ESP ROM 引导的 `read` 需要 `--addr <十六进制>`",
                Some(
                    "例：`zl probe read --probe zhul/esp32c6-serial --port /dev/cu.usbmodem… \
                     --addr 0x8000 --len 0x1000 --format json`（换分区表之前先备份 0x8000 那一格）"
                        .to_string(),
                ),
            ));
        };
        let Some(len) = req.len.filter(|n| *n > 0) else {
            return Err(session::diag_usage(
                "ESP ROM 引导的 `read` 需要 `--len <十六进制>`（且大于 0）",
                Some("分区表那一格是 0x1000（一个擦除扇区）".to_string()),
            ));
        };
        report.target.addr = Some(addr);
        report.target.size = Some(len);
        // 范围检查与写入同一条规矩：**不跳过**
        if u64::from(addr) + u64::from(len) > u64::from(board.len) {
            return Err(session::err(
                ErrKind::ArtifactOutsideFlash,
                "E9304",
                &[
                    ("addr", &format!("0x{addr:08X}")),
                    ("len", &len.to_string()),
                    ("flashLen", &format!("0x{:08X}", board.len)),
                ],
                Some(format!(
                    "读区间 0x{addr:08X}..0x{:08X} 超出板载 Flash 0x{:08X}（{} B，来源：{}）",
                    u64::from(addr) + u64::from(len),
                    board.len,
                    board.len,
                    board.source
                )),
            ));
        }
        read_span = Some((addr, len));
    }
    if matches!(cap_name, "flash" | "verify") {
        // 判据（存在 / 是 `.bin` / 非空）在 `session::Request::require_bin` 里只有一份；
        // 提示语是本协议自己的措辞。
        let (path, bytes) = req.require_bin(
            "ESP ROM 引导按字节写：只吃 `.bin`",
            "—— 用 `zl build` 产出 app.espimage.bin（芯片包声明了 `[chip] image = \"esp-app\"`）",
        )?;
        artifact = bytes;
        // **写 Flash 之前先确认产物是给这颗芯片的**（不许拿别的板子的产物乱烧）
        match crate::image_chip_id(&artifact) {
            Some(id) if id == boot.chip_id => {}
            Some(id) => {
                return Err(session::err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[
                        ("want", &format!("chip_id = {}", boot.chip_id)),
                        ("got", &format!("chip_id = {id}")),
                    ],
                    Some(format!(
                        "产物 {} 的镜像头里 chip_id = {id}，而 `{}` 的 [boot.esp-rom] 声明的是 {} —— \
                         这不是给这颗芯片的镜像，**拒绝烧**",
                        path.display(),
                        chip.name,
                        boot.chip_id
                    )),
                ));
            }
            None => {
                return Err(session::err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some(format!(
                        "产物 {} 不是 ESP 应用镜像（首字节不是 0xE9，或长度不足 16 字节）：\
                         本次要的是 `zl build` 产出的 app.espimage.bin（不是裸 app.bin）",
                        path.display()
                    )),
                ));
            }
        }

        // **再判形状**（只看字节，不看文件名）：芯片包声明了引导链
        // （`bootloader_offset` / `partition_table_offset`）时，ROM 去 **Flash 偏移
        // `bootloader_offset`** 取二级引导 —— 所以
        //  * **合并镜像**（引导 + 分区表 + 应用都在）⇒ 从那个偏移（= 0）烧；
        //  * **裸应用镜像**（只有应用）⇒ **拒绝**：烧到 `app_offset` 也跑不起来，
        //    这正是本仓库真板实测过的现象（`Illegal instruction` + `PC = 0`）。
        // 判据（纯字节）见 `zl_esp_image::boot_chain::classify_flash_image`。
        let chain = chip.boot_idf.as_ref();
        if let Some((bl_off, pt_off)) =
            chain.and_then(|c| c.bootloader_offset.zip(c.partition_table_offset))
        {
            match zl_esp_image::boot_chain::classify_flash_image(&artifact, pt_off) {
                zl_esp_image::boot_chain::FlashImageShape::BootChain { app_offset } => {
                    // 分区表在（形状对）—— 顺手把它的 MD5 也核一遍：MD5 坏的表现在
                    // **烧上去也起不来**（引导的 `esp_partition_table_verify()` 会拒），
                    // 正是本轮要消灭的"能烧但跑不了"。
                    zl_esp_image::boot_chain::parse_partition_table(&artifact[pt_off as usize..])
                        .map_err(|e| {
                            session::err(
                                ErrKind::ArtifactMissing,
                                "E9303",
                                &[("want", "partition-table(md5)"), ("got", "bad")],
                                Some(format!(
                                    "产物 {} 在偏移 0x{pt_off:X} 处有分区表，但它不合法：{e}\n  \
                                     = note: 二级引导会在启动时报 `Failed to verify partition table` \
                                     而拒绝启动 —— 重新用 `zl build --boot-chain` 产出",
                                    path.display()
                                )),
                            )
                        })?;
                    report.set("imageShape", Value::str("boot-chain".to_string()));
                    report.set("bootloaderOffset", Value::int(i64::from(bl_off)));
                    report.set("appOffset", Value::int(i64::from(app_offset)));
                    offset = req.addr.unwrap_or(bl_off);
                }
                zl_esp_image::boot_chain::FlashImageShape::BareApp { .. } => {
                    return Err(session::err(
                        ErrKind::ArtifactMissing,
                        "E9303",
                        &[
                            ("want", "boot-chain"),
                            ("got", "bare-app（分区表偏移处没有 0x50AA 分区表）"),
                        ],
                        Some(format!(
                            "产物 {} 是**裸应用镜像**，不是能启动的合并镜像 —— ROM 上电去的是 \
                             Flash 偏移 0x{bl_off:X}（那里要的是二级引导），而这份镜像里只有应用\
                             （偏移 0x{:X}）⇒ 烧上去板子不会跑我们的代码（实测就是 \
                             `Illegal instruction` + `PC = 0`）。\n  \
                             = 修法：`zl build --boot-chain [--bootloader <二级引导产物>]` 产出 \
                             flash.espimage.bin（引导 + 分区表 + 应用，从偏移 0 烧）；\
                             二级引导的两条取法与依据见 `spec/packages.md` §4.5",
                            path.display(),
                            boot.app_offset,
                        )),
                    ));
                }
                zl_esp_image::boot_chain::FlashImageShape::NotEsp => {}
            }
        }
        report.set("artifact", Value::str(path.display().to_string()));
        report.set("bytes", Value::int(artifact.len() as i64));
    }

    // ⑥ Flash 范围：**不跳过**（对齐后的写入区间必须整个落在器件容量里）
    let (base, payload, padded4, prefix) = crate::prepare_write(offset, &artifact);
    let span = payload.len() as u64;
    if span > 0 {
        let end = u64::from(base) + span;
        if end > u64::from(board.len) {
            return Err(session::err(
                ErrKind::ArtifactOutsideFlash,
                "E9304",
                &[
                    ("addr", &format!("0x{base:08X}")),
                    ("len", &format!("{span} B")),
                    ("flashLen", &format!("0x{:08X}", board.len)),
                ],
                Some(format!(
                    "写入区间 0x{base:08X}..0x{end:08X}（产物 {} B，4 字节对齐后 {padded4} B，\
                     4096 对齐前缀 {prefix} B）超出板载 Flash 0x{:08X}（{} B，来源：{}）—— \
                     串口引导**不跳过**范围检查",
                    artifact.len(),
                    board.len,
                    board.len,
                    board.source
                )),
            ));
        }
    }
    report.target.addr = Some(offset);
    if !artifact.is_empty() {
        report.target.size = Some(artifact.len() as u32);
    }
    report.step("check-range", true, 0);

    // ⑤b 分区表（`--partition-table`）：**只有显式给了才动 0x8000**。
    // 缺省路径（现在所有 C6 示例用的那条）逐字节不变：不读表、不写表、报告里也不出现这些字段。
    // `--partitions` 只在 `--partition-table auto` 下有定义：单给 `--partitions`（或配一个
    // `.bin` 路径）会被静默忽略 —— 那正是"用户以为换了表、产物里却没有"的坑，这里点名拒绝。
    if req.partitions.is_some() && req.partition_table != Some("auto") {
        return Err(session::diag_usage(
            "`--partitions <csv>` 必须配合 `--partition-table auto` 使用",
            Some(
                "`--partitions` 是**替换 auto 的打表来源**：`zl flash <产物> --partition-table auto                  --partitions <csv>`；给 `partition-table.bin` 路径时表已经打好了，不需要也不接受                  `--partitions`"
                    .to_string(),
            ),
        ));
    }
    let pt = match req.partition_table {
        None => {
            if cap_name == "flash" {
                report.set(
                    "partitionTable",
                    Value::str("untouched（没给 --partition-table ⇒ 0x8000 的出厂表原样保留）"),
                );
            }
            None
        }
        Some(spec) => {
            // `--partition-table` 只在 flash 上有意义：verify/reset 不该悄悄写表
            if cap_name != "flash" {
                return Err(session::diag_usage(
                    &format!(
                        "`--partition-table` 只在 flash 能力上有意义（本次能力是 `{cap_name}`）"
                    ),
                    Some(
                        "分区表是 Flash 上的一格数据：`zl flash <产物> --partition-table auto` \
                         会把它写在应用之前，再各自读回对账"
                            .to_string(),
                    ),
                ));
            }
            let plan =
                partition_table_plan(spec, chip, &boot, artifact.len(), board.len, req.partitions)?;
            report.set("partitionTableSource", Value::str(plan.source.clone()));
            report.set(
                "partitionTableOffset",
                Value::str(format!("0x{:08X}", plan.offset)),
            );
            report.set("partitionTableBytes", Value::int(plan.bytes.len() as i64));
            report.set("partitionTableSha256", Value::str(plan.sha256.clone()));
            report.set("partitionTableMd5", Value::str(plan.md5.clone()));
            report.set(
                "partitionTableEntries",
                Value::List(plan.entries.iter().cloned().map(Value::str).collect()),
            );
            Some(plan)
        }
    };

    // ⑦ `--dry-run`：只打印计划，**连串口都不打开**（与另两个后端同一条规矩）
    if req.dry_run {
        let plan = esp_rom_plan(cap_name, &boot, &port, baud, base, span, prefix);
        let plan = match &pt {
            Some(p) => format!(
                "{plan}\n（分区表先写：{} B @ 0x{:08X}，sha256={}，{} 条条目，写完也读回对账）",
                p.bytes.len(),
                p.offset,
                p.sha256,
                p.entries.len()
            ),
            None => plan,
        };
        report.set("dryRun", Value::bool(true));
        report.set("backend", Value::str("serial-bootloader"));
        report.set("protocol", Value::str("esp-rom"));
        report.set("port", Value::str(port.clone()));
        report.set("baud", Value::int(baud as i64));
        report.set("appOffset", Value::str(format!("0x{offset:08X}")));
        report.set("base", Value::str(format!("0x{base:08X}")));
        report.set("resetSequence", Value::str(reset_sequence_name(&boot)));
        report.set("plan", Value::str(plan.clone()));
        report.step("dry-run", true, 0);
        if req.text {
            println!("将执行：{plan}");
        }
        return Ok(());
    }

    // ⑧ 开串口：打不开就是"探针不在"（`E9321` / `hardware-absent`，退出码 3）
    let t = std::time::Instant::now();
    let link = match crate::open_port(&port, baud) {
        Ok(l) => l,
        Err(e) => {
            report.step("open-port", false, t.elapsed().as_millis() as u64);
            return Err(e);
        }
    };
    report.step("open-port", true, t.elapsed().as_millis() as u64);
    report.probe.present = true;

    // ⑨ 跑动作（协议层每个失败都带 `detail.reason`；**无论成败都把每帧字节账写进报告**）
    let mut rom = crate::Rom::new(link);
    let res = esp_rom_session(
        &mut rom,
        cap_name,
        &boot,
        offset,
        &artifact,
        pt.as_ref(),
        read_span,
        report,
    );
    esp_rom_frames(report, &rom, &port, baud, &boot, &board, artifact.len());
    res
}

/// 会话本体：进下载模式 → 认芯片 → （USB-JTAG-Serial 就）关看门狗 → 动作。
///
/// 单独一个函数是为了**失败也留下字节账**：调用方在它返回之后照样渲染 `result.frames`
/// （"不假装什么都没发生"）。
///
/// 参数多，但每一个都是**不同来源的输入**（会话本体 + 芯片事实 + 两个可选动作 + 报告）：
/// `artifact` / `pt` / `read_span` 分别是 `flash` / `--partition-table` / `read` 那三样东西，
/// 打包成结构体只会让三个调用点更难读（同 `make_boot_chain_artifacts` 的处理）。
#[allow(clippy::too_many_arguments)]
fn esp_rom_session(
    rom: &mut crate::Rom<serial_bootloader::SerialTransport>,
    cap_name: &str,
    boot: &zl_pkg::ChipBootEsp,
    offset: u32,
    artifact: &[u8],
    pt: Option<&PartitionTablePlan>,
    read_span: Option<(u32, u32)>,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    let t = std::time::Instant::now();
    let steps = rom.connect_with(boot.usb_serial_jtag)?;
    report.step("enter-download-mode", true, t.elapsed().as_millis() as u64);
    report.set(
        "resetSteps",
        Value::List(steps.into_iter().map(Value::str).collect()),
    );

    let t = std::time::Instant::now();
    let id = rom.identify_with(&boot.magic, boot.chip_id)?;
    report.step("identify", true, t.elapsed().as_millis() as u64);
    report.set("chipMagic", Value::str(format!("0x{:08X}", id.magic)));
    report.set("chipId", Value::int(i64::from(id.chip_id)));
    report.set("apiVersion", Value::int(i64::from(id.api_version)));
    report.set("uartNo", Value::int(i64::from(id.uart_no)));
    report.set("usbJtagSerial", Value::bool(id.usb_jtag_serial));
    report.set(
        "magicSource",
        Value::str("CHIP_DETECT_MAGIC_VALUE（esptool targets/esp32c3.py）"),
    );

    let t = std::time::Instant::now();
    let wd = rom.disable_watchdogs()?;
    report.step("disable-watchdogs", true, t.elapsed().as_millis() as u64);
    report.set("watchdogsDisabled", Value::bool(wd));
    if !wd {
        report.set(
            "watchdogsNote",
            Value::str(
                "UARTDEV_BUF_NO 不是 3（不是内置 USB Serial/JTAG）⇒ 按 esp32c3.py 的 disable_watchdogs \
                 只在那一种形态下写寄存器，这里**没写**（不猜）。",
            ),
        );
    }

    // **`SPI_ATTACH 0x0D` 必须在任何 Flash 操作之前**：ROM 不会自己使能 Flash
    //（esptool `__init__.py:885-890` 的 `--no-stub` 分支："ROM loader doesn't enable flash
    // unless we explicitly do it"）。**不发它的后果不是报错而是沉默** —— 本仓库实测：不发它
    // `FLASH_BEGIN 0x02` 与 `READ_FLASH_SLOW 0x0E` 都不应答，而且芯片要复位才恢复。
    let t = std::time::Instant::now();
    rom.spi_attach(0)?;
    report.step("spi-attach", true, t.elapsed().as_millis() as u64);
    report.set(
        "spiAttach",
        Value::str("SPI_ATTACH 0x0D value=0（esptool __init__.py:885-890 的 --no-stub 分支）"),
    );

    match cap_name {
        "flash" => {
            if artifact.is_empty() {
                return Err(session::err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some("flash：缺产物".to_string()),
                ));
            }
            let t = std::time::Instant::now();
            // ① **先写分区表**（只有显式给了 `--partition-table` 才写；缺省不碰 0x8000 的出厂表）。
            // 顺序必须是"先表后应用"：表决定引导去哪个偏移找应用，表与应用中间掉电时
            // 旧应用还在原处、旧表仍能找到它（反过来则可能"表指向新偏移、应用还是旧的"）。
            if let Some(pt) = pt {
                let r =
                    rom.flash_image(pt.offset, &pt.bytes, crate::FlashFinish::StayInDownloadMode)?;
                report.step(
                    "flash-partition-table",
                    true,
                    t.elapsed().as_millis() as u64,
                );
                report.set(
                    "partitionTableWriteOffset",
                    Value::str(format!("0x{:08X}", r.base)),
                );
                report.set("partitionTableWritten", Value::int(r.written as i64));
                report.set("partitionTableBlocks", Value::int(i64::from(r.blocks)));
                // 写 Flash 之后芯片会离开下载模式（见下面对同一条实测的说明）⇒ 再进一次，
                // 把刚写的表**读回来逐字节对账**。分区表写坏 = 板子起不来，这一道不能省。
                let t = std::time::Instant::now();
                let _ = rom.connect_with(boot.usb_serial_jtag)?;
                rom.spi_attach(0)?;
                report.step(
                    "partition-table-reenter-download-mode",
                    true,
                    t.elapsed().as_millis() as u64,
                );
                let t = std::time::Instant::now();
                let (mismatches, first) = rom.verify_image(pt.offset, &pt.bytes)?;
                report.step(
                    "partition-table-readback",
                    true,
                    t.elapsed().as_millis() as u64,
                );
                report.set("partitionTableReadbackChecked", Value::bool(true));
                report.set("partitionTableMismatches", Value::int(mismatches as i64));
                if let Some((bad, want, got)) = first {
                    report.set(
                        "partitionTableFirstMismatch",
                        Value::str(format!("0x{bad:08X}: want {want:02X}, got {got:02X}")),
                    );
                    return Err(session::err(
                        ErrKind::OperationFailed,
                        "E9322",
                        &[("what", "partition-table")],
                        Some(format!(
                            "分区表写进去的字节读回来对不上：{mismatches} 个字节不一致\
                             （首个 0x{bad:08X}：期望 {want:02X}，实际 {got:02X}）—— \
                             这张表是引导启动的第一件事，坏了板子就起不来，**不继续烧应用**"
                        )),
                    ));
                }
            }
            // ② 分区表写完 + 读回对账之后，**再复位进一次下载模式**才写应用。
            //
            // 为什么必须这样（**真板实测**，2026-10-21）：在同一个下载会话里先
            // `FLASH_BEGIN`/`FLASH_END` 写表、再 `READ_FLASH_SLOW` 读回，紧接着发第二个
            // `FLASH_BEGIN`（写应用）会被 ROM 回 **`status = 0xFF 0xFF`**（`E9322` /
            // `reason = status`）—— 也就是"这一次会话里 Flash 已经动过了"。
            // 单烧应用（不带 `--partition-table`）时从来没撞到过，因为那时 `FLASH_BEGIN`
            // 是本次会话的第一次 Flash 操作。所以"表 → 应用"之间必须有**一次全新会话**。
            let t = std::time::Instant::now();
            if pt.is_some() {
                let _ = rom.connect_with(boot.usb_serial_jtag)?;
                rom.spi_attach(0)?;
                report.step(
                    "app-reenter-download-mode",
                    true,
                    t.elapsed().as_millis() as u64,
                );
                report.set(
                    "appFreshSessionNote",
                    Value::str(
                        "分区表写完之后另起一次下载会话再写应用：实测同一个会话里第二次                          FLASH_BEGIN 会被 ROM 拒（status = 0xFF 0xFF）",
                    ),
                );
            }
            let t = std::time::Instant::now();
            // **末尾留在下载模式**（`FLASH_END` 参数 0）：只有这样才谈得上"烧完读回逐字节对账"
            //（实测：参数 1 会把芯片带出下载模式去跑用户代码，见 `esp_rom::FlashFinish`）。
            let r = rom.flash_image(offset, artifact, crate::FlashFinish::StayInDownloadMode)?;
            report.step("flash", true, t.elapsed().as_millis() as u64);
            report.set(
                "eraseCommand",
                Value::str("FLASH_BEGIN 0x02（擦除范围 = 产物长度）"),
            );
            report.set("flashEndArg", Value::int(0));
            report.set(
                "flashEndNote",
                Value::str(
                    "FLASH_END 0x04 的参数发 0：**实测**本机 ESP32-C3 上 0 = 留在下载模式、                     1 = 离开下载模式并跑用户代码（esptool 的 write_flash 末尾发的是 1）。                     这里发 0 是为了紧接着用 READ_FLASH_SLOW 0x0E 把刚写的字节读回来逐字节对账。",
                ),
            );
            report.set("addr", Value::str(format!("0x{:08X}", r.base)));
            report.set("written", Value::int(r.written as i64));
            report.set("blocks", Value::int(i64::from(r.blocks)));
            report.set("padded4", Value::int(r.padded4 as i64));
            report.set("alignPrefix", Value::int(r.prefix as i64));
            // **烧完读回逐字节对账**：写多少读多少（uf2 后端同一条规矩）。
            //
            // 实测：**只要真写了 Flash，芯片就会离开下载模式**（`flash_finish` 那个参数
            // 管不了这件事）⇒ 读回前**重新进一次下载模式**（DTR/RTS 复位序列，`Rom::connect`
            // 会把复位步骤与 `SYNC` 都走一遍）。CPU 就算正卡在 panic 里也没关系：
            // 那段复位是 USB Serial/JTAG 外设自己处理的（实测有效）。
            let t = std::time::Instant::now();
            let re = rom.connect_with(boot.usb_serial_jtag)?;
            rom.spi_attach(0)?;
            report.step(
                "reenter-download-mode",
                true,
                t.elapsed().as_millis() as u64,
            );
            report.set("readbackReenterDownloadMode", Value::bool(true));
            report.set(
                "readbackResetSteps",
                Value::List(re.into_iter().map(Value::str).collect()),
            );
            let t = std::time::Instant::now();
            let (mismatches, first) = rom.verify_image(offset, artifact)?;
            report.step("readback", true, t.elapsed().as_millis() as u64);
            report.set("readbackChecked", Value::bool(true));
            report.set("mismatches", Value::int(mismatches as i64));
            if let Some((bad, want, got)) = first {
                report.set(
                    "firstMismatch",
                    Value::str(format!("0x{bad:08X}: want {want:02X}, got {got:02X}")),
                );
                return Err(session::err(
                    ErrKind::OperationFailed,
                    "E9322",
                    &[("what", "flash")],
                    Some(format!(
                        "写进去的字节读回来对不上：{mismatches} 个字节不一致（首个 0x{bad:08X}：\
                         期望 {want:02X}，实际 {got:02X}）"
                    )),
                ));
            }
            report.set(
                "note",
                Value::str(
                    "flash 只擦写、不跳转：想让它跑起来就接着 `zl probe reset`（硬复位）。\
                     走内置 USB Serial/JTAG 时硬复位只触发核复位、不会重新采样 boot 拉脚\
                     （esptool 文档的 \"Leaving Download Mode in USB-Serial/JTAG Mode\"）——\
                     若仍停在下载模式，按一下板上的 RST/EN 键或重新插拔。",
                ),
            );
        }
        "verify" => {
            if artifact.is_empty() {
                return Err(session::err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some("verify：缺产物".to_string()),
                ));
            }
            let t = std::time::Instant::now();
            let (mismatches, first) = rom.verify_image(offset, artifact)?;
            report.step("verify-readback", true, t.elapsed().as_millis() as u64);
            report.set("mismatches", Value::int(mismatches as i64));
            if let Some((bad, want, got)) = first {
                report.set(
                    "firstMismatch",
                    Value::str(format!("0x{bad:08X}: want {want:02X}, got {got:02X}")),
                );
                return Err(session::err(
                    ErrKind::OperationFailed,
                    "E9322",
                    &[("what", "verify")],
                    Some(format!(
                        "读回有 {mismatches} 个字节与产物不一致（首个 0x{bad:08X}：期望 {want:02X}，\
                         实际 {got:02X}）"
                    )),
                ));
            }
        }
        "read" => {
            // 只读：`READ_FLASH_SLOW 0x0E`（esptool `read_flash` 的同一套帧，每块 ≤64 字节）。
            // 为什么要它：换分区表之前把 0x8000 那 0x1000 字节 dump 出来 —— **先备份再动手**。
            let Some((addr, len)) = read_span else {
                return Err(session::diag_usage(
                    "ESP ROM 引导的 `read` 需要 `--addr` 与 `--len`",
                    None,
                ));
            };
            let t = std::time::Instant::now();
            let bytes = rom.read_flash(addr, len as usize)?;
            report.step("read-flash", true, t.elapsed().as_millis() as u64);
            report.set("addr", Value::str(format!("0x{addr:08X}")));
            report.set("len", Value::int(i64::from(len)));
            report.set("bytes", Value::str(hex_for_tests(&bytes)));
            report.set(
                "readCommand",
                Value::str(
                    "READ_FLASH_SLOW 0x0E（loader.py:230；每块 ≤64 字节，应答总是 64 字节缓冲）",
                ),
            );
        }
        "reset" => {
            // "复位并运行" = **让 ROM 去执行 Flash 里的用户代码**：esptool 的 `run` 就是
            // 「空的 flash 会话 + FLASH_END」（`cmds.py:735` 的 `flash_begin(0, 0)`）。
            // 实测本机 ESP32-C3：`FLASH_END` 参数 1 = 跑用户代码、0 = 留在下载模式。
            let t = std::time::Instant::now();
            let arg = rom.run_user_code()?;
            report.step("run-user-code", true, t.elapsed().as_millis() as u64);
            report.set("reset", Value::str("run"));
            report.set("runUserCodeArg", Value::int(i64::from(arg)));
            // 再补一次 RTS 硬复位（esptool 收尾也这么做）：万一芯片仍在下载模式，
            // 这一下让它重新采样 boot 拉脚、去跑 Flash 里的应用。
            let t = std::time::Instant::now();
            let steps = crate::hard_reset(rom.transport())?;
            report.step("hard-reset", true, t.elapsed().as_millis() as u64);
            report.set(
                "resetSteps",
                Value::List(steps.into_iter().map(Value::str).collect()),
            );
            report.set(
                "note",
                Value::str(
                    "reset = 让 ROM 执行 Flash 里的用户代码（FLASH_BEGIN 0x02 size=0 + FLASH_END 0x04 \
                     参数 1，实测=跑用户代码；esptool 的 run 是同一套帧），再补一次 RTS 硬复位 \
                     （reset.py:133-152）。走内置 USB Serial/JTAG 时硬复位只触发核复位、\
                     不会重新采样 boot 拉脚（esptool 文档）⇒ 若芯片仍停在下载模式，\
                     按一下板上的 RST/EN 键或重新插拔即可。",
                ),
            );
        }
        other => {
            return Err(session::err(
                ErrKind::CapabilityNotSupported,
                "E9308",
                &[("capability", other)],
                Some(format!("ESP ROM 串口引导后端没有 `{other}` 这个动作")),
            ));
        }
    }
    Ok(())
}

/// `--dry-run` 的计划措辞：**把每一步线上动作说出来**（它不经命令行）。
/// 复位序列的**名字**（报告字段 `resetSequence` 用）：与 [`Rom::connect_with`] 的判据同一个。
///
/// 为什么要一个函数：这两个字符串以前写死成 USB-JTAG 那一套，于是外置 USB-TTL（CH343）
/// 的板子在报告里**显示错了复位序列** —— 报告说的事必须与真正做过的事一致。
fn reset_sequence_name(boot: &zl_pkg::ChipBootEsp) -> &'static str {
    if boot.usb_serial_jtag {
        "USBJTAGSerialReset（reset.py:110-131，芯片内置 USB Serial/JTAG）"
    } else {
        "ClassicReset（reset.py:86-99，外置 USB-TTL：CH343/CP210x/FTDI）"
    }
}

fn esp_rom_plan(
    cap_name: &str,
    boot: &zl_pkg::ChipBootEsp,
    port: &str,
    baud: u32,
    base: u32,
    span: u64,
    prefix: usize,
) -> String {
    // 头部**不再写死芯片型号/口子类型**：这里说的是"哪个口 + 哪一套复位序列"，
    // 具体是哪颗芯片由芯片包的 `[boot.esp-rom]` 决定（C3 是内置 USB-JTAG，C6 的板子是 CH343）。
    let head = format!(
        "serial-bootloader（esp-rom，{}）在 {port} @ {baud} 8N1",
        reset_sequence_name(boot)
    );
    let enter = "SYNC 08 → READ_REG 0A @0x40001000 认魔数 \
                 → GET_SECURITY_INFO 14 认 chip_id → （USB-JTAG-Serial 时）WRITE_REG 09 关看门狗 \
                 → SPI_ATTACH 0D（ROM 不会自己使能 Flash，__init__.py:885-890）";
    match cap_name {
        "flash" => format!(
            "{head}：{enter} → FLASH_BEGIN 02（擦 {span} B @ 0x{base:08X}，4096 对齐前缀 {prefix} B）\
             → FLASH_DATA 03 ×{blocks}（每块 0x400，末块补 0xFF）→ FLASH_END 04（**不跳转**）\
             → READ_FLASH_SLOW 0E 读回 {span} B 逐字节对账",
            blocks = span.div_ceil(u64::from(crate::FLASH_WRITE_SIZE))
        ),
        "verify" => {
            format!("{head}：{enter} → READ_FLASH_SLOW 0E 读回 {span} B @ 0x{base:08X} 逐字节比对")
        }
        "reset" => format!("{head}：硬复位（RTS 脉冲，reset.py:133-152）—— 不读不写 Flash"),
        other => format!("{head}：{other}"),
    }
}

/// 把这一会话的**每一帧字节**写进报告（`result.frames` / `sentBytes` / `receivedBytes` /
/// `rawResponse`）—— 与 STM32 那条线同一份措辞，长帧由 [`zl_probe_core::serial_bootloader::Frame`]
/// 的 `summary` 显式截断。
#[allow(clippy::too_many_arguments)]
fn esp_rom_frames(
    report: &mut Report,
    rom: &crate::Rom<serial_bootloader::SerialTransport>,
    port: &str,
    baud: u32,
    boot: &zl_pkg::ChipBootEsp,
    board: &zl_pkg::BoardFlash,
    artifact_len: usize,
) {
    report.set("protocol", Value::str("esp-rom"));
    report.set("port", Value::str(port));
    report.set("baud", Value::int(baud as i64));
    report.set("frame", Value::str("8N1"));
    report.set("resetSequence", Value::str(reset_sequence_name(boot)));
    report.set(
        "appOffset",
        Value::str(format!("0x{:08X}", boot.app_offset)),
    );
    report.set("flashLen", Value::int(board.len as i64));
    report.set("artifactBytes", Value::int(artifact_len as i64));
    report.set(
        "frames",
        Value::List(rom.frame_summaries().into_iter().map(Value::str).collect()),
    );
    report.set("sentBytes", Value::int(rom.sent().len() as i64));
    report.set("receivedBytes", Value::int(rom.received().len() as i64));
    // **原始响应字节**：允许离线复核（"协议真的通"这件事不必只靠一句结论）
    report.set("rawResponse", Value::str(rom.received_hex()));
    if let Some(u) = rom.uart_no() {
        report.set("uartNo", Value::int(i64::from(u)));
    }
    report.set(
        "framesSource",
        Value::str(
            "espressif/esptool v4.8.1（入库副本见 packages/probe/zhul/esp32c3-serial/vendor/）",
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    use zl_probe_core::serial_bootloader::DEFAULT_BAUD;

    #[test]
    fn baud_defaults_are_the_same_number() {
        assert_eq!(ROM_BAUD, DEFAULT_BAUD);
    }

    /// **SLIP 逐字节固定向量**：含 `0xC0` / `0xDB` 的载荷必须按 `loader.py:416-417` 的规则转义，
    /// 解码回来逐字节相同；非法的转义要**点名**（不吞）。
    #[test]
    fn slip_escaping_is_byte_for_byte_like_esptool() {
        let payload = [0xC0u8, 0xDB, 0x00, 0xFF, 0xDB, 0xC0];
        // 先把 DB 变 DB DD，再把 C0 变 DB DC（顺序反了就会多转一次）
        assert_eq!(
            slip_escape(&payload),
            vec![0xDB, 0xDC, 0xDB, 0xDD, 0x00, 0xFF, 0xDB, 0xDD, 0xDB, 0xDC]
        );
        let wire = slip_encode(&payload);
        assert_eq!(wire[0], 0xC0);
        assert_eq!(*wire.last().unwrap(), 0xC0);
        assert_eq!(&wire[1..wire.len() - 1], &slip_escape(&payload)[..]);
        assert_eq!(slip_decode(&wire[1..wire.len() - 1]).unwrap(), payload);
        // 非法转义 / 未转义的定界符 / 悬空转义，三条都要点名
        assert!(slip_decode(&[0xDB, 0x01]).is_err());
        assert!(slip_decode(&[0xC0]).is_err());
        assert!(slip_decode(&[0xDB]).is_err());
        // 一个不含特殊字节的载荷：原样（只有首尾定界符）
        assert_eq!(slip_encode(&[0x01, 0x02]), vec![0xC0, 0x01, 0x02, 0xC0]);
    }

    /// **命令帧逐字节**：`<BBHI>` `00 op len chk` ＋ data（`loader.py:481`）。
    /// 这里的向量是手算的（不是从实现里抄的）：`SYNC` 的载荷 `07 07 12 20` + `0x55`×32 = 36 字节。
    #[test]
    fn command_frames_match_the_documented_layout() {
        let sync = command_frame(OP_SYNC, &sync_payload(), 0);
        assert_eq!(sync.len(), 8 + 36);
        assert_eq!(
            &sync[..8],
            &[0x00, 0x08, 0x24, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&sync[8..12], &[0x07, 0x07, 0x12, 0x20]);
        assert!(sync[12..].iter().all(|b| *b == 0x55));
        // SLIP 之后：0xC0 定界，`0x00 08 24 00` 紧跟其后
        let wire = slip_encode(&sync);
        assert_eq!(&wire[..5], &[0xC0, 0x00, 0x08, 0x24, 0x00]);

        // FLASH_BEGIN：erase_size / num_blocks / 0x400 / offset ＋（C3 支持加密烧写 ⇒ 多 4 字节 0）
        let mut params = Vec::new();
        params.extend_from_slice(&0x800u32.to_le_bytes());
        params.extend_from_slice(&2u32.to_le_bytes());
        params.extend_from_slice(&FLASH_WRITE_SIZE.to_le_bytes());
        params.extend_from_slice(&0x10000u32.to_le_bytes());
        params.extend_from_slice(&0u32.to_le_bytes());
        let begin = command_frame(OP_FLASH_BEGIN, &params, 0);
        assert_eq!(
            &begin[..8],
            &[0x00, 0x02, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00]
        );
        assert_eq!(&begin[8..12], &[0x00, 0x08, 0x00, 0x00]); // erase_size = 2048
        assert_eq!(&begin[12..16], &[0x02, 0x00, 0x00, 0x00]); // num_blocks = 2
        assert_eq!(&begin[16..20], &[0x00, 0x04, 0x00, 0x00]); // 0x400
        assert_eq!(&begin[20..24], &[0x00, 0x00, 0x01, 0x00]); // offset = 0x10000
        assert_eq!(&begin[24..28], &[0x00, 0x00, 0x00, 0x00]); // 加密档占位

        // FLASH_DATA 的校验和 = 初值 0xEF 逐字节 XOR
        let data = [0x01u8, 0x02, 0xC0, 0xDB];
        assert_eq!(checksum(&data), 0xEF ^ 0x01 ^ 0x02 ^ 0xC0 ^ 0xDB);
        assert_eq!(checksum(&[]), CHECKSUM_MAGIC);
    }

    /// `prepare_write` 的三条规则（4 字节补齐 / 4096 对齐前缀 / 块数）都有出处。
    #[test]
    fn prepare_write_pads_and_aligns_like_esptool() {
        let (base, payload, padded4, prefix) = prepare_write(0x10000, &[0xAA; 6]);
        assert_eq!(base, 0x10000);
        assert_eq!(prefix, 0);
        assert_eq!(padded4, 8);
        assert_eq!(&payload[..6], &[0xAA; 6]);
        assert_eq!(&payload[6..], &[0xFF, 0xFF]);
        // 非 4096 对齐：地址向下对齐 + 前面补 0xFF（cmds.py:587-591）
        let (base, payload, _, prefix) = prepare_write(0x10002, &[0xBB; 4]);
        assert_eq!(base, 0x10000);
        assert_eq!(prefix, 2);
        assert_eq!(payload, vec![0xFF, 0xFF, 0xBB, 0xBB, 0xBB, 0xBB]);
    }

    /// ESP 应用镜像的 `chip_id` 在偏移 12（`zl_link::image` 的扩展头布局）。
    #[test]
    fn image_chip_id_reads_the_extended_header() {
        let mut img = vec![0u8; 24];
        img[0] = zl_esp_image::image::ESP_IMAGE_MAGIC;
        img[12..14].copy_from_slice(&5u16.to_le_bytes());
        assert_eq!(image_chip_id(&img), Some(5));
        assert_eq!(image_chip_id(&[0x00; 24]), None);
        assert_eq!(image_chip_id(&[0xE9; 8]), None);
    }

    // ── 假串口：不碰真硬件 ──────────────────────────────────────────────

    /// 脚本化串口：读的是预先塞进去的字节流（读光了就是超时），写与 DTR/RTS 都记账。
    struct FakeEsp {
        stream: VecDeque<u8>,
        sent: Vec<u8>,
        lines: Vec<(bool, bool)>,
        flushed: usize,
    }

    impl FakeEsp {
        fn new(stream: &[u8]) -> FakeEsp {
            FakeEsp {
                stream: stream.iter().copied().collect(),
                sent: Vec::new(),
                lines: Vec::new(),
                flushed: 0,
            }
        }
    }

    impl Transport for FakeEsp {
        fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
            self.sent.extend_from_slice(bytes);
            Ok(())
        }

        fn read_exact(&mut self, buf: &mut [u8], _t: Duration) -> Result<(), TransportError> {
            let mut got = 0usize;
            while got < buf.len() {
                match self.stream.pop_front() {
                    Some(b) => {
                        buf[got] = b;
                        got += 1;
                    }
                    None => break,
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

    impl EspTransport for FakeEsp {
        fn set_dtr(&mut self, level: bool) -> Result<(), String> {
            let rts = self.lines.last().map(|l| l.1).unwrap_or(false);
            self.lines.push((level, rts));
            Ok(())
        }

        fn set_rts(&mut self, level: bool) -> Result<(), String> {
            let dtr = self.lines.last().map(|l| l.0).unwrap_or(false);
            self.lines.push((dtr, level));
            Ok(())
        }

        fn flush_input(&mut self) -> Result<(), String> {
            self.flushed += 1;
            Ok(())
        }

        fn sleep(&mut self, _d: Duration) {}
    }

    /// 一个应答包：`resp=1`、`op`、`len`(头部之后的数据长度)、`val`，再跟 data（含 2 字节状态字）。
    fn reply(op: u8, val: u32, payload: &[u8]) -> Vec<u8> {
        let mut data = payload.to_vec();
        data.extend_from_slice(&[0x00, 0x00]); // 状态字 = 成功
        let mut pkt = vec![0x01, op];
        pkt.extend_from_slice(&(data.len() as u16).to_le_bytes());
        pkt.extend_from_slice(&val.to_le_bytes());
        pkt.extend_from_slice(&data);
        slip_encode(&pkt)
    }

    /// **进不了下载模式 ⇒ 点名 `E9322` + `reason = download-mode`**，而且**不卡死**
    /// （有界重试：7 轮复位 × 5 次 SYNC；假串口的 sleep 是空操作）。
    #[test]
    fn connect_without_a_chip_names_download_mode() {
        let mut rom = Rom::new(FakeEsp::new(&[]));
        let t0 = std::time::Instant::now();
        let e = rom.connect().expect_err("空串口不可能连上");
        // **不卡死**：有界重试跑完必须远小于任何"等硬件"的量级（这里给 2 s 的宽松上限）
        assert!(
            t0.elapsed() < Duration::from_secs(2),
            "有界重试跑了 {:?}，太久了（说明某处没有上限）",
            t0.elapsed()
        );
        assert_eq!(e.code, "E9322");
        assert_eq!(
            e.detail.get("reason").map(|v| v.to_json()),
            Some(zl_json::Json::Str("download-mode".to_string()))
        );
        // 可操作的手动步骤在 note 里（`E9322` 的 message 来自码表，note 才是本次的细节）
        let notes = e.notes.join("\n");
        assert!(
            notes.contains("BOOT"),
            "提示要给出可操作的手动步骤：{notes}"
        );
        assert!(notes.contains("RST"), "提示要给出可操作的手动步骤：{notes}");
        // 重试次数是**有界的**：正好 7 轮 × 5 次 SYNC = 35 条 sync 命令
        let syncs = rom.frames().iter().filter(|f| f.name == "sync").count();
        assert_eq!(syncs, CONNECT_ATTEMPTS * SYNC_ATTEMPTS, "syncs={syncs}");
        // 复位序列真的按过控制线（每轮 6 次控制线设置）
        assert!(rom.transport().lines.len() >= CONNECT_ATTEMPTS * 6);
        // 发出去的字节里有 SLIP 定界与 SYNC 的命令码
        assert!(rom.sent().starts_with(&[0xC0, 0x00, 0x08, 0x24, 0x00]));
    }

    /// **超时 ⇒ 点名 `E9322` + `reason = timeout`**（设备在下载模式里但这条命令没答）。
    #[test]
    fn a_silent_device_names_timeout_with_the_step() {
        let mut rom = Rom::new(FakeEsp::new(&[]));
        let e = rom.read_reg(0x4000_1000).expect_err("没有应答就是超时");
        assert_eq!(e.code, "E9322");
        assert_eq!(
            e.detail.get("reason").map(|v| v.to_json()),
            Some(zl_json::Json::Str("timeout".to_string()))
        );
        assert!(
            e.detail.contains_key("what"),
            "点名要带上断在哪一步：{:?}",
            e.detail
        );
    }

    /// `SYNC` 的应答被正确解析（`val` 来自头部），且 7 个 tail 包被读掉。
    #[test]
    fn sync_reads_the_response_and_the_seven_tail_packets() {
        let mut stream = reply(OP_SYNC, 1, &[]);
        for _ in 0..SYNC_TAIL {
            stream.extend(reply(OP_SYNC, 0, &[]));
        }
        let mut rom = Rom::new(FakeEsp::new(&stream));
        assert_eq!(rom.sync().unwrap(), 1);
        // 7 个 tail 各自一帧
        assert_eq!(rom.frames().len(), 1 + SYNC_TAIL);
    }

    /// `identify` 拿芯片魔数与 `GET_SECURITY_INFO` 的 chip_id：对不上就点名 `reason = chip-id`。
    #[test]
    fn identify_checks_magic_and_chip_id() {
        let mut sec = vec![0u8; 20];
        sec[12..16].copy_from_slice(&5u32.to_le_bytes());
        sec[16..20].copy_from_slice(&2u32.to_le_bytes());
        let mut stream = reply(OP_READ_REG, ESP32C3_MAGICS[0], &[]);
        stream.extend(reply(OP_GET_SECURITY_INFO, 0, &sec));
        stream.extend(reply(OP_READ_REG, UARTDEV_BUF_NO_USB_JTAG_SERIAL, &[]));
        let mut rom = Rom::new(FakeEsp::new(&stream));
        let id = rom.identify(5).unwrap();
        assert_eq!(id.magic, ESP32C3_MAGICS[0]);
        assert_eq!(id.chip_id, 5);
        assert!(id.usb_jtag_serial);

        // 魔数不认识 ⇒ chip-id
        let mut stream = reply(OP_READ_REG, 0xDEAD_BEEF, &[]);
        stream.extend(reply(OP_GET_SECURITY_INFO, 0, &sec));
        stream.extend(reply(OP_READ_REG, 0, &[]));
        let mut rom = Rom::new(FakeEsp::new(&stream));
        let e = rom.identify(5).expect_err("魔数不认识必须点名");
        assert_eq!(e.code, "E9322");
        assert_eq!(
            e.detail.get("reason").map(|v| v.to_json()),
            Some(zl_json::Json::Str("chip-id".to_string()))
        );

        // chip_id 不是 5 ⇒ 也点名 chip-id
        let mut sec2 = sec.clone();
        sec2[12..16].copy_from_slice(&9u32.to_le_bytes());
        let mut stream = reply(OP_READ_REG, ESP32C3_MAGICS[1], &[]);
        stream.extend(reply(OP_GET_SECURITY_INFO, 0, &sec2));
        stream.extend(reply(OP_READ_REG, 0, &[]));
        let mut rom = Rom::new(FakeEsp::new(&stream));
        let e = rom.identify(5).expect_err("chip_id 不对必须点名");
        assert_eq!(
            e.detail.get("reason").map(|v| v.to_json()),
            Some(zl_json::Json::Str("chip-id".to_string()))
        );
    }

    /// 写块命令的字节序列（含 SLIP 转义）与读回路径：假串口下也能逐字节断言。
    #[test]
    fn flash_block_bytes_carry_checksum_and_escaped_data() {
        let mut rom = Rom::new(FakeEsp::new(&reply(OP_FLASH_DATA, 0, &[])));
        let block = vec![0xC0u8; 8];
        rom.flash_block(&block, 3).unwrap();
        let want = command_frame(
            OP_FLASH_DATA,
            &{
                let mut d = Vec::new();
                d.extend_from_slice(&8u32.to_le_bytes());
                d.extend_from_slice(&3u32.to_le_bytes());
                d.extend_from_slice(&0u32.to_le_bytes());
                d.extend_from_slice(&0u32.to_le_bytes());
                d.extend_from_slice(&block);
                d
            },
            checksum(&block),
        );
        assert_eq!(rom.sent(), &slip_encode(&want)[..]);
        // 数据里的 0xC0 必须以 DB DC 的形式上线（不许原样发出去，否则接收端会当成定界符）
        assert!(rom.sent().windows(2).any(|w| w == [0xDB, 0xDC]));
    }

    /// **外置 USB-TTL 的复位波形**（`reset.py:86-99` 的 `ClassicReset`）：DTR/RTS 的
    /// 电平序列必须逐拍对上 —— 这是 CH343/CP210x 这类板子**唯一**的进下载模式手段，
    /// 套成 USB-JTAG 那一套就是"SYNC 永远超时"（C6 真板上踩过）。
    #[test]
    fn classic_reset_follows_reset_py_waveform() {
        let mut link = FakeEsp::new(&[]);
        let steps = classic_reset(&mut link).unwrap();
        // 每次 `_setDTR/_setRTS` 之后的**稳态电平**（FakeEsp 记的是 (dtr, rts)）
        assert_eq!(
            link.lines,
            vec![
                (false, false), // DTR=0（IO0=HIGH）
                (false, true),  // RTS=1（EN=LOW，芯片在复位）
                (true, true),   // DTR=1（IO0=LOW）—— 复位期间把 BOOT 拉低
                (true, false),  // RTS=0（EN=HIGH，出复位）
                (false, false), // DTR=0（IO0=HIGH，结束）
            ]
        );
        // 两个 `time.sleep`：100 ms 与 50 ms（`reset.py:91` 与 `reset_delay` 缺省 0.05）
        assert_eq!(steps.len(), 7, "5 次控制线 + 2 次等待：{steps:?}");
        assert!(steps.iter().any(|s| s.contains("100 ms")), "{steps:?}");
        assert!(steps.iter().any(|s| s.contains("50 ms")), "{steps:?}");
    }

    /// **芯片识别用芯片包给的魔数表**（不是写死 C3 的那张）：C6 的 `0x2CE0806F` 通过了
    /// 同一条路径，而 C3 的魔数在 C6 的表里必须被拒（否则就是把 C3 的事实套到 C6 上）。
    #[test]
    fn identify_with_uses_the_chip_package_magic_table() {
        const C6_MAGIC: u32 = 0x2CE0_806F;
        let mut sec = vec![0u8; 20];
        sec[12..16].copy_from_slice(&13u32.to_le_bytes()); // chip_id = 13（C6）
        sec[16..20].copy_from_slice(&2u32.to_le_bytes()); // api_version
        let mut stream = reply(OP_READ_REG, C6_MAGIC, &[]);
        stream.extend(reply(OP_GET_SECURITY_INFO, 0, &sec));
        stream.extend(reply(OP_READ_REG, 0, &[]));
        let mut rom = Rom::new(FakeEsp::new(&stream));
        let id = rom.identify_with(&[C6_MAGIC], 13).unwrap();
        assert_eq!(id.magic, C6_MAGIC);
        assert_eq!(id.chip_id, 13);
        // UARTDEV_BUF_NO = 0 ⇒ 不是内置 USB Serial/JTAG（CH343 那条线）
        assert!(!id.usb_jtag_serial);

        // 同一颗芯片，换成 C3 的魔数表 ⇒ 点名 chip-id，不继续
        let mut stream = reply(OP_READ_REG, C6_MAGIC, &[]);
        stream.extend(reply(OP_GET_SECURITY_INFO, 0, &sec));
        stream.extend(reply(OP_READ_REG, 0, &[]));
        let mut rom = Rom::new(FakeEsp::new(&stream));
        let e = rom
            .identify_with(&ESP32C3_MAGICS, 13)
            .expect_err("C6 的魔数不在 C3 的表里");
        assert_eq!(e.code, "E9322");
        assert_eq!(
            e.detail.get("reason").map(|v| v.to_json()),
            Some(zl_json::Json::Str("chip-id".to_string()))
        );
    }

    /// 芯片包 + 板级 Flash 容量 → [`partition_table_plan`] 的全部输入（测试里只有这一处拼）。
    fn c6_facts() -> (ChipInfo, zl_pkg::ChipBootEsp) {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packages/chip/espressif/esp32c6");
        let chip = zl_pkg::load_chip(&dir).expect("芯片包读不出来");
        let boot = chip
            .boot_esp
            .clone()
            .expect("C6 芯片包必须有 [boot.esp-rom]");
        let info = ChipInfo {
            origin: chip.flash.0,
            len: chip.flash.1,
            name: chip.name.clone(),
            cpu: (!chip.cpu.is_empty()).then(|| chip.cpu.clone()),
            boot: chip.boot.clone(),
            boot_esp: chip.boot_esp.clone(),
            boot_idf: chip.boot_idf.clone(),
            boot_isp: chip.boot_isp.clone(),
            boot_stk500: chip.boot_stk500.clone(),
            boot_stc_isp: chip.boot_stc_isp.clone(),
        };
        (info, boot)
    }

    /// C6 的自定义分区表：**与 IDF 官方 `gen_esp32part.py` 逐字节相同**。
    ///
    /// 夹具的来历（可复现，命令与文件都在本轮报告里）：把 `chip.toml` 的
    /// `[boot.idf.partition.*]` 写成等价 CSV（`nvs,data,nvs,0x9000,0x6000` /
    /// `phy_init,data,phy,0xF000,0x1000` / `factory,app,factory,0x10000,0x1D0000` /
    /// `zb_fct,data,fat,0x1E0000,0x10000` / `zb_storage,data,fat,0x1F0000,0x10000`），
    /// 用**入库的官方工具**（`packages/chip/espressif/esp32c3/vendor/gen_esp32part.py`，
    /// Apache-2.0）跑一遍，得到 3072 B：
    ///
    /// ```text
    /// a5fa25612a65ce758b425ed82e102662fc806af6164a4ac7fd2c71048479d23b  pt-c6.bin
    /// ```
    ///
    /// **2026-10-21 重打**：Zigbee（ZBOSS）要 `zb_fct`（出厂配置区）与 `zb_storage`
    /// （NVRAM）两条 data/fat 分区，`factory` 因此从 `0x1E0000` 收到 `0x1D0000`
    /// （五条首尾相接、顶到 2 MiB 边界；来历见 `chip.toml` 的 `[boot.idf]` 注释与
    /// `examples/zigbee-c6/README.md` §4.2/§4.3）。旧的四条夹具是
    /// `sha256-566038ef…` / `md5-1eda1419…`，本轮按**同一条命令**重打成下面这组数。
    ///
    /// 于是这条测试同时钉住两件事：① `pack_partition_table` 与官方工具同口径；
    /// ② **芯片包里的条目/偏移没被改**（改了这里立刻红）。
    #[test]
    fn c6_partition_table_is_byte_identical_to_gen_esp32part() {
        let (chip, boot) = c6_facts();
        let plan = partition_table_plan("auto", &chip, &boot, 1_037_840, 0x100_0000, None)
            .expect("C6 的分区表要打得出来");
        assert_eq!(plan.offset, 0x8000);
        assert_eq!(
            plan.bytes.len(),
            0xC00,
            "表 = 条目 + MD5 条目 + 0xFF 补到 0xC00"
        );
        assert_eq!(
            plan.sha256, "sha256-a5fa25612a65ce758b425ed82e102662fc806af6164a4ac7fd2c71048479d23b",
            "与 gen_esp32part.py 的输出不再逐字节相同"
        );
        assert_eq!(plan.md5, "7c1a66a82bef3904c7f0187f9e6b3905");
        assert_eq!(
            plan.entries,
            vec![
                "nvs data@0x00009000+0x6000".to_string(),
                "phy_init data@0x0000F000+0x1000".to_string(),
                "factory app@0x00010000+0x1D0000".to_string(),
                "zb_fct data@0x001E0000+0x10000".to_string(),
                "zb_storage data@0x001F0000+0x10000".to_string(),
            ]
        );
    }

    /// `--partition-table auto` **＋** `--partitions <csv>`：用自定义表（与 `zl build --partitions`
    /// 同一个解析器）。两条判据：① 自定义表真的被用上（条目/来路）；② app 偏移仍必须等于
    /// 芯片包的 `[boot.esp-rom] app_offset`（烧写偏移来自芯片包，自定义表只换数据分区布局）。
    #[test]
    fn auto_partition_table_can_come_from_a_custom_csv() {
        let (chip, boot) = c6_facts();
        let path = std::env::temp_dir().join(format!("zl-c6-pt-{}.csv", std::process::id()));
        std::fs::write(
            &path,
            "nvs_custom, data, nvs, 0x9000, 0x6000\n\
             phy_init,   data, phy, 0xF000, 0x1000\n\
             factory,    app,  factory, 0x10000, 0x1D0000\n",
        )
        .expect("写临时 CSV");
        let plan = partition_table_plan(
            "auto",
            &chip,
            &boot,
            1_037_840,
            0x100_0000,
            Some(path.to_str().unwrap()),
        )
        .expect("自定义 CSV 应当能打表");
        assert!(
            plan.source.contains("--partitions"),
            "来路要点名自定义 CSV：{}",
            plan.source
        );
        assert_eq!(plan.offset, 0x8000);
        assert_eq!(plan.bytes.len(), 0xC00);
        assert_eq!(plan.entries[0], "nvs_custom data@0x00009000+0x6000");

        // app 偏移与芯片包不一致 ⇒ 拒绝（E9303）：烧写偏移不会跟着自定义表走
        std::fs::write(
            &path,
            "nvs, data, nvs, 0x9000, 0x6000\nfactory, app, factory, 0x20000, 0x1D0000\n",
        )
        .expect("写第二份 CSV");
        let e = partition_table_plan(
            "auto",
            &chip,
            &boot,
            1_037_840,
            0x100_0000,
            Some(path.to_str().unwrap()),
        )
        .expect_err("app 偏移不在芯片包 app_offset 上必须拒绝");
        assert_eq!(e.code, "E9303");
        assert!(
            e.notes.iter().any(|n| n.contains("app_offset")),
            "notes = {:?}",
            e.notes
        );
        let _ = std::fs::remove_file(&path);
    }

    /// 产物装不下 app 分区 ⇒ **动手之前**就点名拒绝（`E9304`），不浪费一次擦写。
    ///
    /// 这正是本轮要消灭的那个坑：出厂 `factory` 只有 1 MiB，而带蓝牙的镜像已经 1037840 B。
    /// 现在 `factory` 是 `0x1D0000`（= 2 MiB 边界减去 `zb_fct` 与 `zb_storage` 两块 64 KiB，
    /// 见 `chip.toml` 的 `[boot.idf]` 注释），所以这条测试钉的是这个数。
    #[test]
    fn partition_table_refuses_an_image_that_does_not_fit() {
        let (chip, boot) = c6_facts();
        // 0x1D0000 的 factory 装不下 2.5 MB 的产物
        let e = partition_table_plan("auto", &chip, &boot, 0x28_0000, 0x100_0000, None)
            .expect_err("2.5 MB 装不进 0x1D0000 的 app 分区");
        assert_eq!(e.code, "E9304");
        assert!(
            e.notes.iter().any(|n| n.contains("装不下")),
            "notes = {:?}",
            e.notes
        );
        assert_eq!(
            e.detail.get("partitionSize").map(|v| v.to_text()),
            Some("0x001D0000".to_string())
        );
    }

    /// 给出的表文件：**独立解析**（魔数/MD5/结束标记），且 app 条目必须与
    /// `[boot.esp-rom] app_offset` 同一个数 —— 不一致就拒绝（否则烧完引导去别处找应用）。
    #[test]
    fn partition_table_file_mode_parses_and_cross_checks_the_app_offset() {
        let (chip, boot) = c6_facts();
        // ① 正常：把 `auto` 打出来的字节落成文件，再按文件路径读回来 —— 两条入口同一份结果
        let auto = partition_table_plan("auto", &chip, &boot, 0, 0x100_0000, None).unwrap();
        let path = std::env::temp_dir().join("zl-c6-pt-test.bin");
        std::fs::write(&path, &auto.bytes).unwrap();
        let from_file =
            partition_table_plan(path.to_str().unwrap(), &chip, &boot, 0, 0x100_0000, None)
                .unwrap();
        assert_eq!(from_file.bytes, auto.bytes);
        assert_eq!(from_file.md5, auto.md5);

        // ② app 偏移 0x20000（不是 0x10000）⇒ 点名拒绝
        use zl_esp_image::boot_chain::{Partition, PartitionRules, pack_partition_table};
        let rules = PartitionRules {
            app_align: 0x10000,
            data_align: 0x1000,
        };
        let bad = pack_partition_table(
            &[
                Partition::new("nvs", "data", 0x02, 0x9000, 0x6000),
                Partition::new("phy_init", "data", 0x01, 0xF000, 0x1000),
                Partition::new("factory", "app", 0x00, 0x20000, 0x1F0000),
            ],
            &rules,
        )
        .unwrap();
        let bad_path = std::env::temp_dir().join("zl-c6-pt-test-bad.bin");
        std::fs::write(&bad_path, &bad).unwrap();
        let e = partition_table_plan(
            bad_path.to_str().unwrap(),
            &chip,
            &boot,
            0,
            0x100_0000,
            None,
        )
        .expect_err("app 偏移与 [boot.esp-rom] 不一致要拒绝");
        assert_eq!(e.code, "E9303");
        assert_eq!(
            e.detail.get("got").map(|v| v.to_text()),
            Some("\"app @ 0x00020000\"".to_string())
        );

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&bad_path);
    }
}
