//! `zl-cgen-xtensa` —— **Xtensa（ESP8266 / ESP-12E，LX106）自研后端的第一阶段**：
//! ISA 取证 + 指令编码器 + 自算 Intel HEX。**一个外部编译器都不调**（不用 ESP-IDF /
//! Arduino / `xtensa-lx106-elf-gcc` / `esptool` 来生成机器码）。
//!
//! 这一批的边界（**别把它当成已经能跑 ZL 程序**）：
//!
//! * 本 crate 负责"一条指令 → 三个字节"、"一段字节 → Intel HEX"；
//! * 第二阶段第 1 步加了 [`blink`]：**手写**的 ESP8266 点灯程序（20 条指令 ＋ 16 字节
//!   常量池，不经 MIR、不调汇编器），它证明"编码器 → 能在 ROM 引导后跑起来的字节"
//!   这条链是通的；
//! * **第一批** ZL/MIR → Xtensa 的下译者已落地（[`mir_lower`]，2026-10-28）：见该模块头那张表；
//!   窗口 ABI、外设寄存器、`every`/中断、`zl build` 分流与启动镜像仍**未做** ✗；
//! * **还没有**接进 `zl build`（接入点见下面「接入点」一节）；
//! * Flash 镜像头在 `zl-esp-image` 的 `esp8266` 模块里（v1/v2 与 esptool 逐字节对拍过），
//!   ROM 串口下载在 `zl-esp-rom` 的 `esp8266` 模块里 —— 它们**不在**本 crate，
//!   因为"指令编码"与"厂商镜像/协议格式"是两类事实。
//!
//! ## 编码的唯一真源（每一条都带手册页）
//!
//! **完整的手册本体**（不是摘要）：
//!
//! * Tensilica, Inc.，**Xtensa® Instruction Set Architecture (ISA) Reference
//!   Manual — For All Xtensa Processor Cores**，2010，638 页（正文页码 1..638），
//!   URL <https://zxgit.org/RomanRom2/awesome-cpus/raw/commit/7008e78cfe6feaaee8c36200005389abd7885601/Xtensa/Reference_Manual.pdf>，
//!   SHA-256 `52c28fa26c5287825953c12bb69e4cd7683f46f2f0efa0994d1a78e6318dbd46`；
//!   入库副本 `packages/chip/espressif/esp8266/vendor/xtensa-isa-reference-manual.pdf`。
//!   版权页原文 "© 2010 Tensilica, Inc. ... All Rights Reserved"（不是开源许可证；
//!   只作为公开文档引用，不改内容、不编进二进制）。
//! * 交叉核对：Espressif Systems，**Overview of Xtensa ISA**，Version 0021604，
//!   2021-02-17，27 页
//!   （<https://dl.espressif.com/github_assets/espressif/xtensa-isa-doc/releases/download/latest/Xtensa.pdf>，
//!   SHA-256 `cce3a3135f7d66bf8836e130f287bde0a923301e7bf74af875ab472259b68402`）。
//!   ESP8266EX 数据手册（v7.1）§3.1.1（PDF p.12）原文就把读者指到 Xtensa ISA 文档。
//!
//! 每条指令在 [`isa::INSTRUCTIONS`] 里有**两条页码**：`rm_page` 是完整 RM 的印刷页，
//! `page` 是 Espressif 摘要的印刷页。函数注释以 RM 页为主。**没有页码的编码一条都不写**。
//!
//! 本阶段支持 15 条（够写一个"寄存器置数 + 内存读写 + 循环"的自证程序，也够铺
//! blink 的路；页码为 RM 页）：
//!
//! * 算术：`add`（p.248）、`sub`（p.542）、`addi`（p.251）、`movi`（p.421）；
//! * 访存：`l32i`（p.378）、`s32i`（p.510）、`l32r`（p.382，常量池在低地址）；
//! * 控制流：`beqz`（p.274）/ `bnez`（p.290）、`j`（p.366）/ `call0`（p.297）、
//!   `ret`（p.478）；
//! * 同步：`nop`（p.459）/ `isync`（p.364）/ `rsync`（p.502）。
//!
//! ## 两处**必须按 RM 而不是摘要**的细节
//!
//! 这两条是拿到完整 RM 后逐页核对出来的（摘要的公式有歧义）：
//!
//! * `L32I`/`S32I` 的 `imm8` 是**零扩展后左移 2 位**的字节偏移（0..1020、4 的倍数，
//!   RM p.378 / p.510）；不是直接相加的 8 位立即数；
//! * `J` 的 18 位是**字节**偏移（`nextPC ← PC + offset + 4`，RM p.366），而
//!   `CALL0` 的 18 位是**字**偏移（`nextPC ← (PC31..2 + offset + 1) || 00`，
//!   RM p.297）—— 同一个 CALL 编码格式，两套单位。
//!
//! ## 与参照物对比（**如实说明**）
//!
//! AVR 那条线的杀手锏是"与 LLVM 的 AVR 后端逐位对比"。Xtensa 这一批**做不到**：
//!
//! * 本机 Homebrew **LLVM 23.1.3** 的 `llvm-mc --version` 里**没有 `xtensa`**
//!   （上游 LLVM 至今没有 Xtensa 后端；Xtensa 后端只在 Espressif 的 LLVM 分支里）；
//! * 本机也没有 `xtensa-lx106-elf-gcc` / `xtensa-esp-elf-*` 工具链（`~/.espressif` 不存在）。
//!
//! 所以本阶段的证据是两条**互相独立**的东西，而不是"和 LLVM 对过"：
//!
//! 1. **手册页**：每一条编码的位模式都抄自手册那一页，测试里给出逐位/逐字节的手算值；
//! 2. **自洽性质**：位段落点、24 位小端、跳转偏移单位、HEX 校验和求和 ≡ 0 等性质
//!    单独写成测试（实现写错时它们会对不上）。
//!
//! 第二阶段拿到真板后，还可以用 ROM 里的已知代码做结构校验（`call0` 的目标应落在
//! 函数入口），那是硬件在环的事，不在本批。
//!
//! ## 接入点（第三阶段：`zl build` 分流）
//!
//! * `crates/zl/src/main.rs`：`is_avr_isa` 旁边加 `is_xtensa_isa`，在**生成 C 之前**
//!   分流（与 AVR 的 `if is_avr_isa(...)` 同形）；AVR 那段的选项冲突检查
//!   （`--emit-c` / `--run` / `--stats` / `--sign` / `--boot-chain`）照抄一份；
//! * `crates/zl-cgen/src/backend.rs`：本批已加 `CBackend::XTENSA_LX106` 一列
//!   （**自研、无 C 编译器**）；第二阶段的 `for_isa_arch(Some("xtensa"))` 才能把它
//!   接到 `zl build` 上；
//! * 芯片包 `packages/chip/espressif/esp8266/`：IRAM/DRAM/Flash 映射与 GPIO/UART
//!   寄存器地址（每条带出处），第二阶段的 `lower` 从那里取地址。
//!
//! ## 布局约束（第二阶段必须遵守）
//!
//! * 指令是 **24 位**（3 字节），所以代码里没有天然的 4 字节对齐；
//! * `call0` 的目标必须 **4 字节对齐**（[`encode::Assembler::align4`] 用 `nop`
//!   补齐），这是 `CALL` 格式的语义（RM p.297）；`j` 是字节偏移，**不要求**对齐
//!   （RM p.366）—— 别把两者混为一谈；
//! * `l32r` 只能引用**低地址**常量池（[`isa::l32r`]），所以常量要放在函数体前面。

