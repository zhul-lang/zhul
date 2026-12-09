//! 极简 Thumb 解释器：**只为我们自己生成的指令**而写，用来在开发机上验证原生后端的语义。
//!
//! 本机是 x86，跑不了 ARM 机器码；用解释器执行生成的代码、对照预期结果
//! （以及 clang 后端在宿主档的可观测输出）能真正验证"生成的指令做对了事"，
//! 而不是只验证"指令长得对"。

use std::collections::HashMap;

/// 执行结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    /// `r0` 的值（返回值）。
    pub r0: u32,
    /// 执行的指令条数（防止死循环的护栏也要用）。
    pub steps: u64,
    /// 估算的执行周期数（见 `cycle_cost` 的说明）。
    pub cycles: u64,
}

/// 单条指令的**估算周期数**（一阶近似，不是周期精确模型）。
///
/// 为什么需要它：解释器一直只数"执行了多少条指令"，但真机时间不等于指令条数 ——
/// 例如把栈槽局部变量换成寄存器，指令数不变（都是一条），而 `LDR/STR` 在
/// Cortex-M3 上约 2 周期、`ADDS` 约 1 周期，真机是更快的。只按指令数看，
/// 这类优化会被误判成"没收益"甚至"更慢"。
///
/// 取值依据（ARMv7-M / Cortex-M3 指令时序的常见口径，取一阶近似）：
/// - 访存（`LDR`/`STR`/`LDRH`/`STRH`/`LDRB`/`STRB` 各种寻址）：2 周期
/// - `PUSH`/`POP`：1 + 寄存器个数
/// - `B`/`BL`：3 周期（含流水线冲刷）
/// - 其余（ALU/移位/扩展/分支未跳转）：1 周期
///
/// 这是**近似**：真实的访存等待、取指缓冲、分支预测都取决于存储系统与流水线状态。
/// 它的用途是做**同一后端内**的版本对比（改前 vs 改后），不是拿来做绝对性能承诺。
pub fn cycle_cost(h: u16) -> u64 {
    // PUSH/POP（1011 L 10 M reglist）
    if h & 0xF600 == 0xB400 {
        let n = (h & 0xFF).count_ones() as u64 + if h & 0x100 != 0 { 1 } else { 0 };
        return 1 + n;
    }
    // 分支（条件与无条件、16 位与 32 位前缀都算上）
    if h >> 12 == 0xD || h >> 12 == 0xE || h & 0xF800 == 0xE000 || h & 0xF800 == 0xF000 {
        return 3;
    }
    // 访存：字面量池、寄存器偏移、立即数偏移、SP 相对、半字/字节
    if (0x4800..=0x6FFF).contains(&h) || (0x7800..=0x9FFF).contains(&h) {
        return 2;
    }
    1
}

/// 解释器状态。
pub struct Machine {
    /// 内存（按地址索引；只分配用到的页）。
    mem: HashMap<u32, u8>,
    /// r0–r15。
    regs: [u32; 16],
    /// APSR：N Z C V。
    flags: (bool, bool, bool, bool),
    /// 指令条数上限。
    pub max_steps: u64,
    /// 已执行条数。
    pub steps: u64,
    /// 估算的周期数（一阶近似，见 `cycle_cost`）。
    pub cycles: u64,
    /// 返回哨兵（`setup` 记下来，`run` 用它判断"函数返回了"）。
    sentinel: u32,
    /// `IT` 块状态（`firstcond:mask`，见 ARMv7-M 的 ITSTATE）。
    ///
    /// 为什么必须有它：`it eq` 的编码是 `0xBF08`，而**提示类指令**（NOP/WFE…）也在
    /// `0xBFxx` 里。以前整段 `0xBFxx` 被当成无操作 ⇒ IT 块内的指令**无条件执行**，
    /// 条件为假时也算一遍（静默算错）。clang 在 `if`/`&&`/`||` 里大量用它。
    it_state: u8,
}

impl Machine {
    /// 新建并装载代码/数据（`seg` 为 `(地址, 字节)`）。
    pub fn new(segments: &[(u32, &[u8])]) -> Self {
        let mut mem = HashMap::new();
        for (addr, bytes) in segments {
            for (i, b) in bytes.iter().enumerate() {
                mem.insert(*addr + i as u32, *b);
            }
        }
        let mut regs = [0u32; 16];
        regs[13] = 0x2000_5000; // 默认栈顶（RAM 末尾；测试可按需改）
        Self {
            mem,
            regs,
            flags: (false, false, false, false),
            max_steps: 200_000,
            steps: 0,
            cycles: 0,
            sentinel: 0,
            it_state: 0,
        }
    }

    /// 取一段内存的快照（`origin` 起 `len` 字节）。
    ///
    /// 仿真器把内存存成稀疏表，**外部拿不到它的内部状态**——想断言"跑到最后 RAM 里是什么"
    /// （状态字段、节拍计数器、一次性任务标志）就得靠这个。
    pub fn ram_snapshot(&self, origin: u32, len: u32) -> Vec<u8> {
        (0..len)
            .map(|i| *self.mem.get(&(origin + i)).unwrap_or(&0))
            .collect()
    }

    /// 读一个字（小端）——给"想检查某个寄存器地址"的调用方用。
    pub fn read_word_public(&self, addr: u32) -> u32 {
        self.read_word(addr)
    }

    /// 读一个寄存器（`0`–`15` = `r0`–`r15`），**不**做 PC 的 `+4` 修正。
    ///
    /// 为什么需要它：**AAPCS 的返回值不总在 `r0`** —— 64 位返回值在 `r0:r1`
    ///（小端：r0 = 低 32 位），`__aeabi_uldivmod` 这类还把余数放在 `r2:r3`。
    /// `Ran` 只回传 `r0`，所以想断言"64 位商对不对"就必须能读别的寄存器。
    pub fn reg_raw(&self, i: usize) -> u32 {
        self.regs[i]
    }

    /// 读半字（小端）。
    fn read_half(&self, addr: u32) -> u16 {
        let lo = *self.mem.get(&addr).unwrap_or(&0) as u16;
        let hi = *self.mem.get(&(addr + 1)).unwrap_or(&0) as u16;
        lo | (hi << 8)
    }

    /// 读字（小端）。
    fn read_word(&self, addr: u32) -> u32 {
        (self.read_half(addr) as u32) | ((self.read_half(addr + 2) as u32) << 16)
    }

    /// 写字节。
    fn write_byte(&mut self, addr: u32, v: u8) {
        self.mem.insert(addr, v);
    }

    /// 写半字。
    fn write_half(&mut self, addr: u32, v: u16) {
        self.write_byte(addr, v as u8);
        self.write_byte(addr + 1, (v >> 8) as u8);
    }

    /// 写字。
    fn write_word(&mut self, addr: u32, v: u32) {
        self.write_half(addr, v as u16);
        self.write_half(addr + 2, (v >> 16) as u16);
    }

    /// 读寄存器值（PC 读出来是当前指令地址 + 4，与硬件一致）。
    fn reg(&self, r: usize) -> u32 {
        if r == 15 {
            self.regs[15] + 4
        } else {
            self.regs[r]
        }
    }

    /// 写寄存器。
    fn set(&mut self, r: usize, v: u32) {
        self.regs[r] = v;
    }

    /// 按条件码判断。
    fn cond_holds(&self, cond: u32) -> bool {
        let (n, z, c, v) = self.flags;
        match cond {
            0 => z,             // EQ
            1 => !z,            // NE
            2 => c,             // CS/HS
            3 => !c,            // CC/LO
            4 => n,             // MI
            5 => !n,            // PL
            6 => v,             // VS
            7 => !v,            // VC
            8 => c && !z,       // HI
            9 => !c || z,       // LS
            10 => n == v,       // GE
            11 => n != v,       // LT
            12 => !z && n == v, // GT
            13 => z || n != v,  // LE
            14 => true,         // AL（Thumb 的条件分支编码里 1110 就是无条件）
            _ => panic!("不支持的条件码 {cond}"),
        }
    }

    /// 设置 N/Z 标志（逻辑与移位运算）。
    fn set_nz(&mut self, v: u32) {
        self.flags = ((v >> 31) & 1 == 1, v == 0, self.flags.2, self.flags.3);
    }

    /// 加法并设标志。
    fn add_flags(&mut self, a: u32, b: u32, carry_in: bool) -> u32 {
        let (r1, c1) = a.overflowing_add(b);
        let (r, c2) = r1.overflowing_add(carry_in as u32);
        let c = c1 || c2;
        let v = ((a ^ r) & (b ^ r)) >> 31 == 1;
        self.flags = ((r >> 31) & 1 == 1, r == 0, c, v);
        r
    }

    /// 设置全部标志（NZCV）——`ADC`/`SBC` 这类既算结果又要进位的用。
    fn set_flags(&mut self, n: bool, z: bool, c: bool, v: bool) {
        self.flags = (n, z, c, v);
    }

    /// 逻辑/移位类：置 N/Z，C 由移位器给（S=1 时），V 不变。
    fn set_nz_with_carry(&mut self, v: u32, carry: bool) {
        self.flags = ((v >> 31) & 1 == 1, v == 0, carry, self.flags.3);
    }

    /// Thumb-2 的 12 位立即数展开（ARMv7-M `ThumbExpandImm`）+ 它带出的进位。
    ///
    /// 返回 `(imm32, carry_out)`：`carry_out` 只在 S=1 的逻辑运算里进 APSR.C。
    fn thumb_expand_imm(imm12: u32, old_carry: bool) -> (u32, bool) {
        if (imm12 >> 10) & 3 == 0 {
            let imm8 = imm12 & 0xFF;
            match (imm12 >> 8) & 3 {
                0 => (imm8, old_carry),
                1 => (imm8 << 16, imm8 & 0x80 != 0),
                2 => ((imm8 << 24) | (imm8 << 8), imm8 & 0x80 != 0),
                _ => {
                    let v = (imm8 << 24) | (imm8 << 16) | (imm8 << 8) | imm8;
                    (v, imm8 & 0x80 != 0)
                }
            }
        } else {
            let unrotated = 0x80u32 | (imm12 & 0x7F);
            let rot = (imm12 >> 7) & 0x1F;
            if rot == 0 {
                (unrotated, unrotated & 0x8000_0000 != 0)
            } else {
                let v = unrotated.rotate_right(rot);
                (v, v & 0x8000_0000 != 0)
            }
        }
    }

    /// 寄存器移位（含进位输出）。`type`：0 LSL / 1 LSR / 2 ASR / 3 ROR（amount=0 时是 RRX）。
    fn shift_carry(value: u32, type_: u32, amount: u32, carry_in: bool) -> (u32, bool) {
        match type_ {
            0 => {
                if amount == 0 {
                    (value, carry_in)
                } else if amount < 32 {
                    (value << amount, (value >> (32 - amount)) & 1 == 1)
                } else if amount == 32 {
                    (0, value & 1 == 1)
                } else {
                    (0, false)
                }
            }
            1 => {
                if amount == 0 {
                    (value, carry_in)
                } else if amount < 32 {
                    (value >> amount, (value >> (amount - 1)) & 1 == 1)
                } else if amount == 32 {
                    (0, value >> 31 == 1)
                } else {
                    (0, false)
                }
            }
            2 => {
                let a = if amount == 0 { 32 } else { amount };
                if a >= 32 {
                    let fill = if value >> 31 == 1 { 0xFFFF_FFFF } else { 0 };
                    (fill, value >> 31 == 1)
                } else {
                    (((value as i32) >> a) as u32, (value >> (a - 1)) & 1 == 1)
                }
            }
            _ => {
                if amount == 0 {
                    // RRX：33 位旋转，进位进来、最低位出去
                    ((value >> 1) | ((carry_in as u32) << 31), value & 1 == 1)
                } else {
                    let a = amount & 31;
                    if a == 0 {
                        (value, value >> 31 == 1)
                    } else {
                        (value.rotate_right(a), (value >> (a - 1)) & 1 == 1)
                    }
                }
            }
        }
    }

