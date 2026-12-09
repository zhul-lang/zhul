//! **ESP8266 最小点灯程序（手写，不经 MIR）**：把 GPIO2 上的板载 LED 每隔约 200 ms 翻转一次。
//!
//! 这一模块**只做一件事**：用 [`crate::encode::Assembler`] 一条一条地把指令写出来，
//! 产出一段从 IRAM `0x4010_0000` 起的字节（常量池在前、代码在后）。它不读 MIR、
//! 不读 ZL 源码、不调任何外部汇编器 —— 每条指令的编码都在 [`crate::isa`] 里有手册页。
//!
//! ## 程序在真板上怎么跑起来
//!
//! ROM 引导（BootROM）读 Flash 偏移 0 的镜像头 → 把**装载地址非 0**的段搬进 RAM →
//! 跳到镜像头的 `entrypoint`。本程序：
//!
//! * 只有**一个段**，装载地址 `0x4010_0000`（IRAM，32 KiB；
//!   `chip.toml` 的 `[xtensa.mem] iram_origin/iram_len`，出处 SDK `eagle_soc.h:216-217`
//!   与 `Kconfig:113-116`），长度 76 字节；
//! * `entrypoint` = `0x4010_0010`（**常量池之后的第一条指令**，4 字节对齐）；
//! * **没有 IROM 段** ⇒ 不需要 Flash 缓存/映射先就绪 ⇒ 不依赖 ROM 之外的任何东西。
//!
//! 也就是说：这是一段"纯 IRAM 程序"，ROM 搬完就能跑，不需要厂商的二级引导
//! （Eagle32 / rboot），也不需要 SDK。
//!
//! ## 常量池为什么放在**前面**（这是一个硬约束，不是在挑风格）
//!
//! `L32R`（RM p.382）的偏移是 `目标 − align4(PC + 3)` 且**编码里高 14 位被固定为 1**
//! ⇒ 只能往**低地址**取常量，范围 `[base − 0x40000, base − 4]`、目标必须 4 字节对齐。
//! 所以常量池必须排在代码**之前**；这也是 GCC 的 Xtensa 后端把 `.literal` 放在
//! `.text` 前面的原因（ESP8266 SDK 链接脚本 `sdk_esp8266.project.ld.in` 里
//! `*(.literal .text)` 就是那个顺序）。本模块把池放在 `origin` 上，代码从
//! `origin + 4 × 池大小` 开始，于是每条 `l32r` 的偏移都是负数且 4 的倍数。
//!
//! | 池下标 | 值 | 用途 | 出处 |
//! | --- | --- | --- | --- |
//! | 0 | `0x6000_0300` | GPIO 基址 | TRM v1.7 Appendix 1（PDF p.107） |
//! | 1 | `0x6000_0900` | 看门狗（WDT）基址 | RTOS SDK `eagle_soc.h:161` |
//! | 2 | `0x0000_0004` | GPIO2 的位掩码 `1 << 2` | 位号 = 引脚号（`chip.toml` `[pin.gpio2] bit = 2`） |
//! | 3 | `0x0000_0073` | 喂狗值 `WDT_FEED_VALUE` | `eagle_soc.h:176` |
//!
//! ## 看门狗：**关掉 + 每轮喂一次**（两条独立的事实，不靠"应该没事"）
//!
//! * 关：`WDT_CTL`（`WDT_BASE + 0x0`）的 bit0 是 `WDT_CTL_EN`（`eagle_soc.h:163`、
//!   `eagle_soc.h:170`/`:174` 的 `WDT_CTL_EN_MASK = 0x1`、`WDT_CTL_EN_LSB = 0`）
//!   ⇒ 写 `0` 清掉使能位（同时清 `RSTLEN`/`RSPMOD`，与 SDK 的 `wdt_disable()` 同形）；
//! * 喂：`WDT_RST`（`WDT_BASE + 0x14`）写 `0x73`（`eagle_soc.h:166` 的
//!   `WDT_RST_ADDRESS = 0x14`、`:176` 的 `WDT_FEED_VALUE = 0x73`、`:181` 的
//!   `WDT_FEED()`）。
//!
//! 两条都做是有意的：**光靠"关"是不可验证的**（我们没办法在没有真板的情况下证明
//! 写 0 一定生效、也没证明 ROM 引导前有没有把 WDT 打开）；**光靠"喂"**在延时循环
//! 里也是安全的。两件加起来，无论 WDT 原来是开是关，程序都不会被它复位。
//! **延时循环有多长 ⇒ 喂狗间隔一定小于一轮 outer 循环**：喂狗点在 outer 循环里，
//! 一轮 outer = 2000 次 inner ≈ 8000 个周期 ≈ 0.1 ms（80 MHz），远小于任何 WDT 超时。
//!
//! ## 延时（软件循环，不用 Timer）
//!
//! `delay` 是两层嵌套：`outer × inner = 2000 × 2000 = 4e6` 次内层迭代，内层是
//! `addi a3,a3,−1` ＋ `bnez a3,inner`。按 LX106 的保守估计（每轮 ~4 个周期）
//! ≈ 1.6e7 周期 ≈ **200 ms @ 80 MHz**。
//!
//! **如实标注**：`80 MHz` 是 SDK 的系统时钟口径（`chip.toml` 的 `cpu_hz`，出处 TRM
//! v1.7 PDF p.92），但**ROM 引导之后 CPU 实际跑在多少**我们没有在真板上量过
//! ⇒ 这个 200 ms 是"按 80 MHz 推算"，真板上如果 LED 闪得明显快/慢，改
//! [`BlinkSpec::outer`]/[`BlinkSpec::inner`] 即可（`movi` 只收 12 位有符号 ⇒ 每个
//! 计数 ≤ 2047，所以用两层）。
//!
//! ## 引脚（GPIO2 = 板载 LED）
//!
//! 本模块只依赖两件**可在数据手册/TRM 里查到**的事实：
//!
//! * GPIO2 是一个普通 GPIO，可配输出（`chip.toml` `[pin.gpio2] caps`，出处数据手册
//!   v7.1 §4.1 与 §2 的引脚表）；
//! * GPIO 输出方向用 `GPIO_ENABLE_W1TS`（写 1 置位输出使能），电平用
//!   `GPIO_OUT_W1TS`/`GPIO_OUT_W1TC`（TRM v1.7 Appendix 1，PDF p.107）。
//!
//! **极性**：ESP-12E 模块的板载 LED 是"阳极接 3V3、阴极经电阻接 GPIO2"（低电平点亮）
//! —— 这一条来自模组厂（AI-Thinker）公开的原理图，**不在本仓库的 vendor 文档里**，
//! 所以本模块**不断言极性**：它只是每 ~200 ms 把 GPIO2 的**电平翻一次**，
//! 于是"低电平点亮"的板子上看到的就是闪，"高电平点亮"的板子上看到的也是闪
//! （只是相位反过来）。这样既点了灯，也没有把一条没有出处的板级事实写成芯片事实。
//!
//! ## 机器码
//!
//! 常量池 16 字节 ＋ 20 条指令（60 字节）＝ **76 字节**，代码从 `0x4010_0010` 到
//! `0x4010_004C`。逐条字节与手册页见 `tests::blink_disassembles_back_to_the_intended_listing`
//! （那个测试里有一个**只按格式图写的反汇编器**，独立于编码器把字节读回助记符，
//! 再与本文档的清单逐条比对）。

