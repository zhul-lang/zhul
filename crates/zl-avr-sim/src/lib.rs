//! 极简 **AVR（ATmega328P）指令解释器**：**只为我们自己生成的指令**而写，
//! 用来在开发机上把 `zl-cgen-avr` 的"形状断言"升级成"语义真跑"。
//!
//! 为什么单独一个 crate（与 `zl-arm` 的 `sim.rs` 并列，而不是塞进 `zl-cgen-avr` 的
//! `#[cfg(test)]`）：① 它是一份**独立实现**（解码/执行都不复用后端的 `isa` 编码函数），
//! 才能和后端互为对照；② `zl-cgen-avr` 的集成测试（`crates/zl-cgen-avr/tests/semantics.rs`）
//! 以 **dev-dependency** 方式引用它 ⇒ 生产构建不引入任何仿真代码（`zl-cgen-avr` 的
//! 依赖仍然只有 `zl-diag`/`zl-mir`/`zl-pkg`）。
//!
//! ## 覆盖范围（**只做后端实际发射的指令**，一条不多）
//!
//! 用 `grep -o "isa::[a-z0-9_]*" crates/zl-cgen-avr/src/lib.rs | sort -u` 得到实际发射
//! 的函数集合，加上 `Asm` 层手写的 `RJMP/RCALL/JMP/CALL` 与常量 `RET/RETI/SEI/CLI`：
//!
//! | 类别 | 指令 |
//! | --- | --- |
//! | 传送 | `LDI` `MOV` `MOVW` `IN` `OUT` `LDS` `STS` `LD Z` `LD Z+` `ST Z` `ST Z+` `PUSH` `POP` |
//! | 算术 | `ADD` `ADC` `SUB` `SBC` `SUBI` `SBCI` `MUL` `INC` `SBIW` |
//! | 逻辑 | `AND` `OR` `EOR` `COM` `LSR` `ROR` |
//! | 比较 | `CP` `CPC` `CPI` |
//! | 位操作 | `SBI` `CBI` `SBIC` `SBIS` `SBRC` `SBRS` |
//! | 分支/调用 | `RJMP` `RCALL` `JMP` `CALL` `RET` `RETI` `BRBS` `BRBC`（含 `BREQ/BRNE/BRCS/BRCC` 等别名编码） |
//! | 中断位 | `SEI` `CLI` |
//!
//! **未覆盖的指令一律返回 [`SimError::UnsupportedOpcode`]（点名 PC 与机器字），绝不静默
//! 当 `NOP`**。没实现的有意留白：`NOP`/`ADIW`/`NEG`/`DEC`/`ANDI`/`ORI`、
//! 全部间接寻址（`LD X/Y`、`LDD/STD`）、`IJMP/ICALL`、`BRxx` 之外的 SREG 位操作（`BSET/BCLR`）、
//! `MULS/MULSU/FMUL*`、`LPM/SPM` 等 —— 后端一条都没发射（`isa` 里有 `neg/dec/adiw` 等函数，
//! 但 `grep isa::` 证明它们没被调用）。
//!
//! ## 内存模型（ATmega328P，数据空间 64 KB 的低 `ram_origin+ram_len`）
//!
//! * **数据空间**：一段 `Vec<u8>`，默认长度 [`ATMEGA328P_DATA_SIZE`] = `0x0900`
//!   （SRAM 从 **0x0100** 起、2 KB ⇒ 最高 0x08FF；数据手册 §7.3 p.18 的地址空间划分）。
//!   地址 `0x00..0x1F` 是**寄存器文件**（模拟器里单独存 `regs[32]`，`LDS/STS` 访问这一段
//!   时按 AVR 的约定落到 `r0..r31`）；`0x20..0x5F` = 标准 I/O、`0x60..0xFF` = 扩展 I/O、
//!   `0x100+` = SRAM。`IN/OUT/SBI/CBI/SBIC/SBIS` 的 `A` 是 **I/O 地址**，数据地址 = `A + 0x20`
//!   （指令集手册 IN p.80 / OUT p.105 / SBI p.116 / CBI p.54；数据手册 Register Summary
//!   p.276 Notes 4 说明 I/O 0x00-0x3F 与数据地址 0x20-0x5F 的 +0x20 关系）。
//! * **程序空间**：`Vec<u16>`（每字 16 位），`PC` 是 **字地址**。`LDS/STS/JMP/CALL` 是
//!   2 字指令（手册 LDS p.91 / STS p.139 / JMP p.82 / CALL p.53 的 `PC ← PC+2`），其余 1 字。
//! * **SREG**：`C=0 Z=1 N=2 V=3 S=4 H=5 T=6 I=7`（手册每页的 `I T H S V N Z C` 位序）。
//! * **栈**：`SPL/SPH` 在数据地址 **0x5D/0x5E**（ATmega328P 芯片包 `[avr.reg]`；
//!   数据手册 Register Summary p.279 `0x3D/0x3E (0x5D/0x5E)`）。`PUSH` = 写 `(SP)` 再
//!   `SP ← SP-1`、`POP` = `SP ← SP+1` 再读（手册 PUSH p.107 / POP p.106 的
//!   "post-decremented / pre-incremented"）；`RCALL/CALL` 压 2 字节返回地址、
//!   `RET/RETI` 弹 2 字节（手册 RCALL p.108 / RET p.109 / CALL p.53）。
//!   压栈的**字节顺序**（低字节先）是解释器的内部约定 —— 对"生成的代码"没有可观测影响
//!   （`RET` 与 `RCALL` 对称），这里如实写明而不是假装手册规定了顺序。
//!
//! ## 外设模型（**这是仿真器的简化，不是真芯片**）
//!
//! 有 **ADC**、**Timer0（含中断派发）**、**USART0（收发 + 三个中断向量）** 三个最小模型；
//! SPI/TWI 的时序**没有建模**（见下面"未建模"）。
//!
//! ### ADC
//!
//! * 用 [`Machine::set_adc_value`] 预置一次转换结果；
//! * 任何对 `ADCSRA`（数据地址 **0x7A**）的写，若 `ADSC`（bit6）被置 1，则**立即视为转换
//!   完成**：把 `ADSC` 清 0，并把结果写进 `ADCL`（0x78，低字节）/`ADCH`（0x79，高 2 位）——
//!   与数据手册 §23.2 p.206 / §23.9.3 p.219 的"结果在 ADCL/ADCH、**先读 ADCL 再读 ADCH**"
//!   同一约定。这**不是**在模拟采样/转换时间，只是让轮询能结束。
//!
//! ### Timer0/1/2 时序 + 波形模型 + 中断派发（2026-11-01 Timer0；2026-11-03 task-62；2026-11-06 task-69；2026-11-07 task-75 补 phase & frequency correct / 模拟比较器捕获 / 写 TCNT 屏蔽 / OCF 延迟 / 自由运行预分频；2026-11-07 task-82 补模拟比较器中断 / GTCCR 预分频复位 / ICP1 同步 / 外部时钟）
//!
//! 模型**照着 `zl-cgen-avr` 实际发射的寄存器写**（数据地址取自芯片包
//! `packages/chip/microchip/atmega328p/chip.toml`，页号见 `SOURCE`）：
//!
//! 本模型给 **Timer0/Timer1/Timer2** 都建了"预分频 → 计数器 → 输出比较 → 引脚电平"的时序：
//! * **预分频（自由运行、Timer0/1 共享）**：预分频器与 `CS` 无关地每个 CPU 周期 +1（Timer0/1
//!   共用一个、Timer2 独立，§16.2 **p.114**："The prescaler is free running … shared by
//!   Timer/Counter1 and Timer/Counter0"）；定时器在自己的分频抽头上取时钟。因此使能后第一个
//!   计数出现在 **1..N 个系统时钟**内（p.114），换 `CS` **不清相位**。`GTCCR.PSRSYNC/PSRASY`
//!   的显式预分频复位**未建模**。
//! * **计数/模式**（每次定时器时钟现读寄存器；完整映射见 [`Machine::timer_mode`]）：
//!   - Timer0/2：`WGM=000` Normal、`001` Phase Correct（TOP=0xFF）、`010` CTC（TOP=OCR0A/
//!     OCR2A）、`011` Fast PWM（TOP=0xFF）、`101` Phase Correct（TOP=OCR0A/OCR2A）、
//!     `111` Fast PWM（TOP=OCR0A/OCR2A）（Table 14-8 p.86 / Table 17-8 p.130）；
//!   - Timer1：`WGM=0` Normal、`1/2/3` Phase Correct（TOP=0xFF/0x1FF/0x3FF）、`4` CTC
//!     （TOP=OCR1A）、`5/6/7` Fast PWM（固定 TOP）、`8` **Phase & Frequency Correct**
//!     （TOP=ICR1）、`9` Phase & Frequency Correct（TOP=OCR1A）、`10` Phase Correct（ICR1）、
//!     `11` Phase Correct（OCR1A）、`12` CTC（ICR1）、`14` Fast PWM（ICR1）、`15` Fast PWM
//!     （OCR1A）（Table 15-5 p.109；CTC §15.9.2 p.100；Phase Correct §15.9.4 p.103；
//!     **Phase & Frequency Correct §15.9.5 p.104-105**）；
//!   - 未建模的 WGM（Timer1 的保留值）⇒ 只数数/置 overflow flag、不驱动 OC，`unmodeled` 登记。
//! * **CTC**：计数器到 TOP 清零；比较匹配置 `OCF`；`TOV` 只在 TOP==MAX 时置（Table 14-8 p.86 /
//!   Table 15-5 p.109 的 "TOV set on MAX"）。
//! * **Fast PWM**：非反相 = **BOTTOM 置位、比较匹配清零**；反相相反（§14.7.3 p.80 /
//!   §15.9.3 p.101 / §17.7.3 p.122）；`TOV` 在计数器到 TOP 时置。
//! * **Phase Correct PWM**：BOTTOM→TOP→BOTTOM 双斜率；非反相 = **上计数比较清零、下计数比较
//!   置位**；TOP 只保持一个时钟；周期 = 2·TOP；`TOV` 在 BOTTOM 置（§14.7.4 p.81 /
//!   §15.9.4 p.103 / §17.7.4 p.123）。
//! * **Phase & Frequency Correct PWM（Timer1 WGM=8/9，§15.9.5 p.104-105）**：波形语义与
//!   Phase Correct 相同（双斜率、周期 2·TOP、上计数清零/下计数置位），**唯一区别是 `OCR1x`
//!   缓冲在 BOTTOM 更新**（p.104："The main difference … is the time the OCR1x register is
//!   updated by the OCR1x buffer register"）；频率 f = fclk/(2·N·TOP)（p.105）。
//! * **OCR 双缓冲**（§15.4 p.98）：PWM 运行中写 `OCRx` 先暂存；Fast PWM 在 **BOTTOM**、
//!   Phase Correct 在 **TOP**、Phase & Frequency Correct 在 **BOTTOM** 生效；
//!   Normal/CTC 关闭双缓冲（立即生效）。
//! * **FOC 强制比较**：写 `FOC0x`/`FOC1x`/`FOC2x`（strobe、读回 0）只在**非 PWM 模式**立即
//!   按 COM 位做一次比较动作，不置中断 flag、不清计数器（§14.9.2 p.86 / §15.11.3 p.111 /
//!   §17.11.2 p.130）。
//! * **输入捕获（Timer1）**：捕获源由 **`ACSR.ACIC`** 选：`ACIC=0` = **ICP1(PB0)**、`ACIC=1` =
//!   **模拟比较器输出 ACO**（§15.6.1 p.96 / §22.3.2 p.204）；边沿由 `TCCR1B.ICES1` 选，
//!   `ICNC1=1` 时再延迟 4 个系统时钟（§15.6.2 p.97）；捕获时 `ICR1 ← TCNT1`、置 `ICF1`
//!   （§15.6 p.95-96；`ICR1` 作 TOP 的 WGM 下计数器到 TOP 也置 ICF1，§15.11.9 p.113）。
//!   **ICP1/ACO 先过同步器**（§15.6.1 p.96：与 T1 相同的同步/边沿检测逻辑；§16.3 p.114 的
//!   T1 同步延迟 2.5-3.5 系统时钟，本模型按 **2 个 CPU 周期**近似）。
//!   `ACSR.ACO` 由 [`Machine::set_analog_comparator_output`] 注入（sim 没有模拟电路），
//!   读回反映该值（`ACD=1` 时按低）。
//! * **模拟比较器中断**：`ACSR.ACIE=1` 且 `ACI=1` ⇒ 派发 **`ANALOG COMP`** 向量
//!   （Table 11-1 p.49 的 Vector No.24 ⇒ 4 字节 JMP 向量字地址 **46**）；`ACI` 由
//!   **`ACIS1:0`** 选的事件置位（Table 22-2 p.204：00 = 输出翻转、01 = 保留、10 = 下降沿、
//!   11 = 上升沿）；响应向量时硬件清 `ACI`，也可写 1 清；`ACBG`（bit6）可写读回
//!   （§22.3.2 p.203）。
//! * **`GTCCR` 预分频复位**（§16.4.1 p.115）：写 `PSRSYNC`(bit0) 复位 Timer0/1 **共享**预分频
//!   相位、`PSRASY`(bit1) 复位 Timer2 预分频相位（位写 1 后由硬件自清）；`TSM`(bit7)=1 时写入
//!   的 PSR 位被**保持**（复位信号一直有效 ⇒ 定时器停住、`GTCCR` 读回该位），TSM 写 0 时硬件
//!   清 PSR 位、定时器同时恢复计数。
//! * **外部时钟（`CS=110/111`，仅 Timer0/1）**：T0=PD4 / T1=PD5（p.3）；`110` = 引脚**下降沿**、
//!   `111` = **上升沿**计数（Table 14-9 p.87 / Table 15-6 p.110）；引脚电平用
//!   [`Machine::set_pin_input`] 注入（"transitions on the T0/T1 pin will clock the counter even
//!   if the pin is configured as an output"，p.87/p.110）。边沿经 **2 个 CPU 周期**同步后推进
//!   计数器（§16.3 p.114 的同步+边沿检测延迟 2.5-3.5 系统时钟的近似）。
//! * **写 `TCNTx` 屏蔽下一个比较匹配**（§14.9.3 p.87 / §15.11.3 p.111 / §17.11.3 p.131）：
//!   写计数器后的下一个定时器时钟不产生比较匹配事件（flag 与 OC 动作都不做）。
//! * **`OCF` 硬件延迟**：比较匹配在定时器时钟 T 发生，`OCF` 在**下一个定时器时钟**才置位
//!   （§14.6 p.76 / §15.5 p.97 / §17.5 p.118）。`TOV`/`ICF` 不延迟（按各自手册时刻）。
//! * **输出比较引脚（非 PWM 模式）**：`COM=01` toggle / `10` clear / `11` set
//!   （Table 14-5 p.85 / Table 15-2 p.108 / Table 17-5 p.129）；PWM 模式 `COM=00/01` 时 OC
//!   断开、引脚回到 `PORT` 锁存值。
//! * **16 位寄存器写序**：`ICR1`/`OCR1x` 的写高字节只进 TEMP、写低字节才一起生效
//!   （§15.3 p.91-93），模型用锁存值复现。
//! * **引脚电平时间线**：`Machine::pin_level` 给出 6 个 PWM 脚 + `PD1`(TXD) 的当前电平；
//!   `Machine::trace_pins` + `Machine::pin_events` 记录 `(CPU 周期, 端口, 位, 电平)` 变化序列；
//!   输出脚电平同时写回 `PINx`（§13.2.4 p.60）。
//! * **中断**：Timer0/1/2 的向量都参与派发，优先级按向量地址升序（§6.7 p.15）：
//!   Timer2 COMPA(字14) → COMPB(16) → OVF(18) → Timer1 CAPT(20) → COMPA(22) → COMPB(24) →
//!   OVF(26) → Timer0 COMPA(28) → COMPB(30) → OVF(32) → USART RX(36) → UDRE(38) → TX(40)
//!   （Table 11-1 p.49；字地址 = 2×(VectorNo−1)），响应时硬件清对应 `TIFRx` flag
//!   （§14.9.7 p.88 / §15.11.9 p.113 / §17.11.7 p.132）。
//!
//! | 寄存器 | 数据地址 | 出处 |
//! | --- | --- | --- |
//! | `TCCR0A` / `TCCR0B` | 0x44 / 0x45 | 数据手册 §14.9 p.84-87、Register Summary p.279 |
//! | `TCNT0` / `OCR0A` / `OCR0B` | 0x46 / 0x47 / 0x48 | 数据手册 §14.9.3-14.9.5 p.87 |
//! | `TIFR0`（`TOV0`=bit0 / `OCF0A`=bit1 / `OCF0B`=bit2） | 0x55（I/O 0x35） | 数据手册 §14.9.7 p.88、p.280 |
//! | `TIMSK0`（`TOIE0`=bit0 / `OCIE0A`=bit1 / `OCIE0B`=bit2） | 0x6E | 数据手册 §14.9.6 p.88、p.278 |
//!
//! * **时钟选择**：`TCCR0B.CS02:0`（Table 14-9 **p.87**）：`000` 停、`001` clk/1、`010` clk/8、
//!   `011` clk/64、`100` clk/256、`101` clk/1024；`110/111`（外部 T0 引脚时钟）**未建模 ⇒
//!   明确当成"计时器停止"**（[`Machine::timer0_has_unmodeled_config`] 会变 true）。
//! * **计数**：`TCNT0` 每个定时器时钟 +1（按自由运行的预分频相位取时钟）；
//!   `255 → 0` 时置 `TIFR0.TOV0`；`TCNT0` 增到等于 `OCR0A`/`OCR0B` 时**下一个定时器时钟**
//!   置 `OCF0A`/`OCF0B`（§14.6 p.76；写 `TCNT0` 后的下一个比较匹配被屏蔽，§14.9.3 p.87）。
//! * **标志清除**：`TIFR0` 是**写 1 清零**（手册 p.88："TOV0 is cleared by … writing a logic
//!   one to the flag"）；写 0 不清。**硬件在响应向量时也会清对应 flag**（p.15-16、p.88）。
//! * **派发**（手册 §6.7 p.15 / §6.7.1 p.16）：在**指令边界**（多周期指令执行完才响应，
//!   p.16 原句）、`SREG.I=1` 且对应 `TIMSK0` 位使能、`TIFR0` flag 置位时：硬件清 `I`、
//!   把**返回地址（当前 PC）压栈 2 字节**、清对应 flag、跳向量地址；响应固定记 **4 个周期**
//!   （p.16："interrupt execution response … is four clock cycles minimum"），随后执行向量表
//!   里的 `JMP`（3 周期）进 ISR。`RETI` 弹 PC 并**置 `I`**（p.15/p.16，4 周期）。**SEI 后面
//!   那条指令先执行完才响应挂起中断**（p.16 原句）⇒ 本实现用 `sei_delay` 一位实现。
//! * **向量地址**：ATmega328P 的 32 KB 用 **4 字节 `JMP` 向量**（`zl-cgen-avr` 对
//!   `flash_len > 8192` 如此发射），向量号 0 起算 ⇒ 第 n 号向量在**字节地址 `4n` / 字地址
//!   `2n`**。数据手册 **Table 11-1 p.49**：`TIMER0 COMPA` = Vector No.15（0 起算 14，字 28）、
//!   `TIMER0 COMPB` = 16（0 起算 15，字 30）、**`TIMER0 OVF` = 17（0 起算 16，字 32 = 0x20）**；
//!   芯片包 `chip.toml` 的 `[avr.vec] TIMER0_OVF = 16`（0 起算）与 avr-libc `iom328p.h:845`
//!   的 `TIMER0_OVF_vect_num 16` 一致 ⇒ 默认三个向量取字地址 **28/30/32**。
//! * **优先级**：向量号小的先响应（手册 p.15："lower address higher priority"）⇒
//!   COMPA(14) > COMPB(15) > OVF(16)。
//!
//! ### 外部中断 INT0/INT1/PCINT0/1/2 与自定义 `interrupt`（task-138/146/150/154）
//!
//! 按数据手册 **§12 p.53-55** 建模 INT0（PD2）/ INT1（PD3）两条（寄存器地址/位见：
//! `EICRA` 数据地址 **0x69**、`ISC01:0`=bit1:0（INT0）、`ISC11:10`=bit3:2（INT1）
//! （§12.2.1 **p.54**，Table 12-1/12-2 p.54：00 低电平 / 01 任意逻辑变化 / 10 下降沿 /
//! 11 上升沿）；`EIMSK` 数据地址 **0x3D**
//! （I/O 0x1D，bit0=INT0 / bit1=INT1，§12.2.2 **p.55**）；`EIFR` 数据地址 **0x3C**（I/O 0x1C，
//! bit0=INTF0 / bit1=INTF1，**写 1 清**、执行向量时也清，§12.2.3 **p.55**））：
//! * 引脚 **PD2=INT0 / PD3=INT1**（p.3 Figure 1-1 / §13.3.3 p.70 Table 13-9）用电平注入
//!   [`Machine::set_pin_input`]：边沿模式匹配时置 `EIFR.INTF0`；低电平模式不置标志、由
//!   [`Machine::pending_interrupt`] 按引脚低电平请求（§12.2.3 p.55 的 "always cleared when
//!   configured as a level interrupt"）；
//! * 派发与其它中断同一框架（指令边界、`SREG.I`、响应 4 周期）；**INT0/INT1 向量字地址 2/4**
//!   （Table 11-1 p.49 No.2/No.3 ⇒ 0 起算 1/2；32KB 4 字节 JMP 向量 ⇒ 2×向量号），响应时硬件清
//!   对应的 INTF0/INTF1；同时 pending 时 **INT0（字 2）先于 INT1（字 4）**（§6.7 p.15）；
//! * **PCINT0/1/2**（task-150）：`PCICR` **§12.2.4 p.56** 数据地址 0x68（bit0/1/2 使能组）、
//!   `PCIFR` **§12.2.5 p.56** 数据地址 0x3B（I/O 0x1B，bit0/1/2 标志，**写 1 清**、执行向量时清）、
//!   `PCMSK0/1/2` **§12.2.6-12.2.8 p.57** 数据地址 0x6B/0x6C/0x6D（每组引脚掩码：组 0 =
//!   PB0..PB7、组 1 = PC0..PC6、组 2 = PD0..PD7）；任意注入引脚**逻辑变化**且被 PCMSKx 选中
//!   ⇒ 置对应 `PCIFn`；`PCICRn.PCIEn` 使能后派发到向量 `PCINTn`（Table 11-1 p.49 No.4/5/6
//!   ⇒ 字地址 6/8/10）；**任意变化、无极性**（§12 p.53）；响应时硬件清 `PCIFn`；
//!   优先级按向量地址：INT0(2) < INT1(4) < PCINT0(6) < PCINT1(8) < PCINT2(10)。
//! * **自定义 `interrupt <向量>`**（task-154/159）：派发模型**已覆盖** `TIMER0_OVF` /
//!   `TIMER1_OVF` / `TIMER2_OVF`（`TIMSKx.TOIEx` 使能 + `TIFRx.TOVx` 置位 ⇒ 向量字
//!   32/26/18；TCCRxB 预分频与 TCNTx 计数模型见"定时器"一节）⇒ 自定义 ISR 可直接真跑；
//!   无需新增寄存器语义（只是向量表多一条指向自定义 ISR 的 JMP）。
//!   **task-159 修到模拟器一个 16 位溢出检测 bug**：Normal/CTC 分支原来用"回绕后 > max"
//!   判断溢出，`0xFFFF + 1` 在 u16 里回绕成 0 导致 **Timer1 溢出永远检测不到**（Timer0/2
//!   的 8 位计数不受影响）；现在改为"回绕前先看 `prev >= max`"（§15.11.9 p.113 TOV1）。
//!   为把 **4.19 s 的 Timer1 溢出**压到几个周期内真跑，新增 [`Machine::set_timer_counter`]
//!   注入 API（等价于写 `TCNTn`，只改计数、不动 TCCR/TIMSK/TIFR）。
//! * 简化/边界：不建模引脚同步器与 "I/O clock" 门控（§12 p.53），注入边沿立即生效；
//!   不建模中断延迟/抖动；PCINT **没有极性选择**（只有任意变化）。
//!
//! ### USART0（2026-11-01 新增；2026-11-02 补 2 级 FIFO/DOR、UDRE 写语义、帧时间）
//!
//! 模型做**CPU 视角的寄存器语义 + 收发时序 + 外部注入/捕获 + 中断派发**（数据地址来自芯片包
//! `[avr.reg]`，位定义/初值见 ATmega328P 数据手册 **§19.10 p.159-162**）：
//!
//! | 寄存器 | 数据地址 | 模型行为 |
//! | --- | --- | --- |
//! | `UDR0` | 0xC6 | **写** = 装载发送缓冲（§19.10.1 p.159）：`UDRE0=1` 时接受、变 0；`UDRE0=0` 时**忽略**并计数（[`Machine::usart_tx_ignored_writes`]）。**读** = 从 2 级接收 FIFO 弹一级（p.159）、并把该字节的 `FE0/UPE0` 标志带出、清 `DOR0`；空读回 0 |
//! | `UCSR0A` | 0xC0 | 读回动态状态：`RXC0`(bit7)=FIFO 非空、`TXC0`(bit6)=整帧发完、`UDRE0`(bit5)=发送缓冲空（复位值 1）、`FE0`(bit4)/`DOR0`(bit3)/`UPE0`(bit2)、`U2X0`(bit1)。**写**：只认 `U2X0`；`TXC0` 写 1 清（§19.10.2 p.159-160） |
//! | `UCSR0B` | 0xC1 | 控制位原样保存（`RXCIE0`/`TXCIE0`/`UDRIE0`/`RXEN0`/`TXEN0`…，§19.10.3 p.160）；`RXEN0` 写 0 时**冲刷接收 2 级 FIFO + 在途字节**（§19.7.3 p.154） |
//! | `UCSR0C` / `UBRR0L` / `UBRR0H` | 0xC2 / 0xC4 / 0xC5 | `UCSR0C` 保存（帧格式不建模，模型固定 8N1）；`UBRR0` **参与时间计算**（见下） |
//!
//! **时间模型（逐位）**：一位 = `divisor · (UBRR0+1)` 个 CPU 周期，`divisor` = 16 普通 /
//! 8 双速（**Table 19-1 p.146**；§19.3.2 p.146："reduce the divisor of the baud rate divider
//! from 16 to 8"）；一帧 = **10 位**（1 起始 + 8 数据 LSB 先 + 1 停止，**§19.4 p.147-148**）。
//! 位时钟**逐 CPU 周期**推进（不是"整字节到达"）。
//! * **发送（逐位 TXD 电平）**：写 `UDR0` 只装载**发送缓冲**（`UDRE0=0`，§19.6.3 p.151）；
//!   下一位时钟把数据搬进**移位寄存器**（`UDRE0` 回 1）并开始一帧：起始位**低**、8 个数据位
//!   `b0..b7`（LSB 先）、停止位**高**；发满 10 位 ⇒ 字节进 [`Machine::usart_tx_bytes`]、
//!   `TXC0=1`、TXD 回空闲高；缓冲里若还有下一字节则**同一拍**开始下一帧（帧间无空拍，
//!   §19.6.1 p.150 "loaded immediately after the last stop bit"）。TXD 电平可用
//!   [`Machine::usart_tx_line`] 或 `trace_pins(&[(3,1)])` 拿时间线；每字节发完的周期数在
//!   [`Machine::usart_tx_cycle_marks`]。
//! * **接收（逐位采样简化）**：[`Machine::inject_usart_rx`] 注入的字节被排成一帧帧送进
//!   RX 线：起始位低、数据位 LSB 先、停止位高；帧尾**采到停止位**后把字节交付给
//!   **2 级接收 FIFO**（§19.10.1 p.159）⇒ `RXC0=1`；CPU 读 `UDR0` 弹一级。FIFO 已满
//!   （2 个未读）时再到达的字节**丢弃**并置 `DOR0`（§19.7.4 p.154），`DOR0` 由**读 `UDR0`**
//!   清 0。注入可带 `FE`/`UPE` 标志：带 `FE` 时停止位被驱动成**低**，帧尾采样到 0 ⇒ 置
//!   `FE0`（§19.7.4 p.154 "A frame error … first stop bit is zero"）。
//! * **`UBRR0 = 0` 是合法的最快档**（不是"错误配置"）：一位 = 16 个 CPU 周期（普通）/
//!   8 个（`U2X0=1`），模型照算；真正不建模的是**收发双方波特率误差**（见"未建模"）。
//! * **中断**：`TXC0`/TXCIE 的响应清 `TXC0` 在派发里（§19.6.3 p.152）。
//!
//! **中断**（三个向量，编号见数据手册 Table 11-1 p.49；32 KB 设备 4 字节 `JMP` 向量
//! ⇒ 字地址 = 2×编号）：
//!
//! | 源 | 向量号（0 起算） | 字地址 | 触发条件 | 响应时清什么 |
//! | --- | --- | --- | --- | --- |
//! | `USART RX` | 18 | **36** | `RXCIE0=1` 且 2 级 FIFO 非空（`RXC0`） | **不清**：`RXC0` 由读 `UDR0` 清（§19.7.3 p.154） |
//! | `USART UDRE` | 19 | **38** | `UDRIE0=1` 且 `UDRE0=1`（发送缓冲空；ISR 必须写数据或关 `UDRIE`，§19.6.3 p.151） | **不清**：`UDRE0` 由写 `UDR0` 清 |
//! | `USART TX` | 20 | **40** | `TXCIE0=1` 且 `TXC0=1` | 硬件清 `TXC0`（§19.6.3 p.152） |
//!
//! 派发与 Timer0 **同一框架**（指令边界、`SREG.I=1`、`SEI` 后一条指令先执行、响应 4 周期；
//! 优先级按向量号小者先：Timer0 COMPA(28) → COMPB(30) → OVF(32) → USART RX(36) → UDRE(38) → TX(40)）。
//! 外部注入用 [`Machine::inject_usart_rx`] / [`Machine::inject_usart_rx_with_flags`]；
//! TX 字节流用 [`Machine::usart_tx_bytes`] 取。
//!
//! **仍然故意不建模的 USART 行为（明确不触发，不静默冒充）**：
//! * **起始位检测/位采样/RX 移位寄存器逐位时序**：接收侧把一帧当作"一个字节按时钟到达"，
//!   不做 16× 过采样、噪声抑制、起始位毛刺过滤；`FE0/UPE0` 只能**注入**，不做真实帧解码
//!   （校验位也不生成/校验）；
//! * **晶振误差/波特率误差**（`UBRR0` 按精确除法算）、`MPCM` 多处理器模式、9 位模式、
//!   同步模式/MSPIM、break 检测；
//! * `RXEN0`/`TXEN0` 的门控只做了 `RXEN0→0` 清接收侧；`TXEN0=0` 仍可写 `UDR0` 发射；
//! * 手册说 `SBIC/SBIS/SBI/CBI` 读 `UDR0`/`UCSR0A` 会改变 FIFO 状态（p.159）——本模型**没有**
//!   模拟位测试/读改写指令的 FIFO 副作用（后端也不用这类指令访问 UDR）；
//! * 中断响应延迟/抖动、外设时钟门控（`PRR`）、睡眠等。
//!
//! ### 未建模（**明确不触发/不保证，不静默冒充**）
//!
//! * **电气/物理层**：不建模引脚驱动强度/上升沿/负载电容/串扰/噪声/毛刺、晶振误差/温漂/
//!   电源电压、传播延迟、`PRR` 掉电、睡眠模式；周期模型是**指令周期表**，不含外设等待/中断抖动。
//! * **定时器模式**：已建模 Normal / CTC / Fast PWM / Phase Correct / Phase & Frequency
//!   Correct（映射见 `Machine::timer_mode`）与 **外部时钟 T0/T1**；**未建模**：Timer1 的
//!   保留 WGM、定时器引脚（T0/T1）输入同步的精确 2.5-3.5 周期延迟（模型统一取 2 周期）、
//!   `GTCCR.TSM` 保持期间的精确时钟相位（模型把复位信号保持为"相位=0+定时器停"）、
//!   `TCNTx` 写入的其它硬件细节（"屏蔽下一个比较匹配"已建模）、`TIFR` 的总线同步细节。
//! * **模拟比较器**：ACO 由 API 注入，**未建模电气特性**（迟滞/输入失调/传播延迟/带隙建立
//!   时间、ACBG 的实际电压）；ACO 同步延迟 1-2 时钟（§22.3.2 p.203）未建模（注入即生效）；
//!   `ACIS=01` 为保留值（不触发，按 Table 22-2 处理）；`ACSR.ACI` 的中断派发已建模。
//! * **外部中断**：建模 **INT0/INT1 与 PCINT0/1/2**（EICRA/EIMSK/EIFR/PCICR/PCIFR/PCMSK*，
//!   §12 p.53-57）；**未建模**：引脚同步器与边沿检测所需的 I/O clock
//!   门控（§12 p.53；注入边沿立即生效）、中断延迟/抖动。
//! * **Timer1/Timer2 中断**：向量派发已建模；但**中断响应延迟/抖动**与 `TIMSK` 使能瞬间的
//!   边界行为不建模（指令边界原子、响应固定 4 周期）。
//! * **输入捕获细节**：不建模 ICP1/ACO 的输入同步器（§15.6.1 p.96 的 2 个周期同步）、
//!   ICNC 固定按 4 个系统时钟延迟、捕获值按"边沿到达时的 TCNT1"（无亚周期抖动）；
//!   `ACSR.ACD` 断开比较器只影响 ACO 读回/捕获源有效性与 ACI，不模拟电源电流。
//! * **FOC**：PWM 模式下写 FOC 按手册忽略；OCR 的**读回语义**（TEMP/生效值）未区分。
//! * **预分频**：自由运行相位已建模（Timer0/1 共享、Timer2 独立）；`GTCCR.PSRSYNC/PSRASY`
//!   的显式复位与 `TSM` 保持已建模（§16.4.1 p.115）；未建模的是写 PSR 位时的精确亚周期相位。
//! * **USART**：不建模 16× 过采样/多数表决/起始位毛刺过滤/噪声、收发双方波特率误差
//!   （假设位边界对齐）、同步模式/MSPIM、9 位模式、MPCM、break、校验位生成/校验
//!   （`UPE` 只能注入）、`SBIC/SBIS` 读 `UDR0`/`UCSR0A` 的 FIFO 副作用、`TXEN0=0` 时写
//!   `UDR0` 的行为（本模型仍按 UDRE/缓冲锁定）；`RXEN0` 门控只做了"清 0 冲刷接收侧"。
//! * SPI/TWI 的时序、看门狗、EEPROM、ADC 采样时间（ADC 只有"写 ADSC 即完成"）。
//! * `SREG.T`（`BLD/BST` 未实现）与其它未在"指令覆盖"表里的指令 ⇒ [`SimError::UnsupportedOpcode`]。
//!
//! ### 周期模型
//!
//! [`Machine::cycles`] 累计**已执行的 CPU 周期**，逐条按 ATmega328P 数据手册
//! **§31 Instruction Set Summary p.281-284** 的 Cycles 列：
//! 1 周期（`ADD/ADC/SUB/SBC/SUBI/SBCI/AND/OR/EOR/COM/INC/CP/CPC/CPI/LSR/ROR/MOV/MOVW/LDI/
//! IN/OUT/SEI/CLI`）、2 周期（`MUL/SBIW/RJMP/SBI/CBI/LDS/STS/LD Z/Z+/ST Z/Z+/PUSH/POP`）、
//! 3 周期（`JMP/RCALL`）、4 周期（`CALL/RET/RETI`）；`BRBS/BRBC` 1（不跳）/2（跳）；
//! `SBIC/SBIS/SBRC/SBRS` 1（不跳）/2（跳过 1 字）/3（跳过 2 字）（p.282）。
//! 中断响应另记 4 周期（p.16）。**这不是周期精确的芯片模型**：预分频相位、中断响应延迟的
//! 抖动、外设等待周期都没建模 —— 所以 `every` 的周期只能验证"量级/次数正确"，**不是**真板
//! 时序（真板一律**未验证 ✗**）。
//!
//! ## 证据边界（**sim ≠ 真芯片**）
//!
//! 这里的"真跑"指：**后端生成的机器码**被这份解释器按指令集手册的语义执行，观测到的
//! RAM/寄存器结果与 ZL 语义一致（含 `every`：Timer0 溢出 ⇒ 中断派发 ⇒ ISR 改 `state` ⇒
//! 主循环可见）。它**不能**证明：真芯片的周期精确度/中断延迟抖动、外设寄存器的完整行为
//! （ADC/Timer0/USART0 都是简化模型）、以及真板电气行为 —— 真板一律"**未验证 ✗**"。
//!
//! **停机点**（后端用 `RJMP .` 当 `__halt__`）之后本解释器**不再派发中断**（真芯片会继续响应
//! 中断、在自环里反复进 ISR）；`every` 的语义测试都在主循环里等条件，不依赖停机后的行为。
//!
//! 语义出处：仓库内 `packages/chip/microchip/atmega328p/vendor/AVR-Instruction-Set-Manual.pdf`
//! （DS40002198A，SHA-256 见该目录 `SOURCE.md`）；本文件里引用的"p.N"指这份 PDF 的页码
//! （每页页脚 `DS40002198A-page N`）。**没有抽到就不写页码**。

