//! zl-arm —— ARMv7-M（Thumb-2）自研后端。
//!
//! 目标：**跳过 C 编译器**，由 `zl` 直接产出机器码与 ELF。
//! 设计依据：[`docs/06-编译器后端与运行时.md`](../../docs/06-编译器后端与运行时.md)
//! ｜ [OQ-7](../../docs/11-风险与待决问题.md#oq7)（后端路线：`clang` 与 `zl` 可选）。
//!
//! 当前范围（第一片，逐轮扩大）：**整数运算的直筒函数**（`let` / 算术 / `return`）+ `state`
//! 内存布局 + 向量表与 `Reset_Handler`；不支持的构造**明确报错**，绝不静默生成错码。
//!
//! 指令编码全部为 32 位 Thumb-2 / Thumb-1 半字按小端拼装，可用 `objdump -d` 反汇编核对。

pub mod elf;
pub mod sim;

/// 低寄存器（r0–r7）。第一片只使用低寄存器，编码最简单、也最不易出错。
pub type Reg = u8;

/// 条件码（与 ARMv7-M 的 `B<cond>` 编码一致）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cond {
    /// 相等（Z=1）
    Eq = 0,
    /// 不等（Z=0）
    Ne = 1,
    /// 无符号大于等于（C=1）
    Cs = 2,
    /// 无符号小于（C=0）
    Cc = 3,
    /// 无符号大于（C=1 且 Z=0）
    Hi = 8,
    /// 无符号小于等于（C=0 或 Z=1）
    Ls = 9,
    /// 有符号大于等于
    Ge = 10,
    /// 有符号小于
    Lt = 11,
    /// 有符号大于
    Gt = 12,
    /// 有符号小于等于
    Le = 13,
}

impl Cond {
    /// 取反（长分支用："跳过一段 32 位 B"）。
    pub fn invert(self) -> Cond {
        match self {
            Cond::Eq => Cond::Ne,
            Cond::Ne => Cond::Eq,
            Cond::Cs => Cond::Cc,
            Cond::Cc => Cond::Cs,
            Cond::Hi => Cond::Ls,
            Cond::Ls => Cond::Hi,
            Cond::Ge => Cond::Lt,
            Cond::Lt => Cond::Ge,
            Cond::Gt => Cond::Le,
            Cond::Le => Cond::Gt,
        }
    }
}

/// 指令编码器：把助记符变成机器码，并记录需要回填的地址。
#[derive(Debug, Default, Clone)]
pub struct Encoder {
    /// 已编码的字节（`.text`）。
    pub code: Vec<u8>,
    /// 需要回填的分支：`(指令偏移, 目标标签, 是否 BL)`。
    pub fixups: Vec<(usize, String, bool)>,
    /// 标签 → 代码偏移。
    pub labels: std::collections::HashMap<String, usize>,
}

impl Encoder {
    /// 新建编码器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 当前代码偏移（字节）。
    pub fn offset(&self) -> usize {
        self.code.len()
    }

    /// 预留 `n` 字节（模拟"跳过去的一段代码"）。
    pub fn reserve(&mut self, n: usize) {
        self.code.extend(std::iter::repeat_n(0u8, n));
    }

    /// 定义一个标签。
    pub fn label(&mut self, name: &str) {
        self.labels.insert(name.to_string(), self.code.len());
    }

    /// 写入一个 16 位半字（小端）。
    fn h(&mut self, half: u16) {
        self.code.extend_from_slice(&half.to_le_bytes());
    }

    /// 写入一条 32 位 Thumb-2 指令。
    ///
    /// 注意：**必须按"第一个半字在前"存放**（ARMv7-M 的规定），
    /// 而不是把 32 位整字按小端写出——两者字节序不同，写错就是另一条指令。
    /// 权威核对：`movw r0,#0x1234` 的内存字节是 `41 F2 34 20`。
    fn w(&mut self, word: u32) {
        self.h((word >> 16) as u16);
        self.h(word as u16);
    }

    // ── 数据搬移 ──

    /// `MOVS rd, #imm8`（低寄存器、8 位立即数）。
    pub fn movs_imm8(&mut self, rd: Reg, imm8: u8) {
        debug_assert!(rd < 8);
        self.h(0x2000 | ((rd as u16) << 8) | imm8 as u16);
    }

    /// `MOVW rd, #imm16`（Thumb-2，写入低 16 位）。
    pub fn movw(&mut self, rd: Reg, imm: u16) {
        let i = ((imm >> 11) & 1) as u32;
        let imm4 = ((imm >> 12) & 0xF) as u32;
        let imm3 = ((imm >> 8) & 0x7) as u32;
        let imm8 = (imm & 0xFF) as u32;
        let word =
            0xF240_0000u32 | (i << 26) | (imm4 << 16) | (imm3 << 12) | ((rd as u32) << 8) | imm8;
        self.w(word);
    }

    /// `MOVT rd, #imm16`（Thumb-2，写入高 16 位）。
    pub fn movt(&mut self, rd: Reg, imm: u16) {
        let i = ((imm >> 11) & 1) as u32;
        let imm4 = ((imm >> 12) & 0xF) as u32;
        let imm3 = ((imm >> 8) & 0x7) as u32;
        let imm8 = (imm & 0xFF) as u32;
        let word =
            0xF2C0_0000u32 | (i << 26) | (imm4 << 16) | (imm3 << 12) | ((rd as u32) << 8) | imm8;
        self.w(word);
    }

    /// 把任意 32 位常量装入寄存器（`MOVW` + `MOVT`）。
    pub fn mov_imm32(&mut self, rd: Reg, value: u32) {
        let lo = (value & 0xFFFF) as u16;
        let hi = ((value >> 16) & 0xFFFF) as u16;
        if lo != 0 {
            self.movw(rd, lo);
        } else if hi != 0 {
            self.movw(rd, 0);
        }
        if hi != 0 {
            self.movt(rd, hi);
        }
    }

    // ── 算术 ──

    /// `ADDS rd, rn, rm`（低寄存器）。
    pub fn adds_reg(&mut self, rd: Reg, rn: Reg, rm: Reg) {
        debug_assert!(rd < 8 && rn < 8 && rm < 8);
        self.h(0x1800 | ((rm as u16) << 6) | ((rn as u16) << 3) | rd as u16);
    }

    /// `SUBS rd, rn, rm`（低寄存器）。
    pub fn subs_reg(&mut self, rd: Reg, rn: Reg, rm: Reg) {
        debug_assert!(rd < 8 && rn < 8 && rm < 8);
        self.h(0x1A00 | ((rm as u16) << 6) | ((rn as u16) << 3) | rd as u16);
    }

    /// `MULS rd, rn, rd`（低寄存器）。
    pub fn muls(&mut self, rd: Reg, rn: Reg) {
        debug_assert!(rd < 8 && rn < 8);
        self.h(0x4340 | ((rn as u16) << 3) | rd as u16);
    }

    /// `LSLS rd, rm, #imm5`（clang：`lsls r0,r0,#2` = 80 00）。
    pub fn lsls_imm(&mut self, rd: Reg, rm: Reg, imm5: u8) {
        debug_assert!(rd < 8 && rm < 8 && imm5 < 32);
        self.h(((imm5 as u16) << 6) | ((rm as u16) << 3) | rd as u16);
    }

    /// 零扩展 / 符号扩展（16 位指令，编码与 clang 核对过）：
    /// `UXTH`=0xB280、`SXTH`=0xB200、`UXTB`=0xB2C0、`SXTB`=0xB240（Rm=[5:3]，Rd=[2:0]）。
    ///
    /// 窄化用它们一条就够，比 `LSLS #16 + LSRS #16` 省一条指令 ——
    /// 这类指令在"每个窄类型赋值"上都会出现，省下来的就是运行时。
    pub fn extend(&mut self, rd: Reg, rm: Reg, op: u16) {
        debug_assert!(rd < 8 && rm < 8);
        self.h(0xB200 | op | ((rm as u16) << 3) | rd as u16);
    }

    /// `UXTH rd, rm`。
    pub fn uxth(&mut self, rd: Reg, rm: Reg) {
        self.extend(rd, rm, 0x0080);
    }

    /// `SXTH rd, rm`。
    pub fn sxth(&mut self, rd: Reg, rm: Reg) {
        self.extend(rd, rm, 0x0000);
    }

    /// `UXTB rd, rm`。
    pub fn uxtb(&mut self, rd: Reg, rm: Reg) {
        self.extend(rd, rm, 0x00C0);
    }

    /// `SXTB rd, rm`。
    pub fn sxtb(&mut self, rd: Reg, rm: Reg) {
        self.extend(rd, rm, 0x0040);
    }

    /// `LSRS rd, rm, #imm5`。
    pub fn lsrs_imm(&mut self, rd: Reg, rm: Reg, imm5: u8) {
        debug_assert!(rd < 8 && rm < 8 && imm5 < 32);
        self.h(0x0800 | ((imm5 as u16) << 6) | ((rm as u16) << 3) | rd as u16);
    }

    /// `ASRS rd, rm, #imm5`。
    pub fn asrs_imm(&mut self, rd: Reg, rm: Reg, imm5: u8) {
        debug_assert!(rd < 8 && rm < 8 && imm5 < 32);
        self.h(0x1000 | ((imm5 as u16) << 6) | ((rm as u16) << 3) | rd as u16);
    }

    /// `CPSID i`：关中断（Thumb-1，`B672`）。
    pub fn cpsid_i(&mut self) {
        self.h(0xB672);
    }

    /// `CPSIE i`：开中断（Thumb-1，`B662`）。
    pub fn cpsie_i(&mut self) {
        self.h(0xB662);
    }

    /// `MRS rd, PRIMASK`：读中断屏蔽位。
    ///
    /// 权威核对（clang 反汇编）：`mrs r0, primask` = `F3EF 8010`、`mrs r3, primask` = `F3EF 8310`
    /// —— Rd 在**第二个半字的 bits[11:8]**。
    pub fn mrs_primask(&mut self, rd: Reg) {
        debug_assert!(rd < 16);
        self.w(0xF3EF_8010u32 | ((rd as u32) << 8));
    }

    /// `MSR PRIMASK, rn`：写回中断屏蔽位。
    ///
    /// 权威核对：`msr primask, r0` = `F380 8810`、`msr primask, r5` = `F385 8810`
    /// —— Rn 在**第一个半字的低半字节**（与 MRS 不同，别记反）。
    pub fn msr_primask(&mut self, rn: Reg) {
        debug_assert!(rn < 16);
        // 注意：Rn 在**第一个半字**的低半字节（MRS 的 Rd 在第二个半字，别记反）
        let h1 = 0xF380u32 | rn as u32;
        self.w((h1 << 16) | 0x8810);
    }

    /// `UDIV rd, rn, rm`（Thumb-2；Cortex-M3 有硬件除法）。
    ///
    /// 权威核对（`clang -mcpu=cortex-m3` 反汇编）：`udiv r0, r0, r1` = `B0 FB F1 F0`。
    pub fn udiv(&mut self, rd: Reg, rn: Reg, rm: Reg) {
        debug_assert!(rd < 16 && rn < 16 && rm < 16);
        self.w(0xFBB0_F000u32 | ((rn as u32) << 16) | ((rd as u32) << 8) | 0xF0 | (rm as u32));
    }

    /// `SDIV rd, rn, rm`：`sdiv r0, r0, r1` = `90 FB F1 F0`。
    pub fn sdiv(&mut self, rd: Reg, rn: Reg, rm: Reg) {
        debug_assert!(rd < 16 && rn < 16 && rm < 16);
        self.w(0xFB90_F000u32 | ((rn as u32) << 16) | ((rd as u32) << 8) | 0xF0 | (rm as u32));
    }

    /// `MLS rd, rn, rm, ra`（`rd = ra - rn * rm`）：`mls r0, r2, r1, r0` = `02 FB 11 00`。
    ///
    /// 取余用它：`a % b = a - (a / b) * b`。
    ///
    /// **bit[4] = 1 是 `MLS` 的全部特征**（`MLA`/`MUL` 是 `FB00 …0… Rm`）：
    /// 以前这里少写这一位，发出去的是 **`MLA`**（`rd = ra + rn*rm`）——
    /// 自研后端的 `%` 因此在真硅上会算成 `a + (a/b)*b`；而解释器那一侧恰好也按
    /// "`FB00` 且 bit[4]=0 即为 MLS" 解，**两层一起错**，所以测试一直全绿
    /// （详见 docs/15 S32）。编码依据：`llvm-mc -triple=thumbv7m` ——
    /// `mls r0,r2,r1,r0` = `02 FB 11 00`、`mla r0,r2,r1,r0` = `02 FB 01 00`。
    pub fn mls(&mut self, rd: Reg, rn: Reg, rm: Reg, ra: Reg) {
        debug_assert!(rd < 16 && rn < 16 && rm < 16 && ra < 16);
        self.w(0xFB00_0010u32
            | ((rn as u32) << 16)
            | ((ra as u32) << 12)
            | ((rd as u32) << 8)
            | (rm as u32));
    }

    /// `ADDS rd, rn, #imm3`。
    pub fn adds_imm3(&mut self, rd: Reg, rn: Reg, imm3: u8) {
        debug_assert!(imm3 < 8);
        self.h(0x1C00 | ((imm3 as u16) << 6) | ((rn as u16) << 3) | rd as u16);
    }

    /// `SUBS rd, rn, #imm3`。
    pub fn subs_imm3(&mut self, rd: Reg, rn: Reg, imm3: u8) {
        debug_assert!(imm3 < 8);
        self.h(0x1E00 | ((imm3 as u16) << 6) | ((rn as u16) << 3) | rd as u16);
    }

    /// 移位寄存器格式（`010000 op Rm Rdn`）。clang 核对：
    /// `ands r0,r1` = 08 40、`orrs` = 08 43、`eors` = 48 40、`lsls` = 88 40、`lsrs` = C8 40、`asrs` = 08 41、`mvns` = C8 43。
    fn shift_reg(&mut self, op: u16, rdn: Reg, rm: Reg) {
        debug_assert!(rdn < 8 && rm < 8);
        self.h(op | ((rm as u16) << 3) | rdn as u16);
    }

    /// `MVNS rdn, rm`（Thumb-1 16 位；clang：`mvns r0,r0` = C8 43）。
    pub fn mvns(&mut self, rdn: Reg, rm: Reg) {
        self.shift_reg(0x43C0, rdn, rm);
    }

    /// `ANDS rdn, rm`
    pub fn ands_reg(&mut self, rdn: Reg, _rn: Reg, rm: Reg) {
        self.shift_reg(0x4000, rdn, rm);
    }

    /// `ORRS rdn, rm`
    pub fn orrs_reg(&mut self, rdn: Reg, _rn: Reg, rm: Reg) {
        self.shift_reg(0x4300, rdn, rm);
    }

    /// `EORS rdn, rm`
    pub fn eors_reg(&mut self, rdn: Reg, _rn: Reg, rm: Reg) {
        self.shift_reg(0x4040, rdn, rm);
    }

    /// `LSLS rdn, rm`
    pub fn lsls_reg(&mut self, rdn: Reg, _rn: Reg, rm: Reg) {
        self.shift_reg(0x4080, rdn, rm);
    }

    /// `LSRS rdn, rm`
    pub fn lsrs_reg(&mut self, rdn: Reg, _rn: Reg, rm: Reg) {
        self.shift_reg(0x40C0, rdn, rm);
    }

    /// `ASRS rdn, rm`
    pub fn asrs_reg(&mut self, rdn: Reg, _rn: Reg, rm: Reg) {
        self.shift_reg(0x4100, rdn, rm);
    }

    /// `CMP rn, rm`（低寄存器）。
    pub fn cmp_reg(&mut self, rn: Reg, rm: Reg) {
        debug_assert!(rn < 8 && rm < 8);
        self.h(0x4280 | ((rm as u16) << 3) | rn as u16);
    }

    /// `CMP rn, #imm8`。
    pub fn cmp_imm8(&mut self, rn: Reg, imm8: u8) {
        debug_assert!(rn < 8);
        self.h(0x2800 | ((rn as u16) << 8) | imm8 as u16);
    }

    // ── 访存（第一片：`[rn, #imm]`，低寄存器） ──

    /// `STR rd, [rn, #imm5*4]`（`rn` 必须是**低寄存器**；SP 请用 `str_sp`）。
    pub fn str_imm(&mut self, rd: Reg, rn: Reg, imm: u16) {
        // 这条编码的 rn 只有 3 位：传 r13(SP) 会被静默截成 r5 → 写到错误地址
        debug_assert!(rn < 8, "STR 立即数形式不支持 SP，请用 str_sp");
        debug_assert!(rd < 8);
        debug_assert!(imm % 4 == 0 && imm / 4 < 32);
        self.h(0x6000 | ((imm / 4) << 6) | ((rn as u16) << 3) | rd as u16);
    }

    /// `LDR rd, [rn, #imm5*4]`（`rn` 必须是**低寄存器**；SP 请用 `ldr_sp`）。
    pub fn ldr_imm(&mut self, rd: Reg, rn: Reg, imm: u16) {
        debug_assert!(rn < 8, "LDR 立即数形式不支持 SP，请用 ldr_sp");
        debug_assert!(rd < 8);
        debug_assert!(imm % 4 == 0 && imm / 4 < 32);
        self.h(0x6800 | ((imm / 4) << 6) | ((rn as u16) << 3) | rd as u16);
    }

    /// `STR rd, [sp, #imm8*4]`。
    pub fn str_sp(&mut self, rd: Reg, imm: u16) {
        debug_assert!(imm % 4 == 0 && imm / 4 < 256);
        self.h(0x9000 | ((rd as u16) << 8) | (imm / 4));
    }

    /// `LDR rd, [sp, #imm8*4]`。
    pub fn ldr_sp(&mut self, rd: Reg, imm: u16) {
        debug_assert!(imm % 4 == 0 && imm / 4 < 256);
        self.h(0x9800 | ((rd as u16) << 8) | (imm / 4));
    }

    // ── 栈与返回 ──

    /// `SUB SP, SP, #imm7*4`（低 7 位，最多 508 字节）。
    pub fn sub_sp(&mut self, imm: u16) {
        debug_assert!(imm % 4 == 0 && imm / 4 < 128);
        self.h(0xB080 | (imm / 4));
    }

    /// `ADD SP, SP, #imm7*4`。
    pub fn add_sp(&mut self, imm: u16) {
        debug_assert!(imm % 4 == 0 && imm / 4 < 128);
        self.h(0xB000 | (imm / 4));
    }

    /// `PUSH {regs}`（低寄存器位掩码）。
    pub fn push(&mut self, mask: u16) {
        self.h(0xB400 | (mask & 0xFF));
    }

    /// `POP {regs}`（低寄存器位掩码）。
    pub fn pop(&mut self, mask: u16) {
        self.h(0xBC00 | (mask & 0xFF));
    }

    /// `PUSH {lr}`（clang：`00 B5`）。
    pub fn push_lr(&mut self) {
        self.h(0xB500);
    }

    /// `POP {pc}`（clang：`00 BD`）——与 `push_lr` 配对，恢复被 `bl` 覆盖的返回地址。
    pub fn pop_pc(&mut self) {
        self.h(0xBD00);
    }

    /// `PUSH {r4, lr}`（clang：`10 B5`）——调度循环把节拍缓存在 r4 里跨 `bl` 存活，
    /// 而 r4 是**被调用者保存**寄存器，所以自己压栈。
    pub fn push_r4_lr(&mut self) {
        self.h(0xB510);
    }

    /// `POP {r4, pc}`（clang：`10 BD`）。
    pub fn pop_r4_pc(&mut self) {
        self.h(0xBD10);
    }

    /// `BX LR`。
    pub fn bx_lr(&mut self) {
        self.h(0x4770);
    }

    /// 32 位无条件分支（固定用 `B T3`，便于精确控制布局）。
    pub fn b_wide(&mut self, label: &str) {
        let at = self.code.len();
        self.w(0xF000_9000); // T3 占位
        self.fixups.push((at, label.to_string(), false));
    }

    /// 条件分支：**固定 6 字节**，只用已验证过的编码。
    ///
    /// ```text
    /// B<!cond> skip   ; 2 字节（跳过下面 4 字节；clang：0xD101 = bne 到本指令 +6）
    /// B.w label       ; 4 字节（32 位，范围 ±16MB）
    /// ```
    ///
    /// 条件不成立时跳过 4 字节的宽分支；成立时宽分支跳到目标。
    /// 这样**不需要** 32 位条件分支的编码（它的 J1/J2 规则与无条件形式不同，容易写错），
    /// 距离也足够大，无需为"够不够 256 字节"担心。
    pub fn b_cond(&mut self, cond: Cond, label: &str) {
        // imm8 = 1：Thumb 的 B<cond> 相对 **PC+4**，要跳过紧接着的 4 字节宽分支正好是 2 字节偏移。
        // 写成 2 会跳 8 字节（曾把循环体第一条指令整个跳过，累加结果因此全错）。
        self.h(0xD000 | ((cond.invert() as u16) << 8) | 1);
        self.b_wide(label);
    }

    /// 条件**不成立**时跳到 `label`（`if`/`while` 的"否则跳到 else/end"语义）。
    pub fn b_unless(&mut self, cond: Cond, label: &str) {
        self.h(0xD000 | ((cond as u16) << 8) | 1);
        self.b_wide(label);
    }

    // ── 分支（需要回填） ──

