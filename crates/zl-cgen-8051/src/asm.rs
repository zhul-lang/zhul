//! 8051 机器码编码器（**只发字节，不经过任何外部汇编器**）。
//!
//! 指令表本身来自手册（72 MB 全本：第 13 章 §13.2 指令表 p.981 起；22 MB 副本：第 11 章
//! 印刷页 364-367）。两份表都只给「助记符 / 字节数 / 时钟」，**没有操作码列**；
//! 操作码是标准 MCS-51 编码（STC8H 的 `[chip].cpu = "mcs51"`）。本模块只实现最小子集，
//! **不认识的指令不硬编**：调用方要用什么就加什么，并在这里补一条固定向量测试。

use std::collections::BTreeMap;

use crate::CgError;

/// 机器码缓冲 + 标签 + 待回填的跳转。
pub struct Assembler {
    code: Vec<u8>,
    labels: BTreeMap<String, usize>,
    fixups: Vec<Fixup>,
}

enum Fixup {
    /// 8 位相对跳转：占位符在 `at`，基准是 `at + 1`（相对下一条指令）。
    Rel8 { at: usize, label: String },
    /// 16 位绝对地址：占位符在 `at..at+2`（大端）。
    Abs16 { at: usize, label: String },
}

/// 回填完成的一份结果：机器码 ＋ 标签表 ＋ **已解析的跳转表**。
///
/// 跳转表是给测试/排错用的（`emit` 把它塞进 [`crate::Image`] 的 crate 内部字段）：
/// `break`/`continue` 的证据是"哪条 `LJMP` 跳到哪个循环标签"，从字节流里扫 `02 hi lo`
/// 会把操作数里的 `0x02` 也算进去（假阳性）—— 这里直接给**真实的**跳转记录。
pub(crate) struct Resolved {
    /// 机器码。
    pub code: Vec<u8>,
    /// 标签名 → 代码内绝对地址。
    pub labels: BTreeMap<String, usize>,
    /// 已回填的跳转：`(目标标签, 跳转指令地址, 目标地址)`。
    pub jumps: Vec<ResolvedJump>,
}

/// 一条已回填的跳转（见 [`Resolved::jumps`]）。
pub(crate) struct ResolvedJump {
    /// 目标标签名。
    pub label: String,
    /// 跳转**指令**自身在代码里的地址（不是操作数位置）。
    pub at: usize,
    /// 解析后的目标地址。
    pub target: usize,
}

impl Default for Assembler {
    fn default() -> Self {
        Assembler::new()
    }
}

impl Assembler {
    /// 空缓冲。
    pub fn new() -> Assembler {
        Assembler {
            code: Vec::new(),
            labels: BTreeMap::new(),
            fixups: Vec::new(),
        }
    }

    /// 当前地址（已发字节数）。
    pub fn here(&self) -> usize {
        self.code.len()
    }

    /// 就地补 `n` 个 `0x00`（中断向量之间的空隙用 NOP 填）。
    pub fn pad_to(&mut self, addr: usize) {
        while self.code.len() < addr {
            self.code.push(0x00);
        }
    }

    /// 发一个字节。
    pub fn byte(&mut self, b: u8) {
        self.code.push(b);
    }

    /// 发一串字节（**只给测试/固定表用**；正常走下面的具名方法）。
    pub fn bytes(&mut self, b: &[u8]) {
        self.code.extend_from_slice(b);
    }

    /// 记一个标签（同一标签重复定义 = 错误）。
    pub fn label(&mut self, name: &str) -> Result<usize, CgError> {
        if self.labels.contains_key(name) {
            return Err(CgError::internal(format!("标签 `{name}` 重复定义")));
        }
        let at = self.code.len();
        self.labels.insert(name.to_string(), at);
        Ok(at)
    }

    /// `NOP`（`00`）。
    pub fn nop(&mut self) {
        self.byte(0x00);
    }

    /// `MOV direct,#imm`（`75 direct imm`）。
    pub fn mov_direct_imm(&mut self, direct: u8, imm: u8) {
        self.bytes(&[0x75, direct, imm]);
    }

    /// `MOV A,direct`（`E5 direct`）。
    pub fn mov_a_direct(&mut self, direct: u8) {
        self.bytes(&[0xE5, direct]);
    }

    /// `MOV direct,A`（`F5 direct`）。
    pub fn mov_direct_a(&mut self, direct: u8) {
        self.bytes(&[0xF5, direct]);
    }

    /// `MOV A,#imm`（`74 imm`）。
    pub fn mov_a_imm(&mut self, imm: u8) {
        self.bytes(&[0x74, imm]);
    }