/// ATmega328P 的数据空间长度：`ram_origin 0x0100 + ram_len 2048 = 0x0900`。
///
/// 数据手册 **§7.3 p.18**（前 32 = 寄存器文件、64 = 标准 I/O、160 = 扩展 I/O、其后 SRAM）
/// ＋ 芯片包 `[chip] ram_origin/ram_len`。
pub const ATMEGA328P_DATA_SIZE: usize = 0x0900;

/// `SREG` 的位号（手册每页 `I T H S V N Z C` 的顺序；`C` 是 bit0）。
pub mod sreg {
    /// Carry（进位/借位）。
    pub const C: u8 = 0;
    /// Zero。
    pub const Z: u8 = 1;
    /// Negative。
    pub const N: u8 = 2;
    /// Two's complement overflow。
    pub const V: u8 = 3;
    /// Signed 标志（`N ⊕ V`）。
    pub const S: u8 = 4;
    /// Half carry。
    pub const H: u8 = 5;
    /// Transfer（`BLD/BST` 用；本解释器只是保存它）。
    pub const T: u8 = 6;
    /// Global interrupt enable（`SEI/CLI/RETI` 改它；**不派发中断**）。
    pub const I: u8 = 7;
}

/// 寄存器文件在数据空间里的起始地址（`r0` = 数据地址 0x00）。
const REG_FILE_BASE: u16 = 0x00;
/// 标准 I/O 空间在数据空间里的起始地址（`IN/OUT` 的 `A + 0x20`）。
const IO_BASE: u16 = 0x20;
/// `SPL` 的数据地址（ATmega328P 芯片包 `[avr.reg] SPL = 0x5D`）。
const SPL: u16 = 0x5D;
/// `SPH` 的数据地址。
const SPH: u16 = 0x5E;
/// `SREG` 的数据地址（I/O 地址 **0x3F** ⇒ 数据地址 0x5F；数据手册 Register Summary
/// p.276/p.280 的 `(0x5F) SREG`，`IN/OUT` 的 I/O 地址换算见模块头）。
///
/// **必须映射**：`zl-cgen-avr` 的 ISR 现场保存就是 `IN r0,SREG` / `OUT SREG,r0`，
/// 不映射的话 ISR 退出会把主程序被打断时的 C/Z 等标志静默清掉 —— 主循环的条件分支
/// 会跳错（2026-11-01 给 `every` 做真跑验证时抓到的 sim 模型缺陷）。
const SREG: u16 = 0x5F;
/// `ADCL` 的数据地址（ADC 结果低字节）。
const ADCL: u16 = 0x78;
/// `ADCH` 的数据地址（ADC 结果高 2 位）。
const ADCH: u16 = 0x79;
/// `ADCSRA` 的数据地址（bit6 = `ADSC`）。
const ADCSRA: u16 = 0x7A;
/// `ADCSRA.ADSC` 的位号（写 1 启动一次转换；转换完成后硬件清零）。
const ADCSRA_ADSC: u8 = 6;

// ───────────────────────────── Timer0 寄存器（ATmega328P）─────────────────────────────
//
// 数据地址全部来自芯片包 `[avr.reg]`（`packages/chip/microchip/atmega328p/chip.toml`），
// 页号见该包 `SOURCE`：TCCR0A/B = 0x44/0x45（数据手册 p.279）、TCNT0/OCR0A/OCR0B =
// 0x46/0x47/0x48（p.279 与 §14.9 p.87）、TIFR0 = 0x55（p.280、§14.9.7 p.88）、
// TIMSK0 = 0x6E（p.278、§14.9.6 p.88）。
/// `TCCR0A`（波形模式；本模型只支持 `WGM02:0 = 000` 普通模式）。
const TCCR0A: u16 = 0x44;
/// `TCCR0B`（`CS02:0` 时钟选择，Table 14-9 p.87）。
const TCCR0B: u16 = 0x45;
/// `TCNT0`（8 位计数器）。
const TCNT0: u16 = 0x46;
/// `OCR0A`（比较匹配 A）。
const OCR0A: u16 = 0x47;
/// `OCR0B`（比较匹配 B）。
const OCR0B: u16 = 0x48;
/// `TIFR0`（`TOV0`=bit0 / `OCF0A`=bit1 / `OCF0B`=bit2；**写 1 清零**，p.88）。
const TIFR0: u16 = 0x55;
/// `TIMSK0`（`TOIE0`=bit0 / `OCIE0A`=bit1 / `OCIE0B`=bit2，p.88）。
const TIMSK0: u16 = 0x6E;
/// `TIFR0.TOV0` 位号（Timer0 溢出标志）。
const TOV0: u8 = 0;
/// `TIFR0.OCF0A` 位号。
const OCF0A: u8 = 1;
/// `TIFR0.OCF0B` 位号。
const OCF0B: u8 = 2;
/// `TIMSK0.TOIE0` 位号。
const TOIE0: u8 = 0;
/// `TIMSK0.OCIE0A` 位号。
const OCIE0A: u8 = 1;
/// `TIMSK0.OCIE0B` 位号。
const OCIE0B: u8 = 2;
// ───────────────────────────── USART0 寄存器（ATmega328P）─────────────────────────────
//
// 数据地址来自芯片包 `[avr.reg]`（`chip.toml`，与数据手册 Register Summary p.276 的括号值
// 一致）；位定义与初值见 §19.10 p.159-162（UCSR0A 初值 `0010_0000` ⇒ UDRE0=1）。
/// `UCSR0A`（状态：RXC0=bit7 / TXC0=bit6 / UDRE0=bit5 / FE0 / DOR0 / UPE0 / U2X0 / MPCM0）。
const UCSR0A: u16 = 0xC0;
/// `UCSR0B`（控制：RXCIE0=bit7 / TXCIE0=bit6 / UDRIE0=bit5 / RXEN0=bit4 / TXEN0=bit3 / UCSZ02 / RXB80 / TXB80）。
const UCSR0B: u16 = 0xC1;
/// `UBRR0L`（波特率分频低 8 位；§19.10.5 p.162）。
const UBRR0L: u16 = 0xC4;
/// `UBRR0H`（波特率分频高 4 位；§19.10.5 p.162）。
const UBRR0H: u16 = 0xC5;
/// `UDR0`（写 = TX 缓冲、读 = RX 缓冲；§19.10.1 p.159）。
const UDR0: u16 = 0xC6;
/// `UCSR0A.RXC0` 位号（接收完成：有未读数据）。
const RXC0: u8 = 7;
/// `UCSR0A.TXC0` 位号（发送完成；写 1 可清零，§19.10.2 p.159）。
const TXC0: u8 = 6;
/// `UCSR0A.UDRE0` 位号（发送缓冲空；复位值 1，§19.10.2 p.159）。
const UDRE0: u8 = 5;
/// `UCSR0A.FE0` 位号（帧错误；§19.10.2 p.159）。
const FE0: u8 = 4;
/// `UCSR0A.DOR0` 位号（数据溢出；§19.7.4 p.154 / §19.10.2 p.159）。
const DOR0: u8 = 3;
/// `UCSR0A.UPE0` 位号（校验错误；§19.10.2 p.160）。
const UPE0: u8 = 2;
/// `UCSR0A.U2X0` 位号（双速：位周期 = 8·(UBRR0+1)；Table 19-1 p.146）。
const U2X0: u8 = 1;
/// `UCSR0B.RXCIE0` 位号（接收完成中断使能；§19.10.3 p.160）。
const RXCIE0: u8 = 7;
/// `UCSR0B.TXCIE0` 位号（发送完成中断使能）。
const TXCIE0: u8 = 6;
/// `UCSR0B.UDRIE0` 位号（数据寄存器空中断使能）。
const UDRIE0: u8 = 5;
/// `UCSR0B.RXEN0` 位号（接收使能；清 0 时接收缓冲被冲刷，§19.7.3 p.154）。
const RXEN0: u8 = 4;
/// `UCSR0B.TXEN0` 位号（发送使能；使能后 TXD 引脚由 USART 接管，§19.6 p.150 / §19.10.3 p.160）。
const TXEN0: u8 = 3;
/// ATmega328P 的 `USART RX` 向量字地址：Vector No.19（0 起算 18）× 2 = **36**（Table 11-1 p.49）。
const USART_RX_VECTOR_WORD: u16 = 36;
/// `USART UDRE` 向量字地址：Vector No.20（0 起算 19）× 2 = **38**。
const USART_UDRE_VECTOR_WORD: u16 = 38;
/// `USART TX` 向量字地址：Vector No.21（0 起算 20）× 2 = **40**（本后端不用 TXCIE，但模型支持）。
const USART_TX_VECTOR_WORD: u16 = 40;

/// ATmega328P 的 `TIMER0 COMPA` 向量字地址：Vector No.15（0 起算 14）× 2（4 字节 JMP 向量
/// ⇒ 一个字地址步进 2）＝ 28（数据手册 Table 11-1 p.49）。
const TIMER0_COMPA_VECTOR_WORD: u16 = 28;
/// `TIMER0 COMPB` 向量字地址（Vector No.16，0 起算 15 ⇒ 30）。
const TIMER0_COMPB_VECTOR_WORD: u16 = 30;
/// `TIMER0 OVF` 向量字地址（Vector No.17，0 起算 16 ⇒ **32 = 0x20**，数据手册 Table 11-1 p.49；
/// 芯片包 `[avr.vec] TIMER0_OVF = 16`、avr-libc `iom328p.h:845` 一致）。
const TIMER0_OVF_VECTOR_WORD: u16 = 32;

// ───────────────────────────── Timer1 / Timer2 寄存器（ATmega328P）─────────────────────────────
//
// 数据地址来自芯片包 `[avr.reg]`（与数据手册 Register Summary p.278 / p.277 一致）；位定义：
// Timer1 §15.11 p.108-112（TCCR1A COM1A1:0 7:6 / COM1B1:0 5:4 / WGM11:0 1:0；TCCR1B
// WGM13:12 4:3 / CS12:0 2:0；ICR1 p.112；OCR1A/B p.111）、Timer2 §17.11 p.127-131。
/// `TCCR1A`（Timer1 控制 A：COM1A1:0=7:6 / COM1B1:0=5:4 / WGM11:0=1:0，§15.11.1 p.108，初值 0）。
const TCCR1A: u16 = 0x80;
/// `TCCR1B`（Timer1 控制 B：WGM13:12=4:3 / CS12:0=2:0，§15.11.2 p.110，初值 0）。
const TCCR1B: u16 = 0x81;
/// `TCNT1L` / `TCNT1H`（16 位计数器低/高字节，§15.11.3-15.11.4 p.111）。
const TCNT1L: u16 = 0x84;
const TCNT1H: u16 = 0x85;
/// `ICR1L` / `ICR1H`（输入捕获/TOP 寄存器，§15.11.7 p.112）。
const ICR1L: u16 = 0x86;
const ICR1H: u16 = 0x87;
/// `OCR1AL`/`OCR1AH`、`OCR1BL`/`OCR1BH`（输出比较寄存器 A/B，§15.11.5-15.11.6 p.111）。
const OCR1AL: u16 = 0x88;
const OCR1AH: u16 = 0x89;
const OCR1BL: u16 = 0x8A;
const OCR1BH: u16 = 0x8B;
/// `TCCR1C`（FOC1A=bit7 / FOC1B=bit6 强制比较，"strobe"、只读回 0，§15.11.3 p.111）。
const TCCR1C: u16 = 0x82;
/// `TIMSK1`（TOIE1=bit0 / OCIE1A=bit1 / OCIE1B=bit2 / ICIE1=bit5，§15.11.8 p.112）。
const TIMSK1: u16 = 0x6F;
/// `TIFR1`（TOV1=bit0 / OCF1A=bit1 / OCF1B=bit2 / ICF1=bit5；写 1 清零，§15.11.9 p.113）。
const TIFR1: u16 = 0x36;
/// `TIMSK2`（TOIE2=bit0 / OCIE2A=bit1 / OCIE2B=bit2，§17.11.6 p.132）。
const TIMSK2: u16 = 0x70;
/// `TIFR2`（TOV2=bit0 / OCF2A=bit1 / OCF2B=bit2；写 1 清零，§17.11.7 p.132）。
const TIFR2: u16 = 0x37;
/// `TCCR2A`（Timer2 控制 A：COM2A1:0=7:6 / COM2B1:0=5:4 / WGM21:0=1:0，§17.11.1 p.127）。
const TCCR2A: u16 = 0xB0;
/// `TCCR2B`（Timer2 控制 B：WGM22=bit3 / CS22:0=2:0，§17.11.2 p.130-131）。
const TCCR2B: u16 = 0xB1;
/// `TCNT2`（Timer2 8 位计数器，§17.11.3 p.131）。
const TCNT2: u16 = 0xB2;
/// `OCR2A` / `OCR2B`（Timer2 输出比较寄存器，§17.11.4-17.11.5 p.131）。
const OCR2A: u16 = 0xB3;
const OCR2B: u16 = 0xB4;
// ───────────────────────────── 引脚（Port B / Port D）─────────────────────────────
//
// 数据地址见数据手册 Register Summary p.280（`0x03 (0x23) PINB` / `0x04 (0x24) DDRB` /
// `0x05 (0x25) PORTB`；`0x09 (0x29) PIND` / `0x0A (0x2A) DDRD` / `0x0B (0x2B) PORTD`）。
/// `PINB`（引脚电平；数据手册 §13.2.4 p.60：读它得到**真实引脚电平**）。
const PINB: u16 = 0x23;
/// `DDRB`（方向：1=输出）。
const DDRB: u16 = 0x24;
/// `PORTB`（输出锁存/上拉）。
const PORTB: u16 = 0x25;
/// `PIND` / `DDRD` / `PORTD`（Port D 三件套）。
const PIND: u16 = 0x29;
const DDRD: u16 = 0x2A;
const PORTD: u16 = 0x2B;