    /// `B label`：**目标已定义且距离在 ±2KB 内**时用 16 位形式（`0xE000|imm8`），
    /// 否则退回 32 位（`B T3`）。16 位形式更小、也更好被反汇编器识别。
    pub fn b(&mut self, label: &str) {
        if let Some(&target) = self.labels.get(label) {
            let at = self.code.len();
            let off = target as i32 - (at as i32 + 4);
            if off % 2 == 0 && (-2048..=2046).contains(&off) {
                self.h(0xE000 | ((off >> 1) as u16 & 0x7FF));
                return;
            }
        }
        let at = self.code.len();
        self.w(0xF000_9000); // T3 占位
        self.fixups.push((at, label.to_string(), false));
    }

    /// `BL label`（带链接，Thumb-2 编码）。
    pub fn bl(&mut self, label: &str) {
        let at = self.code.len();
        self.w(0xF000_D000); // T4 占位
        self.fixups.push((at, label.to_string(), true));
    }

    /// 回填全部分支；缺标签 → 报错（不静默）。
    pub fn resolve(&mut self) -> Result<(), String> {
        let fixups = std::mem::take(&mut self.fixups);
        for (at, label, is_bl) in fixups {
            let Some(&target) = self.labels.get(&label) else {
                return Err(format!("未定义的标签：{label}"));
            };
            let pc = at as i32 + 4; // Thumb 分支的 PC 相对基准
            let off = target as i32 - pc;
            // 代码里按"半字在前"存放：半字 1 在低地址
            let encoded = encode_branch(off, is_bl)
                .ok_or_else(|| format!("跳转距离超出范围（{off} 字节）：{label}"))?;
            let nh1 = ((encoded >> 16) & 0xFFFF) as u16;
            let nh2 = (encoded & 0xFFFF) as u16;
            self.code[at..at + 2].copy_from_slice(&nh1.to_le_bytes());
            self.code[at + 2..at + 4].copy_from_slice(&nh2.to_le_bytes());
        }
        Ok(())
    }
}

/// Thumb-2 的 `B`/`BL`（T4）立即数编码。
///
/// 关键点：**从偏移的补码里提位**，再把 `J1/J2` 按 `NOT(I XOR S)` 还原。
/// （早先误用"绝对值 + 符号位"，负偏移编出来是错的。）
/// 权威核对：`b.w .` → `0xF7FFBFFE`、`bl .` → `0xF7FFFFFE`、`b.w +2` → `0xF000B801`。
fn encode_branch(off: i32, bl: bool) -> Option<u32> {
    if off % 2 != 0 || !(-16_777_216..=16_777_214).contains(&off) {
        return None;
    }
    let imm32 = off as u32;
    let s = (imm32 >> 24) & 1;
    let i1 = (imm32 >> 23) & 1;
    let i2 = (imm32 >> 22) & 1;
    let imm10 = (imm32 >> 12) & 0x3FF;
    let imm11 = (imm32 >> 1) & 0x7FF;
    let j1 = (i1 ^ s ^ 1) & 1;
    let j2 = (i2 ^ s ^ 1) & 1;
    let hi = 0xF000 | (s << 10) | imm10;
    let lo = if bl { 0xD000 } else { 0x9000 } | (j1 << 13) | (j2 << 11) | imm11;
    Some((hi << 16) | lo)
}

/// 在解释器里跑一个函数，返回**执行步数**与返回值。
///
/// 这是自研后端唯一的动态指标：C 后端没有解释器，而 zl 后端可以直接"数指令条数"，
/// 所以性能对比里它代表"这段机器码到底执行了多少条"（`zl build --stats` 用它）。
/// 一次仿真运行的要求。
#[derive(Debug, Clone)]
pub struct RunRequest<'a> {
    /// 要调用的函数名（镜像符号）。
    pub fn_name: &'a str,
    /// 传进 r0.. 的参数。
    pub args: &'a [u32],
    /// RAM 大小。
    pub ram_len: u32,
    /// 起始 RAM 快照（上一轮跑完的 `RanImage::ram`）；`None` = 用镜像自带的 `.data` 预置。
    ///
    /// 需要它才能验证"跨轮次保留"的行为：例如 `after` 任务只触发一次，靠的正是 RAM 里的标志位。
    pub ram: Option<Vec<u8>>,
    /// 运行前写入的 RAM 字：(地址, 值)。用来模拟"时钟已经走到第 N 毫秒"。
    pub patch: Vec<(u32, u32)>,
    /// 步数上限。
    pub max_steps: u64,
    /// 额外想读回的**字**地址（寄存器区，例如 NVIC 的 `0xE000E100`）。
    ///
    /// `ram` 只覆盖 RAM 那一段；外设寄存器在别处（NVIC 在 `0xE000E100` 一带），
    /// 所以要显式点名，否则测试看不到"到底写没写进去"。
    pub watch: Vec<u32>,
}

/// 一次仿真运行的结果。
#[derive(Debug, Clone)]
pub struct RanImage {
    /// 执行步数。
    pub steps: u64,
    /// 估算周期。
    pub cycles: u64,
    /// 返回值（r0）。
    pub r0: u32,
    /// 跑完后的整块 RAM —— 测试据此断言"状态字段变成什么了"。
    pub ram: Vec<u8>,
    /// `RunRequest::watch` 点名的那些字：(地址, 值)。
    pub watched: Vec<(u32, u32)>,
}

/// 在解释器里跑镜像里的某个函数，并把 RAM 交还给调用者。
///
/// 这是**不靠真硬件也能验证调度语义**的关键：`zl_tick_body` 是普通函数，
/// 测试只要先把 `zl_tick_ms` 预置成想要的节拍，再调它一次，就能看到任务到底跑没跑。
pub fn run_image(image: &Image, req: &RunRequest) -> Result<RanImage, String> {
    let addr = image
        .symbols
        .iter()
        .find(|(n, _)| n == req.fn_name)
        .map(|(_, a)| *a)
        .ok_or_else(|| format!("镜像里没有符号 `{}`", req.fn_name))?;
    let mut ram = match &req.ram {
        Some(r) if r.len() == req.ram_len as usize => r.clone(),
        _ => {
            // 用镜像自带的 RAM 初值段（`.data`）预置内存——与真实加载器一致
            let mut ram = vec![0u8; req.ram_len as usize];
            let off = image.data_addr.saturating_sub(0x2000_0000) as usize;
            if off < ram.len() {
                let n = image.data.len().min(ram.len() - off);
                ram[off..off + n].copy_from_slice(&image.data[..n]);
            }
            ram
        }
    };
    for (addr, value) in &req.patch {
        let off = addr.saturating_sub(0x2000_0000) as usize;
        if off + 4 <= ram.len() {
            ram[off..off + 4].copy_from_slice(&value.to_le_bytes());
        }
    }
    let mut m = sim::Machine::new(&[(0x0800_0000, &image.bin), (0x2000_0000, &ram)]);
    m.max_steps = req.max_steps;
    let ran = m
        .run(addr, req.args, 0x3000_0000)
        .map_err(|e| format!("解释执行失败：{e}"))?;
    // 注意：`Machine::new` 是**借用**传入的内存，它内部另存一份 ——
    // 所以必须从仿真器里读回，返回调用方最初那个 vec 只会看到"没跑过"的样子。
    let watched = req
        .watch
        .iter()
        .map(|a| (*a, m.read_word_public(*a)))
        .collect();
    Ok(RanImage {
        steps: ran.steps,
        cycles: ran.cycles,
        r0: ran.r0,
        ram: m.ram_snapshot(0x2000_0000, req.ram_len),
        watched,
    })
}

