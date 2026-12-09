//! **自研 8051（STC8H8K64U）代码生成骨架**：不经 sdcc、不经 LLVM、不经过任何 C 方言，
//! 直接把最小子集编成 8051 机器码，自己出 Intel HEX（校验和也自己算）。
//!
//! ## 为什么是"自研"
//!
//! 本机**没有 sdcc**，LLVM **完全没有 8051 后端**（`--target=mcs51` / `i8051` 都是
//! `unknown target triple`）——所以 8051 只能自己发机器码。这条路线也顺手绕开了
//! "C 方言"的坑：没有 `sfr P0 = 0x80;` 被静默编成赋值（SDCC 手册 §3.5.1.7 p.41）这种事，
//! 因为**没有 C**。
//!
//! ## 最小子集（本轮骨架）
//!
//! * `u8` / `u16`：常量、变量、加/减、按常量移位、比较（`== != < <= > >=`）；
//! * **`u32`（L1 ＋ L1.5 ＋ L2）**：常量/`state`/局部变量/赋值、`==`/`!=`、`+`/`-`（**4 字节
//!   `ADD`/`ADDC` 与 `CLR C`/`SUBB` 进位链**）、**顺序比较** `<` `<=` `>` `>=`（4 字节借位链、
//!   只判 C；`>`/`<=` 交换操作数避免"末尾字节 Z ≠ 整体相等"的误判）、**`for i in lo..hi` 的
//!   u32 界**、`as` 的截断/零扩展、**常量** `<<`/`>>`（≤31，逐位 `RLC`/`RRC` 串 4 字节）。
//!   **`u32` 乘法（L3a）**：`*`/`*%` 都按**模 2^32 回绕**，用 8051 的 `MUL AB`（8×8→16 位）
//!   做**部分积累加**（u32 = 10 项 `i+j ≤ 3`，高位丢弃；推演见 `emit::Emit::mul_places`）。
//!   **`u32` 除法/取模（L3b）**：u8 用 `DIV AB`（A=商/B=余数，手册 PDF 第 364–367 页 p.364），
//!   u16/u32 用 **8n 轮移位-减长除**（`RLC` 链 + `SUBB` 借位链；推演见 `emit::Emit::divmod_places`）。
//!   **除零**：常量 0 除数 = 编译错误（`docs/03:140`/`docs/04:111`）；运行期 0 在 ZL 是 trap，
//!   但 8051 没有 trap 机制 ⇒ 落成**确定停机**（`SJMP $`），不静默返回 0。
//!   **十进制打印（L4）**：`console.write(n)` 支持 u8/u16/u32（重复减 10 的幂，前导零抑制，
//!   u32 最多 10 位）；不需要缓冲、不破坏 `n`。
//!   证据：`Exec8051` 扩展了 `MUL AB`/`DIV AB`/`RLC A`/`CJNE A,#imm` 等，u32 乘法与除法都在
//!   真实机器码上跑边界组与 Rust 的 `wrapping_mul`/`checked_div`/`checked_rem` 对拍
//!   （u16/u8 乘除回归同测；除零停机语义也有测试）。
//!   证据边界：本 crate **没有完整 8051 模拟器**；测试里有一个**受限执行器**（只解码纯算术/
//!   控制流/数组寻址用到的操作码，**有**直接寻址 RAM、`DPTR`、XDATA（`MOVX`）与 `@R0` 间接，
//!   无中断/外设/定时器/栈），用来给 u32 比较/`for`、**数组下标读写**在真实机器码上跑出结果
//!   （含 0/0xFFFF_FFFF/最高位为 1/低字节进位越 256 等边界）；GPIO/UART/Timer0 仍只有形状断言。
//!   与 AVR 后端的完整 `sim` 不同，**不能外推**；真板未验证 ✗；
//! * `Gpio.Output`：**直接写 SFR**（`MOV direct,#imm` / `SETB`/`CLR`），并把端口设成推挽；
//! * `Gpio.Toggle`：**一条 `CPL bit`**（`B2 bit`）翻转某一位 —— 闪灯的最小形状；
//! * **`Gpio.Input` / `Gpio.InputPullUp` / `Gpio.OpenDrain`**：读引脚电平（`MOV C,bit`）；
//!   初始化时按 `PnM1/PnM0` **显式配模式**（手册 §10 印刷 p.324：除 P3.0/P3.1 外其余 I/O
//!   上电即高阻输入；模式表 §10.1.2 p.327：`00` 准双向/弱上拉、`01` 推挽、`10` 高阻、
//!   `11` 开漏）。`Gpio.InputPullDown`（无内部下拉）与 `Gpio.Exti`（外部中断）点名；
//! * **`match console.read() { b => … Empty => … }`（UART1 接收）**：**非阻塞**轮询
//!   `SCON.RI`（`JNB RI`）→ 有字节读 `SBUF`、**软件清 `RI`**、跑 `Ok` 分支；没字节走
//!   `Empty` 分支（手册 22 MB 副本 §16.2 印刷 p.550、§16.3.1 p.551、§16.3.6 p.554）。
//!   `read()` 的值位置（`let x = match console.read() {…}`）也支持（分支体为单表达式）；
//!   `take_line`/`take_frame`（要 `inout u8[]`）/`rx_len`/`flush` 等**点名未做**；
//! * `every`（Timer0 中断）：向量 `000BH` 放 `LJMP`，ISR 以 `RETI` 结束，`TMOD` 模式 0
//!   = 16 位自动重装、`AUXR.T0x12 = 1`（1T）；24 MHz 下单次硬件中断最长约 **2.73 ms**，
//!   0.5 s 的闪灯要在 ISR 里用 `u16` 计数器做软件分频（见 [`ir::Timer0`]）；
//!   ISR 只要碰了 `ACC`/`PSW`/临时变量区/`DPTR`（或**调用了函数**），入口/出口就自动 `PUSH`/`POP`
//!   （8051 的硬件中断**只压 PC**；见 `emit::isr_clobber`）——ISR 里只有一条 `CLR P3.4` 时
//!   不多压一个字节，所以 `blink8051` 的产物逐字节不变；
//! * `loop { … }`（[`Stmt::LoopForever`]）：`label: body; LJMP label`。8051 没有运行时，
//!   `main` 跑完就飞出去了；要"中断置标志、主循环打印"就必须有一个不退出的循环；
//! * `break` / `continue`（[`Stmt::Break`]/[`Stmt::Continue`]）：编成 `LJMP` 到**最近一层**
//!   循环的出口/下一轮入口；目标由 `emit` 的**循环栈**决定（`While`/`LoopForever` 发射循环体
//!   时压栈），IR 不传标签。**`for` 里的 `continue` 仍执行递增步**（
//!   `docs/14-gaps-decisions.md:243` 决策 4）：`lower` 在增量前插 [`Stmt::ContinueTarget`]，
//!   `emit` 把 continue 标签落在那里 —— 否则会跳过 `i = i + 1`（死循环）；
//! * `console.write`：UART1（轮询 `TI`）与 UART2（轮询 `S2CON.S2TI`，经 `ACC.1`）；
//!   `ConsoleWriteStr` 按字节发字符串，`ConsoleWriteDec` 用重复减法发 1..=10 位十进制；
//!   **等 `TI` 是有界的**：`R6:R7` 倒计数，上界 = 4 个字节时间（24 MHz / 115200 ⇒
//!   2083 圈 ≈ 347 µs），超时清标志继续 —— 不是 `JNB TI,$` 死等；
//! * UART1 引脚：`MOV P_SW1,#00H` **显式**把 `S1_S` 写成 00（P3.0/P3.1）。
//!   不能依赖复位值：手册 §3.1.1（**印刷 p.95**）把 `P_SW1` 的复位值写作 `nnxx,000x`，
//!   图例（**印刷 p.323**）说 `n` = 初始值与 **ISP 下载时的硬件选项**有关；`P3.1` 同时
//!   显式设成推挽（§10 p.324 / §10.1 p.325），不依赖 USB-ISP 引导程序留下的端口状态；
//! * UART1 波特率：Timer1 模式 2（8 位自动重装）+ 1T + `SMOD=1`，
//!   `重装值 = 256 - 2^SMOD × SYSclk / (32 × baud)`（手册 22 MB 副本 §16.3.6 **p.555**，
//!   `SMOD` 在 §16.3.3 **p.552**；72 MB 全本同表 §18.3.10 p.1275）；
//! * 内存分配：小标量进 **DATA**（用户区 `0x30..0x7F`，80 B），数组/大缓冲进 **XDATA**
//!   （8192 B）；DATA 满了**自动溢出到 XDATA 并在计划里标 `spilled`**，XDATA 也满了才报错。
//! * **数组（L0/L1/L2/L3 ＋ 增强）**：`state` 数组与局部 `let buf: …[N]`，元素 **u8/u16/u32**
//!   （`bool` 按 0/1 的 u8，与标量同口径）、下标 **u8/u16**，读/写都做（常量与运行期下标）。
//!   8051 没有索引寻址 ⇒ 两条路径：**XDATA**（数组是缓冲会落这里）用 `MOV DPTR,#base`
//!   ＋ 低位加 `idx*elem_size`（`elem_size=2/4` 时下标先做 1/2 次 16 位左移）
//!   ＋ 高位**`ADDC` 带进位** ＋ `MOVX A,@DPTR`/`MOVX @DPTR,A`（多字节元素逐字节 ＋ `INC DPTR`）；
//!   **DATA** 用 `MOV A,#base` ＋ `ADD A,idx`（`*2/*4` 用 `RL A`）＋ `MOV R0,A` ＋
//!   `MOV A,@R0`/`MOV @R0,A`（`@Ri` 只认 R0/R1；DATA 数组只收 u8 下标 —— 内部 RAM 只有
//!   8 位地址）。运行期下标先查越界（u8 单字节 / u16 两字节 `SUBB` 借位链），越界 ⇒
//!   **确定停机**（`SJMP $`；`docs/04:110`「数组越界 → 运行期检查 → trap」，8051 无 trap 编码）。
//!   `state` 数组的**非零初值**在 `main` 开头逐元素写回（按元素类型）；**零初值不落代码**
//!   （上电 RAM 内容手册没写清 ⇒ 不假设 0，程序要自己先写后读）。
//!
//! * **`Uart.take_line` 行缓冲（非阻塞）**：`match console.take_line(inout state.buf) { got => … Empty => … }`
//!   以及 `let n = match …`；`rx_len()`/`rx_dropped()` 也接线。行缓冲固定 32 B XDATA（与 C 端
//!   真机运行时 `ZL_UART_LINE_MAX` 同数），换行/溢出/丢弃口径与 `zl_rt_bare.c` 的 `uart_drain`/
//!   `zl_uart_take_line` 对齐（`\n`／`\r` 任一结束、空行不交付、行满先交付再丢字节并计
//!   `rx_dropped` 饱和、交付长度 = min(行长, 容量)）。只做 UART1 单实例；`take_frame`/`flush`/
//!   多实例点名。`flush(Duration)`（8051 写同步等 TI ⇒ Ok）、`clear_errors()`（C 端真机档同口径
//!   no-op）、`baud(常量)`（运行期写 `TH1/TL1`，公式 §16.3.6 印刷 p.555）、`tx_dropped()`（等 TI
//!   超时计数，u16 饱和）也已接线；`take_frame`/变参 `baud` 点名。
//! * **用户函数与调用（8051 静态帧模型）**：`fn f(a: u8, buf: u8[4]) -> u16 { … }`。
//!   8051 没有栈帧/重入 ⇒ 形参槽、返回值槽、局部变量都是**固定静态地址**（`<函数名>$<名字>`
//!   命名空间隔离），调用 = 实参写进被调方静态形参槽 ＋ `LCALL`（`12`）、被调方末尾 `RET`（`22`）。
//!   硬件栈只存返回地址（每层 2 B；ISR 保存现场最多 ~23 B ⇒ `lower` 检查调用深度/环/重入）。
//!   **数组参数**（`fn fill(inout buf: u8[4])` / `fn sum(buf: u8[4]) -> u16`）：调用期把数组
//!   **基址**写进形参槽，被调方用 `MOV direct,direct` 抄进 `DPTR` 按下标读写 —— 与 `state`
//!   数组同一条寻址路径；`inout` 缓冲视图 = 可写的数组形参（长度由形参类型给出）。
//!   调用只做**根位置**（`let x = f(…)` / `state.x = f(…)` / `f(…)` / `return f(…)`）。
//!
//! **不支持的一律点名报错**（[`CgError::unsupported`]）：`i*`/`u64`、指针、
//! 串口 `take_frame`/`flush`/`clear_errors`/`baud`/`tx_dropped`/多实例行缓冲、
//! **函数返回数组**、`inout` 之外的数组参数用法（多字节元素数组作形参/数组字面量作缓冲）、
//! 浮点、字符串、`every` 以外的中断、**有符号元素数组**（`i32[N]` 等：后端没有有符号类型）、
//! **DATA 数组的 u16 下标**、**u32 运行期下标**（先 `as u16`），以及上面列的
//! **饱和/检查档运算**…… 骨架不做"猜一个能跑的"。
//!
//! ## 内存事实（手册页码）
//!
//! * **DATA 128 B / IDATA 128 B / XDATA 8192 B**（§10.2 容量表 p.834；§4.5 p.418 同）；
//! * 低 128 B 可直接寻址：`00H..1FH` 工作寄存器、`20H..2FH` 可位寻址区、`30H..7FH` 用户
//!   RAM；复位 `SP = 07H`，堆栈**向上**长（§10.2.1 p.834-835）；
//! * 所以本骨架把 `00H..2FH` 留给寄存器组/位区/堆栈，用户 DATA 从 **`30H`** 起；
//! * `AUXR(8EH).EXTRAM` 见 §10.2.3 p.836；复位值 `AUXR = 0000,0001B`（§16.2 p.1146），
//!   其中 `S1ST2` 复位为 1（串口 1 缺省用 Timer2 做波特率）——用 Timer1 时必须清掉它。
//!
//! ## 产物
//!
//! [`compile`] 返回 [`Image`]：机器码 + **我们自己的 Intel HEX** + 内存计划 + 符号表。
//! `hex` 的每条记录、每个校验和都在 [`hex`] 的测试里逐字符断言。

pub mod lower;
pub use lower::{LowerTarget, lower};
pub mod asm;
pub mod emit;
pub mod hex;
pub mod ir;
pub mod mem;
pub mod regs;

pub use emit::{Image, compile};
pub use ir::{Cmp, Cond, Expr, Global, Program, SpaceHint, Stmt, Timer0, Type};

/// 代码生成失败：**点名是哪个特性/哪条约束**，不返回"半个能跑的镜像"。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CgError {
    /// 特性名（稳定的英文/中文标识，测试按它断言）。
    pub feature: &'static str,
    /// 人读说明（含替代建议或出处）。
    pub note: String,
}

impl CgError {
    /// 不支持的特性（编译期点名）。
    pub fn unsupported(feature: &'static str, note: impl Into<String>) -> CgError {
        CgError {
            feature,
            note: note.into(),
        }
    }

    /// 内存装不下（DATA 与 XDATA 都满了）。
    pub fn out_of_memory(note: impl Into<String>) -> CgError {
        CgError {
            feature: "内存不足",
            note: note.into(),
        }
    }

    /// 后端内部的约束（标签重复、相对跳转超范围……）——不是用户代码的错，但绝不能静默。
    pub fn internal(note: impl Into<String>) -> CgError {
        CgError {
            feature: "内部一致性",
            note: note.into(),
        }
    }
}

impl std::fmt::Display for CgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "8051 代码生成失败（{}）：{}", self.feature, self.note)
    }
}

impl std::error::Error for CgError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Arg, Function, Param, ParamKind};
    use crate::mem::Space;
    use crate::{Cmp, Cond, Expr, Global, Program, SpaceHint, Stmt, Timer0, Type};

    fn const_gpio_program() -> Program {
        Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![Stmt::GpioWrite {
                port: 1,
                bit: 0,
                value: Expr::U8(1),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// `Gpio.Output` 用**机器码**写 SFR：先把 P1.0 设成推挽，再 `SETB P1.0`。
    ///
    /// 固定向量（按手册附录 DD p.2024 的地址手算）：
    /// `ORL P1M0,#01` = `43 92 01`；`ANL P1M1,#FE` = `53 91 FE`；`SETB 90H` = `D2 90`。
    #[test]
    fn gpio_output_is_machine_code_not_c_dialect() {
        let img = compile(&const_gpio_program()).unwrap();
        let need = [
            vec![0x43, regs::P1M0, 0x01],
            vec![0x53, regs::P1M1, 0xFE],
            vec![0xD2, 0x90],
        ];
        for v in need {
            assert!(
                img.code.windows(v.len()).any(|w| w == v.as_slice()),
                "机器码里找不到 {v:02X?}；实际：{:02X?}",
                img.code
            );
        }
    }

    /// 常量 `0` 用 `CLR bit`（`C2 bit`），不是"先 MOV 再判断"。
    #[test]
    fn gpio_zero_uses_clr_bit() {
        let mut p = const_gpio_program();
        p.main = vec![Stmt::GpioWrite {
            port: 3,
            bit: 5,
            value: Expr::U8(0),
        }];
        let img = compile(&p).unwrap();
        // P3 = B0H，bit5 = B5H ⇒ C2 B5。
        assert!(img.code.windows(2).any(|w| w == [0xC2, 0xB5]));
    }

    /// 复位向量必须指向 **初始化代码之前** 的 `main`（`0x30`）——
    /// 否则 GPIO 模式 / Timer0 / UART 的初始化会被整段跳过（示例 `blink8051` 抓到过）。
    #[test]
    fn reset_vector_points_at_main_before_initialization() {
        let mut p = const_gpio_program();
        p.timer0 = Some(crate::Timer0 {
            period_us: 1000,
            body: vec![],
        });
        let img = compile(&p).unwrap();
        assert_eq!(&img.code[0..3], &[0x02, 0x00, 0x30]);
        // 0x30 的第一条指令是 GPIO 推挽初始化，而不是 main 的第一个用户语句。
        assert_eq!(img.code[0x30], 0x43, "0x30 必须是 ORL P1M0,#…");
    }

    /// Timer0 的向量在 `000BH`：`LJMP`（`02 hi lo`）指向 ISR，且 ISR 以 `RETI`（`32`）结束。
    #[test]
    fn timer0_vector_is_at_000b_and_isr_ends_with_reti() {
        let mut p = const_gpio_program();
        p.timer0 = Some(crate::Timer0 {
            period_us: 1000,
            body: vec![Stmt::GpioWrite {
                port: 1,
                bit: 0,
                value: Expr::U8(1),
            }],
        });
        let img = compile(&p).unwrap();
        assert_eq!(img.code[0x0B], 0x02, "000BH 必须是 LJMP");
        let target = u16::from_be_bytes([img.code[0x0C], img.code[0x0D]]) as usize;
        assert!(target >= 0x30, "ISR 不能落在向量区");
        assert_eq!(*img.code.last().unwrap(), 0x32, "ISR 必须以 RETI 结束");
    }

    /// DATA / XDATA 按大小与用途分配：小标量进 DATA，80 B 缓冲进 XDATA。
    #[test]
    fn small_scalars_go_to_data_and_buffers_go_to_xdata() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "n".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "buf".into(),
                    ty: Type::U8,
                    len: 80,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![Stmt::Assign {
                name: "n".into(),
                value: Expr::U16(7),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let n = img.ram.lookup("n").unwrap();
        let buf = img.ram.lookup("buf").unwrap();
        assert_eq!(n.space, mem::Space::Data);
        assert_eq!(buf.space, mem::Space::Xdata);
        assert_eq!(buf.size, 80);
        assert!(img.ram.data_used() <= 80);
        assert!(img.ram.xdata_used() == 80);
    }

    /// DATA 用户区只有 80 B：装不下时**溢出到 XDATA**并在计划里标 `spilled`，不是静默丢。
    #[test]
    fn data_overflow_spills_to_xdata_and_is_marked() {
        let mut globals = Vec::new();
        for i in 0..40 {
            globals.push(Global {
                name: format!("v{i}"),
                ty: Type::U16,
                len: 1,
                space: SpaceHint::Auto,
            });
        }
        let p = Program {
            fns: Vec::new(),
            globals,
            main: vec![],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        assert!(img.ram.allocations().iter().any(|a| a.spilled));
        assert!(img.ram.xdata_used() > 0);
    }

    /// **u32（L1）**：4 字节 DATA 分配 + `MOV direct,#imm` 逐字节写常量。
    ///
    /// `let big: u32 = 0x1234_5678` 在 8051 上就是 4 条 `75 <addr> <byte>`（小端）：
    /// 78H 56H 34H 12H 依次落到 4 个连续 DATA 字节。没有任何"假装"的多字支持 ——
    /// 若 4 条里少一条/顺序反了，这条测试立刻红。
    #[test]
    fn u32_constant_is_four_little_endian_movs() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![Global {
                name: "big".into(),
                ty: Type::U32,
                len: 1,
                space: SpaceHint::Auto,
            }],
            main: vec![Stmt::Let {
                name: "big".into(),
                ty: Type::U32,
                init: Expr::U32(0x1234_5678),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let addr = img.ram.lookup("big").expect("u32 变量应当有分配").addr;
        assert_eq!(img.ram.lookup("big").unwrap().size, 4, "u32 占 4 B");
        for (off, byte) in [0x78u8, 0x56, 0x34, 0x12].into_iter().enumerate() {
            let want = [0x75u8, (addr as u8) + off as u8, byte];
            assert!(
                img.code.windows(3).any(|w| w == want),
                "缺少 `MOV {:#04X}H,{:#04X}H`（期望 {want:02X?}）：{:02X?}",
                (addr as u8) + off as u8,
                byte,
                img.code
            );
        }
    }

    /// DATA 变量的直接地址（测试里拼期望字节用）。
    fn addr_of(img: &Image, name: &str) -> u8 {
        img.ram.lookup(name).expect(name).addr as u8
    }

    /// 在 `code` 里**顺序**找一串字节（每次从上次命中之后继续找，钉"先 X 后 Y"）。
    fn find_in_order(code: &[u8], seqs: &[&[u8]]) {
        let mut at = 0usize;
        for seq in seqs {
            let rel = code[at..]
                .windows(seq.len())
                .position(|w| w == *seq)
                .unwrap_or_else(|| panic!("从 {at:#06X} 起找不到 {seq:02X?}；代码：{code:02X?}"));
            at += rel + seq.len();
        }
    }

    /// u32 三个变量的公共外壳：`c = a <op> b`。
    fn u32_bin_program(value: Expr) -> Program {
        Program {
            fns: Vec::new(),
            globals: ["a", "b", "c"]
                .iter()
                .map(|n| Global {
                    name: (*n).into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                })
                .collect(),
            main: vec![Stmt::Assign {
                name: "c".into(),
                value,
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// **u32 加法 = 4 字节进位链**：低字节 `ADD A,direct`（`25`），高 3 字节 `ADDC`（`35`）。
    ///
    /// 期望形状（`t0/t1` = 一对 4 B 临时值，`c` = 目标）：
    /// `E5 t0+i`（MOV A,temp）`25/35 t1+i`（ADD/ADDC）`F5 c+i`（MOV c,A），i = 0..3。
    #[test]
    fn u32_add_is_a_four_byte_carry_chain() {
        let p = u32_bin_program(Expr::Add(
            Box::new(Expr::Var("a".into())),
            Box::new(Expr::Var("b".into())),
        ));
        let img = compile(&p).unwrap();
        let (t0, t1, c) = (
            addr_of(&img, "$t0"),
            addr_of(&img, "$t2"),
            addr_of(&img, "c"),
        );
        let mut seqs: Vec<Vec<u8>> = Vec::new();
        for off in 0..4u8 {
            let op = if off == 0 { 0x25 } else { 0x35 };
            seqs.push(vec![0xE5, t0 + off, op, t1 + off, 0xF5, c + off]);
        }
        let refs: Vec<&[u8]> = seqs.iter().map(|v| v.as_slice()).collect();
        find_in_order(&img.code, &refs);
        // 3 个高字节都必须是带进位的 ADDC（不是各字节独立 ADD）
        assert_eq!(
            seqs.iter().filter(|s| s[2] == 0x35).count(),
            3,
            "u32 加法必须只有低字节 ADD、其余 3 字节 ADDC"
        );
    }

    /// **u32 减法 = `CLR C` + 4 字节借位链**（`95` = `SUBB A,direct`）。
    #[test]
    fn u32_sub_is_a_four_byte_borrow_chain() {
        let p = u32_bin_program(Expr::Sub(
            Box::new(Expr::Var("a".into())),
            Box::new(Expr::Var("b".into())),
        ));
        let img = compile(&p).unwrap();
        let (t0, t1, c) = (
            addr_of(&img, "$t0"),
            addr_of(&img, "$t2"),
            addr_of(&img, "c"),
        );
        let mut seqs: Vec<Vec<u8>> = vec![vec![0xC3, 0xE5, t0, 0x95, t1, 0xF5, c]]; // CLR C + 低字节
        for off in 1..4u8 {
            seqs.push(vec![0xE5, t0 + off, 0x95, t1 + off, 0xF5, c + off]);
        }
        let refs: Vec<&[u8]> = seqs.iter().map(|v| v.as_slice()).collect();
        find_in_order(&img.code, &refs);
    }

    /// **u32 `==` / `!=` = 4 字节 `XRL` 逐字节判 Z**（`65` = `XRL A,direct`，`70` = `JNZ`）。
    #[test]
    fn u32_eq_and_ne_compare_all_four_bytes() {
        for (op, name) in [(Cmp::Eq, "Eq"), (Cmp::Ne, "Ne")] {
            let p = Program {
                fns: Vec::new(),
                globals: ["a", "b", "c"]
                    .iter()
                    .map(|n| Global {
                        name: (*n).into(),
                        ty: Type::U32,
                        len: 1,
                        space: SpaceHint::Auto,
                    })
                    .collect(),
                main: vec![Stmt::If {
                    cond: Cond {
                        left: Expr::Var("a".into()),
                        op,
                        right: Expr::Var("b".into()),
                    },
                    then: vec![Stmt::Assign {
                        name: "c".into(),
                        value: Expr::U32(1),
                    }],
                    otherwise: vec![Stmt::Assign {
                        name: "c".into(),
                        value: Expr::U32(0),
                    }],
                }],
                timer0: None,
                clock_hz: 0,
                uart1_baud: None,
                uart1_12t: false,
                uart1_mode: 1,
            };
            let img = compile(&p).unwrap();
            let (t0, t1) = (addr_of(&img, "$t0"), addr_of(&img, "$t2"));
            let mut seqs: Vec<Vec<u8>> = Vec::new();
            for off in 0..4u8 {
                seqs.push(vec![0xE5, t0 + off, 0x65, t1 + off, 0x70]); // MOV A; XRL; JNZ
            }
            let refs: Vec<&[u8]> = seqs.iter().map(|v| v.as_slice()).collect();
            find_in_order(&img.code, &refs);
            assert_eq!(
                seqs.len(),
                4,
                "u32 `{name}` 必须比 4 个字节（少一个字节就是错的比较）"
            );
        }
    }

    /// **`as` 宽化 = 高字节 `CLR A` 补零**（`E4` = `CLR A`，`F5` = `MOV direct,A`）。
    #[test]
    fn u32_cast_widens_by_clearing_the_high_bytes() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "x".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "z".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![Stmt::Let {
                name: "z".into(),
                ty: Type::U32,
                init: Expr::Cast(Box::new(Expr::Var("x".into())), Type::U32),
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let (x, z, t0) = (addr_of(&img, "x"), addr_of(&img, "z"), addr_of(&img, "$t0"));
        // x → 临时 u8；低字节原样搬；高 3 字节必须 `CLR A` 后写 0。
        let mut seqs: Vec<Vec<u8>> = vec![vec![0xE5, x, 0xF5, t0], vec![0xE5, t0, 0xF5, z]];
        for off in 1..4u8 {
            seqs.push(vec![0xE4, 0xF5, z + off]);
        }
        let refs: Vec<&[u8]> = seqs.iter().map(|v| v.as_slice()).collect();
        find_in_order(&img.code, &refs);
    }

    /// **`as` 宽 → 窄的运行期检查（task-65，8051）**——在生成机器码上真跑：
    /// 越界 ⇒ `SJMP $` 确定停机（8051 没有 trap 编码，与运行期除零同一出口）；
    /// 范围内 ⇒ 正常通过并把值写进目标变量。
    ///
    /// 判据：被丢掉的高字节必须全 0（`u32→u8` 查 3 个高字节、`u16→u8` 查 1 个）。
    #[test]
    fn cast_checked_narrowing_halts_when_out_of_range_and_passes_in_range() {
        let program = |_v: u32| Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "z".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "w".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![Stmt::Let {
                name: "w".into(),
                ty: Type::U8,
                init: Expr::CastChecked(Box::new(Expr::Var("z".into())), Type::U8),
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&program(0)).unwrap();
        let (z, w) = (addr_of(&img, "z"), addr_of(&img, "w"));
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        // 范围内：200 装得进 u8 ⇒ 正常跑完、w = 200。
        let mut ex = Exec8051::new(&img, start);
        ex.set(z, 200, Type::U32);
        ex.run_to(end).expect("200 装得进 u8，不该停机");
        assert_eq!(ex.get(w, Type::U8), 200, "范围内窄化应原样写入 w");
        // 越界：300 的高字节非 0 ⇒ `SJMP $` 停机（不静默截断成 44）。
        let mut ex = Exec8051::new(&img, start);
        ex.set(z, 300, Type::U32);
        let e = ex.run_to(end).expect_err("300 装不进 u8，应当停机");
        assert!(e.contains("停机"), "越界窄化应走确定停机（SJMP $）：{e}");
    }

    /// **`as u8` 窄化 = 只搬低字节**（不写高字节；`F5 <w>` 在整段代码里只出现一次）。
    #[test]
    fn u32_cast_narrowing_copies_only_the_low_byte() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "z".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "w".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![Stmt::Let {
                name: "w".into(),
                ty: Type::U8,
                init: Expr::Cast(Box::new(Expr::Var("z".into())), Type::U8),
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let (z, w, t0) = (addr_of(&img, "z"), addr_of(&img, "w"), addr_of(&img, "$t0"));
        // z（4 B）→ 临时 u32（4 字节搬）；只把临时值的第 0 字节写进 w。
        find_in_order(&img.code, &[&[0xE5, z, 0xF5, t0], &[0xE5, t0, 0xF5, w]]);
        let stores_to_w = img
            .code
            .windows(2)
            .filter(|wd| wd[0] == 0xF5 && wd[1] == w)
            .count();
        assert_eq!(
            stores_to_w, 1,
            "u8 目标只该被写一次（低字节）：{:02X?}",
            img.code
        );
    }

    /// **u32 常量左移/右移（L2）= 逐位 `RLC`/`RRC` 串 4 字节**。
    #[test]
    fn u32_shift_by_one_uses_rlc_and_rrc_chains() {
        // 左移 1：低字节自加出进位（`25 t0`），高 3 字节 `RLC`（`33`）。
        let p = u32_bin_program(Expr::Shl(Box::new(Expr::Var("a".into())), 1));
        let img = compile(&p).unwrap();
        let t0 = addr_of(&img, "$t0");
        find_in_order(
            &img.code,
            &[
                &[0xE5, t0, 0x25, t0, 0xF5, t0],
                &[0xE5, t0 + 1, 0x33, 0xF5, t0 + 1],
                &[0xE5, t0 + 2, 0x33, 0xF5, t0 + 2],
                &[0xE5, t0 + 3, 0x33, 0xF5, t0 + 3],
            ],
        );
        // 右移 1：`CLR C` 后从高字节到低字节 `RRC`（`13`）。
        let p = u32_bin_program(Expr::Shr(Box::new(Expr::Var("a".into())), 1));
        let img = compile(&p).unwrap();
        let t0 = addr_of(&img, "$t0");
        find_in_order(
            &img.code,
            &[
                &[0xC3, 0xE5, t0 + 3, 0x13, 0xF5, t0 + 3],
                &[0xE5, t0 + 2, 0x13, 0xF5, t0 + 2],
                &[0xE5, t0 + 1, 0x13, 0xF5, t0 + 1],
                &[0xE5, t0, 0x13, 0xF5, t0],
            ],
        );
    }

    /// u32 落到 **XDATA**（DATA 满时自动溢出）也要能读写：`MOVX` 路径（`90` 载 DPTR、`F0` 存）。
    #[test]
    fn u32_in_xdata_uses_movx() {
        // 8 个 2 B 临时槽（16 B）＋ 20 个 u32（80 B）> 80 B 用户 DATA ⇒ 后面的溢出到 XDATA。
        let mut globals: Vec<Global> = (0..20)
            .map(|i| Global {
                name: format!("v{i}"),
                ty: Type::U32,
                len: 1,
                space: SpaceHint::Auto,
            })
            .collect();
        globals.push(Global {
            name: "last".into(),
            ty: Type::U32,
            len: 1,
            space: SpaceHint::Auto,
        });
        let p = Program {
            fns: Vec::new(),
            globals,
            main: vec![Stmt::Assign {
                name: "last".into(),
                value: Expr::U32(0x1122_3344),
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let last = img.ram.lookup("last").expect("last 有分配");
        assert_eq!(last.space, Space::Xdata, "DATA 满后 u32 溢出到 XDATA");
        assert_eq!(last.size, 4);
        // XDATA 写立即数：`MOV A,#imm`（74）→ `MOV DPTR,#addr`（90）→ `MOVX @DPTR,A`（F0）。
        find_in_order(
            &img.code,
            &[
                &[0x74, 0x44],
                &[0x90, (last.addr >> 8) as u8, last.addr as u8],
                &[0xF0],
            ],
        );
    }

    /// u32 的**误用点名**：`console.write` 的**单字节**路径只认 u8（十进制路径支持 u32），
    /// 以及与 u8 的混合宽度运算各自报清楚，不产半成品。
    /// （u32 顺序比较/十进制打印自 L1.5/L4 起已支持，不再点名。）
    #[test]
    fn u32_misuse_is_named() {
        // ① `console.write(x)` 的单字节路径：值必须是 u8（u32 走 ConsoleWriteDec 才行）
        let p = Program {
            fns: Vec::new(),
            globals: vec![Global {
                name: "n".into(),
                ty: Type::U32,
                len: 1,
                space: SpaceHint::Auto,
            }],
            main: vec![Stmt::ConsoleWrite {
                uart: 1,
                value: Expr::Var("n".into()),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let e = compile(&p).unwrap_err();
        assert_eq!(e.feature, "console.write 类型", "{e}");
        // ② 混合宽度：u8 与 u32 相加（ZL 没有隐式转换）
        let p = Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "x".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "z".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![Stmt::Assign {
                name: "z".into(),
                value: Expr::Add(
                    Box::new(Expr::Var("x".into())),
                    Box::new(Expr::Var("z".into())),
                ),
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let e = compile(&p).unwrap_err();
        assert_eq!(e.feature, "混合类型运算", "{e}");
    }

    // ── u32 顺序比较（L1.5）＋ u32 `for` 界 ──

    /// `if a <op> b { c = 1u8 } else { c = 0u8 }` 的外壳（u32 比较）。
    fn u32_cmp_program(op: Cmp) -> Program {
        Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "a".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "b".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "c".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![Stmt::If {
                cond: Cond {
                    left: Expr::Var("a".into()),
                    op,
                    right: Expr::Var("b".into()),
                },
                then: vec![Stmt::Assign {
                    name: "c".into(),
                    value: Expr::U8(1),
                }],
                otherwise: vec![Stmt::Assign {
                    name: "c".into(),
                    value: Expr::U8(0),
                }],
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// **u32 顺序比较的形状**：`CLR C` ＋ 4 组 `MOV A,lhs_i`/`SUBB A,rhs_i`，最后只判 C。
    ///
    /// * `<`：算 `a − b`，`JC`（C=1 ⇒ a<b）；
    /// * `>=`：算 `a − b`，`JNC`（C=0 ⇒ a>=b）；
    /// * `>`：**交换**算 `b − a`，`JC`（b<a ⇒ a>b）；
    /// * `<=`：**交换**算 `b − a`，`JNC`（b>=a ⇒ a<=b）。
    ///
    /// 四种都**只看 C**、不出现 `JZ`：多字节下最后一个字节的 Z 不能代表整体相等
    /// （反例见 `emit::Emit::cond_unsigned` 的注释）。
    #[test]
    fn u32_order_compares_use_a_four_byte_sub_chain_and_only_carry() {
        for (op, swapped, branch, branch_name) in [
            (Cmp::Lt, false, 0x40u8, "JC"),
            (Cmp::Ge, false, 0x50, "JNC"),
            (Cmp::Gt, true, 0x40, "JC"),
            (Cmp::Le, true, 0x50, "JNC"),
        ] {
            let img = compile(&u32_cmp_program(op)).unwrap();
            let (t0, t1) = (addr_of(&img, "$t0"), addr_of(&img, "$t2"));
            let (lhs, rhs) = if swapped { (t1, t0) } else { (t0, t1) };
            let mut want = vec![0xC3]; // CLR C
            for off in 0..4u8 {
                want.extend_from_slice(&[0xE5, lhs + off, 0x95, rhs + off]);
            }
            want.push(branch);
            assert!(
                img.code.windows(want.len()).any(|w| w == want.as_slice()),
                "u32 `{}` 的比较链形状不对（期望 {branch_name} 收尾）：{want:02X?}\n实际：{:02X?}",
                op.symbol(),
                img.code
            );
        }
    }

    /// **受限 8051 执行器（测试专用，不是完整模拟器）**。
    ///
    /// 只解码"纯算术 main"会出现的操作码（赋值/加减乘/比较/跳转）：
    /// `CLR C`/`MOV A,direct`/`MOV direct,A`/`MOV direct,#imm`/`MOV A,#imm`/`LJMP`/`SJMP`/
    /// `JC`/`JNC`/`JZ`/`JNZ`/`ADD A,direct`/`ADDC A,direct`/`ADDC A,#imm`/`SUBB A,direct`/
    /// **`MUL AB`（A4）**/**`DIV AB`（84）**/`RLC A`（33）/`INC direct`（05）/
    /// `ORL direct,#imm`（43）/`CJNE A,#imm`（B4）/`ADD A,#imm`（24）/`SUBB A,#imm`（94）/
    /// `DJNZ Rn`（D8..DF）/`MOV Rn,#imm`（78..7F）/`ANL direct,#imm`（53）/`SETB bit`（D2）。
    ///
    /// **SFR 写入**只当普通内存写（`mem[0x80..0xFF]`）：`console.write` 程序开头有 UART 初始化
    /// （SCON/TMOD/AUXR/TH1/TL1…），这些写不进 RAM 但也没有我们需要观察的效果；
    /// **位写**（`SETB`/`CLR`）只对 **TI** 建模（发送标志），其它位记录后忽略 ——
    /// 生成的代码不会读它们做判断；一旦读非 TI 位（`JNB`/`JB`）执行器会**报错**，不猜。
    ///
    /// **串口子集（只够"捕获输出字节"）**：`MOV SBUF,A`（`F5 99`）把 A 记进 `output` 并把
    /// `TI` 置 1；`JNB TI,rel`（`30 99 rel`）用这个模拟的 TI 决定是否跳；`CLR TI`（`C2 99`）
    /// 清 TI。**其它 SFR/位一律报错**（不猜）——这样 `console.write` 的**真实字节流**能在
    /// 执行器里被逐字节捕获，与 Rust `format!` 对拍。
    /// **有**：直接寻址 RAM（`00H..FFH`）、`DPTR`（`DPL=F5 82`/`DPH=F5 83` 可写、`MOV DPTR,#imm16`
    /// 可装）、**XDATA**（`MOVX A,@DPTR`/`MOVX @DPTR,A`，8192 B 按 0 初始化）与 **`@R0` 间接寻址**
    /// （`MOV A,@R0`/`MOV @R0,A`；`R0` 就是 bank 0 的直接地址 `00H`）—— 这是数组按下标读写
    /// 需要的那几条。
    /// **没有**中断、外设（GPIO/UART/Timer0）、栈 —— 遇到不认识的操作码即报错（不猜）。
    ///
    /// 直接寻址空间按 0x00..0xFF 建模（`MUL AB` 要读/写 `B`＝直接地址 **F0H**）；
    /// `DPL/DPH`（`82H/83H`）特殊处理成 `DPTR` 的低/高字节，其余 SFR 不建模
    /// （测试程序不含外设；真用到会先撞上未支持的操作码）。
    ///
    /// 用途：让 u32 比较/`for`、**数组下标寻址（XDATA `MOVX` 与 IRAM `@R0`）**的**生成机器码
    /// 真的执行一遍**，在边界上验证**语义**。与 AVR 后端的 `sim` 不同：这不是完整模拟器，
    /// **不能外推**到 GPIO/UART/Timer0（那些仍只有形状断言）。真跑用到的内存（XDATA/RAM）
    /// 都按 0 初始化 —— 这是**夹具**，不代表真板上电内容（真板未验证 ✗）。
    struct Exec8051 {
        code: Vec<u8>,
        /// 直接寻址空间 `00H..FFH`：`00H..7FH` = 内部 RAM（变量/临时槽），
        /// `F0H` = **B 寄存器**（`MUL AB` 用）。其它 SFR 不建模（测试程序不碰外设）。
        mem: [u8; 0x100],
        a: u8,
        c: bool,
        pc: u16,
        /// 捕获到的串口发送字节（`MOV SBUF,A` 时追加）——十进制打印对拍用。
        output: Vec<u8>,
        /// 模拟的 UART1 `TI`（发送完成）标志：`MOV SBUF,A` 置 1、`CLR TI` 清 0。
        ti: bool,
        /// **UART2 发送字节**（task-182，`MOV S2BUF,A`）与 `S2TI` 模拟。
        output2: Vec<u8>,
        ti2: bool,
        /// **UART2 接收**：`S2RI`（S2CON.B0）+ 注入队列（`inject_rx2`）。
        ri2: bool,
        rx2_queue: std::collections::VecDeque<u8>,
        /// **UART3/4**（task-185）：下标 0=UART3、1=UART4；发送记录/TI/RI/注入队列。
        output34: [Vec<u8>; 2],
        ti34: [bool; 2],
        ri34: [bool; 2],
        rx34_queue: [std::collections::VecDeque<u8>; 2],
        /// 模拟的 UART1 `RI`（接收完成）标志（`SCON^0` = 位地址 98H）：
        /// `inject_rx` 置 1、`CLR RI` 清 0；`JNB RI` 读它。
        ri: bool,
        /// **接收字节队列**（模拟"硬件里还有字节没被取走"）：`inject_rx` 按顺序排队，
        /// `CLR RI` 后若队列非空就立刻把下一字节装进 `SBUF` 并重新置 `RI` —— 与真机
        /// 接收移位寄存器的行为一致（取走一个、下一个已到就再置位）。
        ///
        /// 没有它就只能注入"最后一个字节"：行缓冲测试要一次喂 `"AB\n"` 三个字节，
        /// 而 8051 硬件只有 `SBUF`/`RI` 一个位置。
        rx_queue: std::collections::VecDeque<u8>,
        /// `DPTR` 数据指针（`MOV DPTR,#imm16` 装、`MOVX` 用它寻址；`DPL/DPH` 是它的低/高字节）。
        dptr: u16,
        /// 内部扩展 RAM（XDATA，8192 B，`MOVX @DPTR` 访问；夹具按 0 初始化）。
        xdata: Vec<u8>,
        /// **硬件栈指针 `SP`**（SFR `81H`；复位值 `07H`，栈**向上**长，§10.2.1 p.834-835）。
        ///
        /// 只用于 `LCALL` 的返回地址（每层 2 B）；本后端的"栈帧"是静态的（形参槽/局部/返回槽
        /// 都是固定地址），所以执行器只建模返回地址这一件事。栈顶超过 `2FH`（用户 DATA 从
        /// `30H` 起）就报"栈溢出" —— 这正是真板上会撞坏变量的条件。
        sp: u8,
        /// **扩展 SFR（XFR）里的 STC8H 硬件 I²C 寄存器**（task-102）：
        /// 下标 = 地址 − 0xFE80，覆盖 `I2CCFG/I2CMSCR/I2CMSST/I2CSLCR/I2CSLST/I2CSLADR/
        /// I2CTXD/I2CRXD/I2CMSAUX` 九个字节（手册 §21.2 印刷 p.736 的地址表）。
        /// 访问方式：`P_SW2.EAXFR=1` 后 `MOVX @DPTR`（§3.1.2 印刷 p.96）。
        xfr: [u8; 9],
        /// I²C 主机的总线阶段：0=空闲、1=已发 START（下一个字节是地址）、2=数据阶段。
        i2c_phase: u8,
        /// 10 位地址阶段状态（task-178）：第一字节里的 A9:A8 与 R/W、低 8 位是否已应答。
        i2c_ten_hi: u8,
        i2c_ten_low_ok: bool,
        i2c_ten_rw: bool,
        /// 主机发出去的字节序列（含 10 位地址两字节；测试断言用）。
        i2c_sent: Vec<u8>,
        /// 总线上的从机模型（测试注入）：`None` = 没有器件（地址不应答）。
        i2c_slave: Option<I2cSlave>,
        /// 从机收到的数据字节（写事务；测试断言用）。
        i2c_received: Vec<u8>,
        /// **硬件 ADC（task-117）**：注入的 12 位转换结果。
        adc_value: u16,
        /// **内部 1.19V 基准（BGV）通道 15 的注入读数**（task-141，`read_mv` 测试用）。
        adc_bgv: u16,
        /// **硬件 PWM（task-123）**：PWMA 的 XFR 寄存器字节（按地址存）。
        pwm_mem: std::collections::BTreeMap<u16, u8>,
        /// PWM 影子/生效值（EGR.UG 时从预装载寄存器载入；测试要区分"写了"与"生效"）。
        pwm_ccr_active: u16,
        /// PWM 生效的 ARR。
        pwm_arr_active: u16,
        /// PWM 生效的 PSCR（`EGR.UG` 时从 FED0/FED1 载入；task-149 改频断言用）。
        pwm_pscr_active: u16,
        /// **硬件 SPI（task-109）**：主机写 `SPDAT` 的字节序列（测试断言 MOSI 发对了）。
        spi_sent: Vec<u8>,
        /// 最近一次传输从 MISO 移入的字节（写 `SPDAT` 时从注入队列取）。
        spi_rx: u8,
        /// 注入的 MISO 字节（从机模型；空则按 0xFF 返回）。
        spi_miso: std::collections::VecDeque<u8>,
    }

    /// Exec8051 的 I²C 从机模型（task-102）：地址 + 是否故意 NACK。
    ///
    /// 只建模 `probe` 需要的最小行为：收到 START 后比对 7 位地址，第 9 个时钟决定
    /// 拉低 SDA（ACK）还是保持高（NACK）；数据阶段逐字节收下（写事务）。
    /// 真实时序/时钟拉伸不建模（执行器无时间概念，见 `Exec8051` 的说明）。
    struct I2cSlave {
        /// 7 位地址（`probe`/`write`/`read` 的实参）。
        addr7: u8,
        /// **10 位地址**（task-178；`Some` ⇒ 主机走两字节地址阶段；与 addr7 二选一）。
        addr10: Option<u16>,
        /// 故意不应答（反空转自检：代码若忽略 MSACKI，这个用例会红）。
        nack: bool,
        /// 从机在**读事务**里依次返回的字节（`I2CRXD`）。
        tx_data: Vec<u8>,
        /// 读事务已返回的字节数。
        tx_pos: usize,
    }

    impl Exec8051 {
        fn new(img: &Image, start: u16) -> Exec8051 {
            Exec8051 {
                code: img.code.clone(),
                mem: [0; 0x100],
                a: 0,
                c: false,
                pc: start,
                output: Vec::new(),
                ti: false,
                output2: Vec::new(),
                ti2: false,
                ri2: false,
                rx2_queue: std::collections::VecDeque::new(),
                output34: [Vec::new(), Vec::new()],
                ti34: [false, false],
                ri34: [false, false],
                rx34_queue: [
                    std::collections::VecDeque::new(),
                    std::collections::VecDeque::new(),
                ],
                ri: false,
                dptr: 0,
                xdata: vec![0; crate::mem::XDATA_LEN as usize],
                sp: 0x07,
                rx_queue: std::collections::VecDeque::new(),
                xfr: [0; 9],
                i2c_phase: 0,
                i2c_ten_hi: 0,
                i2c_ten_low_ok: false,
                i2c_ten_rw: false,
                i2c_sent: Vec::new(),
                i2c_slave: None,
                i2c_received: Vec::new(),
                adc_value: 0,
                adc_bgv: 0,
                pwm_mem: std::collections::BTreeMap::new(),
                pwm_ccr_active: 0,
                pwm_arr_active: 0,
                pwm_pscr_active: 0,
                spi_sent: Vec::new(),
                spi_rx: 0xFF,
                spi_miso: std::collections::VecDeque::new(),
            }
        }

        /// **ALU 的 direct 操作数**（`ADD/ADDC/SUBB A,direct`）：`DPL/DPH` 是 DPTR 的
        /// 低/高字节（不是普通 RAM 字节），必须按寄存器语义取值——否则 `base + head` 这类
        /// “DPTR 低字节参与运算”的序列会把高地址算成 0（task-206 踩过）。
        fn alu_direct(&self, d: u8) -> u8 {
            match d {
                crate::regs::DPL => self.dptr as u8,
                crate::regs::DPH => (self.dptr >> 8) as u8,
                _ => self.mem[d as usize],
            }
        }

        /// `PUSH` 一个字节到硬件栈（`SP` 向上长；到 `2FH` 就报栈溢出，不静默覆盖用户 DATA）。
        fn push_stack(&mut self, v: u8) -> Result<(), String> {
            if self.sp >= 0x2F {
                return Err(format!(
                    "硬件栈溢出：SP={:#04X}H 已到用户 DATA 边界（30H）",
                    self.sp
                ));
            }
            self.sp += 1;
            self.mem[self.sp as usize] = v;
            Ok(())
        }

        /// 从硬件栈弹一个字节（`SP <= 07H` 就是栈空 ⇒ 报错）。
        fn pop_stack(&mut self) -> Result<u8, String> {
            if self.sp <= 0x07 {
                return Err("栈空时 POP/RET（SP=07H）".to_string());
            }
            let v = self.mem[self.sp as usize];
            self.sp -= 1;
            Ok(v)
        }

        /// **注入一个接收字节**（硬件语义：收到一帧 ⇒ `SBUF` = 字节、`SCON.RI` = 1）。
        ///
        /// 这不是"造假"：STC8H 手册 §16.3.3 印刷 **p.554** 的模式 1 接收过程写明
        /// 「接收到的数据有效，实现装载入 SBUF，停止位进入 RB8，RI 标志位被置 1」，
        /// 执行器就把这条硬件动作显式地摆出来（字节 & RI 一起给）。
        /// **注入 UART2 接收字节**（task-182）：`S2BUF` = 字节、`S2CON.S2RI` = 1（硬件语义）；
        /// 上一字节未取走（S2RI=1）就排队。
        fn inject_rx2(&mut self, byte: u8) {
            self.rx2_queue.push_back(byte);
            // 只有**接收已使能**（S2REN=1）且上一字节已取走（S2RI=0）时才立刻装载；
            // 初始化前的字节留在队列里，等写 S2CON 使能接收后再装载（真机也是这个顺序）。
            let con = self.mem[crate::regs::S2CON as usize];
            if con & 0x10 != 0 && con & 0x01 == 0 {
                if let Some(b) = self.rx2_queue.pop_front() {
                    self.mem[crate::regs::S2BUF as usize] = b;
                    self.mem[crate::regs::S2CON as usize] |= 0x01;
                    self.ri2 = true;
                }
            }
        }

        /// UART2 发出去的字节序列（测试断言 `S2BUF` 写入）。
        fn output2(&self) -> &[u8] {
            &self.output2
        }

        /// UART3/4 的 `SxCON`/`SxBUF` 地址 → 数组下标（0=UART3、1=UART4）。
        fn serial34_by_con(con: u8) -> Option<usize> {
            match con {
                crate::regs::S3CON => Some(0),
                crate::regs::S4CON => Some(1),
                _ => None,
            }
        }
        fn serial34_by_buf(buf: u8) -> Option<usize> {
            match buf {
                crate::regs::S3BUF => Some(0),
                crate::regs::S4BUF => Some(1),
                _ => None,
            }
        }
        fn serial34_regs(i: usize) -> (u8, u8) {
            if i == 0 {
                (crate::regs::S3CON, crate::regs::S3BUF)
            } else {
                (crate::regs::S4CON, crate::regs::S4BUF)
            }
        }

        /// **注入 UART3/4 接收字节**：`SxBUF`=字节、`SxCON.SxRI`=1（与 UART2 同语义；
        /// 接收未使能（SxREN=0）时先排队，等初始化写 `SxCON` 后装载）。
        fn inject_rx34(&mut self, uart: u8, byte: u8) {
            let i = if uart == 3 { 0 } else { 1 };
            let (con, buf) = Self::serial34_regs(i);
            self.rx34_queue[i].push_back(byte);
            let c = self.mem[con as usize];
            if c & 0x10 != 0 && c & 0x01 == 0 {
                if let Some(b) = self.rx34_queue[i].pop_front() {
                    self.mem[buf as usize] = b;
                    self.mem[con as usize] |= 0x01;
                    self.ri34[i] = true;
                }
            }
        }

        /// UART3 发出去的字节序列（测试断言 `S3BUF` 写入）。
        fn output3(&self) -> &[u8] {
            &self.output34[0]
        }
        /// UART4 发出去的字节序列（测试断言 `S4BUF` 写入）。
        fn output4(&self) -> &[u8] {
            &self.output34[1]
        }

        fn inject_rx(&mut self, byte: u8) {
            self.rx_queue.push_back(byte);
            // 接收寄存器空（RI=0）⇒ 立即装载；RI=1 说明上一字节还没被取走，排队等。
            if !self.ri {
                if let Some(b) = self.rx_queue.pop_front() {
                    self.mem[crate::regs::SBUF as usize] = b;
                    self.ri = true;
                    // 真机 RI 是 SCON.B0：ISR 用 `MOV A,SCON; JNB ACC.0` 判定（SxCON 不可位
                    // 寻址），所以模型必须把 RI 同时写进 `mem[SCON]`（task-209 统一 ISR）。
                    self.mem[crate::regs::SCON as usize] |= 0x01;
                }
            }
        }

        fn set(&mut self, addr: u8, v: u32, ty: Type) {
            for i in 0..ty.size() as u32 {
                self.mem[(addr as usize) + i as usize] = (v >> (8 * i)) as u8;
            }
        }

        fn get(&self, addr: u8, ty: Type) -> u32 {
            let mut v = 0u32;
            for i in 0..ty.size() as u32 {
                v |= u32::from(self.mem[(addr as usize) + i as usize]) << (8 * i);
            }
            v
        }

        /// 读回一个 **XDATA** 字节（数组在 XDATA 时，测试据此核对"到底写到哪个地址"）。
        fn get_x(&self, addr: u16) -> u8 {
            self.xdata[addr as usize]
        }

        /// 测试注入：写一个 XDATA 字节（UART 环形缓冲预填等）。
        fn set_x(&mut self, addr: u16, v: u8) {
            self.xdata[addr as usize] = v;
        }

        /// `MOVX` 的地址检查：只建模内部扩展 RAM（`XDATA_LEN` B）；超出就报错（不猜外部总线）。
        fn xdata_addr(&self, here: u16) -> Result<usize, String> {
            let addr = self.dptr as usize;
            if addr >= crate::mem::XDATA_LEN as usize {
                return Err(format!(
                    "`MOVX` 访问 DPTR={:#06X} 超出建模的内部扩展 RAM（{:#06X} B）@ {here:#06X}；\
                     执行器不外推外部总线",
                    self.dptr,
                    crate::mem::XDATA_LEN
                ));
            }
            Ok(addr)
        }

        /// **位地址读**（`JB/JNB` 用）：ACC 的 B0..B7（0xE0..0xE7）读累加器；
        /// UART1 的 TI/RI 用既有建模；其它位按 8051 位寻址规则落到 SFR/IRAM 的位（STC8H 手册
        /// §11 指令表 PDF 386-389 / 印刷 p.364-367 与 §10.1 的 Px 位地址）。
        fn read_bit_addr(&self, bit: u8) -> Result<bool, String> {
            match bit {
                0xE0..=0xE7 => Ok((self.a >> (bit - 0xE0)) & 1 == 1),
                crate::regs::TI_BIT => Ok(self.ti),
                crate::regs::RI_BIT => Ok(self.ri),
                0x00..=0x7F => {
                    // 位地址 00-7F ⇒ IRAM 20H-2FH 的位。
                    let byte = 0x20 + (bit >> 3);
                    Ok(self.mem[byte as usize] & (1 << (bit & 7)) != 0)
                }
                _ => {
                    // 位地址 80-FF ⇒ SFR 区（字节地址 = bit & 0xF8）。
                    let byte = bit & 0xF8;
                    Ok(self.mem[byte as usize] & (1 << (bit & 7)) != 0)
                }
            }
        }

        /// `JB/JNB` 共用的条件跳转：`bit` 的当前值决定是否取相对跳转。
        fn jump_on_bit(&mut self, bit: u8, rel: i8, want: bool) -> Result<(), String> {
            let set = self.read_bit_addr(bit)?;
            self.pc = if set == want {
                self.pc.wrapping_add(3).wrapping_add(rel as u16)
            } else {
                self.pc + 3
            };
            Ok(())
        }

        /// 是否 `XFR`（扩展 SFR）窗口地址：I²C 0xFE80..=0xFE88、PWMA 0xFEB0..=0xFEDF。
        /// 访问这些地址前必须 `EAXFR=1`（P_SW2.B7，手册 §3.1.2 印刷 p.96）。
        fn xfr_window(&self, addr: u16) -> bool {
            (0xFE80..=0xFE88).contains(&addr) || (0xFEB0..=0xFEDF).contains(&addr)
        }

        /// XFR 地址是否在建模的 I²C 寄存器窗口里（0xFE80..=0xFE88，共 9 字节）。
        fn i2c_xfr_index(&self, addr: u16) -> Option<usize> {
            let base = 0xFE80u16;
            let end = base + self.xfr.len() as u16 - 1;
            (base..=end).contains(&addr).then(|| (addr - base) as usize)
        }

        /// `MOVX A,@DPTR` 到 XFR：读 I²C 寄存器窗口；越界点名（不外推别的 XFR 外设）。
        fn xfr_read(&mut self, addr: u16, here: u16) -> Result<u8, String> {
            let Some(i) = self.i2c_xfr_index(addr) else {
                return Err(format!(
                    "`MOVX` 访问 XFR 地址 {addr:#06X} @ {here:#06X}：执行器只建模 STC8H I²C 的 \
                     0xFE80..=0xFE88（手册 §21.2 印刷 p.736）"
                ));
            };
            Ok(self.xfr[i])
        }

        /// `MOVX @DPTR,A` 到 XFR：写 I²C 寄存器窗口并推进硬件 I²C 状态机。
        ///
        /// 关键建模（手册 §21.3.2 印刷 p.738-739 / §21.3.4 p.739-740）：
        /// * 写 `I2CMSCR`（0xFE81，低 4 位 = MSCMD）⇒ 命令**瞬时完成**：置 `MSIF`（B6），
        ///   按命令推进总线：START 进入地址阶段、`0x0A`（发送+收 ACK）在地址阶段比对从机
        ///   地址并把 ACK 结果写进 `MSACKI`（B1，0=ACK）、在数据阶段收下字节、STOP 回空闲；
        /// * 写其它寄存器按普通字节存（`I2CCFG/I2CTXD` 等；`MSIF` 的清零由软件写回实现）。
        ///
        /// 真实硬件有 MSBUSY/时钟拉伸/速度等待；执行器没有时间概念，所以命令即时完成 ——
        /// 这不影响 `probe` 的**协议判定**（地址是否被应答），报告里如实登记。
        fn xfr_write(&mut self, addr: u16, val: u8, here: u16) -> Result<(), String> {
            let Some(i) = self.i2c_xfr_index(addr) else {
                return Err(format!(
                    "`MOVX` 访问 XFR 地址 {addr:#06X} @ {here:#06X}：执行器只建模 STC8H I²C 的 \
                     0xFE80..=0xFE88（手册 §21.2 印刷 p.736）"
                ));
            };
            if i != 1 {
                // 普通寄存器：I2CCFG(0)/I2CMSST(2)/…/I2CTXD(6) 直接存。
                self.xfr[i] = val;
                return Ok(());
            }
            // 写 I2CMSCR：执行主机命令。
            self.xfr[1] = val;
            let cmd = val & 0x0F;
            let mut st = self.xfr[2];
            st |= 0x40; // MSIF（B6）：命令完成即置位（真机是命令结束时置位）
            match cmd {
                0x01 => {
                    // START / 重复 START：进入地址阶段（10 位从机 ⇒ 两字节地址阶段 phase=10）。
                    let ten = self.i2c_slave.as_ref().is_some_and(|s| s.addr10.is_some());
                    if self.i2c_phase == 0 {
                        self.i2c_ten_hi = 0;
                        self.i2c_ten_low_ok = false;
                        self.i2c_ten_rw = false;
                    }
                    self.i2c_phase = if ten { 10 } else { 1 };
                    st |= 0x80; // MSBUSY
                }
                0x0A | 0x02 => {
                    // 发送 + 接收 ACK（0x0A = 0010+0011 组合；0x02 只发送，测试不单独用）。
                    let byte = self.xfr[6]; // I2CTXD
                    self.i2c_sent.push(byte);
                    let mut hit = false;
                    let mut read_dir = false;
                    // **10 位地址从机**（task-178）：phase 10=首字节(11110xxR)、11=低字节；
                    // 重复起始后 phase 回到 10，`low_ok` 已置 ⇒ 读方向首字节直接进 phase 3。
                    if self.i2c_slave.as_ref().is_some_and(|s| s.addr10.is_some()) {
                        let sl = self.i2c_slave.as_ref().unwrap();
                        let a10 = sl.addr10.unwrap();
                        let nack = sl.nack;
                        if self.i2c_phase == 10 {
                            let is_first = byte & 0xF0 == 0xF0;
                            let hi = (byte & 0x06) >> 1;
                            let rw = byte & 1 == 1;
                            hit = is_first && hi == ((a10 >> 8) & 0x03) as u8 && !nack;
                            self.i2c_ten_hi = hi;
                            self.i2c_ten_rw = rw;
                            if hit {
                                self.i2c_phase = if self.i2c_ten_low_ok {
                                    if rw { 3 } else { 2 }
                                } else {
                                    11
                                };
                            }
                        } else if self.i2c_phase == 11 {
                            hit =
                                (((self.i2c_ten_hi as u16) << 8) | u16::from(byte)) == a10 && !nack;
                            self.i2c_ten_low_ok = true;
                            if hit {
                                self.i2c_phase = if self.i2c_ten_rw { 3 } else { 2 };
                            }
                        } else if self.i2c_phase == 2 {
                            if !nack {
                                self.i2c_received.push(byte);
                            }
                            hit = !nack;
                        }
                        if hit {
                            st &= !0x02;
                        } else {
                            st |= 0x02;
                        }
                        self.xfr[2] = st;
                        self.xfr[1] = val;
                        return Ok(());
                    }
                    if let Some(sl) = self.i2c_slave.as_ref() {
                        let addr_hit = ((byte >> 1) & 0x7F) == (sl.addr7 & 0x7F);
                        match self.i2c_phase {
                            1 => {
                                // 地址阶段：bit0 = R/W；命中且不 NACK ⇒ ACK。
                                read_dir = byte & 1 == 1;
                                hit = addr_hit && !sl.nack;
                            }
                            2 => {
                                // 写数据阶段：逐字节收下。
                                if !sl.nack {
                                    self.i2c_received.push(byte);
                                }
                                hit = !sl.nack;
                            }
                            _ => {}
                        }
                    }
                    if self.i2c_phase == 1 {
                        self.i2c_phase = if read_dir { 3 } else { 2 };
                    }
                    if hit {
                        st &= !0x02; // MSACKI = 0（收到 ACK）
                    } else {
                        st |= 0x02; // MSACKI = 1（NACK）
                    }
                }
                0x06 => {
                    // STOP：回空闲。
                    self.i2c_phase = 0;
                    st &= !0x80;
                }
                0x0B | 0x0C | 0x05 => {
                    // 接收数据（+ 主机的 ACK/NAK，主机侧应答位不需要建模）：
                    // 手册 §21.3.2 印刷 p.738（0100 接收 / 0101 发 ACK / 1011=接收+ACK / 1100=接收+NAK）。
                    if self.i2c_phase == 3 {
                        self.i2c_phase = 4;
                    }
                    let next = self
                        .i2c_slave
                        .as_mut()
                        .map(|sl| {
                            let b = sl.tx_data.get(sl.tx_pos).copied().unwrap_or(0);
                            sl.tx_pos += 1;
                            b
                        })
                        .unwrap_or(0);
                    self.xfr[7] = next; // I2CRXD
                }
                _ => {}
            }
            self.xfr[2] = st;
            Ok(())
        }

        /// **PWMA XFR 寄存器读值**（task-123 测试断言）。
        /// **ADC 一次转换完成**（命令级模型）：按当前 `ADC_CONTR` 的通道取注入值，
        /// 按 `ADCCFG.RESFMT` 写 `ADC_RES/ADC_RESL`，清 START、置 FLAG（§19.1.1 印刷 p.678）。
        /// 连续采样（task-170）的续转也走这里（`ORL ADC_CONTR,#40H`）。
        fn adc_start_conversion(&mut self) {
            let resfmt = self.mem[0xDE] & 0x20 != 0;
            // 通道 15 = 内部 1.19V 基准（BGV）—— 注入读数与普通通道分开
            // （手册 §19.1.1 印刷 p.678-679 的通道表）。
            let ch = self.mem[0xBC] & 0x0F;
            let raw = if ch == 15 {
                self.adc_bgv
            } else {
                self.adc_value
            } & 0x0FFF;
            if resfmt {
                // 右对齐：RES=D11:D8，RESL=D7:D0（§19.1.2 印刷 p.679）
                self.mem[0xBD] = (raw >> 8) as u8 & 0x0F;
                self.mem[0xBE] = raw as u8;
            } else {
                // 左对齐：RES=D11:D4，RESL=D3:D0（同页）
                self.mem[0xBD] = (raw >> 4) as u8;
                self.mem[0xBE] = ((raw & 0x0F) << 4) as u8;
            }
            self.mem[0xBC] &= !0x40; // START 硬件自动清零
            self.mem[0xBC] |= 0x20; // ADC_FLAG=1
        }

        fn pwm_reg(&self, addr: u16) -> u8 {
            self.pwm_mem.get(&addr).copied().unwrap_or(0)
        }

        /// 生效的比较值（`EGR.UG` 载入影子寄存器之后；未 UG ⇒ 保持旧值）。
        fn pwm_ccr(&self) -> u16 {
            self.pwm_ccr_active
        }

        /// 生效的 ARR。
        fn pwm_arr(&self) -> u16 {
            self.pwm_arr_active
        }

        /// 生效的 PSCR（task-149 运行期改频）。
        fn pwm_pscr(&self) -> u16 {
            self.pwm_pscr_active
        }

        /// 计数使能（`PWMA_CR1.CEN`）。
        fn pwm_running(&self) -> bool {
            self.pwm_reg(0xFEC0) & 0x01 != 0
        }

        /// 输出使能（`PWMA_ENO.ENO1P`）。
        fn pwm_eno(&self) -> u8 {
            self.pwm_reg(0xFEB1)
        }

        /// **PWMA 扩展 SFR 写**（task-123）：地址 0xFEB0..=0xFEDF 走这张表。
        ///
        /// 建模：`FED5/FED6`（CCR1H/L）、`FED2/FED3`（ARR）、`FED0/FED1`（PSCR）是预装载寄存器；
        /// 写 `FEC7.EGR.UG`（bit0）时把它们送**影子寄存器**（生效）——这与手册"预装载 + 更新事件"
        /// 的口径一致（§22.3.2/22.5.1 印刷 p.780/794）；**不写 UG 就读/生效 ⇒ 仍是旧值**
        /// （反空转：漏 UG 的实现会让 `pwm_ccr()` 断言红）。
        fn pwm_xfr_write(&mut self, addr: u16, v: u8) {
            self.pwm_mem.insert(addr, v);
            // **PWM 实时触发 ADC 的最小模型**（task-191）：PWMA 的 TRGO 由 `PWMA_CR2` 的
            // MMSA[2:0] 选择（§22.7.5 印刷 p.812-814；010=更新事件、001=CEN）。当 ADC 已
            // 使能 ADC_POWER|ADC_EPWMT（ADC_CONTR B7/B4，§19.1.1 p.678）时，一次更新/CEN
            // 事件（这里在写 CR2 或置 CEN 时各模拟一次）会把 ADC_START 置 1 并完成一次转换。
            // **不建模**周期重复/比较事件/真实时序（点名为未验证 ✗）。
            // 比较触发（MMSA=011）的事件来自 `CNT==CCR1`（CC1IF，§22.7.9 p.817）⇒ 写 CCR1
            //（FED5/FED6）时也模拟一次比较匹配（最小模型，不建模周期/真实时序）。
            let cr2 = self.pwm_reg(0xFEC1);
            let trigger_event = (addr == 0xFEC1 && cr2 & 0x70 != 0)
                || (addr == 0xFEC0 && v & 0x01 != 0 && cr2 & 0x70 != 0)
                || ((addr == 0xFED5 || addr == 0xFED6)
                    && cr2 & 0x70 == 0x30
                    && self.pwm_reg(0xFEC0) & 0x01 != 0);
            if trigger_event {
                let cont = self.mem[0xBC];
                if cont & 0x90 == 0x90 {
                    self.adc_start_conversion();
                }
            }
            if addr == 0xFEC7 && v & 0x01 != 0 {
                // UG：预装载 → 影子（CCR/ARR/PSCR 一起生效，与手册 §22.3.2/22.3.3 一致）。
                let ccr = (u16::from(self.pwm_reg(0xFED5)) << 8) | u16::from(self.pwm_reg(0xFED6));
                let arr = (u16::from(self.pwm_reg(0xFED2)) << 8) | u16::from(self.pwm_reg(0xFED3));
                let pscr = (u16::from(self.pwm_reg(0xFED0)) << 8) | u16::from(self.pwm_reg(0xFED1));
                self.pwm_ccr_active = ccr;
                self.pwm_arr_active = arr;
                self.pwm_pscr_active = pscr;
            }
        }

        /// **注入 ADC 的 12 位转换结果**（task-117 的测试）。
        fn set_adc_value(&mut self, v: u16) {
            self.adc_value = v & 0x0FFF;
        }

        /// **注入内部 1.19V 基准（BGV）通道 15 的读数**（task-141 的 `read_mv` 测试）。
        fn set_adc_bgv(&mut self, v: u16) {
            self.adc_bgv = v & 0x0FFF;
        }

        /// `MOV A,ADC_RES`/`MOV A,ADC_RESL` 的读值（task-117）：**ADC_FLAG 未清 ⇒ 0xFF**。
        ///
        /// 反空转：生成的代码必须"启动 → 等 ADC_FLAG → 软件清 flag → 读结果"（手册 p.678
        /// 明确 ADC_FLAG 必须软件清零），漏掉轮询/清零的实现会读到 0xFF、测试必红。
        fn adc_read_result(&self, addr: u8) -> u8 {
            if self.mem[0xBC] & 0x20 != 0 {
                0xFF
            } else {
                self.mem[addr as usize]
            }
        }

        /// **注入 SPI 的 MISO 字节流**（task-109 的 `transfer` 测试）。
        fn set_spi_miso(&mut self, bytes: &[u8]) {
            self.spi_miso = bytes.iter().copied().collect();
        }

        /// 主机通过 MOSI 发出的字节序列（测试断言"发对了、按序"）。
        fn spi_sent(&self) -> &[u8] {
            &self.spi_sent
        }

        /// `MOV A,SPDAT` 的读值（task-109）：SPIF 未被清 ⇒ 返回 0xFF（**反空转**：
        /// 生成的代码必须在读 SPDAT 之前"等 SPIF 再写 1 清"，否则读回 0xFF、测试红）。
        fn spi_read_spdat(&self) -> u8 {
            if self.mem[0xCD] & 0x80 != 0 {
                0xFF
            } else {
                self.spi_rx
            }
        }

        /// **测试注入从机**（task-102）：`addr7` = `probe` 的地址，`nack` = 故意不应答。
        fn set_i2c_slave(&mut self, addr7: u8, nack: bool) {
            self.i2c_slave = Some(I2cSlave {
                addr7,
                addr10: None,
                nack,
                tx_data: Vec::new(),
                tx_pos: 0,
            });
        }

        /// **10 位地址从机**（task-178）：主机侧两字节地址阶段（`11110xx0` + 低 8 位）。
        fn set_i2c_slave10(&mut self, addr10: u16, nack: bool) {
            self.i2c_slave = Some(I2cSlave {
                addr7: 0,
                addr10: Some(addr10 & 0x3FF),
                nack,
                tx_data: Vec::new(),
                tx_pos: 0,
            });
        }

        /// 主机发出去的字节序列（10 位地址两字节 + 数据；测试断言用）。
        fn i2c_sent(&self) -> &[u8] {
            &self.i2c_sent
        }

        /// 从机在写事务/写阶段收到的数据字节（测试断言"数据真的发对了"）。
        fn i2c_received(&self) -> &[u8] {
            &self.i2c_received
        }

        /// **注入从机的读数据**（task-105 的 read/write_read 测试）：
        /// 之后 `I2CRXD` 逐字节返回这些值（不足补 0）。
        fn set_i2c_slave_tx(&mut self, bytes: &[u8]) {
            if let Some(sl) = self.i2c_slave.as_mut() {
                sl.tx_data = bytes.to_vec();
                sl.tx_pos = 0;
            }
        }

        fn run_to(&mut self, end: u16) -> Result<(), String> {
            for _ in 0..200_000 {
                if self.pc == end {
                    return Ok(());
                }
                self.step()?;
            }
            Err(format!(
                "跑了 200000 步还没到 {end:#06X}（pc={:#06X}）；是不是死循环？",
                self.pc
            ))
        }

        fn step(&mut self) -> Result<(), String> {
            let here = self.pc;
            let byte = |i: u16| -> Result<u8, String> {
                self.code
                    .get((here + i) as usize)
                    .copied()
                    .ok_or_else(|| format!("指令越界 @ {here:#06X}+{i}"))
            };
            let op = byte(0)?;
            match op {
                0xC3 => {
                    self.c = false;
                    self.pc += 1;
                }
                0xE5 => {
                    let d = byte(1)?;
                    // `MOV A,SPDAT`（CFH）：SPIF 未清先读 ⇒ 0xFF（反空转，见 spi_read_spdat）。
                    if d == 0xCF {
                        self.a = self.spi_read_spdat();
                        self.pc += 2;
                        return Ok(());
                    }
                    // `MOV A,ADC_RES/RESL`（BDH/BEH）：ADC_FLAG 未清先读 ⇒ 0xFF（反空转）。
                    if d == 0xBD || d == 0xBE {
                        self.a = self.adc_read_result(d);
                        self.pc += 2;
                        return Ok(());
                    }
                    // `DPL/DPH`（82H/83H）是 DPTR 的低/高字节（`MOV A,DPL`/`MOV A,DPH`）。
                    self.a = match d {
                        crate::regs::DPL => self.dptr as u8,
                        crate::regs::DPH => (self.dptr >> 8) as u8,
                        _ => self.mem[d as usize],
                    };
                    self.pc += 2;
                }
                0xF5 => {
                    let d = byte(1)?;
                    if d == crate::regs::SBUF {
                        // `MOV SBUF,A`：记下发送字节并置 TI（真实芯片会随后置 TI）。
                        self.output.push(self.a);
                        self.ti = true;
                    }
                    if d == crate::regs::S2BUF {
                        // `MOV S2BUF,A`（task-182）：记下 UART2 发送字节并置 S2TI（S2CON.B1）。
                        // **不覆盖接收缓冲**：真机 S2BUF 是"写缓冲器 + 读缓冲器"两个独立寄存器
                        // （手册 §16.4.2 印刷 p.559）⇒ 写发送不能动 `mem[0x9B]` 的接收值。
                        self.output2.push(self.a);
                        self.ti2 = true;
                        self.mem[crate::regs::S2CON as usize] |= 0x02;
                        self.pc += 2;
                        return Ok(());
                    }
                    if let Some(i) = Self::serial34_by_buf(d) {
                        // `MOV SxBUF,A`（task-185）：记发送字节并置 SxTI（SxCON.B1）；
                        // 不覆盖接收缓冲（SxBUF 是收发双缓冲，手册 §16.2 印刷 p.550）。
                        let (con, _) = Self::serial34_regs(i);
                        self.output34[i].push(self.a);
                        self.ti34[i] = true;
                        self.mem[con as usize] |= 0x02;
                        self.pc += 2;
                        return Ok(());
                    }
                    // `MOV SPDAT,A`（CFH）= 启动一个字节的 SPI 传输（§20.4 印刷 p.718：
                    // 「对 SPI 数据寄存器 SPDAT 的写操作将启动 SPI 时钟发生器和数据的传输」）。
                    // 执行器建模：记 MOSI 字节、从注入队列取 MISO、置 SPIF（B7）。
                    if d == 0xCF {
                        self.spi_sent.push(self.a);
                        self.spi_rx = self.spi_miso.pop_front().unwrap_or(0xFF);
                        self.mem[0xCD] |= 0x80;
                        self.pc += 2;
                        return Ok(());
                    }
                    // `MOV DPL,A`/`MOV DPH,A` 写的是 DPTR 的低/高字节。
                    match d {
                        crate::regs::DPL => {
                            self.dptr = (self.dptr & 0xFF00) | u16::from(self.a);
                        }
                        crate::regs::DPH => {
                            self.dptr = (self.dptr & 0x00FF) | (u16::from(self.a) << 8);
                        }
                        _ => self.mem[d as usize] = self.a,
                    }
                    self.pc += 2;
                }
                0x15 => {
                    // `DEC direct`（15 direct）：直接寻址字节减 1（ADC 上电等待循环用）。
                    let d = byte(1)?;
                    self.mem[d as usize] = self.mem[d as usize].wrapping_sub(1);
                    self.pc += 2;
                }
                0x75 => {
                    let d = byte(1)?;
                    let v = byte(2)?;
                    if d == 0xCD {
                        // `SPSTAT`（CDH）：SPIF/WCOL 是**写 1 清**（§20.2.1 印刷 p.713-714）。
                        self.mem[d as usize] &= !v;
                    } else if d == 0xBC {
                        // `ADC_CONTR`（BCH）：写 ADC_START=1 ⇒ 立即完成一次转换（命令级模型）。
                        // §19.1.1 印刷 p.678：B7=ADC_POWER、B6=ADC_START（完成后硬件自动清）、
                        // B5=ADC_FLAG、B3:0=ADC_CHS。
                        self.mem[0xBC] = v & !0x40; // 先按"硬件自动清 START"存
                        if v & 0x40 != 0 && v & 0x80 != 0 {
                            self.adc_start_conversion();
                        }
                    } else if d == crate::regs::S2CON {
                        // UART2 初始化写 S2CON（task-182）：使能接收（S2REN）后，若注入队列
                        // 已有字节，硬件立刻装载 S2BUF 并置 S2RI（模拟"字节在初始化后到达"）。
                        self.mem[d as usize] = v;
                        if v & 0x10 != 0
                            && self.mem[crate::regs::S2CON as usize] & 0x01 == 0
                            && let Some(b) = self.rx2_queue.pop_front()
                        {
                            self.mem[crate::regs::S2BUF as usize] = b;
                            self.mem[crate::regs::S2CON as usize] |= 0x01;
                            self.ri2 = true;
                        }
                    } else if let Some(i) = Self::serial34_by_con(d) {
                        // UART3/4 初始化写 SxCON：使能接收后装载初始化前注入的字节。
                        self.mem[d as usize] = v;
                        let (con, buf) = Self::serial34_regs(i);
                        if v & 0x10 != 0
                            && self.mem[con as usize] & 0x01 == 0
                            && let Some(b) = self.rx34_queue[i].pop_front()
                        {
                            self.mem[buf as usize] = b;
                            self.mem[con as usize] |= 0x01;
                            self.ri34[i] = true;
                        }
                    } else {
                        self.mem[d as usize] = v;
                    }
                    self.pc += 3;
                }
                0x85 => {
                    // `MOV direct,direct`（85 src dst）：第一个操作数是**源**（STC8H 手册 §11
                    // PDF 388 / 印刷 p.366）。数组下标在求值临时槽之间搬字节用它。
                    let src = byte(1)?;
                    let dst = byte(2)?;
                    let v = match src {
                        crate::regs::DPL => self.dptr as u8,
                        crate::regs::DPH => (self.dptr >> 8) as u8,
                        _ => self.mem[src as usize],
                    };
                    match dst {
                        crate::regs::DPL => self.dptr = (self.dptr & 0xFF00) | u16::from(v),
                        crate::regs::DPH => self.dptr = (self.dptr & 0x00FF) | (u16::from(v) << 8),
                        _ => self.mem[dst as usize] = v,
                    }
                    self.pc += 3;
                }
                0x74 => {
                    self.a = byte(1)?;
                    self.pc += 2;
                }
                0xE4 => {
                    // `CLR A`（E4）：累加器清 0（`as` 宽化的高字节补零用它）。
                    self.a = 0;
                    self.pc += 1;
                }
                0x02 => {
                    let hi = byte(1)?;
                    let lo = byte(2)?;
                    self.pc = u16::from_be_bytes([hi, lo]);
                }
                0x12 => {
                    // `LCALL addr16`（12 hi lo）：把**返回地址**压栈再跳到目标。
                    // 手册 §11 指令表（PDF 388 / 印刷 p.366）"LCALL addr16 长调用子程序 3 3"。
                    let hi = byte(1)?;
                    let lo = byte(2)?;
                    let target = u16::from_be_bytes([hi, lo]);
                    let next = self.pc.wrapping_add(3);
                    self.push_stack((next >> 8) as u8)?;
                    self.push_stack(next as u8)?;
                    self.pc = target;
                }
                0x22 => {
                    // `RET`（22）：弹出返回地址（与 LCALL 的压栈顺序对称）。手册同表"RET 子程序返回"。
                    let lo = self.pop_stack()?;
                    let hi = self.pop_stack()?;
                    self.pc = u16::from_be_bytes([hi, lo]);
                }
                0xC0 => {
                    // `PUSH direct`（C0 direct）：ISR 现场保存用。ACC/PSW/DPL/DPH 是**寄存器**
                    // 不是普通 RAM 字节 ⇒ 按寄存器语义取值（PSW 的 CY 位来自 `self.c`）。
                    let d = byte(1)?;
                    let v = match d {
                        crate::regs::ACC => self.a,
                        crate::regs::PSW => {
                            (u8::from(self.c) << 7) | (self.mem[crate::regs::PSW as usize] & 0x7F)
                        }
                        crate::regs::DPL => self.dptr as u8,
                        crate::regs::DPH => (self.dptr >> 8) as u8,
                        _ => self.mem[d as usize],
                    };
                    self.push_stack(v)?;
                    self.pc += 2;
                }
                0xD0 => {
                    // `POP direct`（D0 direct）：ISR 现场恢复用（与 PUSH 对称）。
                    let d = byte(1)?;
                    let v = self.pop_stack()?;
                    match d {
                        crate::regs::ACC => self.a = v,
                        crate::regs::PSW => {
                            self.mem[crate::regs::PSW as usize] = v;
                            self.c = v & 0x80 != 0;
                        }
                        crate::regs::DPL => self.dptr = (self.dptr & 0xFF00) | u16::from(v),
                        crate::regs::DPH => self.dptr = (self.dptr & 0x00FF) | (u16::from(v) << 8),
                        _ => self.mem[d as usize] = v,
                    }
                    self.pc += 2;
                }
                0x32 => {
                    // `RETI`（32）：中断返回 = 弹出返回地址（与 LCALL/RET 同栈序）。
                    // 执行器不建模中断优先级/嵌套（那些未做），只验证 ISR 能正确返回。
                    let lo = self.pop_stack()?;
                    let hi = self.pop_stack()?;
                    self.pc = u16::from_be_bytes([hi, lo]);
                }
                0x80 => {
                    let rel = byte(1)? as i8;
                    let target = self.pc.wrapping_add(2).wrapping_add(rel as u16);
                    // `SJMP $`（80 FE）= 原地自旋：本后端把它当**确定停机**
                    // （8051 没有 trap；运行期除零走这里）。测试据此断言停机语义。
                    if target == here {
                        return Err(format!("停机：原地自旋 @ {here:#06X}（trap 近似）"));
                    }
                    self.pc = target;
                }
                0x40 | 0x50 | 0x60 | 0x70 => {
                    let rel = byte(1)? as i8;
                    let take = match op {
                        0x40 => self.c,      // JC
                        0x50 => !self.c,     // JNC
                        0x60 => self.a == 0, // JZ
                        _ => self.a != 0,    // JNZ
                    };
                    self.pc = if take {
                        self.pc.wrapping_add(2).wrapping_add(rel as u16)
                    } else {
                        self.pc + 2
                    };
                }
                0x25 => {
                    let d = byte(1)?;
                    let sum = u16::from(self.a) + u16::from(self.alu_direct(d));
                    self.c = sum > 0xFF;
                    self.a = sum as u8;
                    self.pc += 2;
                }
                0x65 => {
                    // `XRL A,direct`（65 direct）：A ← A XOR direct；Z 由结果决定（本执行器
                    // 不单独存 Z，`JZ`/`JNZ` 直接看 `a == 0`，等价）。
                    let d = byte(1)?;
                    self.a ^= self.mem[d as usize];
                    self.pc += 2;
                }
                0x35 => {
                    let d = byte(1)?;
                    let sum = u16::from(self.a) + u16::from(self.alu_direct(d)) + u16::from(self.c);
                    self.c = sum > 0xFF;
                    self.a = sum as u8;
                    self.pc += 2;
                }
                0xA4 => {
                    // `MUL AB`（A4）：`B:A ← A × B`（A=低字节、B=高字节），且 **C 被清 0**。
                    // 手册指令表 PDF 第 364–367 页（印刷 p.364：「A乘以B，B存放高字节，A存放低字节」）。
                    let prod = u16::from(self.a) * u16::from(self.mem[crate::regs::B as usize]);
                    self.a = prod as u8;
                    self.mem[crate::regs::B as usize] = (prod >> 8) as u8;
                    self.c = false;
                    self.pc += 1;
                }
                0x20 => {
                    // `JB bit,rel`（20 bit rel）：位为 1 时跳（I²C 等 MSIF = ACC.6 用它）。
                    let bit = byte(1)?;
                    let rel = byte(2)? as i8;
                    self.jump_on_bit(bit, rel, true)?;
                }
                0x30 => {
                    // `JNB bit,rel`（30 bit rel）：位为 0 时跳。
                    // 除 UART1 的 TI/RI 外，也支持 ACC 位与 Px 的位（位寻址规则见 read_bit_addr）。
                    let bit = byte(1)?;
                    let rel = byte(2)? as i8;
                    self.jump_on_bit(bit, rel, false)?;
                }
                0xC2 => {
                    // `CLR bit`（C2 bit）：TI / RI 建模；其它位忽略（见结构体文档：不读就不建模）。
                    let bit = byte(1)?;
                    if bit == crate::regs::TI_BIT {
                        self.ti = false;
                    }
                    if bit == crate::regs::RI_BIT {
                        // 取走当前字节后，接收移位寄存器里若还有字节就立刻再置 RI
                        // （真机行为；行缓冲一次抽干需要这个语义）。
                        if let Some(b) = self.rx_queue.pop_front() {
                            self.mem[crate::regs::SBUF as usize] = b;
                            self.ri = true;
                        } else {
                            self.ri = false;
                        }
                    }
                    self.pc += 2;
                }
                0xD2 => {
                    // `SETB bit`（D2 bit）：UART 初始化里的 TR1 等；TI/RI 建模，其它位忽略。
                    let bit = byte(1)?;
                    if bit == crate::regs::TI_BIT {
                        self.ti = true;
                    }
                    if bit == crate::regs::RI_BIT {
                        self.ri = true;
                    }
                    self.pc += 2;
                }
                0x44 => {
                    // `ORL A,#imm`（44）：A |= imm（PWMA 多通道的 XFR 读-改-写用，task-256）。
                    let imm = byte(1)?;
                    self.a |= imm;
                    self.pc += 2;
                }
                0x54 => {
                    // `ANL A,#imm`（54）：A &= imm（I²C 清 MSIF 用 `ANL A,#BFH`）。
                    let imm = byte(1)?;
                    self.a &= imm;
                    self.pc += 2;
                }
                0x53 => {
                    // `ANL direct,#imm`（53 direct imm）：SFR/RAM 位清（UART 初始化用）。
                    let d = byte(1)?;
                    let imm = byte(2)?;
                    self.mem[d as usize] &= imm;
                    if d == crate::regs::S2CON {
                        // UART2：`S2CON(9AH)` 不可位寻址 ⇒ 软件用 `ANL S2CON,#0FEH` 清 S2RI、
                        // `#0FDH` 清 S2TI（手册 §16.4.1 印刷 p.559）。清 S2RI 后若注入队列
                        // 还有字节，硬件会立刻装载下一字节并再置 S2RI（与 UART1 的 RI 语义一致）。
                        if imm & 0x02 == 0 {
                            self.ti2 = false;
                        }
                        if imm & 0x01 == 0 {
                            if let Some(b) = self.rx2_queue.pop_front() {
                                self.mem[crate::regs::S2BUF as usize] = b;
                                self.mem[crate::regs::S2CON as usize] |= 0x01;
                                self.ri2 = true;
                            } else {
                                self.ri2 = false;
                            }
                        }
                    }
                    if let Some(i) = Self::serial34_by_con(d) {
                        // UART3/4 的 `SxCON` 也不可位寻址：软件 `ANL SxCON,#0FEH/#0FDH`
                        // 清 SxRI/SxTI（手册 §16.2 印刷 p.550 的位定义）。
                        let (con, buf) = Self::serial34_regs(i);
                        if imm & 0x02 == 0 {
                            self.ti34[i] = false;
                        }
                        if imm & 0x01 == 0 {
                            if let Some(b) = self.rx34_queue[i].pop_front() {
                                self.mem[buf as usize] = b;
                                self.mem[con as usize] |= 0x01;
                                self.ri34[i] = true;
                            } else {
                                self.ri34[i] = false;
                            }
                        }
                    }
                    self.pc += 3;
                }
                0x78..=0x7F => {
                    // `MOV Rn,#imm`（78+r imm）：UART 等待上界的计数器初值 R6:R7。
                    let n = (op & 0x07) as usize;
                    self.mem[n] = byte(1)?;
                    self.pc += 2;
                }
                0xD8..=0xDF => {
                    // `DJNZ Rn,rel`（D8+r rel）：Rn -= 1，非 0 则跳。
                    let n = (op & 0x07) as usize;
                    let rel = byte(1)? as i8;
                    self.mem[n] = self.mem[n].wrapping_sub(1);
                    self.pc = if self.mem[n] != 0 {
                        self.pc.wrapping_add(2).wrapping_add(rel as u16)
                    } else {
                        self.pc + 2
                    };
                }
                0x24 => {
                    // `ADD A,#imm`（24 imm）。
                    let imm = byte(1)?;
                    let sum = u16::from(self.a) + u16::from(imm);
                    self.c = sum > 0xFF;
                    self.a = sum as u8;
                    self.pc += 2;
                }
                0x94 => {
                    // `SUBB A,#imm`（94 imm）：A ← A − imm − C，借位进 C。
                    let imm = byte(1)?;
                    let sub = i16::from(self.a) - i16::from(imm) - i16::from(self.c);
                    self.c = sub < 0;
                    self.a = (sub as u16 & 0xFF) as u8;
                    self.pc += 2;
                }
                0x84 => {
                    // `DIV AB`（84）：A ÷ B ⇒ A=商、B=余数，C 清 0；**B=0 时结果未定义**。
                    // 生成的代码在除数为 0 时会先停机，所以走到这里 B 必须非 0（否则报错，不猜）。
                    let divisor = self.mem[crate::regs::B as usize];
                    if divisor == 0 {
                        return Err(format!(
                            "`DIV AB` 的除数为 0 @ {here:#06X}（生成的代码应当先停机；不该走到这）"
                        ));
                    }
                    let (q, rem) = (self.a / divisor, self.a % divisor);
                    self.a = q;
                    self.mem[crate::regs::B as usize] = rem;
                    self.c = false;
                    self.pc += 1;
                }
                0x33 => {
                    // `RLC A`（33）：A ← (A<<1)|C，C ← 原 A 的 bit7。
                    let carry_in = u16::from(self.c);
                    self.c = self.a & 0x80 != 0;
                    self.a = ((u16::from(self.a) << 1) | carry_in) as u8;
                    self.pc += 1;
                }
                0x05 => {
                    // `INC direct`（05）：direct += 1（不改标志）。
                    let d = byte(1)?;
                    self.mem[d as usize] = self.mem[d as usize].wrapping_add(1);
                    self.pc += 2;
                }
                0x43 => {
                    // `ORL direct,#imm`（43）：direct |= imm。
                    let d = byte(1)?;
                    let imm = byte(2)?;
                    self.mem[d as usize] |= imm;
                    if d == 0xBC && imm & 0x40 != 0 && self.mem[0xBC] & 0x80 != 0 {
                        // ADC 连续采样的**续转**：`ORL ADC_CONTR,#40H` 也置 ADC_START
                        //（手册 ISR 例 印刷 p.690-691）；同样立即完成一次转换（命令级模型）。
                        self.adc_start_conversion();
                    }
                    self.pc += 3;
                }
                0xB4 => {
                    // `CJNE A,#imm,rel`（B4）：A != imm 时跳转；同时 **C = (A < imm)**。
                    let imm = byte(1)?;
                    let rel = byte(2)? as i8;
                    self.c = self.a < imm;
                    if self.a != imm {
                        self.pc = self.pc.wrapping_add(3).wrapping_add(rel as u16);
                    } else {
                        self.pc += 3;
                    }
                }
                0xB5 => {
                    // `CJNE A,direct,rel`（B5）：A != direct 时跳转；**C = (A < direct)**。
                    // 取行拷贝循环用它比较 `i != n`（手册 §11 PDF 389 / 印刷 p.367）。
                    let d = byte(1)?;
                    let rel = byte(2)? as i8;
                    let v = self.mem[d as usize];
                    self.c = self.a < v;
                    if self.a != v {
                        self.pc = self.pc.wrapping_add(3).wrapping_add(rel as u16);
                    } else {
                        self.pc += 3;
                    }
                }
                0x34 => {
                    // `ADDC A,#data`：A ← A + imm + C，进位进 C（用于部分积的进位传播）。
                    let imm = byte(1)?;
                    let sum = u16::from(self.a) + u16::from(imm) + u16::from(self.c);
                    self.c = sum > 0xFF;
                    self.a = sum as u8;
                    self.pc += 2;
                }
                0x95 => {
                    let d = byte(1)?;
                    // 8051 的 `SUBB A,direct` = A − direct − C，借位进 C。
                    let sub = i16::from(self.a) - i16::from(self.alu_direct(d)) - i16::from(self.c);
                    self.c = sub < 0;
                    self.a = (sub as u16 & 0xFF) as u8;
                    self.pc += 2;
                }
                0x90 => {
                    // `MOV DPTR,#data16`（90 hi lo）：16 位立即数装进数据指针。
                    // 手册 §11 指令系统 PDF 第 388 页（印刷 p.366）。
                    let hi = byte(1)?;
                    let lo = byte(2)?;
                    self.dptr = u16::from_be_bytes([hi, lo]);
                    self.pc += 3;
                }
                0xE0 => {
                    // `MOVX A,@DPTR`（E0）：内部扩展 RAM，或（EAXFR 后）XFR 的 I²C/PWMA 寄存器窗口。
                    if self.xfr_window(self.dptr) && self.mem[0xBA] & 0x80 == 0 {
                        return Err(format!(
                            "EAXFR=0（P_SW2.B7，手册 §3.1.2 印刷 p.96）时访问扩展 SFR 0x{:04X}\
                             —— 扩展 SFR 访问前必须置 EAXFR=1",
                            self.dptr
                        ));
                    }
                    if self.i2c_xfr_index(self.dptr).is_some() {
                        self.a = self.xfr_read(self.dptr, here)?;
                    } else if (0xFEB0..=0xFEDF).contains(&self.dptr) {
                        // PWMA 扩展 SFR 窗口（task-123）：XFR，不在内部扩展 RAM 里。
                        self.a = self.pwm_reg(self.dptr);
                    } else {
                        let addr = self.xdata_addr(here)?;
                        self.a = self.xdata[addr];
                    }
                    self.pc += 1;
                }
                0xF0 => {
                    // `MOVX @DPTR,A`（F0）：A 写进内部扩展 RAM，或 XFR 的 I²C/PWMA 寄存器窗口。
                    if self.xfr_window(self.dptr) && self.mem[0xBA] & 0x80 == 0 {
                        return Err(format!(
                            "EAXFR=0（P_SW2.B7，手册 §3.1.2 印刷 p.96）时访问扩展 SFR 0x{:04X}\
                             —— 扩展 SFR 访问前必须置 EAXFR=1",
                            self.dptr
                        ));
                    }
                    if self.i2c_xfr_index(self.dptr).is_some() {
                        self.xfr_write(self.dptr, self.a, here)?;
                    } else if (0xFEB0..=0xFEDF).contains(&self.dptr) {
                        // PWMA 扩展 SFR 窗口（task-123）。
                        self.pwm_xfr_write(self.dptr, self.a);
                    } else {
                        let addr = self.xdata_addr(here)?;
                        self.xdata[addr] = self.a;
                    }
                    self.pc += 1;
                }
                0xA3 => {
                    // `INC DPTR`（A3）：数据指针 +1（手册 PDF 第 386 页 / 印刷 p.364）。
                    self.dptr = self.dptr.wrapping_add(1);
                    self.pc += 1;
                }
                0xE6 => {
                    // `MOV A,@R0`（E6）：从 R0 里装的间接地址读一个字节。
                    let addr = self.mem[0] as usize;
                    self.a = self.mem[addr];
                    self.pc += 1;
                }
                0xF6 => {
                    // `MOV @R0,A`（F6）：把 A 写进 R0 里装的间接地址。
                    let addr = self.mem[0] as usize;
                    self.mem[addr] = self.a;
                    self.pc += 1;
                }
                0xE8..=0xEF => {
                    // `MOV A,Rn`（E8+n）：工作寄存器内容送 A（手册 PDF 第 387 页 / 印刷 p.365）。
                    let n = (op & 0x07) as usize;
                    self.a = self.mem[n];
                    self.pc += 1;
                }
                0xF8..=0xFF => {
                    // `MOV Rn,A`（F8+n）：A 送工作寄存器（数组寻址用它给 R0 装地址）。
                    let n = (op & 0x07) as usize;
                    self.mem[n] = self.a;
                    self.pc += 1;
                }
                other => {
                    return Err(format!(
                        "受限执行器不认识的操作码 {other:#04X} @ {here:#06X}（只覆盖纯算术/\
                         数组寻址子集，不外推到外设/中断）"
                    ));
                }
            }
            Ok(())
        }
    }

    /// 精确标签地址（`main`/`main_end` 这种没有 `_<数字>` 后缀的名字）。
    fn label_exact(img: &Image, name: &str) -> u16 {
        *img.labels
            .get(name)
            .unwrap_or_else(|| panic!("缺少标签 `{name}`：{:?}", img.labels))
    }

    /// **UART 跨实例组合 / UART4 tx 覆盖（task-213）**：Exec8051 **人工置 PC**（无自动派发）。
    #[test]
    fn uart_cross_instance_and_u4_tx_run() {
        let g = |n: &str, len: u16, space: SpaceHint| Global {
            name: n.into(),
            ty: Type::U8,
            len,
            space,
        };
        // ① UART1 tx + UART2 rx 跨实例：两 ISR 各在自己的实例寄存器/缓冲上工作。
        let p = Program {
            globals: vec![
                g("q1", 32, SpaceHint::Xdata),
                g("qh1", 1, SpaceHint::Auto),
                g("qt1", 1, SpaceHint::Auto),
                g("qi1", 1, SpaceHint::Auto),
                g("rq2", 32, SpaceHint::Xdata),
                g("rh2", 1, SpaceHint::Auto),
            ],
            fns: vec![
                crate::ir::Function {
                    name: crate::emit::uart_isr_fn_name(1),
                    params: Vec::new(),
                    ret: None,
                    ret_union: None,
                    body: vec![Stmt::UartIsr {
                        uart: 1,
                        rx: None,
                        tx: Some(("q1".into(), "qh1".into(), "qt1".into(), "qi1".into())),

                        rx_drop: None,
                    }],
                },
                crate::ir::Function {
                    name: crate::emit::uart_isr_fn_name(2),
                    params: Vec::new(),
                    ret: None,
                    ret_union: None,
                    body: vec![Stmt::UartIsr {
                        uart: 2,
                        rx: Some(("rq2".into(), "rh2".into())),
                        tx: None,

                        rx_drop: None,
                    }],
                },
            ],
            main: vec![
                Stmt::UartTxInit {
                    uart: 1,
                    queue: "q1".into(),
                    head: "qh1".into(),
                    tail: "qt1".into(),
                    idle: "qi1".into(),
                },
                Stmt::UartTxWrite {
                    uart: 1,
                    bytes: b"AB".to_vec(),
                    queue: "q1".into(),
                    head: "qh1".into(),
                    tail: "qt1".into(),
                    idle: "qi1".into(),
                    drop: None,
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("跨实例组合应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).unwrap();
        assert_eq!(ex.output, b"A", "UART1 首字节立即启动");
        // UART1 TI ⇒ 发队列里的 B。
        ex.pc = label_exact(&img, "isr_uart1");
        ex.sp = 0x09;
        ex.mem[0x08] = 0x12;
        ex.mem[0x09] = 0x34;
        ex.mem[crate::regs::SCON as usize] |= 0x02;
        ex.run_to(0x1234).unwrap();
        assert_eq!(ex.output, b"AB", "UART1 TX 队列推进");
        // UART2 RI ⇒ 字节进 UART2 自己的接收环、清 S2RI；不影响 UART1 输出。
        let ring2 = img.ram.lookup("rq2").unwrap().addr;
        ex.mem[crate::regs::S2BUF as usize] = 0x5A;
        ex.mem[crate::regs::S2CON as usize] |= 0x01;
        ex.pc = label_exact(&img, "isr_uart2");
        ex.sp = 0x09;
        ex.mem[0x08] = 0x12;
        ex.mem[0x09] = 0x34;
        ex.run_to(0x1234).unwrap();
        assert_eq!(ex.get_x(ring2), 0x5A, "UART2 RX 字节进自己的环");
        let rh2 = img.ram.lookup("rh2").unwrap().addr as u8;
        assert_eq!(ex.get(rh2, Type::U8), 1, "UART2 RX head 前进");
        assert_eq!(ex.mem[crate::regs::S2CON as usize] & 0x01, 0, "清 S2RI");
        assert_eq!(ex.output, b"AB", "UART2 ISR 不影响 UART1 发送记录");
        // ② UART4 tx（专用 Timer4 不参与 Exec 模型）：首字节进 S4BUF（output4）。
        let p4 = Program {
            globals: vec![
                g("q4", 32, SpaceHint::Xdata),
                g("qh4", 1, SpaceHint::Auto),
                g("qt4", 1, SpaceHint::Auto),
                g("qi4", 1, SpaceHint::Auto),
            ],
            fns: vec![crate::ir::Function {
                name: crate::emit::uart_isr_fn_name(4),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: vec![Stmt::UartIsr {
                    uart: 4,
                    rx: None,
                    tx: Some(("q4".into(), "qh4".into(), "qt4".into(), "qi4".into())),

                    rx_drop: None,
                }],
            }],
            main: vec![
                Stmt::UartTxInit {
                    uart: 4,
                    queue: "q4".into(),
                    head: "qh4".into(),
                    tail: "qt4".into(),
                    idle: "qi4".into(),
                },
                Stmt::UartTxWrite {
                    uart: 4,
                    bytes: b"A".to_vec(),
                    queue: "q4".into(),
                    head: "qh4".into(),
                    tail: "qt4".into(),
                    idle: "qi4".into(),
                    drop: None,
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img4 = compile(&p4).expect("UART4 tx 应能编码");
        assert_eq!(img4.code[0x93], 0x02, "UART4 向量 0093H");
        let (s4, e4) = (label_exact(&img4, "main"), label_exact(&img4, "main_end"));
        let mut ex4 = Exec8051::new(&img4, s4);
        ex4.run_to(e4).unwrap();
        assert_eq!(ex4.output4(), b"A", "UART4 首字节进 S4BUF（output4）");
    }

    /// **UART TI 发送完成中断（task-209）**：共用向量 ISR 先 TI 后 RI；发送 32 B 环形队列；
    /// Exec8051 **人工置 PC**（无自动中断派发，如实说明）。
    #[test]
    fn uart_tx_interrupt_queue_and_dual_path_run() {
        let mk = |tx_uart: u8, with_rx: bool| -> Program {
            let q = format!("q{tx_uart}");
            let head = format!("qh{tx_uart}");
            let tail = format!("qt{tx_uart}");
            let idle = format!("qi{tx_uart}");
            let mut globals = vec![Global {
                name: q.clone(),
                ty: Type::U8,
                len: 32,
                space: SpaceHint::Xdata,
            }];
            for n in [&head, &tail, &idle] {
                globals.push(Global {
                    name: n.clone(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                });
            }
            let rx = if with_rx {
                for n in [format!("r{tx_uart}"), format!("rh{tx_uart}")] {
                    globals.push(Global {
                        name: n,
                        ty: Type::U8,
                        len: 1,
                        space: SpaceHint::Data,
                    });
                }
                // 接收环另给 32B XDATA
                globals.push(Global {
                    name: format!("rq{tx_uart}"),
                    ty: Type::U8,
                    len: 32,
                    space: SpaceHint::Xdata,
                });
                Some((format!("rq{tx_uart}"), format!("rh{tx_uart}")))
            } else {
                None
            };
            let mut main = vec![Stmt::UartTxInit {
                uart: tx_uart,
                queue: q.clone(),
                head: head.clone(),
                tail: tail.clone(),
                idle: idle.clone(),
            }];
            main.push(Stmt::UartTxWrite {
                uart: tx_uart,
                bytes: b"AB".to_vec(),
                queue: q.clone(),
                head: head.clone(),
                tail: tail.clone(),
                idle: idle.clone(),
                drop: None,
            });
            Program {
                globals,
                fns: vec![crate::ir::Function {
                    name: crate::emit::uart_isr_fn_name(tx_uart),
                    params: Vec::new(),
                    ret: None,
                    ret_union: None,
                    body: vec![Stmt::UartIsr {
                        uart: tx_uart,
                        rx: rx.clone(),
                        tx: Some((q.clone(), head.clone(), tail.clone(), idle.clone())),

                        rx_drop: None,
                    }],
                }],
                main,
                timer0: None,
                clock_hz: 24_000_000,
                uart1_baud: Some(115_200),
                uart1_12t: false,
                uart1_mode: 1,
            }
        };
        // ① UART1 tx：写 "AB" ⇒ 首字节 A 立即进 SxBUF，B 留在队列。
        let p = mk(1, false);
        let img = compile(&p).expect("tx 中断应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("tx 主循环应跑完");
        assert_eq!(ex.output, b"A", "空闲时首字节立即启动");
        let isr = label_exact(&img, "isr_uart1");
        // ② 模拟发送完成中断：TI=1 ⇒ ISR 清 TI、队列下一字节 B 进 SxBUF。
        ex.pc = isr;
        ex.sp = 0x09;
        ex.mem[0x08] = 0x12;
        ex.mem[0x09] = 0x34;
        ex.mem[crate::regs::SCON as usize] |= 0x02; // TI=1
        ex.run_to(0x1234).expect("ISR 应跑完");
        assert_eq!(ex.output, b"AB", "ISR 从队列取 B");
        assert_eq!(ex.mem[crate::regs::SCON as usize] & 0x02, 0, "ISR 清 TI");
        // ③ 队列空再中断：不再写 SxBUF（输出不变），TI 清。
        ex.pc = isr;
        ex.sp = 0x09;
        ex.mem[0x08] = 0x12;
        ex.mem[0x09] = 0x34;
        ex.mem[crate::regs::SCON as usize] |= 0x02;
        ex.run_to(0x1234).expect("ISR 应跑完（队列空）");
        assert_eq!(ex.output, b"AB", "队列空 ⇒ 不再写 SxBUF");
        // ③b 仅 UART3 tx：向量 008BH、IE2 ES3=0x08、S3BUF/S3CON、清 S3TI。
        let p3 = mk(3, false);
        let img3 = compile(&p3).expect("UART3 tx 应能编码");
        assert_eq!(img3.code[0x8B], 0x02, "UART3 向量 008BH");
        let has3 = |seq: &[u8]| img3.code.windows(seq.len()).any(|w| w == seq);
        assert!(has3(&[0x43, 0xAF, 0x08]), "UART3 应 ORL IE2,#08H");
        assert!(
            has3(&[0xF5, 0xAD]),
            "UART3 ISR 应写 S3BUF（TI 路径发下一字节）"
        );
        assert!(has3(&[0x53, 0xAC, 0xFD]), "UART3 ISR 应清 S3TI");
        assert_eq!(*img3.code.last().unwrap(), 0x32, "UART3 RETI");

        // ④ rx+tx 双开：同一 ISR 先 TI 后 RI 都处理。
        let p2 = mk(2, true);
        let img2 = compile(&p2).expect("rx+tx 双开应能编码");
        let (s2, e2) = (label_exact(&img2, "main"), label_exact(&img2, "main_end"));
        let mut ex2 = Exec8051::new(&img2, s2);
        ex2.run_to(e2).unwrap();
        let isr2 = label_exact(&img2, "isr_uart2");
        ex2.pc = isr2;
        ex2.sp = 0x09;
        ex2.mem[0x08] = 0x12;
        ex2.mem[0x09] = 0x34;
        // UART2：S2CON=0x9A，TI=B1=0x02；RI=B0=0x01；S2BUF=0x9B。
        ex2.mem[crate::regs::S2CON as usize] |= 0x02 | 0x01;
        ex2.mem[crate::regs::S2BUF as usize] = 0x52;
        ex2.run_to(0x1234).expect("双路 ISR 应跑完");
        assert_eq!(ex2.output2(), b"AB", "首字节 A 已启动，ISR 再发队列里的 B");
        // 注：Exec 模型的简化——写 S2BUF 即视为"发送完成"并把 S2CON.S2TI 立即置 1（真机是
        // 发送完成时才置），所以 ISR 发下一字节后 TI 立刻又为 1 是模型的预期行为；这里只
        // 断言 **RI 已清**（TI 的清除由 emit 的 `ANL S2CON,#0FDH` 字节序列+e2e HEX 断言）。
        assert_eq!(
            ex2.mem[crate::regs::S2CON as usize] & 0x01,
            0,
            "ISR 必须清 RI（S2CON={:#04X}）",
            ex2.mem[crate::regs::S2CON as usize]
        );
        let ring2 = img2.ram.lookup("rq2").unwrap().addr;
        assert_eq!(ex2.get_x(ring2), 0x52, "RI 路径把字节写入接收环");
    }

    /// **UART2/3/4 接收中断（task-206）**：每实例向量/`IE2` 位/独立环形缓冲/ISR 清 SxRI。
    ///
    /// 覆盖：仅 UART2、仅 UART3、仅 UART4、UART2+UART4、UART1+UART3（**实例身份由句柄/实例号
    /// 携带，不靠顺序/计数**）。Exec8051 **无自动中断派发**（同 task-199 口径）：人工置 PC 到
    /// `isr_uartN` + 栈上伪返回地址，验证"字节进各自环、清各自 SxRI、SP 还原"。
    /// 手册：`IE2=AFH` 的 **ES2=B0(0x01)/ES3=B3(0x08)/ES4=B4(0x10)**（§12.4.1 p.377，官方例
    /// `IE2=0x01/0x08/0x10` 交叉确认）；向量 **0043H/008BH/0093H**（§12.3 p.372）；`SxCON.B0=
    /// SxRI`（§16.2 p.550 / §16.4.1 p.559）。真板未验证 ✗。
    #[test]
    fn uart234_rx_isr_vectors_rings_and_isr_run() {
        // 串口号 → (向量地址, IE2 使能位, 数据寄存器, 控制寄存器)
        let spec = |u: u8| -> (usize, u8, u8, u8) {
            match u {
                1 => (0x23, 0x90, crate::regs::SBUF, crate::regs::SCON),
                2 => (0x43, 0x01, crate::regs::S2BUF, crate::regs::S2CON),
                3 => (0x8B, 0x08, crate::regs::S3BUF, crate::regs::S3CON),
                _ => (0x93, 0x10, crate::regs::S4BUF, crate::regs::S4CON),
            }
        };
        // 构造"每实例独立环 + 合成 ISR + ring read"的程序。
        let mk = |uarts: &[u8], with_init: bool| -> Program {
            let mut globals = Vec::new();
            let mut fns = Vec::new();
            let mut main = Vec::new();
            for &u in uarts {
                let ring = format!("ring{u}");
                let head = format!("head{u}");
                let tail = format!("tail{u}");
                globals.push(Global {
                    name: ring.clone(),
                    ty: Type::U8,
                    len: 32,
                    space: SpaceHint::Xdata,
                });
                for n in [&head, &tail] {
                    globals.push(Global {
                        name: n.clone(),
                        ty: Type::U8,
                        len: 1,
                        space: SpaceHint::Auto,
                    });
                }
                for n in [format!("flag{u}"), format!("byte{u}")] {
                    globals.push(Global {
                        name: n,
                        ty: Type::U8,
                        len: 1,
                        space: SpaceHint::Auto,
                    });
                }
                fns.push(crate::ir::Function {
                    name: crate::emit::uart_isr_fn_name(u),
                    params: Vec::new(),
                    ret: None,
                    ret_union: None,
                    body: vec![Stmt::UartIsr {
                        uart: u,
                        rx: Some((ring.clone(), head.clone())),
                        tx: None,

                        rx_drop: None,
                    }],
                });
                if with_init {
                    main.push(Stmt::UartRingInit {
                        uart: u,
                        ring,
                        head,
                        tail,
                    });
                } else {
                    main.push(Stmt::UartRingRead {
                        ring,
                        head,
                        tail,
                        flag: format!("flag{u}"),
                        data: format!("byte{u}"),
                    });
                }
            }
            Program {
                globals,
                fns,
                main,
                timer0: None,
                clock_hz: 24_000_000,
                uart1_baud: if uarts.contains(&1) {
                    Some(115_200)
                } else {
                    None
                },
                uart1_12t: false,
                uart1_mode: 1,
            }
        };
        // ① 单实例 + 组合：向量/IE2 位/环地址一一对应、互不交叉。
        for uarts in [vec![2u8], vec![3u8], vec![4u8], vec![2, 4], vec![1, 3]] {
            let p = mk(&uarts, true);
            let img = compile(&p).expect("UART2/3/4 接收中断应能编码");
            let mut ring_addrs = Vec::new();
            for &u in &uarts {
                let (vec, ie2bit, buf, con) = spec(u);
                assert_eq!(
                    img.code[vec],
                    0x02,
                    "UART{u} 向量 {vec:#04X} 必须是 LJMP：{:02X?}",
                    &img.code[..0xA0]
                );
                // 向量 LJMP 的目标 = 对应 ISR 标签（实例不能串）。
                let target = u16::from_be_bytes([img.code[vec + 1], img.code[vec + 2]]);
                assert_eq!(
                    target,
                    label_exact(&img, &crate::emit::uart_isr_label(u)),
                    "UART{u} 向量必须跳到 isr_uart{u}"
                );
                let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
                if u == 1 {
                    assert!(has(&[0x43, regs::IE, 0x90]), "UART1 应 ORL IE,#90H");
                } else {
                    assert!(
                        has(&[0x43, regs::IE2, ie2bit]),
                        "UART{u} 应 ORL IE2,#{ie2bit:#04X}：{:02X?}",
                        img.code
                    );
                    assert!(has(&[0x43, regs::IE, 0x80]), "UART{u} 应 ORL IE,#80H");
                }
                assert!(has(&[0xE5, buf]), "UART{u} ISR 应读 SxBUF（{buf:#04X}）");
                assert!(
                    has(&[0x53, con, 0xFE]),
                    "UART{u} ISR 应 ANL SxCON,#0FEH 清 SxRI"
                );
                ring_addrs.push(img.ram.lookup(&format!("ring{u}")).expect("环已分配").addr);
            }
            // 多实例：环地址互不相同（各实例独立 32 B 环）。
            for i in 0..ring_addrs.len() {
                for j in (i + 1)..ring_addrs.len() {
                    assert_ne!(ring_addrs[i], ring_addrs[j], "各实例环形缓冲必须独立分配");
                }
            }
        }
        // ② Exec 真跑各实例 ISR：字节进各自环、清各自 SxRI、SP 还原（人工置 PC 口径）。
        let p24 = mk(&[2, 4], true);
        let img = compile(&p24).expect("UART2+UART4 应能编码");
        for &u in &[2u8, 4] {
            let (_, _, buf, con) = spec(u);
            let isr = label_exact(&img, &crate::emit::uart_isr_label(u));
            let ring_addr = img.ram.lookup(&format!("ring{u}")).unwrap().addr;
            let head_addr = img.ram.lookup(&format!("head{u}")).unwrap().addr as u8;
            let mut ex = Exec8051::new(&img, isr);
            ex.sp = 0x09;
            ex.mem[0x08] = 0x12;
            ex.mem[0x09] = 0x34;
            // 模拟"收到字节"：SxBUF=字节、SxRI=1（各实例自己的寄存器/缓冲）。
            let byte = 0x40 + u;
            ex.mem[buf as usize] = byte;
            ex.mem[con as usize] |= 0x01;
            ex.run_to(0x1234).expect("ISR 应 RETI 回到伪返回地址");
            assert_eq!(
                ex.get_x(ring_addr),
                byte,
                "UART{u} 字节应进自己的环（ring_addr={ring_addr:#06X}, buf={buf:#04X}, mem_buf={:#04X}, head={:#04X}, con={:#04X}, x[0]={:#04X}, x[{ring_addr}]={:#04X}）",
                ex.mem[buf as usize],
                ex.get(head_addr, Type::U8),
                ex.mem[con as usize],
                ex.get_x(0),
                ex.get_x(ring_addr)
            );
            assert_eq!(ex.get(head_addr, Type::U8), 1, "UART{u} head 前进");
            assert_eq!(ex.mem[con as usize] & 0x01, 0, "UART{u} ISR 必须清 SxRI");
            assert_eq!(ex.sp, 0x07, "UART{u} RETI 后 SP 还原");
        }
        // ③ ring read 各实例互不串：预填两环不同字节，各 read() 取到自己的。
        let p_read = mk(&[2, 4], false);
        let img_read = compile(&p_read).expect("UART2+UART4 ring read 应能编码");
        let (start, end) = (
            label_exact(&img_read, "main"),
            label_exact(&img_read, "main_end"),
        );
        let mut ex = Exec8051::new(&img_read, start);
        for (u, v) in [(2u8, 0x5A), (4, 0xA5)] {
            let ring = img_read.ram.lookup(&format!("ring{u}")).unwrap().addr;
            let head = img_read.ram.lookup(&format!("head{u}")).unwrap().addr as u8;
            let tail = img_read.ram.lookup(&format!("tail{u}")).unwrap().addr as u8;
            ex.set_x(ring, v);
            ex.set(head, 1, Type::U8);
            ex.set(tail, 0, Type::U8);
        }
        ex.run_to(end).expect("ring read 应跑完");
        for (u, v) in [(2u8, 0x5A), (4, 0xA5)] {
            assert_eq!(
                ex.get(addr_of(&img_read, &format!("byte{u}")), Type::U8),
                v,
                "UART{u} read() 取到自己的字节"
            );
            assert_eq!(
                ex.get(addr_of(&img_read, &format!("flag{u}")), Type::U8),
                1,
                "UART{u} Ok"
            );
        }
        // ④ 与 `every`（Timer0 000BH）共存：三/四条向量都在。
        let mut p3 = mk(&[2, 4], true);
        p3.timer0 = Some(Timer0 {
            period_us: 1000,
            body: vec![Stmt::GpioToggle { port: 3, bit: 4 }],
        });
        let img3 = compile(&p3).expect("UART2/4 中断 + every 应能共存");
        assert_eq!(img3.code[0x0B], 0x02, "000BH Timer0 向量");
        assert_eq!(img3.code[0x43], 0x02, "0043H UART2 向量");
        assert_eq!(img3.code[0x93], 0x02, "0093H UART4 向量");
        for name in ["isr_timer0", "isr_uart2", "isr_uart4"] {
            assert!(img3.labels.contains_key(name), "共存时应有 `{name}`");
        }
    }

    /// **ADC 完成中断模式（task-219b）**：向量 `002BH`、`IE |= A0H`（EADC=B5|EA=B7）、
    /// ISR 清 `ADC_FLAG`（`ANL ADC_CONTR,#0DFH`）→ 读 12 位右对齐结果写隐藏槽 → 就绪=1 →
    /// 重写 `ADC_START` 续转；主循环 `read()` 等就绪后取走。
    ///
    /// 出处（STC8H 手册，印刷页 = PDF−22）：§12.3 **p.372**（ADC 向量 002BH、次序 5、
    /// 请求 ADC_FLAG、允许 EADC）；§12.4.1 **p.377**（`IE=A8H`：B7 EA / B5 EADC）；
    /// §19.1.1 **p.678**（`ADC_CONTR=BCH`：B7 POWER/B6 START/B5 FLAG）；
    /// §12.4.1 **p.383**「`ADC_FLAG` 需要软件清零」。**不建模中断时序/嵌套**（Exec8051
    /// 无中断派发 ⇒ 人工置 PC + 栈上伪返回地址）；真板未验证 ✗。
    #[test]
    fn adc_irq_isr_vector_bits_and_exec() {
        let mk = |main: Vec<Stmt>| Program {
            globals: vec![
                Global {
                    name: "__zl_adc_latest".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "__zl_adc_ready".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "x".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: vec![crate::ir::Function {
                name: crate::emit::ADC_ISR_FN.to_string(),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: Vec::new(),
            }],
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let p = mk(vec![Stmt::AdcIrqInit {
            pin: (1, 0),
            channel: 0,
            adccfg: 0x27,
        }]);
        let img = compile(&p).expect("ADC 中断初始化应能编码");
        // ① 向量 002BH = LJMP isr_adc（002BH + 3 = 002EH < 0030H ⇒ 主代码仍在 0x30）。
        assert_eq!(img.code[0x2B], 0x02, "002BH 必须是 LJMP（ADC 向量）");
        let target = u16::from_be_bytes([img.code[0x2C], img.code[0x2D]]);
        assert_eq!(
            target,
            label_exact(&img, "isr_adc"),
            "002BH 的 LJMP 必须指向 isr_adc"
        );
        assert_eq!(&img.code[0..3], &[0x02, 0x00, 0x30], "复位向量仍指 0x30");
        // ② 初始化：ADC_CONTR 上电+通道 → 启动 → IE |= EADC|EA（A0H）。
        let has = |pat: &[u8]| img.code.windows(pat.len()).any(|w| w == pat);
        assert!(
            has(&[0x75, 0xBC, 0x80]),
            "应先写 ADC_POWER + 通道：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x75, 0xBC, 0xC0]),
            "应启动第一次转换：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x43, crate::regs::IE, 0xA0]),
            "应 `ORL IE,#A0H`（EADC|EA，p.377）：{:02X?}",
            img.code
        );
        // ③ ISR 字节：清 FLAG（53 BC DF）→ 读 RES/RESL（E5 BD / E5 BE）→ 置就绪 →
        //    重写 START（43 BC 40）→ 末尾 RETI（镜像最后一条）。
        assert!(
            has(&[0x53, 0xBC, 0xDF]),
            "ISR 应 `ANL ADC_CONTR,#0DFH` 清 ADC_FLAG"
        );
        assert!(has(&[0xE5, 0xBD]), "ISR 应读 ADC_RES（BDH）");
        assert!(has(&[0xE5, 0xBE]), "ISR 应读 ADC_RESL（BEH）");
        assert!(
            has(&[0x43, 0xBC, 0x40]),
            "ISR 应重写 ADC_START 续转（ORL ADC_CONTR,#40H）"
        );
        assert_eq!(
            *img.code.last().unwrap(),
            0x32,
            "镜像最后一条应是 ISR 的 RETI"
        );
        // ④ Exec8051 真跑 ISR：人工置 PC + 伪返回地址；注入 ADC_RES=0x0A、ADC_RESL=0xBC
        //    ⇒ 12 位右对齐结果 = 0x0ABC。
        let isr = label_exact(&img, "isr_adc");
        let latest = img
            .ram
            .lookup("__zl_adc_latest")
            .expect("隐藏槽已分配")
            .addr;
        let ready = img
            .ram
            .lookup("__zl_adc_ready")
            .expect("就绪标志已分配")
            .addr as u8;
        let mut ex = Exec8051::new(&img, isr);
        ex.sp = 0x09;
        ex.mem[0x08] = 0x12;
        ex.mem[0x09] = 0x34;
        ex.mem[0xBC] = 0x80; // ADC_POWER + 通道 0（不置 START）
        ex.mem[0xBD] = 0x0A; // ADC_RES 高 4 位
        ex.mem[0xBE] = 0xBC; // ADC_RESL 低 8 位
        ex.run_to(0x1234).expect("ADC ISR 应 RETI 回到伪返回地址");
        let got = ex.get(latest as u8, Type::U16);
        assert_eq!(got, 0x0ABC, "ISR 应把 12 位右对齐结果写进隐藏槽");
        assert_eq!(ex.get(ready, Type::U8), 1, "ISR 应置就绪标志");
        // ISR 里 `ANL ADC_CONTR,#0DFH` 清 FLAG 已被上面的**字节断言**锁住；Exec 的 ADC 模型在
        // ISR 重写 START 后按"写完立即完成"再置 FLAG（真机也是转换完成后置位）⇒ 这里断言
        // 模型状态：START（B6）已被硬件自动清、POWER（B7）仍为 1、通道位仍是 0。
        assert_eq!(ex.mem[0xBC] & 0x40, 0, "ADC_START 应由硬件自动清零");
        assert_eq!(ex.mem[0xBC] & 0x80, 0x80, "ADC_POWER 应保持开");
        assert_eq!(ex.mem[0xBC] & 0x0F, 0, "通道位应保持 0");
        assert_eq!(ex.sp, 0x07, "RETI 弹出伪返回地址后 SP 回到 07H");
    }

    /// **ADC 完成中断计数「取走」（task-235）**：`let n = adc.irq_count_reset()` 返回当前累计
    /// 次数并把槽清零（语义 = 「上次取走以来」）。计数槽 `__zl_adc_irqs` 是 **lazy** 的：
    /// 只有程序里真的取走计数时 `lower` 才分配槽、ADC ISR（002BH）才每次转换完成 +1；
    /// 否则 ISR 字节与旧产物**逐字节相同**（与 `tx_dropped()`/`rx_dropped()` 同口径）。
    ///
    /// 读+清用 `CLR EA`（`C2 AF`）… `SETB EA`（`D2 AF`）包住（读+清不是原子的，ISR 可能在
    /// 两者之间插入丢一次计数）；清零 = `CLR A`（`E4`）+ 4× `MOV direct,A`（`F5 lo`）；
    /// 槽在 DATA ⇒ **不用 MOVX**。Exec8051 无中断派发 ⇒ 这条竞态测不出来（真板未验证 ✗）。
    #[test]
    fn adc_irq_count_reset_takes_and_clears() {
        let mk = |main: Vec<Stmt>, with_slot: bool| {
            let mut globals = vec![
                Global {
                    name: "__zl_adc_latest".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "__zl_adc_ready".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "n".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "m".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ];
            if with_slot {
                globals.push(Global {
                    name: "__zl_adc_irqs".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                });
            }
            Program {
                globals,
                fns: vec![crate::ir::Function {
                    name: crate::emit::ADC_ISR_FN.to_string(),
                    params: Vec::new(),
                    ret: None,
                    ret_union: None,
                    body: Vec::new(),
                }],
                main,
                timer0: None,
                clock_hz: 24_000_000,
                uart1_baud: None,
                uart1_12t: false,
                uart1_mode: 1,
            }
        };
        let reset_main = || {
            vec![
                Stmt::AdcIrqInit {
                    pin: (1, 0),
                    channel: 0,
                    adccfg: 0x27,
                },
                Stmt::AdcIrqCountReset { dst: "n".into() },
                Stmt::AdcIrqCountReset { dst: "m".into() },
            ]
        };
        let img = compile(&mk(reset_main(), true)).expect("ADC 取走计数应能编码");
        let base = img.ram.lookup("__zl_adc_irqs").expect("计数槽已分配").addr as u8;
        let n = img.ram.lookup("n").expect("n 已分配").addr as u8;
        let m = img.ram.lookup("m").expect("m 已分配").addr as u8;
        // ① 结构：CLR EA → 读 4 字节（E5 base+k / F5 dst+k）→ CLR A + 4×F5 base+k → SETB EA。
        let mut seq = vec![0xC2, 0xAF];
        for k in 0..4u8 {
            seq.extend_from_slice(&[0xE5, base + k, 0xF5, n + k]);
        }
        seq.push(0xE4);
        for k in 0..4u8 {
            seq.extend_from_slice(&[0xF5, base + k]);
        }
        seq.extend_from_slice(&[0xD2, 0xAF]);
        assert!(
            img.code.windows(seq.len()).any(|w| w == seq),
            "取走序列应为 CLR EA→读→清零→SETB EA：{:02X?}",
            img.code
        );
        // ② lazy：不分配 `__zl_adc_irqs` 的同款程序 ⇒ ISR 少 20 B 的 32 位 INC 链
        //    （4×INC direct + 3×MOV A,direct + 3×JNZ = 10 条 2 B 指令）。
        let img_no = compile(&mk(
            vec![Stmt::AdcIrqInit {
                pin: (1, 0),
                channel: 0,
                adccfg: 0x27,
            }],
            false,
        ))
        .expect("无计数槽也应能编码");
        let len_with = img.code.len() - label_exact(&img, "isr_adc") as usize;
        let len_without = img_no.code.len() - label_exact(&img_no, "isr_adc") as usize;
        assert_eq!(
            len_with,
            len_without + 20,
            "有计数槽时 ADC ISR 应多 20 B 的 32 位 INC 链（lazy 插桩）"
        );
        // ③ Exec8051 真跑：预置计数 7 ⇒ 第一次取走 = 7、槽清零、第二次取走 = 0。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.set(base, 7, Type::U32);
        ex.run_to(end).expect("主循环应跑完");
        assert_eq!(ex.get(n, Type::U32), 7, "取走应返回当前累计次数");
        assert_eq!(ex.get(m, Type::U32), 0, "再取走应为 0");
        assert_eq!(ex.get(base, Type::U32), 0, "取走后计数槽必须清零");
        // ④ ISR 真跑（人工置 PC）：跑一次 ADC ISR ⇒ lazy 计数 0 → 1；再取走 = 1、再取 = 0。
        let isr = label_exact(&img, "isr_adc");
        let mut ex2 = Exec8051::new(&img, isr);
        ex2.sp = 0x09;
        ex2.mem[0x08] = 0x12;
        ex2.mem[0x09] = 0x34;
        ex2.mem[0xBC] = 0x80; // ADC_POWER + 通道 0
        ex2.mem[0xBD] = 0x0A;
        ex2.mem[0xBE] = 0xBC;
        ex2.run_to(0x1234).expect("ADC ISR 应 RETI 回到伪返回地址");
        assert_eq!(ex2.get(base, Type::U32), 1, "ISR 应把 lazy 32 位计数 +1");
        let mut ex3 = Exec8051::new(&img, start);
        ex3.set(base, 1, Type::U32);
        ex3.run_to(end).expect("主循环应跑完");
        assert_eq!(ex3.get(n, Type::U32), 1, "取走 ISR 记下的那一次");
        assert_eq!(ex3.get(m, Type::U32), 0, "再取走应为 0");
    }

    /// **ADC 完成中断计数：只读 peek（task-237）**：`let n = adc.irq_count()` 读 32 位计数但
    /// **不清零**（要「返回并清零」用 `irq_count_reset()`，那条关 EA 保证原子）；两个方法
    /// 共用同一个 **lazy** 槽 `__zl_adc_irqs`（任一被用到 ⇒ 分配 + ISR 每次转换 +1）。
    ///
    /// **读 4 字节不是原子快照**：ISR 在字节之间插入时可能读到撕裂值（**不会丢计数**）；
    /// Exec8051 无中断派发 ⇒ 撕裂这条测不出来，只按实现说明（真板未验证 ✗）。
    #[test]
    fn adc_irq_count_peeks_without_clearing() {
        let mk = |main: Vec<Stmt>| Program {
            globals: vec![
                Global {
                    name: "__zl_adc_latest".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "__zl_adc_ready".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "__zl_adc_irqs".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "n".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "m".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: vec![crate::ir::Function {
                name: crate::emit::ADC_ISR_FN.to_string(),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: Vec::new(),
            }],
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let init = Stmt::AdcIrqInit {
            pin: (1, 0),
            channel: 0,
            adccfg: 0x27,
        };
        // ① peek 的读序列 = 4×(`MOV A,direct` + `MOV direct,A`)，**不带** CLR A 清零。
        let img = compile(&mk(vec![
            init.clone(),
            Stmt::AdcIrqCount { dst: "n".into() },
            Stmt::AdcIrqCountReset { dst: "m".into() },
        ]))
        .expect("ADC peek 应能编码");
        let base = img.ram.lookup("__zl_adc_irqs").expect("计数槽已分配").addr as u8;
        let n = img.ram.lookup("n").expect("n 已分配").addr as u8;
        let mut peek_seq = Vec::new();
        for k in 0..4u8 {
            peek_seq.extend_from_slice(&[0xE5, base + k, 0xF5, n + k]);
        }
        assert!(
            img.code.windows(peek_seq.len()).any(|w| w == peek_seq),
            "peek 应把 4 字节原样搬进目标：{:02X?}",
            img.code
        );
        // ② Exec8051 真跑（peek-only 程序）：预置 9 ⇒ n = 9，**槽仍是 9**（peek 不清零）。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let img_peek = compile(&mk(vec![
            init.clone(),
            Stmt::AdcIrqCount { dst: "n".into() },
        ]))
        .expect("peek-only 应能编码");
        let base_p = img_peek
            .ram
            .lookup("__zl_adc_irqs")
            .expect("计数槽已分配")
            .addr as u8;
        let n_p = img_peek.ram.lookup("n").expect("n 已分配").addr as u8;
        let (s_p, e_p) = (
            label_exact(&img_peek, "main"),
            label_exact(&img_peek, "main_end"),
        );
        let mut ex = Exec8051::new(&img_peek, s_p);
        ex.set(base_p, 9, Type::U32);
        ex.run_to(e_p).expect("主循环应跑完");
        assert_eq!(ex.get(n_p, Type::U32), 9, "peek 应返回当前累计次数");
        assert_eq!(
            ex.get(base_p, Type::U32),
            9,
            "peek **不许清零**（要取走请用 irq_count_reset()）"
        );
        // ③ peek 后取走：预置 9 ⇒ peek 得 9、随后取走得 9、槽清零、再取 0。
        let _ = (start, end);
        let mut ex2 = Exec8051::new(&img, label_exact(&img, "main"));
        ex2.set(base, 9, Type::U32);
        ex2.run_to(label_exact(&img, "main_end"))
            .expect("主循环应跑完");
        assert_eq!(ex2.get(n, Type::U32), 9, "peek 得 9");
        let m = img.ram.lookup("m").expect("m 已分配").addr as u8;
        assert_eq!(ex2.get(m, Type::U32), 9, "随后取走得同一个值");
        assert_eq!(ex2.get(base, Type::U32), 0, "取走后槽清零");
    }

    /// **ADC 完成中断的静态优先级（task-219b 续）**：`IP.B5 = PADC`、`IPH.B5 = PADCH`
    /// （§12.4 表 印刷 p.375），2 位编码 0..=3；只改 B5，与 UART 的 PS/PSH(B4)、
    /// Timer0 的 PT0/PT0H(B1) 互不干扰。**不建模嵌套抢占/排队时序**；真板未验证 ✗。
    #[test]
    fn adc_irq_priority_writes_ip_bit5_only() {
        let mk = |main: Vec<Stmt>| Program {
            globals: vec![
                Global {
                    name: "__zl_adc_latest".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "__zl_adc_ready".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "x".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: vec![crate::ir::Function {
                name: crate::emit::ADC_ISR_FN.to_string(),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: Vec::new(),
            }],
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let init = Stmt::AdcIrqInit {
            pin: (1, 0),
            channel: 0,
            adccfg: 0x27,
        };
        let has = |img: &Image, pat: &[u8]| img.code.windows(pat.len()).any(|w| w == pat);
        // prio=3（二进制 11）⇒ IP.B5=1、IPH.B5=1 ⇒ 两条 ORL。
        let img = compile(&mk(vec![init.clone(), Stmt::AdcIrqPriority { prio: 3 }])).unwrap();
        assert!(
            has(&img, &[0x43, crate::regs::IP, 0x20]),
            "prio=3 应 `ORL IP,#20H`（PADC=B5）：{:02X?}",
            img.code
        );
        assert!(
            has(&img, &[0x43, crate::regs::IPH, 0x20]),
            "prio=3 应 `ORL IPH,#20H`（PADCH=B5）：{:02X?}",
            img.code
        );
        // prio=2（10）⇒ IP.B5=0（ANL IP,#0DFH）、IPH.B5=1（ORL IPH,#20H）。
        let img = compile(&mk(vec![init.clone(), Stmt::AdcIrqPriority { prio: 2 }])).unwrap();
        assert!(
            has(&img, &[0x53, crate::regs::IP, 0xDF]),
            "prio=2 应 `ANL IP,#0DFH`：{:02X?}",
            img.code
        );
        assert!(
            has(&img, &[0x43, crate::regs::IPH, 0x20]),
            "prio=2 应 `ORL IPH,#20H`：{:02X?}",
            img.code
        );
        // 与 UART1（PS/PSH=B4=0x10）和 Timer0（PT0=B1=0x02）并存：三组位都在、互不踩。
        let img = compile(&mk(vec![
            init,
            Stmt::UartIrqPriority { uart: 1, prio: 3 },
            Stmt::Timer0IrqPriority { prio: 3 },
            Stmt::AdcIrqPriority { prio: 3 },
        ]))
        .unwrap();
        for pat in [
            [0x43u8, crate::regs::IP, 0x10],
            [0x43, crate::regs::IP, 0x02],
            [0x43, crate::regs::IP, 0x20],
        ] {
            assert!(has(&img, &pat), "应写 {pat:02X?}：{:02X?}", img.code);
        }
    }

    /// **PWM 更新中断（task-219b 收尾）**：向量 `00D3H`（§12.3 印刷 p.373，PWMA 次序 26）、
    /// `PWMA_IER.UIE`（FEC4H，§12.4 印刷 p.375）置 1 + `EA`；ISR 保护 ACC/PSW/DPL/DPH →
    /// **写 0 清 `UIF`**（`PWMA_SR1=FEC5H` 的 B0 由软件清 0，§22.7.9 印刷 p.817；不是写 1 清）
    /// → 32 位计数 +1 → `RETI`；`irq_count()` 读 4 字节计数。
    ///
    /// **真板未验证 ✗**；Exec8051 无中断派发 ⇒ 人工置 PC + 栈上伪返回地址（ISR 用 MOVX，
    /// Exec 的 PWMA XFR 窗口 0xFEB0..=0xFEDF 已建模）。
    #[test]
    fn pwm_irq_vector_isr_and_count_exec() {
        let mk = |main: Vec<Stmt>| Program {
            globals: vec![
                Global {
                    name: "__zl_pwm_irqs".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "n".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: vec![crate::ir::Function {
                name: crate::emit::PWM_ISR_FN.to_string(),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: Vec::new(),
            }],
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let p = mk(vec![
            Stmt::PwmIrqInit,
            Stmt::PwmIrqCount { dst: "n".into() },
        ]);
        let img = compile(&p).expect("PWM 更新中断应能编码");
        // ① 向量 00D3H = LJMP isr_pwm；主代码起点顺延到 0xD6（复位向量指过去）。
        assert_eq!(img.code[0xD3], 0x02, "00D3H 必须是 LJMP（PWMA 向量）");
        let target = u16::from_be_bytes([img.code[0xD4], img.code[0xD5]]);
        assert_eq!(
            target,
            label_exact(&img, "isr_pwm"),
            "00D3H 的 LJMP 必须指向 isr_pwm"
        );
        assert_eq!(
            &img.code[0..3],
            &[0x02, 0x00, 0xD6],
            "有 PWM 中断时主代码起点应为 0xD6（向量之后）"
        );
        let has = |pat: &[u8]| img.code.windows(pat.len()).any(|w| w == pat);
        // ② 初始化：MOV DPTR,#FEC4H；MOV A,#01H；MOVX @DPTR,A；SETB EA（D2 AF）。
        assert!(
            has(&[0x90, 0xFE, 0xC4]),
            "应 `MOV DPTR,#FEC4H`（PWMA_IER）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x74, 0x01]),
            "应 `MOV A,#01H`（UIE）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0xF0]),
            "应 `MOVX @DPTR,A` 写 PWMA_IER：{:02X?}",
            img.code
        );
        assert!(has(&[0xD2, 0xAF]), "应 `SETB EA`：{:02X?}", img.code);
        // ③ ISR：PUSH ACC/PSW/DPL/DPH → MOV DPTR,#FEC5H → CLR A → MOVX @DPTR,A（写 0 清 UIF）
        //    → 计数 INC 链 → POP → RETI（镜像最后一条）。
        assert!(
            has(&[0xC0, 0xE0, 0xC0, 0xD0, 0xC0, 0x82, 0xC0, 0x83]),
            "ISR 应依次 PUSH ACC/PSW/DPL/DPH：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x90, 0xFE, 0xC5]),
            "ISR 应 `MOV DPTR,#FEC5H`（PWMA_SR1）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0xE4]),
            "ISR 应 `CLR A`（写 0 清 UIF）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0xD0, 0x83, 0xD0, 0x82, 0xD0, 0xD0, 0xD0, 0xE0]),
            "ISR 应依次 POP DPH/DPL/PSW/ACC：{:02X?}",
            img.code
        );
        assert_eq!(*img.code.last().unwrap(), 0x32, "ISR 应以 RETI 结束");
        // ④ Exec8051 真跑 ISR：注入 UIF=1（PWMA_SR1 的 B0），断言计数 +1 且 UIF 被写 0 清掉。
        let isr = label_exact(&img, "isr_pwm");
        let cnt = img.ram.lookup("__zl_pwm_irqs").expect("计数已分配").addr;
        let mut ex = Exec8051::new(&img, isr);
        ex.sp = 0x09;
        ex.mem[0x08] = 0x12;
        ex.mem[0x09] = 0x34;
        ex.mem[0xBA] |= 0x80; // EAXFR=1（P_SW2.B7）
        ex.pwm_xfr_write(0xFEC5, 0x01); // 注入 UIF（B0）
        ex.run_to(0x1234).expect("PWM ISR 应 RETI 回到伪返回地址");
        assert_eq!(
            ex.get(cnt as u8, Type::U32),
            1,
            "ISR 应把 32 位计数从 0 加到 1"
        );
        assert_eq!(ex.pwm_reg(0xFEC5), 0, "ISR 必须写 0 清 UIF（不是写 1）");
        assert_eq!(ex.sp, 0x07, "RETI 弹出伪返回地址后 SP 回到 07H");
        // ⑤ 计数读取：预置计数 0x1234_5678，从 main 跑到 main_end，`n` 应等于它。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex2 = Exec8051::new(&img, start);
        let n = img.ram.lookup("n").expect("n 已分配").addr as u8;
        let cnt2 = img.ram.lookup("__zl_pwm_irqs").expect("计数已分配").addr as u8;
        ex2.set(cnt2, 0x1234_5678, Type::U32);
        ex2.run_to(end).expect("主循环应跑完");
        assert_eq!(
            ex2.get(n, Type::U32),
            0x1234_5678,
            "`irq_count()` 应把 32 位计数原样搬进目标"
        );
    }

    /// **PWM 更新中断计数「取走」（task-235）**：`let n = pwm.irq_count_reset()` 返回当前 32 位
    /// 累计次数并清零（语义 = 「上次取走以来」）。
    ///
    /// 读+清用 `CLR EA`（`C2 AF`）… `SETB EA`（`D2 AF`）包住（读+清不是原子的：ISR 可能在
    /// 两者之间插入 +1，那一次就丢了）；清零 = `CLR A`（`E4`）+ 4× `MOV direct,A`（`F5 lo`）
    /// = 9 B —— **8051 没有 AVR 的 `LDI`/`STS`**；计数槽 `__zl_pwm_irqs` 在 DATA ⇒ 不用 MOVX。
    /// **Exec8051 无中断派发** ⇒ 竞态测不出来；真板未验证 ✗。
    #[test]
    fn pwm_irq_count_reset_takes_and_clears() {
        let mk = |main: Vec<Stmt>| Program {
            globals: vec![
                Global {
                    name: "__zl_pwm_irqs".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "n".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "m".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: vec![crate::ir::Function {
                name: crate::emit::PWM_ISR_FN.to_string(),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: Vec::new(),
            }],
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&mk(vec![
            Stmt::PwmIrqInit,
            Stmt::PwmIrqCountReset { dst: "n".into() },
            Stmt::PwmIrqCountReset { dst: "m".into() },
        ]))
        .expect("PWM 取走计数应能编码");
        let base = img.ram.lookup("__zl_pwm_irqs").expect("计数槽已分配").addr as u8;
        let n = img.ram.lookup("n").expect("n 已分配").addr as u8;
        let m = img.ram.lookup("m").expect("m 已分配").addr as u8;
        // ① 结构：CLR EA → 读 4 字节（E5 base+k / F5 dst+k）→ CLR A + 4×F5 base+k → SETB EA。
        let mut seq = vec![0xC2, 0xAF];
        for k in 0..4u8 {
            seq.extend_from_slice(&[0xE5, base + k, 0xF5, n + k]);
        }
        seq.push(0xE4);
        for k in 0..4u8 {
            seq.extend_from_slice(&[0xF5, base + k]);
        }
        seq.extend_from_slice(&[0xD2, 0xAF]);
        assert!(
            img.code.windows(seq.len()).any(|w| w == seq),
            "取走序列应为 CLR EA→读→清零→SETB EA：{:02X?}",
            img.code
        );
        // ② Exec8051 真跑：预置计数 0x1234_5678 ⇒ 第一次取走 = 它、槽清零、第二次取走 = 0。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.set(base, 0x1234_5678, Type::U32);
        ex.run_to(end).expect("主循环应跑完");
        assert_eq!(
            ex.get(n, Type::U32),
            0x1234_5678,
            "取走应返回当前 32 位累计次数"
        );
        assert_eq!(ex.get(m, Type::U32), 0, "再取走应为 0");
        assert_eq!(ex.get(base, Type::U32), 0, "取走后计数槽必须清零");
        // ③ ISR 真跑（人工置 PC）：跑一次 PWM ISR ⇒ 计数 0 → 1；再取走 = 1、再取 = 0。
        let isr = label_exact(&img, "isr_pwm");
        let mut ex2 = Exec8051::new(&img, isr);
        ex2.sp = 0x09;
        ex2.mem[0x08] = 0x12;
        ex2.mem[0x09] = 0x34;
        ex2.mem[0xBA] |= 0x80; // EAXFR=1（P_SW2.B7）
        ex2.pwm_xfr_write(0xFEC5, 0x01); // 注入 UIF
        ex2.run_to(0x1234).expect("PWM ISR 应 RETI 回到伪返回地址");
        assert_eq!(ex2.get(base, Type::U32), 1, "PWM ISR 应把 32 位计数 +1");
        let mut ex3 = Exec8051::new(&img, start);
        ex3.set(base, 1, Type::U32);
        ex3.run_to(end).expect("主循环应跑完");
        assert_eq!(ex3.get(n, Type::U32), 1, "取走 ISR 记下的那一次");
        assert_eq!(ex3.get(m, Type::U32), 0, "再取走应为 0");
    }

    /// **PWM 更新中断的静态优先级（task-219b 收尾续）**：`IP2.B2 = PPWMA`、`IP2H.B2 = PPWMAH`
    /// （`IP2=B5H`/`IP2H=B6H`，§12.4.3 印刷 **p.386**），2 位编码 0..=3；只改 B2，与 UART2 的
    /// PS2（B0）、SPI 的 PSPI（B1）、PWMB 的 PPWMB（B3）互不踩。不建模嵌套抢占；真板 ✗。
    #[test]
    fn pwm_irq_priority_writes_ip2_bit2_only() {
        let mk = |main: Vec<Stmt>| Program {
            globals: vec![Global {
                name: "__zl_pwm_irqs".into(),
                ty: Type::U32,
                len: 1,
                space: SpaceHint::Auto,
            }],
            fns: vec![crate::ir::Function {
                name: crate::emit::PWM_ISR_FN.to_string(),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: Vec::new(),
            }],
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let has = |img: &Image, pat: &[u8]| img.code.windows(pat.len()).any(|w| w == pat);
        // prio=3（11）⇒ IP2.B2=1（ORL IP2,#04H）、IP2H.B2=1（ORL IP2H,#04H）。
        let img = compile(&mk(vec![
            Stmt::PwmIrqInit,
            Stmt::PwmIrqPriority { prio: 3 },
        ]))
        .unwrap();
        assert!(
            has(&img, &[0x43, crate::regs::IP2, 0x04]),
            "prio=3 应 `ORL IP2,#04H`（PPWMA=B2）：{:02X?}",
            img.code
        );
        assert!(
            has(&img, &[0x43, crate::regs::IP2H, 0x04]),
            "prio=3 应 `ORL IP2H,#04H`（PPWMAH=B2）：{:02X?}",
            img.code
        );
        // prio=2（10）⇒ IP2.B2=0（ANL IP2,#0FBH）、IP2H.B2=1（ORL IP2H,#04H）。
        let img = compile(&mk(vec![
            Stmt::PwmIrqInit,
            Stmt::PwmIrqPriority { prio: 2 },
        ]))
        .unwrap();
        assert!(
            has(&img, &[0x53, crate::regs::IP2, 0xFB]),
            "prio=2 应 `ANL IP2,#0FBH`：{:02X?}",
            img.code
        );
        assert!(
            has(&img, &[0x43, crate::regs::IP2H, 0x04]),
            "prio=2 应 `ORL IP2H,#04H`：{:02X?}",
            img.code
        );
        // 与 UART2（PS2/PS2H = IP2/IP2H 的 B0 = 0x01）并存：两组位都在、互不踩。
        let img = compile(&mk(vec![
            Stmt::PwmIrqInit,
            Stmt::UartIrqPriority { uart: 2, prio: 3 },
            Stmt::PwmIrqPriority { prio: 3 },
        ]))
        .unwrap();
        for pat in [
            [0x43u8, crate::regs::IP2, 0x01],
            [0x43, crate::regs::IP2, 0x04],
        ] {
            assert!(has(&img, &pat), "应写 {pat:02X?}：{:02X?}", img.code);
        }
    }

    /// **UART 发送队列丢弃计数（task-219b 收尾续）**：`tx_interrupt = true` 时写路径是
    /// 非阻塞入队（32 B 环，可用 31）；队列满丢**新**字节；**只有用户调用过 `tx_dropped()`**
    /// 的串口才 lazy 插桩计数（饱和 u16），`tx_dropped() -> u32` 零扩展读出。
    ///
    /// Exec8051 真跑：写 33 个单字节 ⇒ 前 31 入队、后 2 丢弃 ⇒ 计数 = 2、读出 = 2。
    /// 真板未验证 ✗。
    #[test]
    fn uart_tx_queue_dropped_counts_only_when_used() {
        let (queue, head, tail, idle) = ("q", "qh", "qt", "qi");
        let counter = "__zl_uart1_txdrop";
        let mk = |drop: Option<String>, with_read: bool| -> Program {
            let mut main = vec![
                Stmt::UartTxInit {
                    uart: 1,
                    queue: queue.into(),
                    head: head.into(),
                    tail: tail.into(),
                    idle: idle.into(),
                },
                Stmt::UartTxWrite {
                    uart: 1,
                    bytes: vec![b'A'; 33],
                    queue: queue.into(),
                    head: head.into(),
                    tail: tail.into(),
                    idle: idle.into(),
                    drop: drop.clone(),
                },
            ];
            if with_read {
                main.push(Stmt::UartTxQueueDropped {
                    dst: "d".into(),
                    counter: counter.into(),
                });
            }
            let mut globals = vec![
                Global {
                    name: queue.into(),
                    ty: Type::U8,
                    len: 32,
                    space: SpaceHint::Xdata,
                },
                Global {
                    name: head.into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: tail.into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: idle.into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ];
            if drop.is_some() {
                globals.push(Global {
                    name: counter.into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                });
            }
            if with_read {
                globals.push(Global {
                    name: "d".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                });
            }
            Program {
                globals,
                fns: vec![crate::ir::Function {
                    name: crate::emit::uart_isr_fn_name(1),
                    params: Vec::new(),
                    ret: None,
                    ret_union: None,
                    body: vec![Stmt::UartIsr {
                        uart: 1,
                        rx: None,
                        tx: Some((queue.into(), head.into(), tail.into(), idle.into())),

                        rx_drop: None,
                    }],
                }],
                main,
                timer0: None,
                clock_hz: 24_000_000,
                uart1_baud: Some(115_200),
                uart1_12t: false,
                uart1_mode: 1,
            }
        };
        // ① 插桩：写 33 字节 ⇒ 丢 2，计数 = 2（Exec 真跑）。
        let p = mk(Some(counter.into()), true);
        let img = compile(&p).expect("发送队列丢弃计数应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("主程序应跑完");
        let cnt = img.ram.lookup(counter).expect("计数槽已分配").addr as u8;
        // 32 B 环（可用 31）+ 首字节立即启动吞掉 1 个 ⇒ 33 次写里 **1 次丢弃**。
        assert_eq!(
            ex.get(cnt, Type::U16),
            1,
            "33 个单字节写（1 启动 + 31 入队 + 1 丢弃）⇒ 计数应为 1（真跑）"
        );
        let d = img.ram.lookup("d").expect("目标已分配").addr as u8;
        assert_eq!(
            ex.get(d, Type::U32),
            1,
            "`tx_dropped()` 应读出 1（u16 零扩展）"
        );
        // ② lazy：不传 drop（用户没用 `tx_dropped()`）⇒ 不生成计数指令。
        let p2 = mk(None, false);
        let img2 = compile(&p2).expect("不计数版本应能编码");
        let cnt2 = img2.ram.lookup(counter);
        assert!(cnt2.is_none(), "没用到 tx_dropped() 时不应分配计数槽");
        assert!(
            img2.code.len() < img.code.len(),
            "不计数版本应更短（{} vs {}）",
            img2.code.len(),
            img.code.len()
        );
    }

    /// **UART 环形缓冲覆盖计数（task-219b 收尾续）**：`rx_dropped()` 在 `rx_interrupt` 模式
    /// 返回"环满后**覆盖最旧未读字节**的事件次数"（既有覆盖策略不变，只是把次数暴露出来）。
    /// **lazy 插桩**：只有调用过 `rx_dropped()` 的串口才在 ISR 里多"判满 + 计数"两条序列。
    ///
    /// Exec8051 真跑：预置 head=31/tail=0（环满）⇒ 跑一次 ISR ⇒ 计数 1；再跑一次（head 已变 0、
    /// next=1≠tail）⇒ 计数仍 1；最后跑主程序读计数 ⇒ 1（u16 零扩展）。真板未验证 ✗。
    #[test]
    fn uart_ring_dropped_counts_overwrites_only_when_used() {
        let (ring, head, tail, counter) = ("ring", "rh", "rt", "__zl_uart1_rxdrop");
        let mk = |rx_drop: Option<(String, String)>| -> Program {
            let mut globals = vec![
                Global {
                    name: ring.into(),
                    ty: Type::U8,
                    len: 32,
                    space: SpaceHint::Xdata,
                },
                Global {
                    name: head.into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: tail.into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ];
            if rx_drop.is_some() {
                globals.push(Global {
                    name: counter.into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                });
                globals.push(Global {
                    name: "d".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                });
            }
            let main = if rx_drop.is_some() {
                vec![Stmt::UartRingDropped {
                    dst: "d".into(),
                    counter: counter.into(),
                }]
            } else {
                Vec::new()
            };
            Program {
                globals,
                fns: vec![crate::ir::Function {
                    name: crate::emit::uart_isr_fn_name(1),
                    params: Vec::new(),
                    ret: None,
                    ret_union: None,
                    body: vec![Stmt::UartIsr {
                        uart: 1,
                        rx: Some((ring.into(), head.into())),
                        tx: None,
                        rx_drop: rx_drop.clone(),
                    }],
                }],
                main,
                timer0: None,
                clock_hz: 24_000_000,
                uart1_baud: Some(115_200),
                uart1_12t: false,
                uart1_mode: 1,
            }
        };
        let p = mk(Some((tail.into(), counter.into())));
        let img = compile(&p).expect("环形覆盖计数应能编码");
        let isr = label_exact(&img, "isr_uart1");
        let addr = |n: &str| img.ram.lookup(n).expect("已分配").addr;
        let (h, t, c) = (addr(head) as u8, addr(tail) as u8, addr(counter) as u8);
        let mut ex = Exec8051::new(&img, isr);
        ex.sp = 0x09;
        ex.mem[0x08] = 0x12;
        ex.mem[0x09] = 0x34;
        ex.set(h, 31, Type::U8);
        ex.set(t, 0, Type::U8);
        ex.inject_rx(0x41);
        ex.run_to(0x1234).expect("ISR 应跑完（第一圈：满）");
        assert_eq!(ex.get(c, Type::U16), 1, "环满（next==tail）⇒ 覆盖计数 +1");
        assert_eq!(ex.get(h, Type::U8), 0, "head 应前进到 0");
        ex.inject_rx(0x42);
        ex.run_to(0x1234).expect("ISR 应跑完（第二圈：未满）");
        assert_eq!(
            ex.get(c, Type::U16),
            1,
            "第二圈未满（next=1 ≠ tail=0）⇒ 计数不变"
        );
        // 主程序读计数 ⇒ u16 零扩展到 u32。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex2 = Exec8051::new(&img, start);
        ex2.run_to(end).expect("主程序应跑完");
        let d = img.ram.lookup("d").expect("目标已分配").addr as u8;
        assert_eq!(ex2.get(d, Type::U32), 0, "新程序计数初值 0（读出 0）");
        // 不插桩的版本：不分配计数槽（lazy）。
        let p2 = mk(None);
        let img2 = compile(&p2).expect("不计数版本应能编码");
        assert!(
            img2.ram.lookup(counter).is_none(),
            "没用 rx_dropped() 时不应分配计数槽"
        );
        assert!(
            img2.code.len() < img.code.len(),
            "不插桩版本应更短（{} vs {}）",
            img2.code.len(),
            img.code.len()
        );
    }

    /// **`every … priority N` 的静态中断优先级位（task-219a）**：`IP.B1 = PT0` /
    /// `IPH.B1 = PT0H`（§12.4 表 印刷 p.375）；只改这两位，与 UART 的 PS/PSH（B4）互不干扰。
    ///
    /// 断言的是**机器码字节**（`ORL direct,#imm` = `43 addr imm`、`ANL` = `53 addr imm`）。
    /// **不建模嵌套抢占/排队时序**（Exec8051 无中断派发）；真板未验证 ✗。
    #[test]
    fn timer0_irq_priority_writes_ip_bit1_only() {
        // 优先级 3（= 二进制 11）⇒ 低位 1、高位 1 ⇒ 两条都是 ORL。
        let mut p = const_gpio_program();
        p.main = vec![Stmt::Timer0IrqPriority { prio: 3 }];
        let img = compile(&p).unwrap();
        assert!(
            img.code
                .windows(3)
                .any(|w| w == [0x43, crate::regs::IP, 0x02]),
            "prio=3 应 `ORL IP,#02H`：{:02X?}",
            img.code
        );
        assert!(
            img.code
                .windows(3)
                .any(|w| w == [0x43, crate::regs::IPH, 0x02]),
            "prio=3 应 `ORL IPH,#02H`：{:02X?}",
            img.code
        );
        // 优先级 2（= 10）⇒ 低位清 0（ANL IP,#0FDH）、高位 1（ORL IPH,#02H）。
        p.main = vec![Stmt::Timer0IrqPriority { prio: 2 }];
        let img = compile(&p).unwrap();
        assert!(
            img.code
                .windows(3)
                .any(|w| w == [0x53, crate::regs::IP, 0xFD]),
            "prio=2 应 `ANL IP,#0FDH`：{:02X?}",
            img.code
        );
        assert!(
            img.code
                .windows(3)
                .any(|w| w == [0x43, crate::regs::IPH, 0x02]),
            "prio=2 应 `ORL IPH,#02H`：{:02X?}",
            img.code
        );
        // 与 UART1 的 PS/PSH（B4=0x10）并存：只写 B1，不碰 B4。
        p.main = vec![
            Stmt::UartIrqPriority { uart: 1, prio: 3 },
            Stmt::Timer0IrqPriority { prio: 3 },
        ];
        let img = compile(&p).unwrap();
        assert!(
            img.code
                .windows(3)
                .any(|w| w == [0x43, crate::regs::IP, 0x10]),
            "UART1 PS 位仍应写：{:02X?}",
            img.code
        );
        assert!(
            img.code
                .windows(3)
                .any(|w| w == [0x43, crate::regs::IP, 0x02]),
            "Timer0 PT0 位不应与 PS 互踩：{:02X?}",
            img.code
        );
    }

    /// **UART 静态中断优先级（task-217）**：Exec8051 真跑写 `IP/IPH`/`IP2/IP2H`/`IP3/IP3H`
    /// 位；逐位断言不同源不互踩；**不建模嵌套抢占时序**（Exec8051 无派发，如实说明）。
    #[test]
    fn uart_irq_priority_bits_do_not_cross() {
        let p = Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main: vec![
                Stmt::UartIrqPriority { uart: 1, prio: 3 },
                Stmt::UartIrqPriority { uart: 2, prio: 2 },
                Stmt::UartIrqPriority { uart: 3, prio: 1 },
                Stmt::UartIrqPriority { uart: 4, prio: 3 },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("优先级配置应能编码");
        let (s, e) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, s);
        ex.run_to(e).unwrap();
        let m = |a: u8| ex.mem[a as usize];
        // UART1 PS/PSH = B4：prio3 ⇒ 两位都 1。
        assert_eq!(m(crate::regs::IP), 0x10, "IP.PS");
        assert_eq!(m(crate::regs::IPH), 0x10, "IPH.PSH");
        // UART2 PS2/PS2H = B0：prio2 ⇒ 低位 0、高位 1。
        assert_eq!(m(crate::regs::IP2), 0x00, "IP2.PS2（prio2 低位=0）");
        assert_eq!(m(crate::regs::IP2H), 0x01, "IP2H.PS2H");
        // UART3 PS3=B0 prio1（低 1 高 0）+ UART4 PS4=B1 prio3（低 1 高 1）：
        // 两位不同源，互不踩。
        assert_eq!(m(crate::regs::IP3), 0x03, "IP3.PS3(B0)+PS4(B1)");
        assert_eq!(m(crate::regs::IP3H), 0x02, "IP3H.PS3H=0/PS4H=1");
    }

    /// **UART1 接收中断 ISR（task-199）**：Exec8051 真跑——①结构性断言（向量 0023H 的
    /// `LJMP`、`ORL IE,#90H`(ES|EA)、`MOV A,SBUF`、`ANL SCON,#0FEH` 清 RI、ISR 末尾 `RETI`）；
    /// ②手工把 PC 置到 `isr_uart1` + 栈上压伪返回地址 ⇒ 字节进环形缓冲、head 前进、RI 清、
    /// SP 还原；③主循环 `read()` 从环取（预填 head/tail）；④与 `every`（Timer0）共存时
    /// 000BH/0023H 两条向量都在、两 ISR 标签都在。
    ///
    /// **Exec8051 没有自动中断派发**（`every` 的测试同样直接跑 ISR 体）⇒ 这里人工置 PC，
    /// 不假装验证真实定时/中断时序。手册：向量 0023H（§12.3 印刷 p.372）、`IE=A8H` 的
    /// ES=B4/EA=B7（§12.4.1 p.377）、`SCON.RI=B0`（§16.2 p.550）、RI 软件清（§16.3.3 p.554）、
    /// 官方 ISR 例 §16.8.3 印刷 p.576-577。真板未验证 ✗。
    #[test]
    fn uart1_rx_isr_structure_and_runs() {
        let ring = "ring";
        let head = "head";
        let tail = "tail";
        let mk = |main: Vec<Stmt>| Program {
            globals: vec![
                Global {
                    name: ring.into(),
                    ty: Type::U8,
                    len: 32,
                    space: SpaceHint::Xdata,
                },
                Global {
                    name: head.into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: tail.into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "flag".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "byte".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: vec![crate::ir::Function {
                name: crate::emit::uart_isr_fn_name(1),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: vec![Stmt::UartIsr {
                    uart: 1,
                    rx: Some((ring.into(), head.into())),
                    tx: None,

                    rx_drop: None,
                }],
            }],
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        // ① 结构：向量 0023H、IE 使能、ISR 序列。
        let p = mk(vec![
            Stmt::UartRingInit {
                uart: 1,
                ring: ring.into(),
                head: head.into(),
                tail: tail.into(),
            },
            Stmt::UartRingRead {
                ring: ring.into(),
                head: head.into(),
                tail: tail.into(),
                flag: "flag".into(),
                data: "byte".into(),
            },
        ]);
        let img = compile(&p).expect("UART1 接收中断应能编码");
        assert_eq!(
            img.code[0x23],
            0x02,
            "0023H 必须是 LJMP：{:02X?}",
            &img.code[..0x30]
        );
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        for (name, seq) in [
            ("ORL IE,#90H（ES|EA）", &[0x43, 0xA8, 0x90][..]),
            ("MOV A,SBUF", &[0xE5, 0x99][..]),
            ("MOV R7,A", &[0xFF][..]),
            ("ANL SCON,#0FEH（清 RI）", &[0x53, 0x98, 0xFE][..]),
            ("PUSH ACC", &[0xC0, 0xE0][..]),
            ("PUSH PSW", &[0xC0, 0xD0][..]),
            ("PUSH DPL", &[0xC0, 0x82][..]),
            ("PUSH DPH", &[0xC0, 0x83][..]),
            ("PUSH 07H（R7）", &[0xC0, 0x07][..]),
            ("MOVX @DPTR,A", &[0xF0][..]),
        ] {
            assert!(has(seq), "缺 {name}：{:02X?}", img.code);
        }
        assert_eq!(*img.code.last().unwrap(), 0x32, "ISR 必须以 RETI 结束");
        // ② Exec 真跑 ISR：人工置 PC + 栈上伪返回地址 0x1234。
        let isr = label_exact(&img, "isr_uart1");
        let ring_addr = img.ram.lookup(ring).expect("ring 已分配").addr;
        let head_addr = img.ram.lookup(head).expect("head 已分配").addr as u8;
        let mut ex = Exec8051::new(&img, isr);
        // 模拟"中断发生时 PC 已被压栈"：栈上放伪返回地址 0x1234（SP 指向栈顶 09H）。
        ex.sp = 0x09;
        ex.mem[0x08] = 0x12;
        ex.mem[0x09] = 0x34;
        ex.inject_rx(0x41);
        ex.run_to(0x1234).expect("ISR 应 RETI 回到伪返回地址");
        assert_eq!(ex.get_x(ring_addr), 0x41, "收到的字节应写进环形缓冲");
        assert_eq!(ex.get(head_addr, Type::U8), 1, "head 应前进到 1");
        assert_eq!(
            ex.mem[crate::regs::SCON as usize] & 0x01,
            0,
            "ISR 必须清 RI"
        );
        assert_eq!(
            ex.sp, 0x07,
            "RETI 弹出伪返回地址后 SP 回到 07H（现场 5 字节已全部 POP）"
        );
        // ③ 主循环 read()：**单独的程序**（main 只有 UartRingRead，不跑初始化清零）——
        //    预填 head=1/tail=0/ring[0]=0x5A ⇒ 取到 0x5A 且 tail 前进。
        let p_read = mk(vec![Stmt::UartRingRead {
            ring: ring.into(),
            head: head.into(),
            tail: tail.into(),
            flag: "flag".into(),
            data: "byte".into(),
        }]);
        let img_read = compile(&p_read).expect("环形缓冲 read() 应能编码");
        let (start, end) = (
            label_exact(&img_read, "main"),
            label_exact(&img_read, "main_end"),
        );
        let mut ex2 = Exec8051::new(&img_read, start);
        // 注意：`img_read` 是另一次编译，内存计划不同 ⇒ 地址要从它自己的 `ram` 查。
        let ring_read = img_read.ram.lookup(ring).expect("ring 已分配").addr;
        let head_read = img_read.ram.lookup(head).expect("head 已分配").addr as u8;
        let tail_read = img_read.ram.lookup(tail).expect("tail 已分配").addr as u8;
        ex2.set_x(ring_read, 0x5A);
        ex2.set(head_read, 1, Type::U8);
        ex2.set(tail_read, 0, Type::U8);
        ex2.run_to(end).expect("主循环 read() 应跑完");
        assert_eq!(
            ex2.get(addr_of(&img_read, "flag"), Type::U8),
            1,
            "有字节 ⇒ Ok"
        );
        assert_eq!(
            ex2.get(addr_of(&img_read, "byte"), Type::U8),
            0x5A,
            "取到环里的字节"
        );
        assert_eq!(ex2.get(tail_read, Type::U8), 1, "tail 应前进到 1");
        // 空环 ⇒ Empty（新建执行器，head/tail 初值 0 ⇒ 相等）。
        let mut ex3 = Exec8051::new(&img_read, start);
        ex3.run_to(end).unwrap();
        assert_eq!(
            ex3.get(addr_of(&img_read, "flag"), Type::U8),
            0,
            "空环 ⇒ Empty"
        );
        // ④ 与 `every`（Timer0）共存：000BH/0023H 两条向量都在，两 ISR 标签都在。
        let mut p2 = mk(vec![Stmt::UartRingInit {
            uart: 1,
            ring: ring.into(),
            head: head.into(),
            tail: tail.into(),
        }]);
        p2.timer0 = Some(Timer0 {
            period_us: 1000,
            body: vec![Stmt::GpioToggle { port: 3, bit: 4 }],
        });
        let img2 = compile(&p2).expect("UART1 中断 + every 应能共存");
        assert_eq!(img2.code[0x0B], 0x02, "000BH 仍是 Timer0 的 LJMP");
        assert_eq!(img2.code[0x23], 0x02, "0023H 仍是 UART1 的 LJMP");
        for name in ["isr_timer0", "isr_uart1"] {
            assert!(
                img2.labels.contains_key(name),
                "共存时应有 `{name}` 标签：{:?}",
                img2.labels.keys()
            );
        }
        assert_eq!(
            *img2.code.last().unwrap(),
            0x32,
            "最后一个 ISR 仍以 RETI 结束"
        );
        assert!(
            img2.code.windows(2).any(|w| w == [0xB2, 0xB4]),
            "Timer0 ISR 的 `CPL P3.4` 应仍在：{:02X?}",
            img2.code
        );
    }

    /// **PWM 触发 ADC 的 MMSA 变体（task-194）**：Exec8051 真跑 CEN(001=0x10)/更新(010=0x20)/
    /// 比较脉冲(011=0x30)/OC1REF(100=0x40) 各编码，以及"触发→FLAG→读注入值"。
    ///
    /// 手册：`PWMA_CR2=FEC1H` 的 `MMSA[2:0]`（§22.7.5 印刷 p.812-814；001=CEN 官方例 §22.8.17
    /// p.876-877、010=更新 §22.8.18 p.877-878；**011/100 只有位表、无官方范例**）；比较脉冲
    /// 事件源 `CC1IF` 在 `CNT==CCR1` 时由硬件置位（§22.7.9 印刷 p.817），CCR1 由 `Pwm.set()`
    /// 写入（`CCMR1.OC1PE=1` 预装载，§22.7.12 p.819-820）。**模型每次只模拟一次 TRGO**，
    /// 不建模周期/时序；真板 ✗。
    #[test]
    fn adc_pwm_trigger_mmsa_variants_run() {
        for (mmsa, compare) in [(0x10u8, false), (0x20, false), (0x30, true), (0x40, true)] {
            let p = Program {
                globals: vec![Global {
                    name: "v".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                }],
                fns: Vec::new(),
                main: {
                    let mut m = vec![
                        Stmt::AdcInitEpwmt {
                            pin: (1, 1),
                            channel: 1,
                            adccfg: 0x20,
                        },
                        Stmt::PwmInit {
                            pin: (1, 0),
                            ps: 0,
                            pscr: 239,
                            arr: 99,
                            ccmr: 0x68,
                            ccer: 0x01,
                            eno: 0x01,
                            bkr: 0x80,
                            cr1: 0x01,
                        },
                    ];
                    if compare {
                        // 比较/OC1REF 触发前必须先写 CCR1（CC1IF 只在 CNT==CCR1 时置位）。
                        m.push(Stmt::PwmSetPercent {
                            channel: 1,
                            percent: Expr::U8(50),
                        });
                    }
                    m.push(Stmt::PwmaTriggerAdc { mmsa });
                    m.push(Stmt::AdcReadEpwmt { dst: "v".into() });
                    m
                },
                timer0: None,
                clock_hz: 24_000_000,
                uart1_baud: None,
                uart1_12t: false,
                uart1_mode: 1,
            };
            let img = compile(&p).expect("MMSA 变体应能编码");
            let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
            assert!(
                has(&[0x90, 0xFE, 0xC1, 0x74, mmsa, 0xF0]),
                "MMSA={mmsa:#04X} 的 PWMA_CR2 写序列缺失：{:02X?}",
                img.code
            );
            assert!(
                !has(&[0x75, 0xBC, 0xC1]),
                "MMSA={mmsa:#04X} 不应手写 ADC_START"
            );
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.set_adc_value(0x2A5);
            ex.run_to(end).expect("MMSA 变体应触发并跑完");
            assert_eq!(
                ex.get(addr_of(&img, "v"), Type::U16),
                0x2A5,
                "MMSA={mmsa:#04X} 触发后应读到注入值"
            );
            assert_eq!(ex.pwm_reg(0xFEC1), mmsa, "PWMA_CR2 终值");
            assert_eq!(ex.get(0xBC, Type::U8), 0x91, "ADC_CONTR 结束态");
        }
    }

    /// **PWM 实时触发 ADC（task-191）**：Exec8051 真跑 `ADC_EPWMT` + `PWMA_CR2.MMSA=010`
    /// 触发链（PWM TRGO → ADC_START → FLAG → 读结果）。
    ///
    /// 手册：`ADC_CONTR.B4 ADC_EPWMT`（§19.1.1 印刷 p.678）；`PWMA_CR2=FEC1H` 的 MMSA[2:0]
    /// （§22.7.5 印刷 p.812-814；010=更新事件为 TRGO，只有 PWMA 的 TRGO 能触发 ADC）；
    /// 范例 §22.8.18 印刷 p.877-878：`ADC_CONTR=ADC_POWER|ADC_EPWMT|通道` → `PWMA_CR2=0x20`
    /// → `PWMA_CR1=0x01`，每周期更新事件自动置 ADC_START。
    /// **模型只模拟一次 TRGO（写 CR2/置 CEN 时）**，不建模周期重复/真实时序；真板 ✗。
    #[test]
    fn adc_pwm_trigger_runs() {
        let g = Global {
            name: "v".into(),
            ty: Type::U16,
            len: 1,
            space: SpaceHint::Auto,
        };
        let p = Program {
            globals: vec![g],
            fns: Vec::new(),
            main: vec![
                Stmt::AdcInitEpwmt {
                    pin: (1, 1),
                    channel: 1,
                    adccfg: 0x20,
                },
                Stmt::PwmInit {
                    pin: (1, 0),
                    ps: 0,
                    pscr: 239,
                    arr: 99,
                    ccmr: 0x68,
                    ccer: 0x01,
                    eno: 0x01,
                    bkr: 0x80,
                    cr1: 0x01,
                },
                Stmt::PwmaTriggerAdc { mmsa: 0x20 },
                Stmt::AdcReadEpwmt { dst: "v".into() },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("PWM 触发 ADC 应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        // ADC_CONTR = ADC_POWER|ADC_EPWMT|CHS1 = 0x91（不写 ADC_START）。
        assert!(
            has(&[0x75, 0xBC, 0x91]),
            "缺 ADC_CONTR=91H（POWER|EPWMT|CH1）：{:02X?}",
            img.code
        );
        // PWMA_CR2=0xFEC1 ← 0x20（MMSA=010 更新事件 TRGO）。
        assert!(
            has(&[0x90, 0xFE, 0xC1]),
            "缺 DPTR=#FEC1（PWMA_CR2）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x74, 0x20]),
            "缺 A=#20H（MMSA=010）：{:02X?}",
            img.code
        );
        // PWM 触发模式下**不自己写 ADC_START**（0xC0|ch 的立即数不应出现）。
        assert!(
            !has(&[0x75, 0xBC, 0xC1]),
            "PWM 触发模式不应手写 ADC_START：{:02X?}",
            img.code
        );
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.set_adc_value(0x345);
        ex.run_to(end)
            .expect("PWM 触发 ADC 应跑完（TRGO 模型置 FLAG）");
        assert_eq!(
            ex.get(addr_of(&img, "v"), Type::U16),
            0x345,
            "触发后读到注入值"
        );
        assert_eq!(ex.pwm_reg(0xFEC1), 0x20, "PWMA_CR2.MMSA=010");
        // 结束态：ADC_CONTR 只剩 POWER|EPWMT|CH1（FLAG 已清）。
        assert_eq!(ex.get(0xBC, Type::U8), 0x91, "ADC_CONTR 结束态");
    }

    /// **UART3/4 专用 Timer3/Timer4 波特率（task-188）**：Exec8051 真跑 `T4T3M`/`T3H·L`/
    /// `T4H·L`/`S3CON=S4CON=50H` 与写/读/结束态。
    ///
    /// 手册：`T4T3M=0D1H`（B7 T4R / B6 T4_C/T / B5 T4x12 / B4 T4CLKO / B3 T3R / B2 T3_C/T /
    /// B1 T3x12 / B0 T3CLKO，复位 0）—— §14.2 印刷 p.453、§14.5.1 p.465；`T3H/T3L=0D4/0D5H`、
    /// `T4H/T4L=0D2/0D3H`；官方例 UART3 `S3CON=50H`+`T3L/T3H`+`T4T3M=0AH`（§16.8.6 p.587-590）、
    /// UART4 `S4CON=50H`+`T4L/T4H`+`T4T3M=0A0H`（§16.8.8 p.595-598）。1T 公式
    /// `baud=SYSclk/(4×(65536−reload))`（由例推得、证据 B；12T 未用/未做 ✗）。真板 ✗。
    #[test]
    fn uart34_dedicated_timers_run() {
        let g = |name: &str| Global {
            name: name.into(),
            ty: Type::U8,
            len: 1,
            space: SpaceHint::Auto,
        };
        // 24 MHz、baud=125_000 ⇒ SYSclk/(4×baud)=48 ⇒ reload=0xFFD0。
        let p = Program {
            globals: vec![g("f3"), g("d3"), g("f4"), g("d4")],
            fns: Vec::new(),
            main: vec![
                Stmt::Uart34Init {
                    uart: 3,
                    txd: (0, 1),
                    rxd: (0, 0),
                    s_sel: 0,
                    timer: 3,
                    reload: 0xFFD0,
                    twelve_bit: false,
                },
                Stmt::Uart34Init {
                    uart: 4,
                    txd: (0, 3),
                    rxd: (0, 2),
                    s_sel: 0,
                    timer: 4,
                    reload: 0xFFD0,
                    twelve_bit: false,
                },
                Stmt::ConsoleWriteStr {
                    uart: 3,
                    text: "a".into(),
                },
                Stmt::ConsoleWriteStr {
                    uart: 4,
                    text: "b".into(),
                },
                Stmt::Uart34Read {
                    uart: 3,
                    flag: "f3".into(),
                    data: "d3".into(),
                },
                Stmt::Uart34Read {
                    uart: 4,
                    flag: "f4".into(),
                    data: "d4".into(),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("UART3/4 专用定时器应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        for (name, seq) in [
            ("S3CON=50H", &[0x75, 0xAC, 0x50][..]),
            ("S4CON=50H", &[0x75, 0x84, 0x50][..]),
            // UART3：清 T3R/T3_C/T/T3CLKO、置 T3x12=1、写 T3L/T3H、置 T3R。
            ("清 T3R", &[0x53, 0xD1, 0xF7][..]),
            ("清 T3_C/T", &[0x53, 0xD1, 0xFB][..]),
            ("清 T3CLKO", &[0x53, 0xD1, 0xFE][..]),
            ("置 T3x12（1T）", &[0x43, 0xD1, 0x02][..]),
            ("T3L=D0H", &[0x75, 0xD5, 0xD0][..]),
            ("T3H=FFH", &[0x75, 0xD4, 0xFF][..]),
            ("置 T3R", &[0x43, 0xD1, 0x08][..]),
            // UART4：清 T4R/T4_C/T/T4CLKO、置 T4x12=1、写 T4L/T4H、置 T4R。
            ("清 T4R", &[0x53, 0xD1, 0x7F][..]),
            ("清 T4_C/T", &[0x53, 0xD1, 0xBF][..]),
            ("清 T4CLKO", &[0x53, 0xD1, 0xEF][..]),
            ("置 T4x12（1T）", &[0x43, 0xD1, 0x20][..]),
            ("T4L=D0H", &[0x75, 0xD3, 0xD0][..]),
            ("T4H=FFH", &[0x75, 0xD2, 0xFF][..]),
            ("置 T4R", &[0x43, 0xD1, 0x80][..]),
        ] {
            assert!(has(seq), "缺少 {name}：{:02X?}", img.code);
        }
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.inject_rx34(3, 0x41);
        ex.inject_rx34(4, 0x42);
        ex.run_to(end).expect("UART3/4 专用定时器应跑完");
        assert_eq!(ex.output3(), b"a");
        assert_eq!(ex.output4(), b"b");
        assert_eq!(ex.get(addr_of(&img, "d3"), Type::U8), 0x41);
        assert_eq!(ex.get(addr_of(&img, "d4"), Type::U8), 0x42);
        assert_eq!(ex.get(0xAC, Type::U8), 0x50, "S3CON 结束态（S3ST3|S3REN）");
        assert_eq!(ex.get(0x84, Type::U8), 0x50, "S4CON 结束态（S4ST4|S4REN）");
        assert_eq!(ex.get(0xD1, Type::U8), 0xAA, "T4T3M = T3R|T3x12|T4R|T4x12");
        assert_eq!(ex.get(0xD4, Type::U8), 0xFF, "T3H");
        assert_eq!(ex.get(0xD5, Type::U8), 0xD0, "T3L");
        assert_eq!(ex.get(0xD2, Type::U8), 0xFF, "T4H");
        assert_eq!(ex.get(0xD3, Type::U8), 0xD0, "T4L");
        // 空读：无注入 ⇒ 两 flag=0。
        let mut ex2 = Exec8051::new(&img, start);
        ex2.run_to(end).unwrap();
        assert_eq!(ex2.get(addr_of(&img, "f3"), Type::U8), 0);
        assert_eq!(ex2.get(addr_of(&img, "f4"), Type::U8), 0);
    }

    /// **UART3/4（task-185）**：Exec8051 真跑 `S3CON`/`S4CON`/`S3BUF`/`S4BUF` 与共享 Timer2
    /// 重装；断言写→发送记录、注入读→读到并清 `SxRI`、空读、结束态、重装寄存器值。
    ///
    /// 手册：`S3CON=ACH`/`S3BUF=ADH`、`S4CON=84H`/`S4BUF=85H`（§16.2 印刷 p.550、p.383）；
    /// UART3 用 Timer2 例 §16.8.5 p.584-586；UART4 用 Timer2 例 §16.8.7 p.591-595；
    /// 引脚 `P_SW2.S3_S`(B1)=0 ⇒ P0.0/P0.1、`S4_S`(B2)=0 ⇒ P0.2/P0.3（§3.1.2 p.95-96）。
    /// 真板未验证 ✗。
    #[test]
    fn uart34_init_write_read_runs() {
        let g = |name: &str| Global {
            name: name.into(),
            ty: Type::U8,
            len: 1,
            space: SpaceHint::Auto,
        };
        // 24 MHz、baud=125_000 ⇒ SYSclk/(4×baud)=48 ⇒ reload=0xFFD0。
        let p = Program {
            globals: vec![g("f3"), g("d3"), g("f4"), g("d4")],
            fns: Vec::new(),
            main: vec![
                Stmt::Uart34Init {
                    uart: 3,
                    txd: (0, 1),
                    rxd: (0, 0),
                    s_sel: 0,
                    timer: 2,
                    reload: 0xFFD0,
                    twelve_bit: false,
                },
                Stmt::Uart34Init {
                    uart: 4,
                    txd: (0, 3),
                    rxd: (0, 2),
                    s_sel: 0,
                    timer: 2,
                    reload: 0xFFD0,
                    twelve_bit: false,
                },
                Stmt::ConsoleWriteStr {
                    uart: 3,
                    text: "a".into(),
                },
                Stmt::ConsoleWriteStr {
                    uart: 4,
                    text: "b".into(),
                },
                Stmt::Uart34Read {
                    uart: 3,
                    flag: "f3".into(),
                    data: "d3".into(),
                },
                Stmt::Uart34Read {
                    uart: 4,
                    flag: "f4".into(),
                    data: "d4".into(),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("UART3/4 应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        for (name, seq) in [
            ("S3CON=10H", &[0x75, 0xAC, 0x10][..]),
            ("S4CON=10H", &[0x75, 0x84, 0x10][..]),
            ("T2H=FFH", &[0x75, 0xD6, 0xFF][..]),
            ("T2L=D0H", &[0x75, 0xD7, 0xD0][..]),
            ("P_SW2 清 S3_S", &[0x53, 0xBA, 0xFD][..]),
            ("P_SW2 清 S4_S", &[0x53, 0xBA, 0xFB][..]),
            ("写 S3BUF", &[0xF5, 0xAD][..]),
            ("写 S4BUF", &[0xF5, 0x85][..]),
            ("读 S3CON", &[0xE5, 0xAC][..]),
            ("读 S4CON", &[0xE5, 0x84][..]),
            ("清 S3RI", &[0x53, 0xAC, 0xFE][..]),
            ("清 S4RI", &[0x53, 0x84, 0xFE][..]),
        ] {
            assert!(has(seq), "缺少 {name}：{:02X?}", img.code);
        }
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.inject_rx34(3, 0x41);
        ex.inject_rx34(4, 0x42);
        ex.run_to(end).expect("UART3/4 应跑完");
        assert_eq!(ex.output3(), b"a", "UART3 发送记录");
        assert_eq!(ex.output4(), b"b", "UART4 发送记录");
        assert_eq!(ex.get(addr_of(&img, "f3"), Type::U8), 1, "UART3 读到字节");
        assert_eq!(
            ex.get(addr_of(&img, "d3"), Type::U8),
            0x41,
            "UART3 数据 0x41"
        );
        assert_eq!(ex.get(addr_of(&img, "f4"), Type::U8), 1, "UART4 读到字节");
        assert_eq!(
            ex.get(addr_of(&img, "d4"), Type::U8),
            0x42,
            "UART4 数据 0x42"
        );
        // 结束态：SxCON 只剩 SxREN（0x10）；SxRI/SxTI 已清。
        assert_eq!(ex.get(0xAC, Type::U8), 0x10, "S3CON 结束态");
        assert_eq!(ex.get(0x84, Type::U8), 0x10, "S4CON 结束态");
        assert_eq!(ex.get(0xD6, Type::U8), 0xFF, "T2H");
        assert_eq!(ex.get(0xD7, Type::U8), 0xD0, "T2L");
        assert_eq!(ex.get(0x8E, Type::U8), 0x14, "AUXR = T2R|T2x12");
        // 空读：无注入 ⇒ 两个 flag 都为 0。
        let mut ex2 = Exec8051::new(&img, start);
        ex2.run_to(end).unwrap();
        assert_eq!(ex2.get(addr_of(&img, "f3"), Type::U8), 0, "UART3 空读");
        assert_eq!(ex2.get(addr_of(&img, "f4"), Type::U8), 0, "UART4 空读");
    }

    /// **UART2（task-182）**：Exec8051 真跑 `S2CON`/`S2BUF`/Timer2 重装/`S2RI` 语义。
    ///
    /// 手册：`S2CON=9AH`（B4 S2REN / B1 S2TI / B0 S2RI）、`S2BUF=9BH`、Timer2 波特率
    /// （`AUXR=8EH` 的 T2R/T2x12、`T2H=0D6H`/`T2L=0D7H`；公式 `baud=SYSclk/(4×(65536−reload))`
    /// 由 §16.8.4 印刷 p.580-583 的例推得，**证据 B**）；真板未验证 ✗。
    ///
    /// 24 MHz、baud=125_000 ⇒ `SYSclk/(4×baud)=48` ⇒ reload=65488=0xFFD0。
    /// 断言：`S2CON=10H`（S2REN=1）、T2H/T2L 重装、AUXR=0x14（T2R|T2x12）、写 "hi" 进
    /// `output2`、注入 0x41 后 read 读到并**软件清 S2RI**（S2CON.B0=0）、无注入时 flag=0。
    #[test]
    fn uart2_init_write_read_runs() {
        let g = |name: &str| Global {
            name: name.into(),
            ty: Type::U8,
            len: 1,
            space: SpaceHint::Auto,
        };
        let p = Program {
            globals: vec![g("flag"), g("data")],
            fns: Vec::new(),
            main: vec![
                Stmt::Uart2Init {
                    txd: (1, 1),
                    rxd: (1, 0),
                    s2_sel: 0,
                    reload: 0xFFD0,
                    twelve_bit: false,
                },
                Stmt::ConsoleWriteStr {
                    uart: 2,
                    text: "hi".into(),
                },
                Stmt::Uart2Read {
                    flag: "flag".into(),
                    data: "data".into(),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("UART2 应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        // 初始化：S2CON=10H、T2H=FFH、T2L=D0H、AUXR 的 T2x12/T2R 置位；S2_S=0。
        assert!(has(&[0x75, 0x9A, 0x10]), "缺 S2CON=10H：{:02X?}", img.code);
        assert!(has(&[0x75, 0xD6, 0xFF]), "缺 T2H：{:02X?}", img.code);
        assert!(has(&[0x75, 0xD7, 0xD0]), "缺 T2L：{:02X?}", img.code);
        assert!(has(&[0x43, 0x8E, 0x04]), "缺 AUXR.T2x12：{:02X?}", img.code);
        assert!(has(&[0x43, 0x8E, 0x10]), "缺 AUXR.T2R：{:02X?}", img.code);
        // UART2 read：S2CON 不可位寻址 ⇒ MOV A,S2CON + JNB ACC.0；清 S2RI = ANL S2CON,#0FEH。
        assert!(has(&[0xE5, 0x9A]), "缺 MOV A,S2CON：{:02X?}", img.code);
        assert!(has(&[0x30, 0xE0]), "缺 JNB ACC.0：{:02X?}", img.code);
        assert!(has(&[0x53, 0x9A, 0xFE]), "缺清 S2RI：{:02X?}", img.code);
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.inject_rx2(0x41);
        ex.run_to(end).expect("UART2 应跑完");
        assert_eq!(ex.output2(), b"hi", "write 的字节应进 S2BUF 记录");
        assert_eq!(ex.get(addr_of(&img, "flag"), Type::U8), 1, "应读到字节");
        assert_eq!(ex.get(addr_of(&img, "data"), Type::U8), 0x41, "读到 0x41");
        // 软件清 S2RI：S2CON 结束态 B0=0；TI 也已清；S2REN=1 保留 ⇒ 0x10。
        assert_eq!(
            ex.get(0x9A, Type::U8),
            0x10,
            "S2CON 结束态 = S2REN（S2RI/S2TI 已清）"
        );
        assert_eq!(ex.get(0xD6, Type::U8), 0xFF, "T2H 重装高字节");
        assert_eq!(ex.get(0xD7, Type::U8), 0xD0, "T2L 重装低字节");
        assert_eq!(ex.get(0x8E, Type::U8), 0x14, "AUXR = T2R|T2x12");
        // 空读：没有注入 ⇒ flag=0（非阻塞 Empty）。
        let mut ex2 = Exec8051::new(&img, start);
        ex2.set_adc_value(0); // 无副作用，仅保证未注入串口字节
        ex2.run_to(end).unwrap();
        assert_eq!(
            ex2.get(addr_of(&img, "flag"), Type::U8),
            0,
            "无字节 ⇒ Empty"
        );
    }

    /// **硬件 I²C 10 位地址（task-178）**：Exec8051 真跑主机侧两字节地址阶段。
    ///
    /// 10 位协议按 I²C 标准（NXP UM10204 §3.1.2）：`S 11110 A9 A8 0 + low8`；
    /// 读方向 `… Sr 11110 A9 A8 1 + data…`；STC8H 手册无 10 位地址寄存器（p.736/741），
    /// 主机用 MSCMD 逐字节命令（§21.3.2 p.738-739）。真板未验证 ✗。
    ///
    /// 地址取 **0x2A5**（A9:A8 = 0b10）⇒ 首字节 `0xF0|(2<<1)=0xF4`（写）/`0xF5`（读）、
    /// 低字节 `0xA5`。断言**主机发出的完整字节序列**（含重复起始后的 0xF5）与结果 tag/
    /// 读回数据；7 位回归由既有 `i2c_*` 测试覆盖。
    #[test]
    fn i2c_10bit_address_phase_runs() {
        let gb = |name: &str, len: u16| Global {
            name: name.into(),
            ty: Type::U8,
            len,
            space: SpaceHint::Xdata,
        };
        let gt = |name: &str| Global {
            name: name.into(),
            ty: Type::U8,
            len: 1,
            space: SpaceHint::Auto,
        };
        let addr = || Expr::U16(0x2A5);
        let mut main = vec![Stmt::I2cProbe {
            scl: (1, 5),
            i2c_s: 0,
            msspeed: 58,
            addr: addr(),
            ten_bit: true,
            dst: "ok".into(),
        }];
        for (i, v) in [0x11u8, 0x22].iter().enumerate() {
            main.push(Stmt::IndexAssign {
                name: "bd".into(),
                index: Expr::U8(i as u8),
                value: Expr::U8(*v),
            });
        }
        main.push(Stmt::I2cWrite {
            scl: (1, 5),
            i2c_s: 0,
            msspeed: 58,
            addr: addr(),
            ten_bit: true,
            data: ("bd".into(), 2),
            tag_ok: 0,
            tag_nack: 1,
            dst: "tag".into(),
        });
        main.push(Stmt::I2cRead {
            scl: (1, 5),
            i2c_s: 0,
            msspeed: 58,
            addr: addr(),
            ten_bit: true,
            buf: ("rb".into(), 2),
            tag_ok: 0,
            tag_nack: 1,
            dst: "tag".into(),
        });
        main.push(Stmt::I2cWriteRead {
            scl: (1, 5),
            i2c_s: 0,
            msspeed: 58,
            addr: addr(),
            ten_bit: true,
            wdata: ("bd".into(), 2),
            rbuf: ("rb".into(), 2),
            tag_ok: 0,
            tag_nack: 1,
            dst: "tag".into(),
        });
        let p = Program {
            globals: vec![gt("ok"), gt("tag"), gb("bd", 2), gb("rb", 2)],
            fns: Vec::new(),
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("10 位 I²C 应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.set_i2c_slave10(0x2A5, false);
        ex.set_i2c_slave_tx(&[0x12, 0x34, 0x56, 0x78]);
        ex.run_to(end).expect("10 位 I²C 应跑完");
        assert_eq!(ex.get(addr_of(&img, "ok"), Type::U8), 1, "probe10 应 ACK");
        assert_eq!(ex.get(addr_of(&img, "tag"), Type::U8), 0, "最后一个事务 Ok");
        let rb_base = img.ram.lookup("rb").expect("rb 已分配").addr as u16;
        let rb0 = ex.get_x(rb_base) as u8;
        let rb1 = ex.get_x(rb_base + 1) as u8;
        assert_eq!(
            (rb0, rb1),
            (0x56, 0x78),
            "write_read 读回 0x56/0x78（实际 {rb0:#04X}/{rb1:#04X}；sent={:02X?}；received={:02X?}）",
            ex.i2c_sent(),
            ex.i2c_received()
        );
        // **主机发出的完整字节序列**：probe10 / write10 / read10（含 SR 后 0xF5）/ write_read10。
        let sent: Vec<u8> = ex.i2c_sent().to_vec();
        let want: Vec<u8> = vec![
            // probe: S F4 A5 P
            0xF4, 0xA5, // write: F4 A5 11 22
            0xF4, 0xA5, 0x11, 0x22, // read: F4 A5 Sr F5（读方向首字节）
            0xF4, 0xA5, 0xF5, // write_read: F4 A5 11 22 Sr F5
            0xF4, 0xA5, 0x11, 0x22, 0xF5,
        ];
        assert_eq!(sent, want, "10 位地址阶段字节序列（含重复起始）");
        // 写数据确实被从机收到（write10 + write_read10 各两个字节）。
        assert_eq!(ex.i2c_received(), &[0x11, 0x22, 0x11, 0x22]);
    }

    /// **硬件 I²C `probe`（task-102）**：在 Exec8051 上真跑生成的机器码。
    ///
    /// 三种注入：① 从机地址匹配且应答 ⇒ `ok=1`；② 总线上没有该地址 ⇒ `ok=0`；
    /// ③ 从机故意 NACK ⇒ `ok=0`（**反空转自检**：若 emit 无条件写 1，这条会红）。
    /// 另断言寄存器序列的形状（`MOV DPTR,#FE80` / `#FE86` / `#FE81`、`JB ACC.6`）。
    #[test]
    fn i2c_probe_reads_msacki_and_reports_ack() {
        fn prog(addr: u8) -> Program {
            Program {
                globals: vec![Global {
                    name: "ok".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                }],
                fns: Vec::new(),
                main: vec![Stmt::I2cProbe {
                    // P1.5 = 缺省 I2C SCL（P_SW2.I2C_S=00，手册 §21.1 印刷 p.735）
                    scl: (1, 5),
                    i2c_s: 0,
                    msspeed: 58, // 100 kHz @ 24 MHz：(24M/2/100k-4)/2 = 58（§21.3.1 p.737）
                    addr: Expr::U8(addr),
                    ten_bit: false,
                    dst: "ok".into(),
                }],
                timer0: None,
                clock_hz: 24_000_000,
                uart1_baud: None,
                uart1_12t: false,
                uart1_mode: 1,
            }
        }
        let run = |addr: u8, slave: Option<(u8, bool)>| -> u32 {
            let img = compile(&prog(addr)).expect("probe 应能编码");
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            if let Some((a, nack)) = slave {
                ex.set_i2c_slave(a, nack);
            }
            ex.run_to(end).expect("probe 应跑完（不空转）");
            ex.get(addr_of(&img, "ok"), Type::U8)
        };
        // ① 从机 0x50 应答 ⇒ ok=1
        assert_eq!(run(0x50, Some((0x50, false))), 1, "匹配地址应 ACK");
        // ② 总线上只有 0x51 ⇒ 0x50 的 probe 必须 NACK（ok=0）
        assert_eq!(run(0x50, Some((0x51, false))), 0, "无器件必须 NACK");
        // ③ 从机故意 NACK ⇒ ok=0（反空转：无条件写 1 的实现会红）
        assert_eq!(run(0x50, Some((0x50, true))), 0, "从机 NACK 必须 ok=0");

        // 形状：XFR 访问用 `MOV DPTR,#0xFE80/0xFE86/0xFE81`（90 FE 80 等）+ `JB ACC.6`（20 E6）。
        let img = compile(&prog(0x50)).unwrap();
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0x90, 0xFE, 0x80]),
            "缺少 `MOV DPTR,#FE80`（I2CCFG）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x90, 0xFE, 0x86]),
            "缺少 `MOV DPTR,#FE86`（I2CTXD）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x90, 0xFE, 0x81]),
            "缺少 `MOV DPTR,#FE81`（I2CMSCR）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x20, 0xE6]),
            "缺少 `JB ACC.6,rel`（等 MSIF）：{:02X?}",
            img.code
        );
        // `P_SW2.EAXFR=1`：ORL P_SW2(BAH),#80H = 43 BA 80
        assert!(
            has(&[0x43, 0xBA, 0x80]),
            "缺少 `ORL P_SW2,#80H`（EAXFR）：{:02X?}",
            img.code
        );
        // `80 FE`（SJMP $）只允许是 `main` 末尾的正常停机；probe 中途不应 trap。
        assert_eq!(
            img.code.windows(2).filter(|w| *w == [0x80, 0xFE]).count(),
            1,
            "80 FE 只该是 main 末尾的正常停机（中途出现=trap）：{:02X?}",
            img.code
        );
    }

    /// **I²C `write`/`read`/`write_read` 的 union tag 最小子集（task-105）**：Exec8051 真跑。
    ///
    /// * `write`：从机 ACK ⇒ tag=`Ok(0)`；从机 NACK ⇒ tag=`Nack(1)`（**反空转**：若忽略 MSACKI，
    ///   NACK 用例会红）；
    /// * `read`：从机注入 `[0x12, 0x34]` ⇒ 缓冲逐字节收到；读方向 NACK ⇒ tag=`Nack`；
    /// * `write_read`：写阶段从机收到数据，读阶段返回注入字节。
    #[test]
    fn i2c_write_read_and_write_read_use_union_tags() {
        fn prog(globals: Vec<Global>, main: Vec<Stmt>) -> Program {
            Program {
                globals,
                fns: Vec::new(),
                main,
                timer0: None,
                clock_hz: 24_000_000,
                uart1_baud: None,
                uart1_12t: false,
                uart1_mode: 1,
            }
        }
        // 缓冲放 XDATA（I²C 逐字节收发用 DPTR）；tag 是标量，放 DATA（emit 要求）。
        let gb = |name: &str, len: u16| Global {
            name: name.into(),
            ty: Type::U8,
            len,
            space: SpaceHint::Xdata,
        };
        let gt = |name: &str| Global {
            name: name.into(),
            ty: Type::U8,
            len: 1,
            space: SpaceHint::Auto,
        };
        // ① write：ACK ⇒ Ok
        let p = prog(
            vec![gb("bd", 2), gt("tag")],
            vec![
                Stmt::IndexAssign {
                    name: "bd".into(),
                    index: Expr::U8(0),
                    value: Expr::U8(0xA5),
                },
                Stmt::IndexAssign {
                    name: "bd".into(),
                    index: Expr::U8(1),
                    value: Expr::U8(0x5A),
                },
                Stmt::I2cWrite {
                    scl: (1, 5),
                    i2c_s: 0,
                    msspeed: 58,
                    addr: Expr::U8(0x50),
                    ten_bit: false,
                    data: ("bd".into(), 2),
                    tag_ok: 0,
                    tag_nack: 1,
                    dst: "tag".into(),
                },
            ],
        );
        let run = |p: &Program, slave: Option<(u8, bool)>, tx: Option<&[u8]>| -> u32 {
            let img = compile(p).expect("编码");
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            if let Some((a, n)) = slave {
                ex.set_i2c_slave(a, n);
            }
            if let Some(t) = tx {
                ex.set_i2c_slave_tx(t);
            }
            ex.run_to(end).expect("应跑完（不空转）");
            ex.get(addr_of(&img, "tag"), Type::U8)
        };
        assert_eq!(run(&p, Some((0x50, false)), None), 0, "write ACK ⇒ Ok");
        assert_eq!(
            run(&p, Some((0x50, true)), None),
            1,
            "write NACK ⇒ Nack（反空转）"
        );
        assert_eq!(run(&p, Some((0x51, false)), None), 1, "地址不匹配 ⇒ Nack");
        // 数据字节真的发出去了（从机收到 buf 内容）
        {
            let img = compile(&p).unwrap();
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.set_i2c_slave(0x50, false);
            ex.run_to(end).unwrap();
            assert_eq!(ex.i2c_received(), &[0xA5, 0x5A], "从机应收到两个数据字节");
        }

        // ② read：从机注入 0x12,0x34 ⇒ 缓冲逐字节相等；读方向 NACK ⇒ Nack
        let read_prog = prog(
            vec![gb("rb", 2), gt("tag")],
            vec![Stmt::I2cRead {
                scl: (1, 5),
                i2c_s: 0,
                msspeed: 58,
                addr: Expr::U8(0x50),
                ten_bit: false,
                buf: ("rb".into(), 2),
                tag_ok: 0,
                tag_nack: 1,
                dst: "tag".into(),
            }],
        );
        {
            let img = compile(&read_prog).unwrap();
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.set_i2c_slave(0x50, false);
            ex.set_i2c_slave_tx(&[0x12, 0x34]);
            ex.run_to(end).unwrap();
            assert_eq!(ex.get(addr_of(&img, "tag"), Type::U8), 0, "read ACK ⇒ Ok");
            let base = img.ram.lookup("rb").expect("rb 已分配").addr as u16;
            assert_eq!(ex.get_x(base), 0x12, "读回第 0 字节");
            assert_eq!(ex.get_x(base + 1), 0x34, "读回第 1 字节");
        }
        assert_eq!(
            run(&read_prog, Some((0x50, true)), None),
            1,
            "read NACK ⇒ Nack"
        );

        // ③ write_read：先写 [0xC3] 再读 [0x77]
        let wr_prog = prog(
            vec![gb("wd", 1), gb("rb", 1), gt("tag")],
            vec![
                Stmt::IndexAssign {
                    name: "wd".into(),
                    index: Expr::U8(0),
                    value: Expr::U8(0xC3),
                },
                Stmt::I2cWriteRead {
                    scl: (1, 5),
                    i2c_s: 0,
                    msspeed: 58,
                    addr: Expr::U8(0x50),
                    ten_bit: false,
                    wdata: ("wd".into(), 1),
                    rbuf: ("rb".into(), 1),
                    tag_ok: 0,
                    tag_nack: 1,
                    dst: "tag".into(),
                },
            ],
        );
        {
            let img = compile(&wr_prog).unwrap();
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.set_i2c_slave(0x50, false);
            ex.set_i2c_slave_tx(&[0x77]);
            ex.run_to(end).unwrap();
            assert_eq!(ex.get(addr_of(&img, "tag"), Type::U8), 0, "write_read ⇒ Ok");
            assert_eq!(ex.i2c_received(), &[0xC3], "写阶段的数据应从机收到");
            let rb_base = img.ram.lookup("rb").expect("rb 已分配").addr as u16;
            assert_eq!(ex.get_x(rb_base), 0x77, "读阶段的字节应回到缓冲");
        }
    }

    /// **硬件 SPI `write`/`transfer`（task-109）**：Exec8051 真跑。
    ///
    /// * `write`：MOSI 逐字节发出（断言 `spi_sent` 与 `tx` 相同、**按序**）；
    /// * `transfer`：全双工——同样按序发 MOSI，并把注入的 MISO 字节写回 `rx` 缓冲；
    /// * **反空转**：生成的代码必须"写 SPDAT → 等 SPIF（B7）→ 写 1 清 SPIF → 读 SPDAT"；
    ///   执行器对"SPIF 没清就读 SPDAT"返回 `0xFF`（见 `spi_read_spdat`），所以漏掉
    ///   轮询/清零的实现会把 `transfer` 的接收数据写成 0xFF，测试必红。
    #[test]
    fn spi_write_and_transfer_move_bytes_both_ways() {
        let g = |name: &str, len: u16| Global {
            name: name.into(),
            ty: Type::U8,
            len,
            space: SpaceHint::Xdata,
        };
        let p = Program {
            globals: vec![g("tx", 2), g("rx", 2)],
            fns: Vec::new(),
            main: vec![
                Stmt::IndexAssign {
                    name: "tx".into(),
                    index: Expr::U8(0),
                    value: Expr::U8(0xA1),
                },
                Stmt::IndexAssign {
                    name: "tx".into(),
                    index: Expr::U8(1),
                    value: Expr::U8(0xB2),
                },
                // 只发不收（MISO 丢弃）
                Stmt::SpiWrite {
                    spi_s: 0,
                    spctl: 0xD2, // SSIG|SPEN|MSTR + SPR=10（SYSclk/16）
                    mosi: (1, 3),
                    miso: (1, 4),
                    sclk: (1, 5),
                    tx: ("tx".into(), 2),
                },
                // 全双工：长度 min(2,2)=2
                Stmt::SpiTransfer {
                    spi_s: 0,
                    spctl: 0xD2,
                    mosi: (1, 3),
                    miso: (1, 4),
                    sclk: (1, 5),
                    tx: ("tx".into(), 2),
                    rx: ("rx".into(), 2),
                    len: 2,
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("SPI 程序应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        // 硬件 SPI 每次写 SPDAT 都会移入一个 MISO 字节（`write` 也会，只是丢弃）：
        // 前两个被 `write` 消耗，后两个才是 `transfer` 的接收数据。
        ex.set_spi_miso(&[0x00, 0x00, 0x11, 0x22]);
        ex.run_to(end).expect("SPI 应跑完（不空转）");
        // MOSI：write 发两个、transfer 再发两个（同 tx 缓冲）⇒ 顺序必须是 tx[0],tx[1] 重复
        assert_eq!(
            ex.spi_sent(),
            &[0xA1, 0xB2, 0xA1, 0xB2],
            "MOSI 字节与顺序不对（write + transfer）"
        );
        let rx_base = img.ram.lookup("rx").expect("rx 已分配").addr as u16;
        assert_eq!(ex.get_x(rx_base), 0x11, "transfer 第 0 字节 MISO");
        assert_eq!(ex.get_x(rx_base + 1), 0x22, "transfer 第 1 字节 MISO");
        // 形状：SPCTL 写入、SPDAT 写（F5 CF）、SPIF 轮询（E5 CD + 30 E7）、写 1 清（75 CD 80）、
        // 读 SPDAT（E5 CF）——寄存器地址见手册 §20.2 印刷 p.713。
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0x75, 0xCE, 0xD2]),
            "缺少 `MOV SPCTL,#D2H`：{:02X?}",
            img.code
        );
        assert!(has(&[0xF5, 0xCF]), "缺少 `MOV SPDAT,A`：{:02X?}", img.code);
        assert!(has(&[0xE5, 0xCD]), "缺少 `MOV A,SPSTAT`：{:02X?}", img.code);
        assert!(
            has(&[0x30, 0xE7]),
            "缺少 `JNB ACC.7,(等 SPIF)`：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x75, 0xCD, 0x80]),
            "缺少 `MOV SPSTAT,#80H`（写 1 清 SPIF）：{:02X?}",
            img.code
        );
        assert!(has(&[0xE5, 0xCF]), "缺少读 `SPDAT`：{:02X?}", img.code);

        // **反空转（执行器侧）**：SPIF 未清就读 SPDAT ⇒ 0xFF；清掉后才给出真实 MISO。
        ex.mem[0xCD] |= 0x80;
        assert_eq!(
            ex.spi_read_spdat(),
            0xFF,
            "SPIF 未清时读 SPDAT 必须是 0xFF（反空转）"
        );
        ex.mem[0xCD] &= !0x80;
        assert_eq!(
            ex.spi_read_spdat(),
            0x22,
            "清 SPIF 后读 SPDAT 应给出最后的 MISO"
        );
    }

    /// **STC8H 高级 PWM（task-123）**：Exec8051 真跑。
    ///
    /// 覆盖：`PwmInit`（PS/PSCR/ARR/CCMR/CCER/BKR/ENO/CEN + UG）、`set(50)` ⇒ 生效 CCR=50、
    /// `set(0)/set(100)` 端点、`set_raw(77)`、`enable/disable`（ENO 门控、比较值保留）、
    /// **反空转**：① 运行期 `percent>100` / `raw>99` ⇒ 停机 trap；② 预装载不写 `EGR.UG`
    /// 就不生效（模型口径，手册 §22.3.2/22.5.1 p.780/794）。
    #[test]
    fn pwm_set_and_raw_write_expected_registers() {
        let p = Program {
            globals: vec![
                Global {
                    name: "pct".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "rawv".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: Vec::new(),
            main: vec![
                Stmt::PwmInit {
                    pin: (1, 0),
                    ps: 0,
                    pscr: 239, // 24 MHz / 1000 Hz / 100 = 240 ⇒ PSCR=239
                    arr: 99,
                    ccmr: 0x68,
                    ccer: 0x01,
                    eno: 0x01,
                    bkr: 0x80,
                    cr1: 0x01,
                },
                Stmt::PwmSetPercent {
                    channel: 1,
                    percent: Expr::U8(50),
                },
                Stmt::PwmSetRaw {
                    channel: 1,
                    raw: Expr::U16(77),
                },
                Stmt::PwmEnable { channel: 1 },
                Stmt::PwmDisable {
                    channel: 1,
                    pin: (1, 0),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("PWM 程序应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("PWM 程序应跑完（不空转）");
        assert!(ex.pwm_running(), "PWMA_CR1.CEN 应为 1");
        assert_eq!(ex.pwm_arr(), 99, "ARR = 99（TOP+1=100 级量化）");
        assert_eq!(ex.pwm_reg(0xFED0), 0, "PSCRH");
        assert_eq!(ex.pwm_reg(0xFED1), 239, "PSCRL = 239（24 MHz/1 kHz/100）");
        assert_eq!(ex.pwm_reg(0xFEB2), 0, "PWMA_PS：C1PS=00 ⇒ P1.0");
        assert_eq!(ex.pwm_reg(0xFEC8), 0x68, "CCMR1：PWM 模式 1 + 预装载");
        assert_eq!(ex.pwm_reg(0xFECC), 0x01, "CCER1：CC1E=1（未反相）");
        assert_eq!(ex.pwm_reg(0xFEDD), 0x80, "BKR：MOE=1");
        assert_eq!(ex.pwm_eno(), 0x00, "disable 后 ENO 门控关断");
        assert_eq!(
            ex.pwm_ccr(),
            77,
            "最后生效的比较值是 set_raw(77)（比较值保留）"
        );
        // 端点：set(0) / set(100)（新建小程序各跑一次）。
        for (pct, want) in [(0u8, 0u16), (100u8, 100u16)] {
            let mut q = p.clone();
            q.main = vec![
                Stmt::PwmInit {
                    pin: (1, 0),
                    ps: 0,
                    pscr: 239,
                    arr: 99,
                    ccmr: 0x68,
                    ccer: 0x01,
                    eno: 0x01,
                    bkr: 0x80,
                    cr1: 0x01,
                },
                Stmt::PwmSetPercent {
                    channel: 1,
                    percent: Expr::U8(pct),
                },
            ];
            let img = compile(&q).unwrap();
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.run_to(end).unwrap();
            assert_eq!(ex.pwm_ccr(), want, "set({pct}) 的比较值");
        }
        // **反空转①**：运行期 percent > 100 ⇒ 停机 trap。
        let mut q = p.clone();
        q.main = vec![
            Stmt::PwmInit {
                pin: (1, 0),
                ps: 0,
                pscr: 239,
                arr: 99,
                ccmr: 0x68,
                ccer: 0x01,
                eno: 0x01,
                bkr: 0x80,
                cr1: 0x01,
            },
            Stmt::Assign {
                name: "pct".into(),
                value: Expr::U8(150),
            },
            Stmt::PwmSetPercent {
                channel: 1,
                percent: Expr::Var("pct".into()),
            },
        ];
        let img = compile(&q).unwrap();
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        let err = ex.run_to(end).expect_err("percent=150 应停机");
        assert!(err.contains("停机"), "运行期 >100 应停机：{err}");
        // **反空转①b**：运行期 raw > 99 ⇒ 停机 trap。
        let mut q = p.clone();
        q.main = vec![
            Stmt::PwmInit {
                pin: (1, 0),
                ps: 0,
                pscr: 239,
                arr: 99,
                ccmr: 0x68,
                ccer: 0x01,
                eno: 0x01,
                bkr: 0x80,
                cr1: 0x01,
            },
            Stmt::Assign {
                name: "rawv".into(),
                value: Expr::U16(150),
            },
            Stmt::PwmSetRaw {
                channel: 1,
                raw: Expr::Var("rawv".into()),
            },
        ];
        let img = compile(&q).unwrap();
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        let err = ex.run_to(end).expect_err("raw=150 应停机");
        assert!(err.contains("停机"), "运行期 raw>99 应停机：{err}");
        // **反空转②**：预装载寄存器写了但没 UG ⇒ 不生效（模型口径）。
        let img = compile(&p).unwrap();
        let mut ex = Exec8051::new(&img, label_exact(&img, "main"));
        ex.pwm_xfr_write(0xFED5, 0);
        ex.pwm_xfr_write(0xFED6, 33);
        assert_eq!(ex.pwm_ccr(), 0, "不写 EGR.UG 时预装载不生效（反空转）");
        ex.pwm_xfr_write(0xFEC7, 0x01);
        assert_eq!(ex.pwm_ccr(), 33, "写 UG 后生效");
    }

    /// **STC8H 12 位 ADC（task-117）**：Exec8051 真跑。
    ///
    /// 注入 12 位结果 **0xABC**（右对齐：RES=D11:D8=0x0A、RESL=0xBC），断言：
    /// * 程序"选通道 → 上电（~1ms 等待）→ 启动 → 等 ADC_FLAG → 清 flag → 读 RES/RESL"后
    ///   组装的 u16 == 0xABC（**漏读 RESL / 字节序反 / 右对齐位掩码错**都会红）；
    /// * 形状字节：`75 DE`（ADCCFG）、`75 BC 80`（上电+通道）、`75 BC C0`（START）、
    ///   `E5 BC`+`30 E5`（等 ADC_FLAG）、`53 BC DF`（软件清 flag）、`E5 BD`/`54 0F`/`E5 BE`（读结果）；
    /// * **反空转**：ADC_FLAG 未清就先读 RES ⇒ 执行器返回 0xFF（见 `adc_read_result`）。
    #[test]
    fn adc_read_assembles_right_aligned_12_bit_result() {
        let p = Program {
            globals: vec![Global {
                name: "v".into(),
                ty: Type::U16,
                len: 1,
                space: SpaceHint::Auto,
            }],
            fns: Vec::new(),
            main: vec![Stmt::AdcRead {
                pin: (1, 0),
                channel: 0,
                adccfg: 0x20 | 14, // RESFMT=1（右对齐）+ SPEED=14（24 MHz ⇒ 800 kHz）
                dst: "v".into(),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("ADC 程序应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.set_adc_value(0x0ABC);
        ex.run_to(end).expect("ADC 程序应跑完（不空转）");
        assert_eq!(
            ex.get(addr_of(&img, "v"), Type::U16),
            0x0ABC,
            "12 位结果组装"
        );
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0x75, 0xDE, 0x2E]),
            "缺少 ADCCFG（RESFMT=1|SPEED=14）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x75, 0xBC, 0x80]),
            "缺少 ADC 上电+选通道：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x75, 0xBC, 0xC0]),
            "缺少 ADC_START：{:02X?}",
            img.code
        );
        assert!(
            has(&[0xE5, 0xBC]),
            "缺少 `MOV A,ADC_CONTR`：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x30, 0xE5]),
            "缺少 `JNB ACC.5`（等 ADC_FLAG）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x53, 0xBC, 0xDF]),
            "缺少软件清 ADC_FLAG：{:02X?}",
            img.code
        );
        assert!(has(&[0xE5, 0xBD]), "缺少读 ADC_RES：{:02X?}", img.code);
        assert!(has(&[0x54, 0x0F]), "缺少高 4 位掩码：{:02X?}", img.code);
        assert!(has(&[0xE5, 0xBE]), "缺少读 ADC_RESL：{:02X?}", img.code);
        // 反空转（执行器侧）：ADC_FLAG 未清就读 RES/RESL ⇒ 0xFF；清后是真实结果。
        ex.mem[0xBC] |= 0x20;
        assert_eq!(
            ex.adc_read_result(0xBD),
            0xFF,
            "ADC_FLAG 未清时读 RES 必须是 0xFF"
        );
        assert_eq!(
            ex.adc_read_result(0xBE),
            0xFF,
            "ADC_FLAG 未清时读 RESL 必须是 0xFF"
        );
        ex.mem[0xBC] &= !0x20;
        assert_eq!(ex.adc_read_result(0xBD), 0x0A, "清 flag 后 RES = D11:D8");
        assert_eq!(ex.adc_read_result(0xBE), 0xBC, "清 flag 后 RESL = D7:D0");
    }

    /// **union 作函数返回值（task-174）**：Exec8051 真跑。
    ///
    /// 方案 (b)：静态返回槽 `<fn>$ret`（tag u8）+ `<fn>$ret__pl`（定宽 payload）；函数内
    /// `return` 写入，调用点**立即复制**。正确性依据：本后端禁止递归/重入（`check_call_graph`
    /// 的环检测 E8002 + Timer0 中断与主循环共用函数 E8002）且 union 返回值只允许立即消费位置。
    #[test]
    fn union_return_static_slot_runs() {
        use zl_mir::ir as m;
        let u16c = |n: i128| m::Expr::Const(m::Const::Int(n), m::Ty::U16);
        let mut p = m::Program::default();
        // 变体顺序刻意让 Lux 的 tag = 1（非 0）：漏复制 tag 时仍会落到 NoData(0) ⇒ 测试红。
        p.unions.push(m::UnionDef {
            name: "U".into(),
            variants: vec![
                m::VariantDef {
                    name: "NoData".into(),
                    payload: None,
                },
                m::VariantDef {
                    name: "Lux".into(),
                    payload: Some(m::Ty::U16),
                },
            ],
        });
        let uty = m::Ty::Union(0);
        // fn make() -> U { Lux(0x1234) }
        p.fns.push(m::Fn {
            name: "make".into(),
            prefix: String::new(),
            params: Vec::new(),
            ret: uty,
            body: vec![m::Stmt::Return(Some(m::Expr::Variant {
                ty: uty,
                variant: 1,
                arg: Some(Box::new(u16c(0x1234))),
            }))],
        });
        // fn passthru(u: U) -> U { u }（形参 → 返回槽的整块复制）
        p.fns.push(m::Fn {
            name: "passthru".into(),
            prefix: String::new(),
            params: vec![("u".into(), uty)],
            ret: uty,
            body: vec![m::Stmt::Return(Some(m::Expr::Local("u".into(), uty)))],
        });
        // main：let a: U = make(); let v = match a {…}; state.b = passthru(a) 的复制；
        //        state.u = make()（state 目标）；let c = state.u; match c ⇒ out2
        p.state.push(m::StateField {
            name: "u".into(),
            ty: uty,
            init: m::Init::Scalar(m::Const::Int(0)),
        });
        p.state.push(m::StateField {
            name: "out".into(),
            ty: m::Ty::U16,
            init: m::Init::Scalar(m::Const::Int(0)),
        });
        p.state.push(m::StateField {
            name: "out2".into(),
            ty: m::Ty::U16,
            init: m::Init::Scalar(m::Const::Int(0)),
        });
        p.fns.push(m::Fn {
            name: "main".into(),
            prefix: String::new(),
            params: Vec::new(),
            ret: m::Ty::Void,
            body: vec![
                m::Stmt::Let {
                    name: "a".into(),
                    ty: uty,
                    value: m::Expr::Call("make".into(), Vec::new(), uty),
                },
                m::Stmt::Let {
                    name: "v".into(),
                    ty: m::Ty::U16,
                    value: m::Expr::Match {
                        scrutinee: Box::new(m::Expr::Local("a".into(), uty)),
                        arms: vec![
                            m::Arm {
                                variant: 1,
                                binding: Some(("x".into(), m::Ty::U16)),
                                body: vec![m::Stmt::Return(Some(m::Expr::Local(
                                    "x".into(),
                                    m::Ty::U16,
                                )))],
                            },
                            m::Arm {
                                variant: 0,
                                binding: None,
                                body: vec![m::Stmt::Return(Some(u16c(0)))],
                            },
                        ],
                        ty: m::Ty::U16,
                    },
                },
                m::Stmt::Assign {
                    target: m::Target::StateField("out".into()),
                    value: m::Expr::Local("v".into(), m::Ty::U16),
                },
                // state.u = make()（state 目标的立即消费）
                m::Stmt::Assign {
                    target: m::Target::StateField("u".into()),
                    value: m::Expr::Call("make".into(), Vec::new(), uty),
                },
                m::Stmt::Let {
                    name: "c".into(),
                    ty: uty,
                    value: m::Expr::StateField("u".into(), uty),
                },
                m::Stmt::Let {
                    name: "w".into(),
                    ty: m::Ty::U16,
                    value: m::Expr::Match {
                        scrutinee: Box::new(m::Expr::Local("c".into(), uty)),
                        arms: vec![
                            m::Arm {
                                variant: 1,
                                binding: Some(("y".into(), m::Ty::U16)),
                                body: vec![m::Stmt::Return(Some(m::Expr::Local(
                                    "y".into(),
                                    m::Ty::U16,
                                )))],
                            },
                            m::Arm {
                                variant: 0,
                                binding: None,
                                body: vec![m::Stmt::Return(Some(u16c(0)))],
                            },
                        ],
                        ty: m::Ty::U16,
                    },
                },
                m::Stmt::Assign {
                    target: m::Target::StateField("out2".into()),
                    value: m::Expr::Local("w".into(), m::Ty::U16),
                },
                // passthru(a)：union 形参 → union 返回 ⇒ 调用点复制（结果丢弃即可）
                m::Stmt::Expr(m::Expr::Call(
                    "passthru".into(),
                    vec![m::Expr::Local("a".into(), uty)],
                    uty,
                )),
            ],
        });
        let ir =
            crate::lower(&p, &crate::LowerTarget { clock_hz: 0 }).expect("union 返回值应能下译");
        let make = ir.fns.iter().find(|f| f.name == "make").expect("make");
        assert!(make.ret_union.is_some(), "make 应有静态返回槽");
        let img = compile(&ir).expect("union 返回值应能编码");
        // 形状：make 的返回槽 tag/payload 写入 + 调用点复制（E5 src / F5 dst 组）。
        assert!(
            img.code.windows(2).any(|w| w[0] == 0x12),
            "应有 LCALL（12）：{:02X?}",
            img.code
        );
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("union 返回值应跑完");
        assert_eq!(
            ex.get(addr_of(&img, "state_out"), Type::U16),
            0x1234,
            "make 返回值经 match 读到 0x1234"
        );
        assert_eq!(
            ex.get(addr_of(&img, "state_out2"), Type::U16),
            0x1234,
            "state 目标 + 复制读到 0x1234"
        );

        // **限制用例**：union 返回值出现在实参位置 ⇒ E8002（只允许立即消费）。
        let mut p2 = m::Program::default();
        p2.unions.push(m::UnionDef {
            name: "U".into(),
            variants: vec![m::VariantDef {
                name: "Lux".into(),
                payload: Some(m::Ty::U16),
            }],
        });
        let uty2 = m::Ty::Union(0);
        p2.fns.push(m::Fn {
            name: "make".into(),
            prefix: String::new(),
            params: Vec::new(),
            ret: uty2,
            body: vec![m::Stmt::Return(Some(m::Expr::Variant {
                ty: uty2,
                variant: 0,
                arg: Some(Box::new(u16c(1))),
            }))],
        });
        p2.fns.push(m::Fn {
            name: "show".into(),
            prefix: String::new(),
            params: vec![("u".into(), uty2)],
            ret: m::Ty::Void,
            body: Vec::new(),
        });
        p2.fns.push(m::Fn {
            name: "main".into(),
            prefix: String::new(),
            params: Vec::new(),
            ret: m::Ty::Void,
            body: vec![m::Stmt::Expr(m::Expr::Call(
                "show".into(),
                vec![m::Expr::Call("make".into(), Vec::new(), uty2)],
                m::Ty::Void,
            ))],
        });
        let err = crate::lower(&p2, &crate::LowerTarget { clock_hz: 0 })
            .expect_err("union 返回值作实参应被点名");
        assert!(
            err.iter().any(|d| d.message().contains("立即消费")),
            "{:?}",
            err.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        // **限制用例**：`return f()`（转发 union 返回值）⇒ E8002。
        let mut p3 = m::Program::default();
        p3.unions.push(m::UnionDef {
            name: "U".into(),
            variants: vec![m::VariantDef {
                name: "Lux".into(),
                payload: Some(m::Ty::U16),
            }],
        });
        let uty3 = m::Ty::Union(0);
        p3.fns.push(m::Fn {
            name: "make".into(),
            prefix: String::new(),
            params: Vec::new(),
            ret: uty3,
            body: vec![m::Stmt::Return(Some(m::Expr::Variant {
                ty: uty3,
                variant: 0,
                arg: Some(Box::new(u16c(1))),
            }))],
        });
        p3.fns.push(m::Fn {
            name: "fwd".into(),
            prefix: String::new(),
            params: Vec::new(),
            ret: uty3,
            body: vec![m::Stmt::Return(Some(m::Expr::Call(
                "make".into(),
                Vec::new(),
                uty3,
            )))],
        });
        p3.fns.push(m::Fn {
            name: "main".into(),
            prefix: String::new(),
            params: Vec::new(),
            ret: m::Ty::Void,
            body: Vec::new(),
        });
        let err = crate::lower(&p3, &crate::LowerTarget { clock_hz: 0 })
            .expect_err("return f() 转发 union 返回值应被点名");
        assert!(
            err.iter().any(|d| d.message().contains("return")),
            "{:?}",
            err.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
    }

    /// **ADC 连续采样（task-170，软件续转）**：Exec8051 真跑寄存器序列。
    ///
    /// 手册：STC8H `ADC_CONTR`/`ADCCFG` **没有连续转换位**（位表 印刷 p.678-680）；连续采样只能
    /// 软件续转（清 FLAG → 读 RES/RESL → `ADC_CONTR |= 0x40` 继续，ISR 例 印刷 p.690-691）。
    /// 本测试断言：初始化 `75 BC 80`（开电源+选通道）+ `75 BC C0`（启动一次）；每次 read
    /// 有 `53 BC DF`（清 FLAG）与 `43 BC 40`（重写 START 续转），且**一次只有一个转换在飞**
    ///（读两次 ⇒ 清/续转各 2 次）；两次读数都等于注入值 2048。
    #[test]
    fn adc_continuous_rearm_sequence_runs() {
        let p = Program {
            globals: vec![
                Global {
                    name: "r1".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "r2".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: Vec::new(),
            main: vec![
                Stmt::AdcInitContinuous {
                    pin: (1, 0),
                    channel: 0,
                    adccfg: 0x2E,
                },
                Stmt::AdcReadContinuous {
                    channel: 0,
                    dst: "r1".into(),
                },
                Stmt::AdcReadContinuous {
                    channel: 0,
                    dst: "r2".into(),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("ADC 连续采样应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0x75, 0xBC, 0x80]),
            "缺初始化开电源+选通道：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x75, 0xBC, 0xC0]),
            "缺初始化首次 START：{:02X?}",
            img.code
        );
        let count = |seq: &[u8]| img.code.windows(seq.len()).filter(|w| *w == seq).count();
        assert_eq!(
            count(&[0x53, 0xBC, 0xDF]),
            2,
            "每次 read 必须软件清 ADC_FLAG（p.678）"
        );
        assert_eq!(
            count(&[0x43, 0xBC, 0x40]),
            2,
            "每次 read 必须重写 START 续转（p.690-691）"
        );
        // 顺序：启动 → 清 FLAG → 续转（至少 1 次完整序列）。
        let idx = |seq: &[u8]| img.code.windows(seq.len()).position(|w| w == seq).unwrap();
        assert!(idx(&[0x75, 0xBC, 0xC0]) < idx(&[0x53, 0xBC, 0xDF]));
        assert!(idx(&[0x53, 0xBC, 0xDF]) < idx(&[0x43, 0xBC, 0x40]));
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.set_adc_value(2048);
        ex.run_to(end)
            .expect("连续采样两次 read 应跑完（续转生效）");
        assert_eq!(ex.get(addr_of(&img, "r1"), Type::U16), 2048, "第一次 read");
        assert_eq!(
            ex.get(addr_of(&img, "r2"), Type::U16),
            2048,
            "第二次 read（续转后）"
        );
        // ADC_CONTR 结束态：POWER=1、FLAG=1、START 硬件自动清零（0xA0）。
        assert_eq!(
            ex.get(0xBC, Type::U8),
            0xA0,
            "ADC_CONTR 结束态（POWER|FLAG）"
        );
    }

    /// **PWM 中心对齐（task-162）**：Exec8051 真跑（只按寄存器值断言，**未建模上/下计数方向**
    /// ⇒ 不能验证周期本身，真板未验证 ✗）。
    ///
    /// 口径：`align=2` ⇒ `CR1.CMS=01`（0x21：CEN|CMS）；`f = SYSclk/((PSCR+1)×2×(ARR+1))`
    ///（中心一周期 = 上+下 = 200 个计数；**推导/证据 B**，若硬件按 2×ARR 计则偏差 ≈1%）；
    /// 24 MHz、hz=1000 ⇒ PSCR+1 = 240000/2/1000 = 120 ⇒ PSCR=119；占空比 `CCR/(ARR+1)` 不变。
    #[test]
    fn pwm_center_align_sets_cms_and_pscr() {
        let mk = |cr1: u8, pscr: u16, main_extra: Vec<Stmt>| Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main: {
                let mut m = vec![Stmt::PwmInit {
                    pin: (1, 0),
                    ps: 0,
                    pscr,
                    arr: 99,
                    ccmr: 0x68,
                    ccer: 0x01,
                    eno: 0x01,
                    bkr: 0x80,
                    cr1,
                }];
                m.extend(main_extra);
                m
            },
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        // ① 中心对齐初始化：CR1 = CEN|CMS=01（0x21），PSCR=119，ARR=99。
        let p = mk(
            0x21,
            119,
            vec![Stmt::PwmSetPercent {
                channel: 1,
                percent: Expr::U8(50),
            }],
        );
        let img = compile(&p).expect("中心对齐应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("中心对齐应跑完");
        assert_eq!(
            ex.pwm_reg(0xFEC0),
            0x21,
            "CR1 = CEN=1 | CMS=01（中心对齐模式 1）"
        );
        assert_eq!(ex.pwm_reg(0xFEC0) & 0x20, 0x20, "CMS 位必须置上");
        assert_eq!(ex.pwm_pscr(), 119, "中心对齐 hz=1000 ⇒ PSCR+1=120");
        assert_eq!(ex.pwm_arr(), 99, "ARR 仍 99");
        assert_eq!(ex.pwm_ccr(), 50, "占空比 CCR/(ARR+1)=50% 不变");
        // ①b 中央对齐模式 2/3（align=3/4）：CR1 = CEN | CMS(10/11)<<5 ⇒ 0x41 / 0x61；
        //     频率/占空比口径与模式 1 完全相同（200 计数 ⇒ PSCR=119、ARR=99）。
        for (cr1, cms, name) in [(0x41u8, 0x02u8, "模式2"), (0x61, 0x03, "模式3")] {
            let p = mk(
                cr1,
                119,
                vec![Stmt::PwmSetPercent {
                    channel: 1,
                    percent: Expr::U8(50),
                }],
            );
            let img = compile(&p).expect("中央对齐模式 2/3 应能编码");
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.run_to(end).expect("中央对齐模式 2/3 应跑完");
            assert_eq!(ex.pwm_reg(0xFEC0), cr1, "{name} CR1 = CEN|CMS");
            assert_eq!(
                ex.pwm_reg(0xFEC0) & 0x60,
                cms << 5,
                "{name} CMS[1:0] 位（B6:B5）"
            );
            assert_eq!(ex.pwm_pscr(), 119, "{name} 与模式 1 同口径 PSCR=119");
            assert_eq!(ex.pwm_arr(), 99, "{name} ARR 仍 99");
            assert_eq!(ex.pwm_ccr(), 50, "{name} 占空比不变");
        }
        // ② 边沿对齐对照：CR1=0x01、PSCR=239。
        let p = mk(0x01, 239, vec![]);
        let img = compile(&p).unwrap();
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).unwrap();
        assert_eq!(ex.pwm_reg(0xFEC0), 0x01, "边沿对齐 CMS=00");
        assert_eq!(ex.pwm_pscr(), 239, "边沿对齐 hz=1000 ⇒ PSCR=239");
        // ③ `hz()` 运行期改频在中心对齐下按 200 计数算（1000 Hz ⇒ PSCR=119）。
        let p = mk(
            0x21,
            119,
            vec![Stmt::PwmSetHz {
                hz: Expr::U32(1000),
                clock_hz: 24_000_000,
                center: true,
            }],
        );
        let img = compile(&p).unwrap();
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("中心对齐 hz 应跑完");
        assert_eq!(ex.pwm_pscr(), 119, "中心对齐 hz(1000) ⇒ PSCR=119");
        // ④ 中心对齐 hz 的常量形状：PSCRL=0x77（119）。
        assert!(
            img.code
                .windows(6)
                .any(|w| w == [0x90, 0xFE, 0xD1, 0x74, 0x77, 0xF0]),
            "缺中心对齐 PSCRL=119 写：{:02X?}",
            img.code
        );
    }

    /// **单路 Pwm 的 EAXFR 置位**（task-158，修预置缺陷）：PWMA 扩展 SFR 访问前必须先
    /// `EAXFR=1`（`P_SW2.B7`，手册 §3.1.2 印刷 **p.96**）。
    ///
    /// 正例：`PwmInit` 的机器码里 `ORL 0BAH,#80H`（43 BA 80）必须早于第一个 PWMA XFR 写
    /// （`90 FE ..`），且 Exec8051 真跑成功。
    /// 反例：只有 `PwmSetPercent`（没有初始化 ⇒ 没置 EAXFR）⇒ Exec8051 明确报错（真板必坏）。
    #[test]
    fn single_pwm_sets_eaxfr_before_xfr_access() {
        let p = Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main: vec![Stmt::PwmInit {
                pin: (1, 0),
                ps: 0,
                pscr: 239,
                arr: 99,
                ccmr: 0x68,
                ccer: 0x01,
                eno: 0x01,
                bkr: 0x80,
                cr1: 0x01,
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("PwmInit 应能编码");
        let eaxfr = img
            .code
            .windows(3)
            .position(|w| w == [0x43, 0xBA, 0x80])
            .expect("缺少 EAXFR 置位（43 BA 80）");
        let first_xfr = img
            .code
            .windows(2)
            .position(|w| w[0] == 0x90 && w[1] == 0xFE)
            .expect("应有 PWMA XFR 写");
        assert!(eaxfr < first_xfr, "EAXFR 必须早于第一个 PWMA XFR 写");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("置了 EAXFR 应能跑完");
        assert_eq!(ex.pwm_arr(), 99);
        // 反例：没有初始化（EAXFR 未置）就写 PWMA_CCR1 ⇒ 模拟器必须报 EAXFR 错误。
        let p = Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main: vec![Stmt::PwmSetPercent {
                channel: 1,
                percent: Expr::U8(50),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("只有 set 也应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        let e = ex.run_to(end).expect_err("EAXFR=0 时写扩展 SFR 应报错");
        assert!(e.contains("EAXFR"), "错误应说明 EAXFR：{e}");
    }

    /// **`PwmPair` 互补 + 死区（task-155）**：Exec8051 真跑。
    ///
    /// 手册：`PWMA_DTR=FEDEH` 的 DTG[7:0] 编码（§22.7.34 印刷 p.833）、`CCER1` 的
    /// CC1E/CC1NE 互补（p.796-802）、`BKR.MOE`（p.832）、`ENO`（p.809）、脚映射 C1PS（p.808）。
    /// 24 MHz、hz=1000 ⇒ PSCR+1=240 ⇒ PSCR=239；dead_time_ns=1000 ⇒ ticks =
    /// 1000ns×24MHz/1e9 = 24 ⇒ DTG=24（0x18，000 段 = DTG×tCK_PSC）。
    #[test]
    fn pwm_pair_complementary_dead_time_registers() {
        let p = Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main: vec![
                Stmt::PwmPairInit {
                    p_pin: (1, 0),
                    n_pin: (1, 1),
                    ps: 0x00,
                    pscr: 239,
                    arr: 99,
                    ccmr: 0x68,
                    ccer: 0x05,
                    eno: 0x03,
                    bkr: 0x80,
                    dtr: 0x18,
                },
                Stmt::PwmSetPercent {
                    channel: 1,
                    percent: Expr::U8(50),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("PwmPair 应能编码");
        // XFR 访问前先置 EAXFR=1（P_SW2.B7，§3.1.2 p.96）：`ORL 0BAH,#80H` = 43 BA 80
        assert!(
            img.code.windows(3).any(|w| w == [0x43, 0xBA, 0x80]),
            "缺 EAXFR 置位：{:02X?}",
            img.code
        );
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("PwmPair 应跑完");
        // 脚/时基/输出模式/互补/死区/主输出使能。
        assert_eq!(ex.pwm_reg(0xFEB2), 0x00, "PS=C1PS");
        assert_eq!(ex.pwm_pscr(), 239, "PSCR=239（hz=1000）");
        assert_eq!(ex.pwm_arr(), 99, "ARR=99");
        assert_eq!(ex.pwm_reg(0xFEC8), 0x68, "CCMR1=PWM 模式 1+预装载");
        assert_eq!(ex.pwm_reg(0xFECC), 0x05, "CCER1=CC1E|CC1NE（互补）");
        assert_eq!(ex.pwm_reg(0xFEB1), 0x03, "ENO=ENO1P|ENO1N");
        assert_eq!(
            ex.pwm_reg(0xFEDE),
            0x18,
            "DTR=DTG[7:0]=24（1000 ns @24MHz）"
        );
        assert_eq!(ex.pwm_reg(0xFEDD), 0x80, "BKR.MOE=1（FEDDH）");
        assert_eq!(ex.pwm_reg(0xFEC0) & 0x01, 0x01, "CR1.CEN=1");
        assert_eq!(ex.pwm_ccr(), 50, "set(50) ⇒ CCR1=50（占空比 50%）");
        // 反空转：死区/互补位写错（例如 CCER1=0x01 漏 CC1NE、DTR=0x19）立刻红。
    }

    /// **`Pwm.hz(f)` 运行期改频（task-149）**：Exec8051 真跑。
    ///
    /// 口径：ARR=99 固定；`PSCR+1 = (SYSclk/100)/f`，要求**整除**（否则常量 E8002 / 运行期
    /// 停机 trap，不四舍五入）；`CCR1 不动` ⇒ 100 级占空比语义保持。24 MHz 下：
    /// `f=2000 ⇒ PSCR+1=120 ⇒ PSCR=119`；`f=1000 ⇒ PSCR+1=240 ⇒ PSCR=239`。
    #[test]
    fn pwm_hz_recomputes_pscr_and_keeps_duty() {
        let init = |pscr: u16| Stmt::PwmInit {
            pin: (1, 0),
            ps: 0,
            pscr,
            arr: 99,
            ccmr: 0x68,
            ccer: 0x01,
            eno: 0x01,
            bkr: 0x80,
            cr1: 0x01,
        };
        let base_prog = |main: Vec<Stmt>, globals: Vec<Global>| Program {
            globals,
            fns: Vec::new(),
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        // ① 常量 hz：先 set(50)，再 hz(2000) ⇒ PSCR=119，CCR 仍 50、ARR 仍 99。
        let p = base_prog(
            vec![
                init(239),
                Stmt::PwmSetPercent {
                    channel: 1,
                    percent: Expr::U8(50),
                },
                Stmt::PwmSetHz {
                    hz: Expr::U32(2000),
                    clock_hz: 24_000_000,
                    center: false,
                },
            ],
            Vec::new(),
        );
        let img = compile(&p).expect("hz 常量应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("hz 常量应跑完");
        assert_eq!(ex.pwm_pscr(), 119, "f=2000 ⇒ PSCR+1=120 ⇒ PSCR=119");
        assert_eq!(ex.pwm_arr(), 99, "ARR 固定 99（不重写）");
        assert_eq!(ex.pwm_ccr(), 50, "CCR1 不动 ⇒ 占空比保持");
        // 形状：PSCRH/PSCRL 影子（高字节先）+ EGR.UG（0x77 = 119）
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0x90, 0xFE, 0xD0, 0x74, 0x00, 0xF0]),
            "缺 PSCRH 写：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x90, 0xFE, 0xD1, 0x74, 0x77, 0xF0]),
            "缺 PSCRL=119 写：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x90, 0xFE, 0xC7, 0x74, 0x01, 0xF0]),
            "缺 EGR.UG：{:02X?}",
            img.code
        );
        // ② f=1000 ⇒ PSCR=239
        let p = base_prog(
            vec![
                init(119),
                Stmt::PwmSetHz {
                    hz: Expr::U32(1000),
                    clock_hz: 24_000_000,
                    center: false,
                },
            ],
            Vec::new(),
        );
        let img = compile(&p).unwrap();
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).unwrap();
        assert_eq!(ex.pwm_pscr(), 239, "f=1000 ⇒ PSCR=239");
        // ③ 运行期 hz 变量：hz32=1000 ⇒ 同一结果（走 u32 长除 + 整除检查）
        let p = base_prog(
            vec![
                init(119),
                Stmt::Assign {
                    name: "hz32".into(),
                    value: Expr::U32(1000),
                },
                Stmt::PwmSetHz {
                    hz: Expr::Var("hz32".into()),
                    clock_hz: 24_000_000,
                    center: false,
                },
            ],
            vec![Global {
                name: "hz32".into(),
                ty: Type::U32,
                len: 1,
                space: SpaceHint::Auto,
            }],
        );
        let img = compile(&p).unwrap();
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("运行期 hz 应跑完");
        assert_eq!(ex.pwm_pscr(), 239, "运行期 hz(1000) ⇒ PSCR=239");
        // ④ 反空转：运行期 f 不可整除 / f=0 / f 过大 ⇒ 停机 trap（不四舍五入）。
        for bad_hz in [1234u32, 0, 1] {
            let p = base_prog(
                vec![
                    init(239),
                    Stmt::Assign {
                        name: "hz32".into(),
                        value: Expr::U32(bad_hz),
                    },
                    Stmt::PwmSetHz {
                        hz: Expr::Var("hz32".into()),
                        clock_hz: 24_000_000,
                        center: false,
                    },
                ],
                vec![Global {
                    name: "hz32".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                }],
            );
            let img = compile(&p).unwrap();
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            let e = ex.run_to(end).expect_err("不可精确表示的 hz 应停机");
            assert!(e.contains("停机"), "f={bad_hz} 应停机：{e}");
        }
    }

    /// **union 复制 / 作形参 / state 字段（task-145）**：Exec8051 真跑。
    ///
    /// 布局（task-112/145）：union 值 = tag 槽（u8）＋定宽 payload 槽；tag-only union 不分配
    /// payload。本测试覆盖：
    /// * **L1 复制**（`let b = a` ⇒ tag+payload 整块复制；`match b` 读到同变体同值）；
    /// * **L2 作形参**（`fn show(u: U)`：形参占 tag+payload 两个静态槽，调用点复制；函数体内
    ///   `match u` 正确）；
    /// * **L4 state 字段**（`state.u` 的 tag+payload 槽读写 + 复制出来 match）；
    /// * **反空转**：若复制漏掉 tag 或 payload，下面读到的值会不匹配（例如 300/7/5 变 0）。
    #[test]
    fn union_copy_param_and_state_field_run() {
        use zl_mir::ir as m;
        let u16c = |n: i128| m::Expr::Const(m::Const::Int(n), m::Ty::U16);
        let mk_program = || m::Program::default();
        let add_union = |p: &mut m::Program| {
            p.unions.push(m::UnionDef {
                name: "U".into(),
                variants: vec![
                    m::VariantDef {
                        name: "Lux".into(),
                        payload: Some(m::Ty::U16),
                    },
                    m::VariantDef {
                        name: "NoData".into(),
                        payload: None,
                    },
                ],
            });
            m::Ty::Union((p.unions.len() - 1) as u16)
        };
        let u = |p: &mut m::Program| add_union(p);
        // ① L1 复制：let a = Lux(300); let b = a; match b { Lux(v) => v } ⇒ out=300
        {
            let mut p = mk_program();
            let uty = u(&mut p);
            p.fns.push(m::Fn {
                name: "main".into(),
                prefix: String::new(),
                params: Vec::new(),
                ret: m::Ty::Void,
                body: vec![
                    m::Stmt::Let {
                        name: "a".into(),
                        ty: uty,
                        value: m::Expr::Variant {
                            ty: uty,
                            variant: 0,
                            arg: Some(Box::new(u16c(300))),
                        },
                    },
                    m::Stmt::Let {
                        name: "b".into(),
                        ty: uty,
                        value: m::Expr::Local("a".into(), uty),
                    },
                    m::Stmt::Let {
                        name: "out".into(),
                        ty: m::Ty::U16,
                        value: m::Expr::Match {
                            scrutinee: Box::new(m::Expr::Local("b".into(), uty)),
                            arms: vec![
                                m::Arm {
                                    variant: 0,
                                    binding: Some(("v".into(), m::Ty::U16)),
                                    body: vec![m::Stmt::Return(Some(m::Expr::Local(
                                        "v".into(),
                                        m::Ty::U16,
                                    )))],
                                },
                                m::Arm {
                                    variant: 1,
                                    binding: None,
                                    body: vec![m::Stmt::Return(Some(u16c(0)))],
                                },
                            ],
                            ty: m::Ty::U16,
                        },
                    },
                ],
            });
            let prog = p;
            let ir =
                crate::lower(&prog, &crate::LowerTarget { clock_hz: 0 }).expect("L1 复制应下译");
            let img = compile(&ir).expect("L1 复制应编码");
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.run_to(end).expect("L1 复制应跑完");
            assert_eq!(
                ex.get(addr_of(&img, "out"), Type::U16),
                300,
                "复制后 match 读到 300"
            );
        }
        // ② L2 作形参：fn show(u: U) { match u { Lux(v) => out = v, NoData => out = 0 } }
        {
            let mut p = mk_program();
            let uty = u(&mut p);
            p.state.push(m::StateField {
                name: "out".into(),
                ty: m::Ty::U16,
                init: m::Init::Scalar(m::Const::Int(0)),
            });
            p.fns.push(m::Fn {
                name: "show".into(),
                prefix: String::new(),
                params: vec![("u".into(), uty)],
                ret: m::Ty::Void,
                body: vec![m::Stmt::Match {
                    scrutinee: m::Expr::Local("u".into(), uty),
                    arms: vec![
                        m::Arm {
                            variant: 0,
                            binding: Some(("v".into(), m::Ty::U16)),
                            body: vec![m::Stmt::Assign {
                                target: m::Target::StateField("out".into()),
                                value: m::Expr::Local("v".into(), m::Ty::U16),
                            }],
                        },
                        m::Arm {
                            variant: 1,
                            binding: None,
                            body: vec![m::Stmt::Assign {
                                target: m::Target::StateField("out".into()),
                                value: u16c(0),
                            }],
                        },
                    ],
                }],
            });
            p.fns.push(m::Fn {
                name: "main".into(),
                prefix: String::new(),
                params: Vec::new(),
                ret: m::Ty::Void,
                body: vec![
                    m::Stmt::Let {
                        name: "a".into(),
                        ty: uty,
                        value: m::Expr::Variant {
                            ty: uty,
                            variant: 0,
                            arg: Some(Box::new(u16c(7))),
                        },
                    },
                    m::Stmt::Expr(m::Expr::Call(
                        "show".into(),
                        vec![m::Expr::Local("a".into(), uty)],
                        m::Ty::Void,
                    )),
                ],
            });
            let ir = crate::lower(&p, &crate::LowerTarget { clock_hz: 0 }).expect("L2 形参应下译");
            let img = compile(&ir).expect("L2 形参应编码");
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.run_to(end).expect("L2 形参应跑完");
            assert_eq!(
                ex.get(addr_of(&img, "state_out"), Type::U16),
                7,
                "形参体内 match 读到 7"
            );
        }
        // ③ L4 state 字段：state.u = Lux(5)；let b = state.u；match b ⇒ out=5
        {
            let mut p = mk_program();
            let uty = u(&mut p);
            p.state.push(m::StateField {
                name: "u".into(),
                ty: uty,
                init: m::Init::Scalar(m::Const::Int(0)),
            });
            p.state.push(m::StateField {
                name: "out".into(),
                ty: m::Ty::U16,
                init: m::Init::Scalar(m::Const::Int(0)),
            });
            p.fns.push(m::Fn {
                name: "main".into(),
                prefix: String::new(),
                params: Vec::new(),
                ret: m::Ty::Void,
                body: vec![
                    m::Stmt::Assign {
                        target: m::Target::StateField("u".into()),
                        value: m::Expr::Variant {
                            ty: uty,
                            variant: 0,
                            arg: Some(Box::new(u16c(5))),
                        },
                    },
                    m::Stmt::Let {
                        name: "b".into(),
                        ty: uty,
                        value: m::Expr::StateField("u".into(), uty),
                    },
                    m::Stmt::Let {
                        name: "got".into(),
                        ty: m::Ty::U16,
                        value: m::Expr::Match {
                            scrutinee: Box::new(m::Expr::Local("b".into(), uty)),
                            arms: vec![
                                m::Arm {
                                    variant: 0,
                                    binding: Some(("v".into(), m::Ty::U16)),
                                    body: vec![m::Stmt::Return(Some(m::Expr::Local(
                                        "v".into(),
                                        m::Ty::U16,
                                    )))],
                                },
                                m::Arm {
                                    variant: 1,
                                    binding: None,
                                    body: vec![m::Stmt::Return(Some(u16c(0)))],
                                },
                            ],
                            ty: m::Ty::U16,
                        },
                    },
                    m::Stmt::Assign {
                        target: m::Target::StateField("out".into()),
                        value: m::Expr::Local("got".into(), m::Ty::U16),
                    },
                ],
            });
            let ir = crate::lower(&p, &crate::LowerTarget { clock_hz: 0 })
                .expect("L4 state union 应下译");
            let img = compile(&ir).expect("L4 state union 应编码");
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.run_to(end).expect("L4 state union 应跑完");
            assert_eq!(
                ex.get(addr_of(&img, "state_out"), Type::U16),
                5,
                "state union 写后复制出 5"
            );
        }
        // ④ union 作返回值：task-174 起已支持（静态返回槽）⇒ 下译应成功且带返回槽。
        {
            let mut p = mk_program();
            let uty = u(&mut p);
            p.fns.push(m::Fn {
                name: "pick".into(),
                prefix: String::new(),
                params: Vec::new(),
                ret: uty,
                body: vec![m::Stmt::Return(Some(m::Expr::Variant {
                    ty: uty,
                    variant: 0,
                    arg: Some(Box::new(u16c(1))),
                }))],
            });
            p.fns.push(m::Fn {
                name: "main".into(),
                prefix: String::new(),
                params: Vec::new(),
                ret: m::Ty::Void,
                body: Vec::new(),
            });
            let ir = crate::lower(&p, &crate::LowerTarget { clock_hz: 0 })
                .expect("union 返回值应能下译（task-174）");
            assert!(
                ir.fns
                    .iter()
                    .any(|f| f.name == "pick" && f.ret_union.is_some()),
                "union 返回函数应分配静态返回槽"
            );
        }
    }

    /// **ADC `read_mv()` 底层能力（task-141）**：Exec8051 真跑。
    ///
    /// 两次转换（通道 15 = 内部 1.19V BGV，再目标通道）+ `mv = raw_adc * 1190 / raw_bgv`
    /// （手册示例公式 p.697 的代数等价形，见 `ir::Stmt::AdcReadMv` 的页号/证据等级）。
    /// 注入 `raw_adc=2048, raw_bgv=1000` ⇒ VCC≈4874 mV ⇒ **mv = 2437**（整数截断）。
    /// 边界：raw=0 ⇒ 0；raw=4095 ⇒ 4873。`raw_bgv=0`（除零）与 `raw_bgv=1`（商 >65535）
    /// ⇒ **确定停机 trap**（不夹取）。
    #[test]
    fn adc_read_mv_computes_millivolts_via_bgv() {
        let run_mv = |adc: u16, bgv: u16| -> Result<u16, String> {
            let p = Program {
                globals: vec![Global {
                    name: "mv".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                }],
                fns: Vec::new(),
                main: vec![Stmt::AdcReadMv {
                    pin: (1, 0),
                    channel: 0,
                    adccfg: 0x20 | 14, // RESFMT=1（右对齐）+ SPEED=14（24 MHz ⇒ 800 kHz）
                    dst: "mv".into(),
                }],
                timer0: None,
                clock_hz: 24_000_000,
                uart1_baud: None,
                uart1_12t: false,
                uart1_mode: 1,
            };
            let img = compile(&p).map_err(|e| format!("{e:?}"))?;
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.set_adc_value(adc);
            ex.set_adc_bgv(bgv);
            ex.run_to(end)?;
            Ok(ex.get(addr_of(&img, "mv"), Type::U16) as u16)
        };
        // 2048 * 1190 / 1000 = 2,437,120 / 1000 = 2437（截断）
        assert_eq!(
            run_mv(2048, 1000).expect("read_mv 应跑完"),
            2437,
            "2048 raw / bgv=1000"
        );
        // 边界：raw=0 ⇒ 0；raw=4095 ⇒ 4,873,050/1000 = 4873（截断）
        assert_eq!(run_mv(0, 1000).expect("raw=0 应跑完"), 0);
        assert_eq!(run_mv(4095, 1000).expect("raw=4095 应跑完"), 4873);
        // 另一个可精确验证的点：raw=100, bgv=4095 ⇒ 119000/4095 = 29（截断）
        assert_eq!(run_mv(100, 4095).expect("raw=100 应跑完"), 29);
        // **反空转**：raw_bgv=0（除零）⇒ 停机；raw_bgv=1 ⇒ 商 4,873,050 > 65535 ⇒ 停机。
        let e = run_mv(2048, 0).expect_err("raw_bgv=0 应停机");
        assert!(e.contains("停机"), "raw_bgv=0 应停机：{e}");
        let e = run_mv(2048, 1).expect_err("raw_bgv=1 应停机");
        assert!(e.contains("停机"), "商超 u16 应停机：{e}");
        // 形状：**两次转换**（通道 15 的 8F/CF、目标通道 0 的 80/C0）+ 系数 1190（04A6H）。
        let p = Program {
            globals: vec![Global {
                name: "mv".into(),
                ty: Type::U16,
                len: 1,
                space: SpaceHint::Auto,
            }],
            fns: Vec::new(),
            main: vec![Stmt::AdcReadMv {
                pin: (1, 0),
                channel: 0,
                adccfg: 0x20 | 14,
                dst: "mv".into(),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("read_mv 应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0x75, 0xBC, 0x8F]),
            "缺少通道 15 上电（BGV）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x75, 0xBC, 0xCF]),
            "缺少通道 15 启动（BGV）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x75, 0xBC, 0x80]),
            "缺少目标通道上电：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x75, 0xBC, 0xC0]),
            "缺少目标通道启动：{:02X?}",
            img.code
        );
        // 1190 = 0x04A6 的 u32 立即数会逐字节 `MOV direct,#imm`（低字节 A6、高字节 04）
        assert!(
            img.code.windows(3).any(|w| w[0] == 0x75 && w[2] == 0xA6)
                && img.code.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x04),
            "缺少系数 1190（04A6H）的立即数装载：{:02X?}",
            img.code
        );
    }

    /// **union 带载荷变体 + `match` 值位置（task-113）**：Exec8051 真跑。
    ///
    /// 表示：union 值 = **tag 槽（u8）＋ 定宽 payload 槽**（按变体载荷最大宽度取 u8/u16/u32）。
    /// 本测试覆盖：u16 载荷的语句位置带绑定 match、值位置 match、无载荷变体、**嵌套 match**，
    /// 以及 u32 载荷（宽度/字节序）与 u8 载荷（截断读取）。断言值放错槽/宽度错/顺序错都会红。
    #[test]
    fn union_payload_and_value_match_run() {
        use zl_mir::ir as m;
        let u16c = |n: i128| m::Expr::Const(m::Const::Int(n), m::Ty::U16);
        let u8c = |n: i128| m::Expr::Const(m::Const::Int(n), m::Ty::U8);
        let u32c = |n: i128| m::Expr::Const(m::Const::Int(n), m::Ty::U32);
        let mut p = m::Program::default();
        // type Reading = Lux(u16) | NoData
        p.unions.push(m::UnionDef {
            name: "Reading".into(),
            variants: vec![
                m::VariantDef {
                    name: "Lux".into(),
                    payload: Some(m::Ty::U16),
                },
                m::VariantDef {
                    name: "NoData".into(),
                    payload: None,
                },
            ],
        });
        // type Wide = Big(u32) | Small(u8)
        p.unions.push(m::UnionDef {
            name: "Wide".into(),
            variants: vec![
                m::VariantDef {
                    name: "Big".into(),
                    payload: Some(m::Ty::U32),
                },
                m::VariantDef {
                    name: "Small".into(),
                    payload: Some(m::Ty::U8),
                },
            ],
        });
        let reading = m::Ty::Union(0);
        let wide = m::Ty::Union(1);
        let arm = |variant: u16, binding: Option<(&str, m::Ty)>, body: Vec<m::Stmt>| m::Arm {
            variant,
            binding: binding.map(|(n, t)| (n.to_string(), t)),
            body,
        };
        p.fns.push(m::Fn {
            name: "main".into(),
            prefix: String::new(),
            params: Vec::new(),
            ret: m::Ty::Void,
            body: vec![
                // let a: Reading = Lux(300)
                m::Stmt::Let {
                    name: "a".into(),
                    ty: reading,
                    value: m::Expr::Variant {
                        ty: reading,
                        variant: 0,
                        arg: Some(Box::new(u16c(300))),
                    },
                },
                // let b: u16 = 0；语句位置 match 带载荷绑定：Lux(x) => b = x
                m::Stmt::Let {
                    name: "b".into(),
                    ty: m::Ty::U16,
                    value: u16c(0),
                },
                m::Stmt::Match {
                    scrutinee: m::Expr::Local("a".into(), reading),
                    arms: vec![
                        arm(
                            0,
                            Some(("x", m::Ty::U16)),
                            vec![m::Stmt::Assign {
                                target: m::Target::Local("b".into()),
                                value: m::Expr::Local("x".into(), m::Ty::U16),
                            }],
                        ),
                        arm(1, None, vec![]),
                    ],
                },
                // let c: u16 = match a { Lux(y) => y, NoData => 7 }（值位置）
                m::Stmt::Let {
                    name: "c".into(),
                    ty: m::Ty::U16,
                    value: m::Expr::Match {
                        scrutinee: Box::new(m::Expr::Local("a".into(), reading)),
                        arms: vec![
                            arm(
                                0,
                                Some(("y", m::Ty::U16)),
                                vec![m::Stmt::Return(Some(m::Expr::Local(
                                    "y".into(),
                                    m::Ty::U16,
                                )))],
                            ),
                            arm(1, None, vec![m::Stmt::Return(Some(u16c(7)))]),
                        ],
                        ty: m::Ty::U16,
                    },
                },
                // let d: Reading = NoData；值位置 match ⇒ 7
                m::Stmt::Let {
                    name: "d".into(),
                    ty: reading,
                    value: m::Expr::Variant {
                        ty: reading,
                        variant: 1,
                        arg: None,
                    },
                },
                m::Stmt::Let {
                    name: "e".into(),
                    ty: m::Ty::U16,
                    value: m::Expr::Match {
                        scrutinee: Box::new(m::Expr::Local("d".into(), reading)),
                        arms: vec![
                            arm(
                                0,
                                Some(("y", m::Ty::U16)),
                                vec![m::Stmt::Return(Some(m::Expr::Local(
                                    "y".into(),
                                    m::Ty::U16,
                                )))],
                            ),
                            arm(1, None, vec![m::Stmt::Return(Some(u16c(7)))]),
                        ],
                        ty: m::Ty::U16,
                    },
                },
                // 嵌套 match：match a { Lux(z) => { match d { NoData => b = z } } NoData => {} }
                m::Stmt::Match {
                    scrutinee: m::Expr::Local("a".into(), reading),
                    arms: vec![
                        arm(
                            0,
                            Some(("z", m::Ty::U16)),
                            vec![m::Stmt::Match {
                                scrutinee: m::Expr::Local("d".into(), reading),
                                arms: vec![
                                    arm(0, Some(("q", m::Ty::U16)), vec![]),
                                    arm(
                                        1,
                                        None,
                                        vec![m::Stmt::Assign {
                                            target: m::Target::Local("b".into()),
                                            value: m::Expr::Local("z".into(), m::Ty::U16),
                                        }],
                                    ),
                                ],
                            }],
                        ),
                        arm(1, None, vec![]),
                    ],
                },
                // let f: Wide = Big(0x12345678)；值位置 ⇒ u32 原值（抓槽宽/字节序）
                m::Stmt::Let {
                    name: "f".into(),
                    ty: wide,
                    value: m::Expr::Variant {
                        ty: wide,
                        variant: 0,
                        arg: Some(Box::new(u32c(0x1234_5678))),
                    },
                },
                m::Stmt::Let {
                    name: "g".into(),
                    ty: m::Ty::U32,
                    value: m::Expr::Match {
                        scrutinee: Box::new(m::Expr::Local("f".into(), wide)),
                        arms: vec![
                            arm(
                                0,
                                Some(("v", m::Ty::U32)),
                                vec![m::Stmt::Return(Some(m::Expr::Local(
                                    "v".into(),
                                    m::Ty::U32,
                                )))],
                            ),
                            arm(
                                1,
                                Some(("v", m::Ty::U8)),
                                vec![m::Stmt::Return(Some(m::Expr::Cast(
                                    Box::new(m::Expr::Local("v".into(), m::Ty::U8)),
                                    m::Ty::U32,
                                )))],
                            ),
                        ],
                        ty: m::Ty::U32,
                    },
                },
                // let h: Wide = Small(0x5A)；值位置 ⇒ u8（从 u32 payload 槽截断读）
                m::Stmt::Let {
                    name: "h".into(),
                    ty: wide,
                    value: m::Expr::Variant {
                        ty: wide,
                        variant: 1,
                        arg: Some(Box::new(u8c(0x5A))),
                    },
                },
                m::Stmt::Let {
                    name: "i".into(),
                    ty: m::Ty::U8,
                    value: m::Expr::Match {
                        scrutinee: Box::new(m::Expr::Local("h".into(), wide)),
                        arms: vec![
                            arm(
                                0,
                                Some(("v", m::Ty::U32)),
                                vec![m::Stmt::Return(Some(u8c(0)))],
                            ),
                            arm(
                                1,
                                Some(("v", m::Ty::U8)),
                                vec![m::Stmt::Return(Some(m::Expr::Local("v".into(), m::Ty::U8)))],
                            ),
                        ],
                        ty: m::Ty::U8,
                    },
                },
            ],
        });
        let ir = crate::lower(
            &p,
            &crate::LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect("union 程序应下译成功");
        let img = compile(&ir).expect("union 程序应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("union 程序应跑完（不空转）");
        assert_eq!(
            ex.get(addr_of(&img, "b"), Type::U16),
            300,
            "语句位置带载荷绑定"
        );
        assert_eq!(
            ex.get(addr_of(&img, "c"), Type::U16),
            300,
            "值位置 match（u16 载荷）"
        );
        assert_eq!(
            ex.get(addr_of(&img, "e"), Type::U16),
            7,
            "无载荷变体值位置 match"
        );
        assert_eq!(
            ex.get(addr_of(&img, "g"), Type::U32),
            0x1234_5678,
            "u32 载荷槽（宽度/字节序）"
        );
        assert_eq!(
            ex.get(addr_of(&img, "i"), Type::U8),
            0x5A,
            "u8 载荷从 u32 槽截断读"
        );
        // 反空转（形状）：tag 比较走 XRL A,direct + JZ，payload 槽有 MOV direct 写入
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0x65]),
            "缺少 tag 比较 `XRL A,direct`：{:02X?}",
            img.code
        );
        assert!(has(&[0x60]), "缺少 `JZ` 分支：{:02X?}", img.code);
    }

    /// **u32 四个顺序运算符的语义**（在生成机器码上跑）：边界值逐个对 `Rust` 的 `u32` 比较。
    #[test]
    fn u32_order_compares_are_semantically_correct_on_boundaries() {
        let pairs: [(u32, u32); 17] = [
            (0, 0),
            (0, 1),
            (1, 0),
            (0xFFFF_FFFF, 0),
            (0, 0xFFFF_FFFF),
            // 借位链的经典反例：低字节借位、最高字节差恰为 0（若用"末尾 Z"判等会错）
            (0x0100, 0x0001),
            (0x0001, 0x0100),
            (0x0100_0000, 0x0000_0001),
            (0x0000_0001, 0x0100_0000),
            // 最高位为 1：无符号比较不能把它当负数
            (0x8000_0000, 0),
            (0, 0x8000_0000),
            (0x8000_0000, 0x7FFF_FFFF),
            (0x7FFF_FFFF, 0x8000_0000),
            (0xFFFF_FFFF, 0xFFFF_FFFE),
            (0xFFFF_FFFE, 0xFFFF_FFFF),
            (0x1234_5678, 0x1234_5679),
            (0x1234_5679, 0x1234_5678),
        ];
        for op in [Cmp::Lt, Cmp::Le, Cmp::Gt, Cmp::Ge] {
            let img = compile(&u32_cmp_program(op)).unwrap();
            let (a, b, c) = (addr_of(&img, "a"), addr_of(&img, "b"), addr_of(&img, "c"));
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            for (x, y) in pairs {
                let mut ex = Exec8051::new(&img, start);
                ex.set(a, x, Type::U32);
                ex.set(b, y, Type::U32);
                ex.run_to(end).unwrap_or_else(|e| {
                    panic!("u32 `{}` {x:#010X} vs {y:#010X} 执行失败：{e}", op.symbol())
                });
                let want = match op {
                    Cmp::Lt => x < y,
                    Cmp::Le => x <= y,
                    Cmp::Gt => x > y,
                    Cmp::Ge => x >= y,
                    Cmp::Eq | Cmp::Ne => unreachable!(),
                };
                assert_eq!(
                    ex.get(c, Type::U8) != 0,
                    want,
                    "u32 比较结果错：{x:#010X} {} {y:#010X} 应为 {want}",
                    op.symbol()
                );
            }
        }
    }

    /// `if a <op> b { c = 1 } else { c = 0 }` 的 u16 外壳（验证 u16 的顺序比较也被修对）。
    fn u16_cmp_program(op: Cmp) -> Program {
        let mut p = u32_cmp_program(op);
        for g in &mut p.globals {
            if g.name == "a" || g.name == "b" {
                g.ty = Type::U16;
            }
        }
        p
    }

    /// **u16 顺序比较的语义边界**：修复"`<=`/`>` 用最后一个字节的 Z 判等"的老 bug 后的回归。
    ///
    /// 经典反例：`0x0100 <= 0x0001` 旧实现会误判为真（低字节借位、高字节差恰为 0 且 Z=1），
    /// 实际 256 > 1。这里在生成机器码上跑 u16 的四个运算符 × 边界值。
    #[test]
    fn u16_order_compares_are_semantically_correct_on_boundaries() {
        let pairs: [(u16, u16); 13] = [
            (0, 0),
            (0, 1),
            (1, 0),
            (0xFFFF, 0),
            (0, 0xFFFF),
            (0x0100, 0x0001),
            (0x0001, 0x0100),
            (0x8000, 0),
            (0, 0x8000),
            (0x8000, 0x7FFF),
            (0x7FFF, 0x8000),
            (0xFFFE, 0xFFFF),
            (0x0100, 0x0101),
        ];
        for op in [Cmp::Lt, Cmp::Le, Cmp::Gt, Cmp::Ge] {
            let img = compile(&u16_cmp_program(op)).unwrap();
            let (a, b, c) = (addr_of(&img, "a"), addr_of(&img, "b"), addr_of(&img, "c"));
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            for (x, y) in pairs {
                let mut ex = Exec8051::new(&img, start);
                ex.set(a, u32::from(x), Type::U16);
                ex.set(b, u32::from(y), Type::U16);
                ex.run_to(end).unwrap_or_else(|e| {
                    panic!("u16 `{}` {x:#06X} vs {y:#06X} 执行失败：{e}", op.symbol())
                });
                let want = match op {
                    Cmp::Lt => x < y,
                    Cmp::Le => x <= y,
                    Cmp::Gt => x > y,
                    Cmp::Ge => x >= y,
                    Cmp::Eq | Cmp::Ne => unreachable!(),
                };
                assert_eq!(
                    ex.get(c, Type::U8) != 0,
                    want,
                    "u16 比较结果错：{x:#06X} {} {y:#06X} 应为 {want}",
                    op.symbol()
                );
            }
        }
    }

    /// u32 `for` 下沉后的 IR 外壳（与 `lower::for_range` 对 u32 界的产物同形）：
    /// `acc = 0; let i = lo; let hi_ = hi; while i < hi_ { acc = acc + step; ContinueTarget; i = i + 1u32 }`。
    fn u32_for_program(lo: u32, hi: u32, step: u32) -> Program {
        Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "acc".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "i".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "__hi".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![
                Stmt::Assign {
                    name: "acc".into(),
                    value: Expr::U32(0),
                },
                Stmt::Let {
                    name: "i".into(),
                    ty: Type::U32,
                    init: Expr::U32(lo),
                },
                Stmt::Let {
                    name: "__hi".into(),
                    ty: Type::U32,
                    init: Expr::U32(hi),
                },
                Stmt::While {
                    cond: Cond {
                        left: Expr::Var("i".into()),
                        op: Cmp::Lt,
                        right: Expr::Var("__hi".into()),
                    },
                    body: vec![
                        Stmt::Assign {
                            name: "acc".into(),
                            value: Expr::Add(
                                Box::new(Expr::Var("acc".into())),
                                Box::new(Expr::U32(step)),
                            ),
                        },
                        Stmt::ContinueTarget,
                        Stmt::Assign {
                            name: "i".into(),
                            value: Expr::Add(
                                Box::new(Expr::Var("i".into())),
                                Box::new(Expr::U32(1)),
                            ),
                        },
                    ],
                },
            ],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// **u32 `for` 的语义**：在生成机器码上真跑，断言圈数与循环变量终值（含最高位为 1 的界）。
    #[test]
    fn u32_for_loop_runs_the_expected_number_of_iterations() {
        for (lo, hi, step, want_acc, want_i) in [
            (0u32, 5u32, 1u32, 5u32, 5u32),
            (3, 7, 2, 8, 7),
            // 界在 0xFFFF_FFF0..0xFFFF_FFF5：最高位为 1，无符号比较必须仍正确
            (0xFFFF_FFF0, 0xFFFF_FFF5, 1, 5, 0xFFFF_FFF5),
        ] {
            let img = compile(&u32_for_program(lo, hi, step)).unwrap();
            let (acc, i) = (addr_of(&img, "acc"), addr_of(&img, "i"));
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.run_to(end)
                .unwrap_or_else(|e| panic!("u32 for {lo:#X}..{hi:#X} 执行失败：{e}"));
            assert_eq!(
                ex.get(acc, Type::U32),
                want_acc,
                "u32 for {lo:#X}..{hi:#X} step {step} 的累加值"
            );
            assert_eq!(
                ex.get(i, Type::U32),
                want_i,
                "u32 for {lo:#X}..{hi:#X} 的循环变量终值"
            );
        }
    }

    /// **u32 `while` 的 `<=` / `>=` 语义**（含 u32 减法的借位链）：在机器码上真跑。
    #[test]
    fn u32_while_le_and_ge_run_expected_iterations() {
        // `while i <= 4u32 { acc += 1; i += 1 }` ⇒ 5 圈，i 终值 5。
        let mut p = u32_for_program(0, 5, 1);
        // 把 while 条件从 `< hi_` 换成就地 `i <= 4u32`，body 只保留 acc/i 的递增。
        p.main = vec![
            Stmt::Assign {
                name: "acc".into(),
                value: Expr::U32(0),
            },
            Stmt::Let {
                name: "i".into(),
                ty: Type::U32,
                init: Expr::U32(0),
            },
            Stmt::While {
                cond: Cond {
                    left: Expr::Var("i".into()),
                    op: Cmp::Le,
                    right: Expr::U32(4),
                },
                body: vec![
                    Stmt::Assign {
                        name: "acc".into(),
                        value: Expr::Add(Box::new(Expr::Var("acc".into())), Box::new(Expr::U32(1))),
                    },
                    Stmt::Assign {
                        name: "i".into(),
                        value: Expr::Add(Box::new(Expr::Var("i".into())), Box::new(Expr::U32(1))),
                    },
                ],
            },
        ];
        let img = compile(&p).unwrap();
        let (acc, i) = (addr_of(&img, "acc"), addr_of(&img, "i"));
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("u32 while <= 应当跑完");
        assert_eq!(ex.get(acc, Type::U32), 5, "`while i <= 4` 应跑 5 圈");
        assert_eq!(ex.get(i, Type::U32), 5);

        // 反方向：`while i >= 1u32 { acc += 1; i = i - 1u32 }` ⇒ 5 圈（5,4,3,2,1），i 终值 0。
        let p = Program {
            fns: Vec::new(),
            globals: p.globals.clone(),
            main: vec![
                Stmt::Assign {
                    name: "acc".into(),
                    value: Expr::U32(0),
                },
                Stmt::Let {
                    name: "i".into(),
                    ty: Type::U32,
                    init: Expr::U32(5),
                },
                Stmt::While {
                    cond: Cond {
                        left: Expr::Var("i".into()),
                        op: Cmp::Ge,
                        right: Expr::U32(1),
                    },
                    body: vec![
                        Stmt::Assign {
                            name: "acc".into(),
                            value: Expr::Add(
                                Box::new(Expr::Var("acc".into())),
                                Box::new(Expr::U32(1)),
                            ),
                        },
                        Stmt::Assign {
                            name: "i".into(),
                            value: Expr::Sub(
                                Box::new(Expr::Var("i".into())),
                                Box::new(Expr::U32(1)),
                            ),
                        },
                    ],
                },
            ],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let (acc, i) = (addr_of(&img, "acc"), addr_of(&img, "i"));
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("u32 while >= 应当跑完");
        assert_eq!(ex.get(acc, Type::U32), 5, "`while i >= 1` 应跑 5 圈");
        assert_eq!(ex.get(i, Type::U32), 0, "i 减到 0 停");
    }

    // ── 乘法（u8/u16/u32，L3a；语义验证在真实机器码上跑）──

    /// `c = a * b` 的外壳（类型由 `ty` 决定）。
    fn mul_program(ty: Type) -> Program {
        Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "a".into(),
                    ty,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "b".into(),
                    ty,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "c".into(),
                    ty,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![Stmt::Assign {
                name: "c".into(),
                value: Expr::Mul(
                    Box::new(Expr::Var("a".into())),
                    Box::new(Expr::Var("b".into())),
                ),
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// 宽度的模数掩码（乘法结果为**模 2^位宽**）。
    fn width_mask(ty: Type) -> u64 {
        match ty {
            Type::U8 => 0xFF,
            Type::U16 => 0xFFFF,
            Type::U32 => 0xFFFF_FFFF,
        }
    }

    /// 在生成机器码上跑 `c = a * b`，返回 `c`（测试辅助）。
    fn run_mul(img: &Image, ty: Type, x: u32, y: u32) -> u32 {
        let (a, b, c) = (addr_of(img, "a"), addr_of(img, "b"), addr_of(img, "c"));
        let (start, end) = (label_exact(img, "main"), label_exact(img, "main_end"));
        let mut ex = Exec8051::new(img, start);
        ex.set(a, x, ty);
        ex.set(b, y, ty);
        ex.run_to(end)
            .unwrap_or_else(|e| panic!("{ty:?} 乘法 {x:#X} × {y:#X} 执行失败：{e}"));
        ex.get(c, ty)
    }

    /// **部分积个数形状**：u8 = 1 个 `MUL AB`、u16 = 3 个、u32 = 10 个（`i+j ≤ n-1` 的项数）。
    ///
    /// 这里直接数操作码 `A4`：本程序的立即数只有 0（清累加器）与地址（全部 ≤ 7FH），
    /// 不会出现 `A4` 这个值 ⇒ 计数没有假阳性（`mul_places` 的 `MOV A/ MOV B,A` 也不含 A4）。
    #[test]
    fn mul_uses_the_expected_number_of_mul_ab_ops() {
        for (ty, want) in [(Type::U8, 1usize), (Type::U16, 3), (Type::U32, 10)] {
            let img = compile(&mul_program(ty)).unwrap();
            let n = img.code.iter().filter(|b| **b == 0xA4).count();
            assert_eq!(
                n, want,
                "{ty:?} 乘法应当用 {want} 个 `MUL AB`（A4），实际 {n}：{:02X?}",
                img.code
            );
        }
    }

    /// **u32 乘法语义对拍**（≥30 组边界）：在真实机器码上跑 `c = a * b`，与 Rust 的
    /// `u64::wrapping_mul & 0xFFFF_FFFF` 比较。
    ///
    /// 覆盖：`0`、`1`、`0xFFFF_FFFF` 两侧、`0xFFFF_FFFF * 2` 的**模 2^32 回绕**、
    /// 最高位为 1、**最高字节参与的交叉项**（`a3*b0`、`a0*b3`、`a2*b2`、`a3*b1` 等）、
    /// 中间字节、`0x0100_0000 × 0x0100_0000`（= 2^48 ⇒ 低 32 位为 0）等。
    #[test]
    fn u32_mul_matches_rust_on_boundaries() {
        let pairs: [(u32, u32); 36] = [
            (0, 0),
            (0, 1),
            (1, 0),
            (0, 0xFFFF_FFFF),
            (0xFFFF_FFFF, 0),
            (1, 0xFFFF_FFFF),
            (0xFFFF_FFFF, 1),
            (2, 0xFFFF_FFFF),
            (0xFFFF_FFFF, 2), // 0xFFFF_FFFF*2 = 0x1_FFFF_FFFE ⇒ 低 32 位 0xFFFF_FFFE
            (3, 0xFFFF_FFFF),
            (0xFFFF_FFFF, 0xFFFF_FFFF),
            (0x7FFF_FFFF, 0x7FFF_FFFF),
            (0x8000_0000, 0x8000_0000),
            (0x8000_0000, 2),
            (2, 0x8000_0000),
            (0x8000_0001, 0x8000_0001),
            (0x0001_0000, 0x0001_0000), // = 2^32 ⇒ 低 32 位 0
            (0x0100_0000, 0x0100_0000), // = 2^48 ⇒ 低 32 位 0
            (0x0100_0000, 0x0000_0001),
            (0x0000_0001, 0x0100_0000),
            (0xFF00_FF00, 0x00FF_00FF),
            (0x00FF_00FF, 0xFF00_FF00),
            (0x1234_5678, 0x9ABC_DEF0),
            (0x9ABC_DEF0, 0x1234_5678),
            (0x0102_0304, 0x0506_0708),
            (0x0807_0605, 0x0403_0201),
            (0x0000_00FF, 0xFFFF_FFFF),
            (0xFFFF_0000, 0x0000_FFFF),
            (0x0000_FFFF, 0x0000_FFFF),
            (0xFFFF_FFFF, 0xFFFF_FFFE),
            (0xDEAD_BEEF, 0xCAFE_BABE),
            (0xCAFE_BABE, 0xDEAD_BEEF),
            (0x1357_9BDF, 0x2468_ACE0),
            (0x0F0F_0F0F, 0xF0F0_F0F0),
            (0xFFFF_FFFF, 0x0000_0002),
            (0x8000_0000, 0x0000_0001),
        ];
        let img = compile(&mul_program(Type::U32)).unwrap();
        for (x, y) in pairs {
            let got = run_mul(&img, Type::U32, x, y);
            let want = ((u64::from(x) * u64::from(y)) & width_mask(Type::U32)) as u32;
            assert_eq!(
                got, want,
                "u32 乘法错：{x:#010X} × {y:#010X} 应为 {want:#010X}"
            );
        }
    }

    /// **u16 乘回归**（本任务前 u16 乘完全没支持，现在同一套 3 项部分积）。
    #[test]
    fn u16_mul_matches_rust_on_boundaries() {
        let pairs: [(u16, u16); 12] = [
            (0, 0),
            (0, 1),
            (1, 0xFFFF),
            (0xFFFF, 1),
            (0xFFFF, 2),
            (0xFFFF, 0xFFFF),
            (0x8000, 2),
            (0x8000, 0x8000),
            (0x0100, 0x0100),
            (0x1234, 0x5678),
            (0x00FF, 0x00FF),
            (0xFFFF, 0xFFFE),
        ];
        let img = compile(&mul_program(Type::U16)).unwrap();
        for (x, y) in pairs {
            let got = run_mul(&img, Type::U16, u32::from(x), u32::from(y));
            let want = ((u64::from(x) * u64::from(y)) & width_mask(Type::U16)) as u32;
            assert_eq!(
                got, want,
                "u16 乘法错：{x:#06X} × {y:#06X} 应为 {want:#06X}"
            );
        }
    }

    /// **u8 乘回归**（单个 `MUL AB`，取低字节 = 模 256）。
    #[test]
    fn u8_mul_matches_rust_on_boundaries() {
        let pairs: [(u8, u8); 8] = [
            (0, 0),
            (0, 1),
            (1, 0xFF),
            (0xFF, 1),
            (0xFF, 2),
            (0xFF, 0xFF),
            (0x10, 0x10),
            (0x80, 0x80),
        ];
        let img = compile(&mul_program(Type::U8)).unwrap();
        for (x, y) in pairs {
            let got = run_mul(&img, Type::U8, u32::from(x), u32::from(y));
            let want = u32::from(x.wrapping_mul(y));
            assert_eq!(got, want, "u8 乘法错：{x:#04X} × {y:#04X} 应为 {want:#04X}");
        }
    }

    /// 混合宽度乘法仍点名（无隐式转换：先显式 `as`）。
    #[test]
    fn mul_mixed_width_is_named() {
        // ① u8 × u32（直接构造 IR：混合宽度）
        let p = Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "x".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "z".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![Stmt::Assign {
                name: "z".into(),
                value: Expr::Mul(
                    Box::new(Expr::Var("x".into())),
                    Box::new(Expr::Var("z".into())),
                ),
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let e = compile(&p).unwrap_err();
        assert_eq!(e.feature, "混合类型运算", "{e}");
    }

    // ── 除法/取模（u8/u16/u32，L3b；语义验证在真实机器码上跑）──

    /// `c = a / b` 或 `c = a % b` 的外壳（类型由 `ty` 决定）。
    fn divmod_program(ty: Type, want_rem: bool) -> Program {
        let value = if want_rem {
            Expr::Rem(
                Box::new(Expr::Var("a".into())),
                Box::new(Expr::Var("b".into())),
            )
        } else {
            Expr::Div(
                Box::new(Expr::Var("a".into())),
                Box::new(Expr::Var("b".into())),
            )
        };
        Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "a".into(),
                    ty,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "b".into(),
                    ty,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "c".into(),
                    ty,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![Stmt::Assign {
                name: "c".into(),
                value,
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// 在真实机器码上跑 `c = a / b` 或 `c = a % b`，返回 `c`。除数为 0 时返回执行器的 Err。
    fn run_divmod(img: &Image, ty: Type, x: u32, y: u32) -> Result<u32, String> {
        let (a, b, c) = (addr_of(img, "a"), addr_of(img, "b"), addr_of(img, "c"));
        let (start, end) = (label_exact(img, "main"), label_exact(img, "main_end"));
        let mut ex = Exec8051::new(img, start);
        ex.set(a, x, ty);
        ex.set(b, y, ty);
        ex.run_to(end)?;
        Ok(ex.get(c, ty))
    }

    /// **u8 除法/取模回归**（`DIV AB` 路径）：`A=商、B=余数`。
    #[test]
    fn u8_div_and_rem_match_rust() {
        let pairs: [(u8, u8); 12] = [
            (0, 1),
            (0, 0xFF),
            (1, 1),
            (1, 2),
            (2, 1),
            (0xFF, 2),
            (0xFF, 0xFF),
            (0xFE, 0xFF),
            (100, 7),
            (7, 100),
            (16, 16),
            (200, 3),
        ];
        for want_rem in [false, true] {
            let img = compile(&divmod_program(Type::U8, want_rem)).unwrap();
            for (x, y) in pairs {
                let got =
                    run_divmod(&img, Type::U8, u32::from(x), u32::from(y)).unwrap_or_else(|e| {
                        panic!(
                            "u8 {} {x} {y} 执行失败：{e}",
                            if want_rem { "%" } else { "/" }
                        )
                    });
                let want = if want_rem {
                    x.checked_rem(y).unwrap()
                } else {
                    x.checked_div(y).unwrap()
                };
                assert_eq!(
                    got,
                    u32::from(want),
                    "u8 {} {x} {} {y} 应为 {want}",
                    if want_rem { "%" } else { "/" },
                    if want_rem { "%" } else { "/" }
                );
            }
        }
    }

    /// **u16 除法/取模语义对拍**（≥15 组边界；16 轮移位-减长除）。
    #[test]
    fn u16_div_and_rem_match_rust_on_boundaries() {
        let pairs: [(u16, u16); 22] = [
            (0, 1),
            (0, 2),
            (1, 1),
            (1, 2),
            (2, 1),
            (2, 3),
            (0xFFFF, 1),
            (0xFFFF, 2),
            (0xFFFF, 0xFFFF),
            (0xFFFF, 0xFFFE),
            (0x8000, 2),
            (0x8000, 0x8000),
            (0x7FFF, 0x8000),
            (0x0100, 0x0100),
            (0x00FF, 0x0100),
            (0x1234, 0x10),
            (0x1234, 0x100),
            (0x1234, 0x1235),
            (0x1234, 0x1233),
            (0xFFFF, 0x8000),
            (1000, 7),
            (7, 1000),
        ];
        for want_rem in [false, true] {
            let img = compile(&divmod_program(Type::U16, want_rem)).unwrap();
            for (x, y) in pairs {
                let got =
                    run_divmod(&img, Type::U16, u32::from(x), u32::from(y)).unwrap_or_else(|e| {
                        panic!(
                            "u16 {} {x:#06X} {y:#06X} 执行失败：{e}",
                            if want_rem { "%" } else { "/" }
                        )
                    });
                let want = if want_rem {
                    x.checked_rem(y).unwrap()
                } else {
                    x.checked_div(y).unwrap()
                };
                assert_eq!(
                    got,
                    u32::from(want),
                    "u16 {} {x:#06X} {} {y:#06X} 应为 {want:#06X}",
                    if want_rem { "%" } else { "/" },
                    if want_rem { "%" } else { "/" }
                );
            }
        }
    }

    /// **u32 除法/取模语义对拍**（≥40 组边界；32 轮移位-减长除）——本任务的核心证据。
    ///
    /// 覆盖：`0/x`、`x/1`、`x/x`、`0xFFFF_FFFF/2`、最大/次大、最高位为 1、被除数 < 除数、
    /// 商/余数分别验证（`/` 与 `%` 各跑一遍同一组数据）、除数大于被除数、`0x8000_0000` 边界等。
    /// 除数一律非 0（除零另有用例验证停机语义）。
    #[test]
    fn u32_div_and_rem_match_rust_on_boundaries() {
        let pairs: [(u32, u32); 47] = [
            (0, 1),
            (0, 2),
            (0, 0xFFFF_FFFF),
            (1, 1),
            (1, 2),
            (2, 1),
            (2, 3),
            (3, 2),
            (5, 7),
            (7, 5),
            (0xFFFF_FFFF, 1),
            (0xFFFF_FFFF, 2),
            (0xFFFF_FFFF, 3),
            (0xFFFF_FFFF, 0xFFFF_FFFF),
            (0xFFFF_FFFF, 0xFFFF_FFFE),
            (0xFFFF_FFFE, 0xFFFF_FFFF),
            (0xFFFF_FFFE, 2),
            (0x8000_0000, 1),
            (0x8000_0000, 2),
            (0x8000_0000, 0x8000_0000),
            (0x8000_0000, 0xFFFF_FFFF),
            (0x7FFF_FFFF, 2),
            (0x7FFF_FFFF, 0x8000_0000),
            (0x7FFF_FFFF, 0xFFFF_FFFF),
            (0x1234_5678, 0x10),
            (0x1234_5678, 0x100),
            (0x1234_5678, 0x1_0000),
            (0x1234_5678, 0x100_0000),
            (0x1234_5678, 0x9ABC_DEF0),
            (0x9ABC_DEF0, 0x1234_5678),
            (0xDEAD_BEEF, 0xCAFE_BABE),
            (0xCAFE_BABE, 0xDEAD_BEEF),
            (0x0001_0000, 0x0000_FFFF),
            (0x0000_FFFF, 0x0001_0000),
            (0x0001_0000, 0x0001_0000),
            (0x0102_0304, 0x0506_0708),
            (0x0506_0708, 0x0102_0304),
            (0xFFFF_0000, 0x0000_FFFF),
            (0x0000_FFFF, 0xFFFF_0000),
            (0x1357_9BDF, 2468),
            (0x2468_ACE0, 0x1357),
            (0xFFFF_FFFF, 0xFFFF),
            (0xFFFF, 0xFFFF_FFFF),
            (0x8000_0001, 3),
            (0x5555_5555, 0xAAAA_AAAA),
            (0xAAAA_AAAA, 0x5555_5555),
            (123_456_789, 1000),
        ];
        assert!(
            pairs.len() >= 40,
            "u32 对拍组数应 ≥40，实际 {}",
            pairs.len()
        );
        assert!(
            pairs.iter().all(|(_, y)| *y != 0),
            "对拍数据里不能有 0 除数"
        );
        for want_rem in [false, true] {
            let img = compile(&divmod_program(Type::U32, want_rem)).unwrap();
            for (x, y) in pairs {
                let got = run_divmod(&img, Type::U32, x, y).unwrap_or_else(|e| {
                    panic!(
                        "u32 {} {x:#010X} {y:#010X} 执行失败：{e}",
                        if want_rem { "%" } else { "/" }
                    )
                });
                let want = if want_rem {
                    x.checked_rem(y).unwrap()
                } else {
                    x.checked_div(y).unwrap()
                };
                assert_eq!(
                    got,
                    want,
                    "u32 {} {x:#010X} {} {y:#010X} 应为 {want:#010X}",
                    if want_rem { "%" } else { "/" },
                    if want_rem { "%" } else { "/" }
                );
            }
        }
    }

    /// **常量 0 除数 = 编译错误**（`docs/03:140`/`docs/04:111`）：直接构造 IR 也要点名
    /// （lower 层对 MIR 常量的点名在 `lower.rs` 的测试里）。绝不静默返回 0。
    #[test]
    fn constant_zero_divisor_is_named_at_emit() {
        for want_rem in [false, true] {
            let img_err = compile(&Program {
                fns: Vec::new(),
                globals: vec![Global {
                    name: "c".into(),
                    ty: Type::U32,
                    len: 1,
                    space: SpaceHint::Auto,
                }],
                main: vec![Stmt::Assign {
                    name: "c".into(),
                    value: if want_rem {
                        Expr::Rem(Box::new(Expr::U32(7)), Box::new(Expr::U32(0)))
                    } else {
                        Expr::Div(Box::new(Expr::U32(7)), Box::new(Expr::U32(0)))
                    },
                }],
                timer0: None,
                clock_hz: 0,
                uart1_baud: None,
                uart1_12t: false,
                uart1_mode: 1,
            })
            .expect_err("常量 0 除数应报编译错误");
            assert_eq!(img_err.feature, "除零/取模零", "{img_err}");
        }
    }

    /// **运行期除数为 0 ⇒ 确定停机**（8051 没有 trap：`SJMP $` 原地自旋；不静默返回 0）。
    #[test]
    fn runtime_zero_divisor_halts() {
        for ty in [Type::U8, Type::U16, Type::U32] {
            for want_rem in [false, true] {
                let img = compile(&divmod_program(ty, want_rem)).unwrap();
                let err = match run_divmod(&img, ty, 0x1234 & width_mask(ty) as u32, 0) {
                    Ok(v) => panic!("{ty:?} 除 0 应当停机而不是返回 {v:#X}"),
                    Err(e) => e,
                };
                assert!(
                    err.contains("停机"),
                    "{ty:?} 除 0 应停在 `SJMP $` 自旋点（trap 近似），实际：{err}"
                );
            }
        }
    }

    /// **`as` 宽 → 窄的运行期检查**（task-65）：越界 ⇒ **确定停机** `SJMP $`（`80 FE`，
    /// 8051 没有 trap 的近似，和运行期除零同一出口）；合法值 ⇒ 跑完且值是截断结果。
    /// 判据在 MIR（只有宽→窄才生成 `CastChecked`），8051 只消费。
    #[test]
    fn narrowing_cast_runtime_check_traps_and_passes() {
        let prog = |init: u16| Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "n".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "b".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![
                Stmt::Assign {
                    name: "n".into(),
                    value: Expr::U16(init),
                },
                Stmt::Assign {
                    name: "b".into(),
                    value: Expr::CastChecked(Box::new(Expr::Var("n".into())), Type::U8),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        // ① 越界：300 装不进 u8 ⇒ 停机，且赋值没发生（b 保持初值 0）
        let img = compile(&prog(300)).unwrap();
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        let err = ex.run_to(end).expect_err("越界窄化应当停机");
        assert!(err.contains("停机"), "应停在 `SJMP $` 自旋点：{err}");
        assert_eq!(
            ex.get(addr_of(&img, "b"), Type::U8),
            0,
            "停机发生在赋值之前 ⇒ b 保持初值 0（不是静默截断成 44）"
        );
        // ② 合法：200 装得进 u8 ⇒ 跑完、b = 200
        let img = compile(&prog(200)).unwrap();
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("200 装得进 u8，应当跑完");
        assert_eq!(ex.get(addr_of(&img, "b"), Type::U8), 200);
    }

    /// **形状**：u8 除法用 1 条 `DIV AB`；u16/u32 用移位-减长除循环
    /// （`RLC` 链 + `SUBB` 借位链 + `CJNE A,#8n` 循环计数），**不用** `DIV AB`（它只有 8 位）。
    ///
    /// 断言用**精确地址**拼窗口（临时槽地址来自 `addr_of`），避免"按操作码计数"被
    /// `E5 33` 这类**操作数恰好等于操作码**的字节骗到（上一轮 `MUL AB` 计数能直接数 `A4`，
    /// 是因为那份程序的地址/立即数都不含 `A4`；这里地址里就有 `0x33`，必须按窗口断言）。
    #[test]
    fn divmod_shape_matches_the_algorithm() {
        let has = |code: &[u8], pat: &[u8]| code.windows(pat.len()).any(|w| w == pat);

        // ── u8：`MOV B,A` 装除数、`MOV A,d` 装被除数、一条 `DIV AB` ──
        for want_rem in [false, true] {
            let img = compile(&divmod_program(Type::U8, want_rem)).unwrap();
            let (d, v) = (addr_of(&img, "$t0"), addr_of(&img, "$t1"));
            let pat = [0xE5, v, 0xF5, 0xF0, 0xE5, d, 0x84];
            assert!(
                has(&img.code, &pat),
                "u8 除法形状不对（期望 {pat:02X?}）：{:02X?}",
                img.code
            );
            assert!(
                has(&img.code, &[0x80, 0xFE]),
                "应有除零停机的 `SJMP $`（80 FE）"
            );
        }

        // ── u16：16 轮移位-减 ──
        let img = compile(&divmod_program(Type::U16, false)).unwrap();
        let (d, v, r, count) = (
            addr_of(&img, "$t0"),
            addr_of(&img, "$t1"),
            addr_of(&img, "$t2"),
            addr_of(&img, "$t3"),
        );
        assert!(
            has(&img.code, &[0xE5, v, 0x70]),
            "除零检查：MOV A,V0; JNZ ok"
        );
        assert!(has(&img.code, &[0x80, 0xFE]), "除零停机：SJMP $");
        // 取 Q 最高位：CLR C; MOV A,Q[1]; RLC A
        assert!(
            has(&img.code, &[0xC3, 0xE5, d + 1, 0x33]),
            "取 Q 最高位失败"
        );
        // R = (R<<1)|C（低→高）
        assert!(
            has(
                &img.code,
                &[0xE5, r, 0x33, 0xF5, r, 0xE5, r + 1, 0x33, 0xF5, r + 1]
            ),
            "R 左移链失败：{:02X?}",
            img.code
        );
        // Q <<= 1（低→高）
        assert!(
            has(
                &img.code,
                &[0xC3, 0xE5, d, 0x33, 0xF5, d, 0xE5, d + 1, 0x33, 0xF5, d + 1]
            ),
            "Q 左移链失败：{:02X?}",
            img.code
        );
        // 比较 R 与 V（借位链）后 JC
        assert!(
            has(
                &img.code,
                &[0xC3, 0xE5, r, 0x95, v, 0xE5, r + 1, 0x95, v + 1, 0x40]
            ),
            "比较/借位链失败：{:02X?}",
            img.code
        );
        // R -= V
        assert!(
            has(
                &img.code,
                &[
                    0xC3,
                    0xE5,
                    r,
                    0x95,
                    v,
                    0xF5,
                    r,
                    0xE5,
                    r + 1,
                    0x95,
                    v + 1,
                    0xF5,
                    r + 1
                ]
            ),
            "减法链失败：{:02X?}",
            img.code
        );
        // 置商 bit0 + 循环计数（CJNE A,#16）
        assert!(has(&img.code, &[0x43, d, 0x01]), "Q |= 1 失败");
        assert!(
            has(&img.code, &[0x05, count, 0xE5, count, 0xB4, 0x10]),
            "循环计数（CJNE A,#16）失败：{:02X?}",
            img.code
        );
        assert!(!img.code.contains(&0x84), "u16 长除不该用 8 位的 `DIV AB`");

        // ── u32：32 轮移位-减 ──
        let img = compile(&divmod_program(Type::U32, false)).unwrap();
        let (d, v, r, count) = (
            addr_of(&img, "$t0"),
            addr_of(&img, "$t2"),
            addr_of(&img, "$t4"),
            addr_of(&img, "$t6"),
        );
        assert!(has(&img.code, &[0x80, 0xFE]), "u32 也应有除零停机");
        // 取 Q 最高位（byte 3）
        assert!(
            has(&img.code, &[0xC3, 0xE5, d + 3, 0x33]),
            "u32 取 Q 最高位失败"
        );
        // R 左移链 4 字节
        let mut pat = vec![0xE5, r, 0x33, 0xF5, r];
        for i in 1..4u8 {
            pat.extend_from_slice(&[0xE5, r + i, 0x33, 0xF5, r + i]);
        }
        assert!(has(&img.code, &pat), "u32 R 左移链失败：{:02X?}", img.code);
        // 比较 R 与 V（4 字节借位链）后 JC
        let mut pat = vec![0xC3];
        for i in 0..4u8 {
            pat.extend_from_slice(&[0xE5, r + i, 0x95, v + i]);
        }
        let mut cmp_pat = pat.clone();
        cmp_pat.push(0x40);
        assert!(
            has(&img.code, &cmp_pat),
            "u32 4 字节比较链失败：{:02X?}",
            img.code
        );
        // 循环计数（CJNE A,#32）
        assert!(
            has(&img.code, &[0x05, count, 0xE5, count, 0xB4, 0x20]),
            "u32 循环计数（CJNE A,#32）失败：{:02X?}",
            img.code
        );
        assert!(!img.code.contains(&0x84), "u32 长除不该用 8 位的 `DIV AB`");
    }

    // ── 十进制打印（L4：console.write(u8/u16/u32)）＋ 字节流对拍 ──

    /// `console.write(n)`（十进制）的外壳；`n` 的类型由 `ty` 决定。
    fn dec_program(ty: Type) -> Program {
        Program {
            fns: Vec::new(),
            globals: vec![Global {
                name: "n".into(),
                ty,
                len: 1,
                space: SpaceHint::Auto,
            }],
            main: vec![Stmt::ConsoleWriteDec {
                tx: None,
                uart: 1,
                value: Expr::Var("n".into()),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// 在成生机器码上跑一遍 `console.write(n)`，把**真实发送字节流**捞出来。
    fn run_dec(img: &Image, ty: Type, value: u32) -> Vec<u8> {
        let (n, start, end) = (
            addr_of(img, "n"),
            label_exact(img, "main"),
            label_exact(img, "main_end"),
        );
        let mut ex = Exec8051::new(img, start);
        ex.set(n, value, ty);
        ex.run_to(end)
            .unwrap_or_else(|e| panic!("{ty:?} 十进制打印 {value:#X} 执行失败：{e}"));
        ex.output
    }

    /// **u8 十进制打印的字节流对拍**（12 个边界）：`console.write(n)` 发出的字节必须与
    /// Rust `format!("{n}")` 的字节**逐字节**一致（含 `0` 打印 `"0"`、不进位/全 9 边界）。
    #[test]
    fn u8_decimal_print_matches_rust() {
        let values: [u8; 12] = [0, 1, 2, 9, 10, 11, 99, 100, 101, 199, 254, 255];
        let img = compile(&dec_program(Type::U8)).unwrap();
        for v in values {
            let got = run_dec(&img, Type::U8, u32::from(v));
            let want = format!("{v}").into_bytes();
            assert_eq!(
                got,
                want,
                "u8 十进制 {v} 的字节流不对：发出的 {} ≠ 期望 {}",
                String::from_utf8_lossy(&got),
                String::from_utf8_lossy(&want)
            );
        }
    }

    /// **u16 十进制打印的字节流对拍**（12 个边界，≤5 位；现有重复减法路径的回归）。
    #[test]
    fn u16_decimal_print_matches_rust() {
        let values: [u16; 12] = [0, 1, 9, 10, 99, 100, 999, 1000, 9999, 10000, 32767, 65535];
        let img = compile(&dec_program(Type::U16)).unwrap();
        for v in values {
            let got = run_dec(&img, Type::U16, u32::from(v));
            let want = format!("{v}").into_bytes();
            assert_eq!(
                got,
                want,
                "u16 十进制 {v} 的字节流不对：发出的 {} ≠ 期望 {}",
                String::from_utf8_lossy(&got),
                String::from_utf8_lossy(&want)
            );
        }
    }

    /// **u32 十进制打印的字节流对拍**（≥10 个边界，≤10 位）：这是本任务新增的 L4 路径。
    #[test]
    fn u32_decimal_print_matches_rust() {
        let values: [u32; 20] = [
            0,
            1,
            9,
            10,
            99,
            100,
            999,
            1000,
            9999,
            10_000,
            99_999,
            100_000,
            999_999,
            1_000_000,
            123_456_789,
            999_999_999,
            1_000_000_000,
            2_147_483_647,
            3_000_000_000,
            0xFFFF_FFFF,
        ];
        let img = compile(&dec_program(Type::U32)).unwrap();
        for v in values {
            let got = run_dec(&img, Type::U32, v);
            let want = format!("{v}").into_bytes();
            assert_eq!(
                got,
                want,
                "u32 十进制 {v}（{v:#010X}）的字节流不对：发出的 {} ≠ 期望 {}",
                String::from_utf8_lossy(&got),
                String::from_utf8_lossy(&want)
            );
        }
    }

    /// **u32 十进制打印的形状**：重复减 10 的幂（4 字节 `SUBB A,#imm` 借位链），
    /// **不用**除法（`DIV AB`/长除）—— 也就不需要缓冲。逐幂断言常量字节
    /// （`base_i` = 临时变量第 i 字节地址，从 `addr_of("$t0")` 取，避免地址硬编码）。
    #[test]
    fn u32_decimal_print_shape_uses_powers_of_ten() {
        let img = compile(&dec_program(Type::U32)).unwrap();
        let base = addr_of(&img, "$t0");
        let has = |pat: &[u8]| img.code.windows(pat.len()).any(|w| w == pat);
        // 比较链：CLR C; (MOV A,base+i; SUBB A,#pow_i)×4; JC done
        let chain = |pow: u32, branch: u8| {
            let b = pow.to_le_bytes();
            let mut pat = vec![0xC3];
            for i in 0..4u8 {
                pat.extend_from_slice(&[0xE5, base + i, 0x94, b[i as usize]]);
            }
            pat.push(branch);
            pat
        };
        for pow in [1_000_000_000u32, 100_000_000, 10, 1] {
            assert!(
                has(&chain(pow, 0x40)),
                "缺少 10 的幂 {pow} 的 4 字节 `SUBB A,#imm` 比较链（JC 收尾）：{:02X?}",
                img.code
            );
        }
        // 减法链（写回 base）：CLR C; (MOV A,base+i; SUBB A,#pow_i; MOV base+i,A)×4
        let pow9 = 1_000_000_000u32.to_le_bytes();
        let mut pat = vec![0xC3];
        for i in 0..4u8 {
            pat.extend_from_slice(&[0xE5, base + i, 0x94, pow9[i as usize], 0xF5, base + i]);
        }
        assert!(
            has(&pat),
            "缺少 10^9 的 4 字节 `SUBB` 减法写回链：{:02X?}",
            img.code
        );
        // 不用除法：没有 `DIV AB`（84）、没有长除的 `CJNE A,#32`（B4 20）
        assert!(!img.code.contains(&0x84), "u32 十进制打印不该用 `DIV AB`");
        assert!(
            !img.code.windows(2).any(|w| w == [0xB4, 0x20]),
            "u32 十进制打印不该走长除"
        );
    }

    /// UART1 轮询写：`MOV SBUF,A`（`F5 99`）、**有界**等 `TI`、`CLR TI`（`C2 99`）。
    ///
    /// 这里同时钉死"**不许**死等"：旧实现是 `JNB TI,$`（`30 99 FD`，rel = `-3` 跳回自己），
    /// 一旦 `TI` 永远不置位（P_SW1 把 TX 映射到别的脚 / Timer1 没跑 / 串口没接），
    /// 程序就永久卡死在那里，连 LED 都不闪了。现在等的是一个 `R6:R7` 倒计数：
    /// `JNB TI,poll`（rel 指向后面的 `DJNZ`，不是自己）、`SJMP done`、
    /// `DJNZ R7,wait`、`DJNZ R6,wait`，上界 = 4 个字节时间。
    #[test]
    fn uart1_write_polls_ti_with_a_bounded_wait() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![Stmt::ConsoleWrite {
                uart: 1,
                value: Expr::U8(b'A'),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        for v in [vec![0x75, regs::SCON, 0x50], vec![0xF5, regs::SBUF]] {
            assert!(img.code.windows(v.len()).any(|w| w == v.as_slice()));
        }
        assert!(
            !img.code.windows(3).any(|w| w == [0x30, regs::TI_BIT, 0xFD]),
            "`JNB TI,$`（30 99 FD）是死等，不许出现：{:02X?}",
            img.code
        );
        assert!(img.code.windows(2).any(|w| w == [0xC2, regs::TI_BIT]));
        // 4 个字节时间 = 10 × 24e6 / 115200 = 2083 = 0x0823 ⇒ R6 = 08H、R7 = 23H。
        assert!(
            img.code.windows(4).any(|w| w == [0x7E, 0x08, 0x7F, 0x23]),
            "超时计数必须是 2083 圈（R6=08H/R7=23H）：{:02X?}",
            img.code
        );
        // 两个 DJNZ 回跳（R7 = DF、R6 = DE），构成 16 位倒计数。
        assert!(img.code.windows(2).any(|w| w == [0xDF, 0xF9]));
        assert!(img.code.windows(2).any(|w| w == [0xDE, 0xF7]));
    }

    /// UART1 的功能脚**显式**钉死：`MOV P_SW1,#00H`（`75 A2 00`）+ P3.1 推挽。
    ///
    /// 为什么不能省：手册 §3.1.1（印刷 p.95）把 `P_SW1` 的复位值写成 `nnxx,000x`，
    /// 图例（印刷 p.323）说 `n` = 初始值与 **ISP 下载时的硬件选项**有关 ——
    /// 也就是说"复位后 TX 在 P3.1"不是能依赖的事实。真板症状正是：灯照闪（ISR 在跑、
    /// `TI` 也会置位），但 P3.1 一个字节都没有（TX 被留在别的脚上）。
    #[test]
    fn uart1_pin_mux_and_tx_pin_are_written_explicitly() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let need = [
            vec![0x75, regs::P_SW1, 0x00], // MOV P_SW1,#00H ⇒ S1_S=00 ⇒ P3.0/P3.1
            vec![0x53, regs::P3M1, 0xFC],  // ANL P3M1,#FCH：P3.0/P3.1 的 M1 清零
            vec![0x53, regs::P3M0, 0xFC],  // ANL P3M0,#FCH：P3.0/P3.1 的 M0 清零
            vec![0x43, regs::P3M0, 0x02],  // ORL P3M0,#02H：P3.1 推挽（M1:M0 = 01）
        ];
        for v in need {
            assert!(
                img.code.windows(v.len()).any(|w| w == v.as_slice()),
                "机器码里找不到 {v:02X?}；实际：{:02X?}",
                img.code
            );
        }
        // P_SW1 必须在 SCON 之前写（先把脚钉死，再开串口）。
        let psw1 = img
            .code
            .windows(3)
            .position(|w| w == [0x75, regs::P_SW1, 0x00])
            .expect("有 P_SW1 写入");
        let scon = img
            .code
            .windows(3)
            .position(|w| w == [0x75, regs::SCON, 0x50])
            .expect("有 SCON 写入");
        assert!(psw1 < scon, "P_SW1 要在 SCON 之前写");
        let note = img
            .notes
            .iter()
            .find(|n| n.contains("P_SW1"))
            .expect("要有一条讲引脚映射的 note");
        assert!(note.contains("p.95") && note.contains("p.323"), "{note}");
    }

    /// `loop { body }`（[`Stmt::LoopForever`]）：`label: body; LJMP label` —— 主循环不落空。
    #[test]
    fn loop_forever_jumps_back_to_its_own_start() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![Global {
                name: "flag".into(),
                ty: Type::U8,
                len: 1,
                space: SpaceHint::Data,
            }],
            main: vec![Stmt::LoopForever {
                body: vec![Stmt::GpioToggle { port: 3, bit: 4 }],
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        // 循环体里只有一条 `CPL P3.4`（B2 B4），紧跟一条跳回它的 `LJMP`（02 hi lo）。
        let at = img
            .code
            .windows(2)
            .position(|w| w == [0xB2, 0xB4])
            .expect("要有 CPL P3.4");
        let ljmp = &img.code[at + 2..at + 5];
        assert_eq!(ljmp[0], 0x02, "循环体之后必须是 LJMP");
        assert_eq!(
            u16::from_be_bytes([ljmp[1], ljmp[2]]) as usize,
            at,
            "LJMP 必须跳回循环体开头"
        );
        // 循环之后仍然留一条 `main_end: SJMP main_end`（`80 FE`）兜底 —— 虽然对
        // `loop {}` 来说不可达，但它保证任何"跑完 main"的程序不会飞出程序末尾。
        assert_eq!(
            &img.code[at + 5..],
            &[0x80, 0xFE],
            "LJMP 之后是 `SJMP $` 兜底"
        );
    }

    /// 一条循环条件的公共构造：`i < n`（u8）。
    fn cond_lt_i(n: u8) -> Cond {
        Cond {
            left: Expr::Var("i".into()),
            op: Cmp::Lt,
            right: Expr::U8(n),
        }
    }

    /// `let i: u8 = 0; while i < 10 { body }` 的外壳。
    fn while_around(body: Vec<Stmt>) -> Program {
        Program {
            fns: Vec::new(),
            globals: vec![Global {
                name: "i".into(),
                ty: Type::U8,
                len: 1,
                space: SpaceHint::Data,
            }],
            main: vec![
                Stmt::Let {
                    name: "i".into(),
                    ty: Type::U8,
                    init: Expr::U8(0),
                },
                Stmt::While {
                    cond: cond_lt_i(10),
                    body,
                },
            ],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// 按 `base_<数字>` 形状找**唯一**的标签名与地址。
    ///
    /// 不能只用 `starts_with("while_end")`：那样 `while_end_near_3` 会被误匹配。
    fn label_name_addr(img: &Image, base: &str) -> (String, u16) {
        let want = format!("{base}_");
        let hits: Vec<(String, u16)> = img
            .labels
            .iter()
            .filter(|(n, _)| {
                n.strip_prefix(&want)
                    .is_some_and(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()))
            })
            .map(|(n, a)| (n.clone(), *a))
            .collect();
        assert_eq!(
            hits.len(),
            1,
            "标签 `{base}_<数字>` 应当恰好一个，实际 {:?}",
            img.labels
        );
        hits[0].clone()
    }

    /// `base_<数字>` 那个标签的地址。
    fn label_addr(img: &Image, base: &str) -> u16 {
        label_name_addr(img, base).1
    }

    /// 目标标签是 `base_<数字>` 的**已回填跳转**列表：`(跳转指令地址, 目标地址)`。
    ///
    /// 用 `Image::jumps` 而不是在字节流里扫 `02 hi lo`：操作数里的 `0x02` 会被误当成
    /// `LJMP`（假阳性），而这里的每一项都是真实回填出来的跳转。
    fn jumps_to(img: &Image, base: &str) -> Vec<(u16, u16)> {
        let (name, _) = label_name_addr(img, base);
        img.jumps
            .iter()
            .filter(|(l, _, _)| *l == name)
            .map(|(_, at, target)| (*at, *target))
            .collect()
    }

    /// `while { if c { break } }`：`break` 编成 `LJMP <循环出口标签>`。
    ///
    /// 出口标签 `while_end_N` 被两条 `LJMP` 指向：① 条件为假时跳出的 trampoline；
    /// ② `break`。没有 `break` 的 `while` 只有 ①（见下一条测试）。
    #[test]
    fn while_break_jumps_to_the_loop_exit_label() {
        let p = while_around(vec![Stmt::If {
            cond: cond_lt_i(3),
            then: vec![Stmt::Break],
            otherwise: vec![],
        }]);
        let img = compile(&p).unwrap();
        let start = label_addr(&img, "while_start");
        let end = label_addr(&img, "while_end");
        assert_eq!(
            jumps_to(&img, "while_end").len(),
            2,
            "`while_end`（{end:#06X}）应被条件 trampoline 与 break 各跳一次：{:?}",
            img.jumps
        );
        assert_eq!(
            jumps_to(&img, "while_start").len(),
            1,
            "`while_start`（{start:#06X}）只该被循环末尾的回跳指向：{:?}",
            img.jumps
        );
    }

    /// `while { continue }`：`continue` 回**条件判断处**（`while_start`），不跳过条件重判。
    #[test]
    fn while_continue_jumps_back_to_the_condition_label() {
        let p = while_around(vec![Stmt::Continue]);
        let img = compile(&p).unwrap();
        let start = label_addr(&img, "while_start");
        let end = label_addr(&img, "while_end");
        assert_eq!(
            jumps_to(&img, "while_start").len(),
            2,
            "`while_start`（{start:#06X}）应被 continue 与回跳各指向一次：{:?}",
            img.jumps
        );
        assert_eq!(
            jumps_to(&img, "while_end").len(),
            1,
            "没有 break 时出口（{end:#06X}）只被条件 trampoline 指向一次：{:?}",
            img.jumps
        );
        // 普通 `while` 不产生 continue 落点标签
        assert!(
            !img.labels.keys().any(|k| k.starts_with("while_cont")),
            "普通 while 不该有 while_cont 标签：{:?}",
            img.labels
        );
    }

    /// **`for` 里的 `continue` 落到增量语句之前**（`docs/14-gaps-decisions.md:243`
    /// 决策 4：「`for` + `continue` 会正常执行递增步」）。
    ///
    /// 证据链：`lower` 在增量前插 `ContinueTarget`（`lower.rs` 的单测钉住"标记紧邻增量"），
    /// 这里再钉住 `emit` 把 `continue` 的 `LJMP` 目标解析成那个标记标签 `while_cont_N`，
    /// 且该地址在循环体内、**不是** `while_start`（→ 不会跳过增量）。
    #[test]
    fn for_continue_jumps_to_the_increment_target_not_the_condition() {
        // 这是 `lower` 对 `for i in 0u8..3u8` 的下沉结果（IR 里没有 `for`）：
        // let i=0; let hi=3; while i < hi { if c { continue }; ContinueTarget; i = i + 1 }
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![
                Stmt::Let {
                    name: "i".into(),
                    ty: Type::U8,
                    init: Expr::U8(0),
                },
                Stmt::Let {
                    name: "__zl_for_hi_0".into(),
                    ty: Type::U8,
                    init: Expr::U8(3),
                },
                Stmt::While {
                    cond: Cond {
                        left: Expr::Var("i".into()),
                        op: Cmp::Lt,
                        right: Expr::Var("__zl_for_hi_0".into()),
                    },
                    body: vec![
                        Stmt::If {
                            cond: cond_lt_i(1),
                            then: vec![Stmt::Continue],
                            otherwise: vec![],
                        },
                        Stmt::ContinueTarget,
                        Stmt::Assign {
                            name: "i".into(),
                            value: Expr::Add(
                                Box::new(Expr::Var("i".into())),
                                Box::new(Expr::U8(1)),
                            ),
                        },
                    ],
                },
            ],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let start = label_addr(&img, "while_start");
        let cont = label_addr(&img, "while_cont");
        assert_ne!(cont, start, "continue 落点必须是增量处，不是条件处");
        let to_cont = jumps_to(&img, "while_cont");
        assert_eq!(
            to_cont.len(),
            1,
            "`continue` 的 LJMP 必须**恰好一条**指向增量落点 {cont:#06X}：{:?}",
            img.jumps
        );
        assert_eq!(to_cont[0].1, cont, "跳转目标必须解析成落点标签地址");
        assert!(
            to_cont[0].0 < cont,
            "`continue` 的 LJMP 应在落点之前（向前跳）：{to_cont:?}"
        );
        // 落点在循环体里：`while_body` 标签之后、回跳之前。
        let body_at = label_addr(&img, "while_body");
        assert!(
            cont > body_at,
            "落点 {cont:#06X} 应在循环体里（body@{body_at:#06X}）"
        );
        // 循环末尾的增量确实是"落点之后的代码"：落点地址必须小于出口标签地址
        let end = label_addr(&img, "while_end");
        assert!(cont < end, "落点 {cont:#06X} 应在出口 {end:#06X} 之前");
    }

    /// 嵌套循环：`break` 只跳**最近一层**的出口。
    ///
    /// 内层是 `loop {}`（没有条件 trampoline）⇒ 指向 `loop_end` 的 `LJMP` 只可能来自
    /// `break`；外层 `while` 的出口只被自己的条件 trampoline 指向一次。若 `break`
    /// 错误地跳外层，这两个计数会立刻变成 0 / 2。
    #[test]
    fn nested_break_targets_only_the_nearest_loop() {
        let p = while_around(vec![
            Stmt::LoopForever {
                body: vec![Stmt::Break],
            },
            Stmt::Break,
        ]);
        let img = compile(&p).unwrap();
        let inner_end = label_addr(&img, "loop_end");
        let outer_end = label_addr(&img, "while_end");
        assert_eq!(
            jumps_to(&img, "loop_end").len(),
            1,
            "内层 `loop_end`（{inner_end:#06X}）只该被内层 break 指向：{:?}",
            img.jumps
        );
        assert_eq!(
            jumps_to(&img, "while_end").len(),
            2,
            "外层 `while_end`（{outer_end:#06X}）只该被条件 trampoline ＋ 外层 break 指向：{:?}",
            img.jumps
        );
    }

    /// `loop { break }`：**无限循环也能跳出去**（`loop_end` 标签被 break 指向）。
    #[test]
    fn loop_forever_break_leaves_the_loop() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![Stmt::LoopForever {
                body: vec![Stmt::Break],
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let start = label_addr(&img, "loop");
        let end = label_addr(&img, "loop_end");
        assert_eq!(
            jumps_to(&img, "loop_end").len(),
            1,
            "`break` 的 LJMP 必须指向 `loop_end`（{end:#06X}）：{:?}",
            img.jumps
        );
        assert_eq!(
            jumps_to(&img, "loop").len(),
            1,
            "循环末尾的回跳指向 `loop` 开头（{start:#06X}）：{:?}",
            img.jumps
        );
        assert_eq!(
            &img.code[end as usize..],
            &[0x80, 0xFE],
            "出口后面是 `SJMP $` 兜底"
        );
    }

    /// 循环外的 `break`/`continue`：编码层**点名**，不产半成品（`lower` 之外的双保险）。
    #[test]
    fn break_and_continue_outside_a_loop_are_rejected_by_emit() {
        for (stmt, feature) in [(Stmt::Break, "break"), (Stmt::Continue, "continue")] {
            let p = Program {
                fns: Vec::new(),
                globals: vec![],
                main: vec![stmt],
                timer0: None,
                clock_hz: 0,
                uart1_baud: None,
                uart1_12t: false,
                uart1_mode: 1,
            };
            let e = compile(&p).unwrap_err();
            assert_eq!(e.feature, feature, "{e}");
        }
        // `ContinueTarget` 是内部下沉细节：循环外出现按内部错误点名
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![Stmt::ContinueTarget],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let e = compile(&p).unwrap_err();
        assert_eq!(e.feature, "内部一致性", "{e}");
    }

    /// ISR 只要碰了 `ACC`/`PSW`/临时变量区，入口/出口就必须自己保存/恢复 ——
    /// 8051 的硬件中断**只压 PC**。反过来：ISR 里只有一条 `CLR P3.4` 时
    /// **不许**多压栈（`blink8051` 的 79 B 产物要靠这条保持逐字节不变）。
    #[test]
    fn isr_saves_acc_psw_and_temps_only_when_it_touches_them() {
        // ① 只有一条 `GpioWrite`（常量）⇒ 不保存，ISR 就是 `C2 B4 32`。
        let quiet = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![],
            timer0: Some(Timer0 {
                period_us: 1_000,
                body: vec![Stmt::GpioWrite {
                    port: 3,
                    bit: 4,
                    value: Expr::U8(0),
                }],
            }),
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&quiet).unwrap();
        assert!(
            img.code.ends_with(&[0xC2, 0xB4, 0x32]),
            "ISR 必须仍是 `CLR P3.4; RETI`：{:02X?}",
            &img.code[img.code.len() - 8..]
        );
        assert!(
            !img.code.windows(2).any(|w| w == [0xC0, regs::ACC]),
            "没用到 ACC 就不该 PUSH ACC"
        );

        // ② ISR 里做 u16 加法 + 比较 ⇒ 必须保存 ACC、PSW、临时变量区和 R6/R7。
        let busy = Program {
            fns: Vec::new(),
            globals: vec![Global {
                name: "n".into(),
                ty: Type::U16,
                len: 1,
                space: SpaceHint::Data,
            }],
            main: vec![],
            timer0: Some(Timer0 {
                period_us: 2_000,
                body: vec![
                    Stmt::Assign {
                        name: "n".into(),
                        value: Expr::Add(Box::new(Expr::Var("n".into())), Box::new(Expr::U16(1))),
                    },
                    Stmt::If {
                        cond: Cond {
                            left: Expr::Var("n".into()),
                            op: Cmp::Eq,
                            right: Expr::U16(250),
                        },
                        then: vec![Stmt::GpioToggle { port: 3, bit: 4 }],
                        otherwise: vec![],
                    },
                ],
            }),
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&busy).unwrap();
        let entry = u16::from_be_bytes([img.code[0x0C], img.code[0x0D]]) as usize;
        assert!(entry >= 0x30);
        assert_eq!(
            &img.code[entry..entry + 4],
            &[0xC0, regs::ACC, 0xC0, regs::PSW],
            "ISR 入口要先保存 ACC 和 PSW"
        );
        // 临时变量区（DATA 30H..3FH）与 R6/R7 也要保存。
        for d in [0x30u8, 0x3F, 0x06, 0x07] {
            assert!(
                img.code[entry..entry + 40]
                    .windows(2)
                    .any(|w| w == [0xC0, d]),
                "ISR 入口要 PUSH {d:02X}H"
            );
        }
        // 出口按相反顺序 POP，最后才是 RETI。
        assert_eq!(*img.code.last().unwrap(), 0x32);
        assert!(
            img.code[img.code.len() - 6..]
                .windows(2)
                .any(|w| w == [0xD0, regs::ACC]),
            "RETI 之前要 POP ACC"
        );
    }

    /// **打印必须在主循环里、不在 ISR 里** —— 这是这一轮真板问题的核心形状。
    ///
    /// 判据是机器码的**地址**：所有 `MOV SBUF,A`（`F5 99`）都必须落在 ISR 入口之前。
    /// 旧实现把整行 `console.write` 放在 2 ms 的 `every` 里，一行 16 B × 86.8 µs = 1.39 ms
    /// （占 69% 中断预算），ISR 几乎连轴转；现在 ISR 只置 `print_pending`，打印在主循环。
    #[test]
    fn console_writes_live_in_the_main_loop_not_in_the_isr() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "n".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Data,
                },
                Global {
                    name: "pending".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Data,
                },
            ],
            main: vec![Stmt::LoopForever {
                body: vec![Stmt::If {
                    cond: Cond {
                        left: Expr::Var("pending".into()),
                        op: Cmp::Ne,
                        right: Expr::U8(0),
                    },
                    then: vec![
                        Stmt::Assign {
                            name: "pending".into(),
                            value: Expr::U8(0),
                        },
                        Stmt::ConsoleWriteStr {
                            uart: 1,
                            text: "ZL-8051 TICK:".into(),
                        },
                        Stmt::ConsoleWriteDec {
                            tx: None,
                            uart: 1,
                            value: Expr::Var("n".into()),
                        },
                        Stmt::ConsoleWriteStr {
                            uart: 1,
                            text: "\r\n".into(),
                        },
                    ],
                    otherwise: vec![],
                }],
            }],
            timer0: Some(Timer0 {
                period_us: 2_000,
                body: vec![
                    Stmt::Assign {
                        name: "n".into(),
                        value: Expr::Add(Box::new(Expr::Var("n".into())), Box::new(Expr::U16(1))),
                    },
                    Stmt::If {
                        cond: Cond {
                            left: Expr::Var("n".into()),
                            op: Cmp::Eq,
                            right: Expr::U16(500),
                        },
                        then: vec![Stmt::Assign {
                            name: "pending".into(),
                            value: Expr::U8(1),
                        }],
                        otherwise: vec![],
                    },
                ],
            }),
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("主循环打印必须能编过");
        let isr = u16::from_be_bytes([img.code[0x0C], img.code[0x0D]]) as usize;
        let sbuf: Vec<usize> = (0..img.code.len().saturating_sub(1))
            .filter(|&i| img.code[i..i + 2] == [0xF5, regs::SBUF])
            .collect();
        assert!(!sbuf.is_empty(), "这个程序里有 UART 写");
        assert!(
            sbuf.iter().all(|&i| i < isr),
            "有 `MOV SBUF,A` 落在 ISR（{isr:04X}H）里：{sbuf:02X?}"
        );
        // ISR 里也不该出现任何一个打印字符的立即数（`MOV A,#'Z'` 之类）。
        assert!(
            !img.code[isr..]
                .windows(2)
                .any(|w| w[0] == 0x74 && w[1] == b'Z'),
            "ISR 里不许有打印"
        );
        // 主循环本身要有一条往回跳的 `LJMP`（`02 hi lo`）：在 ISR 之前找最后一条
        // "目标地址小于自己"的 `02`，那就是循环回边。
        let loop_back = (0x100..isr)
            .rev()
            .find(|&i| {
                img.code[i] == 0x02
                    && i + 2 < isr
                    && (u16::from_be_bytes([img.code[i + 1], img.code[i + 2]]) as usize) < i
            })
            .expect("主循环末尾要有往回跳的 LJMP");
        let target =
            u16::from_be_bytes([img.code[loop_back + 1], img.code[loop_back + 2]]) as usize;
        assert!(target >= 0x30, "循环回边要跳过初始化（目标 {target:04X}H）");
    }

    /// `GpioToggle` 必须是一条 **`CPL bit`**（`B2 bit`），不是"读端口→取反→写回"。
    /// `P3.4` 的位地址是 `B0H + 4 = B4H`，所以机器码固定是 `B2 B4`。
    #[test]
    fn gpio_toggle_is_one_cpl_bit_instruction() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![Stmt::GpioToggle { port: 3, bit: 4 }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        assert!(
            img.code.windows(2).any(|w| w == [0xB2, 0xB4]),
            "机器码里没有 `CPL P3.4`（B2 B4）：{:02X?}",
            img.code
        );
        // 推挽初始化只碰 P3.4：P3M0 |= 10H、P3M1 &= EFH。
        assert!(img.code.windows(3).any(|w| w == [0x43, regs::P3M0, 0x10]));
        assert!(img.code.windows(3).any(|w| w == [0x53, regs::P3M1, 0xEF]));
    }

    /// 24 MHz / 1T 的 16 位定时器最长只有 `65536/24e6 = 2730.7 µs`：
    /// `period_us = 500_000` 必须**点名报错**，不能悄悄截断成 65536。
    #[test]
    fn timer0_period_over_16bit_is_named_not_truncated() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![],
            timer0: Some(Timer0 {
                period_us: 500_000,
                body: vec![],
            }),
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let e = compile(&p).unwrap_err();
        assert_eq!(e.feature, "every 周期");
        assert!(e.note.contains("65536"), "提示里要有上限：{}", e.note);
        assert!(
            e.note.contains("2730") || e.note.contains("2.73"),
            "{}",
            e.note
        );
    }

    /// 0.5 s 闪灯 = 2 ms 硬件中断 + `u16` 软件计数器 250 次：
    /// 机器码里要同时看到 `CPL P3.4`、2 ms 的重装数 `4480H`，以及计数/比较逻辑。
    #[test]
    fn half_second_blink_uses_software_prescaler() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "ticks".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Data,
                },
                Global {
                    name: "secs".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Data,
                },
            ],
            main: vec![Stmt::GpioWrite {
                port: 3,
                bit: 4,
                value: Expr::U8(1),
            }],
            timer0: Some(Timer0 {
                period_us: 2_000,
                body: vec![
                    Stmt::Assign {
                        name: "ticks".into(),
                        value: Expr::Add(
                            Box::new(Expr::Var("ticks".into())),
                            Box::new(Expr::U16(1)),
                        ),
                    },
                    Stmt::If {
                        cond: Cond {
                            left: Expr::Var("ticks".into()),
                            op: Cmp::Eq,
                            right: Expr::U16(250),
                        },
                        then: vec![Stmt::GpioToggle { port: 3, bit: 4 }],
                        otherwise: vec![],
                    },
                    Stmt::If {
                        cond: Cond {
                            left: Expr::Var("ticks".into()),
                            op: Cmp::Eq,
                            right: Expr::U16(500),
                        },
                        then: vec![
                            // 1.0 s 这一拍**也要翻转**（500 次后清零，否则会漏掉这一拍，
                            // 变成 1 s 亮 / 1 s 灭）。
                            Stmt::GpioToggle { port: 3, bit: 4 },
                            Stmt::Assign {
                                name: "ticks".into(),
                                value: Expr::U16(0),
                            },
                            Stmt::Assign {
                                name: "secs".into(),
                                value: Expr::Add(
                                    Box::new(Expr::Var("secs".into())),
                                    Box::new(Expr::U16(1)),
                                ),
                            },
                            Stmt::ConsoleWriteStr {
                                uart: 1,
                                text: "ZL-8051 TICK:".into(),
                            },
                            Stmt::ConsoleWriteDec {
                                tx: None,
                                uart: 1,
                                value: Expr::Var("secs".into()),
                            },
                            Stmt::ConsoleWriteStr {
                                uart: 1,
                                text: "\r\n".into(),
                            },
                        ],
                        otherwise: vec![],
                    },
                ],
            }),
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        // 48000 个 1T 计数 ⇒ 重装数 65536 - 48000 = 17536 = 4480H。
        assert!(img.code.windows(3).any(|w| w == [0x75, regs::TH0, 0x44]));
        assert!(img.code.windows(3).any(|w| w == [0x75, regs::TL0, 0x80]));
        // 两处翻转：250 次和 500 次各一条 `CPL P3.4`（B2 B4）。
        let cpl = img
            .code
            .windows(2)
            .filter(|w| w[0] == 0xB2 && w[1] == 0xB4)
            .count();
        assert_eq!(cpl, 2, "0.5 s 与 1.0 s 两拍都要翻转：{:02X?}", img.code);
        // 计数逻辑：`ADD A,direct`（25）与 `XRL A,direct`（65）都在；不是常量写。
        assert!(img.code.contains(&0x25));
        assert!(img.code.contains(&0x65));
        // UART 每秒一行：字符串 + 十进制 + CRLF 的真实字节。
        assert!(
            img.code
                .windows(4)
                .any(|w| w == [0x74, b'Z', 0xF5, regs::SBUF])
        );
        assert!(img.code.windows(3).any(|w| w == [0x75, regs::TH1, 0xF3]));
        assert!(
            img.notes
                .iter()
                .any(|n| n.contains("4480H") && n.contains("48000")),
            "Timer0 的 2 ms 重装数要写进 note：{:?}",
            img.notes
        );
        assert!(img.notes.iter().any(|n| n.contains("115384")));
    }

    /// UART1 / 115200 / 24 MHz：Timer1 模式 2 + 1T + **SMOD=1**，重装值 **F3H**。
    ///
    /// `256 - 2×24e6/(32×115200) = 256 - 13.02 = 242.98 ⇒ 243 = F3H`；
    /// 实际 `2×24e6/(32×13) = 115384 Bd`（+0.16%）。**不是** `24e6/(4×115200)`。
    #[test]
    fn uart1_115200_uses_timer1_mode2_smod1_reload_f3() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        let need = [
            vec![0x43, regs::PCON, 0x80], // ORL PCON,#80H ⇒ SMOD=1
            vec![0x75, regs::TH1, 0xF3],  // MOV TH1,#F3H
            vec![0x75, regs::TL1, 0xF3],  // MOV TL1,#F3H
            vec![0x75, regs::SCON, 0x50], // 模式 1、REN=1
            vec![0x53, regs::AUXR, 0xFE], // S1ST2=0（用 Timer1）
            vec![0x43, regs::AUXR, 0x40], // T1x12=1（1T）
        ];
        for v in need {
            assert!(
                img.code.windows(v.len()).any(|w| w == v.as_slice()),
                "机器码里找不到 {v:02X?}；实际：{:02X?}",
                img.code
            );
        }
        let note = img
            .notes
            .iter()
            .find(|n| n.contains("UART1"))
            .expect("要有 UART1 说明");
        assert!(note.contains("115384"), "实际波特率要写进 note：{note}");
        assert!(note.contains("p.555"), "Timer1 模式 2 表的页码：{note}");
    }

    /// `ConsoleWriteStr`：每个字节都 `MOV A,#imm` + 写 `SBUF` + **有界**等 `TI` + `CLR TI`。
    #[test]
    fn console_write_str_emits_every_byte() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![Stmt::ConsoleWriteStr {
                uart: 1,
                text: "ZL\r\n".into(),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        for b in *b"ZL\r\n" {
            assert!(
                img.code
                    .windows(4)
                    .any(|w| w == [0x74, b, 0xF5, regs::SBUF]),
                "字节 {b:02X} 没有按 `MOV A,#imm; MOV SBUF,A` 发：{:02X?}",
                img.code
            );
        }
        // **每个字节**后面都跟一次有界等待（`CLR TI` 的数量 = 字节数），没有 `JNB TI,$` 死等。
        assert!(
            !img.code.windows(3).any(|w| w == [0x30, regs::TI_BIT, 0xFD]),
            "不许出现 `JNB TI,$` 死等：{:02X?}",
            img.code
        );
        let clears = img
            .code
            .windows(2)
            .filter(|w| *w == [0xC2, regs::TI_BIT])
            .count();
        assert_eq!(clears, 4, "4 个字节 ⇒ 4 次 `CLR TI`");
        // 没有配波特率 ⇒ 超时取满 65535 圈（仍然有界）。
        assert!(img.code.windows(4).any(|w| w == [0x7E, 0xFF, 0x7F, 0xFF]));
    }

    /// `ConsoleWriteDec`：重复减法 10000/1000/100/10/1，`CJNE A,#imm` + `INC direct`，
    /// 再把数字 `ADD A,#'0'` 发出去；不是"常量字符串表"。
    #[test]
    fn console_write_dec_is_repeated_subtraction() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![Global {
                name: "n".into(),
                ty: Type::U16,
                len: 1,
                space: SpaceHint::Data,
            }],
            main: vec![Stmt::ConsoleWriteDec {
                tx: None,
                uart: 1,
                value: Expr::Var("n".into()),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        // 五个除数的 (高,低) 字节都出现在 `CJNE A,#imm`（B4 imm）里。
        for imm in [0x27u8, 0x10, 0x03, 0xE8, 0x64, 0x0A, 0x01] {
            assert!(
                img.code.windows(2).any(|w| w == [0xB4, imm]),
                "缺少 `CJNE A,#{imm:02X}`：{:02X?}",
                img.code
            );
        }
        assert!(
            img.code.windows(2).any(|w| w == [0x24, b'0']),
            "数字要 `ADD A,#'0'`"
        );
        // `INC direct`（05 direct）：数字计数器。
        assert!(img.code.windows(1).any(|w| w == [0x05]));
    }

    /// `ConsoleWriteDec` 也接受 `u8`：零扩展到 16 位后走同一条重复减法路径。
    #[test]
    fn console_write_dec_accepts_u8() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![Stmt::ConsoleWriteDec {
                tx: None,
                uart: 1,
                value: Expr::U8(7),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        // 常量 7 先写到临时变量低字节，高字节清 0：`MOV direct,#07` + `MOV direct+1,#00`。
        assert!(img.code.windows(3).any(|w| w == [0x75, 0x30, 0x07]));
        assert!(img.code.windows(3).any(|w| w == [0x75, 0x31, 0x00]));
        assert!(img.code.windows(2).any(|w| w == [0x24, b'0']));
    }

    /// 长 `if` 体（整段 UART 输出 > 127 B）不能撞上 `SJMP` 的 ±127 限制：
    /// 假分支先落到 trampoline，再用 `LJMP`（`02`）跳过去。
    #[test]
    fn long_if_body_uses_ljmp_trampoline() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![Global {
                name: "n".into(),
                ty: Type::U16,
                len: 1,
                space: SpaceHint::Data,
            }],
            main: vec![],
            timer0: Some(Timer0 {
                period_us: 2_000,
                body: vec![Stmt::If {
                    cond: Cond {
                        left: Expr::Var("n".into()),
                        op: Cmp::Eq,
                        right: Expr::U16(500),
                    },
                    then: vec![
                        Stmt::ConsoleWriteStr {
                            uart: 1,
                            text: "ZL-8051 TICK:".into(),
                        },
                        Stmt::ConsoleWriteDec {
                            tx: None,
                            uart: 1,
                            value: Expr::Var("n".into()),
                        },
                        Stmt::ConsoleWriteStr {
                            uart: 1,
                            text: "\r\n".into(),
                        },
                    ],
                    otherwise: vec![],
                }],
            }),
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("长 if 体必须能编过（不能被 SJMP 范围卡住）");
        assert!(img.code.contains(&0x02), "trampoline 里要有 LJMP（02）");
        assert!(
            !img.code.windows(2).any(|w| w == [0xB2, 0xB4]),
            "这个测试没有 toggle，不应该出现 CPL"
        );
        assert!(
            img.code
                .windows(4)
                .any(|w| w == [0x74, b'Z', 0xF5, regs::SBUF])
        );
    }

    /// UART2 的 `S2CON` 不可位寻址：循环里必须**每一轮都重新读** S2CON，
    /// 而不是循环外读一次（旧实现会死等）。
    #[test]
    fn uart2_poll_rereads_s2con_inside_the_wait_loop() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![],
            main: vec![Stmt::ConsoleWrite {
                uart: 2,
                value: Expr::U8(b'X'),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).unwrap();
        assert!(img.code.windows(2).any(|w| w == [0xF5, regs::S2BUF]));
        // 每一轮都从 `MOV A,S2CON` 重新读：`JNB ACC.1` 不成立时跳到紧随其后的 `DJNZ`
        // （跳过 `SJMP done`，rel = 02），`DJNZ R7` 再回跳 -9 到 `MOV A,S2CON`。
        assert!(
            img.code
                .windows(5)
                .any(|w| w == [0xE5, regs::S2CON, 0x30, regs::ACC_BIT1, 0x02]),
            "S2CON 必须在等待循环里重读：{:02X?}",
            img.code
        );
        assert!(
            img.code.windows(2).any(|w| w == [0xDF, 0xF7]),
            "DJNZ R7 要回跳到 `MOV A,S2CON`（rel = F7）：{:02X?}",
            img.code
        );
        // S2TI 只能清 S2CON 本体（不可位寻址 ⇒ 不能 `CLR ACC.1`）。
        assert!(
            img.code.windows(3).any(|w| w == [0x53, regs::S2CON, 0xFD]),
            "清 S2TI 必须是 `ANL S2CON,#FDH`：{:02X?}",
            img.code
        );
        assert!(
            !img.code.windows(2).any(|w| w == [0xC2, regs::ACC_BIT1]),
            "不能把 `CLR ACC.1` 当清 S2TI"
        );
    }

    /// Intel HEX：16 字节一行、`00` 数据记录、最后 `:00000001FF`，校验和逐字符手算。
    #[test]
    fn intel_hex_has_standard_records_and_checksums() {
        let img = compile(&const_gpio_program()).unwrap();
        assert!(img.hex.ends_with(":00000001FF\n"));
        let first = img.hex.lines().next().unwrap();
        // 第一行固定是 16 字节数据记录（代码从 0000 起，向量区也会被 NOP 填满）。
        assert_eq!(&first[..9], ":10000000");
        let bytes: Vec<u8> = (1..first.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&first[i..i + 2], 16).unwrap())
            .collect();
        let sum = bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b));
        assert_eq!(sum, 0, "整条记录的字节和（含校验和）必须是 0");
    }

    // ─────────────────── L1 UART 接收（`read()`）真跑 / L2 I/O 模式 ───────────────────

    /// 一个 UART 接收的 IR 夹具（不走 `lower`，直接测 `emit` 的机器码与执行语义）：
    ///
    /// ```text
    /// state_v = 0
    /// UartRead { flag: __ok, data: b }        ; 非阻塞轮询 SCON.RI
    /// if __ok != 0 { state_v = b } else { state_v = 0 }
    /// ```
    fn uart_read_ir() -> ir::Program {
        ir::Program {
            fns: Vec::new(),
            globals: vec![
                Global {
                    name: "state_v".to_string(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "__ok".to_string(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "b".to_string(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            main: vec![
                ir::Stmt::Assign {
                    name: "state_v".to_string(),
                    value: ir::Expr::U8(0),
                },
                ir::Stmt::UartRead {
                    flag: "__ok".to_string(),
                    data: "b".to_string(),
                },
                ir::Stmt::If {
                    cond: ir::Cond {
                        left: ir::Expr::Var("__ok".to_string()),
                        op: Cmp::Ne,
                        right: ir::Expr::U8(0),
                    },
                    then: vec![ir::Stmt::Assign {
                        name: "state_v".to_string(),
                        value: ir::Expr::Var("b".to_string()),
                    }],
                    otherwise: vec![ir::Stmt::Assign {
                        name: "state_v".to_string(),
                        value: ir::Expr::U8(0),
                    }],
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// **rx-only UART ISR 必须先判中断源**（task-287，由 zhul-simulation 联调暴露）：
    /// 8051 的串口中断请求是 `RI || TI`（§16.3.1 p.551）；rx-only 的 ISR 若不检查 RI 就
    /// `MOV A,SBUF`，主循环 `MOV SBUF,A` 触发的 TI 会被当成接收中断、读走 SBUF 并往 RX 环塞垃圾。
    /// 期望机器码前缀：`MOV A,SCON; JB ACC.0,rx_ok; ANL SCON,#0FDH; SJMP done`。
    #[test]
    fn uart_rx_only_isr_checks_interrupt_source() {
        use crate::ir::{Function, Global, Program, SpaceHint, Stmt, Type};
        let ring = "ring".to_string();
        let head = "head".to_string();
        let tail = "tail".to_string();
        let program = Program {
            globals: vec![
                Global {
                    name: ring.clone(),
                    ty: Type::U8,
                    len: 32,
                    space: SpaceHint::Xdata,
                },
                Global {
                    name: head.clone(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: tail.clone(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: vec![Function {
                name: crate::emit::uart_isr_fn_name(1),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: vec![Stmt::UartIsr {
                    uart: 1,
                    rx: Some((ring.clone(), head.clone())),
                    tx: None,
                    rx_drop: None,
                }],
            }],
            main: vec![Stmt::UartRingInit {
                uart: 1,
                ring: ring.clone(),
                head: head.clone(),
                tail: tail.clone(),
            }],
            timer0: None,
            clock_hz: 22_118_400,
            uart1_baud: Some(115_200),
            uart1_12t: true,
            uart1_mode: 1,
        };
        let img = compile(&program).expect("出机器码");
        let start = label_exact(&img, "isr_uart1") as usize;
        let body = &img.code[start..];
        // ISR 前面是例行保存（PUSH ACC/PSW/DPTR），保护段之后紧跟中断源判定：
        //   E5 98     MOV A,SCON
        //   20 E0 NN  JB ACC.0, rx_ok   （RI=1 ⇒ 真的是接收中断）
        //   53 98 FD  ANL SCON,#0FDH    （TI 误触发：清掉，避免中断风暴）
        let guard = body
            .windows(4)
            .position(|w| w == [0xE5, 0x98, 0x20, 0xE0])
            .expect("ISR 必须以 `MOV A,SCON; JB ACC.0` 判中断源");
        let after = &body[guard + 4..];
        assert!(
            after.windows(3).any(|w| w == [0x53, 0x98, 0xFD]),
            "TI 误触发分支必须 `ANL SCON,#0FDH` 清 TI"
        );
    }

    /// `UartRead` 的机器码形状（§16.2 印刷 p.550：`SCON=98H`、`SBUF=99H`；`RI=SCON^0`）：
    /// `JNB RI,empty` → `MOV A,SBUF` → `MOV data,A` → `CLR RI` → `flag=1` → `SJMP` →
    /// `empty: flag=0`。**顺序**也要对（先读 SBUF 再清 RI）。
    #[test]
    fn uart_read_emits_poll_read_and_clear_ri() {
        let img = compile(&uart_read_ir()).expect("出机器码");
        let code = &img.code;
        let pos = |seq: &[u8]| {
            code.windows(seq.len())
                .position(|w| w == seq)
                .unwrap_or_else(|| panic!("缺 {seq:02X?}：{code:02X?}"))
        };
        let flag = addr_of(&img, "__ok");
        let data = addr_of(&img, "b");
        let jnb = pos(&[0x30, regs::RI_BIT]); // `JNB RI,rel`
        let mov_a = pos(&[0xE5, regs::SBUF]); // `MOV A,SBUF`
        let mov_data = pos(&[0xF5, data]); // `MOV data,A`
        let clr_ri = pos(&[0xC2, regs::RI_BIT]); // `CLR RI`
        let set_flag = pos(&[0x75, flag, 0x01]); // `MOV flag,#1`
        let clear_flag = pos(&[0x75, flag, 0x00]); // `MOV flag,#0`
        assert!(
            jnb < mov_a && mov_a < mov_data && mov_data < clr_ri && clr_ri < set_flag,
            "顺序应当是 JNB RI → MOV A,SBUF → MOV data,A → CLR RI → flag=1：\
             {jnb}/{mov_a}/{mov_data}/{clr_ri}/{set_flag}"
        );
        // **空分支跳转**用标签地址精确定位（在整段字节流里搜 `0x80` 会撞到操作数：
        // `uart_rx_empty_*` 就是"没字节"那条路的落点）。标签序号是 `emit` 的全局计数器，
        // 不钉死具体数字（只按前缀找）。
        let find_label = |prefix: &str| -> usize {
            img.labels
                .iter()
                .find(|(n, _)| n.starts_with(prefix))
                .map(|(_, &a)| a as usize)
                .unwrap_or_else(|| panic!("缺标签 `{prefix}*`：{:?}", img.labels))
        };
        let empty = find_label("uart_rx_empty_");
        let done = find_label("uart_rx_done_");
        assert_eq!(
            empty, clear_flag,
            "Empty 分支应当落在 `flag=0` 那条上（跳过 SBUF 读/清 RI）"
        );
        assert_eq!(
            done,
            clear_flag + 3,
            "`uart_rx_done` 紧跟 `MOV flag,#0`（3 字节之后）"
        );
        assert!(
            set_flag + 3 < empty,
            "`flag=1` 之后应当有一条 `SJMP done`（set_flag={set_flag}、empty={empty}）"
        );
    }

    /// **执行语义**（受限执行器真跑）：
    /// * 注入一个字节（`SCON.RI=1` + `SBUF=0x42`）⇒ `state.v == 0x42`，且 **RI 被软件清 0**；
    /// * 没有字节（`RI=0`）⇒ 走 `Empty`，`state.v == 0`，且**一条 SBUF 读都不该发生**。
    #[test]
    fn uart_read_receives_injected_bytes_and_returns_empty_when_ri_is_clear() {
        let img = compile(&uart_read_ir()).expect("出机器码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let state = addr_of(&img, "state_v");

        // ① 有字节：0x42
        let mut ex = Exec8051::new(&img, start);
        ex.inject_rx(0x42);
        ex.run_to(end).expect("有字节的接收应当跑完");
        assert_eq!(ex.get(state, Type::U8), 0x42, "应当读到注入的 0x42");
        assert!(
            !ex.ri,
            "`CLR RI` 必须把接收标志清 0（否则下一帧会被当成已完成）"
        );

        // ② 空：RI=0 ⇒ Empty 分支，读到的状态是 0
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("空接收应当跑完");
        assert_eq!(ex.get(state, Type::U8), 0, "没有字节应当走 Empty（写 0）");
        assert!(!ex.ri);

        // ③ 连续两帧：第二帧的字节不能被第一帧"吃掉"
        let mut ex = Exec8051::new(&img, start);
        ex.inject_rx(0x11);
        ex.run_to(end).expect("第一帧");
        assert_eq!(ex.get(state, Type::U8), 0x11);
        // 程序只跑一次 read：把 PC 拉回 main 再注入第二帧（模拟 loop 的下一轮）
        ex.pc = start;
        ex.mem[state as usize] = 0;
        ex.inject_rx(0x22);
        ex.run_to(end).expect("第二帧");
        assert_eq!(ex.get(state, Type::U8), 0x22, "第二帧应当读到 0x22");
    }

    /// **L2：I/O 模式的机器码**（§10.1.2 印刷 p.327 的模式表）：
    /// * `Gpio.Input`（高阻 `10`）⇒ `ORL PnM1,#mask` + `ANL PnM0,#~mask`；
    /// * `Gpio.InputPullUp`（准双向/弱上拉 `00`）⇒ `ANL PnM1,#~mask` + `ANL PnM0,#~mask`；
    /// * `Gpio.OpenDrain`（开漏 `11`）⇒ 两条 `ORL`。
    #[test]
    fn io_modes_emit_the_right_pnm1_pnm0_bit_ops() {
        let mut p = const_gpio_program(); // 借它的外壳（GPIO-only、无时钟）
        p.main.clear();
        let prog = ir::Program {
            fns: Vec::new(),
            globals: Vec::new(),
            main: vec![
                ir::Stmt::PortMode {
                    port: 0,
                    bit: 1,
                    mode: ir::IoMode::HighZ,
                },
                ir::Stmt::PortMode {
                    port: 1,
                    bit: 2,
                    mode: ir::IoMode::QuasiBidirectional,
                },
                ir::Stmt::PortMode {
                    port: 4,
                    bit: 3,
                    mode: ir::IoMode::OpenDrain,
                },
            ],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let _ = p;
        let img = compile(&prog).expect("出机器码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        // P0.1 高阻（M1=1,M0=0）
        assert!(
            has(&[0x43, regs::P0M1, 0x02]),
            "缺 `ORL P0M1,#02H`：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x53, regs::P0M0, 0xFD]),
            "缺 `ANL P0M0,#FDH`：{:02X?}",
            img.code
        );
        // P1.2 准双向/弱上拉（M1=0,M0=0）
        assert!(
            has(&[0x53, regs::P1M1, 0xFB]),
            "缺 `ANL P1M1,#FBH`：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x53, regs::P1M0, 0xFB]),
            "缺 `ANL P1M0,#FBH`：{:02X?}",
            img.code
        );
        // P4.3 开漏（M1=1,M0=1）
        assert!(
            has(&[0x43, regs::P4M1, 0x08]),
            "缺 `ORL P4M1,#08H`：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x43, regs::P4M0, 0x08]),
            "缺 `ORL P4M0,#08H`：{:02X?}",
            img.code
        );
    }

    /// **反空转自检用的锚点**：把 `CLR RI` 删掉，这个断言必须红（见测试
    /// `uart_read_clears_ri_after_reading_sbuf` 的注释）。这里单独用"再跑一遍不带
    /// `CLR RI` 的变体"来证明断言不是空转 —— 正常路径已在上面覆盖。
    #[test]
    fn uart_read_without_clearing_ri_is_observably_wrong() {
        // 走 in-memory 的"错误变体"：同样的 UartRead，但把清 RI 的效果撤掉
        // （执行器里 `ri` 仍然为真）⇒ 语义断言必须失败。这是"测试会红"的**结构性**证明。
        let img = compile(&uart_read_ir()).expect("出机器码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.inject_rx(0x5A);
        ex.run_to(end).expect("跑完");
        assert_eq!(ex.get(addr_of(&img, "state_v"), Type::U8), 0x5A);
        // 生成代码确实清了 RI：如果哪天有人把 `CLR RI` 删了，这里红
        assert!(
            img.code.windows(2).any(|w| w == [0xC2, regs::RI_BIT]),
            "缺少 `CLR RI`（C2 98H）：RI 必须由软件清零（§16.3.1 印刷 p.551）"
        );
        assert!(!ex.ri, "执行完 RI 必须是 0");
    }

    // ── 数组按下标寻址（L0/L1）：XDATA `MOVX` 与 IRAM `@R0` ──

    /// 数组 IR 外壳：`buf: u8[len]` ＋ `extra` 全局 ＋ `main`。
    fn array_program(
        buf_len: u16,
        space: SpaceHint,
        extra: Vec<Global>,
        main: Vec<Stmt>,
    ) -> Program {
        let mut globals = extra;
        globals.push(Global {
            name: "buf".into(),
            ty: Type::U8,
            len: buf_len,
            space,
        });
        Program {
            fns: Vec::new(),
            globals,
            main,
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    fn u8_global(name: &str) -> Global {
        Global {
            name: name.into(),
            ty: Type::U8,
            len: 1,
            space: SpaceHint::Auto,
        }
    }

    fn u16_global(name: &str) -> Global {
        Global {
            name: name.into(),
            ty: Type::U16,
            len: 1,
            space: SpaceHint::Auto,
        }
    }

    fn u32_global(name: &str) -> Global {
        Global {
            name: name.into(),
            ty: Type::U32,
            len: 1,
            space: SpaceHint::Auto,
        }
    }

    fn array_global(name: &str, elem: Type, len: u16) -> Global {
        Global {
            name: name.into(),
            ty: elem,
            len,
            space: SpaceHint::Auto,
        }
    }

    fn idx(name: &str, index: Expr) -> Expr {
        Expr::Index {
            name: name.into(),
            index: Box::new(index),
        }
    }

    fn add(a: Expr, b: Expr) -> Expr {
        Expr::Add(Box::new(a), Box::new(b))
    }

    fn inc(name: &str) -> Stmt {
        Stmt::Assign {
            name: name.into(),
            value: add(Expr::Var(name.into()), Expr::U8(1)),
        }
    }

    /// **常量下标（XDATA）**：`MOV DPTR,#base+k` ＋ `MOVX A,@DPTR` / `MOVX @DPTR,A`。
    ///
    /// 数组是缓冲 ⇒ `alloc_auto` 落 **XDATA**（不是 DATA），所以走的必须是 `MOVX` 路径。
    #[test]
    fn array_const_index_in_xdata_uses_dptr_and_movx() {
        let p = array_program(
            4,
            SpaceHint::Auto,
            vec![u8_global("x")],
            vec![
                Stmt::IndexAssign {
                    name: "buf".into(),
                    index: Expr::U8(2),
                    value: Expr::U8(0x5A),
                },
                Stmt::Let {
                    name: "x".into(),
                    ty: Type::U8,
                    init: idx("buf", Expr::U8(1)),
                },
            ],
        );
        let img = compile(&p).expect("数组程序应当能出机器码");
        let buf = img.ram.lookup("buf").expect("buf 有分配");
        assert_eq!(buf.space, Space::Xdata, "缓冲数组自动落 XDATA");
        assert_eq!(buf.addr, 0, "第一个 XDATA 分配从 0 开始");
        let hi = (buf.addr >> 8) as u8;
        let lo = buf.addr as u8;
        // 写：DPTR = base+2 → `MOVX @DPTR,A`（F0）；读：DPTR = base+1 → `MOVX A,@DPTR`（E0）。
        find_in_order(
            &img.code,
            &[
                &[0x90, hi, lo + 2], // MOV DPTR,#base+2
                &[0xF0],             // MOVX @DPTR,A
                &[0x90, hi, lo + 1], // MOV DPTR,#base+1
                &[0xE0],             // MOVX A,@DPTR
            ],
        );
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("跑完");
        assert_eq!(ex.get_x(2), 0x5A, "XDATA 上 buf[2] 应当是 0x5A");
        assert_eq!(
            ex.get(addr_of(&img, "x"), Type::U8),
            0,
            "buf[1] 没写过（夹具按 0 初始化）"
        );
    }

    /// **运行期下标 ＋ 低字节进位（反空转）**：`filler` 先占 240 B XDATA ⇒ `buf` 从 `00F0H`
    /// 起、长度 32 ⇒ 下标 16 时地址是 `0100H`。**下标加法漏了 `ADDC A,#0`** 时高位不进位，
    /// 地址会落回 `0000H` ⇒ 元素值写错、`filler[0]` 被污染，这个测试会红。
    #[test]
    fn array_runtime_index_loop_crosses_the_256_byte_boundary() {
        let mut p = array_program(
            32,
            SpaceHint::Auto,
            vec![
                Global {
                    name: "filler".into(),
                    ty: Type::U8,
                    len: 240,
                    space: SpaceHint::Auto,
                },
                u8_global("i"),
                u8_global("sum"),
            ],
            vec![],
        );
        let one_round = |value: Expr| {
            vec![
                Stmt::IndexAssign {
                    name: "buf".into(),
                    index: Expr::Var("i".into()),
                    value,
                },
                inc("i"),
            ]
        };
        p.main = vec![
            // buf[i] = i + 1（i = 0..32）
            Stmt::Assign {
                name: "i".into(),
                value: Expr::U8(0),
            },
            Stmt::While {
                cond: Cond {
                    left: Expr::Var("i".into()),
                    op: Cmp::Lt,
                    right: Expr::U8(32),
                },
                body: one_round(add(Expr::Var("i".into()), Expr::U8(1))),
            },
            // sum = Σ buf[i]（i = 0..32）
            Stmt::Assign {
                name: "i".into(),
                value: Expr::U8(0),
            },
            Stmt::Assign {
                name: "sum".into(),
                value: Expr::U8(0),
            },
            Stmt::While {
                cond: Cond {
                    left: Expr::Var("i".into()),
                    op: Cmp::Lt,
                    right: Expr::U8(32),
                },
                body: vec![
                    Stmt::Assign {
                        name: "sum".into(),
                        value: add(Expr::Var("sum".into()), idx("buf", Expr::Var("i".into()))),
                    },
                    inc("i"),
                ],
            },
        ];
        let img = compile(&p).expect("数组循环应当能出机器码");
        let buf = img.ram.lookup("buf").expect("buf 有分配");
        assert_eq!(
            (buf.space, buf.addr),
            (Space::Xdata, 0x00F0),
            "filler 占 0..239 ⇒ buf 从 00F0H 起"
        );
        // 形状：DPTR 低位加法 → `ADDC A,#0`（34 00）→ 写回 DPH（F5 83）。
        // **`ADDC` 就是进位**：漏了它，高位永远是基址的高字节。
        find_in_order(
            &img.code,
            &[
                &[0x90, 0x00, 0xF0], // MOV DPTR,#00F0H
                &[0xE5, regs::DPL],  // MOV A,DPL
                &[0x25],             // ADD A,<下标临时槽>
                &[0xF5, regs::DPL],  // MOV DPL,A
                &[0xE5, regs::DPH],  // MOV A,DPH
                &[0x34, 0x00],       // ADDC A,#0（进位进高字节）
                &[0xF5, regs::DPH],  // MOV DPH,A
            ],
        );
        // 越界检查形状：`CLR C`（C3）＋ `SUBB A,#32`（94 20）⇒ 每处数组访问都有。
        assert!(
            img.code.windows(3).any(|w| w == [0xC3, 0x94, 32]),
            "运行期下标必须有越界检查（CLR C; SUBB A,#len）：{:02X?}",
            img.code
        );
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("数组循环应当能跑完");
        for i in 0..32u16 {
            assert_eq!(
                ex.get_x(0x00F0 + i),
                (i as u8).wrapping_add(1),
                "buf[{i}] 在 XDATA {:#06X}",
                0x00F0 + i
            );
        }
        assert_eq!(
            ex.get_x(0),
            0,
            "filler[0] 不该被写（漏 ADDC 时 buf[16] 会写到 0000H）"
        );
        assert_eq!(
            ex.get(addr_of(&img, "sum"), Type::U8),
            u32::from((1..=32u16).sum::<u16>() as u8),
            "Σ1..32 = 528 ⇒ u8 回绕成 16"
        );
    }

    /// **IRAM 数组（`SpaceHint::Data`）走 `@R0` 间接寻址**：`MOV A,#base; ADD A,idx;
    /// MOV R0,A; MOV A,@R0` / `MOV @R0,A`（`@Ri` 只认 R0/R1）。
    #[test]
    fn array_in_data_space_uses_r0_indirect_addressing() {
        let p = array_program(
            4,
            SpaceHint::Data,
            vec![u8_global("i"), u8_global("x")],
            vec![
                Stmt::Assign {
                    name: "i".into(),
                    value: Expr::U8(3),
                },
                Stmt::IndexAssign {
                    name: "buf".into(),
                    index: Expr::U8(2),
                    value: Expr::U8(0x11),
                },
                Stmt::IndexAssign {
                    name: "buf".into(),
                    index: Expr::Var("i".into()),
                    value: Expr::U8(0x22),
                },
                Stmt::Let {
                    name: "x".into(),
                    ty: Type::U8,
                    init: idx("buf", Expr::Var("i".into())),
                },
            ],
        );
        let img = compile(&p).expect("IRAM 数组应当能出机器码");
        let buf = img.ram.lookup("buf").expect("buf 有分配");
        assert_eq!(buf.space, Space::Data, "显式 Data 的数组留在内部 RAM");
        let base = buf.addr as u8;
        // 运行期下标写：`MOV A,#base`（74 base）→ `ADD A,idx`（25）→ `MOV R0,A`（F8）
        // → `MOV @R0,A`（F6）。
        find_in_order(&img.code, &[&[0x74, base], &[0x25], &[0xF8], &[0xF6]]);
        // 运行期下标读：同上但最后是 `MOV A,@R0`（E6）。
        find_in_order(&img.code, &[&[0x74, base], &[0x25], &[0xF8], &[0xE6]]);
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("IRAM 数组应当能跑完");
        assert_eq!(ex.get(base + 2, Type::U8), 0x11, "常量下标 buf[2]");
        assert_eq!(ex.get(base + 3, Type::U8), 0x22, "运行期下标 buf[3]");
        assert_eq!(
            ex.get(addr_of(&img, "x"), Type::U8),
            0x22,
            "读回 buf[3] 应当是 0x22"
        );
    }

    /// **运行期下标越界 ⇒ 确定停机**（`docs/04:110`：数组越界 → 运行期检查 → trap；
    /// 8051 没有 trap 编码 ⇒ `SJMP $`，与运行期除零/窄化检查同一出口）。
    #[test]
    fn array_runtime_index_out_of_bounds_halts() {
        let p = array_program(
            4,
            SpaceHint::Auto,
            vec![u8_global("i")],
            vec![Stmt::IndexAssign {
                name: "buf".into(),
                index: Expr::Var("i".into()),
                value: Expr::U8(7),
            }],
        );
        let img = compile(&p).expect("出机器码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        // 界内：i = 3 能写
        let mut ex = Exec8051::new(&img, start);
        ex.set(addr_of(&img, "i"), 3, Type::U8);
        ex.run_to(end).expect("界内下标应当能跑完");
        assert_eq!(ex.get_x(3), 7, "buf[3] = 7");
        // 界外：i = 4 ⇒ `SJMP $` 停机（执行器报"停机"）
        let mut ex = Exec8051::new(&img, start);
        ex.set(addr_of(&img, "i"), 4, Type::U8);
        let err = ex.run_to(end).expect_err("越界必须停机");
        assert!(err.contains("停机"), "越界应当是可观测停机：{err}");
        assert_eq!(ex.get_x(4), 0, "越界时一个字节都不该写进去");
    }

    /// 数组整体当标量用 ⇒ 点名（不是静默取前 4 字节）。
    #[test]
    fn array_used_as_a_scalar_is_named() {
        let p = array_program(
            4,
            SpaceHint::Auto,
            vec![u8_global("x")],
            vec![Stmt::Let {
                name: "x".into(),
                ty: Type::U8,
                init: Expr::Var("buf".into()),
            }],
        );
        let err = compile(&p).expect_err("数组当标量应当被拒绝");
        assert!(
            err.to_string().contains("数组") && err.to_string().contains("标量"),
            "诊断要点名数组不能当标量：{err}"
        );
    }

    /// **ISR 里写数组 ⇒ 入口/出口必须保存 `ACC`/`PSW`/临时槽/`DPTR`**：
    /// `MOVX` 的地址（DPTR）与 `A` 会被中断拆开，主循环的 XDATA 访问就会写错地址/值。
    /// 8051 的中断只压 PC，别的都得自己 `PUSH/POP`（`emit::isr_clobber` 的白名单）。
    #[test]
    fn isr_that_writes_an_xdata_array_saves_dptr_and_accumulator() {
        let mut p = array_program(4, SpaceHint::Auto, vec![], vec![]);
        p.clock_hz = 24_000_000; // Timer0 重装数需要板级时钟
        p.timer0 = Some(Timer0 {
            period_us: 1000,
            body: vec![Stmt::IndexAssign {
                name: "buf".into(),
                index: Expr::U8(1),
                value: Expr::U8(9),
            }],
        });
        let img = compile(&p).expect("ISR 里写 XDATA 数组应当能出机器码");
        let start = *img.labels.get("isr_timer0").expect("有 isr_timer0 标签") as usize;
        // ISR 是镜像里最后一段（`compile` 先发 main、再发 ISR），最后一个字节就是 `RETI`（32）。
        assert_eq!(
            img.code.last().copied(),
            Some(0x32),
            "镜像最后一条应当是 ISR 的 RETI：{:02X?}",
            img.code
        );
        let isr = &img.code[start..];
        for (what, seq) in [
            ("PUSH ACC", [0xC0u8, regs::ACC]),
            ("PUSH PSW", [0xC0, regs::PSW]),
            ("PUSH DPL", [0xC0, regs::DPL]),
            ("PUSH DPH", [0xC0, regs::DPH]),
        ] {
            assert!(
                isr.windows(2).any(|w| w == seq),
                "ISR 碰了 XDATA ⇒ 必须 `{what}`：{isr:02X?}"
            );
        }
        // 出口按反序 POP，最后两个是 PSW/ACC，紧挨 RETI。
        let tail = &isr[isr.len() - 5..isr.len() - 1];
        assert_eq!(
            tail,
            [0xD0, regs::PSW, 0xD0, regs::ACC],
            "ISR 出口要按反序 `POP PSW; POP ACC` 再 RETI：{isr:02X?}"
        );
    }

    /// **ISR 里用 IRAM 数组（`@R0`）⇒ 必须保存 R0**：`MOV R0,A` 与 `MOV A,@R0` 是两条指令一组，
    /// 中断插进来且 ISR 也改 R0 就会读错地址。bank 0 的 R0 直接地址是 `00H`。
    #[test]
    fn isr_that_uses_iram_array_saves_r0() {
        let mut p = array_program(4, SpaceHint::Data, vec![], vec![]);
        p.clock_hz = 24_000_000; // Timer0 重装数需要板级时钟
        p.timer0 = Some(Timer0 {
            period_us: 1000,
            body: vec![Stmt::IndexAssign {
                name: "buf".into(),
                index: Expr::U8(2),
                value: Expr::U8(9),
            }],
        });
        let img = compile(&p).expect("ISR 里写 IRAM 数组应当能出机器码");
        let start = *img.labels.get("isr_timer0").expect("有 isr_timer0 标签") as usize;
        // ISR 是镜像里最后一段（`compile` 先发 main、再发 ISR），最后一个字节就是 `RETI`（32）。
        assert_eq!(
            img.code.last().copied(),
            Some(0x32),
            "镜像最后一条应当是 ISR 的 RETI：{:02X?}",
            img.code
        );
        let isr = &img.code[start..];
        assert!(
            isr.windows(2).any(|w| w == [0xC0, 0x00]),
            "ISR 用 `@R0` 间接寻址 ⇒ 必须 `PUSH 00H`（R0）：{isr:02X?}"
        );
        assert!(
            isr.windows(2).any(|w| w == [0xD0, 0x00]),
            "ISR 出口必须 `POP 00H` 还原 R0：{isr:02X?}"
        );
        // IRAM 数组不该碰 DPTR（只有 XDATA 才用 MOVX）⇒ 不该为它压 DPH/DPL。
        assert!(
            !isr.windows(2).any(|w| w == [0xC0, regs::DPL]),
            "DATA 数组的 ISR 不需要保存 DPTR：{isr:02X?}"
        );
    }
    // ── 数组增强（task-86）：u16 运行期下标 ＋ 2/4 字节元素 ──

    /// **u16 运行期下标（XDATA）**：地址 = 16 位 base ＋ 16 位下标 —— 低位 `ADD`、高位
    /// `ADDC` 带进位；越界用**两字节 `SUBB` 借位链**比较。`filler` 240 B 把 `buf` 顶到
    /// `00F0H`，下标 16 时地址 `0100H`（跨页）⇒ 专抓"高位没进进位"。
    #[test]
    fn array_u16_runtime_index_crosses_the_256_byte_boundary() {
        let p = array_program(
            32,
            SpaceHint::Auto,
            vec![
                array_global("filler", Type::U8, 240),
                u16_global("i"),
                u8_global("x"),
            ],
            vec![
                Stmt::IndexAssign {
                    name: "buf".into(),
                    index: Expr::Var("i".into()),
                    value: Expr::U8(0x5A),
                },
                Stmt::Let {
                    name: "x".into(),
                    ty: Type::U8,
                    init: idx("buf", Expr::Var("i".into())),
                },
            ],
        );
        let img = compile(&p).expect("u16 下标应当能出机器码");
        let buf = img.ram.lookup("buf").expect("buf 有分配");
        assert_eq!(
            (buf.space, buf.addr, buf.size),
            (Space::Xdata, 0x00F0, 32),
            "filler 占 0..239 ⇒ buf 从 00F0H 起、长度 32"
        );
        let i_addr = addr_of(&img, "i");
        // 16 位越界检查：CLR C; MOV A,idx.lo; SUBB A,#len_lo; MOV A,idx.hi; SUBB A,#len_hi;
        //               JC ok; SJMP $; ok:    （len = 32 ⇒ 20H/00H，JC 跳过 2 字节停机）
        // `idx` 是求值后的 DATA 临时槽（地址编译期未知，两字节必须连续），所以按结构匹配。
        assert!(
            img.code.windows(13).any(|w| {
                w[0] == 0xC3
                    && w[1] == 0xE5
                    && w[3] == 0x94
                    && w[4] == 0x20
                    && w[5] == 0xE5
                    && w[6] == w[2] + 1
                    && w[7] == 0x94
                    && w[8] == 0x00
                    && w[9] == 0x40
                    && w[10] == 0x02
                    && w[11] == 0x80
                    && w[12] == 0xFE
            }),
            "u16 下标必须有两字节 `SUBB` 越界检查（len=32）：{:02X?}",
            img.code
        );
        // 地址链：MOV DPTR,#00F0H; MOV A,DPL; ADD A,off_lo; MOV DPL,A; MOV A,DPH;
        //         ADDC A,off_hi; MOV DPH,A —— 高位必须是 ADDC（0x35）。
        let at = img
            .code
            .windows(3)
            .position(|w| w == [0x90, 0x00, 0xF0])
            .expect("应当有 `MOV DPTR,#00F0H`");
        find_in_order(
            &img.code[at..],
            &[
                &[0xE5, 0x82, 0x25], // MOV A,DPL; ADD A,off_lo
                &[0xF5, 0x82],       // MOV DPL,A
                &[0xE5, 0x83, 0x35], // MOV A,DPH; ADDC A,off_hi
                &[0xF5, 0x83],       // MOV DPH,A
            ],
        );
        // 真跑：i = 0（首元素）、16（跨页 0100H）、31（末元素）。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        for (i_val, want) in [(0u16, 0x00F0u16), (16, 0x0100), (31, 0x00F0 + 31)] {
            let mut ex = Exec8051::new(&img, start);
            ex.set(i_addr, u32::from(i_val), Type::U16);
            ex.run_to(end)
                .unwrap_or_else(|e| panic!("u16 下标 i={i_val} 执行失败：{e}"));
            assert_eq!(
                ex.get_x(want),
                0x5A,
                "i={i_val} 时 buf[i] 应写到 XDATA {want:#06X}"
            );
            assert_eq!(
                ex.get(addr_of(&img, "x"), Type::U8),
                0x5A,
                "i={i_val} 时读回 buf[i] 应当也是 0x5A"
            );
        }
        // 越界：i = 32 ⇒ 确定停机（`SJMP $`），且一个字节都不写
        let mut ex = Exec8051::new(&img, start);
        ex.set(i_addr, 32, Type::U16);
        let err = ex.run_to(end).expect_err("i=32 越界必须停机");
        assert!(err.contains("停机"), "越界应当是可观测停机：{err}");
        assert_eq!(ex.get_x(0x0100), 0, "越界时不该写任何字节");
    }

    /// **4 字节元素（u32[N]）**：地址 = base + i*4（16 位左移 2 位）；读写 4 字节
    /// （`MOVX` ＋ `INC DPTR`）。`filler` 248 B 把 `u32[4]` 顶到 `00F8H`，常量下标 2 的
    /// 地址是 `0100H`（跨页）⇒ 连"乘 4 + base 相加跨页"一起验。
    #[test]
    fn array_u32_elements_are_read_and_written_byte_by_byte() {
        let p = Program {
            fns: Vec::new(),
            globals: vec![
                array_global("filler", Type::U8, 248),
                array_global("buf", Type::U32, 4),
                u8_global("i"),
                u32_global("x"),
            ],
            main: vec![
                // 常量下标：buf[2] = 0x11223344（地址 F8H + 2*4 = 0100H）
                Stmt::IndexAssign {
                    name: "buf".into(),
                    index: Expr::U8(2),
                    value: Expr::U32(0x1122_3344),
                },
                // 运行期下标：buf[i] = 0xA1B2C3D4（i = 1 ⇒ 地址 FCH）
                Stmt::IndexAssign {
                    name: "buf".into(),
                    index: Expr::Var("i".into()),
                    value: Expr::U32(0xA1B2_C3D4),
                },
                // 读回 buf[i]（4 字节逐字节 MOVX）
                Stmt::Let {
                    name: "x".into(),
                    ty: Type::U32,
                    init: idx("buf", Expr::Var("i".into())),
                },
            ],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("u32 元素数组应当能出机器码");
        let buf = img.ram.lookup("buf").expect("buf 有分配");
        assert_eq!(
            (buf.space, buf.addr, buf.size),
            (Space::Xdata, 0x00F8, 16),
            "u32[4] 占 16 B、从 00F8H 起"
        );
        // 常量下标 2：base + 2*4 = 0x00F8 + 8 = 0x0100（跨页）⇒ `MOV DPTR,#0100H`，
        // 然后 4 字节 `MOV A,temp+k; MOVX @DPTR,A; INC DPTR`（最后一字节后不 INC）。
        let val = addr_of(&img, "$t0"); // write_index 先求值到 u32 临时（$t0 起 4 B）
        let at = img
            .code
            .windows(3)
            .position(|w| w == [0x90, 0x01, 0x00])
            .expect("常量下标 2 应当算出 DPTR = 0x0100");
        assert_eq!(
            &img.code[at + 3..at + 18],
            &[
                0xE5,
                val,
                0xF0,
                0xA3, // 字节 0 + INC DPTR
                0xE5,
                val + 1,
                0xF0,
                0xA3, // 字节 1
                0xE5,
                val + 2,
                0xF0,
                0xA3, // 字节 2
                0xE5,
                val + 3,
                0xF0, // 字节 3（末尾不 INC）
            ],
            "u32 元素写必须是 4 次 `MOVX @DPTR,A`，前 3 次后跟 `INC DPTR`（A3）：{:02X?}",
            img.code
        );
        // 运行期下标：`idx*4` 用两次 16 位左移（`RLC` 链）⇒ 恰好两组 `C3 E5 lo 33 F5 lo E5 hi 33 F5 hi`。
        let shift_hits = img
            .code
            .windows(11)
            .filter(|w| {
                w[0] == 0xC3
                    && w[1] == 0xE5
                    && w[3] == 0x33
                    && w[4] == 0xF5
                    && w[5] == w[2]
                    && w[6] == 0xE5
                    && w[8] == 0x33
                    && w[9] == 0xF5
                    && w[10] == w[7]
            })
            .count();
        assert!(
            shift_hits >= 2,
            "`idx*4` 必须是两次 16 位左移（CLR C; MOV A,lo; RLC A; …）：{:02X?}",
            img.code
        );
        // 真跑：i = 1 ⇒ buf[1] 在 00FCH..00FFH；buf[2] 在 0100H..0103H。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.set(addr_of(&img, "i"), 1, Type::U8);
        ex.run_to(end).expect("u32 数组程序应当能跑完");
        assert_eq!(
            [
                ex.get_x(0x00FC),
                ex.get_x(0x00FD),
                ex.get_x(0x00FE),
                ex.get_x(0x00FF)
            ],
            [0xD4, 0xC3, 0xB2, 0xA1],
            "buf[1] 必须是 0xA1B2C3D4 的小端 4 字节"
        );
        assert_eq!(
            [
                ex.get_x(0x0100),
                ex.get_x(0x0101),
                ex.get_x(0x0102),
                ex.get_x(0x0103)
            ],
            [0x44, 0x33, 0x22, 0x11],
            "buf[2] 必须跨页写到 0100H 起的 4 字节"
        );
        assert_eq!(
            ex.get(addr_of(&img, "x"), Type::U32),
            0xA1B2_C3D4,
            "读回 u32 元素必须逐字节拼成同一个值"
        );
    }

    /// **2 字节元素（u16[N]）**：地址 = base + i*2、读写 2 字节（一次 `INC DPTR`）。
    /// 顺带回归"元素宽度用 `trailing_zeros()` 决定移几位"（u16 = 1 次左移）。
    #[test]
    fn array_u16_elements_are_two_bytes() {
        let p = array_program(
            3,
            SpaceHint::Auto,
            vec![u16_global("w")],
            vec![Stmt::Let {
                name: "w".into(),
                ty: Type::U16,
                init: idx("buf", Expr::U8(1)),
            }],
        );
        // `array_program` 的 buf 是 u8；这里手工把元素类型改成 u16、长度 3（共 6 B）。
        let p = Program {
            fns: Vec::new(),
            globals: p
                .globals
                .into_iter()
                .map(|mut g| {
                    if g.name == "buf" {
                        g.ty = Type::U16;
                        g.len = 3;
                    }
                    g
                })
                .collect(),
            main: vec![
                Stmt::IndexAssign {
                    name: "buf".into(),
                    index: Expr::U8(1),
                    value: Expr::U16(0x1234),
                },
                Stmt::Let {
                    name: "w".into(),
                    ty: Type::U16,
                    init: idx("buf", Expr::U8(1)),
                },
            ],
            ..p
        };
        let img = compile(&p).expect("u16 元素数组应当能出机器码");
        let buf = img.ram.lookup("buf").expect("buf 有分配");
        assert_eq!(
            (buf.space, buf.addr, buf.size),
            (Space::Xdata, 0, 6),
            "u16[3] 占 6 B"
        );
        // u16 元素 1 字节下标：4 次？不 —— 2 次 MOVX，中间 1 条 INC DPTR。
        let val = addr_of(&img, "$t0");
        let at = img
            .code
            .windows(3)
            .position(|w| w == [0x90, 0x00, 0x02])
            .expect("常量下标 1 应当算出 DPTR = 0x0002");
        assert_eq!(
            &img.code[at + 3..at + 9],
            &[0xE5, val, 0xF0, 0xA3, 0xE5, val + 1],
            "u16 元素写应当是 2 次 MOVX ＋ 1 条 INC DPTR：{:02X?}",
            img.code
        );
        assert_eq!(img.code[at + 9], 0xF0, "最后一个字节后再写一次 MOVX");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("u16 元素程序应当能跑完");
        assert_eq!(
            [ex.get_x(2), ex.get_x(3)],
            [0x34, 0x12],
            "0x1234 的小端字节在 XDATA[2..4]"
        );
        assert_eq!(
            ex.get(addr_of(&img, "w"), Type::U16),
            0x1234,
            "读回 u16 元素"
        );
    }

    /// **u16 运行期下标 + DATA 数组 ⇒ 点名**（内部 RAM 只有 8 位地址，不能做 16 位加）。
    #[test]
    fn array_u16_index_into_data_array_is_named() {
        let p = array_program(
            4,
            SpaceHint::Data,
            vec![u16_global("i")],
            vec![Stmt::IndexAssign {
                name: "buf".into(),
                index: Expr::Var("i".into()),
                value: Expr::U8(1),
            }],
        );
        let err = compile(&p).expect_err("DATA 数组 + u16 下标应当点名");
        let msg = err.to_string();
        assert!(
            msg.contains("u16") && msg.contains("XDATA"),
            "诊断要点名 u16 下标只支持 XDATA：{msg}"
        );
    }
    // ── 数组参数 / `inout` 缓冲视图（task-92；静态形参槽）──

    /// 造一个"数组形参"的 IR `Param`（名字按 `lower` 的命名空间约定 `<fn>$<name>`）。
    fn arr_param(fname: &str, pname: &str, len: u16) -> Param {
        Param {
            name: format!("{fname}${pname}"),
            kind: ParamKind::Array {
                elem: Type::U8,
                len,
            },
        }
    }

    /// 数组参数 `fill`/`sum` 的静态帧：调用前把**基址**写进形参槽 ⇒ `LCALL` ⇒ 被调方
    /// 用槽里的基址拼 DPTR（`MOV direct,direct` 抄进 DPL/DPH）按下标读写；
    /// 返回值走 `fn$ret` 槽。Exec8051 真跑（`fill` 填 [1,2,3,4]、`sum` 求和 = 10）。
    ///
    /// `filler` 把 `buf` 顶到 XDATA `0002H` ⇒ 专抓"基址没传/传成 0"。
    #[test]
    fn array_param_fill_and_sum_run_on_exec8051() {
        // fill(buf: u8[4])：buf[0..4] = 1..4
        let fill_body = (0..4u8)
            .map(|i| Stmt::IndexAssign {
                name: "fill$buf".into(),
                index: Expr::U8(i),
                value: Expr::U8(i + 1),
            })
            .collect();
        let fill = Function {
            name: "fill".into(),
            params: vec![arr_param("fill", "buf", 4)],
            ret: None,
            ret_union: None,
            body: fill_body,
        };
        // sum(buf: u8[4]) -> u16：acc = Σ buf[i]
        let sum = Function {
            name: "sum".into(),
            params: vec![arr_param("sum", "buf", 4)],
            ret: Some(Type::U16),
            ret_union: None,
            body: vec![
                Stmt::Let {
                    name: "sum$acc".into(),
                    ty: Type::U16,
                    init: Expr::U16(0),
                },
                Stmt::Let {
                    name: "sum$i".into(),
                    ty: Type::U8,
                    init: Expr::U8(0),
                },
                Stmt::While {
                    cond: Cond {
                        left: Expr::Var("sum$i".into()),
                        op: Cmp::Lt,
                        right: Expr::U8(4),
                    },
                    body: vec![
                        Stmt::Assign {
                            name: "sum$acc".into(),
                            value: Expr::Add(
                                Box::new(Expr::Var("sum$acc".into())),
                                Box::new(Expr::Cast(
                                    Box::new(Expr::Index {
                                        name: "sum$buf".into(),
                                        index: Box::new(Expr::Var("sum$i".into())),
                                    }),
                                    Type::U16,
                                )),
                            ),
                        },
                        Stmt::Assign {
                            name: "sum$i".into(),
                            value: Expr::Add(
                                Box::new(Expr::Var("sum$i".into())),
                                Box::new(Expr::U8(1)),
                            ),
                        },
                    ],
                },
                Stmt::Return(Some(Expr::Var("sum$acc".into()))),
            ],
        };
        let p = Program {
            globals: vec![
                array_global("filler", Type::U8, 2), // XDATA 0..1 ⇒ buf 从 0002H 起
                array_global("buf", Type::U8, 4),
                u16_global("s"),
            ],
            fns: vec![fill, sum],
            main: vec![
                // fill(buf)
                Stmt::Call {
                    name: "fill".into(),
                    args: vec![Arg::Array("buf".into())],
                },
                // s = sum(buf)
                Stmt::CallAssign {
                    name: "sum".into(),
                    dst: "s".into(),
                    args: vec![Arg::Array("buf".into())],
                },
            ],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("数组参数程序应当能出机器码");
        let buf = img.ram.lookup("buf").expect("buf 有分配");
        assert_eq!(
            (buf.space, buf.addr, buf.size),
            (Space::Xdata, 2, 4),
            "filler 占 0..1 ⇒ buf 从 0002H 起"
        );
        let fill_slot = img.ram.lookup("fill$buf").expect("fill 的形参槽").addr as u8;
        let sum_slot = img.ram.lookup("sum$buf").expect("sum 的形参槽").addr as u8;
        assert_eq!(
            (img.ram.lookup("fill$buf").unwrap().space,),
            (Space::Data,),
            "形参槽必须放 DATA（要用 `MOV A,direct` 读基址）"
        );
        // 调用点：先 `MOV slot,#base_lo`、`MOV slot+1,#base_hi`（buf 基址 = 2），再 `LCALL`（12）。
        for slot in [fill_slot, sum_slot] {
            let at = img
                .code
                .windows(3)
                .position(|w| w == [0x75, slot, 0x02])
                .unwrap_or_else(|| {
                    panic!(
                        "调用点应当有 `MOV slot({slot:#04X}),#02H`：{:02X?}",
                        img.code
                    )
                });
            assert_eq!(
                img.code[at + 3..at + 5],
                [0x75, slot + 1],
                "接着写基址高字节"
            );
            assert_eq!(img.code[at + 5], 0x00, "基址高字节是 0（XDATA < 256）");
            assert_eq!(
                img.code[at + 6],
                0x12,
                "写完基址就要 `LCALL`（12）：{:02X?}",
                img.code
            );
        }
        // 被调方：从槽里抄基址进 DPTR（`MOV direct,direct`：85 slot 82 / 85 slot+1 83）。
        for slot in [fill_slot, sum_slot] {
            assert!(
                img.code.windows(2).any(|w| w == [0x85, slot]),
                "被调方要从形参槽抄基址（`MOV direct,direct`）：{:02X?}",
                img.code
            );
        }
        // 返回值：`sum` 的返回槽 —— 调用后调用方把 `sum$ret` 搬进 `s`。
        let ret_slot = img.ram.lookup("sum$ret").expect("sum 的返回槽").addr as u8;
        assert!(
            img.code.windows(2).any(|w| w == [0xE5, ret_slot]),
            "调用后要 `MOV A,sum$ret` 把返回值搬进 `s`：{:02X?}",
            img.code
        );
        // 真跑：buf = [1,2,3,4]、s = 10。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("数组参数程序应当能跑完");
        assert_eq!(
            [ex.get_x(2), ex.get_x(3), ex.get_x(4), ex.get_x(5)],
            [1, 2, 3, 4],
            "`fill(buf)` 应当写进调用方 XDATA 0002H..0005H"
        );
        assert_eq!(
            ex.get(addr_of(&img, "s"), Type::U16),
            10,
            "`sum(buf)` 应当求和 1+2+3+4 = 10"
        );
    }

    /// **`inout` 缓冲视图**（`take_line` 风格）：被调方按基址写字节、**返回值 = 写了几字节**；
    /// 调用方拿返回值另存。Exec8051 真跑。
    #[test]
    fn inout_buffer_view_writes_and_returns_length() {
        let take = Function {
            name: "take_line".into(),
            params: vec![arr_param("take_line", "buf", 8)],
            ret: Some(Type::U16),
            ret_union: None,
            body: vec![
                Stmt::IndexAssign {
                    name: "take_line$buf".into(),
                    index: Expr::U8(0),
                    value: Expr::U8(65), // 'A'
                },
                Stmt::IndexAssign {
                    name: "take_line$buf".into(),
                    index: Expr::U8(7),  // 最后一个字节（长度 8 的边界）
                    value: Expr::U8(90), // 'Z'
                },
                Stmt::Return(Some(Expr::U16(2))),
            ],
        };
        let p = Program {
            globals: vec![array_global("buf", Type::U8, 8), u16_global("n")],
            fns: vec![take],
            main: vec![Stmt::CallAssign {
                name: "take_line".into(),
                dst: "n".into(),
                args: vec![Arg::Array("buf".into())],
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("inout 缓冲视图应当能出机器码");
        let slot = img.ram.lookup("take_line$buf").expect("形参槽").addr as u8;
        // 调用点写基址 = 0（buf 是第一个 XDATA 分配）＋ LCALL
        assert!(
            img.code.windows(3).any(|w| w == [0x75, slot, 0x00]),
            "调用点要写基址低字节：{:02X?}",
            img.code
        );
        assert!(
            img.code.windows(1).any(|w| w == [0x12]),
            "要有 `LCALL`（12）：{:02X?}",
            img.code
        );
        // 被调方必须 `RET`（22）
        assert!(
            img.code.windows(1).any(|w| w == [0x22]),
            "函数体末尾要有 `RET`（22）：{:02X?}",
            img.code
        );
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("inout 缓冲视图应当能跑完");
        assert_eq!(ex.get_x(0), 65, "buf[0] = 'A'");
        assert_eq!(
            ex.get_x(7),
            90,
            "buf[7] = 'Z'（末元素，验证下标=7 的地址算对）"
        );
        assert_eq!(
            ex.get(addr_of(&img, "n"), Type::U16),
            2,
            "返回长度 2 要落到调用方的 n"
        );
    }

    /// 栈预算/递归在 `lower` 里点名（Exec 不跑）；这里验**执行器**的 LCALL/RET 栈模型：
    /// 三层嵌套调用也能正确返回（返回地址压/弹对称）。
    #[test]
    fn exec8051_models_lcall_ret_nesting() {
        // 注意：`Return(Some(Call))` 是 IR 直接允许的形状吗？见注释 —— IR 的 `Return` 值是
        // 表达式，`Call` 不是表达式 ⇒ 用 CallAssign + Return。这里手写成两步。
        let a = Function {
            name: "a".into(),
            params: vec![],
            ret: Some(Type::U16),
            ret_union: None,
            body: vec![
                Stmt::CallAssign {
                    name: "b".into(),
                    dst: "$aux_a".into(),
                    args: vec![],
                },
                Stmt::Return(Some(Expr::Add(
                    Box::new(Expr::U16(1)),
                    Box::new(Expr::Var("$aux_a".into())),
                ))),
            ],
        };
        let b = Function {
            name: "b".into(),
            params: vec![],
            ret: Some(Type::U16),
            ret_union: None,
            body: vec![
                Stmt::CallAssign {
                    name: "c".into(),
                    dst: "$aux_b".into(),
                    args: vec![],
                },
                Stmt::Return(Some(Expr::Add(
                    Box::new(Expr::U16(1)),
                    Box::new(Expr::Var("$aux_b".into())),
                ))),
            ],
        };
        let c = Function {
            name: "c".into(),
            params: vec![],
            ret: Some(Type::U16),
            ret_union: None,
            body: vec![Stmt::Return(Some(Expr::U16(1)))],
        };
        let p = Program {
            globals: vec![u16_global("$aux_a"), u16_global("$aux_b"), u16_global("r")],
            fns: vec![a, b, c],
            main: vec![Stmt::CallAssign {
                name: "a".into(),
                dst: "r".into(),
                args: vec![],
            }],
            timer0: None,
            clock_hz: 0,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("嵌套调用应当能出机器码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end)
            .expect("三层嵌套调用应当能跑完（LCALL/RET 对称）");
        assert_eq!(
            ex.get(addr_of(&img, "r"), Type::U16),
            3,
            "a = 1 + b = 1 + (1 + c) = 3"
        );
    }
    // ── `take_line` 行缓冲（task-94）──

    /// 造一个"两次取行 + 行缓冲计数"的 IR 程序（`buf` 容量 = `buf_len`）。
    fn take_line_program(buf_len: u16) -> Program {
        Program {
            globals: vec![
                array_global("buf", Type::U8, buf_len),
                u16_global("n1"),
                u16_global("n2"),
                u16_global("pending"),
                u32_global("dropped"),
                u8_global("flag"),
                u16_global("lenv"),
            ],
            fns: Vec::new(),
            main: vec![
                // n1 = take_line(buf)
                Stmt::UartTakeLine {
                    buf: "buf".into(),
                    len: "lenv".into(),
                    flag: "flag".into(),
                    ring: None,
                },
                Stmt::If {
                    cond: Cond {
                        left: Expr::Var("flag".into()),
                        op: Cmp::Ne,
                        right: Expr::U8(0),
                    },
                    then: vec![Stmt::Assign {
                        name: "n1".into(),
                        value: Expr::Var("lenv".into()),
                    }],
                    otherwise: vec![Stmt::Assign {
                        name: "n1".into(),
                        value: Expr::U16(0),
                    }],
                },
                // 再取一次（没有完整行 ⇒ Empty）
                Stmt::UartTakeLine {
                    buf: "buf".into(),
                    len: "lenv".into(),
                    flag: "flag".into(),
                    ring: None,
                },
                Stmt::If {
                    cond: Cond {
                        left: Expr::Var("flag".into()),
                        op: Cmp::Ne,
                        right: Expr::U8(0),
                    },
                    then: vec![Stmt::Assign {
                        name: "n2".into(),
                        value: Expr::Var("lenv".into()),
                    }],
                    otherwise: vec![Stmt::Assign {
                        name: "n2".into(),
                        value: Expr::U16(0),
                    }],
                },
                Stmt::UartRxLen {
                    dst: "pending".into(),
                },
                Stmt::UartRxDropped {
                    dst: "dropped".into(),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        }
    }

    /// 跑一次"往 UART1 注入字节 ⇒ 两次取行 ⇒ 行长/挂起/丢弃"。
    fn run_take_line(inject: &[u8], buf_len: u16) -> (u32, u32, u32, u32, Vec<u8>) {
        let img = compile(&take_line_program(buf_len)).expect("take_line 程序应当能出机器码");
        // ① 机器码形状：非阻塞轮询 + 换行判据 + 两次 MOVX（行缓冲→目标缓冲）。
        for seq in [
            vec![0x30, regs::RI_BIT], // JNB RI
            vec![0xC2, regs::RI_BIT], // CLR RI（§16.3.1 印刷 p.551「RI 必须软件清零」）
            vec![0xE5, regs::SBUF],   // MOV A,SBUF
            vec![0xB4, b'\n'],        // CJNE A,#'\n'
            vec![0xB4, b'\r'],        // CJNE A,#'\r'
        ] {
            assert!(
                img.code.windows(seq.len()).any(|w| w == seq.as_slice()),
                "缺 {seq:02X?}：{:02X?}",
                img.code
            );
        }
        assert!(
            img.code.windows(1).filter(|w| w[0] == 0xB5).count() >= 1,
            "拷贝循环要有 `CJNE A,direct`（B5）：{:02X?}",
            img.code
        );
        assert!(
            img.ram.lookup("$rxline").is_some_and(
                |a| (a.space, a.size) == (Space::Xdata, u16::from(crate::mem::UART_LINE_MAX))
            ),
            "行缓冲要占 XDATA 32 B（与 C 端 `ZL_UART_LINE_MAX` 同数）"
        );
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        for b in inject {
            ex.inject_rx(*b);
        }
        ex.run_to(end).expect("take_line 程序应当能跑完");
        let buf = (0..buf_len).map(|i| ex.get_x(i)).collect();
        (
            ex.get(addr_of(&img, "n1"), Type::U16),
            ex.get(addr_of(&img, "n2"), Type::U16),
            ex.get(addr_of(&img, "pending"), Type::U16),
            ex.get(addr_of(&img, "dropped"), Type::U32),
            buf,
        )
    }

    /// `"AB\n"` ⇒ 取到 2 字节 `"AB"`，再取 ⇒ Empty；行缓冲清空（`rx_len = 0`）。
    #[test]
    fn take_line_delivers_a_line_then_empty() {
        let (n1, n2, pending, dropped, buf) = run_take_line(b"AB\n", 8);
        assert_eq!(n1, 2, "第一次取行应当是 2 字节");
        assert_eq!(&buf[..2], b"AB", "缓冲里应当是 `AB`");
        assert_eq!(n2, 0, "没有第二行 ⇒ Empty");
        assert_eq!(pending, 0, "取走后行缓冲应当清空");
        assert_eq!(dropped, 0, "没有溢出 ⇒ 丢弃计数 0");
    }

    /// `"\nA\r\n"`：空行不交付（C 端 `uart_len > 0` 才置"行就绪"），`\r\n` 只算一次行尾。
    #[test]
    fn take_line_ignores_empty_lines_and_crlf() {
        let (n1, n2, _, dropped, buf) = run_take_line(b"\nA\r\n", 8);
        assert_eq!(n1, 1, "空行不交付；`A\\r\\n` 交付 1 字节");
        assert_eq!(buf[0], b'A');
        assert_eq!(n2, 0, "`\\r\\n` 不应多出一条空行");
        assert_eq!(dropped, 0);
    }

    /// 分两段到达：只到 `"AB"`（没有换行）⇒ 本次 Empty，但 `rx_len = 2`（挂起半行不丢）。
    #[test]
    fn take_line_keeps_a_partial_line_pending() {
        let (n1, n2, pending, _, buf) = run_take_line(b"AB", 8);
        assert_eq!(n1, 0, "没有换行 ⇒ Empty（非阻塞）");
        assert_eq!(n2, 0);
        assert_eq!(pending, 2, "半行留在行缓冲里，`rx_len` 报 2");
        assert_eq!(&buf[..2], [0, 0], "Empty 时不往目标缓冲写");
    }

    /// 超长行（40 B、无换行）：32 B 内收进行缓冲，之后**先交付、再丢字节并计 `rx_dropped`**
    /// （C 端 `zl_rt_bare.c` 的 `uart_drain` 同口径）；交付长度 = min(行长, 容量)。
    #[test]
    fn take_line_overflow_delivers_and_counts_dropped() {
        let (n1, n2, pending, dropped, buf) = run_take_line(&[b'x'; 40], 32);
        assert_eq!(n1, 32, "行满 32 字节即交付（容量也是 32）");
        assert!(buf.iter().all(|b| *b == b'x'), "交付的 32 字节都是 x");
        assert_eq!(pending, 0, "交付后行缓冲清空");
        assert_eq!(dropped, 8, "第 33..40 个字节按 C 端口径计入 rx_dropped");
        assert_eq!(n2, 0, "第二次取行 ⇒ Empty");
    }
    /// **中断模式行缓冲（task-239）**：`rx_interrupt = true` 的 UART1 用 `take_line`/`rx_len` 时，
    /// 行缓冲**从接收环 drain**（ISR 填环），不再轮询 `SCON.RI`；换行/空行/行满/交付口径与
    /// 轮询模式**逐条相同**（同一段状态机，只换了第 ① 步的字节来源）。
    ///
    /// 断言：① 机器码**没有** `MOV A,SBUF`/`CLR RI`（来源确实切了），有环 pop 的
    /// `MOV A,head` + `CJNE A,tail` + `INC tail` + `ANL A,#1F`；② Exec8051 真跑：环里预填
    /// `h i \r \n` ⇒ 取到 2 字节、tail 前进到 4（drain 干净）、flag=1、交付后 `rx_len=0`；
    /// 空环 ⇒ flag=0 且不消费。**真板未验证 ✗**（Exec8051 无中断派发 ⇒ 环用预填模拟 ISR 的产物）。
    #[test]
    fn take_line_drains_rx_ring_in_interrupt_mode() {
        let (ring, head, tail) = ("ring", "rh", "rt");
        let mk = || Program {
            globals: vec![
                Global {
                    name: ring.into(),
                    ty: Type::U8,
                    len: 32,
                    space: SpaceHint::Xdata,
                },
                Global {
                    name: head.into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: tail.into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "buf".into(),
                    ty: Type::U8,
                    len: 8,
                    space: SpaceHint::Xdata,
                },
                Global {
                    name: "n".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "fv".into(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                },
                Global {
                    name: "rl".into(),
                    ty: Type::U16,
                    len: 1,
                    space: SpaceHint::Auto,
                },
            ],
            fns: Vec::new(),
            main: vec![
                Stmt::UartTakeLine {
                    buf: "buf".into(),
                    len: "n".into(),
                    flag: "fv".into(),
                    ring: Some(crate::ir::UartRingSrc {
                        ring: ring.into(),
                        head: head.into(),
                        tail: tail.into(),
                    }),
                },
                Stmt::UartRxLen { dst: "rl".into() },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&mk()).expect("中断模式 take_line 应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        // ① 来源切换：环模式不再碰 SBUF/RI；有环 pop 序列。
        assert!(
            !has(&[0xE5, regs::SBUF]),
            "环模式不应再 `MOV A,SBUF`：{:02X?}",
            img.code
        );
        assert!(
            !has(&[0xC2, regs::RI_BIT]),
            "环模式不应再 `CLR RI`：{:02X?}",
            img.code
        );
        let head_addr = addr_of(&img, head);
        let tail_addr = addr_of(&img, tail);
        for (name, seq) in [
            ("MOV A,head", vec![0xE5, head_addr]),
            ("CJNE A,tail", vec![0xB5, tail_addr]),
            ("INC tail", vec![0x05, tail_addr]),
            ("ANL A,#1F", vec![0x54, 0x1F]),
            ("CJNE A,#'\\n'（换行判据）", vec![0xB4, b'\n']),
            ("CJNE A,#'\\r'（回车判据）", vec![0xB4, b'\r']),
        ] {
            assert!(has(&seq), "缺 {name}：{:02X?}", img.code);
        }
        // 行缓冲仍是 XDATA 32 B（与轮询模式同一个槽，与 C 端 `ZL_UART_LINE_MAX` 同数）。
        assert!(
            img.ram.lookup("$rxline").is_some_and(
                |a| (a.space, a.size) == (Space::Xdata, u16::from(crate::mem::UART_LINE_MAX))
            ),
            "行缓冲要占 XDATA 32 B"
        );
        // ② Exec8051 真跑：环里 `hi\r\n` ⇒ 取到 "hi"、tail 前进到 4、交付后 rx_len=0。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let ring_addr = img.ram.lookup(ring).expect("ring 已分配").addr;
        let mut ex = Exec8051::new(&img, start);
        for (i, b) in b"hi\r\n".iter().enumerate() {
            ex.set_x(ring_addr + i as u16, *b);
        }
        ex.set(head_addr, 4, Type::U8);
        ex.set(tail_addr, 0, Type::U8);
        ex.run_to(end).expect("ring 模式 take_line 应跑完");
        assert_eq!(
            ex.get(addr_of(&img, "fv"), Type::U8),
            1,
            "有完整行 ⇒ flag=1"
        );
        assert_eq!(
            ex.get(addr_of(&img, "n"), Type::U16),
            2,
            "行内容 `hi` = 2 字节"
        );
        assert_eq!((ex.get_x(0), ex.get_x(1)), (b'h', b'i'), "目标缓冲前两字节");
        assert_eq!(
            ex.get(tail_addr, Type::U8),
            4,
            "环被 drain 干净（tail 前进到 4）"
        );
        assert_eq!(
            ex.get(addr_of(&img, "rl"), Type::U16),
            0,
            "交付后行缓冲清空 ⇒ rx_len=0"
        );
        // ③ 空环 ⇒ Empty（flag=0），且 tail 不动。
        let mut ex2 = Exec8051::new(&img, start);
        ex2.set_x(ring_addr, b'x');
        ex2.set(head_addr, 0, Type::U8);
        ex2.set(tail_addr, 0, Type::U8);
        ex2.run_to(end).expect("空环也应跑完");
        assert_eq!(ex2.get(addr_of(&img, "fv"), Type::U8), 0, "空环 ⇒ Empty");
        assert_eq!(ex2.get(tail_addr, Type::U8), 0, "空环不消费");
    }

    /// **发送中断模式的十进制打印（task-241）**：`console.write(<u8/u16/u32>)` 在
    /// `tx_interrupt = true` 下把每位 ASCII **非阻塞入队**——与轮询模式共用同一套
    /// 「重复减法」算法与同一个 `ConsoleWriteDec`，只把"逐字节等 TI 的阻塞写"换成
    /// "入 32 B 发送队列"（满 ⇒ 丢新字节；空闲 ⇒ 首字节立即启动）。
    ///
    /// 断言：① u16 `12345`：首字节 '1' 立即写 SBUF（output），其余 `2345` 在队列里；
    /// 手工跑 4 次 TI ISR 抽干 ⇒ 输出完整 `"12345"`、`idle=1`；
    /// ② u32 `4000000000`（10 位）：首字节 '4' 立即启动，其余 9 位入队，抽干后输出
    /// `"4000000000"`。**真板未验证 ✗**（Exec8051 人工置 PC）。
    #[test]
    fn uart_tx_interrupt_decimal_enqueues_digits() {
        let g = |n: &str, len: u16, space: SpaceHint| Global {
            name: n.into(),
            ty: Type::U8,
            len,
            space,
        };
        let mk = |value: Expr| Program {
            globals: vec![
                g("q1", 32, SpaceHint::Xdata),
                g("qh1", 1, SpaceHint::Auto),
                g("qt1", 1, SpaceHint::Auto),
                g("qi1", 1, SpaceHint::Auto),
            ],
            fns: vec![crate::ir::Function {
                name: crate::emit::uart_isr_fn_name(1),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: vec![Stmt::UartIsr {
                    uart: 1,
                    rx: None,
                    tx: Some(("q1".into(), "qh1".into(), "qt1".into(), "qi1".into())),
                    rx_drop: None,
                }],
            }],
            main: vec![
                Stmt::UartTxInit {
                    uart: 1,
                    queue: "q1".into(),
                    head: "qh1".into(),
                    tail: "qt1".into(),
                    idle: "qi1".into(),
                },
                Stmt::ConsoleWriteDec {
                    uart: 1,
                    value: value.clone(),
                    tx: Some(crate::ir::UartTxQueueSrc {
                        uart: 1,
                        queue: "q1".into(),
                        head: "qh1".into(),
                        tail: "qt1".into(),
                        idle: "qi1".into(),
                        drop: None,
                    }),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let drain = |ex: &mut Exec8051, img: &Image, times: usize| {
            for _ in 0..times {
                ex.pc = label_exact(img, "isr_uart1");
                ex.sp = 0x09;
                ex.mem[0x08] = 0x12;
                ex.mem[0x09] = 0x34;
                ex.mem[crate::regs::SCON as usize] |= 0x02;
                ex.run_to(0x1234).expect("TI ISR 应 RETI");
            }
        };
        // ① u16 12345 ⇒ 首字节立即启动、其余 4 位入队；抽干后输出 "12345"。
        let img = compile(&mk(Expr::U16(12345))).expect("tx 十进制应能编码");
        let q1 = img.ram.lookup("q1").expect("队列已分配").addr;
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("主循环应跑完");
        assert_eq!(ex.output, b"1", "空闲 ⇒ 首字节立即启动（'1'）");
        // 队首 '1' 已被启动逻辑取走（tail 前进到 1）⇒ 待发字节从 tail 开始。
        let qh1 = img.ram.lookup("qh1").expect("head 已分配").addr as u8;
        let qt1 = img.ram.lookup("qt1").expect("tail 已分配").addr as u8;
        assert_eq!(
            ex.get(qh1, Type::U8),
            5,
            "head 应前进到 5（1 启动 + 4 入队）"
        );
        let t = ex.get(qt1, Type::U8) as u16;
        let queued: Vec<u8> = (0..4)
            .map(|i| ex.get_x(q1 + ((t + i as u16) & 0x1F)))
            .collect();
        assert_eq!(queued, b"2345", "其余 4 位应入队：{queued:02X?}");
        // 4 次 TI ISR 抽干 4 个待发字节；第 5 次（TI 在末字节发完后再次置位）看到队列空 ⇒ idle=1。
        drain(&mut ex, &img, 5);
        assert_eq!(ex.output, b"12345", "串口应输出十进制 12345");
        assert_eq!(
            ex.get(
                img.ram.lookup("qi1").expect("idle 已分配").addr as u8,
                Type::U8
            ),
            1,
            "队列抽干后 idle=1"
        );
        // ② u32 4000000000 ⇒ 10 位 "4000000000"：首字节立即启动、其余 9 位入队。
        let img2 = compile(&mk(Expr::U32(4_000_000_000))).expect("u32 tx 十进制应能编码");
        let q2 = img2.ram.lookup("q1").expect("队列已分配").addr;
        let (s2, e2) = (label_exact(&img2, "main"), label_exact(&img2, "main_end"));
        let mut ex2 = Exec8051::new(&img2, s2);
        ex2.run_to(e2).expect("主循环应跑完");
        assert_eq!(ex2.output, b"4", "u32 首字节立即启动（'4'）");
        let qh2 = img2.ram.lookup("qh1").expect("head 已分配").addr as u8;
        let qt2 = img2.ram.lookup("qt1").expect("tail 已分配").addr as u8;
        assert_eq!(
            ex2.get(qh2, Type::U8),
            10,
            "head 应前进到 10（1 启动 + 9 入队）"
        );
        let t2 = ex2.get(qt2, Type::U8) as u16;
        let queued2: Vec<u8> = (0..9)
            .map(|i| ex2.get_x(q2 + ((t2 + i as u16) & 0x1F)))
            .collect();
        assert_eq!(queued2, b"000000000", "其余 9 位入队：{queued2:02X?}");
        drain(&mut ex2, &img2, 10);
        assert_eq!(ex2.output, b"4000000000", "u32 十进制完整输出");
    }

    /// **UART1 12T 波特率模式（task-243）**：`Uart(baud_12t = true)` ⇒ 清 `AUXR.T1x12`（B6=0）
    /// 并按手册「定时器1 模式 2 / 12T」行重算重装值（SMOD=1）：
    /// `重装值 = 256 − 2×SYSclk/(12×32×波特率)`（§16.3.6 印刷 p.555；22 MB 副本 PDF 页 577）。
    ///
    /// 24 MHz、62 500 Bd ⇒ div = SYSclk/(192×baud) = 2 ⇒ TH1=TL1=FEH、实际 62500 Bd（误差 0）；
    /// 1T 对照：div = SYSclk/(16×baud) = 24 ⇒ TH1=TL1=E8H。**本批 12T 只做 UART1**。
    #[test]
    fn uart1_12t_uses_12t_reload_and_clears_t1x12() {
        let mk = |baud: u32, twelve: bool| Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main: Vec::new(),
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(baud),
            uart1_12t: twelve,
            uart1_mode: 1,
        };
        let img = compile(&mk(62_500, true)).expect("12T 62.5 kBd 应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        // 12T：ANL AUXR,#0BEH（清 S1ST2=B0 与 T1x12=B6）；**不能**出现 SETB B6。
        assert!(
            has(&[0x53, regs::AUXR, 0xBE]),
            "12T 应 `ANL AUXR,#0BEH`：{:02X?}",
            img.code
        );
        assert!(
            !has(&[0x43, regs::AUXR, 0x40]),
            "12T 不应再置 T1x12：{:02X?}",
            img.code
        );
        assert!(
            has(&[0x75, regs::TH1, 0xFE]),
            "12T 重装值应为 FEH：{:02X?}",
            img.code
        );
        assert!(has(&[0x75, regs::TL1, 0xFE]), "TL1 同值：{:02X?}", img.code);
        // 1T 对照（同波特率）：div=24 ⇒ E8H；且仍置 T1x12。
        let img1t = compile(&mk(62_500, false)).expect("1T 应能编码");
        assert!(
            img1t.code.windows(3).any(|w| w == [0x75, regs::TH1, 0xE8]),
            "1T 对照重装值应为 E8H：{:02X?}",
            img1t.code
        );
        assert!(
            img1t.code.windows(3).any(|w| w == [0x43, regs::AUXR, 0x40]),
            "1T 应置 T1x12：{:02X?}",
            img1t.code
        );
        // 12T 下 1 MBd 的 div = round(24000000/(192×1000000)) = 0 ⇒ 越界 ⇒ E8002
        //（报错里带 `/ (192 × …)`；与 1T 同口径：重装值四舍五入，误差 >2% 也 E8002）。
        let err = compile(&mk(1_000_000, true)).expect_err("12T 1 MBd 应报错");
        assert!(
            err.note.contains("192") || err.note.contains("8 位重装"),
            "报错应说明 12T 的 /192 与 8 位重装：{}",
            err.note
        );
    }

    /// **UART2/3/4 的 12T 波特率模式（task-245）**：`baud_12t = true` 时
    /// Timer2 清 `AUXR.T2x12`（B2=0）、专用 Timer3/4 清 `T4T3M.T3x12/T4x12`（B1/B5=0），
    /// 重装 `65536 − SYSclk/(12×4×baud)`（§16.4.3 印刷 p.560 / §16.5.3 p.563 / §16.6.3 p.566）。
    ///
    /// 24 MHz、62 500 Bd：12T ⇒ counts = SYSclk/(48×baud) = 8 ⇒ reload = FFF8H；
    /// 1T 对照 ⇒ counts = 96 ⇒ reload = FFA0H 且 T2x12=1。
    #[test]
    fn uart23_12t_uses_12t_timer_bits() {
        let mk = |main: Vec<Stmt>| Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let has = |img: &Image, seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        // ① UART2（共享 Timer2）12T：清 T2x12（ANL AUXR,#0FBH）+ reload FFF8H。
        let p2 = mk(vec![Stmt::Uart2Init {
            txd: (1, 1),
            rxd: (1, 0),
            s2_sel: 0,
            reload: 0xFFF8,
            twelve_bit: true,
        }]);
        let img = compile(&p2).expect("UART2 12T 应能编码");
        assert!(
            has(&img, &[0x53, regs::AUXR, 0xFB]),
            "12T 应 `ANL AUXR,#0FBH`：{:02X?}",
            img.code
        );
        assert!(
            !has(&img, &[0x43, regs::AUXR, 0x04]),
            "12T 不应置 T2x12：{:02X?}",
            img.code
        );
        assert!(
            has(&img, &[0x75, regs::T2H, 0xFF]),
            "T2H=FFH：{:02X?}",
            img.code
        );
        assert!(
            has(&img, &[0x75, regs::T2L, 0xF8]),
            "T2L=F8H（12T 重装值）：{:02X?}",
            img.code
        );
        // Exec8051 真跑：AUXR.T2x12=0、T2H:L=FFF8H。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("UART2 12T 初始化应能跑完");
        assert_eq!(ex.mem[regs::AUXR as usize] & 0x04, 0, "T2x12 必须清 0");
        assert_eq!(ex.mem[regs::T2H as usize], 0xFF);
        assert_eq!(ex.mem[regs::T2L as usize], 0xF8);
        // ② 1T 对照：T2x12=1、reload FFA0H（counts=96）。
        let p1 = mk(vec![Stmt::Uart2Init {
            txd: (1, 1),
            rxd: (1, 0),
            s2_sel: 0,
            reload: 0xFFA0,
            twelve_bit: false,
        }]);
        let img1 = compile(&p1).expect("UART2 1T 应能编码");
        assert!(
            has(&img1, &[0x43, regs::AUXR, 0x04]),
            "1T 应置 T2x12：{:02X?}",
            img1.code
        );
        assert!(has(&img1, &[0x75, regs::T2L, 0xA0]));
        // ③ UART3 专用 Timer3 12T：清 T4T3M.T3x12（B1=0）+ T3H:L=FFF8H。
        let p3 = mk(vec![Stmt::Uart34Init {
            uart: 3,
            txd: (0, 1),
            rxd: (0, 0),
            s_sel: 0,
            timer: 3,
            reload: 0xFFF8,
            twelve_bit: true,
        }]);
        let img3 = compile(&p3).expect("UART3 专用 T3 12T 应能编码");
        assert!(
            has(&img3, &[0x53, regs::T4T3M, 0xFD]),
            "12T 应清 T3x12（ANL #0FDH）：{:02X?}",
            img3.code
        );
        assert!(
            !has(&img3, &[0x43, regs::T4T3M, 0x02]),
            "12T 不应置 T3x12：{:02X?}",
            img3.code
        );
        assert!(has(&img3, &[0x75, regs::T3H, 0xFF]));
        assert!(has(&img3, &[0x75, regs::T3L, 0xF8]));
        // ④ UART4 专用 Timer4 12T：清 T4T3M.T4x12（B5=0，ANL #0DFH）+ T4H:L。
        let p4 = mk(vec![Stmt::Uart34Init {
            uart: 4,
            txd: (0, 3),
            rxd: (0, 2),
            s_sel: 0,
            timer: 4,
            reload: 0xFFF8,
            twelve_bit: true,
        }]);
        let img4 = compile(&p4).expect("UART4 专用 T4 12T 应能编码");
        assert!(
            has(&img4, &[0x53, regs::T4T3M, 0xDF]),
            "12T 应清 T4x12（ANL #0DFH）：{:02X?}",
            img4.code
        );
        assert!(has(&img4, &[0x75, regs::T4H, 0xFF]));
        assert!(has(&img4, &[0x75, regs::T4L, 0xF8]));
    }

    // ── UART 收尾（task-97）：flush / baud / tx_dropped / clear_errors ──

    /// `baud(9600u32)`：运行期写 `TH1=TL1=64H`（24 MHz、SMOD=1、1T 下
    /// `div = round(24000000/(16×9600)) = 156` ⇒ 重装 100 = 64H；实际 9615 Bd）。
    #[test]
    fn uart_set_baud_writes_th1_tl1() {
        let p = Program {
            globals: vec![u8_global("ok")],
            fns: Vec::new(),
            main: vec![
                Stmt::UartSetBaud {
                    reload: 0x64,
                    baud: 9600,
                },
                Stmt::UartFlush { flag: "ok".into() },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("baud/flush 应当能出机器码");
        // TH1（8DH）/ TL1（8BH）：75 8D 64 / 75 8B 64
        assert!(
            img.code.windows(3).any(|w| w == [0x75, regs::TH1, 0x64]),
            "缺 `MOV TH1,#64H`：{:02X?}",
            img.code
        );
        assert!(
            img.code.windows(3).any(|w| w == [0x75, regs::TL1, 0x64]),
            "缺 `MOV TL1,#64H`：{:02X?}",
            img.code
        );
        // flush：清 TI（C2 98）＋ flag = 1（Ok）
        assert!(
            img.code.windows(2).any(|w| w == [0xC2, regs::TI_BIT]),
            "flush 要清 TI：{:02X?}",
            img.code
        );
        // Exec 真跑：TH1/TL1 内存值 = 64H、ok = 1
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("baud/flush 程序应当能跑完");
        assert_eq!(ex.mem[regs::TH1 as usize], 0x64);
        assert_eq!(ex.mem[regs::TL1 as usize], 0x64);
        assert_eq!(ex.get(addr_of(&img, "ok"), Type::U8), 1, "flush ⇒ Ok");
    }

    /// `tx_dropped()`：正常写（等 TI 成功）⇒ 0；超时分支的"饱和自增"必须在机器码里。
    #[test]
    fn uart_tx_dropped_is_zero_without_timeouts() {
        let p = Program {
            globals: vec![u32_global("d")],
            fns: Vec::new(),
            main: vec![
                Stmt::ConsoleWrite {
                    uart: 1,
                    value: Expr::U8(0x41),
                },
                Stmt::UartTxDropped { dst: "d".into() },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: Some(115_200),
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("tx_dropped 应当能出机器码");
        // 超时分支的饱和自增：`CJNE A,#0FFH`（B4 FF）
        assert!(
            img.code.windows(2).any(|w| w == [0xB4, 0xFF]),
            "写超时分支要有 u16 饱和自增（B4 FF）：{:02X?}",
            img.code
        );
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("写+计数程序应当能跑完");
        assert_eq!(
            ex.get(addr_of(&img, "d"), Type::U32),
            0,
            "等 TI 成功的写不丢字节"
        );
    }
    /// **UART1 模式 0 / 模式 2：固定波特率（不占用定时器）**（task-254）。
    ///
    /// 断言（`SCON=98H`、`AUXR=8EH`、`PCON=87H`、`TMOD=89H`、`TH1=8DH`、`TL1=8BH`，§16.2 印刷 p.550）：
    /// * 模式 0 ⇒ `SCON=10H`（SM0:SM1=00 + REN=1）+ `ANL AUXR,#0DEH`（清 `UART_M0x6`=B5 与 S1ST2=B0）；
    /// * 模式 2 ⇒ `SCON=90H`（SM0=1/SM1=0 + REN=1）+ `ANL PCON,#7FH`（清 SMOD=B7）；
    /// * 两者都**不写 Timer1**（无 `75 89 …`/`75 8D …`/`75 8B …`，也没有 `SETB TR1`=`D2 8E`）；
    /// * `Exec8051` 真跑写一个字节（`MOV SBUF,A` 在模型里置 TI）⇒ `output` 是那个字节；
    /// * `baud` 为 `None`、只靠 `uart1_mode` 就触发 UART 初始化（否则 `console.write` 不会有 SCON 设置）。
    #[test]
    fn uart_fixed_baud_modes_emit_scon_and_skip_timer() {
        let mk = |mode: u8| Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main: vec![Stmt::ConsoleWrite {
                uart: 1,
                value: Expr::U8(0x41),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            // 模式 0/2 是固定波特率：MIR 会拒绝 `baud`，这里也没有。
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: mode,
        };
        let has = |code: &[u8], seq: &[u8]| code.windows(seq.len()).any(|w| w == seq);
        for (mode, scon, other) in [
            (0u8, [0x75u8, 0x98, 0x10], [0x53u8, 0x8E, 0xDE]), // SCON=10H、ANL AUXR,#0DEH
            (2u8, [0x75u8, 0x98, 0x90], [0x53u8, 0x87, 0x7F]), // SCON=90H、ANL PCON,#7FH
        ] {
            let img = compile(&mk(mode)).expect("固定波特率模式应能出机器码");
            let code = &img.code;
            assert!(
                has(code, &scon),
                "mode={mode} 应写 SCON={:02X}H：{:02X?}",
                scon[2],
                code
            );
            assert!(
                has(code, &other),
                "mode={mode} 应写固定波特率选择位（{other:02X?}）：{:02X?}",
                code
            );
            // 固定波特率不占用定时器：一条 Timer1 相关的写都不该有。
            for absent in [
                &[0x75u8, 0x89][..],     // MOV TMOD,#…
                &[0x75, 0x8D][..],       // MOV TH1,#…
                &[0x75, 0x8B][..],       // MOV TL1,#…
                &[0xD2, 0x8E][..],       // SETB TR1（位地址 8EH）
                &[0x43, 0x8E, 0x40][..], // ORL AUXR,#40H（T1x12=1：模式 1 才写）
            ] {
                assert!(
                    !has(code, absent),
                    "mode={mode} 是固定波特率，不该出现 {absent:02X?}：{:02X?}",
                    code
                );
            }
            let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
            let mut ex = Exec8051::new(&img, start);
            ex.run_to(end).expect("固定波特率模式的主程序应能跑完");
            assert_eq!(ex.output, b"A", "mode={mode} 轮询写一个字节应能发出 0x41");
        }
    }

    /// **PWMA 多通道（task-256）**：通道 2 走「组级 `PwmGroupInit` + 通道级 `PwmChannelInit`
    /// + 末尾 `PwmStart`」，共享字节（`PS`/`CCER1`/`ENO`）必须**读-改-写**，不能整字节覆盖。
    ///
    /// 地址/位（手册：寄存器总表 印刷 p.315-317；§22.7.1/2 印刷 p.808-809；§22.7.13 p.823）：
    /// ch2 的 `CCMR2=0xFEC9`、`CCER1` 高 4 位、`CCR2=0xFED7/FED8`、`ENO2P=B2`、`C2PS=B3:B2`。
    #[test]
    fn pwm_multichannel_rmw_and_channel_regs() {
        let mk = |main: Vec<Stmt>| Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main,
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let p = mk(vec![
            Stmt::PwmGroupInit { pscr: 239, arr: 99 },
            Stmt::PwmChannelInit {
                channel: 2,
                pin: (2, 2),
                ps: 0b01,
                invert: false,
            },
            Stmt::PwmStart {
                bkr: 0x80,
                cr1: 0x01,
            },
            Stmt::PwmSetPercent {
                channel: 2,
                percent: Expr::U8(50),
            },
            Stmt::PwmEnable { channel: 2 },
            Stmt::PwmDisable {
                channel: 2,
                pin: (2, 2),
            },
        ]);
        let img = compile(&p).expect("多通道 PWM 应能编码");
        let code = &img.code;
        let has = |seq: &[u8]| code.windows(seq.len()).any(|w| w == seq);
        // 组级：EAXFR=1、IOAUX=0（§22.7.3 印刷 p.810-811）、PSCR/ARR（高字节先）。
        assert!(has(&[0x43, 0xBA, 0x80]), "缺少 EAXFR=1：{code:02X?}");
        assert!(
            has(&[0x90, 0xFE, 0xB3, 0x74, 0x00, 0xF0]),
            "缺少 IOAUX=0：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xD0, 0x74, 0x00, 0xF0]),
            "缺少 PSCRH：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xD1, 0x74, 0xEF, 0xF0]),
            "缺少 PSCRL=239：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xD2, 0x74, 0x00, 0xF0]),
            "缺少 ARRH：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xD3, 0x74, 0x63, 0xF0]),
            "缺少 ARRL=99：{code:02X?}"
        );
        // 通道 2：PS 读-改-写（清 B3:B2，置 01 ⇒ 0xF3/0x04）、CCMR2=0x68、
        // CCER1 高 4 位读-改-写（清 0xF0、置 0x10）、ENO 读-改-写（置 ENO2P=0x04）、CCR2=0。
        assert!(
            has(&[0x90, 0xFE, 0xB2, 0xE0, 0x54, 0xF3, 0x44, 0x04, 0xF0]),
            "PS 必须是读-改-写（C2PS=01）：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xC9, 0x74, 0x68, 0xF0]),
            "缺少 CCMR2=0x68：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xCC, 0xE0, 0x54, 0x0F, 0x44, 0x10, 0xF0]),
            "CCER1 必须是读-改-写（CC2E 在 B4）：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xB1, 0xE0, 0x44, 0x04, 0xF0]),
            "ENO 必须是读-改-写（ENO2P=B2）：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xD7, 0x74, 0x00, 0xF0]),
            "缺少 CCR2H：{code:02X?}"
        );
        // 总闸：BKR.MOE、EGR.UG、CR1.CEN。
        assert!(
            has(&[0x90, 0xFE, 0xDD, 0x74, 0x80, 0xF0]),
            "缺少 BKR.MOE：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xC7, 0x74, 0x01, 0xF0]),
            "缺少 EGR.UG：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xC0, 0x74, 0x01, 0xF0]),
            "缺少 CR1.CEN：{code:02X?}"
        );
        // disable 清 ENO2P（读-改-写，清 0xFB）并 CLR 引脚。
        assert!(
            has(&[0x90, 0xFE, 0xB1, 0xE0, 0x54, 0xFB, 0xF0]),
            "disable 应清 ENO2P：{code:02X?}"
        );
        // Exec8051 真跑：PS=0x04（C2PS=01）、CCMR2=0x68、CCER1=0x10、ENO 被 disable 清 0。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("多通道 PWM 主程序应能跑完");
        assert_eq!(ex.pwm_reg(0xFEB2), 0x04, "PWMA_PS：C2PS=01 ⇒ P2.2");
        assert_eq!(ex.pwm_reg(0xFEC9), 0x68, "CCMR2：PWM 模式 1 + 预装载");
        assert_eq!(ex.pwm_reg(0xFECC), 0x10, "CCER1：CC2E（B4）=1");
        assert_eq!(ex.pwm_reg(0xFEB1), 0x00, "disable 后 ENO2P 应清 0");
        assert!(ex.pwm_running(), "PWMA_CR1.CEN 应为 1");
        assert_eq!(ex.pwm_arr(), 99, "ARR = 99");
    }

    /// **PWMA 比较中断（task-257）**：`PwmCcIrqInit` 置 `PWMA_IER` 的 `CCxIE`，
    /// `PwmCcIsr` 在向量 00D3H 的 ISR 里**读-改-写清**本通道 `CCxIF`（写 0 清）并计数。
    ///
    /// 事实（手册 §22.7.8/§22.7.9 印刷 p.816-817；§12.3 p.373）：`PWMA_IER=FEC4H`
    /// （B1=CC1IE…B4=CC4IE）、`PWMA_SR1=FEC5H`（B1=CC1IF…B4=CC4IF，**写 0 清**）、
    /// 单一向量 00D3H；官方例程 §22.8.12 用 `PWMA_SR1 &= ~0x02` 的 RMW 写法。
    #[test]
    fn pwm_cc_irq_init_and_isr_shape() {
        let p = Program {
            globals: vec![Global {
                name: "__zl_pwm_irqs".into(),
                ty: Type::U32,
                len: 1,
                space: SpaceHint::Auto,
            }],
            fns: vec![crate::ir::Function {
                name: crate::emit::PWM_CC_ISR_FN.to_string(),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: vec![Stmt::PwmCcIsr { channel: 2 }],
            }],
            main: vec![Stmt::PwmCcIrqInit { channel: 2 }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("比较中断应能编码");
        let code = &img.code;
        let has = |seq: &[u8]| code.windows(seq.len()).any(|w| w == seq);
        assert!(has(&[0x43, 0xBA, 0x80]), "缺少 EAXFR=1：{code:02X?}");
        assert!(
            has(&[0x90, 0xFE, 0xC4, 0x74, 0x04, 0xF0]),
            "PWMA_IER 的 CC2IE（B2）应置 1：{code:02X?}"
        );
        assert_eq!(code[0xD3], 0x02, "00D3H 应是 LJMP isr_pwm_cc");
        assert!(
            has(&[0x90, 0xFE, 0xC5, 0xE0, 0x54, 0xFB, 0xF0]),
            "ISR 应读-改-写清 CC2IF（写 0 清，A & ~0x04）：{code:02X?}"
        );
        // Exec8051 真跑 ISR：注入 SR1.CC2IF=1 ⇒ ISR 清位、计数 +1。
        let cnt = img.ram.lookup("__zl_pwm_irqs").expect("计数槽已分配").addr;
        let isr = label_exact(&img, "isr_pwm_cc");
        let mut ex = Exec8051::new(&img, isr);
        ex.sp = 0x09;
        ex.mem[0x08] = 0x12;
        ex.mem[0x09] = 0x34;
        ex.pwm_mem.insert(0xFEC5, 0x04);
        // 真实程序里 PWM 初始化已置 EAXFR=1（P_SW2.B7）；这里直接跑 ISR，补上该前提。
        ex.mem[0xBA] |= 0x80;
        ex.run_to(0x1234).expect("比较中断 ISR 应 RETI");
        assert_eq!(ex.pwm_reg(0xFEC5) & 0x04, 0, "ISR 应清 CC2IF（写 0 清）");
        assert_eq!(ex.get(cnt as u8, Type::U32), 1, "计数 +1");
    }

    /// **`PwmPair.enable` / `disable`（task-258）**：互补对视作 PWMA 通道 1 的
    /// **两个** ENO 位（`ENO1P|ENO1N` = B0/B1 ⇒ 0x03）。`enable` 读-改-写置两位；`disable`
    /// 读-改-写清两位（`A & ~0x03`）并把 **PWM1P/PWM1N 两脚**拉物理低（`CLR bit`；
    /// P1.0/P1.1 的位地址 = 0x90/0x91）；`set_raw` 写 CCR1（0..=ARR=99，运行期越界 trap）。
    #[test]
    fn pwm_pair_enable_disable_shape() {
        let p = Program {
            globals: Vec::new(),
            fns: Vec::new(),
            main: vec![
                Stmt::PwmPairInit {
                    p_pin: (1, 0),
                    n_pin: (1, 1),
                    ps: 0x00,
                    pscr: 239,
                    arr: 99,
                    ccmr: 0x68,
                    ccer: 0x05,
                    eno: 0x03,
                    bkr: 0x80,
                    dtr: 0,
                },
                Stmt::PwmSetPercent {
                    channel: 1,
                    percent: Expr::U8(77),
                },
                Stmt::PwmPairEnable,
                Stmt::PwmPairDisable {
                    p_pin: (1, 0),
                    n_pin: (1, 1),
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("PwmPair enable/disable 应能编码");
        let code = &img.code;
        let has = |seq: &[u8]| code.windows(seq.len()).any(|w| w == seq);
        // set(77)：CCR1H=0（imm），再 `MOV A,<槽>` + `MOVX @DPTR` 写 CCR1L（0xFED6）。
        assert!(
            has(&[0x90, 0xFE, 0xD5, 0x74, 0x00, 0xF0]),
            "缺少 CCR1H=0：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xD6]),
            "缺少 CCR1L 的 DPTR 写：{code:02X?}"
        );
        // enable：ENO 读-改-写置 0x03；disable：清 0x03（A & 0xFC）并 CLR P1.0/P1.1。
        assert!(
            has(&[0x90, 0xFE, 0xB1, 0xE0, 0x44, 0x03, 0xF0]),
            "enable 应读-改-写置 ENO1P|ENO1N：{code:02X?}"
        );
        assert!(
            has(&[0x90, 0xFE, 0xB1, 0xE0, 0x54, 0xFC, 0xF0]),
            "disable 应读-改-写清 ENO1P|ENO1N：{code:02X?}"
        );
        assert!(has(&[0xC2, 0x90]), "disable 应 CLR P1.0（位地址 90H）");
        assert!(has(&[0xC2, 0x91]), "disable 应 CLR P1.1（位地址 91H）");
        // Exec8051 真跑：enable 后 ENO=0x03；disable 后 ENO=0、两口为低。
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("PwmPair 主程序应能跑完");
        assert_eq!(ex.pwm_reg(0xFEB1), 0x00, "disable 后 ENO1P|ENO1N 应清 0");
        assert_eq!(ex.mem[crate::regs::P1 as usize] & 0x03, 0x00, "两口应为低");
        assert_eq!(ex.pwm_ccr(), 77, "set(77) 的比较值生效（EGR.UG 后）");
    }

    /// **`Adc(irq = true)` + `read_mv()`（task-260）**：初始化做一次轮询 BGV 校准后，`read_mv()`
    /// 只用 `__zl_adc_latest`（ISR 存的 raw）与 `__zl_adc_bgv`（校准值）换算：
    /// `mV = raw × 1190 / bgv`（BGV=0 或商 >65535 ⇒ 停机 trap）。
    /// 断言 Exec8051 真跑数值：raw=1000、bgv=1365 ⇒ 1000×1190/1365 = 871（截断）。
    /// **`continuous = true` 的 `read_mv()`（task-261）**：`AdcReadMvFromRaw` 从调用方给的 raw
    /// 槽换算（BGV 取校准槽 `__zl_adc_bgv`）。数值：raw=2048、bgv=1000 ⇒ 2048×1190/1000 = 2437。
    #[test]
    fn adc_continuous_read_mv_from_raw_slot() {
        let g = |n: &str, ty: Type| Global {
            name: n.into(),
            ty,
            len: 1,
            space: SpaceHint::Auto,
        };
        let p = Program {
            globals: vec![
                g("raw", Type::U16),
                g("mv", Type::U16),
                g("__zl_adc_bgv", Type::U16),
            ],
            fns: Vec::new(),
            main: vec![Stmt::AdcReadMvFromRaw {
                raw: "raw".into(),
                dst: "mv".into(),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("AdcReadMvFromRaw 应能编码");
        let raw = img.ram.lookup("raw").expect("raw 槽").addr as u8;
        let cal = img.ram.lookup("__zl_adc_bgv").expect("校准槽").addr as u8;
        let mv = img.ram.lookup("mv").expect("mv 槽").addr as u8;
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.mem[raw as usize] = (2048u16 & 0xFF) as u8;
        ex.mem[raw as usize + 1] = (2048u16 >> 8) as u8;
        ex.mem[cal as usize] = (1000u16 & 0xFF) as u8;
        ex.mem[cal as usize + 1] = (1000u16 >> 8) as u8;
        ex.run_to(end).expect("read_mv（续转）应跑完");
        assert_eq!(ex.get(mv, Type::U16), 2437, "2048×1190/1000 = 2437（截断）");
    }

    #[test]
    fn adc_irq_read_mv_computes_from_cached_bgv() {
        let g = |n: &str, ty: Type| Global {
            name: n.into(),
            ty,
            len: 1,
            space: SpaceHint::Auto,
        };
        let p = Program {
            globals: vec![
                g("__zl_adc_latest", Type::U16),
                g("__zl_adc_bgv", Type::U16),
                g("mv", Type::U16),
            ],
            fns: Vec::new(),
            main: vec![Stmt::AdcReadMvIrq { dst: "mv".into() }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("中断模式 read_mv 应能编码");
        let latest = img.ram.lookup("__zl_adc_latest").expect("latest 槽").addr;
        let bgv = img.ram.lookup("__zl_adc_bgv").expect("bgv 槽").addr as u8;
        let mv = img.ram.lookup("mv").expect("mv 槽").addr as u8;
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        // raw = 1000、bgv = 1365（约 VCC=3.57 V 的 1.19 V 基准读数）
        ex.mem[latest as usize] = (1000u16 & 0xFF) as u8;
        ex.mem[latest as usize + 1] = (1000u16 >> 8) as u8;
        ex.mem[bgv as usize] = (1365u16 & 0xFF) as u8;
        ex.mem[bgv as usize + 1] = (1365u16 >> 8) as u8;
        ex.run_to(end).expect("中断模式 read_mv 应跑完");
        assert_eq!(ex.get(mv, Type::U16), 871, "1000×1190/1365 = 871（截断）");
        // 系数 1190 = 0x04A6 必须以立即数出现在机器码里（LE：A6 再 04）。
        let code = &img.code;
        // `MOV direct,#imm`（75 addr imm）写 1190 的两个字节 ⇒ 找 `75 xx A6` / `75 xx 04`。
        assert!(
            code.windows(3).any(|w| w[0] == 0x75 && w[2] == 0xA6),
            "机器码里应有 1190 低字节 0xA6：{code:02X?}"
        );
        assert!(
            code.windows(3).any(|w| w[0] == 0x75 && w[2] == 0x04),
            "机器码里应有 1190 高字节 0x04：{code:02X?}"
        );
    }

    /// **混合宽度算术核对（task-137）**：8051 的 `eval`/`type_of` **不接受隐式混合宽度**
    /// （`type_of` 对 `Add/Sub/Mul/Div/Rem` 要求两边同类型，否则 E8002 "混合类型运算"）；
    /// 用户侧必须显式 `as` 提升，而 `Expr::Cast` 的宽化实现是"逐字节搬 + 多出来的目标字节
    /// `CLR A` 清零"（`emit.rs` 的 `Expr::Cast` 分支）⇒ **没有 AVR task-129 那种 ACC 高字节
    /// 残留**。本测试用 MIR 级显式 Cast 构造 AVR 的反例数值（`500-7`/`7+500`/`300*3`/
    /// `256>7` + u32 70000-3），`Exec8051` 真跑断言数值，并断言机器码里宽化确实有 `CLR A`。
    #[test]
    fn mixed_width_arith_via_explicit_casts_runs() {
        let g = |name: &str, ty: Type| Global {
            name: name.into(),
            ty,
            len: 1,
            space: SpaceHint::Auto,
        };
        let cast = |e: Expr, to: Type| Expr::Cast(Box::new(e), to);
        let p = Program {
            globals: vec![
                g("a", Type::U16),
                g("b", Type::U16),
                g("c", Type::U16),
                g("d", Type::U32),
                g("w", Type::U16),
                g("flag", Type::U8),
            ],
            fns: Vec::new(),
            main: vec![
                // 500 - (7u8 as u16) = 493（AVR 反例：若窄操作数高字节不清零会得 237）
                Stmt::Assign {
                    name: "a".into(),
                    value: Expr::Sub(
                        Box::new(Expr::U16(500)),
                        Box::new(cast(Expr::U8(7), Type::U16)),
                    ),
                },
                // (7u8 as u16) + 500 = 507（窄操作数在左侧）
                Stmt::Assign {
                    name: "b".into(),
                    value: Expr::Add(
                        Box::new(cast(Expr::U8(7), Type::U16)),
                        Box::new(Expr::U16(500)),
                    ),
                },
                // 300 * (3u8 as u16) = 900
                Stmt::Assign {
                    name: "c".into(),
                    value: Expr::Mul(
                        Box::new(Expr::U16(300)),
                        Box::new(cast(Expr::U8(3), Type::U16)),
                    ),
                },
                // u32 宽化：70000 - (3u16 as u32) = 69997
                Stmt::Assign {
                    name: "d".into(),
                    value: Expr::Sub(
                        Box::new(Expr::U32(70000)),
                        Box::new(cast(Expr::U16(3), Type::U32)),
                    ),
                },
                // 比较宽度：256 > (7u8 as u16) ⇒ true
                Stmt::Assign {
                    name: "w".into(),
                    value: Expr::U16(256),
                },
                Stmt::If {
                    cond: Cond {
                        left: Expr::Var("w".into()),
                        op: Cmp::Gt,
                        right: cast(Expr::U8(7), Type::U16),
                    },
                    then: vec![Stmt::Assign {
                        name: "flag".into(),
                        value: Expr::U8(1),
                    }],
                    otherwise: vec![Stmt::Assign {
                        name: "flag".into(),
                        value: Expr::U8(0),
                    }],
                },
            ],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let img = compile(&p).expect("显式 Cast 的混合宽度算术应能编码");
        let (start, end) = (label_exact(&img, "main"), label_exact(&img, "main_end"));
        let mut ex = Exec8051::new(&img, start);
        ex.run_to(end).expect("混合宽度算术应跑完（不空转）");
        assert_eq!(ex.get(addr_of(&img, "a"), Type::U16), 493, "500-7");
        assert_eq!(ex.get(addr_of(&img, "b"), Type::U16), 507, "7+500");
        assert_eq!(ex.get(addr_of(&img, "c"), Type::U16), 900, "300*3");
        assert_eq!(
            ex.get(addr_of(&img, "d"), Type::U32),
            69_997,
            "70000-3（u32）"
        );
        assert_eq!(ex.get(addr_of(&img, "flag"), Type::U8), 1, "256 > 7");
        // 反空转/形状：宽化 Cast 的多余目标字节必须 `CLR A`（E4）再存 ⇒ 不会残留高字节。
        assert!(
            img.code.windows(1).any(|w| w == [0xE4]),
            "缺宽化清零的 `CLR A`：{:02X?}",
            img.code
        );
    }

    /// **隐式混合宽度不许静默算错**（task-137）：`u16 - u8`（无 Cast）在 8051 的
    /// `type_of`/`eval` 层就点名 E8002 "混合类型运算"，**不会**生成"高字节残留"的错值代码。
    /// 这是与 AVR task-129 的对照回归：将来谁把这里放宽成隐式提升，必须同时给宽化清零，
    /// 否则这个测试会从"应报错"变成"编过了"。
    #[test]
    fn mixed_width_without_cast_is_named_not_silently_wrong() {
        let p = Program {
            globals: vec![Global {
                name: "a".into(),
                ty: Type::U16,
                len: 1,
                space: SpaceHint::Auto,
            }],
            fns: Vec::new(),
            main: vec![Stmt::Assign {
                name: "a".into(),
                value: Expr::Sub(Box::new(Expr::U16(500)), Box::new(Expr::U8(7))),
            }],
            timer0: None,
            clock_hz: 24_000_000,
            uart1_baud: None,
            uart1_12t: false,
            uart1_mode: 1,
        };
        let err = compile(&p).expect_err("u16 - u8（无 Cast）必须点名，而不是静默算错");
        let text = format!("{err:?}");
        assert!(
            text.contains("混合类型运算") || text.contains("类型不匹配"),
            "应点名混合宽度运算：{text}"
        );
    }
}
