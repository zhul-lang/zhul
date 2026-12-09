//! **AVR 的 STK500(v1) 串口烧写后端**（`backend = "serial-bootloader"` + `protocol = "stk500"`）。
//!
//! 这是 AVR 那条「**自己实现、不依赖任何外部工具**」的线：帧由本模块逐字节拼、逐字节核，
//! 不调 `avrdude` / `avr-gcc` / `avr-objcopy` / `stk500` 任何一边的可执行文件；上游实现
//! 只作**事实核对**（入库副本见 `packages/probe/zhul/avr-stk500/vendor/`，逐文件
//! URL + ref + SHA-256 记在同目录 `SOURCE`）。
//!
//! ## 先说清一件事：STK500 **v1** ≠ **v2**
//!
//! Arduino UNO 上的 Optiboot 说的是 STK500 **v1**（Atmel 应用笔记 AVR061 那一套），
//! 帧是「命令 + 参数 + `0x20`」/「`0x14` + 数据 + `0x10`」；而 Microchip 现在公开在
//! `ww1.microchip.com/downloads/en/Appnotes/doc2591.pdf` 上的 **AVR068** 是 **v2**
//! （`0x1B` + 序号 + 长度 + 载荷 + CRC + `0x20`）。两者命令码（`0x30`/`0x55`/`0x64`/`0x74`）
//! 看起来一样，**帧格式完全不同**：按 v2 拼帧去和 Optiboot 握手会直接超时。
//! 本模块实现的是 **v1**（Optiboot），并在测试里逐字节断言这件事。
//!
//! ## 协议事实与出处（**每条都有文件与行号，没有一条凭记忆**）
//!
//! 两份**互相独立**的实现逐字段对上（宿主侧 + 设备侧）：
//!
//! | 事实 | 值 | 出处 |
//! | --- | --- | --- |
//! | 命令码 `GET_SYNC` | `0x30` | `vendor/avrdude-stk500_private.h:36`；`vendor/optiboot.c:925`（`getch()` 后比对 `STK_GET_PARAMETER`…`STK_GET_SYNC` 分支） |
//! | `SET_DEVICE` / `SET_DEVICE_EXT` | `0x42` / `0x45` | `vendor/avrdude-stk500_private.h:41-42`；`vendor/optiboot.c:946-952`（两者都"忽略"：`getNch(20)` / `getNch(5)`） |
//! | `ENTER_PROGMODE` / `LEAVE_PROGMODE` | `0x50` / `0x51` | `vendor/avrdude-stk500_private.h:44-45`；`vendor/optiboot.c:1169`（`STK_LEAVE_PROGMODE`） |
//! | `CHIP_ERASE` | `0x52` | `vendor/avrdude-stk500_private.h:46` |
//! | `LOAD_ADDRESS` | `0x55` | `vendor/avrdude-stk500_private.h:48`；`vendor/avrdude-stk500.c:953-956`；`vendor/optiboot.c:954-957` |
//! | `PROG_PAGE` | `0x64` | `vendor/avrdude-stk500_private.h:56`；`vendor/avrdude-stk500.c:1039-1046`；`vendor/optiboot.c:993-1010` |
//! | `READ_PAGE` | `0x74` | `vendor/avrdude-stk500_private.h:63`；`vendor/avrdude-stk500.c:1104-1109`；`vendor/optiboot.c:1150-1161` |
//! | `READ_SIGN` | `0x75` | `vendor/avrdude-stk500_private.h:64`；`vendor/optiboot.c:1162-1168` |
//! | 应答 `INSYNC` / `OK` / `NOSYNC` | `0x14` / `0x10` / `0x15` | `vendor/avrdude-stk500_private.h:18-23`；`vendor/optiboot.c:1379`（`verifySpace()` 先 `putch(STK_INSYNC)`）、`:1178`（`putch(STK_OK)`）、`:1374`（`getch() != CRC_EOP` ⇒ 不同步） |
//! | 帧结束符 `CRC_EOP` | `0x20` | `vendor/avrdude-stk500_private.h:32`；`vendor/optiboot.c:481`（`GETLENGTH` 只读两字节长度，结束符由 `verifySpace()` 核） |
//! | 请求帧形状 | `cmd` + 参数 + `0x20`（**没有**序号、**没有** CRC） | `vendor/avrdude-stk500.c:892-1000`（`loadaddr`：4 字节 `55 lo hi 20`）、`:1036-1046`（`prog_page`：`64 hi lo 'F' data… 20`）、`:1104-1132`（`read_page`：`74 hi lo 'F' 20` → `14` + 数据 + `10`） |
//! | `LOAD_ADDRESS` 的地址 | **字地址**（字节地址 ÷ 2），**低字节在前** | `vendor/avrdude-stk500.c:896`（`addr /= a_div`，bootloader 的 `a_div = 2`，`:969`）、`:989-991`（`buf[1] = addr & 0xff; buf[2] = (addr >> 8) & 0xff`）；`vendor/optiboot.c:954-963`（`address.bytes[0] = getch(); address.bytes[1] = getch(); address.word *= 2;`） |
//! | `PROG_PAGE` 的长度 | **大端 2 字节、单位是字节** | `vendor/avrdude-stk500.c:1040-1041`（`(block_size >> 8)` 先发）；`vendor/optiboot.c:1001` + `:481`（`len = getch()<<8; len |= getch()`） |
//! | 内存类型字节 | `'F'` = `0x46`（Flash）/ `'E'` = `0x45`（EEPROM） | `vendor/avrdude-stk500.c:1042`（`memchr`，由 `set_memchr_a_div()` 给 `'F'`/`'E'`）；`vendor/optiboot.c:1001`（`desttype = getch()`） |
//! | 收发参数 | **115200 8N1** | `vendor/avrdude-stk500.c:876`（`pinfo.serialinfo.cflags = SERIAL_8N1;`）；Arduino UNO：`uno.upload.speed=115200`（`ArduinoCore-avr/boards.txt` 第 91 行，见 `SOURCE`）；Optiboot 默认 `BAUD_RATE 115200`（`vendor/optiboot.c:397`） |
//! | 进引导的时机 | 复位后等 `GET_SYNC`，超时（默认 1 s，WDT）就跳用户程序 | `vendor/optiboot.c:108-110`（`WDTTIME`：`Bootloader timeout period, in seconds.`） |
//!
//! **拿不到的资料（如实记，不猜）**：
//!
//! * **AVR061 原文拿不到**：`ww1.microchip.com/downloads/en/Appnotes/avr061.pdf` 与
//!   aemDocuments 的两条路径都回 **403**（2026-10-20 实测，见 `SOURCE` §3）。因此 v1 的
//!   "帧形状"不是引一份官方 PDF，而是引**两份能拿到的独立实现**（avrdude 宿主侧 +
//!   Optiboot 设备侧）并逐字段对上；拿到的 `doc2591.pdf` 是 **AVR068 = v2**，只用来证明
//!   "v1/v2 不是同一套帧"，**不拿它当 v1 的依据**。
//!
//! ## 三条硬规矩（与全仓库一致）
//!
//! * **不猜**：页大小 / 波特率 / Flash 起始 / 签名**全部**来自芯片包 `[boot.stk500]`
//!   （`packages/chip/microchip/atmega328p/chip.toml`）；包没声明就点名 `E9320` +
//!   `missing = boot.stk500`，绝不"按 ATmega328P 的 128 B 填一个默认值"；
//! * **不静默**：每条异常路径都带码 + 稳定 `detail.reason`
//!   （`timeout` / `nosync` / `unexpected-byte` / `lo-byte` / `range` / `io`）；
//! * **每帧可查**：[`Session::frames`] 记下**线上**的每一个字节，报告里给 `result.frames`。
//!
//! ## `--dry-run` 的形状
//!
//! 计划里的端口 / 波特率 / 页大小 / 页数 / 地址**一个都不写死**，全部来自芯片包与命令行；
//! 打印成一行「将执行：…」，并同时写进报告的 `result.plan`（json 与 text 同源）。
//!
//! ## 真板实测（2026-10-20，Arduino UNO，`/dev/cu.usbserial-1110`）
//!
//! 一次完整的闪灯示例（`examples/blink-uno`，442 B）在真板上走完的线上字节：
//!
//! ```text
//! 30 20  →  （无应答）        GET_SYNC 第 1 次：打开串口刚拉过 DTR，板子还在复位
//! 30 20  →  （无应答）        第 2 次
//! 30 20  →  （无应答）        第 3 次
//! 30 20  →  14 10             第 4 次才通 —— 这就是 [`Session::sync_with_retry`] 的理由
//! 75 20  →  14 1E 95 0F 10    READ_SIGN：1E 95 0F = 芯片包的签名
//! 50 20  →  14 10             ENTER_PROGMODE
//! 52 20  →  14 10             CHIP_ERASE
//! 55 00 00 20 → 14 10         LOAD_ADDRESS 0x0000（字地址 0）
//! 64 00 80 46 <128 B> 20 → 14 10   PROG_PAGE 第 1 页
//! 55 40 00 20 → 14 10         第 2 页（字地址 0x40 = 字节 0x80）
//! 64 00 80 46 <128 B> 20 → 14 10
//! 55 80 00 20 → 14 10         第 3 页（0x100）
//! 64 00 80 46 <128 B> 20 → 14 10
//! 55 C0 00 20 → 14 10         第 4 页（0x180）
//! 64 00 80 46 <128 B> 20 → 14 10
//! 51 20  →  14 10             LEAVE_PROGMODE：Optiboot 跳用户程序
//! ```
//!
//! 读回校验（`zl probe verify`）每页 `74 00 80 46 20` → `14 <128 B> 10`，
//! **mismatches = 0**（442 B 逐字节相同，末尾补的 70 B 0xFF 也相同）。
//! 之后程序真的跑起来：115200 8N1 每秒一行 `UNO-ALIVE\r\n`，实测周期 0.9984 s。

use std::time::Duration;

use zl_diag::Diagnostic;