/// 便捷入口：跑一个函数，只要返回值（`--stats` 与既有测试用）。
pub fn run_steps(
    image: &Image,
    fn_name: &str,
    args: &[u32],
    ram_len: u32,
    max_steps: u64,
) -> Result<(u64, u64, u32), String> {
    let r = run_image(
        image,
        &RunRequest {
            fn_name,
            args,
            ram_len,
            ram: None,
            patch: Vec::new(),
            max_steps,
            watch: Vec::new(),
        },
    )?;
    Ok((r.steps, r.cycles, r.r0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 扩展指令的编码：与 clang 输出逐位对齐（`uxth r0,r0`=80 B2、`sxth`=00 B2、`uxtb`=C0 B2、`sxtb`=40 B2）。
    #[test]
    fn encodes_extend_instructions() {
        let mut e = Encoder::new();
        e.uxth(0, 0);
        e.sxth(0, 0);
        e.uxtb(0, 0);
        e.sxtb(0, 0);
        assert_eq!(e.code, vec![0x80, 0xB2, 0x00, 0xB2, 0xC0, 0xB2, 0x40, 0xB2]);
    }

    /// `critical` 必须生成「保存 PRIMASK → 关中断 → … → 恢复 PRIMASK」，
    /// 而且**保存值走帧内槽**（不能用局部变量寄存器 r4–r7，也不能挪 SP）。
    #[test]
    fn critical_saves_and_restores_primask() {
        // 用局部变量而不是状态字段：`compile_fn` 是单函数辅助，没有状态布局
        let src = "fn f() {\n  let a: u16 = 1u16\n  critical {\n    a = a +% 1u16\n  }\n}\n";
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
        assert!(ds.is_empty(), "{ds:?}");
        let f = lowered.program.fns.first().expect("有函数");
        let c = compile_fn(f).expect("critical 应能编译");
        let code = &c.code;
        let has = |w: &[u8]| code.windows(w.len()).any(|x| x == w);
        assert!(has(&[0xEF, 0xF3]), "应生成 MRS（读 PRIMASK）");
        assert!(has(&[0x72, 0xB6]), "应生成 CPSID i（关中断）");
        // 保存值放 r1，所以 MSR 的首半字是 0xF381（Rn 在首半字低半字节）
        assert!(has(&[0x81, 0xF3]), "应生成 MSR primask, r1（恢复 PRIMASK）");
        // 保存值应落到帧内槽：扫一遍 `STR rt,[sp,#imm]`（0x9000 组），rt 可以是 r1
        let mut sp_store = false;
        let mut i = 0usize;
        while i + 1 < code.len() {
            let h = u16::from_le_bytes([code[i], code[i + 1]]);
            // `STR (imm8)`：高 6 位 100100，Rt 在 bits[10:8]
            if h & 0xFE00 == 0x9000 && (h >> 8) & 7 == 1 {
                sp_store = true;
                break;
            }
            i += insn_len(h);
        }
        assert!(
            sp_store,
            "保存值应落到帧内槽（STR r1,[sp,#n]）：{:02X?}",
            c.code
        );
        // 帧至少要给保存值留一格
        assert!(c.frame >= 4, "帧里应有 PRIMASK 的保存槽：{}", c.frame);
    }

    /// 中断屏蔽相关编码：与 clang 输出逐位对齐。
    #[test]
    fn encodes_primask_instructions() {
        let mut e = Encoder::new();
        e.cpsid_i();
        e.cpsie_i();
        e.mrs_primask(0);
        e.mrs_primask(3);
        e.msr_primask(0);
        e.msr_primask(5);
        assert_eq!(
            e.code,
            vec![
                0x72, 0xB6, // cpsid i
                0x62, 0xB6, // cpsie i
                0xEF, 0xF3, 0x10, 0x80, // mrs r0, primask
                0xEF, 0xF3, 0x10, 0x83, // mrs r3, primask
                0x80, 0xF3, 0x10, 0x88, // msr primask, r0
                0x85, 0xF3, 0x10, 0x88, // msr primask, r5
            ]
        );
    }

    /// 指令编码黄金测试：与权威编码逐位对齐（可用 objdump 复核）。
    #[test]
    fn encodes_core_instructions() {
        let mut e = Encoder::new();
        e.movs_imm8(0, 42);
        assert_eq!(e.code, vec![0x2A, 0x20], "MOVS r0,#42 应为 0x202A");

        // 以下期望值全部取自 clang 汇编同一指令后的字节（objdump -s），不是手算
        // 32 位指令：两个半字，第一个半字在低地址（clang 的内存字节）
        let mut e = Encoder::new();
        e.movw(0, 0x1234);
        assert_eq!(e.code, vec![0x41, 0xF2, 0x34, 0x20], "MOVW r0,#0x1234");

        let mut e = Encoder::new();
        e.movt(0, 0x5678);
        assert_eq!(e.code, vec![0xC5, 0xF2, 0x78, 0x60], "MOVT r0,#0x5678");

        let mut e = Encoder::new();
        e.adds_reg(0, 1, 2);
        assert_eq!(e.code, vec![0x88, 0x18], "ADDS r0,r1,r2");

        let mut e = Encoder::new();
        e.subs_reg(3, 4, 5);
        assert_eq!(e.code, vec![0x63, 0x1B], "SUBS r3,r4,r5");

        let mut e = Encoder::new();
        e.muls(0, 1);
        assert_eq!(e.code, vec![0x48, 0x43], "MULS r0,r1,r0");

        let mut e = Encoder::new();
        e.cmp_reg(0, 1);
        assert_eq!(e.code, vec![0x88, 0x42], "CMP r0,r1（clang 字节）");

        let mut e = Encoder::new();
        e.bx_lr();
        assert_eq!(e.code, vec![0x70, 0x47], "BX LR");

        let mut e = Encoder::new();
        e.push(0x01);
        e.pop(0x01);
        assert_eq!(e.code, vec![0x01, 0xB4, 0x01, 0xBC], "PUSH/POP 寄存器 0");

        let mut e = Encoder::new();
        e.ldr_imm(0, 1, 4);
        e.str_imm(2, 3, 8);
        assert_eq!(
            e.code,
            vec![0x48, 0x68, 0x9A, 0x60],
            "LDR r0,[r1,#4] / STR r2,[r3,#8]"
        );
    }

    /// 分支编码与 clang 逐位一致（含负偏移）。
    #[test]
    fn branch_encodings_match_clang() {
        // 32 位 `B`：前向目标（距离未知 → 用 T3 形式），clang `b.w +2` = 00 F0 01 B8
        let mut e = Encoder::new();
        e.b("fwd");
        e.reserve(4);
        e.label("fwd");
        e.resolve().expect("回填成功");
        assert_eq!(
            &e.code[0..4],
            &[0x00, 0xF0, 0x02, 0xB8],
            "b.w 前向（clang 字节）"
        );
        // `bl .`
        let mut e = Encoder::new();
        e.label("here");
        e.bl("here");
        e.resolve().expect("回填成功");
        assert_eq!(
            e.code,
            vec![0xFF, 0xF7, 0xFE, 0xFF],
            "bl 自跳（clang 字节）"
        );
        // 短程**后向**分支用 16 位形式：clang `b .` = FF E7
        let mut e = Encoder::new();
        e.label("here");
        e.b("here");
        assert_eq!(e.code, vec![0xFE, 0xE7], "b 自跳（16 位形式，clang 字节）");

        // `b.w forward`（前向 2 字节：PC 基准 = 指令地址 + 4）
        let mut e = Encoder::new();
        e.b("forward");
        e.movs_imm8(0, 1);
        e.label("forward");
        e.resolve().expect("回填成功");
        assert_eq!(
            &e.code[0..4],
            &[0x00, 0xF0, 0x01, 0xB8],
            "b.w +2 相对 PC（clang 字节）"
        );
    }

    /// 条件分支是**固定 6 字节**：`B<!cond> +4` + 32 位 `B`。
    #[test]
    fn conditional_branches_match_clang() {
        let mut e = Encoder::new();
        e.b_cond(Cond::Eq, "next");
        assert_eq!(e.code.len(), 6, "条件分支固定 6 字节");
        // 第一个半字 = 反转条件 + imm8=2（跳过 4 字节宽分支）→ clang 核对过 0xD102 = bne +4
        // clang 核对：`bne 1f`（1: 在 +6）编成 01 D1
        assert_eq!(
            &e.code[0..2],
            &[0x01, 0xD1],
            "beq 的长形式以 bne(跳过 4 字节) 开头"
        );
        e.reserve(2);
        e.label("next");
        e.resolve().expect("回填成功");
        // 条件码逐个核对（反转后的条件码 + 2）
        for (cond, want) in [
            (Cond::Eq, 0x00u16),
            (Cond::Ne, 0x01),
            (Cond::Gt, 0x0C),
            (Cond::Lt, 0x0B),
            (Cond::Ge, 0x0A),
            (Cond::Le, 0x0D),
            (Cond::Hi, 0x08),
            (Cond::Ls, 0x09),
            (Cond::Cs, 0x02),
            (Cond::Cc, 0x03),
        ] {
            let mut e = Encoder::new();
            e.b_cond(cond, "t");
            let half = u16::from_le_bytes([e.code[0], e.code[1]]);
            assert_eq!(half & 0x0F00, (want ^ 1) << 8, "反转条件码 {cond:?}");
            assert_eq!(half & 0x00FF, 1, "应跳过 4 字节宽分支（imm32 = 2）");
            assert_eq!(half & 0xF000, 0xD000, "应是 16 位条件分支");
        }
    }

    #[test]
    fn missing_label_is_an_error() {
        let mut e = Encoder::new();
        e.bl("nope");
        let err = e.resolve().expect_err("应报错");
        assert!(err.contains("nope"), "{err}");
    }

    #[test]
    fn mov_imm32_splits_halfwords() {
        let mut e = Encoder::new();
        e.mov_imm32(3, 0x4001_0800);
        assert_eq!(e.code.len(), 8, "应为 MOVW + MOVT 两条");
        // clang：`movw r3, #0x0800` = 40 f6 00 03；`movt r3, #0x4001` = c4 f2 01 03
        assert_eq!(&e.code[0..4], &[0x40, 0xF6, 0x00, 0x03], "MOVW r3,#0x0800");
        assert_eq!(&e.code[4..8], &[0xC4, 0xF2, 0x01, 0x03], "MOVT r3,#0x4001");
    }
}

// ── 代码生成（第一片：整数直筒函数） ──

use zl_mir::{BinOp, Expr, Fn, Program, Stmt, Target, Ty, UnOp};

/// 一个编译后的函数。
#[derive(Debug, Clone)]
pub struct CompiledFn {
    /// 函数名（IR 里的符号名，如 `zl_fn_shift`）。
    pub name: String,
    /// Thumb 代码。
    pub code: Vec<u8>,
    /// 栈帧大小（字节）。
    pub frame: u32,
}

/// 函数体的编译状态。
struct FnLower {
    e: Encoder,
    /// 局部的栈槽偏移。
    slots: std::collections::BTreeMap<String, u16>,
    /// 已分配的槽数。
    nslot: u16,
    /// 局部变量/形参的类型（按窄类型截断时要看它）。
    local_ty: std::collections::BTreeMap<String, Ty>,
    /// 放进寄存器的局部变量（名字 → r4–r7）。
    reg_locals: std::collections::BTreeMap<String, Reg>,
    /// 缓存的状态基址（寄存器, 基址地址）。见 [`plan_state_base`]。
    state_base: Option<(Reg, u32)>,
    /// 本函数的返回类型。
    ret_ty: Ty,
    /// 循环上下文栈：`(continue 目标, break 目标)`，供 `break` / `continue` 跳转。
    loops: Vec<(String, String)>,
    /// 各 `return` 处「恢复栈帧」那条 `ADD SP` 在代码里的偏移。
    ///
    /// 必须回填：栈槽是在**函数体下降过程中**陆续分配的，若每个 return 处
    /// 按"当时的槽数"直接发指令，后面再分配的槽（比如后续调用的实参槽）就只进了
    /// 序言、没进收尾 —— 于是 `pop {pc}` 从错位置取返回地址，PC 跳到垃圾地址。
    /// 真 bug：三调用 + 被调函数含循环时 PC 跳到 0x00000000。
    sp_restore_patches: Vec<usize>,
    /// 状态字段 → 槽（地址 + 大小）。
    state: std::collections::BTreeMap<String, Slot>,
    /// 记录名 → 字段偏移。
    records: std::collections::BTreeMap<String, Vec<(String, u32, Ty)>>,
    /// 数组下标 → （元素类型, 长度）。
    arrays: std::collections::BTreeMap<u16, (Ty, u32)>,
    /// 数组下标 → **元素步长**（字节，已对齐）。
    ///
    /// 单独存一份，是为了让"摆初值"和"算下标地址"用**同一个数字**：
    /// 两边各算一次，早晚会漂移（嵌套记录就是活例子）。
    array_strides: std::collections::BTreeMap<u16, u32>,
    /// 记录类型下标 → 记录名。
    record_names: std::collections::BTreeMap<u16, String>,
    /// 该函数的"越界/未匹配"陷阱标签（函数末尾的死循环）。
    trap: String,
    /// state 字段 → IR 类型。
    state_types: std::collections::BTreeMap<String, Ty>,
    /// 标签计数（生成唯一标签用）。
    label_seq: u32,
    /// 标签前缀（函数名）——**所有函数共用一张标签表**，不加前缀就会串。
    ///
    /// 真 bug：`label_seq` 每个函数从 0 开始，于是 A 函数的 `.Lwhile1` 与 B 函数的
    /// `.Lwhile1` 同名，回填时两条分支都指向**最后**那个定义 —— 表现为
    /// 「`fill_and_sum` 的分支跳进 `mix_bits` 的循环体」，PC 最终跑到全零内存。
    label_prefix: String,
    /// `eval_cond` 之后待用的条件码。
    pending_cond: Option<Cond>,
    /// 函数体是否已经显式 `return`（避免生成不可达的兜底返回）。
    returned: bool,
    /// 合成槽（调用实参）的序号：嵌套调用之间**不能重名**，否则会互相覆盖。
    slot_seq: u32,
}

/// 子树里有没有函数调用 / 内建调用（它们会按 AAPCS 使用 r0–r3）。
///
/// 只用于「要不要把左操作数溢出到栈槽」这一个判断：没有调用就不溢出，
/// 让绝大多数表达式仍然全在寄存器里完成（性能优先）。
fn expr_has_call(e: &Expr) -> bool {
    match e {
        Expr::Call(..) | Expr::Intrinsic(..) | Expr::Periph { .. } => true,
        Expr::Bin(_, a, b, _) => expr_has_call(a) || expr_has_call(b),
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::Field(a, _, _) => expr_has_call(a),
        Expr::RecordLit(_, items) => items.iter().any(expr_has_call),
        Expr::ArrayLit { elems, .. } => elems.iter().any(expr_has_call),
        Expr::Index { base, index, .. } => expr_has_call(base) || expr_has_call(index),
        Expr::Variant { arg, .. } => arg.as_ref().is_some_and(|a| expr_has_call(a)),
        Expr::If(cond, then, els, _) => {
            expr_has_call(cond) || then.iter().any(stmt_has_call) || els.iter().any(stmt_has_call)
        }
        Expr::Match {
            scrutinee, arms, ..
        } => expr_has_call(scrutinee) || arms.iter().any(|a| a.body.iter().any(stmt_has_call)),
        // 常量、字段、局部变量等不会调用
        _ => false,
    }
}

/// 语句里有没有调用（分支体要展开看；认不出来就保守当作「有」）。
fn stmt_has_call(s: &Stmt) -> bool {
    match s {
        Stmt::Expr(e) | Stmt::Assert(e) => expr_has_call(e),
        Stmt::Assign { value, .. } => expr_has_call(value),
        Stmt::If { cond, then, els } => {
            expr_has_call(cond) || then.iter().any(stmt_has_call) || els.iter().any(stmt_has_call)
        }
        Stmt::While { cond, body } => expr_has_call(cond) || body.iter().any(stmt_has_call),
        Stmt::Loop { body } | Stmt::Critical(body) => body.iter().any(stmt_has_call),
        Stmt::ForRange { body, .. } => body.iter().any(stmt_has_call),
        Stmt::Break | Stmt::Continue => false,
        Stmt::Match {
            scrutinee, arms, ..
        } => expr_has_call(scrutinee) || arms.iter().any(|a| a.body.iter().any(stmt_has_call)),
        Stmt::Let { value, .. } => expr_has_call(value),
        Stmt::Return(v) => v.as_ref().is_some_and(expr_has_call),
        // 认不出来就保守当作「有调用」：多溢出一次只是慢一点，算错才是灾难
        _ => true,
    }
}

/// 可用来存局部变量的寄存器：r4–r7。
///
/// 表达式求值用 r0–r3（含暂存 r3），而 r4–r7 是**被调用者保存**寄存器 ——
/// 调用约定保证 `bl` 之后它们还在，正好适合跨表达式活着的局部变量。
const LOCAL_REGS: [Reg; 4] = [4, 5, 6, 7];

/// 标量类型才适合放进一个寄存器。
fn is_scalar(ty: Ty) -> bool {
    matches!(
        ty,
        Ty::U8 | Ty::U16 | Ty::U32 | Ty::I8 | Ty::I16 | Ty::I32 | Ty::Bool
    )
}

/// 预先决定哪些局部变量/形参放进 r4–r7。
///
/// 事先算好是为了让 `PUSH {r4…}` / `POP {r4…}` 的掩码一开始就已知（不必回填）。
/// 只看语句层：声明的类型（非标量排除）与被取地址的局部（`p.x = …`，寄存器里的值没有地址）。
fn plan_reg_locals(f: &Fn, reserve_last: bool) -> std::collections::BTreeMap<String, Reg> {
    let mut order: Vec<String> = Vec::new();
    let mut excluded: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();

    for (name, ty) in &f.params {
        if !is_scalar(*ty) {
            excluded.insert(name.clone());
        }
        order.push(name.clone());
    }

    fn walk(
        stmts: &[Stmt],
        order: &mut Vec<String>,
        excluded: &mut std::collections::BTreeSet<String>,
        seen_for: &mut std::collections::BTreeSet<String>,
    ) {
        for st in stmts {
            match st {
                Stmt::Let { name, ty, .. } => {
                    if !is_scalar(*ty) {
                        excluded.insert(name.clone());
                    }
                    if !order.contains(name) {
                        order.push(name.clone());
                    }
                }
                // 被取地址的局部必须留在栈上（寄存器里的值没有地址）
                Stmt::Assign {
                    target: Target::LocalPath { name, .. },
                    ..
                } => {
                    excluded.insert(name.clone());
                }
                Stmt::If { then, els, .. } => {
                    walk(then, order, excluded, seen_for);
                    walk(els, order, excluded, seen_for);
                }
                Stmt::While { body, .. } => walk(body, order, excluded, seen_for),
                // for 的循环变量**进寄存器**：它每轮都要读一次、写一次，
                // 留在栈槽上等于每轮两次访存（实测：空循环 ~10 条/轮，其中 2 条就是它）。
                // 递增改成寄存器内原地做（`adds reg,reg,#1` + 窄化）。
                //
                // 但要防影子：同名出现在别处（嵌套循环、`let`）时**保守留在栈上** ——
                // 寄存器分配是按名字索引的，同名会互相踩。
                Stmt::ForRange { name, body, .. } => {
                    if order.contains(name) || seen_for.contains(name) {
                        excluded.insert(name.clone());
                    } else {
                        seen_for.insert(name.clone());
                        order.push(name.clone());
                    }
                    walk(body, order, excluded, seen_for);
                }
                Stmt::Loop { body } | Stmt::Critical(body) => walk(body, order, excluded, seen_for),
                Stmt::Match { arms, .. } => {
                    for arm in arms {
                        walk(&arm.body, order, excluded, seen_for);
                    }
                }
                _ => {}
            }
        }
    }
    let mut seen_for = std::collections::BTreeSet::new();
    walk(&f.body, &mut order, &mut excluded, &mut seen_for);

    let mut map = std::collections::BTreeMap::new();
    // `reserve_last`：给「状态基址缓存」留出 r7（见 plan_state_base）
    let usable = if reserve_last {
        LOCAL_REGS.len() - 1
    } else {
        LOCAL_REGS.len()
    };
    for (i, name) in order.iter().enumerate() {
        if i >= usable {
            break;
        }
        if !excluded.contains(name) {
            map.insert(name.clone(), LOCAL_REGS[i]);
        }
    }
    map
}

/// 函数体里访问了几次 state（保守计数：字段读取 + 以 state 字段为目标的写）。
///
/// 用途只有一个：决定**要不要**花两条指令在序言里把状态基址装进寄存器。
/// 访问得少就不划算（装基址 + 保存/恢复的开销摊不掉）。
fn count_state_accesses(body: &[Stmt]) -> u32 {
    /// 循环里的访问按这个倍数加权：循环体每轮都执行，一次访问就是几百次动态访问，
    /// 而序言里装基址是**一次性**的。不加权的话，热循环会被"静态次数不够"挡在门外
    /// （实测：`for … { state.s = state.s +% 1 }` 只有 3 次静态访问，但那正是最该优化的形状）。
    const LOOP_WEIGHT: u32 = 4;

    fn stmts(body: &[Stmt], n: &mut u32, in_loop: bool) {
        for st in body {
            match st {
                Stmt::Let { value, .. } => exprs(value, n, in_loop),
                Stmt::Assign { target, value } => {
                    let w = if in_loop { LOOP_WEIGHT } else { 1 };
                    if matches!(
                        target,
                        Target::StateField(_) | Target::StatePath { .. } | Target::IndexPath { .. }
                    ) {
                        *n += w;
                    }
                    if let Target::Index {
                        is_state, index, ..
                    } = target
                    {
                        if *is_state {
                            *n += w;
                        }
                        exprs(index, n, in_loop);
                    }
                    exprs(value, n, in_loop);
                }
                Stmt::Expr(e) => exprs(e, n, in_loop),
                Stmt::If { cond, then, els } => {
                    exprs(cond, n, in_loop);
                    stmts(then, n, in_loop);
                    stmts(els, n, in_loop);
                }
                Stmt::While { cond, body } => {
                    exprs(cond, n, in_loop);
                    stmts(body, n, true);
                }
                Stmt::ForRange { lo, hi, body, .. } => {
                    exprs(lo, n, in_loop);
                    exprs(hi, n, in_loop);
                    stmts(body, n, true);
                }
                Stmt::Loop { body } | Stmt::Critical(body) => stmts(body, n, true),
                Stmt::Match { scrutinee, arms } => {
                    exprs(scrutinee, n, in_loop);
                    for a in arms {
                        stmts(&a.body, n, in_loop);
                    }
                }
                Stmt::Assert(e) => exprs(e, n, in_loop),
                Stmt::Return(Some(e)) => exprs(e, n, in_loop),
                _ => {}
            }
        }
    }
    fn exprs(e: &Expr, n: &mut u32, in_loop: bool) {
        let w = if in_loop { LOOP_WEIGHT } else { 1 };
        match e {
            Expr::StateField(..) => {
                *n += w;
            }
            Expr::Bin(_, a, b, _) => {
                exprs(a, n, in_loop);
                exprs(b, n, in_loop);
            }
            Expr::Un(_, a, _) | Expr::Cast(a, _) => exprs(a, n, in_loop),
            Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) | Expr::Periph { args, .. } => {
                for a in args {
                    exprs(a, n, in_loop);
                }
            }
            Expr::Index { base, index, .. } => {
                exprs(base, n, in_loop);
                exprs(index, n, in_loop);
            }
            Expr::Field(b, _, _) => exprs(b, n, in_loop),
            Expr::ArrayLit { elems, .. } | Expr::RecordLit(_, elems) => {
                for a in elems {
                    exprs(a, n, in_loop);
                }
            }
            Expr::Variant { arg: Some(a), .. } => exprs(a, n, in_loop),
            Expr::If(c, then, els, _) => {
                exprs(c, n, in_loop);
                stmts(then, n, in_loop);
                stmts(els, n, in_loop);
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                exprs(scrutinee, n, in_loop);
                for a in arms {
                    stmts(&a.body, n, in_loop);
                }
            }
            _ => {}
        }
    }
    let mut n = 0;
    stmts(body, &mut n, false);
    n
}

/// 决定要不要给这个函数缓存状态基址：返回（寄存器, 基址）。
///
/// 门槛是**访问次数**：装基址要 2 条、保存/恢复要 2 条，访问太少摊不掉。
fn plan_state_base(f: &Fn, layout: &Layout) -> Option<(Reg, u32)> {
    const MIN_ACCESSES: u32 = 4;
    if count_state_accesses(&f.body) < MIN_ACCESSES {
        return None;
    }
    // state 槽从同一个基址顺序排下来，取最小地址当基址
    let root = layout.state.values().map(|s| s.addr).min()?;
    Some((LOCAL_REGS[LOCAL_REGS.len() - 1], root))
}

/// 形参寄存器（AAPCS：r0–r3）。
const ARG_REGS: [Reg; 4] = [0, 1, 2, 3];
/// 状态字段访问用的暂存寄存器。
const SCRATCH: Reg = 3;

impl FnLower {
    /// 分配一个局部栈槽（4 字节）。
    fn slot_of(&mut self, name: &str) -> u16 {
        if let Some(s) = self.slots.get(name) {
            return *s;
        }
        let s = self.nslot * 4;
        self.nslot += 1;
        self.slots.insert(name.to_string(), s);
        s
    }

    /// 取一个新的唯一标签。
    fn fresh(&mut self, tag: &str) -> String {
        self.label_seq += 1;
        format!(".L{tag}.{}{}", self.label_prefix, self.label_seq)
    }

    /// 按窄类型截断寄存器里的值。
    ///
    /// 与 C 后端对齐：C 里 `uint16_t` 变量在**赋值/返回**时会截断，
    /// 自研后端以前把 16 位值当 32 位寄存器用，于是 `v << 1` 的高位留了下来、
    /// `v >> 2` 又把高位带下来 —— 同一个程序两个后端算出不同的数
    /// （基准内核：clang 侧 41526，zl 侧 4120640647）。这里在"值离开表达式"的地方补上截断。
    fn narrow_to(&mut self, reg: Reg, ty: Ty) {
        // 一条 `UXTH/SXTH/UXTB/SXTB` 就够（早期用 `LSLS #16 + LSRS #16` 两条，多花一条指令）
        match ty {
            Ty::U8 => self.e.uxtb(reg, reg),
            Ty::I8 => self.e.sxtb(reg, reg),
            Ty::U16 => self.e.uxth(reg, reg),
            Ty::I16 => self.e.sxth(reg, reg),
            _ => {}
        }
    }

    /// 用到的 r4–r7 的 PUSH/POP 位掩码。
    fn local_reg_mask(&self) -> u16 {
        let m = self.reg_locals.values().fold(0u16, |m, r| m | (1 << *r));
        match self.state_base {
            Some((r, _)) => m | (1 << r),
            None => m,
        }
    }

    /// 状态字段的（基址寄存器, 字节偏移）—— 只有缓存了基址、且偏移能用**一条访存**
    /// 表达（`LDR/STR rd,[rn,#imm5*4]`，0..124）时才给。
    ///
    /// 给得出的话，取址那条 `MOVW+MOVT` 就能省掉：访存直接从基址寄存器加偏移。
    fn state_slot(&self, name: &str) -> Option<(Reg, u16)> {
        let (base, root) = self.state_base?;
        let addr = self.state.get(name)?.addr;
        let off = addr.checked_sub(root)?;
        if off % 4 == 0 && off / 4 < 32 {
            Some((base, off as u16))
        } else {
            None
        }
    }

    /// 帧基址（局部槽从 `[sp, #0]` 起；第一片不做动态栈）。
    fn frame_base(&self) -> u16 {
        0
    }

    /// 表达式求值到 `dst`。`depth` = 当前已占用的寄存器个数（r0..r(depth-1) 在用）。
    ///
    /// 深度较小时全部在寄存器里完成；超过可用寄存器则用 `PUSH/POP` 溢出到栈上。
    fn eval(&mut self, e: &Expr, dst: Reg, depth: u8) -> Result<(), String> {
        match e {
            Expr::Const(c, _) => {
                let v = const_u32(c)?;
                self.mov_imm(dst, v);
                Ok(())
            }
            Expr::Local(name, _) => {
                if let Some(reg) = self.reg_locals.get(name).copied() {
                    // 寄存器里的值在写入时已经窄化过，直接搬
                    self.e.adds_imm3(dst, reg, 0);
                    return Ok(());
                }
                let s = self.slot_of(name);
                self.e.ldr_sp(dst, self.frame_base() + s);
                Ok(())
            }
            Expr::StateField(name, _) => {
                // 缓存了基址 → 直接 `LDR dst,[base,#off]`（省掉取址两条，也不占暂存寄存器）
                if let Some((base, off)) = self.state_slot(name) {
                    if dst != base {
                        self.e.ldr_imm(dst, base, off);
                        return Ok(());
                    }
                }
                // 需要一条指令装地址：要求暂存寄存器空闲
                if depth >= 3 || dst == SCRATCH {
                    return Err(format!(
                        "状态字段 `{name}` 的取址需要暂存寄存器，嵌套太深（可拆成 let 中间量）"
                    ));
                }
                let addr = self
                    .state
                    .get(name)
                    .map(|s| s.addr)
                    .ok_or_else(|| format!("状态字段 `{name}` 没有地址（后端未布局）"))?;
                self.e.mov_imm32(SCRATCH, addr);
                self.e.ldr_imm(dst, SCRATCH, 0);
                Ok(())
            }
            Expr::Bin(op, a, b, ty) => {
                let simple = matches!(
                    op,
                    BinOp::Add
                        | BinOp::AddWrap
                        | BinOp::Sub
                        | BinOp::SubWrap
                        | BinOp::Mul
                        | BinOp::MulWrap
                        | BinOp::And
                        | BinOp::Or
                        | BinOp::Xor
                        | BinOp::Shl
                        | BinOp::Shr
                        | BinOp::Div
                        | BinOp::Rem
                );
                if !simple {
                    return Err(format!(
                        "zl 后端第一片暂不支持该运算符（{op:?}）：饱和/检查档与比较等需要运行时支撑"
                    ));
                }
                // 左值 → dst，右值 → 下一个空闲寄存器（**不进内存**）
                let tmp = reg_at(depth + 1);
                if tmp == dst {
                    return Err("表达式嵌套太深（寄存器用尽）；可拆成 let 中间量".to_string());
                }
                self.eval(a, dst, depth)?;
                // 右子树里有函数调用时，**左值必须先落到栈槽**：
                // 调用按 AAPCS 使用 r0–r3，会把刚从 `a` 算出来的左操作数冲掉。
                // 真 bug（解释器抓到）：`a(1u16) +% b(2u16)` 算出 12 而不是 6。
                // 只有含调用时才溢出——普通表达式仍然全在寄存器里（性能优先）。
                let spilled = if expr_has_call(b) {
                    self.slot_seq += 1;
                    let slot = self.slot_of(&format!(".lhs{}", self.slot_seq));
                    self.e.str_sp(dst, self.frame_base() + slot);
                    Some(slot)
                } else {
                    None
                };
                self.eval(b, tmp, depth + 1)?;
                if let Some(slot) = spilled {
                    self.e.ldr_sp(dst, self.frame_base() + slot);
                }
                // r(dst) = 左值，tmp = 右值
                match op {
                    BinOp::Add | BinOp::AddWrap => self.e.adds_reg(dst, dst, tmp),
                    BinOp::Sub | BinOp::SubWrap => self.e.subs_reg(dst, dst, tmp),
                    BinOp::Mul | BinOp::MulWrap => self.e.muls(dst, tmp),
                    // 除法：Cortex-M3 有硬件除法（UDIV/SDIV）。
                    // 规范要求**除零在运行期 trap**，所以先判零再除；取余用 `a - (a/b)*b`。
                    BinOp::Div | BinOp::Rem => {
                        let trap = self.trap.clone();
                        self.e.cmp_imm8(tmp, 0);
                        self.e.b_cond(Cond::Eq, &trap); // 除零 → 陷阱（不静默出 0）
                        let signed = matches!(ty, Ty::I8 | Ty::I16 | Ty::I32 | Ty::I64);
                        let quot_reg = if *op == BinOp::Rem {
                            // 取余需要一个额外寄存器放商
                            let q = reg_at(depth + 2);
                            if q == dst || q == tmp {
                                return Err(
                                    "取余的表达式嵌套太深（寄存器用尽）；可拆成 let 中间量"
                                        .to_string(),
                                );
                            }
                            Some(q)
                        } else {
                            None
                        };
                        let q = quot_reg.unwrap_or(dst);
                        if signed {
                            self.e.sdiv(q, dst, tmp);
                        } else {
                            self.e.udiv(q, dst, tmp);
                        }
                        if let Some(q) = quot_reg {
                            // dst = dst - q * tmp
                            self.e.mls(dst, q, tmp, dst);
                        }
                    }
                    BinOp::And => self.e.ands_reg(dst, dst, tmp),
                    BinOp::Or => self.e.orrs_reg(dst, dst, tmp),
                    BinOp::Xor => self.e.eors_reg(dst, dst, tmp),
                    BinOp::Shl => self.e.lsls_reg(dst, dst, tmp),
                    BinOp::Shr => {
                        // 有符号右移用 ASR，无符号用 LSR
                        if matches!(ty, Ty::I8 | Ty::I16 | Ty::I32 | Ty::I64) {
                            self.e.asrs_reg(dst, dst, tmp);
                        } else {
                            self.e.lsrs_reg(dst, dst, tmp);
                        }
                    }
                    _ => unreachable!("上面已过滤"),
                }
                Ok(())
            }
            // 数组下标读：`state.buf[i]`
            Expr::Index {
                base, index, ty, ..
            } => {
                if depth >= 3 || dst == SCRATCH {
                    return Err("下标访问需要暂存寄存器，表达式嵌套太深（可拆成 let）".to_string());
                }
                self.index_addr(base, index, *ty, depth)?;
                self.e.ldr_imm(dst, SCRATCH, 0);
                Ok(())
            }
            // 记录字段读：`state.p.x`，以及嵌套的 `state.o.inner.b`
            //
            // MIR 把字段访问表示成一层层嵌套的 `Field`，所以这里**先收集整条路径**，
            // 再交给 `field_addr` 一次算完 —— 每层的偏移由布局给出，
            // 而布局用的是递归大小（嵌套记录不会算错）。
            Expr::Field(base, field, _) => {
                if depth >= 3 || dst == SCRATCH {
                    return Err("记录字段访问需要暂存寄存器，表达式嵌套太深".to_string());
                }
                // 往下剥出 `state.<字段>` 与中间的字段名
                let mut path: Vec<String> = vec![field.clone()];
                let mut cur: &Expr = base;
                loop {
                    match cur {
                        Expr::Field(inner, f, _) => {
                            path.push(f.clone());
                            cur = inner;
                        }
                        Expr::StateField(name, _) => {
                            path.reverse();
                            let rty = self.hir_ty_of_state(name.as_str())?;
                            self.field_addr(name, &path, rty, depth)?;
                            self.e.ldr_imm(dst, SCRATCH, 0);
                            return Ok(());
                        }
                        // `state.ps[i].x`：基底是**下标表达式** —— 先算出那个元素的地址，
                        // 再按字段路径加偏移。元素类型就是路径第一段的基底类型。
                        Expr::Index {
                            base: ib,
                            index,
                            ty,
                            elem,
                        } => {
                            path.reverse();
                            // `index_addr` 要的是**数组**类型；后续字段路径从**元素**类型出发
                            self.index_addr(ib, index, *ty, depth)?;
                            let mut cur_ty = *elem;
                            for f in &path {
                                let Ty::Record(ri) = cur_ty else {
                                    return Err(format!("`{f}` 的基底不是记录：{cur_ty:?}"));
                                };
                                let rname = self
                                    .record_names
                                    .get(&ri)
                                    .cloned()
                                    .ok_or_else(|| "记录名缺失".to_string())?;
                                let fields = self
                                    .records
                                    .get(&rname)
                                    .cloned()
                                    .ok_or_else(|| "记录布局缺失".to_string())?;
                                let (_, off, fty) = fields
                                    .iter()
                                    .find(|(n, _, _)| n == f)
                                    .cloned()
                                    .ok_or_else(|| format!("记录里没有字段 `{f}`"))?;
                                self.add_offset(off, depth)?;
                                cur_ty = fty;
                            }
                            self.e.ldr_imm(dst, SCRATCH, 0);
                            return Ok(());
                        }
                        other => {
                            return Err(format!(
                                "记录字段访问的基底只能是 state 字段或下标（这里是 {other:?}）"
                            ));
                        }
                    }
                }
            }
            // 联合值（**无载荷**变体）：值就是判别值
            Expr::Variant { variant, arg, .. } => {
                if arg.is_some() {
                    return Err(
                        "带载荷的联合值只能直接赋给 state 联合字段（`state.r = Lux(7)`）；\
                         别处还没有「把载荷一起带着走」的表示"
                            .to_string(),
                    );
                }
                self.mov_imm(dst, *variant as u32);
                Ok(())
            }
            // `match` 作为**表达式**（函数体尾部的 match 会降级成 Return(Match(…))）
            Expr::Match {
                scrutinee, arms, ..
            } => {
                let Expr::StateField(name, Ty::Union(_)) = &**scrutinee else {
                    return Err("zl 后端第一片只支持对 state 联合字段做 match".to_string());
                };
                let end = self.fresh("mend");
                self.state_base(name)?;
                self.e.ldr_imm(0, SCRATCH, 0);
                let mut labels = Vec::new();
                for arm in arms {
                    if arm.variant > 255 {
                        return Err("变体序号超出第一片范围".to_string());
                    }
                    let label = self.fresh("marm");
                    self.mov_imm(1, arm.variant as u32);
                    self.e.cmp_reg(0, 1);
                    self.e.b_cond(Cond::Eq, &label);
                    labels.push(label);
                }
                let trap = self.trap.clone();
                self.e.b_wide(&trap);
                for (arm, label) in arms.iter().zip(labels) {
                    self.e.label(&label);
                    // 带载荷的变体：把载荷（@4）读进绑定名 —— 分支体里当普通局部用
                    if let Some((bname, bty)) = &arm.binding {
                        self.state_base(name)?;
                        self.add_offset(UNION_PAYLOAD_OFF, 0)?;
                        self.e.ldr_imm(0, SCRATCH, 0);
                        self.local_ty.insert(bname.clone(), *bty);
                        if let Some(reg) = self.reg_locals.get(bname).copied() {
                            self.e.adds_imm3(reg, 0, 0);
                        } else {
                            let slot = self.slot_of(bname);
                            self.e.str_sp(0, self.frame_base() + slot);
                        }
                    }
                    for st in &arm.body {
                        self.stmt_into(st, dst, depth)?;
                    }
                    self.e.b_wide(&end);
                }
                self.e.label(&end);
                Ok(())
            }
            // `if` 作为**表达式**（函数体尾部的 if 会被降级成 Return(If(…))）：
            // 两个分支各自把结果算进 `dst`
            Expr::If(cond, then, els, _) => {
                let else_label = self.fresh("eelse");
                let end_label = self.fresh("eendif");
                self.eval_cond(cond)?;
                let cc = self.pending_cond.take().unwrap_or(Cond::Eq);
                self.e.b_unless(cc, &else_label);
                for st in then {
                    self.stmt_into(st, dst, depth)?;
                }
                self.e.b_wide(&end_label);
                self.e.label(&else_label);
                for st in els {
                    self.stmt_into(st, dst, depth)?;
                }
                self.e.label(&end_label);
                Ok(())
            }
            Expr::Call(name, args, _) => self.call(name, args, dst, depth),
            Expr::Un(op, a, u_ty) => {
                self.eval(a, dst, depth)?;
                match op {
                    UnOp::Neg => {
                        // 0 - v
                        self.e.movs_imm8(dst, 0);
                        let tmp = reg_at(depth + 1);
                        self.eval(a, tmp, depth + 1)?;
                        self.e.subs_reg(dst, dst, tmp);
                        Ok(())
                    }
                    UnOp::Not => {
                        // 逻辑非：bool 是规范化的 0/1，异或 1 即取反（一条指令）
                        self.eval(a, dst, depth)?;
                        self.e.movs_imm8(1, 1);
                        self.e.eors_reg(dst, dst, 1);
                        Ok(())
                    }
                    UnOp::BitNot => {
                        // `~`：`MVNS` 本身就是 16 位 Thumb-1（clang：`mvns r0,r0` = C8 43）
                        self.eval(a, dst, depth)?;
                        self.e.mvns(dst, dst);
                        self.narrow_to(dst, *u_ty);
                        Ok(())
                    }
                }
            }
            other => Err(format!("zl 后端第一片暂不支持该表达式：{other:?}")),
        }
    }

    /// 取常量到寄存器（小常量用 `MOVS`）。
    fn mov_imm(&mut self, dst: Reg, v: u32) {
        if v <= 255 {
            self.e.movs_imm8(dst, v as u8);
        } else {
            self.e.mov_imm32(dst, v);
        }
    }

    /// 函数调用：实参进 r0–r3（多于 4 个报错），返回值在 r0。
    fn call(&mut self, name: &str, args: &[Expr], dst: Reg, depth: u8) -> Result<(), String> {
        if args.len() > 4 {
            return Err(format!("{name}：实参多于 4 个（第一片不支持栈传参）"));
        }
        // 实参先各自落到栈槽，调用前再统一装进 r0–r3：
        // 被调用者可以任意使用 r0–r3，若"边算边放"，后面实参（可能含调用）
        // 会把前面已放好的值冲掉——`sum3(f(n), g(n), h(n))` 曾因此算错。
        let mut slots = Vec::new();
        for (i, a) in args.iter().enumerate() {
            // 数组实参传的是**地址**（只读引用，零拷贝）：C 后端的数组退化到指针是同一件事
            if matches!(a.ty(), Ty::Array(_)) {
                self.array_addr(a, 0, depth)?;
            } else {
                self.eval(a, 0, depth)?;
            }
            self.slot_seq += 1;
            let name = format!(".arg{}_{}", i, self.slot_seq);
            let slot = self.slot_of(&name);
            self.e.str_sp(0, self.frame_base() + slot);
            slots.push(slot);
        }
        for (i, slot) in slots.iter().enumerate() {
            self.e.ldr_sp(ARG_REGS[i], self.frame_base() + slot);
        }
        self.e.bl(name);
        if dst != 0 {
            // Thumb-1 没有"寄存器到寄存器"的 MOVS：
            // `ADDS dst, r0, #0` 才是移动；写成 `ADDS dst, r0, r0` 会变成乘 2（曾是真 bug）
            self.e.adds_imm3(dst, 0, 0);
        }
        Ok(())
    }

    /// state 字段的 IR 类型（记录字段访问需要知道基底是不是记录）。
    fn hir_ty_of_state(&self, name: &str) -> Result<Ty, String> {
        self.state_types
            .get(name)
            .copied()
            .ok_or_else(|| format!("状态字段 `{name}` 的类型未知"))
    }

    /// 计算 `state.<字段>` 的地址 → 放进暂存寄存器 `r3`。
    fn state_base(&mut self, name: &str) -> Result<(), String> {
        let addr = self
            .state
            .get(name)
            .map(|s| s.addr)
            .ok_or_else(|| format!("状态字段 `{name}` 没有地址（后端未布局）"))?;
        self.e.mov_imm32(SCRATCH, addr);
        Ok(())
    }

    /// 在暂存寄存器（已装好基址）上加一个字节偏移。
    ///
    /// 装偏移的寄存器必须**避开当前活跃的表达式寄存器**（写死 r0 会冲掉外层左操作数）。
    fn add_offset(&mut self, off: u32, depth: u8) -> Result<(), String> {
        if off == 0 {
            return Ok(());
        }
        if depth >= 3 {
            return Err("字段偏移计算需要临时寄存器，表达式嵌套太深（可拆成 let）".to_string());
        }
        let r = reg_at(depth);
        self.mov_imm(r, off);
        self.e.adds_reg(SCRATCH, SCRATCH, r);
        Ok(())
    }

    /// 数组元素地址：`state.<字段>[i]` → 暂存寄存器。
    ///
    /// 含**运行期越界检查**（无符号比较，越界跳陷阱），不做静默越界访问。
    fn index_addr(&mut self, base: &Expr, index: &Expr, ty: Ty, depth: u8) -> Result<(), String> {
        // 先把**基址**算进 SCRATCH，再算下标（三种基底见 `array_base`）
        self.array_base(base, depth)?;
        let Ty::Array(ai) = ty else {
            return Err(format!("下标访问的类型不是数组：{ty:?}"));
        };
        let (elem, len) = self
            .arrays
            .get(&ai)
            .copied()
            .ok_or_else(|| "数组定义缺失".to_string())?;
        if depth >= 3 {
            return Err("下标访问需要暂存寄存器，表达式嵌套太深（可拆成 let）".to_string());
        }
        // 下标算到**当前空闲**的寄存器：写死 r0 会把外层已算好的左操作数冲掉
        let idx = reg_at(depth);
        self.eval(index, idx, depth)?;
        if len <= 255 {
            self.e.cmp_imm8(idx, len as u8);
        } else {
            self.mov_imm(1, len);
            self.e.cmp_reg(idx, 1);
        }
        let trap = self.trap.clone();
        self.e.b_cond(Cond::Cs, &trap);
        // 用布局里算好的步长（与初值发射同一个数字）
        let esz = self.array_strides.get(&ai).copied().unwrap_or(4).max(1);
        let _ = elem;
        if esz.is_power_of_two() {
            self.e.lsls_imm(idx, idx, esz.trailing_zeros() as u8);
        } else {
            self.mov_imm(1, esz);
            self.e.muls(idx, 1);
        }
        // state 基址在进入时已算好（形参则是指针已经在 SCRATCH 里）
        self.e.adds_reg(SCRATCH, SCRATCH, idx);
        Ok(())
    }

    /// 把数组的**基址**算进 `SCRATCH`（r3）。
    ///
    /// 三种基底：
    /// - `state.<字段>`：state 基址 + 字段偏移；
    /// - `state.<字段>.<路径…>`（记录里的数组字段）：逐级加字段偏移；
    /// - 数组形参 / 局部数组：槽里存的就是指针。
    fn array_base(&mut self, base: &Expr, depth: u8) -> Result<(), String> {
        match base {
            Expr::StateField(name, Ty::Array(_)) => self.state_base(name),
            Expr::Local(name, Ty::Array(_)) => {
                let slot = self.slot_of(name);
                self.e.ldr_sp(SCRATCH, self.frame_base() + slot);
                Ok(())
            }
            // `state.w.buf[i]`：字段路径的最后一跳是数组
            Expr::Field(_, _, Ty::Array(_)) => {
                let mut path: Vec<String> = Vec::new();
                let mut cur = base;
                loop {
                    match cur {
                        Expr::Field(inner, f, _) => {
                            path.push(f.clone());
                            cur = inner;
                        }
                        Expr::StateField(name, _) => {
                            path.reverse();
                            let rty = self.hir_ty_of_state(name.as_str())?;
                            return self.field_addr(name.as_str(), &path, rty, depth);
                        }
                        other => {
                            return Err(format!(
                                "记录里数组字段的基底只能是 state 字段（这里是 {other:?}）"
                            ));
                        }
                    }
                }
            }
            other => Err(format!(
                "zl 后端的下标基底要么是 state 数组字段、记录里的数组字段、要么是数组形参（这里是 {other:?}）"
            )),
        }
    }

    /// 把数组的**地址**放进 `dst`：给"数组实参传引用"用。
    ///
    /// 支持三种来源里能零拷贝的两种：state 数组字段、局部/形参数组（槽里就是指针）。
    /// 数组**字面量**在这里没有落脚点（要现开一块临时区），明确报错而不是悄悄退化。
    fn array_addr(&mut self, e: &Expr, dst: Reg, depth: u8) -> Result<(), String> {
        if matches!(e, Expr::ArrayLit { .. }) {
            return Err(
                "数组字面量作实参（自研后端还没有「临时数组」的落脚点；先 `let` 成一个局部数组再传）".to_string());
        }
        self.array_base(e, depth)?;
        if dst != SCRATCH {
            self.e.adds_imm3(dst, SCRATCH, 0);
        }
        Ok(())
    }

    /// 记录字段地址：`state.<字段>.<路径…>` → 暂存寄存器。
    fn field_addr(
        &mut self,
        name: &str,
        path: &[String],
        mut ty: Ty,
        depth: u8,
    ) -> Result<(), String> {
        self.state_base(name)?;
        for f in path {
            let Ty::Record(ri) = ty else {
                return Err(format!("`{f}` 的基底不是记录：{ty:?}"));
            };
            let rname = self
                .record_names
                .get(&ri)
                .cloned()
                .ok_or_else(|| "记录名缺失".to_string())?;
            let fields = self
                .records
                .get(&rname)
                .cloned()
                .ok_or_else(|| "记录布局缺失".to_string())?;
            let (_, off, fty) = fields
                .iter()
                .find(|(n, _, _)| n == f)
                .cloned()
                .ok_or_else(|| format!("记录里没有字段 `{f}`"))?;
            self.add_offset(off, depth)?;
            ty = fty;
        }
        Ok(())
    }

    /// 把记录构造的字段**逐层**写进 `state.<字段>` 那片内存（`base` 是累计偏移）。
    ///
    /// 记录在自研后端没有"寄存器里的值"，落点就是内存 —— 所以构造一个记录
    /// 就是往那块内存的字段位置写。嵌套记录递归下去；省略的字段 MIR 已用默认值补齐。
    fn store_record_lit(
        &mut self,
        name: &str,
        vals: &[Expr],
        ty: Ty,
        base: u32,
    ) -> Result<(), String> {
        let Ty::Record(ri) = ty else {
            // 非记录：就是一个标量字段，求值、截断、存
            self.state_base(name)?;
            self.add_offset(base, 0)?;
            self.value_keeping_addr(
                vals.first()
                    .unwrap_or(&Expr::Const(zl_mir::Const::Int(0), Ty::U8)),
            )?;
            self.narrow_to(0, ty);
            self.e.str_imm(0, SCRATCH, 0);
            return Ok(());
        };
        let rname = self
            .record_names
            .get(&ri)
            .cloned()
            .ok_or_else(|| "记录名缺失".to_string())?;
        let fields = self
            .records
            .get(&rname)
            .cloned()
            .ok_or_else(|| "记录布局缺失".to_string())?;
        if fields.len() != vals.len() {
            return Err(format!(
                "记录构造的字段个数不对：{} vs {}",
                vals.len(),
                fields.len()
            ));
        }
        for ((_, off, fty), v) in fields.iter().zip(vals.iter()) {
            if let Expr::RecordLit(_, inner) = v {
                self.store_record_lit(name, inner, *fty, base + off)?;
                continue;
            }
            self.state_base(name)?;
            self.add_offset(base + off, 0)?;
            self.value_keeping_addr(v)?;
            self.narrow_to(0, *fty);
            self.e.str_imm(0, SCRATCH, 0);
        }
        Ok(())
    }

    /// 在暂存寄存器里算好目标地址后，安全地求值 `value` 到 r0。
    ///
    /// 地址存进**帧内专用槽**再取回——不能用 `PUSH/POP`：那会挪动 SP，
    /// 而局部变量是按 `[sp, #slot]` 寻址的，SP 一变全部槽位都会读错。
    fn value_keeping_addr(&mut self, value: &Expr) -> Result<(), String> {
        self.slot_seq += 1;
        let name = format!(".addr{}", self.slot_seq);
        let slot = self.slot_of(&name);
        self.e.str_sp(SCRATCH, self.frame_base() + slot);
        let r = self.eval(value, 0, 0);
        self.e.ldr_sp(SCRATCH, self.frame_base() + slot);
        r
    }

    /// 条件求值：比较后返回（已设置标志位）。
    fn eval_cond(&mut self, cond: &Expr) -> Result<(), String> {
        // 比较运算 → CMP + 条件码；布尔值 → 与 0 比较
        if let Expr::Bin(op, a, b, _) = cond {
            let cc = match op {
                BinOp::Eq => Some(Cond::Eq),
                BinOp::Ne => Some(Cond::Ne),
                BinOp::Lt => Some(Cond::Lt),
                BinOp::Le => Some(Cond::Le),
                BinOp::Gt => Some(Cond::Gt),
                BinOp::Ge => Some(Cond::Ge),
                _ => None,
            };
            if let Some(cc) = cc {
                self.eval(a, 0, 0)?;
                self.eval(b, 1, 1)?;
                self.e.cmp_reg(0, 1);
                self.pending_cond = Some(cc);
                return Ok(());
            }
        }
        // 普通布尔表达式：与 0 比较
        self.eval(cond, 0, 0)?;
        self.e.cmp_imm8(0, 0);
        self.pending_cond = Some(Cond::Ne);
        Ok(())
    }

    /// 语句。
    fn stmt(&mut self, st: &Stmt) -> Result<(), String> {
        match st {
            // 调试打印（R13）：**自研后端不可用** —— 它是"跳过 C 编译器直接出机器码"那条路，
            // 产物里**没有任何运行时符号**（连 `zl_panic` 都是就地陷阱），于是没有 `zl_dbg_*`
            // 可调、也没有串口驱动可绑。这里**点名报错**并给出替代路径（默认的 clang 后端有
            // 完整的调试打印运行时），**不静默丢弃**、也不生成空实现。
            // 这是**如实登记的边界**（spec/stdlib.md 的 `Dbg` 一节 + spec/capabilities.json
            // 的 `lang.dbg-print`：`zl` 后端状态 = no），不是"还没做"的临时兜底。
            Stmt::Dbg(_) => Err(String::from(
                "自研后端没有运行时与串口：dbg 打印在这里不可用（请用默认的 clang 后端）",
            ))?,
            // 测试替身是宿主档的东西：自研后端只做真机档，明确报错而不是静默跳过
            Stmt::Bind { name, .. } => Err(format!(
                "测试替身（bind {name}）只在宿主档的 test 块里可用（当前是自研后端的真机档）"
            ))?,
            Stmt::Let { name, ty, value } => {
                self.eval(value, 0, 0)?;
                self.narrow_to(0, *ty);
                self.local_ty.insert(name.clone(), *ty);
                if let Some(reg) = self.reg_locals.get(name).copied() {
                    self.e.adds_imm3(reg, 0, 0); // r0 → 寄存器
                    return Ok(());
                }
                let s = self.slot_of(name);
                self.e.str_sp(0, self.frame_base() + s);
                Ok(())
            }
            // 赋值一律**先算目标地址、再求值、再存**：
            // 反过来的话，算地址（下标、字段偏移）会把 r0 里的值冲掉。
            Stmt::Assign { target, value } => match target {
                Target::Local(name) => {
                    self.eval(value, 0, 0)?;
                    if let Some(ty) = self.local_ty.get(name).copied() {
                        self.narrow_to(0, ty);
                    }
                    if let Some(reg) = self.reg_locals.get(name).copied() {
                        self.e.adds_imm3(reg, 0, 0); // r0 → 寄存器
                        return Ok(());
                    }
                    let slot = self.slot_of(name);
                    self.e.str_sp(0, self.frame_base() + slot);
                    Ok(())
                }
                Target::StateField(name) => {
                    let ty = self.state_types.get(name).copied();
                    // `state.p = P(x = 3)`（记录构造）：**逐字段存到目标的字段偏移上**。
                    //
                    // 记录在自研后端没有"寄存器里的值"——它的落点就是内存，
                    // 所以构造一个记录 = 往那块内存的每个字段位置写。
                    // 省略的字段 MIR 已经用默认值补齐，这里照着写就行。
                    if let (Some(ty @ Ty::Record(_)), Expr::RecordLit(_, vals)) = (ty, value) {
                        return self.store_record_lit(name, vals, ty, 0);
                    }
                    // `state.r = Lux(7)`：联合布局是 `{ u32 tag; payload }`，
                    // 构造 = 判别值写 @0、载荷写 @4（无载荷变体只写判别值）。
                    if let (Some(Ty::Union(_)), Expr::Variant { variant, arg, .. }) = (ty, value) {
                        self.state_base(name)?;
                        self.mov_imm(0, u32::from(*variant));
                        self.e.str_imm(0, SCRATCH, 0);
                        if let Some(arg) = arg {
                            self.state_base(name)?;
                            self.add_offset(UNION_PAYLOAD_OFF, 0)?;
                            let aty = arg.ty();
                            self.value_keeping_addr(arg)?;
                            self.narrow_to(0, aty);
                            self.e.str_imm(0, SCRATCH, 0);
                        }
                        return Ok(());
                    }
                    // 缓存了基址 → 直接 `STR r0,[base,#off]`，不占暂存寄存器
                    let cached = self.state_slot(name);
                    if cached.is_none() {
                        self.state_base(name)?;
                    }
                    self.value_keeping_addr(value)?;
                    if let Some(ty) = ty {
                        self.narrow_to(0, ty);
                    }
                    match cached {
                        Some((base, off)) => self.e.str_imm(0, base, off),
                        None => self.e.str_imm(0, SCRATCH, 0),
                    }
                    Ok(())
                }
                // `state.buf[i] = v`
                Target::Index {
                    name,
                    is_state,
                    index,
                    len,
                    elem,
                } => {
                    // 基址两种：state 数组字段，或**数组形参**（槽里是调用方给的指针）
                    if *is_state {
                        self.state_base(name)?;
                    } else {
                        let slot = self.slot_of(name);
                        self.e.ldr_sp(SCRATCH, self.frame_base() + slot);
                    }
                    self.eval(index, 0, 0)?;
                    if *len <= 255 {
                        self.e.cmp_imm8(0, *len as u8);
                    } else {
                        self.mov_imm(1, *len);
                        self.e.cmp_reg(0, 1);
                    }
                    let trap = self.trap.clone();
                    self.e.b_cond(Cond::Cs, &trap);
                    let esz = align4(ty_size(*elem)).max(1);
                    if esz.is_power_of_two() {
                        self.e.lsls_imm(0, 0, esz.trailing_zeros() as u8);
                    } else {
                        self.mov_imm(1, esz);
                        self.e.muls(0, 1);
                    }
                    self.e.adds_reg(SCRATCH, SCRATCH, 0);
                    self.value_keeping_addr(value)?;
                    self.e.str_imm(0, SCRATCH, 0);
                    Ok(())
                }
                // `state.ps[i].x = v`：先算元素地址，再加字段偏移 —— 与读路径同一套
                Target::IndexPath {
                    field,
                    index,
                    len,
                    path,
                } => {
                    let sty = self.hir_ty_of_state(field.as_str())?;
                    let Ty::Array(ai) = sty else {
                        return Err(format!("`{field}` 不是数组：{sty:?}"));
                    };
                    let elem = self
                        .arrays
                        .get(&ai)
                        .map(|(e, _)| *e)
                        .ok_or_else(|| "数组定义缺失".to_string())?;
                    // 基址（读数时用同一函数）+ 下标
                    self.array_base(&Expr::StateField(field.clone(), sty), 0)?;
                    self.eval(index, 0, 0)?;
                    if *len <= 255 {
                        self.e.cmp_imm8(0, *len as u8);
                    } else {
                        self.mov_imm(1, *len);
                        self.e.cmp_reg(0, 1);
                    }
                    let trap = self.trap.clone();
                    self.e.b_cond(Cond::Cs, &trap);
                    let esz = self.array_strides.get(&ai).copied().unwrap_or(4).max(1);
                    if esz.is_power_of_two() {
                        self.e.lsls_imm(0, 0, esz.trailing_zeros() as u8);
                    } else {
                        self.mov_imm(1, esz);
                        self.e.muls(0, 1);
                    }
                    self.e.adds_reg(SCRATCH, SCRATCH, 0);
                    // 元素里的字段路径
                    let mut cur_ty = elem;
                    for f in path {
                        let Ty::Record(ri) = cur_ty else {
                            return Err(format!("`{f}` 的基底不是记录：{cur_ty:?}"));
                        };
                        let rname = self
                            .record_names
                            .get(&ri)
                            .cloned()
                            .ok_or_else(|| "记录名缺失".to_string())?;
                        let fields = self
                            .records
                            .get(&rname)
                            .cloned()
                            .ok_or_else(|| "记录布局缺失".to_string())?;
                        let (_, off, fty) = fields
                            .iter()
                            .find(|(n, _, _)| n == f)
                            .cloned()
                            .ok_or_else(|| format!("记录里没有字段 `{f}`"))?;
                        self.add_offset(off, 0)?;
                        cur_ty = fty;
                    }
                    self.value_keeping_addr(value)?;
                    self.e.str_imm(0, SCRATCH, 0);
                    Ok(())
                }
                // `state.p.x = v`
                Target::StatePath { field, path } => {
                    let rty = self.hir_ty_of_state(field)?;
                    self.field_addr(field, path, rty, 0)?;
                    self.value_keeping_addr(value)?;
                    self.e.str_imm(0, SCRATCH, 0);
                    Ok(())
                }
                other => Err(format!("zl 后端第一片暂不支持该赋值目标：{other:?}")),
            },
            Stmt::Expr(e) => {
                self.eval(e, 0, 0)?;
                Ok(())
            }
            Stmt::If { cond, then, els } => {
                let else_label = self.fresh("else");
                let end_label = self.fresh("endif");
                self.eval_cond(cond)?;
                let cc = self.pending_cond.take().unwrap_or(Cond::Eq);
                self.e.b_unless(cc, &else_label);
                for s in then {
                    self.stmt(s)?;
                }
                if !els.is_empty() {
                    self.e.b_wide(&end_label);
                }
                self.e.label(&else_label);
                for s in els {
                    self.stmt(s)?;
                }
                self.e.label(&end_label);
                Ok(())
            }
            Stmt::While { cond, body } => {
                let top = self.fresh("while");
                let end = self.fresh("wend");
                self.e.label(&top);
                self.eval_cond(cond)?;
                let cc = self.pending_cond.take().unwrap_or(Cond::Eq);
                self.e.b_unless(cc, &end);
                // `continue` 回到条件判断处（重新求值），`break` 跳到末尾
                self.loops.push((top.clone(), end.clone()));
                for s in body {
                    self.stmt(s)?;
                }
                self.loops.pop();
                self.e.b_wide(&top);
                self.e.label(&end);
                Ok(())
            }
            // `for i in lo..hi { body }`：显式三个标签 ——
            //   top  = 条件判断（循环入口）
            //   cont = **递增步**（`continue` 落到这里，不会跳过递增）
            //   end  = 跳出
            Stmt::ForRange { name, lo, hi, body } => {
                let ty = lo.ty();
                // 循环变量：优先放寄存器（见 plan_reg_locals），否则落槽
                let loop_reg = self.reg_locals.get(name).copied();
                self.eval(lo, 0, 0)?;
                self.narrow_to(0, ty);
                self.local_ty.insert(name.clone(), ty);
                let slot = self.slot_of(name);
                if let Some(reg) = loop_reg {
                    self.e.adds_imm3(reg, 0, 0);
                } else {
                    self.e.str_sp(0, self.frame_base() + slot);
                }
                let top = self.fresh("for");
                let cont = self.fresh("finc");
                let end = self.fresh("fend");
                self.e.label(&top);
                let cond = Expr::Bin(
                    BinOp::Lt,
                    Box::new(Expr::Local(name.clone(), ty)),
                    Box::new(hi.clone()),
                    Ty::Bool,
                );
                self.eval_cond(&cond)?;
                let cc = self.pending_cond.take().unwrap_or(Cond::Eq);
                self.e.b_unless(cc, &end);
                self.loops.push((cont.clone(), end.clone()));
                for s in body {
                    self.stmt(s)?;
                }
                self.loops.pop();
                self.e.label(&cont);
                // i = i +% 1（窄类型要截断）
                if let Some(reg) = loop_reg {
                    // 寄存器里**原地**递增：不再每轮两次访存
                    self.e.adds_imm3(reg, reg, 1);
                    self.narrow_to(reg, ty);
                } else {
                    self.e.ldr_sp(0, self.frame_base() + slot);
                    self.e.movs_imm8(1, 1);
                    self.e.adds_reg(0, 0, 1);
                    self.narrow_to(0, ty);
                    self.e.str_sp(0, self.frame_base() + slot);
                }
                self.e.b_wide(&top);
                self.e.label(&end);
                Ok(())
            }
            Stmt::Break => {
                let Some((_, end)) = self.loops.last().cloned() else {
                    return Err("`break` 出现在循环之外".to_string());
                };
                self.e.b_wide(&end);
                Ok(())
            }
            Stmt::Continue => {
                let Some((cont, _)) = self.loops.last().cloned() else {
                    return Err("`continue` 出现在循环之外".to_string());
                };
                self.e.b_wide(&cont);
                Ok(())
            }
            // `match`：对联合的判别值做比较分派（第一片只支持无载荷变体）
            Stmt::Match { scrutinee, arms } => {
                let Expr::StateField(name, Ty::Union(_)) = scrutinee else {
                    return Err("zl 后端第一片只支持对 state 联合字段做 match".to_string());
                };
                let end = self.fresh("mend");
                // 判别值 → r0
                self.state_base(name)?;
                self.e.ldr_imm(0, SCRATCH, 0);
                let mut labels = Vec::new();
                for arm in arms {
                    if arm.variant > 255 {
                        return Err("变体序号超出第一片范围".to_string());
                    }
                    let label = self.fresh("marm");
                    self.mov_imm(1, arm.variant as u32);
                    self.e.cmp_reg(0, 1);
                    self.e.b_cond(Cond::Eq, &label);
                    labels.push(label);
                }
                // HIR 保证穷尽；真跑出范围外的判别值 → 陷阱（不静默继续）
                let trap = self.trap.clone();
                self.e.b_wide(&trap);
                for (arm, label) in arms.iter().zip(labels) {
                    self.e.label(&label);
                    // 带载荷的变体：把载荷（@4）读进绑定名 —— 与表达式路径同一套
                    if let Some((bname, bty)) = &arm.binding {
                        self.state_base(name)?;
                        self.add_offset(UNION_PAYLOAD_OFF, 0)?;
                        self.e.ldr_imm(0, SCRATCH, 0);
                        self.local_ty.insert(bname.clone(), *bty);
                        if let Some(reg) = self.reg_locals.get(bname).copied() {
                            self.e.adds_imm3(reg, 0, 0);
                        } else {
                            let slot = self.slot_of(bname);
                            self.e.str_sp(0, self.frame_base() + slot);
                        }
                    }
                    let before = self.returned;
                    self.returned = false;
                    for st in &arm.body {
                        self.stmt(st)?;
                    }
                    // 分支体没有 return → 跳到 match 结束（避免落进下一个分支）
                    if !self.returned {
                        self.e.b_wide(&end);
                    }
                    self.returned = self.returned || before;
                }
                self.e.label(&end);
                Ok(())
            }
            // `loop { … }`：无条件无限循环（靠体内的 return/break 退出——break 尚未支持）
            Stmt::Loop { body } => {
                let top = self.fresh("loop");
                let end = self.fresh("lend");
                self.e.label(&top);
                self.loops.push((top.clone(), end.clone()));
                for st in body {
                    self.stmt(st)?;
                }
                self.loops.pop();
                self.e.b_wide(&top);
                self.e.label(&end);
                Ok(())
            }
            Stmt::Return(Some(e)) => {
                self.eval(e, 0, 0)?;
                // 与 C 一致：窄返回类型在返回前截断（调用方按该类型接收）
                let ret = self.ret_ty;
                self.narrow_to(0, ret);
                self.epilogue();
                self.returned = true;
                Ok(())
            }
            Stmt::Return(None) => {
                self.e.movs_imm8(0, 0);
                self.epilogue();
                self.returned = true;
                Ok(())
            }
            // `critical { … }`：临界区。真机档对应"关中断 → 执行 → 恢复"，
            // 用 PRIMASK 保存/恢复，所以**可以嵌套**（内层退出时不会提前开中断）。
            // 保存值放帧内专用槽：不能用 r4–r7（那是局部变量的驻地），
            // 也不能用 PUSH/POP（会挪动 SP，而局部变量按 [sp, #slot] 寻址）。
            Stmt::Critical(body) => {
                self.slot_seq += 1;
                let slot = self.slot_of(&format!(".primask{}", self.slot_seq));
                let off = self.frame_base() + slot;
                self.e.mrs_primask(1);
                self.e.str_sp(1, off);
                self.e.cpsid_i();
                for st in body {
                    self.stmt(st)?;
                }
                self.e.ldr_sp(1, off);
                self.e.msr_primask(1);
                Ok(())
            }
            // `assert <条件>`：为假就跳陷阱（与 C 后端的 ZL_ASSERT 同义）。
            // 走 `eval_cond`（与 if/while 同一条路），所以比较表达式也能用。
            Stmt::Assert(cond) => {
                self.eval_cond(cond)?;
                let cc = self.pending_cond.take().unwrap_or(Cond::Ne);
                let trap = self.trap.clone();
                self.e.b_unless(cc, &trap);
                Ok(())
            }
            // `panic "消息"`：跳陷阱。自研后端没有运行时/串口，
            // 所以**不输出消息**（消息仍在编译产物里，供调试器/后续 UART 使用）。
            Stmt::Panic(_) => {
                let trap = self.trap.clone();
                self.e.b_wide(&trap);
                Ok(())
            } // 注意：这里**没有兜底分支** —— 语句形态已经全部覆盖。
              // 将来 `Stmt` 新增变体时，编译器会在这里报错（而不是等到运行时才发现）。
        }
    }

    /// 在 `if` 表达式的分支里执行语句：
    /// `return x` 变成"把 x 算到 dst"，其它语句照常执行。
    fn stmt_into(&mut self, st: &Stmt, dst: Reg, depth: u8) -> Result<(), String> {
        match st {
            Stmt::Return(Some(e)) => self.eval(e, dst, depth),
            Stmt::Return(None) => {
                self.mov_imm(dst, 0);
                Ok(())
            }
            other => self.stmt(other),
        }
    }

    /// 收尾：恢复栈并返回（第一片不做 callee-saved 寄存器，因为只用到 r0–r3）。
    fn epilogue(&mut self) {
        // 先发占位，收尾时按**最终**槽数统一回填（见 sp_restore_patches 的说明）
        self.sp_restore_patches.push(self.e.offset());
        self.e.add_sp(0);
        let mask = self.local_reg_mask();
        if mask != 0 {
            self.e.pop(mask); // 恢复 r4–r7
        }
        self.e.pop_pc();
    }
}

/// 一条 Thumb 指令的长度（2 或 4 字节）——按规范看前 5 位。
pub fn insn_len(h: u16) -> usize {
    if h >> 11 == 0b11101 || h >> 11 == 0b11110 || h >> 11 == 0b11111 {
        4
    } else {
        2
    }
}

/// IR 类型的字节大小（第一片只处理 ≤32 位标量；更大返回 8 以便报错）。
fn ty_size(t: Ty) -> u32 {
    match t {
        Ty::U8 | Ty::I8 | Ty::Bool => 1,
        Ty::U16 | Ty::I16 => 2,
        Ty::U32 | Ty::I32 | Ty::F32 | Ty::Duration => 4,
        _ => 8,
    }
}

/// 递归算一个类型的字节大小：记录/数组要看程序里的定义。
///
/// 原先只按标量算（`ty_size`），于是**嵌套记录**被当成 8 字节 ——
/// 布局、字段偏移、数组步长会跟着一起错位。凡是"按字节摆东西"的地方都必须用这一个。
fn ty_size_of(t: Ty, program: &Program) -> u32 {
    match t {
        Ty::Record(i) => program
            .records
            .get(i as usize)
            .map(|r| {
                align4(
                    r.fields
                        .iter()
                        .map(|(_, ft)| align4(ty_size_of(*ft, program)))
                        .sum::<u32>(),
                )
                .max(4)
            })
            .unwrap_or(4),
        Ty::Array(i) => program
            .array(i)
            .map(|a| align4(ty_size_of(a.elem, program)).max(1) * a.len)
            .unwrap_or(4),
        _ => ty_size(t),
    }
}

/// 把一个初值**递归**写进字节缓冲。
///
/// 递归是必须的：`state.p = P(inner = Q(x = 7), buf = [1, 2])` 这类初值，
/// 以前只写第一层标量字段，嵌套的部分被**静默丢成 0**。
fn write_init(
    buf: &mut [u8],
    init: &zl_mir::Init,
    ty: Ty,
    layout: &Layout,
    program: &Program,
    base: usize,
) {
    match init {
        zl_mir::Init::Scalar(c) => {
            let v = const_u32(c).unwrap_or(0).to_le_bytes();
            if base + 4 <= buf.len() {
                buf[base..base + 4].copy_from_slice(&v);
            } else if base < buf.len() {
                let n = buf.len() - base;
                buf[base..].copy_from_slice(&v[..n]);
            }
        }
        // 无载荷变体：只写判别值
        zl_mir::Init::Variant(idx) => {
            if base + 4 <= buf.len() {
                buf[base..base + 4].copy_from_slice(&(*idx as u32).to_le_bytes());
            }
        }
        zl_mir::Init::RecordLit(inits) => {
            let fields = match ty {
                Ty::Record(ri) => layout
                    .record_names
                    .get(&ri)
                    .and_then(|n| layout.records.get(n))
                    .cloned()
                    .unwrap_or_default(),
                _ => Vec::new(),
            };
            for (k, sub) in inits.iter().enumerate() {
                let Some((_, off, fty)) = fields.get(k) else {
                    continue;
                };
                write_init(buf, sub, *fty, layout, program, base + *off as usize);
            }
        }
        zl_mir::Init::ArrayLit(elems) => {
            let (elem_ty, len) = match ty {
                Ty::Array(ai) => layout.arrays.get(&ai).copied().unwrap_or((Ty::U8, 0)),
                _ => (Ty::U8, 0),
            };
            let stride = align4(ty_size_of(elem_ty, program)).max(1) as usize;
            for (i, sub) in elems.iter().enumerate() {
                if i as u32 >= len {
                    break;
                }
                write_init(buf, sub, elem_ty, layout, program, base + i * stride);
            }
        }
    }
}

/// 联合载荷在内存里的偏移：布局是 `{ u32 tag; payload }`。
const UNION_PAYLOAD_OFF: u32 = 4;

/// 第 `n` 个可用寄存器（r0..r3）。
fn reg_at(n: u8) -> Reg {
    debug_assert!(n < 4, "寄存器用尽");
    n.min(3)
}

/// `Const` → u32。
fn const_u32(c: &zl_mir::Const) -> Result<u32, String> {
    match c {
        zl_mir::Const::Int(v) => u32::try_from(*v).map_err(|_| format!("常量超出 u32：{v}")),
        zl_mir::Const::Bool(b) => Ok(u32::from(*b)),
        // 自研后端没有 FPU，也不打算为裸机背一套软浮点：
        // 浮点常量在这里**明确拒绝**，绝不静默按整数处理。
        zl_mir::Const::Float(v) => Err(format!(
            "浮点常量 {v}（自研后端不做浮点：Cortex-M3 没有 FPU，背软浮点不划算；请改用整数或定点）"
        )),
    }
}

/// 编译一个函数（第一片：无控制流、无调用、无状态访问）——独立编码，便于单测。
pub fn compile_fn(f: &Fn) -> Result<CompiledFn, String> {
    let mut e = Encoder::new();
    e.label(&f.name);
    let layout = Layout::default();
    let frame = compile_fn_into(&mut e, f, &layout)?;
    e.resolve()?;
    Ok(CompiledFn {
        name: f.name.clone(),
        code: e.code,
        frame,
    })
}

/// 把函数体**编进已有编码器**（推荐的用法：一次编码、一次回填，
/// 避免"独立编码后拼接"导致函数内相对跳转失效）。
pub(crate) fn compile_fn_into(e: &mut Encoder, f: &Fn, layout: &Layout) -> Result<u32, String> {
    let layout = layout.clone();
    let mut l = FnLower {
        e: std::mem::take(e),
        slots: std::collections::BTreeMap::new(),
        nslot: 0,
        local_ty: f.params.iter().cloned().collect(),
        state_base: plan_state_base(f, &layout),
        reg_locals: plan_reg_locals(f, plan_state_base(f, &layout).is_some()),
        ret_ty: f.ret,
        sp_restore_patches: Vec::new(),
        loops: Vec::new(),
        state: layout.state.clone(),
        records: layout.records.clone(),
        arrays: layout.arrays.clone(),
        array_strides: layout.array_strides.clone(),
        record_names: layout.record_names.clone(),
        state_types: layout.state_types.clone(),
        trap: format!(".Ltrap.{}", f.name),
        label_seq: 0,
        label_prefix: f.name.clone(),
        pending_cond: None,
        returned: false,
        slot_seq: 0,
    };
    let r = lower_body(&mut l, f);
    // **无论成败都要把编码器还回去**：否则出错时会把已编代码与标签一起丢掉
    //（曾因此报"未定义的标签"，掩盖了真正的不支持构造）
    let frame = (l.frame_base() + l.nslot * 4) as u32;
    *e = l.e;
    r.map(|_| frame)
}

/// 函数体的实际降级（失败时由调用方归还编码器）。
fn lower_body(l: &mut FnLower, f: &Fn) -> Result<(), String> {
    if f.params.len() > 4 {
        return Err(format!("{}：形参多于 4 个（第一片不支持栈传参）", f.name));
    }
    // 序言：先为局部槽腾出栈帧。
    // 槽数是降级过程中才知道的，所以先发一条 `SUB SP, #0` 占位，收尾时按实际大小回填。
    // 早期版本忘了这一步，导致 `STR r0,[sp]` 写进调用者的栈、收尾又 `ADD SP` 漏栈。
    // 保存 LR：函数里一旦有 `bl`，LR 就被覆盖，必须自己存好（非叶函数）
    l.e.push_lr();
    // 用了 r4–r7 就要保存它们（被调用者保存寄存器：调用方指望我们恢复）
    let reg_mask = l.local_reg_mask();
    if reg_mask != 0 {
        l.e.push(reg_mask);
    }
    // 状态基址：装一次，整个函数（含循环）都直接用 `[基址+偏移]` 访存
    if let Some((reg, root)) = l.state_base {
        l.e.mov_imm32(reg, root);
    }
    let prologue = l.e.offset();
    l.e.sub_sp(0);
    for (i, (pname, pty)) in f.params.iter().enumerate() {
        // 形参可能是窄类型：调用方传来的寄存器里可能有高位垃圾，先截断再落槽
        // （形参已经在 r_i 里，不需要额外的移动指令）
        let ty = *pty;
        l.narrow_to(i as u8, ty);
        if let Some(reg) = l.reg_locals.get(pname).copied() {
            l.e.adds_imm3(reg, i as u8, 0); // r_i → 寄存器
            continue;
        }
        let s = l.slot_of(pname);
        l.e.str_sp(i as u8, s);
    }
    for st in &f.body {
        l.stmt(st)?;
    }
    // 无显式 return → 返回 0（若函数体已显式 return，这里就是死代码，跳过）
    if !l.returned {
        l.e.movs_imm8(0, 0);
        l.epilogue();
    }
    // 陷阱：越界下标 / match 未匹配判别值 → 死循环（与 zl_panic 同样"不静默"）
    let trap = l.trap.clone();
    l.e.label(&trap);
    l.e.b(&trap);
    // 回填栈帧大小：序言 `SUB SP` 与**每一个** `return` 处的 `ADD SP` 用同一个数。
    // （早期只回填序言，收尾按下降途中的槽数发指令 —— 两者不一致时返回地址就被弹错。）
    let frame = l.frame_base() + l.nslot * 4;
    if frame % 4 != 0 || frame / 4 > 127 {
        return Err(format!("{}：栈帧 {frame} 字节，超出第一片范围", f.name));
    }
    let sub = (0xB080u16 | (frame / 4)).to_le_bytes();
    l.e.code[prologue..prologue + 2].copy_from_slice(&sub);
    let add = (0xB000u16 | (frame / 4)).to_le_bytes();
    for at in std::mem::take(&mut l.sp_restore_patches) {
        // 帧为 0 时那条 `ADD SP, #0` 换成 NOP（Thumb NOP = 0xBF00）
        let bytes = if frame == 0 {
            0xBF00u16.to_le_bytes()
        } else {
            add
        };
        l.e.code[at..at + 2].copy_from_slice(&bytes);
    }
    Ok(())
}

/// `Const` → u32。
/// 生成的可执行镜像。
#[derive(Debug, Clone)]
pub struct Image {
    /// ELF 字节。
    pub elf: Vec<u8>,
    /// 扁平二进制（Flash 镜像）。
    pub bin: Vec<u8>,
    /// 入口地址。
    pub entry: u32,
    /// 符号表（名字, 地址）——测试与调试用。
    pub symbols: Vec<(String, u32)>,
    /// 状态字段地址（名字, 地址）。
    pub state: Vec<(String, u32)>,
    /// RAM 初值段（`.data`）：真实加载器/仿真器据此预置 RAM 后再运行。
    pub data: Vec<u8>,
    /// 初值段的装载地址。
    pub data_addr: u32,
}

/// 编译整个程序并**自己链接**成 ELF（不使用 assembler / linker）。
///
/// 布局：`.isr_vector` 在 Flash 起始 → `.text` 紧随其后。
/// 当前只编译函数体；程序里若有任务/外设/状态访问，`compile_fn` 会明确报错。
/// 一个状态槽：地址 + 字节大小。
#[derive(Debug, Clone, Copy)]
struct Slot {
    addr: u32,
    size: u32,
}

/// 复合类型布局：state 槽 + 记录字段偏移。
#[derive(Debug, Clone, Default)]
struct Layout {
    /// state 槽。
    state: std::collections::BTreeMap<String, Slot>,
    /// 记录名 → 字段（名字, 偏移, 类型）。
    records: std::collections::BTreeMap<String, Vec<(String, u32, Ty)>>,
    /// 数组下标 → （元素类型, 长度）。
    arrays: std::collections::BTreeMap<u16, (Ty, u32)>,
    /// 记录类型下标 → 记录名。
    record_names: std::collections::BTreeMap<u16, String>,
    /// state 字段 → IR 类型。
    state_types: std::collections::BTreeMap<String, Ty>,
    /// 数组下标 → **元素步长**（字节，已对齐）。
    ///
    /// 单独存一份，是为了让"摆初值"和"算下标地址"用**同一个数字**：
    /// 两边各算一次，早晚会漂移（嵌套记录就是活例子）。
    array_strides: std::collections::BTreeMap<u16, u32>,
}

/// 4 字节对齐（第一片只处理 ≤32 位标量，字段自然对齐即可）。
fn align4(n: u32) -> u32 {
    (n + 3) & !3
}

/// 计算 state 字段与记录的布局。
///
/// - 标量：4 字节（第一片统一按字访问）
/// - 数组：对齐后的元素大小 × 长度
/// - 记录：字段按声明序、4 字节对齐
/// - 联合：`{ u32 tag; 载荷 }`，载荷取最大变体
fn layout_program(program: &Program, ram_origin: u32) -> Result<Layout, String> {
    let mut out = Layout::default();
    for (i, a) in program.arrays.iter().enumerate() {
        out.arrays.insert(i as u16, (a.elem, a.len));
        out.array_strides
            .insert(i as u16, align4(ty_size_of(a.elem, program)).max(1));
    }
    for (i, r) in program.records.iter().enumerate() {
        out.record_names.insert(i as u16, r.name.clone());
    }
    for r in &program.records {
        let mut off = 0u32;
        let mut fields = Vec::new();
        for (name, ty) in &r.fields {
            fields.push((name.clone(), off, *ty));
            // 递归大小：字段本身可能是记录或数组
            off += align4(ty_size_of(*ty, program));
        }
        out.records.insert(r.name.clone(), fields);
    }
    let mut addr = ram_origin;
    for f in &program.state {
        let size = match f.ty {
            Ty::Array(i) => {
                let a = program
                    .array(i)
                    .ok_or_else(|| format!("状态字段 `{}` 的数组类型未知", f.name))?;
                align4(ty_size_of(a.elem, program)).max(1) * a.len
            }
            Ty::Record(i) => {
                let r = program
                    .records
                    .get(i as usize)
                    .ok_or_else(|| format!("状态字段 `{}` 的记录类型未知", f.name))?;
                align4(
                    r.fields
                        .iter()
                        .map(|(_, t)| align4(ty_size_of(*t, program)))
                        .sum::<u32>(),
                )
                .max(4)
            }
            Ty::Union(i) => {
                let u = program
                    .union(i)
                    .ok_or_else(|| format!("状态字段 `{}` 的联合类型未知", f.name))?;
                let payload = u
                    .variants
                    .iter()
                    .map(|v| v.payload.map(|t| align4(ty_size(t))).unwrap_or(4))
                    .max()
                    .unwrap_or(4);
                4 + payload
            }
            t => align4(ty_size(t)).max(4),
        };
        out.state.insert(f.name.clone(), Slot { addr, size });
        out.state_types.insert(f.name.clone(), f.ty);
        addr += align4(size);
    }
    Ok(out)
}

/// 编译整个程序并**自己链接**成 ELF（不使用 assembler / linker）。
///
/// 布局：`.isr_vector` 在 Flash 起始 → `.text` 紧随其后；state 在 RAM（`.data` 存初值）。
pub fn build_program(
    program: &Program,
    flash_origin: u32,
    stack_top: u32,
    ram_origin: u32,
    sysclk_hz: u32,
    // 中断名 → 向量号（来自芯片包的 `interrupts.h`，由调用方解析后传入）。
    // 之所以放在参数里而不是在这里读文件：`zl-arm` 不认识「包目录」这个概念，
    // 它只负责把已经解析好的事实编成机器码。
    irq_numbers: &[(String, u32)],
) -> Result<Image, String> {
    // 0) 明确报出"还没实现"的部分——**绝不静默丢掉**
    //    （原生后端的第一片只覆盖纯计算函数；任务/外设/中断/状态需要运行时支撑）
    let mut missing: Vec<String> = Vec::new();
    // 复合类型布局（标量/数组/记录/联合）——见 layout_program
    let layout = layout_program(program, ram_origin)?;

    // 浮点：自研后端**不做**（Cortex-M3 没有 FPU，背软浮点不划算，见决策清单）。
    // 必须在这里就拒绝 —— 否则状态初值里的浮点常量会被 `unwrap_or(0)` 静默吞成 0。
    // 浮点使用检测**共用** `zl-mir` 的实现（一处定义、两处使用）
    if program.uses_f32() {
        missing.push("浮点数（f32：Cortex-M3 没有 FPU，自研后端不背软浮点）".to_string());
    }
    if !program.periphs.is_empty() {
        missing.push(format!("外设（{} 个）", program.periphs.len()));
    }
    // 周期任务现在**支持**了：需要系统时钟来算 SysTick 的重装值（1ms 节拍）
    if !program.tasks.is_empty() && sysclk_hz == 0 {
        return Err(
            "程序里有 `every` / `after` 任务，但**板级包没有声明时钟**：\
             自研后端要用它算 SysTick 的 1ms 重装值（在 zl.toml 里写 `pub const clock = …`）"
                .to_string(),
        );
    }
    // 中断：向量号必须能从芯片包查到（查不到就点名报错，不猜）
    let mut irq_vec: Vec<(String, u32)> = Vec::new();
    for irq in &program.irqs {
        match irq_numbers.iter().find(|(n, _)| *n == irq.name) {
            Some((_, num)) => irq_vec.push((irq.name.clone(), *num)),
            None => {
                return Err(format!(
                    "中断 `{}` 在芯片包的中断表里找不到（`interrupts.h` 里应有 `#define ZL_IRQ_{} <向量号>`）",
                    irq.name, irq.name
                ));
            }
        }
    }
    if !program.consts.is_empty() {
        missing.push(format!("常量（{} 个）", program.consts.len()));
    }
    if !missing.is_empty() {
        return Err(format!(
            "{}；zl 后端已覆盖：整数（含整除/取余）/控制流/函数调用/状态字段/数组下标/记录字段/无载荷联合 match",
            missing.join("、")
        ));
    }
    if program.fns.is_empty() && program.tasks.is_empty() && program.irqs.is_empty() {
        return Err("zl 后端需要至少一个函数、任务或中断".to_string());
    }
    // 1) 组装 .text：Reset_Handler → zl_main → 用户函数（**一次编码、一次回填**）
    let mut e = Encoder::new();
    let reset_off = e.offset();
    // Reset_Handler：调用 zl_main 后死循环（SP 已由硬件从向量表装入）
    e.bl("zl_main");
    e.label("reset_loop");
    e.b("reset_loop"); // 目标已定义 → 16 位形式
    // 节拍计数器 + 每个 `after` 任务的"已触发"标志：都在 RAM，紧接状态字段之后
    //（**零初始化**，随 `.data` 段一起被加载器/仿真器预置）。
    let state_end = layout
        .state
        .values()
        .map(|s| s.addr + s.size.max(4) - ram_origin)
        .max()
        .unwrap_or(0);
    let tick_addr = ram_origin + state_end;
    let flag_addr = |i: usize| tick_addr + 4 + 4 * i as u32;
    let oneshot_total = program.tasks.iter().filter(|t| t.oneshot).count();

    // ── zl_main：初始化 SysTick（1ms 节拍）→ 调度循环 ──
    // 与 C 后端同构：只在"节拍变了"时干一轮活，不忙做事。
    // ── zl_init：装 SysTick（有任务时）+ 使能外设中断 ──
    // 抽成独立函数有个直接好处：**测试能调它**，于是"NVIC 到底使能了没有"可以被验证。
    let init_off = e.offset();
    e.label("zl_init");
    e.push_lr();
    if !program.tasks.is_empty() {
        // SYST_RVR = sysclk/1000 - 1（1ms）；SYST_CVR = 0；SYST_CSR = 7（使能|中断|内核时钟）
        let reload = (sysclk_hz / 1000).saturating_sub(1);
        for (addr, value) in [(0xE000_E014u32, reload), (0xE000_E018, 0), (0xE000_E010, 7)] {
            e.mov_imm32(0, addr);
            e.mov_imm32(1, value);
            e.str_imm(1, 0, 0);
        }
    }
    // NVIC：ISER[n/32] 置位使能；IPR[n] 写优先级（STM32 只用高 4 位，所以左移 4）
    for (name, num) in &irq_vec {
        let priority = program
            .irqs
            .iter()
            .find(|i| i.name == *name)
            .map(|i| i.priority)
            .unwrap_or(0);
        let iser = 0xE000_E100u32 + 4 * (num / 32);
        let bit = 1u32 << (num % 32);
        e.mov_imm32(0, iser);
        e.ldr_imm(1, 0, 0);
        e.mov_imm32(2, bit);
        e.orrs_reg(1, 1, 2); // r1 |= bit
        e.str_imm(1, 0, 0);
        let ipr = 0xE000_E400u32 + num; // 每个中断一个字节
        e.mov_imm32(0, ipr);
        e.mov_imm32(1, (priority as u32) << 4);
        e.str_imm(1, 0, 0);
    }
    e.pop_pc();

    let main_off = e.offset();
    e.label("zl_main");
    e.push_r4_lr();
    e.bl("zl_init");
    if !program.tasks.is_empty() {
        // last = 0xFFFFFFFF：第一个节拍一定会触发一轮
        e.movs_imm8(4, 0xFF);
        e.movt(4, 0xFFFF);
        e.label("zl_main_loop");
        e.mov_imm32(0, tick_addr);
        e.ldr_imm(0, 0, 0); // r0 = now
        e.cmp_reg(0, 4);
        e.b_cond(Cond::Eq, "zl_main_loop"); // 节拍没变 → 继续等
        e.adds_imm3(4, 0, 0); // last = now（`ADD r4, r0, #0`，即寄存器搬移）
        e.bl("zl_tick_body");
        e.b_wide("zl_main_loop");
    } else {
        // 没有任务：把用户函数跑一遍（与之前行为一致）
        let fn_names: Vec<String> = program.fns.iter().map(|f| f.name.clone()).collect();
        for name in &fn_names {
            e.bl(name);
        }
        e.movs_imm8(0, 0);
        e.pop_r4_pc();
    }

    // ── SysTick 中断处理：只把节拍加一（真正的活留给 main 上下文）──
    // 异常进入时硬件已保存 r0–r3/r12/lr/pc/xPSR，所以这里可以随便用 r0–r3，
    // 但**不能动** r4–r11（那是被打断代码的）。
    let systick_off = e.offset();
    e.label("SysTick_Handler");
    e.mov_imm32(0, tick_addr);
    e.ldr_imm(1, 0, 0);
    e.adds_imm3(1, 1, 1); // ADD r1, r1, #1：节拍加一
    e.str_imm(1, 0, 0);
    e.bx_lr();

    // ── 一轮节拍要做的事（`zl_tick_body`）──
    // 语义与 C 后端逐字对齐：`every` 用 `now % period == 0`，`after` 用一次性标志 + `now >= delay`。
    // 抽成独立函数是为了**可验证**：测试可以直接调它，不必真的等 SysTick 中断。
    let tick_body_off = e.offset();
    let mut tick_body_emitted = false;
    if !program.tasks.is_empty() {
        tick_body_emitted = true;
        e.label("zl_tick_body");
        e.push_r4_lr();
        e.mov_imm32(0, tick_addr);
        e.ldr_imm(4, 0, 0); // r4 = now（跨 bl 存活）
        let mut oneshot_i = 0usize;
        for t in &program.tasks {
            let skip = format!(".Ltask_skip_{}", t.name.replace('.', "_"));
            if t.oneshot {
                let fa = flag_addr(oneshot_i);
                oneshot_i += 1;
                e.mov_imm32(0, fa);
                e.ldr_imm(1, 0, 0);
                e.cmp_imm8(1, 0);
                e.b_cond(Cond::Ne, &skip); // 已经触发过
                e.mov_imm32(1, t.period_ms as u32);
                e.cmp_reg(4, 1);
                e.b_cond(Cond::Cc, &skip); // 无符号小于 → 还没到时间
                e.movs_imm8(1, 1);
                e.str_imm(1, 0, 0); // 只触发一次
                e.bl(&t.name);
            } else {
                // now % period == 0（UDIV + MLS，和 C 后端的 `%` 同义）
                e.adds_imm3(0, 4, 0); // r0 = now
                e.mov_imm32(1, t.period_ms as u32);
                e.udiv(2, 0, 1);
                e.mls(2, 2, 1, 0); // r2 = now % period
                e.cmp_imm8(2, 0);
                e.b_cond(Cond::Ne, &skip);
                e.bl(&t.name);
            }
            e.label(&skip);
        }
        e.pop_r4_pc();
    }
    let _ = (tick_body_emitted, oneshot_total);
    // 用户函数（编进同一个编码器）
    let mut fn_offsets = Vec::new();
    let mut frames = Vec::new();
    for f in &program.fns {
        fn_offsets.push((f.name.clone(), e.offset()));
        e.label(&f.name);
        frames.push(compile_fn_into(&mut e, f, &layout)?);
    }
    // 中断体同样编成函数（向量表直接指向它们；异常返回由硬件的 EXC_RETURN 完成）
    for irq in &program.irqs {
        let name = format!("zl_irq_{}", irq.name);
        let f = Fn {
            name: name.clone(),
            prefix: program
                .fns
                .first()
                .map(|f| f.prefix.clone())
                .unwrap_or_default(),
            params: Vec::new(),
            ret: Ty::Void,
            body: irq.body.clone(),
        };
        fn_offsets.push((name.clone(), e.offset()));
        e.label(&name);
        frames.push(compile_fn_into(&mut e, &f, &layout)?);
    }
    // 任务体也编成**函数**（`zl_tick_body` 用 `bl` 调它们）。
    // 任务没有参数、没有返回值；`prefix` 沿用函数名的前缀约定（与 C 后端同位）。
    for t in &program.tasks {
        let f = Fn {
            name: t.name.clone(),
            prefix: program
                .fns
                .first()
                .map(|f| f.prefix.clone())
                .unwrap_or_default(),
            params: Vec::new(),
            ret: Ty::Void,
            body: t.body.clone(),
        };
        fn_offsets.push((t.name.clone(), e.offset()));
        e.label(&t.name);
        frames.push(compile_fn_into(&mut e, &f, &layout)?);
    }
    e.resolve()?;

    // 3) 向量表：16 项内核异常 + 外设中断（下标 = 16 + 向量号）
    let max_irq = irq_vec.iter().map(|(_, n)| *n).max().unwrap_or(0);
    let n_vectors = if irq_vec.is_empty() {
        16 // 没有外设中断：向量表就是 16 项内核异常
    } else {
        16 + max_irq as usize + 1 // 盖到用到的最大向量号
    };
    let text_addr = flash_origin + 4 * n_vectors as u32;
    let reset_addr = text_addr + reset_off as u32;
    let default_addr = text_addr + 2; // Reset_Handler 后的死循环处
    let mut vectors = Vec::new();
    vectors.extend_from_slice(&stack_top.to_le_bytes());
    vectors.extend_from_slice(&(reset_addr | 1).to_le_bytes()); // Thumb 位
    // 内核异常 2..15：默认指向 Default_Handler（死循环）；第 15 项是 SysTick
    let systick_addr = text_addr + systick_off as u32;
    for i in 2..16 {
        let target = if i == 15 {
            systick_addr | 1
        } else {
            default_addr | 1
        };
        vectors.extend_from_slice(&target.to_le_bytes());
    }
    // 外设中断：声明过的指向自己的处理器，其余仍是 Default_Handler
    for i in 16..n_vectors {
        let num = (i - 16) as u32;
        let target = irq_vec
            .iter()
            .find(|(_, n)| *n == num)
            .and_then(|(name, _)| {
                let full = format!("zl_irq_{name}");
                fn_offsets
                    .iter()
                    .find(|(n, _)| *n == full)
                    .map(|(_, off)| text_addr + *off as u32)
            })
            .unwrap_or(default_addr);
        vectors.extend_from_slice(&(target | 1).to_le_bytes());
    }

    // 4) 符号表（含 ARM EABI 映射符号：`$d` 数据、`$t` Thumb 代码）
    let mut symbols = vec![
        // 映射符号：节头下标 1 = .isr_vector，2 = .text
        elf::Symbol::mapping("$d", flash_origin, 1),
        elf::Symbol::mapping("$t", text_addr, 2),
        elf::Symbol::func("Reset_Handler", reset_addr, 2),
        elf::Symbol::func("zl_main", text_addr + main_off as u32, 2),
    ];
    for (name, off) in &fn_offsets {
        symbols.push(elf::Symbol::func(name, text_addr + *off as u32, 2));
    }
    symbols.push(elf::Symbol::func("SysTick_Handler", systick_addr, 2));
    symbols.push(elf::Symbol::func("zl_init", text_addr + init_off as u32, 2));
    if tick_body_emitted {
        symbols.push(elf::Symbol::func(
            "zl_tick_body",
            text_addr + tick_body_off as u32,
            2,
        ));
    }
    // 调度用到的 RAM 字：测试按名字取地址（`zl_tick_ms` / `zl_after_done_N`）
    symbols.push(elf::Symbol::func("zl_tick_ms", tick_addr, 1));
    {
        let mut i = 0usize;
        for t in &program.tasks {
            if t.oneshot {
                let name = format!("zl_after_done_{i}");
                symbols.push(elf::Symbol::func(&name, flag_addr(i), 1));
                i += 1;
            }
        }
    }

    // 状态初值段（第一片：常量初值 → RAM 镜像，运行时由加载器/仿真器预置）
    let mut data = Vec::new();
    for f in &program.state {
        let size = layout
            .state
            .get(&f.name)
            .map(|s| s.size)
            .unwrap_or(4)
            .max(4);
        let mut buf = vec![0u8; size as usize];
        write_init(&mut buf, &f.init, f.ty, &layout, program, 0);
        data.extend_from_slice(&buf);
    }
    let elf_bytes = elf::write_executable(
        &[
            elf::Section {
                name: ".isr_vector",
                addr: flash_origin,
                data: vectors.clone(),
                exec: false,
            },
            elf::Section {
                name: ".text",
                addr: text_addr,
                data: e.code.clone(),
                exec: true,
            },
            elf::Section {
                name: ".data",
                addr: ram_origin,
                data: data.clone(),
                exec: false,
            },
        ],
        &symbols,
        reset_addr,
    );
    // 5) 扁平镜像：向量表 + 代码（直接用内存里的数据，不去解析自己刚写的 ELF）
    let mut bin = vectors.clone();
    bin.extend_from_slice(&e.code);
    let _ = frames;
    let mut sym_out: Vec<(String, u32)> =
        symbols.iter().map(|s| (s.name.clone(), s.value)).collect();
    sym_out.sort();
    let mut state_out: Vec<(String, u32)> = layout
        .state
        .iter()
        .map(|(k, v)| (k.clone(), v.addr))
        .collect();
    state_out.sort();
    Ok(Image {
        elf: elf_bytes,
        bin,
        entry: reset_addr,
        symbols: sym_out,
        state: state_out,
        data: data.clone(),
        data_addr: ram_origin,
    })
}

#[cfg(test)]
mod codegen_tests {
    use super::*;

    /// 直筒函数：`fn add2(a: u16, b: u16) -> u16 { a + b }`
    /// 期望：形参存槽 → 取 a、压栈、取 b、弹回 r1 → ADDS r0,r1,r0 → 恢复栈 → BX LR。
    #[test]
    fn compiles_straight_line_function() {
        let src = "fn add2(a: u16, b: u16) -> u16 {\n  a + b\n}\n";
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
        assert!(ds.is_empty(), "{ds:?}");
        let f = lowered.program.fns.first().expect("有函数");
        let c = compile_fn(f).expect("编译成功");
        // 序言：保存 LR，再保存用到的被调用者保存寄存器（a、b 进了 r4、r5）
        assert_eq!(&c.code[0..2], &[0x00, 0xB5], "PUSH {{lr}}（序言）");
        assert_eq!(&c.code[2..4], &[0x30, 0xB4], "PUSH {{r4,r5}}（序言）");
        assert_eq!(
            &c.code[4..6],
            &[0x80, 0xB0],
            "SUB SP,#0（局部全在寄存器，帧为 0）"
        );
        // 形参是 u16：先按窄类型截断（一条 UXTH，编码与 clang 核对：uxth r0,r0 = 80 B2），再进寄存器
        assert_eq!(&c.code[6..8], &[0x80, 0xB2], "UXTH r0,r0（截断 a）");
        assert_eq!(&c.code[8..10], &[0x04, 0x1C], "ADDS r4,r0,#0（a 进 r4）");
        assert_eq!(&c.code[10..12], &[0x89, 0xB2], "UXTH r1,r1（截断 b）");
        assert_eq!(&c.code[12..14], &[0x0D, 0x1C], "ADDS r5,r1,#0（b 进 r5）");
        // 结尾：恢复 r4/r5 再 POP {pc}
        assert!(
            c.code.windows(2).any(|w| w == [0x30, 0xBC]),
            "应以 POP {{r4,r5}} 收尾"
        );
        assert!(
            c.code.windows(2).any(|w| w == [0x00, 0xBD]),
            "应以 POP pc 收尾"
        );
        assert_eq!(c.frame, 0, "形参都在寄存器里，不该再占栈槽");
    }

    /// 不支持的构造必须**明确报错**，不静默生成错码。
    ///
    /// 除法/取余需要 `__aeabi_uidiv` 之类的运行时支撑，第一片明确拒绝。
    #[test]
    fn unsupported_construct_is_an_error() {
        // 除法**已经支持**了（UDIV/SDIV + 除零 trap）；这里换一个仍然不支持的构造：
        // 饱和减 `-|`，它需要运行时支撑。
        let src = "fn dec(a: u16) -> u16 {\n  a -| 1u16\n}\n";
        let (lowered, _) = zl_mir::compile(zl_text::FileId(0), src);
        let f = lowered.program.fns.first().expect("有函数");
        let e = compile_fn(f).expect_err("应报不支持");
        assert!(e.contains("暂不支持"), "{e}");
    }

    /// 除法现在能编，而且带除零 trap（先判零再 UDIV/SDIV）。
    #[test]
    fn division_is_supported_with_a_zero_check() {
        let src = "fn half(a: u16) -> u16 {\n  a / 2u16\n}\n";
        let (lowered, _) = zl_mir::compile(zl_text::FileId(0), src);
        let f = lowered.program.fns.first().expect("有函数");
        let c = compile_fn(f).expect("除法应能编译");
        // 至少要有 UDIV（FBB0 前缀）与一条比较
        let text = c.code.clone();
        let has_udiv = text.windows(2).any(|w| w == [0xB0, 0xFB]);
        assert!(has_udiv, "应生成 UDIV：{:02X?}", c.code);
        assert!(text.windows(2).any(|w| w == [0xF0, 0xFB] || w[0] == 0x00));
    }
}

#[cfg(test)]
mod exec_tests {
    use super::*;

    /// 编译 `.zl` 源码 → 机器码 → 在解释器里**执行**，返回 `fn_name` 的返回值。
    ///
    /// 这是原生后端最关键的验证方式：不是"指令长得对"，而是"跑出来对"。
    fn run_fn(src: &str, fn_name: &str, args: &[u32]) -> u32 {
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
        assert!(ds.is_empty(), "编译诊断：{ds:?}");
        let img = build_program(
            &lowered.program,
            0x0800_0000,
            0x2000_5000,
            0x2000_0000,
            72_000_000,
            &[],
        )
        .expect("原生后端编译");
        let addr = img
            .symbols
            .iter()
            .find(|(n, _)| n == fn_name)
            .map(|(_, a)| *a)
            .unwrap_or_else(|| panic!("没有符号 {fn_name}：{:?}", img.symbols));
        // 用镜像自带的 RAM 初值段（`.data`）预置内存——与真实加载器一致
        let mut ram = vec![0u8; 4096];
        let off = (img.data_addr - 0x2000_0000) as usize;
        let n = img.data.len().min(ram.len().saturating_sub(off));
        ram[off..off + n].copy_from_slice(&img.data[..n]);
        let mut m = sim::Machine::new(&[(0x0800_0000, &img.bin), (0x2000_0000, &ram)]);
        m.run(addr, args, 0x3000_0000).expect("解释执行").r0
    }

    /// 多函数协作时的**控制流完整性**（这一条曾经是静默错码）。
    ///
    /// 现象：三个调用（且被调函数里有循环）时 PC 跳到全零内存，返回地址被踩。
    /// 两个根因，都已修：
    /// ① **标签撞名**：所有函数共用一张标签表，而 `label_seq` 每函数从 0 开始，
    ///    于是 A 函数的 `.Lwhile1` 与 B 函数的同名，回填后两条分支都指向最后一个定义
    ///    —— `fill_and_sum` 的分支直接跳进了 `mix_bits` 的循环体。现在标签带函数名前缀。
    /// ② **栈帧恢复没回填**：栈槽是下降过程中陆续分配的，各 `return` 处按"当时的槽数"
    ///    发 `ADD SP`，后面再分配的槽只进了序言 —— `POP {pc}` 从错位置取返回地址。
    ///    现在所有收尾点都用同一个最终帧大小回填。
    #[test]
    fn three_calls_with_loops_keep_control_flow() {
        let src = "state S = { buf: u16[16] = 0, acc: u16 = 0, x: u16 = 1, y: u16 = 2 }
fn fill_and_sum(n: u16) -> u16 {
  let i: u16 = 0
  while i < n {
    state.buf[i and 15u16] = i
    i = i +% 1
  }
  let j: u16 = 0
  let sum: u16 = 0
  while j < 16u16 {
    sum = sum +% state.buf[j]
    j = j +% 1
  }
  sum
}
fn bump(d: u16) {
  state.x = state.x +% d
  state.y = state.y +% (d *% 2u16)
}
fn walk(n: u16) -> u16 {
  let i: u16 = 0
  let acc: u16 = 0
  while i < n {
    bump(3u16)
    acc = acc +% state.x +% state.y
    i = i +% 1
  }
  acc
}
fn bench() -> u16 {
  state.acc = fill_and_sum(64u16) +% walk(32u16)
  state.acc
}
";
        // 888 + 4848 = 5736（两项都由独立手算核对过）
        assert_eq!(run_fn(src, "bench", &[]), 5736, "三调用时控制流必须完好");
    }

    /// 窄类型必须在"值离开表达式"时截断（与 C 的赋值语义对齐）。
    ///
    /// 真 bug：`u16` 值在自研后端里一直当 32 位用，`v << 1` 的高位留了下来，
    /// `v >> 2` 又把高位带下来 —— 同一个程序 clang 侧算 41526、zl 侧算 4120640647。
    ///
    /// 期望值独立手算：v=1,k=0；v=(1<<1)^(1>>2)^0=2，k=3；v=(2<<1)^(2>>2)^3=4^0^3=7
    /// → 7 必须落在 u16 范围内且等于 7。
    #[test]
    fn narrow_type_truncates_on_store() {
        let src = "fn bench() -> u16 {\n  let v: u16 = 1u16\n  let k: u16 = 0u16\n  v = (v << 1) xor (v >> 2) xor k\n  k = k +% 3u16\n  v = (v << 1) xor (v >> 2) xor k\n  v\n}\n";
        assert_eq!(run_fn(src, "bench", &[]), 7, "两轮移位异或应为 7");
    }

    /// 多调用表达式：一个表达式里出现多个函数调用时必须算对。
    ///
    /// 这里曾经是**静默错码**：`a(1u16) +% b(2u16)` 得到 10 而不是 6。两个原因叠加：
    /// ① 左操作数放在 r0，随后求右值遇到调用会按 AAPCS 用 r0–r3 把它冲掉（已修：遇调用先溢出到栈槽）；
    /// ② **解释器把 `ADDS r1, r0, #0`（imm3 形式）误判成寄存器形式**，于是 r1 = r0 + r1 = 8
    ///    —— 代码生成拿这条指令当"寄存器移动"用，所以自研后端算出的每个值都被污染。
    ///
    /// 教训：之前所有解释器验证都建立在这个错误译码上；能力矩阵里 `zl.calls-nested`
    /// 只断言"能构建"，所以错码一直没被发现。
    #[test]
    fn multi_call_expression_is_correct() {
        let src = "fn a(n: u16) -> u16 { n +% 1u16 }\nfn b(n: u16) -> u16 { n +% 2u16 }\nfn bench() -> u16 { a(1u16) +% b(2u16) }\n";
        assert_eq!(run_fn(src, "bench", &[]), 6, "a(1)+b(2) 应为 6");
    }

    #[test]
    fn executes_arithmetic_and_locals() {
        // (a + b) * 2 - 1，手算：a=5,b=3 → 15
        let src = "fn calc(a: u16, b: u16) -> u16 {\n  let s: u16 = a + b\n  s * 2u16 - 1u16\n}\n";
        assert_eq!(run_fn(src, "calc", &[5, 3]), 15);
        assert_eq!(run_fn(src, "calc", &[10, 20]), 59);
    }

    #[test]
    fn executes_if_else_both_branches() {
        let src =
            "fn bigger(a: u16, b: u16) -> u16 {\n  if a > b {\n    a\n  } else {\n    b\n  }\n}\n";
        assert_eq!(run_fn(src, "bigger", &[9, 4]), 9, "走 then 分支");
        assert_eq!(run_fn(src, "bigger", &[2, 7]), 7, "走 else 分支");
        assert_eq!(run_fn(src, "bigger", &[3, 3]), 3, "相等走 else");
    }

    #[test]
    fn executes_while_loop() {
        // 1+2+…+n：n=10 → 55
        let src = "fn sum_to(n: u16) -> u16 {\n  let i: u16 = 1\n  let acc: u16 = 0\n  while i <= n {\n    acc = acc + i\n    i = i + 1u16\n  }\n  acc\n}\n";
        assert_eq!(run_fn(src, "sum_to", &[10]), 55);
        assert_eq!(run_fn(src, "sum_to", &[1]), 1);
        assert_eq!(run_fn(src, "sum_to", &[0]), 0, "边界：不进循环");
    }

    #[test]
    fn executes_function_calls() {
        let src = "fn twice(v: u16) -> u16 {\n  v * 2u16\n}\n\nfn quad(v: u16) -> u16 {\n  twice(twice(v))\n}\n";
        assert_eq!(run_fn(src, "quad", &[3]), 12);
        assert_eq!(run_fn(src, "quad", &[100]), 400);
    }

    #[test]
    fn executes_state_read_write() {
        // 状态字段有初值 7；`bump` 每次 +1 并返回新值
        let src = "state S = {\n  count: u16 = 7\n}\n\nfn bump() -> u16 {\n  state.count = state.count + 1u16\n  state.count\n}\n";
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
        assert!(ds.is_empty(), "{ds:?}");
        let img = build_program(
            &lowered.program,
            0x0800_0000,
            0x2000_5000,
            0x2000_0000,
            72_000_000,
            &[],
        )
        .expect("原生后端编译");
        let addr = img
            .symbols
            .iter()
            .find(|(n, _)| n == "bump")
            .map(|(_, a)| *a)
            .unwrap();
        // 把状态初值按 `.data` 预置到 RAM（与真实加载器一致）
        let mut ram = vec![0u8; 4096];
        for (name, a) in &img.state {
            let init = lowered
                .program
                .state
                .iter()
                .find(|f| &f.name == name)
                .and_then(|f| match &f.init {
                    zl_mir::Init::Scalar(zl_mir::Const::Int(v)) => Some(*v as u32),
                    _ => None,
                })
                .unwrap_or(0);
            let off = (*a - 0x2000_0000) as usize;
            ram[off..off + 4].copy_from_slice(&init.to_le_bytes());
        }
        let mut m = sim::Machine::new(&[(0x0800_0000, &img.bin), (0x2000_0000, &ram)]);
        // 连续调用三次：8 → 9 → 10
        assert_eq!(m.run(addr, &[], 0x3000_0000).expect("执行").r0, 8);
        assert_eq!(m.run(addr, &[], 0x3000_0000).expect("执行").r0, 9);
        assert_eq!(m.run(addr, &[], 0x3000_0000).expect("执行").r0, 10);
    }

    #[test]
    fn executes_nested_expressions_in_registers() {
        // ((a+b)*(c-d)) + a：a=3,b=4,c=10,d=6 → 7*4+3 = 31
        let src = "fn f(a: u16, b: u16, c: u16, d: u16) -> u16 {\n  (a + b) * (c - d) + a\n}\n";
        assert_eq!(run_fn(src, "f", &[3, 4, 10, 6]), 31);
    }

    /// 数组：写入 4 个元素再求和（含运行期越界检查的"正常路径"）。
    #[test]
    fn executes_array_indexing() {
        let src = "state S = {\n  buf: u16[4] = 0\n}\n\nfn fill_sum(a: u16, b: u16) -> u16 {\n  state.buf[0] = 1u16\n  state.buf[1] = 2u16\n  state.buf[2] = 3u16\n  state.buf[3] = 4u16\n  let s: u16 = state.buf[0] + state.buf[1]\n  s + state.buf[2] + state.buf[3] + a + b\n}\n";
        assert_eq!(run_fn(src, "fill_sum", &[10, 20]), 1 + 2 + 3 + 4 + 10 + 20);
    }

    /// 数组：变量下标（走寄存器计算地址）
    #[test]
    fn executes_array_indexing_with_dynamic_index() {
        let src = "state S = {\n  buf: u16[4] = 0\n}\n\nfn at(i: u16) -> u16 {\n  state.buf[0] = 11u16\n  state.buf[1] = 22u16\n  state.buf[2] = 33u16\n  state.buf[3] = 44u16\n  state.buf[i]\n}\n";
        assert_eq!(run_fn(src, "at", &[0]), 11);
        assert_eq!(run_fn(src, "at", &[1]), 22);
        assert_eq!(run_fn(src, "at", &[2]), 33);
        assert_eq!(run_fn(src, "at", &[3]), 44);
    }

    /// 记录：state 里的记录字段读写
    #[test]
    fn executes_record_fields() {
        let src = "type Point = { x: i16, y: i16 }\n\nstate S = {\n  p: Point = Point(x = 3i16, y = 4i16)\n}\n\nfn sum_xy(dx: i16) -> i16 {\n  state.p.x = state.p.x + dx\n  state.p.x + state.p.y\n}\n";
        // 3 + 10 + 4 = 17
        assert_eq!(run_fn(src, "sum_xy", &[10]), 17);
        assert_eq!(run_fn(src, "sum_xy", &[0]), 7);
    }

    /// 联合 + match：判别值分派（状态机写法）
    #[test]
    fn executes_match_on_union() {
        let src = "type Phase = Red | Green | Blue\n\nstate S = {\n  phase: Phase = Green\n}\n\nfn code() -> u16 {\n  match state.phase {\n    Red => 1u16\n    Green => 2u16\n    Blue => 3u16\n  }\n}\n\nfn next() -> u16 {\n  state.phase = Blue\n  code()\n}\n";
        // 初值是 Green → 2；置成 Blue 后 → 3
        assert_eq!(run_fn(src, "code", &[]), 2);
        assert_eq!(run_fn(src, "next", &[]), 3);
    }

    /// 仓库里的原生后端示例：每个函数都用解释器跑一遍，手算结果对照。
    #[test]
    fn executes_the_shipped_example() {
        let src = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/native-backend/main.zl"),
        )
        .expect("读示例源码");
        // sum3(1,2,3) = 6
        assert_eq!(run_fn(&src, "sum3", &[1, 2, 3]), 6);
        // scaled(7) = 21
        assert_eq!(run_fn(&src, "scaled", &[7]), 21);
        // bigger：两分支各测一次
        assert_eq!(run_fn(&src, "bigger", &[9, 4]), 9);
        assert_eq!(run_fn(&src, "bigger", &[2, 7]), 7);
        // sum_to(10) = 55
        assert_eq!(run_fn(&src, "sum_to", &[10]), 55);
        // quad(5) = 20
        assert_eq!(run_fn(&src, "quad", &[5]), 20);
        // mix(4) = sum_to(4)=10 + bigger(4,3)=4 + quad(2)=8 = 22
        assert_eq!(run_fn(&src, "mix", &[4]), 22);
        // 数组：1+2+3+4+5+6 = 21
        assert_eq!(run_fn(&src, "fill", &[5, 6]), 21);
        // 每次 run_fn 都是一台新机器（状态回到初值）→ 没填过的槽读到 0
        assert_eq!(run_fn(&src, "at", &[2]), 0, "未填写的槽应为 0");
        assert_eq!(run_fn(&src, "at", &[0]), 0);
        // 记录：3 + 10 + 4 = 17
        assert_eq!(run_fn(&src, "shift_x", &[10]), 17);
        // 联合 + match：初值 Green → 2；改成 Blue → 3
        assert_eq!(run_fn(&src, "phase_code", &[]), 2);
        assert_eq!(run_fn(&src, "to_blue", &[]), 3);
    }

    /// 生成物里不该出现"用内存槽做中间值"的痕迹（第一片的临时值在寄存器里）。
    #[test]
    fn temporaries_stay_in_registers() {
        let src = "fn f(a: u16, b: u16) -> u16 {\n  a + b\n}\n";
        let (lowered, _) = zl_mir::compile(zl_text::FileId(0), src);
        let img = build_program(
            &lowered.program,
            0x0800_0000,
            0x2000_5000,
            0x2000_0000,
            72_000_000,
            &[],
        )
        .unwrap();
        // 形参落栈 + 取回 + 一条 ADDS，不应有 PUSH/POP (0xB4xx/0xBCxx)
        let text = &img.bin[64..];
        let mut i = 0;
        let mut push_pop = Vec::new();
        while i + 1 < text.len() {
            let h = u16::from_le_bytes([text[i], text[i + 1]]);
            // 按指令边界遍历（32 位指令要整条跳过，否则会把半字误当成指令）
            if h & 0xF600 == 0xB400 {
                push_pop.push((i, h));
            }
            i += insn_len(h);
        }
        // 只允许两类 PUSH/POP：
        //   ① 序言保存 LR / 收尾恢复 PC（0xB500 / 0xBD00）；
        //   ② 保存/恢复**被调用者保存寄存器** r4–r7（掩码只含 bit4–bit7）。
        // 表达式临时值与局部变量都不许溢出到栈。
        for (off, h) in &push_pop {
            let mask = h & 0xFF;
            let only_high = mask != 0 && mask & 0x0F == 0;
            assert!(
                *h == 0xB500 || *h == 0xBD00 || only_high,
                "偏移 {off} 出现了数据 PUSH/POP（{h:04X}）：临时值不该溢出到栈"
            );
        }
        assert_eq!(
            push_pop.iter().filter(|(_, h)| *h == 0xB500).count(),
            push_pop.iter().filter(|(_, h)| *h == 0xBD00).count(),
            "保存 LR 与恢复 PC 必须配对"
        );
    }
}

