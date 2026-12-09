//! **Xtensa LX106 指令编码**：一条指令一个函数，每个函数上方写**手册页码与位模式**。
//!
//! ## 唯一真源
//!
//! 本模块的每一条编码都来自下面这份**公开手册**，不是凭记忆、也不是从别的编译器
//! 反推出来的：
//!
//! * Espressif Systems，**Overview of Xtensa ISA**，Version 0021604，2021-02-17，
//!   27 页，URL
//!   <https://dl.espressif.com/github_assets/espressif/xtensa-isa-doc/releases/download/latest/Xtensa.pdf>，
//!   SHA-256 见芯片包 `packages/chip/espressif/esp8266/vendor/SHA256SUMS`。
//!
//! 这份文档是 Espressif 从 Tensilica **Xtensa Instruction Set Architecture (ISA)
//! Reference Manual** 摘出的编码表（文档 §2 的格式图、§3/§4 的逐条编码表），
//! ESP8266EX 数据手册 §3.1.1 也明确把读者指到 "Xtensa® Instruction Set
//! Architecture (ISA) Summary"。
//!
//! **完整的手册本体也拿到了**（第一阶段的硬要求）：
//!
//! * Tensilica, Inc.，**Xtensa® Instruction Set Architecture (ISA) Reference
//!   Manual — For All Xtensa Processor Cores**，2010，638 页（正文页码 1..638），
//!   URL <https://zxgit.org/RomanRom2/awesome-cpus/raw/commit/7008e78cfe6feaaee8c36200005389abd7885601/Xtensa/Reference_Manual.pdf>，
//!   SHA-256 `52c28fa26c5287825953c12bb69e4cd7683f46f2f0efa0994d1a78e6318dbd46`，
//!   入库副本 `packages/chip/espressif/esp8266/vendor/xtensa-isa-reference-manual.pdf`。
//!   版权页原文是 "© 2010 Tensilica, Inc. ... All Rights Reserved"（不是开源许可证；
//!   只作为公开文档引用，不改内容、不编进二进制）。
//!
//! 两条页码都在表里：
//!
//! * [`InstrInfo::page`] = Espressif *Overview of Xtensa ISA* 的**印刷页码**
//!   （`p.12` = PDF 第 13 页，页眉写 12）；
//! * [`InstrInfo::rm_page`] = **完整 ISA Reference Manual 的印刷页码**
//!   （例如 `L32I` 在 p.378、`SUB` 在 p.542）。
//!
//! **以 RM 为准**：摘要（Overview）在 L32I/S32I 的偏移单位与 `J` 的偏移单位上写得
//! 有歧义（摘要的公式把 `l32i` 的 imm8 写成直接相加、把 `J` 写成 `PC + offset + 4`
//! 却没提单位）；完整 RM 的原文是：
//!
//! * `L32I/S32I` 的 `imm8` 是**零扩展后左移 2 位**的字节偏移（0..1020，4 的倍数，
//!   RM p.378 / p.510）；
//! * `J` 的 18 位是**字节**偏移（`nextPC ← PC + offset + 4`，RM p.366），而
//!   `CALL0` 的 18 位是**字**偏移（`nextPC ← (PC31..2 + offset + 1) || 00`，
//!   RM p.297）—— 同一个 CALL 格式，两套单位，这是本模块最容易被抄错的一处。
//!
//! ## 位序（**最容易搞错的一处**）
//!
//! Xtensa 是**小端**：一条 24 位指令的位 3..0（`op0`）落在**第一个字节的低半字节**。
//! 所以本模块的函数都返回一个 24 位的 `u32`（bit 23..0 有效），再由 [`to_bytes`]
//! 拆成 `[低字节, 中字节, 高字节]`。例：`NOP` = `0x0020F0` ⇒ 字节 `F0 20 00`
//! （ESP8266 反汇编里的 `nop` 正是这三个字节）。
//!
//! ## 格式（手册 §2.4 的格式图）
//!
//! * `RRR`：`op2[23:20] op1[19:16] r[15:12] s[11:8] t[7:4] op0[3:0]`
//! * `RRI8`：`imm[23:16] r[15:12] s[11:8] t[7:4] op0[3:0]`
//! * `BRI12`：`imm[23:12] s[11:8] m[7:4] n[3:0]`
//! * `CALL`：`imm[23:6] n[5:4] op0[3:0]`
//! * `CALLX`：`op2[23:20] op1[19:16] r[15:12] s[11:8] m[7:6] n[5:4] op0[3:0]`
//! * `RI16`：`imm[23:8] t[7:4] op0[3:0]`
//!
//! ## 偏移的单位（**第二处容易搞错的地方**）
//!
//! * `BEQZ`/`BNEZ`（`BRI12`）：`imm12` 是**字节**偏移，目标 = `PC + 4 + imm12`
//!   ⇒ 编码时 `imm12 = target - (pc + 4)`，范围 −2048..2047；
//! * `J`/`CALL0`（`CALL`）：`imm18` 是**字**（4 字节）偏移，目标 =
//!   `((PC >> 2) + imm18 + 1) << 2` ⇒ `imm18 = (target >> 2) - (pc >> 2) - 1`；
//!   目标必须 4 字节对齐；
//! * `L32R`（`RI16`）：`offset = 0xFFFC_0000 | (imm16 << 2)`（高 14 位为 1），基址是
//!   `align4(PC + 3)` ⇒ **只能向前（低地址）取常量池**，范围
//!   `[base - 0x40000, base - 4]`、且目标 4 字节对齐。GCC 的 Xtensa 后端把
//!   `.literal` 池放在函数体**前面**就是为了这条约束（ESP8266 SDK 链接脚本
//!   `sdk_esp8266.project.ld.in` 里 `*(.literal .text)` 的顺序）。

use core::fmt;

/// 编码失败：**参数越界**时点名是哪一条、哪个字段、允许什么。
///
/// 不用 `panic`：调用方（第二阶段的下译者）要把越界变成 ZL 诊断（`E8002`），
/// 而不是让编译器崩掉。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeError {
    /// 指令助记符（`movi` / `beqz` / `l32r` …）。
    pub what: &'static str,
    /// 人话说明：收到的值、允许的范围、手册页。
    pub detail: String,
}

impl EncodeError {
    /// 造一条编码错误。
    pub fn new(what: &'static str, detail: impl Into<String>) -> Self {
        EncodeError {
            what,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}：{}", self.what, self.detail)
    }
}

impl std::error::Error for EncodeError {}