/// 本模型会计算电平的**输出脚**：6 个定时器 PWM 输出 + USART TX（PD1）。
///
/// 引脚事实（数据手册 **p.3 Figure 1-1**）：`PB1=OC1A`、`PB2=OC1B`（Timer1）、
/// `PD6=OC0A`、`PD5=OC0B`（Timer0）、`PB3=OC2A`、`PD3=OC2B`（Timer2）、`PD1=TXD`。
const MODELED_OUTPUT_PINS: [(u8, u8); 7] = [(1, 1), (1, 2), (3, 6), (3, 5), (1, 3), (3, 3), (3, 1)];

/// `(端口, 位)` → 定时器 PWM 输出通道 `(定时器号, 通道)`（0=A、1=B）；不是 PWM 脚 ⇒ `None`。
fn oc_channel_of(port: u8, bit: u8) -> Option<(usize, u8)> {
    match (port, bit) {
        (1, 1) => Some((1, 0)), // PB1 = OC1A
        (1, 2) => Some((1, 1)), // PB2 = OC1B
        (3, 6) => Some((0, 0)), // PD6 = OC0A
        (3, 5) => Some((0, 1)), // PD5 = OC0B
        (1, 3) => Some((2, 0)), // PB3 = OC2A
        (3, 3) => Some((2, 1)), // PD3 = OC2B
        _ => None,
    }
}

/// USART TX 脚：**PD1**（数据手册 p.3 引脚表 `PD1 (TXD/PCINT17)`）。
const USART_TX_PORT: u8 = 3;
const USART_TX_BIT: u8 = 1;

/// 输入捕获脚 **ICP1 = PB0**（数据手册 p.3 引脚表 `(PCINT0/CLKO/ICP1) PB0`；§15.6 p.95）。
const ICP1_PORT: u8 = 1;
const ICP1_BIT: u8 = 0;

/// **外部中断 INT0/INT1** 的引脚：**PD2** / **PD3**（数据手册 p.3 Figure 1-1
/// `PD2 (INT0/PCINT18)` / `PD3 (PCINT19/OC2B/INT1)`；§13.3.3 p.70 Table 13-9
/// `PD2 INT0 (external interrupt 0 input)` / `PD3 INT1 (external interrupt 1 input)`）。
const INT0_PORT: u8 = 3;
const INT0_BIT: u8 = 2;
const INT1_PORT: u8 = 3;
const INT1_BIT: u8 = 3;

/// `EICRA`（External Interrupt Control Register A）数据地址 **0x69**（数据手册 **§12.2.1 p.54**
/// 位表 `(0x69) – – – – ISC11 ISC10 ISC01 ISC00`；Register Summary **p.278**）。
/// ISC01:0 = bit1:0（INT0）、ISC11:10 = bit3:2（INT1）：`00` 低电平、`01` 任意逻辑变化、
/// `10` 下降沿、`11` 上升沿（Table 12-1/12-2 p.54）。
const EICRA: u16 = 0x69;
/// `EIMSK`（External Interrupt Mask Register）数据地址 **0x3D**（I/O 0x1D；**§12.2.2 p.55** /
/// Register Summary **p.280**）：bit0 = INT0 使能、bit1 = INT1。
const EIMSK: u16 = 0x3D;
/// `EIFR`（External Interrupt Flag Register）数据地址 **0x3C**（I/O 0x1C；**§12.2.3 p.55** /
/// Register Summary **p.280**）：bit0 = INTF0、bit1 = INTF1；**写 1 清**；执行中断向量时也清。
const EIFR: u16 = 0x3C;
/// INT0/INT1 中断向量字地址：Table 11-1 **p.49** No.2（0x0002，0 起算 1）/ No.3（0x0004，
/// 0 起算 2）⇒ 32 KB 的 4 字节 JMP 向量：字地址 = 2×向量号 = **2** / **4**
/// （与 chip.toml `[avr.vec] INT0 = 1` / `INT1 = 2` 一致）。
const EXT_INT0_VECTOR_WORD: u16 = 2;
const EXT_INT1_VECTOR_WORD: u16 = 4;
/// PCINT0/1/2 向量字地址：Table 11-1 **p.49** No.4/5/6（0x0006/0x0008/0x000A；0 起算 3/4/5）⇒
/// 32 KB 的 4 字节 JMP 向量：字地址 = 2×3/4/5 = **6/8/10**（chip.toml `PCINT0/1/2 = 3/4/5`）。
const PCINT0_VECTOR_WORD: u16 = 6;
const PCINT1_VECTOR_WORD: u16 = 8;
const PCINT2_VECTOR_WORD: u16 = 10;

/// PCINT 组寄存器（数据手册 **§12.2.4-12.2.8 p.56-57** + Register Summary p.278-280）：
/// * `PCICR` 数据地址 **0x68**（扩展 I/O），bit2..0 = PCIE2..PCIE0（使能组）；
/// * `PCIFR` 数据地址 **0x3B**（I/O **0x1B**），bit2..0 = PCIF2..PCIF0，**写 1 清**、
///   执行向量时也清；
/// * `PCMSK0/1/2` 数据地址 **0x6B/0x6C/0x6D**（扩展 I/O）：每组引脚掩码
///   （组 0 = PB0..PB7/PCINT0..7、组 1 = PC0..PC6/PCINT8..14（bit7 保留）、
///   组 2 = PD0..PD7/PCINT16..23）。
const PCICR: u16 = 0x68;
const PCIFR: u16 = 0x3B;
const PCMSK0: u16 = 0x6B;
const PCMSK1: u16 = 0x6C;
const PCMSK2: u16 = 0x6D;

/// 模拟比较器控制/状态寄存器 **`ACSR`** 的数据地址 **0x50**（Register Summary p.279：
/// `0x30 (0x50)`），位序 **ACD=7 / ACBG=6 / ACO=5 / ACI=4 / ACIE=3 / ACIC=2 / ACIS1=1 /
/// ACIS0=0**（§22.3.2 p.203）。`ACIC=1` 时 Timer1 的输入捕获源从 ICP1 切换为 **ACO**
/// （§15.6.1 p.96 / §22.3.2 p.204）。
const ACSR: u16 = 0x50;
/// `ACSR.ACD`（bit7：写 1 断开模拟比较器电源；§22.3.2 p.203）。
const ACSR_ACD: u8 = 7;
/// `ACSR.ACO`（bit5：模拟比较器输出，只读；本模型由 [`Machine::set_analog_comparator_output`] 注入）。
const ACSR_ACO: u8 = 5;
/// `ACSR.ACI`（bit4：比较器中断 flag，写 1 清零；§22.3.2 p.203）。
const ACSR_ACI: u8 = 4;
/// `ACSR.ACIC`（bit2：1 = Timer1 输入捕获源为 ACO；0 = ICP1 引脚；§22.3.2 p.204）。
const ACSR_ACIC: u8 = 2;
/// `ACSR.ACBG`（bit6：1 = 带隙基准接比较器正端；0 = AIN0；§22.3.2 p.203）。
const ACSR_ACBG: u8 = 6;
/// `ACSR.ACIE`（bit3：比较器中断使能；§22.3.2 p.203）。
const ACSR_ACIE: u8 = 3;
/// `ACSR.ACIS1`（bit1：比较器中断触发模式；配 ACIS0 用 Table 22-2 p.204）。
const ACSR_ACIS1: u8 = 1;
/// `ACSR.ACIS0`（bit0）。
const ACSR_ACIS0: u8 = 0;

/// 模拟比较器中断向量字地址：Table 11-1 **p.49** `ANALOG COMP` = Vector No.24（字节地址
/// 0x002E）；32 KB 设备用 4 字节 `JMP` 向量 ⇒ 字地址 = 2×(24−1) = **46**。
const ANALOG_COMP_VECTOR_WORD: u16 = 46;

/// **`GTCCR`**（General Timer/Counter Control Register，数据地址 **0x43**，Register Summary
/// p.279：`0x23 (0x43)`）：`TSM`=bit7、`PSRASY`=bit1、`PSRSYNC`=bit0（§16.4.1 p.115）。
const GTCCR: u16 = 0x43;
/// `GTCCR.TSM`（bit7：Timer/Counter Synchronization Mode，§16.4.1 p.115）。
const GTCCR_TSM: u8 = 7;
/// `GTCCR.PSRASY`（bit1：Timer2 预分频器复位，§17.x p.127 / p.115）。
const GTCCR_PSRASY: u8 = 1;
/// `GTCCR.PSRSYNC`（bit0：Timer0/1 共享预分频器复位，§16.4.1 p.115）。
const GTCCR_PSRSYNC: u8 = 0;

/// 外部时钟脚：**T0 = PD4**、**T1 = PD5**（数据手册 p.3 引脚表 `PD4 (PCINT20/XCK/T0)`、
/// `PD5 (PCINT21/OC0B/T1)`）；`CS=110` 下降沿计数、`CS=111` 上升沿计数
/// （Table 14-9 p.87 / Table 15-6 p.110）。
const T0_PORT: u8 = 3;
const T0_BIT: u8 = 4;
const T1_PORT: u8 = 3;
const T1_BIT: u8 = 5;

/// 定时器中断向量字地址（32 KB 设备用 4 字节 `JMP` 向量 ⇒ 字地址 = 2×(VectorNo−1)，
/// 数据手册 **Table 11-1 p.49**；`VectorNo` 见该表的 "Vector No." 列）：
/// `TIMER2 COMPA` No.8 ⇒ 字 14；`TIMER2 COMPB` No.9 ⇒ 16；`TIMER2 OVF` No.10 ⇒ 18；
/// `TIMER1 CAPT` No.11 ⇒ 20；`TIMER1 COMPA` No.12 ⇒ 22；`TIMER1 COMPB` No.13 ⇒ 24；
/// `TIMER1 OVF` No.14 ⇒ 26；`TIMER0 COMPA` No.15 ⇒ 28（本文件已有）。
const TIMER2_COMPA_VECTOR_WORD: u16 = 14;
const TIMER2_COMPB_VECTOR_WORD: u16 = 16;
const TIMER2_OVF_VECTOR_WORD: u16 = 18;
const TIMER1_CAPT_VECTOR_WORD: u16 = 20;
const TIMER1_COMPA_VECTOR_WORD: u16 = 22;
const TIMER1_COMPB_VECTOR_WORD: u16 = 24;
const TIMER1_OVF_VECTOR_WORD: u16 = 26;

/// 一颗 AVR 定时器的**时序模型状态**（Timer0/1/2 共用；见模块头"外设模型"）。
///
/// 与真硬件的差异（模块头"未建模"逐条列出）：建模 **Normal / CTC / Fast PWM /
/// Phase Correct PWM** 四类（具体 WGM 见 [`Machine::timer_mode`]）；未建模的模式只在
/// `unmodeled` 里登记、不做输出比较动作。`OCR1x`/`ICR1` 的 16 位写用**锁存**建模
/// （写高字节只是进 TEMP、写低字节才一起生效，§15.3 p.91-93）；**PWM 模式下 `OCRx`
/// 双缓冲**（§15.4 p.98：PWM 模式 OCR1x 双缓冲、Normal/CTC 关闭）：运行中写 OCRx 先进
/// `ocr_pending`，在 BOTTOM（Fast PWM）/ TOP（Phase Correct）时生效；Normal/CTC 立即生效。
#[derive(Debug, Clone, Copy, Default)]
struct TimerHw {
    /// 预分频系数（`CS` 解码；`0` = 计时器停止）。
    prescale: u32,
    /// **外部时钟源**（`CS=110/111`，Table 14-9 p.87 / Table 15-6 p.110）：
    /// `Some(true)` = T0/T1 引脚**上升沿**计数（CS=111）、`Some(false)` = **下降沿**（CS=110）、
    /// `None` = 内部预分频。外部时钟下计数器只由引脚边沿推进（不走预分频相位）。
    /// 注：手册的 T0/T1 同步+边沿检测有 2.5-3.5 个系统时钟延迟（§16.3 p.114），本模型按
    /// **2 个 CPU 周期**近似（见 `ext_clock_pending`）。
    ext_clock: Option<bool>,
    /// **写 `TCNTx` 后屏蔽下一个定时器时钟的比较匹配**（Timer0 §14.9.3 p.87 /
    /// Timer1 §15.11.3 p.111 / Timer2 §17.11.3 p.131："Writing to the TCNTn register blocks
    /// (removes) the compare match on the following timer clock."）。
    mask_compare: bool,
    /// **OCF 硬件延迟**：比较匹配在定时器时钟 T 发生，`OCF` 在**下一个定时器时钟**才置位
    /// （Timer0 §14.6 p.76 / Timer1 §15.5 p.97 / Timer2 §17.5 p.118："A match will set the
    /// output compare flag (OCFnx) at the next timer clock cycle."）。这里暂存待置的位。
    pending_ocf: u8,
    /// 刚写过控制/计数值：**这一条指令自身的周期不计入定时器**（见 [`Machine::advance_cycles`]）。
    reconfigured: bool,
    /// 写过本模型**未建模**的配置（外部时钟、非 {Normal, FastPWM} 的 WGM）⇒ 只登记，不假装。
    unmodeled: bool,
    /// 计数器当前值（同时镜像到 `TCNTx` 寄存器，程序读得到）。
    counter: u16,
    /// 两个输出比较通道的**引脚驱动电平**（仅当 COM 位让 OC 接管引脚时有意义）。
    oc: [bool; 2],
    /// `ICR1` 的 16 位锁存值（写 `ICR1H` 进 TEMP、写 `ICR1L` 一起生效，§15.3 p.91-93）。
    icr_latch: u16,
    /// `OCR1A`/`OCR1B` 的 16 位锁存值（同上；Timer0/2 是 8 位，直接用寄存器）。
    ocr_latch: [u16; 2],
    /// Phase Correct / Phase & Frequency Correct PWM 的**计数方向**（`true` = 正在向下数，
    /// §14.7.4 p.81 / §15.9.4 p.103 / §15.9.5 p.104 / §17.7.4 p.123："counter counts from
    /// BOTTOM to TOP and then from TOP to BOTTOM"）。
    dir_down: bool,
    /// **OCR 双缓冲的待生效值**（PWM 模式运行中写 OCRx 时暂存；Fast PWM 在 BOTTOM、
    /// Phase Correct 在 TOP 生效，§15.4 p.98 / §15.9.4 p.103-104）。
    ocr_pending: [Option<u16>; 2],
}

/// 定时器的**工作模式**（本模型建模的子集；其余 ⇒ [`TimerMode::Unmodeled`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TimerMode {
    /// 普通模式：数到 `max` 回 0（Timer0/2 = 0xFF，Timer1 = 0xFFFF），只置 flag。
    Normal,
    /// **CTC**：数到 TOP 后清零（Timer0/2 TOP=OCR0A/OCR2A；Timer1 TOP=OCR1A 或 ICR1，
    /// §14.7.2 p.79 / §15.9.2 p.100 / §17.7.2 p.121）。
    Ctc(u16),
    /// Fast PWM：数到 TOP 回 BOTTOM，并按 COM 位驱动 OC 引脚。
    FastPwm(u16),
    /// **Phase Correct PWM**：BOTTOM→TOP→BOTTOM 双斜率（§14.7.4 p.81 / §15.9.4 p.103 /
    /// §17.7.4 p.123）；周期 = 2·TOP 个定时器时钟；`OCRx` 在 **TOP** 更新缓冲。
    PhaseCorrect(u16),
    /// **Phase & Frequency Correct PWM**（Timer1 WGM=8/9，§15.9.5 p.104-105）：波形语义与
    /// Phase Correct 相同（双斜率、周期 2·TOP、上计数比较清零/下计数比较置位），**唯一区别**
    /// 是 `OCRx` 缓冲在 **BOTTOM** 更新（p.104："The main difference between the phase correct,
    /// and the phase and frequency correct PWM mode is the time the OCR1x register is updated
    /// by the OCR1x buffer register"）。
    PhaseFreqCorrect(u16),
    /// 未建模的模式（Timer1 的其它 WGM）⇒ 只登记，不驱动 OC。
    Unmodeled,
}

/// 定时器 `TIFRx` 的位号（三颗定时器布局一致：TOV=0 / OCFA=1 / OCFB=2；Timer1 另有 ICF=5）。
const TIFR_TOV: u8 = 0;
const TIFR_OCFA: u8 = 1;
const TIFR_OCFB: u8 = 2;
const TIFR_ICF1: u8 = 5;

/// `CS` 编码 → 预分频系数（`0` = 停止；`None` = 外部时钟，本模型不建模）。
///
/// Timer0：**Table 14-9 p.87**（001=/1、010=/8、011=/64、100=/256、101=/1024、110/111 外部 T0）；
/// Timer1：**Table 15-6 p.110**（同上表）；Timer2：**Table 17-9 p.131**
/// （001=/1、010=/8、011=/32、100=/64、101=/128、110=/256、111=/1024，无外部时钟档）。
fn timer_prescale_from_cs(bits: u8, timer: usize) -> Option<u32> {
    match timer {
        2 => Some(match bits & 0x07 {
            0 => 0,
            1 => 1,
            2 => 8,
            3 => 32,
            4 => 64,
            5 => 128,
            6 => 256,
            _ => 1024,
        }),
        _ => match bits & 0x07 {
            0 => Some(0),
            1 => Some(1),
            2 => Some(8),
            3 => Some(64),
            4 => Some(256),
            5 => Some(1024),
            // 110/111：External clock source on T0/T1 pin —— 本模型不建模
            _ => None,
        },
    }
}

/// 8N1 一帧的位数：**1 起始 + 8 数据 + 1 停止 = 10 位**（数据手册 §19.4 p.148；后端固定
/// `UCSR0C = 0x06` = 8N1）。模型只按这个帧长算时间。
const USART_FRAME_BITS: u8 = 10;

/// USART0 的**CPU 视角简化模型**（寄存器语义 + 时序 + 外部注入/捕获 + 中断；见模块头）。
///
/// 时序按 `UBRR0`/`U2X0` 算：一位 = `divisor · (UBRR0+1)` 个 CPU 周期（`divisor` = 16 普通 /
/// 8 双速，Table 19-1 p.146）；一帧 = 10 位（§19.4 p.148）。发送有"缓冲 + 移位寄存器"两级
/// （`UDRE0` 表示缓冲空、`TXC0` 表示整帧发完），接收有 **2 级 FIFO + 移位寄存器简化**。
#[derive(Debug, Clone, Default)]
struct Usart0 {
    // ── 发送 ──
    /// 已**整帧发完**的字节（测试从这里拿 TX 字节流）。
    tx: Vec<u8>,
    /// 每个字节**发完时的 CPU 周期数**（与 `tx` 一一对应；测每字节时间的证据）。
    tx_marks: Vec<u64>,
    /// 发送缓冲（写 `UDR0` 的目标）。`None` ⇒ `UDRE0 = 1`（§19.6.3 p.151）。
    tx_buffer: Option<u8>,
    /// 移位寄存器里正在发的字节（`None` = 空闲）。
    tx_shift: Option<u8>,
    /// 当前帧还剩几位（从 10 减到 0）。
    tx_bits_left: u8,
    /// 到下一个"位时钟"的周期余数。
    tx_phase: u64,
    /// `UCSR0A.TXC0`：整帧发送完成（写 `UDR0` 清、写 1 清、TXCIE 响应时硬件清）。
    txc: bool,
    /// `UDRE0=0` 时写 `UDR0` 被**忽略**的次数（§19.10.1 p.159；测试用来断言"后端轮询 ⇒ 0 次"）。
    tx_ignored: u64,
    // ── 接收 ──
    /// 外部注入、还没"到达"的字节流（按波特率逐个到达）。
    rx_input: std::collections::VecDeque<RxByte>,
    /// 到下一个字节到达的周期余数。
    rx_phase: u64,
    /// **2 级接收缓冲**（§19.10.1 p.159；`RXC0 = !rx_fifo.is_empty()`）。
    rx_fifo: std::collections::VecDeque<RxByte>,
    /// `UCSR0A.DOR0`：第 3 个字节到达（2 级缓冲已满）⇒ 置位、新字节丢弃（§19.7.4 p.154）。
    dor: bool,
    /// `UCSR0A.FE0` / `UPE0`：**最近一次读 `UDR0` 拿到的那个字节**的帧错误/校验错误位
    /// （手册：这两个位"valid until the receive buffer (UDRn) is read"，§19.7.4 p.154 /
    /// §19.10.2 p.160）。本模型在读出该字节时按注入时给的标志置位。
    fe: bool,
    /// 见 [`Usart0::fe`]。
    upe: bool,
    // ── 控制 ──
    /// `UCSR0A.U2X0`（双速：位周期 = 8·(UBRR0+1)，Table 19-1 p.146）。
    u2x: bool,
    // ── 引脚电平（逐位时序模型）──
    /// TXD（PD1）当前电平：空闲/停止位 = 高，起始位/数据位按位序（§19.4 p.148 帧格式）。
    tx_line: bool,
    /// RXD（PD0）当前电平（**逐位采样**模型；仅供参考/调试，接收数据来自注入队列）。
    rx_line: bool,
    /// 接收帧还剩几位（10 → 0）。
    rx_bits_left: u8,
    /// 接收帧的数据字节（注入的原始字节；按位驱动 RXD 线）。
    rx_frame_data: u8,
    /// 是否有接收帧在进行。
    rx_frame_active: bool,
    /// 当前接收帧的注入 `FE`（停止位为低 ⇒ 采样到 0 ⇒ 帧错误，§19.7.4 p.154）。
    rx_frame_fe: bool,
    /// 当前接收帧的注入 `UPE`。
    rx_frame_upe: bool,
}

/// 一个接收字节 + 它的帧错误/校验错误标志（L3；`inject_usart_rx_with_flags` 用）。
#[derive(Debug, Clone, Copy, Default)]
struct RxByte {
    /// 数据。
    data: u8,
    /// 帧错误（停止位为 0）。
    fe: bool,
    /// 校验错误。
    upe: bool,
}

/// 一个**挂起的中断源**（派发框架在 Timer0 与 USART0 之间共用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Irq {
    /// Timer0 的某个中断 flag（COMPA/COMPB/OVF）；响应时硬件清对应 `TIFR0` 位。
    Timer0(u8),
    /// Timer1 的某个中断 flag（CAPT/COMPA/COMPB/OVF）；响应时硬件清对应 `TIFR1` 位。
    Timer1(u8),
    /// Timer2 的某个中断 flag（COMPA/COMPB/OVF）；响应时硬件清对应 `TIFR2` 位。
    Timer2(u8),
    /// `USART RX`（`RXC0`）：**不**在响应时清（由读 `UDR0` 清，§19.7.3 p.154）。
    UsartRx,
    /// `USART UDRE`（`UDRE0`）：**不**在响应时清（由写 `UDR0` 清，§19.6.3 p.151）。
    UsartUdre,
    /// `USART TX`（`TXC0`）：响应时硬件清 `TXC0`（§19.6.3 p.152）。
    UsartTx,
    /// **模拟比较器中断**（`ACSR.ACIE=1` 且 `ACI=1`）：向量 `ANALOG COMP`（Table 11-1 p.49
    /// No.24 ⇒ 字 46）；响应时硬件清 `ACI`（§22.3.2 p.203）。
    AnalogComp,
    /// **外部中断 INT0**（`EIMSK.INT0=1` 且 `EIFR.INTF0=1`；低电平模式则按引脚低电平请求）：
    /// 向量 `INT0`（Table 11-1 p.49 No.2 ⇒ 字 2）；响应时硬件清 `INTF0`（§12.2.3 p.55）。
    ExtInt0,
    /// **外部中断 INT1**（`EIMSK.INT1=1` 且 `EIFR.INTF1=1`；低电平模式则按引脚低电平请求）：
    /// 向量 `INT1`（Table 11-1 p.49 No.3 ⇒ 字 4）；响应时硬件清 `INTF1`（§12.2.3 p.55）。
    ExtInt1,
    /// **引脚变化中断组** `PCINT0/1/2`（`PCICR.PCIEn=1` 且 `PCIFR.PCIFn=1`；任意逻辑变化，
    /// 无极性）：向量 `PCINTn`（Table 11-1 p.49 No.4/5/6 ⇒ 字 6/8/10）；响应时硬件清
    /// `PCIFn`（§12.2.5 p.56）。参数是组号（0/1/2）。
    Pcint(u8),
}