    /// 减法并设标志。
    fn sub_flags(&mut self, a: u32, b: u32) -> u32 {
        self.add_flags(a, !b, true)
    }

    /// 预置入口、实参与返回哨兵 —— `run` 的第一步。
    ///
    /// 单独暴露出来是为了让调用方能**自己单步**：例如"跑到某个外设寄存器被写为止"
    /// （`run` 只能跑到步数上限，然后靠 `max_steps` 截断 —— 那样失败信息只是
    /// "跑了 N 步"，看不出是没走到还是走错了）。见 `crates/zl/tests/gpio_input.rs`。
    pub fn setup(&mut self, entry: u32, args: &[u32], sentinel: u32) {
        for (i, a) in args.iter().enumerate() {
            self.regs[i] = *a;
        }
        self.regs[14] = sentinel | 1;
        self.regs[15] = entry & !1;
        self.sentinel = sentinel;
        self.it_state = 0; // 函数入口不在 IT 块里
    }

    /// 执行直到 `bx lr` 返回哨兵（`lr` 预置为 `sentinel`）。
    pub fn run(&mut self, entry: u32, args: &[u32], sentinel: u32) -> Result<Ran, String> {
        self.setup(entry, args, sentinel);
        loop {
            if self.regs[15] == (self.sentinel & !1) {
                return Ok(Ran {
                    r0: self.regs[0],
                    steps: self.steps,
                    cycles: self.cycles,
                });
            }
            if self.steps >= self.max_steps {
                return Err(format!("执行超过 {} 步（疑似死循环）", self.max_steps));
            }
            self.step()?;
        }
    }

    /// **异步调用**（模拟一次中断）：存下全部寄存器/标志 → 跳到 `entry` → 跑到返回哨兵 → 原样还原。
    ///
    /// 为什么必须有它：解释器里没有中断控制器，而真机档的节拍 `zl_tick_ms` **只**由
    /// SysTick 中断推进 —— 不注入中断，"节拍推进时主循环还跑不跑"这件事在解释器里
    /// 根本观察不到（只能观察到上电第一轮）。有了它就能把"中断在跑、主循环却停住"
    /// 这一类 bug 在开发机上真跑出来。
    ///
    /// 只做两件事：换 PC、保/还上下文（AAPCS 的 caller-saved 寄存器、APSR、ITSTATE、
    /// SP、LR）。**不**模拟 NVIC 的入栈/优先级/尾链 —— 那些是芯片行为，不属于这里要
    /// 验证的运行时语义；被打断的代码看到的寄存器与标志与中断前**逐位相同**。
    ///
    /// `steps`/`cycles` 连续累计（中断里花掉的周期也算仿真时间）。
    pub fn call_async(&mut self, entry: u32, sentinel: u32) -> Result<(), String> {
        let saved_regs = self.regs;
        let saved_flags = self.flags;
        let saved_it = self.it_state;
        let saved_sentinel = self.sentinel;
        self.regs[14] = sentinel | 1;
        self.regs[15] = entry & !1;
        self.it_state = 0; // ISR 入口不在 IT 块里
        self.sentinel = sentinel;
        while self.regs[15] != (sentinel & !1) {
            if self.steps >= self.max_steps {
                self.regs = saved_regs;
                self.flags = saved_flags;
                self.it_state = saved_it;
                self.sentinel = saved_sentinel;
                return Err(format!("异步调用超过 {} 步（疑似死循环）", self.max_steps));
            }
            if let Err(e) = self.step() {
                let at = format!("{}（异步入口 0x{entry:08X}，第 {} 步）", e, self.steps);
                self.regs = saved_regs;
                self.flags = saved_flags;
                self.it_state = saved_it;
                self.sentinel = saved_sentinel;
                return Err(at);
            }
        }
        self.regs = saved_regs;
        self.flags = saved_flags;
        self.it_state = saved_it;
        self.sentinel = saved_sentinel;
        Ok(())
    }

    /// 单步执行。
    pub fn step(&mut self) -> Result<(), String> {
        self.steps += 1;
        let pc = self.regs[15];
        self.cycles += cycle_cost(self.read_half(pc));
        if std::env::var("ZL_SIM_TRACE").is_ok() && self.steps <= 200 {
            let h = self.read_half(pc);
            eprintln!(
                "[sim] {:>3} pc={:08X} h={:04X} r0={:08X} r1={:08X} r2={:08X} r3={:08X} sp={:08X} lr={:08X}",
                self.steps,
                pc,
                h,
                self.regs[0],
                self.regs[1],
                self.regs[2],
                self.regs[3],
                self.regs[13],
                self.regs[14]
            );
        }
        let h1 = self.read_half(pc);
        // 32 位指令的前缀是 **11101 / 11110 / 11111**（`h1 >= 0xE800`）。
        // 以前只判了后两种，于是 `0xE800..0xEFFF` 那一整段（`sub.w`/`add.w` 寄存器形式、
        // LDRD/STRD…）被当成 16 位指令执行 —— 又是一处"静默算错"。
        let wide = h1 >= 0xE800;
        // ── `IT` 块：本条的**条件**来自 ITSTATE，指令自己不带条件 ──
        //
        // 在 IT 块里，无论条件成不成立，PC 都要前进（不成立时"执行"等价于跳过），
        // 而且每条之后都要推进 ITSTATE（ARMv7-M 的 `AdvanceITState`）。
        if self.it_state != 0 {
            let cond = (self.it_state >> 4) as u32;
            let pass = self.cond_holds(cond);
            self.regs[15] = pc + if wide { 4 } else { 2 };
            if self.it_state & 0x07 == 0 {
                self.it_state = 0;
            } else {
                let low = ((self.it_state & 0x1F) << 1) & 0x1F;
                self.it_state = (self.it_state & 0xE0) | low;
            }
            if !pass {
                return Ok(());
            }
            return if wide {
                self.exec_wide(h1, self.read_half(pc + 2), pc)
            } else {
                self.exec_16(h1, pc)
            };
        }
        self.regs[15] = pc + 2;
        // CPSID / CPSIE（1011 0110 011x 0010）：关/开中断。
        // 解释器是单线程的，没有可抢占的中断，所以按"无操作"处理 ——
        // 这样临界区里的语句照样会被执行与验证。
        if h1 & 0xFFF0 == 0xB670 || h1 & 0xFFF0 == 0xB660 {
            return Ok(());
        }

        // ── 32 位指令（高 5 位是 11101/11110/11111） ──
        if wide {
            let h2 = self.read_half(pc + 2);
            self.regs[15] = pc + 4;
            return self.exec_wide(h1, h2, pc);
        }
        self.exec_16(h1, pc)
    }