    /// `MOV A,@R0`（`E6`）：把 **R0 里装的地址**指向的间接地址单元读进累加器。
    ///
    /// 出处：STC8H 手册 §11 指令系统 **PDF 第 387 页**（印刷 p.365）原文
    /// "MOV A,@Ri 间接地址中的数据送入累加器"。**`@Ri` 只有 `R0`/`R1`**，本方法固定 R0
    /// （IRAM 数组按下标寻址用它：`MOV A,#base` ＋ `ADD A,idx` ＋ `MOV R0,A` ＋ `MOV A,@R0`）。
    pub fn mov_a_at_r0(&mut self) {
        self.byte(0xE6);
    }

    /// `MOV @R0,A`（`F6`）：把累加器写进 **R0 里装的地址**指向的间接地址单元。
    ///
    /// 出处：STC8H 手册 §11 **PDF 第 388 页**（印刷 p.366）原文
    /// "MOV @Ri,A 累加器内容送间接地址单元"。
    pub fn mov_at_r0_a(&mut self) {
        self.byte(0xF6);
    }

    /// `MOV A,Rn`（E8H+n）：工作寄存器 → 累加器。
    pub fn mov_a_r(&mut self, reg: u8) {
        self.byte(0xE8 + (reg & 0x07));
    }

    /// `MOV Rn,A`（`F8+n`）：把累加器装进工作寄存器 `Rn`（本后端只用它给 R0 装间接地址）。
    ///
    /// 出处：STC8H 手册 §11 **PDF 第 387 页**（印刷 p.365）原文
    /// "MOV Rn,A 累加器内容送入寄存器"。
    pub fn mov_r_a(&mut self, reg: u8) {
        self.byte(0xF8 + (reg & 7));
    }

    /// `MOV direct,direct`（`85 src dst`；注意第一个操作数是源）。
    pub fn mov_direct_direct(&mut self, src: u8, dst: u8) {
        self.bytes(&[0x85, src, dst]);
    }

    /// `MOV DPTR,#imm16`（`90 hi lo`）。
    pub fn mov_dptr(&mut self, addr: u16) {
        let [hi, lo] = addr.to_be_bytes();
        self.bytes(&[0x90, hi, lo]);
    }

    /// `MOVX A,@DPTR`（`E0`）。
    pub fn movx_a_dptr(&mut self) {
        self.byte(0xE0);
    }

    /// `MOVX @DPTR,A`（`F0`）。
    pub fn movx_dptr_a(&mut self) {
        self.byte(0xF0);
    }

    /// `ADD A,#imm`（`24 imm`）。
    pub fn add_a_imm(&mut self, imm: u8) {
        self.bytes(&[0x24, imm]);
    }

    /// `ADD A,direct`（`25 direct`）。
    pub fn add_a_direct(&mut self, direct: u8) {
        self.bytes(&[0x25, direct]);
    }

    /// `ADDC A,#imm`（`34 imm`）。
    pub fn addc_a_imm(&mut self, imm: u8) {
        self.bytes(&[0x34, imm]);
    }

    /// `ADDC A,direct`（`35 direct`）。
    pub fn addc_a_direct(&mut self, direct: u8) {
        self.bytes(&[0x35, direct]);
    }

    /// `CLR C`（`C3`）。
    pub fn clr_c(&mut self) {
        self.byte(0xC3);
    }

    /// `MOV C, bit`（`A2 bit`）：把位地址的内容送进位标志。
    ///
    /// 读引脚电平时用：`MOV C, Px.y` → `CLR A` → `RLC A` 得到 0/1。
    pub fn mov_c_bit(&mut self, bit: u8) {
        self.byte(0xA2);
        self.byte(bit);
    }

    /// `SUBB A,#imm`（`94 imm`）。
    pub fn subb_a_imm(&mut self, imm: u8) {
        self.bytes(&[0x94, imm]);
    }

    /// `SUBB A,direct`（`95 direct`）。
    pub fn subb_a_direct(&mut self, direct: u8) {
        self.bytes(&[0x95, direct]);
    }

    /// `ANL A,#imm`（`54 imm`）。
    pub fn anl_a_imm(&mut self, imm: u8) {
        self.bytes(&[0x54, imm]);
    }

    /// `ORL A,#imm`（`44 imm`）。
    pub fn orl_a_imm(&mut self, imm: u8) {
        self.bytes(&[0x44, imm]);
    }