impl Irq {
    /// 向量**字地址**（32 KB 设备用 4 字节 `JMP` 向量：第 n 号在字 `2n`，Table 11-1 p.49）。
    fn vector(self) -> u16 {
        match self {
            Irq::Timer0(flag) => match flag {
                OCF0A => TIMER0_COMPA_VECTOR_WORD,
                OCF0B => TIMER0_COMPB_VECTOR_WORD,
                _ => TIMER0_OVF_VECTOR_WORD,
            },
            Irq::Timer2(flag) => match flag {
                TIFR_OCFA => TIMER2_COMPA_VECTOR_WORD,
                TIFR_OCFB => TIMER2_COMPB_VECTOR_WORD,
                _ => TIMER2_OVF_VECTOR_WORD,
            },
            Irq::Timer1(flag) => match flag {
                TIFR_ICF1 => TIMER1_CAPT_VECTOR_WORD,
                TIFR_OCFA => TIMER1_COMPA_VECTOR_WORD,
                TIFR_OCFB => TIMER1_COMPB_VECTOR_WORD,
                _ => TIMER1_OVF_VECTOR_WORD,
            },
            Irq::UsartRx => USART_RX_VECTOR_WORD,
            Irq::UsartUdre => USART_UDRE_VECTOR_WORD,
            Irq::UsartTx => USART_TX_VECTOR_WORD,
            Irq::AnalogComp => ANALOG_COMP_VECTOR_WORD,
            Irq::ExtInt0 => EXT_INT0_VECTOR_WORD,
            Irq::ExtInt1 => EXT_INT1_VECTOR_WORD,
            Irq::Pcint(0) => PCINT0_VECTOR_WORD,
            Irq::Pcint(1) => PCINT1_VECTOR_WORD,
            Irq::Pcint(_) => PCINT2_VECTOR_WORD,
        }
    }
}

/// 一次 `run` 的停止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// 执行到**自环跳转**（`RJMP .` / `JMP .`，后端用 `__halt__` / `__badvec__` 当停机点）。
    Halted {
        /// 执行过的指令条数。
        steps: u64,
    },
    /// 到达 `max_steps` 上限（可能死循环/等外设，**不是**"正常结束"）。
    StepLimit {
        /// 执行过的指令条数。
        steps: u64,
    },
}

/// 解释器错误（**每一条都是显式失败，绝不静默当 NOP 继续**）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimError {
    /// 程序字节数是奇数（AVR 指令 2 字节对齐）。
    OddProgramLength {
        /// 实际字节数。
        bytes: usize,
    },
    /// `PC` 超出程序范围。
    PcOutOfRange {
        /// 越界的字地址。
        pc: u16,
        /// 程序指令字数。
        words: usize,
    },
    /// 不认识的指令（含本解释器**有意未覆盖**的指令）。
    UnsupportedOpcode {
        /// 指令的字地址。
        pc: u16,
        /// 机器字（16 位编码）。
        word: u16,
    },
    /// 访问了数据空间之外（超过 `data_size`）的地址。
    DataOutOfRange {
        /// 数据地址。
        addr: u16,
        /// 数据空间长度。
        size: usize,
    },
    /// 栈指针指向数据空间之外（栈溢出/程序没设 `SP`）。
    StackOutOfRange {
        /// 栈指针。
        sp: u16,
    },
    /// 跳转目标超出 16 位程序空间（本解释器只建模 64K 字以内的设备，ATmega328P 是 16K 字）。
    JumpOutOfRange {
        /// 计算出来的字地址。
        target: u32,
    },
    /// 定时器编号非法（本核只建模 Timer0/1/2）。
    InvalidTimer {
        /// 传入的定时器编号。
        timer: u8,
    },
}

impl std::fmt::Display for SimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SimError::OddProgramLength { bytes } => {
                write!(f, "AVR 程序字节数必须是偶数（实际 {bytes}）")
            }
            SimError::PcOutOfRange { pc, words } => {
                write!(f, "PC = 0x{pc:04X} 超出程序范围（共 {words} 个指令字）")
            }
            SimError::UnsupportedOpcode { pc, word } => write!(
                f,
                "不支持的 AVR 指令：PC = 0x{pc:04X}、机器字 = 0x{word:04X}（本解释器只覆盖 \
                 zl-cgen-avr 实际发射的指令集；不会把它当 NOP 跳过）"
            ),
            SimError::DataOutOfRange { addr, size } => {
                write!(f, "数据地址 0x{addr:04X} 超出数据空间（长度 0x{size:04X}）")
            }
            SimError::StackOutOfRange { sp } => {
                write!(f, "栈指针 0x{sp:04X} 超出数据空间（栈溢出或程序没设 SP）")
            }
            SimError::JumpOutOfRange { target } => write!(
                f,
                "跳转目标 0x{target:05X} 超出 16 位程序空间（本解释器只建模 64K 字以内的设备）"
            ),
            SimError::InvalidTimer { timer } => {
                write!(f, "定时器编号非法：{timer}（只建模 0/1/2）")
            }
        }
    }
}

impl std::error::Error for SimError {}

/// 一个 AVR 机器（ATmega328P 口径：16 位 PC / 32 个 8 位通用寄存器 / SREG / 数据空间）。
pub struct Machine {
    /// 程序空间（指令字）。
    program: Vec<u16>,
    /// 数据空间（`0x00..0x1F` 那 32 字节不用，寄存器文件单独存）。
    data: Vec<u8>,
    /// `r0..r31`。
    regs: [u8; 32],
    /// `SREG`。
    sreg: u8,
    /// 当前指令的**字地址**。
    pc: u16,
    /// 已执行的指令条数。
    steps: u64,
    /// 执行到自环跳转（停机点）后置位。
    halted: bool,
    /// 是否记录执行过的 PC（短路语义等"某段代码有没有被执行"的断言用）。
    trace_on: bool,
    /// 记录的执行轨迹（指令的字地址）。
    trace: Vec<u16>,
    /// ADC 转换结果（[`Machine::set_adc_value`] 预置；`None` = 读到 0）。
    adc_value: Option<u16>,
    /// 已执行的 **CPU 周期**（按数据手册 §31 p.281-284 的 Cycles 列逐条累计；中断响应另记 4）。
    cycles: u64,
    /// Timer0 / Timer1 / Timer2 的时序模型状态（索引 = 定时器号）。
    timers: [TimerHw; 3],
    /// 被 [`Machine::trace_pins`] 追踪的引脚 `(端口, 位)`。
    traced_pins: Vec<(u8, u8)>,
    /// 引脚电平变化事件：`(CPU 周期, 端口, 位, 电平)`（追踪开始时的初值也记一条）。
    pin_events: Vec<(u64, u8, u8, bool)>,
    /// 每个被追踪引脚的当前电平（事件去重）。
    traced_levels: Vec<((u8, u8), bool)>,
    /// 外部驱动的**输入脚**电平（[`Machine::set_pin_input`] 设置；目前只对 ICP1=PB0 有用）。
    input_levels: Vec<((u8, u8), bool)>,
    /// 输入捕获的**降噪延迟**计数（`ICNC1=1` 时边沿后延迟 4 个系统时钟才更新 ICR1，
    /// §15.6.2 p.97；`None` = 没有待处理的捕获）。
    capture_delay: Option<u8>,
    /// **自由运行的预分频相位**（Timer0/Timer1 共用的 10 位预分频器，§16.2 p.114：
    /// "The prescaler is free running, i.e., operates independently of the clock select logic of
    /// the Timer/Counter, and it is shared by Timer/Counter1 and Timer/Counter0."）。
    /// 每个 CPU 周期 +1；定时器在 `prescaler % N == 0` 的周期得到一个定时器时钟。
    prescaler: u64,
    /// Timer2 自己的自由运行预分频相位（§17.2 p.117：Timer2 有独立预分频器/`PSRASY`）。
    prescaler2: u64,
    /// 模拟比较器输出 `ACO`（模型里没有模拟电路；由 [`Machine::set_analog_comparator_output`]
    /// 注入，`ACSR.ACO` 读回这个值；`ACIC=1` 时它会触发 Timer1 输入捕获，§22.3.2 p.204）。
    acomp_out: bool,
    /// `GTCCR.TSM=1` 时 `PSRSYNC` 保持预分频复位（Timer0/1 共享预分频，§16.4.1 p.115）：
    /// `true` = 复位信号保持、预分频相位冻在 0、Timer0/1 停止计数。
    sync_reset_held: bool,
    /// `GTCCR.TSM=1` 时 `PSRASY` 保持 Timer2 预分频复位（§16.4.1 p.115 / §17.x p.127）。
    async_reset_held: bool,
    /// **ICP1 同步器**：ICP1 引脚电平先被系统时钟采样（§15.6.1 p.96 同 T1 的同步逻辑），
    /// 模型按 **2 个 CPU 周期**延迟后再生效（手册 §16.3 p.114 的 T1 同步+边沿检测为
    /// 2.5-3.5 个系统时钟；这里按任务要求取 2 周期近似）。`Some((电平, 剩余周期))`。
    icp_sync: Option<(bool, u8)>,
    /// **外部时钟待处理边沿**：`(timer, 剩余周期)`；T0/T1 边沿经 2 个 CPU 周期后推进计数器。
    ext_clock_pending: Vec<(usize, u8)>,
    /// 已派发的中断次数（`every` 语义测试用它证明"中断真的响应了"）。
    interrupts_taken: u64,
    /// 刚执行完 `SEI`：按数据手册 p.16，"SEI 后面那条指令先执行完才响应挂起中断"
    /// ⇒ 这一位为 true 时**跳过**一次派发检查。
    sei_delay: bool,
    /// USART0 的 CPU 视角简化模型（见模块头"USART0"）。
    usart: Usart0,
}

/// `(端口, 位)` → PCINT 组号（`0`=PB、`1`=PC、`2`=PD；见 §13.3.x p.65/68/70-71 的交错功能表）。
fn pcint_group_of(port: u8, bit: u8) -> Option<u8> {
    match port {
        1 => Some(0),                 // PB0..PB7 = PCINT0..7
        2 => (bit <= 6).then_some(1), // PC0..PC6 = PCINT8..14（bit7 保留）
        3 => Some(2),                 // PD0..PD7 = PCINT16..23
        _ => None,
    }
}

/// PCINT 组号 → `PCMSKn` 寄存器数据地址（§12.2.6-12.2.8 p.57）。
fn pcmsk_reg(group: u8) -> u16 {
    match group {
        0 => PCMSK0,
        1 => PCMSK1,
        _ => PCMSK2,
    }
}

impl Machine {
    /// 用一段**机器码字节**（`Image::code`，小端：低字节在前）建一台 ATmega328P 口径的机器。
    ///
    /// 数据空间长度取 [`ATMEGA328P_DATA_SIZE`]；要跑别的芯片用 [`Machine::with_data_size`]。
    /// `PC` 从字地址 0 开始（复位向量），`SREG` 为 0、寄存器和数据空间全 0
    /// —— 后端生成的复位入口会自己设 `SP`、清/写 `state` 初值（SRAM 上电随机值由它负责，
    /// 解释器不替它猜）。
    ///
    /// # Errors
    /// 程序字节数为奇数时返回 [`SimError::OddProgramLength`]。
    pub fn new(code: &[u8]) -> Result<Self, SimError> {
        Self::with_data_size(code, ATMEGA328P_DATA_SIZE)
    }

    /// 同 [`Machine::new`]，但显式给数据空间长度（`ram_origin + ram_len`）。
    ///
    /// # Errors
    /// 程序字节数为奇数、或 `data_size` 装不下固定的 I/O/栈/ADC 地址时返回错误。
    pub fn with_data_size(code: &[u8], data_size: usize) -> Result<Self, SimError> {
        if code.len() % 2 != 0 {
            return Err(SimError::OddProgramLength { bytes: code.len() });
        }
        let program: Vec<u16> = code
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let mut machine = Machine {
            program,
            data: vec![0; data_size],
            regs: [0; 32],
            sreg: 0,
            pc: 0,
            steps: 0,
            halted: false,
            trace_on: false,
            trace: Vec::new(),
            adc_value: None,
            cycles: 0,
            timers: [TimerHw::default(); 3],
            traced_pins: Vec::new(),
            pin_events: Vec::new(),
            traced_levels: Vec::new(),
            input_levels: Vec::new(),
            capture_delay: None,
            prescaler: 0,
            prescaler2: 0,
            acomp_out: false,
            sync_reset_held: false,
            async_reset_held: false,
            icp_sync: None,
            ext_clock_pending: Vec::new(),
            interrupts_taken: 0,
            sei_delay: false,
            usart: Usart0::default(),
        };
        // USART 空闲时 TXD/RXD 都是**高电平**（UART 空闲态；§19.6.1 p.150 的帧以起始位（低）
        // 开始、停止位（高）结束）。
        machine.usart.tx_line = true;
        machine.usart.rx_line = true;
        Ok(machine)
    }

    /// 数据空间长度。
    pub fn data_size(&self) -> usize {
        self.data.len()
    }

    /// 当前 `PC`（**字地址**）。
    pub fn pc(&self) -> u16 {
        self.pc
    }

    /// 已执行的指令条数。
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// 已执行的 **CPU 周期数**（逐条按 ATmega328P 数据手册 §31 p.281-284；中断响应另记 4 周期）。
    ///
    /// 这是**简化周期模型**：预分频相位/中断响应抖动/外设等待都没建模（见模块头"周期模型"）。
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// 已**真正派发**的中断次数（Timer0 的 COMPA/COMPB/OVF 三个向量）。
    pub fn interrupts_taken(&self) -> u64 {
        self.interrupts_taken
    }

    /// Timer0 是否写过本模型**未建模**的配置（外部时钟 `CS=110/111`、`WGM != 000`）。
    ///
    /// 置 true 时本模型"明确不触发"地忽略该配置（见模块头"未建模"），不会静默假装支持。
    pub fn timer0_has_unmodeled_config(&self) -> bool {
        self.timers[0].unmodeled
    }

    /// 读通用寄存器 `r0..r31`。
    ///
    /// # Panics
    /// `i > 31` 时 panic（内部/测试用的下标错误，不是用户输入）。
    pub fn reg(&self, i: usize) -> u8 {
        assert!(i < 32, "r{i} 不存在（0..=31）");
        self.regs[i]
    }

    /// 读 `SREG`。
    pub fn sreg(&self) -> u8 {
        self.sreg
    }

    /// 读某个 `SREG` 位（[`sreg`] 里的位号）。
    pub fn flag(&self, bit: u8) -> bool {
        self.sreg & (1 << bit) != 0
    }

    /// 预置一段数据空间（`addr` 起；用来预置 SRAM/`PINx`/ADC 数据寄存器等）。
    ///
    /// # Errors
    /// 越界时返回 [`SimError::DataOutOfRange`]。
    pub fn set_data(&mut self, addr: u16, bytes: &[u8]) -> Result<(), SimError> {
        for (i, b) in bytes.iter().enumerate() {
            let a = addr.wrapping_add(i as u16);
            self.check_addr(a)?;
            self.data[a as usize] = *b;
        }
        Ok(())
    }

    /// **测试/注入用**：把 Timer0/1/2 的计数器置为 `value`，模拟"已经过若干定时器时钟"
    /// （等价于 CPU 写 `TCNTn`，但走 API 而不是机器码 —— 方便把 **4.19 s 的 Timer1 溢出**
    /// 压到几个周期内真跑）。同时更新内部计数器与 `data` 镜像：
    /// * Timer0 → `TCNT0`（8 位，§14.9.3 p.87）；Timer2 → `TCNT2`（8 位，§17.11.3 p.131）；
    /// * Timer1 → `TCNT1H:TCNT1L`（16 位；这里一次写全，等价于先写高字节 TEMP 再写低字节，
    ///   §15.11.4 p.111）。
    ///
    /// 只改计数，不动 `TCCR`/`TIMSK`/`TIFR`（中断使能与标志仍按寄存器语义走）。
    ///
    /// # Errors
    /// `timer` 不是 0/1/2 时返回 [`SimError::InvalidTimer`]。
    pub fn set_timer_counter(&mut self, timer: u8, value: u16) -> Result<(), SimError> {
        let idx = timer as usize;
        if idx > 2 {
            return Err(SimError::InvalidTimer { timer });
        }
        self.timers[idx].counter = value;
        self.timers[idx].reconfigured = true;
        self.timers[idx].mask_compare = false;
        match timer {
            0 => self.data[TCNT0 as usize] = value as u8,
            2 => self.data[TCNT2 as usize] = value as u8,
            _ => {
                self.data[TCNT1L as usize] = value as u8;
                self.data[TCNT1H as usize] = (value >> 8) as u8;
            }
        }
        Ok(())
    }

    /// 读数据空间的一个字节（`0x00..0x1F` 落到寄存器文件）。
    ///
    /// # Errors
    /// 越界时返回 [`SimError::DataOutOfRange`]。
    pub fn data(&self, addr: u16) -> Result<u8, SimError> {
        self.peek_data(addr)
    }

    /// 读数据空间的一段（`addr` 起 `len` 字节）。
    ///
    /// # Errors
    /// 越界时返回 [`SimError::DataOutOfRange`]。
    pub fn data_range(&self, addr: u16, len: usize) -> Result<Vec<u8>, SimError> {
        (0..len)
            .map(|i| self.peek_data(addr.wrapping_add(i as u16)))
            .collect()
    }

    /// 预置 ADC 的一次转换结果（详见模块头的"外设模型"）。
    ///
    /// 这是**简化模型**：没有采样时间/转换时间，也不模拟基准电压；只让 `adc.read()` 的
    /// 轮询能结束并读到一个确定值。
    pub fn set_adc_value(&mut self, value: u16) {
        self.adc_value = Some(value & 0x03FF);
    }

    /// 已**整帧发完**的 USART TX 字节流（按发送完成的时序追加；见模块头"USART0"）。
    ///
    /// 时序：写 `UDR0` 只装载发送缓冲，整帧（10 位，§19.4 p.148）发完才进这里
    /// —— 所以程序刚写完就返回/halt 时，最后一个字节可能还在移位寄存器里（没进捕获）；
    /// 用 [`Machine::usart_tx_idle`] 判断是否发完，或让程序再跑一段。
    pub fn usart_tx_bytes(&self) -> &[u8] {
        &self.usart.tx
    }

    /// 清空 TX 捕获缓冲（测试里分阶段断言用）。
    pub fn clear_usart_tx(&mut self) {
        self.usart.tx.clear();
        self.usart.tx_marks.clear();
    }

    /// 每个已发完字节**发完时刻的 CPU 周期数**（与 [`Machine::usart_tx_bytes`] 一一对应）。
    ///
    /// 用来验证"每字节时间 = 一帧 = 10 位 ×（16 或 8）×(UBRR0+1)"（Table 19-1 p.146、
    /// §19.4 p.148）；相邻两个标记之差 ≈ 一帧。
    pub fn usart_tx_cycle_marks(&self) -> &[u64] {
        &self.usart.tx_marks
    }

    /// 发送是否完全空闲（发送缓冲与移位寄存器都空）——即最后一个字节也发完了。
    pub fn usart_tx_idle(&self) -> bool {
        self.usart.tx_buffer.is_none() && self.usart.tx_shift.is_none()
    }

    /// `UDRE0=0`（发送缓冲还占着）时写 `UDR0` 被**忽略**的次数（手册 §19.10.1 p.159：
    /// "Data written to UDRn when the UDREn flag is not set, will be ignored by the USART"）。
    ///
    /// 后端在所有路径上都先等 `UDRE0`（`uart_send_polled` / UDRE ISR）⇒ 对**后端生成的程序**
    /// 这个计数应当恒为 0（测试会断言）。
    pub fn usart_tx_ignored_writes(&self) -> u64 {
        self.usart.tx_ignored
    }

    /// 一位的时间（CPU 周期数）：`divisor · (UBRR0+1)`，`divisor` = 16 普通 / 8 双速
    /// （Table 19-1 p.146）。
    pub fn usart_bit_cycles(&self) -> u64 {
        self.usart_bit_cycles_now()
    }

    /// 一帧（10 位，8N1，§19.4 p.148）的时间（CPU 周期数）= 10 × [`Machine::usart_bit_cycles`]。
    pub fn usart_frame_cycles(&self) -> u64 {
        10 * self.usart_bit_cycles_now()
    }

    /// 从**外部**（"对端设备"）向 USART 注入接收字节（无错误标志）。
    ///
    /// 注入的字节按**当前 `UBRR0`/`U2X0` 算出的波特率逐个"到达"**（一个字节 = 一帧 = 10 位，
    /// §19.4 p.148）：到达后进 **2 级接收缓冲**（§19.10.1 p.159）⇒ `RXC0` 置位、CPU 读
    /// `UDR0` 弹出一级；缓冲满（已有 2 个未读）时再到达的第 3 个字节**丢弃**并置 `DOR0`
    /// （§19.7.4 p.154）。到达时间按每段累积时的当前波特率算（程序改 `UBRR0` 后后续字节按新值）。
    pub fn inject_usart_rx(&mut self, bytes: &[u8]) {
        self.inject_usart_rx_with_flags(bytes, false, false);
    }

    /// 同 [`Machine::inject_usart_rx`]，但给注入的每个字节带上**帧错误/校验错误**标志
    /// （L3；读 `UDR0` 取到该字节时 `UCSR0A.FE0/UPE0` 按它置位，§19.7.4 p.154 / §19.10.2 p.160）。
    pub fn inject_usart_rx_with_flags(&mut self, bytes: &[u8], fe: bool, upe: bool) {
        if bytes.is_empty() {
            return;
        }
        let was_empty = self.usart.rx_input.is_empty();
        self.usart
            .rx_input
            .extend(bytes.iter().map(|b| RxByte { data: *b, fe, upe }));
        if was_empty {
            // 第一个字节：从现在起一整帧后到达（模型口径，见模块头"USART0"）
            self.usart.rx_phase = 0;
        }
    }

    /// 接收**2 级 FIFO** 里还有多少字节没被 CPU 读走（`RXC0` 的来源）。
    pub fn usart_rx_pending(&self) -> usize {
        self.usart.rx_fifo.len()
    }

    /// 外部注入、还没"到达"（还在链路上）的字节数。
    pub fn usart_rx_inflight(&self) -> usize {
        self.usart.rx_input.len()
    }

    /// 打开/关闭执行轨迹记录（[`Machine::trace`]）。
    pub fn set_trace(&mut self, on: bool) {
        self.trace_on = on;
    }

    /// 已执行指令的**字地址**序列（只在 [`Machine::set_trace`] 打开时记录）。
    pub fn trace(&self) -> &[u16] {
        &self.trace
    }

    /// 执行一条指令（或**在指令边界派发一次挂起中断**）。
    ///
    /// 中断派发发生在两条指令之间（数据手册 p.16："If an interrupt occurs during execution of a
    /// multi-cycle instruction, this instruction is completed before the interrupt is served"）。
    /// 派发本身不增加 [`Machine::steps`]（它不是一条指令），但会压栈/清 `I`/跳向量/计 4 周期，
    /// 并让 [`Machine::interrupts_taken`] +1。
    ///
    /// # Errors
    /// PC 越界、指令未覆盖、数据/栈越界、跳转目标超范围都返回显式错误。
    pub fn step(&mut self) -> Result<(), SimError> {
        // ① 指令边界：挂起中断 + I=1 + 不是"SEI 后第一条" ⇒ 派发（p.15/p.16）
        if !self.sei_delay && self.flag(sreg::I) && self.pending_interrupt().is_some() {
            self.take_interrupt()?;
            return Ok(());
        }
        self.sei_delay = false;
        let pc = self.pc;
        let word = self.fetch(pc)?;
        if self.trace_on {
            self.trace.push(pc);
        }
        self.steps += 1;
        let next = pc.wrapping_add(Self::instruction_words(word));
        self.execute(pc, word)?;
        // 数据手册 p.16："SEI 后面那条指令先执行完才响应挂起中断"
        if word == 0x9478 {
            self.sei_delay = true;
        }
        // ② 周期累计（按数据手册 §31 p.281-284 的 Cycles 列；分支/跳过看实际是否跳）
        let cost = self.cycles_for(word, next);
        self.advance_cycles(cost);
        Ok(())
    }