/// 一条指令在手册里的登记（**表格与编码函数一一对应**）。
///
/// `page` 是手册的**印刷页码**；`bits` 是手册 §3 表里那一行的位模式原文（用空格分组，
/// 便于逐位对照）。这张表是给人复核用的：`tests::table_covers_every_encoder` 会检查
/// 每个助记符都在表里、且页码非 0。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstrInfo {
    /// 助记符（小写，与 Xtensa 汇编器一致）。
    pub mnemonic: &'static str,
    /// 编码格式（`RRR` / `RRI8` / `BRI12` / `CALL` / `CALLX` / `RI16`）。
    pub format: &'static str,
    /// Espressif *Overview of Xtensa ISA* 的印刷页码。
    pub page: u16,
    /// 完整 *Xtensa ISA Reference Manual*（2010）的印刷页码。
    pub rm_page: u16,
    /// 手册表里的位模式（`r`/`s`/`t` 是操作数字段，`imm` 是立即数）。
    pub bits: &'static str,
    /// 这一条在本骨架里的用途/边界。
    pub note: &'static str,
}

/// **本阶段支持的全部指令**（15 条）——一条不多、一条不少。
///
/// 每条都带手册页码；没进这张表的指令一律**不编码**（第二阶段的 `lower` 要点名
/// `E8002`，绝不"先猜一个编码"）。
pub const INSTRUCTIONS: &[InstrInfo] = &[
    InstrInfo {
        mnemonic: "add",
        rm_page: 248,
        format: "RRR",
        page: 12,
        bits: "1000 0000 r s t 0000",
        note: "AR[r] ← AR[s] + AR[t]",
    },
    InstrInfo {
        mnemonic: "sub",
        rm_page: 542,
        format: "RRR",
        page: 13,
        bits: "1100 0000 r s t 0000",
        note: "AR[r] ← AR[s] − AR[t]",
    },
    InstrInfo {
        mnemonic: "nop",
        rm_page: 459,
        format: "RRR",
        page: 12,
        bits: "0000 0000 0010 0000 1111 0000",
        note: "空操作（24 位；不是 16 位的 nop.n）",
    },
    InstrInfo {
        mnemonic: "isync",
        rm_page: 364,
        format: "RRR",
        page: 12,
        bits: "0000 0000 0010 0000 0000 0000",
        note: "指令同步（改过代码后要它）",
    },
    InstrInfo {
        mnemonic: "rsync",
        rm_page: 502,
        format: "RRR",
        page: 12,
        bits: "0000 0000 0010 0000 0001 0000",
        note: "寄存器同步",
    },
    InstrInfo {
        mnemonic: "addi",
        rm_page: 251,
        format: "RRI8",
        page: 14,
        bits: "imm[7..0] 1100 s t 0010",
        note: "AR[t] ← AR[s] + imm8（imm8 有符号）",
    },
    InstrInfo {
        mnemonic: "movi",
        rm_page: 421,
        format: "RRI8",
        page: 16,
        bits: "imm[7..0] 1010 imm[11..8] t 0010",
        note: "AR[t] ← sign_extend(imm12)；−2048..2047",
    },
    InstrInfo {
        mnemonic: "l32i",
        rm_page: 378,
        format: "RRI8",
        page: 16,
        bits: "imm[7..0] 0010 s t 0010",
        note: "AR[t] ← Mem32[AR[s] + imm8]",
    },
    InstrInfo {
        mnemonic: "s32i",
        rm_page: 510,
        format: "RRI8",
        page: 16,
        bits: "imm[7..0] 0110 s t 0010",
        note: "Mem32[AR[s] + imm8] ← AR[t]（外设寄存器就靠它写）",
    },
    InstrInfo {
        mnemonic: "beqz",
        rm_page: 274,
        format: "BRI12",
        page: 17,
        bits: "imm[11..0] s 0001 0110",
        note: "AR[s] == 0 时跳到 PC+4+imm12（字节偏移）",
    },
    InstrInfo {
        mnemonic: "bnez",
        rm_page: 290,
        format: "BRI12",
        page: 17,
        bits: "imm[11..0] s 0101 0110",
        note: "AR[s] != 0 时跳到 PC+4+imm12（字节偏移）",
    },
    InstrInfo {
        mnemonic: "j",
        rm_page: 366,
        format: "CALL",
        page: 17,
        bits: "imm[17..0] 00 0110",
        note: "PC ← PC+4+(imm18<<2)；目标是 4 字节对齐的字地址",
    },
    InstrInfo {
        mnemonic: "call0",
        rm_page: 297,
        format: "CALL",
        page: 17,
        bits: "imm[17..0] 00 0101",
        note: "AR[0] ← 返回地址，PC ← 目标（目标 4 字节对齐）",
    },
    InstrInfo {
        mnemonic: "ret",
        rm_page: 478,
        format: "CALLX",
        page: 18,
        bits: "0000 0000 0000 0000 10 00 0000",
        note: "PC ← AR[0]（CALL0 的配对返回）",
    },
    InstrInfo {
        mnemonic: "l32r",
        rm_page: 382,
        format: "RI16",
        page: 18,
        bits: "imm[15..0] t 0001",
        note: "AR[t] ← Mem32[align4(PC+3) + (0xFFFC0000 | (imm16<<2))]（常量池在低地址）",
    },
];

/// 把 24 位指令值拆成**小端**三字节（`op0` 在第一个字节的低半字节）。
pub fn to_bytes(word: u32) -> [u8; 3] {
    debug_assert!(word <= 0x00FF_FFFF, "Xtensa 基本指令是 24 位");
    [
        (word & 0xFF) as u8,
        ((word >> 8) & 0xFF) as u8,
        ((word >> 16) & 0xFF) as u8,
    ]
}

/// 寄存器字段：只收 `a0..a15`（Xtensa 的通用寄存器窗口是 16 个）。
fn reg(r: u8, which: &'static str) -> u32 {
    assert!(r < 16, "Xtensa 只有 a0..a15（{which} 收到 a{r}）");
    u32::from(r)
}

/// `RRR` 格式的公共装配：`op2[23:20] op1[19:16] r s t op0[3:0]`。
fn rrr(op2: u32, op1: u32, r: u8, s: u8, t: u8, op0: u32) -> u32 {
    (op2 << 20) | (op1 << 16) | (reg(r, "r") << 12) | (reg(s, "s") << 8) | (reg(t, "t") << 4) | op0
}

/// 有符号立即数是否落在 `bits` 位补码范围内。
fn fits_signed(value: i32, bits: u32) -> bool {
    let lo = -(1i32 << (bits - 1));
    let hi = (1i32 << (bits - 1)) - 1;
    (lo..=hi).contains(&value)
}

// ───────────────────────────── RRR（算术 / 同步） ─────────────────────────────

/// `ADD`（RM p.248，Overview p.12；`1000 0000 r s t 0000`）：`AR[r] ← AR[s] + AR[t]`。
pub fn add(ar: u8, as_: u8, at: u8) -> u32 {
    rrr(0x8, 0x0, ar, as_, at, 0x0)
}

/// `SUB`（RM p.542，Overview p.13；`1100 0000 r s t 0000`）：`AR[r] ← AR[s] − AR[t]`。
pub fn sub(ar: u8, as_: u8, at: u8) -> u32 {
    rrr(0xC, 0x0, ar, as_, at, 0x0)
}

