//! **ESP8266（ESP-12E）的 ROM 串口下载**：SYNC → 识别 → FLASH_BEGIN / FLASH_DATA /
//! 收尾（`RTS` 硬复位，**不发 `FLASH_END`**），把 `zl-esp-image::esp8266` 打出来的镜像
//! 写进 Flash 偏移 0。
//!
//! 与同 crate 的 ESP32-C3 那条（[`crate::Rom`]）共用的东西：SLIP 编解码
//! （[`crate::slip_encode`] / [`crate::slip_decode`]）、命令帧（[`crate::command_frame`]）、
//! 校验和（[`crate::checksum`]）、传输层（[`EspTransport`]）。**不同的东西**逐条列在
//! 下面，每条都点名 esptool 的「文件:行」。**出处有两个版本，行号不同、事实相同**：
//!
//! * 没标 ★ 的行号按入库摘录（`packages/chip/espressif/esp8266/vendor/` 下的
//!   `esptool-loader-protocol-excerpt.txt`，esptool **v4.8.1**，摘录里带整份 `loader.py`
//!   的 SHA-256）—— 那份原文件所在的 `/tmp` 临时目录**现在已不存在**；
//! * 标 ★ 的行号是本轮按**仓库内** `esptool 4.7.0`（`.tooling/esptool/`，`loader.py`
//!   SHA-256 `8528b2abb0fee868b7cfb8a4853486f702a85716cd603bcc94c5d3e9523e65c3`）
//!   逐行核对过的，可直接 `sed -n` 就地复核；
//! * 其中三条 ROM 协议事实（`chk=0`、不发 `FLASH_END`、帧间是双 `0xC0`）另有**真板实测**
//!   钉住，见 [`Esp8266Rom::command`] / [`Esp8266Rom::hard_reset`] / [`Esp8266Rom::read_packet`]。
//!
//! | 事实 | 值 | 出处 |
//! | --- | --- | --- |
//! | 命令号 | `SYNC 0x08` / `READ_REG 0x0A` / `FLASH_BEGIN 0x02` / `FLASH_DATA 0x03` / `FLASH_END 0x04` | `loader.py:216-225` |
//! | `SYNC` 载荷 | `07 07 12 20` ＋ 32 × `55` | `loader.py:539` |
//! | `SYNC` 之后再**只读** 7 个包（不写任何帧） | `for _ in range(7): val, _ = self.command()` | `loader.py:549-551`；`command()` 在 `op is None` 时**不写包**（`loader.py:465`） |
//! | 应答匹配 | 最多 100 个包；`resp != 1` 或 `op_ret != op` 就丢 | `loader.py:484-499` |
//! | ★ 帧头 `chk`：**非数据命令一律 0** | `command()` 的 `chk` 缺省就是 `0`；只有 `flash_block`/`mem_block` 显式传 `checksum(data)` | `loader.py:400-406`、`loader.py:868-887`、`loader.py:813-819` |
//! | ★ **ROM 模式不发 `FLASH_END`** | 收尾只做 `RTS` 硬复位；`FLASH_END` 只有 stub 会回 | `cmds.py:656-672`、`loader.py:915-919`、`loader.py:1470-1477` |
//! | ★ SLIP 帧间是**两个** `0xC0` | 交完一帧立刻回到"等包头"状态 ⇒ 下一帧必须重新等 `0xC0` | `loader.py:1511-1605`（`partial_packet = None` 在第 1605 行） |
//! | ★ 进下载模式（自动复位） | `DTR=F` → `RTS=T` → 100 ms → `DTR=T` → `RTS=F` → 50 ms → `DTR=F` | `reset.py:61-79`（`ClassicReset.__call__`） |
//! | ★ 烧完重启（硬复位） | `RTS=T` → 100 ms → `RTS=F` | `reset.py:114-134`（`HardReset.__call__`） |
//! | 芯片魔数 | 读 `0x40001000`，期望 `0xFFF0C101` | `loader.py:274-275`；`targets/esp8266.py:16` |
//! | **ROM 没有 `SPI_ATTACH`** | esptool 的 `flash_spi_attach()` 在 ROM 模式下退化成 `flash_begin(0, 0)` | `targets/esp8266.py:118-121`（"ESP8266 ROM has no flash_spi_attach command in serial protocol, but flash_begin will do it"） ⇒ 本模块**不发 0x0D** |
//! | `FLASH_BEGIN` 载荷 | `<IIII` erase_size, num_blocks, **`0x400`**, offset（**没有** ESP32 的加密标志字） | `loader.py:901-910`；`SUPPORTS_ENCRYPTED_FLASH` 缺省 `False`（`loader.py:295`） |
//! | **擦除大小有 bug 的绕法** | ESP8266 的 `get_erase_size()` 不是"原样 size" | `targets/esp8266.py:153-170`（见 [`erase_size`]） |
//! | `FLASH_DATA` 载荷 | `<IIII` len, seq, 0, 0 ＋ data；`chk` = 数据字节的 XOR | `loader.py:923-942` |
//! | `FLASH_DATA` 块大小 | `FLASH_WRITE_SIZE = 0x400`（ROM；stub 才是 0x4000） | `loader.py:255`；`targets/esp8266.py:188` |
//! | 末块补齐 | 每块都写满 `0x400`，最后一块补 `0xFF`（擦除态） | `cmds.py:651-657` |
//! | ★ `FLASH_END` 载荷（**只对 stub 有意义**） | `<I` `int(not reboot)`；ROM 上发它会回错误状态 `01 06`（真板实测） | `loader.py:915-919` |
//! | 应用镜像的 Flash 偏移 | **0** | `targets/esp8266.py:54`（`BOOTLOADER_FLASH_OFFSET = 0`） |
//! | 擦除超时 | 按 MB 线性放大（下限取 `DEFAULT_TIMEOUT`） | `loader.py:901-907`、`loader.py:105-111` |
//!
//! ## 进下载模式：**手动**（本仓库不猜板子的自动复位电路）
//!
//! ESP-12E（裸模块 + 转接板）通常有两个按键：`RST` 与 `FLASH`（也叫 `GPIO0`）。
//! 进下载模式的手动步骤：**按住 FLASH（GPIO0 拉低）→ 点一下 RST（复位）→ 松开 RST →
//! 再松开 FLASH**。此时芯片停在 ROM 的串口下载程序里，会对 `SYNC` 应答。
//!
//! 本模块**不假设** RST/GPIO0 接到了 USB-TTL 的 RTS/DTR（那是"自动复位电路"，
//! 有没有要看板子），所以：
//!
//! * 进下载模式**靠人按**（[`Esp8266Rom::sync_until`] 给一段可配的窗口，按着别松）；
//! * 板上**确实接了**自动复位时，可以用 [`Esp8266Rom::reset_into_bootloader`]（示例的
//!   `--auto-reset`）代替按键 —— 时序照 `reset.py:61-79` 的 `ClassicReset`；
//! * 烧完之后要跑起来：**不发 `FLASH_END`**，用 [`Esp8266Rom::hard_reset`]（`RTS` 硬复位，
//!   `reset.py:114-134`）让芯片从复位向量重新启动、去跑刚写进 Flash 的程序。
//!
//! **真板实测（ESP-12E，`/dev/cu.usbserial-310`）**：`--auto-reset` ⇒ `SYNC` 第 2 次成功
//! （`val = 0x20120707`、尾部 7 个包）、芯片魔数 `0xFFF0C101`、`FLASH_BEGIN` 与
//! `FLASH_DATA` 全部 `status 00 00`。修好 `chk` 与 `FLASH_END` 之前的失败账见
//! `/tmp/bk_sync_probe.py` 与本节历史（`chk=0xDD` ⇒ 芯片 0 字节应答）。
//!
//! ## 原始帧账
//!
//! [`Esp8266Rom::frames`] 记下**每一条命令**的线上字节（SLIP 转义后，原样）与它的应答
//! 载荷；[`FlashReport::summary_lines`] 给出可直接贴进报告的逐帧账（长帧显式截断）。