use zl_probe_core::backend::Key;
use zl_probe_core::facts::ChipInfo;
use zl_probe_core::report::{ErrInfo, ErrKind, Report, Value};
use zl_probe_core::serial_bootloader::{
    Frame, SerialTransport, Transport, TransportError, hardware_absent, hex, op_failed, present,
};
use zl_probe_core::session::{self, Request};
use zl_probe_core::verify;

/// 后端注册表键：`backend = "serial-bootloader"` + `protocol = "stk500"`。
pub const KEY: Key = Key::new("serial-bootloader", "stk500");

// ───────────────────────── 协议常量（每条都有出处，见模块头那张表） ─────────────────────────

/// `GET_SYNC`（`avrdude-stk500_private.h:36`）。
pub const CMD_GET_SYNC: u8 = 0x30;
/// `SET_DEVICE`（`avrdude-stk500_private.h:41`）。Optiboot 忽略它（`optiboot.c:946`）。
pub const CMD_SET_DEVICE: u8 = 0x42;
/// `SET_DEVICE_EXT`（`avrdude-stk500_private.h:42`）。Optiboot 忽略它（`optiboot.c:950`）。
pub const CMD_SET_DEVICE_EXT: u8 = 0x45;
/// `ENTER_PROGMODE`（`avrdude-stk500_private.h:44`）。
pub const CMD_ENTER_PROGMODE: u8 = 0x50;
/// `LEAVE_PROGMODE`（`avrdude-stk500_private.h:45`）。
pub const CMD_LEAVE_PROGMODE: u8 = 0x51;
/// `CHIP_ERASE`（`avrdude-stk500_private.h:46`）。
pub const CMD_CHIP_ERASE: u8 = 0x52;
/// `LOAD_ADDRESS`（也叫 `SET_ADDRESS`；`avrdude-stk500_private.h:48`）。
pub const CMD_LOAD_ADDRESS: u8 = 0x55;
/// `PROG_PAGE`（`avrdude-stk500_private.h:56`）。
pub const CMD_PROG_PAGE: u8 = 0x64;
/// `READ_PAGE`（`avrdude-stk500_private.h:63`）。
pub const CMD_READ_PAGE: u8 = 0x74;
/// `READ_SIGN`（`avrdude-stk500_private.h:64`）。
pub const CMD_READ_SIGN: u8 = 0x75;
/// 应答：同步上了（`avrdude-stk500_private.h:22`）。
pub const RESP_INSYNC: u8 = 0x14;
/// 应答：成功（`avrdude-stk500_private.h:18`）。
pub const RESP_OK: u8 = 0x10;
/// 应答：没同步上（`avrdude-stk500_private.h:23`）。
pub const RESP_NOSYNC: u8 = 0x15;
/// 帧结束符 `CRC_EOP`（`avrdude-stk500_private.h:32`；**v1 没有 CRC**，这个名字是历史遗留）。
pub const CRC_EOP: u8 = 0x20;
/// 内存类型：Flash（`avrdude-stk500.c:1001` 的 `memchr = 'F'`）。
pub const MEM_FLASH: u8 = b'F';
/// 擦除态字节：末尾补页用它（AVR 的 Flash 擦除后是 `0xFF`，补这个字节不改变内容）。
pub const ERASED: u8 = 0xFF;
/// 缺省波特率：115200（`avrdude-stk500.c:876` 的 8N1 + UNO 的 `uno.upload.speed=115200`）。
pub const DEFAULT_BAUD: u32 = 115_200;
/// 单次读的等待上限（Optiboot 不答就是没进引导 / 线序不对）。
pub const READ_TIMEOUT: Duration = Duration::from_millis(1000);
/// 芯片签名长度（`optiboot.c:1162` 的 `STK_READ_SIGN` 回 3 字节）。
pub const SIGNATURE_LEN: usize = 3;

/// 一个待写的页：**字节地址** + 补齐到页大小的数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// 这一页在 **CPU 地址空间**里的起始（AVR = 0x0000 起算）。
    pub addr: u32,
    /// 页面数据（**已补齐**到页大小：补 `0xFF`，见 [`ERASED`]）。
    pub data: Vec<u8>,
    /// 补齐了多少字节（报告里如实写，不静默）。
    pub padded: usize,
}

/// 把产物切成 STK500 的页：地址**从 `addr` 起按页对齐**，最后一块补 `ERASED` 到页大小。
///
/// 为什么必须补齐：Optiboot 的 `PROG_PAGE` 会把这一页**整页**写进 Flash（`optiboot.c:993-1010`
/// 读满 `length` 个字节再 `do_spm`），短页会让页尾留下上一次的内容。
/// 补 `0xFF` 与"擦除态"一致，因此不改变语义。
pub fn pages(data: &[u8], addr: u32, page_size: u32) -> Vec<Page> {
    let page_size = page_size.max(1) as usize;
    let mut out = Vec::new();
    let mut off = 0usize;
    while off < data.len() {
        let take = page_size.min(data.len() - off);
        let mut chunk = data[off..off + take].to_vec();
        let padded = page_size - take;
        chunk.resize(page_size, ERASED);
        out.push(Page {
            addr: addr + off as u32,
            data: chunk,
            padded,
        });
        off += take;
    }
    out
}

/// `LOAD_ADDRESS` 的载荷：**字地址、低字节在前**（`avrdude-stk500.c:989-991`）。
///
/// 字节地址必须是偶数：AVR 的 `LOAD_ADDRESS` 只收字地址，奇数地址发出去会被设备
/// 右移丢掉最低位（Optiboot `address.word *= 2`），于是写到的位置与你想的差一个字节。
pub fn load_address_payload(byte_addr: u32) -> Result<[u8; 2], String> {
    if byte_addr % 2 != 0 {
        return Err(format!(
            "地址 0x{byte_addr:04X} 是奇数：STK500 的 LOAD_ADDRESS 只收**字地址**\
             （字节地址 ÷ 2，低字节在前，avrdude-stk500.c:989-991）——\
             奇数地址会被设备右移一位，写到的位置与预期差 1 字节"
        ));
    }
    let word = byte_addr / 2;
    Ok([(word & 0xff) as u8, ((word >> 8) & 0xff) as u8])
}

/// `PROG_PAGE` 的载荷：长度（**大端**）+ `'F'` + 数据（`avrdude-stk500.c:1039-1044`）。
pub fn prog_page_payload(data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() > u16::MAX as usize {
        return Err(format!("一页 {} B 超过 65535", data.len()));
    }
    let mut v = Vec::with_capacity(3 + data.len());
    v.push((data.len() >> 8) as u8);
    v.push((data.len() & 0xff) as u8);
    v.push(MEM_FLASH);
    v.extend_from_slice(data);
    Ok(v)
}

/// `READ_PAGE` 的载荷：长度（**大端**）+ `'F'`（`avrdude-stk500.c:1104-1108`）。
pub fn read_page_payload(len: usize) -> Result<[u8; 3], String> {
    if len > u16::MAX as usize {
        return Err(format!("一次读 {len} B 超过 65535"));
    }
    Ok([(len >> 8) as u8, (len & 0xff) as u8, MEM_FLASH])
}

/// 一帧请求的完整字节：`cmd` + 载荷 + `CRC_EOP(0x20)`。
///
/// v1 的请求帧**没有序号、没有 CRC**（序号与 CRC 是 v2 / AVR068 的东西）——
/// 这一点是 avrdude 与 Optiboot 两份实现一致的地方（模块头表格第一、二行）。
pub fn request(cmd: u8, payload: &[u8]) -> Vec<u8> {
    let mut v = Vec::with_capacity(2 + payload.len());
    v.push(cmd);
    v.extend_from_slice(payload);
    v.push(CRC_EOP);
    v
}

// ───────────────────────── 产物：`.bin` 与 **Intel HEX** ─────────────────────────

/// 解析 Intel HEX，返回（起始地址, **连续**字节）。
///
/// 为什么要自己解：`zl build --target zhul/avr` 的产物是**我们自己的** Intel HEX
/// （`zl-cgen-avr::hex`），所以烧写器也得自己读 —— 这条线上不引 `avr-objcopy`、
/// 不调 `srec_cat`。读的一端与写的一端**互相独立地对账**：写出端断言"每条记录求和 ≡ 0"，
/// 这里再独立核一遍校验和，两边都错还能对上的概率可以忽略。
///
/// 只接受**连续**镜像（这正是我们写出端产出的形状）；有空隙/跳地址就点名 ——
/// STK500 的 [`pages`] 按一个起始地址连续切页，跳地址会被悄悄拼错。
pub fn parse_hex(text: &str) -> Result<(u32, Vec<u8>), String> {
    let mut base: Option<u32> = None;
    let mut out: Vec<u8> = Vec::new();
    let mut seen_eof = false;
    for (lineno, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let Some(body) = line.strip_prefix(':') else {
            return Err(format!("第 {} 行不以 `:` 开头：{line}", lineno + 1));
        };
        if body.len() % 2 != 0 {
            return Err(format!("第 {} 行的十六进制字符不成对：{line}", lineno + 1));
        }
        let mut bytes: Vec<u8> = Vec::with_capacity(body.len() / 2);
        for i in (0..body.len()).step_by(2) {
            let b = u8::from_str_radix(&body[i..i + 2], 16)
                .map_err(|_| format!("第 {} 行有非十六进制字符：{line}", lineno + 1))?;
            bytes.push(b);
        }
        if bytes.len() < 5 {
            return Err(format!("第 {} 行太短（最少 5 字节）：{line}", lineno + 1));
        }
        // 校验和：整条记录（**含**校验和字节）求和 ≡ 0 (mod 256)
        let sum = bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b));
        if sum != 0 {
            return Err(format!(
                "第 {} 行的校验和对不上（整行求和 = 0x{sum:02X}，应为 0x00）：{line}",
                lineno + 1
            ));
        }
        let len = bytes[0] as usize;
        if bytes.len() != len + 5 {
            return Err(format!(
                "第 {} 行的长度字段是 {len}，实际给了 {} 个数据字节：{line}",
                lineno + 1,
                bytes.len() - 5
            ));
        }
        let addr = (u32::from(bytes[1]) << 8) | u32::from(bytes[2]);
        let kind = bytes[3];
        let data = &bytes[4..4 + len];
        match kind {
            0x00 => {
                let start = match base {
                    None => {
                        base = Some(addr);
                        addr
                    }
                    Some(b) => b,
                };
                let want = start + out.len() as u32;
                if addr != want {
                    return Err(format!(
                        "第 {} 行的地址 0x{addr:04X} 与连续的下一格 0x{want:04X} 不一致：\
                         这个 HEX 不是连续镜像（STK500 按一个起始地址连续切页，跳地址会被拼错）",
                        lineno + 1
                    ));
                }
                out.extend_from_slice(data);
            }
            0x01 => {
                seen_eof = true;
                break;
            }
            other => {
                return Err(format!(
                    "第 {} 行是记录类型 0x{other:02X}：本后端只认数据记录（0x00）与文件结束（0x01）\
                     —— 扩展地址记录（0x02/0x04）用在 > 64 KB 的 AVR 上，AVR 这条线不出这种 HEX",
                    lineno + 1
                ));
            }
        }
    }
    if !seen_eof {
        return Err("缺少文件结束记录（`:00000001FF`）：HEX 可能被截断了".to_string());
    }
    let Some(base) = base else {
        return Err("HEX 里一个数据字节都没有".to_string());
    };
    Ok((base, out))
}