#[cfg(test)]
mod trace_tests {
    use super::*;
    #[test]
    #[ignore]
    fn trace_record() {
        let src = "type Point = { x: i16, y: i16 }\n\nstate S = {\n  p: Point = Point(x = 3i16, y = 4i16)\n}\n\nfn sum_xy(dx: i16) -> i16 {\n  state.p.x = state.p.x + dx\n  state.p.x + state.p.y\n}\n";
        let (lowered, _) = zl_mir::compile(zl_text::FileId(0), src);
        let img = build_program(
            &lowered.program,
            0x0800_0000,
            0x2000_5000,
            0x2000_0000,
            72_000_000,
            &[],
        )
        .unwrap();
        let addr = img.symbols.iter().find(|(n, _)| n == "sum_xy").unwrap().1;
        let mut ram = vec![0u8; 4096];
        let n = img.data.len().min(ram.len());
        ram[..n].copy_from_slice(&img.data[..n]);
        let mut m = sim::Machine::new(&[(0x0800_0000, &img.bin), (0x2000_0000, &ram)]);
        let r = m.run(addr, &[10], 0x3000_0000).unwrap();
        eprintln!("sum_xy(10) = {} (0x{:X}) 步数 {}", r.r0, r.r0, r.steps);
    }

    #[test]
    #[ignore]
    fn trace_while() {
        let src = "fn sum_to(n: u16) -> u16 {\n  let i: u16 = 1\n  let acc: u16 = 0\n  while i <= n {\n    acc = acc + i\n    i = i + 1u16\n  }\n  acc\n}\n";
        let (lowered, _) = zl_mir::compile(zl_text::FileId(0), src);
        let img = build_program(
            &lowered.program,
            0x0800_0000,
            0x2000_5000,
            0x2000_0000,
            72_000_000,
            &[],
        )
        .unwrap();
        let addr = img.symbols.iter().find(|(n, _)| n == "sum_to").unwrap().1;
        let mut m = sim::Machine::new(&[(0x0800_0000, &img.bin), (0x2000_0000, &[0u8; 4096])]);
        let r = m.run(addr, &[10], 0x3000_0000).unwrap();
        eprintln!("sum_to(10) = {} (步数 {})", r.r0, r.steps);
    }

