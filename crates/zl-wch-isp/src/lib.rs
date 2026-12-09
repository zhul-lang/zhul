//! **WCH ISP 串口烧写后端**（`backend = "serial-bootloader"` + `protocol = "wch-isp"`），
//! 帧格式逐字段照 **ch32-rs/wchisp** 的原文（入库副本见
//! `packages/probe/zhul/wch-isp/vendor/`，逐文件 URL + ref + SHA-256 记在同目录 `SOURCE`）。
//!
//! 与 `zl-probe` 的 `serial_bootloader`（STM32 AN3155）和 `zl-esp-rom`（ESP32-C3 ROM）的关系：
//! **命令面与报告完全一样**（[`spec/probes.md`](../../../spec/probes.md) §1），差别只有"线上跑的
//! 是哪套帧格式"。于是同一个 `backend` 取值下有三个 `protocol`：`an3155`（缺省，STM32）、
//! `esp-rom`（ESP32-C3）与 `wch-isp`（WCH CH59x 等）。
//!
//! ## 协议事实与出处（**每个常量都点名了文件与行**，不许凭记忆）
//!
//! ref = `ch32-rs/wchisp`（`nightly` / `main`，commit
//! `553327eeeea9fdc30414f1e5c74d1ff14b228a26`，2026-09-28）；
//! 下面"文件:行"都指入库副本（`vendor/wchisp-*.rs` / `vendor/wchisp-*.yaml`）里的行号。
//!
//! 交叉核对（**独立第二实现**，同一组帧）：`COKPOWEHEU/wch-isp`（C，commit
//! `5355fbde5e6e73598f2a8f2f20a017b1d3a09f50`）的 `main.c` 与 `wch_if_uart.c`，
//! 以及 `eddy/ch55x` 的 `CH55xtool/usb.c`（commit `5186c6a3…`）。两份都入库在 `vendor/`。
//!
//! | 事实 | 值 | 出处 |
//! | --- | --- | --- |
//! | 命令码 | `0xA1` IDENTIFY / `0xA2` ISP_END / `0xA3` ISP_KEY / `0xA4` ERASE / `0xA5` PROGRAM / `0xA6` VERIFY / `0xA7` READ_CONFIG / `0xA8` WRITE_CONFIG / `0xA9` DATA_ERASE / `0xAA` DATA_PROGRAM / `0xAB` DATA_READ / `0xC5` SET_BAUD | `wchisp-constants.rs:25-38`；`cokpoweehu-wch-isp-main.c:53-66` |
//! | **请求帧**（串口） | `0x57 0xAB` ＋ `cmd` ＋ `len`(u16 LE) ＋ data ＋ checksum | `wchisp-transport-serial.rs:110-120`；`cokpoweehu-wch-isp-wch_if_uart.c:67-83`（`buf[0]=0x57; buf[1]=0xAB;`） |
//! | **应答帧**（串口） | `0x55 0xAA` ＋ `cmd` ＋ `0x00` ＋ `len`(u16 LE) ＋ data ＋ checksum | `wchisp-transport-serial.rs:122-162`；`cokpoweehu-wch-isp-wch_if_uart.c:90-116`（注释逐字节写出这 7 个字段） |
//! | 校验和 | **从 `cmd` 起、到 data 末字节止**逐字节相加（u8 回绕），**不含** `57 AB` / `55 AA` | `wchisp-transport-serial.rs:115`、`:157`；`cokpoweehu-wch-isp-wch_if_uart.c:80-81`（`for(i=2; i<(len+5); i++)sum += buf[i];`）、`:121-122` |
//! | 应答回显 | 应答的 `cmd` 必须与请求相同（错位就点名，不当成功） | `wchisp-transport-mod.rs:33`；`cokpoweehu-wch-isp-wch_if_uart.c:116-119` |
//! | IDENTIFY 载荷 | `0x12` 字节：`device_id`(1) ＋ `device_type`(1) ＋ `"MCU ISP & WCH.CN"`(16) | `wchisp-protocol.rs:147-158`；`cokpoweehu-wch-isp-main.c:101-105`；`ch55xtool-usb.c:33`（`"\xA1\x12\x00\x52\x11MCU ISP & WCH.CN"`） |
//! | IDENTIFY 应答 | `data[0]` = **真 `chip_id`**、`data[1]` = **真 `device_type`** | `wchisp-flashing.rs:26-34`、`:97-105`；`cokpoweehu-wch-isp-main.c:105-107` |
//! | READ_CONFIG 请求 | `len = 2`，data = 掩码 u16 LE；应答 `data[0..2]` = **回显的掩码**，配置字从 `data[2]` 起 | `wchisp-protocol.rs:205-208`；`cokpoweehu-wch-isp-main.c:111-137`（`retmask` 与 `&buf[2]`）、`ch55xtool-usb.c:34` |
//! | 配置字布局 | `RDPR`(0) `nRDPR`(1) … `WPR0..3`(8..12)、**BTVER**(12..16)、**UID**(16..) | `wchisp-constants.rs:14-22`；`wchisp-flashing.rs:48-63` |
//! | ISP_KEY 请求 | `len = 密钥长度`（wchisp 用 **30 字节全零**密钥种子）；应答 `data[0]` = 密钥校验和 | `wchisp-protocol.rs:160-167`；`wchisp-flashing.rs:209-216`；`cokpoweehu-wch-isp-main.c:146-152` |
//! | **XOR 密钥** | `s = Σ UID[0..8]`（u8 回绕）⇒ `key = [s; 8]`、`key[7] += chip_id` | `wchisp-flashing.rs:535-544`；`cokpoweehu-wch-isp-main.c:146-166`（`xor_key[7] = dev->id + xor_key[0]`）、`ch55xtool-usb.c:157-161` |
//! | ERASE 请求 | `len = 4`，data = **扇区数 u32 LE**；应答 `data[0..2]` 必须都是 `0` | `wchisp-protocol.rs:171-175`；`wchisp-flashing.rs:456-473`；`cokpoweehu-wch-isp-main.c:174-188` |
//! | 扇区长度 | **1024** 字节（`SECTOR_SIZE`） | `wchisp-constants.rs:4` |
//! | 最小擦除扇区数 | **8**（`device_type != 0x10` 时） | `wchisp-device.rs:223-229` |
//! | PROGRAM / VERIFY 请求 | `len = 5 + n`，data = 地址 u32 LE ＋ **padding(1)** ＋ n 字节（**逐字节 XOR 密钥**）；应答 `data[0..2]` 必须都是 `0` | `wchisp-protocol.rs:176-204`；`wchisp-flashing.rs:423-454`；`cokpoweehu-wch-isp-main.c:191-215` |
//! | padding 字节 | **内容无关**（wchisp 用随机数、CH55xtool 固定写 56、COKPOWEHEU 写 0）—— 不是校验和 | `wchisp-protocol.rs:45-46`；`ch55xtool-usb.c:165`（`cmd[7] = 56;`）；`cokpoweehu-wch-isp-main.c:200`（`//padding (ignored by bootloader)`） |
//! | 分块与对齐 | wchisp 每块 **56** 字节（8 的倍数）；COKPOWEHEU 显式补齐到 8 字节并让补齐字节**解码为 `0x00`**、CH55xtool 固定 56 ⇒ 三个实现一致地暗示编程数据按 **8 字节**对齐 | `wchisp-flashing.rs:218`；`cokpoweehu-wch-isp-main.c:203-207`；`ch55xtool-usb.c:157-163` |
//! | 收尾写 | 写完**再发一次空数据的 PROGRAM**（原文："require a write action of empty data for success flashing"） | `wchisp-flashing.rs:227-228` |
//! | ISP_END | `len = 1`，data = `reason`；`1` = 复位并跑用户程序 | `wchisp-protocol.rs:159`；`wchisp-flashing.rs:197-204`；`ch55xtool-usb.c:40-41`（`RESET_RUN_CMD_V2`） |
//! | DATA_READ（**只能读 DataFlash**） | `len = 6`，data = 地址 u32 LE ＋ 长度 u16 LE；应答 `data[2..]` = 读到的字节，**每块 ≤ `0x3A`** | `wchisp-protocol.rs:217-225`；`wchisp-flashing.rs:381-421`（`const CHUNK: usize = 0x3a`） |
//! | SET_BAUD | `len = 4`，data = 波特率 u32 LE；应答 `data[0] == 0xFE` ⇒ 该芯片不支持自定义波特率 | `wchisp-protocol.rs:264-276`；`wchisp-transport-serial.rs:90-104` |
//! | 每型号事实 | CH59x：`mcu_type 0x12` / **`device_type 0x22`** / `CH592 chip_id 0x92` / CodeFlash `458752` / DataFlash `32768` | `wchisp-devices-0x22-CH59x.yaml`（`mcu_type:` / `device_type:` / `variants:` 的 `CH592`） |
//! | 默认波特率 | `115200`（串口传输固定先按 115200 打开，再可选 `SET_BAUD`） | `wchisp-transport-serial.rs:11`、`:65-73`（固定 115200 打开） |
//!
//! ## 三条硬规矩（与全仓库一致）
//!
//! * **不猜**：`IDENTIFY` 回来的 `chip_id` / `device_type` 与芯片包 `[boot.wch-isp]` 声明的
//!   对不上就点名 `reason = chip-id` 并**拒绝继续**（绝不"试试看"）；
//! * **不静默**：每条异常路径都带码 + 稳定 `detail.reason`（`timeout` / `download-mode` /
//!   `chip-id` / `nack` / `unexpected-byte` / `length` / `io`）；
//! * **每帧可查**：[`Isp::frames`] 记下**线上**的每一个字节，报告里给 `result.frames`
//!   （长帧显式截断并写清总字节数）。
//!
//! ## 两个如实标注的边界
//!
//! 1. **CodeFlash 读不回来**：这套协议里唯一的读命令 `DATA_READ (0xAB)` 读的是 **DataFlash**
//!    （`wchisp-flashing.rs:381-421` 的 `dump_eeprom`），**没有**"读 CodeFlash"的命令
//!    ⇒ `verify` 走的是**芯片内部比对**（`VERIFY 0xA6`，逐块 56 字节），报告里
//!    `verifyMethod = "wch-isp-chip-verify"`、`readbackChecked = false` 如实写清，
//!    **不假装**"读回逐字节对账"；
//! 2. **内置 USB 那条路没做**：CH592 还能走内置 USB 下载（WCH 自有的 vendor USB 设备，
//!    VID `0x4348`/`0x1A86` ＋ PID `0x55E0`，见 `wchisp-transport-usb.rs:42-43`），
//!    那要引 libusb 一类的新依赖（本仓库的硬规矩：离线即可构建、不加依赖）⇒ 本后端**只做串口**，
//!    问 USB 就点名 `E9320`（`missing = "usb-isp"`）。

use std::time::Duration;

use zl_diag::Diagnostic;

use zl_probe_core::backend::Key;
use zl_probe_core::report::{ErrInfo, ErrKind, Value};
use zl_probe_core::serial_bootloader::{
    Frame, SerialTransport, Transport, TransportError, hardware_absent, hex, op_failed,
};

/// 后端注册表键：`backend = "serial-bootloader"` + `protocol = "wch-isp"`。
pub const KEY: Key = Key::new("serial-bootloader", "wch-isp");

// ───────────────────────────── 协议常量（每条都有出处） ─────────────────────────────