/// 读产物：`.hex` 走 [`parse_hex`]，`.bin` 按原字节读。返回（路径, 起始地址, 字节）。
fn read_image(req: &Request<'_>) -> Result<(std::path::PathBuf, u32, Vec<u8>), ErrInfo> {
    let path = req.artifact_path()?.ok_or_else(|| {
        session::err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some("缺产物：`zl probe flash <app.hex>` 要一个镜像文件".to_string()),
        )
    })?;
    if !path.is_file() {
        return Err(session::err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some(format!("产物不存在：{}", path.display())),
        ));
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let raw = std::fs::read(&path).map_err(|e| {
        session::err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some(format!("读不了产物 {}：{e}", path.display())),
        )
    })?;
    let (base, bytes) = match ext.as_str() {
        "hex" => {
            let t = String::from_utf8(raw).map_err(|_| {
                session::err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[("want", "hex")],
                    Some(format!(
                        "{} 不是文本：Intel HEX 必须是 ASCII",
                        path.display()
                    )),
                )
            })?;
            parse_hex(&t).map_err(|m| {
                session::err(
                    ErrKind::ArtifactMissing,
                    "E9303",
                    &[("want", "hex")],
                    Some(format!("{} 解析失败：{m}", path.display())),
                )
            })?
        }
        "bin" => (0, raw),
        other => {
            return Err(session::err(
                ErrKind::ArtifactMissing,
                "E9303",
                &[("want", "hex|bin"), ("got", other)],
                Some(format!(
                    "STK500 只吃 `.hex`（我们自己的 Intel HEX）或 `.bin`（同字节的扁平镜像），\
                     收到 .{other} —— 用 `zl build --target zhul/avr …` 产出"
                )),
            ));
        }
    };
    if bytes.is_empty() {
        return Err(session::err(
            ErrKind::ArtifactMissing,
            "E9303",
            &[],
            Some(format!("产物是空的：{}", path.display())),
        ));
    }
    Ok((path, base, bytes))
}

// ───────────────────────────── 会话（协议层） ─────────────────────────────

/// 一条 STK500(v1) 会话：每发一帧都记字节、每收一帧都核 `INSYNC`/`OK`。
pub struct Session<T: Transport> {
    link: T,
    sent: Vec<u8>,
    received: Vec<u8>,
    frames: Vec<Frame>,
    timeout: Duration,
}

impl<T: Transport> Session<T> {
    /// 用一条传输建会话（传输可以是真串口，也可以是测试里的假串口）。
    pub fn new(link: T) -> Session<T> {
        Session {
            link,
            sent: Vec::new(),
            received: Vec::new(),
            frames: Vec::new(),
            timeout: READ_TIMEOUT,
        }
    }

    /// 发出去的全部字节。
    pub fn sent(&self) -> &[u8] {
        &self.sent
    }

    /// 收到的全部字节。
    pub fn received(&self) -> &[u8] {
        &self.received
    }

    /// 逐帧字节账。
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// 帧摘要（长帧截断但写清总长）。
    pub fn frame_summaries(&self) -> Vec<String> {
        self.frames.iter().map(Frame::summary).collect()
    }

    /// 把超时改短一些（测试与"设备可能在忙"的场景）。
    pub fn set_timeout(&mut self, t: Duration) {
        self.timeout = t;
    }

    /// 一帧的往返：发 `cmd + 载荷 + 0x20`，**逐字节**核 `0x14` → 数据 → `0x10`。
    ///
    /// `data_len` 是这一帧应答里**数据部分**的长度（`GET_SYNC` 这类是 0）。
    pub fn exchange(
        &mut self,
        name: &str,
        cmd: u8,
        payload: &[u8],
        data_len: usize,
    ) -> Result<Vec<u8>, ErrInfo> {
        let req = request(cmd, payload);
        self.link.write_all(&req).map_err(|e| {
            op_failed(
                name,
                "io",
                format!(
                    "{name}：写串口失败（{}）—— 线掉了、或者端口被别的程序抢走了",
                    e
                ),
            )
        })?;
        let mut got: Vec<u8> = Vec::with_capacity(data_len + 2);
        let r = self.exchange_body(name, data_len, &mut got);
        // **成功与失败都记帧**：超时/错位时"到底发出去什么、收到什么"是排查的第一步。
        //（以前只在"收到了字节但不对"时记，超时那条路上帧账是空的 —— 而那恰好是最常见的一种失败。）
        self.finish_frame(name, &req, &got);
        r
    }

    /// [`Session::exchange`] 的收报部分（拆出来是为了让"记帧"只有一处）。
    fn exchange_body(
        &mut self,
        name: &str,
        data_len: usize,
        got: &mut Vec<u8>,
    ) -> Result<Vec<u8>, ErrInfo> {
        // ① 首字节必须是 INSYNC(0x14)：v1 用它表示"这一帧对上了"
        let mut one = [0u8; 1];
        self.recv_exact(name, &mut one, got)?;
        let b = one[0];
        if b == RESP_NOSYNC {
            return Err(self.nosync(name));
        }
        if b != RESP_INSYNC {
            return Err(self.unexpected(name, "INSYNC(0x14)", b));
        }

        // ② 数据部分（`READ_PAGE` / `READ_SIGN` 才有）
        let mut data = vec![0u8; data_len];
        if data_len > 0 {
            self.recv_exact(name, &mut data, got)?;
        }

        // ③ 末字节必须是 OK(0x10)：v1 用它表示"这一帧做完了"
        let mut tail = [0u8; 1];
        self.recv_exact(name, &mut tail, got)?;
        if tail[0] != RESP_OK {
            return Err(self.unexpected(name, "OK(0x10)", tail[0]));
        }
        Ok(data)
    }

    /// 读满一段；**不够就是超时**（如实报"收到几个字节"，不把半截当成功）。
    fn recv_exact(&mut self, name: &str, buf: &mut [u8], got: &mut Vec<u8>) -> Result<(), ErrInfo> {
        match self.link.read_exact(buf, self.timeout) {
            Ok(()) => {
                got.extend_from_slice(buf);
                self.received.extend_from_slice(buf);
                Ok(())
            }
            Err(TransportError::Timeout { wanted, got: n }) => {
                // 已经收到的部分也记进字节账（诊断"到底收到几个字节"时要用）
                got.extend_from_slice(&buf[..n]);
                self.received.extend_from_slice(&buf[..n]);
                Err(op_failed(
                    name,
                    "timeout",
                    format!(
                        "{name}：等了 {} ms 只收到 {n}/{wanted} 个字节 —— 芯片不在 STK500 引导里，\
                         或者线序/波特率不对（进引导的条件取自芯片包 `[boot.stk500]` 的 activation；\
                         帧格式 8N1 见 avrdude-stk500.c:876）",
                        self.timeout.as_millis()
                    ),
                ))
            }
            Err(TransportError::Io(m)) => {
                Err(op_failed(name, "io", format!("{name}：读串口失败（{m}）")))
            }
        }
    }

    fn finish_frame(&mut self, name: &str, req: &[u8], got: &[u8]) {
        self.sent.extend_from_slice(req);
        self.frames.push(Frame {
            name: name.to_string(),
            sent: req.to_vec(),
            received: got.to_vec(),
        });
    }

    /// `NOSYNC(0x15)`：设备没认出上一帧（v1 里它就是"重发"的信号，`avrdude-stk500.c:1050`）。
    fn nosync(&self, name: &str) -> ErrInfo {
        op_failed(
            name,
            "nosync",
            format!(
                "{name}：芯片回了 NOSYNC(0x15) —— 它没认出这一帧（STK500 v1 用 0x15 表示\
                 『不同步，重发』，avrdude-stk500.c:1050-1055）。常见原因：上一帧没读完、\
                 波特率偏差、或者对端根本不是 Optiboot（v2 的 AVR068 是另一套帧）"
            ),
        )
        .with_detail("reason", Value::str("nosync"))
    }

    fn unexpected(&self, name: &str, want: &str, got: u8) -> ErrInfo {
        op_failed(
            name,
            "unexpected-byte",
            format!(
                "{name}：期望 {want}，实际收到 0x{got:02X} —— 帧错位（上一次命令没读干净，\
                 或对端说的是 STK500 v2 的帧：v2 = 0x1B + 序号 + 长度 + 载荷 + CRC + 0x20）"
            ),
        )
        .with_detail("got", Value::str(format!("0x{got:02X}")))
        .with_detail("reason", Value::str("unexpected-byte"))
    }