    /// `ANL direct,#imm`（`53 direct imm`）。
    pub fn anl_direct_imm(&mut self, direct: u8, imm: u8) {
        self.bytes(&[0x53, direct, imm]);
    }

    /// `ORL direct,#imm`（`43 direct imm`）。
    pub fn orl_direct_imm(&mut self, direct: u8, imm: u8) {
        self.bytes(&[0x43, direct, imm]);
    }

    /// `XRL A,#imm`（`64 imm`）。
    pub fn xrl_a_imm(&mut self, imm: u8) {
        self.bytes(&[0x64, imm]);
    }

    /// `XRL A,direct`（`65 direct`）。
    pub fn xrl_a_direct(&mut self, direct: u8) {
        self.bytes(&[0x65, direct]);
    }

    /// `SETB bit`（`D2 bit`）。
    pub fn setb(&mut self, bit: u8) {
        self.bytes(&[0xD2, bit]);
    }

    /// `CLR bit`（`C2 bit`）。
    pub fn clr(&mut self, bit: u8) {
        self.bytes(&[0xC2, bit]);
    }

    /// `CPL bit`（`B2 bit`）：翻转一个可位寻址位。`P3.4` = `B4H` ⇒ `B2 B4`。
    pub fn cpl(&mut self, bit: u8) {
        self.bytes(&[0xB2, bit]);
    }

    /// `INC A`（04）：累加器 +1（I²C 读方向的 `addr<<1 | 1` 用它）。
    pub fn inc_a(&mut self) {
        self.byte(0x04);
    }

    /// `DEC direct`（`15 direct`）：直接寻址字节减 1（ADC 上电稳定等待的循环计数用）。
    pub fn dec_direct(&mut self, direct: u8) {
        self.bytes(&[0x15, direct]);
    }

    /// `INC direct`（`05 direct`）：直接寻址字节加 1（十进制打印的数字计数用）。
    pub fn inc_direct(&mut self, direct: u8) {
        self.bytes(&[0x05, direct]);
    }

    /// `RL A`（`23`）。
    pub fn rl_a(&mut self) {
        self.byte(0x23);
    }

    /// `RR A`（`03`）。
    pub fn rr_a(&mut self) {
        self.byte(0x03);
    }

    /// `RLC A`（`33`）。
    pub fn rlc_a(&mut self) {
        self.byte(0x33);
    }

    /// `RRC A`（`13`）。
    pub fn rrc_a(&mut self) {
        self.byte(0x13);
    }

    /// `CLR A`（`E4`）。
    pub fn clr_a(&mut self) {
        self.byte(0xE4);
    }

    /// `INC DPTR`（`A3`）。
    pub fn inc_dptr(&mut self) {
        self.byte(0xA3);
    }

    /// `MUL AB`（`A4`）：`B:A ← A × B` —— **A 得低字节、B 得高字节**，`C` 被清 0
    /// （`OV` 在乘积 > 255 时置 1；本后端只做**低 32 位模 2^32**，不用 `OV`）。
    ///
    /// 出处：STC8H 手册指令表（`STC8H-manual-cn.pdf` **PDF 第 364–367 页**，用户确认）
    /// 印刷 p.364 原文 "MUL AB：A乘以B，B存放高字节，A存放低字节，1 字节/2 周期"。
    /// 操作码 `A4` 是**标准 MCS-51 编码**（本 crate 的 asm 模块头已把"操作码取标准
    /// MCS-51 编码、手册只给助记符/字节数/周期"定成整层约定；其余指令同一来源）。
    pub fn mul_ab(&mut self) {
        self.byte(0xA4);
    }

    /// `DIV AB`（`84`）：`A ÷ B` ⇒ **A=商、B=余数**，`C` 清 0；`B = 0` 时结果未定义（`OV=1`）。
    ///
    /// 出处：STC8H 手册指令表（**PDF 第 364–367 页**）印刷 p.364 原文
    /// "DIV AB：A除以B，B存放余数，A存放商，1 字节/6 周期"。操作码 `84` 是标准 MCS-51 编码
    /// （与 [`Assembler::mul_ab`] 同一条来源约定）。本后端只在 **u8 除法**用它；
    /// **除数为 0 的检查必须先做**（`B=0` 时 DIV AB 结果未定义，绝不靠它兜）。
    pub fn div_ab(&mut self) {
        self.byte(0x84);
    }

    /// **确定停机**：`SJMP $`（`80 FE`，跳到自己）—— 8051 没有可引用的 trap/非法指令编码，
    /// 运行期错误（本后端目前只有"除数为 0"）落成**可观测的原地停机**，见 `emit::Emit::divmod_places`。
    pub fn halt_loop(&mut self) {
        self.bytes(&[0x80, 0xFE]);
    }