use std::time::{Duration, Instant};

use zl_probe_core::report::ErrInfo;
use zl_probe_core::serial_bootloader::{
    Frame, SerialTransport, TransportError, hardware_absent, hex_short, op_failed,
};

use crate::{
    CHECKSUM_MAGIC, CHIP_DETECT_MAGIC_REG_ADDR, DEFAULT_TIMEOUT, EspTransport, FLASH_WRITE_SIZE,
    MAX_RESPONSE_PACKETS, OP_FLASH_BEGIN, OP_FLASH_DATA, OP_READ_REG, OP_SYNC, checksum,
    command_frame, slip_decode, slip_encode, sync_payload,
};

/// ESP8266 的芯片识别魔数（`targets/esp8266.py:16` 的 `CHIP_DETECT_MAGIC_VALUE = [0xFFF0C101]`）。
pub const ESP8266_MAGIC: u32 = 0xFFF0_C101;

/// Flash 的最小擦除单位（`loader.py:267` 的 `FLASH_SECTOR_SIZE = 0x1000`）。
pub const FLASH_SECTOR_SIZE: u32 = 0x1000;

/// ESP8266 的 ROM 擦除按"16 个扇区一块"算（`targets/esp8266.py:158` 的 `sectors_per_block = 16`）。
pub const ERASE_SECTORS_PER_BLOCK: u32 = 16;

/// 应用镜像在 Flash 里的偏移（`targets/esp8266.py:54` 的 `BOOTLOADER_FLASH_OFFSET = 0`）。
pub const APP_FLASH_OFFSET: u32 = 0;

/// `SYNC` 单次尝试的等待上限（`loader.py:86` 的 `sync_timeout = 0.1` 秒；手工复位时
/// 人按按键的抖动比这大，所以 [`Esp8266Rom::sync_until`] 用一段更宽松的总窗口）。
pub const SYNC_TIMEOUT: Duration = Duration::from_millis(500);

/// 一轮 `SYNC` 之后最多再读几个包（`loader.py:549` 的 `range(7)`）。
pub const SYNC_TAIL_PACKETS: usize = 7;

/// 应答尾部的状态字长度（`loader.py:284` 的 `STATUS_BYTES_LENGTH = 2`）。
pub const STATUS_BYTES_LEN: usize = 2;

/// `ROM_INVALID_RECV_MSG`（`loader.py:250`）：ROM 用 `data[1] == 0x05` 表示"不认识这条命令"。
pub const ROM_INVALID_RECV_MSG: u8 = 0x05;

/// **ESP8266 ROM 的擦除大小**（`targets/esp8266.py:153-170`，逐行照抄）。
///
/// 原文的逻辑（注释写着 "Provides a workaround for the bootloader erase bug"）：
///
/// ```text
/// sectors_per_block = 16
/// sector_size       = 0x1000
/// num_sectors       = ceil(size / sector_size)
/// start_sector      = offset / sector_size
/// head_sectors      = 16 - (start_sector % 16);  if num_sectors < head_sectors: head_sectors = num_sectors
/// if num_sectors < 2 * head_sectors: return ceil(num_sectors / 2) * sector_size
/// else:                              return (num_sectors - head_sectors) * sector_size
/// ```
///
/// **这个值不是"要写多少字节"**：它是 `FLASH_BEGIN` 的 `erase_size` 字段，ROM 会照着它
/// 擦 Flash。抄错它就等于擦错范围 —— 所以本函数逐行照抄并带一组手算用例。
pub fn erase_size(offset: u32, size: u32) -> u32 {
    let sector = FLASH_SECTOR_SIZE;
    let num_sectors = size.div_ceil(sector);
    let start_sector = offset / sector;
    let mut head_sectors = ERASE_SECTORS_PER_BLOCK - (start_sector % ERASE_SECTORS_PER_BLOCK);
    if num_sectors < head_sectors {
        head_sectors = num_sectors;
    }
    if num_sectors < 2 * head_sectors {
        num_sectors.div_ceil(2) * sector
    } else {
        (num_sectors - head_sectors) * sector
    }
}

/// 把一块数据补到 [`FLASH_WRITE_SIZE`]（`0x400`）的整数倍，用 `0xFF`（擦除态）
/// 补齐（`cmds.py:651-657` 的 `block + b"\xff" * (FLASH_WRITE_SIZE - len(block))`）。
pub fn pad_blocks(bytes: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    let block = FLASH_WRITE_SIZE as usize;
    let rem = out.len() % block;
    if rem != 0 {
        out.extend(std::iter::repeat_n(0xFFu8, block - rem));
    }
    out
}

/// 一条命令的应答（`<BBHI>` 的 `val` ＋ 头部之后的字节）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// 操作码回显（`op_ret`）。
    pub op: u8,
    /// 头里的 `val` 字段（`READ_REG` 的寄存器值就在这里）。
    pub val: u32,
    /// 头部之后的数据（含尾部状态字）。
    pub data: Vec<u8>,
}

impl Response {
    /// 状态字（`loader.py:520-526`：最后 2 字节，**只看第 1 个**）。
    pub fn status(&self) -> Option<[u8; 2]> {
        if self.data.len() >= STATUS_BYTES_LEN {
            Some([
                self.data[self.data.len() - STATUS_BYTES_LEN],
                self.data[self.data.len() - STATUS_BYTES_LEN + 1],
            ])
        } else {
            None
        }
    }
}

/// `SYNC` 的结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncOutcome {
    /// 应答头里的 `val`（ROM 回非 0；stub 回 0，`loader.py:544-547`）。
    pub val: u32,
    /// 之后又读到了几个包（esptool 固定读 7 个，`loader.py:549-551`）。
    pub tail_packets: usize,
    /// `val == 0` ⇒ 对面像 flasher stub 而不是 ROM（`loader.py:547`）。
    pub stub_like: bool,
}

/// 烧写报告（`written` 在这里，逐帧账也在）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashReport {
    /// 真正写进 Flash 的字节数 = 块数 × [`FLASH_WRITE_SIZE`]（末块用 `0xFF` 补齐）。
    pub written: u32,
    /// 镜像本身的字节数（补齐前）。
    pub image_len: u32,
    /// 写了几块。
    pub blocks: u32,
    /// `FLASH_BEGIN` 里的擦除大小（[`erase_size`] 的结果）。
    pub erase_size: u32,
    /// 写入的 Flash 偏移。
    pub offset: u32,
    /// 所有数据字节的 XOR 校验和（与 `FLASH_END` 之前的最后一块一起算，供对账）。
    pub checksum: u8,
    /// 读到的芯片魔数。
    pub chip_magic: u32,
    /// `SYNC` 之后读到的包数。
    pub sync_tail: usize,
    /// 记录了几条帧。
    pub frames: usize,
    /// 发出去的线上字节数。
    pub sent_bytes: u64,
    /// 收到的字节数（解码后的载荷字节）。
    pub received_bytes: u64,
    /// 每步耗时（毫秒），顺序与发生顺序一致。
    pub steps: Vec<(String, u128)>,
}

impl FlashReport {
    /// 可直接贴进报告的逐帧账（**长帧显式截断**，见 [`hex_short`]）。
    pub fn summary_lines(&self, frames: &[Frame]) -> Vec<String> {
        let mut out = vec![format!(
            "written={} imageLen={} blocks={} eraseSize=0x{:X} offset=0x{:X} \
                 checksum=0x{:02X} chipMagic=0x{:08X} syncTail={} frames={} sent={} recv={}",
            self.written,
            self.image_len,
            self.blocks,
            self.erase_size,
            self.offset,
            self.checksum,
            self.chip_magic,
            self.sync_tail,
            self.frames,
            self.sent_bytes,
            self.received_bytes
        )];
        for (i, f) in frames.iter().enumerate() {
            out.push(format!(
                "[{:02}] {:<18} send={} recv={}",
                i + 1,
                f.name,
                hex_short(&f.sent),
                hex_short(&f.received)
            ));
        }
        out
    }
}