    // ── 下面每个动作 = 一条命令（载荷形状逐条对应模块头表格） ──

    /// `GET_SYNC(0x30)`：只发 `30 20`，应答 `14 10`。
    pub fn sync(&mut self) -> Result<(), ErrInfo> {
        self.exchange("sync", CMD_GET_SYNC, &[], 0)?;
        Ok(())
    }

    /// **等 Optiboot 的窗口**：`GET_SYNC` 重试 `attempts` 次，每次最多等 `gap`。
    ///
    /// 为什么必须重试（而不是"打开串口就发一帧、失败就算探针不在"）：
    ///
    /// * Optiboot 只在**复位后约 1 s 内**等 `GET_SYNC`，看门狗到点就跳用户程序
    ///   （芯片包 `[boot.stk500] activation` 的原文；`vendor/optiboot.c:108-110` 的 `WDTTIME`）；
    /// * 打开 `cu.*` 串口通常会**拉 DTR**，而 UNO 的 DTR 经 100 nF 接 RESET ⇒ 打开串口
    ///   这个动作本身就在复位板子。第一帧正好撞在"板子还在复位 / 引导还没起来"里，
    ///   **丢掉是正常的**。
    ///
    /// 返回"第几次才通"（1 = 第一帧就通）——这个数字进报告：3 次才通说明 DTR 复位生效了，
    /// 20 次都没通则说明板子根本没进引导（不是"重试不够"）。
    pub fn sync_with_retry(&mut self, attempts: u32, gap: Duration) -> Result<u32, ErrInfo> {
        let mut last: Option<ErrInfo> = None;
        for i in 0..attempts {
            self.set_timeout(gap);
            match self.sync() {
                Ok(()) => return Ok(i + 1),
                Err(e) => last = Some(e),
            }
        }
        let mut e = last.unwrap_or_else(|| {
            op_failed(
                "sync",
                "timeout",
                format!("{attempts} 次 GET_SYNC 都没发出去"),
            )
        });
        e = e.with_detail("attempts", Value::int(i64::from(attempts)));
        e.message = format!(
            "{} 次 `GET_SYNC`（每次等 {} ms）都没通：{}",
            attempts,
            gap.as_millis(),
            e.message
        );
        Err(e)
    }

    /// `ENTER_PROGMODE(0x50)`。
    pub fn enter_prog_mode(&mut self) -> Result<(), ErrInfo> {
        self.exchange("enter-progmode", CMD_ENTER_PROGMODE, &[], 0)?;
        Ok(())
    }

    /// `LEAVE_PROGMODE(0x51)`：Optiboot 收到它就直接跳用户程序
    /// （`optiboot.c:1169` 的 `STK_LEAVE_PROGMODE` 分支 → `app_start`）。
    pub fn leave_prog_mode(&mut self) -> Result<(), ErrInfo> {
        self.exchange("leave-progmode", CMD_LEAVE_PROGMODE, &[], 0)?;
        Ok(())
    }

    /// `CHIP_ERASE(0x52)`：整片擦除。
    pub fn chip_erase(&mut self) -> Result<(), ErrInfo> {
        self.exchange("chip-erase", CMD_CHIP_ERASE, &[], 0)?;
        Ok(())
    }

    /// `LOAD_ADDRESS(0x55)`：**字节**地址进、**字**地址出（低字节在前）。
    pub fn load_address(&mut self, byte_addr: u32) -> Result<(), ErrInfo> {
        let payload = load_address_payload(byte_addr).map_err(|m| {
            op_failed("load-address", "lo-byte", m).with_detail("reason", Value::str("lo-byte"))
        })?;
        self.exchange("load-address", CMD_LOAD_ADDRESS, &payload, 0)?;
        Ok(())
    }

    /// `PROG_PAGE(0x64)`：写一页（调用方负责补齐到页大小，见 [`pages`]）。
    pub fn program_page(&mut self, data: &[u8]) -> Result<(), ErrInfo> {
        let payload = prog_page_payload(data).map_err(|m| {
            op_failed("prog-page", "length", m).with_detail("reason", Value::str("length"))
        })?;
        self.exchange("prog-page", CMD_PROG_PAGE, &payload, 0)?;
        Ok(())
    }

    /// `READ_PAGE(0x74)`：读回 `len` 字节（Optiboot 回 `14` + 数据 + `10`）。
    pub fn read_page(&mut self, len: usize) -> Result<Vec<u8>, ErrInfo> {
        let payload = read_page_payload(len).map_err(|m| {
            op_failed("read-page", "length", m).with_detail("reason", Value::str("length"))
        })?;
        self.exchange("read-page", CMD_READ_PAGE, &payload, len)
    }

    /// `READ_SIGN(0x75)`：读 3 字节签名（ATmega328P = `1E 95 0F`，数据手册 p.244 Table 27-8）。
    pub fn read_signature(&mut self) -> Result<[u8; SIGNATURE_LEN], ErrInfo> {
        let d = self.exchange("read-sign", CMD_READ_SIGN, &[], SIGNATURE_LEN)?;
        let mut sig = [0u8; SIGNATURE_LEN];
        sig.copy_from_slice(&d[..SIGNATURE_LEN]);
        Ok(sig)
    }

    /// 整段烧写：每页 `LOAD_ADDRESS` → `PROG_PAGE`。
    pub fn write_pages(&mut self, pages: &[Page]) -> Result<(), ErrInfo> {
        for p in pages {
            self.load_address(p.addr)?;
            self.program_page(&p.data)?;
        }
        Ok(())
    }

    /// 整段读回：每页 `LOAD_ADDRESS` → `READ_PAGE`（长度 = 页大小）。
    pub fn read_pages(&mut self, pages: &[Page]) -> Result<Vec<(u64, Vec<u8>)>, ErrInfo> {
        let mut out = Vec::with_capacity(pages.len());
        for p in pages {
            self.load_address(p.addr)?;
            let got = self.read_page(p.data.len())?;
            out.push((u64::from(p.addr), got));
        }
        Ok(out)
    }
}

// ───────────────────────────── 计划（`--dry-run`） ─────────────────────────────

/// `--dry-run` 的计划：**每个数字都有来源**（芯片包 / 命令行），没有一个是写死的。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// 串口设备。
    pub port: String,
    /// 波特率（来自芯片包 `[boot.stk500] baud`）。
    pub baud: u32,
    /// 帧格式（芯片包 `[boot.stk500] frame`）。
    pub frame: String,
    /// Flash 起始（芯片包）。
    pub flash_origin: u32,
    /// Flash 容量（芯片包 `flash_len`）。
    pub flash_len: u32,
    /// 页大小（芯片包 `[boot.stk500] page_size`）。
    pub page_size: u32,
    /// 整片有多少页 = `flash_len / page_size`。
    pub total_pages: u32,
    /// 这次要写/读多少页。
    pub pages: u32,
    /// 起始地址（字节）。
    pub addr: u32,
    /// 产物字节数。
    pub bytes: usize,
    /// 末尾补齐的字节数（补 `0xFF`）。
    pub padded: usize,
    /// 设备侧 TX（主机 RX 接它）。
    pub tx: String,
    /// 设备侧 RX（主机 TX 接它）。
    pub rx: String,
    /// 每一页要发几帧（`LOAD_ADDRESS` + `PROG_PAGE` = 2）。
    pub frames_per_page: u32,
    /// 总共要发几帧（含同步/擦除/离开）。
    pub total_frames: u32,
    /// 期望的签名（`None` = 芯片包没声明，不校验）。
    pub signature: Option<u32>,
}

impl Plan {
    /// 人读的一行：**端口 / 波特率 / 页大小 / 页数 / 地址 / 补多少**全在里面。
    pub fn summary(&self) -> String {
        let sig = match self.signature {
            Some(s) => format!("签名 {s:08X}"),
            None => "签名：芯片包没声明（不校验）".to_string(),
        };
        format!(
            "serial-bootloader（STK500 v1，设备 TX={} / 设备 RX={}，{} {}，{sig}）在 {}：\
             GET_SYNC 30 20 → ENTER_PROGMODE 50 20 → CHIP_ERASE 52 20 → \
             {} 页 × {} B（整片 {total} 页 = {} KB，页大小来自芯片包 `[boot.stk500] page_size`）：\
             每页 LOAD_ADDRESS 55 lo hi 20（**字地址**）+ PROG_PAGE 64 hi lo 46 <{} B> 20 → \
             LEAVE_PROGMODE 51 20；地址 0x{:04X} 起 {} B（末尾补 {} B 的 0xFF），\
             共 {} 帧（源头与帧形状见 crates/zl-probe/src/avr_stk500.rs 模块头）",
            self.tx,
            self.rx,
            self.baud,
            self.frame,
            self.port,
            self.pages,
            self.page_size,
            self.flash_len / 1024,
            self.page_size,
            self.addr,
            self.bytes,
            self.padded,
            self.total_frames,
            total = self.total_pages,
        )
    }
}

/// 按芯片包的事实与实际页数算出计划（**纯函数**，测试直接喂数字）。#[allow(clippy::too_many_arguments)]
fn plan_of(
    port: &str,
    boot: &zl_pkg::ChipBootStk500,
    chip: &ChipInfo,
    addr: u32,
    bytes: usize,
    n_pages: u32,
) -> Plan {
    let total_pages = chip.len.checked_div(boot.page_size).unwrap_or(0);
    // 1 帧 GET_SYNC + 1 帧 ENTER + 1 帧 ERASE + 每页 2 帧 + 1 帧 LEAVE
    let total_frames = 4 + n_pages * 2;
    Plan {
        port: port.to_string(),
        baud: boot.baud,
        frame: if boot.frame.is_empty() {
            "8N1".to_string()
        } else {
            boot.frame.clone()
        },
        flash_origin: boot.flash_origin,
        flash_len: chip.len,
        page_size: boot.page_size,
        total_pages,
        pages: n_pages,
        addr,
        bytes,
        padded: 0,
        tx: boot.serial_tx.clone(),
        rx: boot.serial_rx.clone(),
        frames_per_page: 2,
        total_frames,
        signature: (boot.signature != 0).then_some(boot.signature),
    }
}