    /// 连续执行，直到**自环跳转**（后端用 `RJMP .` 当停机点）或到达 `max_steps`。
    ///
    /// 返回 [`Stop`] 说明是哪种停止；`max_steps` 是死循环/等外设的护栏 —— 那种情况返回
    /// [`Stop::StepLimit`] 而**不是假装成功**。
    ///
    /// # Errors
    /// 同 [`Machine::step`]。
    pub fn run(&mut self, max_steps: u64) -> Result<Stop, SimError> {
        while self.steps < max_steps {
            if self.halted {
                return Ok(Stop::Halted { steps: self.steps });
            }
            self.step()?;
            if self.halted {
                return Ok(Stop::Halted { steps: self.steps });
            }
        }
        Ok(Stop::StepLimit { steps: self.steps })
    }

    /// 连续执行到**至少再前进 `cycles` 个 CPU 周期**（或停机/出错）。
    ///
    /// 用于"时序窗口"断言：先跑完初始化，再开 [`Machine::trace_pins`]，然后用这个方法跑
    /// 一个/几个 PWM 周期，最后读 [`Machine::pin_events`] 的时间线。停机（自环）会提前返回
    /// （不发错误）；要区分"窗口跑满"还是"停机"，看 [`Machine::traced`] 前是否 `halted`。
    ///
    /// # Errors
    /// 同 [`Machine::step`]。
    pub fn run_for_cycles(&mut self, cycles: u64) -> Result<(), SimError> {
        let target = self.cycles.saturating_add(cycles);
        while self.cycles < target {
            if self.halted {
                return Ok(());
            }
            self.step()?;
        }
        Ok(())
    }

    /// 开始追踪一组引脚的**电平时间线**（`(端口, 位)`；端口 `A`=0、`B`=1、`C`=2、`D`=3）。
    ///
    /// 调用时记录每个引脚的当前电平（事件列表的第一条就是"初始电平"），之后每次电平变化
    /// （由定时器 PWM/比较输出、USART TX 位流、或 `PORT`/`DDR` 写入引起）都按
    /// `(CPU 周期, 端口, 位, 电平)` 追加到 [`Machine::pin_events`]。重复调用会清空旧事件。
    pub fn trace_pins(&mut self, pins: &[(u8, u8)]) {
        self.traced_pins.clear();
        self.traced_levels.clear();
        self.pin_events.clear();
        for &(port, bit) in pins {
            self.traced_pins.push((port, bit));
            if let Some(level) = self.pin_level(port, bit) {
                self.traced_levels.push(((port, bit), level));
                self.pin_events.push((self.cycles, port, bit, level));
            }
        }
    }

    /// 追踪到的引脚电平变化时间线（`(CPU 周期, 端口, 位, 电平)`；按周期递增）。
    pub fn pin_events(&self) -> &[(u64, u8, u8, bool)] {
        &self.pin_events
    }

    /// 清空引脚追踪事件（保留追踪的引脚集合）。
    pub fn clear_pin_events(&mut self) {
        self.pin_events.clear();
        // 重新记录一次"当前电平"当基线（之后的边沿都是相对它的变化）
        let pins: Vec<(u8, u8)> = self.traced_levels.iter().map(|(pin, _)| *pin).collect();
        for (port, bit) in pins {
            if let Some(level) = self.pin_level(port, bit) {
                if let Some(idx) = self.traced_pins.iter().position(|p| *p == (port, bit)) {
                    self.traced_levels[idx].1 = level;
                }
                self.pin_events.push((self.cycles, port, bit, level));
            }
        }
    }

    /// USART TXD 线的当前电平（`None` = 发送器未使能/引脚不归 USART）。
    pub fn usart_tx_line(&self) -> Option<bool> {
        if self.data[UCSR0B as usize] & (1 << TXEN0) != 0 {
            Some(self.usart.tx_line)
        } else {
            None
        }
    }

    /// 当前是否已到停机点（自环跳转后置位；[`Machine::run_for_cycles`] 提前返回时看它）。
    pub fn is_halted(&self) -> bool {
        self.halted
    }

    // ───────────────────────────── 内部：取指 / 数据空间 ─────────────────────────────

    fn check_addr(&self, addr: u16) -> Result<(), SimError> {
        if (addr as usize) < self.data.len() {
            Ok(())
        } else {
            Err(SimError::DataOutOfRange {
                addr,
                size: self.data.len(),
            })
        }
    }

    fn fetch(&self, pc: u16) -> Result<u16, SimError> {
        self.program
            .get(pc as usize)
            .copied()
            .ok_or(SimError::PcOutOfRange {
                pc,
                words: self.program.len(),
            })
    }

    /// **CPU 视角**的数据空间读：`LDS`/`IN` 走这里。与 [`Machine::peek_data`] 的区别只有
    /// `UDR0`：CPU 读取会**从接收缓冲弹出一个字节**（§19.10.1 p.159），窥视不会。
    fn read_data(&mut self, addr: u16) -> Result<u8, SimError> {
        if addr == UDR0 {
            // 读 UDR0 = 从 2 级接收 FIFO 弹一级（§19.10.1 p.159）；
            // * 读走一级后 `RXC0` 由 FIFO 是否非空决定（§19.7.3 p.154）；
            // * `DOR0` "valid until the receive buffer (UDRn) is read" ⇒ 读它清 0（§19.7.4 p.154）；
            // * `FE0/UPE0` 取**这个字节**的标志（§19.7.4 p.154；没有字节时清 0）。
            let popped = self.usart.rx_fifo.pop_front();
            self.usart.dor = false;
            match popped {
                Some(rx) => {
                    self.usart.fe = rx.fe;
                    self.usart.upe = rx.upe;
                    Ok(rx.data)
                }
                None => {
                    self.usart.fe = false;
                    self.usart.upe = false;
                    Ok(0)
                }
            }
        } else {
            self.peek_data(addr)
        }
    }

    /// 非破坏性的数据空间窥视（测试/公开 API 用；读 `UDR0` 不弹队列）。
    fn peek_data(&self, addr: u16) -> Result<u8, SimError> {
        if addr < IO_BASE {
            // 0x00..0x1F = 寄存器文件（`LDS/STS` 也照这个口径访问 r0..r31）
            return Ok(self.regs[(addr - REG_FILE_BASE) as usize]);
        }
        if addr == SREG {
            // `SREG` 是 CPU 状态寄存器：`IN/OUT SREG`、`LDS/STS 0x5F` 都读写它
            return Ok(self.sreg);
        }
        if addr == UCSR0A {
            return Ok(self.ucsr0a());
        }
        if addr == UDR0 {
            // 窥视：返回 FIFO 队首但不弹（**CPU 读会弹**，见 `read_data`）
            return Ok(self.usart.rx_fifo.front().map(|b| b.data).unwrap_or(0));
        }
        // FOC 位是 strobe，读回总是 0（§14.9.2 p.86 / §15.11.3 p.111 / §17.11.2 p.130）
        if addr == TCCR0B || addr == TCCR2B || addr == TCCR1C {
            return Ok(self.data[addr as usize] & 0x3F);
        }
        if addr == GTCCR {
            // 只保留 TSM/PSRASY/PSRSYNC 三位，其余保留位读 0（§16.4.1 p.115 / p.279）
            return Ok(self.data[GTCCR as usize] & 0x83);
        }
        if addr == EIFR {
            return Ok(self.data[EIFR as usize] & 0x03);
        }
        if addr == EIMSK {
            return Ok(self.data[EIMSK as usize] & 0x03);
        }
        if addr == EICRA {
            return Ok(self.data[EICRA as usize] & 0x0F);
        }
        if addr == PCIFR {
            return Ok(self.data[PCIFR as usize] & 0x07);
        }
        if addr == PCICR {
            return Ok(self.data[PCICR as usize] & 0x07);
        }
        if addr == PCMSK0 || addr == PCMSK1 || addr == PCMSK2 {
            return Ok(self.data[addr as usize]);
        }
        if addr == ACSR {
            // ACO（bit5）只读：`ACD=1` 时比较器断电、输出按低处理；否则读注入的输出
            //（§22.3.2 p.203：ACO 是"Analog Comparator Output"，复位值 N/A）。
            let mut v = self.data[ACSR as usize] & !(1 << ACSR_ACO);
            if self.data[ACSR as usize] & (1 << ACSR_ACD) == 0 && self.acomp_out {
                v |= 1 << ACSR_ACO;
            }
            return Ok(v);
        }
        self.check_addr(addr)?;
        Ok(self.data[addr as usize])
    }

    fn write_data(&mut self, addr: u16, value: u8) -> Result<(), SimError> {
        if addr < IO_BASE {
            self.regs[(addr - REG_FILE_BASE) as usize] = value;
            return Ok(());
        }
        self.check_addr(addr)?;
        if addr == SREG {
            // `OUT SREG,r` / `STS 0x5F` ⇒ 直接改 CPU 标志（ISR 现场恢复走这条路）
            self.sreg = value;
            return Ok(());
        }
        // TIFR0/TIFR1/TIFR2 的 flag 位都是**写 1 清零**（§14.9.7 p.88 / §15.11.9 p.112 /
        // §17.11.7 p.132）；写 0 不动。
        if addr == TIFR0 || addr == TIFR1 || addr == TIFR2 {
            let cur = self.data[addr as usize];
            self.data[addr as usize] = cur & !(value & 0x07);
            return Ok(());
        }
        if addr == GTCCR {
            // `GTCCR`（§16.4.1 p.115）：TSM=bit7；PSRASY=bit1（Timer2）、PSRSYNC=bit0
            // （Timer0/1 共享）。TSM=1 时写入的 PSR 位被"保持"（复位信号一直有效、定时器停止）；
            // TSM=0 时硬件清 PSR 位，且本拍写 1 的 PSR 位做一次预分频复位。
            let tsm = value & (1 << GTCCR_TSM) != 0;
            let psrsync = value & (1 << GTCCR_PSRSYNC) != 0;
            let psrasy = value & (1 << GTCCR_PSRASY) != 0;
            if tsm {
                self.sync_reset_held = psrsync;
                self.async_reset_held = psrasy;
                if psrsync {
                    self.prescaler = 0;
                }
                if psrasy {
                    self.prescaler2 = 0;
                }
                // TSM=1 时 PSR 位可读回写入值（"the value that is written … is kept"，p.115）
                self.data[GTCCR as usize] = (1 << GTCCR_TSM)
                    | (u8::from(psrasy) << GTCCR_PSRASY)
                    | (u8::from(psrsync) << GTCCR_PSRSYNC);
            } else {
                // TSM=0：PSRASY/PSRSYNC 由硬件清 0；写 1 的位立刻复位对应预分频器。
                self.sync_reset_held = false;
                self.async_reset_held = false;
                if psrsync {
                    self.prescaler = 0;
                }
                if psrasy {
                    self.prescaler2 = 0;
                }
                self.data[GTCCR as usize] = 0;
            }
            return Ok(());
        }
        if addr == EIFR {
            // `EIFR`（§12.2.3 p.55）：INTF0/INTF1 是**写 1 清**；写 0 不动。
            let cur = self.data[EIFR as usize];
            self.data[EIFR as usize] = cur & !(value & 0x03);
            return Ok(());
        }
        if addr == EIMSK {
            // `EIMSK`（§12.2.2 p.55）：bit1:0 = INT1/INT0 使能；bit7..2 保留读 0。
            self.data[EIMSK as usize] = value & 0x03;
            return Ok(());
        }
        if addr == EICRA {
            // `EICRA`（§12.2.1 p.54）：ISC11:10=bit3:2（INT1）、ISC01:0=bit1:0（INT0）；
            // bit7..4 保留读 0。
            self.data[EICRA as usize] = value & 0x0F;
            return Ok(());
        }
        if addr == PCIFR {
            // `PCIFR`（§12.2.5 p.56）：PCIF0/1/2 是**写 1 清**；写 0 不动。
            let cur = self.data[PCIFR as usize];
            self.data[PCIFR as usize] = cur & !(value & 0x07);
            return Ok(());
        }
        if addr == PCICR {
            // `PCICR`（§12.2.4 p.56）：bit2..0 = PCIE2..PCIE0；bit7..3 保留读 0。
            self.data[PCICR as usize] = value & 0x07;
            return Ok(());
        }
        if addr == PCMSK0 || addr == PCMSK1 || addr == PCMSK2 {
            // `PCMSKn`（§12.2.6-12.2.8 p.57）：每组 8 位引脚掩码（PCMSK1 的 bit7 保留）。
            let masked = if addr == PCMSK1 { value & 0x7F } else { value };
            self.data[addr as usize] = masked;
            return Ok(());
        }
        if addr == ACSR {
            // `ACSR`（§22.3.2 p.203）：ACO 只读（由 acomp_out 决定）；ACI **写 1 清零**；
            // ACD/ACBG/ACIE/ACIC/ACIS1:0 可写。
            let old_aci = self.data[ACSR as usize] & (1 << ACSR_ACI);
            // 可写位：ACD/ACBG/ACIE/ACIC/ACIS1:0（ACO 只读、ACI 走写 1 清零）
            let writable = (1 << ACSR_ACD)
                | (1 << ACSR_ACBG)
                | (1 << ACSR_ACIE)
                | (1 << ACSR_ACIC)
                | (1 << ACSR_ACIS1)
                | (1 << ACSR_ACIS0);
            let mut new = value & writable;
            if value & (1 << ACSR_ACI) == 0 {
                new |= old_aci;
            }
            self.data[ACSR as usize] = new;
            return Ok(());
        }
        match addr {
            // 写 UDR0 = 装载 TX 缓冲（§19.10.1 p.159）：
            // * `UDRE0=1`（发送缓冲空）⇒ 装载成功、`UDRE0` 变 0，等位时钟把数据搬进移位寄存器；
            // * `UDRE0=0`（缓冲还占着）⇒ **数据被忽略**（同页原句），记一次 `tx_ignored`。
            // 整帧发完时字节才进 `tx` 捕获、`TXC0` 置 1（§19.6.3 p.151-152）。
            UDR0 => {
                if self.usart.tx_buffer.is_none() {
                    self.usart.tx_buffer = Some(value);
                } else {
                    self.usart.tx_ignored += 1;
                }
                return Ok(());
            }
            // 写 UCSR0A：只有 U2X0/MPCM0 可写、TXC0 是"写 1 清零"，其余只读（§19.10.2 p.159）。
            UCSR0A => {
                self.usart.u2x = value & (1 << U2X0) != 0;
                if value & (1 << TXC0) != 0 {
                    self.usart.txc = false;
                }
                return Ok(());
            }
            // 写 UCSR0B：控制位原样保存；RXEN0 从 1→0 时接收缓冲被冲刷（§19.7.3 p.154）。
            UCSR0B => {
                self.data[UCSR0B as usize] = value;
                if value & (1 << TXEN0) != 0 {
                    // 发送器使能 ⇒ TXD 被 USART 接管；空闲电平是高（停止位/空闲态，§19.6 p.150）
                    self.usart.tx_line = true;
                }
                if value & (1 << RXEN0) == 0 {
                    // "receive buffer flushed"：2 级 FIFO 与在途字节都清掉、错误标志也清
                    self.usart.rx_fifo.clear();
                    self.usart.rx_input.clear();
                    self.usart.dor = false;
                    self.usart.fe = false;
                    self.usart.upe = false;
                }
                return Ok(());
            }
            // `UCSR0C`（帧格式）/`UBRR0L/H`（波特率分频）只是普通 R/W 寄存器：落到数据空间、
            // 读回原值即可，**不建模**它们的时序/帧格式效果（见模块头"USART0 未建模"）。
            _ => {}
        }
        self.data[addr as usize] = value;
        self.timer_register_written(addr, value);
        // ADC 外设模型：写 ADCSRA.ADSC=1 ⇒ 立即完成一次转换（清 ADSC、结果进 ADCL/ADCH）。
        // 见模块头"外设模型"；不是采样/时序建模。
        if addr == ADCSRA && (value & (1 << ADCSRA_ADSC)) != 0 {
            self.data[ADCSRA as usize] &= !(1 << ADCSRA_ADSC);
            let v = self.adc_value.unwrap_or(0);
            self.data[ADCL as usize] = (v & 0x00FF) as u8;
            self.data[ADCH as usize] = ((v >> 8) & 0x03) as u8;
        }
        Ok(())
    }

    /// 读 `UCSR0A` 时拼出的状态字节（§19.10.2 p.159-160）：
    ///
    /// | 位 | 含义 | 本模型 |
    /// | --- | --- | --- |
    /// | 7 | `RXC0` | 2 级接收 FIFO 非空（§19.7.3 p.154） |
    /// | 6 | `TXC0` | 整帧发送完成（§19.6.3 p.152） |
    /// | 5 | `UDRE0` | 发送缓冲空（复位值 1，§19.10.2 p.159） |
    /// | 4 | `FE0` | 帧错误（L3：最近读出字节的标志，§19.7.4 p.154） |
    /// | 3 | `DOR0` | 数据溢出（2 级缓冲满又来新字节，§19.7.4 p.154） |
    /// | 2 | `UPE0` | 校验错误（L3） |
    /// | 1 | `U2X0` | 软件写入 |
    /// | 0 | `MPCM0` | 未建模（读回 0） |
    fn ucsr0a(&self) -> u8 {
        let mut v = 0u8;
        if !self.usart.rx_fifo.is_empty() {
            v |= 1 << RXC0;
        }
        if self.usart.txc {
            v |= 1 << TXC0;
        }
        if self.usart.tx_buffer.is_none() {
            v |= 1 << UDRE0;
        }
        if self.usart.fe {
            v |= 1 << FE0;
        }
        if self.usart.dor {
            v |= 1 << DOR0;
        }
        if self.usart.upe {
            v |= 1 << UPE0;
        }
        if self.usart.u2x {
            v |= 1 << U2X0;
        }
        v
    }

    /// 寄存器写对**定时器时序模型**的影响（预分频/计数值/16 位锁存）。
    ///
    /// 其余寄存器（`OCR0x`/`OCRx2`/`TIMSKx`/`TIFRx` 等）由 [`Machine::write_data`] 当普通
    /// 存储处理（`TIFRx` 的写 1 清零先处理掉了）。**模式位/COM 位不在这里解释**：每个定时器
    /// 时钟在 [`Machine::timer_mode`]/[`Machine::timer_oc_mode`] 里现读寄存器，写进去就生效。
    fn timer_register_written(&mut self, addr: u16, value: u8) {
        match addr {
            TCCR0B => {
                self.timer_clock_written(0, value);
                self.timer_foc_written(0, value);
            }
            TCCR1B => self.timer_clock_written(1, value),
            TCCR2B => {
                self.timer_clock_written(2, value);
                self.timer_foc_written(2, value);
            }
            // 8 位计数值：写哪个就是哪个
            TCNT0 => {
                self.timers[0].counter = u16::from(value);
                self.timers[0].reconfigured = true;
                self.timers[0].mask_compare = true; // §14.9.3 p.87
            }
            TCNT2 => {
                self.timers[2].counter = u16::from(value);
                self.timers[2].reconfigured = true;
                self.timers[2].mask_compare = true; // §17.11.3 p.131
            }
            // 16 位计数器：写高字节只是进 TEMP（§15.3 p.91-93），写低字节才一起生效
            TCNT1H => {
                self.timers[1].reconfigured = true;
            }
            TCNT1L => {
                let hi = u16::from(self.data[TCNT1H as usize]);
                self.timers[1].counter = (hi << 8) | u16::from(value);
                self.timers[1].reconfigured = true;
                self.timers[1].mask_compare = true; // §15.11.3 p.111（对全部比较单元）
            }
            // 16 位 ICR1/OCR1x：同上，低字节写时用 TEMP 里的高字节一起锁存
            ICR1L => {
                let hi = u16::from(self.data[ICR1H as usize]);
                self.timers[1].icr_latch = (hi << 8) | u16::from(value);
            }
            OCR1AL => {
                let hi = u16::from(self.data[OCR1AH as usize]);
                self.timer_ocr_written(1, 0, (hi << 8) | u16::from(value));
            }
            OCR1BL => {
                let hi = u16::from(self.data[OCR1BH as usize]);
                self.timer_ocr_written(1, 1, (hi << 8) | u16::from(value));
            }
            OCR0A => self.timer_ocr_written(0, 0, u16::from(value)),
            OCR0B => self.timer_ocr_written(0, 1, u16::from(value)),
            OCR2A => self.timer_ocr_written(2, 0, u16::from(value)),
            OCR2B => self.timer_ocr_written(2, 1, u16::from(value)),
            // FOC strobe：只在非 PWM 模式做一次强制比较；读回总是 0（"strobe"）。
            TCCR1C => {
                self.data[TCCR1C as usize] = 0;
                if value & 0x80 != 0 {
                    self.timer_force_compare(1, 0);
                }
                if value & 0x40 != 0 {
                    self.timer_force_compare(1, 1);
                }
            }
            _ => {}
        }
    }

    /// 写 `TCCRnB`：`CS` 位 → 预分频（外部时钟 ⇒ 停止 + `unmodeled`）。写配置的那条指令
    /// 自身周期不计入定时器（见 [`Machine::advance_cycles`] 的"逐周期推进"说明）。
    fn timer_clock_written(&mut self, timer: usize, value: u8) {
        match timer_prescale_from_cs(value, timer) {
            Some(p) => {
                // 预分频器自由运行：**换 CS 不清预分频相位**（§16.2 p.114），只改分频抽头。
                self.timers[timer].prescale = p;
                self.timers[timer].ext_clock = None;
            }
            None => {
                // CS=110/111（仅 Timer0/1）：外部时钟源在 T0/T1 引脚，下降/上升沿计数
                //（Table 14-9 p.87 / Table 15-6 p.110：110 = falling、111 = rising）。
                self.timers[timer].prescale = 0;
                self.timers[timer].ext_clock = Some(value & 0x01 != 0);
            }
        }
        self.timers[timer].reconfigured = true;
    }

    /// OCRx 写入：**PWM 模式运行中**走双缓冲（暂存到 `ocr_pending`，到更新点生效，
    /// §15.4 p.98）；Normal/CTC 或计时器停止时立即生效（双缓冲在非 PWM 模式关闭，p.98）。
    fn timer_ocr_written(&mut self, timer: usize, channel: u8, value: u16) {
        let pwm_running = matches!(
            self.timer_mode(timer),
            TimerMode::FastPwm(_) | TimerMode::PhaseCorrect(_) | TimerMode::PhaseFreqCorrect(_)
        ) && self.timers[timer].prescale != 0;
        if pwm_running {
            self.timers[timer].ocr_pending[channel as usize] = Some(value);
        } else {
            self.timers[timer].ocr_latch[channel as usize] = value;
        }
    }

    /// 写 `TCCRnB` 后的 FOC 位处理（FOC 位是 strobe、只读回 0）：只在非 PWM 模式做强制比较。
    fn timer_foc_written(&mut self, timer: usize, value: u8) {
        // FOC 位读回 0（strobe）；CS/WGM 位保留
        self.data[match timer {
            0 => TCCR0B,
            1 => TCCR1B,
            _ => TCCR2B,
        } as usize] = value & 0x3F;
        if value & 0x80 != 0 {
            self.timer_force_compare(timer, 0);
        }
        if value & 0x40 != 0 {
            self.timer_force_compare(timer, 1);
        }
    }

    /// 一个 CPU 周期推进**所有**已建模外设（**逐周期**，这样引脚边沿能到 1 个 CPU 周期精度）。
    ///
    /// 简化：外设状态在**CPU 周期边界**结算（指令是原子的，模块头已写明）；刚写过
    /// `TCCRxB`/`TCNTx` 的那条指令自身周期不计入该定时器（"配置从下一条指令生效"）。
    fn advance_cycles(&mut self, n: u64) {
        let skip = [
            self.timers[0].reconfigured,
            self.timers[1].reconfigured,
            self.timers[2].reconfigured,
        ];
        for t in &mut self.timers {
            t.reconfigured = false;
        }
        for _ in 0..n {
            self.cycles = self.cycles.saturating_add(1);
            // 预分频器**自由运行**（§16.2 p.114）：与 CS 无关，Timer0/1 共用、Timer2 独立。
            // 定时器时钟发生在 `prescaler % N == 0` 的 CPU 周期 ⇒ 使能后的第一个计数出现在
            // 1..N 个系统时钟内（手册 p.114："from 1 to N+1 system clock cycles"）。
            // `GTCCR.TSM=1` 时 PSRASY/PSRSYNC 保持复位（§16.4.1 p.115）：预分频相位冻在 0、
            // 对应定时器停止；否则自由运行每个 CPU 周期 +1。
            if self.sync_reset_held {
                self.prescaler = 0;
            } else {
                self.prescaler = (self.prescaler + 1) & 0x3FF;
            }
            if self.async_reset_held {
                self.prescaler2 = 0;
            } else {
                self.prescaler2 = (self.prescaler2 + 1) & 0x3FF;
            }
            for (timer, skip_timer) in skip.iter().enumerate() {
                if !skip_timer {
                    self.timer_advance_cycle(timer);
                }
            }
            self.usart_advance_cycle();
            self.timer1_capture_advance();
            self.icp_sync_advance();
            self.ext_clock_advance();
            self.update_modeled_pins();
        }
    }