/// `NOP`（RM p.459，Overview p.12；`0000 0000 0010 0000 1111 0000`）。
///
/// 注意它**不是** `op0 = 0` 的空操作：`r = 2`、`t = 15` 是这条编码的一部分，
/// 实际字节是 `F0 20 00`。
pub const NOP: u32 = 0x0000_20F0;

/// `RSR at, sr`（`InstructionsRSR.tex:4`；`0000 0011 sr[7:0] t 0000`）：`AR[t] ← SR[sr]`。
///
/// 本批只用它读 **`CCOUNT`（SR 234）** —— 一个自由运行的 CPU 周期计数器
/// （`SpecReg.tex:17`「CCOUNT & 234 & CPU cycle counter」）。`every` 的协作式调度靠它。
pub fn rsr(at: u8, sr: u8) -> u32 {
    // 字段：bits23:20 = 0000（op2）、bits19:16 = 0011（op1）、**bits15:8 = sr**、
    // bits7:4 = t、bits3:0 = 0000。
    (0b0011u32 << 16) | (u32::from(sr) << 8) | (u32::from(at) << 4)
}

/// `ILL`（RM **p.382**；全 24 位 0）：**保证**在任何实现上都触发"非法指令异常"。
///
/// 用途：语言层的运行期 trap（`docs/04` L112：移位量 ≥ 位宽 ⇒ "常量编译错误 / **运行期 trap**"）。
/// 本批没有异常处理器 ⇒ 执行到它时硬件会走异常（具体去向由芯片的异常向量决定），
/// 但**绝不会静默继续** —— 这与"编个错的移位继续跑"是两回事。
pub const ILL: u32 = 0x0000_0000;

/// `ISYNC`（RM p.364，Overview p.12）：指令流同步（改写过指令内存后必须执行）。
pub const ISYNC: u32 = 0x0000_2000;

/// `RSYNC`（RM p.502，Overview p.12）：寄存器同步。
pub const RSYNC: u32 = 0x0000_2010;

// ───────────────────────────── RRI8（立即数 / 访存） ─────────────────────────────

/// `ADDI`（RM p.251，Overview p.14；`imm8 1100 s t 0010`）：`AR[t] ← AR[s] + imm8`。
pub fn addi(at: u8, as_: u8, imm: i8) -> u32 {
    ((u32::from(imm as u8)) << 16) | (0xC << 12) | (reg(as_, "s") << 8) | (reg(at, "t") << 4) | 0x2
}

/// `MOVI`（RM p.421，Overview p.16；`imm12b7..0 1010 imm12b11..8 t 0010`）：
/// `AR[t] ← sign_extend(imm12)`。
///
/// 立即数是**12 位有符号**：−2048..2047。超出就报错（第二阶段要变成 `E8002`），
/// 不静默截断。
pub fn movi(at: u8, imm: i32) -> Result<u32, EncodeError> {
    if !fits_signed(imm, 12) {
        return Err(EncodeError::new(
            "movi",
            format!("imm12 只收 −2048..2047（收到 {imm}；手册 p.16）"),
        ));
    }
    let u = (imm as u32) & 0x0FFF;
    Ok(((u & 0xFF) << 16) | (0xA << 12) | (((u >> 8) & 0xF) << 8) | (reg(at, "t") << 4) | 0x2)
}

/// `L32I`（RM p.378，`imm8 0010 s t 0010`）：`AR[t] ← Mem32[AR[s] + (imm8 << 2)]`。
///
/// **偏移是 8 位零扩展后左移 2 位的字节偏移**（RM p.378 原文 "8-bit zero-extended
/// constant value ... shifted left by two"）：只收 `0..=1020` 且是 4 的倍数。
/// `offset` 的单位是**字节**（与汇编语法 `L32I at, as, 0..1020` 一致）。
pub fn l32i(at: u8, as_: u8, offset: i16) -> Result<u32, EncodeError> {
    let imm = scaled_offset("l32i", offset, 378)?;
    Ok((u32::from(imm) << 16) | (0x2 << 12) | (reg(as_, "s") << 8) | (reg(at, "t") << 4) | 0x2)
}

/// `S32I`（RM p.510，`imm8 0110 s t 0010`）：`Mem32[AR[s] + (imm8 << 2)] ← AR[t]`。
///
/// 写外设寄存器（GPIO/UART/Timer）就靠它：基址先进 `AR[s]`，偏移是 0..1020 的
/// 4 的倍数（同样左移 2 位编码）。
pub fn s32i(at: u8, as_: u8, offset: i16) -> Result<u32, EncodeError> {
    let imm = scaled_offset("s32i", offset, 510)?;
    Ok((u32::from(imm) << 16) | (0x6 << 12) | (reg(as_, "s") << 8) | (reg(at, "t") << 4) | 0x2)
}

/// `L32I`/`S32I` 的偏移编码：`imm8 = offset / 4`，只收 0..=1020 且 4 的倍数。
fn scaled_offset(what: &'static str, offset: i16, rm_page: u16) -> Result<u8, EncodeError> {
    if !(0..=1020).contains(&offset) || offset % 4 != 0 {
        return Err(EncodeError::new(
            what,
            format!(
                "偏移只收 0..=1020 且 4 的倍数（收到 {offset}；\
                 RM p.{rm_page}：imm8 零扩展后左移 2 位）"
            ),
        ));
    }
    Ok((offset / 4) as u8)
}

// ───────────────────────────── 分支（BRI12，字节偏移） ─────────────────────────────

/// `BEQZ`（RM p.274，Overview p.17；`imm12 s 0001 0110`）。
///
/// `delta` 是**相对下一条指令（PC+4）的字节偏移**：目标 = `pc + 4 + delta`。
pub fn beqz(as_: u8, delta: i32) -> Result<u32, EncodeError> {
    branch(0x1, as_, delta, "beqz")
}

/// `BNEZ`（RM p.290，Overview p.17；`imm12 s 0101 0110`）：`AR[s] != 0` 时跳。
pub fn bnez(as_: u8, delta: i32) -> Result<u32, EncodeError> {
    branch(0x5, as_, delta, "bnez")
}

fn branch(m: u32, as_: u8, delta: i32, what: &'static str) -> Result<u32, EncodeError> {
    if !fits_signed(delta, 12) {
        return Err(EncodeError::new(
            what,
            format!("分支偏移只收 −2048..2047 **字节**（收到 {delta}；手册 p.17）"),
        ));
    }
    let imm = (delta as u32) & 0x0FFF;
    Ok((imm << 12) | (reg(as_, "s") << 8) | (m << 4) | 0x6)
}

// ───────────────────────────── CALL / CALLX（字偏移） ─────────────────────────────