/// 请求帧前缀（`wchisp-transport-serial.rs:115`）。
pub const REQ_PREFIX: [u8; 2] = [0x57, 0xAB];
/// 应答帧前缀（`wchisp-transport-serial.rs:130`）。
pub const RESP_PREFIX: [u8; 2] = [0x55, 0xAA];
/// `IDENTIFY` 的魔数串（`wchisp-protocol.rs:156`）。
pub const IDENTIFY_MAGIC: &[u8] = b"MCU ISP & WCH.CN";
/// `IDENTIFY` 的 `len` 字段：`device_id` ＋ `device_type` ＋ 魔数（`wchisp-protocol.rs:153`）。
pub const IDENTIFY_LEN: usize = 2 + IDENTIFY_MAGIC.len();
/// `IDENTIFY`（`wchisp-constants.rs:25`）。
pub const CMD_IDENTIFY: u8 = 0xA1;
/// `ISP_END`（`wchisp-constants.rs:26`）。
pub const CMD_ISP_END: u8 = 0xA2;
/// `ISP_KEY`（`wchisp-constants.rs:27`）。
pub const CMD_ISP_KEY: u8 = 0xA3;
/// `ERASE`（`wchisp-constants.rs:28`）。
pub const CMD_ERASE: u8 = 0xA4;
/// `PROGRAM`（`wchisp-constants.rs:29`）。
pub const CMD_PROGRAM: u8 = 0xA5;
/// `VERIFY`（`wchisp-constants.rs:30`）。
pub const CMD_VERIFY: u8 = 0xA6;
/// `READ_CONFIG`（`wchisp-constants.rs:31`）。
pub const CMD_READ_CONFIG: u8 = 0xA7;
/// `DATA_READ`（`wchisp-constants.rs:35`）。
pub const CMD_DATA_READ: u8 = 0xAB;
/// `SET_BAUD`（`wchisp-constants.rs:38`）。
pub const CMD_SET_BAUD: u8 = 0xC5;
/// 配置掩码：RDPR/USER/DATA/WPR（`wchisp-constants.rs:16`）。
pub const CFG_MASK_RDPR_USER_DATA_WPR: u16 = 0x07;
/// 配置掩码：Bootloader 版本（`wchisp-constants.rs:18`）。
pub const CFG_MASK_BTVER: u16 = 0x08;
/// 配置掩码：UID（`wchisp-constants.rs:20`）。
pub const CFG_MASK_UID: u16 = 0x10;
/// 配置掩码：全都要（`wchisp-constants.rs:25`）。
pub const CFG_MASK_ALL: u16 = 0x1F;
/// 扇区长度（`wchisp-constants.rs:4` 的 `SECTOR_SIZE`）。
pub const SECTOR_LEN: u32 = 1024;
/// 一次擦除的最小扇区数（`wchisp-device.rs:223-229`：`device_type != 0x10` ⇒ 8）。
pub const MIN_ERASE_SECTORS: u32 = 8;
/// UID 长度（`wchisp-device.rs:232-238`：`device_type != 0x11` ⇒ 8）。
pub const UID_LEN: usize = 8;
/// 配置数据里 BTVER 的偏移（`wchisp-flashing.rs:51`：`payload[14..18]` − `payload[2..]`）。
pub const CFG_BTVER_OFFSET: usize = 12;
/// 配置数据里 UID 的偏移（`wchisp-flashing.rs:63`：`payload[18..]` − `payload[2..]`）。
pub const CFG_UID_OFFSET: usize = 16;
/// 每个 PROGRAM / VERIFY 块的数据字节数（`wchisp-flashing.rs:218` 的 `CHUNK = 56`）。
pub const PROGRAM_CHUNK: usize = 56;
/// 一次 `DATA_READ` 能读的最大字节数（`wchisp-flashing.rs:382` 的 `CHUNK = 0x3a`）。
pub const MAX_DATA_READ: usize = 0x3A;
/// 串口 ISP 的默认波特率（`wchisp-transport-serial.rs:24`）。
pub const DEFAULT_BAUD: u32 = 115_200;
/// `ISP_END` 的 reason：复位并跑用户程序（`ch55xtool-usb.c:39` 的 `RESET_RUN_CMD_V2`）。
pub const ISP_END_RESET: u8 = 1;
/// 送 `SET_BAUD` 后芯片答"不支持自定义波特率"的标记（`wchisp-transport-serial.rs:97`）。
pub const SET_BAUD_UNSUPPORTED: u8 = 0xFE;
/// 单条命令的等待上限（`wchisp-transport-mod.rs:14` 的 1000 ms）。
pub const COMMAND_TIMEOUT: Duration = Duration::from_millis(1000);
/// `IDENTIFY` 的等待上限（握手要快，慢就是没进下载模式）。
pub const IDENTIFY_TIMEOUT: Duration = Duration::from_millis(300);
/// 擦除的等待上限（`wchisp-flashing.rs:468` 的 5 s）。
pub const ERASE_TIMEOUT: Duration = Duration::from_millis(5000);
/// 写一块的等待上限（`wchisp-flashing.rs:429` 的 300 ms）。
pub const PROGRAM_TIMEOUT: Duration = Duration::from_millis(300);
/// 进下载模式的**有界**重试轮数（每轮一次 `IDENTIFY`；见 [`Isp::connect`]）。
pub const CONNECT_ROUNDS: usize = 4;
/// 一轮里 `IDENTIFY` 的次数（UART 上第一包可能被吃掉）。
pub const IDENTIFY_ATTEMPTS: usize = 2;
/// 应答 data 的上限（防呆：真应答最长也就是配置区 + 一小段数据）。
pub const MAX_RESPONSE_DATA: usize = 4096;

// ───────────────────────────── 帧构造 ─────────────────────────────

/// 请求帧的校验和：**从 `cmd` 起、到 data 末字节止**逐字节相加（u8 回绕）。
///
/// 出处：`wchisp-transport-serial.rs:115`（`raw.iter().fold(0u8, |acc, &val| acc.wrapping_add(val))`）
/// 与 `cok-wch_if_uart.c:77-79`（`for(int i=2; i<(len+5); i++)sum += buf[i];` —— 即跳过 `57 AB`）。
pub fn checksum(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |acc, &b| acc.wrapping_add(b))
}

/// **请求帧**：`0x57 0xAB` ＋ `cmd` ＋ `len`(u16 LE) ＋ data ＋ checksum
/// （`wchisp-transport-serial.rs:110-120`；`cokpoweehu-wch-isp-wch_if_uart.c:67-83`）。
pub fn request_frame(cmd: u8, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(6 + data.len());
    out.extend_from_slice(&REQ_PREFIX);
    out.push(cmd);
    out.extend_from_slice(&(data.len() as u16).to_le_bytes());
    out.extend_from_slice(data);
    // 校验和覆盖 cmd / len / data —— 也就是除前两个字节以外的全部（出处见函数文档）。
    out.push(checksum(&out[2..]));
    out
}

/// `IDENTIFY` 的 data：`device_id` ＋ `device_type` ＋ `"MCU ISP & WCH.CN"`
/// （`wchisp-protocol.rs:147-158`）。`device_id`/`device_type` 填 `0` 也能拿到真值
/// （两个独立实现都这么发：`cok-main.c:100`、`wchisp-flashing.rs:27`）。
pub fn identify_data(device_id: u8, device_type: u8) -> Vec<u8> {
    let mut d = Vec::with_capacity(IDENTIFY_LEN);
    d.push(device_id);
    d.push(device_type);
    d.extend_from_slice(IDENTIFY_MAGIC);
    d
}

/// `READ_CONFIG`：data = 掩码 u16 LE（`wchisp-protocol.rs:205-208`、`cok-main.c:110-118`）。
pub fn read_config_data(mask: u16) -> Vec<u8> {
    mask.to_le_bytes().to_vec()
}

/// `ERASE`：data = 扇区数 u32 LE（`wchisp-protocol.rs:171-175`）。
pub fn erase_data(sectors: u32) -> Vec<u8> {
    sectors.to_le_bytes().to_vec()
}

/// `PROGRAM` / `VERIFY`：data = 地址 u32 LE ＋ padding(1) ＋ 载荷
/// （`wchisp-protocol.rs:176-204`）。`len` 字段由 [`request_frame`] 按 data 长度算出来，
/// 因此恒等于 `5 + n`（两个独立实现分别写 `buf.len() - 3` 与 `n + 5`）。
pub fn bulk_data(addr: u32, padding: u8, payload: &[u8]) -> Vec<u8> {
    let mut d = Vec::with_capacity(5 + payload.len());
    d.extend_from_slice(&addr.to_le_bytes());
    d.push(padding);
    d.extend_from_slice(payload);
    d
}

/// `DATA_READ`：data = 地址 u32 LE ＋ 长度 u16 LE（`wchisp-protocol.rs:217-225`）。
pub fn data_read_data(addr: u32, len: u16) -> Vec<u8> {
    let mut d = Vec::with_capacity(6);
    d.extend_from_slice(&addr.to_le_bytes());
    d.extend_from_slice(&len.to_le_bytes());
    d
}

/// `SET_BAUD`：data = 波特率 u32 LE（`wchisp-protocol.rs:264-276`）。
pub fn set_baud_data(baud: u32) -> Vec<u8> {
    baud.to_le_bytes().to_vec()
}

// ───────────────────────────── XOR 密钥与分块 ─────────────────────────────

/// **XOR 密钥**（源码里的 `xor_key`）：`s = Σ UID[0..8]`（u8 回绕）⇒ `key = [s; 8]`、
/// `key[7] += chip_id`。
///
/// 出处：`wchisp-flashing.rs:534-544`（全零密钥种子档）与 `cok-main.c:154-166`
/// （一般式：`xor_key[i] = uid_sum ^ key[种子选择]`，`xor_key[7] = chip_id + xor_key[0]`）。
/// wchisp 用 **30 字节全零**种子（`wchisp-flashing.rs:213`），所以选择规则那一项全是 0，
/// 于是 `key[i] = s`（i<7）、`key[7] = s + chip_id`。
pub fn xor_key(uid: &[u8], chip_id: u8) -> [u8; 8] {
    let s = uid
        .iter()
        .take(UID_LEN)
        .fold(0u8, |acc, &b| acc.wrapping_add(b));
    let mut key = [s; 8];
    key[7] = s.wrapping_add(chip_id);
    key
}

/// 密钥校验和 = 8 字节密钥逐字节相加（`wchisp-flashing.rs:210` 的 `key_checksum`）。
pub fn key_checksum(key: &[u8; 8]) -> u8 {
    checksum(key)
}

/// 把数据逐字节 XOR 密钥（`wchisp-flashing.rs:424`）。
pub fn xor_payload(data: &[u8], key: &[u8; 8]) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, b)| b ^ key[i % 8])
        .collect()
}

/// 一次烧写的分块结果：`(块表, 补齐字节数)`。
///
/// 每块 ≤ [`PROGRAM_CHUNK`]（56 = 8×7）；**末块补到 8 的倍数**，补齐字节取 `0xFF`
/// （即"擦除态"的**原始**内容 —— 它经过 XOR 之后在线上的值是 `0xFF ^ key[i%8]`）。
///
/// 为什么补到 8 的倍数：三个独立实现一致地暗示编程数据按 8 字节对齐
/// （wchisp 用 56、COKPOWEHEU 显式补齐到 8、CH55xtool 固定 56）。**这一条是推断，不是
/// 厂商文档的原文**（见模块头的出处表），补了多少字节在报告里 `padded` 可见。
pub fn write_plan(data: &[u8]) -> (Vec<Vec<u8>>, usize) {
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    let mut padded = 0usize;
    for chunk in data.chunks(PROGRAM_CHUNK) {
        let mut c = chunk.to_vec();
        while c.len() % 8 != 0 {
            c.push(0xFF);
            padded += 1;
        }
        blocks.push(c);
    }
    (blocks, padded)
}

// ───────────────────────────── 应答解析 ─────────────────────────────