    /// 一个 CPU 周期推进一颗定时器：按**自由运行预分频器的相位**决定这一周期是否是一个
    /// 定时器时钟（§16.2 p.114：Timer0/1 共用一个自由运行预分频器；Timer2 独立，§17.2 p.117）。
    ///
    /// 简化/边界：预分频器只建模到 10 位（/1024 的最大分频）；`GTCCR.PSRSYNC/PSRASY` 的
    /// **显式预分频复位**未建模（见模块头"未建模"），但"使能时相位随机、第一个计数 1..N"这一
    /// 手册行为已经由自由运行相位体现。
    fn timer_advance_cycle(&mut self, timer: usize) {
        // 外部时钟源（CS=110/111）：计数器只由 T0/T1 引脚边沿推进（见 `ext_clock_advance`）
        if self.timers[timer].ext_clock.is_some() {
            return;
        }
        // `GTCCR` 复位保持期间对应定时器停止计数（§16.4.1 p.115）
        if (timer == 2 && self.async_reset_held) || (timer != 2 && self.sync_reset_held) {
            return;
        }
        let n = u64::from(self.timers[timer].prescale);
        if n == 0 {
            return;
        }
        let phase = if timer == 2 {
            self.prescaler2
        } else {
            self.prescaler
        };
        if phase % n == 0 {
            self.timer_tick(timer);
        }
    }

    /// 定时器的"计数上限"：Timer0/Timer2 是 8 位（0xFF），Timer1 是 16 位（0xFFFF）。
    fn timer_max(&self, timer: usize) -> u16 {
        if timer == 1 { 0xFFFF } else { 0xFF }
    }

    /// Timer0/2 的 `WGMx2:0` 原始值（`WGMx2` 在 `TCCRxB.bit3`，`WGMx1:0` 在 `TCCRxA.bit1:0`）。
    fn timer0_2_wgm(&self, timer: usize) -> u16 {
        let (tccr_a, tccr_b) = if timer == 0 {
            (TCCR0A, TCCR0B)
        } else {
            (TCCR2A, TCCR2B)
        };
        (u16::from(self.data[tccr_b as usize] >> 3) & 0x1) << 2
            | u16::from(self.data[tccr_a as usize] & 0x03)
    }

    /// Timer1 的 `WGM13:0` 原始值（`WGM13:12` 在 `TCCR1B.bit4:3`、`WGM11:10` 在 `TCCR1A.bit1:0`）。
    fn timer1_wgm(&self) -> u16 {
        ((u16::from(self.data[TCCR1B as usize] >> 3) & 0x03) << 2)
            | u16::from(self.data[TCCR1A as usize] & 0x03)
    }

    /// 定时器当前模式（**每次现读寄存器**；未建模模式返回 [`TimerMode::Unmodeled`]）。
    ///
    /// 模式表出处：Timer0 **Table 14-8 p.86**、Timer1 **Table 15-5 p.109**、
    /// Timer2 **Table 17-8 p.130**。本模型建模：
    /// * **Normal**（WGM=0）；
    /// * **CTC**：Timer0 `WGM02:0=2`（TOP=OCR0A，§14.7.2 p.79）、Timer2 `WGM22:0=2`
    ///   （TOP=OCR2A，§17.7.2 p.121）、Timer1 `WGM13:0=4`（TOP=OCR1A）/`12`（TOP=ICR1）
    ///   （§15.9.2 p.100）；
    /// * **Fast PWM**：Timer0/2 `WGM=3`（TOP=0xFF）与 `7`（TOP=OCR0A/OCR2A）；
    ///   Timer1 `WGM=5/6/7`（固定 TOP 0xFF/0x1FF/0x3FF）与 `14`（ICR1）/`15`（OCR1A）；
    /// * **Phase Correct PWM**：Timer0/2 `WGM=1`（TOP=0xFF）/`5`（TOP=OCR0A/OCR2A）
    ///   （§14.7.4 p.81 / §17.7.4 p.123；注意 Timer2 手册 p.123 的 `WGM=3`/`7` 字样是笔误，
    ///   表 17-8 里 phase correct 仍是 1/5）；Timer1 `WGM=1/2/3`（固定 TOP 0xFF/0x1FF/0x3FF）、
    ///   `10`（ICR1）/`11`（OCR1A）（§15.9.4 p.103）。
    ///
    /// phase & frequency correct（Timer1 WGM=8/9）与 Timer1 其它保留模式 ⇒ `Unmodeled`。
    fn timer_mode(&self, timer: usize) -> TimerMode {
        if timer == 1 {
            let top_ocr_a = self.timers[1].ocr_latch[0];
            return match self.timer1_wgm() {
                0 => TimerMode::Normal,
                1 => TimerMode::PhaseCorrect(0x00FF),
                2 => TimerMode::PhaseCorrect(0x01FF),
                3 => TimerMode::PhaseCorrect(0x03FF),
                4 => TimerMode::Ctc(top_ocr_a),
                5 => TimerMode::FastPwm(0x00FF),
                6 => TimerMode::FastPwm(0x01FF),
                7 => TimerMode::FastPwm(0x03FF),
                10 => TimerMode::PhaseCorrect(self.timers[1].icr_latch),
                11 => TimerMode::PhaseCorrect(top_ocr_a),
                12 => TimerMode::Ctc(self.timers[1].icr_latch),
                8 => TimerMode::PhaseFreqCorrect(self.timers[1].icr_latch),
                9 => TimerMode::PhaseFreqCorrect(top_ocr_a),
                14 => TimerMode::FastPwm(self.timers[1].icr_latch),
                15 => TimerMode::FastPwm(top_ocr_a),
                _ => TimerMode::Unmodeled,
            };
        }
        let ocr_a = self.timers[timer].ocr_latch[0];
        match self.timer0_2_wgm(timer) {
            0 => TimerMode::Normal,
            1 => TimerMode::PhaseCorrect(0x00FF),
            2 => TimerMode::Ctc(ocr_a),
            3 => TimerMode::FastPwm(0x00FF),
            5 => TimerMode::PhaseCorrect(ocr_a),
            7 => TimerMode::FastPwm(ocr_a),
            _ => TimerMode::Unmodeled,
        }
    }

    /// `ICR1` 是否被 WGM 选作 TOP（Timer1 WGM=8/10/12/14）——这种模式下计数器到达 TOP 会
    /// 置 **`ICF1`**（§15.11.9 p.113："When the input capture register (ICR1) is set by the
    /// WGM13:0 to be used as the TOP value, the ICF1 flag is set when the counter reaches the
    /// TOP value."）。
    fn timer1_icr_is_top(&self) -> bool {
        matches!(self.timer1_wgm(), 8 | 10 | 12 | 14)
    }

    /// 某通道的 `COMnx1:0`（`TCCRxA` 的 bit7:6 = 通道 A、bit5:4 = 通道 B）。
    fn timer_oc_mode(&self, timer: usize, channel: u8) -> u8 {
        let tccr_a = match timer {
            0 => TCCR0A,
            1 => TCCR1A,
            _ => TCCR2A,
        };
        let shift = if channel == 0 { 6 } else { 4 };
        (self.data[tccr_a as usize] >> shift) & 0x03
    }

    /// 某通道的 `OCRxy` **当前生效值**（PWM 双缓冲：生效值是 `ocr_latch`，待生效值在
    /// `ocr_pending`，见 [`Machine::timer_apply_ocr_pending`]）。
    fn timer_ocr(&self, timer: usize, channel: u8) -> u16 {
        self.timers[timer].ocr_latch[channel as usize]
    }

    /// 把 OCR 的待生效值在更新点生效（PWM 双缓冲，§15.4 p.98；Fast PWM 在 BOTTOM、
    /// Phase Correct PWM 在 TOP 更新，见 §15.9.3 p.101 / §15.9.4 p.103-104）。
    fn timer_apply_ocr_pending(&mut self, timer: usize) {
        for ch in 0..2usize {
            if let Some(v) = self.timers[timer].ocr_pending[ch].take() {
                self.timers[timer].ocr_latch[ch] = v;
            }
        }
    }

    /// 非 PWM 模式下的"比较匹配动作"（COM 位，Table 14-5 p.85 / Table 15-2 p.108 /
    /// Table 17-5 p.129：`01`=toggle、`10`=clear、`11`=set、`00`=不接管）。
    fn timer_com_action(&mut self, timer: usize, channel: u8, toggle_ok: bool) {
        match self.timer_oc_mode(timer, channel) {
            0b01 if toggle_ok => {
                let oc = &mut self.timers[timer].oc[channel as usize];
                *oc = !*oc;
            }
            0b10 => self.timers[timer].oc[channel as usize] = false,
            0b11 => self.timers[timer].oc[channel as usize] = true,
            _ => {}
        }
    }

    /// 一个**定时器时钟**：按模式推进计数器/输出比较/flag。
    ///
    /// * **Normal**：0..MAX 循环，MAX→0 置 `TOV`（§14.7.1 p.78 等）；
    /// * **CTC**：数到 TOP 后清零；TOP 比较通道置 `OCF`（§14.7.2 p.79 / §15.9.2 p.100 /
    ///   §17.7.2 p.121）；`TOV` 只在 TOP==MAX 时置（Table 14-8 p.86 的 "TOV set on MAX"）；
    /// * **Fast PWM**：0..TOP 循环；到 TOP 置 `TOV`（§14.7.3 p.80 / §15.9.3 p.102 /
    ///   §17.7.3 p.122）；回 BOTTOM 时 OC 按 COM 置/清零（非反相置位、反相清零，p.80/p.101/
    ///   p.122）；比较匹配时非反相清零/反相置位；BOTTOM 时应用 OCR 双缓冲；
    /// * **Phase Correct PWM**：BOTTOM→TOP→BOTTOM（§14.7.4 p.81 / §15.9.4 p.103 /
    ///   §17.7.4 p.123）；非反相 = **上计数比较清零、下计数比较置位**（反向相反）；
    ///   到 BOTTOM 置 `TOV`；TOP 时应用 OCR 双缓冲并翻转方向；周期 = 2·TOP 个定时器时钟；
    /// * **Unmodeled**：只按 Normal 数数/置 `TOV`，不驱动 OC，并在 `unmodeled` 登记。
    fn timer_tick(&mut self, timer: usize) {
        let mode = self.timer_mode(timer);
        if matches!(mode, TimerMode::Unmodeled) {
            self.timers[timer].unmodeled = true;
        }
        let max = self.timer_max(timer);
        // **OCF 硬件延迟**：上一个定时器时钟的比较匹配到这里才置 flag
        //（§14.6 p.76 / §15.5 p.97 / §17.5 p.118："at the next timer clock cycle"）。
        let pending = self.timers[timer].pending_ocf;
        if pending != 0 {
            self.timers[timer].pending_ocf = 0;
            let tifr = match timer {
                0 => TIFR0,
                1 => TIFR1,
                _ => TIFR2,
            };
            self.data[tifr as usize] |= pending;
        }
        // **写 TCNTx 屏蔽下一个定时器时钟的比较匹配**（§14.9.3 p.87 / §15.11.3 p.111 /
        // §17.11.3 p.131）：这一拍不产生比较匹配事件，然后清除屏蔽位。
        let mask = self.timers[timer].mask_compare;
        if mask {
            self.timers[timer].mask_compare = false;
        }
        match mode {
            TimerMode::Normal | TimerMode::Unmodeled => {
                // **16 位 Timer1 的溢出边界**：`0xFFFF + 1` 在 u16 里会回绕成 0，若用
                // "wrap 后 > max" 判断就**永远检测不到 Timer1 溢出**（task-159 抓到的模拟器
                // bug）。改成"回绕前先看 prev 是否已是 max"。
                let prev = self.timers[timer].counter;
                let mut c = prev.wrapping_add(1);
                if u32::from(prev) >= u32::from(max) {
                    c = 0;
                    self.timer_set_flag(timer, TIFR_TOV);
                }
                if !mask {
                    self.timer_compare_events(timer, mode, c, true);
                }
                self.timers[timer].counter = c;
                self.timer_mirror_counter(timer, c);
            }
            TimerMode::Ctc(top) => {
                // 同上：TOP 可能是 0xFFFF（16 位），要在回绕前判断（§15.9.2 p.100）。
                let prev = self.timers[timer].counter;
                let mut c = prev.wrapping_add(1);
                if u32::from(prev) >= u32::from(top) {
                    if top == max {
                        self.timer_set_flag(timer, TIFR_TOV);
                    }
                    c = 0;
                }
                if !mask {
                    self.timer_compare_events(timer, mode, c, true);
                }
                self.timers[timer].counter = c;
                self.timer_mirror_counter(timer, c);
            }
            TimerMode::FastPwm(top) => {
                let mut c = self.timers[timer].counter.wrapping_add(1);
                if u32::from(c) > u32::from(top) {
                    c = 0;
                    // BOTTOM：非反相置位、反相清零（§14.7.3 p.80 / §15.9.3 p.101 / §17.7.3 p.122）
                    for ch in 0..2u8 {
                        match self.timer_oc_mode(timer, ch) {
                            0b10 => self.timers[timer].oc[ch as usize] = true,
                            0b11 => self.timers[timer].oc[ch as usize] = false,
                            _ => {}
                        }
                    }
                    self.timer_apply_ocr_pending(timer);
                } else if c == top {
                    // TOV 在计数器到 TOP 时置（p.80/p.102/p.122）
                    self.timer_set_flag(timer, TIFR_TOV);
                }
                if !mask {
                    self.timer_compare_events(timer, mode, c, true);
                }
                self.timers[timer].counter = c;
                self.timer_mirror_counter(timer, c);
            }
            TimerMode::PhaseCorrect(top) => {
                let down = self.timers[timer].dir_down;
                let mut c = self.timers[timer].counter;
                if down {
                    c = c.wrapping_sub(1);
                    if c == 0 || u32::from(c) > u32::from(top) {
                        c = 0;
                        self.timers[timer].dir_down = false;
                        // phase correct 的 TOV 在 BOTTOM 置位（§14.7.4 p.81 / §17.7.4 p.123）
                        self.timer_set_flag(timer, TIFR_TOV);
                    }
                } else {
                    c = c.wrapping_add(1);
                    if c >= top {
                        // 到达 TOP 的这一拍就改向下计数：TOP 只保持一个定时器时钟
                        //（§14.7.4 p.81 "The TCNTn value will be equal to TOP for one timer
                        // clock cycle"），周期 = 2·TOP 个定时器时钟。
                        c = top;
                        self.timers[timer].dir_down = true;
                        // phase correct 的 OCR 在 TOP 更新（§15.9.4 p.103-104）
                        self.timer_apply_ocr_pending(timer);
                    }
                }
                let up = !self.timers[timer].dir_down;
                if !mask {
                    self.timer_compare_events(timer, mode, c, up);
                }
                self.timers[timer].counter = c;
                self.timer_mirror_counter(timer, c);
            }
            TimerMode::PhaseFreqCorrect(top) => {
                // §15.9.5 p.104：波形语义与 Phase Correct 相同（上计数比较清零、下计数比较
                // 置位；周期 2·TOP），**唯一区别是 OCRx 缓冲在 BOTTOM 更新**（不是 TOP）。
                let down = self.timers[timer].dir_down;
                let mut c = self.timers[timer].counter;
                if down {
                    c = c.wrapping_sub(1);
                    if c == 0 || u32::from(c) > u32::from(top) {
                        c = 0;
                        self.timers[timer].dir_down = false;
                        // BOTTOM：置 TOV（双斜率在 BOTTOM 置位，§15.9.5 p.105 图）
                        self.timer_set_flag(timer, TIFR_TOV);
                        // phase & frequency correct 的 OCR 在 BOTTOM 更新（p.104）
                        self.timer_apply_ocr_pending(timer);
                    }
                } else {
                    c = c.wrapping_add(1);
                    if c >= top {
                        c = top;
                        self.timers[timer].dir_down = true;
                    }
                }
                let up = !self.timers[timer].dir_down;
                if !mask {
                    self.timer_compare_events(timer, mode, c, up);
                }
                self.timers[timer].counter = c;
                self.timer_mirror_counter(timer, c);
            }
        }
        // ICR1 作 TOP 时，计数器到 TOP 置 ICF1（§15.11.9 p.113）
        if timer == 1 && self.timer1_icr_is_top() {
            let top = match self.timer_mode(1) {
                TimerMode::Ctc(t)
                | TimerMode::FastPwm(t)
                | TimerMode::PhaseCorrect(t)
                | TimerMode::PhaseFreqCorrect(t) => t,
                _ => u16::MAX,
            };
            if self.timers[1].counter == top {
                self.timer_set_flag(1, TIFR_ICF1);
            }
        }
    }

    /// 比较匹配事件：置 `OCFxy`，并按模式驱动 OC 引脚。
    ///
    /// * Normal/CTC（非 PWM）：COM=01 toggle / 10 clear / 11 set（Table 15-2 p.108 等）；
    /// * Fast PWM：非反相（10）比较匹配**清零**、反相（11）**置位**（p.101/p.80/p.122）；
    /// * Phase Correct PWM：**上计数**时非反相清零/反相置位；**下计数**时相反
    ///   （§14.7.4 p.81 / §15.9.4 p.103 / §17.7.4 p.123）。
    fn timer_compare_events(&mut self, timer: usize, mode: TimerMode, c: u16, up: bool) {
        for ch in 0..2u8 {
            if c != self.timer_ocr(timer, ch) {
                continue;
            }
            // OCF 在**下一个定时器时钟**才置位（§14.6 p.76 / §15.5 p.97 / §17.5 p.118）
            self.timers[timer].pending_ocf |= 1 << (TIFR_OCFA + ch);
            match mode {
                TimerMode::Normal | TimerMode::Ctc(_) => {
                    self.timer_com_action(timer, ch, true);
                }
                TimerMode::FastPwm(_) => match self.timer_oc_mode(timer, ch) {
                    0b10 => self.timers[timer].oc[ch as usize] = false,
                    0b11 => self.timers[timer].oc[ch as usize] = true,
                    _ => {}
                },
                TimerMode::PhaseCorrect(_) | TimerMode::PhaseFreqCorrect(_) => {
                    let com = self.timer_oc_mode(timer, ch);
                    let set_high = (com == 0b10 && !up) || (com == 0b11 && up);
                    let clear = (com == 0b10 && up) || (com == 0b11 && !up);
                    if clear {
                        self.timers[timer].oc[ch as usize] = false;
                    } else if set_high {
                        self.timers[timer].oc[ch as usize] = true;
                    }
                }
                TimerMode::Unmodeled => {}
            }
        }
    }

    /// 把计数器值镜像到 `TCNTx` 寄存器（程序读计数器能看到真实值）。
    fn timer_mirror_counter(&mut self, timer: usize, c: u16) {
        match timer {
            0 => self.data[TCNT0 as usize] = c as u8,
            2 => self.data[TCNT2 as usize] = c as u8,
            _ => {
                self.data[TCNT1L as usize] = c as u8;
                self.data[TCNT1H as usize] = (c >> 8) as u8;
            }
        }
    }

    /// 置某个定时器的中断 flag（`TIFRx` 的 bit0=TOV、bit1=OCFA、bit2=OCFB、Timer1 bit5=ICF1）。
    fn timer_set_flag(&mut self, timer: usize, bit: u8) {
        let tifr = match timer {
            0 => TIFR0,
            1 => TIFR1,
            _ => TIFR2,
        };
        self.data[tifr as usize] |= 1 << bit;
    }

    /// **强制输出比较**（`FOC0x`/`FOC1x`/`FOC2x` strobe，§14.9.2 p.86 / §15.11.3 p.111 /
    /// §17.11.2 p.130）：只在**非 PWM 模式**有效，立即按 COM 位做一次比较动作；
    /// **不置中断 flag、不清计数器**（p.111/p.130 原句："A FOC1A strobe will not generate any
    /// interrupt, nor will it clear the timer in CTC mode"）。
    fn timer_force_compare(&mut self, timer: usize, channel: u8) {
        if matches!(
            self.timer_mode(timer),
            TimerMode::Normal | TimerMode::Ctc(_)
        ) {
            self.timer_com_action(timer, channel, true);
        }
    }

    /// 输入捕获：ICP1 的电平变化（[`Machine::set_pin_input`] 调用）。
    ///
    /// `TCCR1B.ICES1`（bit6，§15.11.2 p.110）选边沿：0=下降沿、1=上升沿；
    /// `TCCR1B.ICNC1`（bit7，§15.6.2 p.97）使能降噪器 ⇒ 边沿到 ICR1 更新**延迟 4 个系统时钟**。
    fn timer1_capture_edge(&mut self, rising: bool, from_comparator: bool) {
        // 只有被 `ACSR.ACIC` 选中的触发源才有效（§15.6.1 p.96 / §22.3.2 p.204）
        if from_comparator != self.capture_source_is_comparator() {
            return;
        }
        let tccr1b = self.data[TCCR1B as usize];
        let ices = tccr1b & 0x40 != 0;
        if ices != rising {
            return; // 极性不匹配：不触发（§15.6.1 p.96）
        }
        if tccr1b & 0x80 != 0 {
            // ICNC1=1：4 个系统时钟后更新 ICR1（§15.6.2 p.97）
            self.capture_delay = Some(4);
        } else {
            self.timer1_capture_now();
        }
    }

    /// 立即捕获：`ICR1 ← TCNT1`、置 `ICF1`（§15.6 p.95-96 / §15.11.9 p.113）。
    fn timer1_capture_now(&mut self) {
        let c = self.timers[1].counter;
        self.timers[1].icr_latch = c;
        self.data[ICR1L as usize] = c as u8;
        self.data[ICR1H as usize] = (c >> 8) as u8;
        self.timer_set_flag(1, TIFR_ICF1);
    }

    /// 推进输入捕获的降噪延迟（每 CPU 周期调一次；到 0 时真正更新 ICR1）。
    fn timer1_capture_advance(&mut self) {
        match self.capture_delay {
            Some(0) => {
                self.capture_delay = None;
                self.timer1_capture_now();
            }
            Some(d) => {
                let next = d - 1;
                if next == 0 {
                    // 第 `d` 个系统时钟结束时更新 ICR1（ICNC1 ⇒ 延迟 4 个时钟，§15.6.2 p.97）
                    self.capture_delay = None;
                    self.timer1_capture_now();
                } else {
                    self.capture_delay = Some(next);
                }
            }
            None => {}
        }
    }

    /// **ICP1 同步器**：注入的电平变化经 **2 个 CPU 周期**同步后才进入捕获边沿检测
    /// （§15.6.1 p.96：ICP1 与 ACO 用与 T1 相同的同步/边沿检测逻辑；§16.3 p.114 的 T1 同步
    /// 延迟为 2.5-3.5 个系统时钟，本模型按任务要求取 2 个 CPU 周期近似）。
    fn icp_sync_advance(&mut self) {
        if let Some((level, d)) = self.icp_sync {
            if d <= 1 {
                self.icp_sync = None;
                self.timer1_capture_edge(level, false);
            } else {
                self.icp_sync = Some((level, d - 1));
            }
        }
    }

    /// **外部时钟边沿**（T0/T1 引脚，`CS=110/111`）：边沿经 **2 个 CPU 周期**同步后推进
    /// 对应定时器计数器（§16.3 p.114：同步+边沿检测延迟 2.5-3.5 个系统时钟；模型取 2 周期）。
    fn ext_clock_advance(&mut self) {
        if self.ext_clock_pending.is_empty() {
            return;
        }
        let mut fire = Vec::new();
        for entry in &mut self.ext_clock_pending {
            if entry.1 <= 1 {
                fire.push(entry.0);
            } else {
                entry.1 -= 1;
            }
        }
        if !fire.is_empty() {
            self.ext_clock_pending.retain(|e| e.1 > 1);
            for timer in fire {
                self.timer_tick(timer);
            }
        }
    }

    /// 某个 PWM 脚当前是否由定时器的 OC 输出**接管**（按模式看 COM 位）。
    ///
    /// * Fast PWM / Phase Correct PWM：`COM=10/11` 接管；`COM=00/01` 回到普通端口
    ///   （PWM 模式的 COM=01 是保留/普通端口，见 Table 15-3 p.108 等）；
    /// * Normal / CTC（非 PWM）：`COM=01/10/11` 都会接管（toggle/clear/set，
    ///   Table 15-2 p.108）；`COM=00` 回到普通端口；
    /// * 未建模模式：不接管（不假装）。
    fn oc_connected(&self, timer: usize, channel: u8) -> bool {
        let com = self.timer_oc_mode(timer, channel);
        match self.timer_mode(timer) {
            TimerMode::Unmodeled => false,
            TimerMode::Normal | TimerMode::Ctc(_) => com != 0,
            TimerMode::FastPwm(_) | TimerMode::PhaseCorrect(_) | TimerMode::PhaseFreqCorrect(_) => {
                com >= 0b10
            }
        }
    }