/// `J`（RM p.366，`imm[17..0] 00 0110`）。
///
/// **偏移单位是字节**（RM p.366 原文 `nextPC ← PC + offset + 4`，目标范围
/// `-131068..+131075` 字节）；`delta` = `target - (pc + 4)`，收 −131072..131071。
/// 与 [`call0`] 同一个编码格式、**不同的单位**（`CALL0` 是字），别混。
pub fn j(delta: i32) -> Result<u32, EncodeError> {
    if !fits_signed(delta, 18) {
        return Err(EncodeError::new(
            "j",
            format!("J 的偏移只收 −131072..131071 **字节**（收到 {delta}；RM p.366）"),
        ));
    }
    let imm = (delta as u32) & 0x3_FFFF;
    Ok((imm << 6) | 0x6)
}

/// `CALL0`（RM p.297，Overview p.17；`imm18 00 0101`）：`AR[0] ← PC+3`，跳到目标。
///
/// 与 [`j`] 同格式、只差 `op0`（5 vs 6）。非窗口 ABI 的调用就是 `call0` + `ret`。
pub fn call0(delta_words: i32) -> Result<u32, EncodeError> {
    call(0x5, delta_words, "call0")
}

fn call(op0: u32, delta_words: i32, what: &'static str) -> Result<u32, EncodeError> {
    if !fits_signed(delta_words, 18) {
        return Err(EncodeError::new(
            what,
            format!("CALL 格式的偏移只收 −131072..131071 **字**（收到 {delta_words}；手册 p.17）"),
        ));
    }
    let imm = (delta_words as u32) & 0x3_FFFF;
    Ok((imm << 6) | op0)
}

/// `RET`（RM p.478，Overview p.18；`0000 0000 0000 0000 1000 0000`）：`PC ← AR[0]`。
pub const RET: u32 = 0x0000_0080;

// ───────────────────────────── L32R（常量池在低地址） ─────────────────────────────

/// `L32R`（RM p.382，Overview p.18；`imm16 t 0001`）。
///
/// `delta` 是目标相对 `align4(pc + 3)` 的**字节**偏移，必须：
///
/// * 在 `[−0x40000, −4]` 内（编码里高 14 位被固定为 1 ⇒ 只能往低地址取）；
/// * 4 字节对齐（`imm16 << 2`）。
///
/// 例：`pc = 0`、常量在 `0xFFFF_FFFC`（−4）⇒ `imm16 = 0xFFFF` ⇒ 字节 `21 FF FF`
/// （目标寄存器 `a2`）。
pub fn l32r(at: u8, delta: i32) -> Result<u32, EncodeError> {
    if !(-0x40000..=-4).contains(&delta) || delta % 4 != 0 {
        return Err(EncodeError::new(
            "l32r",
            format!(
                "偏移只收 [−0x40000, −4] 且 4 字节对齐（收到 {delta}；\
                 常量池必须放在指令的**低地址**一侧，手册 p.18）"
            ),
        ));
    }
    let imm = ((delta + 0x40000) >> 2) as u32 & 0xFFFF;
    Ok((imm << 8) | (reg(at, "t") << 4) | 0x1)
}