    /// `RET`（`22`）。
    pub fn ret(&mut self) {
        self.byte(0x22);
    }

    /// `RETI`（`32`）。
    pub fn reti(&mut self) {
        self.byte(0x32);
    }

    /// `LJMP label`（`02 hi lo`，后回填）。
    pub fn ljmp(&mut self, label: &str) {
        self.byte(0x02);
        let at = self.code.len();
        self.code.extend_from_slice(&[0, 0]);
        self.fixups.push(Fixup::Abs16 {
            at,
            label: label.to_string(),
        });
    }

    /// `LCALL label`（`12 hi lo`，后回填）。
    pub fn lcall(&mut self, label: &str) {
        self.byte(0x12);
        let at = self.code.len();
        self.code.extend_from_slice(&[0, 0]);
        self.fixups.push(Fixup::Abs16 {
            at,
            label: label.to_string(),
        });
    }

    /// `SJMP label`（`80 rel`）。
    pub fn sjmp(&mut self, label: &str) {
        self.rel(0x80, label);
    }

    /// `PUSH direct`（`C0 direct`）：把内部 RAM 的一个字节压栈。
    ///
    /// 中断服务程序用它在入口保存 `ACC` / `PSW` / 临时变量区 / `DPTR` —— 8051 的硬件
    /// 中断**只压 PC**，`ACC`、`PSW`（`CY`）和所有 RAM 都得自己保存。
    pub fn push(&mut self, direct: u8) {
        self.bytes(&[0xC0, direct]);
    }

    /// `POP direct`（`D0 direct`）：出栈到内部 RAM 的一个字节（与 [`Assembler::push`] 反向配对）。
    pub fn pop(&mut self, direct: u8) {
        self.bytes(&[0xD0, direct]);
    }

    /// `JZ label`（`60 rel`）。
    pub fn jz(&mut self, label: &str) {
        self.rel(0x60, label);
    }

    /// `JNZ label`（`70 rel`）。
    pub fn jnz(&mut self, label: &str) {
        self.rel(0x70, label);
    }

    /// `JC label`（`40 rel`）。
    pub fn jc(&mut self, label: &str) {
        self.rel(0x40, label);
    }

    /// `JNC label`（`50 rel`）。
    pub fn jnc(&mut self, label: &str) {
        self.rel(0x50, label);
    }

    /// `JNB bit,label`（`30 bit rel`）。
    pub fn jnb(&mut self, bit: u8, label: &str) {
        self.bytes(&[0x30, bit]);
        let at = self.code.len();
        self.code.push(0);
        self.fixups.push(Fixup::Rel8 {
            at,
            label: label.to_string(),
        });
    }

    /// `JB bit,label`（`20 bit rel`）。
    pub fn jb(&mut self, bit: u8, label: &str) {
        self.bytes(&[0x20, bit]);
        let at = self.code.len();
        self.code.push(0);
        self.fixups.push(Fixup::Rel8 {
            at,
            label: label.to_string(),
        });
    }

    /// `MOV Rn,#imm`（`78+n imm`）：给工作寄存器装立即数。
    ///
    /// 只给**有界等待**的循环计数器用（`R6`/`R7`）：本骨架的"寄存器分配"只有 ACC，
    /// 用户变量都在 DATA 里，所以这两只寄存器除了超时计数没有别的用途。前提是
    /// `PSW.RS0/RS1` 保持复位值（bank 0）——本后端从不写 `PSW`，所以 `R6`/`R7`
    /// 就是 `06H`/`07H`（手册 §10.2.1 p.834 的工作寄存器区）。
    pub fn mov_r_imm(&mut self, reg: u8, imm: u8) {
        self.bytes(&[0x78 + (reg & 7), imm]);
    }

    /// `DJNZ Rn,label`（`D8+n rel`）：`Rn -= 1`，非 0 则跳。**2 个时钟**（1T）。
    pub fn djnz_r(&mut self, reg: u8, label: &str) {
        self.rel(0xD8 + (reg & 7), label);
    }

    /// `CJNE A,#imm,label`（`B4 imm rel`）：`A != imm` 时跳到 `label`，否则顺序执行。
    ///
    /// 同时按无符号比较置 `C`（`A < imm` 时 `C = 1`）——十进制重复减法用它一次判完
    /// "小于 / 等于 / 大于"三种情况。
    pub fn cjne_a_imm(&mut self, imm: u8, label: &str) {
        self.bytes(&[0xB4, imm]);
        let at = self.code.len();
        self.code.push(0);
        self.fixups.push(Fixup::Rel8 {
            at,
            label: label.to_string(),
        });
    }