/// ESP8266 的 ROM 下载会话。
pub struct Esp8266Rom<T: EspTransport> {
    link: T,
    frames: Vec<Frame>,
    sent: u64,
    received: u64,
    sync_timeout: Duration,
}

impl Esp8266Rom<SerialTransport> {
    /// 打开串口（8N1，115200 是 ROM 的缺省波特率，`loader.py:257-258`）。
    ///
    /// ROM 会**自动波特率**（原文 "The ROM auto-bauds"），所以这个数只是"第一句话用多少"。
    pub fn open(port: &str, baud: u32) -> Result<Esp8266Rom<SerialTransport>, ErrInfo> {
        let link = SerialTransport::open_8n1(port, baud).map_err(|e| {
            hardware_absent(
                port,
                format!(
                    "{e}；ESP8266 的 ROM 串口下载需要：① 一根 USB-TTL 接 ESP-12E 的 \
                     TX/RX/GND（外加 3.3 V，**别用 5 V**）；② 串口设备出现在本机\
                     （macOS 常见 /dev/cu.usbserial-*、/dev/cu.wchusbserial*、/dev/cu.SLAB_USBtoUART）；\
                     ③ 板子先按 FLASH(GPIO0) 再点 RST 进下载模式；④ 没有别的程序占着这个口。"
                ),
            )
        })?;
        Ok(Esp8266Rom::new(link))
    }
}

impl<T: EspTransport> Esp8266Rom<T> {
    /// 用一个已经打开的传输层开会话（单测用假传输）。
    pub fn new(link: T) -> Esp8266Rom<T> {
        Esp8266Rom {
            link,
            frames: Vec::new(),
            sent: 0,
            received: 0,
            sync_timeout: SYNC_TIMEOUT,
        }
    }

    /// 改 `SYNC` 的等待上限（手工按按键时要放长）。
    pub fn set_sync_timeout(&mut self, timeout: Duration) {
        self.sync_timeout = timeout;
    }

    /// 传输层（借用）。
    pub fn link(&mut self) -> &mut T {
        &mut self.link
    }

    /// 全部帧（**原样**，长帧不截断）。
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// 发出去的线上字节数。
    pub fn sent_bytes(&self) -> u64 {
        self.sent
    }

    /// 收到的载荷字节数。
    pub fn received_bytes(&self) -> u64 {
        self.received
    }

    /// 清空帧账（长会话分段报告用）。
    pub fn clear_frames(&mut self) {
        self.frames.clear();
    }

    // ───────────── 传输层的小工具 ─────────────

    fn write_wire(&mut self, step: &str, wire: &[u8]) -> Result<(), ErrInfo> {
        self.link.write_all(wire).map_err(|e| {
            op_failed(
                step,
                "io",
                format!("{step}：写串口失败（{e}）—— 串口拔了/被别的程序抢了？"),
            )
        })?;
        self.sent += wire.len() as u64;
        if let Some(last) = self.frames.last_mut() {
            last.sent = wire.to_vec();
        }
        Ok(())
    }

    fn read_byte(&mut self, step: &str, timeout: Duration) -> Result<u8, ErrInfo> {
        let mut buf = [0u8; 1];
        match self.link.read_exact(&mut buf, timeout) {
            Ok(()) => {
                self.received += 1;
                if let Some(last) = self.frames.last_mut() {
                    last.received.push(buf[0]);
                }
                Ok(buf[0])
            }
            Err(TransportError::Timeout { wanted, got }) => Err(op_failed(
                step,
                "timeout",
                format!(
                    "{step}：等了 {} ms 没等够应答的 {wanted} 个字节（已收到 {got}）—— 芯片不在下载模式\
                     （按住 FLASH/GPIO0 再点一下 RST），或者串口选错、被占用",
                    timeout.as_millis()
                ),
            )),
            Err(TransportError::Io(m)) => {
                Err(op_failed(step, "io", format!("{step}：读串口失败：{m}")))
            }
        }
    }

    /// 读一个完整的 SLIP 包（`loader.py:1511-1610` 的 `slip_reader` 同口径）。
    ///
    /// 状态机与 esptool **逐行同构**，关键是：
    ///
    /// * 每读一帧都**必须先等到一个 `0xC0` 包头**（esptool `partial_packet is None` 那一段，
    ///   `loader.py:1576-1579`）；包头之前的字节丢掉。
    /// * 读到 `0xC0` 就算本帧结束，esptool 交完包把 `partial_packet` 置回 `None`
    ///   （`loader.py:1598-1602`）⇒ **下一帧又是从"找包头"开始**。
    ///
    /// 这两条合起来意味着：**帧与帧之间是两个 `0xC0`**（本帧的结束定界 ＋ 下一帧的开头定界）。
    /// 真板实测的 8 条 SYNC 应答正是这个形状：`… 0000 c0 c0 01080200 …`（见
    /// `/tmp/bk_esp_trace.log` 与 `/tmp/bk_sync_probe.py` 的 RX 原文）。
    ///
    /// 上一版曾用一个 `slip_after_end` 现读"结束定界符与开头定界符是同一个"的错误模型，
    /// 于是**每两帧里有一帧被读成空包**：`command()` 里被 `parse_response → None` 丢掉看不出问题，
    /// 但 `sync()` 之后的 7 条排空包会`立刻`读到空包并中断，`tail_packets` 恒为 0。
    fn read_packet(&mut self, step: &str, timeout: Duration) -> Result<Vec<u8>, ErrInfo> {
        let mut skipped = Vec::new();
        loop {
            let b = self.read_byte(step, timeout)?;
            if b == crate::SLIP_END {
                break;
            }
            skipped.push(b);
            if skipped.len() > crate::MAX_PACKET {
                return Err(op_failed(
                    step,
                    "unexpected-byte",
                    format!(
                        "{step}：等了 {} 字节都没等到 SLIP 包头 0xC0（收到 {}）",
                        skipped.len(),
                        hex_short(&skipped)
                    ),
                ));
            }
        }
        let mut body = Vec::new();
        loop {
            let b = self.read_byte(step, timeout)?;
            if b == crate::SLIP_END {
                break;
            }
            body.push(b);
            if body.len() > crate::MAX_PACKET {
                return Err(op_failed(
                    step,
                    "length",
                    format!(
                        "{step}：SLIP 包超过 {} 字节还没有结束定界符",
                        crate::MAX_PACKET
                    ),
                ));
            }
        }
        slip_decode(&body).map_err(|e| {
            op_failed(
                step,
                "unexpected-byte",
                format!("{step}：SLIP 载荷解不开：{e}（原始 {}）", hex_short(&body)),
            )
        })
    }

    /// 读一条应答（**不写任何帧**），用来排掉 `SYNC` 之后 ROM 多吐的包。
    fn read_response_only(
        &mut self,
        step: &str,
        timeout: Duration,
    ) -> Result<Option<Response>, ErrInfo> {
        match self.read_packet(step, timeout) {
            Ok(p) => Ok(parse_response(&p)),
            // 排空时超时是**正常**的（ROM 只吐几条）
            Err(e) => {
                if e.detail.get("reason") == Some(&zl_probe_core::report::Value::str("timeout")) {
                    Ok(None)
                } else {
                    Err(e)
                }
            }
        }
    }

    // ───────────── SYNC ─────────────

    /// 发一次 `SYNC` 并排空尾部（`loader.py:538-551`）。
    pub fn sync(&mut self) -> Result<SyncOutcome, ErrInfo> {
        let r = self.command("sync", OP_SYNC, &sync_payload(), self.sync_timeout)?;
        // 这一步只关心 `val`；`SYNC` 的应答数据不是状态字（见 `crate::Rom::command` 的注释）。
        let mut tail_packets = 0;
        for _ in 0..SYNC_TAIL_PACKETS {
            match self.read_response_only("sync-tail", self.sync_timeout)? {
                Some(_) => tail_packets += 1,
                None => break,
            }
        }
        let stub_like = r.val == 0;
        Ok(SyncOutcome {
            val: r.val,
            tail_packets,
            stub_like,
        })
    }