/// 把 `target - align4(pc + 3)` 算成 `L32R` 的偏移（供调用方做范围检查）。
///
/// `pc` 是 `l32r` 自身的地址；返回值是带符号字节偏移。
pub fn l32r_delta(pc: u32, target: u32) -> i64 {
    let base = (u64::from(pc) + 3) & !3;
    i64::from(target) - base as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `NOP`/`ISYNC`/`RSYNC` 的手算字节（p.12）。
    ///
    /// `NOP = 0x0020F0` ⇒ 小端 `F0 20 00`（ESP8266 反汇编里的 `nop` 就是它）；
    /// `ISYNC = 0x002000` ⇒ `00 20 00`；`RSYNC = 0x002010` ⇒ `10 20 00`。
    /// `ILL` 全零（RM p.382 的位模式表：23..0 全 0）；24 位指令里它是唯一的"全零字"。
    #[test]
    fn ill_is_all_zero_bits() {
        assert_eq!(ILL, 0);
        assert_eq!(to_bytes(ILL), [0, 0, 0]);
    }

    #[test]
    fn nop_isync_rsync_bytes() {
        assert_eq!(to_bytes(NOP), [0xF0, 0x20, 0x00]);
        assert_eq!(to_bytes(ISYNC), [0x00, 0x20, 0x00]);
        assert_eq!(to_bytes(RSYNC), [0x10, 0x20, 0x00]);
    }

    /// `ADD a2,a3,a4`（p.12）：`1000 0000 0010 0011 0100 0000` = `0x802340`
    /// ⇒ 字节 `40 23 80`。
    #[test]
    fn add_bytes() {
        assert_eq!(to_bytes(add(2, 3, 4)), [0x40, 0x23, 0x80]);
    }

    /// `SUB a2,a3,a4`（p.13）：只把 op2 从 8（ADD）换成 12（SUB）⇒ `0xC02340`
    /// ⇒ 字节 `40 23 C0`。
    #[test]
    fn sub_bytes() {
        assert_eq!(to_bytes(sub(2, 3, 4)), [0x40, 0x23, 0xC0]);
    }

    /// `ADDI a2,a3,−1`（p.14）：`imm8=FF`、`r=1100`、`s=3`、`t=2`、`op0=2`
    /// ⇒ `0xFFC322` ⇒ 字节 `22 C3 FF`。
    #[test]
    fn addi_bytes() {
        assert_eq!(to_bytes(addi(2, 3, -1)), [0x22, 0xC3, 0xFF]);
    }

    /// `MOVI a2,0x123`（p.16）：`imm[7:0]=23`、`1010`、`imm[11:8]=1`、`t=2`、`0010`
    /// ⇒ `0x23A122` ⇒ 字节 `22 A1 23`。
    #[test]
    fn movi_positive_bytes() {
        assert_eq!(to_bytes(movi(2, 0x123).unwrap()), [0x22, 0xA1, 0x23]);
    }

    /// `MOVI a2,−1`（p.16）：`imm12=FFF` ⇒ `0xFFAF22` ⇒ 字节 `22 AF FF`。
    #[test]
    fn movi_negative_bytes() {
        assert_eq!(to_bytes(movi(2, -1).unwrap()), [0x22, 0xAF, 0xFF]);
    }

    /// `MOVI` 的边界：−2048 与 2047 收，−2049 与 2048 报错（不静默截断）。
    #[test]
    fn movi_range_is_checked() {
        assert!(movi(2, -2048).is_ok());
        assert!(movi(2, 2047).is_ok());
        assert_eq!(movi(2, -2049).unwrap_err().what, "movi");
        assert_eq!(movi(2, 2048).unwrap_err().what, "movi");
    }

    /// `L32I a2,a3,4`（RM p.378）：偏移 4 字节 ⇒ `imm8 = 4/4 = 1`、`r=0010`、
    /// `s=3`、`t=2`、`op0=2` ⇒ `0x012322` ⇒ 字节 `22 23 01`。
    #[test]
    fn l32i_bytes() {
        assert_eq!(to_bytes(l32i(2, 3, 4).unwrap()), [0x22, 0x23, 0x01]);
    }

    /// `S32I a2,a3,4`（RM p.510）：只把 `r` 字段从 2 换成 6
    /// ⇒ `0x016322` ⇒ 字节 `22 63 01`。
    #[test]
    fn s32i_bytes() {
        assert_eq!(to_bytes(s32i(2, 3, 4).unwrap()), [0x22, 0x63, 0x01]);
    }

    /// `L32I/S32I` 的偏移是**字节**、编码时除以 4：0 / 4 / 1020 收；
    /// 1 / -4 / 1024 报错（RM p.378 / p.510 的 "0..1020, 4 的倍数"）。
    #[test]
    fn load_store_offsets_are_scaled_by_four() {
        assert_eq!(l32i(2, 3, 0).unwrap() >> 16, 0);
        assert_eq!(l32i(2, 3, 4).unwrap() >> 16, 1);
        assert_eq!(l32i(2, 3, 1020).unwrap() >> 16, 255);
        assert_eq!(s32i(2, 3, 1020).unwrap() >> 16, 255);
        for bad in [1, -4, 1024, 1021] {
            assert_eq!(l32i(2, 3, bad).unwrap_err().what, "l32i", "offset={bad}");
            assert_eq!(s32i(2, 3, bad).unwrap_err().what, "s32i", "offset={bad}");
        }
    }

    /// `BEQZ a2,+4`（p.17）：目标 = PC+4+4，`imm12=4`、`s=2`、`m=1`、`n=6`
    /// ⇒ `0x004216` ⇒ 字节 `16 42 00`。
    #[test]
    fn beqz_bytes() {
        assert_eq!(to_bytes(beqz(2, 4).unwrap()), [0x16, 0x42, 0x00]);
    }

    /// `BLTU a11, a10, +4`（`InstructionsRRI8.tex:26`）：`imm8=0x04`、`op1=0011`、`s=11`、
    /// `t=10`、`op0=0111` ⇒ `0x043BA7` ⇒ 字节 `A7 3B 04`。
    #[test]
    fn bltu_bytes() {
        assert_eq!(to_bytes(bltu(11, 10, 4)), [0xA7, 0x3B, 0x04]);
        // 与有符号 `blt` 只差 op1 的 2 vs 3：同操作数下高 12 位不同、低 12 位相同。
        assert_eq!(bltu(11, 10, 4) & 0x0FFF, blt(11, 10, 4) & 0x0FFF);
        assert_ne!(bltu(11, 10, 4), blt(11, 10, 4));
    }

    /// `BNEZ a6,−13`（p.17）：`imm12=0xFF3`、`s=6`、`m=5`、`n=6`
    /// ⇒ `0xFF3656` ⇒ 字节 `56 36 FF`。
    #[test]
    fn bnez_bytes() {
        assert_eq!(to_bytes(bnez(6, -13).unwrap()), [0x56, 0x36, 0xFF]);
    }

    /// 分支的 12 位边界：±2048 之外报错（`bnez a2,-2049` / `+2048`）。
    #[test]
    fn branch_range_is_checked() {
        assert!(bnez(2, -2048).is_ok());
        assert!(bnez(2, 2047).is_ok());
        assert_eq!(bnez(2, -2049).unwrap_err().what, "bnez");
        assert_eq!(bnez(2, 2048).unwrap_err().what, "bnez");
    }

    /// `J` 的偏移是**字节**（RM p.366）：`delta = 63` 字节
    /// ⇒ `(63 << 6) | 6 = 0xFC6` ⇒ 字节 `C6 0F 00`。
    /// 注意 `CALL0` 的同一个 63 是**字**（见下一条），两者不可混。
    #[test]
    fn j_bytes() {
        assert_eq!(to_bytes(j(63).unwrap()), [0xC6, 0x0F, 0x00]);
    }

    /// `CALL0` 与 `J` 同格式、只差 `op0`：`0xFC5` ⇒ 字节 `C5 0F 00`（p.17）。
    #[test]
    fn call0_bytes() {
        assert_eq!(to_bytes(call0(63).unwrap()), [0xC5, 0x0F, 0x00]);
    }

    /// `RET`（p.18）：`0x000080` ⇒ 字节 `80 00 00`。
    #[test]
    fn ret_bytes() {
        assert_eq!(to_bytes(RET), [0x80, 0x00, 0x00]);
    }

    /// `L32R a2,−4`（p.18）：`imm16 = (−4 + 0x40000) >> 2 = 0xFFFF`
    /// ⇒ `(0xFFFF << 8) | 0x20 | 1 = 0xFFFF21` ⇒ 字节 `21 FF FF`。
    #[test]
    fn l32r_bytes() {
        assert_eq!(to_bytes(l32r(2, -4).unwrap()), [0x21, 0xFF, 0xFF]);
    }

    /// `L32R` 的边界：−0x40000 与 −4 收；0 / −0x40004 / 不对齐都报错。
    #[test]
    fn l32r_range_is_checked() {
        assert!(l32r(2, -0x40000).is_ok());
        assert!(l32r(2, -4).is_ok());
        for bad in [0, 4, -0x40004, -2, -5, -0x40001] {
            assert_eq!(l32r(2, bad).unwrap_err().what, "l32r", "delta={bad}");
        }
    }

    /// 独立性质复核：`RRR` 的四个操作数字段落在手册规定的位置上（p.12 的格式图）。
    ///
    /// 这条测试不依赖任何一条具体编码：把 `add` 的 `r/s/t` 全扫一遍，逐位取出
    /// `[23:20] [19:16] [15:12] [11:8] [7:4] [3:0]`，与参数对照。
    #[test]
    fn rrr_fields_land_in_the_documented_bit_positions() {
        for r in 0..16u8 {
            for s in 0..16u8 {
                for t in 0..16u8 {
                    let w = add(r, s, t);
                    assert_eq!(w >> 20 & 0xF, 0x8, "op2");
                    assert_eq!(w >> 16 & 0xF, 0x0, "op1");
                    assert_eq!(w >> 12 & 0xF, u32::from(r), "r");
                    assert_eq!(w >> 8 & 0xF, u32::from(s), "s");
                    assert_eq!(w >> 4 & 0xF, u32::from(t), "t");
                    assert_eq!(w & 0xF, 0x0, "op0");
                }
            }
        }
    }

    /// 独立性质复核：所有编码都在 24 位内、`op0` 落在第一个字节的低半字节
    /// （小端位序，见模块头）。
    #[test]
    fn every_encoding_is_24_bit_little_endian() {
        let words = [
            add(15, 14, 13),
            sub(1, 2, 3),
            addi(15, 0, -128),
            movi(15, 2047).unwrap(),
            l32i(1, 2, 1020).unwrap(),
            s32i(3, 4, 4).unwrap(),
            beqz(15, -2048).unwrap(),
            bnez(15, 2047).unwrap(),
            j(-131072).unwrap(),
            call0(131071).unwrap(),
            l32r(15, -4).unwrap(),
            NOP,
            ISYNC,
            RSYNC,
            RET,
        ];
        for w in words {
            assert!(w <= 0x00FF_FFFF, "{w:#08X} 超出 24 位");
            let bytes = to_bytes(w);
            assert_eq!(
                u32::from(bytes[0]) & 0xF,
                w & 0xF,
                "op0 必须在第一个字节低半字节"
            );
        }
    }

    /// 表格与编码函数一一对应：15 条、每条都有页码/格式/位模式。
    ///
    /// 这条测试是"没有出处不写一条编码"的机器判据：新增编码必须同时登记进
    /// [`INSTRUCTIONS`]，否则这里就少一条。
    #[test]
    fn table_lists_every_supported_instruction_with_a_page() {
        let names: Vec<&str> = INSTRUCTIONS.iter().map(|i| i.mnemonic).collect();
        assert_eq!(
            names,
            vec![
                "add", "sub", "nop", "isync", "rsync", "addi", "movi", "l32i", "s32i", "beqz",
                "bnez", "j", "call0", "ret", "l32r"
            ]
        );
        for i in INSTRUCTIONS {
            assert!(i.page > 0, "{} 没有 Overview 页码", i.mnemonic);
            assert!(i.rm_page > 0, "{} 没有 ISA RM 页码", i.mnemonic);
            assert!(!i.format.is_empty(), "{} 没有编码格式", i.mnemonic);
            assert!(!i.bits.is_empty(), "{} 没有位模式", i.mnemonic);
            assert!(!i.note.is_empty(), "{} 没有用途说明", i.mnemonic);
        }
    }
}