    /// `CJNE A,direct,rel`（B5 direct rel）：A ≠ direct 时跳转；同时 **C = (A < direct)**。
    ///
    /// 取行拷贝循环用它比较 `i != n`（手册 §11 指令表 PDF 389 / 印刷 p.367：
    /// 「CJNE A,direct,rel 3 2」）。
    pub fn cjne_a_direct(&mut self, direct: u8, label: &str) {
        self.bytes(&[0xB5, direct]);
        let at = self.code.len();
        self.code.push(0);
        self.fixups.push(Fixup::Rel8 {
            at,
            label: label.to_string(),
        });
    }

    fn rel(&mut self, op: u8, label: &str) {
        self.byte(op);
        let at = self.code.len();
        self.code.push(0);
        self.fixups.push(Fixup::Rel8 {
            at,
            label: label.to_string(),
        });
    }

    /// 回填所有跳转，返回机器码。**标签不存在 / 相对偏移超范围都点名报错**。
    pub fn finish(self) -> Result<Vec<u8>, CgError> {
        self.finish_resolved().map(|r| r.code)
    }

    /// 同 [`Assembler::finish`]，但**把标签表一起交出来**（标签名 → 代码内绝对地址）。
    ///
    /// 用途：`emit` 把标签表塞进 [`crate::Image`] 的 crate 内部字段，测试据此断言
    /// "`break` 的 `LJMP` 目标 = 循环出口标签"、"`continue` 的目标 = 增量语句起点" ——
    /// 单靠字节窗口找 `02 hi lo` 会有假阳性（`0x02` 也可能是操作数），有标签表就不用猜。
    /// **不是运行期数据**：产物（HEX/清单）不含它。
    pub(crate) fn finish_resolved(self) -> Result<Resolved, CgError> {
        let mut code = self.code;
        let mut jumps = Vec::with_capacity(self.fixups.len());
        for f in self.fixups {
            match f {
                Fixup::Rel8 { at, label } => {
                    let target = *self
                        .labels
                        .get(&label)
                        .ok_or_else(|| CgError::internal(format!("跳转目标 `{label}` 没有定义")))?;
                    let base = at + 1;
                    let delta = target as isize - base as isize;
                    if !(-128..=127).contains(&delta) {
                        return Err(CgError::internal(format!(
                            "相对跳转 `{label}` 超出 -128..=127（{delta}）；骨架不支持跨 128 字节的分支"
                        )));
                    }
                    code[at] = (delta as i8) as u8;
                    // 指令字节在 `at - 1`（`rel` 先发 op 再占位）。
                    jumps.push(ResolvedJump {
                        label,
                        at: at - 1,
                        target,
                    });
                }
                Fixup::Abs16 { at, label } => {
                    let target = *self
                        .labels
                        .get(&label)
                        .ok_or_else(|| CgError::internal(format!("跳转目标 `{label}` 没有定义")))?;
                    let [hi, lo] = (target as u16).to_be_bytes();
                    code[at] = hi;
                    code[at + 1] = lo;
                    // 指令字节在 `at - 1`（`02` 操作码在占位符前一个字节）。
                    jumps.push(ResolvedJump {
                        label,
                        at: at - 1,
                        target,
                    });
                }
            }
        }
        Ok(Resolved {
            code,
            labels: self.labels,
            jumps,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 固定向量：间接寻址与 DPTR 这一组指令的机器码（操作码是标准 MCS-51 编码；
    /// 手册 §11 只给助记符/字节数/周期，见模块头约定；行出处见各方法注释）。
    #[test]
    fn indirect_and_dptr_instruction_vectors_are_fixed() {
        let mut a = Assembler::new();
        a.mov_a_at_r0(); // MOV A,@R0  E6
        a.mov_at_r0_a(); // MOV @R0,A  F6
        a.mov_r_a(0); // MOV R0,A   F8
        a.mov_dptr(0x1234); // MOV DPTR,#1234H  90 12 34
        a.movx_a_dptr(); // MOVX A,@DPTR  E0
        a.movx_dptr_a(); // MOVX @DPTR,A  F0
        a.inc_dptr(); // INC DPTR  A3
        assert_eq!(
            a.finish().expect("编码"),
            vec![0xE6, 0xF6, 0xF8, 0x90, 0x12, 0x34, 0xE0, 0xF0, 0xA3]
        );
    }
}