// ─────────────────── 命令面（与 AN3155 / WCH ISP 同一套字段与错误码） ───────────────────

/// 缺哪条事实（`E9320` + `missing`）。
fn missing_fact(note: String, missing: &str, chip: &str) -> ErrInfo {
    let d = Diagnostic::new("E9320")
        .arg("what", "serial-bootloader/stk500")
        .note(note);
    ErrInfo::from_diagnostic(ErrKind::BackendUnsupported, d)
        .with_detail("missing", Value::str(missing))
        .with_detail("chip", Value::str(chip))
}

/// 打不开串口时补上"怎么进引导"的操作说明（**逐字来自芯片包**）。
fn with_entry_steps(e: ErrInfo, boot: &zl_pkg::ChipBootStk500) -> ErrInfo {
    let note = format!(
        "；STK500 串口引导需要：① {}（芯片包 `[boot.stk500] activation`）；\
         ② 主机 RX 接芯片 {}、TX 接芯片 {}、共地；③ 波特率 {}（引导程序固定，改不了）；\
         ④ `--port` 指对设备（`zl probe list` 的 result.serialPorts 是候选）。\
         事实来源：{}",
        boot.activation, boot.serial_tx, boot.serial_rx, boot.baud, boot.source
    );
    let mut e = e;
    e.notes.push(note.clone());
    let list: Vec<Value> = e.notes.iter().cloned().map(Value::Str).collect();
    e.detail.insert("notes".to_string(), Value::List(list));
    e
}