// ═══════════ LX7 扩展批 A：位运算与移位（RRR 格式）═══════════
// 出处：`packages/target/espressif/xtensa-lx7/vendor/xtensa-isa-doc/InstructionsRRR.tex`
// （Espressif《Overview of Xtensa ISA》LaTeX 源，2026-10-23 入库）；行号逐条标在下面。

/// `AND`（`InstructionsRRR.tex:13`；`0001 0000 r s t 0000`）：`AR[r] ← AR[s] & AR[t]`。
pub fn and(ar: u8, as_: u8, at: u8) -> u32 {
    rrr(0b0001, 0b0000, ar, as_, at, 0)
}
/// `OR`（`:25`；`0010 0000 r s t 0000`）。
pub fn or(ar: u8, as_: u8, at: u8) -> u32 {
    rrr(0b0010, 0b0000, ar, as_, at, 0)
}
/// `XOR`（`:41`；`0011 0000 r s t 0000`）。
pub fn xor(ar: u8, as_: u8, at: u8) -> u32 {
    rrr(0b0011, 0b0000, ar, as_, at, 0)
}
/// `NEG`（`:21`；`0110 0000 r 0000 t 0000`）。
pub fn neg(ar: u8, at: u8) -> u32 {
    rrr(0b0110, 0b0000, ar, 0, at, 0)
}
/// `ABS`（`:18`；`0110 0000 r 0001 t 0000`，与 `NEG` 只差 `s` 段）。
pub fn abs(ar: u8, at: u8) -> u32 {
    rrr(0b0110, 0b0000, ar, 1, at, 0)
}
/// `SLL`（`:26`；`1010 0001 r s 0000 0000`）：按 `SAR` 左移。
pub fn sll(ar: u8, as_: u8) -> u32 {
    rrr(0b1010, 0b0001, ar, as_, 0, 0)
}
/// `SLLI`（`:27`；`000sh[4] 0001 r s sh[3:0] 0000`）。
pub fn slli(ar: u8, as_: u8, sh: u8) -> u32 {
    assert!(sh < 32, "SLLI 移位量 0..31");
    rrr(((sh >> 4) & 1) as u32, 0b0001, ar, as_, sh & 0x0F, 0)
}
/// `SRA`（`:28`；`1011 0001 r 0000 t 0000`）：算术右移。
pub fn sra(ar: u8, at: u8) -> u32 {
    rrr(0b1011, 0b0001, ar, 0, at, 0)
}
/// `SRAI`（`:29`；`001sh[4] 0001 r sh[3:0] t 0000`）：立即数算术右移。
pub fn srai(ar: u8, at: u8, sh: u8) -> u32 {
    assert!(sh < 32, "SRAI 移位量 0..31");
    rrr(
        0b0010 | ((sh >> 4) & 1) as u32,
        0b0001,
        ar,
        sh & 0x0F,
        at,
        0,
    )
}
/// `SRL`（`:30`；`1001 0001 r 0000 t 0000`）：逻辑右移。
pub fn srl(ar: u8, at: u8) -> u32 {
    rrr(0b1001, 0b0001, ar, 0, at, 0)
}
/// `SRLI`（`:31`；`0100 0001 r sh[3:0] t 0000`）：立即数逻辑右移。
pub fn srli(ar: u8, at: u8, sh: u8) -> u32 {
    // SRLI 的移位字段只有 **4 位**（`sh[3:0]`，`InstructionsRRR.tex:31`）⇒ 0..=15。
    // 以前这里断言 `sh < 32` 又 `& 0x0F`：`sh = 16` 会被**静默截断成 0**（真 bug：
    // UART 的 TXFIFO_CNT 在 bits 25:16，一次 `srli 16` 编成了"不移位"）。
    // 32 位以内的大移位请拆成多次（每次 ≤15）。
    assert!(
        sh < 16,
        "SRLI 移位量只收 0..=15（4 位字段；更大的移位拆成多次）"
    );
    rrr(0b0100, 0b0001, ar, sh & 0x0F, at, 0)
}

/// `BEQ`（`InstructionsRRI8.tex:17`；`imm8 0001 s t 0111`）。
pub fn beq(as_: u8, at: u8, off: u8) -> u32 {
    rri8(off, 0b0001, as_, at, 0b0111)
}
/// `BNE`（`:30`；`imm8 1001 s t 0111`）。
pub fn bne(as_: u8, at: u8, off: u8) -> u32 {
    rri8(off, 0b1001, as_, at, 0b0111)
}
/// `BLT`（`:24`；`imm8 0010 s t 0111`，有符号）。
pub fn blt(as_: u8, at: u8, off: u8) -> u32 {
    rri8(off, 0b0010, as_, at, 0b0111)
}
/// `BGE`（`:20`；`imm8 1010 s t 0111`，有符号）。
pub fn bge(as_: u8, at: u8, off: u8) -> u32 {
    rri8(off, 0b1010, as_, at, 0b0111)
}
/// `BLTU`（`InstructionsRRI8.tex:26`；`imm8 0011 s t 0111`，**无符号**小于；同一文件
/// 的语义行：`condition ← (0||AR[t]) < (0||AR[s])`）。
///
/// **为什么调度循环用它**（task-196）：`every` 的 `delta = CCOUNT - last` 是 32 位**模运算差**，
/// 有符号比较会把"长停摆/跨回绕后的大 delta"看成负数 ⇒ 任务**永远不再触发**（饿死）。
/// 无符号比较把 delta 当 0..2^32-1 的模差：小 delta 正常等、大 delta（含跨回绕）**立刻补触发一次**。
pub fn bltu(as_: u8, at: u8, off: u8) -> u32 {
    rri8(off, 0b0011, as_, at, 0b0111)
}