pub mod alive;
pub mod blink;
pub mod encode;
pub mod hex;
pub mod isa;
pub mod lower;
pub mod mir_lower;

pub use encode::{Assembler, Instr, Target, encode};
pub use hex::intel_hex;

/// 一次代码生成的产物：**扁平字节**（从 `origin` 起）。Intel HEX 在 [`hex`] 里算。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// 起始虚拟地址（ESP8266：IRAM `0x4010_0000` 或 Flash 映射窗 `0x4020_0000`）。
    pub origin: u32,
    /// 机器码（每 3 字节一条 24 位指令）。
    pub code: Vec<u8>,
}

impl Image {
    /// 字节数。
    pub fn len(&self) -> usize {
        self.code.len()
    }

    /// 是不是空的。
    pub fn is_empty(&self) -> bool {
        self.code.is_empty()
    }

    /// 指令条数（本阶段只出 24 位指令 ⇒ 字节数 / 3）。
    ///
    /// 注意：第二阶段接入 16 位的 Code Density 指令（`nop.n` 等）后，这个函数要改，
    /// 不能继续用 3 整除。
    pub fn instructions(&self) -> usize {
        self.code.len() / 3
    }

    /// 我们自己的 Intel HEX（**校验和由 [`hex::intel_hex`] 自己算**，不调 objcopy/esptool）。
    pub fn to_hex(&self) -> String {
        hex::intel_hex(&self.code, self.origin)
    }
}