    /// 32 位指令：`MOVW`/`MOVT`/`B`/`BL`（本后端只发这些）。
    fn exec_wide(&mut self, h1: u16, h2: u16, pc: u32) -> Result<(), String> {
        let op = h1 >> 11;
        // MRS / MSR（F3EF / F380 组）：读/写特殊寄存器。
        // 解释器里没有中断状态可读写，按"无操作"处理（临界区语义靠指令结构验证）。
        if h1 & 0xFFF0 == 0xF3E0 || h1 & 0xFFF0 == 0xF380 {
            return Ok(());
        }
        // 除法与乘减（Thumb-2）：`UDIV`/`SDIV`/`MLS`
        // `udiv Rd,Rn,Rm` = FBB0 F000 | Rn<<16 | Rd<<8 | F0 | Rm
        if h1 & 0xFFF0 == 0xFBB0 && (h2 & 0xF0F0) == 0xF0F0 {
            let rn = (h1 & 0xF) as usize;
            let rd = ((h2 >> 8) & 0xF) as usize;
            let rm = (h2 & 0xF) as usize;
            let (a, b) = (self.reg(rn), self.reg(rm));
            if b == 0 {
                return Err("除零（UDIV）".to_string());
            }
            self.set(rd, a / b);
            return Ok(());
        }
        if h1 & 0xFFF0 == 0xFB90 && (h2 & 0xF0F0) == 0xF0F0 {
            let rn = (h1 & 0xF) as usize;
            let rd = ((h2 >> 8) & 0xF) as usize;
            let rm = (h2 & 0xF) as usize;
            let (a, b) = (self.reg(rn) as i32, self.reg(rm) as i32);
            if b == 0 {
                return Err("除零（SDIV）".to_string());
            }
            self.set(rd, a.wrapping_div(b) as u32);
            return Ok(());
        }
        if h1 & 0xFFF0 == 0xFB00 && (h2 & 0x00F0) == 0x0000 {
            // **MLA / MUL**：`1111 1011 0000 Rn Ra Rd 0000 Rm`。
            // `Ra == 0b1111` 就是 **MUL**（不累加）—— 这不是可选优化，是架构规定：
            // 以前这里一律按 `MLS`（`Ra - Rn*Rm`）算，于是 `mul r2, r0, r7`
            // 变成了 `PC+4 - r0*r7`（**静默算错**，不报错也不跑飞）。
            // 它的杀伤面很宽：clang 把 `x % 常量 == 0` 编成 `mul; ror; cmp; bhi`
            //（本仓库每一处 `every Nms` 的周期判断都是它），所以解释器里
            // **周期任务的触发判断整个是错的**。
            // 编码依据（`llvm-mc -triple=thumbv7m`）：`mul r2,r0,r7` = FB00 F207（Ra=0xF）、
            // `mla r2,r0,r7,r1` = FB00 1207（Ra=1）。
            let rn = (h1 & 0xF) as usize;
            let ra = ((h2 >> 12) & 0xF) as usize;
            let rd = ((h2 >> 8) & 0xF) as usize;
            let rm = (h2 & 0xF) as usize;
            let product = self.reg(rn).wrapping_mul(self.reg(rm));
            let v = if ra == 0xF {
                product
            } else {
                self.reg(ra).wrapping_add(product)
            };
            self.set(rd, v);
            return Ok(());
        }
        if h1 & 0xFFF0 == 0xFB00 && (h2 & 0x00F0) == 0x0010 {
            // `MLS Rd, Rn, Rm, Ra`：与 MLA 只差 bit[4]
            // （`mls r2,r0,r7,r1` = FB00 1217）。
            let rn = (h1 & 0xF) as usize;
            let ra = ((h2 >> 12) & 0xF) as usize;
            let rd = ((h2 >> 8) & 0xF) as usize;
            let rm = (h2 & 0xF) as usize;
            let v = self
                .reg(ra)
                .wrapping_sub(self.reg(rn).wrapping_mul(self.reg(rm)));
            self.set(rd, v);
            return Ok(());
        }

        // MOVW/MOVT：`11110 i 10 0100 imm4` / `11110 i 10 1100 imm4`
        //
        // **判别位是 bits[9:4] 这 6 位，不是 bits[8:4] 这 5 位**：只取 5 位会把
        // bit9 丢掉，于是 `orr r1, r1, #0x10000`（0xF441，bits[9:4]=000100）被当成
        // `movw`，寄存器被写成立即数 —— 后面读 RCC 的代码全错。
        // 这是拿**整份 clang 固件**跑解释器时才暴露的（自研后端不发这条编码）。
        if op == 0b11110 && (h1 >> 4) & 0x3F == 0b100100 {
            let rd = ((h2 >> 8) & 0xF) as usize;
            let imm = movw_imm(h1, h2);
            self.set(rd, imm as u32);
            return Ok(());
        }
        if op == 0b11110 && (h1 >> 4) & 0x3F == 0b101100 {
            let rd = ((h2 >> 8) & 0xF) as usize;
            let imm = movw_imm(h1, h2) as u32;
            let v = (self.regs[rd] & 0xFFFF) | (imm << 16);
            self.set(rd, v);
            return Ok(());
        }
        // B T3 / BL：`11110 S imm10` + `10 J1 1 J2 imm11`（B）/ `11 J1 1 J2 imm11`（BL）。
        //
        // **必须按第二半字判**：`op == 0b11110` 覆盖了**绝大多数** Thumb-2 编码
        // （BFI/BFC、UBFX/SBFX、AND/BIC/ORR…）。以前这里不看第二半字，任何没被上面几条
        // 认出来的 32 位指令都会被**当成分支执行** —— PC 跳到 0x08f623c8 这种野地址，
        // 解释器却一声不吭（"跑飞但看起来在跑"）。这条是拿**整份 clang 固件**喂它才暴露的。
        let is_b_t4 = (h2 & 0xD000) == 0x9000;
        let is_bl_t1 = (h2 & 0xD000) == 0xD000;
        if op == 0b11110 && (is_b_t4 || is_bl_t1) {
            let off = branch_off(h1, h2, is_bl_t1);
            if is_bl_t1 {
                self.set(14, (pc + 4) | 1);
            }
            self.set(15, (pc as i64 + 4 + off as i64) as u32);
            return Ok(());
        }
        // B<cond>.W（T3）：`1111 0 S cond imm6` + `10 J1 0 J2 imm11`
        //   （`B.W`/`BL` 的 h2 是 `1x…1…`、有条件的是 `10J1 0 J2`；两者靠第二半字分）
        if (h1 & 0xF800) == 0xF000 && (h2 & 0xD000) == 0x8000 {
            let sbit = ((h1 >> 10) & 1) as u32;
            let cond = ((h1 >> 6) & 0xF) as u32;
            let imm6 = (h1 & 0x3F) as u32;
            let j1 = ((h2 >> 13) & 1) as u32;
            let j2 = ((h2 >> 11) & 1) as u32;
            let imm11 = (h2 & 0x7FF) as u32;
            if cond >= 0b1110 {
                return Err(format!("非法的 B<cond>.W 条件码 {cond} @0x{pc:08X}"));
            }
            let val = (sbit << 20) | (j2 << 19) | (j1 << 18) | (imm6 << 12) | (imm11 << 1);
            let off = ((val << 11) as i32) >> 11; // 从第 20 位符号扩展
            if self.cond_holds(cond) {
                self.set(15, (pc as i32 + 4 + off) as u32);
            }
            return Ok(());
        }
        // Data-processing（modified immediate）T2：`1111 0 i 0 op(4) S Rn` + `0 imm3 Rd imm8`
        //   op：0 AND 1 BIC 2 ORR 3 ORN 4 EOR 8 ADD 10 ADC 11 SBC 13 SUB 14 RSB；
        //   `Rn = 1111` 时是 MOV/MVN。clang 的 `and.w/orr.w/add.w/mov.w` 都在这组。
        if (h1 & 0xFA00) == 0xF000 && (h2 & 0x8000) == 0 {
            let i = ((h1 >> 10) & 1) as u32;
            let op = ((h1 >> 5) & 0xF) as u32;
            let setflags = (h1 >> 4) & 1 != 0;
            let rn = (h1 & 0xF) as usize;
            let imm3 = ((h2 >> 12) & 0x7) as u32;
            let rd = ((h2 >> 8) & 0xF) as usize;
            let imm8 = (h2 & 0xFF) as u32;
            let imm12 = (i << 11) | (imm3 << 8) | imm8;
            let (imm, imm_carry) = Self::thumb_expand_imm(imm12, self.flags.2);
            let a = if rn == 0xF { 0 } else { self.reg(rn) };
            let cin = self.flags.2;
            let v_old = self.flags.3;
            let (val, carry, vflag) = match op {
                0x0 => (a & imm, imm_carry, v_old),  // AND / TST
                0x1 => (a & !imm, imm_carry, v_old), // BIC
                0x2 => (if rn == 0xF { imm } else { a | imm }, imm_carry, v_old), // ORR / MOV
                0x3 => (if rn == 0xF { !imm } else { a | !imm }, imm_carry, v_old), // ORN / MVN
                0x4 => (a ^ imm, imm_carry, v_old),  // EOR / TEQ
                0x8 => add_two(a, imm, false),       // ADD / CMN
                0xA => add_two(a, imm, cin),         // ADC
                0xB => add_two(a, !imm, cin),        // SBC
                0xD => sub_two(a, imm),              // SUB / CMP
                0xE => sub_two(imm, a),              // RSB
                other => {
                    return Err(format!(
                        "不支持的 modified-immediate op={other:#x}：{h1:04X} {h2:04X} @0x{pc:08X}"
                    ));
                }
            };
            if setflags || rd == 0xF {
                self.set_flags(val >> 31 == 1, val == 0, carry, vflag);
            }
            if rd != 0xF {
                self.set(rd, val);
            }
            return Ok(());
        }
        // Data-processing（register）T2：`1110 1010 op(4) S Rn` + `0 imm3 Rd imm2 type Rm`
        //   （`cmp.w`/`tst.w`/`mov.w`/`mvn.w` 是同组的 Rd=1111 / Rn=1111 形态）
        if (h1 & 0xFE00) == 0xEA00 && (h2 & 0x8000) == 0 {
            let op = ((h1 >> 5) & 0xF) as u32;
            let setflags = (h1 >> 4) & 1 != 0;
            let rn = (h1 & 0xF) as usize;
            let imm3 = ((h2 >> 12) & 0x7) as u32;
            let rd = ((h2 >> 8) & 0xF) as usize;
            let imm2 = ((h2 >> 6) & 0x3) as u32;
            let type_ = ((h2 >> 4) & 0x3) as u32;
            let rm = (h2 & 0xF) as usize;
            let amount = (imm3 << 2) | imm2;
            let (rhs, rhs_carry) = Self::shift_carry(self.reg(rm), type_, amount, self.flags.2);
            let a = if rn == 0xF { 0 } else { self.reg(rn) };
            let cin = self.flags.2;
            let v_old = self.flags.3;
            let (val, carry, vflag) = match op {
                0x0 => {
                    (a & rhs, rhs_carry, v_old) // AND / TST
                }
                0x1 => (a & !rhs, rhs_carry, v_old), // BIC
                0x2 => (if rn == 0xF { rhs } else { a | rhs }, rhs_carry, v_old), // ORR / MOV
                0x3 => (if rn == 0xF { !rhs } else { a | !rhs }, rhs_carry, v_old), // ORN / MVN
                0x4 => (a ^ rhs, rhs_carry, v_old),  // EOR / TEQ
                0x8 => add_two(a, rhs, false),       // ADD / CMN
                0xA => add_two(a, rhs, cin),         // ADC
                0xB => add_two(a, !rhs, cin),        // SBC
                0xD => sub_two(a, rhs),              // SUB / CMP
                0xE => sub_two(rhs, a),              // RSB
                other => {
                    return Err(format!(
                        "不支持的 register op={other:#x}：{h1:04X} {h2:04X} @0x{pc:08X}"
                    ));
                }
            };
            if setflags || rd == 0xF {
                self.set_flags(val >> 31 == 1, val == 0, carry, vflag);
            }
            if rd != 0xF {
                self.set(rd, val);
            }
            return Ok(());
        }
        // Shift（register）T2：`1111 1010 op2(2) S Rn` + `1111 0000 Rd 0000 Rm`
        //   op2：0 LSL / 1 LSR / 2 ASR / 3 ROR。clang 的 `lsl.w` / `ror.w` 在这组。
        if (h1 & 0xFF80) == 0xFA00 && (h2 & 0xF0F0) == 0xF000 {
            let op2 = ((h1 >> 7) & 0x3) as u32;
            let setflags = (h1 >> 4) & 1 != 0;
            let rn = (h1 & 0xF) as usize;
            let rd = ((h2 >> 8) & 0xF) as usize;
            let rm = (h2 & 0xF) as usize;
            let amount = self.reg(rm) & 0xFF;
            let (val, carry) = Self::shift_carry(self.reg(rn), op2, amount, self.flags.2);
            if setflags {
                self.set_nz_with_carry(val, carry);
            }
            self.set(rd, val);
            return Ok(());
        }
        // BFI/BFC（T1）：`1111 0011 0110 Rn` + `0 imm3 Rd imm2 msb`
        //   —— `Rn` 在**第一半字的低 4 位**，`msb` 在**第二半字的低 5 位**，
        //      lsb = imm3:imm2；`Rn == 1111` 是 BFC（清位），其余是 BFI（插位）。
        //   编码依据：`llvm-mc -triple=thumbv7m` —— `bfi r0,r0,#18,#4` = F360 4095、
        //   `bfc r0,#18,#4` = F36F 4095、`bfi r7,r5,#3,#29` = F365 07DF。
        //   clang 的 `(x & ~(0xF<<18)) | (m<<18)` 在 -O0 下就是它。
        if h1 & 0xFFF0 == 0xF360 && (h2 & 0x8020) == 0 {
            let rn = (h1 & 0xF) as usize;
            let msb = (h2 & 0x1F) as u32;
            let rd = ((h2 >> 8) & 0xF) as usize;
            let lsb = ((((h2 >> 12) & 0x7) << 2) | ((h2 >> 6) & 0x3)) as u32;
            if msb < lsb {
                return Err(format!(
                    "非法的 BFI/BFC（msb < lsb）：{h1:04X} {h2:04X} @0x{pc:08X}"
                ));
            }
            let width = msb - lsb + 1;
            let mask: u32 = if width >= 32 {
                0xFFFF_FFFF
            } else {
                ((1u32 << width) - 1) << lsb
            };
            if rn == 0xF {
                self.set(rd, self.reg(rd) & !mask); // BFC
            } else {
                self.set(rd, (self.reg(rd) & !mask) | ((self.reg(rn) << lsb) & mask));
            }
            return Ok(());
        }
        // UBFX/SBFX（T1）：`1111 0011 1100 Rn`（UBFX）/ `1111 0011 0100 Rn`（SBFX）
        //   + `0 imm3 Rd imm2 widthm1`；`widthm1` 在第二半字的低 5 位。
        //   编码依据：`ubfx r0,r0,#4,#8` = F3C0 1007、`sbfx r0,r0,#10,#19` = F340 2092。
        if (h1 & 0xFFF0 == 0xF3C0 || h1 & 0xFFF0 == 0xF340) && (h2 & 0x8020) == 0 {
            let rn = (h1 & 0xF) as usize;
            let unsigned = h1 & 0xFFF0 == 0xF3C0;
            let widthm1 = (h2 & 0x1F) as u32;
            let rd = ((h2 >> 8) & 0xF) as usize;
            let lsb = ((((h2 >> 12) & 0x7) << 2) | ((h2 >> 6) & 0x3)) as u32;
            let width = widthm1 + 1;
            let v = if lsb >= 32 { 0 } else { self.reg(rn) >> lsb };
            let out = if width >= 32 {
                v
            } else if unsigned {
                v & ((1u32 << width) - 1) // UBFX
            } else {
                // SBFX：把第 width-1 位当符号位
                let sh = 32 - width;
                (((v & ((1u32 << width) - 1)) << sh) as i32 >> sh) as u32
            };
            self.set(rd, out);
            return Ok(());
        }
        // 32 位 load/store single（Thumb-2 T3/T4）：`1111 1000/1001 op(4) Rn` + `Rt imm12`
        //   op 0x8..0xD（imm12 形式）/ 0x0..0x5（寄存器偏移形式）；前缀 `1001` 是带符号加载。
        //   编码依据（`llvm-mc -triple=thumbv7m`）：
        //     `str.w r0,[sp,#4]` = F8CD 0004、`strb.w r0,[sp,#15]` = F88D 000F、
        //     `ldr.w r1,[r2,#8]` = F8D2 1008、`ldrh.w r0,[r1,r2]` = F831 0002、
        //     `ldrsb.w r7,[r0,#6]` = F990 7006、`ldrsh.w r0,[r1,r2]` = F931 0002。
        //   clang 在 -O0 下对栈上局部量与寄存器访问就发这一族（`strb.w r0,[sp,#0xF]`）。
        {
            let pfx = h1 & 0xFF00;
            let op = ((h1 >> 4) & 0xF) as u32;
            let imm_form = (0x8..=0xD).contains(&op);
            let reg_form = op <= 0x5;
            if (pfx == 0xF800 || pfx == 0xF900) && (imm_form || reg_form) {
                let signed = pfx == 0xF900;
                let rn = (h1 & 0xF) as usize;
                let rt = ((h2 >> 12) & 0xF) as usize;
                let (addr, width, is_load, signed_op) = if imm_form {
                    let imm = (h2 & 0x0FFF) as u32;
                    (
                        self.reg(rn).wrapping_add(imm),
                        match op {
                            0x8 | 0x9 => 1u32,
                            0xA | 0xB => 2,
                            _ => 4,
                        },
                        matches!(op, 0x9 | 0xB | 0xD),
                        signed && matches!(op, 0x9 | 0xB),
                    )
                } else if (h2 & 0x0800) != 0 {
                    // **前/后变址的立即数形式**（T4/T3）：`1111 1000 0100 Rn Rt 1PUW imm8`。
                    // 与寄存器偏移形式的区别就是第二半字的 bit11：**1 = 有 P/U/W 与 imm8**，
                    // 0 = 寄存器偏移。以前整族落进"寄存器形式带移位"的报错里，
                    // 于是**启动代码的 `.data` 搬运 / `.bss` 清零**（clang -O2 把它展开成
                    // `str r2,[r1],#4` 的循环）一跑就停 —— 固件连 `main` 都到不了。
                    // 编码依据（`llvm-mc -triple=thumbv7m`）：
                    //   `str r2,[r1],#4` = F841 2B04（P=0,U=1,W=1,imm8=4）、
                    //   `ldr r0,[r1,#4]!` = F851 0B04（P=1,U=1,W=1,imm8=4）、
                    //   `strb r0,[r1],#-1` = F801 0C01（U=0 ⇒ 负偏移）。
                    let imm8 = (h2 & 0xFF) as u32;
                    let p = (h2 >> 10) & 1 != 0;
                    let u = (h2 >> 9) & 1 != 0;
                    let w = (h2 >> 8) & 1 != 0;
                    let off = if u { imm8 } else { imm8.wrapping_neg() };
                    let base = self.reg(rn);
                    let (addr, width, is_load, signed_op) = (
                        if p { base.wrapping_add(off) } else { base },
                        if op <= 0x1 {
                            1u32
                        } else if op <= 0x3 {
                            2
                        } else {
                            4
                        },
                        op & 1 == 1,
                        signed && matches!(op, 0x1 | 0x3),
                    );
                    // 变址写回：`W=1` 就把基址更新成"变址后"的值。
                    // Rn = PC 时不许写回（架构上非法，这里不静默造一个假结果）。
                    if w {
                        if rn == 15 {
                            return Err(format!(
                                "非法的前/后变址（基址是 PC）：{h1:04X} {h2:04X} @0x{pc:08X}"
                            ));
                        }
                        self.set(rn, base.wrapping_add(off));
                    }
                    if is_load {
                        let raw = match width {
                            1 => self.mem.get(&addr).copied().unwrap_or(0) as u32,
                            2 => self.read_half(addr) as u32,
                            _ => self.read_word(addr),
                        };
                        let v = if signed_op {
                            match width {
                                1 => (raw as u8 as i8 as i32) as u32,
                                2 => (raw as u16 as i16 as i32) as u32,
                                _ => raw,
                            }
                        } else {
                            raw
                        };
                        self.set(rt, v);
                    } else {
                        match width {
                            1 => self.write_byte(addr, self.reg(rt) as u8),
                            2 => self.write_half(addr, self.reg(rt) as u16),
                            _ => self.write_word(addr, self.reg(rt)),
                        }
                    }
                    return Ok(());
                } else {
                    if (h2 & 0x0FC0) != 0 {
                        return Err(format!(
                            "不支持的 32 位访存编码（寄存器形式带移位）：{h1:04X} {h2:04X} @0x{pc:08X}"
                        ));
                    }
                    let rm = (h2 & 0xF) as usize;
                    let shift = (h2 >> 4) & 0x3;
                    (
                        self.reg(rn).wrapping_add(self.reg(rm) << shift),
                        match op {
                            0x0 | 0x1 => 1u32,
                            0x2 | 0x3 => 2,
                            _ => 4,
                        },
                        matches!(op, 0x1 | 0x3 | 0x5),
                        signed && matches!(op, 0x1 | 0x3),
                    )
                };
                if is_load {
                    let raw = match width {
                        1 => self.mem.get(&addr).copied().unwrap_or(0) as u32,
                        2 => self.read_half(addr) as u32,
                        _ => self.read_word(addr),
                    };
                    let v = if signed_op {
                        match width {
                            1 => (raw as u8 as i8 as i32) as u32,
                            2 => (raw as u16 as i16 as i32) as u32,
                            _ => raw,
                        }
                    } else {
                        raw
                    };
                    self.set(rt, v);
                } else {
                    match width {
                        1 => self.write_byte(addr, self.reg(rt) as u8),
                        2 => self.write_half(addr, self.reg(rt) as u16),
                        _ => self.write_word(addr, self.reg(rt)),
                    }
                }
                return Ok(());
            }
        }
        // **32 位的 PUSH/POP**：`push.w` = `1110 1001 0010 1101`（E92D）、
        // `pop.w` = `1110 1000 1011 1101`（E8BD），第二半字是寄存器表。
        // 编码依据（`llvm-mc -triple=thumbv7m`）：`push.w {r4-r11, lr}` = E92D 4FF0、
        // `pop.w {r4-r11, pc}` = E8BD 8FF0 —— clang 在 **-O2** 下会用它（寄存器表大、
        // 或为了对齐栈），-O0 则用 16 位的 `push {r7, lr}`。
        // 实质就是 STMDB sp! / LDMIA sp!：这里只认**基址是 SP** 的这两个确切断言编码，
        // 其余的 STM/LDM（如 0xE8B0）仍然点名报错，不猜。
        if h1 == 0xE92D || h1 == 0xE8BD {
            let is_pop = h1 == 0xE8BD;
            let mask = h2 as u32;
            let mut sp = self.reg(13);
            if is_pop {
                for i in 0..16 {
                    if mask & (1 << i) != 0 {
                        let v = self.read_word(sp);
                        // 装进 PC 时要清掉 Thumb 位（硬件行为），否则会跳到奇数地址执行垃圾
                        self.set(i, if i == 15 { v & !1 } else { v });
                        sp += 4;
                    }
                }
            } else {
                for i in (0..16).rev() {
                    if mask & (1 << i) != 0 {
                        sp -= 4;
                        let v = self.reg(i);
                        self.write_word(sp, v);
                    }
                }
            }
            self.set(13, sp);
            return Ok(());
        }
        // **CLZ**（数前导零）：`1111 1010 1011 Rm 1111 Rd 1000 Rm`。
        // 编码依据：`clz r0,r0` = FAB0 F080、`clz r3,r7` = FAB7 F387。
        // clang 把 `x == 0`（以及各种"取非零/归一化"）编成它 —— 生成代码里
        // `bool v = (expr == 0u);` 就是 `clz; lsrs #5`，所以缺了它连
        // `zl_gpio_set(…, state.n % 2 == 0)` 这种最普通的语句都跑不到。
        if h1 & 0xFFF0 == 0xFAB0 && (h2 & 0xF0F0) == 0xF080 {
            let rm = (h1 & 0xF) as usize;
            let rd = ((h2 >> 8) & 0xF) as usize;
            self.set(rd, self.reg(rm).leading_zeros());
            return Ok(());
        }
        // **RBIT**（按位反转）：`1111 1010 1001 Rm 1111 Rd 1010 Rm`。
        // 编码依据：`rbit r0,r0` = FA90 F0A0。
        if h1 & 0xFFF0 == 0xFA90 && (h2 & 0xF0F0) == 0xF0A0 {
            let rm = (h1 & 0xF) as usize;
            let rd = ((h2 >> 8) & 0xF) as usize;
            self.set(rd, self.reg(rm).reverse_bits());
            return Ok(());
        }
        Err(format!(
            "不支持的 32 位指令 {h1:04X} {h2:04X} @0x{pc:08X}\
             （解释器只覆盖自己与 clang 在本仓库用到的编码）"
        ))
    }