/// `backend = "serial-bootloader"` + `protocol = "stk500"`：**AVR 的 STK500(v1) 串口烧写**。
///
/// 动手之前的顺序（一条都不能少，与另三条串口线一致）：
/// ① `--port` 给了没有（`E9309`）→ ② `--baud` 与芯片包一致（不一致 `E9320`，**不静默改**）
/// → ③ 芯片包 `[boot.stk500]`（缺就 `E9320` + `missing = boot.stk500`）
/// → ④ Flash 范围（`flash_len` 拿不到/越界就 `E9304`）→ ⑤ 产物存在、是 `.bin`（`E9303`）
/// → ⑥ `--dry-run` 到此为止（**连串口都不打开**）→ ⑦ 才开串口（打不开 ⇒ `E9321`）。
pub fn run(req: &Request<'_>, chip: Option<&ChipInfo>, report: &mut Report) -> Result<(), ErrInfo> {
    let cap_name = req.cap;
    report.probe.serial = None;
    report.probe.present = present(req.port).0;
    report.set("backend", Value::str("serial-bootloader"));
    report.set("protocol", Value::str("stk500"));

    // ① 端口
    let Some(port) = req.port.map(str::to_string) else {
        return Err(session::diag_usage(
            "`zl probe` 的串口后端要 `--port <设备>`",
            Some(
                "例如：zl probe flash --probe zhul/avr-stk500 --port /dev/cu.usbmodem14101 \
                 target/…/app.bin（候选设备看 `zl probe list` 的 result.serialPorts）"
                    .to_string(),
            ),
        ));
    };

    // ② 芯片包 + `[boot.stk500]`
    let chip = chip.ok_or_else(|| {
        missing_fact(
            "工程里没有芯片包：STK500 的页大小 / Flash 起始 / 波特率**全部**来自芯片包 \
             `[boot.stk500]`，后端一条也不写死（不猜、不套用 ATmega328P 的 128 B）"
                .to_string(),
            "chip-package",
            "(none)",
        )
    })?;
    let Some(boot) = chip.boot_stk500.clone() else {
        return Err(missing_fact(
            format!(
                "芯片包 `{}` 没有 `[boot.stk500]` 段（AVR 串口引导的每型号事实）：\
                 页大小是数据手册的表格常量、波特率由引导程序固定 —— 不猜、不套用别的型号",
                chip.name
            ),
            "boot.stk500",
            &chip.name,
        ));
    };
    if !boot.is_complete() {
        return Err(missing_fact(
            format!(
                "芯片包 `{}` 的 `[boot.stk500]` 不完整（page_size={} / baud={} / activation={} / \
                 source={}）—— 缺哪条就不烧，绝不拿默认值顶上",
                chip.name,
                boot.page_size,
                boot.baud,
                if boot.activation.is_empty() {
                    "空"
                } else {
                    "有"
                },
                if boot.source.is_empty() { "空" } else { "有" },
            ),
            "boot.stk500",
            &chip.name,
        ));
    }
    report.set("chipFactsSource", Value::str(boot.source.clone()));
    report.set("pageSize", Value::int(i64::from(boot.page_size)));
    report.set(
        "flashOrigin",
        Value::str(format!("0x{:04X}", boot.flash_origin)),
    );
    report.set(
        "signature",
        match (boot.signature != 0).then_some(boot.signature) {
            Some(s) => Value::str(format!("0x{s:06X}")),
            None => Value::Null,
        },
    );

    // ② baud：芯片包的波特率是**引导程序固定的**，`--baud` 只能与它相同
    let baud = boot.baud;
    if let Some(given) = req.baud
        && given != baud
    {
        return Err(missing_fact(
            format!(
                "`--baud {given}` 与芯片包 `{}` 的 `[boot.stk500] baud = {baud}` 不一致：\
                 引导程序的波特率是**编译进固件**的（Optiboot 的 `BAUD_RATE`，vendor/optiboot.c:395-403），\
                 不是主机想改就能改 —— 本后端不静默改用别的值",
                chip.name
            ),
            "boot.stk500.baud",
            &chip.name,
        ));
    }
    report.set("baud", Value::int(i64::from(baud)));
    report.set("port", Value::str(port.clone()));

    // ③ 能力
    let page_size = boot.page_size;
    let mut artifact: Vec<u8> = Vec::new();
    let mut addr = req.addr.unwrap_or(boot.flash_origin);
    match cap_name {
        "flash" | "verify" => {
            // 产物：`.hex`（我们自己的 Intel HEX）或 `.bin`（同字节的扁平镜像）。
            // HEX 里自带起始地址（我们的写出端从 0x0000 起）；`--addr` 显式给了就以它为准，
            // 但**两者不一致**要点名（把镜像按别的地址烧上去 = 程序跑飞）。
            let (path, base, bytes) = read_image(req)?;
            if let Some(given) = req.addr
                && given != base
            {
                return Err(missing_fact(
                    format!(
                        "`--addr 0x{given:04X}` 与产物里的起始地址 0x{base:04X} 不一致：\
                         HEX 记录的地址已经说明这个镜像该落在哪，改地址烧上去就是跑飞的固件"
                    ),
                    "artifact.addr",
                    &chip.name,
                ));
            }
            addr = req.addr.unwrap_or(base.max(boot.flash_origin));
            artifact = bytes;
            report.set("artifact", Value::str(path.display().to_string()));
            report.set(
                "artifactFormat",
                Value::str(
                    if path.extension().and_then(|e| e.to_str()) == Some("hex") {
                        "intel-hex（zl-cgen-avr 自己算的）"
                    } else {
                        "bin"
                    },
                ),
            );
            report.set("bytes", Value::int(artifact.len() as i64));
        }
        "erase" | "reset" | "read" => {
            if cap_name != "read" && (req.addr.is_some() || req.len.is_some()) {
                return Err(missing_fact(
                    "CHIP_ERASE(0x52) 只做**整片**擦除：STK500 v1 没有『按页/按范围擦』的命令 —— \
                     去掉 --addr/--len 就是整片擦，否则这个动作做不到（不静默换成写 0xFF）"
                        .to_string(),
                    "range-erase",
                    &chip.name,
                ));
            }
        }
        other => {
            return Err(ErrInfo::from_diagnostic(
                ErrKind::CapabilityNotSupported,
                Diagnostic::new("E9308").arg("capability", other),
            )
            .with_detail("capability", Value::str(other))
            .with_detail("missing", Value::str("stk500-capability")));
        }
    }

    // ④ 范围：`addr` 必须在 Flash 窗口里，且 `addr + len` 不出窗口
    let flash_lo = u64::from(chip.origin);
    let flash_hi = flash_lo + u64::from(chip.len);
    if addr < boot.flash_origin || u64::from(addr) < flash_lo {
        return Err(session::outside_flash(format!(
            "起始地址 0x{addr:04X} 不在芯片包的 Flash 窗口里（`{}`：origin 0x{:04X} / \
             `[boot.stk500] flash_origin` 0x{:04X}）",
            chip.name, chip.origin, boot.flash_origin
        )));
    }
    // 读的长度：`read <地址> <长度>` 的位置参数与 `--len` 都认
    let mut read_len = req.len.unwrap_or(0) as usize;
    if cap_name == "read" {
        if let (None, Some(p)) = (req.len, req.positionals.get(2)) {
            read_len = session::parse_u32_hex("read 的长度", p)
                .map_err(|m| session::diag_usage(&m, None))? as usize;
        }
        if let (None, Some(p)) = (req.addr, req.positionals.get(1)) {
            addr = session::parse_u32_hex("read 的地址", p)
                .map_err(|m| session::diag_usage(&m, None))?;
        }
        if read_len == 0 {
            return Err(session::diag_usage(
                "read 需要长度（`--len` 或第二个位置参数）",
                Some("例如：zl probe read 0x0000 128 --probe zhul/avr-stk500 --port <串口>".into()),
            ));
        }
    }
    let span = if cap_name == "read" {
        read_len
    } else {
        artifact.len()
    };
    if span > 0 {
        let end = u64::from(addr) + span as u64;
        if end > flash_hi {
            return Err(session::outside_flash(format!(
                "写入/读取区间 0x{addr:04X}..0x{end:04X}（{span} B）超出 `{}` 的 Flash \
                 0x{flash_lo:04X}..0x{flash_hi:04X} —— STK500 后端**不跳过**范围检查",
                chip.name
            )));
        }
    }
    report.target.addr = Some(addr);
    if span > 0 {
        report.target.size = Some(span as u32);
    }
    report.step("check-range", true, 0);

    // ⑤ 页计划：**最后一块补 0xFF 到页大小**（`pages()` 里做）
    let page_list = if cap_name == "read" {
        pages(&vec![0u8; read_len], addr, page_size)
    } else {
        pages(&artifact, addr, page_size)
    };
    let padded: usize = page_list.iter().map(|p| p.padded).sum();
    let n_pages = page_list.len() as u32;
    report.set("pages", Value::int(i64::from(n_pages)));
    report.set("padded", Value::int(padded as i64));
    report.set(
        "totalPages",
        Value::int(i64::from(chip.len / page_size.max(1))),
    );

    // ⑥ `--dry-run`：只打印计划，**连串口都不打开**
    let mut plan = plan_of(&port, &boot, chip, addr, artifact.len(), n_pages);
    plan.padded = padded;
    if cap_name == "read" {
        plan.bytes = read_len;
        plan.padded = 0;
        plan.total_frames = 3 + n_pages * 2; // sync + enter + leave + 每页 2 帧
    }
    if req.dry_run {
        report.set("dryRun", Value::bool(true));
        report.set("addr", Value::str(format!("0x{addr:04X}")));
        report.set("framesPerPage", Value::int(i64::from(plan.frames_per_page)));
        report.set("totalFrames", Value::int(i64::from(plan.total_frames)));
        report.set("plan", Value::str(plan.summary()));
        report.step("dry-run", true, 0);
        if req.text {
            println!("将执行：{}", plan.summary());
        }
        return Ok(());
    }

    // ⑦ 开串口：8N1（`avrdude-stk500.c:876`）；打不开就是"探针不在"（`E9321`）
    let t = std::time::Instant::now();
    let mut link = match SerialTransport::open_8n1(&port, baud) {
        Ok(l) => l,
        Err(e) => {
            report.step("open-port", false, t.elapsed().as_millis() as u64);
            return Err(with_entry_steps(hardware_absent(&port, e), &boot));
        }
    };
    report.step("open-port", true, t.elapsed().as_millis() as u64);

    // ⑦.5 **复位脉冲**：UNO 的 DTR 经 100 nF 接 RESET，一个电平边沿就够了
    //      （电容只传边沿，所以电平本身不会把板子按在复位里）。
    //
    // 为什么要主动打这个脉冲：`GET_SYNC` 只有在**复位后约 1 s 内**才有人答
    // （芯片包 `[boot.stk500] activation`；`vendor/optiboot.c:108-110`）。不脉冲就只剩
    // "打开串口时驱动碰巧拉了一下 DTR"这个不确定的运气 —— 上一次烧完的程序正在跑时，
    // 那一下的时机完全看驱动实现。
    let t = std::time::Instant::now();
    let _ = link.set_dtr(true);
    std::thread::sleep(Duration::from_millis(20));
    let _ = link.set_dtr(false);
    std::thread::sleep(Duration::from_millis(20));
    let _ = link.flush_input();
    report.step("pulse-reset", true, t.elapsed().as_millis() as u64);

    // 同步 → 进编程模式（两帧都必须 INSYNC+OK）
    // `GET_SYNC` **重试**：第一次常常撞在板子刚复位/引导刚起来的那一刻（见 sync_with_retry 的注释）
    let mut s = Session::new(link);
    let attempts = s.sync_with_retry(20, Duration::from_millis(150))?;
    s.set_timeout(READ_TIMEOUT);
    report.set("syncAttempts", Value::int(i64::from(attempts)));
    report.step("sync", true, 0);

    // 签名（芯片包声明了才校验；对不上就不动手）
    if boot.signature != 0 {
        let sig = s.read_signature()?;
        let got = u32::from_be_bytes([0, sig[0], sig[1], sig[2]]);
        report.set("chipSignature", Value::str(format!("0x{got:06X}")));
        if got != boot.signature {
            return Err(missing_fact(
                format!(
                    "`READ_SIGN` 回 0x{got:06X}，芯片包声明的是 0x{:06X} —— 芯片对不上就不烧\
                     （烧错型号是会把板子写成砖的）",
                    boot.signature
                ),
                "boot.stk500.signature",
                &chip.name,
            ));
        }
        report.step("read-signature", true, 0);
    }

    s.enter_prog_mode()?;
    report.step("enter-progmode", true, 0);

    match cap_name {
        "flash" => {
            let t = std::time::Instant::now();
            s.chip_erase()?;
            report.step("chip-erase", true, t.elapsed().as_millis() as u64);
            let t = std::time::Instant::now();
            s.write_pages(&page_list)?;
            report.step("prog-page", true, t.elapsed().as_millis() as u64);
        }
        "verify" => {
            let t = std::time::Instant::now();
            let got = s.read_pages(&page_list)?;
            report.step("read-page", true, t.elapsed().as_millis() as u64);
            let want: Vec<(u64, Vec<u8>)> = page_list
                .iter()
                .map(|p| (u64::from(p.addr), p.data.clone()))
                .collect();
            let (mismatches, first_bad) = verify::compare_readback(&want, &got);
            report.set("mismatches", Value::int(mismatches as i64));
            if let Some((at, w, g)) = first_bad {
                return Err(op_failed(
                    "verify",
                    "verify-mismatch",
                    format!(
                        "读回逐字节比对失败：第一个不一致在 0x{at:04X}（期望 0x{w:02X}，读到 0x{g:02X}），\
                         共 {mismatches} 个字节不一致"
                    ),
                )
                .with_detail("reason", Value::str("verify-mismatch")));
            }
            report.set("verifyMethod", Value::str("stk500-readback"));
            report.set("readbackChecked", Value::bool(true));
        }
        "erase" => {
            let t = std::time::Instant::now();
            s.chip_erase()?;
            report.step("chip-erase", true, t.elapsed().as_millis() as u64);
        }
        "read" => {
            let t = std::time::Instant::now();
            let got = s.read_pages(&page_list)?;
            report.step("read-page", true, t.elapsed().as_millis() as u64);
            let mut flat: Vec<u8> = Vec::new();
            for (_, d) in &got {
                flat.extend_from_slice(d);
            }
            flat.truncate(read_len);
            report.set("bytes", Value::int(flat.len() as i64));
            report.set("data", Value::str(hex(&flat)));
        }
        // `reset` = 进引导后**立刻** LEAVE_PROGMODE（下面统一发那一帧）：
        // Optiboot 收到它就跳用户程序（`vendor/optiboot.c:1169`）。
        // 这里没有页要动 —— 以前这一支掉进 `unreachable!()`，`zl probe reset` 会 panic
        //（合成 42 条测试里没人以真串口跑 `reset`，所以一直没被抓到）。
        "reset" => {
            report.set(
                "resetMethod",
                Value::str("leave-progmode（Optiboot 跳用户程序）"),
            );
        }
        other => {
            return Err(ErrInfo::from_diagnostic(
                ErrKind::CapabilityNotSupported,
                Diagnostic::new("E9308").arg("capability", other),
            )
            .with_detail("capability", Value::str(other))
            .with_detail("missing", Value::str("stk500-capability")));
        }
    }

    // 离开编程模式：Optiboot 收到它就跳用户程序（`optiboot.c:1169`）
    s.leave_prog_mode()?;
    report.step("leave-progmode", true, 0);

    // 逐帧字节账（每个字节都看得见；长帧截断但写清总长）
    report.set("frame", Value::str(plan.frame.clone()));
    report.set(
        "frames",
        Value::List(s.frame_summaries().into_iter().map(Value::str).collect()),
    );
    report.set("sentBytes", Value::int(s.sent().len() as i64));
    report.set("receivedBytes", Value::int(s.received().len() as i64));
    report.set("addr", Value::str(format!("0x{addr:04X}")));
    report.set("plan", Value::str(plan.summary()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    /// 假串口：**按脚本回应**（每次 `write_all` 取一段应答塞进收件箱）。
    ///
    /// 语义与真串口对齐：`read_exact` 要么填满、要么 `Timeout{got}`；
    /// 这样"设备少回一个字节"也能被断言成超时，而不是被悄悄当成成功。
    struct Fake {
        replies: VecDeque<Vec<u8>>,
        inbox: Vec<u8>,
        writes: Vec<Vec<u8>>,
    }

    impl Fake {
        fn new(replies: Vec<Vec<u8>>) -> Fake {
            Fake {
                replies: replies.into(),
                inbox: Vec::new(),
                writes: Vec::new(),
            }
        }
    }

    impl Transport for Fake {
        fn write_all(&mut self, bytes: &[u8]) -> Result<(), TransportError> {
            self.writes.push(bytes.to_vec());
            match self.replies.pop_front() {
                Some(r) => self.inbox.extend_from_slice(&r),
                None => {
                    return Err(TransportError::Io(
                        "脚本里没有更多应答（这一帧不该被发出来）".to_string(),
                    ));
                }
            }
            Ok(())
        }

        fn read_exact(&mut self, buf: &mut [u8], _t: Duration) -> Result<(), TransportError> {
            if self.inbox.len() < buf.len() {
                let got = self.inbox.len();
                buf[..got].copy_from_slice(&self.inbox);
                self.inbox.clear();
                return Err(TransportError::Timeout {
                    wanted: buf.len(),
                    got,
                });
            }
            let rest = self.inbox.split_off(buf.len());
            buf.copy_from_slice(&self.inbox);
            self.inbox = rest;
            Ok(())
        }
    }

    fn ok() -> Vec<u8> {
        vec![RESP_INSYNC, RESP_OK]
    }

    fn chip() -> ChipInfo {
        ChipInfo {
            origin: 0,
            len: 32 * 1024,
            name: "microchip/atmega328p".to_string(),
            cpu: Some("avr".to_string()),
            boot: None,
            boot_esp: None,
            boot_idf: None,
            boot_isp: None,
            boot_stc_isp: None,
            boot_stk500: Some(zl_pkg::ChipBootStk500 {
                page_size: 128,
                flash_origin: 0,
                baud: 115_200,
                frame: "8N1".to_string(),
                serial_tx: "PD1".to_string(),
                serial_rx: "PD0".to_string(),
                activation: "复位后 1 s 内发 GET_SYNC".to_string(),
                signature: 0x001E_950F,
                source: "ATmega328P 数据手册 §27.5 p.245".to_string(),
            }),
        }
    }

    /// `GET_SYNC` 的**逐字节**：请求 `30 20`，应答 `14 10`。
    ///
    /// 出处：`vendor/avrdude-stk500.c:88-140`（`buf[0]=Cmnd_STK_GET_SYNC; buf[1]=Sync_CRC_EOP;`
    /// 然后收 1 字节必须 `Resp_STK_INSYNC`、再收 1 字节必须 `Resp_STK_OK`）。
    #[test]
    fn get_sync_is_cmd_eop_and_insync_ok() {
        let mut s = Session::new(Fake::new(vec![ok()]));
        s.sync().unwrap();
        assert_eq!(s.sent(), &[CMD_GET_SYNC, CRC_EOP]);
        assert_eq!(s.received(), &[RESP_INSYNC, RESP_OK]);
        assert_eq!(s.frames().len(), 1);
        assert_eq!(s.frames()[0].name, "sync");
        assert_eq!(s.frames()[0].sent, vec![0x30, 0x20]);
    }

    /// `LOAD_ADDRESS` 发的是**字地址、低字节在前**：字节地址 0x0080 ⇒ 字地址 0x0040 ⇒ `55 40 00 20`。
    ///
    /// 出处：`vendor/avrdude-stk500.c:896`（`addr /= a_div`，a_div=2）+ `:989-991`
    /// （`buf[1] = addr & 0xff; buf[2] = (addr >> 8) & 0xff;`）；
    /// 设备侧 `vendor/optiboot.c:954-963`（`address.bytes[0] = getch(); address.bytes[1] = getch();`
    /// 然后 `address.word *= 2`）。
    #[test]
    fn load_address_is_word_address_little_endian() {
        assert_eq!(load_address_payload(0x0080).unwrap(), [0x40, 0x00]);
        assert_eq!(load_address_payload(0x0100).unwrap(), [0x80, 0x00]);
        assert_eq!(load_address_payload(0x7FFE).unwrap(), [0xFF, 0x3F]);
        // 奇数地址点名（不许悄悄右移）
        assert!(load_address_payload(0x0081).is_err());

        let mut s = Session::new(Fake::new(vec![ok()]));
        s.load_address(0x0080).unwrap();
        assert_eq!(s.sent(), &[0x55, 0x40, 0x00, 0x20]);
    }

    /// `PROG_PAGE`：`64 hi lo 'F' data… 20`，长度**大端**、单位字节。
    ///
    /// 出处：`vendor/avrdude-stk500.c:1038-1046`；设备侧 `vendor/optiboot.c:993-1010`。
    #[test]
    fn program_page_is_big_endian_length_memchar_and_data() {
        let data = [0xAAu8; 3];
        let payload = prog_page_payload(&data).unwrap();
        // 长度 3 = 00 03（大端），内存类型 'F' = 0x46
        assert_eq!(payload, vec![0x00, 0x03, 0x46, 0xAA, 0xAA, 0xAA]);

        let mut s = Session::new(Fake::new(vec![ok()]));
        s.program_page(&data).unwrap();
        assert_eq!(s.sent(), &[0x64, 0x00, 0x03, 0x46, 0xAA, 0xAA, 0xAA, 0x20]);
    }

    /// `READ_PAGE`：`74 hi lo 'F' 20` → `14` + 数据 + `10`。
    ///
    /// 出处：`vendor/avrdude-stk500.c:1104-1132`；设备侧 `vendor/optiboot.c:1150-1161`。
    #[test]
    fn read_page_returns_insync_data_ok() {
        let mut reply = vec![RESP_INSYNC];
        reply.extend_from_slice(&[0x11, 0x22, 0x33, 0x44]);
        reply.push(RESP_OK);
        let mut s = Session::new(Fake::new(vec![reply]));
        let got = s.read_page(4).unwrap();
        assert_eq!(got, vec![0x11, 0x22, 0x33, 0x44]);
        assert_eq!(s.sent(), &[0x74, 0x00, 0x04, 0x46, 0x20]);
    }

    /// `CHIP_ERASE` / `ENTER_PROGMODE` / `LEAVE_PROGMODE` 都是「命令 + `20`」两字节。
    #[test]
    fn single_byte_commands_are_cmd_plus_eop() {
        let mut s = Session::new(Fake::new(vec![ok(), ok(), ok()]));
        s.enter_prog_mode().unwrap();
        s.chip_erase().unwrap();
        s.leave_prog_mode().unwrap();
        assert_eq!(
            s.sent(),
            &[
                CMD_ENTER_PROGMODE,
                CRC_EOP,
                CMD_CHIP_ERASE,
                CRC_EOP,
                CMD_LEAVE_PROGMODE,
                CRC_EOP
            ]
        );
        assert_eq!(s.sent(), &[0x50, 0x20, 0x52, 0x20, 0x51, 0x20]);
    }

    /// `READ_SIGN` 回 3 字节，拼成 ATmega328P 的 `0x1E950F`（数据手册 p.244 Table 27-8）。
    #[test]
    fn read_signature_is_three_bytes() {
        let mut reply = vec![RESP_INSYNC, 0x1E, 0x95, 0x0F, RESP_OK];
        reply.rotate_left(0);
        let mut s = Session::new(Fake::new(vec![reply]));
        let sig = s.read_signature().unwrap();
        assert_eq!(sig, [0x1E, 0x95, 0x0F]);
        assert_eq!(u32::from_be_bytes([0, sig[0], sig[1], sig[2]]), 0x001E_950F);
        assert_eq!(s.sent(), &[0x75, 0x20]);
    }

    /// `NOSYNC(0x15)` ⇒ `reason = nosync`（**不重试、不猜**，由调用方决定）。
    #[test]
    fn nosync_is_named_not_retried() {
        let mut s = Session::new(Fake::new(vec![vec![RESP_NOSYNC]]));
        let e = s.sync().unwrap_err();
        assert_eq!(e.detail.get("reason"), Some(&Value::str("nosync")));
        assert_eq!(e.code, "E9322");
    }

    /// 期望 `INSYNC` 收到别的字节 ⇒ `reason = unexpected-byte` 且**给出实收值**。
    #[test]
    fn unexpected_byte_reports_what_it_got() {
        let mut s = Session::new(Fake::new(vec![vec![0x1B]]));
        let e = s.sync().unwrap_err();
        assert_eq!(e.detail.get("reason"), Some(&Value::str("unexpected-byte")));
        assert_eq!(e.detail.get("got"), Some(&Value::str("0x1B")));
    }

    /// 末字节不是 `OK` 也一样点名（避免"收到数据就当成功"）。
    #[test]
    fn tail_must_be_ok() {
        let mut reply = vec![RESP_INSYNC];
        reply.extend_from_slice(&[0x01, 0x02]);
        reply.push(0x11); // Resp_STK_FAILED
        let mut s = Session::new(Fake::new(vec![reply]));
        let e = s.read_page(2).unwrap_err();
        assert_eq!(e.detail.get("reason"), Some(&Value::str("unexpected-byte")));
        assert_eq!(e.detail.get("got"), Some(&Value::str("0x11")));
    }

    /// 应答短一截 ⇒ `reason = timeout`（不是"读到多少算多少"）。
    #[test]
    fn short_reply_is_a_timeout() {
        let mut s = Session::new(Fake::new(vec![vec![RESP_INSYNC]]));
        let e = s.read_page(2).unwrap_err();
        assert_eq!(e.detail.get("reason"), Some(&Value::str("timeout")));
    }

    /// 页计划：128 B 页 ⇒ 250 B 的产物切 2 页，第二页补 122 B 的 `0xFF`。
    #[test]
    fn pages_pad_last_page_with_erased_bytes() {
        let data: Vec<u8> = (0..250u32).map(|i| i as u8).collect();
        let ps = pages(&data, 0, 128);
        assert_eq!(ps.len(), 2);
        assert_eq!(ps[0].addr, 0);
        assert_eq!(ps[0].data.len(), 128);
        assert_eq!(ps[0].padded, 0);
        assert_eq!(ps[1].addr, 128);
        assert_eq!(ps[1].data.len(), 128);
        assert_eq!(ps[1].padded, 6);
        assert_eq!(ps[1].data[..122], data[128..]);
        assert!(ps[1].data[122..].iter().all(|b| *b == ERASED));
        // 补的是 6 B（128 - 122），不是 122 —— 补齐量写成 122 就是"整页都是擦除态"了
        assert_eq!(ps[1].data.len() - 122, 6);
    }

    /// 32 KB / 128 B ⇒ **256 页**（数据手册 §27.5 p.245：No. of Pages = 256）。
    #[test]
    fn plan_counts_256_pages_for_32k_flash() {
        let c = chip();
        let p = plan_of(
            "/dev/cu.fake",
            c.boot_stk500.as_ref().unwrap(),
            &c,
            0,
            32 * 1024,
            256,
        );
        assert_eq!(p.page_size, 128);
        assert_eq!(p.total_pages, 256);
        assert_eq!(p.pages, 256);
        // 1 sync + 1 enter + 1 erase + 1 leave + 2/页
        assert_eq!(p.total_frames, 4 + 256 * 2);
        let s = p.summary();
        assert!(s.contains("页大小来自芯片包"), "{s}");
        assert!(s.contains("115200"), "{s}");
        assert!(s.contains("PD1"), "{s}");
    }

    /// 缺 `--port` ⇒ `E9309`（用法错），**一个字节都不发**。
    #[test]
    fn missing_port_is_a_usage_error() {
        let pos: Vec<String> = Vec::new();
        let req = Request {
            cap: "flash",
            positionals: &pos,
            chip: None,
            port: None,
            serial: None,
            baud: None,
            addr: None,
            len: None,
            partition_table: None,
            partitions: None,
            dry_run: true,
            text: false,
        };
        let mut r = Report::new("flash", zl_probe_core::report::ProbeRef::none());
        let e = run(&req, Some(&chip()), &mut r).unwrap_err();
        assert_eq!(e.code, "E9309");
    }

    /// 没有芯片包 / 没有 `[boot.stk500]` ⇒ `E9320` + `missing = boot.stk500`。
    #[test]
    fn missing_boot_section_is_named() {
        let pos: Vec<String> = Vec::new();
        let req = Request {
            cap: "flash",
            positionals: &pos,
            chip: None,
            port: Some("/dev/cu.fake"),
            serial: None,
            baud: None,
            addr: None,
            len: None,
            partition_table: None,
            partitions: None,
            dry_run: true,
            text: false,
        };
        let mut r = Report::new("flash", zl_probe_core::report::ProbeRef::none());
        let e = run(&req, None, &mut r).unwrap_err();
        assert_eq!(e.code, "E9320");
        assert_eq!(e.detail.get("missing"), Some(&Value::str("chip-package")));

        let mut c = chip();
        c.boot_stk500 = None;
        let mut r = Report::new("flash", zl_probe_core::report::ProbeRef::none());
        let e = run(&req, Some(&c), &mut r).unwrap_err();
        assert_eq!(e.detail.get("missing"), Some(&Value::str("boot.stk500")));
    }

    /// `--baud` 与芯片包不一致 ⇒ 点名（引导程序的波特率编译进固件，改不了）。
    #[test]
    fn baud_must_match_the_chip_package() {
        let pos: Vec<String> = Vec::new();
        let req = Request {
            cap: "erase",
            positionals: &pos,
            chip: None,
            port: Some("/dev/cu.fake"),
            serial: None,
            baud: Some(9600),
            addr: None,
            len: None,
            partition_table: None,
            partitions: None,
            dry_run: true,
            text: false,
        };
        let mut r = Report::new("erase", zl_probe_core::report::ProbeRef::none());
        let e = run(&req, Some(&chip()), &mut r).unwrap_err();
        assert_eq!(
            e.detail.get("missing"),
            Some(&Value::str("boot.stk500.baud"))
        );
    }

    /// `--dry-run` 的计划**一个字段都不写死**：全部来自芯片包（页大小/波特率/引脚/页数）。
    #[test]
    fn dry_run_plan_comes_from_the_chip_package() {
        let pos: Vec<String> = Vec::new();
        let req = Request {
            cap: "erase",
            positionals: &pos,
            chip: None,
            port: Some("/dev/cu.fake"),
            serial: None,
            baud: Some(DEFAULT_BAUD),
            addr: None,
            len: None,
            partition_table: None,
            partitions: None,
            dry_run: true,
            text: false,
        };
        let mut r = Report::new("erase", zl_probe_core::report::ProbeRef::none());
        run(&req, Some(&chip()), &mut r).unwrap();
        let plan = match r.result.get("plan") {
            Some(Value::Str(s)) => s.clone(),
            other => panic!("报告里没有 plan：{other:?}"),
        };
        assert!(plan.contains("/dev/cu.fake"), "{plan}");
        assert!(plan.contains("115200"), "{plan}");
        assert!(plan.contains("128 B"), "{plan}");
        assert!(plan.contains("256"), "{plan}");
        assert!(plan.contains("PD0"), "{plan}");
        assert_eq!(r.result.get("dryRun"), Some(&Value::bool(true)));
    }

    /// 越界 ⇒ `E9304`（**不跳过**范围检查）。
    #[test]
    fn out_of_range_is_refused() {
        let pos: Vec<String> = Vec::new();
        let req = Request {
            cap: "read",
            positionals: &pos,
            chip: None,
            port: Some("/dev/cu.fake"),
            serial: None,
            baud: None,
            addr: Some(0x7F00),
            len: Some(0x200),
            partition_table: None,
            partitions: None,
            dry_run: true,
            text: false,
        };
        let mut r = Report::new("read", zl_probe_core::report::ProbeRef::none());
        let e = run(&req, Some(&chip()), &mut r).unwrap_err();
        assert_eq!(e.code, "E9304");
    }

    /// `h`/`hex` 的写法与另三条串口线一致（大写、空格分隔）。
    #[test]
    fn hex_shape_matches_the_other_serial_backends() {
        assert_eq!(hex(&[0x30, 0x20]), "30 20");
        assert_eq!(request(0x30, &[]), vec![0x30, 0x20]);
    }

    /// 帧摘要带命令名与字节（长帧截断但写清总长）。
    #[test]
    fn frame_summary_truncates_long_pages_visibly() {
        let mut s = Session::new(Fake::new(vec![ok()]));
        s.program_page(&[0u8; 128]).unwrap();
        let f = &s.frames()[0];
        assert_eq!(f.name, "prog-page");
        // cmd(1) + 长度 2 + 'F'(1) + 数据 128 + EOP(1) = 133
        assert_eq!(f.sent.len(), 1 + 2 + 1 + 128 + 1);
        let sum = f.summary();
        assert!(sum.contains("共 133 B"), "{sum}");
    }

    /// 一次完整的 2 页烧写：帧数 = sync + enter + erase + 2×2 + leave = 8。
    #[test]
    fn full_flash_sends_two_frames_per_page() {
        let data = vec![0x5Au8; 130];
        let pl = pages(&data, 0, 128);
        assert_eq!(pl.len(), 2);
        let mut s = Session::new(Fake::new(vec![
            ok(), // sync
            ok(), // enter
            ok(), // erase
            ok(), // load 0
            ok(), // prog 0
            ok(), // load 128
            ok(), // prog 128
            ok(), // leave
        ]));
        s.sync().unwrap();
        s.enter_prog_mode().unwrap();
        s.chip_erase().unwrap();
        s.write_pages(&pl).unwrap();
        s.leave_prog_mode().unwrap();
        assert_eq!(s.frames().len(), 8);
        let names: Vec<&str> = s.frames().iter().map(|f| f.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "sync",
                "enter-progmode",
                "chip-erase",
                "load-address",
                "prog-page",
                "load-address",
                "prog-page",
                "leave-progmode"
            ]
        );
        // 第二页的地址是 128 = 0x80 ⇒ 字地址 0x40
        assert_eq!(s.frames()[5].sent, vec![0x55, 0x40, 0x00, 0x20]);
    }

    // ── Intel HEX 解析（烧写器读**我们自己的**写出端产出的文件） ──

    /// 手算两条记录 + EOF，逐字节对上。
    ///
    /// 校验和按定义（整行求和 ≡ 0 mod 256）手工算：
    /// 第 1 条 `04 00 00 00 0C 94 22 00` 和 = 0xC6 ⇒ 校验和 0x3A；
    /// 第 2 条 `02 00 04 00 0F EF` 和 = 0x104 ⇒ 低 8 位 0x04 ⇒ 校验和 0xFC。
    #[test]
    fn hex_parses_the_bytes_and_the_base_address() {
        let text = ":040000000C9422003A\n:020004000FEFFC\n:00000001FF\n";
        let (base, bytes) = parse_hex(text).unwrap();
        assert_eq!(base, 0);
        assert_eq!(bytes, vec![0x0C, 0x94, 0x22, 0x00, 0x0F, 0xEF]);
    }

    /// 起址不是 0 的 HEX 也要能读（返回的 base 就是第一条数据记录的地址）。
    #[test]
    fn hex_reports_a_non_zero_base() {
        // 地址 0x0100、1 字节 0xAA ⇒ 和 = 01+01+00+00+AA = 0xAC ⇒ 校验和 0x54
        let text = ":010100 00AA54\n:00000001FF\n".replace(' ', "");
        let (base, bytes) = parse_hex(&text).unwrap();
        assert_eq!(base, 0x0100);
        assert_eq!(bytes, vec![0xAA]);
    }

    /// 校验和错一个字节就**拒绝**（不把半个坏镜像烧上板）。
    #[test]
    fn a_bad_checksum_is_refused() {
        // 把第一条的校验和 0x3A 改成 0x3B
        let text = ":040000000C9422003B\n:00000001FF\n";
        let e = parse_hex(text).unwrap_err();
        assert!(e.contains("校验和"), "{e}");
    }

    /// 跳地址（不连续）**点名**：`pages()` 按一个起始地址连续切页，跳地址会被悄悄拼错。
    #[test]
    fn a_gap_in_the_image_is_refused() {
        // 第 2 条从 0x0008 起（第 1 条只到 0x0003）⇒ 中间空 4 字节
        let text = ":040000000C9422003A\n:020008000FEFF8\n:00000001FF\n";
        let e = parse_hex(text).unwrap_err();
        assert!(e.contains("连续"), "{e}");
    }

    /// 缺 EOF 记录 ⇒ 当成被截断。
    #[test]
    fn a_missing_eof_record_is_refused() {
        let e = parse_hex(":040000000C9422003A\n").unwrap_err();
        assert!(e.contains("文件结束"), "{e}");
    }

    /// 扩展地址记录（0x04）**拒绝**：AVR 这条线不出 > 64 KB 的 HEX，认出它就该说清。
    #[test]
    fn an_extended_address_record_is_refused_by_name() {
        // 类型 04、长度 02、地址 0000、数据 0000 ⇒ 和 = 0x02+0x00+0x00+0x04 = 0x06 ⇒ CC = 0xFA
        let text = ":020000040000FA\n:00000001FF\n";
        let e = parse_hex(text).unwrap_err();
        assert!(e.contains("0x04"), "{e}");
    }

    /// 空 HEX（只有 EOF）⇒ 点名"一个数据字节都没有"。
    #[test]
    fn an_empty_hex_is_refused() {
        let e = parse_hex(":00000001FF\n").unwrap_err();
        assert!(e.contains("一个数据字节都没有"), "{e}");
    }
}