/// 解析一个**完整**的应答帧（含 `55 AA` 前缀与末尾校验和），返回 data 部分。
///
/// 逐字段检查并在出错时**说清是哪一层**（由调用方转成 `E9322` + 稳定 `reason`）：
/// 前缀、回显的 `cmd`、`len` 与实收字节数、校验和。
pub fn parse_response(raw: &[u8], expect_cmd: u8) -> Result<Vec<u8>, String> {
    if raw.len() < 5 {
        return Err(format!(
            "应答只有 {} 个字节，连 `55 AA cmd 00 len` 都不够：{}",
            raw.len(),
            hex(raw)
        ));
    }
    if raw[0..2] != RESP_PREFIX {
        return Err(format!(
            "应答前缀不是 `55 AA`（收到 {}）—— 多半是设备不对、或者线上还有别的字节",
            hex(&raw[0..2])
        ));
    }
    if raw[2] != expect_cmd {
        return Err(format!(
            "应答回显的命令码是 0x{:02X}，期望 0x{expect_cmd:02X}（应答错位）",
            raw[2]
        ));
    }
    if raw[3] != 0x00 {
        return Err(format!(
            "应答的第 4 个字节应当是 0x00（收到 0x{:02X}）",
            raw[3]
        ));
    }
    let len = u16::from_le_bytes([raw[4], raw[5]]) as usize;
    if raw.len() != len + 7 {
        return Err(format!(
            "应答长度字段说 data = {len} 字节，整帧应当是 {} 字节，实际收到 {}",
            len + 7,
            raw.len()
        ));
    }
    let sum = checksum(&raw[2..raw.len() - 1]);
    if sum != raw[raw.len() - 1] {
        return Err(format!(
            "应答校验和对不上：算出 0x{sum:02X}，帧里写 0x{:02X}",
            raw[raw.len() - 1]
        ));
    }
    Ok(raw[6..raw.len() - 1].to_vec())
}

// ───────────────────────────── 会话 ─────────────────────────────

/// `IDENTIFY` 的结果（`wchisp-flashing.rs:26-34`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// 真 `chip_id`（`data[0]`）。
    pub chip_id: u8,
    /// 真 `device_type`（`data[1]`）。
    pub device_type: u8,
}

/// `READ_CONFIG` 的结果：`data[0..2]` 是**回显的掩码**，配置字从 `data[2]` 起。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigInfo {
    /// 芯片回显的掩码（与请求不一致就点名 —— `cok-main.c:124-128`）。
    pub mask: u16,
    /// 配置字（`data[2..]`）。
    pub words: Vec<u8>,
}

impl ConfigInfo {
    /// Bootloader 版本 4 字节（`wchisp-flashing.rs:50-51`）。
    pub fn bootloader_version(&self) -> Option<[u8; 4]> {
        let raw = self.words.get(CFG_BTVER_OFFSET..CFG_BTVER_OFFSET + 4)?;
        let mut v = [0u8; 4];
        v.copy_from_slice(raw);
        Some(v)
    }

    /// 芯片 UID（CH59x 是 8 字节；`wchisp-flashing.rs:63` ＋ `device.rs:264-270`）。
    pub fn uid(&self) -> Option<Vec<u8>> {
        self.words
            .get(CFG_UID_OFFSET..CFG_UID_OFFSET + UID_LEN)
            .map(<[u8]>::to_vec)
    }

    /// 配置字的十六进制写法（报告里贴出来）。
    pub fn words_hex(&self) -> String {
        hex(&self.words)
    }
}

/// 一条 WCH ISP 会话（协议层状态机）。
///
/// 公开动作**顺序固定**：
/// ① [`Isp::connect`]（有界重试的 `IDENTIFY`，等不到就点名"没进下载模式"）
/// → ② [`Isp::read_config`]（拿 UID：XOR 密钥要用它）
/// → ③ 具体动作（`isp_key` ＋ `erase` / `program` / `verify` / `data_read`，最后 `isp_end`）。
pub struct Isp<T: Transport> {
    link: T,
    sent: Vec<u8>,
    received: Vec<u8>,
    frames: Vec<Frame>,
}

impl<T: Transport> Isp<T> {
    /// 用一条传输建一个会话。
    pub fn new(link: T) -> Isp<T> {
        Isp {
            link,
            sent: Vec::new(),
            received: Vec::new(),
            frames: Vec::new(),
        }
    }

    /// 取回底层传输（`--baud` 切换后要重开串口时用得上）。
    pub fn transport(&mut self) -> &mut T {
        &mut self.link
    }

    /// **换一条传输，保留字节账**：`SET_BAUD` 之后重开串口就是这条路。
    pub fn rebind(&mut self, link: T) {
        self.link = link;
    }

    /// 本会话**发往设备**的全部字节。
    pub fn sent(&self) -> &[u8] {
        &self.sent
    }

    /// 本会话从设备收到的全部字节（**原始**，报告里贴出来供离线复核）。
    pub fn received(&self) -> &[u8] {
        &self.received
    }

    /// 收到的字节的十六进制写法。
    pub fn received_hex(&self) -> String {
        hex(&self.received)
    }

    /// 发出去的字节的十六进制写法。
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

    /// 写一串字节（失败点名 `E9322` / `reason = io`）。
    fn wr(&mut self, bytes: &[u8], what: &str) -> Result<(), ErrInfo> {
        self.record_sent(bytes);
        self.link
            .write_all(bytes)
            .map_err(|e| op_failed(what, "io", format!("写 {what} 时传输层失败：{e}")))
    }

    /// 读满 `n` 个字节（不足即点名 `reason = timeout`，并如实报告收了多少）。
    fn rd(&mut self, n: usize, what: &str, timeout: Duration) -> Result<Vec<u8>, ErrInfo> {
        let mut buf = vec![0u8; n];
        if let Err(e) = self.link.read_exact(&mut buf, timeout) {
            let got = match &e {
                TransportError::Timeout { got, .. } => *got,
                TransportError::Io(_) => 0,
            };
            self.record_got(&buf[..got.min(n)]);
            return Err(match e {
                TransportError::Timeout { .. } => op_failed(
                    what,
                    "timeout",
                    format!(
                        "{what}：等了 {} ms 只收到 {got}/{n} 个字节 —— 芯片没在 ISP 下载模式、\
                         或者 `--port` 指错了设备、或者串口被别的程序占用",
                        timeout.as_millis()
                    ),
                ),
                TransportError::Io(m) => op_failed(what, "io", format!("{what}：读串口失败：{m}")),
            });
        }
        self.record_got(&buf);
        Ok(buf)
    }

    /// 发一条命令并收一个应答（**帧头 → 长度 → data → 校验和**，逐层点名）。
    ///
    /// `data_window` 是"这次最多读多少 data"（真应答不可能超过它；超了就说明线不对）。
    fn xfer(
        &mut self,
        cmd: u8,
        data: &[u8],
        what: &str,
        timeout: Duration,
        data_window: usize,
    ) -> Result<Vec<u8>, ErrInfo> {
        self.begin(what);
        let req = request_frame(cmd, data);
        self.wr(&req, what)?;
        // 帧头 2 字节（55 AA）
        let head = self.rd(2, what, timeout)?;
        if head != RESP_PREFIX {
            return Err(op_failed(
                what,
                "unexpected-byte",
                format!(
                    "{what}：应答的前两个字节不是 `55 AA`（收到 {}）—— 这不是 WCH ISP 的应答；\
                     确认芯片真的进了下载模式（**每型号的进法**见芯片包里 `[boot.wch-isp]` 的 \
                     `activation`，绝不套用别的型号），且 `--port` 是那颗芯片的串口",
                    hex(&head)
                ),
            )
            .with_detail("got", Value::str(hex(&head))));
        }
        // 命令 + 0x00 + len(u16 LE)
        let hdr = self.rd(4, what, timeout)?;
        let len = u16::from_le_bytes([hdr[2], hdr[3]]) as usize;
        if len > data_window {
            return Err(op_failed(
                what,
                "length",
                format!("{what}：应答说 data = {len} 字节，超过本次允许的 {data_window} —— 线不对"),
            ));
        }
        let mut raw = Vec::with_capacity(2 + 4 + len + 1);
        raw.extend_from_slice(&head);
        raw.extend_from_slice(&hdr);
        let tail = self.rd(len + 1, what, timeout)?;
        raw.extend_from_slice(&tail);
        let parsed = parse_response(&raw, cmd).map_err(|m| {
            let reason = if m.contains("校验和") {
                "checksum"
            } else {
                "unexpected-byte"
            };
            op_failed(what, reason, format!("{what}：{m}"))
        })?;
        Ok(parsed)
    }

    /// 检查"状态字"型应答（`ERASE` / `PROGRAM` / `VERIFY` / `ISP_END`）：`data[0..2]` 必须
    /// 都是 `0`（`cok-main.c:184-187`、`:207-214`；`wchisp-flashing.rs:452` 对 VERIFY
    /// 只查 `data[0]`，这里按更严的那份查两个字节）。
    fn expect_ok(&self, what: &str, data: &[u8]) -> Result<(), ErrInfo> {
        if data.len() < 2 {
            return Err(op_failed(
                what,
                "length",
                format!(
                    "{what}：应答 data 只有 {} 字节，连 2 字节状态字都不够",
                    data.len()
                ),
            ));
        }
        if data[0] != 0 || data[1] != 0 {
            return Err(op_failed(
                what,
                "nack",
                format!("{what}：芯片回了非 0 状态字 {}", hex(&data[0..2])),
            )
            .with_detail("status", Value::str(hex(&data[0..2]))));
        }
        Ok(())
    }

    // ── 动作 ──

    /// 发一次 `IDENTIFY`（不重试）。
    pub fn identify(&mut self) -> Result<Identity, ErrInfo> {
        let data = self.xfer(
            CMD_IDENTIFY,
            &identify_data(0, 0),
            "identify",
            IDENTIFY_TIMEOUT,
            64,
        )?;
        if data.len() < 2 {
            return Err(op_failed(
                "identify",
                "length",
                format!(
                    "identify：应答 data 只有 {} 字节（要 chip_id ＋ device_type）",
                    data.len()
                ),
            ));
        }
        Ok(Identity {
            chip_id: data[0],
            device_type: data[1],
        })
    }

    /// **进下载模式**：有界重试的 `IDENTIFY`（[`CONNECT_ROUNDS`] × [`IDENTIFY_ATTEMPTS`]）。
    ///
    /// 等不到就点名 `E9322` + `reason = download-mode`。**进法本身是每型号事实**：
    /// 协议层只给通用自查（TX/RX/波特率/`--port`），具体步骤由调用方从芯片包
    /// `[boot.wch-isp]` 的 `activation` 补上（CH592 是 PB22 → 上电/复位，CH32V003 是
    /// `FLASH_STATR.MODE` + 软复位，两者不同）。**有界**：总次数固定，
    /// 所以不会卡死（假串口下这条路径的墙钟时间被断言在 2 秒以内）。
    pub fn connect(&mut self, expect: Option<(u8, u8)>) -> Result<Identity, ErrInfo> {
        let mut last: Option<ErrInfo> = None;
        for _round in 0..CONNECT_ROUNDS {
            for _attempt in 0..IDENTIFY_ATTEMPTS {
                match self.identify() {
                    Ok(id) => {
                        if let Some((chip_id, device_type)) = expect {
                            if id.chip_id != chip_id || id.device_type != device_type {
                                return Err(op_failed(
                                    "identify",
                                    "chip-id",
                                    format!(
                                        "芯片回的是 chip_id = 0x{:02X} / device_type = 0x{:02X}，\
                                         而芯片包声明的是 chip_id = 0x{chip_id:02X} / \
                                         device_type = 0x{device_type:02X} —— **拒绝继续**\
                                         （本后端不套用别的型号的每型号事实）",
                                        id.chip_id, id.device_type
                                    ),
                                )
                                .with_detail("wantChipId", Value::int(i64::from(chip_id)))
                                .with_detail("gotChipId", Value::int(i64::from(id.chip_id)))
                                .with_detail("wantDeviceType", Value::int(i64::from(device_type)))
                                .with_detail(
                                    "gotDeviceType",
                                    Value::int(i64::from(id.device_type)),
                                ));
                            }
                        }
                        return Ok(id);
                    }
                    Err(e) => last = Some(e),
                }
            }
        }
        Err(download_mode_failed(format!(
            "发了 {} 次 IDENTIFY（{} 轮 × {} 次）都没等到 WCH ISP 的应答。\
             **怎么进 BootLoader 是每型号事实**（CH592 是「PB22 接地 → 上电/复位 → 松开」，\
             CH32V003 **没有下载引脚**）⇒ 由调用方按芯片包 `[boot.wch-isp]` 的 `activation` \
             给出步骤，这里不写死任何一个型号的引脚。串口侧先自查：串口线接芯片的 TX/RX \
             并共地、115200 8N1、`--port` 指对设备（`zl probe list --format json` 的 \
             result.serialPorts 是候选）。最后一次的报错：{}",
            CONNECT_ROUNDS * IDENTIFY_ATTEMPTS,
            CONNECT_ROUNDS,
            IDENTIFY_ATTEMPTS,
            last.map(|e| e.message).unwrap_or_default()
        )))
    }