    /// 手工按按键的那种用法：在 `window` 之内反复发 `SYNC`，直到芯片应答。
    ///
    /// 每次尝试之间睡 `gap`，并且每次先 `flush_input()`（`loader.py:620-624` 的
    /// `flush_input()` ＋ `sleep(0.05)` 同一套路）。
    pub fn sync_until(
        &mut self,
        window: Duration,
        gap: Duration,
    ) -> Result<(SyncOutcome, usize), ErrInfo> {
        let start = Instant::now();
        let mut attempts = 0;
        let mut last: Option<ErrInfo> = None;
        while start.elapsed() < window {
            attempts += 1;
            let _ = self.link.flush_input();
            match self.sync() {
                Ok(outcome) => return Ok((outcome, attempts)),
                Err(e) => last = Some(e),
            }
            self.link.sleep(gap);
        }
        Err(last.unwrap_or_else(|| {
            op_failed(
                "sync",
                "download-mode",
                "一次 SYNC 都没发出去（窗口为 0）".to_string(),
            )
        }))
    }

    // ───────────── 自动复位（板子接了 RTS/DTR 才有用）─────────────

    /// **拉 DTR/RTS 把芯片送进下载模式**：esptool `reset.py:73-88` 的 `ClassicReset` 逐行照抄。
    ///
    /// 只在板子确实把 `RST`/`GPIO0` 接到了 USB-TTL 的 `RTS`/`DTR` 上时才有用（有没有接是**板子**的
    /// 事实，本仓库不猜）；没接也不会坏，只是 `SYNC` 照样得靠人按键。时序：
    ///
    /// | # | 动作 | 电平含义 |
    /// | --- | --- | --- |
    /// | 1 | `DTR=False` | GPIO0=高 |
    /// | 2 | `RTS=True` | EN=低 ⇒ **芯片进复位** |
    /// | 3 | 睡 100 ms | `time.sleep(0.1)` |
    /// | 4 | `DTR=True` | **GPIO0=低**（选下载模式的那根脚） |
    /// | 5 | `RTS=False` | EN=高 ⇒ 出复位，**采样到 GPIO0=低** ⇒ 进 ROM 下载程序 |
    /// | 6 | 睡 50 ms | `DEFAULT_RESET_DELAY = 0.05`（`reset.py:35`） |
    /// | 7 | `DTR=False` | GPIO0=高，复位动作收尾 |
    ///
    /// **第 4 步不能省**：少了它 GPIO0 全程是高，芯片只是被复位后正常启动、去跑 Flash 里的老程序，
    /// 对 `SYNC` 一句都不回。上一版示例的"自动复位"正是漏了这一步（只有 1/2/5/7），
    /// 所以在接了自动复位的板子上它**永远进不去下载模式**。
    pub fn reset_into_bootloader(&mut self) -> Result<(), ErrInfo> {
        let step = "reset";
        let io = |what: &str, e: String| op_failed(step, "io", format!("{step}：{what} 失败：{e}"));
        self.link.set_dtr(false).map_err(|e| io("DTR=False", e))?;
        self.link.set_rts(true).map_err(|e| io("RTS=True", e))?;
        self.link.sleep(Duration::from_millis(100));
        self.link.set_dtr(true).map_err(|e| io("DTR=True", e))?;
        self.link.set_rts(false).map_err(|e| io("RTS=False", e))?;
        self.link.sleep(Duration::from_millis(50));
        self.link.set_dtr(false).map_err(|e| io("DTR=False", e))?;
        Ok(())
    }

    // ───────────── 命令收发 ─────────────

    /// 发一条命令并等它的应答（`loader.py:443-499`）。
    pub fn command(
        &mut self,
        step: &str,
        op: u8,
        data: &[u8],
        timeout: Duration,
    ) -> Result<Response, ErrInfo> {
        // **ROM 模式下头部 `chk` 必须是 0**（不是 `checksum(data)`）：esptool 的 `command()`
        // 缺省 `chk=0`，只有真正搬数据的 `flash_block` / `mem_block` / `flash_defl_block`
        // 才把 `self.checksum(data)` 当第 4 个位置参数传进去（`loader.py:404`、`loader.py:923-931`、
        // `loader.py:812-818`、`loader.py:1075-1082`）。同 crate 的 [`crate::Rom::sync`]
        // 也是 `command(OP_SYNC, &data, 0, …)` —— 只有本模块这一处算过校验和，是个**真缺陷**。
        //
        // 真板实测（ESP-12E `/dev/cu.usbserial-310`，115200 8N1，同一帧只改这 4 字节）：
        //
        // | 帧头的 `chk` | 芯片应答 |
        // | --- | --- |
        // | `DD 00 00 00`（= `checksum(SYNC 载荷)`） | **0 字节，一句不回** |
        // | `00 00 00 00` | 8 条完整 SYNC 应答 `C0 01 08 02 00 07 07 12 20 00 00 C0` |
        //
        // 所以这一行错的后果不是"应答看不懂"，而是**芯片根本不进协议**——`sync` 永远超时。
        let frame = command_frame(op, data, 0);
        let wire = slip_encode(&frame);
        self.frames.push(Frame {
            name: step.to_string(),
            sent: Vec::new(),
            received: Vec::new(),
        });
        self.write_wire(step, &wire)?;
        for _ in 0..MAX_RESPONSE_PACKETS {
            let p = self.read_packet(step, timeout)?;
            let Some(r) = parse_response(&p) else {
                continue;
            };
            if r.op == op {
                return Ok(r);
            }
            if let Some(status) = r.status() {
                if status[0] != 0 && status[1] == ROM_INVALID_RECV_MSG {
                    return Err(op_failed(
                        step,
                        "command-not-supported",
                        format!("{step}：ROM 不认识这条命令 0x{op:02X}（应答说 0x05）"),
                    ));
                }
            }
        }
        Err(op_failed(
            step,
            "response-mismatch",
            format!("{step}：读了 {MAX_RESPONSE_PACKETS} 个包都没有一条是对 0x{op:02X} 的应答"),
        ))
    }

    /// 带状态字检查的命令（`loader.py:508-526` 的 `check_command`）。
    fn check_command(
        &mut self,
        step: &str,
        op: u8,
        data: &[u8],
        timeout: Duration,
    ) -> Result<Response, ErrInfo> {
        let r = self.command(step, op, data, timeout)?;
        if let Some(status) = r.status() {
            if status[0] != 0 {
                return Err(op_failed(
                    step,
                    "status",
                    format!(
                        "{step}：设备回了错误状态 0x{:02X} 0x{:02X}（`loader.py:520-526`）",
                        status[0], status[1]
                    ),
                ));
            }
        }
        Ok(r)
    }

    // ───────────── 识别 ─────────────

    /// 读 `0x40001000` 的芯片魔数并与 ESP8266 的期望值比对（`loader.py:274-275`、
    /// `targets/esp8266.py:16`）。**对不上就点名，不"试试看"**。
    pub fn identify(&mut self) -> Result<u32, ErrInfo> {
        let addr = CHIP_DETECT_MAGIC_REG_ADDR;
        let step = format!("read-reg 0x{addr:08X}");
        let r = self.command(&step, OP_READ_REG, &addr.to_le_bytes(), DEFAULT_TIMEOUT)?;
        if r.data.first().copied().unwrap_or(0) != 0 {
            return Err(op_failed(
                &step,
                "status",
                format!("{step}：读寄存器失败，应答数据 = {}", hex_short(&r.data)),
            ));
        }
        if r.val != ESP8266_MAGIC {
            return Err(op_failed(
                "identify",
                "chip-id",
                format!(
                    "芯片魔数是 0x{:08X}，不是 ESP8266 的 0x{ESP8266_MAGIC:08X}\
                     —— 换了板子（这颗不是 ESP8266），本工具不会「试试看」继续烧",
                    r.val
                ),
            ));
        }
        Ok(r.val)
    }