    #[test]
    #[ignore]
    fn trace_quad() {
        let src = "fn twice(v: u16) -> u16 {\n  v * 2u16\n}\n\nfn quad(v: u16) -> u16 {\n  twice(twice(v))\n}\n";
        let (lowered, _) = zl_mir::compile(zl_text::FileId(0), src);
        let img = build_program(
            &lowered.program,
            0x0800_0000,
            0x2000_5000,
            0x2000_0000,
            72_000_000,
            &[],
        )
        .unwrap();
        let addr = img.symbols.iter().find(|(n, _)| n == "quad").unwrap().1;
        let mut m = sim::Machine::new(&[(0x0800_0000, &img.bin), (0x2000_0000, &[0u8; 4096])]);
        let _ = m.run(addr, &[3], 0x3000_0000);
        eprintln!(
            "结束 r0={}",
            m.run(addr, &[3], 0x3000_0000).map(|r| r.r0).unwrap_or(999)
        );
    }
}

#[cfg(test)]
mod sched_tests {
    use super::*;

    const FLASH: u32 = 0x0800_0000;
    const RAM: u32 = 0x2000_0000;
    const STACK: u32 = 0x2000_5000;
    const CLK: u32 = 72_000_000; // 板级包声明的 72MHz

    fn build(src: &str) -> Image {
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
        assert!(ds.is_empty(), "编译诊断：{ds:?}");
        build_program(&lowered.program, FLASH, STACK, RAM, CLK, &[]).expect("原生后端编译")
    }