    /// 16 位指令。
    ///
    /// 按 Thumb-1 的**规范判定顺序**用掩码解码（分组看位 [15:10]；
    /// 早先按 `h >> 11` 分组是错的，会把 `ADDS`/`BX LR` 判成未知指令）。
    fn exec_16(&mut self, h: u16, pc: u32) -> Result<(), String> {
        // 注意：各分组的寄存器位域**不一样**，必须分别取
        //   · 加减法：Rd=[2:0] Rn=[5:3] Rm=[8:6]
        //   · ALU/移位：Rd=[2:0] Rm=[5:3]
        //   · MOVS/CMP imm8 · SP 相对 · LDR 字面量：R8=[10:8]
        let rd = (h & 7) as usize;
        let rn = ((h >> 3) & 7) as usize;
        let rm = ((h >> 6) & 7) as usize;
        let rd8 = ((h >> 8) & 7) as usize;
        let bits = h >> 10; // 位 [15:10]

        // ① 移位立即数 / 加减法（000xxx）
        if bits < 0b010000 {
            // 这两种形式靠 **bit10** 区分（`0001100`=寄存器 / `0001110`=imm3），
            // 只看 bits[12:11] 会把 imm3 形式误判成寄存器形式：
            // 真 bug —— 代码生成用 `ADDS r1, r0, #0` 当"寄存器移动"，
            // 被解释成 `r1 = r0 + r1`，于是 `a(1)+b(2)` 算出 10 而不是 6。
            // **注意 `h < 0x2000` 这个闸门**：`0x2000..0x3FFF` 是
            // `MOVS/CMP/ADDS/SUBS (imm8)` 组（`subs r0, #1` = 0x3801），
            // 它的 bits[12:10] 与"寄存器形式"的掩码撞车 —— 少了这个闸门，
            // `subs r0, #1` 会被当成 `subs r0, r0, r0`（结果恒 0）。
            // 这是拿**整份 clang 固件**跑解释器时才暴露的（自研后端不发这条编码）。
            if h < 0x2000 && h & 0x1C00 == 0x1800 {
                // ADDS/SUBS 寄存器
                let (a, b) = (self.reg(rn), self.reg(rm));
                let v = if h & 0x0200 == 0 {
                    self.add_flags(a, b, false)
                } else {
                    self.sub_flags(a, b)
                };
                self.set(rd, v);
                return Ok(());
            }
            if h < 0x2000 && h & 0x1C00 == 0x1C00 {
                // ADDS/SUBS 立即数（imm3）
                let imm = ((h >> 6) & 7) as u32;
                let a = self.reg(rn);
                let v = if h & 0x0200 == 0 {
                    self.add_flags(a, imm, false)
                } else {
                    self.sub_flags(a, imm)
                };
                self.set(rd, v);
                return Ok(());
            }
            if h & 0xE000 == 0x2000 {
                // MOVS/CMP/ADDS/SUBS 立即数（imm8）
                let imm = (h & 0xFF) as u32;
                let op = (h >> 11) & 3;
                match op {
                    0 => {
                        self.set(rd8, imm);
                        self.set_nz(imm);
                    }
                    1 => {
                        self.sub_flags(self.reg(rd8), imm);
                    }
                    2 => {
                        let v = self.add_flags(self.reg(rd8), imm, false);
                        self.set(rd8, v);
                    }
                    _ => {
                        let v = self.sub_flags(self.reg(rd8), imm);
                        self.set(rd8, v);
                    }
                }
                return Ok(());
            }
            // 移位立即数：LSL/LSR/ASR
            let imm = ((h >> 6) & 0x1F) as u32;
            let a = self.reg(rn); // 移位立即数的 Rm 在 [5:3]
            let v = match (h >> 11) & 3 {
                0 => a << imm,
                1 => a >> imm,
                2 => ((a as i32) >> imm) as u32,
                _ => {
                    return Err(format!("不支持的 16 位指令 {h:04X} @0x{pc:08X}"));
                }
            };
            self.set(rd, v);
            self.set_nz(v);
            return Ok(());
        }

        // ② ALU 寄存器运算（010000）
        if bits == 0b010000 {
            let op = (h >> 6) & 0xF;
            let alu_rm = ((h >> 3) & 7) as usize; // ALU 的 Rm 在 [5:3]
            let (a, b) = (self.reg(rd), self.reg(alu_rm));
            match op {
                0x0 => {
                    let v = a & b;
                    self.set(rd, v);
                    self.set_nz(v);
                }
                0x1 => {
                    let v = a ^ b;
                    self.set(rd, v);
                    self.set_nz(v);
                }
                0x2 => {
                    let v = a << (b & 31);
                    self.set(rd, v);
                    self.set_nz(v);
                }
                0x3 => {
                    let v = a >> (b & 31);
                    self.set(rd, v);
                    self.set_nz(v);
                }
                0x4 => {
                    let v = ((a as i32) >> (b & 31)) as u32;
                    self.set(rd, v);
                    self.set_nz(v);
                }
                // ADCS / SBCS：带进位的加减（64 位运算在 Thumb-1 上就是靠它们拼的）。
                // 进位必须在写标志**之前**读走（`add_flags` 会覆盖它）。
                0x5 => {
                    let carry = self.flags.2;
                    let v = self.add_flags(a, b, carry);
                    self.set(rd, v);
                }
                0x6 => {
                    let carry = self.flags.2;
                    let v = self.add_flags(a, !b, carry);
                    self.set(rd, v);
                }
                0x9 => {
                    // RSBS：`RSBS Rd, Rm, #0` ⇒ Rd = 0 - Rm（取负）
                    let v = self.sub_flags(0, b);
                    self.set(rd, v);
                }
                0x8 | 0xA => {
                    self.sub_flags(a, b);
                }
                0x7 => {
                    // RORS：循环右移（移位量取低 8 位）
                    let sh = b & 0xFF;
                    let v = if sh == 0 { a } else { a.rotate_right(sh & 31) };
                    self.set(rd, v);
                    self.set_nz(v);
                }
                0xC => {
                    let v = a | b;
                    self.set(rd, v);
                    self.set_nz(v);
                }
                0xD => {
                    let v = a.wrapping_mul(b);
                    self.set(rd, v);
                    self.set_nz(v);
                }
                0xE => {
                    // BICS：`Rd = Rd & ~Rm`（以前漏了这一档，clang 的按位清位就是它）
                    let v = a & !b;
                    self.set(rd, v);
                    self.set_nz(v);
                }
                0xF => {
                    // MVNS
                    let v = !b;
                    self.set(rd, v);
                    self.set_nz(v);
                }
                other => {
                    return Err(format!(
                        "不支持的 ALU 运算 op={other:X}（指令 {h:04X} @0x{pc:08X}）"
                    ));
                }
            }
            return Ok(());
        }

        // ③ 特殊数据指令 / BX / BLX（010001）
        if bits == 0b010001 {
            if h & 0x0300 == 0x0300 {
                // BX（`0100 0111 0 Rm 000`）/ BLX（`0100 0111 1 Rm 000`，bit7 = 1）
                //
                // **BLX 必须写 LR**（= 返回地址），否则被调函数 `push {r7,lr}` 压的是
                // 上一条 `bl` 留下的旧 LR，函数返回时跳到别处（实测：PC 直接变成 0）。
                // 这是拿**整份 clang 固件**跑解释器时才暴露的（函数指针调用就是 `blx r3`）。
                let r = ((h >> 3) & 0xF) as usize;
                let is_blx = h & 0x0080 != 0;
                let target = self.reg(r) & !1;
                if is_blx {
                    self.set(14, (pc + 2) | 1);
                }
                self.set(15, target);
                return Ok(());
            }
            // 高位寄存器运算（`0100 01 op D Rm Rd`）：ADD / CMP / MOV 的 T2 编码。
            // 以前这里只认 BX/BLX，于是 clang 生成的 `mov r0, r1`（0x4608）、
            // `cmp r4, r0`（0x4520）一律报「不支持的 16 位指令」—— 要在解释器里跑
            // **clang 的产物**（真机档的软除法验证）就必须认这几种。
            let op = (h >> 8) & 3;
            let rdn = ((h & 7) | ((h >> 4) & 8)) as usize; // D 位在 bit7
            let rm = ((h >> 3) & 0xF) as usize;
            if rdn == 15 || rm == 15 {
                // PC 参与时要变成分支/ADR 语义，本解释器不假装支持（宁可点名声错）
                return Err(format!(
                    "不支持 PC 参与的高位寄存器运算 {h:04X} @0x{pc:08X}"
                ));
            }
            match op {
                0 => {
                    // ADD（不置标志）
                    let v = self.reg(rdn).wrapping_add(self.reg(rm));
                    self.set(rdn, v);
                }
                1 => {
                    // CMP（只置标志，不写回）
                    self.sub_flags(self.reg(rdn), self.reg(rm));
                }
                2 => {
                    // MOV
                    self.set(rdn, self.reg(rm));
                }
                _ => unreachable!("BX/BLX 已在上面处理"),
            }
            return Ok(());
        }

        // ④ LDR 字面量（PC 相对，01001x）
        if bits >> 1 == 0b01001 {
            let imm = (h & 0xFF) as u32 * 4;
            let addr = ((pc + 4) & !3).wrapping_add(imm);
            let v = self.read_word(addr);
            self.set(rd8, v);
            return Ok(());
        }

        // ⑤ 寄存器偏移访存（`0101 op(3) Rm Rn Rt`）：
        //   op：0 STR / 1 STRH / 2 STRB / 3 LDRSB / 4 LDR / 5 LDRH / 6 LDRB / 7 LDRSH。
        //   自研后端不发这一族，但 clang 在 -O0 下大量使用（`ldrb r0,[r0,r1]` = 0x5C40）。
        if bits >> 2 == 0b0101 {
            let op = ((h >> 9) & 0x7) as u32;
            let rm = ((h >> 6) & 0x7) as usize;
            let rn = ((h >> 3) & 0x7) as usize;
            let rt = (h & 0x7) as usize;
            let addr = self.reg(rn).wrapping_add(self.reg(rm));
            let width = match op {
                1 | 3 | 5 | 7 => 2u32,
                0 | 4 => 4,
                _ => 1,
            };
            let is_load = op >= 3;
            let raw = match width {
                1 => self.mem.get(&addr).copied().unwrap_or(0) as u32,
                2 => self.read_half(addr) as u32,
                _ => self.read_word(addr),
            };
            if is_load {
                let signed = op == 3 || op == 7;
                let v = if signed {
                    match width {
                        1 => (raw as u8 as i8 as i32) as u32,
                        _ => (raw as u16 as i16 as i32) as u32,
                    }
                } else {
                    raw
                };
                self.set(rt, v);
            } else {
                match width {
                    1 => self.write_byte(addr, self.reg(rt) as u8),
                    2 => self.write_half(addr, self.reg(rt) as u16),
                    _ => self.write_word(addr, self.reg(rt)),
                }
            }
            return Ok(());
        }

        // ⑥ 立即数偏移访存（`011xxx` / `1000x`）：
        //   `0110x` = STR/LDR **字**（imm5 × 4）
        //   `0111x` = STRB/LDRB **字节**（imm5 × **1**）
        //   `1000x` = STRH/LDRH **半字**（imm5 × **2**）
        //   以前三档都按"字 + ×4"处理 —— `ldrb r1,[r1,#1]` 被当成读一个字（地址还偏了
        //   4 倍），于是读字节字段全是垃圾。这是拿**整份 clang 固件**跑解释器才暴露的。
        let group = bits >> 2;
        if group == 0b0110 || group == 0b0111 || group == 0b1000 {
            let imm5 = ((h >> 6) & 0x1F) as u32;
            let (imm, width) = match group {
                0b0110 => (imm5 * 4, 4u32),
                0b0111 => (imm5, 1),
                _ => (imm5 * 2, 2),
            };
            let addr = self.reg(rn).wrapping_add(imm);
            let load = h & 0x0800 != 0;
            if load {
                let v = match width {
                    1 => self.mem.get(&addr).copied().unwrap_or(0) as u32,
                    2 => self.read_half(addr) as u32,
                    _ => self.read_word(addr),
                };
                self.set(rd, v);
            } else {
                match width {
                    1 => self.write_byte(addr, self.reg(rd) as u8),
                    2 => self.write_half(addr, self.reg(rd) as u16),
                    _ => self.write_word(addr, self.reg(rd)),
                }
            }
            return Ok(());
        }

        // ⑦ SP 相对访存（1001x）
        if h & 0xF000 == 0x9000 {
            let imm = (h & 0xFF) as u32 * 4;
            let addr = self.reg(13).wrapping_add(imm);
            if h & 0x0800 == 0 {
                self.write_word(addr, self.reg(rd8));
            } else {
                let v = self.read_word(addr);
                self.set(rd8, v);
            }
            return Ok(());
        }

        // ⑧ ADD Rd, SP/PC, #imm（1010x）：**bit11 = 1 是 SP，bit11 = 0 是 PC（ADR）**
        //
        // 真 bug：以前写反了（bit11=0 取 SP、=1 取 PC）。自研后端只发 `ADD SP, SP, #imm`
        //（0xB0xx，见 ⑨）所以一直没暴露；而 clang 的产物里
        // `add r1, sp, #0x8`（0xA902）是最常见的取栈地址写法 —— 在解释器里跑 clang 的
        // 真机档产物时，算成 PC 相对必然全错。
        if h & 0xF000 == 0xA000 {
            let imm = (h & 0xFF) as u32 * 4;
            let base = if h & 0x0800 != 0 {
                self.reg(13)
            } else {
                (pc + 4) & !3
            };
            let v = base.wrapping_add(imm);
            self.set(rd8, v);
            return Ok(());
        }

        // ⑦b 零扩展 / 符号扩展（1011 0010 xx …）：UXTH / SXTH / UXTB / SXTB
        if h & 0xFF00 == 0xB200 {
            let op = (h >> 6) & 3;
            // 注意位域：扩展指令的 Rm 在 **bits[5:3]**，不是加减法那套 bits[8:6]
            let src = ((h >> 3) & 7) as usize;
            let v = self.reg(src);
            let out = match op {
                0b00 => (v as i16) as i32 as u32, // SXTH
                0b01 => (v as i8) as i32 as u32,  // SXTB
                0b10 => v & 0xFFFF,               // UXTH
                _ => v & 0xFF,                    // UXTB
            };
            self.set(rd, out);
            return Ok(());
        }

        // ⑧b 提示类：NOP / YIELD / WFE / WFI / SEV（各自有确切编码）
        // 自研后端会把"帧为 0"的收尾 `ADD SP, #0` 换成 NOP，所以解释器必须认识它。
        //
        // **不能整段 `0xBFxx` 当 NOP**：`0xBFxx` 里绝大多数是 **IT 块**
        //（`it eq` = 0xBF08），把它当无操作会让块内指令**无条件执行** ——
        // 条件为假时也算一遍，静默算错。这里只认 5 条确切的提示编码，其余点名报错。
        if matches!(h, 0xBF00 | 0xBF10 | 0xBF20 | 0xBF30 | 0xBF40) {
            return Ok(());
        }
        if h & 0xFF00 == 0xBF00 {
            // `IT`（`1011 1111 firstcond mask`）：进入 IT 块，条件由 ITSTATE 逐条给出
            let firstcond = ((h >> 4) & 0xF) as u8;
            let mask = (h & 0xF) as u8;
            if firstcond == 0xF || mask == 0 {
                return Err(format!("非法的 IT 编码 {h:04X} @0x{pc:08X}"));
            }
            self.it_state = (firstcond << 4) | mask;
            return Ok(());
        }

        // ⑨ ADD/SUB SP, #imm（10110000 / 10110000 1xxx）
        if h & 0xFF00 == 0xB000 {
            let imm = (h & 0x7F) as u32 * 4;
            let sp = self.reg(13);
            let v = if h & 0x0080 == 0 { sp + imm } else { sp - imm };
            self.set(13, v);
            return Ok(());
        }

        // ⑩ PUSH/POP（1011 L 10 M reglist）
        // 掩码必须**排除 bit 11**（它就是 L 位，区分 push/pop），否则会把 POP 当成别的指令
        if h & 0xF600 == 0xB400 {
            let is_pop = h & 0x0800 != 0;
            let extra_lr_pc = h & 0x0100 != 0;
            let mut mask = h & 0xFF;
            if extra_lr_pc {
                mask |= if is_pop { 1 << 15 } else { 1 << 14 };
            }
            if is_pop {
                let mut sp = self.reg(13);
                for i in 0..16 {
                    if mask & (1 << i) != 0 {
                        let v = self.read_word(sp);
                        // 装进 PC 时要清掉 Thumb 位（硬件行为），否则会跳到奇数地址执行垃圾
                        self.set(i, if i == 15 { v & !1 } else { v });
                        sp += 4;
                    }
                }
                self.set(13, sp);
            } else {
                let mut sp = self.reg(13);
                for i in (0..16).rev() {
                    if mask & (1 << i) != 0 {
                        sp -= 4;
                        let v = self.reg(i);
                        self.write_word(sp, v);
                    }
                }
                self.set(13, sp);
            }
            return Ok(());
        }

        // ⑩b CBZ / CBNZ（`1011 0/1 0 i 1 imm5 Rn`）：clang 在 -O0 下用得很频繁
        //（`if (x == 0)` / `if (!p)` / 循环末尾），以前这里落到"不支持的 16 位指令"。
        if (h & 0xFD00) == 0xB100 || (h & 0xFD00) == 0xB900 {
            let nz = (h & 0x0800) != 0;
            let i = ((h >> 9) & 1) as u32;
            let imm5 = ((h >> 3) & 0x1F) as u32;
            let reg = (h & 0x7) as usize;
            let off = (i << 6) | (imm5 << 1);
            let taken = if nz {
                self.reg(reg) != 0
            } else {
                self.reg(reg) == 0
            };
            if taken {
                self.set(15, pc.wrapping_add(4).wrapping_add(off));
            }
            return Ok(());
        }

        // ⑪ 条件分支（1101xx）
        if h & 0xF000 == 0xD000 {
            let cond = ((h >> 8) & 0xF) as u32;
            let off = (((h & 0xFF) as i8) as i32 * 2) as u32;
            if self.cond_holds(cond) {
                self.set(15, pc.wrapping_add(4).wrapping_add(off));
            }
            return Ok(());
        }

        // ⑫ 无条件分支（11100x）
        if h & 0xF800 == 0xE000 {
            let off = (((h & 0x7FF) as i16) << 5 >> 4) as i32;
            self.set(15, (pc as i32 + 4 + off) as u32);
            return Ok(());
        }

        Err(format!("不支持的 16 位指令 {h:04X} @0x{pc:08X}"))
    }
}