    /// 引脚电平：`Some(level)` = 本模型能确定；`None` = 输入/未建模（不知道外部驱动）。
    ///
    /// 判定顺序：
    /// 1. `PD1` 且 `UCSR0B.TXEN0=1` ⇒ USART TX 线电平（逐位模型）；
    /// 2. 是定时器 PWM 脚且该通道 OC 已接管且 `DDR=1` ⇒ OC 输出电平；
    /// 3. `DDR=1` ⇒ `PORTx` 锁存值；
    /// 4. 否则 `None`（输入脚，外部电平不在模型里）。
    pub fn pin_level(&self, port: u8, bit: u8) -> Option<bool> {
        if (port, bit) == (USART_TX_PORT, USART_TX_BIT)
            && self.data[UCSR0B as usize] & (1 << TXEN0) != 0
        {
            return Some(self.usart.tx_line);
        }
        if let Some((timer, channel)) = oc_channel_of(port, bit) {
            if self.oc_connected(timer, channel) {
                return if self.ddr_is_output(port, bit) {
                    Some(self.timers[timer].oc[channel as usize])
                } else {
                    None
                };
            }
        }
        if self.ddr_is_output(port, bit) {
            return Some(self.port_latch(port, bit));
        }
        // 输入脚：只有外部显式注入过电平才"知道"（[`Machine::set_pin_input`]）
        self.input_levels
            .iter()
            .find(|((p, b), _)| (*p, *b) == (port, bit))
            .map(|(_, level)| *level)
    }

    /// 设置一个**输入脚的外部电平**（模型里没有外部电路；测试用它模拟"外部信号"）。
    ///
    /// 目前只有 **ICP1=PB0**（输入捕获）会被消费：产生与 `TCCR1B.ICES1` 匹配的边沿时触发
    /// 输入捕获（`ICR1 ← TCNT1`、置 `ICF1`，§15.6 p.95-97；`ICNC1=1` 时延迟 4 个时钟，
    /// §15.6.2 p.97）。其它脚只影响 `pin_level`（输入电平查询）。
    pub fn set_pin_input(&mut self, port: u8, bit: u8, level: bool) {
        let old = self
            .input_levels
            .iter()
            .find(|((p, b), _)| (*p, *b) == (port, bit))
            .map(|(_, l)| *l)
            .unwrap_or(false);
        if let Some(entry) = self
            .input_levels
            .iter_mut()
            .find(|((p, b), _)| (*p, *b) == (port, bit))
        {
            entry.1 = level;
        } else {
            self.input_levels.push(((port, bit), level));
        }
        if old == level {
            return;
        }
        // 0) 外部中断 INT0（PD2）/ INT1（PD3）：按 EICRA 对应 nibble 的边沿/电平语义置
        //    `EIFR.INTF0`/`INTF1`（§12.2.1 p.54 / §12.2.3 p.55）。
        //    * 边沿模式（01 任意变化 / 10 下降沿 / 11 上升沿）⇒ 匹配时置对应标志；
        //    * 低电平模式（00）不置标志（"This flag is always cleared when INTn is configured
        //      as a level interrupt"），中断请求在 `pending_interrupt` 里按引脚低电平判定。
        if (port, bit) == (INT0_PORT, INT0_BIT) {
            self.ext_int_edge(0, old, level);
        } else if (port, bit) == (INT1_PORT, INT1_BIT) {
            self.ext_int_edge(1, old, level);
        }
        // PCINT 组：任意引脚**逻辑变化**（不看极性）且该脚在对应 PCMSK 组里使能 ⇒ 置 PCIFn
        // （§12 p.53 "The pin change interrupt PCIn will trigger if any enabled PCINT pin
        // toggles"；§12.2.5 p.56 置标志；PCMSK 只选脚、PCICR 只使能组、没有极性位）。
        if let Some(group) = pcint_group_of(port, bit) {
            let mask = 1 << bit;
            if self.data[pcmsk_reg(group) as usize] & mask != 0 {
                self.data[PCIFR as usize] |= 1 << group;
            }
        }
        // 1) ICP1：先过 2 个 CPU 周期的同步器（§15.6.1 p.96 / §16.3 p.114）
        if (port, bit) == (ICP1_PORT, ICP1_BIT) {
            self.icp_sync = Some((level, 2));
        }
        // 2) 外部时钟脚 T0/T1（CS=110 下降沿 / CS=111 上升沿，Table 14-9 p.87 /
        //    Table 15-6 p.110）：匹配时安排 2 个 CPU 周期后推进计数器。
        let ext_timer = if (port, bit) == (T0_PORT, T0_BIT) {
            Some(0usize)
        } else if (port, bit) == (T1_PORT, T1_BIT) {
            Some(1)
        } else {
            None
        };
        if let Some(timer) = ext_timer {
            if let Some(rising) = self.timers[timer].ext_clock {
                if rising == level {
                    self.ext_clock_pending.push((timer, 2));
                }
            }
        }
    }

    /// 设置**模拟比较器输出 `ACO`** 的电平（模型里没有模拟输入/比较器电路，测试用它注入）。
    ///
    /// 行为（按手册）：`ACSR.ACO` 读回这个值（`ACSR.ACD=1` 时按低处理，§22.3.2 p.203）；
    /// `ACSR.ACIC=1` 时 Timer1 的输入捕获源是 **ACO**，其跳变按 `TCCR1B.ICES1` 选边沿触发捕获
    /// （§15.6.1 p.96 / §22.3.2 p.204）；同时置 `ACSR.ACI`（写 1 清零）。`ACIC=0` 时 ACO 不影响
    /// 捕获（捕获源是 ICP1）。
    pub fn set_analog_comparator_output(&mut self, level: bool) {
        let old = self.acomp_out;
        self.acomp_out = level;
        if old == level {
            return;
        }
        if self.data[ACSR as usize] & (1 << ACSR_ACD) != 0 {
            return; // 比较器断电（ACD=1）：不产生中断/捕获（§22.3.2 p.203）
        }
        // ACI 由 **ACIS1:0** 选的事件置位（Table 22-2 p.204）：
        // 00 = 输出翻转（任意沿）、01 = 保留（不触发）、10 = 下降沿、11 = 上升沿。
        let acis = self.data[ACSR as usize] & ((1 << ACSR_ACIS1) | (1 << ACSR_ACIS0));
        let event = match acis {
            0b00 => true,
            0b10 => old && !level,
            0b11 => !old && level,
            _ => false,
        };
        if event {
            self.data[ACSR as usize] |= 1 << ACSR_ACI;
        }
        // 捕获触发与 ACI 无关：按 ACIC 源 + ICES1 边沿（§15.6.1 p.96）
        self.timer1_capture_edge(level, true);
    }

    /// 输入捕获的触发源是否已被 `ACSR.ACIC` 切到模拟比较器（§22.3.2 p.204）。
    fn capture_source_is_comparator(&self) -> bool {
        self.data[ACSR as usize] & (1 << ACSR_ACIC) != 0
            && self.data[ACSR as usize] & (1 << ACSR_ACD) == 0
    }

    /// 外部中断引脚（INT0=PD2 / INT1=PD3）**注入的当前电平**
    /// （[`Machine::set_pin_input`] 设过就用它，否则默认低）。
    fn ext_pin_level(&self, line: u8) -> bool {
        let (p, b) = if line == 0 {
            (INT0_PORT, INT0_BIT)
        } else {
            (INT1_PORT, INT1_BIT)
        };
        self.input_levels
            .iter()
            .find(|((pp, bb), _)| (*pp, *bb) == (p, b))
            .map(|(_, level)| *level)
            .unwrap_or(false)
    }

    /// 外部中断 INT0（line=0）/ INT1（line=1）的边沿检测（[`Machine::set_pin_input`] 调用）。
    ///
    /// `EICRA` 的对应 nibble 语义（**§12.2.1 p.54 / Table 12-1/12-2 p.54**）：
    /// `00` 低电平（不置标志；请求在 [`Machine::pending_interrupt`] 里按引脚低电平判定）、
    /// `01` 任意逻辑变化、`10` 下降沿、`11` 上升沿。匹配时置 `EIFR.INTF0`/`INTF1`
    /// （**§12.2.3 p.55**："INTF0 becomes set when an edge or logic change on the INT0 pin
    /// triggers an interrupt request" / 同段 INTF1）。注意 INTn 即使把引脚配成输出也会触发
    /// （§12 p.53），本模型只看注入的电平，不看 DDR。
    fn ext_int_edge(&mut self, line: u8, old: bool, new: bool) {
        let shift = 2 * line;
        let isc = (self.data[EICRA as usize] >> shift) & 0x03;
        let fire = match isc {
            0b01 => true,        // 任意逻辑变化
            0b10 => old && !new, // 下降沿
            0b11 => !old && new, // 上升沿
            _ => false,          // 低电平：不置标志（见上）
        };
        if fire {
            self.data[EIFR as usize] |= 1 << line;
        }
    }

    /// `(端口, 位)` 是否配成输出（`DDRx` 位 = 1）。
    fn ddr_is_output(&self, port: u8, bit: u8) -> bool {
        let ddr = match port {
            1 => DDRB,
            3 => DDRD,
            _ => return false,
        };
        self.data[ddr as usize] & (1 << bit) != 0
    }

    /// 端口输出锁存值（`PORTx` 的位）。
    fn port_latch(&self, port: u8, bit: u8) -> bool {
        let prt = match port {
            1 => PORTB,
            3 => PORTD,
            _ => return false,
        };
        self.data[prt as usize] & (1 << bit) != 0
    }

    /// 把**被建模输出脚**的电平写进 `PINx` 寄存器（数据手册 §13.2.4 p.60：输出脚也能从
    /// `PINxn` 读回真实电平），并给被追踪的引脚记事件。
    fn update_modeled_pins(&mut self) {
        for &(port, bit) in &MODELED_OUTPUT_PINS {
            let Some(level) = self.pin_level(port, bit) else {
                continue;
            };
            let pin_addr = match port {
                1 => PINB,
                3 => PIND,
                _ => continue,
            };
            let mask = 1u8 << bit;
            if level {
                self.data[pin_addr as usize] |= mask;
            } else {
                self.data[pin_addr as usize] &= !mask;
            }
            if self.traced_pins.contains(&(port, bit)) {
                match self
                    .traced_levels
                    .iter()
                    .position(|(p, _)| *p == (port, bit))
                {
                    Some(idx) => {
                        if self.traced_levels[idx].1 != level {
                            self.pin_events.push((self.cycles, port, bit, level));
                            self.traced_levels[idx].1 = level;
                        }
                    }
                    None => {
                        // 追踪开始时该引脚还不能确定电平（如 TXEN 还没打开）⇒ 第一次确定时记基线
                        self.traced_levels.push(((port, bit), level));
                        self.pin_events.push((self.cycles, port, bit, level));
                    }
                }
            }
        }
    }

    /// 一位的 CPU 周期数：`divisor · (UBRR0+1)`，`divisor` = 16 普通 / 8 双速
    /// （Table 19-1 p.146；`UBRR0` 是 12 位，`UBRR0H` 只用低 4 位，§19.10.5 p.162）。
    fn usart_bit_cycles_now(&self) -> u64 {
        let ubrr = u64::from(self.data[UBRR0L as usize])
            | (u64::from(self.data[UBRR0H as usize] & 0x0F) << 8);
        let div = if self.usart.u2x { 8 } else { 16 };
        div * (ubrr + 1)
    }

    /// 一个 CPU 周期推进 USART（TX/RX 各自按 `UBRR0`/`U2X0` 的位时钟）。
    ///
    /// 一位 = `divisor·(UBRR0+1)` 个 CPU 周期：普通 16、双速 8（**Table 19-1 p.146**，
    /// §19.3.2 p.146 "reduce the divisor of the baud rate divider from 16 to 8"）。
    fn usart_advance_cycle(&mut self) {
        let bit = self.usart_bit_cycles_now();
        self.usart.tx_phase = self.usart.tx_phase.saturating_add(1);
        if self.usart.tx_phase >= bit {
            self.usart.tx_phase -= bit;
            self.usart_tx_bit_tick();
        }
        self.usart.rx_phase = self.usart.rx_phase.saturating_add(1);
        if self.usart.rx_phase >= bit {
            self.usart.rx_phase -= bit;
            self.usart_rx_bit_tick();
        }
    }

    /// 发送的一个位时钟（状态机 + **TXD 电平**，§19.6.1 p.150 / §19.6.3 p.151-152）：
    ///
    /// * 移位寄存器空 + 发送缓冲有数据 ⇒ 搬进移位寄存器、开始一帧（10 位，§19.4 p.148）、
    ///   `TXC0=0`、TXD **起始位 = 低**；搬走之后发送缓冲空 ⇒ `UDRE0` 回 1（§19.6.3 p.151）；
    /// * 之后每个位时钟推进一位：数据位 `b0..b7`（LSB 先）、停止位（高）；
    /// * 发满 10 位 ⇒ 字节进 [`Machine::usart_tx_bytes`]、`TXC0=1`、TXD 回空闲高；
    ///   若缓冲里还有下一个字节，**同一拍**搬进移位寄存器（帧间无空拍，§19.6.1 p.150）。
    fn usart_tx_bit_tick(&mut self) {
        if self.usart.tx_shift.is_none() {
            self.usart.tx_line = true;
            if let Some(b) = self.usart.tx_buffer.take() {
                self.usart.tx_shift = Some(b);
                self.usart.tx_bits_left = USART_FRAME_BITS;
                self.usart.txc = false;
                // 起始位（低）
                self.usart.tx_line = false;
            }
            return;
        }
        self.usart.tx_bits_left -= 1;
        if self.usart.tx_bits_left == 0 {
            let b = self.usart.tx_shift.take().unwrap();
            self.usart.tx.push(b);
            self.usart.tx_marks.push(self.cycles);
            self.usart.txc = true;
            // 停止位（高）结束；下一字节若已在缓冲里则**同一拍**开始下一帧（§19.6.1 p.150）
            self.usart.tx_line = true;
            if let Some(next) = self.usart.tx_buffer.take() {
                self.usart.tx_shift = Some(next);
                self.usart.tx_bits_left = USART_FRAME_BITS;
                self.usart.txc = false;
                self.usart.tx_line = false;
            }
            return;
        }
        // 位序：1..=8 = 数据位 b0..b7（LSB 先），9 = 停止位（高）
        let idx = USART_FRAME_BITS - self.usart.tx_bits_left;
        let byte = self.usart.tx_shift.unwrap_or(0);
        self.usart.tx_line = if idx <= 8 {
            (byte >> (idx - 1)) & 1 != 0
        } else {
            true
        };
    }

    /// 接收的一个位时钟（**逐位采样**简化模型，§19.7 p.152-155）：
    ///
    /// 注入的字节被排成一帧帧：起始位（低）+ `b0..b7`（LSB 先）+ 停止位（高；注入带
    /// `FE` 标志时停止位是低 ⇒ 采样到 0 ⇒ 置 `FE0`，§19.7.4 p.154）。一帧 10 位，帧尾
    /// 把字节交付给 **2 级接收 FIFO**（满 ⇒ 丢弃 + `DOR0`）。
    ///
    /// **未建模**：收发双方的波特率误差、16× 过采样/多数表决、噪声/毛刺（假设位边界对齐）。
    fn usart_rx_bit_tick(&mut self) {
        if !self.usart.rx_frame_active {
            self.usart.rx_line = true;
            if let Some(frame) = self.usart.rx_input.pop_front() {
                self.usart.rx_frame_active = true;
                self.usart.rx_bits_left = USART_FRAME_BITS;
                self.usart.rx_frame_data = frame.data;
                self.usart.rx_frame_fe = frame.fe;
                self.usart.rx_frame_upe = frame.upe;
                // 起始位（低）
                self.usart.rx_line = false;
            }
            return;
        }
        self.usart.rx_bits_left -= 1;
        if self.usart.rx_bits_left == 0 {
            // 停止位采样结束：交付字节
            let data = self.usart.rx_frame_data;
            let fe = self.usart.rx_frame_fe;
            let upe = self.usart.rx_frame_upe;
            self.usart.rx_line = true;
            self.usart_rx_arrive(RxByte { data, fe, upe });
            self.usart.rx_frame_active = false;
            // 连续帧：下一字节在同一拍开始（帧间无空拍）
            if !self.usart.rx_input.is_empty() {
                self.usart_rx_bit_tick_start_next();
            }
            return;
        }
        let idx = USART_FRAME_BITS - self.usart.rx_bits_left;
        if idx <= 8 {
            let bit = (self.usart.rx_frame_data >> (idx - 1)) & 1;
            self.usart.rx_line = bit != 0;
        } else {
            // 停止位：正常高；注入 FE ⇒ 低（采样到 0 即帧错误）
            self.usart.rx_line = !self.usart.rx_frame_fe;
        }
    }

    /// 一帧结束后**同一拍**开始下一帧（连续接收，帧间无空拍）。
    fn usart_rx_bit_tick_start_next(&mut self) {
        if let Some(frame) = self.usart.rx_input.pop_front() {
            self.usart.rx_frame_active = true;
            self.usart.rx_bits_left = USART_FRAME_BITS;
            self.usart.rx_frame_data = frame.data;
            self.usart.rx_frame_fe = frame.fe;
            self.usart.rx_frame_upe = frame.upe;
            self.usart.rx_line = false;
        }
    }

    /// 一个字节"到达"接收器：进 **2 级 FIFO**；FIFO 已满（2 个未读）⇒ **丢弃**并置 `DOR0`
    /// （§19.7.4 p.154）。
    fn usart_rx_arrive(&mut self, rx: RxByte) {
        const RX_FIFO_DEPTH: usize = 2;
        if self.usart.rx_fifo.len() < RX_FIFO_DEPTH {
            self.usart.rx_fifo.push_back(rx);
        } else {
            self.usart.dor = true;
        }
    }

    /// 当前**应该派发**的中断：返回 `(向量字地址, TIFR0 里的 flag 位号)`。
    ///
    /// 优先级按**向量号小到大**（数据手册 p.15："lower address … higher priority"）：
    /// COMPA(14) → COMPB(15) → OVF(16)。
    fn pending_interrupt(&self) -> Option<Irq> {
        // **外部中断 INT0/INT1**（向量字地址 2/4 ⇒ 优先级最高，且 INT0 先于 INT1；
        // §6.7 p.15 "lower address … higher priority"）：使能位在 `EIMSK.INT0/INT1`
        // （§12.2.2 p.55）；边沿模式看 `EIFR.INTF0/INTF1`（§12.2.3 p.55），低电平模式
        // （`EICRA` 对应 nibble = 00）则按引脚**当前低电平**请求（Table 12-1/12-2 p.54）。
        for line in 0u8..2 {
            if self.data[EIMSK as usize] & (1 << line) == 0 {
                continue;
            }
            let isc = (self.data[EICRA as usize] >> (2 * line)) & 0x03;
            let pin_low = !self.ext_pin_level(line);
            let flag = self.data[EIFR as usize] & (1 << line) != 0;
            if (isc == 0 && pin_low) || (isc != 0 && flag) {
                return Some(if line == 0 {
                    Irq::ExtInt0
                } else {
                    Irq::ExtInt1
                });
            }
        }
        // **PCINT0/1/2**（向量字 6/8/10，排在 INT0(2)/INT1(4) 之后、所有定时器之前；
        // §6.7 p.15 地址小的先响应）：`PCICR.PCIEn` 使能且 `PCIFR.PCIFn` 置位 ⇒ 派发。
        for group in 0u8..3 {
            if self.data[PCICR as usize] & (1 << group) != 0
                && self.data[PCIFR as usize] & (1 << group) != 0
            {
                return Some(Irq::Pcint(group));
            }
        }
        // 优先级 = 向量字地址小的先响应（数据手册 §6.7 p.15："lower address … higher priority"）：
        // TIMER2 COMPA(14) → COMPB(16) → OVF(18) → TIMER1 CAPT(20) → COMPA(22) → COMPB(24) →
        // OVF(26) → TIMER0 COMPA(28) → COMPB(30) → OVF(32) → USART RX(36) → UDRE(38) → TX(40)。
        let pending_flag = |timsk: u16, tifr: u16, enable: u8, flag: u8| -> bool {
            self.data[timsk as usize] & (1 << enable) != 0
                && self.data[tifr as usize] & (1 << flag) != 0
        };
        // Timer2（TIMSK2 位：OCIE2B=2 / OCIE2A=1 / TOIE2=0，§17.11.6 p.132）
        for (enable, flag) in [(1u8, TIFR_OCFA), (2, TIFR_OCFB), (0, TIFR_TOV)] {
            if pending_flag(TIMSK2, TIFR2, enable, flag) {
                return Some(Irq::Timer2(flag));
            }
        }
        // Timer1（TIMSK1 位：ICIE1=5 / OCIE1B=2 / OCIE1A=1 / TOIE1=0，§15.11.8 p.112）
        for (enable, flag) in [
            (5u8, TIFR_ICF1),
            (1, TIFR_OCFA),
            (2, TIFR_OCFB),
            (0, TIFR_TOV),
        ] {
            if pending_flag(TIMSK1, TIFR1, enable, flag) {
                return Some(Irq::Timer1(flag));
            }
        }
        // Timer0（TIMSK0 位：OCIE0B=2 / OCIE0A=1 / TOIE0=0，§14.9.6 p.88）
        for (enable, flag) in [(OCIE0A, OCF0A), (OCIE0B, OCF0B), (TOIE0, TOV0)] {
            if pending_flag(TIMSK0, TIFR0, enable, flag) {
                return Some(Irq::Timer0(flag));
            }
        }
        let ucsr0b = self.data[UCSR0B as usize];
        if ucsr0b & (1 << RXCIE0) != 0 && !self.usart.rx_fifo.is_empty() {
            return Some(Irq::UsartRx);
        }
        // `UDRE0 = 发送缓冲空`：中断是"缓冲空"电平型，ISR 必须写数据或关 UDRIE
        // （§19.6.3 p.151 原句）。
        if ucsr0b & (1 << UDRIE0) != 0 && self.usart.tx_buffer.is_none() {
            return Some(Irq::UsartUdre);
        }
        if ucsr0b & (1 << TXCIE0) != 0 && self.usart.txc {
            return Some(Irq::UsartTx);
        }
        // 模拟比较器：向量 46（ANALOG COMP No.24），地址最大 ⇒ 优先级最低（§6.7 p.15）
        if self.data[ACSR as usize] & (1 << ACSR_ACIE) != 0
            && self.data[ACSR as usize] & (1 << ACSR_ACI) != 0
        {
            return Some(Irq::AnalogComp);
        }
        None
    }

    fn take_interrupt(&mut self) -> Result<(), SimError> {
        let Some(irq) = self.pending_interrupt() else {
            return Ok(());
        };
        self.set_flag(sreg::I, false);
        let ret = self.pc;
        self.push_word(ret)?;
        match irq {
            // 定时器 flag 由硬件在响应向量时清零（§14.9.7 p.88 / §15.11.9 p.113 /
            // §17.11.7 p.132）；Timer0 既有分支保持。
            Irq::Timer0(flag) => self.data[TIFR0 as usize] &= !(1 << flag),
            Irq::Timer1(flag) => self.data[TIFR1 as usize] &= !(1 << flag),
            Irq::Timer2(flag) => self.data[TIFR2 as usize] &= !(1 << flag),
            // TX 完成中断响应时硬件清 TXC0（§19.6.3 p.152）；RXC0/UDRE0 不是"中断 flag"，
            // 由"读 UDR0"/"写 UDR0"改变（§19.7.3 p.154 / §19.6.3 p.151）⇒ 不在这里清。
            Irq::UsartTx => self.usart.txc = false,
            // 模拟比较器：响应向量时硬件清 ACI（§22.3.2 p.203："ACI is cleared by hardware
            // when executing the corresponding interrupt handling vector"）。
            Irq::AnalogComp => self.data[ACSR as usize] &= !(1 << ACSR_ACI),
            // 外部中断：响应向量时硬件清 `INTF0`（§12.2.3 p.55："The flag is cleared when the
            // interrupt routine is executed"）；低电平模式本来就不置标志。
            Irq::ExtInt0 => self.data[EIFR as usize] &= !0x01,
            Irq::ExtInt1 => self.data[EIFR as usize] &= !0x02,
            // PCINT：响应向量时硬件清 PCIFn（§12.2.5 p.56）。
            Irq::Pcint(group) => self.data[PCIFR as usize] &= !(1 << group),
            Irq::UsartRx | Irq::UsartUdre => {}
        }
        self.pc = irq.vector();
        self.interrupts_taken += 1;
        // p.16："interrupt execution response … is four clock cycles minimum"
        self.advance_cycles(4);
        Ok(())
    }

    fn cycles_for(&self, word: u16, next: u16) -> u64 {
        // BRBS/BRBC（含 BREQ/BRNE 别名编码）：1（不跳）/2（跳）
        if (word & 0xFC00) == 0xF000 || (word & 0xFC00) == 0xF400 {
            return if self.pc != next { 2 } else { 1 };
        }
        // SBIC/SBIS/SBRC/SBRS：1（不跳）/2（跳过 1 字）/3（跳过 2 字）
        if (word & 0xFC00) == 0xFC00 || (word & 0xFF00) == 0x9900 || (word & 0xFF00) == 0x9B00 {
            // 跳过后 `self.pc` 已比 `next` 大"被跳过指令的字数"
            return 1 + u64::from(self.pc.wrapping_sub(next));
        }
        self.fixed_cycles(word)
    }