    /// 读配置（`READ_CONFIG`）：掩码回显不对就点名（不拿错位的字节当配置）。
    pub fn read_config(&mut self, mask: u16) -> Result<ConfigInfo, ErrInfo> {
        let data = self.xfer(
            CMD_READ_CONFIG,
            &read_config_data(mask),
            "read-config",
            COMMAND_TIMEOUT,
            MAX_RESPONSE_DATA,
        )?;
        if data.len() < 2 {
            return Err(op_failed(
                "read-config",
                "length",
                format!(
                    "read-config：应答 data 只有 {} 字节（要 2 字节掩码回显）",
                    data.len()
                ),
            ));
        }
        let got = u16::from_le_bytes([data[0], data[1]]);
        if got != mask {
            return Err(op_failed(
                "read-config",
                "length",
                format!(
                    "read-config：芯片回显的掩码是 0x{got:04X}，请求的是 0x{mask:04X} —— \
                     应答错位，配置字不能信"
                ),
            )
            .with_detail("wantMask", Value::int(i64::from(mask)))
            .with_detail("gotMask", Value::int(i64::from(got))));
        }
        Ok(ConfigInfo {
            mask: got,
            words: data[2..].to_vec(),
        })
    }

    /// `ISP_KEY`：送密钥种子（本实现用 **30 字节全零**，与 wchisp 同），
    /// 返回芯片答的密钥校验和；调用方拿它跟本地算的 [`key_checksum`] 对照。
    pub fn isp_key(&mut self, seed: &[u8]) -> Result<u8, ErrInfo> {
        let data = self.xfer(
            CMD_ISP_KEY,
            seed,
            "isp-key",
            COMMAND_TIMEOUT,
            MAX_RESPONSE_DATA,
        )?;
        if data.is_empty() {
            return Err(op_failed(
                "isp-key",
                "length",
                "isp-key：应答 data 是空的（要 1 字节密钥校验和）".to_string(),
            ));
        }
        Ok(data[0])
    }

    /// 擦除 `sectors` 个扇区（`ERASE`）。少于 [`MIN_ERASE_SECTORS`] 由调用方钳到下限。
    pub fn erase(&mut self, sectors: u32) -> Result<(), ErrInfo> {
        let data = self.xfer(CMD_ERASE, &erase_data(sectors), "erase", ERASE_TIMEOUT, 64)?;
        self.expect_ok("erase", &data)
    }

    /// 写一块（`PROGRAM`）：`payload` 是**已经 XOR 过**的字节，`padding` 内容无关。
    pub fn program_chunk(&mut self, addr: u32, padding: u8, payload: &[u8]) -> Result<(), ErrInfo> {
        let what = format!("program 0x{addr:08X}");
        let data = self.xfer(
            CMD_PROGRAM,
            &bulk_data(addr, padding, payload),
            &what,
            PROGRAM_TIMEOUT,
            64,
        )?;
        self.expect_ok(&what, &data)
    }

    /// 比对一块（`VERIFY`）：**比对在芯片里做**（返回状态字），不是读回逐字节。
    pub fn verify_chunk(&mut self, addr: u32, padding: u8, payload: &[u8]) -> Result<(), ErrInfo> {
        let what = format!("verify 0x{addr:08X}");
        let data = self.xfer(
            CMD_VERIFY,
            &bulk_data(addr, padding, payload),
            &what,
            PROGRAM_TIMEOUT,
            64,
        )?;
        self.expect_ok(&what, &data)
    }

    /// 读 **DataFlash** 的一段（`DATA_READ`；一次 ≤ [`MAX_DATA_READ`]）。
    ///
    /// **CodeFlash 读不了**：这套协议没有那条命令（模块头第 1 条边界）。
    pub fn data_read(&mut self, addr: u32, len: usize) -> Result<Vec<u8>, ErrInfo> {
        if len > MAX_DATA_READ {
            return Err(op_failed(
                "data-read",
                "length",
                format!("data-read：一次最多读 {MAX_DATA_READ} 字节（请求 {len}）"),
            ));
        }
        let what = format!("data-read 0x{addr:04X} {len} B");
        let data = self.xfer(
            CMD_DATA_READ,
            &data_read_data(addr, len as u16),
            &what,
            COMMAND_TIMEOUT,
            64,
        )?;
        if data.len() < 2 + len {
            return Err(op_failed(
                &what,
                "length",
                format!(
                    "{what}：应答 data 只有 {} 字节（要 2 字节前缀 + {len} 字节数据）",
                    data.len()
                ),
            ));
        }
        Ok(data[2..2 + len].to_vec())
    }

    /// `ISP_END`：`reason = 1` 是按 WCH 工具的口径"复位并跑用户程序"。
    pub fn isp_end(&mut self, reason: u8) -> Result<(), ErrInfo> {
        let data = self.xfer(CMD_ISP_END, &[reason], "isp-end", COMMAND_TIMEOUT, 64)?;
        // 有的引导版本在这一步直接复位，应答可能不全 ⇒ 状态字缺了也当成功，
        // 但**不静默**：报告里由调用方写明 reason。这里只在拿到 2 字节时校验。
        if data.len() >= 2 {
            self.expect_ok("isp-end", &data)?;
        }
        Ok(())
    }

    /// `SET_BAUD`：返回 `true` 表示芯片接受（`data[0] != 0xFE`）。
    ///
    /// **注意**：接受之后**必须重开串口**（[`Isp::rebind`]）才能继续通信
    /// （`wchisp-transport-serial.rs:90-104`）。这条重开路径**真机未验证**，
    /// 所以本轮 CLI **不用**它（`--baud` 非 115200 点名 `E9320`）。
    pub fn set_baud(&mut self, baud: u32) -> Result<bool, ErrInfo> {
        let data = self.xfer(
            CMD_SET_BAUD,
            &set_baud_data(baud),
            "set-baud",
            COMMAND_TIMEOUT,
            64,
        )?;
        if data.is_empty() {
            return Err(op_failed(
                "set-baud",
                "length",
                "set-baud：应答 data 是空的（要 1 字节标记）".to_string(),
            ));
        }
        Ok(data[0] != SET_BAUD_UNSUPPORTED)
    }
}

/// 打不开串口 → `E9321`（`--port` 指的设备不可用）。
pub fn open_port(port: &str, baud: u32) -> Result<SerialTransport, ErrInfo> {
    SerialTransport::open_8n1(port, baud).map_err(|e| {
        hardware_absent(
            port,
            format!(
                "{e}；WCH ISP 串口下载需要：① 芯片先进 BootLoader（**每型号的进法不同** —— \
                 见芯片包 `[boot.wch-isp]` 的 `activation`：CH592 是「PB22 接地 → 上电/复位 → \
                 松开」，CH32V003 是「`FLASH_STATR.MODE` + 软复位」或冷上电）；② 串口线接芯片的 \
                 **TX/RX** 并共地（引脚同样在芯片包的 `serial_tx`/`serial_rx`）；\
                 ③ 115200 8N1；④ `--port` 指对设备（`zl probe list --format json` 的 \
                 result.serialPorts 是候选）。"
            ),
        )
    })
}

/// 进不了下载模式 ⇒ `E9322` + `reason = download-mode`（与另两个串口后端同一套口径）。
pub fn download_mode_failed(note: String) -> ErrInfo {
    let d = Diagnostic::new("E9322").arg("what", "wch-isp").note(note);
    ErrInfo::from_diagnostic(ErrKind::OperationFailed, d)
        .with_detail("reason", Value::str("download-mode"))
        .with_detail("what", Value::str("wch-isp"))
}

/// `E9322` 操作失败 + 稳定 `detail.reason` —— **给 CLI 的一层公开包装**
/// （`reason` 的取值集合与另两条串口线一致，见 `spec/probes.md` §5）。
pub fn isp_failed(what: &str, reason: &str, note: String) -> ErrInfo {
    match reason {
        "download-mode" => download_mode_failed(note),
        other => op_failed(what, other, note),
    }
}

/// **把芯片包里的每型号事实补进错误提示**（`E9321` 串口打不开 / `E9322` 等不到 BootLoader 都走它）。
///
/// 为什么需要：这两条错误的"下一步怎么办"是**每型号**事实 —— CH592 是「PB22 接地 → 上电/复位
/// → 松开」，CH32V003 **没有下载引脚**（`FLASH_STATR.MODE` + 软复位，或冷上电）。协议层写死
/// 任何一个型号的引脚，对另一个型号就是**假步骤**。所以协议层只说通用自查，具体步骤从芯片包
/// `[boot.wch-isp]` 的 `activation` / `serial_tx` / `serial_rx` 来。
///
/// note 是**追加**不是替换：协议层那几句通用自查（接线/波特率/`--port`）仍然有用。
fn with_entry_steps(mut e: ErrInfo, boot: &zl_pkg::ChipBootIsp) -> ErrInfo {
    let variant = if boot.variant.is_empty() {
        "(未写 variant)"
    } else {
        &boot.variant
    };
    let note = format!(
        "芯片包 `[boot.wch-isp]`（{variant}）给出的每型号条件：**进下载模式 = {}**；\
         串口 = {} {}(TX)/{}(RX)、{} 8N1；芯片标识 = chip_id 0x{:02X} / device_type 0x{:02X}。",
        boot.activation,
        boot.serial_port,
        boot.serial_tx,
        boot.serial_rx,
        crate::DEFAULT_BAUD,
        boot.chip_id,
        boot.device_type
    );
    e.notes.push(note);
    let list: Vec<Value> = e.notes.iter().cloned().map(Value::Str).collect();
    e.detail.insert("notes".to_string(), Value::List(list));
    e
}

// ─────────────────── 命令面：WCH ISP 串口下载（Step 3 / A27 从 `zl` 搬来）───────────────────
//
// 这一段的判据与措辞**逐字**从 `crates/zl/src/probe.rs` 搬来，只换了「参数从哪来」
// （`Args` → [`Request`]）与「共享小工具在哪」（`zl` 的私有函数 → `zl_probe_core::session`）。
// 内核（`zl`）不再认识 WCH 的任何一条规则：它只查注册表、按标签分发。

use zl_probe_core::facts::ChipInfo;
use zl_probe_core::report::Report;
use zl_probe_core::serial_bootloader;
use zl_probe_core::session::{self, Request};

// ─────────────────── WCH 的 ISP 串口下载（`protocol = "wch-isp"`）───────────────────