/// 纯加法：返回 `(结果, 进位, 溢出)`，**不动** APSR。
///
/// 为什么需要"不动状态"的版本：Thumb-2 的 `add.w` 里 `S=0` 表示**不更新标志**，
/// 而 `add_flags` 一律写标志 —— 那会让后面依赖旧标志的条件分支走错路（静默算错）。
fn add_two(a: u32, b: u32, carry_in: bool) -> (u32, bool, bool) {
    let (r1, c1) = a.overflowing_add(b);
    let (r, c2) = r1.overflowing_add(carry_in as u32);
    let c = c1 || c2;
    let v = ((a ^ r) & (b ^ r)) >> 31 == 1;
    (r, c, v)
}

/// 纯减法：`(结果, 借位, 溢出)`。
fn sub_two(a: u32, b: u32) -> (u32, bool, bool) {
    add_two(a, !b, true)
}

/// `MOVW/MOVT` 的 imm16 还原。
///
/// 位域：第一半字 `11110 i 10 0100 imm4`（**imm4 在它的低 4 位**）、
/// 第二半字 `0 imm3 Rd imm8`（imm3 在 [14:12]，Rd 在 [11:8]）。
/// 早先把 imm4 取成 `h2 >> 12`、imm3 取成 `h2 >> 8`，解出来的地址完全不对。
fn movw_imm(h1: u16, h2: u16) -> u16 {
    let i = (h1 >> 10) & 1;
    let imm4 = h1 & 0xF;
    let imm3 = (h2 >> 12) & 0x7;
    let imm8 = h2 & 0xFF;
    (imm4 << 12) | (i << 11) | (imm3 << 8) | imm8
}