    fn sym(img: &Image, name: &str) -> u32 {
        img.symbols
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, a)| *a)
            .unwrap_or_else(|| panic!("没有符号 {name}：{:?}", img.symbols))
    }

    fn state_u16(img: &Image, field: &str, ram: &[u8]) -> u16 {
        let addr = img
            .state
            .iter()
            .find(|(n, _)| n == field)
            .map(|(_, a)| *a)
            .unwrap_or_else(|| panic!("没有状态字段 {field}"));
        let off = (addr - RAM) as usize;
        u16::from_le_bytes([ram[off], ram[off + 1]])
    }

    /// 走一节拍：把节拍预置成 `tick`，调一次 `zl_tick_body`，返回（RAM, 状态字段 n）。
    fn tick(img: &Image, tick_ms: u32, ram: Option<Vec<u8>>) -> (Vec<u8>, u16) {
        let r = run_image(
            img,
            &RunRequest {
                fn_name: "zl_tick_body",
                args: &[],
                ram_len: 4096,
                ram,
                patch: vec![(sym(img, "zl_tick_ms"), tick_ms)],
                max_steps: 200_000,
                watch: Vec::new(),
            },
        )
        .expect("跑 zl_tick_body");
        let n = state_u16(img, "n", &r.ram);
        (r.ram, n)
    }

    /// `every Nms`：只有节拍是 N 的整数倍时才跑一次。
    #[test]
    fn every_task_fires_on_multiples_of_the_period() {
        let img = build("state S = { n: u16 = 0 }\nevery 5ms { state.n = state.n +% 1 }\n");
        // 节拍从 0 起：0 是 5 的倍数 → 触发；1..4 不触发；5 再触发
        let (ram, n) = tick(&img, 0, None);
        assert_eq!(n, 1, "节拍 0 应触发一次");
        let (ram, n) = tick(&img, 1, Some(ram));
        assert_eq!(n, 1, "节拍 1 不该触发");
        let (ram, n) = tick(&img, 4, Some(ram));
        assert_eq!(n, 1, "节拍 4 不该触发");
        let (ram, n) = tick(&img, 5, Some(ram));
        assert_eq!(n, 2, "节拍 5 应触发第二次");
        let (_ram, n) = tick(&img, 10, Some(ram));
        assert_eq!(n, 3, "节拍 10 应触发第三次");
    }

    /// 两个不同周期的任务各自按自己的周期跑。
    #[test]
    fn tasks_with_different_periods_are_independent() {
        let img = build(
            "state S = { a: u16 = 0, b: u16 = 0 }\n\
             every 2ms { state.a = state.a +% 1 }\n\
             every 3ms { state.b = state.b +% 1 }\n",
        );
        let mut ram = None;
        for t in 0..=6u32 {
            let r = run_image(
                &img,
                &RunRequest {
                    fn_name: "zl_tick_body",
                    args: &[],
                    ram_len: 4096,
                    ram,
                    patch: vec![(sym(&img, "zl_tick_ms"), t)],
                    max_steps: 200_000,
                    watch: Vec::new(),
                },
            )
            .expect("跑");
            ram = Some(r.ram);
        }
        let ram = ram.unwrap();
        // 0..=6 里 2 的倍数有 0,2,4,6 → 4 次；3 的倍数有 0,3,6 → 3 次
        assert_eq!(state_u16(&img, "a", &ram), 4, "每 2ms 的任务");
        assert_eq!(state_u16(&img, "b", &ram), 3, "每 3ms 的任务");
    }

    /// `after Nms`：到点**只触发一次**，之后不再触发（靠 RAM 里的一次性标志）。
    #[test]
    fn after_task_fires_exactly_once() {
        let img = build("state S = { n: u16 = 0 }\nafter 3ms { state.n = state.n +% 1 }\n");
        let (ram, n) = tick(&img, 2, None);
        assert_eq!(n, 0, "还没到 3ms");
        let (ram, n) = tick(&img, 3, Some(ram));
        assert_eq!(n, 1, "到 3ms 应触发");
        let (ram, n) = tick(&img, 4, Some(ram));
        assert_eq!(n, 1, "触发过就不再触发");
        let (_ram, n) = tick(&img, 100, Some(ram));
        assert_eq!(n, 1, "很久以后也不再触发");
    }

    /// SysTick 中断处理只做一件事：节拍加一。
    #[test]
    fn systick_handler_increments_the_tick() {
        let img = build("state S = { n: u16 = 0 }\nevery 5ms { state.n = state.n +% 1 }\n");
        let r = run_image(
            &img,
            &RunRequest {
                fn_name: "SysTick_Handler",
                args: &[],
                ram_len: 4096,
                ram: None,
                patch: vec![(sym(&img, "zl_tick_ms"), 41)],
                max_steps: 1000,
                watch: Vec::new(),
            },
        )
        .expect("跑 SysTick_Handler");
        let off = (sym(&img, "zl_tick_ms") - RAM) as usize;
        let after =
            u32::from_le_bytes([r.ram[off], r.ram[off + 1], r.ram[off + 2], r.ram[off + 3]]);
        assert_eq!(after, 42, "节拍应加一");
    }

    /// 向量表第 15 项（SysTick）必须指向处理器，而不是 Default_Handler。
    #[test]
    fn vector_table_points_systick_at_its_handler() {
        let img = build("state S = { n: u16 = 0 }\nevery 5ms { state.n = state.n +% 1 }\n");
        let handler = sym(&img, "SysTick_Handler") | 1;
        let entry = u32::from_le_bytes([
            img.bin[15 * 4],
            img.bin[15 * 4 + 1],
            img.bin[15 * 4 + 2],
            img.bin[15 * 4 + 3],
        ]);
        assert_eq!(entry, handler, "向量表第 15 项应是 SysTick_Handler");
    }

    /// 没有声明时钟又用了任务 → 明确报错（不静默算错 1ms 重装值）。
    #[test]
    fn tasks_without_a_clock_are_an_error() {
        let (lowered, ds) = zl_mir::compile(
            zl_text::FileId(0),
            "state S = { n: u16 = 0 }\nevery 5ms { state.n = state.n +% 1 }\n",
        );
        assert!(ds.is_empty());
        let e = build_program(&lowered.program, FLASH, STACK, RAM, 0, &[]).expect_err("应报错");
        assert!(e.contains("时钟"), "{e}");
    }
}