use crate::Image;
use crate::encode::{Assembler, Instr};

/// 代码段的装载地址（IRAM 起点）。
///
/// 出处：SDK `eagle_soc.h:216` 的 `IRAM_BASE`（`0x40100000`）、`Kconfig:113-116` 的
/// `SOC_IRAM_SIZE` 缺省 `0x8000`；esptool `targets/esp8266.py:59` 的
/// `[0x40100000, 0x40108000, "IRAM"]`。
pub const IRAM_ORIGIN: u32 = 0x4010_0000;

/// GPIO 基址（TRM v1.7 Appendix 1，PDF p.107；`chip.toml` `[xtensa.reg]` 的 `GPIO_OUT`）。
pub const GPIO_BASE: u32 = 0x6000_0300;

/// 看门狗基址（RTOS SDK `eagle_soc.h:161` 的 `PERIPHS_WDT_BASEADDR`）。
pub const WDT_BASE: u32 = 0x6000_0900;

/// GPIO2 的位掩码：`1 << 2`（引脚号即位号，`chip.toml` `[pin.gpio2] bit = 2`）。
pub const GPIO2_MASK: u32 = 1 << 2;

/// 喂狗值（`eagle_soc.h:176` 的 `WDT_FEED_VALUE`）。
pub const WDT_FEED_VALUE: u32 = 0x73;