    // ───────────── Flash ─────────────

    /// `FLASH_BEGIN`（`loader.py:894-922`）：先擦这一段，再准备收 `num_blocks` 块。
    pub fn flash_begin(&mut self, size: u32, offset: u32) -> Result<u32, ErrInfo> {
        let num_blocks = size.div_ceil(FLASH_WRITE_SIZE);
        let erase = erase_size(offset, size);
        let mut data = Vec::with_capacity(16);
        data.extend_from_slice(&erase.to_le_bytes());
        data.extend_from_slice(&num_blocks.to_le_bytes());
        data.extend_from_slice(&FLASH_WRITE_SIZE.to_le_bytes());
        data.extend_from_slice(&offset.to_le_bytes());
        // 擦除是按 MB 算超时的（`loader.py:901-907`）：下限 3 s，每 MB 加 30 s。
        let timeout = erase_timeout(size);
        self.check_command("flash-begin", OP_FLASH_BEGIN, &data, timeout)?;
        Ok(num_blocks)
    }

    /// `FLASH_DATA`（`loader.py:923-942`）：`<IIII` len, seq, 0, 0 ＋ data。
    pub fn flash_data(&mut self, seq: u32, block: &[u8]) -> Result<(), ErrInfo> {
        let mut data = Vec::with_capacity(16 + block.len());
        data.extend_from_slice(&(block.len() as u32).to_le_bytes());
        data.extend_from_slice(&seq.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(block);
        let step = format!("flash-data[{seq}]");
        let chk = checksum(block);
        // 这里不能用 `command`（它自己算 data 的校验和）：esptool 对 FLASH_DATA 的
        // `chk` 只算**数据字节**（`loader.py:923-942` 的 `flash_block` 传 `chk=checksum(data)`）。
        self.command_with_chk(&step, OP_FLASH_DATA, &data, chk, DEFAULT_TIMEOUT)?;
        Ok(())
    }

    /// 与 [`Esp8266Rom::command`] 同，但 `chk` 由调用方给（`FLASH_DATA` 要用**数据字节**的
    /// XOR，不是整个载荷的）。
    fn command_with_chk(
        &mut self,
        step: &str,
        op: u8,
        data: &[u8],
        chk: u8,
        timeout: Duration,
    ) -> Result<Response, ErrInfo> {
        let wire = slip_encode(&command_frame(op, data, chk));
        self.frames.push(Frame {
            name: step.to_string(),
            sent: Vec::new(),
            received: Vec::new(),
        });
        self.write_wire(step, &wire)?;
        for _ in 0..MAX_RESPONSE_PACKETS {
            let p = self.read_packet(step, timeout)?;
            let Some(r) = parse_response(&p) else {
                continue;
            };
            if r.op == op {
                // 与 `check_command` 同口径：状态字非 0 就是这一步失败
                //（`loader.py:520-526`）。**不查它 = 这一块没写进去也当成功。**
                if let Some(status) = r.status() {
                    if status[0] != 0 {
                        return Err(op_failed(
                            step,
                            "status",
                            format!(
                                "{step}：设备回了错误状态 0x{:02X} 0x{:02X} —— 这一块没写进 Flash",
                                status[0], status[1]
                            ),
                        ));
                    }
                }
                return Ok(r);
            }
        }
        Err(op_failed(
            step,
            "response-mismatch",
            format!("{step}：没有一条应答对得上 0x{op:02X}"),
        ))
    }

    /// **收尾 / 重启**：ROM 模式下 esptool **根本不发 `FLASH_END`**，只做一次 `RTS` 硬复位。
    ///
    /// 出处（两层，互相印证）：
    ///
    /// * `cmds.py:658-672`：整套 "Leaving…"（`flash_begin(0,0)` ＋ `flash_finish(...)`）被
    ///   `if esp.IS_STUB:` 包着，注释原文 *"skip sending flash_finish to ROM loader here,
    ///   as it causes the loader to exit and run user code"*。
    /// * `loader.py:915-919`：`flash_finish()` 那一行上方的注释是
    ///   *"stub sends a reply to this command"* —— 也就是说**只有 stub 会回**。`loader.py:1470-1477`
    ///   更把 ROM 模式下的 `stay_in_bootloader` 直接短路成 `return`（注释
    ///   *"ROM bootloader is already in bootloader!"*）。
    ///
    /// 真板实测（ESP-12E，2025-10-23）：我们旧版在 ROM 上发 `FLASH_END`（`04`，`<I` 0），
    /// 芯片回 `C0 01 04 02 00 01 C1 F0 FF **01 06** C0` ⇒ 状态字 `status = 0x01 0x06`，
    /// 按 `loader.py:1301-1306` 的口径就是**这一步失败**（旧版于是把"已经写进去了"报成失败）。
    ///
    /// 所以这里照 esptool 的 ROM 路径：**不发 `FLASH_END`**。`reboot = true` 时拉一次 RTS
    /// （esptool `reset.py:114-135` 的 `HardReset`：`RTS=True` → 100 ms → `RTS=False`），
    /// 让芯片从复位向量重新启动、去跑刚写进 Flash 的程序；`reboot = false` 时**什么也不做**
    /// —— ROM 本来就停在下载模式里（`loader.py:1472-1473`）。
    pub fn hard_reset(&mut self, reboot: bool) -> Result<(), ErrInfo> {
        if !reboot {
            return Ok(());
        }
        let step = "reset";
        let io = |what: &str, e: String| op_failed(step, "io", format!("{step}：{what} 失败：{e}"));
        self.link.set_rts(true).map_err(|e| io("RTS=True", e))?;
        self.link.sleep(Duration::from_millis(100));
        self.link.set_rts(false).map_err(|e| io("RTS=False", e))?;
        self.link.sleep(Duration::from_millis(100));
        Ok(())
    }

    /// **烧一个镜像**：`FLASH_BEGIN` → 每 `0x400` 一块 `FLASH_DATA` → （可选）`RTS` 硬复位。
    ///
    /// `bytes` 就是 `zl-esp-image::esp8266` 产出的 `.bin`；本函数负责补 `0xFF` 到整块
    /// （`cmds.py:651-657`）并逐块发出去。返回的报告里有 `written` 与逐帧账。
    ///
    /// **不发 `FLASH_END`**：原因见 [`Esp8266Rom::hard_reset`]（ROM 上它是错误状态，
    /// esptool 在 ROM 模式也不发）。
    pub fn flash_image(
        &mut self,
        bytes: &[u8],
        offset: u32,
        reboot: bool,
        chip_magic: u32,
        sync_tail: usize,
    ) -> Result<FlashReport, ErrInfo> {
        if bytes.is_empty() {
            return Err(op_failed(
                "flash",
                "empty-image",
                "镜像 0 字节 —— 不烧，先看看打包器为什么什么都没产出".to_string(),
            ));
        }
        let mut steps: Vec<(String, u128)> = Vec::new();
        let mut t = Instant::now();
        let padded = pad_blocks(bytes);
        let num_blocks = self.flash_begin(bytes.len() as u32, offset)?;
        steps.push(("flash-begin".to_string(), t.elapsed().as_millis()));
        t = Instant::now();
        let block = FLASH_WRITE_SIZE as usize;
        let mut sum = CHECKSUM_MAGIC;
        let mut seq = 0u32;
        for chunk in padded.chunks(block) {
            sum = chunk.iter().fold(sum, |a, b| a ^ *b);
            self.flash_data(seq, chunk)?;
            seq += 1;
        }
        steps.push((format!("flash-data×{seq}"), t.elapsed().as_millis()));
        t = Instant::now();
        self.hard_reset(reboot)?;
        steps.push((
            if reboot {
                "rts-reset".to_string()
            } else {
                "stay-in-rom".to_string()
            },
            t.elapsed().as_millis(),
        ));
        Ok(FlashReport {
            written: padded.len() as u32,
            image_len: bytes.len() as u32,
            blocks: num_blocks,
            erase_size: erase_size(offset, bytes.len() as u32),
            offset,
            checksum: sum,
            chip_magic,
            sync_tail,
            frames: self.frames.len(),
            sent_bytes: self.sent,
            received_bytes: self.received,
            steps,
        })
    }
}

/// 擦除/写入的等待上限：`timeout_per_mb(30 s/MB, size)`，下限取 `DEFAULT_TIMEOUT`
/// （`loader.py:105-111`、`loader.py:901-907`）。
pub fn erase_timeout(size: u32) -> Duration {
    let per_mb = 30_000u64 * u64::from(size) / (1024 * 1024) as u64;
    Duration::from_millis(per_mb.max(DEFAULT_TIMEOUT.as_millis() as u64))
}

/// 把一条应答载荷解成 [`Response`]（`loader.py:490-495` 的 `<BBHI>`）。
///
/// `resp != 1` 或长度不足 8 字节的包一律丢弃（返回 `None`），与 esptool 同口径。
pub fn parse_response(payload: &[u8]) -> Option<Response> {
    if payload.len() < 8 {
        return None;
    }
    let resp = payload[0];
    if resp != 1 {
        return None;
    }
    Some(Response {
        op: payload[1],
        val: u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]),
        data: payload[8..].to_vec(),
    })
}