/// `backend = "serial-bootloader"` + `protocol = "wch-isp"`：**WCH（CH59x 等）的 ISP 下载协议**。
///
/// 与 AN3155（STM32，留在 `zl-probe-core`）、ESP32-C3 ROM（`zl-esp-rom`，独立 crate）**共用同一套
/// 命令面、同一份 `Report`、同一批错误码**，差别只有线上跑的帧格式（`57 AB` 请求 /
/// `55 AA` 应答，见 [`crate`] 的模块头那张出处表）。
///
/// 动手之前的顺序（一条都不能少）：
/// ① `--port` 给了没有（用法错 `E9309`）→ ② `--baud`（非 115200 ⇒ `E9320`，**不静默假装切了**）
/// → ③ 芯片包的 `[boot.wch-isp]`（缺就 `E9320` + `missing = boot.wch-isp`）
/// → ④ Flash 范围（`flash_len` 拿不到就 `E9304`，**不跳过**）→ ⑤ 产物存在、是 `.bin`（`E9303`）
/// → ⑥ `--dry-run` 到此为止（**连串口都不打开**）→ ⑦ 才开串口（打不开 ⇒ `E9321`）。
pub fn run(req: &Request<'_>, chip: Option<&ChipInfo>, report: &mut Report) -> Result<(), ErrInfo> {
    let cap_name = req.cap;
    // 串口设备没有序列号可读：`serial` 一律 null（**拿不到就是不知道**，不编）
    report.probe.serial = None;
    report.probe.present = serial_bootloader::present(req.port).0;

    // ① 端口
    let Some(port) = req.port.map(str::to_string) else {
        return Err(session::diag_usage(
            "WCH 的 ISP 串口下载需要 --port <串口设备>",
            Some(
                "串口线接芯片的 **TX/RX** 并共地（**具体引脚是每型号事实**：芯片包 \
                 `[boot.wch-isp]` 的 `serial_tx`/`serial_rx`，例：CH592 = PA9/PA8、\
                 CH32V003 = PD5/PD6）；`zl probe list --format json` 的 \
                 result.serialPorts 是候选口。"
                    .to_string(),
            ),
        ));
    };
    if req.serial.is_some() {
        eprintln!(
            "提示：串口下载用 `--port` 选串口设备，`--serial` 不适用（串口设备没有序列号）—— 已忽略。"
        );
    }

    // ② 波特率：**只跑 115200**（协议默认；`wchisp` 也是先按 115200 打开，再可选 SET_BAUD）。
    //    SET_BAUD 的帧已实现并有逐字节断言，但"切完重开串口"这条路径**真机未验证** ⇒ 点名，
    //    不静默假装切成功。
    let baud = req.baud.unwrap_or(crate::DEFAULT_BAUD);
    if baud != crate::DEFAULT_BAUD {
        return Err(serial_bootloader::backend_unsupported(
            format!(
                "本后端的串口下载只跑 {} 8N1（协议默认）；请求的是 {baud}。`SET_BAUD (0xC5)` 的帧\
                 已经实现并有逐字节断言，但『改完波特率重新打开串口』这条路径**真机未验证** ⇒ \
                 不静默假装切成功（既不换档也不悄悄继续用 115200）。请去掉 `--baud`。",
                crate::DEFAULT_BAUD
            ),
            "set-baud-reopen",
            &chip
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "(未知)".into()),
        ));
    }
    // ③ 芯片事实：WCH ISP 的**每型号**条件（ch32-rs/wchisp 的 devices + WCH 官方评估板说明书）
    let Some(chip) = chip else {
        return Err(serial_bootloader::backend_unsupported(
            "没有找到芯片包（当前目录的清单里没有 chip.toml 依赖）：WCH ISP 的**每型号**事实\
             （`device_type` / `chip_id` / 进下载模式的引脚 / 串口引脚）来自 ch32-rs/wchisp 的 \
             devices/*.yaml 与 WCH 官方评估板说明书 —— 拿不到就不猜、不套用别的型号。\
             先在清单里依赖这颗芯片的包（例：`wch/ch592f`）。"
                .to_string(),
            "chip-package",
            "(未知)",
        ));
    };
    report.target.chip = Some(chip.name.clone());
    report.target.core = chip.cpu.clone();
    let Some(boot) = chip.boot_isp.clone().filter(|b| b.is_complete()) else {
        let have = match &chip.boot_isp {
            Some(b) => format!(
                "现有字段：device_type=0x{:02X} chip_id=0x{:02X} download_pin={:?} serial={:?} tx={:?} rx={:?} source={:?}",
                b.device_type,
                b.chip_id,
                b.download_pin,
                b.serial_port,
                b.serial_tx,
                b.serial_rx,
                b.source
            ),
            None => "芯片包里没有 [boot.wch-isp] 段".to_string(),
        };
        return Err(serial_bootloader::backend_unsupported(
            format!(
                "芯片包 `{}` 没有可用的 `[boot.wch-isp]`（WCH ISP 的每型号事实）：{have} —— \
                 这些数字来自 ch32-rs/wchisp 的 devices/0x22-CH59x.yaml 与 WCH 官方\
                 《CH592EVT Evaluation Board Manual》§4，本后端拿不到就不猜、不套用别的型号\
                 （CH591 是 chip_id 0x91、CH592 是 0x92，混了就是烧错芯片）。补齐后再跑。",
                chip.name
            ),
            "boot.wch-isp",
            &chip.name,
        ));
    };
    report.set("ispFactsSource", Value::str(boot.source.clone()));
    report.set("deviceType", Value::int(i64::from(boot.device_type)));
    report.set("expectedChipId", Value::int(i64::from(boot.chip_id)));
    report.set("variant", Value::str(boot.variant.clone()));
    report.set("downloadPin", Value::str(boot.download_pin.clone()));
    report.set("resetPin", Value::str(boot.reset_pin.clone()));
    report.set("peripheral", Value::str(boot.serial_port.clone()));
    report.set("txPin", Value::str(boot.serial_tx.clone()));
    report.set("rxPin", Value::str(boot.serial_rx.clone()));
    report.set("activation", Value::str(boot.activation.clone()));
    if let Some(over) = req.chip {
        // `--chip` 只是显示名：每型号事实来自芯片包，绝不用它去换一套 chip_id
        report.set("chipOverride", Value::str(over));
        eprintln!(
            "提示：`--chip {over}` 只作显示；WCH ISP 的事实来自芯片包 `{}` 的 [boot.wch-isp]（不套用别的型号）。",
            chip.name
        );
    }
    report.step("check-chip-facts", true, 0);

    // ④ Flash 范围：**不跳过**（拿不到范围就无法证明产物落在 Flash 里）
    if chip.len == 0 {
        return Err(session::outside_flash(format!(
            "芯片包 `{}` 没有 Flash 范围（flash_origin/flash_len）：WCH 的 ISP 后端**不跳过**\
             范围检查 —— 没有范围就无法证明产物落在 CodeFlash 里（不猜容量、不套用同族型号）",
            chip.name
        )));
    }

    // ⑤ 产物（`flash` / `verify` 吃 `.bin`）
    let mut artifact: Vec<u8> = Vec::new();
    if matches!(cap_name, "flash" | "verify") {
        // 判据（存在 / 是 `.bin` / 非空）在 `session::Request::require_bin` 里只有一份；
        // 提示语是本协议自己的措辞。
        let (path, bytes) = req.require_bin(
            "WCH ISP 按字节写：只吃 `.bin`",
            "—— 用 `zl build` 产出 app.bin",
        )?;
        artifact = bytes;
        report.set("artifact", Value::str(path.display().to_string()));
        report.set("bytes", Value::int(artifact.len() as i64));
    }

    // 范围：地址取 `--addr`（缺省 0 = CodeFlash 起点，wchisp 也是从 0 开始写）
    let addr = req.addr.unwrap_or(0);
    let (blocks, padded) = crate::write_plan(&artifact);
    let written = artifact.len() + padded;
    if !artifact.is_empty() {
        let end = u64::from(addr) + written as u64;
        // **ISP 的地址是片内偏移**（`wchisp-flashing.rs:218-223`：`let mut address = 0x0;` 逐块
        // 递增，与芯片的 CPU 侧基址无关）⇒ 范围按 `flash_len`（窗口长度）比，不拿
        // `flash_origin` 一起加：CH59x 的 origin 是 0，加了看不出差别；CH32V003 是
        // `0x08000000`，加进去就等于把 16 KB 的窗口放大到 128 MB（越界写入会被放行）。
        if end > u64::from(chip.len) {
            return Err(session::outside_flash(format!(
                "写入区间（片内偏移）0x{addr:08X}..0x{end:08X}（产物 {} B，末块补齐 {padded} B \
                 ⇒ 共 {written} B）超出 `{}` 的 CodeFlash 窗口 0x00000000..0x{:08X}（{} B；\
                 CPU 侧 0x{:08X} 起）—— WCH 的 ISP 后端**不跳过**范围检查",
                artifact.len(),
                chip.name,
                chip.len,
                chip.len,
                chip.origin
            )));
        }
    }
    report.target.addr = Some(addr);
    if !artifact.is_empty() {
        report.target.size = Some(artifact.len() as u32);
    }
    report.step("check-range", true, 0);

    // **按范围擦做不到**（ERASE 只接受"扇区数"，没有"从哪个扇区开始"）⇒ 动手之前就点名，
    // 而且 `--dry-run` 也必须点名（不能打印一个做不到的计划）。
    if cap_name == "erase" && (req.addr.is_some() || req.len.is_some()) {
        return Err(serial_bootloader::backend_unsupported(
            "ERASE (0xA4) 只接受『扇区数』：按范围擦（`--addr/--len`）做不到 —— WCH ISP 的擦除\
             没有「从哪个扇区开始」这个参数。去掉 --addr/--len 就是整片 CodeFlash 擦除。"
                .to_string(),
            "range-erase",
            &chip.name,
        ));
    }

    // `read` 的地址/长度也可以走位置参数（`zl probe read <地址> <长度>`，与另两个后端同一套命令面）
    let (addr, read_len) = if cap_name == "read" {
        let addr = match (req.addr, req.positionals.get(1)) {
            (Some(v), _) => v,
            (None, Some(p)) => session::parse_u32_hex("read 的地址", p)
                .map_err(|m| session::diag_usage(&m, None))?,
            (None, None) => 0,
        };
        let len = match (req.len, req.positionals.get(2)) {
            (Some(v), _) => v,
            (None, Some(p)) => session::parse_u32_hex("read 的长度", p)
                .map_err(|m| session::diag_usage(&m, None))?,
            (None, None) => 0,
        };
        report.target.addr = Some(addr);
        report.target.size = Some(len);
        (addr, len)
    } else {
        (addr, 0)
    };

    // ⑥ `--dry-run`：只打印计划，**连串口都不打开**
    if req.dry_run {
        let plan = wch_isp_plan(
            cap_name,
            &boot,
            &port,
            baud,
            addr,
            artifact.len(),
            &blocks,
            padded,
            chip,
        );
        report.set("dryRun", Value::bool(true));
        report.set("backend", Value::str("serial-bootloader"));
        report.set("protocol", Value::str("wch-isp"));
        report.set("port", Value::str(port.clone()));
        report.set("baud", Value::int(baud as i64));
        report.set("frame", Value::str("8N1"));
        report.set("addr", Value::str(format!("0x{addr:08X}")));
        report.set("chunks", Value::int(blocks.len() as i64));
        report.set("padded", Value::int(padded as i64));
        report.set("plan", Value::str(plan.clone()));
        report.step("dry-run", true, 0);
        if req.text {
            println!("将执行：{plan}");
        }
        return Ok(());
    }

    // ⑦ 开串口：打不开就是"探针不在"（`E9321` / `hardware-absent`，退出码 3）
    let t = std::time::Instant::now();
    let link = match crate::open_port(&port, baud) {
        Ok(l) => l,
        Err(e) => {
            report.step("open-port", false, t.elapsed().as_millis() as u64);
            // 每型号的进法/引脚从芯片包来（协议层不写死任何一个型号）
            return Err(with_entry_steps(e, &boot));
        }
    };
    report.step("open-port", true, t.elapsed().as_millis() as u64);
    report.probe.present = true;

    // ⑧ 跑动作（协议层每个失败都带 `detail.reason`；**无论成败都把每帧字节账写进报告**）
    let mut isp = crate::Isp::new(link);
    let res = wch_isp_session(
        &mut isp, cap_name, &boot, addr, &artifact, &blocks, padded, chip.len, read_len, report,
    );
    wch_isp_frames(report, &isp, &port, baud, chip, artifact.len(), padded);
    res
}