/// 32 位分支的偏移还原。
fn branch_off(h1: u16, h2: u16, is_bl: bool) -> i32 {
    let s = ((h1 >> 10) & 1) as u32;
    let imm10 = (h1 & 0x3FF) as u32;
    let j1 = ((h2 >> 13) & 1) as u32;
    let j2 = ((h2 >> 11) & 1) as u32;
    let imm11 = (h2 & 0x7FF) as u32;
    let i1 = (!(j1 ^ s)) & 1;
    let i2 = (!(j2 ^ s)) & 1;
    let _ = is_bl;
    let val = (s << 24) | (i1 << 23) | (i2 << 22) | (imm10 << 12) | (imm11 << 1);
    ((val as i32) << 7) >> 7
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 直接喂一段机器码验证解释器本身（`MOVS r0,#42; BX LR`）。
    #[test]
    fn runs_movs_and_bx_lr() {
        let code = [0x2Au8, 0x20, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(r.r0, 42);
    }

    /// 编码器与解释器对 `MOVW/MOVT` 的理解必须一致（自洽检查）。
    #[test]
    fn movw_movt_round_trip() {
        use crate::Encoder;
        let mut e = Encoder::new();
        e.mov_imm32(0, 0x2000_1234);
        e.bx_lr();
        let mut m = Machine::new(&[(0x0800_0000, &e.code)]);
        m.run(0x0800_0000, &[], 0x3000_0000).expect("执行成功");
        assert_eq!(m.regs[0], 0x2000_1234, "MOVW+MOVT 应装出原值");
    }

    /// imm3 形式：`ADDS r1, r0, #0`（代码生成拿它当寄存器移动用）。
    ///
    /// 真 bug：解释器曾把 imm3 形式误判成寄存器形式，于是 `r1 = r0 + r1`，
    /// 让自研后端算出的 `a(1u16)+%b(2u16)` 变成 10 而不是 6。
    #[test]
    fn runs_adds_imm3_and_subs_imm3() {
        // MOVS r1,#4; ADDS r0,r1,#0 ... 用真实编码构造
        let mut e = crate::Encoder::new();
        e.movs_imm8(1, 4);
        e.adds_imm3(0, 1, 0); // r0 = r1 + 0 = 4（不是 r1 + r0）
        e.movs_imm8(2, 10);
        e.subs_imm3(0, 0, 3); // r0 = 4 - 3 = 1
        e.movs_imm8(0, 0);
        e.adds_imm3(0, 2, 5); // r0 = 10 + 5 = 15
        e.bx_lr();
        let code = e.code.clone();
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(r.r0, 15, "imm3 形式的加减法必须按立即数执行");
    }

    /// 加法：`MOVS r0,#3; MOVS r1,#4; ADDS r0,r1,r0; BX LR` → 7
    #[test]
    fn runs_adds() {
        let code = [0x03u8, 0x20, 0x04, 0x21, 0x08, 0x18, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(r.r0, 3 + 4);
    }

    /// 条件码 MI(4)/PL(5)：clang 在有符号比较之后就用这两条（`bpl`/`bmi`）。
    /// 以前解释器只认 EQ/NE/CS/CC/HI/LS/GE/LT/GT/LE，遇到它们直接 panic。
    #[test]
    fn runs_bmi_and_bpl() {
        // MOVS r0,#1（N=0）; BPL +0 ⇒ 跳过下一条; MOVS r0,#2; BX LR ⇒ r0 仍是 1
        let code = [
            0x01, 0x20, // MOVS r0, #1
            0x00, 0xD5, // BPL +0（0xD500 的 cond 是 5）
            0x02, 0x20, // MOVS r0, #2（应被跳过）
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(r.r0, 1, "N=0 时 BPL 应跳");

        // MOVS r0,#1; RSBS r0,r0,#0 ⇒ -1（N=1）; BMI +0 ⇒ 跳过下一条
        let code = [
            0x01, 0x20, // MOVS r0, #1
            0x40, 0x42, // RSBS r0, r0, #0
            0x00, 0xD4, // BMI +0（cond = 4）
            0x02, 0x20, // MOVS r0, #2（应被跳过）
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(
            r.r0, 0xFFFF_FFFF,
            "N=1 时 BMI 应跳（r0 = -1，不是被跳过的 2）"
        );
    }

    /// `ADD Rd, SP, #imm`（0xA9xx）**取的是 SP，不是 PC**（ADR 才是 bit11=0）。
    ///
    /// 真 bug：解释器把这两位写反了，`add r1, sp, #0x8` 会算成 PC 相对 ——
    /// 自研后端不发这条指令（它用 `ADD SP, SP, #imm`），所以一直没暴露；要跑
    /// clang 的产物就必须对。
    #[test]
    fn add_rd_sp_imm_uses_the_stack_pointer() {
        // MOVS r0,#0; ADD r1, SP, #8; MOV r0, R1; BX LR
        // 0xA902 = ADD r1, SP, #8；0x4608 = MOV r0, r1
        let code = [0x00u8, 0x20, 0x02, 0xA9, 0x08, 0x46, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(r.r0, m.regs[13] + 8, "ADD Rd, SP, #8 必须从 SP 出发");
        assert_ne!(r.r0, (0x0800_0004 & !3) + 8, "不该按 PC 相对算");
    }

    /// `ADR Rd, #imm`（0xA0xx，bit11=0）取的是 PC 相对地址。
    #[test]
    fn adr_rd_pc_imm_uses_the_program_counter() {
        // ADR r0, #4（0xA001）；BX LR
        let code = [0x01u8, 0xA0, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(
            r.r0,
            ((0x0800_0000 + 4) & !3) + 4,
            "ADR 从 PC+4 的对齐地址出发"
        );
    }

    /// 高位寄存器 `MOV`/`CMP`（0x46xx / 0x45xx）：clang 的产物里到处都是
    /// （`mov r0, r1`、`cmp r4, r0`）。以前解释器只认 BX/BLX，这两条直接报「不支持」。
    #[test]
    fn runs_high_register_mov_and_cmp() {
        let code = [
            0x07, 0x20, // MOVS r0, #7
            0x03, 0x46, // MOV r3, r0   （0x4603）
            0x83, 0x45, // CMP r3, r0   （0x4583 = CMP r11, r0）——见下面 _ne 那条
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(m.regs[3], 7, "MOV r3, r0 要把 r0 抄进 r3");
        assert!(!m.flags.1, "CMP r11(0), r0(7) 不相等，Z 不该置起");

        // 再用正确的编码：CMP r3, r0（0x4503）⇒ 相等，Z=1
        let code = [
            0x07, 0x20, // MOVS r0, #7
            0x03, 0x46, // MOV r3, r0
            0x03, 0x45, // CMP r3, r0   （0x4503）
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(m.regs[3], 7);
        assert!(m.flags.1, "CMP r3, r0 相等要置 Z 标志");
        // MOV（高位寄存器形式）**不置标志**：先让 Z=0（MOVS r1,#5），再把一个**零值**
        // 搬进 r0（`mov r0, r7`，r7 初值 0）—— 若 MOV 置标志，Z 会变成 1。
        let code = [
            0x05, 0x21, // MOVS r1, #5  ⇒ Z=0
            0x38, 0x46, // MOV r0, r7   （0x4638，r7 初值 0）
            0x0B, 0x46, // MOV r3, r1   （0x460B）
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(m.regs[0], 0);
        assert_eq!(m.regs[3], 5);
        assert!(
            !m.flags.1,
            "MOV（高位寄存器形式）不置标志（搬的是 0 也一样）"
        );
    }

    /// `SBCS`/`ADCS`/`RSBS`：64 位的比较与减法在 Thumb-1 上就是这两条拼出来的。
    #[test]
    fn runs_sbcs_adcs_and_rsbs() {
        // MOVS r0,#0; MOVS r1,#1; SUBS r2,r0,r1（借位 ⇒ C=0）
        // SBCS r3,r0,r1 ⇒ 0 - 1 - 1 = 0xFFFFFFFE
        // ADCS r4,r0,r1 ⇒ 用同一套标志：0 + 1 + C(0) = 1
        // MOVS r5,#5; RSBS r5,r5,#0 ⇒ -5
        let code = [
            0x00, 0x20, // MOVS r0, #0
            0x01, 0x21, // MOVS r1, #1
            0x42, 0x1A, // SUBS r2, r0, r1
            0x8B, 0x41, // SBCS r3, r0, r1   （0x418B）
            0x4C, 0x41, // ADCS r4, r0, r1   （0x414C）
            0x05, 0x25, // MOVS r5, #5
            0x6D, 0x42, // RSBS r5, r5, #0   （0x426D）
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(m.regs[2], 0xFFFF_FFFF, "SUBS 0-1 应借位");
        assert_eq!(m.regs[3], 0xFFFF_FFFE, "SBCS 要把借位也算进去");
        assert_eq!(m.regs[4], 1, "ADCS 用的是上一条留下的进位");
        assert_eq!(m.regs[5], 0xFFFF_FFFB, "RSBS 是取负（0 - Rm）");
    }

    /// **整份 clang 固件能跑起来**所必需的那一批编码/修复（每条都有真实编码来源：
    /// `llvm-mc -triple=thumbv7m` 或 `llvm-objdump` 出来的字节）。
    ///
    /// 为什么集中写在这里：这些不是"顺手加的编码"，每一条都对应一个**静默算错**的真 bug ——
    /// 解释器原先只服务自研后端自己发的指令，一旦拿它跑 clang 的产物，
    /// 这些指令要么被当成别的指令执行、要么被当成无操作：
    ///
    /// | 编码 | 原先的行为 | 现在的行为 |
    /// | --- | --- | --- |
    /// | `subs r0,#1`（0x3801） | 被当成 `subs r0,r0,r0`（恒 0） | 减立即数 |
    /// | `movw` 判别位只看 5 位 | `orr r1,r1,#0x10000`（0xF441）被当成 movw | 看 bits[9:4] 共 6 位 |
    /// | `0xE800..0xEFFF` | 不当成 32 位指令 | 按 32 位解码 |
    /// | `ldrb r1,[r1,#1]`（0x7849） | 按"字 + ×4 偏移"读写 | 按字节、偏移 ×1 |
    /// | `ldrh/strh` | 同上 | 按半字、偏移 ×2 |
    /// | `ldrb r0,[r0,r1]`（0x5C40） | 报"不支持" | 寄存器偏移访存 |
    /// | `bics`（0x4390）/`rors` | 报"不支持" | 实现 |
    /// | `blx r3`（0x4798） | **不写 LR**（返回跳到别处） | 写 LR |
    /// | `it eq`（0xBF08） | 当 NOP ⇒ 块内指令**无条件执行** | ITSTATE 逐条判条件 |
    /// | `11110` 开头的非 B/BL | 一律**当分支**（PC 跑飞） | 点名报错 |
    #[test]
    fn runs_what_clang_emits_for_whole_firmware() {
        // 一段按"真实固件里出现的样子"拼起来的代码，逐条验证副作用。
        let mut e = crate::Encoder::new();
        // 0x3801: SUBS r0, #1 —— 必须是"减 1"，不是 r0 - r0
        e.code.extend_from_slice(&[0x05, 0x20]); // MOVS r0, #5
        e.code.extend_from_slice(&[0x01, 0x38]); // SUBS r0, #1
        e.bx_lr();
        let code = e.code.clone();
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(
            r.r0, 4,
            "`subs r0, #1` 必须是减立即数（曾被执行成 r0-r0=0）"
        );

        // 0xF441 3180: ORR r1, r1, #0x10000（不能当成 movw）
        let code = [
            0x01, 0x21, // MOVS r1, #1
            0x41, 0xf4, 0x80, 0x31, // ORR r1, r1, #0x10000（曾被执行成 movw）
            0x08, 0x46, // MOV r0, r1
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(r.r0, 0x10001, "0xF441 是 `orr r1,r1,#0x10000`，不是 `movw`");

        // 0xEB00 0240: ADD.W r2, r0, r0, LSL #1 —— 前缀 11101 也是 32 位指令
        let code = [
            0x05, 0x20, // MOVS r0, #5
            0x00, 0xeb, 0x40, 0x02, // ADD.W r2, r0, r0, LSL #1
            0x10, 0x46, // MOV r0, r2
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(
            r.r0, 15,
            "0xE800..0xEFFF 段也是 32 位指令（曾被当 16 位执行）"
        );

        // 0x7849: LDRB r1, [r1, #1] —— 按**字节**读，偏移 ×1
        let code = [
            0x02, 0x21, // MOVS r1, #2
            0x49, 0x78, // LDRB r1, [r1, #1]
            0x08, 0x46, // MOV r0, r1
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[
            (0x0800_0000, &code),
            (0x0000_0002, &[0xAA, 0xBB, 0xCC, 0xDD]),
        ]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(
            r.r0, 0xBB,
            "`ldrb r1,[r1,#1]` 读字节 0xBB（曾按字 + 偏移×4 读成别的）"
        );

        // 0x5C40: LDRB r0, [r0, r1]（寄存器偏移访存）
        let code = [
            0x02, 0x20, // MOVS r0, #2
            0x01, 0x21, // MOVS r1, #1
            0x40, 0x5c, // LDRB r0, [r0, r1]
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code), (0x0000_0003, &[0x2A])]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(
            r.r0, 0x2A,
            "`ldrb r0,[r0,r1]` 曾经落到『不支持的指令』那一支"
        );

        // 0x4390: BICS r0, r1 —— 曾被当成"不支持的 ALU 运算 op=E"
        let code = [
            0x0f, 0x20, // MOVS r0, #0x0F
            0x01, 0x21, // MOVS r1, #1
            0x88, 0x43, // BICS r0, r1（真实编码，llvm-mc 核对）
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(r.r0, 0x0E, "`bics` 是 Rd = Rd & ~Rm");

        // 0x4798: BLX r3 —— 必须写 LR，否则被调函数返回时跳到别处。
        // 用 Encoder 拼（地址是 0x0800_xxxx，必须靠 MOVW/MOVT 装）：
        //   0x00 MOVW r3,#0x000C / 0x04 MOVT r3,#0x0800 / 0x08 BLX r3（手写编码）
        //   0x0A BX LR（本该被跳过）
        //   0x0C MOV r0, LR / 0x0E BX LR
        // 被调函数把"它看到的 LR"抄进 r0，所以断言 r0 == 0x0800_000B（0x08+2|1）。
        let mut e = crate::Encoder::new();
        e.mov_imm32(3, 0x0800_000C);
        e.code.extend_from_slice(&[0x98, 0x47]); // BLX r3（0x4798）
        e.bx_lr(); // 0x0A
        e.code.extend_from_slice(&[0x70, 0x46]); // MOV r0, LR（0x4670）
        e.bx_lr(); // 0x0E
        let code = e.code.clone();
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.setup(0x0800_0000, &[], 0x2000_0000);
        for _ in 0..1000 {
            if m.reg_raw(0) != 0 {
                break;
            }
            if let Err(err) = m.step() {
                panic!("BLX 用例不该报错：{err}");
            }
        }
        assert_eq!(
            m.reg_raw(0),
            0x0800_000B,
            "BLX 必须把返回地址（0x08+2，带 Thumb 位）写进 LR；             写不进去时被调函数 `push {{r7,lr}}` 压的是旧 LR（实测固件里 PC 直接变成 0）"
        );

        // 0xBF08: IT EQ + `moveq r0,#1` —— 条件为假时**不许**执行块内指令
        // MOVS r0,#0（Z=1）/ MOVS r1,#1（Z=0）/ IT EQ / MOVEQ r0,#0x33 / BX LR ⇒ r0 仍是 0
        let code = [
            0x00, 0x20, // MOVS r0, #0
            0x01, 0x21, // MOVS r1, #1 ⇒ Z=0
            0x08, 0xbf, // IT EQ
            0x33, 0x20, // MOVEQ r0, #0x33（不该执行）
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(r.r0, 0, "IT EQ 条件为假时块内指令不许执行（曾整段当 NOP）");

        // 条件为真时要执行
        let code = [
            0x00, 0x20, // MOVS r0, #0
            0x00, 0x29, // CMP r1, #0 ⇒ Z=1
            0x08, 0xbf, // IT EQ
            0x33, 0x20, // MOVEQ r0, #0x33
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(r.r0, 0x33, "IT EQ 条件为真时块内指令要执行");

        // BFI/UBFX/SBFX：`bfi r0,r2,#0,#3`（F362 0002）、`ubfx r0,r0,#4,#8`（F3C0 1007）
        let code = [
            0x01, 0x22, // MOVS r2, #1
            0x62, 0xf3, 0x02, 0x00, // BFI r0, r2, #0, #3
            0xc0, 0xf3, 0x07, 0x10, // UBFX r0, r0, #4, #8
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let r = m.run(0x0800_0000, &[], 0x2000_0000).expect("执行成功");
        assert_eq!(
            r.r0, 0,
            "BFI 后 r0 = (r0 & ~7) | 1，UBFX #4,#8 取第 4 位起 8 位 = 0"
        );

        // 未识别的 32 位指令必须**点名报错**，而不是当分支执行（PC 跑飞）。
        // 0xE8B0 0x0000 是 STM/LDM 那一族里**基址不是 SP** 的形式（本解释器有意不实现：
        // 跑不到它，真要用就点名报错，而不是猜）。基址是 SP 的那两条
        //（`push.w` = E92D / `pop.w` = E8BD）已经在上面实现了。
        let code = [0xb0, 0xe8, 0x00, 0x00, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        let err = m
            .run(0x0800_0000, &[], 0x2000_0000)
            .expect_err("未知的 32 位指令应报错");
        assert!(err.contains("不支持的 32 位指令"), "错误信息应点名：{err}");
    }

    /// **`MUL` 不是 `MLS`**：`Ra == 0b1111` 就是"不累加"（架构规定），
    /// 以前这里一律按 `Ra - Rn*Rm` 算 —— 于是 `mul r2, r0, r7` 变成了
    /// `PC+4 - r0*r7`（**静默算错**，不报错也不跑飞）。
    ///
    /// 杀伤面很宽：clang 把 `x % 常量 == 0` 编成 `mul; ror; cmp; bhi`，
    /// 而本仓库每一处 `every Nms` 的周期判断都是它 —— 解释器里
    /// **周期任务的触发判断整个是错的**，而"跑起来像没事"。
    #[test]
    fn mul_is_not_mls_and_mla_accumulates() {
        // 置 r0 = 3、r1 = 5、r7 = 7（`setup` 的 args 直接写 r0..r7）
        let args = [3, 5, 0, 0, 0, 0, 0, 7];

        // MUL r2, r0, r7 = FB00 F207 ⇒ 21（不是 PC - 21）
        let code = [0x00, 0xfb, 0x07, 0xf2, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &args, 0x2000_0000).expect("执行成功");
        assert_eq!(
            m.regs[2], 21,
            "MUL r2 = r0*r7 = 3*7（Ra=0b1111 表示不累加）"
        );

        // MLA r2, r0, r7, r1 = FB00 1207 ⇒ r1 + r0*r7 = 5 + 21 = 26
        let code = [0x00, 0xfb, 0x07, 0x12, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &args, 0x2000_0000).expect("执行成功");
        assert_eq!(m.regs[2], 26, "MLA r2 = r1 + r0*r7 = 5 + 21");

        // MLS r2, r0, r7, r1 = FB00 1217 ⇒ r1 - r0*r7 = 5 - 21 = -16
        let code = [0x00, 0xfb, 0x17, 0x12, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &args, 0x2000_0000).expect("执行成功");
        assert_eq!(
            m.regs[2], 0xFFFF_FFF0u32,
            "MLS r2 = r1 - r0*r7 = 5 - 21（与 MLA 只差 bit[4]）"
        );
    }

    /// `CLZ` / `RBIT`：clang 把 `x == 0` 编成 `clz; lsrs #5`，
    /// 固件里 `led.set(state.n % 2u32 == 0u32)` 这种最普通的语句就会撞上它。
    #[test]
    fn clz_and_rbit() {
        // CLZ r1, r0 = FAB0 F081：r0 = 1 ⇒ 前导零 31
        let code = [0xb0, 0xfa, 0x80, 0xf1, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &[1], 0x2000_0000).expect("执行成功");
        assert_eq!(m.regs[1], 31, "CLZ(1) = 31");
        // r0 = 0 ⇒ 32
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &[0], 0x2000_0000).expect("执行成功");
        assert_eq!(m.regs[1], 32, "CLZ(0) = 32");

        // RBIT r1, r0 = FA90 F0A1：1 的按位反转 = 0x8000_0000
        let code = [0x90, 0xfa, 0xa0, 0xf1, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &[1], 0x2000_0000).expect("执行成功");
        assert_eq!(m.regs[1], 0x8000_0000, "RBIT(1) = 0x8000_0000");
    }

    /// **前/后变址的立即数访存**（`bit11 = 1`）与 **32 位 `PUSH`/`POP`**。
    ///
    /// 这两族是"启动代码都跑不完"的那一类缺口：clang 在 `-O2` 下把 `.data`/`.bss`
    /// 的搬运展开成 `str r2,[r1],#4`，函数序言用 `push.w {r4-r11,lr}`。
    /// 以前前者落进"寄存器形式带移位"的报错、后者根本不认识 ⇒ 固件连 `main` 都到不了。
    #[test]
    fn post_indexed_access_and_wide_push_pop() {
        // r1 = 0x2000_0000、r2 = 0x1122_3344
        let args = [0, 0x2000_0000, 0x1122_3344];

        // STR r2, [r1], #4 = F841 2B04：先存、再把基址 +4
        let code = [0x41, 0xf8, 0x04, 0x2b, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &args, 0x2000_0000).expect("执行成功");
        assert_eq!(
            m.read_word_public(0x2000_0000),
            0x1122_3344,
            "后变址写要落在**变址前**的地址上"
        );
        assert_eq!(m.regs[1], 0x2000_0004, "后变址写要把基址 +4 写回");

        // LDR r0, [r1, #4]! = F851 0F04（P=1,U=1,W=1）：先变址、再取
        let ram = [0x44, 0x33, 0x22, 0x11, 0xdd, 0xcc, 0xbb, 0xaa];
        let code = [0x51, 0xf8, 0x04, 0x0f, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code), (0x2000_0000, &ram)]);
        m.run(0x0800_0000, &args, 0x3000_0000).expect("执行成功");
        assert_eq!(
            m.regs[0], 0xaabb_ccdd,
            "前变址读要读**变址后**的地址（r1+4）"
        );
        assert_eq!(m.regs[1], 0x2000_0004, "前变址读也要写回基址");

        // LDR r0, [r1, #-4]! = F851 0D04（U=0 ⇒ 负偏移）：基址给 0x2000_0004 ⇒ 读 0x2000_0000
        let code = [0x51, 0xf8, 0x04, 0x0d, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code), (0x2000_0000, &ram)]);
        m.run(0x0800_0000, &[0, 0x2000_0004], 0x3000_0000)
            .expect("执行成功");
        assert_eq!(m.regs[0], 0x1122_3344, "负偏移是**减**，不是加");
        assert_eq!(m.regs[1], 0x2000_0000, "负偏移的写回同样要减");

        // STRB r0, [r1], #-1 = F801 0901（U=0）：写一个字节、基址 -1
        let code = [0x01, 0xf8, 0x01, 0x09, 0x70, 0x47];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &[0xAB, 0x2000_0000], 0x2000_0000)
            .expect("执行成功");
        assert_eq!(m.read_word_public(0x2000_0000) & 0xFF, 0xAB, "按字节写");
        assert_eq!(m.regs[1], 0x1FFF_FFFF, "负的立即数变址要减");

        // PUSH.W {r4-r11, lr} = E92D 4FF0 / POP.W {r4-r11, pc} = E8BD 8FF0
        // r4..r11 由 `setup` 的 args 预置成 4..11，中间用 MOVS 抹掉，弹回来必须一模一样。
        let code = [
            0x2d, 0xe9, 0xf0, 0x4f, // PUSH.W {r4-r11, lr}
            0x00, 0x24, // MOVS r4, #0
            0x00, 0x25, // MOVS r5, #0
            0x00, 0x26, // MOVS r6, #0
            0x00, 0x27, // MOVS r7, #0
            0xbd, 0xe8, 0xf0, 0x8f, // POP.W {r4-r11, pc} ⇒ 返回到哨兵
        ];
        let args = [0, 0, 0, 0, 4, 5, 6, 7, 8, 9, 10, 11];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.run(0x0800_0000, &args, 0x3000_0000).expect("执行成功");
        let restored: Vec<u32> = (4..12).map(|i| m.regs[i]).collect();
        assert_eq!(
            restored,
            vec![4, 5, 6, 7, 8, 9, 10, 11],
            "PUSH.W/POP.W 必须把 r4-r11 原样还回来"
        );
    }

    /// `call_async`：**异步中断注入**。它只做"换 PC + 保/还上下文"，
    /// 关键在于被打断的代码看到的寄存器与标志必须**逐位相同**（真机硬件会替我们压栈，
    /// 解释器里就得自己存）。
    #[test]
    fn call_async_preserves_the_interrupted_context() {
        let code = [
            0x00,
            0xbf, // 0x0800_0000: NOP  ← 在这里"被中断"（执行完它 PC = 0x0800_0002）
            0x09, 0x23, // 0x0800_0002: MOVS r3, #9
            0x70, 0x47, // 0x0800_0004: BX LR（不会走到）
            // ISR @ 0x0800_0006（r0 预置成 0x2000_0000，当写出地址用）
            0x7f, 0x22, // MOVS r2, #0x7F
            0x2a, 0x23, // MOVS r3, #0x2A
            0x02, 0x60, // STR r2, [r0, #0]   ← 真正的**副作用**：写内存
            0x70, 0x47, // BX LR
        ];
        let mut m = Machine::new(&[(0x0800_0000, &code)]);
        m.setup(0x0800_0000, &[0x2000_0000], 0x3000_0000);
        m.step().expect("NOP");
        assert_eq!(m.reg_raw(15), 0x0800_0002);

        m.call_async(0x0800_0006, 0x3000_0000).expect("注入 ISR");
        assert_eq!(
            m.read_word_public(0x2000_0000),
            0x7F,
            "ISR 对**内存**的副作用必须留下（中断真的跑过）"
        );
        assert_eq!(
            (m.reg_raw(2), m.reg_raw(3)),
            (0, 0),
            "ISR 里改掉的 r2/r3 不许漏给被打断的代码"
        );
        assert_eq!(m.reg_raw(0), 0x2000_0000, "r0 也要还原");
        assert_eq!(m.reg_raw(15), 0x0800_0002, "PC 要回到被打断的那一条");
        assert_eq!(
            m.reg_raw(14),
            0x3000_0001,
            "LR 也要还原（ISR 返回用的是它）"
        );
    }
}