/// `GPIO_ENABLE_W1TS` 相对 GPIO 基址的偏移（TRM PDF p.107，offset `0x4`）。
pub const GPIO_ENABLE_W1TS: i16 = 0x10;
/// `GPIO_OUT_W1TS` 相对 GPIO 基址的偏移（TRM PDF p.107，offset `0x1`）。
pub const GPIO_OUT_W1TS: i16 = 0x04;
/// `GPIO_OUT_W1TC` 相对 GPIO 基址的偏移（TRM PDF p.107，offset `0x2`）。
pub const GPIO_OUT_W1TC: i16 = 0x08;
/// `WDT_CTL` 相对 WDT 基址的偏移（`eagle_soc.h:163` 的 `WDT_CTL_ADDRESS = 0`）。
pub const WDT_CTL: i16 = 0x00;
/// `WDT_RST`（喂狗寄存器）相对 WDT 基址的偏移（`eagle_soc.h:166` 的 `WDT_RST_ADDRESS = 0x14`）。
pub const WDT_RST: i16 = 0x14;

/// 寄存器分配（写在这里，测试与报告都按这一张表读）。
///
/// `a0` 是 `call0` 的返回地址（RM p.297 的 `AR[0] ← PC + 3`），所以其它用途一个
/// 都不用 `a0`；`a1` 保留给将来的栈指针。
pub mod regs {
    /// GPIO 基址。
    pub const GPIO: u8 = 8;
    /// 看门狗基址。
    pub const WDT: u8 = 9;
    /// GPIO2 位掩码。
    pub const MASK: u8 = 10;
    /// 喂狗值。
    pub const FEED: u8 = 11;
    /// 常量 0（关 WDT 用）。
    pub const ZERO: u8 = 12;
    /// `delay` 的外层计数。
    pub const OUTER: u8 = 2;
    /// `delay` 的内层计数。
    pub const INNER: u8 = 3;
}

/// 点灯程序的参数。
///
/// 缺省值 [`BlinkSpec::default`] 是按 80 MHz 推算的 ~200 ms（见模块头）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlinkSpec {
    /// 外层循环次数（`1..=2047`，`movi` 的 12 位有符号立即数上限）。
    pub outer: i32,
    /// 内层循环次数（`1..=2047`，同上）。
    pub inner: i32,
    /// 是否在延时循环里喂狗（关掉它只该用于对照实验）。
    pub feed_wdt: bool,
}

impl Default for BlinkSpec {
    fn default() -> BlinkSpec {
        BlinkSpec {
            outer: 2000,
            inner: 2000,
            feed_wdt: true,
        }
    }
}

impl BlinkSpec {
    /// 一轮 `delay` 的内层迭代总数。
    pub fn iterations(&self) -> i64 {
        i64::from(self.outer) * i64::from(self.inner)
    }

    /// 按 `cpu_hz` 与"每轮 4 个周期"的保守估计，一次 `delay` 的毫秒数。
    ///
    /// 4 个周期/轮的口径：内层是 `ADDI`（1 周期）＋ 取中的 `BNEZ`（LX106 的分支
    /// 有额外开销，取 3 周期）⇒ 合计约 4；这是**估算**，不是测量值。
    pub fn delay_ms(&self, cpu_hz: u32) -> f64 {
        let cycles = self.iterations() as f64 * 4.0;
        cycles / f64::from(cpu_hz) * 1000.0
    }
}