    /// 固定周期表（ATmega328P 数据手册 §31 "Instruction Set Summary" **p.281-284** 的 Cycles 列）。
    ///
    /// 只列本解释器实现的指令；`execute` 会先拒绝未知编码 ⇒ 末尾兜底 `1` 不可达。
    fn fixed_cycles(&self, word: u16) -> u64 {
        if word == 0x9508 || word == 0x9518 {
            return 4; // RET / RETI
        }
        if (word & 0xFE0E) == 0x940C {
            return 3; // JMP
        }
        if (word & 0xFE0E) == 0x940E {
            return 4; // CALL
        }
        if word == 0x9478 || word == 0x94F8 {
            return 1; // SEI / CLI
        }
        if matches!(word & 0xFE0F, 0x9400 | 0x9403 | 0x9406 | 0x9407) {
            return 1; // COM / INC / LSR / ROR
        }
        if (word & 0xFC00) == 0x9C00 {
            return 2; // MUL
        }
        if matches!(word & 0xFE0F, 0x920F | 0x900F) {
            return 2; // PUSH / POP
        }
        if matches!(word & 0xFE0F, 0x9000 | 0x9200) {
            return 2; // LDS / STS
        }
        if matches!(word & 0xFE0F, 0x8000 | 0x9001 | 0x8200 | 0x9201) {
            return 2; // LD Z / LD Z+ / ST Z / ST Z+
        }
        if matches!(word & 0xFF00, 0x9A00 | 0x9800) {
            return 2; // SBI / CBI
        }
        if (word & 0xFF00) == 0x9700 {
            return 2; // SBIW
        }
        match word & 0xF000 {
            0xC000 => return 2,                   // RJMP
            0xD000 => return 3,                   // RCALL
            0xE000 => return 1,                   // LDI
            0xB000 | 0xB800 => return 1,          // IN / OUT
            0x5000 | 0x4000 | 0x3000 => return 1, // SUBI / SBCI / CPI
            _ => {}
        }
        if (word & 0xFF00) == 0x0100 {
            return 1; // MOVW
        }
        if matches!(
            word & 0xFC00,
            0x0C00 | 0x1C00 | 0x1800 | 0x0800 | 0x2000 | 0x2800 | 0x2400 | 0x1400 | 0x0400 | 0x2C00
        ) {
            return 1; // ADD/ADC/SUB/SBC/AND/OR/EOR/CP/CPC/MOV
        }
        1
    }

    fn set_flag(&mut self, bit: u8, v: bool) {
        if v {
            self.sreg |= 1 << bit;
        } else {
            self.sreg &= !(1 << bit);
        }
    }

    fn sp(&self) -> Result<u16, SimError> {
        let lo = self.data[SPL as usize] as u16;
        let hi = self.data[SPH as usize] as u16;
        Ok((hi << 8) | lo)
    }

    fn set_sp(&mut self, sp: u16) -> Result<(), SimError> {
        self.check_addr(sp)?;
        self.data[SPL as usize] = sp as u8;
        self.data[SPH as usize] = (sp >> 8) as u8;
        Ok(())
    }

    /// `PUSH`：先写 `(SP)`，再 `SP ← SP-1`（手册 p.107 "post-decremented by 1 after"）。
    fn push_byte(&mut self, v: u8) -> Result<(), SimError> {
        let sp = self.sp()?;
        self.check_addr(sp)
            .map_err(|_| SimError::StackOutOfRange { sp })?;
        self.data[sp as usize] = v;
        self.set_sp(sp.wrapping_sub(1))
    }

    /// `POP`：先 `SP ← SP+1`，再读 `(SP)`（手册 p.106 "pre-incremented by 1 before"）。
    fn pop_byte(&mut self) -> Result<u8, SimError> {
        let sp = self.sp()?.wrapping_add(1);
        self.check_addr(sp)
            .map_err(|_| SimError::StackOutOfRange { sp })?;
        self.set_sp(sp)?;
        Ok(self.data[sp as usize])
    }

    /// 压 2 字节（低字节先、高字节后）。`RCALL/CALL` 存返回地址用。
    fn push_word(&mut self, v: u16) -> Result<(), SimError> {
        self.push_byte(v as u8)?;
        self.push_byte((v >> 8) as u8)
    }

    /// 弹 2 字节（与 [`Machine::push_word`] 对称：先弹高字节、再弹低字节）。
    fn pop_word(&mut self) -> Result<u16, SimError> {
        let hi = self.pop_byte()? as u16;
        let lo = self.pop_byte()? as u16;
        Ok((hi << 8) | lo)
    }

    // ───────────────────────────── 内部：标志位（按指令集手册公式）─────────────────────────────

    /// `S = N ⊕ V`（所有会影响 S 的 ALU 指令共用；手册每页 "S N⊕V"）。
    fn set_s_from_nv(&mut self) {
        let n = self.flag(sreg::N);
        let v = self.flag(sreg::V);
        self.set_flag(sreg::S, n ^ v);
    }

    /// 置 N/Z/S（`N = R7`、`Z = (R == 0)`、`S = N⊕V`；V 由调用方先置）。
    fn set_nz(&mut self, result: u8) {
        self.set_flag(sreg::N, result & 0x80 != 0);
        self.set_flag(sreg::Z, result == 0);
        self.set_s_from_nv();
    }

    /// `ADD/ADC` 的完整标志（手册 ADD p.24 / ADC p.23）：
    /// `H = Rd3·Rr3 ∨ Rr3·R3 ∨ R3·Rd3`、`C = 进位出 bit7`、`V = 同号相加异号结果`、`N/Z/S`。
    fn add_with_carry(&mut self, rd: usize, rv: u8, carry_in: bool) -> u8 {
        let a = self.regs[rd];
        let cin = u16::from(carry_in);
        let sum = u16::from(a) + u16::from(rv) + cin;
        let res = sum as u8;
        let h = (u16::from(a & 0x0F) + u16::from(rv & 0x0F) + cin) > 0x0F;
        let c = sum > 0xFF;
        let v = ((a ^ res) & (rv ^ res) & 0x80) != 0;
        self.set_flag(sreg::H, h);
        self.set_flag(sreg::C, c);
        self.set_flag(sreg::V, v);
        self.set_nz(res);
        self.regs[rd] = res;
        res
    }

    /// `SUB/SBC/SUBI/SBCI/CP/CPC/CPI` 的完整标志（手册 SUB p.141 / SBC p.114 /
    /// SUBI p.142 / SBCI p.115 / CP p.64 / CPC p.65 / CPI p.66）：
    /// `H = 借位出 bit3`、`C = 借位`、`V = 异号相减`、`N/Z/S`；
    /// `chain_z = true`（`SBC/SBCI/CPC`）时 `Z` 是"结果为零 **且** 之前的 Z 仍为 1"
    /// （手册："Previous value remains unchanged when the result is zero"）。
    fn sub_with_carry(&mut self, rd: usize, rv: u8, carry_in: bool, chain_z: bool) -> u8 {
        let a = self.regs[rd];
        let cin = i16::from(carry_in);
        let res = (i16::from(a) - i16::from(rv) - cin) as u8;
        let h = (i16::from(a & 0x0F) - i16::from(rv & 0x0F) - cin) < 0;
        let c = u16::from(a) < u16::from(rv) + u16::from(carry_in);
        let v = ((a ^ rv) & (a ^ res) & 0x80) != 0;
        self.set_flag(sreg::H, h);
        self.set_flag(sreg::C, c);
        self.set_flag(sreg::V, v);
        let old_z = self.flag(sreg::Z);
        self.set_flag(sreg::N, res & 0x80 != 0);
        self.set_flag(sreg::Z, res == 0 && (!chain_z || old_z));
        self.set_s_from_nv();
        res
    }

    /// 逻辑运算（`AND/OR/EOR`）的标志：`V = 0`、`N/Z/S` 更新、`H/C` **不变**
    /// （手册 AND p.26 / OR p.103 / EOR p.73 的位表）。
    fn set_logic_flags(&mut self, res: u8) {
        self.set_flag(sreg::V, false);
        self.set_nz(res);
    }

    // ───────────────────────────── 内部：执行 ─────────────────────────────

    /// 一条指令占几个字（`LDS/STS/JMP/CALL` 是 2 字；其余 1 字）。`SBRS/SBIC` 等跳过指令
    /// 用它决定"跳过几条字"。
    fn instruction_words(word: u16) -> u16 {
        if (word & 0xFE0F) == 0x9000 || (word & 0xFE0F) == 0x9200 {
            return 2; // LDS / STS
        }
        if (word & 0xFE0E) == 0x940C || (word & 0xFE0E) == 0x940E {
            return 2; // JMP / CALL
        }
        1
    }

    /// 取 `pc+1` 处的字（2 字指令的第二字）。
    fn fetch_next(&self, pc: u16) -> Result<u16, SimError> {
        self.fetch(pc + 1)
    }

    fn set_pc_from(&mut self, target: u32) -> Result<(), SimError> {
        if target > u32::from(u16::MAX) {
            return Err(SimError::JumpOutOfRange { target });
        }
        self.pc = target as u16;
        Ok(())
    }

    /// 从 `i32` 字地址设置 PC（负值/超出 16 位都显式报错，不静默截断）。
    fn set_pc_i32(&mut self, target: i32) -> Result<(), SimError> {
        if !(0..=i32::from(u16::MAX)).contains(&target) {
            return Err(SimError::JumpOutOfRange {
                target: target as u32,
            });
        }
        self.pc = target as u16;
        Ok(())
    }

    fn execute(&mut self, pc: u16, w: u16) -> Result<(), SimError> {
        // 顺序执行的下一条（2 字指令要 +2）；跳转类会在下面覆盖它。
        let size = Self::instruction_words(w);
        let next = pc.wrapping_add(size);
        self.pc = next;

        // ── 固定编码（RET/RETI/SEI/CLI；手册 p.109/p.110/p.124/p.57）──
        match w {
            0x9508 => {
                // RET：SP ← SP+2 后弹出返回地址
                let ret = self.pop_word()?;
                return self.set_pc_from(u32::from(ret));
            }
            0x9518 => {
                // RETI：同 RET 并置 I 位
                let ret = self.pop_word()?;
                self.set_flag(sreg::I, true);
                return self.set_pc_from(u32::from(ret));
            }
            0x9478 => {
                self.set_flag(sreg::I, true); // SEI
                return Ok(());
            }
            0x94F8 => {
                self.set_flag(sreg::I, false); // CLI
                return Ok(());
            }
            _ => {}
        }

        // ── 0x94xx 组：COM/INC/LSR/ROR（手册 p.63/p.81/p.95/p.113）──
        match w & 0xFE0F {
            0x9400 => {
                let rd = ((w >> 4) & 0x1F) as usize;
                let res = 0xFF - self.regs[rd];
                self.regs[rd] = res;
                self.set_flag(sreg::V, false);
                self.set_flag(sreg::C, true);
                self.set_nz(res);
                return Ok(());
            }
            0x9403 => {
                let rd = ((w >> 4) & 0x1F) as usize;
                let res = self.regs[rd].wrapping_add(1);
                self.regs[rd] = res;
                // INC 不影响 C/H（p.81）；V = (R == 0x80)
                self.set_flag(sreg::V, res == 0x80);
                self.set_nz(res);
                return Ok(());
            }
            0x9406 => {
                let rd = ((w >> 4) & 0x1F) as usize;
                let a = self.regs[rd];
                let res = a >> 1;
                self.regs[rd] = res;
                let c = a & 1 != 0;
                // LSR：N=0、V=N⊕C=C、C=旧 bit0（p.95）
                self.set_flag(sreg::C, c);
                self.set_flag(sreg::N, false);
                self.set_flag(sreg::V, c);
                self.set_flag(sreg::Z, res == 0);
                self.set_s_from_nv();
                return Ok(());
            }
            0x9407 => {
                let rd = ((w >> 4) & 0x1F) as usize;
                let a = self.regs[rd];
                let c_in = self.flag(sreg::C);
                let res = (a >> 1) | if c_in { 0x80 } else { 0 };
                self.regs[rd] = res;
                let c = a & 1 != 0;
                // ROR：C=旧 bit0、N=R7、V=N⊕C（p.113）
                self.set_flag(sreg::C, c);
                let n = res & 0x80 != 0;
                self.set_flag(sreg::N, n);
                self.set_flag(sreg::V, n ^ c);
                self.set_flag(sreg::Z, res == 0);
                self.set_s_from_nv();
                return Ok(());
            }
            _ => {}
        }

        // ── JMP / CALL（p.82 / p.53）：22 位字地址，低 16 位在第二字 ──
        if (w & 0xFE0E) == 0x940C || (w & 0xFE0E) == 0x940E {
            let target = self.jmp_target(pc, w)?;
            if (w & 0xFE0E) == 0x940E {
                // CALL 是 2 字指令 ⇒ 返回地址 = PC+2（手册 p.53 "STACK ← PC+2"）
                self.push_word(next)?;
            } else if target == u32::from(pc) {
                self.halted = true; // `JMP .` 也是后端可能的停机形状
            }
            return self.set_pc_from(target);
        }

        // ── 分支 BRBS/BRBC（p.32/p.31；BREQ/BRNE 等同族别名编码同族）──
        // 7 位有符号**字**偏移，相对**下一条**指令（`PC ← PC + k + 1`）。
        if (w & 0xFC00) == 0xF000 || (w & 0xFC00) == 0xF400 {
            let set = (w & 0xFC00) == 0xF000;
            let bit = (w & 0x07) as u8;
            let k = ((((w >> 3) & 0x7F) as i16) << 9) >> 9;
            if self.flag(bit) == set {
                let target = i32::from(pc) + 1 + i32::from(k);
                return self.set_pc_i32(target);
            }
            return Ok(());
        }

        match w & 0xF000 {
            0xC000 => {
                // RJMP（p.111）：12 位有符号字偏移，相对下一条；目标是自己 ⇒ 停机点
                let k = ((((w & 0x0FFF) as i16) << 4) >> 4) as i32;
                let target = i32::from(pc) + 1 + k;
                self.set_pc_i32(target)?;
                if self.pc == pc {
                    self.halted = true; // 自环 = 后端约定的停机点
                }
                return Ok(());
            }
            0xD000 => {
                // RCALL（p.108）：压 PC+1，跳到 PC+k+1
                let k = ((((w & 0x0FFF) as i16) << 4) >> 4) as i32;
                let target = i32::from(pc) + 1 + k;
                self.push_word(next)?;
                return self.set_pc_i32(target);
            }
            0xE000 => {
                // LDI（p.90）
                let rd = 16 + ((w >> 4) & 0x0F) as usize;
                let k = (((w >> 4) & 0xF0) as u8) | (w & 0x0F) as u8;
                self.regs[rd] = k;
                return Ok(());
            }
            0xB000 | 0xB800 => {
                let a = ((w >> 5) & 0x30) | (w & 0x0F);
                let x = ((w >> 4) & 0x1F) as usize;
                if (w & 0x0800) != 0 {
                    // OUT（p.105）：I/O(A) ← Rr
                    self.write_data(IO_BASE + a, self.regs[x])?;
                } else {
                    // IN（p.80）：Rd ← I/O(A)
                    self.regs[x] = self.read_data(IO_BASE + a)?;
                }
                return Ok(());
            }
            0x5000 => {
                // SUBI（p.142）
                let rd = 16 + ((w >> 4) & 0x0F) as usize;
                let k = (((w >> 4) & 0xF0) as u8) | (w & 0x0F) as u8;
                let res = self.sub_with_carry(rd, k, false, false);
                self.regs[rd] = res;
                return Ok(());
            }
            0x4000 => {
                // SBCI（p.115）：带借位、Z 链式
                let rd = 16 + ((w >> 4) & 0x0F) as usize;
                let k = (((w >> 4) & 0xF0) as u8) | (w & 0x0F) as u8;
                let res = self.sub_with_carry(rd, k, self.flag(sreg::C), true);
                self.regs[rd] = res;
                return Ok(());
            }
            0x3000 => {
                // CPI（p.66）
                let rd = 16 + ((w >> 4) & 0x0F) as usize;
                let k = (((w >> 4) & 0xF0) as u8) | (w & 0x0F) as u8;
                self.sub_with_carry(rd, k, false, false);
                return Ok(());
            }
            _ => {}
        }

        // ── 寄存器-寄存器 ALU 组（& 0xFC00）──
        let hi = w & 0xFC00;
        match hi {
            0x0C00 | 0x1C00 | 0x1800 | 0x0800 | 0x2000 | 0x2800 | 0x2400 | 0x1400 | 0x0400
            | 0x9C00 | 0x2C00 => {
                let d = ((w >> 4) & 0x1F) as usize;
                let r = ((w & 0x0F) | ((w >> 5) & 0x10)) as usize;
                match hi {
                    0x2C00 => self.regs[d] = self.regs[r], // MOV（p.96）
                    0x0C00 => {
                        self.add_with_carry(d, self.regs[r], false); // ADD（p.24）
                    }
                    0x1C00 => {
                        self.add_with_carry(d, self.regs[r], self.flag(sreg::C)); // ADC（p.23）
                    }
                    0x1800 => {
                        let res = self.sub_with_carry(d, self.regs[r], false, false); // SUB（p.141）
                        self.regs[d] = res;
                    }
                    0x0800 => {
                        let res = self.sub_with_carry(d, self.regs[r], self.flag(sreg::C), true); // SBC（p.114）
                        self.regs[d] = res;
                    }
                    0x2000 => {
                        let res = self.regs[d] & self.regs[r]; // AND（p.26）
                        self.regs[d] = res;
                        self.set_logic_flags(res);
                    }
                    0x2800 => {
                        let res = self.regs[d] | self.regs[r]; // OR（p.103）
                        self.regs[d] = res;
                        self.set_logic_flags(res);
                    }
                    0x2400 => {
                        let res = self.regs[d] ^ self.regs[r]; // EOR（p.73）
                        self.regs[d] = res;
                        self.set_logic_flags(res);
                    }
                    0x1400 => {
                        self.sub_with_carry(d, self.regs[r], false, false); // CP（p.64）
                    }
                    0x0400 => {
                        self.sub_with_carry(d, self.regs[r], self.flag(sreg::C), true); // CPC（p.65）
                    }
                    0x9C00 => {
                        // MUL（p.98）：R1:R0 = Rd × Rr；C=R15、Z=结果为零，其余标志不变
                        let p = u16::from(self.regs[d]) * u16::from(self.regs[r]);
                        self.regs[0] = p as u8;
                        self.regs[1] = (p >> 8) as u8;
                        self.set_flag(sreg::C, p & 0x8000 != 0);
                        self.set_flag(sreg::Z, p == 0);
                    }
                    _ => unreachable!(),
                }
                return Ok(());
            }
            _ => {}
        }

        // ── 2 字传送：LDS/STS（p.91/p.139）──
        if (w & 0xFE0F) == 0x9000 || (w & 0xFE0F) == 0x9200 {
            let x = ((w >> 4) & 0x1F) as usize;
            let addr = self.fetch_next(pc)?;
            if (w & 0xFE0F) == 0x9000 {
                self.regs[x] = self.read_data(addr)?;
            } else {
                self.write_data(addr, self.regs[x])?;
            }
            return Ok(());
        }

        // ── PUSH/POP（p.107/p.106）──
        if (w & 0xFE0F) == 0x920F {
            let r = ((w >> 4) & 0x1F) as usize;
            return self.push_byte(self.regs[r]);
        }
        if (w & 0xFE0F) == 0x900F {
            let d = ((w >> 4) & 0x1F) as usize;
            self.regs[d] = self.pop_byte()?;
            return Ok(());
        }

        // ── LD/ST Z / Z+（p.85/p.134）──
        if (w & 0xFE0F) == 0x8000 || (w & 0xFE0F) == 0x9001 {
            let d = ((w >> 4) & 0x1F) as usize;
            let z = self.z();
            self.regs[d] = self.read_data(z)?;
            if (w & 0xFE0F) == 0x9001 {
                self.set_z(z.wrapping_add(1));
            }
            return Ok(());
        }
        if (w & 0xFE0F) == 0x8200 || (w & 0xFE0F) == 0x9201 {
            let r = ((w >> 4) & 0x1F) as usize;
            let z = self.z();
            self.write_data(z, self.regs[r])?;
            if (w & 0xFE0F) == 0x9201 {
                self.set_z(z.wrapping_add(1));
            }
            return Ok(());
        }

        // ── SBI/CBI/SBIC/SBIS（p.116/p.54/p.117/p.118）：A 是 I/O 地址（0..31）──
        match w & 0xFF00 {
            0x9A00 | 0x9800 | 0x9900 | 0x9B00 => {
                let a = IO_BASE + ((w >> 3) & 0x1F);
                let b = (w & 0x07) as u8;
                let cur = self.read_data(a)?;
                match w & 0xFF00 {
                    0x9A00 => self.write_data(a, cur | (1 << b))?,  // SBI
                    0x9800 => self.write_data(a, cur & !(1 << b))?, // CBI
                    0x9900 => {
                        // SBIC：位清零则跳过下一条
                        if cur & (1 << b) == 0 {
                            self.skip_next();
                        }
                    }
                    _ => {
                        // SBIS：位置一则跳过下一条
                        if cur & (1 << b) != 0 {
                            self.skip_next();
                        }
                    }
                }
                return Ok(());
            }
            _ => {}
        }

        // ── SBRC/SBRS（p.121/p.122）：`1111 1100/1110` 段 ──
        if (w & 0xFC00) == 0xFC00 {
            let rd = ((w >> 4) & 0x1F) as usize;
            let b = (w & 0x07) as u8;
            let set = self.regs[rd] & (1 << b) != 0;
            let skip_if_cleared = (w & 0x0200) == 0; // SBRC（bit9=0）跳过"清零"，SBRS 跳过"置位"
            if (skip_if_cleared && !set) || (!skip_if_cleared && set) {
                self.skip_next();
            }
            return Ok(());
        }

        // ── SBIW（p.119）──
        if (w & 0xFF00) == 0x9700 {
            let d = 24 + 2 * (((w >> 4) & 0x03) as usize);
            let k = ((w >> 2) & 0x30) | (w & 0x0F);
            let word = (u16::from(self.regs[d + 1]) << 8) | u16::from(self.regs[d]);
            let res = word.wrapping_sub(k);
            self.regs[d] = res as u8;
            self.regs[d + 1] = (res >> 8) as u8;
            // 手册 p.119 的 Z/N/S 公式；C/V 按 16 位减法定义（借位/补码溢出）实现。
            self.set_flag(sreg::Z, res == 0);
            self.set_flag(sreg::N, res & 0x8000 != 0);
            self.set_flag(sreg::V, (word & 0x8000) != 0 && (res & 0x8000) == 0);
            self.set_flag(sreg::C, word < k);
            self.set_s_from_nv();
            return Ok(());
        }

        // ── MOVW（p.97）：0000 0001 dddd rrrr ──
        if (w & 0xFF00) == 0x0100 {
            let d = (((w >> 4) & 0x0F) * 2) as usize;
            let r = ((w & 0x0F) * 2) as usize;
            self.regs[d] = self.regs[r];
            self.regs[d + 1] = self.regs[r + 1];
            return Ok(());
        }

        Err(SimError::UnsupportedOpcode { pc, word: w })
    }

    /// `JMP/CALL` 的 22 位字地址：`1001 010k kkkk 110k` + k16（手册 p.82/p.53）；
    /// ATmega328P 只有 16K 字 ⇒ 高 6 位恒 0，但这里按完整 22 位解出来再范围检查。
    fn jmp_target(&self, pc: u16, w: u16) -> Result<u32, SimError> {
        let hi = self.fetch_next(pc)?;
        let k21_17 = u32::from((w >> 4) & 0x1F);
        let k16 = u32::from(w & 0x0001);
        Ok((k21_17 << 17) | (k16 << 16) | u32::from(hi))
    }

    fn z(&self) -> u16 {
        (u16::from(self.regs[31]) << 8) | u16::from(self.regs[30])
    }

    fn set_z(&mut self, z: u16) {
        self.regs[30] = z as u8;
        self.regs[31] = (z >> 8) as u8;
    }

    /// 跳过下一条指令（`SBRS/SBIC/SBIS/SBRC` 条件成立时）：按**下一条指令的字数**跳
    /// （AVR 的 2 字指令 `LDS/STS/JMP/CALL` 要整条跳过）。
    fn skip_next(&mut self) {
        // 此时 self.pc 已经指向"下一条指令"（step 里先 +1/+2 过），再读它的编码决定长度。
        if let Ok(next) = self.fetch(self.pc) {
            self.pc = self.pc.wrapping_add(Self::instruction_words(next));
        }
    }
}

#[cfg(test)]
mod tests;