/// 会话本体：有界重试的 `IDENTIFY` → 认芯片 → 读配置（拿 UID）→ `ISP_KEY` → 动作。
///
/// 单独一个函数是为了**失败也留下字节账**（与另两条串口线同一条规矩）。
#[allow(clippy::too_many_arguments)]
fn wch_isp_session(
    isp: &mut crate::Isp<serial_bootloader::SerialTransport>,
    cap_name: &str,
    boot: &zl_pkg::ChipBootIsp,
    addr: u32,
    artifact: &[u8],
    blocks: &[Vec<u8>],
    padded: usize,
    chip_len: u32,
    read_len: u32,
    report: &mut Report,
) -> Result<(), ErrInfo> {
    let t = std::time::Instant::now();
    let id = match isp.connect(Some((boot.chip_id, boot.device_type))) {
        Ok(id) => id,
        // 等不到 BootLoader：把**这颗芯片**的进法补进提示（不拿 CH592 的 PB22 顶）
        Err(e) => return Err(with_entry_steps(e, boot)),
    };
    report.step("enter-download-mode", true, t.elapsed().as_millis() as u64);
    report.set("chipId", Value::int(i64::from(id.chip_id)));
    report.set("deviceType", Value::int(i64::from(id.device_type)));
    report.step("identify", true, 0);

    // 读配置：XOR 密钥要用 UID（`wchisp-flashing.rs:535-544`）
    let t = std::time::Instant::now();
    let cfg = isp.read_config(crate::CFG_MASK_ALL)?;
    report.step("read-config", true, t.elapsed().as_millis() as u64);
    report.set("configMask", Value::str(format!("0x{:04X}", cfg.mask)));
    report.set("configWords", Value::str(cfg.words_hex()));
    let btver = cfg.bootloader_version();
    if let Some(v) = btver {
        report.set(
            "bootloaderVersion",
            Value::str(format!(
                "{:02X}.{:02X}.{:02X}.{:02X}",
                v[0], v[1], v[2], v[3]
            )),
        );
    }
    let uid = cfg.uid().unwrap_or_default();
    report.set("chipUid", Value::str(session::hex_upper(&uid)));
    report.set("uidBytes", Value::int(uid.len() as i64));

    // `ISP_KEY`：30 字节全零种子（wchisp 同款），芯片答的校验和与本地算的**对照**
    let t = std::time::Instant::now();
    let key = crate::xor_key(&uid, id.chip_id);
    let want = crate::key_checksum(&key);
    let got = isp.isp_key(&[0u8; 30])?;
    report.step("isp-key", true, t.elapsed().as_millis() as u64);
    report.set(
        "xorKey",
        Value::str(
            key.iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(" "),
        ),
    );
    report.set("xorKeyChecksum", Value::str(format!("0x{got:02X}")));
    report.set(
        "xorKeyChecksumExpected",
        Value::str(format!("0x{want:02X}")),
    );
    if got != want {
        return Err(crate::isp_failed(
            "isp-key",
            "nack",
            format!(
                "ISP_KEY 的密钥校验和对不上：芯片答 0x{got:02X}，本地按 UID 算出来是 0x{want:02X}；\
                 配置字里的 UID 是 {} —— 不拿对不上的密钥去烧（那会写进一堆错字节）",
                session::hex_upper(&uid)
            ),
        ));
    }

    match cap_name {
        "flash" | "verify" => {
            if artifact.is_empty() {
                return Err(session::err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[],
                    Some(format!("{cap_name}：缺产物")),
                ));
            }
            if cap_name == "flash" {
                // 擦除：扇区数 = 覆盖到最后一个字节所需的扇区数，下限 8（`wchisp-device.rs:223-229`）
                let sectors = ((addr + artifact.len() as u32).div_ceil(crate::SECTOR_LEN))
                    .max(crate::MIN_ERASE_SECTORS);
                let t = std::time::Instant::now();
                isp.erase(sectors)?;
                report.step("erase", true, t.elapsed().as_millis() as u64);
                report.set("eraseSectors", Value::int(i64::from(sectors)));
                report.set(
                    "minEraseSectors",
                    Value::int(i64::from(crate::MIN_ERASE_SECTORS)),
                );

                let mut at = addr;
                let t = std::time::Instant::now();
                for (i, chunk) in blocks.iter().enumerate() {
                    let payload = crate::xor_payload(chunk, &key);
                    isp.program_chunk(at, 0x00, &payload).map_err(|e| {
                        crate::isp_failed(
                            "program",
                            "nack",
                            format!(
                                "PROGRAM 第 {} 块（0x{at:08X}，{} B）失败：{}",
                                i + 1,
                                chunk.len(),
                                e.message
                            ),
                        )
                    })?;
                    at += chunk.len() as u32;
                }
                // **收尾空写**：`wchisp-flashing.rs:227-228` 的原文说这一步是烧写成功的必要条件
                isp.program_chunk(at, 0x00, &[])?;
                report.step("program", true, t.elapsed().as_millis() as u64);
                report.set("written", Value::int((artifact.len() + padded) as i64));
                report.set("artifactBytes", Value::int(artifact.len() as i64));
                report.set("chunks", Value::int(blocks.len() as i64));
                report.set("padded", Value::int(padded as i64));
                report.set("programChunk", Value::int(crate::PROGRAM_CHUNK as i64));
                report.set("finalEmptyWrite", Value::bool(true));
            }

            // 比对：`flash` 烧完立刻核一遍，`verify` 只核不烧。**比对在芯片里做**。
            let t = std::time::Instant::now();
            let mut at = addr;
            let mut mism = 0usize;
            for chunk in blocks.iter() {
                let payload = crate::xor_payload(chunk, &key);
                if isp.verify_chunk(at, 0x00, &payload).is_err() {
                    mism += 1;
                }
                at += chunk.len() as u32;
            }
            report.step("verify", true, t.elapsed().as_millis() as u64);
            report.set("verifyMethod", Value::str("wch-isp-chip-verify"));
            report.set("verifyNote", Value::str(
                "VERIFY (0xA6) 的比对**在芯片里做**（逐块 56 B，芯片回状态字）。这套协议**没有**\
                 读 CodeFlash 的命令（唯一的读命令 DATA_READ 读的是 DataFlash）⇒ 读回逐字节对账\
                 做不到，readbackChecked 如实写 false。",
            ));
            report.set("readbackChecked", Value::bool(false));
            report.set("readbackNote", Value::str(
                "CodeFlash 读不回来：WCH ISP 协议里没有读 CodeFlash 的命令（wchisp 的 dump_eeprom \
                 走的是 DATA_READ，读 DataFlash）。",
            ));
            report.set("mismatches", Value::int(mism as i64));
            if mism > 0 {
                return Err(crate::isp_failed(
                    "verify",
                    "nack",
                    format!(
                        "芯片内部比对有 {mism} 块不匹配（共 {} 块）：擦除后重新烧一次，\
                         还不行就检查产物是不是这一版",
                        blocks.len()
                    ),
                ));
            }
        }
        "reset" => {
            let t = std::time::Instant::now();
            isp.isp_end(crate::ISP_END_RESET)?;
            report.step("reset", true, t.elapsed().as_millis() as u64);
            report.set("reset", Value::str("run"));
            report.set("resetReason", Value::int(i64::from(crate::ISP_END_RESET)));
            report.set(
                "resetNote",
                Value::str("ISP_END 0xA2 reason=1（复位并跑用户程序）；flash 能力**不跳转**，跳转只在这里。"),
            );
        }
        "read" => {
            let len = read_len;
            if len == 0 {
                return Err(session::diag_usage(
                    "read 需要长度（`--len <十六进制>` 或第二个位置参数）",
                    Some("例：zl probe read 0 32 --probe zhul/wch-isp --port <串口>".to_string()),
                ));
            }
            let mut out: Vec<u8> = Vec::with_capacity(len as usize);
            let mut at = addr;
            let t = std::time::Instant::now();
            while out.len() < len as usize {
                let want = (len as usize - out.len()).min(crate::MAX_DATA_READ);
                let part = isp.data_read(at, want)?;
                out.extend_from_slice(&part);
                at += part.len() as u32;
                if part.is_empty() {
                    break;
                }
            }
            report.step("data-read", true, t.elapsed().as_millis() as u64);
            report.set("region", Value::str("data-flash"));
            report.set("addr", Value::str(format!("0x{addr:04X}")));
            report.set("len", Value::int(out.len() as i64));
            report.set("bytes", Value::str(session::hex_upper(&out)));
            report.set("readNote", Value::str(
                "DATA_READ (0xAB) 读的是**DataFlash**（芯片内部数据区），地址是区域偏移（0 起算）；\
                 CodeFlash 读不了（协议里没有那条命令）。",
            ));
        }
        "erase" => {
            let sectors = (chip_len.div_ceil(crate::SECTOR_LEN)).max(crate::MIN_ERASE_SECTORS);
            let t = std::time::Instant::now();
            isp.erase(sectors)?;
            report.step("erase", true, t.elapsed().as_millis() as u64);
            report.set("erased", Value::str("all"));
            report.set("eraseSectors", Value::int(i64::from(sectors)));
        }
        other => {
            return Err(session::err(
                ErrKind::CapabilityNotSupported,
                "E9308",
                &[("want", other)],
                Some(format!(
                    "WCH 的 ISP 后端不做 `{other}`（只有 flash / verify / reset / read / erase）"
                )),
            ));
        }
    }
    Ok(())
}

/// `--dry-run` 的计划（**不开串口**也要说清每一条帧）。
#[allow(clippy::too_many_arguments)]
fn wch_isp_plan(
    cap_name: &str,
    boot: &zl_pkg::ChipBootIsp,
    port: &str,
    baud: u32,
    addr: u32,
    artifact_len: usize,
    blocks: &[Vec<u8>],
    padded: usize,
    chip: &ChipInfo,
) -> String {
    let head = format!(
        "serial-bootloader（wch-isp，{} chip_id 0x{:02X}/device_type 0x{:02X}）在 {port} @ {baud} 8N1，\
         串口 {} {}(TX)/{}(RX)，CodeFlash {} B（CPU 侧 0x{:08X} 起；ISP 的地址是**片内偏移**，0 = 起点）",
        if boot.variant.is_empty() {
            "WCH"
        } else {
            &boot.variant
        },
        boot.chip_id,
        boot.device_type,
        boot.serial_port,
        boot.serial_tx,
        boot.serial_rx,
        chip.len,
        chip.origin
    );
    // **进法逐字来自芯片包**（`activation`）：CH592 是「PB22 接地 → 上电/复位 → 松开」，
    // CH32V003 没有下载引脚（`FLASH_STATR.MODE` + 软复位 / 冷上电）—— 这里不许写死一个型号。
    let enter = format!(
        "进下载模式（{}）→ IDENTIFY A1 12 00 → READ_CONFIG A7 02 00 1F 00\
         （拿 UID）→ ISP_KEY A3 1E 00（30 字节全零种子）",
        boot.activation
    );
    match cap_name {
        "flash" => format!(
            "{head}：{enter} → ERASE A4（{} 个扇区 × 1024 B）→ PROGRAM A5 ×{}（每块 {} B，末块补齐 {padded} B）\
             → 收尾空写 → VERIFY A6 ×{}（**比对在芯片里做**）—— 产物 {artifact_len} B @ 0x{addr:08X}；\
             **不跳转**（跳转是 `reset`）",
            (u64::from(addr) + artifact_len as u64)
                .div_ceil(u64::from(crate::SECTOR_LEN))
                .max(u64::from(crate::MIN_ERASE_SECTORS)),
            blocks.len(),
            crate::PROGRAM_CHUNK,
            blocks.len()
        ),
        "verify" => format!(
            "{head}：{enter} → VERIFY A6 ×{}（**比对在芯片里做**；CodeFlash 读不回来）—— 产物 {artifact_len} B @ 0x{addr:08X}",
            blocks.len()
        ),
        "reset" => {
            format!("{head}：{enter} → ISP_END A2 01 00 01（复位并跑用户程序）—— 不读不写 Flash")
        }
        "read" => {
            format!("{head}：{enter} → DATA_READ AB 06 00（**只读 DataFlash**，一次 ≤ 58 B）")
        }
        "erase" => format!("{head}：{enter} → ERASE A4（整片 CodeFlash）"),
        other => format!("{head}：{other}"),
    }
}