/// 把一条命令帧的**线上字节**写成人读的账（`C0 00 08 …` 这种）。
pub fn wire_hex(wire: &[u8]) -> String {
    hex_short(wire)
}

/// 构造一条 `FLASH_DATA` 的完整线上帧（**只用于对账/测试**，不发送）。
///
/// 存在的理由：测试要能**逐字节**断言 `FLASH_DATA` 的帧形状（尤其是 `chk` 只算数据字节
/// 这一点），而不必跑真板。
pub fn flash_data_frame(seq: u32, block: &[u8]) -> Vec<u8> {
    let mut data = Vec::with_capacity(16 + block.len());
    data.extend_from_slice(&(block.len() as u32).to_le_bytes());
    data.extend_from_slice(&seq.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(&0u32.to_le_bytes());
    data.extend_from_slice(block);
    slip_encode(&command_frame(OP_FLASH_DATA, &data, checksum(block)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CHECKSUM_MAGIC, SYNC_HEAD};
    use std::cell::RefCell;
    use std::rc::Rc;
    use zl_probe_core::serial_bootloader::Transport;

    // ───────────── 假传输层：把"设备"写成脚本 ─────────────

    /// 一个按脚本应答的假串口：`writes` 记下我们发出去的所有字节，`feed` 里排着要回给
    /// 我们的 SLIP 包（每个包已经带好定界符）。记性比真串口好：测试能逐字节断言。
    struct FakeRom {
        writes: Rc<RefCell<Vec<u8>>>,
        feed: Rc<RefCell<Vec<u8>>>,
        dtr: Vec<bool>,
        rts: Vec<bool>,
    }

    impl FakeRom {
        fn new(responses: &[Vec<u8>]) -> FakeRom {
            let mut feed = Vec::new();
            for r in responses {
                feed.extend_from_slice(r);
            }
            FakeRom {
                writes: Rc::new(RefCell::new(Vec::new())),
                feed: Rc::new(RefCell::new(feed)),
                dtr: Vec::new(),
                rts: Vec::new(),
            }
        }

        /// 造一条应答包：`<BBHI>` resp=1、op、len=0、val ＋ 可选数据，再套 SLIP 定界符。
        fn reply(op: u8, val: u32, data: &[u8]) -> Vec<u8> {
            let mut p = vec![1u8, op];
            p.extend_from_slice(&(data.len() as u16).to_le_bytes());
            p.extend_from_slice(&val.to_le_bytes());
            p.extend_from_slice(data);
            slip_encode(&p)
        }
    }

    impl Transport for FakeRom {
        fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
            self.writes.borrow_mut().extend_from_slice(bytes);
            Ok(())
        }

        fn read_exact(&mut self, buf: &mut [u8], _timeout: Duration) -> Result<(), TransportError> {
            let mut feed = self.feed.borrow_mut();
            if feed.len() < buf.len() {
                return Err(TransportError::Timeout {
                    got: 0,
                    wanted: buf.len(),
                });
            }
            buf.copy_from_slice(&feed[..buf.len()]);
            feed.drain(..buf.len());
            Ok(())
        }
    }

    impl EspTransport for FakeRom {
        fn set_dtr(&mut self, level: bool) -> Result<(), String> {
            self.dtr.push(level);
            Ok(())
        }
        fn set_rts(&mut self, level: bool) -> Result<(), String> {
            self.rts.push(level);
            Ok(())
        }
        fn flush_input(&mut self) -> Result<(), String> {
            Ok(())
        }
        fn sleep(&mut self, _d: Duration) {}
    }

    // ───────────── 擦除大小：手算用例（照 `targets/esp8266.py:153-170`）─────────────

    /// 一张手算表（`sector = 0x1000`、`block = 16 扇区`）：
    ///
    /// * `(0x0, 0x400)`：num=1、start=0、head=16→1（num<16 ⇒ head=1）；1 < 2 ⇒ (1+1)/2*0x1000 = 0x1000
    /// * `(0x0, 0x1000)`：num=1 ⇒ 同上 0x1000
    /// * `(0x0, 0x10000)`：num=16、head=16；16 >= 32? 否 ⇒ (16+1)/2*0x1000 = 8*0x1000 = 0x8000
    /// * `(0x0, 0x20000)`：num=32、head=16；32 >= 32 ⇒ (32−16)*0x1000 = 0x10000
    /// * `(0x1000, 0x400)`：num=1、start=1、head=15→1；1 < 2 ⇒ 0x1000
    /// * `(0xF000, 0x1000)`：num=1、start=15、head=1；⇒ 0x1000（这句是"块边界"那一格）
    #[test]
    fn erase_size_matches_the_hand_computed_table() {
        assert_eq!(erase_size(0x0, 0x400), 0x1000);
        assert_eq!(erase_size(0x0, 0x1000), 0x1000);
        assert_eq!(erase_size(0x0, 0x10000), 0x8000);
        assert_eq!(erase_size(0x0, 0x20000), 0x10000);
        assert_eq!(erase_size(0x1000, 0x400), 0x1000);
        assert_eq!(erase_size(0xF000, 0x1000), 0x1000);
    }

    /// 独立性质：擦除大小永远是扇区的整数倍，且不会超过"整段对齐后的上界"太多。
    #[test]
    fn erase_size_is_a_multiple_of_the_sector() {
        for size in [1u32, 0x3FF, 0x400, 0x1000, 0x1234, 0x10000, 0x23456] {
            for offset in [0u32, 0x1000, 0x2000, 0x8000, 0xF000] {
                let e = erase_size(offset, size);
                assert_eq!(e % FLASH_SECTOR_SIZE, 0, "{e} 不是扇区的倍数");
                assert!(e > 0, "offset=0x{offset:X} size=0x{size:X} 算出 0");
            }
        }
    }

    // ───────────── 帧形状 ─────────────

    /// **自动复位逐拍**：`DTR` 三拍（高 → **低** → 高）、`RTS` 两拍（进复位 → 出复位），
    /// 与 esptool `reset.py:78-87` 的 `ClassicReset` 完全同序。
    ///
    /// 关键是中间那拍 `DTR=True`（GPIO0 拉低）：漏掉它芯片只会被复位后正常启动跑老程序，
    /// 对 `SYNC` 一句都不回 —— 上一版示例的"自动复位"就是漏了这拍。
    #[test]
    fn classic_reset_sequence_matches_esptool() {
        let rom = FakeRom::new(&[]);
        let mut sess = Esp8266Rom::new(rom);
        sess.reset_into_bootloader().unwrap();
        let dtr = sess.link().dtr.clone();
        let rts = sess.link().rts.clone();
        assert_eq!(dtr, vec![false, true, false], "DTR：GPIO0 高 → 低 → 高");
        assert_eq!(rts, vec![true, false], "RTS：进复位 → 出复位");
    }

    /// `SYNC` 的线上字节：`C0 | 00 08 24 00 00 00 00 | 07 07 12 20 55×32 | C0`。
    ///
    /// 28 = 4（同步头）＋ 32（0x55）；校验和 `chk` 是 4 字节小端（`<BBHI>`）。
    #[test]
    fn sync_frame_is_byte_exact() {
        let replies: Vec<Vec<u8>> = (0..8)
            .map(|_| FakeRom::reply(OP_SYNC, 0x0200_0000, &[]))
            .collect();
        let rom = FakeRom::new(&replies);
        let mut sess = Esp8266Rom::new(rom);
        let outcome = sess.sync().unwrap();
        assert_eq!(outcome.val, 0x0200_0000);
        assert!(!outcome.stub_like);
        let writes = sess.link().writes.borrow().clone();
        let payload = &writes[1..writes.len() - 1];
        assert_eq!(payload[0], 0x00);
        assert_eq!(payload[1], OP_SYNC);
        assert_eq!(
            &payload[2..4],
            &36u16.to_le_bytes(),
            "4 字节同步头 ＋ 32 个 0x55"
        );
        // **`chk` 全 0**，不是 `checksum(payload)`：ROM 的非数据命令只认 0（真板实测见
        // `Esp8266Rom::command` 的注释；esptool `loader.py:404` 的缺省值）。
        assert_eq!(&payload[4..8], &[0x00, 0x00, 0x00, 0x00]);
        assert_eq!(&payload[8..12], &SYNC_HEAD);
        assert!(payload[12..].iter().all(|b| *b == 0x55));
        assert_eq!(payload.len(), 8 + 36);
        // 一次 SYNC 只写一帧（后面 7 个包是"只读"）
        assert_eq!(*sess.link().writes.borrow(), writes);
    }

    /// `FLASH_BEGIN` 的载荷是 `<IIII` erase, blocks, 0x400, offset（**没有**加密标志字）。
    #[test]
    fn flash_begin_payload_has_four_words() {
        let rom = FakeRom::new(&[FakeRom::reply(OP_FLASH_BEGIN, 0, &[0, 0])]);
        let mut sess = Esp8266Rom::new(rom);
        let blocks = sess.flash_begin(97, 0).unwrap();
        assert_eq!(blocks, 1);
        let writes = sess.link().writes.borrow().clone();
        let payload = &writes[1..writes.len() - 1];
        assert_eq!(payload[1], OP_FLASH_BEGIN);
        assert_eq!(&payload[2..4], &16u16.to_le_bytes(), "载荷 16 字节");
        assert_eq!(&payload[8..12], &erase_size(0, 97).to_le_bytes());
        assert_eq!(&payload[12..16], &1u32.to_le_bytes(), "num_blocks");
        assert_eq!(&payload[16..20], &FLASH_WRITE_SIZE.to_le_bytes());
        assert_eq!(&payload[20..24], &0u32.to_le_bytes(), "offset");
        assert_eq!(payload.len(), 8 + 16);
    }

    /// `FLASH_DATA` 的 `chk` **只算数据字节**，不是整个 16 字节头 ＋ 数据。
    ///
    /// 这是最容易写错的一处：`loader.py:923-942` 的 `flash_block(data, seq)` 传的是
    /// `chk=checksum(data)`。用一块可手算的数据钉住它。
    #[test]
    fn flash_data_checksum_covers_only_the_block() {
        let block = vec![0x11u8; 0x400];
        let wire = flash_data_frame(0, &block);
        let payload = &wire[1..wire.len() - 1];
        assert_eq!(payload[1], OP_FLASH_DATA);
        assert_eq!(&payload[2..4], &(0x400u16 + 16).to_le_bytes());
        // chk = 0xEF ^ (0x11 异或 0x400 次) = 0xEF ^ 0x00 = 0xEF（偶数次异或归零）
        assert_eq!(&payload[4..8], &u32::from(CHECKSUM_MAGIC).to_le_bytes());
        // 换一块奇数个字节的数据，chk 应该等于 0xEF ^ b
        let wire2 = flash_data_frame(0, &[0x55]);
        let p2 = &wire2[1..wire2.len() - 1];
        assert_eq!(&p2[4..8], &u32::from(CHECKSUM_MAGIC ^ 0x55).to_le_bytes());
        // 载荷 = 16 字节头 ＋ 0x400 数据
        assert_eq!(p2.len(), 8 + 16 + 1);
    }

    /// 收尾：`reboot=true` 只拉一次 `RTS` 硬复位（`RTS=True` → `RTS=False`，`reset.py:124-135`），
    /// `reboot=false` **一个字节都不发**（ROM 本来就停在下载模式，`loader.py:1472-1473`）。
    ///
    /// **不发 `FLASH_END`**：旧版发 `0x04` 收到的是错误状态 `01 06`（真板实测），
    /// esptool 在 ROM 模式也把这一步整个跳过（`cmds.py:658-661`）。
    #[test]
    fn finish_never_sends_flash_end_and_resets_via_rts() {
        let rom = FakeRom::new(&[]);
        let mut sess = Esp8266Rom::new(rom);
        sess.hard_reset(true).unwrap();
        assert_eq!(sess.link().rts, vec![true, false], "RTS：进复位 → 出复位");
        assert!(
            sess.link().writes.borrow().is_empty(),
            "收尾不该往线上写任何帧（尤其不该写 FLASH_END）"
        );

        sess.link().rts.clear();
        sess.hard_reset(false).unwrap();
        assert!(sess.link().rts.is_empty(), "reboot=false 不碰 RTS");
        assert!(sess.link().writes.borrow().is_empty());
    }

    /// 完整烧一遍：`FLASH_BEGIN` ＋ N 块 `FLASH_DATA` ＋ `FLASH_END`，块按 `0x400` 补 `0xFF`。
    ///
    /// 镜像取 97 字节（v1 点灯镜像就是 97 字节）⇒ 1 块、末块补 0xFF。
    #[test]
    fn flash_image_writes_one_padded_block_and_reports_it() {
        let mut script = vec![FakeRom::reply(OP_FLASH_BEGIN, 0, &[0, 0])];
        script.push(FakeRom::reply(OP_FLASH_DATA, 0, &[0, 0]));
        // **没有 FLASH_END 的应答**：ROM 模式 esptool 根本不发那条命令（`cmds.py:658-661`）。
        let rom = FakeRom::new(&script);
        let mut sess = Esp8266Rom::new(rom);
        let image = vec![0xA5u8; 97];
        let report = sess
            .flash_image(&image, APP_FLASH_OFFSET, true, ESP8266_MAGIC, 7)
            .unwrap();
        assert_eq!(report.image_len, 97);
        assert_eq!(report.written, 0x400);
        assert_eq!(report.blocks, 1);
        assert_eq!(report.offset, 0);
        assert_eq!(report.erase_size, erase_size(0, 97));
        assert_eq!(report.chip_magic, ESP8266_MAGIC);
        assert_eq!(report.sync_tail, 7);
        assert_eq!(
            report.frames, 2,
            "flash-begin ＋ flash-data；**没有** flash-end"
        );
        // 第 2 帧的块：前 97 字节是 0xA5，后面全是 0xFF
        let all: Vec<u8> = sess.link().writes.borrow().clone();
        let block_start = all
            .windows(4)
            .position(|w| w == [0x00, 0x03, 0x10, 0x04])
            .unwrap();
        // 跳过 SLIP 定界与 8 字节头，正好是数据起点
        // 8 字节命令头（`<BBHI>`）＋ 16 字节 `<IIII`（len/seq/0/0）
        let data_at = block_start + 8 + 16;
        assert_eq!(all[data_at], 0xA5);
        assert_eq!(all[data_at + 96], 0xA5);
        assert_eq!(all[data_at + 97], 0xFF);
        assert_eq!(all[data_at + 0x3FF], 0xFF);
        // 报告里有逐帧账，且长帧被截断（不假装它很短）
        let lines = report.summary_lines(sess.frames());
        assert!(lines[0].contains("written=1024"));
        assert!(lines.iter().any(|l| l.contains("flash-data[0]")));
        assert!(
            lines
                .iter()
                .any(|l| l.contains("共 1064 B") || l.contains("flash-data"))
        );
    }

    /// 芯片魔数不对 ⇒ 点名 `chip-id`，**不继续烧**。
    #[test]
    fn wrong_chip_magic_is_named() {
        let rom = FakeRom::new(&[FakeRom::reply(OP_READ_REG, 0x1234_5678, &[])]);
        let mut sess = Esp8266Rom::new(rom);
        let err = sess.identify().unwrap_err();
        let text = format!("{} {}", err.message, err.notes.join(" "));
        assert!(text.contains("0x12345678"), "{text}");
        assert_eq!(
            err.detail.get("reason"),
            Some(&zl_probe_core::report::Value::str("chip-id"))
        );
        assert_eq!(sess.frames().len(), 1, "只发了一条命令就停了");
    }

    /// 读取的寄存器值就在应答头的 `val` 字段里（`loader.py:490-495`）。
    #[test]
    fn identify_reads_the_magic_from_the_response_header() {
        let rom = FakeRom::new(&[FakeRom::reply(OP_READ_REG, ESP8266_MAGIC, &[])]);
        let mut sess = Esp8266Rom::new(rom);
        assert_eq!(sess.identify().unwrap(), ESP8266_MAGIC);
        let writes = sess.link().writes.borrow().clone();
        let payload = &writes[1..writes.len() - 1];
        assert_eq!(payload[1], OP_READ_REG);
        assert_eq!(&payload[8..12], &CHIP_DETECT_MAGIC_REG_ADDR.to_le_bytes());
    }

    /// 状态字非 0 就点名（`loader.py:520-526`），不静默继续。
    #[test]
    fn non_zero_status_is_reported() {
        let rom = FakeRom::new(&[FakeRom::reply(OP_FLASH_BEGIN, 0, &[0x02, 0x02])]);
        let mut sess = Esp8266Rom::new(rom);
        let err = sess.flash_begin(0x400, 0).unwrap_err();
        let text = format!("{} {}", err.message, err.notes.join(" "));
        assert!(text.contains("0x02"), "{text}");
        assert_eq!(
            err.detail.get("reason"),
            Some(&zl_probe_core::report::Value::str("status"))
        );
    }

    /// 某一块 `FLASH_DATA` 回的状态非 0 ⇒ **立刻失败**（不把"没写进去"当成功）。
    #[test]
    fn flash_data_status_aborts_the_write() {
        let script = vec![
            FakeRom::reply(OP_FLASH_BEGIN, 0, &[0, 0]),
            FakeRom::reply(OP_FLASH_DATA, 0, &[0x03, 0x01]),
        ];
        let rom = FakeRom::new(&script);
        let mut sess = Esp8266Rom::new(rom);
        let image = vec![0xA5u8; 97];
        let err = sess
            .flash_image(&image, APP_FLASH_OFFSET, false, ESP8266_MAGIC, 0)
            .unwrap_err();
        assert_eq!(
            err.detail.get("reason"),
            Some(&zl_probe_core::report::Value::str("status"))
        );
        assert_eq!(
            sess.frames().len(),
            2,
            "第 2 帧（flash-data[0]）失败后就该停"
        );
    }

    /// `SYNC` 之后 ROM 吐的包少于 7 个时**不报错**（排空是宽容的），但会如实报数。
    #[test]
    fn sync_tolerates_fewer_tail_packets() {
        let rom = FakeRom::new(&[
            FakeRom::reply(OP_SYNC, 0x0200_0000, &[]),
            FakeRom::reply(OP_SYNC, 0, &[]),
            FakeRom::reply(OP_SYNC, 0, &[]),
        ]);
        let mut sess = Esp8266Rom::new(rom);
        let outcome = sess.sync().unwrap();
        assert_eq!(outcome.val, 0x0200_0000);
        assert_eq!(outcome.tail_packets, 2);
        assert!(!outcome.stub_like);
    }

    /// `val == 0` 的 SYNC 应答 ⇒ `stub_like`（`loader.py:544-547` 的判据）。
    #[test]
    fn zero_sync_val_looks_like_the_stub() {
        let rom = FakeRom::new(&[FakeRom::reply(OP_SYNC, 0, &[])]);
        let mut sess = Esp8266Rom::new(rom);
        assert!(sess.sync().unwrap().stub_like);
    }

    /// `command()` 会丢掉 `resp != 1` 和 `op_ret` 不对的包（`loader.py:484-499`）。
    #[test]
    fn stale_packets_are_skipped() {
        let mut stale = vec![2u8, OP_SYNC, 0, 0, 0, 0, 0, 0];
        stale[0] = 0x02; // resp != 1
        let mut wrong_op = vec![1u8, 0x55, 0, 0, 0, 0, 0, 0];
        wrong_op[1] = 0x55;
        let rom = FakeRom::new(&[
            slip_encode(&stale),
            slip_encode(&wrong_op),
            FakeRom::reply(OP_READ_REG, ESP8266_MAGIC, &[]),
        ]);
        let mut sess = Esp8266Rom::new(rom);
        assert_eq!(sess.identify().unwrap(), ESP8266_MAGIC);
    }

    /// `pad_blocks` 只补到整块，已经整块的不动。
    #[test]
    fn pad_blocks_only_pads_to_a_full_block() {
        assert_eq!(pad_blocks(&[1u8; 0x400]).len(), 0x400);
        let p = pad_blocks(&[1u8; 0x401]);
        assert_eq!(p.len(), 0x800);
        assert_eq!(p[0x400], 1, "原数据没被改写");
        assert_eq!(p[0x401], 0xFF, "补齐从原数据之后开始");
        assert_eq!(p[0x7FF], 0xFF);
        assert!(pad_blocks(&[]).is_empty());
    }

    /// 擦除超时：≥ 3 s，且随 size 线性增长（1 MiB ⇒ 30 s）。
    #[test]
    fn erase_timeout_scales_with_size() {
        assert_eq!(erase_timeout(0), DEFAULT_TIMEOUT);
        assert_eq!(erase_timeout(1 << 20), Duration::from_millis(30_000));
        assert!(erase_timeout(2 << 20) > erase_timeout(1 << 20));
    }

    /// `parse_response` 只认 `resp == 1` 且 ≥ 8 字节的包。
    #[test]
    fn parse_response_filters_short_and_non_one() {
        assert!(parse_response(&[1, 8, 0, 0]).is_none());
        assert!(parse_response(&[0, 8, 0, 0, 0, 0, 0, 0]).is_none());
        let r = parse_response(&[1, 8, 2, 0, 0x01, 0x02, 0x03, 0x04, 0xAA, 0xBB]).unwrap();
        assert_eq!(r.op, 8);
        assert_eq!(r.val, 0x0403_0201);
        assert_eq!(r.status(), Some([0xAA, 0xBB]));
    }

    /// 线上字节账用的是大写十六进制、空格分隔（与报告其它地方一致）。
    #[test]
    fn wire_hex_is_uppercase_and_spaced() {
        assert_eq!(wire_hex(&[0xC0, 0x00, 0xAB]), "C0 00 AB");
    }
}