/// **自证程序**：10 条指令，寄存器置数 → 加减 → 访存 → 循环跳回。
///
/// 它不做 I/O（没有外设地址、没有启动代码），只用来证明"编码器 + 标签回填 + HEX"
/// 这条链是通的；`origin` 必须是 4 字节对齐（`j` 的目标要求）。
///
/// ```text
/// start: movi a2, 1        ; a2 = 1
///        movi a3, 2        ; a3 = 2
///        add  a4, a2, a3   ; a4 = 3
///        sub  a5, a4, a2   ; a5 = 2
///        movi a6, 0        ; a6 = 0
/// loop:  add  a6, a6, a2   ; a6 += 1
///        l32i a7, a8, 0    ; a7 = [a8]
///        s32i a7, a8, 0    ; [a8] = a7
///        bnez a6, loop     ; 回 loop（a6 非零）
///        j    start        ; 回 start
/// ```
///
/// 10 条 × 3 字节 = **30 字节**。`Panics`：`origin` 不是 4 的倍数时 `j` 会报错，
/// 这个函数内部 `unwrap` —— 调用方给对齐地址（这是内部 API，不是用户输入）。
pub fn smoke_program(origin: u32) -> Image {
    assert!(origin & 3 == 0, "smoke_program 要求 4 字节对齐的 origin");
    let mut a = Assembler::new(origin);
    a.label("start");
    a.emit(Instr::Movi { at: 2, imm: 1 }).unwrap();
    a.emit(Instr::Movi { at: 3, imm: 2 }).unwrap();
    a.emit(Instr::Add {
        ar: 4,
        as_: 2,
        at: 3,
    })
    .unwrap();
    a.emit(Instr::Sub {
        ar: 5,
        as_: 4,
        at: 2,
    })
    .unwrap();
    a.emit(Instr::Movi { at: 6, imm: 0 }).unwrap();
    a.label("loop");
    a.emit(Instr::Add {
        ar: 6,
        as_: 6,
        at: 2,
    })
    .unwrap();
    a.emit(Instr::L32i {
        at: 7,
        as_: 8,
        offset: 0,
    })
    .unwrap();
    a.emit(Instr::S32i {
        at: 7,
        as_: 8,
        offset: 0,
    })
    .unwrap();
    a.emit(Instr::Bnez {
        as_: 6,
        target: "loop".into(),
    })
    .unwrap();
    a.emit(Instr::J {
        target: "start".into(),
    })
    .unwrap();
    a.finish().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 最小程序的**逐字节期望值**（手算，见每条指令的注释与手册页）。
    ///
    /// ```text
    /// 22 A0 01   movi a2,1      p.16
    /// 32 A0 02   movi a3,2      p.16
    /// 30 42 80   add a4,a2,a3   p.12
    /// 20 54 C0   sub a5,a4,a2   p.13
    /// 62 A0 00   movi a6,0      p.16
    /// 20 66 80   add a6,a6,a2   p.12
    /// 72 28 00   l32i a7,a8,0   RM p.378（偏移 0 ⇒ imm8=0）
    /// 72 68 00   s32i a7,a8,0  RM p.510（偏移 0 ⇒ imm8=0）
    /// 56 36 FF   bnez a6,loop   RM p.290（回跳 13 字节）
    /// 46 F8 FF   j start        RM p.366（回跳 31 字节 ⇒ imm18=−31）
    /// ```
    #[test]
    fn smoke_program_is_byte_exact() {
        let image = smoke_program(0);
        assert_eq!(
            image.code,
            vec![
                0x22, 0xA0, 0x01, 0x32, 0xA0, 0x02, 0x30, 0x42, 0x80, 0x20, 0x54, 0xC0, 0x62, 0xA0,
                0x00, 0x20, 0x66, 0x80, 0x72, 0x28, 0x00, 0x72, 0x68, 0x00, 0x56, 0x36, 0xFF, 0x46,
                0xF8, 0xFF,
            ]
        );
        assert_eq!(image.len(), 30);
        assert_eq!(image.instructions(), 10);
    }

    /// 最小程序的 Intel HEX：两条数据记录 + EOF（校验和 0x11 / 0x18 手算）。
    #[test]
    fn smoke_program_hex_is_byte_exact() {
        let image = smoke_program(0);
        assert_eq!(
            image.to_hex(),
            ":1000000022A00132A0023042802054C062A0002011\n\
             :0E00100066807228007268005636FF46F8FFC0\n\
             :00000001FF\n"
        );
    }

    /// 同一个程序放到 IRAM（`0x4010_0000`）时，HEX 要带扩展线性地址记录。
    #[test]
    fn smoke_program_at_iram_uses_extended_hex() {
        let image = smoke_program(0x4010_0000);
        let hex = image.to_hex();
        assert!(hex.starts_with(":020000044010AA\n"), "{hex}");
        assert!(hex.contains(":1000000022A00132A0023042802054C062A0002011\n"));
        assert!(hex.ends_with(":00000001FF\n"));
    }

    /// 独立性质：每 3 个字节一条指令，且第一条是 `movi a2,1`。
    #[test]
    fn smoke_program_instruction_stride_is_three() {
        let image = smoke_program(0);
        assert_eq!(image.code.len() % 3, 0);
        assert_eq!(&image.code[0..3], &[0x22, 0xA0, 0x01]);
    }

    /// 空镜像只出 EOF；`instructions()` 不除零。
    #[test]
    fn empty_image() {
        let image = Image {
            origin: 0,
            code: Vec::new(),
        };
        assert!(image.is_empty());
        assert_eq!(image.instructions(), 0);
        assert_eq!(image.to_hex(), ":00000001FF\n");
    }
}
