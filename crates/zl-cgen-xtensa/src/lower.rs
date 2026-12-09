//! **Xtensa LX7 的下译骨架**：`zl_mir::Program` → Xtensa 机器码。
//!
//! ## 现状（2026-10-23）
//!
//! 这一步**只做了骨架 ＋ 常量物化**，**不是完整的 lowering** ✗。先把地基摆正：
//!
//! | 层 | 状态 |
//! | --- | --- |
//! | 指令编码（46 条）| ✅ `isa.rs`（73 条测试，每条带手册出处）|
//! | 目标事实（`XtensaTarget`）| ✅ 本文件（寄存器数、字面池规则、栈对齐）|
//! | 常量物化（`materialize_u32`）| ✅ 本文件（`MOVI` / `L32R` 两条路径 ＋ 测试）|
//! | **MIR 语句下译** | 🟡 **第一批已落地**（`crate::mir_lower`，2026-10-28）：局部/`state` 标量、`+ - and or xor`、常量移位、六种比较、`if/while/loop/for-break-continue`、CALL0 函数调用、字面池/`l32r`、Intel HEX；**不支持的一律点名 `E8002`** ✗ |
//! | 运行期 / 启动 | ⬜ 未做 ✗（S3 的 reset/二级引导见 TRM）|
//!
//! ## 为什么先做常量物化
//!
//! Xtensa 的 `MOVI` 只吃 **12 位有符号**（−2048..2047）✗；更大的常量必须走 `L32R`
//! （从**字面池**按 PC 相对偏移加载，且 `L32R` 的偏移是**负数方向**——字面池在代码前 ✗）。
//! 这是所有下译路径都会撞到的第一堵墙 ⇒ 先把它做对、做可测 ✓。

use crate::isa;

/// Xtensa 目标事实（**只放与编码/下译有关的常量**，芯片级事实在芯片包里）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XtensaTarget {
    /// 通用寄存器个数（窗口 ABI 下是 16 ✗ 不是 32）。
    pub aregs: u8,
    /// 栈对齐（Xtensa windowed ABI 要求 **16 字节**对齐 ✓）。
    pub stack_align: u32,
}

impl Default for XtensaTarget {
    fn default() -> Self {
        XtensaTarget {
            aregs: 16,
            stack_align: 16,
        }
    }
}

/// 把常量加载进 `AR[reg]` 的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Materialized {
    /// 一条 `MOVI`（值落在 −2048..2047 ✓）。
    Moved(u32),
    /// 需要 `L32R`：给出**要放进字面池的字**（下译器负责算偏移并布置字面池）。
    NeedsLiteral(u32),
}

/// 把 `u32` 常量物化到 `AR[reg]`。
///
/// * 值落在 `MOVI` 的 12 位有符号范围内 ⇒ 直接 `MOVI` ✓；
/// * 否则 ⇒ 交给字面池（`L32R`）✓ —— **调用方必须**把返回的字放进字面池，并用
///   [`isa::l32r`] 生成加载指令（偏移是**负数方向**：字面池在代码前 ✗）。
pub fn materialize_u32(reg: u8, value: u32) -> Materialized {
    let signed_fits = (value as i32) >= -2048 && (value as i32) <= 2047;
    if signed_fits {
        // 范围已判过 ⇒ 这里的 unwrap 不会触发（movi 自己会再校验一次）
        Materialized::Moved(isa::movi(reg, value as i32).expect("MOVI 范围已在上面判过"))
    } else {
        Materialized::NeedsLiteral(value)
    }
}

/// 把**小负数字面量**物化（常用：`-1`、指针偏移）。
pub fn materialize_i32(reg: u8, value: i32) -> Materialized {
    if (-2048..=2047).contains(&value) {
        Materialized::Moved(isa::movi(reg, value).expect("MOVI 范围已在上面判过"))
    } else {
        Materialized::NeedsLiteral(value as u32)
    }
}