/// 把这一会话的**每一帧字节**写进报告（`result.frames` / `sentBytes` / `receivedBytes` /
/// `rawResponse`）—— 与另两条串口线同一份措辞，长帧由 [`zl_probe_core::serial_bootloader::Frame`]
/// 的 `summary` 显式截断。
#[allow(clippy::too_many_arguments)]
fn wch_isp_frames(
    report: &mut Report,
    isp: &crate::Isp<serial_bootloader::SerialTransport>,
    port: &str,
    baud: u32,
    chip: &ChipInfo,
    artifact_len: usize,
    padded: usize,
) {
    report.set("protocol", Value::str("wch-isp"));
    report.set("port", Value::str(port));
    report.set("baud", Value::int(baud as i64));
    report.set("frame", Value::str("8N1"));
    report.set("flashLen", Value::int(chip.len as i64));
    report.set("flashOrigin", Value::str(format!("0x{:08X}", chip.origin)));
    report.set("artifactBytes", Value::int(artifact_len as i64));
    report.set("padded", Value::int(padded as i64));
    report.set(
        "frames",
        Value::List(isp.frame_summaries().into_iter().map(Value::str).collect()),
    );
    report.set("sentBytes", Value::int(isp.sent().len() as i64));
    report.set("receivedBytes", Value::int(isp.received().len() as i64));
    // **原始应答字节**：允许离线复核（"协议真的通"这件事不必只靠一句结论）
    report.set("rawResponse", Value::str(isp.received_hex()));
    report.set("rawRequest", Value::str(isp.sent_hex()));
    report.set(
        "framesSource",
        Value::str("ch32-rs/wchisp（入库副本见 packages/probe/zhul/wch-isp/vendor/）"),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    // ── 固定向量：**按文档手算**，不从实现抄（下面每个向量的算法都写在注释里）──

    /// `IDENTIFY`：`57 AB` ＋ `A1` ＋ `12 00` ＋ `00 00` ＋ 16 字节魔数 ＋ 校验和。
    /// 校验和：`0xA1+0x12+0+0+0x4D+0x43+0x55+0x20+0x49+0x53+0x50+0x20+0x26+0x20+0x57+0x43+0x48+0x2E+0x43+0x4E`
    /// 逐字节 u8 回绕 = `0xAB`。
    #[test]
    fn identify_frame_is_byte_for_byte_documented() {
        let want: Vec<u8> = vec![
            0x57, 0xAB, 0xA1, 0x12, 0x00, 0x00, 0x00, 0x4D, 0x43, 0x55, 0x20, 0x49, 0x53, 0x50,
            0x20, 0x26, 0x20, 0x57, 0x43, 0x48, 0x2E, 0x43, 0x4E, 0xAB,
        ];
        assert_eq!(request_frame(CMD_IDENTIFY, &identify_data(0, 0)), want);
        // 长度字段 = 18 = 0x12（device_id + device_type + 16 字节魔数）
        assert_eq!(IDENTIFY_LEN, 0x12);
    }

    /// `READ_CONFIG`：`57 AB A7 02 00 1F 00` ＋ 校验和 `0xA7+0x02+0x1F = 0xC8`。
    #[test]
    fn read_config_and_erase_and_isp_end_frames() {
        assert_eq!(
            request_frame(CMD_READ_CONFIG, &read_config_data(CFG_MASK_ALL)),
            vec![0x57, 0xAB, 0xA7, 0x02, 0x00, 0x1F, 0x00, 0xC8]
        );
        // ERASE 8 个扇区：A4 04 00 08 00 00 00，校验和 0xA4+4+8 = 0xB0
        assert_eq!(
            request_frame(CMD_ERASE, &erase_data(8)),
            vec![0x57, 0xAB, 0xA4, 0x04, 0x00, 0x08, 0x00, 0x00, 0x00, 0xB0]
        );
        // ISP_END reason=1：A2 01 00 01，校验和 0xA2+1+1 = 0xA4
        assert_eq!(
            request_frame(CMD_ISP_END, &[ISP_END_RESET]),
            vec![0x57, 0xAB, 0xA2, 0x01, 0x00, 0x01, 0xA4]
        );
        // ISP_KEY 30 字节全零：A3 1E 00 ＋ 30×00，校验和 0xA3+0x1E = 0xC1
        let frame = request_frame(CMD_ISP_KEY, &[0u8; 30]);
        assert_eq!(&frame[0..5], &[0x57, 0xAB, 0xA3, 0x1E, 0x00]);
        assert_eq!(frame.len(), 5 + 30 + 1);
        assert_eq!(*frame.last().unwrap(), 0xC1);
    }

    /// `PROGRAM` / `VERIFY`：`len = 5 + n`（地址 4 ＋ padding 1 ＋ 数据 n），
    /// 数据**逐字节 XOR 密钥**；`padding` 内容无关（这里用 `0x00`）。
    #[test]
    fn program_and_verify_frames_carry_address_padding_and_xored_data() {
        let key = [0u8; 8]; // 全零密钥：XOR 是恒等，便于手算
        let payload = xor_payload(&[0xAA, 0xBB], &key);
        // len = 7（5 + 2）：A5 07 00 | 00 00 00 00 | 00 | AA BB
        // 校验和 0xA5+0x07+0xAA+0xBB = 0x11
        assert_eq!(
            request_frame(CMD_PROGRAM, &bulk_data(0, 0x00, &payload)),
            vec![
                0x57, 0xAB, 0xA5, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAA, 0xBB, 0x11
            ]
        );
        // VERIFY 同布局，只换命令码：校验和 0xA6+0x07+0xAA+0xBB = 0x12
        assert_eq!(
            request_frame(CMD_VERIFY, &bulk_data(0, 0x00, &payload)),
            vec![
                0x57, 0xAB, 0xA6, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xAA, 0xBB, 0x12
            ]
        );
        // 地址 0x00001000、padding 0x37、载荷 4 字节 ⇒ len = 9
        let f = request_frame(CMD_PROGRAM, &bulk_data(0x1000, 0x37, &[1, 2, 3, 4]));
        assert_eq!(f[3], 0x09);
        assert_eq!(f[4], 0x00);
        assert_eq!(&f[5..9], &[0x00, 0x10, 0x00, 0x00]);
        assert_eq!(f[9], 0x37);
    }

    /// `DATA_READ`：`AB 06 00 | 00 00 00 00 | 04 00`，校验和 `0xAB+6+4 = 0xB5`。
    /// `SET_BAUD 1_000_000`：`C5 04 00 | 40 42 0F 00`，校验和 `0xC5+4+0x40+0x42+0x0F = 0x5A`。
    #[test]
    fn data_read_and_set_baud_frames() {
        assert_eq!(
            request_frame(CMD_DATA_READ, &data_read_data(0, 4)),
            vec![
                0x57, 0xAB, 0xAB, 0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0xB5
            ]
        );
        assert_eq!(
            request_frame(CMD_SET_BAUD, &set_baud_data(1_000_000)),
            vec![0x57, 0xAB, 0xC5, 0x04, 0x00, 0x40, 0x42, 0x0F, 0x00, 0x5A]
        );
    }

    /// 应答解析：`55 AA` ＋ `cmd` ＋ `00` ＋ `len` ＋ data ＋ 校验和。
    /// 校验和覆盖 `cmd` / `00` / `len` / data（`wchisp-transport-serial.rs:151-157`）。
    #[test]
    fn response_parser_checks_every_field() {
        // 55 AA A1 00 02 00 92 22 | 校验和 A1+00+02+00+92+22 = 0x57
        let ok = [0x55, 0xAA, 0xA1, 0x00, 0x02, 0x00, 0x92, 0x22, 0x57];
        assert_eq!(parse_response(&ok, CMD_IDENTIFY).unwrap(), vec![0x92, 0x22]);
        // 前缀错
        let mut bad = ok;
        bad[1] = 0xAB;
        assert!(
            parse_response(&bad, CMD_IDENTIFY)
                .unwrap_err()
                .contains("前缀")
        );
        // 回显命令码错
        let mut bad = ok;
        bad[2] = 0xA4;
        assert!(
            parse_response(&bad, CMD_IDENTIFY)
                .unwrap_err()
                .contains("命令码")
        );
        // 长度字段与实际长度不符
        let mut bad = ok;
        bad[4] = 0x03;
        assert!(
            parse_response(&bad, CMD_IDENTIFY)
                .unwrap_err()
                .contains("长度字段")
        );
        // 校验和错
        let mut bad = ok;
        bad[8] = 0x00;
        assert!(
            parse_response(&bad, CMD_IDENTIFY)
                .unwrap_err()
                .contains("校验和")
        );
    }

    /// XOR 密钥：UID `01..08` 的和是 `0x24` ⇒ 密钥 = `24 24 24 24 24 24 24 B6`
    /// （末字节 `0x24 + chip_id 0x92 = 0xB6`），校验和 `0xB2`。
    #[test]
    fn xor_key_matches_the_documented_rule() {
        let uid: Vec<u8> = (1..=8).collect();
        let key = xor_key(&uid, 0x92);
        assert_eq!(key, [0x24, 0x24, 0x24, 0x24, 0x24, 0x24, 0x24, 0xB6]);
        assert_eq!(key_checksum(&key), 0xB2);
        // 逐字节 XOR：第 i 个字节用 key[i % 8]
        assert_eq!(
            xor_payload(
                &[0x00, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0x00],
                &key
            ),
            vec![0x24, 0xDB, 0x24, 0x24, 0x24, 0x24, 0x24, 0x49, 0x24]
        );
    }

    /// 分块：每块 ≤ 56、**末块补到 8 的倍数**（补 `0xFF`，即擦除态），`written` 可见补齐量。
    #[test]
    fn write_plan_pads_the_last_block_to_eight_bytes() {
        let data: Vec<u8> = (0..57u8).collect();
        let (blocks, padded) = write_plan(&data);
        assert_eq!(blocks.len(), 2, "57 字节 = 56 + 1");
        assert_eq!(blocks[0].len(), 56);
        assert_eq!(blocks[1].len(), 8, "1 字节补到 8");
        assert_eq!(padded, 7);
        assert_eq!(blocks[1][0], 56);
        assert_eq!(&blocks[1][1..], &[0xFF; 7]);
        // 56 的倍数不补
        let (blocks, padded) = write_plan(&[0u8; 112]);
        assert_eq!(blocks.len(), 2);
        assert_eq!(padded, 0);
        // 空产物：没有任何块（收尾的那次空 PROGRAM 由调用方发）
        let (blocks, padded) = write_plan(&[]);
        assert!(blocks.is_empty());
        assert_eq!(padded, 0);
    }

    // ── 假串口：不碰真硬件 ──────────────────────────────────────────────

    /// 脚本化串口：读的是预先塞进去的字节流（读光了就是超时），写记账。
    struct FakeIsp {
        stream: VecDeque<u8>,
        sent: Vec<u8>,
    }

    impl FakeIsp {
        fn new(stream: &[u8]) -> FakeIsp {
            FakeIsp {
                stream: stream.iter().copied().collect(),
                sent: Vec::new(),
            }
        }
    }

    impl Transport for FakeIsp {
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

    /// 造一个应答帧（测试用的**独立**编帧器：与实现分开写，免得"实现错了测试一起错"）。
    fn reply(cmd: u8, data: &[u8]) -> Vec<u8> {
        let mut pkt = vec![0x55, 0xAA, cmd, 0x00];
        pkt.extend_from_slice(&(data.len() as u16).to_le_bytes());
        pkt.extend_from_slice(data);
        let sum = pkt[2..].iter().fold(0u8, |a, &b| a.wrapping_add(b));
        pkt.push(sum);
        pkt
    }

    /// 取 `detail.reason` 的原文（脚本按它分支，不解析中文消息）。
    fn reason_of(e: &ErrInfo) -> String {
        match e.detail.get("reason").map(|v| v.to_json()) {
            Some(zl_json::Json::Str(s)) => s,
            other => format!("{other:?}"),
        }
    }

    /// **进不了下载模式 ⇒ 点名 `E9322` + `reason = download-mode`**，note 里给
    /// 经核实的操作步骤（PB22/上电/复位），而且**有界**（不卡死）。
    #[test]
    fn connect_without_a_chip_names_download_mode() {
        let mut isp = Isp::new(FakeIsp::new(&[]));
        let t0 = std::time::Instant::now();
        let e = isp
            .connect(Some((0x92, 0x22)))
            .expect_err("空串口不可能连上");
        assert!(
            t0.elapsed() < Duration::from_secs(2),
            "有界重试跑了 {:?}（说明某处没有上限）",
            t0.elapsed()
        );
        assert_eq!(e.code, "E9322");
        assert!(reason_of(&e).contains("download-mode"));
        let notes = e.notes.join("\n");
        // 协议层**不写死一个型号的引脚**：只说通用自查 + 「每型号见芯片包 activation」。
        assert!(notes.contains("每型号"), "要点名每型号事实：{notes}");
        assert!(
            notes.contains("activation"),
            "要指向芯片包的 facts：{notes}"
        );
        assert!(notes.contains("115200"), "要给串口自查：{notes}");
        // 次数**有界且正好**：4 轮 × 2 次
        let n = isp.frames().iter().filter(|f| f.name == "identify").count();
        assert_eq!(n, CONNECT_ROUNDS * IDENTIFY_ATTEMPTS);
        assert_eq!(
            isp.sent().len(),
            CONNECT_ROUNDS
                * IDENTIFY_ATTEMPTS
                * request_frame(CMD_IDENTIFY, &identify_data(0, 0)).len()
        );
    }

    /// **每型号的进法从芯片包来**：`with_entry_steps` 把 `activation`/串口/芯片标识追加进
    /// notes，而且 CH32V003 的提示里**不出现** CH592 的 PB22/PA9（混型号就是烧错芯片）。
    ///
    /// 这一条对应「进 ISP 的方式必须有原文」：协议层只负责**搬**芯片包的 facts，不负责编。
    #[test]
    fn entry_steps_come_from_the_chip_package_not_from_the_protocol_layer() {
        let v003 = zl_pkg::ChipBootIsp {
            mcu_type: 0x11,
            device_type: 0x21,
            chip_id: 0x30,
            variant: "CH32V003F4P6".into(),
            download_pin: "无".into(),
            reset_pin: "PD7".into(),
            serial_port: "USART1".into(),
            serial_tx: "PD5".into(),
            serial_rx: "PD6".into(),
            activation: "① FLASH_STATR.MODE=1 后软复位；② 或断电再上电（START_MODE）".into(),
            source: "devices/0x21-CH32V00x.yaml".into(),
        };
        let e = with_entry_steps(download_mode_failed("等不到应答".into()), &v003);
        let notes = e.notes.join("\n");
        assert!(notes.contains("FLASH_STATR.MODE"), "{notes}");
        assert!(notes.contains("PD5(TX)/PD6(RX)"), "{notes}");
        assert!(notes.contains("chip_id 0x30"), "{notes}");
        // 协议层那句通用自查**还在**（追加不是覆盖）
        assert!(notes.contains("等不到应答"), "{notes}");
        assert!(
            !notes.contains("PB22"),
            "CH32V003 的提示里不许出现 CH592 的 PB22：{notes}"
        );

        // 同一段代码对 CH59x 仍然给出 PB22/PA9（既有行为不变）
        let ch59x = zl_pkg::ChipBootIsp {
            mcu_type: 0x12,
            device_type: 0x22,
            chip_id: 0x92,
            variant: "CH592".into(),
            download_pin: "PB22".into(),
            reset_pin: "PB23".into(),
            serial_port: "UART1".into(),
            serial_tx: "PA9".into(),
            serial_rx: "PA8".into(),
            activation: "PB22 接地 → 上电/复位 → 松开".into(),
            source: "devices/0x22-CH59x.yaml".into(),
        };
        let notes2 = with_entry_steps(download_mode_failed("x".into()), &ch59x)
            .notes
            .join("\n");
        assert!(
            notes2.contains("PB22") && notes2.contains("PA9(TX)/PA8(RX)"),
            "{notes2}"
        );
    }

    /// 应答对了就认出芯片；`chip_id`/`device_type` 不符**点名拒绝**（`reason = chip-id`）。
    #[test]
    fn identify_reads_chip_id_and_rejects_a_mismatch() {
        let stream = reply(CMD_IDENTIFY, &[0x92, 0x22]);
        let mut isp = Isp::new(FakeIsp::new(&stream));
        let id = isp.connect(Some((0x92, 0x22))).unwrap();
        assert_eq!(
            id,
            Identity {
                chip_id: 0x92,
                device_type: 0x22
            }
        );

        let mut isp = Isp::new(FakeIsp::new(&stream));
        let e = isp
            .connect(Some((0x91, 0x22)))
            .expect_err("CH591 的 id 不该放行");
        assert_eq!(e.code, "E9322");
        assert!(reason_of(&e).contains("chip-id"));
        assert!(e.notes.join("\n").contains("拒绝继续"));
    }

    /// `READ_CONFIG`：掩码回显 + 配置字布局（BTVER 在 +12、UID 在 +16）。
    #[test]
    fn read_config_returns_mask_words_btver_and_uid() {
        let mut cfg = vec![0x1F, 0x00];
        cfg.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // RESERVED
        cfg.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // WPROTECT
        cfg.extend_from_slice(&0x4FFF_0FD5u32.to_le_bytes()); // USER_CFG
        cfg.extend_from_slice(&[0x00, 0x02, 0x00, 0x00]); // BTVER
        cfg.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]); // UID
        let mut isp = Isp::new(FakeIsp::new(&reply(CMD_READ_CONFIG, &cfg)));
        let info = isp.read_config(CFG_MASK_ALL).unwrap();
        assert_eq!(info.mask, CFG_MASK_ALL);
        assert_eq!(info.bootloader_version(), Some([0x00, 0x02, 0x00, 0x00]));
        assert_eq!(info.uid(), Some(vec![1, 2, 3, 4, 5, 6, 7, 8]));
        assert!(info.words_hex().starts_with("FF FF FF FF"));

        // 掩码回显不一致 ⇒ 点名（不拿错位的字节当配置字）
        let mut bad = vec![0x07, 0x00];
        bad.extend_from_slice(&[0u8; 8]);
        let mut isp = Isp::new(FakeIsp::new(&reply(CMD_READ_CONFIG, &bad)));
        let e = isp.read_config(CFG_MASK_ALL).expect_err("掩码不符必须点名");
        assert!(e.notes.join("\n").contains("掩码"));
    }

    /// 状态字型应答：`ERASE` / `PROGRAM` / `VERIFY` 回非 0 就点名 `reason = nack`。
    #[test]
    fn non_zero_status_words_are_named() {
        for (cmd, call) in [(CMD_ERASE, 0u8), (CMD_PROGRAM, 1), (CMD_VERIFY, 2)] {
            let mut isp = Isp::new(FakeIsp::new(&reply(cmd, &[0x01, 0x00])));
            let e = match call {
                0 => isp.erase(8).expect_err("非 0 状态字必须点名"),
                1 => isp
                    .program_chunk(0, 0, &[0])
                    .expect_err("非 0 状态字必须点名"),
                _ => isp
                    .verify_chunk(0, 0, &[0])
                    .expect_err("非 0 状态字必须点名"),
            };
            assert_eq!(e.code, "E9322");
            assert!(reason_of(&e).contains("nack"), "{}", e.notes.join("\n"));
            assert!(e.detail.contains_key("status"));
        }
        // 全 0 就是成功
        let mut isp = Isp::new(FakeIsp::new(&reply(CMD_ERASE, &[0x00, 0x00])));
        isp.erase(8).unwrap();
    }

    /// 半截应答 ⇒ `reason = timeout`（并如实报告收了多少），不卡死。
    #[test]
    fn a_truncated_response_names_timeout() {
        let full = reply(CMD_IDENTIFY, &[0x92, 0x22]);
        let mut isp = Isp::new(FakeIsp::new(&full[..4]));
        let t0 = std::time::Instant::now();
        let e = isp.identify().expect_err("半截应答不是成功");
        assert!(t0.elapsed() < Duration::from_secs(2));
        assert_eq!(e.code, "E9322");
        assert!(reason_of(&e).contains("timeout"));
    }

    /// 前缀不对 ⇒ `reason = unexpected-byte`（附 `got`）。
    #[test]
    fn a_wrong_preamble_names_unexpected_byte() {
        let mut isp = Isp::new(FakeIsp::new(&[0x00, 0x11, 0x22, 0x33]));
        let e = isp.identify().expect_err("前缀不对不该当成功");
        assert!(reason_of(&e).contains("unexpected-byte"));
        assert!(e.detail.contains_key("got"));
    }

    /// `DATA_READ` 只吐请求的字节数，并且**拒绝超过一次上限**的请求。
    #[test]
    fn data_read_is_bounded_and_strips_the_prefix() {
        let mut payload = vec![0x00, 0x00];
        payload.extend_from_slice(&[0xDE, 0xAD, 0xBE, 0xEF]);
        let mut isp = Isp::new(FakeIsp::new(&reply(CMD_DATA_READ, &payload)));
        assert_eq!(isp.data_read(0, 4).unwrap(), vec![0xDE, 0xAD, 0xBE, 0xEF]);
        let mut isp = Isp::new(FakeIsp::new(&[]));
        let e = isp
            .data_read(0, MAX_DATA_READ + 1)
            .expect_err("超上限必须点名");
        assert!(reason_of(&e).contains("length"));
    }

    /// `ISP_KEY`：拿芯片答的校验和与本地算的对照（有出处的那条规则）。
    #[test]
    fn isp_key_returns_the_chip_side_checksum() {
        let uid: Vec<u8> = (1..=8).collect();
        let key = xor_key(&uid, 0x92);
        let mut isp = Isp::new(FakeIsp::new(&reply(CMD_ISP_KEY, &[key_checksum(&key)])));
        assert_eq!(isp.isp_key(&[0u8; 30]).unwrap(), key_checksum(&key));
        // 发出去的帧就是 30 字节全零种子 + 那两条长度/命令字段
        assert_eq!(isp.sent(), &request_frame(CMD_ISP_KEY, &[0u8; 30]));
    }

    /// `ISP_END`：`reason = 1`；这一帧的字节要与固定向量一致（跳转/复位的唯一动作）。
    #[test]
    fn isp_end_sends_the_reset_reason() {
        let mut isp = Isp::new(FakeIsp::new(&reply(CMD_ISP_END, &[0x00, 0x00])));
        isp.isp_end(ISP_END_RESET).unwrap();
        assert_eq!(isp.sent(), &[0x57, 0xAB, 0xA2, 0x01, 0x00, 0x01, 0xA4]);
    }

    /// `SET_BAUD`：芯片答 `0xFE` = 不支持自定义波特率（如实返回 false，不静默）。
    #[test]
    fn set_baud_reports_the_unsupported_marker() {
        let mut isp = Isp::new(FakeIsp::new(&reply(CMD_SET_BAUD, &[SET_BAUD_UNSUPPORTED])));
        assert!(!isp.set_baud(1_000_000).unwrap());
        let mut isp = Isp::new(FakeIsp::new(&reply(CMD_SET_BAUD, &[0x00])));
        assert!(isp.set_baud(1_000_000).unwrap());
    }
}