/// 常量池的 4 个字（下标即 `l32r` 的引用顺序）。
pub fn literal_pool() -> [u32; 4] {
    [GPIO_BASE, WDT_BASE, GPIO2_MASK, WDT_FEED_VALUE]
}

/// 常量池的字节（小端 32 位，与 Xtensa 的 `L32R` 取字一致）。
pub fn literal_pool_bytes() -> Vec<u8> {
    let mut out = Vec::with_capacity(16);
    for word in literal_pool() {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out
}

/// 常量池的字节数（代码从 `origin + 这个数` 开始）。
pub const POOL_LEN: u32 = 16;

/// 入口点：常量池之后的第一条指令。
pub const fn entry_point() -> u32 {
    IRAM_ORIGIN + POOL_LEN
}

/// 池里第 `index` 个字的虚拟地址（`l32r` 的目标）。
pub const fn literal_addr(index: u32) -> u32 {
    IRAM_ORIGIN + index * 4
}

/// 生成点灯程序的机器码（常量池 ＋ 代码，都在 `0x4010_0000` 起的 IRAM 里）。
///
/// 返回的 [`Image::origin`] 是 [`IRAM_ORIGIN`]；`Image::code` 已经是 4 字节对齐的
/// 长度（不够时补 `0x00` —— 段长必须是 4 的倍数，见 `zl-esp-image` 的 ESP8266 打包器）。
///
/// 编码失败（`movi` 立即数越界之类）时返回 [`crate::isa::EncodeError`]，不静默截断。
pub fn blink_program(spec: BlinkSpec) -> Result<Image, crate::isa::EncodeError> {
    let mut a = Assembler::new(entry_point());
    // ── 常量池 → 寄存器（RM p.382：池在低地址，偏移为负）──
    a.emit(Instr::L32r {
        at: regs::GPIO,
        target: literal_addr(0).into(),
    })?;
    a.emit(Instr::L32r {
        at: regs::WDT,
        target: literal_addr(1).into(),
    })?;
    a.emit(Instr::L32r {
        at: regs::MASK,
        target: literal_addr(2).into(),
    })?;
    a.emit(Instr::L32r {
        at: regs::FEED,
        target: literal_addr(3).into(),
    })?;
    // ── 关看门狗：WDT_CTL = 0（清 EN/RSTLEN/RSPMOD，eagle_soc.h:163-174）──
    a.emit(Instr::Movi {
        at: regs::ZERO,
        imm: 0,
    })?;
    a.emit(Instr::S32i {
        at: regs::ZERO,
        as_: regs::WDT,
        offset: WDT_CTL,
    })?;
    // ── GPIO2 设为输出：GPIO_ENABLE_W1TS = 1 << 2（TRM PDF p.107）──
    a.emit(Instr::S32i {
        at: regs::MASK,
        as_: regs::GPIO,
        offset: GPIO_ENABLE_W1TS,
    })?;
    // ── 主循环：翻转 GPIO2，每次翻转之间 ~200 ms ──
    a.label("loop");
    a.emit(Instr::S32i {
        at: regs::MASK,
        as_: regs::GPIO,
        offset: GPIO_OUT_W1TC,
    })?;
    a.emit(Instr::Call0 {
        target: "delay".into(),
    })?;
    a.emit(Instr::S32i {
        at: regs::MASK,
        as_: regs::GPIO,
        offset: GPIO_OUT_W1TS,
    })?;
    a.emit(Instr::Call0 {
        target: "delay".into(),
    })?;
    a.emit(Instr::J {
        target: "loop".into(),
    })?;
    // `call0` 的目标必须 4 字节对齐（RM p.297）；上面 12 条 3 字节指令排到
    // 0x4010_0034，已经是 4 的倍数，这里的 align4 是**断言**而不是补丁
    // （补了也只会多一条 `nop`，不影响语义）。
    a.align4()?;
    a.label("delay");
    a.emit(Instr::Movi {
        at: regs::OUTER,
        imm: spec.outer,
    })?;
    a.label("outer");
    a.emit(Instr::Movi {
        at: regs::INNER,
        imm: spec.inner,
    })?;
    a.label("inner");
    a.emit(Instr::Addi {
        at: regs::INNER,
        as_: regs::INNER,
        imm: -1,
    })?;
    a.emit(Instr::Bnez {
        as_: regs::INNER,
        target: "inner".into(),
    })?;
    if spec.feed_wdt {
        a.emit(Instr::S32i {
            at: regs::FEED,
            as_: regs::WDT,
            offset: WDT_RST,
        })?;
    }
    a.emit(Instr::Addi {
        at: regs::OUTER,
        as_: regs::OUTER,
        imm: -1,
    })?;
    a.emit(Instr::Bnez {
        as_: regs::OUTER,
        target: "outer".into(),
    })?;
    a.emit(Instr::Ret)?;
    let code = a.finish()?;

    let mut bytes = literal_pool_bytes();
    bytes.extend_from_slice(&code.code);
    // 段长必须是 4 的倍数（esptool `save_segment` 写 `<II>` 且 ROM 按字搬）；
    // 末条 `ret` 之后的填充是**不可达字节**，补 0 不影响语义。
    while bytes.len() % 4 != 0 {
        bytes.push(0x00);
    }
    Ok(Image {
        origin: IRAM_ORIGIN,
        code: bytes,
    })
}

/// 点灯程序作为**一个可装载段**（`(装载地址, 字节)`），供镜像打包器直接用。
pub fn blink_segments(spec: BlinkSpec) -> Result<Vec<(u32, Vec<u8>)>, crate::isa::EncodeError> {
    let image = blink_program(spec)?;
    Ok(vec![(image.origin, image.code)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 我们的 20 条指令的字（用编码器算）—— **不是**期望值的来源，只是给下面那个
    /// 反汇编器喂输入；期望值在 `INTENDED` 里（人读的清单）。
    fn words(image: &Image) -> Vec<u32> {
        image.code[POOL_LEN as usize..]
            .chunks_exact(3)
            .map(|c| u32::from(c[0]) | (u32::from(c[1]) << 8) | (u32::from(c[2]) << 16))
            .collect()
    }

    /// **只按格式图写的反汇编器**（RM p.10 的 `RRR`/`RRI8`/`BRI12`/`CALL`/`RI16`）。
    ///
    /// 它与 `crate::isa` 的编码函数**不共享代码**：这里从位域读回助记符与操作数，
    /// 用的是手册里的 `imm8 << 2`、`PC + 4`、`PC + 3`、`imm16 << 2 | 0xFFFC0000`
    /// 这些**解码**方向的公式。编码器把单位搞错（例如 `l32i` 忘了左移 2、`j` 当成
    /// 字偏移）时，这个反汇编会立刻和 `INTENDED` 对不上。
    fn disasm(word: u32, pc: u32) -> String {
        let op0 = word & 0xF;
        let m = (word >> 4) & 0xF;
        let r = (word >> 12) & 0xF;
        let s = (word >> 8) & 0xF;
        let t = (word >> 4) & 0xF;
        let imm8 = (word >> 16) & 0xFF;
        match op0 {
            // RRI8 家族：bit15..12 选操作
            0x2 => match r {
                // MOVI：imm12 = imm12b11..8 (在 s 位域) || imm12b7..0 (imm8)
                0xA => {
                    let imm = (((s << 8) | imm8) as i32) << 20 >> 20;
                    format!("movi a{t}, {imm}")
                }
                0xC => format!("addi a{t}, a{s}, {}", (imm8 as i32) << 24 >> 24),
                // L32I/S32I：偏移 = imm8 **左移 2 位**（RM p.378 / p.510）
                0x2 => format!("l32i a{t}, a{s}, {}", imm8 << 2),
                0x6 => format!("s32i a{t}, a{s}, {}", imm8 << 2),
                _ => format!("?? 0x{word:06X}"),
            },
            // RI16：imm16 = bit23..8；offset = (0xFFFC0000 | imm16 << 2) 有符号
            0x1 => {
                let imm16 = word >> 8;
                let offset = ((0xFFFC_0000u32 | (imm16 << 2)) as i32) as i64;
                let base = (u64::from(pc) + 3) & !3;
                let target = (base as i64 + offset) as u32;
                format!("l32r a{t}, 0x{target:08X}")
            }
            // CALL 格式：bit4 区分分支与跳转（分支的 m 是 0x1/0x5，bit4 恒为 1；
            // J/CALL0 的 bit5..4 恒为 0，bit7..6 是 imm18 的低两位）
            0x6 if m == 0x1 => {
                let imm12 = ((word >> 12) as i32) << 20 >> 20;
                format!(
                    "beqz a{s}, 0x{:08X}",
                    (i64::from(pc) + 4 + i64::from(imm12)) as u32
                )
            }
            0x6 if m == 0x5 => {
                let imm12 = ((word >> 12) as i32) << 20 >> 20;
                format!(
                    "bnez a{s}, 0x{:08X}",
                    (i64::from(pc) + 4 + i64::from(imm12)) as u32
                )
            }
            // J：18 位**字节**偏移（RM p.366）
            0x6 if m & 0x1 == 0 => {
                let imm18 = ((word >> 6) as i32) << 14 >> 14;
                format!("j 0x{:08X}", (i64::from(pc) + 4 + i64::from(imm18)) as u32)
            }
            // CALL0：18 位**字**偏移（RM p.297）
            0x5 if m & 0x1 == 0 => {
                let imm18 = ((word >> 6) as i32) << 14 >> 14;
                let target = ((i64::from(pc >> 2) + i64::from(imm18) + 1) as u32) << 2;
                format!("call0 0x{target:08X}")
            }
            0x0 if word == 0x0000_0080 => "ret".to_string(),
            _ => format!("?? 0x{word:06X}"),
        }
    }

    /// 人读的清单（与 `blink_program` 的发射顺序一一对应；地址是 IRAM 里的绝对地址）。
    fn intended() -> Vec<&'static str> {
        vec![
            "l32r a8, 0x40100000",
            "l32r a9, 0x40100004",
            "l32r a10, 0x40100008",
            "l32r a11, 0x4010000C",
            "movi a12, 0",
            "s32i a12, a9, 0",
            "s32i a10, a8, 16",
            "s32i a10, a8, 8",
            "call0 0x40100034",
            "s32i a10, a8, 4",
            "call0 0x40100034",
            "j 0x40100025",
            "movi a2, 2000",
            "movi a3, 2000",
            "addi a3, a3, -1",
            "bnez a3, 0x4010003A",
            "s32i a11, a9, 20",
            "addi a2, a2, -1",
            "bnez a2, 0x40100037",
            "ret",
        ]
    }

    /// **编码 → 反汇编 → 与人读清单逐条比对**（编码器写错单位/字段时这条会红）。
    #[test]
    fn blink_disassembles_back_to_the_intended_listing() {
        let image = blink_program(BlinkSpec::default()).unwrap();
        let mut pc = entry_point();
        let mut got = Vec::new();
        for word in words(&image) {
            got.push(disasm(word, pc));
            pc += 3;
        }
        assert_eq!(got, intended());
        // 20 条 × 3 字节 = 60 字节 ⇒ 代码占 0x10..0x4C，正好 4 字节对齐。
        assert_eq!(image.code.len() as u32, POOL_LEN + 60);
        assert_eq!(pc, 0x4010_004C);
    }

    /// 逐字节期望值（手算：每条指令的位域拼装见 `crate::isa` 的测试；这里把
    /// 20 条串起来钉住**整段**，包括常量池的小端字节序）。
    #[test]
    fn blink_bytes_are_exact() {
        let image = blink_program(BlinkSpec::default()).unwrap();
        let expected: Vec<u8> = vec![
            // 常量池（小端 32 位）：0x60000300 / 0x60000900 / 0x00000004 / 0x00000073
            0x00, 0x03, 0x00, 0x60, 0x00, 0x09, 0x00, 0x60, 0x04, 0x00, 0x00, 0x00, 0x73, 0x00,
            0x00, 0x00, //
            // l32r a8/a9/a10：偏移都是 −16（base = align4(pc+3)，三条的 pc 分别是
            // 0x10/0x13/0x16，池在 0x00/0x04/0x08）；第 4 条 pc=0x19、base=0x1C ⇒ −16 也是
            0x81, 0xFC, 0xFF, 0x91, 0xFC, 0xFF, 0xA1, 0xFC, 0xFF, 0xB1, 0xFC, 0xFF, //
            // movi a12,0 / s32i a12,a9,0（WDT_CTL = 0）
            0xC2, 0xA0, 0x00, 0xC2, 0x69, 0x00, //
            // s32i a10,a8,16（ENABLE_W1TS = 1<<2）：imm8 = 16/4 = 4
            0xA2, 0x68, 0x04, //
            // s32i a10,a8,8（OUT_W1TC）/ call0 +2（→0x34）/ s32i a10,a8,4 / call0 +1 / j −16
            0xA2, 0x68, 0x02, 0x85, 0x00, 0x00, 0xA2, 0x68, 0x01, 0x45, 0x00, 0x00, 0x06, 0xFC,
            0xFF, //
            // delay: movi a2,2000（0x7D0）/ movi a3,2000 / addi a3,a3,−1 / bnez a3,−7
            0x22, 0xA7, 0xD0, 0x32, 0xA7, 0xD0, 0x32, 0xC3, 0xFF, 0x56, 0x93, 0xFF, //
            // s32i a11,a9,20（喂狗 0x73，imm8 = 5）/ addi a2,a2,−1 / bnez a2,−19 / ret
            0xB2, 0x69, 0x05, 0x22, 0xC2, 0xFF, 0x56, 0xD2, 0xFE, 0x80, 0x00, 0x00,
        ];
        assert_eq!(image.code, expected);
        assert_eq!(image.origin, IRAM_ORIGIN);
        assert_eq!(image.code.len(), 76);
    }

    /// 常量池里的 4 个字就是 `chip.toml` 的寄存器地址/掩码（数值唯一真源在芯片包，
    /// 这里钉住"代码里写的就是那四个数"）。
    #[test]
    fn pool_holds_the_expected_constants() {
        assert_eq!(
            literal_pool(),
            [0x6000_0300, 0x6000_0900, 0x0000_0004, 0x0000_0073]
        );
        let bytes = literal_pool_bytes();
        assert_eq!(bytes.len(), POOL_LEN as usize);
        assert_eq!(&bytes[0..4], &[0x00, 0x03, 0x00, 0x60]);
    }

    /// 独立性质：每条 `l32r` 的偏移都落在 `[−0x40000, −4]` 且 4 字节对齐，且池
    /// 的地址**低于**每条指令（RM p.382 只允许往低地址取）。
    #[test]
    fn every_l32r_reaches_the_pool_on_the_low_side() {
        let image = blink_program(BlinkSpec::default()).unwrap();
        let mut checked = 0;
        for (idx, chunk) in image.code[POOL_LEN as usize..].chunks_exact(3).enumerate() {
            let word =
                u32::from(chunk[0]) | (u32::from(chunk[1]) << 8) | (u32::from(chunk[2]) << 16);
            if word & 0xF != 0x1 {
                continue;
            }
            checked += 1;
            let pc = entry_point() + (idx as u32) * 3;
            let imm16 = word >> 8;
            let delta = ((0xFFFC_0000u32 | (imm16 << 2)) as i32) as i64;
            assert!(
                (-0x40000..=-4).contains(&delta),
                "l32r @0x{pc:08X} 的偏移 {delta} 越界"
            );
            assert_eq!(delta % 4, 0, "l32r 的偏移必须 4 字节对齐");
            let target = (i64::from((pc + 3) & !3) + delta) as u32;
            assert!(target < pc, "常量池必须在指令的低地址一侧");
            assert!(
                literal_pool().contains(&u32::from_le_bytes(
                    image.code[(target - IRAM_ORIGIN) as usize..][..4]
                        .try_into()
                        .unwrap()
                ))
            );
        }
        assert_eq!(checked, 4, "缺省程序里应有 4 条 l32r");
    }

    /// 结构：段长是 4 的倍数、入口 4 字节对齐、入口在段内。
    #[test]
    fn segment_shape_is_loadable() {
        let image = blink_program(BlinkSpec::default()).unwrap();
        assert_eq!(image.code.len() % 4, 0);
        assert_eq!(entry_point() % 4, 0);
        assert!(entry_point() > image.origin && entry_point() < image.origin + image.len() as u32);
        assert_eq!(image.len(), 76);
    }

    /// `feed_wdt = false` 时程序少**一条指令**（24 位）：后面三条整体前移一位，
    /// 而段长补齐到 4 的倍数会把差值吃掉，所以比的是**指令流**而不是字节数。
    #[test]
    fn without_feeding_the_program_is_one_instruction_shorter() {
        let with = blink_program(BlinkSpec::default()).unwrap();
        let spec = BlinkSpec {
            feed_wdt: false,
            ..BlinkSpec::default()
        };
        let without = blink_program(spec).unwrap();
        let w = words(&with);
        let wo = words(&without);
        assert_eq!(w.len(), 20);
        assert_eq!(wo.len(), 20); // 末尾那个 word 是补齐的 0x000000
        assert_eq!(&w[..16], &wo[..16]);
        assert_eq!(w[16], 0x0005_69B2, "第 17 条是喂狗 s32i");
        // addi / ret 是位置无关的 ⇒ 前移一位后**字节完全相同**
        assert_eq!(w[17], wo[16], "addi a2,a2,−1");
        assert_eq!(w[19], wo[18], "ret");
        // bnez a2,outer 的**目标地址不变、指令前移 3 字节** ⇒ 偏移必须跟着变
        // （with: 0x46→0x37 = −19；without: 0x43→0x37 = −16）—— 这一条正是
        // "偏移是按 PC 算的"的活证据，别把它当成噪声。
        assert_eq!(w[18], 0xFED_256, "with: 偏移 −19");
        assert_eq!(wo[17], 0xFF0_256, "without: 偏移 −16");
        assert_eq!(wo[19], 0, "补齐字节");
        assert!(!wo[..19].contains(&0x0005_69B2));
        assert_eq!(with.len() % 4, 0);
        assert_eq!(without.len() % 4, 0);
    }

    /// `movi` 只收 12 位有符号 ⇒ 越界的计数必须是**错误**而不是静默截断。
    #[test]
    fn out_of_range_counts_are_an_error() {
        let spec = BlinkSpec {
            outer: 2048,
            inner: 2000,
            feed_wdt: true,
        };
        let err = blink_program(spec).unwrap_err();
        assert_eq!(err.what, "movi");
        assert!(err.detail.contains("2048"), "{}", err.detail);
    }

    /// 延时估算：缺省参数在 80 MHz 下约 200 ms（这是**估算**，模块头写了口径）。
    #[test]
    fn default_spec_is_about_two_hundred_milliseconds() {
        let ms = BlinkSpec::default().delay_ms(80_000_000);
        assert!((150.0..=250.0).contains(&ms), "{ms} ms");
        assert_eq!(BlinkSpec::default().iterations(), 4_000_000);
    }

    /// `blink_segments` 给打包器的就是一个 (0x40100000, 76 B) 的段。
    #[test]
    fn segments_expose_one_iram_segment() {
        let segs = blink_segments(BlinkSpec::default()).unwrap();
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].0, IRAM_ORIGIN);
        assert_eq!(segs[0].1.len(), 76);
    }
}