/// 下译阶段**还没实现**的统一出口：把“不支持”变成一条可判定的诊断（不是 panic ✗）。
///
/// 下一批把 `Stmt`/`Expr` 的每个分支接上来；**没接上的分支必须走这里**，
/// 让编译器报 `E8002` 而不是编出错的机器码 ✗。
pub fn unsupported(what: &str) -> String {
    format!(
        "Xtensa 后端尚未支持 `{what}`（完整支持表见 `crate::mir_lower` 模块头；\
         docs/23 §7.3 记每批边界）"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_constants_use_movi() {
        match materialize_u32(3, 0) {
            Materialized::Moved(w) => assert_eq!(w, isa::movi(3, 0).unwrap()),
            other => panic!("0 应该用 MOVI，得到 {other:?}"),
        }
        match materialize_u32(3, 2047) {
            Materialized::Moved(w) => assert_eq!(w, isa::movi(3, 2047).unwrap()),
            other => panic!("2047 应该用 MOVI，得到 {other:?}"),
        }
        match materialize_i32(3, -2048) {
            Materialized::Moved(w) => assert_eq!(w, isa::movi(3, -2048).unwrap()),
            other => panic!("−2048 应该用 MOVI，得到 {other:?}"),
        }
    }

    #[test]
    fn big_constants_need_literal_pool() {
        assert_eq!(materialize_u32(3, 2048), Materialized::NeedsLiteral(2048));
        assert_eq!(
            materialize_u32(3, 0x3FCF_0000),
            Materialized::NeedsLiteral(0x3FCF_0000)
        );
        assert_eq!(
            materialize_i32(3, -2049),
            Materialized::NeedsLiteral((-2049i32) as u32)
        );
    }

    #[test]
    fn target_defaults_are_windowed_abi() {
        let t = XtensaTarget::default();
        assert_eq!(t.aregs, 16);
        assert_eq!(t.stack_align, 16);
    }

    #[test]
    fn unsupported_message_names_the_thing() {
        let m = unsupported("Stmt::While");
        assert!(m.contains("Stmt::While"));
        assert!(m.contains("尚未支持"));
    }
}

// ─────────────────────── 字面池（`L32R` 的必经之路）───────────────────────

/// 字面池：收集 `L32R` 要加载的 32 位字，**去重**并分配位置。
///
/// Xtensa 的 `L32R` 有三个约束（都来自 ISA 文档 ＋ 手册）✗：
/// 1. 字面必须是 **4 字节对齐** 的字 ✓；
/// 2. `imm16` 是**字偏移**，目标是 `1^14 || imm16 || 0^2` ⇒ **负数方向** ⇒ 字面池必须
///    放在**代码之前** ✓（这是 Xtensa 的惯例，链接脚本里 `.literal` 段排在 `.text` 前 ✓）；
/// 3. 加载点与字面的距离要在 `imm16` 能表达的范围内（±512 KB 量级 ✓）。
#[derive(Debug, Default)]
pub struct LiteralPool {
    words: Vec<u32>,
}

impl LiteralPool {
    /// 新建空池。
    pub fn new() -> Self {
        Self::default()
    }

    /// 把一个常量登记进池（**去重**：同一个值只占一个字 ✓）。返回它在池里的**字序号**。
    pub fn intern(&mut self, value: u32) -> usize {
        if let Some(i) = self.words.iter().position(|w| *w == value) {
            return i;
        }
        self.words.push(value);
        self.words.len() - 1
    }

    /// 池里的字（按字序号）。
    pub fn words(&self) -> &[u32] {
        &self.words
    }

    /// 池的字节大小（**已按 4 字节对齐**）。
    pub fn byte_len(&self) -> u32 {
        (self.words.len() as u32) * 4
    }

    /// 给一条位于 `insn_index`（**指令字序号**，从 0 起）的 `L32R` 算 `imm16`。
    ///
    /// 推导（照 `InstructionsRI16.tex:8` 的语义）：
    /// `vAddr = ((PC + 3) & !3) + sign_extend_18(1^14||imm16||0^2)`
    /// ⇒ `offset_bytes = literal_addr − ((PC+3)&!3) = ((imm16 as i16 as i32) << 2)`
    /// ⇒ `imm16 = offset_bytes / 4`（且 `offset_bytes ≤ 0` ✗，因为字面池在前）。
    pub fn l32r_imm16(&self, pool_word: usize, insn_index: u32) -> Result<u16, String> {
        // 池在代码之前、且**最后一个字紧贴代码起点** ⇒
        // 第 i 个字的地址相对代码起点 = 4*i − 池总字节数（必为负 ✓）
        let literal_byte = 4 * (pool_word as i64) - self.byte_len() as i64;
        let pc_byte = 4 * (insn_index as i64);
        let delta = literal_byte - pc_byte; // 必定为负
        if delta % 4 != 0 {
            return Err(format!("字面池偏移没对齐：{delta} 字节"));
        }
        let words_off = delta / 4;
        if !(-32_768..=32_767).contains(&words_off) {
            return Err(format!(
                "L32R 偏移越界：{words_off} 字（imm16 只能表达 −32768..32767 字）"
            ));
        }
        Ok((words_off as i16) as u16)
    }
}

#[cfg(test)]
mod pool_tests {
    use super::*;

    #[test]
    fn intern_dedups() {
        let mut p = LiteralPool::new();
        assert_eq!(p.intern(0x3FCF_0000), 0);
        assert_eq!(p.intern(0x3FCF_0000), 0, "同一个值必须复用");
        assert_eq!(p.intern(0xDEAD_BEEF), 1);
        assert_eq!(p.words(), &[0x3FCF_0000, 0xDEAD_BEEF]);
        assert_eq!(p.byte_len(), 8);
    }

    #[test]
    fn l32r_offset_is_negative_and_word_indexed() {
        let mut p = LiteralPool::new();
        let w0 = p.intern(0x3FCF_0000);
        let w1 = p.intern(0x6000_4000);
        // 池 2 个字 = 8 字节，紧贴代码起点 ⇒ 字面 0 在 −8，字面 1 在 −4
        assert_eq!(p.l32r_imm16(w0, 0).unwrap(), (-2i16) as u16);
        assert_eq!(p.l32r_imm16(w1, 0).unwrap(), (-1i16) as u16);
        // 第 10 条指令处的 L32R：PC=40 ⇒ 字面 1 @ −4 ⇒ delta = −44 ⇒ −11 字
        assert_eq!(p.l32r_imm16(w1, 10).unwrap(), (-11i16) as u16);
    }

    #[test]
    fn l32r_offset_out_of_range_is_named() {
        let mut p = LiteralPool::new();
        let w = p.intern(1);
        // 指令 40000 条 ⇒ delta 约 −160 KB ⇒ 超过 imm16 的字范围
        let e = p.l32r_imm16(w, 40_000).unwrap_err();
        assert!(e.contains("越界"), "错误要点名越界：{e}");
    }
}

// ─────────────────────── 汇编缓冲 ＋ 标签回填 ───────────────────────

/// 一条**待回填**的跳转：位置（指令字序号）＋ 目标标签 ＋ 种类。
#[derive(Debug, Clone)]
struct Patch {
    /// `insns` 里的指令字序号。
    at: usize,
    /// 目标标签名。
    label: String,
    /// `PATCH_RRI8`（8 位字节偏移，`BEQ` 系列）／`PATCH_BRI12`（12 位**指令字**偏移，`BNEZ`）／
    /// `PATCH_CALL0`（18 位**指令字**偏移）。
    kind: PatchKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PatchKind {
    Rri8,
    Bri12,
    Call0,
}

/// 汇编缓冲：发指令、记标签、记待回填的跳转，最后 [`Assembler::resolve`] 出最终机器码。
///
/// **为什么要标签回填**：`BEQ`/`BNEZ`/`CALL0` 的偏移是**相对当前 PC** 的，而下译时
/// 目标标签的位置往往还不知道（前向跳转 ✗）⇒ 必须先占位、后回填 ✓。
#[derive(Debug, Default)]
pub struct Assembler {
    insns: Vec<u32>,
    labels: Vec<(String, usize)>,
    patches: Vec<Patch>,
}

impl Assembler {
    /// 新建空汇编缓冲。
    pub fn new() -> Self {
        Self::default()
    }

    /// 当前指令字序号（＝已发指令条数）。
    pub fn here(&self) -> usize {
        self.insns.len()
    }

    /// 发一条**已编码**的指令。
    pub fn emit(&mut self, word: u32) {
        self.insns.push(word);
    }

    /// 定义一个标签（指向**下一条**要发的指令）。
    pub fn label(&mut self, name: &str) {
        self.labels.push((name.to_string(), self.insns.len()));
    }

    /// 发一条 `BEQ` 并登记回填（`off` 先填 0，`resolve` 时改）。
    pub fn beq_to(&mut self, as_: u8, at: u8, label: &str) {
        let idx = self.here();
        self.emit(isa::beq(as_, at, 0));
        self.patches.push(Patch {
            at: idx,
            label: label.to_string(),
            kind: PatchKind::Rri8,
        });
    }

    /// 发一条 `BNE` 并登记回填。
    pub fn bne_to(&mut self, as_: u8, at: u8, label: &str) {
        let idx = self.here();
        self.emit(isa::bne(as_, at, 0));
        self.patches.push(Patch {
            at: idx,
            label: label.to_string(),
            kind: PatchKind::Rri8,
        });
    }

    /// 发一条 `BNEZ` 并登记回填。
    pub fn bnez_to(&mut self, as_: u8, label: &str) {
        let idx = self.here();
        self.emit(isa::bnez(as_, 0).expect("占位偏移 0 恒合法"));
        self.patches.push(Patch {
            at: idx,
            label: label.to_string(),
            kind: PatchKind::Bri12,
        });
    }

    /// 发一条 `CALL0` 并登记回填。
    pub fn call0_to(&mut self, label: &str) {
        let idx = self.here();
        self.emit(isa::call0(0).expect("占位偏移 0 恒合法"));
        self.patches.push(Patch {
            at: idx,
            label: label.to_string(),
            kind: PatchKind::Call0,
        });
    }

    /// 回填所有跳转，返回最终指令字序列。**缺标签 / 偏移越界**都返回可读错误 ✓。
    pub fn resolve(mut self) -> Result<Vec<u32>, String> {
        for p in &self.patches {
            let Some(&(_, target)) = self.labels.iter().rev().find(|(n, _)| n == &p.label) else {
                return Err(format!("跳转目标标签 `{}` 未定义", p.label));
            };
            let at = p.at;
            let delta_insn = target as i64 - at as i64;
            match p.kind {
                PatchKind::Rri8 => {
                    // RRI8 的 imm8 是**字节**偏移，且语义是 `PC += off + 4`
                    // ⇒ off = (target − (at+1)) * 4
                    let off_bytes = (target as i64 - (at as i64 + 1)) * 4;
                    if !(-128..=127).contains(&off_bytes) {
                        return Err(format!(
                            "BEQ/BNE 到 `{}` 的字节偏移 {off_bytes} 超出 imm8（−128..127）",
                            p.label
                        ));
                    }
                    let as_ = ((self.insns[at] >> 8) & 0xF) as u8;
                    let t = ((self.insns[at] >> 4) & 0xF) as u8;
                    let op1 = (self.insns[at] >> 12) & 0xF;
                    self.insns[at] = ((off_bytes as u32) & 0xFF) << 16
                        | op1 << 12
                        | (as_ as u32) << 8
                        | (t as u32) << 4
                        | 0b0111;
                }
                PatchKind::Bri12 => {
                    // BRI12 的 imm12 是**指令字**偏移，语义同样是 `PC += off + 4`（off 以字计 ✓）
                    if !(-2048..=2047).contains(&delta_insn) {
                        return Err(format!(
                            "BNEZ 到 `{}` 的指令字偏移 {delta_insn} 超出 imm12",
                            p.label
                        ));
                    }
                    let s = (self.insns[at] >> 8) & 0xF;
                    self.insns[at] = ((delta_insn as u32) & 0xFFF) << 12 | s << 8 | 0b0101_0110;
                }
                PatchKind::Call0 => {
                    if !(-131_072..=131_071).contains(&delta_insn) {
                        return Err(format!(
                            "CALL0 到 `{}` 的指令字偏移 {delta_insn} 超出 imm18",
                            p.label
                        ));
                    }
                    self.insns[at] = ((delta_insn as u32) & 0x3FFFF) << 6 | 0b000101;
                }
            }
        }
        Ok(self.insns)
    }

    /// 调试用：把当前指令字按小端三字节摊平成字节序列（**大写**：这是流进 Flash 的字节 ✓）。
    pub fn to_bytes(&self) -> Vec<u8> {
        self.insns.iter().flat_map(|w| isa::to_bytes(*w)).collect()
    }
}

#[cfg(test)]
mod asm_tests {
    use super::*;

    #[test]
    fn backward_branch_patches_negative_byte_offset() {
        let mut a = Assembler::new();
        a.label("loop");
        a.emit(0x0020F0u32);
        a.beq_to(1, 2, "loop");
        let words = a.resolve().unwrap();
        // 「loop」在指令 0；BEQ 在指令 1 ⇒ off = (0 − (1+1)) * 4 = −8 ⇒ 0xF8
        assert_eq!((words[1] >> 16) & 0xFF, 0xF8);
    }

    #[test]
    fn forward_branch_patches_positive() {
        let mut a = Assembler::new();
        a.beq_to(1, 2, "fwd");
        a.emit(0x0020F0u32);
        a.label("fwd");
        let words = a.resolve().unwrap();
        // BEQ 在 0，标签在 2 ⇒ off = (2 − 1) * 4 = +4
        assert_eq!((words[0] >> 16) & 0xFF, 0x04);
    }

    #[test]
    fn bnez_uses_word_offset() {
        let mut a = Assembler::new();
        a.label("l");
        a.emit(0x0020F0u32);
        a.emit(0x0020F0u32);
        a.bnez_to(3, "l");
        let words = a.resolve().unwrap();
        // BNEZ 在指令 2，标签在 0 ⇒ delta = −2 字
        assert_eq!((words[2] >> 12) & 0xFFF, ((-2i32) as u32) & 0xFFF);
    }

    #[test]
    fn undefined_label_is_named() {
        let mut a = Assembler::new();
        a.beq_to(1, 2, "nope");
        let e = a.resolve().unwrap_err();
        assert!(e.contains("nope"), "错误要点名缺的标签：{e}");
    }

    #[test]
    fn call0_patch_roundtrips() {
        let mut a = Assembler::new();
        a.call0_to("f");
        a.emit(0x0020F0u32);
        a.label("f");
        let words = a.resolve().unwrap();
        // CALL0 在 0，标签在 2 ⇒ delta = +2
        assert_eq!((words[0] >> 6) & 0x3_FFFF, 2);
    }

    #[test]
    fn to_bytes_is_three_per_instruction() {
        let mut a = Assembler::new();
        a.emit(0x0020F0u32);
        a.emit(isa::RET);
        assert_eq!(a.to_bytes().len(), 6);
    }
}