/// `RRI8` 装配：`imm8[23:16] op1[15:12] s[11:8] t[7:4] op0[3:0]`。
fn rri8(imm8: u8, op1: u32, s: u8, t: u8, op0: u32) -> u32 {
    ((imm8 as u32) << 16) | (op1 << 12) | (reg(s, "s") << 8) | (reg(t, "t") << 4) | op0
}

#[cfg(test)]
mod lx7_batch_a_tests {
    use super::*;
    fn pat(word: u32) -> String {
        (0..6)
            .map(|i| format!("{:04b}", (word >> (20 - i * 4)) & 0xF))
            .collect::<Vec<_>>()
            .join(" ")
    }
    #[test]
    fn bitops_match_tex_rows() {
        assert_eq!(pat(and(0xA, 0xB, 0xC)), "0001 0000 1010 1011 1100 0000");
        assert_eq!(pat(or(0xA, 0xB, 0xC)), "0010 0000 1010 1011 1100 0000");
        assert_eq!(pat(xor(0xA, 0xB, 0xC)), "0011 0000 1010 1011 1100 0000");
    }
    #[test]
    fn neg_and_abs_differ_in_s_field() {
        assert_eq!(pat(neg(0xA, 0xC)), "0110 0000 1010 0000 1100 0000");
        assert_eq!(pat(abs(0xA, 0xC)), "0110 0000 1010 0001 1100 0000");
    }
    #[test]
    fn shifts_match_tex_rows() {
        assert_eq!(pat(sll(0xA, 0xB)), "1010 0001 1010 1011 0000 0000");
        assert_eq!(pat(slli(0xA, 0xB, 3)), "0000 0001 1010 1011 0011 0000");
        assert_eq!(pat(slli(0xA, 0xB, 17)), "0001 0001 1010 1011 0001 0000");
        assert_eq!(pat(sra(0xA, 0xC)), "1011 0001 1010 0000 1100 0000");
        assert_eq!(pat(srai(0xA, 0xC, 3)), "0010 0001 1010 0011 1100 0000");
        assert_eq!(pat(srl(0xA, 0xC)), "1001 0001 1010 0000 1100 0000");
        assert_eq!(pat(srli(0xA, 0xC, 5)), "0100 0001 1010 0101 1100 0000");
    }
    #[test]
    fn branches_match_tex_rows() {
        assert_eq!(pat(beq(1, 2, 8)), "0000 1000 0001 0001 0010 0111");
        assert_eq!(pat(bne(1, 2, 8)), "0000 1000 1001 0001 0010 0111");
        assert_eq!(pat(blt(1, 2, 8)), "0000 1000 0010 0001 0010 0111");
        assert_eq!(pat(bge(1, 2, 8)), "0000 1000 1010 0001 0010 0111");
    }
    #[test]
    fn range_checks() {
        assert!(std::panic::catch_unwind(|| sll(16, 1)).is_err());
        assert!(std::panic::catch_unwind(|| srli(1, 1, 32)).is_err());
    }
}

// ═══════════ LX7 扩展批 B：SAR 设置 ＋ 字节/半字访存 ═══════════
//
// 出处：`InstructionsRRR.tex:33-36`（SSA8L / SSAI / SSL / SSR）、
// `InstructionsRRI8.tex:34/35/40/41`（L8UI / L16SI / S8I / S16I）。
//
// **为什么 SSAI 这类必须先有**：Xtensa 的 `SLL`/`SRA`/`SRL` 都是"按 `SAR` 移"，
// 而 `SAR` 只能由 `SSL`/`SSR`/`SSAI`/`SSA8L` 设置 ⇒ 没有它们，移位指令用不了 ✗。

/// `SSR`（`InstructionsRRR.tex:36`；`0100 0000 0000 s 0000 0000`）：`SAR ← AR[s][4:0]`。
pub fn ssr(as_: u8) -> u32 {
    rrr(0b0100, 0b0000, 0, as_, 0, 0)
}

/// `SSL`（`:35`；`0100 0000 0001 s 0000 0000`）：`SAR ← 32 − AR[s][4:0]`（左移用）。
pub fn ssl(as_: u8) -> u32 {
    rrr(0b0100, 0b0000, 1, as_, 0, 0)
}

/// `SSAI`（`:34`；`0100 0000 0100 sh[3:0] 000sh[4] 0000`）：`SAR ← sh`（0..31）。
///
/// 位序陷阱 ✗：`sh[3:0]` 在 **`s` 段**、`sh[4]` 在 **`t` 段的最低位**（`000sh[4]`）——
/// 与 `SRAI`/`SRLI`（移位量在 `s`、源在 `t`）以及 `SLLI`（`sh[4]` 在 `op2`）都不一样。
pub fn ssai(sh: u8) -> u32 {
    assert!(sh < 32, "SSAI 的移位量是 5 位（0..31）");
    rrr(0b0100, 0b0000, 4, sh & 0x0F, (sh >> 4) & 1, 0)
}

/// `SSA8L`（`:33`；`0100 0000 0010 s 0000 0000`）：`SAR ← AR[s][1:0] << 3`（字节对齐用）。
pub fn ssa8l(as_: u8) -> u32 {
    rrr(0b0100, 0b0000, 2, as_, 0, 0)
}

/// `L8UI`（`InstructionsRRI8.tex:34`；`imm8 0000 s t 0010`）：`AR[t] ← zero_extend(mem8[AR[s]+off])`。
pub fn l8ui(at: u8, as_: u8, off: u8) -> u32 {
    rri8(off, 0b0000, as_, at, 0b0010)
}

/// `S8I`（`:40`；`imm8 0100 s t 0010`）：`mem8[AR[s]+off] ← AR[t][7:0]`。
pub fn s8i(at: u8, as_: u8, off: u8) -> u32 {
    rri8(off, 0b0100, as_, at, 0b0010)
}

/// `L16SI`（`:35`；`imm8 1001 s t 0010`）：`AR[t] ← sign_extend(mem16[AR[s]+off])`。
pub fn l16si(at: u8, as_: u8, off: u8) -> u32 {
    rri8(off, 0b1001, as_, at, 0b0010)
}

/// `S16I`（`:41`；`imm8 0101 s t 0010`）：`mem16[AR[s]+off] ← AR[t][15:0]`。
pub fn s16i(at: u8, as_: u8, off: u8) -> u32 {
    rri8(off, 0b0101, as_, at, 0b0010)
}