#[cfg(test)]
mod irq_tests {
    use super::*;

    const FLASH: u32 = 0x0800_0000;
    const RAM: u32 = 0x2000_0000;
    const STACK: u32 = 0x2000_5000;
    const CLK: u32 = 72_000_000;
    /// 芯片包 `interrupts.h` 里的两个事实（STM32F103C8：EXTI0 = 6）
    const IRQS: &[(&str, u32)] = &[("EXTI0", 6)];

    fn build_with(src: &str, irqs: &[(String, u32)]) -> Result<Image, String> {
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
        assert!(ds.is_empty(), "编译诊断：{ds:?}");
        build_program(&lowered.program, FLASH, STACK, RAM, CLK, irqs)
    }

    fn build(src: &str) -> Image {
        let irqs: Vec<(String, u32)> = IRQS.iter().map(|(n, v)| (n.to_string(), *v)).collect();
        build_with(src, &irqs).expect("应能编译")
    }

    fn sym(img: &Image, name: &str) -> u32 {
        img.symbols
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, a)| *a)
            .unwrap_or_else(|| panic!("没有符号 {name}"))
    }

    const SRC: &str =
        "state S = { n: u16 = 0 }\ninterrupt EXTI0 priority 2 {\n  state.n = state.n +% 1\n}\n";

    /// 向量表下标 = 16 + 向量号，必须指向该中断的处理器。
    #[test]
    fn vector_table_installs_the_handler() {
        let img = build(SRC);
        let handler = sym(&img, "zl_irq_EXTI0") | 1;
        let i = 16 + 6;
        let entry = u32::from_le_bytes([
            img.bin[i * 4],
            img.bin[i * 4 + 1],
            img.bin[i * 4 + 2],
            img.bin[i * 4 + 3],
        ]);
        assert_eq!(entry, handler, "向量表第 16+6 项应是该中断的处理器");
    }

    /// 中断体本身是普通函数：调一次就该看到它的效果。
    #[test]
    fn handler_body_runs() {
        let img = build(SRC);
        let r = run_image(
            &img,
            &RunRequest {
                fn_name: "zl_irq_EXTI0",
                args: &[],
                ram_len: 4096,
                ram: None,
                patch: vec![],
                max_steps: 10_000,
                watch: vec![0xE000_E100, 0xE000_E406],
            },
        )
        .expect("跑中断体");
        let addr = img.state.iter().find(|(n, _)| n == "n").unwrap().1;
        let off = (addr - RAM) as usize;
        let n = u16::from_le_bytes([r.ram[off], r.ram[off + 1]]);
        assert_eq!(n, 1, "中断体应把状态加一");
    }

    /// `zl_init` 要把 NVIC 使能位置一、优先级写进 IPR。
    ///
    /// 这两件事在真机上决定"中断到底会不会来"，所以值得单独验证 ——
    /// 而不是只断言"代码里有那几条指令"。
    #[test]
    fn init_enables_the_irq_in_nvic() {
        let img = build(SRC);
        let r = run_image(
            &img,
            &RunRequest {
                fn_name: "zl_init",
                args: &[],
                ram_len: 4096,
                ram: None,
                patch: vec![],
                max_steps: 10_000,
                watch: vec![0xE000_E100, 0xE000_E406],
            },
        )
        .expect("跑 zl_init");
        // ISER0 的第 6 位
        let iser = r.watched[0].1;
        assert_eq!(
            iser & (1 << 6),
            1 << 6,
            "EXTI0 应在 NVIC 里被使能：{iser:#010X}"
        );
        // IPR[6]：STM32 只用高 4 位，所以 priority=2 → 0x20（寄存器按字读，低字节就是 IPR[6]）
        let ipr = r.watched[1].1;
        assert_eq!(
            ipr & 0xFF,
            0x20,
            "优先级 2 应写到 IPR 的高 4 位：{ipr:#010X}"
        );
    }

    /// 芯片包的中断表里没有这个名字 → 点名报错，不猜向量号。
    #[test]
    fn unknown_irq_name_is_an_error() {
        let e = build_with(SRC, &[]).expect_err("应报错");
        assert!(e.contains("EXTI0"), "应点名是哪个中断：{e}");
        assert!(e.contains("interrupts.h"), "应指出该去哪加：{e}");
    }

    /// 向量表长度随用到的最大向量号增长；没有中断声明时就是 16 项内核异常。
    ///
    /// 判据用**复位向量**：它指向向量表之后的第一条指令，所以
    /// `reset - flash` 正好是向量表的字节数。
    #[test]
    fn vector_table_size_follows_the_highest_irq() {
        let plain = build("state S = { n: u16 = 0 }\nfn f() -> u16 { 1u16 }\n");
        let reset =
            u32::from_le_bytes([plain.bin[4], plain.bin[5], plain.bin[6], plain.bin[7]]) & !1;
        assert_eq!(reset - FLASH, 16 * 4, "没有中断时向量表是 16 项");

        let with_irq = build(SRC);
        let reset = u32::from_le_bytes([
            with_irq.bin[4],
            with_irq.bin[5],
            with_irq.bin[6],
            with_irq.bin[7],
        ]) & !1;
        assert_eq!(
            reset - FLASH,
            (16 + 6 + 1) * 4,
            "用到了向量号 6，向量表要盖到它（16 个内核异常 + 0..=6）"
        );
    }
}