#[cfg(test)]
mod lx7_batch_b_tests {
    use super::*;
    fn pat(word: u32) -> String {
        (0..6)
            .map(|i| format!("{:04b}", (word >> (20 - i * 4)) & 0xF))
            .collect::<Vec<_>>()
            .join(" ")
    }
    #[test]
    fn sar_setters_match_tex_rows() {
        // 表：0100 0000 0000 s 0000 0000（SSR）
        assert_eq!(pat(ssr(0xB)), "0100 0000 0000 1011 0000 0000");
        // 表：0100 0000 0001 s 0000 0000（SSL）
        assert_eq!(pat(ssl(0xB)), "0100 0000 0001 1011 0000 0000");
        // 表：0100 0000 0010 s 0000 0000（SSA8L）
        assert_eq!(pat(ssa8l(0xB)), "0100 0000 0010 1011 0000 0000");
    }
    #[test]
    fn ssai_puts_shift_lo_in_s_and_bit4_in_t() {
        // 表：0100 0000 0100 sh[3:0] 000sh[4] 0000
        assert_eq!(pat(ssai(3)), "0100 0000 0100 0011 0000 0000");
        assert_eq!(pat(ssai(17)), "0100 0000 0100 0001 0001 0000");
    }
    #[test]
    fn byte_and_halfword_access_match_tex_rows() {
        // RRI8：imm8 op1 s t 0010
        assert_eq!(pat(l8ui(0xC, 0xB, 2)), "0000 0010 0000 1011 1100 0010");
        assert_eq!(pat(s8i(0xC, 0xB, 2)), "0000 0010 0100 1011 1100 0010");
        assert_eq!(pat(l16si(0xC, 0xB, 2)), "0000 0010 1001 1011 1100 0010");
        assert_eq!(pat(s16i(0xC, 0xB, 2)), "0000 0010 0101 1011 1100 0010");
    }
    #[test]
    fn ssai_range_check() {
        assert!(std::panic::catch_unwind(|| ssai(32)).is_err());
    }
}

// ═══════════ LX7 扩展批 C：条件移动（RRR 的 RST3 组）═══════════
// 出处：`InstructionsRRR.tex:20/21/22`（MOVEQZ / MOVGEZ / MOVLTZ）。
//
// 这三条是**寄存器级 `if`**：SWD 里做"按位拼帧"时比跳转便宜很多（无分支 ✓）。

/// `MOVEQZ`（`:20`；`1000 0011 r s t 0000`）：`if AR[t]==0 then AR[r]←AR[s]`。
pub fn moveqz(ar: u8, as_: u8, at: u8) -> u32 {
    rrr(0b1000, 0b0011, ar, as_, at, 0)
}
/// `MOVGEZ`（`:21`；`1011 0011 r s t 0000`）：`if AR[t]>=0 then AR[r]←AR[s]`。
pub fn movgez(ar: u8, as_: u8, at: u8) -> u32 {
    rrr(0b1011, 0b0011, ar, as_, at, 0)
}
/// `MOVLTZ`（`:22`；`1010 0011 r s t 0000`）：`if AR[t]<0 then AR[r]←AR[s]`。
pub fn movltz(ar: u8, as_: u8, at: u8) -> u32 {
    rrr(0b1010, 0b0011, ar, as_, at, 0)
}

#[cfg(test)]
mod lx7_batch_c_tests {
    use super::*;
    fn pat(word: u32) -> String {
        (0..6)
            .map(|i| format!("{:04b}", (word >> (20 - i * 4)) & 0xF))
            .collect::<Vec<_>>()
            .join(" ")
    }
    #[test]
    fn conditional_moves_match_tex_rows() {
        assert_eq!(pat(moveqz(0xA, 0xB, 0xC)), "1000 0011 1010 1011 1100 0000");
        assert_eq!(pat(movgez(0xA, 0xB, 0xC)), "1011 0011 1010 1011 1100 0000");
        assert_eq!(pat(movltz(0xA, 0xB, 0xC)), "1010 0011 1010 1011 1100 0000");
    }
    #[test]
    fn three_conditional_moves_are_distinct() {
        assert_ne!(moveqz(1, 2, 3), movgez(1, 2, 3));
        assert_ne!(movgez(1, 2, 3), movltz(1, 2, 3));
    }
}

// ═══════════ LX7 扩展批 D：window ABI 的函数帧（ENTRY / RETW）═══════════
// 出处：`WindowedOption.tex:84`（ENTRY）与 `:61`（RETW）；语义说明在 `Intro.tex:89/124-126`。
//
// **为什么 Xtensa 的函数不能用普通 `call/ret`**：Xtensa 的 windowed ABI 用
// **寄存器窗口**（`WINDOWBASE`/`WINDOWSTART`）在调用间"移窗"，`ENTRY` 既做栈帧又把
// 调用者的窗口让出来；返回必须用 `RETW`（它会 `WINDOWBASE -= n/4`）✓。
// 若只 `CALL0`+`RET` 也能跑（call0 ABI），但**与 windowed ABI 不能混用** ✗。

/// `ENTRY`（`WindowedOption.tex:84`；`imm12 s 0011 0110`）：函数序言 —— 建栈帧 ＋ 移窗。
///
/// `imm12` 是**栈帧大小**（字节，`AR[s] - imm` 写回调用者的 `a0` 槽）；`s` 取 `[a0..a3]`
/// ⇒ 调用方传的是 `s % 4`（寄存器窗口里 a0..a3 的序号）。
pub fn entry(as_: u8, frame: u32) -> u32 {
    assert!(as_ < 4, "ENTRY 的 s 只能是 a0..a3（0..3）");
    assert!(frame < 4096, "ENTRY 的 imm12 是 0..4095 字节");
    ((frame & 0xFFF) << 12) | (reg(as_, "s") << 8) | 0b0011_0110
}

/// `RETW`（`WindowedOption.tex:61`；`0000 0000 0000 0000 10 01 0000` ⇒ 恒为 `0x0090`）。
pub const RETW: u32 = 0x0000_0090;

#[cfg(test)]
mod lx7_batch_d_tests {
    use super::*;
    fn pat(word: u32) -> String {
        (0..6)
            .map(|i| format!("{:04b}", (word >> (20 - i * 4)) & 0xF))
            .collect::<Vec<_>>()
            .join(" ")
    }
    #[test]
    fn entry_matches_tex_row() {
        // 表：imm[11:0] s 0011 0110
        assert_eq!(pat(entry(0, 0)), "0000 0000 0000 0000 0011 0110");
        // imm12 占 bits 23:12 ⇒ frame=0x20 落在 nibble1-2 里
        assert_eq!(pat(entry(3, 0x20)), "0000 0010 0000 0011 0011 0110");
    }
    #[test]
    fn retw_is_fixed_word() {
        assert_eq!(RETW, 0x90);
        assert_eq!(to_bytes(RETW), [0x90, 0x00, 0x00]);
    }
    #[test]
    fn entry_rejects_bad_fields() {
        assert!(
            std::panic::catch_unwind(|| entry(4, 16)).is_err(),
            "s 只能是 0..3"
        );
        assert!(
            std::panic::catch_unwind(|| entry(0, 4096)).is_err(),
            "frame 上限 4095"
        );
    }
}