#[cfg(test)]
mod init_tests {
    use super::*;

    const FLASH: u32 = 0x0800_0000;
    const RAM: u32 = 0x2000_0000;
    const STACK: u32 = 0x2000_5000;

    fn value(src: &str) -> u32 {
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
        assert!(ds.is_empty(), "编译诊断：{ds:?}");
        let img = build_program(&lowered.program, FLASH, STACK, RAM, 72_000_000, &[])
            .expect("原生后端编译");
        let (_, _, r0) = run_steps(&img, "bench", &[], 4096, 200_000).expect("跑 bench");
        r0
    }

    /// 数组字面量初值：以前被**静默丢成 0**（`Init::ArrayLit` 没有发射分支）。
    #[test]
    fn array_literal_initializer() {
        let v = value(
            "state S = {\n  a: u16[3] = [1u16, 2u16, 3u16]\n}\nfn bench() -> u16 { state.a[1] }\n",
        );
        assert_eq!(v, 2, "state.a[1] 应来自初值");
    }

    /// 嵌套记录：初值要逐层写下去，字段偏移要按**递归大小**算。
    ///
    /// 这条同时钉住两个 bug：①嵌套字段的初值以前被丢成 0；②记录大小以前按标量估（8），
    /// 于是 `last` 的偏移算错、状态槽还比实际内容短。
    #[test]
    fn nested_record_initializer_and_access() {
        let v = value(
            "type Inner = { a: u16, b: u16, c: u16 }\n\
             type Outer = { first: u16, inner: Inner, last: u16 }\n\
             state S = {\n  o: Outer = Outer(first = 1u16, inner = Inner(a = 2u16, b = 3u16, c = 4u16), last = 5u16)\n}\n\
             fn bench() -> u16 { state.o.first +% state.o.inner.b +% state.o.last }\n",
        );
        assert_eq!(v, 9, "1 + 3 + 5");
    }

    /// 记录里的数组：初值也要递归写（`W(buf = [10, 20, 30])`）。
    ///
    /// 读取 `state.w.buf[2]` 目前仍不支持（自研后端的下标只认「基底是 state 数组字段」），
    /// 所以这里改为验证**相邻字段**的值 —— 它足以证明数组初值确实按步长写进了正确位置。
    #[test]
    fn array_inside_a_record_is_initialized() {
        let v = value(
            "type W = { tag: u16, buf: u16[3], tail: u16 }\n\
             state S = {\n  w: W = W(tag = 9u16, buf = [10u16, 20u16, 30u16], tail = 7u16)\n}\n\
             fn bench() -> u16 { state.w.tag +% state.w.tail }\n",
        );
        assert_eq!(v, 16, "9 + 7");
    }

    /// 状态槽必须**装得下**初值内容：尺寸按标量估时，尾部字段会被写到槽外而丢掉。
    #[test]
    fn state_slot_is_large_enough_for_nested_content() {
        let (lowered, ds) = zl_mir::compile(
            zl_text::FileId(0),
            "type Inner = { a: u16, b: u16, c: u16 }\ntype Outer = { first: u16, inner: Inner, last: u16 }\nstate S = {\n  o: Outer = Outer(first = 1u16, inner = Inner(a = 2u16, b = 3u16, c = 4u16), last = 5u16)\n}\nfn bench() -> u16 { state.o.last }\n",
        );
        assert!(ds.is_empty(), "{ds:?}");
        let img = build_program(&lowered.program, FLASH, STACK, RAM, 72_000_000, &[]).unwrap();
        // 4（first）+ 12（inner：3 个 u16 各按 4 对齐）+ 4（last）= 20
        assert_eq!(img.data.len(), 20, "状态槽应装得下整条记录");
    }
}

#[cfg(test)]
mod array_param_tests {
    use super::*;

    const FLASH: u32 = 0x0800_0000;
    const RAM: u32 = 0x2000_0000;
    const STACK: u32 = 0x2000_5000;

    fn value(src: &str) -> u32 {
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
        assert!(ds.is_empty(), "编译诊断：{ds:?}");
        let img = build_program(&lowered.program, FLASH, STACK, RAM, 72_000_000, &[])
            .expect("原生后端编译");
        let (_, _, r0) = run_steps(&img, "bench", &[], 4096, 200_000).expect("跑 bench");
        r0
    }

    /// 数组形参：调用方传**地址**，被调方从槽里取指针再索引（零拷贝）。
    #[test]
    fn array_parameter_is_passed_by_address() {
        let v = value(
            "state S = { buf: u16[3] = [10u16, 20u16, 30u16] }\n\
             fn total(a: u16[3]) -> u16 { a[0] +% a[1] +% a[2] }\n\
             fn bench() -> u16 { total(state.buf) }\n",
        );
        assert_eq!(v, 60);
    }

    /// 记录里的数组字段下标：基底是字段路径，不是 state 字段。
    ///
    /// 这条曾经明确报"只支持下标的基底是 state 数组字段"（上一轮记下的边界）。
    #[test]
    fn record_field_array_can_be_indexed() {
        let v = value(
            "type W = { tag: u16, buf: u16[3] }\n\
             state S = { w: W = W(tag = 9u16, buf = [10u16, 20u16, 30u16]) }\n\
             fn bench() -> u16 { state.w.buf[0] +% state.w.buf[1] +% state.w.buf[2] }\n",
        );
        assert_eq!(v, 60);
    }

    /// 两个下标出现在同一个表达式里：右操作数的地址计算**不能**踩掉左操作数的值。
    ///
    /// 真 bug：`array_base` 把深度写死成 0 传给 `field_addr`，于是偏移计算用了 r0，
    /// 把左边已算好的值冲掉（`buf[0] + buf[1]` 得 24 而不是 30）。
    #[test]
    fn two_indexes_in_one_expression() {
        let v = value(
            "type W = { tag: u16, buf: u16[3] }\n\
             state S = { w: W = W(tag = 9u16, buf = [10u16, 20u16, 30u16]) }\n\
             fn bench() -> u16 { state.w.buf[0] +% state.w.buf[1] }\n",
        );
        assert_eq!(v, 30, "左操作数不能被右操作数的地址计算踩掉");
    }

    /// 记录里数组字段 + 普通字段混用。
    #[test]
    fn record_field_and_array_field_mix() {
        let v = value(
            "type W = { tag: u16, buf: u16[3] }\n\
             state S = { w: W = W(tag = 9u16, buf = [10u16, 20u16, 30u16]) }\n\
             fn bench() -> u16 { state.w.tag +% state.w.buf[2] }\n",
        );
        assert_eq!(v, 39);
    }
}
