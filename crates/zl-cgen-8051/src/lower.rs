//! **H3：ZL/MIR → 8051 IR 的下译**（`docs/22` H3 / `docs/23` §4.6）。
//!
//! 在它之前，`zl-cgen-8051` 只能吃**手写的** [`crate::ir::Program`]（两个 example 就是这么来的）；
//! 这一层把 `zl_mir::Program` 接到同一个 IR 上，于是 `zl build --target stc/mcs51` 能直接从
//! `.zl` 源码出 Intel HEX。
//!
//! ## 本批支持的构造（**一条不多、一条不少**，超出的一律 `E8002` 点名）
//!
//! | ZL / MIR | 8051 IR | 备注 |
//! | --- | --- | --- |
//! | `state.x` / `let x: u8\|u16\|u32` | [`ir::Global`] ＋ `Let`/`Assign` | 局部变量按**静态分配**处理（后端没有栈帧/重入）|
//! | `u8`/`u16`/`u32` 常量、局部/state 读取 | [`ir::Expr::U8`]/[`U16`]/[`U32`]/[`Var`] | 常量按类型范围点名（u32：0..=2^32−1；负数点名）|
//! | **数组（L0/L1/L2，含增强）**：`state` 数组与局部 `let buf: u8[N]`，元素 **u8/u16/u32**（`bool` 按 u8）、下标 **u8/u16**，读/写都做（常量/运行期下标；常量 > 255 用 `U16`，不截断）| [`ir::Expr::Index`] / [`ir::Stmt::IndexAssign`]；数组登记成 `Global { ty: 元素类型, len: N }`（`is_buffer` ⇒ XDATA），初值逐元素 `IndexAssign` | 寻址按分配空间分两条：**XDATA** `MOV DPTR,#base` ＋ 低位加 `idx*elem_size` ＋ 高位 **`ADDC` 带进位** ＋ `MOVX A,@DPTR`/`MOVX @DPTR,A`（多字节元素逐字节 ＋ `INC DPTR`）；**DATA** `MOV A,#base` ＋ `ADD A,idx`（`*2/*4` 用 `RL A`）＋ `MOV R0,A` ＋ `MOV A,@R0`/`MOV @R0,A`（`@Ri` 只认 R0/R1）。`elem_size = 2/4` 时下标先做 1/2 次 **16 位左移**（`RLC` 链）。运行期下标先查越界（u8 单字节 / **u16 两字节 `SUBB` 借位链**），越界 ⇒ **确定停机** `SJMP $`（`docs/04:110`「数组越界 → 运行期检查 → trap」；8051 无 trap 编码）。**u32 下标记名**（容量 ≤ 8192 B，u16 够用）；**DATA 数组不收 u16 下标**（8 位地址）。出处：STC8H 手册 §11 PDF 第 386–388 页（印刷 p.364–366）|
//! | **`state` 非零初值（L3）**：标量常量与 `[常量, …]` 数组字面量（元素按 u8/u16/u32 的类型转换，越界点名）| `main` 开头写回：标量一条 `Assign`、数组逐元素 `IndexAssign` | **零初值不落代码**：8051 没有 `.data` 段、上电 RAM 内容手册没写清 ⇒ 不假设"上电是 0"，程序要自己先写后读（口径见报告）；非零初值必须写回，否则静默错 |
//! | **`u32`（L1）**：变量/`state`/赋值/`==`·`!=`/`+`·`-` | 4 字节 DATA/XDATA 分配；加/减是 **4 字节 `ADD`/`ADDC`、`CLR C`/`SUBB` 进位链**；`==`/`!=` 逐字节 `XRL` 判 Z | 编码出处：STC8H 手册指令表 PDF 第 364–367 页（`ADD A,direct`=25H / `ADDC`=35H / `SUBB`=95H / `XRL`=65H）|
//! | **`u32` 顺序比较（L1.5）**：`<` `<=` `>` `>=` | 4 字节 `CLR C` + `SUBB` 借位链，**只判 C**（`>`/`<=` 交换操作数，避免"最后一个字节的 Z ≠ 整体相等"的误判）| 推演见 `emit::Emit::cond_unsigned` 的注释；u8 单字节仍用 C/Z 组合（同一次减法，安全）|
//! | **`u32 for i in lo..hi`（L1.5）** | 同 u8/u16 的 2 条 `Let` ＋ 1 条 `While`，只是条件走 4 字节借位链 | 解锁 u32 循环；`for` 界必须**两边同宽**（u8/u16/u32 各自）|
//! | **`as` 截断/零扩展**（u8↔u16↔u32）| [`ir::Expr::Cast`]：逐字节搬 + 高字节 `CLR A` 补零 | 宽化=零扩展；**窄化=运行期检查**（task-65：`ir::Expr::CastChecked`，被丢的高字节必须全 0，否则 `SJMP $` 确定停机；8051 无 trap 编码，与运行期除零同一出口）|
//! | `u32` 常量移位（L2）| 逐位 `ADD`/`RLC`（左）或 `RRC`（右）4 字节串移，常量移位量 ≤31 | 不做变量移位 |
//! | **除法 `/` 与取模 `%`（u8/u16/u32，L3b）** | u8 用 `DIV AB`（`84`，A=商/B=余数）；u16/u32 用 **8n 轮移位-减长除**（`RLC` 链 + `SUBB` 借位链）；常量 0 除数 ⇒ `E8002`，运行期 0 ⇒ **确定停机**（8051 没有 trap）| 推演见 `emit::Emit::divmod_places`；语义验证见 `lib.rs` 的 `Exec8051` 对拍 |
//! | **乘法 `*` / `*%`（u8/u16/u32，L3a）** | [`ir::Expr::Mul`] → 8051 `MUL AB`（8×8→16 位）**部分积累加**：只累加 `i+j ≤ n-1` 的项（u32 = **10 项**），高位丢弃 = **模 2^(8n)** | `*` 与 `*%` 同口径（回绕，与既有 `+`/`-` 一致）；饱和/检查档（`*|`/`*?`）点名。推演见 `emit::Emit::mul_places`；语义验证见 `lib.rs` 的 `Exec8051` 对拍 |
//! | `+` `-` `*` `/` `%`（u8/u16/**u32**）、**常量** `<<` `>>` | `Expr::Add`/`Sub`/`Mul`/`Div`/`Rem`/`Shl`/`Shr` | 变量移位点名；除法/取模已支持（L3b，见上）|
//! | 六种比较（`== != < <= > >=`）| [`ir::Cond`] | 只作 `if`/`while` 的条件；`not` 取反比较符 |
//! | `if` / `while` / `loop {}` | `If`/`While`/`LoopForever` | — |
//! | **`break` / `continue`** | [`ir::Stmt::Break`]/[`ir::Stmt::Continue`] | 目标由 `emit` 的**循环栈**决定（最近一层 `while`/`for`/`loop`），IR 不传标签；循环外出现 ⇒ `E8002`（HIR 已查，这里双保险）|
//! | `for i in lo..hi`（**上下界同宽** u8 / u16 / u32）| 2 条 `Let` ＋ 1 条 `While`（上界先存进隐藏变量，循环体末尾 `i = i + 1`）| 混宽界点名；零次循环（`lo >= hi`）自然成立。**`continue` 仍执行递增步**（`docs/14-gaps-decisions.md:243`）：增量前插 [`ir::Stmt::ContinueTarget`]，`emit` 把本循环的 continue 标签落在它上面 |
//! | `Gpio.Output.high()/low()/set(v)/toggle()` | `GpioWrite`/`GpioToggle` | 端口/位来自芯片包 `[pin.*]`（端口字母或数字 → 索引，见 `zl_pkg::port_index`）|
//! | **`Gpio.Input`/`InputPullUp`/`OpenDrain` 的 `is_high()/is_low()`** | `Expr::GpioBit`（`MOV C, bit` → `CLR A` → `RLC A` → 存变量）| 读的是**引脚电平**（手册 §10.1.1 印刷 p.327「读：直接读端口管脚上的电平」）；`active_low` 在编译期取反（`1 - bit`）；**输入/上拉/开漏模式由 [`Lowerer::io_init`] 显式配置**（§10 印刷 p.324：除 P3.0/P3.1 外其余 I/O 上电即**高阻输入**，不能依赖复位值；模式表 §10.1.2 p.327）——`InputPullUp` ⇒ `00` 准双向/弱上拉、`Input` ⇒ `10` 高阻、`OpenDrain` ⇒ `11` 开漏、`Output` ⇒ `01` 推挽。`Gpio.InputPullDown`（无内部下拉）/`Gpio.Exti`（外部中断）点名。`is_high()` 作为**语句**点名（结果没用）|
//! | **`match console.read() { b => … Empty => … }`（语句/值位置）** | [`ir::Stmt::UartRead`] ＋ `If` | **非阻塞**轮询 `SCON.RI`（`JNB RI`）→ 有字节则读 `SBUF`、**软件清 `RI`**、`flag=1` 跑 `Ok` 分支；没字节 `flag=0` 跑 `Empty` 分支（§16.2 印刷 p.550 的 `SCON=98H`/`SBUF=99H`、§16.3.1 p.551 的 `RI`/`REN`/`SBUF` 定义、§16.3.6 p.554 的模式 1 接收过程）。值位置（`let x = match …` / `state.x = match …`）只接受**单表达式**分支体 |
//! | **`Gpio` 外设的 I/O 模式初始化** | [`ir::Stmt::PortMode`]（`ORL/ANL direct,#imm` 单引脚按位）| 见上面那行的模式表；同一端口上输出/输入脚互不覆盖；`open_drain = true` 的 `Gpio.Output` 也走开漏 |
//! | **串口其它方法**（`write_line`/`read_line`/`take_line`/`flush`/`rx_len`/…） | —— | 逐条 `E8002` 点名说清缺什么：`write_line` 可由 `write` 拼 `\r\n`；`take_line`/`read_line` 要数组（未做）；`flush`/计数类未做（见 `periph_stmt`）|
//! | `Uart.write("字面量")` | `ConsoleWriteStr` | 目标串口只认 1（`P3.0/P3.1`）；UART2 点名 |
//! | `Uart.write([b])` | `ConsoleWrite` | 单字节数组字面量 |
//! | `console.write(n)`（十进制）| `ConsoleWriteDec` | u8/u16/u32；**重复减 10 的幂**（u32 最多 10 位），不需要缓冲 |
//! | `every N ms { … }`（单个任务）| [`ir::Timer0`] | **只在 N ms 能装进 16 位重装数时**才做（24 MHz / 1T 上限约 2.73 ms）；更大的周期要软件分频，本批点名 —— 不猜、也不悄悄截断 |
//!
//! | **用户函数 / 调用（L1）** | [`ir::Function`] ＋ [`ir::Stmt::Call`]/[`ir::Stmt::CallAssign`] | **8051 静态帧模型**：8051 没有栈帧/重入，形参槽、返回值槽、局部变量都是**固定静态地址**（`emit` 在 DATA 里分配；`<函数名>$<名字>` 做命名空间隔离）；调用 = 实参写进被调方**静态形参槽** ＋ `LCALL`（`12`）→ 被调方末尾 `RET`（`22`）。硬件栈只存返回地址（每层 2 B，`SP=07H` 向上长）。**递归/重入点名禁止**（`lower` 的调用图检查：环、中断与主循环共用函数、栈深度预算）；函数调用只做**根位置**（`let x = f(…)` / `state.x = f(…)` / `f(…)` 语句 / `return f(…)`），子表达式里的调用点名 |
//! | **`take_line` 行缓冲（L1，task-94）** | [`ir::Stmt::UartTakeLine`]/[`ir::Stmt::UartRxLen`]/[`ir::Stmt::UartRxDropped`] | `match console.take_line(inout state.buf) { got => … Empty => … }` 与 `let n = match …` 两种位置；**非阻塞**（`RI` 轮询、无完整行 ⇒ `Empty`）。行缓冲 = XDATA 32 B（每实例固定槽；与 C 端真机运行时 `ZL_UART_LINE_MAX = 32u` 同数）+ DATA 里的 `行长/就绪/丢弃计数`。**换行判据/溢出策略逐条对齐 C 端 `zl_rt_bare.c` 的 `uart_drain`/`zl_uart_take_line`**：`\n` 或 `\r` 任一结束（空行不交付、`\r\n` 不多出空行）；行满 32 时**先交付、再丢该字节并计 `rx_dropped`（饱和）**；交付长度 = min(行长, 缓冲容量)（容量=目标数组长度，超出容量的尾巴按 C 端口径丢弃）。`rx_len()`（u16）/`rx_dropped()`（u32，内部 u16 饱和）也已接线。只做 **UART1 单实例**（多句柄用行缓冲点名） |
//! | **数组参数 / `inout u8[N]` 缓冲视图（L2）** | 形参登记成 [`ir::Param`]（`Scalar` / `Array { elem, len }`）；实参是 [`ir::Arg::Array`]（数组名）| 调用期把**数组基址**（XDATA 16 位地址）写进被调函数的静态形参槽（`MOV direct,#lo` / `#hi`）；被调方 `buf[i]` 读写走与 `state` 数组同一条寻址（基址从槽里 `MOV direct,direct` 抄进 `DPL/DPH`）。**长度编译期已知**：ZL 用户函数的数组形参必须是 `u8[N]`（不接受 `u8[]`）⇒ 越界检查/循环上界直接用类型长度。只做 **`u8` 元素**缓冲；实参只认 state 数组 / 局部数组 / 调用方自己的数组形参（DATA 数组、数组字面量作缓冲点名）。`inout` 在 MIR 里已被 HIR 消化（写数组形参的许可），IR 无额外标记 |
//!
//! **不支持（点名，不产半成品）**：`i*`/`u64`/浮点（含 `i32[N]` 等有符号元素数组）、
//! **函数返回数组**、记录/字符串运算、指针、UART2/3/4、`every` 以外的中断（含 `Gpio.Exti`）、
//! `assert`/`dbg`/`panic`、`I2c`/`Spi`/`Adc`/`Pwm` 外设；
//! 串口侧点名：**`take_frame`（帧接收；C 端 `poll_frame` 也恒 false）**、
//! **多个串口同时用行缓冲**、DATA 目标缓冲、`baud(…)` 的**变参实参**；
//! `flush(Duration)`（8051 写是同步等 TI ⇒ Ok）、`clear_errors()`（C 端真机档也是 no-op）、
//! `baud(常量)`、`tx_dropped()` 已接线（task-97）；
//! 另外：**DATA 数组的 u16 运行期下标**、u32 运行期下标（先 `as u16`）、
//! **数组形参只做 `u8[N]`**（多字节元素数组作参数未做）；
//! **u32 的十进制打印已在 L4 支持**（`ConsoleWriteDec`，重复减法）。
//! 这些以后要各自按手册/IR 补，**不是"慢慢都支持"**：
//! IR 里没有的形状必须先扩 IR（扩 IR 意味着 `emit` 也要有对应编码与测试）。
//!
//! ## 时钟从哪来
//!
//! Timer0 的重装数与 UART 的"等 `TI` 上界"都要系统时钟，而时钟是**板级事实**
//! （`[clock] sysclk_hz`）。所以：
//!
//! * 程序里**既没有** `every` **也没有**串口写 ⇒ 不需要时钟（GPIO-only 程序照编）；
//! * 有 `every` / 串口写而没有板级时钟 ⇒ 这里就返回 `E8002`，不编一个"跑多快看运气"的镜像。

use std::collections::BTreeMap;

use zl_diag::Diagnostic;
use zl_mir::ir::{BinOp, Const, Expr, Init, Program, Stmt, Target as AssignTarget, Task, Ty, UnOp};

use crate::CgError;
use crate::ir::{self, Cmp, Cond, Global, SpaceHint, Type};

/// 下译需要的外部事实（**只有时钟**；其余全来自 MIR 里的芯片/引脚绑定）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LowerTarget {
    /// 系统时钟（Hz）。`0` = 未知：GPIO-only 程序不需要它；需要它的构造会被点名。
    pub clock_hz: u32,
}

// ──────────────── 外设句柄形参 L1（task-125，复用 AVR task-118 / Xtensa task-122 的设计） ────────────────
//
// 8051 的句柄是**编译期标识**（`periph x: Gpio.Output on chip.p1_0`）：`lower` 全靠名字在
// `program.periphs` 里查表，运行期没有句柄值。所以「句柄形参」不需要调用约定 —— 按**调用点的
// 具体外设**单态化即可（AVR/Xtensa 的同一套模板）：
//
//   `fn drive(dev: Gpio.Output) { dev.high() }`
//   `drive(lamp)` / `drive(led)`
//     ⇒ `fn drive__h_lamp() { lamp.high() }` / `fn drive__h_led() { led.high() }`
//   调用点改名成 `CALL fn_drive__h_<periph>`。
//
// **只做 L1**（与 AVR/Xtensa 对齐）：恰好一个句柄形参、根模块、无返回值；
// 多句柄/值形参混用/有返回值/递归/局部句柄实参/跨模块/句柄当值/`fn main` 带句柄形参 ⇒ E8002 点名。
// **没有句柄形参函数时早退**（`Ok(None)`）⇒ 既有程序的产物逐字节不变。

/// 实例名：`{函数名}__h_{p1}[_{p2}…]`（源码名里不会出现 `__h_` 这种形状）。
/// L1 单句柄 = `{fn}__h_{periph}`；**L2a 多句柄 = 按形参顺序拼**（组合不同 ⇒ 名字不同）。
fn hmono_instance_name(f: &str, periphs: &[String]) -> String {
    format!("{f}__h_{}", periphs.join("_"))
}

/// 收集一段语句里被**调用**的函数名（只看名字；句柄实参在重写阶段处理）。
fn hmono_collect_calls(body: &[Stmt], out: &mut Vec<String>) {
    for st in body {
        hmono_collect_calls_stmt(st, out);
    }
}

fn hmono_collect_calls_stmt(st: &Stmt, out: &mut Vec<String>) {
    match st {
        Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
            hmono_collect_calls_expr(value, out)
        }
        Stmt::If { cond, then, els } => {
            hmono_collect_calls_expr(cond, out);
            hmono_collect_calls(then, out);
            hmono_collect_calls(els, out);
        }
        Stmt::While { cond, body } => {
            hmono_collect_calls_expr(cond, out);
            hmono_collect_calls(body, out);
        }
        Stmt::ForRange { lo, hi, body, .. } => {
            hmono_collect_calls_expr(lo, out);
            hmono_collect_calls_expr(hi, out);
            hmono_collect_calls(body, out);
        }
        Stmt::Loop { body } | Stmt::Critical(body) => hmono_collect_calls(body, out),
        Stmt::Match { scrutinee, arms } => {
            hmono_collect_calls_expr(scrutinee, out);
            for a in arms {
                hmono_collect_calls(&a.body, out);
            }
        }
        Stmt::Assert(e) => hmono_collect_calls_expr(e, out),
        Stmt::Return(v) => {
            if let Some(e) = v {
                hmono_collect_calls_expr(e, out);
            }
        }
        Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => {}
    }
}

fn hmono_collect_calls_expr(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Call(name, args, _)
        | Expr::Periph {
            method: name, args, ..
        } => {
            out.push(name.clone());
            for a in args {
                hmono_collect_calls_expr(a, out);
            }
        }
        Expr::Intrinsic(_, args, _) => {
            for a in args {
                hmono_collect_calls_expr(a, out);
            }
        }
        Expr::Bin(_, a, b, _) => {
            hmono_collect_calls_expr(a, out);
            hmono_collect_calls_expr(b, out);
        }
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::StrAsArray(a) => {
            hmono_collect_calls_expr(a, out)
        }
        Expr::Field(b, _, _) => hmono_collect_calls_expr(b, out),
        Expr::RecordLit(_, es) | Expr::ArrayLit { elems: es, .. } => {
            for x in es {
                hmono_collect_calls_expr(x, out);
            }
        }
        Expr::If(c, then, els, _) => {
            hmono_collect_calls_expr(c, out);
            hmono_collect_calls(then, out);
            hmono_collect_calls(els, out);
        }
        Expr::Index { base, index, .. } => {
            hmono_collect_calls_expr(base, out);
            hmono_collect_calls_expr(index, out);
        }
        Expr::Variant { arg, .. } => {
            if let Some(a) = arg {
                hmono_collect_calls_expr(a, out);
            }
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            hmono_collect_calls_expr(scrutinee, out);
            for a in arms {
                hmono_collect_calls(&a.body, out);
            }
        }
        Expr::BufCall { base, args, .. } => {
            hmono_collect_calls_expr(base, out);
            for a in args {
                hmono_collect_calls_expr(a, out);
            }
        }
        Expr::StrView { ptr, len } => {
            hmono_collect_calls_expr(ptr, out);
            hmono_collect_calls_expr(len, out);
        }
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::Handle(..)
        | Expr::StrLit(..) => {}
    }
}

/// 重写器：把「句柄形参名」替换成具体外设名，并把调用点改成单态化实例名。
struct HandleMono<'a> {
    /// 句柄形参函数名 → 句柄形参在 `params` 里的**下标列表**（L2a：可能多个）。
    handle_fns: &'a std::collections::HashMap<String, Vec<usize>>,
    /// 程序里**已声明的全局外设名**（句柄实参必须是其中之一）。
    periphs: &'a std::collections::HashSet<String>,
    /// 待实例化的 `(函数名, 具体外设名列表)`（列表顺序 = 形参顺序）。
    pending: Vec<(String, Vec<String>)>,
    /// 已排队的实例（去重 key = 函数名 + 外设列表）。
    seen: std::collections::HashSet<(String, Vec<String>)>,
    /// 生成/重写期间发现的不支持情形（E8002）。
    diags: Vec<Diagnostic>,
}

impl<'a> HandleMono<'a> {
    fn new(
        handle_fns: &'a std::collections::HashMap<String, Vec<usize>>,
        periphs: &'a std::collections::HashSet<String>,
    ) -> Self {
        Self {
            handle_fns,
            periphs,
            pending: Vec::new(),
            seen: std::collections::HashSet::new(),
            diags: Vec::new(),
        }
    }

    /// 登记一个实例（去重），返回实例名。
    fn enqueue(&mut self, f: &str, periphs: &[String]) -> String {
        let key = (f.to_string(), periphs.to_vec());
        if self.seen.insert(key.clone()) {
            self.pending.push(key);
        }
        hmono_instance_name(f, periphs)
    }

    fn stmts(&mut self, body: &mut [Stmt], param: Option<&[(&str, &str)]>) {
        for st in body {
            self.stmt(st, param);
        }
    }

    fn stmt(&mut self, st: &mut Stmt, param: Option<&[(&str, &str)]>) {
        match st {
            Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
                self.expr(value, param)
            }
            Stmt::If { cond, then, els } => {
                self.expr(cond, param);
                self.stmts(then, param);
                self.stmts(els, param);
            }
            Stmt::While { cond, body } => {
                self.expr(cond, param);
                self.stmts(body, param);
            }
            Stmt::ForRange { lo, hi, body, .. } => {
                self.expr(lo, param);
                self.expr(hi, param);
                self.stmts(body, param);
            }
            Stmt::Loop { body } | Stmt::Critical(body) => self.stmts(body, param),
            Stmt::Match { scrutinee, arms } => {
                self.expr(scrutinee, param);
                for arm in arms {
                    self.stmts(&mut arm.body, param);
                }
            }
            Stmt::Assert(e) => self.expr(e, param),
            Stmt::Return(v) => {
                if let Some(e) = v {
                    self.expr(e, param);
                }
            }
            Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => {}
        }
    }

    fn expr(&mut self, e: &mut Expr, param: Option<&[(&str, &str)]>) {
        match e {
            Expr::Periph { handle, args, .. } => {
                if let Some(pairs) = param {
                    if let Some((_, periph)) = pairs.iter().find(|(pname, _)| handle == pname) {
                        *handle = (*periph).to_string();
                    }
                }
                for a in args {
                    self.expr(a, param);
                }
            }
            Expr::Call(name, args, _) => {
                for a in args.iter_mut() {
                    self.expr(a, param);
                }
                // **L2a/L2b/L2c**：按形参顺序取句柄实参（必须是已声明全局外设）；
                // 去掉句柄实参、保留**值形参实参**（顺序不变），调用点改名为实例名。
                if let Some(positions) = self.handle_fns.get(name.as_str()).cloned() {
                    let mut periphs: Vec<String> = Vec::new();
                    let mut ok = true;
                    for pos in &positions {
                        match args.get(*pos) {
                            Some(Expr::Handle(pn)) if self.periphs.contains(pn.as_str()) => {
                                periphs.push(pn.clone());
                            }
                            _ => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        for pos in positions.iter().rev() {
                            args.remove(*pos);
                        }
                        let inst = self.enqueue(name, &periphs);
                        *name = inst;
                    } else {
                        self.diags.push(unsupported(format!(
                            "`{name}(…)` 的句柄实参：句柄实参必须是**已声明的全局外设**\
                             （`periph x: …`）；局部句柄变量（`let x = pick()`）与表达式\
                             在本骨架里不能在编译期定值（未做 ✗）"
                        )));
                    }
                }
            }
            Expr::Intrinsic(_, args, _) => {
                for a in args {
                    self.expr(a, param);
                }
            }
            Expr::Bin(_, a, b, _) => {
                self.expr(a, param);
                self.expr(b, param);
            }
            Expr::Un(_, a, _)
            | Expr::Cast(a, _)
            | Expr::CastChecked(a, _)
            | Expr::StrAsArray(a) => self.expr(a, param),
            Expr::Field(b, _, _) => self.expr(b, param),
            Expr::RecordLit(_, es) => {
                for x in es {
                    self.expr(x, param);
                }
            }
            Expr::If(c, then, els, _) => {
                self.expr(c, param);
                self.stmts(then, param);
                self.stmts(els, param);
            }
            Expr::Index { base, index, .. } => {
                self.expr(base, param);
                self.expr(index, param);
            }
            Expr::ArrayLit { elems, .. } => {
                for x in elems {
                    self.expr(x, param);
                }
            }
            Expr::Variant { arg, .. } => {
                if let Some(a) = arg {
                    self.expr(a, param);
                }
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                self.expr(scrutinee, param);
                for arm in arms {
                    self.stmts(&mut arm.body, param);
                }
            }
            Expr::BufCall { base, args, .. } => {
                self.expr(base, param);
                for a in args {
                    self.expr(a, param);
                }
            }
            Expr::StrView { ptr, len } => {
                self.expr(ptr, param);
                self.expr(len, param);
            }
            Expr::Handle(name) => {
                if let Some(pairs) = param {
                    if let Some((_, periph)) = pairs.iter().find(|(pname, _)| name == pname) {
                        *name = (*periph).to_string();
                    }
                }
            }
            Expr::Const(..)
            | Expr::StateField(..)
            | Expr::Local(..)
            | Expr::ConstRef(..)
            | Expr::StrLit(..) => {}
        }
    }
}

/// 递归收集语句里对某外设方法名的**句柄**（用于 lazy 插桩的预扫描：`tx_dropped()` 可能
/// 出现在 `let`/赋值右值、`if` 分支、循环体、`match` 分支等位置）。
fn collect_method_handles(stmts: &[Stmt], method_name: &str, out: &mut Vec<String>) {
    fn visit_expr(e: &Expr, method_name: &str, out: &mut Vec<String>) {
        match e {
            Expr::Periph { handle, method, .. } => {
                if method == method_name && !out.contains(handle) {
                    out.push(handle.clone());
                }
            }
            Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) | Expr::BufCall { args, .. } => {
                for a in args {
                    visit_expr(a, method_name, out);
                }
            }
            Expr::Bin(_, a, b, _) | Expr::StrView { ptr: a, len: b } => {
                visit_expr(a, method_name, out);
                visit_expr(b, method_name, out);
            }
            Expr::Un(_, a, _)
            | Expr::Cast(a, _)
            | Expr::CastChecked(a, _)
            | Expr::StrAsArray(a)
            | Expr::Field(a, _, _)
            | Expr::Variant { arg: Some(a), .. } => visit_expr(a, method_name, out),
            Expr::Variant { arg: None, .. } => {}
            Expr::Index { base, index, .. } => {
                visit_expr(base, method_name, out);
                visit_expr(index, method_name, out);
            }
            Expr::ArrayLit { elems, .. } | Expr::RecordLit(_, elems) => {
                for x in elems {
                    visit_expr(x, method_name, out);
                }
            }
            Expr::If(c, then, els, _) => {
                visit_expr(c, method_name, out);
                collect_method_handles(then, method_name, out);
                collect_method_handles(els, method_name, out);
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                visit_expr(scrutinee, method_name, out);
                for a in arms {
                    collect_method_handles(&a.body, method_name, out);
                }
            }
            Expr::Const(..)
            | Expr::Handle(..)
            | Expr::Local(..)
            | Expr::StateField(..)
            | Expr::ConstRef(..)
            | Expr::StrLit(..) => {}
        }
    }
    for st in stmts {
        match st {
            Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
                visit_expr(value, method_name, out)
            }
            Stmt::If { cond, then, els } => {
                visit_expr(cond, method_name, out);
                collect_method_handles(then, method_name, out);
                collect_method_handles(els, method_name, out);
            }
            Stmt::While { cond, body } => {
                visit_expr(cond, method_name, out);
                collect_method_handles(body, method_name, out);
            }
            Stmt::Loop { body } | Stmt::Critical(body) => {
                collect_method_handles(body, method_name, out)
            }
            Stmt::ForRange { lo, hi, body, .. } => {
                visit_expr(lo, method_name, out);
                visit_expr(hi, method_name, out);
                collect_method_handles(body, method_name, out);
            }
            Stmt::Match { scrutinee, arms } => {
                visit_expr(scrutinee, method_name, out);
                for a in arms {
                    collect_method_handles(&a.body, method_name, out);
                }
            }
            Stmt::Assert(e) => visit_expr(e, method_name, out),
            Stmt::Return(Some(e)) => visit_expr(e, method_name, out),
            Stmt::Bind { .. }
            | Stmt::Break
            | Stmt::Continue
            | Stmt::Dbg(..)
            | Stmt::Panic(..)
            | Stmt::Return(None) => {}
        }
    }
}

/// 找**残留的句柄值**（`Expr::Handle`）：支持集合里句柄只能出现在"调用实参"处，
/// 重写后应当一个不剩；剩下的就是"把句柄当值用/存数组/存记录/存 state" ⇒ 不支持。
fn hmono_find_handle_stmts(body: &[Stmt]) -> Option<String> {
    body.iter().find_map(hmono_find_handle_stmt)
}

fn hmono_find_handle_stmt(st: &Stmt) -> Option<String> {
    match st {
        Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
            hmono_find_handle_expr(value)
        }
        Stmt::If { cond, then, els } => hmono_find_handle_expr(cond)
            .or_else(|| hmono_find_handle_stmts(then))
            .or_else(|| hmono_find_handle_stmts(els)),
        Stmt::While { cond, body } => {
            hmono_find_handle_expr(cond).or_else(|| hmono_find_handle_stmts(body))
        }
        Stmt::ForRange { lo, hi, body, .. } => hmono_find_handle_expr(lo)
            .or_else(|| hmono_find_handle_expr(hi))
            .or_else(|| hmono_find_handle_stmts(body)),
        Stmt::Loop { body } | Stmt::Critical(body) => hmono_find_handle_stmts(body),
        Stmt::Match { scrutinee, arms } => hmono_find_handle_expr(scrutinee)
            .or_else(|| arms.iter().find_map(|a| hmono_find_handle_stmts(&a.body))),
        Stmt::Assert(e) => hmono_find_handle_expr(e),
        Stmt::Return(v) => v.as_ref().and_then(hmono_find_handle_expr),
        Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => None,
    }
}

fn hmono_find_handle_expr(e: &Expr) -> Option<String> {
    match e {
        Expr::Handle(n) => Some(n.clone()),
        Expr::Bin(_, a, b, _) => hmono_find_handle_expr(a).or_else(|| hmono_find_handle_expr(b)),
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::StrAsArray(a) => {
            hmono_find_handle_expr(a)
        }
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => {
            args.iter().find_map(hmono_find_handle_expr)
        }
        Expr::Field(b, _, _) => hmono_find_handle_expr(b),
        Expr::RecordLit(_, es) | Expr::ArrayLit { elems: es, .. } => {
            es.iter().find_map(hmono_find_handle_expr)
        }
        Expr::Periph { args, .. } | Expr::BufCall { args, .. } => {
            args.iter().find_map(hmono_find_handle_expr)
        }
        Expr::If(c, then, els, _) => hmono_find_handle_expr(c)
            .or_else(|| hmono_find_handle_stmts(then))
            .or_else(|| hmono_find_handle_stmts(els)),
        Expr::Index { base, index, .. } => {
            hmono_find_handle_expr(base).or_else(|| hmono_find_handle_expr(index))
        }
        Expr::Variant { arg, .. } => arg.as_deref().and_then(hmono_find_handle_expr),
        Expr::Match {
            scrutinee, arms, ..
        } => hmono_find_handle_expr(scrutinee)
            .or_else(|| arms.iter().find_map(|a| hmono_find_handle_stmts(&a.body))),
        Expr::StrView { ptr, len } => {
            hmono_find_handle_expr(ptr).or_else(|| hmono_find_handle_expr(len))
        }
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::StrLit(..) => None,
    }
}

/// 外设句柄形参的单态化（L1 task-125 + **L2 task-130**）。
///
/// `Ok(None)` = 程序里没有句柄形参函数（**早退**，产物逐字节不变）；
/// `Ok(Some(p))` = 重写后的程序；`Err(diags)` = 不支持的情形（E8002 逐条点名）。
fn monomorphize_handle_params(program: &Program) -> Result<Option<Program>, Vec<Diagnostic>> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let periphs: std::collections::HashSet<String> =
        program.periphs.iter().map(|p| p.name.clone()).collect();

    // ① 收集句柄形参函数 + 守卫（L1/L2：单/多句柄、可带值形参、可带返回值）
    let mut handle_fns: std::collections::HashMap<String, Vec<usize>> =
        std::collections::HashMap::new();
    for f in &program.fns {
        let positions: Vec<usize> = f
            .params
            .iter()
            .enumerate()
            .filter(|(_, (_, t))| *t == Ty::Handle)
            .map(|(i, _)| i)
            .collect();
        if positions.is_empty() {
            continue;
        }
        let what = format!("`fn {}` 的句柄形参", f.name);
        if f.name == "main" {
            diags.push(unsupported(
                "`fn main` 的句柄形参：`fn main` 必须是 `fn main()`（无参无返回值）—— 句柄形参不能放在 main 上",
            ));
        } else if !f.prefix.is_empty() {
            diags.push(unsupported(format!(
                "{what}：跨模块（带 prefix）的句柄形参未实现（未做 ✗）；8051 的单态化只在根模块内做"
            )));
        } else {
            // L2a：多句柄按形参顺序组合；L2b：值形参保留（走 8051 既有的静态形参槽调用约定）；
            // L2c：返回值保留。具体支持范围由 `lower_function` 的形参/返回类型检查兜底。
            handle_fns.insert(f.name.clone(), positions);
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    if handle_fns.is_empty() {
        return Ok(None); // 早退：产物逐字节不变
    }

    // ② 递归检测：句柄形参函数之间的**直接调用图**必须无环（单态化会展开调用图）
    let mut edges: std::collections::HashMap<&str, Vec<String>> = std::collections::HashMap::new();
    for f in &program.fns {
        if !handle_fns.contains_key(&f.name) {
            continue;
        }
        let mut calls = Vec::new();
        hmono_collect_calls(&f.body, &mut calls);
        calls.retain(|c| handle_fns.contains_key(c));
        edges.insert(f.name.as_str(), calls);
    }
    let mut state: std::collections::HashMap<&str, u8> = std::collections::HashMap::new();
    fn dfs<'e>(
        n: &'e str,
        edges: &'e std::collections::HashMap<&'e str, Vec<String>>,
        state: &mut std::collections::HashMap<&'e str, u8>,
    ) -> Option<String> {
        match state.get(n).copied().unwrap_or(0) {
            2 => return None,
            1 => return Some(n.to_string()),
            _ => {}
        }
        state.insert(n, 1);
        if let Some(cs) = edges.get(n) {
            for c in cs {
                if let Some((k, _)) = edges.get_key_value(c.as_str()) {
                    if let Some(cycle) = dfs(k, edges, state) {
                        return Some(cycle);
                    }
                }
            }
        }
        state.insert(n, 2);
        None
    }
    for f in &program.fns {
        if !handle_fns.contains_key(&f.name) {
            continue;
        }
        if let Some(name) = dfs(f.name.as_str(), &edges, &mut state) {
            diags.push(unsupported(format!(
                "`fn {name}` 的句柄形参递归：递归的句柄形参函数未实现（未做 ✗）；\
                 单态化会在每个句柄实例上展开调用图，无法保证终止"
            )));
            return Err(diags);
        }
    }

    // ③ 重写 + 实例化
    let orig: std::collections::HashMap<String, zl_mir::ir::Fn> = program
        .fns
        .iter()
        .filter(|f| handle_fns.contains_key(&f.name))
        .map(|f| (f.name.clone(), f.clone()))
        .collect();
    let mut mono = HandleMono::new(&handle_fns, &periphs);

    // 非句柄函数（main 等）＋ **L2d：任务/停顿处理器体内的调用也参与重写**
    let mut out_fns: Vec<zl_mir::ir::Fn> = Vec::new();
    for f in &program.fns {
        if handle_fns.contains_key(&f.name) {
            continue;
        }
        let mut nf = f.clone();
        mono.stmts(&mut nf.body, None);
        out_fns.push(nf);
    }
    let mut out_tasks = program.tasks.clone();
    for task in &mut out_tasks {
        mono.stmts(&mut task.body, None);
    }
    let mut out_stalls = program.stalls.clone();
    for h in &mut out_stalls {
        mono.stmts(&mut h.body, None);
    }
    // 队列式实例化（体内调用别的句柄函数会继续入队）
    let mut instances_by_fn: std::collections::HashMap<String, Vec<(String, zl_mir::ir::Fn)>> =
        std::collections::HashMap::new();
    while let Some((fname, periphs_of_call)) = mono.pending.pop() {
        let Some(of) = orig.get(&fname) else {
            continue;
        };
        let positions = handle_fns[&fname].clone();
        let pnames: Vec<String> = positions.iter().map(|p| of.params[*p].0.clone()).collect();
        let mut nf = of.clone();
        let inst_name = hmono_instance_name(&fname, &periphs_of_call);
        nf.name = inst_name.clone();
        // 句柄形参从实例形参里去掉（**值形参保留、顺序不变**；返回值照抄）。
        nf.params = of
            .params
            .iter()
            .enumerate()
            .filter(|(i, _)| !positions.contains(i))
            .map(|(_, (n, t))| (n.clone(), *t))
            .collect();
        let pairs: Vec<(&str, &str)> = pnames
            .iter()
            .zip(periphs_of_call.iter())
            .map(|(p, q)| (p.as_str(), q.as_str()))
            .collect();
        mono.stmts(&mut nf.body, Some(&pairs));
        instances_by_fn
            .entry(fname.clone())
            .or_default()
            .push((inst_name, nf));
    }
    if !mono.diags.is_empty() {
        diags.extend(mono.diags);
        return Err(diags);
    }

    // ④ 组装：句柄函数原位置替换为它的实例（按**实例名**字典序 ⇒ 输出确定）
    for f in &program.fns {
        if handle_fns.contains_key(&f.name) {
            if let Some(mut list) = instances_by_fn.remove(&f.name) {
                list.sort_by(|a, b| a.0.cmp(&b.0));
                out_fns.extend(list.into_iter().map(|(_, nf)| nf));
            }
        }
    }

    // ⑤ 兜底：重写后仍残留句柄值 ⇒ 句柄被当值用/存数组/存记录/存 state
    for f in &out_fns {
        if let Some(h) = hmono_find_handle_stmts(&f.body) {
            diags.push(unsupported(format!(
                "句柄 `{h}` 作为值使用：本骨架只支持把句柄**作方法调用的接收者**或\
                 **作句柄形参的实参**；把句柄存进数组/记录/state、或当普通值返回/赋值未实现（未做 ✗）"
            )));
            break;
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }

    let mut p = program.clone();
    p.fns = out_fns;
    p.tasks = out_tasks;
    p.stalls = out_stalls;
    Ok(Some(p))
}

/// 把 MIR 下译成 8051 IR（失败时返回**全部**诊断，不只是第一条）。
pub fn lower(program: &Program, target: &LowerTarget) -> Result<ir::Program, Vec<Diagnostic>> {
    // **外设句柄形参 L1（task-125）**：按调用点的具体外设单态化；没有句柄形参函数时不复制程序。
    let mono_program = monomorphize_handle_params(program)?;
    let program: &Program = match &mono_program {
        Some(p) => p,
        None => program,
    };
    let mut lw = Lowerer {
        program,
        target: *target,
        diags: Vec::new(),
        globals: Vec::new(),
        seen: BTreeMap::new(),
        for_seq: 0,
        aux_seq: 0,
        loop_depth: 0,
        cur_fn: None,
        array_params: BTreeMap::new(),
        line_uart: None,
        bind_alias: BTreeMap::new(),
        pwm_init: Vec::new(),
        pwm_channels: Vec::new(),
        pwm_handle_channel: std::collections::BTreeMap::new(),
        pwm_init_channel_done: Vec::new(),
        pwm_group_done: false,
        pwm_group_hz: None,
        pwm_need_start: false,
        pwm_bkr: 0x80,
        pwm_cr1: 0x01,
        pwm_center_cms: None,
        adc_continuous: false,
        adc_init: Vec::new(),
        adc_mv_used: false,
        adc_bgv_declared: false,
        uart2_init: Vec::new(),
        adc_epwmt_init: Vec::new(),
        pwma_trigger_cfg: Vec::new(),
        cur_ret_union: None,
        i2c_ten_bit: false,
        uart_current: 1,
        uart_dedicated: Vec::new(),
        uart_12t: Vec::new(),
        uart1_mode: None,
        adc_epwmt: false,
        uart_rx_handles: Vec::new(),
        uart_rx_states: Vec::new(),
        uart_tx_handles: Vec::new(),
        uart_tx_states: Vec::new(),
        uart_prios: Vec::new(),
        adc_irq_handles: Vec::new(),
        adc_irq_setup: None,
        adc_irq_handle: None,
        adc_prio: None,
        adc_irq_count_used: false,
        pwm_irq_requested: false,
        pwm_cc_irq_requested: false,
        pwm_cc_handle: None,
        pwm_cc_channel: None,
        pwm_prio: None,
        adc_trigger_mmsa: 0x20,
        pwm_ccr_written: false,
        param_union_slots: BTreeMap::new(),
    };
    let out = lw.run();
    if lw.diags.is_empty() {
        Ok(out)
    } else {
        Err(lw.diags)
    }
}

fn unsupported(what: impl Into<String>) -> Diagnostic {
    Diagnostic::new("E8002")
        .arg("what", what.into())
        .note("zl-cgen-8051 的 ZL→8051 下译（docs/22 H3）")
}

/// 每实例的 UART 接收中断资源（task-199/206）：串口号、句柄、独立环 + head/tail 名。
#[derive(Clone, Debug)]
struct UartTxState {
    uart: u8,
    queue: String,
    head: String,
    tail: String,
    idle: String,
    /// `tx_dropped()` 被用到时才有：队列满丢弃计数的 u16 DATA 槽名（lazy 插桩）。
    drop: Option<String>,
}

#[derive(Clone, Debug)]
struct UartRxState {
    uart: u8,
    ring: String,
    head: String,
    tail: String,
    /// `rx_dropped()` 被用到时才有：环满覆盖计数的 u16 DATA 槽名（lazy 插桩）。
    drop: Option<String>,
}

struct Lowerer<'a> {
    program: &'a Program,
    target: LowerTarget,
    diags: Vec<Diagnostic>,
    globals: Vec<Global>,
    /// 已登记的变量（名字 → 类型），用于查重与 `Var` 的类型推断。
    seen: BTreeMap<String, Type>,
    /// `for` 下沉时给"上界临时变量"起唯一名字用。
    for_seq: u32,
    /// 隐藏变量（`console.read()` 的 flag/数据槽）起唯一名字用。
    aux_seq: u32,
    /// 当前处在第几层循环体里（`break`/`continue` 只能出现在循环体内）。
    ///
    /// HIR 已经查过一次（`crates/zl-hir/src/lib.rs` 的 `loop_depth`），这里**双保险**：
    /// 手写/构造出来的 MIR（或将来 MIR 直通路径）也要在这一层被点名，而不是漏到 emit
    /// 才由"循环栈为空"报一个更远的错。
    loop_depth: usize,
    /// 当前正在下译的函数名（`None`/`Some("main")` = main 上下文）。
    ///
    /// **命名空间隔离**：非 `main` 函数里的局部变量/形参在 IR 里统一加 `<函数名>$` 前缀，
    /// 避免两个函数的同名局部/形参撞车（8051 的局部是静态分配，不能真的重名共享）。
    cur_fn: Option<String>,
    /// 当前函数的**数组形参**：源码名 → `(元素类型, 长度)`。`array_base`/`let_array` 用它
    /// 判断 `buf[i]` 的 `buf` 是形参（不登记全局）还是局部数组。
    array_params: BTreeMap<String, (Type, u16)>,
    /// 用行缓冲 API（`take_line`/`rx_len`/`rx_dropped`）的串口句柄。
    ///
    /// 8051 后端只有**一组**行缓冲隐藏槽（UART1 单实例，见 `emit` 的 `RX_*` 常量）⇒ 两个
    /// 不同句柄都用行缓冲就点名（不静默共用一块缓冲）。
    line_uart: Option<String>,
    /// `match` 分支绑定名的**作用域别名**：MIR 里不同分支可以复用同一个绑定名
    /// （`Lux(v)` 与 `Small(v)` 类型不同），8051 的静态槽是平坦命名空间 ⇒ 每个分支的绑定
    /// 登记成唯一 IR 名字（`v__b<seq>`），分支体内引用通过这张表解析。
    bind_alias: BTreeMap<String, String>,
    /// PWM 的声明期初始化语句（`main` 开头插入；本批只支持**一个** PWM 外设/通道）。
    pwm_init: Vec<ir::Stmt>,
    /// **已用的 PWMA 通道号**（task-256 多通道，1..=4）：同一通道被两个句柄占用 ⇒ E8002。
    pwm_channels: Vec<u8>,
    /// 句柄 → 通道号（同一句柄的多次方法调用复用同一通道，不重复发初始化）。
    pwm_handle_channel: std::collections::BTreeMap<String, u8>,
    /// 已经发射过通道级初始化的通道（同一通道只发一次）。
    pwm_init_channel_done: Vec<u8>,
    /// PWMA 组级寄存器（`EAXFR`/`IOAUX`/`PSCR`/`ARR`）是否已发射（由第一条 PWM 初始化承担）。
    pwm_group_done: bool,
    /// 组级已采用的 `hz`（多句柄必须一致，否则 E8002）。
    pwm_group_hz: Option<u32>,
    /// 是否需要在 PWM 初始化末尾补一条 [`crate::ir::Stmt::PwmStart`]（出现通道 2/3/4 时为 true）。
    pwm_need_start: bool,
    /// 组级 `BKR`/`CR1` 立即数（`PwmStart` 用；通道 1 的 `PwmInit` 自带，不需要本项）。
    pwm_bkr: u8,
    pwm_cr1: u8,
    /// 当前正在下译的函数若是 **union 返回值**：它的静态返回槽
    /// `(tag 槽, Option<(payload 槽, 类型)>)`（task-174）。
    cur_ret_union: Option<(String, Option<(String, Type)>)>,
    /// 最近一次 `Uart.read()` 判别式对应的串口号（1/2）：决定下译成 `UartRead` 还是 `Uart2Read`。
    uart_current: u8,
    /// `Uart(baud_timer = 3|4)` 的（periph 名, 定时器号），由 MIR 注入的内部标记预扫描得到
    ///（task-188；用户语法写不出）。缺省/2 不出现。
    uart_dedicated: Vec<(String, u32)>,
    /// **`Uart(baud_12t = true)` 的实例号**（task-243/245）：MIR 注入内部标记
    /// `uart_12t（12T 波特率模式）` 预扫描结果（1..=4）。UART1 走 Timer1 模式 2 的 12T 行、
    /// UART2/3/4 走 Timer2/T3/T4 的 12T 行（§16.3.6 p.555、§16.4.3 p.560、§16.5.3 p.563、
    /// §16.6.3 p.566）；共享 Timer2 的实例必须同速（1T/12T 混用 ⇒ E8002）。
    uart_12t: Vec<u8>,
    /// **`Uart(mode = 0|2)` 的 UART1 模式号**（task-254）：MIR 注入内部标记
    /// `uart_mode0（模式0固定波特率）`/`uart_mode2（模式2固定波特率）` 预扫描结果。
    /// 模式 0/2 是固定波特率（`SYSclk/12` / `SYSclk/64`）、**不占用定时器**；只做 UART1
    /// （UART2/3/4 只有模式 0/1，未做 ✗）。缺省 `None` = 模式 1（旧产物不变）。
    uart1_mode: Option<u8>,
    /// `Adc(trigger = Pwm*)`（task-191/194）：MIR 注入的内部 `adc_trigger*` 标记预扫描置位。
    adc_epwmt: bool,
    /// `Uart(rx_interrupt = true)` 的（句柄名）列表：MIR 注入的 `uart_rx_isr` 标记预扫描收集。
    /// **实例身份由标记语句的 `handle` 字段携带**（不是靠顺序/计数），这是本任务正确性关键。
    uart_rx_handles: Vec<String>,
    /// 每实例的环形缓冲/head/tail（XDATA 32 B + DATA u8）；按句柄解析成 UART1~4 实例。
    uart_rx_states: Vec<UartRxState>,
    /// `Uart(tx_interrupt = true)` 的句柄（各注一条标记，handle 携带实例身份）。
    uart_tx_handles: Vec<String>,
    /// 每实例发送队列（XDATA 32 B）+ head/tail/idle（DATA u8）。
    uart_tx_states: Vec<UartTxState>,
    /// (UART 实例号, 优先级 0..=3)（task-217）。
    uart_prios: Vec<(u8, u8)>,
    /// **`Adc(irq = true)` 的句柄**（task-219b）：MIR 注入的内部标记 `adc_irq` 预扫描结果。
    adc_irq_handles: Vec<String>,
    /// 启用 ADC 中断模式时的 `adc_setup` 结果（脚/通道/`ADCCFG`）：排初始化 + 合成 ISR 用。
    adc_irq_setup: Option<((u8, u8), u8, u8)>,
    /// **已占用了 ADC 完成中断（002BH）的句柄名**（task-267 修 bug）：同一 `Adc(irq=true)`
    /// 句柄可以调用多个方法（`read()` / `read_mv()` / `irq_count()`…）；之前只看
    /// `adc_irq_setup.is_some()`，于是第二个方法会被误报成"多个 ADC 配了 irq"。
    adc_irq_handle: Option<String>,
    /// `Adc(irq_priority = N)` 预扫描结果（task-219b 续）；只在 `irq = true` 时合法。
    adc_prio: Option<u8>,
    /// **`Adc(irq = true)` 的程序是否用过 `read_mv()`（task-260）**：lazy 开关——只有用过才
    /// 声明校准槽 `__zl_adc_bgv` 并在初始化序列里插一次轮询 BGV 转换；没用过 ⇒ 产物不变。
    adc_mv_used: bool,
    /// 校准槽 `__zl_adc_bgv` 是否已声明（irq / continuous 两条路径共用，只声明一次）。
    adc_bgv_declared: bool,
    /// **程序是否用过 `AnalogIn.irq_count_reset()`（task-235）**：lazy 插桩开关 ——
    /// 只有用过的程序才分配 `__zl_adc_irqs`、并让 ADC ISR 每次转换完成把它 +1；
    /// 没用过 ⇒ ISR 字节与旧产物逐字节相同（与 `tx_dropped()`/`rx_dropped()` 同口径）。
    adc_irq_count_used: bool,
    /// `Pwm(irq = true)` 预扫描结果（task-219b 收尾）：PWM 更新中断。
    pwm_irq_requested: bool,
    /// **`Pwm(cc_irq = true)` 预扫描结果**（task-257）：PWMA **比较中断**；句柄 → 通道在
    /// `pwm_setup` 里回填（预扫描早于语句下译，那时还没有通道号）。
    pwm_cc_irq_requested: bool,
    /// `cc_irq = true` 的句柄（预扫描记下，`pwm_setup` 用它回填通道号）。
    pwm_cc_handle: Option<String>,
    /// `cc_irq` 的通道号（1..=4；由 `pwm_setup` 回填）。
    pwm_cc_channel: Option<u8>,
    /// `Pwm(irq_priority = N)` 预扫描结果（task-219b 收尾续）；只在 `irq = true` 时合法。
    pwm_prio: Option<u8>,
    /// `PWMA_CR2.MMSA[2:0]` 编码（`0x10/0x20/0x30/0x40…`；见 [`ir::Stmt::PwmaTriggerAdc`]）。
    adc_trigger_mmsa: u8,
    /// 程序是否通过 `Pwm.set()`/`set_raw()` 写过 CCR1（比较/OC1REF 触发的前置条件）。
    pwm_ccr_written: bool,
    /// `I2c(addr_bits = 10)`：MIR 在 `main` 开头注入的内部 `i2c10` 语句预扫描置位
    ///（task-178）；地址阶段走两字节 10 位协议。
    i2c_ten_bit: bool,
    /// `Adc(continuous = true)`：软件续转模式（task-170）；`adc_setup` 置位，
    /// 首次使用时把 [`ir::Stmt::AdcInitContinuous`] 放进 `adc_init`（用户语句前执行）。
    adc_continuous: bool,
    /// ADC 连续采样初始化语句（开电源+选通道+启动第一次转换）。
    adc_init: Vec<ir::Stmt>,
    /// UART2 初始化（`Uart2Init`，task-182）：`run()` 预扫描 `periph` 后放进 `main` 开头。
    uart2_init: Vec<ir::Stmt>,
    /// PWM 触发 ADC 的初始化（`ADC_CONTR=ADC_POWER|ADC_EPWMT|CHS`，在 PWM 初始化**之前**）。
    adc_epwmt_init: Vec<ir::Stmt>,
    /// PWM 侧 TRGO 配置（`PWMA_CR2.MMSA=010`，在 PWM 初始化**之后**）。
    pwma_trigger_cfg: Vec<ir::Stmt>,
    /// `Pwm(align = 2/3/4)`：MIR 在 `main` 开头注入的内部 `center` 初始化语句置位。
    /// 值 = `CMS[1:0]`（1/2/3 ⇒ CR1 的 B6:B5 = 01/10/11，手册 §22.7.4 印刷 p.811-812）；
    /// 之后的 `pwm_setup` 用对应 `CR1` 与 `PSCR+1 = SYSclk/(hz×200)`（三种中央对齐模式同口径）。
    pwm_center_cms: Option<u8>,
    /// 当前函数是 **union 形参**时：形参名 → 它在 IR 里的 tag/payload 槽
    ///（形参槽由 emit 按 `Function.params` 分配 ⇒ 这里**只登记不 declare**，避免重复分配）。
    param_union_slots: BTreeMap<String, (String, Option<(String, Type)>)>,
}

/// SPI 外设的配置结果：`(SPI_S, SPCTL 立即数, MOSI 脚, MISO 脚, SCLK 脚)`。
///
/// 单独起名是为了不让 [`Lowerer::spi_setup`] 的返回类型太长（clippy `type_complexity`）。
type SpiSetup = (u8, u8, (u8, u8), (u8, u8), (u8, u8));

/// SCLK 脚 → `(SPI_S, MOSI 脚, MISO 脚)`（手册 §20.1 印刷 p.713 的脚切换表）。
type SpiPinMap = (u8, (u8, u8), (u8, u8));

/// PWM 外设配置：`(脚, PS, PSCR, ARR, CCMR, CCER, ENO, BKR)`（task-123，手册 §22）。
/// PWM 通道 setup（task-256 多通道）：`(通道号, 正输出脚)`。
///
/// **PWMA 是单定时器四通道**（共用 `PSCR`/`ARR`/`CR1`/`BKR`）⇒ `lower` 只负责「句柄 → 通道」
/// 分配与组内仲裁（同 hz/同 align、通道不重复），组级/通道级寄存器的具体写入由
/// `emit` 的 `PwmGroupInit`/`PwmChannelInit`/`PwmStart` 按通道号查表完成。
type PwmSetup = (u8, (u8, u8));

impl<'a> Lowerer<'a> {
    fn run(&mut self) -> ir::Program {
        // **`Adc(trigger = Pwm)` 预扫描**（task-191）：MIR 在 `main` 开头注入内部
        // `adc_trigger（PWM 实时触发 ADC）` 标记；用户语法写不出。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for s in &main.body {
                if let Stmt::Expr(Expr::Periph { method, .. }) = s {
                    let mmsa = if method.starts_with("adc_trigger_cen") {
                        Some(0x10)
                    } else if method.starts_with("adc_trigger_compare") {
                        Some(0x30)
                    } else if method.starts_with("adc_trigger_oc1ref") {
                        Some(0x40)
                    } else if method.starts_with("adc_trigger_ocx") {
                        Some(0x50) // OC2REF：8051 未做（下面点名）
                    } else if method.starts_with("adc_trigger") {
                        Some(0x20) // 既有 `Pwm`：更新事件，产物不变
                    } else {
                        None
                    };
                    if let Some(mmsa) = mmsa {
                        self.adc_epwmt = true;
                        self.adc_trigger_mmsa = mmsa;
                    }
                }
            }
        }
        // **`Uart(rx_interrupt = true)` 预扫描**（task-199/206）：MIR 在 `main` 开头**按句柄**
        // 各注入一条内部标记 `uart_rx_isr（UART1 接收中断）`（method 串是固定串，但每条语句的
        // `handle` 字段携带**实例身份**）；预扫描按 handle 收集，绝不靠顺序/计数。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for s in &main.body {
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = s
                    && method.starts_with("uart_rx_isr")
                    && !self.uart_rx_handles.contains(handle)
                {
                    self.uart_rx_handles.push(handle.clone());
                }
            }
        }
        if !self.uart_rx_handles.is_empty() {
            self.prepare_uart_rx_isr();
        }
        // **`Uart(tx_interrupt = true)` 预扫描**（task-209）：同样**按 handle 收集**实例身份。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for s in &main.body {
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = s
                    && method.starts_with("uart_tx_isr")
                    && !self.uart_tx_handles.contains(handle)
                {
                    self.uart_tx_handles.push(handle.clone());
                }
            }
        }
        if !self.uart_tx_handles.is_empty() {
            self.prepare_uart_tx_isr();
        }
        // **`tx_dropped()` 预扫描（lazy 插桩，task-219b 收尾续）**：只有用户真的调用
        // `tx_dropped()` 的串口才在发送队列满时把计数 +1（其余程序产物逐字节不变）。
        let mut drop_handles: Vec<String> = Vec::new();
        for f in &self.program.fns {
            collect_method_handles(&f.body, "tx_dropped", &mut drop_handles);
        }
        let mut wants_tx_drop: Vec<u8> = Vec::new();
        for handle in &drop_handles {
            if let Some(p) = self.program.periphs.iter().find(|p| p.name == *handle)
                && let Some(u) = uart_number(p.pin)
                && self.uart_tx_states.iter().any(|st| st.uart == u)
                && !wants_tx_drop.contains(&u)
            {
                wants_tx_drop.push(u);
            }
        }
        for u in wants_tx_drop {
            let counter = format!("__zl_uart{u}_txdrop");
            self.declare(&counter, Type::U16);
            if let Some(st) = self.uart_tx_states.iter_mut().find(|st| st.uart == u) {
                st.drop = Some(counter);
            }
        }
        // **`rx_dropped()` 预扫描（lazy 插桩，task-219b 收尾续）**：只有用户真的调用过
        // `rx_dropped()` 的串口才在接收 ISR 里判"环满覆盖"并计数（其余程序 ISR 字节不变）。
        let mut drop_handles_rx: Vec<String> = Vec::new();
        for f in &self.program.fns {
            collect_method_handles(&f.body, "rx_dropped", &mut drop_handles_rx);
        }
        let mut wants_rx_drop: Vec<u8> = Vec::new();
        for handle in &drop_handles_rx {
            if let Some(p) = self.program.periphs.iter().find(|p| p.name == *handle)
                && let Some(u) = uart_number(p.pin)
                && self.uart_rx_states.iter().any(|st| st.uart == u)
                && !wants_rx_drop.contains(&u)
            {
                wants_rx_drop.push(u);
            }
        }
        for u in wants_rx_drop {
            let counter = format!("__zl_uart{u}_rxdrop");
            self.declare(&counter, Type::U16);
            if let Some(st) = self.uart_rx_states.iter_mut().find(|st| st.uart == u) {
                st.drop = Some(counter);
            }
        }
        // **`Adc(irq = true)` 预扫描**（task-219b）：按 handle 收集（与 UART 中断标记同口径）。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for s in &main.body {
                // **注意前缀冲突**：`adc_irq_priority` 也以 `adc_irq` 开头 ⇒ 这里必须用
                // 完整标记前缀 `adc_irq（`（带全角括号）区分，否则"只配优先级"会被误当
                // "开了中断"（真跑抓到过：`Adc(irq_priority = 2)` 会生成 ISR）。
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = s
                    && method.starts_with("adc_irq（")
                    && !self.adc_irq_handles.contains(handle)
                {
                    self.adc_irq_handles.push(handle.clone());
                }
            }
        }
        // **`Adc(irq_priority = N)` 预扫描**（task-219b 续）：按 handle 收集优先级。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for s in &main.body {
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = s
                    && method.starts_with("adc_irq_priority")
                    && let Some(n) = method
                        .split('=')
                        .nth(1)
                        .map(|x| x.trim_end_matches(|c: char| !c.is_ascii_digit()))
                        .and_then(|x| x.trim().parse::<u8>().ok())
                {
                    if self.adc_prio.is_some() {
                        self.diags.push(unsupported(
                            "ADC 的 `irq_priority` 被重复配置（同一中断源只能一个优先级）⇒ E8002",
                        ));
                    } else if self.adc_irq_handles.iter().any(|h| h == handle) {
                        self.adc_prio = Some(n.min(3));
                    } else {
                        self.diags.push(unsupported(
                            "`irq_priority` 只对配了 `irq = true` 的 ADC 有意义：没有中断就没有优先级 ⇒ E8002",
                        ));
                    }
                }
            }
        }
        // **`AnalogIn.irq_count()` / `irq_count_reset()` 预扫描（lazy 插桩，task-235/236）**：
        // 只有用户真的读/取走 ADC 中断计数的程序，ADC ISR 才维护 32 位计数槽
        // `__zl_adc_irqs`（其余程序 ISR 字节逐字节不变，与 `tx_dropped()`/`rx_dropped()` 同口径）。
        // **两个方法任一被用到**都要维护计数（peek 也要有东西可读）。
        let mut take_handles: Vec<String> = Vec::new();
        for f in &self.program.fns {
            collect_method_handles(&f.body, "irq_count", &mut take_handles);
            collect_method_handles(&f.body, "irq_count_reset", &mut take_handles);
        }
        for handle in &take_handles {
            if let Some(p) = self.program.periphs.iter().find(|p| p.name == *handle)
                && (p.kind.starts_with("Adc") || p.kind.starts_with("AnalogIn"))
            {
                self.adc_irq_count_used = true;
            }
        }
        // **`Uart(irq_priority = …)` 预扫描**（task-217）：按 handle 收集实例号+优先级。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for s in &main.body {
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = s
                    && method.starts_with("uart_irq_priority")
                    && let Some(n) = method
                        .split('=')
                        .nth(1)
                        .map(|x| x.trim_end_matches(|c: char| !c.is_ascii_digit()))
                        .and_then(|x| x.trim().parse::<u8>().ok())
                    && let Some(p) = self.program.periphs.iter().find(|p| p.name == *handle)
                    && let Some(u) = uart_number(p.pin)
                    && (1..=4).contains(&u)
                {
                    if self.uart_prios.iter().any(|(uu, _)| *uu == u) {
                        self.diags.push(unsupported(format!(
                            "UART{u} 的 `irq_priority` 被重复配置（同一中断源只能一个优先级）⇒ E8002"
                        )));
                    } else {
                        self.uart_prios.push((u, n.min(3)));
                    }
                }
            }
        }
        // **`Uart(baud_timer = 3|4)` 预扫描**（task-188）：MIR 在 `main` 开头注入内部标记
        // `uart_baud_timer（专用波特率定时器 = N）`；用户语法写不出它。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for s in &main.body {
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = s
                    && method.starts_with("uart_baud_timer")
                    && let Some(n) = method
                        .split('=')
                        .nth(1)
                        .map(|s| s.trim_end_matches(|c: char| !c.is_ascii_digit()))
                        .and_then(|s| s.trim().parse::<u32>().ok())
                {
                    self.uart_dedicated.push((handle.clone(), n));
                }
            }
        }
        // **`Uart(baud_12t = true)` 预扫描**（task-243/245）：MIR 注入内部标记
        // `uart_12t（12T 波特率模式）`；按引脚解析到 UART1~4 实例号。UART1 用 Timer1 模式 2 的
        // 12T 行、UART2/3/4 用 Timer2/T3/T4 的 12T 行；共享 Timer2 的实例必须同速（另查）。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for s in &main.body {
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = s
                    && method.starts_with("uart_12t")
                {
                    let Some(p) = self.program.periphs.iter().find(|p| p.name == *handle) else {
                        self.diags.push(unsupported(
                            "内部标记 `uart_12t` 的句柄找不到外设（下译期不变量）",
                        ));
                        continue;
                    };
                    let Some(u) = uart_number(p.pin) else {
                        self.diags.push(unsupported(format!(
                            "`{handle}(baud_12t = true)`：引脚 P{:?} 不是本批支持的 UART 脚组",
                            p.pin
                        )));
                        continue;
                    };
                    if !(1..=4).contains(&u) {
                        self.diags.push(unsupported(format!(
                            "`{handle}(baud_12t = true)`：串口实例 UART{u} 不支持（只做 UART1~4）"
                        )));
                        continue;
                    }
                    if !self.uart_12t.contains(&u) {
                        self.uart_12t.push(u);
                    }
                }
            }
        }
        // **`Uart(mode = 0|2)` 预扫描**（task-254）：MIR 注入内部标记
        // `uart_mode0（模式0固定波特率）`/`uart_mode2（模式2固定波特率）`，按引脚解析实例号。
        // 本批只做 **UART1**（UART2/3/4 只有模式 0/1，未做 ✗）⇒ 其它实例 E8002 点名。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for s in &main.body {
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = s
                    && (method.starts_with("uart_mode0") || method.starts_with("uart_mode2"))
                {
                    let mode = if method.starts_with("uart_mode0") {
                        0u8
                    } else {
                        2u8
                    };
                    let Some(p) = self.program.periphs.iter().find(|p| p.name == *handle) else {
                        self.diags.push(unsupported(
                            "内部标记 `uart_mode0/uart_mode2` 的句柄找不到外设（下译期不变量）",
                        ));
                        continue;
                    };
                    let Some(u) = uart_number(p.pin) else {
                        self.diags.push(unsupported(format!(
                            "`{handle}(mode = {mode})`：引脚 P{:?} 不是本批支持的 UART 脚组",
                            p.pin
                        )));
                        continue;
                    };
                    if u != 1 {
                        self.diags.push(unsupported(format!(
                            "`{handle}(mode = {mode})`：固定波特率模式本批只做 UART1；\
                             串口实例 UART{u} 未做 ✗（UART2/3/4 只有模式 0/1）"
                        )));
                        continue;
                    }
                    if let Some(prev) = self.uart1_mode
                        && prev != mode
                    {
                        self.diags.push(unsupported(format!(
                            "UART1 同时配了 `mode = {prev}` 与 `mode = {mode}`（两个句柄/两处配置）：\
                             一个串口只能有一个工作模式"
                        )));
                    }
                    self.uart1_mode = Some(mode);
                }
            }
        }
        // **`I2c(addr_bits = 10)` 预扫描**（task-178）：MIR 在 `main` 开头注入内部
        // `i2c10（10 位地址 addr_bits=10）` 语句；用户语法写不出它。看到它就启用 10 位地址阶段。
        if self
            .program
            .fns
            .iter()
            .find(|f| f.name == "main")
            .is_some_and(|f| {
                f.body.iter().any(|s| {
                    matches!(
                        s,
                        Stmt::Expr(Expr::Periph { method, .. }) if method.starts_with("i2c10")
                    )
                })
            })
        {
            self.i2c_ten_bit = true;
        }
        // 顶层形状：一个 `main` ＋ 任意用户函数 ＋ 可选一个 every；
        // 中断/事件处理器仍点名（向量表未做）。
        if !self.program.irqs.is_empty() {
            self.diags.push(unsupported(
                "`interrupt` 处理器（本批只有 `every` 的 Timer0 中断）",
            ));
        }
        if !self.program.handlers.is_empty() {
            self.diags.push(unsupported("事件处理器"));
        }
        if self.program.tasks.len() > 1 {
            self.diags.push(unsupported(format!(
                "多个 `every` 任务（{} 个；8051 只有一个 Timer0 中断可用）",
                self.program.tasks.len()
            )));
        }
        if self.program.tasks.first().is_some_and(|t| t.oneshot) {
            self.diags
                .push(unsupported("`after` 一次性任务（本批只做周期任务）"));
        }

        // **UART2 初始化预扫描**（task-182）：单 UART 实例 + Timer2 波特率重装值。
        self.prepare_uart_instances();
        // state 字段 → 全局变量。
        //
        // **数组（L0/L3）**：`state S = { buf: u8[4] = 0 }` 的 MIR 是
        // `StateField { ty: Ty::Array(idx), init }`（`init` 零初值 = `Scalar(Int(0))`，
        // 数组字面量初值 = `Init::ArrayLit`）。元素类型本轮只做 **u8**（4 字节元素要按
        // 元素宽度做地址乘，未做 ⇒ 点名）。
        //
        // **非零初值**：8051 没有 `.data` 段、也没有启动代码替我们写初值（上电 RAM 内容
        // 手册没写清）⇒ 非零初值由 `main` 开头**逐字段写回**（数组逐元素 `IndexAssign`）。
        // **零初值不落代码**（不依赖"上电是 0"）：程序要自己先写后读，口径见模块头/报告。
        let mut state_init: Vec<ir::Stmt> = Vec::new();
        for f in &self.program.state {
            let name = format!("state_{}", f.name);
            if let Ty::Array(idx) = f.ty {
                let Some(def) = self.program.array(idx) else {
                    self.diags.push(unsupported(format!(
                        "state 数组 `{}` 的数组定义未知（下译期不变量）",
                        f.name
                    )));
                    continue;
                };
                let Some(elem) = ty_of(def.elem) else {
                    self.diags.push(unsupported(format!(
                        "state 数组 `{}` 的元素类型 `{}`（8051 的元素只做 u8/u16/u32；`bool` 按 u8，\
                         `i32`/`u64`/记录/浮点等点名未做）",
                        f.name,
                        ty_name(def.elem)
                    )));
                    continue;
                };
                let Some(len) = self.array_len(&f.name, def.len) else {
                    continue;
                };
                self.declare_array(&name, elem, len);
                self.array_init_stmts(&name, elem, len, &f.init, &mut state_init);
                continue;
            }
            if let Ty::Union(idx) = f.ty {
                // **L4 `state` 字段是 union**（task-145）：与局部 union 同布局
                // （`state_<字段>` tag ＋ `state_<字段>__pl` payload；tag-only union 不分配 payload）。
                let tag = format!("state_{}", f.name);
                self.declare(&tag, Type::U8);
                let plty = if self.union_has_payload(idx) {
                    self.union_payload_ty(idx)
                } else {
                    None
                };
                if let Some(plty) = plty {
                    self.declare(&format!("{tag}__pl"), plty);
                }
                // 初值：MIR 的 `Init` 只有 `Variant(下标)`（**不带载荷值**）与零标量。
                match &f.init {
                    Init::Scalar(Const::Int(0)) => {} // 零初值不落代码（既有一致口径）
                    Init::Variant(v) => {
                        let variant_has_payload = self
                            .program
                            .union(idx)
                            .and_then(|u| u.variants.get(*v as usize))
                            .is_some_and(|var| var.payload.is_some());
                        if variant_has_payload {
                            self.diags.push(unsupported(format!(
                                "`state.{}` 的 union 初值带载荷（变体 #{}）：MIR `Init::Variant` \
                                 不携带载荷值，8051 只做无载荷变体初值（带载荷初值请在 `main` 里显式赋值）",
                                f.name, v
                            )));
                        } else {
                            state_init.push(ir::Stmt::Assign {
                                name: tag,
                                value: ir::Expr::U8(*v as u8),
                            });
                        }
                    }
                    _ => {
                        self.diags.push(unsupported(format!(
                            "`state.{}` 的 union 初值形态（8051 只做零值 / 无载荷变体初值）",
                            f.name
                        )));
                    }
                }
                continue;
            }
            let Some(ty) = ty_of(f.ty) else {
                self.diags.push(unsupported(format!(
                    "state 字段 `{}` 的类型 `{}`（8051 只做 u8/u16/u32）",
                    f.name,
                    ty_name(f.ty)
                )));
                continue;
            };
            self.declare(&name, ty);
            self.scalar_init_stmt(&name, ty, &f.init, &mut state_init);
        }

        // **先下译用户函数**（main 里调用它们时只要名字，顺序无关）；每个函数有自己
        // 的命名空间与形参表。
        let mut ir_fns: Vec<ir::Function> = Vec::new();
        for f in &self.program.fns {
            if f.name == "main" {
                continue;
            }
            if let Some(fun) = self.lower_function(f) {
                ir_fns.push(fun);
            }
        }
        // **UART1~4 接收中断 ISR**（task-199/206）：每实例合成一个内部函数（用户语法写不出，
        // 函数名 `__zl_uartN_rx_isr` 携带实例号）；emit 在 0023H/0043H/008BH/0093H 放
        // `LJMP isr_uartN` 并按中断包装（现场保存 + RETI）发射。
        for u in 1..=4u8 {
            let rx = self
                .uart_rx_states
                .iter()
                .find(|s| s.uart == u)
                .map(|s| (s.ring.clone(), s.head.clone()));
            let rx_drop = self
                .uart_rx_states
                .iter()
                .find(|s| s.uart == u)
                .and_then(|s| s.drop.clone().map(|c| (s.tail.clone(), c)));
            let tx = self.uart_tx_states.iter().find(|s| s.uart == u).map(|s| {
                (
                    s.queue.clone(),
                    s.head.clone(),
                    s.tail.clone(),
                    s.idle.clone(),
                )
            });
            if rx.is_none() && tx.is_none() {
                continue;
            }
            ir_fns.push(ir::Function {
                name: crate::emit::uart_isr_fn_name(u),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: vec![ir::Stmt::UartIsr {
                    uart: u,
                    rx,
                    tx,
                    rx_drop,
                }],
            });
        }

        let main_body = match self.program.fns.iter().find(|f| f.name == "main") {
            Some(f) => {
                if !f.params.is_empty() {
                    self.diags
                        .push(unsupported("`fn main` 有形参（8051 入口没有调用者传参）"));
                }
                if f.ret != Ty::Void {
                    self.diags
                        .push(unsupported("`fn main` 有返回值（8051 入口没有返回值）"));
                }
                f.body.clone()
            }
            None => {
                self.diags.push(unsupported("程序里没有 `fn main`"));
                Vec::new()
            }
        };

        // **`Pwm(irq = true)` 预扫描**（task-219b 收尾）：PWM 更新中断。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for st in &main.body {
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = st
                    && method.starts_with("pwm_irq（")
                {
                    let Some(p) = self.program.periphs.iter().find(|p| p.name == *handle) else {
                        self.diags.push(unsupported(
                            "内部标记 `pwm_irq` 的句柄找不到外设（下译期不变量）",
                        ));
                        continue;
                    };
                    // `Pwm` 与 `PwmPair` 都映射到 **PWMA 更新中断**（PwmPair 在 8051 是
                    // PWMA 通道 1 的 PWM1P/PWM1N 互补输出）；**共用同一条向量 00D3H 与同一个
                    // 计数器** ⇒ 同一程序只允许**一个**实例开 `irq`，否则 E8002 点名。
                    if p.kind.starts_with("Pwm") {
                        if self.pwm_irq_requested {
                            self.diags.push(unsupported(format!(
                                "`{handle}(irq = true)`：本批只做**单实例** PWM 更新中断\
                                 （`Pwm` 与 `PwmPair` 共用 PWMA 向量 00D3H 与同一个 32 位计数，\
                                 同一程序开两个会互相抢计数）⇒ E8002"
                            )));
                        } else {
                            self.pwm_irq_requested = true;
                        }
                    } else {
                        self.diags.push(unsupported(format!(
                            "`{handle}` 的 kind `{}` 不支持 PWM 中断",
                            p.kind
                        )));
                    }
                }
            }
        }

        // **`Pwm(cc_irq = true)` 预扫描**（task-257）：PWMA 比较中断。句柄先记下，通道号在
        // `pwm_setup`（语句下译）里回填；与更新中断共用向量 00D3H ⇒ 二者互斥。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for st in &main.body {
                if let Stmt::Expr(Expr::Periph { handle, method, .. }) = st
                    && method.starts_with("pwm_cc_irq（")
                {
                    let Some(p) = self.program.periphs.iter().find(|p| p.name == *handle) else {
                        self.diags.push(unsupported(
                            "内部标记 `pwm_cc_irq` 的句柄找不到外设（下译期不变量）",
                        ));
                        continue;
                    };
                    if p.kind != "Pwm" {
                        self.diags.push(unsupported(format!(
                            "`{handle}(cc_irq = true)`：PWMA 比较中断本批只做单路 `Pwm`\
                             （kind 是 `{}`）",
                            p.kind
                        )));
                    } else if self.pwm_irq_requested {
                        self.diags.push(unsupported(format!(
                            "`{handle}(cc_irq = true)` 与另一个 `Pwm(irq = true)` 同时存在：\
                             两者共用 PWMA 向量 00D3H 与同一个计数 ⇒ 本批二选一"
                        )));
                    } else if self.pwm_cc_irq_requested
                        && self.pwm_cc_handle.as_deref() != Some(handle.as_str())
                    {
                        self.diags.push(unsupported(format!(
                            "`Pwm(cc_irq = true)` 本批只做**单实例**（已用句柄 `{}`，这里又用 `{handle}`）\
                             ⇒ E8002",
                            self.pwm_cc_handle.clone().unwrap_or_default()
                        )));
                    } else {
                        self.pwm_cc_irq_requested = true;
                        self.pwm_cc_handle = Some(handle.clone());
                    }
                }
            }
        }
        // **`Pwm(irq_priority = N)` 预扫描**（task-219b 收尾续）：PWM 更新中断的静态优先级。
        if let Some(main) = self.program.fns.iter().find(|f| f.name == "main") {
            for st in &main.body {
                if let Stmt::Expr(Expr::Periph { method, .. }) = st
                    && method.starts_with("pwm_irq_priority")
                    && let Some(n) = method
                        .split('=')
                        .nth(1)
                        .map(|x| x.trim_end_matches(|c: char| !c.is_ascii_digit()))
                        .and_then(|x| x.trim().parse::<u8>().ok())
                {
                    if self.pwm_prio.is_some() {
                        self.diags.push(unsupported(
                            "PWM 的 `irq_priority` 被重复配置（同一中断源只能一个优先级）⇒ E8002",
                        ));
                    } else if self.pwm_irq_requested || self.pwm_cc_irq_requested {
                        self.pwm_prio = Some(n.min(3));
                    } else {
                        self.diags.push(unsupported(
                            "`irq_priority` 只对配了 `irq = true` 的 PWM 有意义：没有中断就没有优先级 ⇒ E8002",
                        ));
                    }
                }
            }
        }

        // **I/O 模式初始化**（L2）：手册 §10 印刷 p.324 明确「除 P3.0/P3.1 外，其余所有 I/O
        // 上电后都是高阻输入，用户在使用 IO 口前必须先设置 IO 口模式」⇒ 输入类外设的
        // `PnM1/PnM0` 必须在任何读写之前显式配置（不能依赖复位值）。
        // 放在 `main` 的**最前面**：`emit` 的硬件初始化（GPIO 推挽 / UART / Timer0）先跑，
        // 这里再逐脚补模式；两者都按位 `ORL`/`ANL`，不会互相清掉别的脚。
        let io_init = self.io_init();
        // 先把所有 let 收集成静态分配（后端没有栈帧），再下译语句。
        self.cur_fn = Some("main".to_string());
        let main_stmts = self.stmts(&main_body);
        self.cur_fn = None;
        // **`Adc(irq = true)`（task-219b）**：声明隐藏结果槽/就绪标志、把 ADC 中断初始化排到
        // 用户语句前、并合成内部 ISR 函数（`__zl_adc_isr`，emit 在 002BH 放 `LJMP isr_adc`
        // 并按中断包装发射：清 ADC_FLAG → 读结果 → 置就绪 → 重写 ADC_START 续转）。
        let mut main_irq_prio: Option<u8> = None;
        // **`Pwm(irq = true)`（task-219b 收尾）**：声明 32 位隐藏计数、把 PWM 更新中断初始化
        // 排到 PWM 初始化之后（`pwm_init` 在下面才被搬进 `main_all`）、合成内部 ISR 函数
        //（`__zl_pwm_isr`，emit 在 00D3H 放 `LJMP isr_pwm` 并按中断包装发射：写 0 清 UIF →
        // 32 位计数 +1 → RETI）。
        // **多通道总闸（task-256）**：出现通道 2/3/4 时，在通道初始化之后、开中断之前补
        // `PwmStart`（`BKR.MOE` + `EGR.UG` + `CR1.CEN`）；只有通道 1 的程序不发（`PwmInit`
        // 自带这些写入 ⇒ 单通道产物逐字节不变）。
        if self.pwm_need_start {
            self.pwm_init.push(ir::Stmt::PwmStart {
                bkr: self.pwm_bkr,
                cr1: self.pwm_cr1,
            });
            self.pwm_need_start = false;
        }
        if self.pwm_irq_requested {
            self.declare("__zl_pwm_irqs", ir::Type::U32);
            self.pwm_init.push(ir::Stmt::PwmIrqInit);
            if let Some(prio) = self.pwm_prio {
                self.pwm_init.push(ir::Stmt::PwmIrqPriority { prio });
            }
            ir_fns.push(ir::Function {
                name: crate::emit::PWM_ISR_FN.to_string(),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: Vec::new(),
            });
        }
        // **`Pwm(cc_irq = true)`（task-257）**：PWMA 比较中断——通道号在语句下译时由
        // `pwm_setup` 回填；与更新中断共用向量 00D3H 与计数器 `__zl_pwm_irqs`
        //（`irq_count()`/`irq_count_reset()` 读同一个计数）。
        if self.pwm_cc_irq_requested {
            match self.pwm_cc_channel {
                None => self.diags.push(unsupported(
                    "`Pwm(cc_irq = true)` 的通道号未解析（句柄没有可用的 PWM 输出脚/初始化；\
                     下译期不变量）⇒ 未生成比较中断 ISR",
                )),
                Some(channel) => {
                    self.declare("__zl_pwm_irqs", ir::Type::U32);
                    self.pwm_init.push(ir::Stmt::PwmCcIrqInit { channel });
                    if let Some(prio) = self.pwm_prio {
                        self.pwm_init.push(ir::Stmt::PwmIrqPriority { prio });
                    }
                    ir_fns.push(ir::Function {
                        name: crate::emit::PWM_CC_ISR_FN.to_string(),
                        params: Vec::new(),
                        ret: None,
                        ret_union: None,
                        body: vec![ir::Stmt::PwmCcIsr { channel }],
                    });
                }
            }
        }
        if let Some(setup) = self.adc_irq_setup {
            let (pin, channel, adccfg) = setup;
            self.declare("__zl_adc_latest", ir::Type::U16);
            self.declare("__zl_adc_ready", ir::Type::U8);
            // **lazy**（task-235）：只有真的取走计数才维护 32 位计数槽，否则 ISR 字节不变。
            if self.adc_irq_count_used {
                self.declare("__zl_adc_irqs", ir::Type::U32);
            }
            // **`read_mv()` 的校准（task-260）**：只有用过 `read_mv()` 才在校准槽 + 一次
            // **轮询**的 BGV（通道 15）转换（必须在开中断之前：ISR 一开就会抢着续转目标通道）。
            if self.adc_mv_used {
                self.adc_init.push(ir::Stmt::AdcMvCalib { adccfg });
            }
            self.adc_init.push(ir::Stmt::AdcIrqInit {
                pin,
                channel,
                adccfg,
            });
            if let Some(prio) = self.adc_prio {
                main_irq_prio = Some(prio);
            }
            ir_fns.push(ir::Function {
                name: crate::emit::ADC_ISR_FN.to_string(),
                params: Vec::new(),
                ret: None,
                ret_union: None,
                body: Vec::new(),
            });
            if let Some(prio) = main_irq_prio {
                self.adc_init.push(ir::Stmt::AdcIrqPriority { prio });
            }
        }
        // PWM 触发 ADC（task-191）：校验单 ADC/单 PWMA 单通道 PWM，并把 TRGO 配置排到 PWM 初始化后。
        self.prepare_adc_trigger();
        let timer0 = self.timer0();
        let uart1_baud = self.uart1_baud();

        // 顺序：**非零初值写回 → I/O 模式配置 → 用户语句**（初值先落地，别的初始化
        // 不该看见"半初始化"的 `state`）。
        let mut main_all = state_init;
        main_all.extend(io_init);
        // PWM 触发 ADC（task-191）：**先**开 ADC 电源 + EPWMT + 选通道（官方范例顺序，
        // §22.8.18 印刷 p.877-878），再配置 PWM/TRGO。
        main_all.extend(std::mem::take(&mut self.adc_epwmt_init));
        // PWM 声明期初始化（PWMA 时钟/ARR/通道/使能）：在任何用户语句之前。
        main_all.extend(std::mem::take(&mut self.pwm_init));
        // PWM 侧 TRGO 选择（PWMA_CR2.MMSA=010 更新事件）：必须在 PWM 初始化之后。
        main_all.extend(std::mem::take(&mut self.pwma_trigger_cfg));
        // ADC 连续采样初始化（task-170）：开电源+选通道+启动第一次转换，在用户语句前。
        main_all.extend(std::mem::take(&mut self.adc_init));
        // UART2 初始化（task-182）：S2CON/Timer2 波特率/引脚，用户语句前。
        main_all.extend(std::mem::take(&mut self.uart2_init));
        // 接收中断：每实例环形缓冲 head/tail 清零 + 对应 IE/IE2 使能位（用户语句前）。
        for st in &self.uart_rx_states {
            main_all.push(ir::Stmt::UartRingInit {
                uart: st.uart,
                ring: st.ring.clone(),
                head: st.head.clone(),
                tail: st.tail.clone(),
            });
        }
        for st in &self.uart_tx_states {
            main_all.push(ir::Stmt::UartTxInit {
                uart: st.uart,
                queue: st.queue.clone(),
                head: st.head.clone(),
                tail: st.tail.clone(),
                idle: st.idle.clone(),
            });
        }

        for (u, prio) in &self.uart_prios {
            main_all.push(ir::Stmt::UartIrqPriority {
                uart: *u,
                prio: *prio,
            });
        }
        // **`every … priority N`**（task-219a）：`IP/IPH.B1 = PT0/PT0H`（§12.4 p.375）。
        // 8051 只支持一个 `every` 任务（多个已 E8002），所以只需查第一个任务。
        if let Some(task) = self.program.tasks.first() {
            if let Some(&prio) = self.program.task_irq_priority.get(&task.name) {
                if prio != 0 {
                    main_all.push(ir::Stmt::Timer0IrqPriority { prio });
                }
            }
        }
        main_all.extend(main_stmts);

        // 调用图检查：递归/重入、中断与主循环共用函数、硬件栈深度预算。
        self.check_call_graph(&ir_fns, timer0.as_ref());

        ir::Program {
            globals: std::mem::take(&mut self.globals),
            fns: ir_fns,
            main: main_all,
            timer0,
            clock_hz: self.target.clock_hz,
            uart1_baud,
            uart1_12t: self.uart_12t.contains(&1),
            uart1_mode: self.uart1_mode.unwrap_or(1),
        }
    }

    /// **调用图检查**（8051 没有栈帧/重入，这几条是硬约束）：
    ///
    /// 1. **递归/环**：任何调用环（直接/间接递归）⇒ `E8002` —— 形参槽/局部变量都是
    ///    固定地址，第二次进入会覆盖第一次的现场；
    /// 2. **中断 vs 主循环共用函数**：Timer0 ISR 一旦中断在"主循环调用链"里的某个函数，
    ///    ISR 再调同一个函数就是**重入**（同样覆盖静态现场）⇒ `E8002`；
    /// 3. **硬件栈预算**：每次 `LCALL` 压 2 字节返回地址，栈从 `SP=07H` 向上长；用户 DATA
    ///    从 `30H` 起 ⇒ 可用 41 字节。ISR 若存在，最坏还要压 `ACC/PSW`＋16 B 临时槽＋
    ///    `R6/R7`＋`DPTR`＋`R0` ≈ 23 B ⇒ 主循环 + ISR 的**调用深度**各只留 ≤ 9 层
    ///    （无 ISR 时 ≤ 20 层）。超了 `E8002`，不赌真板栈不撞数据区。
    fn check_call_graph(&mut self, fns: &[ir::Function], timer0: Option<&ir::Timer0>) {
        use std::collections::{BTreeMap, BTreeSet};
        fn callees(stmts: &[ir::Stmt], out: &mut BTreeSet<String>) {
            for s in stmts {
                match s {
                    ir::Stmt::Call { name, .. } | ir::Stmt::CallAssign { name, .. } => {
                        out.insert(name.clone());
                    }
                    ir::Stmt::If {
                        then, otherwise, ..
                    } => {
                        callees(then, out);
                        callees(otherwise, out);
                    }
                    ir::Stmt::While { body, .. } | ir::Stmt::LoopForever { body } => {
                        callees(body, out)
                    }
                    _ => {}
                }
            }
        }
        let mut graph: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for f in fns {
            let mut set = BTreeSet::new();
            callees(&f.body, &mut set);
            graph.insert(f.name.clone(), set);
        }
        // 环检测（DFS 三色）。
        #[derive(Clone, Copy, PartialEq)]
        enum Color {
            White,
            Grey,
            Black,
        }
        fn dfs(
            node: &str,
            graph: &BTreeMap<String, BTreeSet<String>>,
            color: &mut BTreeMap<String, Color>,
            stack: &mut Vec<String>,
            hits: &mut Vec<String>,
        ) {
            color.insert(node.to_string(), Color::Grey);
            stack.push(node.to_string());
            if let Some(next) = graph.get(node) {
                for n in next {
                    match color.get(n).copied().unwrap_or(Color::White) {
                        Color::White => dfs(n, graph, color, stack, hits),
                        Color::Grey => {
                            let at = stack.iter().position(|x| x == n).unwrap_or(0);
                            hits.push(stack[at..].join(" → ") + " → " + n);
                        }
                        Color::Black => {}
                    }
                }
            }
            stack.pop();
            color.insert(node.to_string(), Color::Black);
        }
        let mut color: BTreeMap<String, Color> =
            graph.keys().map(|k| (k.clone(), Color::White)).collect();
        let mut cycles: Vec<String> = Vec::new();
        for n in graph.keys() {
            if color.get(n).copied().unwrap_or(Color::White) == Color::White {
                let mut stack = Vec::new();
                dfs(n, &graph, &mut color, &mut stack, &mut cycles);
            }
        }
        if !cycles.is_empty() {
            self.diags.push(unsupported(format!(
                "递归/可重入调用 {}（8051 的形参槽/局部变量是静态的固定地址，\
                 没有栈帧 ⇒ 递归会覆盖现场；改成迭代或复制一份函数）",
                cycles.join("；")
            )));
        }

        // 可达集 + 最大调用深度。
        fn reach_depth(
            roots: &[String],
            graph: &BTreeMap<String, BTreeSet<String>>,
            depth_cap: usize,
        ) -> (BTreeSet<String>, usize) {
            let mut seen = BTreeSet::new();
            let mut maxd = 0usize;
            let mut stack: Vec<(String, usize)> =
                roots.iter().map(|r| (r.clone(), 1usize)).collect();
            while let Some((n, d)) = stack.pop() {
                if d > depth_cap {
                    maxd = maxd.max(d);
                    continue;
                }
                if !seen.insert(n.clone()) {
                    maxd = maxd.max(d);
                    continue;
                }
                maxd = maxd.max(d);
                if let Some(next) = graph.get(&n) {
                    for m in next {
                        stack.push((m.clone(), d + 1));
                    }
                }
            }
            (seen, maxd)
        }
        let main_roots = vec!["main".to_string()];
        let (main_reach, depth_main) = reach_depth(&main_roots, &graph, 64);
        let (isr_reach, depth_isr) = match timer0 {
            Some(t) => {
                let mut roots = BTreeSet::new();
                callees(&t.body, &mut roots);
                let roots: Vec<String> = roots.into_iter().collect();
                reach_depth(&roots, &graph, 64)
            }
            None => (BTreeSet::new(), 0),
        };
        // 主循环可达集里的"调用链函数"（main 自身除外）。ISR 调同名函数 = 重入。
        let shared: Vec<&String> = isr_reach
            .intersection(&main_reach)
            .filter(|n| n.as_str() != "main")
            .collect();
        if !shared.is_empty() {
            self.diags.push(unsupported(format!(
                "Timer0 中断与主循环共用函数 {}（ISR 可能打断主循环在该函数里的执行 ⇒ \
                 重入覆盖静态现场）；请让 ISR 只调主循环不用的函数",
                shared
                    .iter()
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>()
                    .join("、")
            )));
        }
        // 栈预算：41 B = 0x30（用户 DATA 起点）− 0x07（复位 SP）。
        let isr_push = if timer0.is_some() { 23 } else { 0 };
        let budget_bytes = 41usize.saturating_sub(isr_push);
        let need = 2 * (depth_main.max(depth_isr.max(if timer0.is_some() { 1 } else { 0 })));
        if need > budget_bytes {
            self.diags.push(unsupported(format!(
                "调用链太深（主循环最深 {depth_main} 层、ISR 最深 {depth_isr} 层）：每次 `LCALL` \
                 压 2 B 返回地址，硬件栈 07H..2FH 共 41 B，ISR 最坏还要 23 B \
                 ⇒ 可用 {} B；请把调用链压到 ≤ {} 层",
                budget_bytes,
                budget_bytes / 2
            )));
        }
    }

    /// 非 `main` 函数的局部/形参在 IR 里的名字：`<函数名>$<原名>`（命名空间隔离）。
    fn local_name(&self, name: &str) -> String {
        if let Some(alias) = self.bind_alias.get(name) {
            return alias.clone();
        }
        match &self.cur_fn {
            Some(f) if f != "main" => format!("{f}${name}"),
            _ => name.to_string(),
        }
    }

    /// 把 MIR 的 `Fn` 下译成 [`ir::Function`]（`main` 之外的用户函数）。
    ///
    /// **静态帧模型**：形参槽/返回值槽/局部变量都是固定地址（`emit` 分配），
    /// 没有栈帧、没有重入 —— 递归由 [`Lowerer::check_call_graph`] 点名禁止。
    fn lower_function(&mut self, f: &zl_mir::ir::Fn) -> Option<ir::Function> {
        self.cur_fn = Some(f.name.clone());
        self.array_params.clear();
        self.param_union_slots.clear();
        let mut params: Vec<ir::Param> = Vec::new();
        for (name, ty) in &f.params {
            // **L2 union 形参**（task-145）：形参占 **tag + payload 连续两个静态形参槽**
            //（无载荷 union 只占 1 个 tag 槽）；调用点由 `lower_call` 整块复制。
            if let Ty::Union(idx) = ty {
                let tag = format!("{}${name}", f.name);
                params.push(ir::Param {
                    name: tag.clone(),
                    kind: ir::ParamKind::Scalar(Type::U8),
                });
                let payload = if self.union_has_payload(*idx) {
                    let Some(plty) = self.union_payload_ty(*idx) else {
                        continue;
                    };
                    let pl = format!("{}${name}__pl", f.name);
                    params.push(ir::Param {
                        name: pl.clone(),
                        kind: ir::ParamKind::Scalar(plty),
                    });
                    Some((pl, plty))
                } else {
                    None
                };
                self.param_union_slots.insert(name.clone(), (tag, payload));
                continue;
            }
            let kind = match ty {
                Ty::Array(idx) => {
                    let Some(def) = self.program.array(*idx) else {
                        self.diags.push(unsupported(format!(
                            "函数 `{}` 的数组形参 `{name}` 的数组定义未知（下译期不变量）",
                            f.name
                        )));
                        continue;
                    };
                    // 数组形参只做 `u8[N]` 缓冲（`inout u8[]` 的落地形态；多字节元素要
                    // 按元素宽度传长度/基址，未做）。
                    if def.elem != Ty::U8 {
                        self.diags.push(unsupported(format!(
                            "函数 `{}` 的数组形参 `{name}` 的元素类型 `{}`（8051 只做 `u8[N]` 缓冲）",
                            f.name,
                            ty_name(def.elem)
                        )));
                        continue;
                    }
                    let Some(len) = self.array_len(name, def.len) else {
                        continue;
                    };
                    self.array_params.insert(name.clone(), (Type::U8, len));
                    ir::Param {
                        name: format!("{}${name}", f.name),
                        kind: ir::ParamKind::Array {
                            elem: Type::U8,
                            len,
                        },
                    }
                }
                other => {
                    let Some(t) = ty_of(*other) else {
                        self.diags.push(unsupported(format!(
                            "函数 `{}` 的形参 `{name}` 的类型 `{}`（8051 只做标量 u8/u16/u32 与 \
                             `u8[N]` 数组形参）",
                            f.name,
                            ty_name(*other)
                        )));
                        continue;
                    };
                    ir::Param {
                        name: format!("{}${name}", f.name),
                        kind: ir::ParamKind::Scalar(t),
                    }
                }
            };
            params.push(kind);
        }
        let mut ret_union: Option<ir::UnionRet> = None;
        let ret = match f.ret {
            Ty::Void => None,
            Ty::Array(_) => {
                self.diags.push(unsupported(format!(
                    "函数 `{}` 返回数组（8051 没有栈帧/数组返回值未做；改成返回长度并让调用方\
                     传 `inout` 缓冲）",
                    f.name
                )));
                None
            }
            Ty::Union(idx) => {
                // **union 返回值（task-174）**：静态返回槽 `<fn>$ret`（tag）＋
                // `<fn>$ret__pl`（定宽 payload）。函数内 `return` 写入；调用点立即复制
                //（仅立即消费位置；不可重入已由递归检查禁止）。真板未验证 ✗。
                let tag = format!("{}$ret", f.name);
                self.declare(&tag, Type::U8);
                let payload = if self.union_has_payload(idx) {
                    let Some(plty) = self.union_payload_ty(idx) else {
                        self.diags
                            .push(unsupported("union 返回 payload 类型未知（下译期不变量）"));
                        return None;
                    };
                    let pl = format!("{}$ret__pl", f.name);
                    self.declare(&pl, plty);
                    Some((pl, plty))
                } else {
                    None
                };
                self.cur_ret_union = Some((tag.clone(), payload.clone()));
                ret_union = Some(ir::UnionRet { tag, payload });
                None
            }
            other => match ty_of(other) {
                Some(t) => Some(t),
                None => {
                    self.diags.push(unsupported(format!(
                        "函数 `{}` 的返回类型 `{}`（8051 只做 u8/u16/u32/void）",
                        f.name,
                        ty_name(other)
                    )));
                    None
                }
            },
        };
        let body = self.stmts(&f.body);
        self.cur_fn = None;
        self.array_params.clear();
        self.cur_ret_union = None;
        Some(ir::Function {
            name: f.name.clone(),
            params,
            ret,
            ret_union,
            body,
        })
    }

    fn declare(&mut self, name: &str, ty: Type) {
        if let Some(prev) = self.seen.get(name) {
            if *prev != ty {
                self.diags.push(unsupported(format!(
                    "同名变量 `{name}` 出现两种类型（{} / {}）",
                    size_of(*prev),
                    size_of(ty)
                )));
            }
            return;
        }
        self.seen.insert(name.to_string(), ty);
        self.globals.push(Global {
            name: name.to_string(),
            ty,
            len: 1,
            space: SpaceHint::Auto,
        });
    }

    /// MIR 的数组长度（`u32`）→ 8051 IR 的 `u16`（`Global.len` 是 u16）；超界点名。
    fn array_len(&mut self, name: &str, len: u32) -> Option<u16> {
        match u16::try_from(len) {
            Ok(v) if v > 0 => Some(v),
            _ => {
                self.diags.push(unsupported(format!(
                    "数组 `{name}` 的长度 {len}（8051 的 `Global.len` 是 u16 且 ≥ 1；\
                     实际容量受 XDATA 8192 B 限制，由分配阶段点名）"
                )));
                None
            }
        }
    }

    /// 声明一个**数组**（`len > 1`；`len == 1` 也按数组登记，只是分配时不算缓冲）。
    ///
    /// 落哪块内存由 [`crate::mem::MemoryPlan::alloc_auto`] 决定：`Global::is_buffer()`
    /// 为真（数组）⇒ **XDATA**；`u8[1]` 这种 1 字节的按标量规则进 DATA。
    fn declare_array(&mut self, name: &str, ty: Type, len: u16) {
        if len == 0 {
            self.diags
                .push(unsupported(format!("数组 `{name}` 的长度是 0")));
            return;
        }
        if let Some(prev) = self.seen.get(name) {
            if *prev != ty {
                self.diags.push(unsupported(format!(
                    "同名变量 `{name}` 出现两种类型（{} / {}）",
                    size_of(*prev),
                    size_of(ty)
                )));
            }
            return;
        }
        self.seen.insert(name.to_string(), ty);
        self.globals.push(Global {
            name: name.to_string(),
            ty,
            len,
            space: SpaceHint::Auto,
        });
    }

    /// 整数常量 → 8051 IR（无符号；按类型查范围，**不截断**）。
    fn int_const(&mut self, v: i128, ty: Type) -> Option<ir::Expr> {
        // 无符号立即数：u32 的上界是 2^32−1（MIR 里是 i128 ⇒ 这里显式点名越界/负数，
        // 不悄悄截断）。负数要显式补码，本批不做。
        if !(0..=u32::MAX as i128).contains(&v) {
            self.diags.push(unsupported(format!(
                "常量 {v}（8051 只做 0..=2^32−1；负数要显式补码）"
            )));
            return None;
        }
        Some(match ty {
            Type::U8 if v <= 0xFF => ir::Expr::U8(v as u8),
            Type::U8 => {
                self.diags
                    .push(unsupported(format!("u8 常量 {v} 超出 0..=255")));
                return None;
            }
            Type::U16 if v <= 0xFFFF => ir::Expr::U16(v as u16),
            Type::U16 => {
                self.diags
                    .push(unsupported(format!("u16 常量 {v} 超出 0..=65535")));
                return None;
            }
            _ => ir::Expr::U32(v as u32),
        })
    }

    /// `state` 标量字段的非零初值 → `main` 开头的一条 `Assign`（零初值不落代码）。
    fn scalar_init_stmt(
        &mut self,
        name: &str,
        ty: Type,
        init: &zl_mir::ir::Init,
        out: &mut Vec<ir::Stmt>,
    ) {
        let zl_mir::ir::Init::Scalar(Const::Int(v)) = init else {
            self.diags.push(unsupported(format!(
                "state 字段 `{name}` 的初值形态（8051 只做标量整数常量；记录/字符串初值未做）"
            )));
            return;
        };
        if *v == 0 {
            // 零初值：不落代码（上电 RAM 值不保证是 0；零初值程序要自己先写后读）。
            return;
        }
        let Some(value) = self.int_const(*v, ty) else {
            return;
        };
        out.push(ir::Stmt::Assign {
            name: name.to_string(),
            value,
        });
    }

    /// `state` 数组的初值 → `main` 开头的逐元素 `IndexAssign`（L3）。
    ///
    /// `= 0`（MIR `Scalar(Int(0))`）= 零初值 ⇒ 不落代码（同上一条口径）；
    /// 数组字面量 ⇒ **逐元素写回**（含 0 元素也写，让初值完全确定，不依赖上电值）。
    fn array_init_stmts(
        &mut self,
        name: &str,
        elem: Type,
        len: u16,
        init: &zl_mir::ir::Init,
        out: &mut Vec<ir::Stmt>,
    ) {
        match init {
            zl_mir::ir::Init::Scalar(Const::Int(0)) => {}
            zl_mir::ir::Init::ArrayLit(items) => {
                if items.len() != usize::from(len) {
                    self.diags.push(unsupported(format!(
                        "state 数组 `{name}` 的初值有 {} 个元素，但声明的长度是 {len}（下译期不变量）",
                        items.len()
                    )));
                    return;
                }
                for (i, item) in items.iter().enumerate() {
                    let zl_mir::ir::Init::Scalar(Const::Int(v)) = item else {
                        self.diags.push(unsupported(format!(
                            "state 数组 `{name}` 第 {i} 个元素的初值形态（8051 只做整数常量）"
                        )));
                        return;
                    };
                    // 常量按**元素类型**转（越界点名，不截断）：u8/u16/u32 走同一条 `int_const`。
                    let Some(value) = self.int_const(*v, elem) else {
                        self.diags.push(unsupported(format!(
                            "state 数组 `{name}` 第 {i} 个元素的初值 {v} 超出 {:?} 的范围",
                            elem
                        )));
                        return;
                    };
                    out.push(ir::Stmt::IndexAssign {
                        name: name.to_string(),
                        index: const_index(i),
                        value,
                    });
                }
            }
            other => {
                let _ = other;
                self.diags.push(unsupported(format!(
                    "state 数组 `{name}` 的初值（8051 只做 `= 0` 与 `[u8 常量, …]`）"
                )));
            }
        }
    }

    /// 下标表达式的基址 → `(数组在 IR 里的名字, 数组长度)`。
    ///
    /// 只认 `Local(name, Array(idx))` 与 `StateField(name, Array(idx))`（局部数组/`state` 数组）；
    /// 元素类型与长度从 MIR 的 `arrays[idx]` 拿（**不猜**）。
    fn array_base(&mut self, base: &Expr) -> Option<(String, u16)> {
        let (name, is_state, idx) = match base {
            Expr::Local(name, Ty::Array(idx)) => (name.clone(), false, *idx),
            Expr::StateField(name, Ty::Array(idx)) => (name.clone(), true, *idx),
            other => {
                self.diags.push(unsupported(format!(
                    "下标表达式的基址 `{}`（8051 本轮只做局部数组与 `state` 数组）",
                    expr_kind(other)
                )));
                return None;
            }
        };
        let Some(def) = self.program.array(idx) else {
            self.diags.push(unsupported(format!(
                "数组 `{name}` 的数组定义未知（下译期不变量）"
            )));
            return None;
        };
        let full = if is_state {
            format!("state_{name}")
        } else {
            self.local_name(&name)
        };
        let len = self.array_len(&full, def.len)?;
        Some((full, len))
    }

    /// MIR 下标 → 8051 IR 下标：**常量折成立即数**（顺手查编译期越界），
    /// **运行期收 u8/u16**（u16 下标在 XDATA 上做 16 位地址加；DATA 数组的 u16 下标
    /// 由 `emit` 点名 —— 内部 RAM 只有 8 位地址）；u32 下标点名（容量 ≤ 8192 B，u16 够用）。
    fn index_expr(&mut self, index: &Expr, len: u16, array: &str) -> Option<ir::Expr> {
        if let Expr::Const(Const::Int(v), _) = index {
            if *v < 0 || *v >= i128::from(len) {
                self.diags.push(unsupported(format!(
                    "数组 `{array}` 的常量下标 {v} 越界（长度 {len}）"
                )));
                return None;
            }
            // 常量下标 > 255 必须用 `U16`（以前一律 `as u8` 会把 `buf[300]` 静默截成 44）。
            return Some(const_index(*v as usize));
        }
        let t = index.ty();
        if !matches!(t, Ty::U8 | Ty::U16) {
            self.diags.push(unsupported(format!(
                "数组 `{array}` 的运行期下标类型 `{}`：8051 的数组下标只做 u8/u16 \
                 （u32 下标请先 `as u16`；数组容量 ≤ 8192 B ⇒ 16 位下标够用）",
                ty_name(t)
            )));
            return None;
        }
        self.expr(index)
    }

    // ── I/O 模式初始化（L2）与 UART 接收（L1） ──

    /// 从**外设声明**生成 I/O 模式初始化语句（每个输入类/开漏脚一条 [`ir::Stmt::PortMode`]）。
    ///
    /// 为什么必须做：手册 §10 印刷 **p.324** 写明「P3.0/P3.1 上电后为准双向/弱上拉，
    /// **除 P3.0/P3.1 外，其余所有 IO 口上电后的状态均为高阻输入**，用户在使用 IO 口前
    /// 必须先设置 IO 口模式」；`PnM1/PnM0` 的复位值见 §10.1 印刷 **p.325**
    /// （`PnM1 = FFH`/`PnM0 = 00H`；`P3M1 = FCH`）。所以"读一个输入脚"之前不配模式，
    /// 读到的是高阻输入（对 `InputPullUp` 就少了弱上拉）——这是**真事实**不是风格。
    ///
    /// 映射（模式表见 §10.1.2 印刷 **p.327**：`M1:M0` = 00 准双向/01 推挽/10 高阻/11 开漏）：
    ///
    /// | ZL 种类 | 模式 | 理由 |
    /// | --- | --- | --- |
    /// | `Gpio.InputPullUp` | `00` 准双向口/弱上拉 | 手册 p.324 把 00 叫「准双向口/**弱上拉**」；这就是 STC8H 的"输入带内部上拉"（另有 `PxPU` 的 4.1K 强上拉在 XSFR 区，见 p.328，本批不用） |
    /// | `Gpio.Input` | `10` 高阻输入 | p.324「高阻输入（电流既不能流入也不能流出）」= 无上下拉输入 |
    /// | `Gpio.OpenDrain` | `11` 开漏输出 | p.324/p.327 的第四种模式；写 1 释放、写 0 拉低 |
    /// | `Gpio.Output` / `Gpio` | `01` 推挽 | 已由 `emit_gpio_init` 按"语句里出现的脚"配好；这里不重复发 |
    /// | `Gpio.InputPullDown` | —— | **STC8H 没有内部下拉**（p.324 的 4 种模式里没有）⇒ 点名 |
    /// | `Gpio.Exti` | —— | 外部中断不在本批（`every` 以外的中断未接）⇒ 点名 |
    ///
    /// 冲突处理（不静默）：
    /// * 同一引脚被两个 Gpio 外设声明成不同模式 ⇒ `E8002`；
    /// * 同一引脚既声明 Gpio 又声明 Uart（串口引脚的模式由 UART 初始化负责）⇒ `E8002`。
    fn io_init(&mut self) -> Vec<ir::Stmt> {
        // 串口占用的引脚：模式由 `emit_uart1_init` 配（P3.0 准双向、P3.1 推挽），这里不碰。
        let mut uart_pins: Vec<(u8, u8)> = Vec::new();
        for p in &self.program.periphs {
            if p.kind.starts_with("Uart") || p.kind.starts_with("Rs485") {
                if let Some(pin) = p.pin {
                    uart_pins.push(pin);
                }
            }
        }
        let mut out: Vec<ir::Stmt> = Vec::new();
        // 已配过的引脚 → 模式（用于冲突检测）。
        let mut seen: BTreeMap<(u8, u8), ir::IoMode> = BTreeMap::new();
        for p in &self.program.periphs {
            let mode = match p.kind.as_str() {
                "Gpio.Input" => ir::IoMode::HighZ,
                "Gpio.InputPullUp" => ir::IoMode::QuasiBidirectional,
                "Gpio.OpenDrain" => ir::IoMode::OpenDrain,
                "Gpio.InputPullDown" => {
                    self.diags.push(unsupported(
                        "`Gpio.InputPullDown`（8051/STC8H 没有内部下拉：手册 §10 印刷 p.324 的 4 种 \
                         工作模式只有准双向/弱上拉、推挽、高阻输入、开漏输出）",
                    ));
                    continue;
                }
                "Gpio.Exti" => {
                    self.diags.push(unsupported(
                        "`Gpio.Exti`（8051 本批只做 4 种 I/O 工作模式，不做外部中断）",
                    ));
                    continue;
                }
                // 输出/无种类：推挽由 `emit_gpio_init`（按语句里出现的脚）负责；
                // **但 `open_drain = true` 的配置要在这里改成开漏**（spec 的 `Gpio` 配置项）。
                "Gpio.Output" | "Gpio" => {
                    if !p.open_drain {
                        continue;
                    }
                    ir::IoMode::OpenDrain
                }
                // 其它外设（Uart 等）各自处理。
                _ => continue,
            };
            let Some(pin) = p.pin else {
                self.diags.push(unsupported(format!(
                    "外设 `{}` 没有绑定引脚（`on chip.<pin>` 缺失）",
                    p.name
                )));
                continue;
            };
            if uart_pins.contains(&pin) {
                self.diags.push(unsupported(format!(
                    "引脚 P{}.{} 同时被 `{}`（Gpio）与串口外设声明：串口脚的模式由 UART 初始化 \
                     负责，不能再用 `Gpio` 改",
                    pin.0, pin.1, p.name
                )));
                continue;
            }
            if let Some(prev) = seen.get(&pin) {
                if *prev != mode {
                    self.diags.push(unsupported(format!(
                        "引脚 P{}.{} 被声明成两种 I/O 模式（{:?} / {:?}，外设 `{}`）",
                        pin.0, pin.1, prev, mode, p.name
                    )));
                }
                continue;
            }
            seen.insert(pin, mode);
            out.push(ir::Stmt::PortMode {
                port: pin.0,
                bit: pin.1,
                mode,
            });
        }
        out
    }

    /// 判别式是不是 `Uart.read()`（UART1，且外设声明了 `baud`）。
    ///
    /// * `None` = **不是** UART 接收（调用方走通用路径，通用路径会点名"语句 `match`"）；
    /// * `Some(true)` = 是 UART 接收且写法正确；
    /// * `Some(false)` = 判别式是 UART 外设但写法不对（**已经点名**，调用方不要再报一条
    ///   更含混的"语句 match"）。
    fn uart_read_scrutinee(&mut self, scrutinee: &Expr) -> Option<bool> {
        let Expr::Periph {
            handle,
            fake,
            method,
            args,
            ..
        } = scrutinee
        else {
            return None;
        };
        let p = self.program.periphs.iter().find(|p| &p.name == handle)?;
        if !(p.kind.starts_with("Uart") || p.kind.starts_with("Rs485")) {
            return None;
        }
        if fake.is_some() {
            self.diags
                .push(unsupported("替身（FakeUart）在真机后端不可用"));
            return Some(false);
        }
        if method != "read" {
            self.diags.push(unsupported(format!(
                "`match {handle}.{method}(…)`：8051 本批的 UART 接收只做 `read()`（`u8 | Empty`）；\
                 `take_line`/`take_frame` 要 `inout u8[]` 缓冲（8051 本批没有数组），\
                 `rx_len`/`flush`/`baud` 等也未做"
            )));
            return Some(false);
        }
        if !args.is_empty() {
            self.diags.push(unsupported(format!(
                "`{handle}.read(…)` 带了实参（语言层签名是 `read()` 无参；下译期不变量）"
            )));
            return Some(false);
        }
        let Some(uart) = uart_number(p.pin) else {
            self.diags.push(unsupported(format!(
                "串口 `{handle}` 的引脚 P{:?} 不是本批支持的 UART 脚（UART1=P3.0/P3.1；\
                 UART2=P1.0/P1.1（S2_S=0）或 P4.6/P4.7（S2_S=1））",
                p.pin
            )));
            return Some(false);
        };
        if uart == 2 && uart2_pins(p.pin).is_none() {
            self.diags.push(unsupported(format!(
                "串口 `{handle}` 的引脚 P{:?} 不是 UART2 的脚组（P1.0/P1.1 或 P4.6/P4.7；\
                 手册 §16.1 印刷 p.549-550 的 S2_S 表）",
                p.pin
            )));
            return Some(false);
        }
        if uart >= 3 && uart34_pins(p.pin).is_none() {
            self.diags.push(unsupported(format!(
                "串口 `{handle}` 的引脚 P{:?} 不是 UART{uart} 的脚组（UART3: P0.0/P0.1 或 P5.0/P5.1；\
                 UART4: P0.2/P0.3 或 P5.2/P5.3；手册 §3.1.2 印刷 p.95-96）",
                p.pin
            )));
            return Some(false);
        }
        if p.baud.is_none_or(|b| b == 0) {
            self.diags.push(unsupported(format!(
                "串口 `{handle}` 没有写 `baud`：接收初始化要配波特率（UART1: SCON=50H；\
                 UART2: S2CON=10H + Timer2 重装，手册 §16.2 p.550 / §16.4 p.559），本后端不猜"
            )));
            return Some(false);
        }
        self.uart_current = uart;
        Some(true)
    }

    /// 从 match 的 `Ok` 分支取载荷绑定名（没有绑定就生成隐藏名）。
    fn uart_read_data_name(&mut self, ok: &zl_mir::ir::Arm) -> String {
        if let Some((name, ty)) = &ok.binding {
            if *ty != Ty::U8 {
                self.diags.push(unsupported(format!(
                    "`Uart.read()` 的 `Ok` 载荷绑定 `{name}` 类型是 {ty:?}（应为 u8）"
                )));
            }
            self.declare(name, Type::U8);
            return name.clone();
        }
        let hidden = format!("__zl_uart_data_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&hidden, Type::U8);
        hidden
    }

    // ── `take_line` / 行缓冲计数（L1/L2；口径对齐 C 端真机运行时）──

    /// **`console.baud(baud)` 运行期改速**：常量实参 ⇒ 按手册公式算定时器 1 重装值。
    ///
    /// `重装值 = 256 − round(SYSclk / (16 × baud))`，即 SMOD=1、1T 的 Timer1 模式 2 表
    /// （手册 §16.3.6 印刷 p.555；与初始化 `emit_uart1_init` 同一公式同一 2% 容差）。
    /// 非整重装/超范围/误差超 2%/变参 ⇒ E8002 点名。
    fn uart_baud_stmt(&mut self, handle: &str, fake: Option<&str>, args: &[Expr]) -> Vec<ir::Stmt> {
        if !self.uart_line_periph(handle, fake, "baud") {
            return Vec::new();
        }
        // 模式 0/2 是**固定波特率**（SYSclk 分频），运行期改速没有意义（task-254）。
        if self.uart1_mode.is_some_and(|m| m != 1) {
            self.diags.push(unsupported(format!(
                "`{handle}.baud(…)`：UART1 配置为固定波特率模式（`mode = 0|2`，波特率由系统时钟\
                 分频决定），运行期改速没有意义、本批未做 ✗；请改用 `mode = 1`（可变波特率）"
            )));
            return Vec::new();
        }
        if args.len() != 1 {
            self.diags.push(unsupported(format!(
                "`{handle}.baud(…)` 的实参个数 {}（语言层签名是 `baud(u32)`；下译期不变量）",
                args.len()
            )));
            return Vec::new();
        }
        let Expr::Const(Const::Int(v), Ty::U32) = &args[0] else {
            self.diags.push(unsupported(format!(
                "`{handle}.baud(…)` 的变参实参：8051 运行期改速要按公式重算定时器重装值\
                 （要 u32 除法 + 误差检查），本批只做**常量实参**（如 `baud(9600u32)`）"
            )));
            return Vec::new();
        };
        let baud = *v as u32;
        let Some(reload) = self.baud_reload(baud) else {
            return Vec::new();
        };
        vec![ir::Stmt::UartSetBaud { reload, baud }]
    }

    /// 波特率 → Timer1 模式 2（SMOD=1、1T）重装值；不可达/误差 >2% 点名。
    fn baud_reload(&mut self, baud: u32) -> Option<u8> {
        let clock = self.target.clock_hz;
        if clock == 0 {
            self.diags.push(unsupported(
                "`baud(…)` 缺板级时钟（8051 的波特率=定时器重装值，必须知道 SYSclk）",
            ));
            return None;
        }
        if baud == 0 {
            self.diags.push(unsupported("`baud(0)`：波特率不能是 0"));
            return None;
        }
        let clock64 = u64::from(clock);
        let baud64 = u64::from(baud);
        // **按 UART1 的 1T/12T 选公式**（task-259 修 bug）：初始化路径早就分了 1T/12T 两条行
        //（`emit_uart1_init`），但运行期 `baud()` 之前一直用 1T 公式 ⇒ 12T 程序里 `baud(…)`
        // 会写一个**小 12 倍**的重装值（频率错到 1/12，且静默）。
        //   1T ：baud = 2×SYSclk/(32×(256−reload))     ⇒ div = round(SYSclk/(16×baud))（§16.3.6 p.555 的 1T 行）
        //   12T：baud = 2×SYSclk/(12×32×(256−reload))  ⇒ div = round(SYSclk/(192×baud))（同表 12T 行）
        let twelve = self.uart_12t.contains(&1);
        let (div, mult) = if twelve {
            ((clock64 + baud64 * 96) / (baud64 * 192), 192u64)
        } else {
            ((clock64 + baud64 * 8) / (baud64 * 16), 16u64)
        };
        if div == 0 || div > 255 {
            self.diags.push(unsupported(format!(
                "`baud({baud})`（{}）：SYSclk / ({mult} × {baud}) = {div}，不在 1..=255\
                 （Timer1 模式 2 是 8 位重装；手册 §16.3.6 印刷 p.555 的 1T/12T 两行）；\
                 换时钟或波特率",
                if twelve { "12T" } else { "1T" }
            )));
            return None;
        }
        let reload = (256 - div) as u8;
        let actual = clock64 / (mult * div);
        let err_ppm = (i128::from(actual) - i128::from(baud))
            .unsigned_abs()
            .saturating_mul(1_000_000)
            / u128::from(baud);
        if err_ppm > 20_000 {
            self.diags.push(unsupported(format!(
                "`baud({baud})`：实际 {actual} Bd 相差 {err_ppm} ppm，超过 2%；\
                 换能被 {baud} 整除的时钟（如 11.0592/22.1184 MHz）"
            )));
            return None;
        }
        Some(reload)
    }

    /// `match console.flush(…) { Ok => … Timeout => … }` 被 scrutinee 是不是 flush。
    fn uart_flush_scrutinee(&mut self, scrutinee: &Expr) -> bool {
        let Expr::Periph {
            handle,
            fake,
            method,
            args,
            ..
        } = scrutinee
        else {
            return false;
        };
        if method != "flush" {
            return false;
        }
        if !self.uart_line_periph(handle, fake.as_deref(), method) {
            return false;
        }
        if args.len() != 1 {
            self.diags.push(unsupported(format!(
                "`{handle}.flush(…)` 的实参个数 {}（语言层签名是 `flush(Duration)`；下译期不变量）",
                args.len()
            )));
            return false;
        }
        // Duration 实参不消费：C 端 `zl_uart_flush(h)` 也收不到 duration（超时语义在运行时内部）。
        true
    }

    /// **`Uart.rx_dropped()`（环形缓冲模式）的根位置拦截**（task-219b 收尾续）：
    /// `let n = u.rx_dropped()` / `state.n = u.rx_dropped()` ⇒ [`ir::Stmt::UartRingDropped`]。
    /// 只对 `rx_interrupt = true`（有接收环）的串口生效；行缓冲模式仍走
    /// [`Self::uart_line_counter_stmt`]（那读的是行溢出丢弃计数）。
    ///
    /// **语义如实说明**：计数的是"环满后**覆盖最旧未读字节**的事件次数"（既有覆盖策略不变，
    /// 只是把次数暴露出来），不是"丢弃新字节"。
    fn uart_ring_dropped_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        let (target, value) = match s {
            Stmt::Assign {
                target: AssignTarget::StateField(name),
                value,
            } => (format!("state_{name}"), value),
            Stmt::Let { name, value, .. } => (self.local_name(name), value),
            _ => return None,
        };
        let Expr::Periph {
            handle,
            method,
            args,
            fake,
            ..
        } = value
        else {
            return None;
        };
        if method != "rx_dropped" {
            return None;
        }
        if fake.is_some() {
            self.diags.push(unsupported(
                "`rx_dropped()` 的测试替身（真机后端不发射宿主替身）",
            ));
            return Some(Vec::new());
        }
        if !args.is_empty() {
            self.diags.push(unsupported(format!(
                "`{handle}.rx_dropped(…)` 带了实参（语言层签名是无参；下译期不变量）"
            )));
            return Some(Vec::new());
        }
        let p = self.program.periphs.iter().find(|p| p.name == *handle)?;
        let Some(u) = uart_number(p.pin) else {
            self.diags.push(unsupported(format!(
                "`{handle}.rx_dropped()`：引脚 P{:?} 不是本批支持的 UART 脚",
                p.pin
            )));
            return Some(Vec::new());
        };
        let Some(st) = self.uart_rx_states.iter().find(|st| st.uart == u) else {
            // 不是接收中断模式：交给既有路径（行缓冲计数器或既有 E8002）。
            return None;
        };
        let Some(counter) = st.drop.clone() else {
            self.diags.push(unsupported(format!(
                "`{handle}.rx_dropped()` 的内部计数槽未登记（下译期不变量）"
            )));
            return Some(Vec::new());
        };
        self.declare(&target, Type::U32);
        Some(vec![ir::Stmt::UartRingDropped {
            dst: target,
            counter,
        }])
    }

    /// **`Uart.tx_dropped()`（发送队列模式）的根位置拦截**（task-219b 收尾续）：
    /// `let n = u.tx_dropped()` / `state.n = u.tx_dropped()` ⇒ [`ir::Stmt::UartTxQueueDropped`]。
    /// 只对 `tx_interrupt = true`（有发送队列）的串口生效；行缓冲模式仍走
    /// [`Self::uart_line_counter_stmt`]（那读的是写超时计数，不是队列满丢弃计数）。
    fn uart_queue_dropped_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        let (target, value) = match s {
            Stmt::Assign {
                target: AssignTarget::StateField(name),
                value,
            } => (format!("state_{name}"), value),
            Stmt::Let { name, value, .. } => (self.local_name(name), value),
            _ => return None,
        };
        let Expr::Periph {
            handle,
            method,
            args,
            fake,
            ..
        } = value
        else {
            return None;
        };
        if method != "tx_dropped" {
            return None;
        }
        if fake.is_some() {
            self.diags.push(unsupported(
                "`tx_dropped()` 的测试替身（真机后端不发射宿主替身）",
            ));
            return Some(Vec::new());
        }
        if !args.is_empty() {
            self.diags.push(unsupported(format!(
                "`{handle}.tx_dropped(…)` 带了实参（语言层签名是无参；下译期不变量）"
            )));
            return Some(Vec::new());
        }
        let p = self.program.periphs.iter().find(|p| p.name == *handle)?;
        let Some(u) = uart_number(p.pin) else {
            self.diags.push(unsupported(format!(
                "`{handle}.tx_dropped()`：引脚 P{:?} 不是本批支持的 UART 脚",
                p.pin
            )));
            return Some(Vec::new());
        };
        let Some(st) = self.uart_tx_states.iter().find(|st| st.uart == u) else {
            // 不是发送中断模式：交给既有路径（行缓冲 tx_dropped 或既有 E8002）。
            return None;
        };
        let Some(counter) = st.drop.clone() else {
            self.diags.push(unsupported(format!(
                "`{handle}.tx_dropped()` 的内部计数槽未登记（下译期不变量）"
            )));
            return Some(Vec::new());
        };
        self.declare(&target, Type::U32);
        Some(vec![ir::Stmt::UartTxQueueDropped {
            dst: target,
            counter,
        }])
    }

    /// **`Pwm.irq_count()` / `Pwm.irq_count_reset()` 的根位置拦截**
    /// （task-219b 收尾 / task-235）：`let n = pwm.irq_count()` / `state.n = pwm.irq_count_reset()`
    /// → [`ir::Stmt::PwmIrqCount`] / [`ir::Stmt::PwmIrqCountReset`]。要求：外设是 `Pwm` 或
    /// `PwmPair`（8051 上两者共用 PWMA 更新中断与同一个计数）、**开了 `irq = true`**（否则
    /// E8002）、目标类型 u32、无实参、无替身；`irq_count_reset` 本批**只做单路 `Pwm`**
    ///（`PwmPair` 的取走变体未做 ⇒ E8002，方法数口径 112 → 114 不破）。
    fn pwm_irq_count_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        let (target, value) = match s {
            Stmt::Assign {
                target: zl_mir::ir::Target::StateField(name),
                value,
            } => (format!("state_{name}"), value),
            Stmt::Let { name, value, .. } => (self.local_name(name), value),
            _ => return None,
        };
        let Expr::Periph {
            handle,
            fake,
            method,
            args,
            ret,
            ..
        } = value
        else {
            return None;
        };
        // `irq_count` = 只读；`irq_count_reset` = 读+清零（「取走」，task-235）。
        let reset = match method.as_str() {
            "irq_count" => false,
            "irq_count_reset" => true,
            _ => return None,
        };
        let m = if reset {
            "irq_count_reset"
        } else {
            "irq_count"
        };
        if fake.is_some() {
            self.diags.push(unsupported(format!(
                "`Pwm.{m}()` 的测试替身（真机后端不发射宿主替身）"
            )));
            return Some(Vec::new());
        }
        if !args.is_empty() {
            self.diags.push(unsupported(format!(
                "`{handle}.{m}(…)` 带了实参（语言层签名是无参；下译期不变量）"
            )));
            return Some(Vec::new());
        }
        let Some(p) = self.program.periphs.iter().find(|p| p.name == *handle) else {
            self.diags.push(unsupported(format!(
                "`{handle}.{m}()` 的句柄找不到外设（下译期不变量）"
            )));
            return Some(Vec::new());
        };
        if !p.kind.starts_with("Pwm") {
            // `AnalogIn.irq_count()` / `irq_count_reset()` **不归本钩子管**：交给
            // `adc_irq_count_stmt`（这里**必须 return None**，不能把它当"kind 不对"报错）。
            // `PwmPair` 也以 "Pwm" 开头；8051 的 PwmPair 是 PWMA 通道 1 互补对 ⇒ 同一套更新中断。
            return None;
        }
        if reset && !matches!(p.kind.as_str(), "Pwm" | "PwmPair") {
            // `PwmCapture` 等族也以 "Pwm" 开头，但没有更新中断计数 ⇒ 明确点名（下译期不变量）；
            // `Pwm` 与 `PwmPair` 都允许：8051 上两者共用 PWMA 更新中断与同一个 32 位计数。
            self.diags.push(unsupported(format!(
                "`{handle}.irq_count_reset()`：kind `{}` 没有 PWM 更新中断计数（只有 `Pwm`/`PwmPair`）⇒ E8002",
                p.kind
            )));
            return Some(Vec::new());
        }
        if reset && p.kind == "PwmPair" && !self.pwm_irq_requested {
            self.diags.push(unsupported(format!(
                "`{handle}.irq_count_reset()`：该 PwmPair 没有开 `irq = true`（没有中断就没有计数）⇒ E8002"
            )));
            return Some(Vec::new());
        }
        if !self.pwm_irq_requested && !self.pwm_cc_irq_requested {
            self.diags.push(unsupported(format!(
                "`{handle}.{m}()`：该 PWM 没有开 `irq = true`/`cc_irq = true`\
                 （没有中断就没有计数）⇒ E8002"
            )));
            return Some(Vec::new());
        }
        if *ret != Ty::U32 {
            self.diags.push(unsupported(format!(
                "`{handle}.{m}()` 的返回类型 `{}`（应为 u32；下译期不变量）",
                ty_name(*ret)
            )));
            return Some(Vec::new());
        }
        let stmt = if reset {
            ir::Stmt::PwmIrqCountReset { dst: target }
        } else {
            ir::Stmt::PwmIrqCount { dst: target }
        };
        Some(vec![stmt])
    }

    /// **`AnalogIn.irq_count()` / `AnalogIn.irq_count_reset()` 的根位置拦截**
    /// （task-235 / task-237）：`let n = adc.irq_count()` / `state.n = adc.irq_count_reset()` →
    /// [`ir::Stmt::AdcIrqCount`]（只读 peek）/ [`ir::Stmt::AdcIrqCountReset`]（读+清零）。
    ///
    /// 要求：kind 是 `Adc`/`AnalogIn`、**开了 `irq = true`**（走同一条 [`Self::adc_setup`] 推导，
    /// 由它把 `adc_irq_setup` 置位；没开中断 ⇒ E8002「没有中断就没有计数」）、目标类型 u32、
    /// 无实参、无替身。计数的**分配与 ISR 自增是 lazy 的**（`adc_irq_count_used` 预扫描，
    /// 两个方法任一被用到即触发）。
    fn adc_irq_count_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        let (target, value) = match s {
            Stmt::Assign {
                target: zl_mir::ir::Target::StateField(name),
                value,
            } => (format!("state_{name}"), value),
            Stmt::Let { name, value, .. } => (self.local_name(name), value),
            _ => return None,
        };
        let Expr::Periph {
            handle,
            fake,
            method,
            args,
            ret,
            ..
        } = value
        else {
            return None;
        };
        // `irq_count` = 只读 peek（不清零）；`irq_count_reset` = 读+清零（取走）。
        let reset = match method.as_str() {
            "irq_count" => false,
            "irq_count_reset" => true,
            _ => return None,
        };
        let m = if reset {
            "irq_count_reset"
        } else {
            "irq_count"
        };
        // 只接 ADC 两种 kind；其它外设不是本钩子的菜（交给各自路径）。
        let kind = self.i2c_kind(handle)?;
        if !(kind.starts_with("Adc") || kind.starts_with("AnalogIn")) {
            return None;
        }
        if fake.is_some() {
            self.diags.push(unsupported(format!(
                "`AnalogIn.{m}()` 的测试替身（真机后端不发射宿主替身）"
            )));
            return Some(Vec::new());
        }
        if !args.is_empty() {
            self.diags.push(unsupported(format!(
                "`{handle}.{m}(…)` 带了实参（语言层签名是无参；下译期不变量）"
            )));
            return Some(Vec::new());
        }
        // 走同一条 `adc_setup` 推导（校验脚/通道/时钟/互斥，并把 `adc_irq_setup` 置位）。
        self.adc_setup(handle, fake.as_deref())?;
        if self.adc_irq_setup.is_none() {
            self.diags.push(unsupported(format!(
                "`{handle}.{m}()`：该 ADC 没有开 `irq = true`\
                 （没有中断就没有计数）⇒ E8002"
            )));
            return Some(Vec::new());
        }
        if *ret != Ty::U32 {
            self.diags.push(unsupported(format!(
                "`{handle}.{m}()` 的返回类型 `{}`（应为 u32；下译期不变量）",
                ty_name(*ret)
            )));
            return Some(Vec::new());
        }
        let stmt = if reset {
            ir::Stmt::AdcIrqCountReset { dst: target }
        } else {
            ir::Stmt::AdcIrqCount { dst: target }
        };
        Some(vec![stmt])
    }

    /// 语句位置的 `match console.flush(…) { Ok => {…} Timeout => {…} }`：
    /// 下沉成 [`ir::Stmt::UartFlush`] ＋ `if flag != 0`（flag=1 ⇒ Ok 分支）。
    fn uart_flush_match(&mut self, arms: &[zl_mir::ir::Arm]) -> Vec<ir::Stmt> {
        if arms.len() != 2 {
            self.diags.push(unsupported(format!(
                "`match Uart.flush()` 的分支数（{} 个）：应当是 `Ok` 与 `Timeout` 两个",
                arms.len()
            )));
            return Vec::new();
        }
        let (Some(ok), Some(timeout)) = (
            arms.iter().find(|a| a.variant == 0),
            arms.iter().find(|a| a.variant == 1),
        ) else {
            self.diags.push(unsupported(
                "`match Uart.flush()` 的分支：需要 `Ok`（变体 0）与 `Timeout`（变体 1）各一条",
            ));
            return Vec::new();
        };
        let flag = format!("__zl_uart_flush_ok_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&flag, Type::U8);
        let then = self.stmts(&ok.body);
        let els = self.stmts(&timeout.body);
        vec![
            ir::Stmt::UartFlush { flag: flag.clone() },
            ir::Stmt::If {
                cond: ir::Cond {
                    left: ir::Expr::Var(flag),
                    op: ir::Cmp::Ne,
                    right: ir::Expr::U8(0),
                },
                then,
                otherwise: els,
            },
        ]
    }

    /// **行缓冲的字节来源**（task-239）：`rx_interrupt = true` 的 UART1 ⇒ 从它自己的接收环
    /// 取字节（`Some`）；否则 `None`（轮询 `SCON.RI`）。行缓冲槽与语义不变。
    fn line_ring_src(&self) -> Option<ir::UartRingSrc> {
        self.uart_rx_states
            .iter()
            .find(|st| st.uart == 1)
            .map(|st| ir::UartRingSrc {
                ring: st.ring.clone(),
                head: st.head.clone(),
                tail: st.tail.clone(),
            })
    }

    /// 校验"这个串口能用行缓冲 API"：非替身、UART1、初始化过波特率；并记录句柄（多实例点名）。
    fn uart_line_periph(&mut self, handle: &str, fake: Option<&str>, method: &str) -> bool {
        let Some(p) = self.program.periphs.iter().find(|p| p.name == handle) else {
            self.diags.push(unsupported(format!(
                "`{handle}.{method}(…)`：找不到外设 `{handle}`（下译期不变量）"
            )));
            return false;
        };
        if fake.is_some() {
            self.diags
                .push(unsupported("替身（FakeUart）在真机后端不可用"));
            return false;
        }
        if !(p.kind.starts_with("Uart") || p.kind.starts_with("Rs485")) {
            self.diags.push(unsupported(format!(
                "`{handle}.{method}(…)`：外设 `{handle}` 不是串口（种类 `{}`）",
                p.kind
            )));
            return false;
        }
        if uart_number(p.pin) != Some(1) {
            self.diags.push(unsupported(format!(
                "串口 `{handle}` 的 `{method}`：8051 的行缓冲只接 UART1（P3.0/P3.1，接收走 \
                 `SCON.RI`/`SBUF`）；UART2 本批只做 write/read 子集"
            )));
            return false;
        }
        let irq_instance = self
            .uart_rx_states
            .iter()
            .any(|st| st.uart == uart_number(p.pin).unwrap_or(0));
        if irq_instance {
            // **中断模式行缓冲（task-239）**：`take_line`/`rx_len` 已打通——行缓冲从接收环
            // drain（ISR 填环、主循环取行），换行/空行/行满/交付口径与轮询模式**逐条相同**。
            // 其余行缓冲族（`flush`/`baud()`/`take_frame`）仍点名：语义/前置条件不同。
            if matches!(method, "take_line" | "rx_len") {
                return true; // 后面仍会记录 line_uart / 校验 baud
            }
            self.diags.push(unsupported(format!(
                "串口 `{handle}.{method}(…)`：该实例配了 `rx_interrupt = true`，8051 的中断模式\
                 行缓冲只补了 `take_line`/`rx_len`（从接收环 drain）；`take_frame`/`flush`/`baud()`/\
                 行缓冲 `rx_dropped` 未做 ✗"
            )));
            return false;
        }
        if p.baud.is_none_or(|b| b == 0) {
            self.diags.push(unsupported(format!(
                "串口 `{handle}` 没有 `baud = …`：UART1 接收要先按波特率初始化"
            )));
            return false;
        }
        match &self.line_uart {
            Some(other) if other != handle => {
                self.diags.push(unsupported(format!(
                    "多个串口句柄用行缓冲（`{other}` 与 `{handle}`）：8051 后端只做一组行缓冲\
                     隐藏槽（UART1 单实例）；多实例并发未做"
                )));
                false
            }
            _ => {
                self.line_uart = Some(handle.to_string());
                true
            }
        }
    }

    /// `match console.take_line(inout buf) { … }` 的**被 scrutinee**：解析出目标缓冲
    /// （IR 数组名 + 容量）。不是 `take_line` 就返回 `None`（让 `read` 的路径继续判）。
    fn uart_take_line_scrutinee(&mut self, scrutinee: &Expr) -> Option<(String, u16)> {
        let Expr::Periph {
            handle,
            fake,
            method,
            args,
            ..
        } = scrutinee
        else {
            return None;
        };
        if method == "take_frame" {
            self.diags.push(unsupported(format!(
                "`{handle}.take_frame(inout buf)`：8051 没做帧接收（C 端真机运行时里\
                 `zl_uart_poll_frame` 也明确返回 false —— 不假装有帧）"
            )));
            return None;
        }
        if method != "take_line" {
            return None;
        }
        if fake.is_some() {
            self.diags
                .push(unsupported("替身（FakeUart）在真机后端不可用"));
            return None;
        }
        if !self.uart_line_periph(handle, fake.as_deref(), method) {
            return None;
        }
        if args.len() != 1 {
            self.diags.push(unsupported(format!(
                "`{handle}.take_line(…)` 的实参个数 {}（语言层签名是 `take_line(inout u8[])` \
                 一个缓冲；下译期不变量）",
                args.len()
            )));
            return None;
        }
        let (name, idx) = match &args[0] {
            Expr::StateField(n, Ty::Array(idx)) => (format!("state_{n}"), *idx),
            Expr::Local(n, Ty::Array(idx)) => (self.local_name(n), *idx),
            other => {
                self.diags.push(unsupported(format!(
                    "`{handle}.take_line(…)` 的缓冲实参 `{}`：8051 只做 state 数组 / 局部数组 / \
                     数组形参（数组字面量、子表达式结果作缓冲未做）",
                    expr_kind(other)
                )));
                return None;
            }
        };
        let Some(def) = self.program.array(idx) else {
            self.diags.push(unsupported(format!(
                "`{handle}.take_line(…)` 的缓冲数组定义未知（下译期不变量）"
            )));
            return None;
        };
        if def.elem != Ty::U8 {
            self.diags.push(unsupported(format!(
                "`{handle}.take_line(…)` 的缓冲元素类型 `{}`（`take_line` 只收 `u8[N]`）",
                ty_name(def.elem)
            )));
            return None;
        }
        let cap = self.array_len(&name, def.len)?;
        Some((name, cap))
    }

    /// 语句位置的 `match console.take_line(inout buf) { got => {…} Empty => {…} }`：
    /// 下沉成 [`ir::Stmt::UartTakeLine`] ＋ `if flag != 0`，`Ok` 载荷（行长 u16）先绑到
    /// 分支绑定的变量上，再跑分支体。
    fn uart_take_line_match(
        &mut self,
        arms: &[zl_mir::ir::Arm],
        buf: &str,
        _cap: u16,
    ) -> Vec<ir::Stmt> {
        if arms.len() != 2 {
            self.diags.push(unsupported(format!(
                "`match Uart.take_line()` 的分支数（{} 个）：应当是 `Ok(len)` 与 `Empty` 两个",
                arms.len()
            )));
            return Vec::new();
        }
        let (Some(ok), Some(empty)) = (
            arms.iter().find(|a| a.variant == 0),
            arms.iter().find(|a| a.variant == 1),
        ) else {
            self.diags.push(unsupported(
                "`match Uart.take_line()` 的分支：需要 `Ok(len)`（变体 0）与 `Empty`（变体 1）各一条",
            ));
            return Vec::new();
        };
        let binding = self.uart_line_binding(ok, "take_line");
        let flag = format!("__zl_uart_ok_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&flag, Type::U8);
        let lenvar = format!("__zl_uart_len_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&lenvar, Type::U16);
        let mut then = vec![ir::Stmt::Assign {
            name: binding,
            value: ir::Expr::Var(lenvar.clone()),
        }];
        then.extend(self.stmts(&ok.body));
        let els = self.stmts(&empty.body);
        vec![
            ir::Stmt::UartTakeLine {
                buf: buf.to_string(),
                len: lenvar,
                flag: flag.clone(),
                ring: self.line_ring_src(),
            },
            ir::Stmt::If {
                cond: ir::Cond {
                    left: ir::Expr::Var(flag),
                    op: ir::Cmp::Ne,
                    right: ir::Expr::U8(0),
                },
                then,
                otherwise: els,
            },
        ]
    }

    /// `Ok(len)` 的载荷绑定：有名字就登记成 u16（按当前函数命名空间），没有就起隐藏名。
    fn uart_line_binding(&mut self, ok: &zl_mir::ir::Arm, what: &str) -> String {
        if let Some((name, ty)) = &ok.binding {
            if *ty != Ty::U16 {
                self.diags.push(unsupported(format!(
                    "`{what}` 的 `Ok` 载荷绑定 `{name}` 类型是 {ty:?}（应为 u16）"
                )));
            }
            let declared = self.local_name(name);
            self.declare(&declared, Type::U16);
            return declared;
        }
        let hidden = format!("__zl_uart_line_len_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&hidden, Type::U16);
        hidden
    }

    /// **值位置**的 `let x = match console.take_line(inout buf) {…}` / `state.x = …`。
    ///
    /// 与 [`Lowerer::uart_read_value`] 同构：取行 → `if flag` 两个分支各给结果变量赋值。
    fn uart_take_line_value_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        let (name, value, mty) = match s {
            Stmt::Assign { target, value } => {
                let n = match target {
                    AssignTarget::Local(n) => self.local_name(n),
                    AssignTarget::StateField(n) => format!("state_{n}"),
                    _ => return None,
                };
                (n, value, None)
            }
            Stmt::Let { name, ty, value } => (self.local_name(name), value, Some(*ty)),
            _ => return None,
        };
        let Expr::Match {
            scrutinee,
            arms,
            ty,
        } = value
        else {
            return None;
        };
        let (buf, _cap) = self.uart_take_line_scrutinee(scrutinee)?;
        let Some((stmts, expr)) = self.uart_take_line_value(arms, *ty, &buf) else {
            return Some(Vec::new());
        };
        let result_ty = ty_of(*ty)?;
        if let Some(mty) = mty
            && Some(result_ty) != ty_of(mty)
        {
            self.diags.push(unsupported(format!(
                "`let {name} = match take_line(…)` 的声明类型与结果类型不一致（下译期不变量）"
            )));
            return Some(Vec::new());
        }
        self.declare(&name, result_ty);
        let mut out = stmts;
        out.push(ir::Stmt::Assign { name, value: expr });
        Some(out)
    }

    /// 取行 `match` 的**值**版本：返回 (前置语句, 结果表达式)。
    fn uart_take_line_value(
        &mut self,
        arms: &[zl_mir::ir::Arm],
        ty: Ty,
        buf: &str,
    ) -> Option<(Vec<ir::Stmt>, ir::Expr)> {
        if arms.len() != 2 {
            self.diags.push(unsupported(format!(
                "`match Uart.take_line()` 表达式的分支数（{} 个）：应当是 `Ok(len)` 与 `Empty` 两个",
                arms.len()
            )));
            return None;
        }
        let (Some(ok), Some(empty)) = (
            arms.iter().find(|a| a.variant == 0),
            arms.iter().find(|a| a.variant == 1),
        ) else {
            self.diags.push(unsupported(
                "`match Uart.take_line()` 表达式的分支：需要 `Ok(len)`（变体 0）与 `Empty`（变体 1）各一条",
            ));
            return None;
        };
        let Some(ok_val) = arm_value_expr(ok) else {
            self.diags.push(unsupported(
                "`match Uart.take_line()` 的 `Ok` 分支体：值位置只接受单个表达式（例如 `got => got`）",
            ));
            return None;
        };
        let Some(empty_val) = arm_value_expr(empty) else {
            self.diags.push(unsupported(
                "`match Uart.take_line()` 的 `Empty` 分支体：值位置只接受单个表达式（例如 `Empty => 0`）",
            ));
            return None;
        };
        let binding = self.uart_line_binding(ok, "take_line");
        let flag = format!("__zl_uart_ok_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&flag, Type::U8);
        let lenvar = format!("__zl_uart_len_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&lenvar, Type::U16);
        let Some(tmp_ty) = ty_of(ty) else {
            self.diags.push(unsupported(format!(
                "`match Uart.take_line()` 表达式的结果类型 `{}`",
                ty_name(ty)
            )));
            return None;
        };
        let tmp = format!("__zl_uart_val_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&tmp, tmp_ty);
        let ok_v = self.expr(&ok_val)?;
        let empty_v = self.expr(&empty_val)?;
        let out = vec![
            ir::Stmt::UartTakeLine {
                buf: buf.to_string(),
                len: lenvar.clone(),
                flag: flag.clone(),
                ring: self.line_ring_src(),
            },
            ir::Stmt::If {
                cond: ir::Cond {
                    left: ir::Expr::Var(flag),
                    op: ir::Cmp::Ne,
                    right: ir::Expr::U8(0),
                },
                then: vec![
                    ir::Stmt::Assign {
                        name: binding,
                        value: ir::Expr::Var(lenvar),
                    },
                    ir::Stmt::Assign {
                        name: tmp.clone(),
                        value: ok_v,
                    },
                ],
                otherwise: vec![ir::Stmt::Assign {
                    name: tmp.clone(),
                    value: empty_v,
                }],
            },
        ];
        Some((out, ir::Expr::Var(tmp)))
    }

    /// `console.rx_len()`（u16）/ `console.rx_dropped()`（u32）在 `let`/赋值右值位置。
    fn uart_line_counter_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        let (handle, method) = match s {
            Stmt::Assign { value, .. } | Stmt::Let { value, .. } => match value {
                Expr::Periph { handle, method, .. }
                    if method == "rx_len" || method == "rx_dropped" || method == "tx_dropped" =>
                {
                    (handle.clone(), method.clone())
                }
                _ => return None,
            },
            _ => return None,
        };
        let fake = match s {
            Stmt::Assign { value, .. } | Stmt::Let { value, .. } => match value {
                Expr::Periph { fake, .. } => fake.clone(),
                _ => None,
            },
            _ => None,
        };
        if !self.uart_line_periph(&handle, fake.as_deref(), &method) {
            return Some(Vec::new());
        }
        let want = if method == "rx_len" {
            Type::U16
        } else {
            Type::U32
        };
        let dst = match s {
            Stmt::Assign { target, .. } => match target {
                AssignTarget::Local(n) => self.local_name(n),
                AssignTarget::StateField(n) => format!("state_{n}"),
                other => {
                    self.diags.push(unsupported(format!(
                        "`{handle}.{method}()` 赋值给 `{}`：只做变量/`state` 字段",
                        target_kind(other)
                    )));
                    return Some(Vec::new());
                }
            },
            Stmt::Let { name, .. } => self.local_name(name),
            _ => return None,
        };
        self.declare(&dst, want);
        Some(vec![match method.as_str() {
            "rx_len" => ir::Stmt::UartRxLen { dst },
            "tx_dropped" => ir::Stmt::UartTxDropped { dst },
            _ => ir::Stmt::UartRxDropped { dst },
        }])
    }

    /// 读语句 IR：按当前串口号选 `UartRead`（UART1，SCON/SBUF）或 `Uart2Read`（S2CON/S2BUF）。
    fn uart_read_ir(&self, flag: &str, data: String) -> ir::Stmt {
        // 该实例配了 `rx_interrupt = true` ⇒ 从它自己的环形缓冲取字节（语言语义同原 read()）。
        if let Some(st) = self
            .uart_rx_states
            .iter()
            .find(|st| st.uart == self.uart_current)
        {
            return ir::Stmt::UartRingRead {
                ring: st.ring.clone(),
                head: st.head.clone(),
                tail: st.tail.clone(),
                flag: flag.to_string(),
                data,
            };
        }
        match self.uart_current {
            2 => ir::Stmt::Uart2Read {
                flag: flag.to_string(),
                data,
            },
            3 | 4 => ir::Stmt::Uart34Read {
                uart: self.uart_current,
                flag: flag.to_string(),
                data,
            },
            _ => ir::Stmt::UartRead {
                flag: flag.to_string(),
                data,
            },
        }
    }

    /// 语句位置的 `match console.read() { b => … Empty => … }`：
    ///
    /// 下沉成 [`ir::Stmt::UartRead`]（`RI` 轮询，非阻塞）＋ 一个 `if flag != 0` 分支：
    /// 收到字节跑 `Ok` 分支体（绑定名就是 [`ir::Stmt::UartRead::data`] 那个变量），
    /// 没收到跑 `Empty` 分支体。
    fn uart_read_match(&mut self, arms: &[zl_mir::ir::Arm]) -> Vec<ir::Stmt> {
        if arms.len() != 2 {
            self.diags.push(unsupported(format!(
                "`match Uart.read()` 的分支数（{} 个）：应当是 `Ok(b)` 与 `Empty` 两个",
                arms.len()
            )));
            return Vec::new();
        }
        let (Some(ok), Some(empty)) = (
            arms.iter().find(|a| a.variant == 0),
            arms.iter().find(|a| a.variant == 1),
        ) else {
            self.diags.push(unsupported(
                "`match Uart.read()` 的分支：需要 `Ok(b)`（变体 0）与 `Empty`（变体 1）各一条",
            ));
            return Vec::new();
        };
        let data = self.uart_read_data_name(ok);
        let flag = format!("__zl_uart_ok_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&flag, Type::U8);
        let then = self.stmts(&ok.body);
        let els = self.stmts(&empty.body);
        let read = self.uart_read_ir(&flag, data);
        vec![
            read,
            ir::Stmt::If {
                cond: ir::Cond {
                    left: ir::Expr::Var(flag),
                    op: ir::Cmp::Ne,
                    right: ir::Expr::U8(0),
                },
                then,
                otherwise: els,
            },
        ]
    }

    /// 值位置的 `match console.read() { b => b; Empty => 0 }`（只出现在 `let`/赋值的右值）。
    ///
    /// 返回前缀语句与"结果变量"：
    ///
    /// ```text
    /// UartRead { flag, data }
    /// if flag != 0 { tmp = <Ok 分支表达式> } else { tmp = <Empty 分支表达式> }
    /// ```
    ///
    /// 分支体只接受**单个表达式**（MIR 里是 `[Stmt::Return(Some(e))]`）—— `read()` 的载荷是
    /// `u8`，语言层把它当值用就只能是这种形状；更复杂的分支体点名（不猜）。
    fn uart_read_value(
        &mut self,
        arms: &[zl_mir::ir::Arm],
        ty: Ty,
    ) -> Option<(Vec<ir::Stmt>, ir::Expr)> {
        if arms.len() != 2 {
            self.diags.push(unsupported(format!(
                "`match Uart.read()` 表达式的分支数（{} 个）：应当是 `Ok(b)` 与 `Empty` 两个",
                arms.len()
            )));
            return None;
        }
        let (Some(ok), Some(empty)) = (
            arms.iter().find(|a| a.variant == 0),
            arms.iter().find(|a| a.variant == 1),
        ) else {
            self.diags.push(unsupported(
                "`match Uart.read()` 表达式的分支：需要 `Ok(b)`（变体 0）与 `Empty`（变体 1）各一条",
            ));
            return None;
        };
        let Some(ok_val) = arm_value_expr(ok) else {
            self.diags.push(unsupported(
                "`match Uart.read()` 的 `Ok` 分支体：值位置只接受单个表达式（例如 `b => b`）",
            ));
            return None;
        };
        let Some(empty_val) = arm_value_expr(empty) else {
            self.diags.push(unsupported(
                "`match Uart.read()` 的 `Empty` 分支体：值位置只接受单个表达式（例如 `Empty => 0`）",
            ));
            return None;
        };
        let data = self.uart_read_data_name(ok);
        let flag = format!("__zl_uart_ok_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&flag, Type::U8);
        let tmp = format!("__zl_uart_val_{}", self.aux_seq);
        self.aux_seq += 1;
        let Some(tmp_ty) = ty_of(ty) else {
            self.diags.push(unsupported(format!(
                "`match Uart.read()` 表达式的结果类型 `{}`",
                ty_name(ty)
            )));
            return None;
        };
        self.declare(&tmp, tmp_ty);
        let ok_v = self.expr(&ok_val)?;
        let empty_v = self.expr(&empty_val)?;
        let read = self.uart_read_ir(&flag, data);
        let out = vec![
            read,
            ir::Stmt::If {
                cond: ir::Cond {
                    left: ir::Expr::Var(flag),
                    op: ir::Cmp::Ne,
                    right: ir::Expr::U8(0),
                },
                then: vec![ir::Stmt::Assign {
                    name: tmp.clone(),
                    value: ok_v,
                }],
                otherwise: vec![ir::Stmt::Assign {
                    name: tmp.clone(),
                    value: empty_v,
                }],
            },
        ];
        Some((out, ir::Expr::Var(tmp)))
    }

    // ── 语句 ──

    fn stmts(&mut self, body: &[Stmt]) -> Vec<ir::Stmt> {
        body.iter().flat_map(|s| self.stmt(s)).collect()
    }

    /// 一条 ZL 语句 → **0..n 条 8051 IR 语句**（`for` 会下沉成 2 条 `Let` ＋ 1 条 `While`；
    /// `match console.read()` 会下沉成 `UartRead` ＋ `If`）。
    fn stmt(&mut self, s: &Stmt) -> Vec<ir::Stmt> {
        // MIR 内部注入的 `i2c10` 初始化语句（task-178）：只用于预扫描置位，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("i2c10")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `uart_12t` 标记（task-243）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("uart_12t")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `uart_mode0/uart_mode2` 标记（task-254）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && (method.starts_with("uart_mode0") || method.starts_with("uart_mode2"))
        {
            return Vec::new();
        }
        // MIR 内部注入的 `uart_baud_timer` 标记（task-188）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("uart_baud_timer")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `adc_trigger` 标记（task-191）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("adc_trigger")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `uart_rx_isr` 标记（task-199）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("uart_rx_isr")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `pwm_irq_priority` 标记（task-219b 收尾续）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("pwm_irq_priority")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `pwm_irq` 标记（task-219b 收尾）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("pwm_irq（")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `pwm_cc_irq` 标记（task-257）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("pwm_cc_irq（")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `adc_irq_priority` 标记（task-219b 续）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("adc_irq_priority")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `adc_irq` 标记（task-219b）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("adc_irq（")
        {
            return Vec::new();
        }
        // MIR 内部注入的 `uart_tx_isr` 标记（task-209）：只用于预扫描，不进 IR。
        // MIR 内部注入的 `uart_irq_priority` 标记（task-217）：只用于预扫描，不进 IR。
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("uart_irq_priority")
        {
            return Vec::new();
        }
        if let Stmt::Expr(Expr::Periph { method, .. }) = s
            && method.starts_with("uart_tx_isr")
        {
            return Vec::new();
        }
        // **I²C（task-102）**：8051 本批只做 STC8H **硬件 I²C 的 L1 `probe`**（值位置/语句位置）；
        // `write`/`read`/`write_read`（四变体联合）与多主机/10 位/SMBus 等逐条 E8002 点名。
        if let Some(out) = self.i2c_probe_stmt(s) {
            return out;
        }
        // **union 返回的 I²C 方法**（write/read/write_read，task-105）：tag-only 最小子集 +
        // `match` 降成 tag 比较的 If 链（见 `i2c_union_stmt`）。
        if let Some(out) = self.i2c_union_stmt(s) {
            return out;
        }
        if let Some(out) = self.i2c_named_unsupported_stmt(s) {
            return out;
        }
        // **SPI（task-109）**：硬件 SPI 主机的 `write`/`transfer`（都返回 `()`，只做语句位置）。
        if let Some(out) = self.spi_stmt(s) {
            return out;
        }
        // **STC8H 12 位 ADC（task-117）**：ADC 单次转换 + 结果落到 union/标量。
        if let Some(out) = self.adc_stmt(s) {
            return out;
        }
        // **STC8H 高级 PWM（task-123）**：set/set_raw/enable/disable。
        if let Some(out) = self.pwm_stmt(s) {
            return out;
        }
        // **union 带载荷变体 + match 值位置（task-113）**：tag 槽 + 静态 payload 槽方案。
        if let Some(out) = self.union_payload_stmt(s) {
            return out;
        }
        if let Stmt::ForRange { name, lo, hi, body } = s {
            return self.for_range(name, lo, hi, body);
        }
        // **UART 发送队列丢弃计数**（task-219b 收尾续）：`let n = u.tx_dropped()` /
        // `state.n = u.tx_dropped()`（`tx_interrupt = true` 的串口；行缓冲模式走既有路径）。
        if let Some(out) = self.uart_queue_dropped_stmt(s) {
            return out;
        }
        // **UART 环形缓冲覆盖计数**（task-219b 收尾续）：`rx_interrupt = true` 的 `rx_dropped()`。
        if let Some(out) = self.uart_ring_dropped_stmt(s) {
            return out;
        }
        // **PWM 更新中断计数**（task-219b 收尾 / task-235）：`let n = pwm.irq_count()` /
        // `state.n = pwm.irq_count_reset()`。只支持这两个"根位置"；表达式里再套用未做 ✗
        //（与函数调用同一条静态帧约束）。
        if let Some(out) = self.pwm_irq_count_stmt(s) {
            return out;
        }
        // **ADC 完成中断计数：peek（只读）与「取走」**（task-235/236）：
        // `let n = adc.irq_count()` / `state.n = adc.irq_count_reset()`。同上只支持两个根位置。
        if let Some(out) = self.adc_irq_count_stmt(s) {
            return out;
        }
        // ⓪ 语句位置：`console.clear_errors()`（C 端真机档也是 no-op：错误位由"读 SR 再读 DR"
        // 序列清，`rx_byte` 钩子每次读取都完成；8051 无硬件错误位建模 ⇒ 不产语句）。
        if let Stmt::Expr(Expr::Periph {
            handle,
            fake,
            method,
            args,
            ..
        }) = s
            && method == "clear_errors"
        {
            if self.uart_line_periph(handle, fake.as_deref(), method) && !args.is_empty() {
                self.diags.push(unsupported(format!(
                    "`{handle}.clear_errors(…)` 带了实参（语言层签名是 `clear_errors()` 无参）"
                )));
            }
            return Vec::new();
        }
        // ⓪.5 语句位置：`console.baud(9600u32)` 运行期改速（常量实参 ⇒ 编译期算重装值）。
        if let Stmt::Expr(Expr::Periph {
            handle,
            fake,
            method,
            args,
            ..
        }) = s
            && method == "baud"
        {
            return self.uart_baud_stmt(handle, fake.as_deref(), args);
        }
        // ① 语句位置：`match console.flush(…) { Ok => … Timeout => … }`。
        if let Stmt::Match { scrutinee, arms } = s
            && self.uart_flush_scrutinee(scrutinee)
        {
            return self.uart_flush_match(arms);
        }
        // ①.5 语句位置：`match console.take_line(…) {…}`（**先于** `read` 判：
        // `uart_read_scrutinee` 对非 `read` 方法会给"只做 read"的旧诊断）。
        if let Stmt::Match { scrutinee, arms } = s
            && let Some((buf, cap)) = self.uart_take_line_scrutinee(scrutinee)
        {
            return self.uart_take_line_match(arms, &buf, cap);
        }
        // ①.5 语句位置：`match console.read() { b => … Empty => … }`
        if let Stmt::Match { scrutinee, arms } = s {
            match self.uart_read_scrutinee(scrutinee) {
                None => {}
                Some(true) => return self.uart_read_match(arms),
                // 已经点名过（UART 接收的写法不对），不再叠一条"语句 match"。
                Some(false) => return Vec::new(),
            }
        }
        // ② 取行的值位置 + 行缓冲计数（在 `read` 的值位置之前判）。
        if let Some(out) = self.uart_take_line_value_stmt(s) {
            return out;
        }
        // ②.5 行缓冲计数：`x = console.rx_len()` / `let d = console.rx_dropped()`
        if let Some(out) = self.uart_line_counter_stmt(s) {
            return out;
        }
        // ③ 值位置：`let x = match console.read() {…}` / `state.x = match console.read() {…}`
        if let Some(out) = self.uart_read_value_stmt(s) {
            return out;
        }
        // ③ 局部数组：`let buf: u8[4] = [...]`。`let` 在 8051 IR 里是**标量**形状
        // （`Stmt::Let { ty, .. }` 没有长度），数组只能登记成 `Global { len }` ＋
        // 逐元素 `IndexAssign` 初值 ⇒ 必须在这里分流，不能走单语句的 `stmt_one`。
        if let Stmt::Let {
            name,
            ty: Ty::Array(idx),
            value,
        } = s
        {
            return self.let_array(name, *idx, value);
        }
        // ③b **union 返回值**（task-174）：`return <Variant>` / `return <union 局部/state/形参>`
        // ⇒ 先写该函数的静态返回槽（tag + payload），再 `Return(None)`（emit 发 RET）。
        if self.cur_ret_union.is_some() && matches!(s, Stmt::Return(_)) {
            let Some((tag, pl)) = self.cur_ret_union.clone() else {
                return Vec::new();
            };
            let mut out: Vec<ir::Stmt> = Vec::new();
            let value = match s {
                Stmt::Return(Some(v)) => v,
                _ => {
                    self.diags.push(unsupported(
                        "union 返回函数的 `return;` 缺返回值：union 函数必须返回一个变体/union 值",
                    ));
                    return Vec::new();
                }
            };
            match value {
                Expr::Variant {
                    ty: Ty::Union(idx),
                    variant,
                    arg,
                } => {
                    out.push(ir::Stmt::Assign {
                        name: tag.clone(),
                        value: ir::Expr::U8(*variant as u8),
                    });
                    match (arg, pl.as_ref()) {
                        (Some(a), Some((slot, plty))) => {
                            let Some(v) = self.cast_to(a, *plty) else {
                                return Vec::new();
                            };
                            out.push(ir::Stmt::Assign {
                                name: slot.clone(),
                                value: v,
                            });
                        }
                        (None, None) => {}
                        (Some(_), None) => {
                            self.diags.push(unsupported(
                                "union 返回的变体带载荷，但该 union 没有 payload 槽（下译期不变量）",
                            ));
                            return Vec::new();
                        }
                        (None, Some(_)) => {
                            self.diags.push(unsupported(format!(
                                "union 返回变体 #{variant} 缺载荷（该 union 有 payload 槽；\
                                 `return NO_DATA` 这类无载荷变体不该带 payload）"
                            )));
                            return Vec::new();
                        }
                    }
                    let _ = idx;
                }
                Expr::Local(_, Ty::Union(_)) | Expr::StateField(_, Ty::Union(_)) => {
                    let Some((src_tag, src_pl)) = self.union_expr_slots(value) else {
                        return Vec::new();
                    };
                    out.extend(self.union_copy_stmts(
                        &tag,
                        pl.as_ref().map(|(s, t)| (s.as_str(), *t)),
                        &src_tag,
                        src_pl.as_ref().map(|(s, t)| (s.as_str(), *t)),
                    ));
                }
                other => {
                    self.diags.push(unsupported(format!(
                        "union 返回值只允许 `return <Variant>` / `return <union 局部/state/形参>`；\
                         这里是 {}（`return <match>`/`return f()` 等未做 ✗）",
                        expr_kind(other)
                    )));
                    return Vec::new();
                }
            }
            out.push(ir::Stmt::Return(None));
            return out;
        }
        // ④ `return f(…)`：先调用到隐藏槽、再返回该槽（两条 IR 语句）。
        if let Stmt::Return(Some(Expr::Call(cname, args, _))) = s {
            // union 返回值只允许"立即消费"位置（task-174）；`return f()`（把 union 返回到
            // 另一个返回槽）未做 ⇒ 点名（不许静默按标量处理）。
            if let Some(f) = self.program.fns.iter().find(|f| f.name == *cname)
                && matches!(f.ret, Ty::Union(_))
            {
                self.diags.push(unsupported(format!(
                    "union 返回值 `{cname}(…)` 出现在 `return` 位置：8051 的 union 返回值只允许\
                     **立即消费**（`let x: U = {cname}(…)` / `state.u = {cname}(…)`），\
                     `return f()` 未做 ✗（静态返回槽不能直接转发）"
                )));
                return Vec::new();
            }
            let Some(args) = self.lower_call(cname, args) else {
                return Vec::new();
            };
            self.aux_seq += 1;
            let aux = format!("__zl_ret_{}", self.aux_seq);
            let ret_ty = self
                .program
                .fns
                .iter()
                .find(|f| f.name == *cname)
                .and_then(|f| ty_of(f.ret))
                .unwrap_or(Type::U8);
            self.declare(&aux, ret_ty);
            return vec![
                ir::Stmt::CallAssign {
                    name: cname.clone(),
                    dst: aux.clone(),
                    args,
                },
                ir::Stmt::Return(Some(ir::Expr::Var(aux))),
            ];
        }
        // ⑤ 函数调用**语句**：`f(…)`（返回值丢弃 / void）⇒ `ir::Stmt::Call`。
        if let Stmt::Expr(Expr::Call(name, args, _)) = s {
            let Some(args) = self.lower_call(name, args) else {
                return Vec::new();
            };
            return vec![ir::Stmt::Call {
                name: name.clone(),
                args,
            }];
        }
        self.stmt_one(s).into_iter().collect()
    }

    /// 调的实参 → IR 实参（按被调函数形参的类别解释）。
    fn lower_call(&mut self, name: &str, args: &[Expr]) -> Option<Vec<ir::Arg>> {
        let Some(callee) = self.program.fns.iter().find(|f| f.name == name) else {
            self.diags.push(unsupported(format!(
                "调用未定义的函数 `{name}(…)`（8051 只做同程序内的用户函数）"
            )));
            return None;
        };
        if callee.params.len() != args.len() {
            self.diags.push(unsupported(format!(
                "调用 `{name}(…)` 的实参个数 {} 与形参个数 {} 不一致（下译期不变量）",
                args.len(),
                callee.params.len()
            )));
            return None;
        }
        let mut out = Vec::with_capacity(args.len());
        for ((pname, pty), arg) in callee.params.iter().zip(args) {
            // **L2 union 实参**：实参必须是 union 局部/`state` 字段（字面量构造请先 `let`），
            // 按槽整块复制成 tag + payload 两个 IR 实参。
            if let Ty::Union(idx) = pty {
                // union 返回值作实参（task-174）：只允许立即消费位置 ⇒ 这里点名。
                if let Expr::Call(cname, _, _) = arg
                    && self
                        .program
                        .fns
                        .iter()
                        .find(|f| f.name == *cname)
                        .is_some_and(|f| matches!(f.ret, Ty::Union(_)))
                {
                    self.diags.push(unsupported(format!(
                        "union 返回值 `{cname}(…)` 出现在实参位置：8051 的 union 返回值只允许\
                         **立即消费**（`let x: U = {cname}(…)` / `state.u = {cname}(…)`）；\
                         实参/嵌套位置未做 ✗"
                    )));
                    return None;
                }
                let ok = matches!(
                    arg,
                    Expr::Local(_, zl_mir::ir::Ty::Union(_))
                        | Expr::StateField(_, zl_mir::ir::Ty::Union(_))
                );
                if !ok {
                    self.diags.push(unsupported(format!(
                        "`{name}(…)` 的 union 实参（形参 `{pname}`）：只做 union 局部变量/`state` \
                         字段作实参；字面量构造（`A(…)`）作实参请先 `let x = A(…)` 再传"
                    )));
                    return None;
                }
                let (tag, pl) = self.union_expr_slots(arg)?;
                out.push(ir::Arg::Value(ir::Expr::Var(tag)));
                if self.union_has_payload(*idx) {
                    let Some((pl, _plty)) = pl else {
                        self.diags
                            .push(unsupported("union 实参缺 payload 槽（下译期不变量）"));
                        return None;
                    };
                    out.push(ir::Arg::Value(ir::Expr::Var(pl)));
                }
                continue;
            }
            if let Ty::Array(idx) = pty {
                // 数组实参只认"名字"（state 数组 / 局部数组 / 调用方自己的数组形参）——
                // 数组字面量/调用结果当缓冲要临时分配一块存储，未做 ⇒ 点名。
                let Some(def) = self.program.array(*idx) else {
                    self.diags.push(unsupported(format!(
                        "`{name}(…)` 的形参 `{pname}` 的数组定义未知（下译期不变量）"
                    )));
                    return None;
                };
                if def.elem != Ty::U8 {
                    self.diags.push(unsupported(format!(
                        "`{name}(…)` 的形参 `{pname}` 的元素类型 `{}`（8051 只做 `u8[N]` 缓冲）",
                        ty_name(def.elem)
                    )));
                    return None;
                }
                let arg_name = match arg {
                    Expr::Local(n, Ty::Array(_)) => self.local_name(n),
                    Expr::StateField(n, Ty::Array(_)) => format!("state_{n}"),
                    other => {
                        self.diags.push(unsupported(format!(
                            "`{name}(…)` 的数组实参 `{}`（只做 state 数组 / 局部数组 / \
                             调用方自己的数组形参；数组字面量作缓冲未做）",
                            expr_kind(other)
                        )));
                        return None;
                    }
                };
                out.push(ir::Arg::Array(arg_name));
            } else {
                let e = self.expr(arg)?;
                out.push(ir::Arg::Value(e));
            }
        }
        Some(out)
    }

    /// **局部数组** `let buf: u8[N] = …`（L2）：登记静态分配 ＋ 逐元素初值。
    ///
    /// 局部变量本来就是静态分配（没有栈帧），所以局部数组和 `state` 数组在 IR 里是同一种
    /// 形状：`Global { ty: U8, len: N }` ＋ `IndexAssign` 初值。**初值**：
    /// * `= 0`（MIR `Const(Int(0))`）：零初值 ⇒ 不落代码（见 [`Lowerer::run`] 的口径）；
    /// * 数组字面量 `[a, b, c, …]`：元素数必须等于长度，逐元素下译成 `IndexAssign`
    ///   （元素可以是运行期表达式，按源码顺序求值）。
    fn let_array(&mut self, name: &str, idx: u16, value: &Expr) -> Vec<ir::Stmt> {
        // 非 main 函数里的局部数组：名字加命名空间前缀（与标量局部同一口径）。
        let ir_name = self.local_name(name);
        let Some(def) = self.program.array(idx) else {
            self.diags.push(unsupported(format!(
                "局部数组 `{name}` 的数组定义未知（下译期不变量）"
            )));
            return Vec::new();
        };
        let Some(elem) = ty_of(def.elem) else {
            self.diags.push(unsupported(format!(
                "局部数组 `{name}` 的元素类型 `{}`（8051 的元素只做 u8/u16/u32；`bool` 按 u8，\
                 `i32`/`u64`/记录/浮点等点名未做）",
                ty_name(def.elem)
            )));
            return Vec::new();
        };
        let Some(len) = self.array_len(&ir_name, def.len) else {
            return Vec::new();
        };
        self.declare_array(&ir_name, elem, len);
        match value {
            Expr::Const(Const::Int(0), _) => Vec::new(),
            Expr::ArrayLit { elems, .. } => {
                if elems.len() != usize::from(len) {
                    self.diags.push(unsupported(format!(
                        "局部数组 `{name}` 的初值有 {} 个元素，但声明的长度是 {len}（下译期不变量）",
                        elems.len()
                    )));
                    return Vec::new();
                }
                let mut out = Vec::with_capacity(elems.len());
                for (i, e) in elems.iter().enumerate() {
                    let Some(v) = self.expr(e) else {
                        return out;
                    };
                    if self.type_of_ir(&v) != Some(elem) {
                        self.diags.push(unsupported(format!(
                            "局部数组 `{name}` 第 {i} 个元素的初值类型是 {:?}，元素是 {elem:?}\
                             （先显式 `as`）",
                            self.type_of_ir(&v)
                        )));
                        return out;
                    }
                    out.push(ir::Stmt::IndexAssign {
                        name: ir_name.clone(),
                        index: const_index(i),
                        value: v,
                    });
                }
                out
            }
            other => {
                self.diags.push(unsupported(format!(
                    "局部数组 `{name}` 的初值 `{}`（8051 只做 `0` 与逐元素数组字面量）",
                    expr_kind(other)
                )));
                Vec::new()
            }
        }
    }

    /// 8051 IR 表达式的类型（只给"数组元素必须是 u8"这类自查用；完整类型检查在 `emit`）。
    fn type_of_ir(&self, e: &ir::Expr) -> Option<Type> {
        match e {
            ir::Expr::U8(_) => Some(Type::U8),
            ir::Expr::U16(_) => Some(Type::U16),
            ir::Expr::U32(_) => Some(Type::U32),
            ir::Expr::Var(n) => self.seen.get(n).copied(),
            ir::Expr::Cast(_, t) | ir::Expr::CastChecked(_, t) => Some(*t),
            ir::Expr::Add(a, b)
            | ir::Expr::Sub(a, b)
            | ir::Expr::Mul(a, b)
            | ir::Expr::Div(a, b)
            | ir::Expr::Rem(a, b) => {
                let (ta, tb) = (self.type_of_ir(a)?, self.type_of_ir(b)?);
                (ta == tb).then_some(ta)
            }
            ir::Expr::Shl(a, _) | ir::Expr::Shr(a, _) => self.type_of_ir(a),
            ir::Expr::GpioBit { .. } => Some(Type::U8),
            // 数组的**元素类型**：`declare_array` 把元素 Type 记进了 `seen`。
            ir::Expr::Index { name, .. } => self.seen.get(name).copied(),
        }
    }

    /// 值位置的 `match console.read()`（只认 `let` / `state.x =` 两种右值）。
    ///
    /// 为什么只认这两种：8051 的 IR 是**语句式**的，值必须落到一个变量上；把 match 嵌进
    /// 算术/条件里需要"表达式求值里带分支"，那是另一层机制（没做，`expr()` 会点名"match"）。
    ///
    /// ── I²C（task-102：STC8H 硬件 I²C 的 L1 probe）────────────────────────
    ///
    /// 句柄名 → periph 声明（MIR `Program::periphs`；根模块名就是源码名）。
    fn i2c_periph(&self, handle: &str) -> Option<&zl_mir::ir::Periph> {
        self.program.periphs.iter().find(|p| p.name == handle)
    }

    /// 句柄名 → 种类路径（`I2c.Master` 等）。
    fn i2c_kind(&self, handle: &str) -> Option<String> {
        self.i2c_periph(handle).map(|p| p.kind.clone())
    }

    /// SCL 脚 → `P_SW2.I2C_S[1:0]`（STC8H 手册 §21.1 印刷 **p.735** 的表：
    /// 00 ⇒ SCL=P1.5/SDA=P1.4、01 ⇒ P2.5/P2.4、10 ⇒ P7.7/P7.6、11 ⇒ P3.2/P3.3）。
    fn i2c_scl_map(port: u8, bit: u8) -> Option<(u8, u8, u8)> {
        match (port, bit) {
            (1, 5) => Some((0, 1, 4)),
            (2, 5) => Some((1, 2, 4)),
            (7, 7) => Some((2, 7, 6)),
            (3, 2) => Some((3, 3, 3)),
            _ => None,
        }
    }

    /// `let ok = bus.probe(addr7)` / `state.ok = bus.probe(addr7)` / `bus.probe(addr7)`。
    ///
    /// 生成：结果变量（u8 0/1）＋ 一条 [`ir::Stmt::I2cProbe`]（寄存器序列由 `emit` 展开）。
    fn i2c_probe_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        // ① `let ok = bus.probe(…)`
        if let Stmt::Let {
            name,
            ty,
            value:
                Expr::Periph {
                    handle,
                    method,
                    args,
                    fake,
                    ..
                },
        } = s
        {
            if !matches!(self.i2c_kind(handle)?.as_str(), k if k.starts_with("I2c")) {
                return None;
            }
            if method != "probe" {
                return None; // 非 probe ⇒ 交给点名分支
            }
            let Some(t) = ty_of(*ty) else {
                self.diags.push(unsupported(format!(
                    "局部变量 `{name}` 的类型 `{}`（8051 只做 u8/u16/u32）",
                    ty_name(*ty)
                )));
                return Some(Vec::new());
            };
            let Some((scl, i2c_s, msspeed, addr)) =
                self.i2c_probe_ir(handle, args, fake.as_deref())
            else {
                return Some(Vec::new());
            };
            let ir_name = self.local_name(name);
            self.declare(&ir_name, t);
            let mut out = vec![ir::Stmt::Let {
                name: ir_name.clone(),
                ty: t,
                init: zero_of(t),
            }];
            out.push(ir::Stmt::I2cProbe {
                scl,
                i2c_s,
                msspeed,
                addr,
                ten_bit: self.i2c_ten_bit,
                dst: ir_name,
            });
            return Some(out);
        }
        // ② `state.ok = bus.probe(…)` / `x = bus.probe(…)`
        if let Stmt::Assign {
            target,
            value:
                Expr::Periph {
                    handle,
                    method,
                    args,
                    fake,
                    ..
                },
        } = s
        {
            if !matches!(self.i2c_kind(handle)?.as_str(), k if k.starts_with("I2c")) {
                return None;
            }
            if method != "probe" {
                return None;
            }
            let dst = match target {
                AssignTarget::Local(n) => self.local_name(n),
                AssignTarget::StateField(n) => format!("state_{n}"),
                _ => {
                    self.diags.push(unsupported(
                        "I²C probe 的结果只能赋给局部变量或 `state` 标量字段",
                    ));
                    return Some(Vec::new());
                }
            };
            let Some((scl, i2c_s, msspeed, addr)) =
                self.i2c_probe_ir(handle, args, fake.as_deref())
            else {
                return Some(Vec::new());
            };
            return Some(vec![ir::Stmt::I2cProbe {
                scl,
                i2c_s,
                msspeed,
                addr,
                ten_bit: self.i2c_ten_bit,
                dst,
            }]);
        }
        // ③ 语句位置：`bus.probe(addr7)`（结果丢弃）
        if let Stmt::Expr(Expr::Periph {
            handle,
            method,
            args,
            fake,
            ..
        }) = s
        {
            if !matches!(self.i2c_kind(handle)?.as_str(), k if k.starts_with("I2c")) {
                return None;
            }
            if method != "probe" {
                return None;
            }
            let Some((scl, i2c_s, msspeed, addr)) =
                self.i2c_probe_ir(handle, args, fake.as_deref())
            else {
                return Some(Vec::new());
            };
            // 结果丢弃：仍要一个落点（emit 写 u8）
            let hidden = format!("__zl_i2c_probe_{}", self.aux_seq);
            self.aux_seq += 1;
            self.declare(&hidden, Type::U8);
            return Some(vec![ir::Stmt::I2cProbe {
                scl,
                i2c_s,
                msspeed,
                addr,
                ten_bit: self.i2c_ten_bit,
                dst: hidden,
            }]);
        }
        None
    }

    /// probe 的公共部分：查 periph/SCL 脚/speed（MSSPEED 公式）/地址实参。
    fn i2c_probe_ir(
        &mut self,
        handle: &str,
        args: &[Expr],
        fake: Option<&str>,
    ) -> Option<((u8, u8), u8, u8, ir::Expr)> {
        if let Some(f) = fake {
            self.diags.push(unsupported(format!(
                "I²C 的测试替身 `{f}` 在真机后端不可用（8051 下译不发射宿主替身；请在 test 块里用 `bind` + `zl test` 跑替身）"
            )));
            return None;
        }
        let Some(p) = self.i2c_periph(handle).cloned() else {
            self.diags.push(unsupported(format!(
                "I²C 句柄 `{handle}` 找不到 periph 声明（内部不一致）"
            )));
            return None;
        };
        if !p.kind.starts_with("I2c") {
            self.diags.push(unsupported(format!(
                "`{handle}.probe(…)`：句柄种类 `{}` 不是 I²C",
                p.kind
            )));
            return None;
        }
        if !p.kind.starts_with("I2c.Master") {
            self.diags.push(unsupported(format!(
                "`{handle}.probe(…)`：8051 只做 `I2c.Master`（硬件 I²C 主机），`{}` 未做",
                p.kind
            )));
            return None;
        }
        let Some((port, bit)) = p.pin else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有绑定 SCL 脚：8051 的硬件 I²C 需要 `on chip.p1_5` 一类的脚绑定\
                 （SDA 由 §21.1 的 I2C_S 表配对，手册印刷 p.735）"
            )));
            return None;
        };
        let Some((i2c_s, _sda_port, _sda_bit)) = Self::i2c_scl_map(port, bit) else {
            self.diags.push(unsupported(format!(
                "SCL 脚 P{port}.{bit} 不在 STC8H 的 I2C 脚表里（§21.1 印刷 p.735：\
                 P1.5/P2.5/P7.7/P3.2 四选一）；换脚或改芯片包"
            )));
            return None;
        };
        if args.len() != 1 {
            self.diags.push(unsupported(format!(
                "`{handle}.probe(…)` 的实参个数 {}（语言层签名是 `probe(u8)`；下译期不变量）",
                args.len()
            )));
            return None;
        }
        let ok_ty = if self.i2c_ten_bit {
            matches!(args[0].ty(), zl_mir::ir::Ty::U8 | zl_mir::ir::Ty::U16)
        } else {
            args[0].ty() == zl_mir::ir::Ty::U8
        };
        if !ok_ty {
            self.diags.push(unsupported(format!(
                "`{handle}.probe(…)` 的地址实参类型 `{}`（{}）",
                ty_name(args[0].ty()),
                if self.i2c_ten_bit {
                    "10 位模式应是 u8/u16"
                } else {
                    "7 位模式应是 u8"
                }
            )));
            return None;
        }
        // 总线速度：I2CCFG.MSSPEED = (FOSC/(2*speed) - 4) / 2（§21.3.1 印刷 p.737 的公式，
        // 手册例：24 MHz/400 kHz ⇒ MSSPEED=13）。必须整除且落在 0..=63。
        let clock = self.target.clock_hz;
        if clock == 0 {
            self.diags.push(unsupported(
                "I²C probe 需要板级时钟（`[clock] sysclk_hz`）：MSSPEED 由 FOSC 与 speed 算",
            ));
            return None;
        }
        let speed = p.i2c_hz.unwrap_or(100_000);
        let div = u64::from(clock) / (2 * u64::from(speed)); // FOSC/(2*speed)
        if div < 4 || (div - 4) % 2 != 0 {
            self.diags.push(unsupported(format!(
                "I²C 速度 {speed} Hz 无法用 FOSC={clock} 按手册公式得到整数 MSSPEED\
                 （(FOSC/(2*speed)-4)/2 = {}, 要求 ≥0 且为偶数；§21.3.1 p.737）",
                if div >= 4 { (div - 4) / 2 } else { 0 }
            )));
            return None;
        }
        let msspeed = (div - 4) / 2;
        if msspeed > 63 {
            self.diags.push(unsupported(format!(
                "I²C 速度 {speed} Hz：MSSPEED={msspeed} 超出 6 位（§21.3.1 p.737 只到 63）；\
                 提高 speed 或降低 FOSC"
            )));
            return None;
        }
        let addr = self.expr(&args[0])?;
        if !matches!(&addr, ir::Expr::U8(_) | ir::Expr::U16(_) | ir::Expr::Var(_)) {
            self.diags.push(unsupported(
                "I²C probe 的地址实参只做 u8/u16 常量或变量（8051 emit 只认这几种）",
            ));
            return None;
        }
        Some(((port, bit), i2c_s, msspeed as u8, addr))
    }

    // ── union 返回值的 I²C 方法（task-105：tag-only 最小子集）──────────────

    /// 取 `ret_ty` 的联合定义里 `Ok` / `Nack` 两个变体下标（tag 值）。
    ///
    /// 8051 的最小 union 表示 = **1 字节 tag**（无载荷）。变体下标来自 MIR 的
    /// `UnionDef.variants` 声明序（`spec/stdlib.json` 的 `returnsAny` 串），所以 tag 比较
    /// 就是 `CJNE A,#variant,rel`/`==` 条件，不需要额外运行期表。
    fn i2c_tags(&mut self, ret_ty: zl_mir::ir::Ty) -> Option<(u8, u8)> {
        let zl_mir::ir::Ty::Union(idx) = ret_ty else {
            self.diags.push(unsupported(format!(
                "I²C 方法的返回类型 `{}`（应当是 union）",
                ty_name(ret_ty)
            )));
            return None;
        };
        let Some(u) = self.program.union(idx) else {
            self.diags
                .push(unsupported("I²C 返回 union 的定义未知（下译期不变量）"));
            return None;
        };
        let mut ok = None;
        let mut nack = None;
        for (i, v) in u.variants.iter().enumerate() {
            if v.name == "Ok" {
                ok = Some(i as u8);
            }
            if v.name == "Nack" {
                nack = Some(i as u8);
            }
        }
        match (ok, nack) {
            (Some(o), Some(n)) => Some((o, n)),
            _ => {
                self.diags.push(unsupported(
                    "I²C 返回 union 里找不到 `Ok`/`Nack` 变体（下译期不变量）",
                ));
                None
            }
        }
    }

    /// I²C 数组实参 → (XDATA 数组名, 长度)。只认 state 数组/局部数组（与函数数组实参同口径）。
    fn i2c_buf_arg(&mut self, arg: &Expr) -> Option<(String, u16)> {
        let (name, idx) = match arg {
            Expr::Local(n, Ty::Array(idx)) => (self.local_name(n), *idx),
            Expr::StateField(n, Ty::Array(idx)) => (format!("state_{n}"), *idx),
            other => {
                self.diags.push(unsupported(format!(
                    "I²C 的数组实参 `{}`（只做 state 数组 / 局部数组；数组字面量/调用结果未做）",
                    expr_kind(other)
                )));
                return None;
            }
        };
        let Some(def) = self.program.array(idx) else {
            self.diags
                .push(unsupported("I²C 数组实参的数组定义未知（下译期不变量）"));
            return None;
        };
        if def.elem != Ty::U8 {
            self.diags.push(unsupported(format!(
                "I²C 缓冲元素类型 `{}`（8051 只做 `u8[N]`）",
                ty_name(def.elem)
            )));
            return None;
        }
        Some((name, def.len as u16))
    }

    /// I²C 外设 → (SCL, I2C_S, MSSPEED)（校验种类/绑脚/时钟/公式；probe 与 write/read 共用）。
    fn i2c_setup(&mut self, handle: &str, fake: Option<&str>) -> Option<((u8, u8), u8, u8)> {
        if let Some(f) = fake {
            self.diags.push(unsupported(format!(
                "I²C 的测试替身 `{f}` 在真机后端不可用（8051 下译不发射宿主替身；请在 test 块里用 `bind` + `zl test` 跑替身）"
            )));
            return None;
        }
        let Some(p) = self.i2c_periph(handle).cloned() else {
            self.diags.push(unsupported(format!(
                "I²C 句柄 `{handle}` 找不到 periph 声明（内部不一致）"
            )));
            return None;
        };
        if !p.kind.starts_with("I2c.Master") {
            self.diags.push(unsupported(format!(
                "8051 只做 `I2c.Master`（硬件 I²C 主机），`{}` 未做",
                p.kind
            )));
            return None;
        }
        let Some((port, bit)) = p.pin else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有绑定 SCL 脚：8051 的硬件 I²C 需要 `on chip.p1_5` 一类的脚绑定\
                 （SDA 由 §21.1 的 I2C_S 表配对，手册印刷 p.735）"
            )));
            return None;
        };
        let Some((i2c_s, _sp, _sb)) = Self::i2c_scl_map(port, bit) else {
            self.diags.push(unsupported(format!(
                "SCL 脚 P{port}.{bit} 不在 STC8H 的 I2C 脚表里（§21.1 印刷 p.735：\
                 P1.5/P2.5/P7.7/P3.2 四选一）；换脚或改芯片包"
            )));
            return None;
        };
        let clock = self.target.clock_hz;
        if clock == 0 {
            self.diags.push(unsupported(
                "I²C 需要板级时钟（`[clock] sysclk_hz`）：MSSPEED 由 FOSC 与 speed 算",
            ));
            return None;
        }
        let speed = p.i2c_hz.unwrap_or(100_000);
        let div = u64::from(clock) / (2 * u64::from(speed));
        if div < 4 || (div - 4) % 2 != 0 {
            self.diags.push(unsupported(format!(
                "I²C 速度 {speed} Hz 无法用 FOSC={clock} 按手册公式得到整数 MSSPEED\
                 （(FOSC/(2*speed)-4)/2 要 ≥0 且为偶数；§21.3.1 p.737）"
            )));
            return None;
        }
        let msspeed = (div - 4) / 2;
        if msspeed > 63 {
            self.diags.push(unsupported(format!(
                "I²C 速度 {speed} Hz：MSSPEED={msspeed} 超出 6 位（§21.3.1 p.737 只到 63）"
            )));
            return None;
        }
        Some(((port, bit), i2c_s, msspeed as u8))
    }

    /// I²C 的 write/read/write_read 调用 → 事务语句 ＋ **结果 tag 变量名**。
    ///
    /// 参数顺序按 `spec/stdlib.json`：`write(addr, in u8[])` / `read(addr, inout u8[])` /
    /// `write_read(addr, in u8[], inout u8[])`。
    fn i2c_transaction(&mut self, periph: &Expr) -> Option<(Vec<ir::Stmt>, String)> {
        let Expr::Periph {
            handle,
            method,
            args,
            fake,
            ret,
            ..
        } = periph
        else {
            return None;
        };
        if !method.as_str().eq_ignore_ascii_case("write")
            && method != "read"
            && method != "write_read"
        {
            return None;
        }
        let (scl, i2c_s, msspeed) = match self.i2c_setup(handle, fake.as_deref()) {
            Some(v) => v,
            None => return Some((Vec::new(), String::new())),
        };
        let Some((tag_ok, tag_nack)) = self.i2c_tags(*ret) else {
            return Some((Vec::new(), String::new()));
        };
        let addr_ty = args.first().map(|a| a.ty());
        let addr_ok = if self.i2c_ten_bit {
            matches!(
                addr_ty,
                Some(zl_mir::ir::Ty::U8) | Some(zl_mir::ir::Ty::U16)
            )
        } else {
            addr_ty == Some(zl_mir::ir::Ty::U8)
        };
        if !addr_ok {
            self.diags.push(unsupported(format!(
                "`{handle}.{method}(…)` 的地址实参类型（{}）",
                if self.i2c_ten_bit {
                    "10 位模式应是 u8/u16"
                } else {
                    "7 位模式应是 u8"
                }
            )));
            return Some((Vec::new(), String::new()));
        }
        let addr = match self.expr(&args[0]) {
            Some(a) if matches!(&a, ir::Expr::U8(_) | ir::Expr::U16(_) | ir::Expr::Var(_)) => a,
            _ => {
                self.diags.push(unsupported(
                    "I²C 地址实参只做 u8 常量或 u8 变量（8051 emit 只认这两种）",
                ));
                return Some((Vec::new(), String::new()));
            }
        };
        let tag = format!("__zl_i2c_tag_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&tag, Type::U8);
        let mut out = Vec::new();
        let st = match method.as_str() {
            "write" => {
                let Some(data) = args.get(1).and_then(|a| self.i2c_buf_arg(a)) else {
                    return Some((Vec::new(), tag));
                };
                ir::Stmt::I2cWrite {
                    scl,
                    i2c_s,
                    msspeed,
                    addr,
                    ten_bit: self.i2c_ten_bit,
                    data,
                    tag_ok,
                    tag_nack,
                    dst: tag.clone(),
                }
            }
            "read" => {
                let Some(buf) = args.get(1).and_then(|a| self.i2c_buf_arg(a)) else {
                    return Some((Vec::new(), tag));
                };
                ir::Stmt::I2cRead {
                    scl,
                    i2c_s,
                    msspeed,
                    addr,
                    ten_bit: self.i2c_ten_bit,
                    buf,
                    tag_ok,
                    tag_nack,
                    dst: tag.clone(),
                }
            }
            _ => {
                let Some(wdata) = args.get(1).and_then(|a| self.i2c_buf_arg(a)) else {
                    return Some((Vec::new(), tag));
                };
                let Some(rbuf) = args.get(2).and_then(|a| self.i2c_buf_arg(a)) else {
                    return Some((Vec::new(), tag));
                };
                ir::Stmt::I2cWriteRead {
                    scl,
                    i2c_s,
                    msspeed,
                    addr,
                    ten_bit: self.i2c_ten_bit,
                    wdata,
                    rbuf,
                    tag_ok,
                    tag_nack,
                    dst: tag.clone(),
                }
            }
        };
        out.push(st);
        Some((out, tag))
    }

    // ── STC8H 高级 PWM（task-123）──────────────────────────────────

    /// PWM 脚 → **（通道号, `PWMA_PS` 两-bit 编码）**（task-256 多通道）。
    ///
    /// 手册 §22.7.1 印刷 p.808 的 CxPS 脚表（只取**正输出 PWMxP**）：
    /// * ch1：00 ⇒ P1.0、01 ⇒ P2.0（10 ⇒ P6.0 **不是 bit 可寻址**，`disable()` 的 `CLR bit` 未做 ⇒ 不收）；
    /// * ch2：00 ⇒ P1.2、01 ⇒ P2.2（10 ⇒ P6.2 同样不收；11 无效）；
    /// * ch3：00 ⇒ P1.4、01 ⇒ P2.4（10 ⇒ P6.4 不收；11 无效）；
    /// * ch4：00 ⇒ P1.6、01 ⇒ P2.6、**11 ⇒ P3.4**（ch4 是唯一四编码全有效的通道；10 ⇒ P6.6 不收）。
    fn pwm_channel_pin(port: u8, bit: u8) -> Option<(u8, u8)> {
        match (port, bit) {
            (1, 0) => Some((1, 0b00)),
            (2, 0) => Some((1, 0b01)),
            (1, 2) => Some((2, 0b00)),
            (2, 2) => Some((2, 0b01)),
            (1, 4) => Some((3, 0b00)),
            (2, 4) => Some((3, 0b01)),
            (1, 6) => Some((4, 0b00)),
            (2, 6) => Some((4, 0b01)),
            (3, 4) => Some((4, 0b11)),
            _ => None,
        }
    }

    /// PWM 外设 → (脚, PS, PSCR, ARR, CCMR, CCER, ENO, BKR)。
    ///
    /// 频率口径：**ARR = 99（TOP+1 = 100）** ⇒ `set(percent)` 的 100 级量化就是 `CCR=percent`
    /// （运行期不需要除法）；`PSCR+1 = SYSclk/(hz*100)` 必须**整除**且在 1..=65536
    /// （PWMA_PSCR 16 位，分频 1~65536，手册 §22 印刷 p.775），否则 E8002（不猜、不夹）。
    /// **`PwmPair` 互补对 + 死区（task-155，L2）**：只做 `set(percent)`，死区来自
    /// `dead_time_ns`（PWMA_DTR，手册 §22.7.34 印刷 p.833）；其它方法 E8002 点名。
    ///
    /// 配置：PWMA 通道 1 的 PWM1P/PWM1N（P1.0/P1.1 = C1PS=00 或 P2.0/P2.1 = C1PS=01，
    /// 手册 §22.7.1 印刷 p.808）；ARR=99、PSCR+1=SYSclk/(hz*100) 必须整除（与单路边沿对齐同口径）；
    /// `CCER1 = CC1E|CC1NE`（互补，p.796-802）；`ENO=ENO1P|ENO1N`（p.809）；
    /// `BKR.MOE=1`（p.832）；`DTR` 死区编码按 §22.7.34 p.833 的表**精确匹配**（不近似：
    /// 不可精确表示 ⇒ E8002）。
    fn pwm_pair_stmt(
        &mut self,
        handle: &str,
        method: &str,
        args: &[Expr],
        fake: Option<&str>,
    ) -> Option<Vec<ir::Stmt>> {
        if let Some(f) = fake {
            self.diags.push(unsupported(format!(
                "PwmPair 的测试替身 `{f}` 在真机后端不可用（8051 下译不发射宿主替身）"
            )));
            return None;
        }
        let Some(p) = self.i2c_periph(handle).cloned() else {
            self.diags.push(unsupported(format!(
                "PwmPair 句柄 `{handle}` 找不到 periph 声明（内部不一致）"
            )));
            return None;
        };
        if !matches!(method, "set" | "enable" | "disable") {
            self.diags.push(unsupported(format!(
                "`{handle}.{method}(…)`：8051 的 `PwmPair` 只做 `set(percent)`/`enable`/\
                 `disable` + `dead_time_ns`（互补 + 死区，PWMA 通道 1）；`{method}` 未做 ✗ \
                 （`set_raw` 的 spec 签名是 **两个 u32**、语义未取证；`trip`/`release`/\
                 `is_tripped`/`cbc_active`/`fault_event`/`hz` 见 spec 的 `PwmPair` 方法表）"
            )));
            return Some(Vec::new());
        }
        let Some(p_pin) = p.pin else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有绑定 PWM1P 脚（`PwmPair` 需要 `on (chip.p1_0, chip.p1_1)`）"
            )));
            return Some(Vec::new());
        };
        let Some(n_pin) = self.program.periph_pin_b.get(handle).copied() else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有第二根脚（PWM1N）：`PwmPair` 需要双引脚绑定 \
                 `on (chip.p1_0, chip.p1_1)`（手册 §22.7.1 印刷 p.808）"
            )));
            return Some(Vec::new());
        };
        let Some(ps) = Self::pwm_pair_pin_map(p_pin, n_pin) else {
            self.diags.push(unsupported(format!(
                "`{handle}` 的互补脚对 P{}.{}/P{}.{} 未做：只做 PWM1P/PWM1N 的 P1.0/P1.1 \
                 （C1PS=00）或 P2.0/P2.1（C1PS=01）（手册 §22.7.1 印刷 p.808）",
                p_pin.0, p_pin.1, n_pin.0, n_pin.1
            )));
            return Some(Vec::new());
        };
        let Some(hz) = p.hz else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有写 `hz`：PwmPair 频率决定 PSCR/ARR（8051 不猜）"
            )));
            return Some(Vec::new());
        };
        if hz == 0 {
            self.diags
                .push(unsupported(format!("`{handle}` 的 `hz = 0`")));
            return Some(Vec::new());
        }
        let clock = self.target.clock_hz;
        if clock == 0 {
            self.diags.push(unsupported(
                "PwmPair 需要板级时钟（`[clock] sysclk_hz`）：PSCR = SYSclk/(hz*100) - 1",
            ));
            return Some(Vec::new());
        }
        let denom = u64::from(hz) * 100;
        if u64::from(clock) % denom != 0 {
            self.diags.push(unsupported(format!(
                "`{handle}` 的 hz = {hz} Hz 无法用 SYSclk = {clock} Hz 的 100 级计数精确表示\
                 （要求 SYSclk 能被 hz*100 整除；ARR 固定 99 ⇒ 100 级占空比，不四舍五入）"
            )));
            return Some(Vec::new());
        }
        let pscr1 = u64::from(clock) / denom;
        if !(1..=65536).contains(&pscr1) {
            self.diags.push(unsupported(format!(
                "`{handle}` 的 hz = {hz} Hz 需要 PSCR+1 = {pscr1} 超出 1..=65536（PSCR 16 位）"
            )));
            return Some(Vec::new());
        }
        let dtr = match p.dead_time_ns {
            None => 0u8,
            Some(ns) => {
                let Some(d) = Self::pwm_pair_dtr_encode(ns, clock) else {
                    self.diags.push(unsupported(format!(
                        "`{handle}` 的 `dead_time_ns = {ns}` 无法用 PWMA_DTR 的 8 位编码精确表示\
                         （§22.7.34 印刷 p.833 的分段表：DTG[7:5]=000/001/010/011 ⇒ DTG[7:0]×tCK_PSC；\
                         100/101 ⇒ (64+DTG[6:0])×2×tCK_PSC；110 ⇒ (32+DTG[5:0])×8；\
                         111 ⇒ (32+DTG[4:0])×16；tCK_PSC = 1/SYSclk；不近似）"
                    )));
                    return Some(Vec::new());
                };
                d
            }
        };
        // **PwmPair 固定占用 PWMA 通道 1**（task-256 起通道 1 也可能被普通 `Pwm` 用 ⇒ 互斥）：
        // 同一句柄重复调用复用初始化；通道 1 已被别的句柄占用 ⇒ E8002。
        if self.pwm_handle_channel.contains_key(handle) {
            // 同一句柄：初始化已发，继续走 set(percent)。
        } else if self.pwm_channels.contains(&1) {
            self.diags.push(unsupported(format!(
                "`{handle}` 是 `PwmPair`（PWMA 通道 1 的 PWM1P/PWM1N），但通道 1 已被另一个\
                 `Pwm`/`PwmPair` 句柄占用；互补对与单路输出不能共用通道 1"
            )));
            return Some(Vec::new());
        } else {
            self.pwm_channels.push(1);
            self.pwm_handle_channel.insert(handle.to_string(), 1);
            self.pwm_init_channel_done.push(1);
            self.pwm_group_done = true;
            self.pwm_group_hz = Some(hz);
            self.pwm_bkr = 0x80;
            self.pwm_cr1 = 0x01;
            self.pwm_init.push(ir::Stmt::PwmPairInit {
                p_pin,
                n_pin,
                ps,
                pscr: (pscr1 - 1) as u16,
                arr: 99,
                ccmr: 0x68,
                ccer: 0x05,
                eno: 0x03,
                bkr: 0x80,
                dtr,
            });
        }
        // **`enable()` / `disable()`**（task-258）：互补对的输出门控（ENO1P|ENO1N）。
        if method == "enable" || method == "disable" {
            if !args.is_empty() {
                self.diags.push(unsupported(format!(
                    "`{handle}.{method}(…)` 没有实参（spec 的 `PwmPair.{method}` 签名）"
                )));
                return Some(Vec::new());
            }
            return Some(vec![if method == "enable" {
                ir::Stmt::PwmPairEnable
            } else {
                ir::Stmt::PwmPairDisable { p_pin, n_pin }
            }]);
        }
        // set(percent)：CCR1 = percent（PWM 模式 1；占空比 = CCR/(ARR+1)）；常量越界 E4001。
        let Some(arg) = args.first() else {
            self.diags
                .push(unsupported(format!("`{handle}.set(…)` 缺实参")));
            return Some(Vec::new());
        };
        if arg.ty() != Ty::U8 {
            self.diags.push(unsupported(format!(
                "`{handle}.set(…)` 的实参类型（百分比是 u8）"
            )));
            return Some(Vec::new());
        }
        if let Expr::Const(Const::Int(pct), _) = arg {
            if *pct < 0 || *pct > 100 {
                let d = zl_diag::Diagnostic::new("E4001")
                    .arg("what", format!("`{handle}.set({pct})`"))
                    .arg("type", "PWM 占空比百分比范围 0..=100（PwmPair 同 Pwm）")
                    .arg("value", pct.to_string())
                    .note("`PwmPair.set` 的百分比超出 0..=100（`spec/stdlib.json`）");
                self.diags.push(d);
                return Some(Vec::new());
            }
        }
        let Some(e) = self.expr(arg) else {
            return Some(Vec::new());
        };
        {
            self.pwm_ccr_written = true;
            Some(vec![ir::Stmt::PwmSetPercent {
                channel: 1,
                percent: e,
            }])
        }
    }

    /// `PwmPair` 双引脚 → C1PS 编码（P1.0/P1.1=00、P2.0/P2.1=01；手册 §22.7.1 印刷 p.808）。
    fn pwm_pair_pin_map(p: (u8, u8), n: (u8, u8)) -> Option<u8> {
        match (p, n) {
            ((1, 0), (1, 1)) => Some(0x00),
            ((2, 0), (2, 1)) => Some(0x01),
            _ => None,
        }
    }

    /// `dead_time_ns` → `PWMA_DTR` 的 DTG[7:0]（§22.7.34 印刷 p.833 的表，**精确匹配**）：
    /// `tCK_PSC = 1/SYSclk`；000/001/010/011 ⇒ `DTG×tCK`；100/101 ⇒ `(64+DTG[6:0])×2×tCK`；
    /// 110 ⇒ `(32+DTG[5:0])×8×tCK`；111 ⇒ `(32+DTG[4:0])×16×tCK`。不可精确表示 ⇒ `None`。
    fn pwm_pair_dtr_encode(ns: u32, clock_hz: u32) -> Option<u8> {
        // ticks = ns × SYSclk / 1e9（整数 ns；不整除 ⇒ 不可精确）。
        let num = u64::from(ns) * u64::from(clock_hz);
        if num % 1_000_000_000 != 0 {
            return None;
        }
        let ticks = num / 1_000_000_000;
        if (1..=127).contains(&ticks) {
            return Some(ticks as u8);
        }
        if ticks % 2 == 0 {
            let d = ticks / 2;
            if (64..=191).contains(&d) {
                return Some(0x80 | (d - 64) as u8);
            }
        }
        if ticks % 8 == 0 {
            let d = ticks / 8;
            if (32..=95).contains(&d) {
                return Some(0xC0 | (d - 32) as u8);
            }
        }
        if ticks % 16 == 0 {
            let d = ticks / 16;
            if (32..=63).contains(&d) {
                return Some(0xE0 | (d - 32) as u8);
            }
        }
        None
    }

    fn pwm_setup(&mut self, handle: &str, fake: Option<&str>) -> Option<PwmSetup> {
        if let Some(f) = fake {
            self.diags.push(unsupported(format!(
                "PWM 的测试替身 `{f}` 在真机后端不可用（8051 下译不发射宿主替身；请在 test 块里用 `bind` + `zl test` 跑替身）"
            )));
            return None;
        }
        let Some(p) = self.i2c_periph(handle).cloned() else {
            self.diags.push(unsupported(format!(
                "PWM 句柄 `{handle}` 找不到 periph 声明（内部不一致）"
            )));
            return None;
        };
        if p.kind.starts_with("PwmPair") {
            self.diags.push(unsupported(format!(
                "`{handle}` 是 `PwmPair`（互补/死区对）未做 ✗：8051 本批只做单路 `Pwm` 输出\
                 （PWMA 通道 1；互补/死区/中心对齐见手册 §22 印刷 p.775-798，未实现）"
            )));
            return None;
        }
        if !p.kind.starts_with("Pwm") {
            return None;
        }
        if p.complementary == Some(true) {
            self.diags.push(unsupported(format!(
                "`{handle}` 的 `complementary = true`（互补输出）未做 ✗：需要 CC1NE/CC1NP 与\
                 死区寄存器 PWMA_DTR（手册 §22.7.32-33 印刷 p.831-832），本批只做单路"
            )));
            return None;
        }
        if p.dead_time_ns.is_some() {
            self.diags.push(unsupported(format!(
                "`{handle}` 的 `dead_time_ns`（死区时间）未做 ✗：PWMA_DTR 编码（手册 §22.7.33\
                 印刷 p.832）未取证到 ns 级换算表，不猜"
            )));
            return None;
        }
        let Some(hz) = p.hz else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有写 `hz`：PWM 频率决定 PSCR/ARR（8051 不猜）"
            )));
            return None;
        };
        if hz == 0 {
            self.diags
                .push(unsupported(format!("`{handle}` 的 `hz = 0`")));
            return None;
        }
        let Some((port, bit)) = p.pin else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有绑定输出脚：8051 的 `Pwm` 需要 `on chip.p1_0` 一类的脚绑定\
                 （PWMA 通道 1 脚表 C1PS：P1.0/P2.0，手册印刷 p.808）"
            )));
            return None;
        };
        let Some((channel, ps)) = Self::pwm_channel_pin(port, bit) else {
            self.diags.push(unsupported(format!(
                "PWM 输出脚 P{port}.{bit} 不是 8051 本批支持的脚：只做 PWMA 四个通道的**正输出**\
                 且需 bit 可寻址（ch1 P1.0/P2.0、ch2 P1.2/P2.2、ch3 P1.4/P2.4、\
                 ch4 P1.6/P2.6/P3.4；手册 §22.7.1 印刷 p.808；P6.x 不可位寻址 ⇒ 不收）"
            )));
            return None;
        };
        // **组内同频仲裁**：PWMA 单定时器四通道共用 PSCR/ARR ⇒ 所有 `Pwm` 句柄必须同频
        //（通道只决定占空比；§22.7.20 印刷 p.829「两组可设置不同频率」+ §22.8.14 四通道例程
        // 共用 ARR=0x0800 ⇒ 组内同频是推论 C，但例程是 A 级佐证）。
        if self.pwm_group_hz.is_some_and(|h| h != hz) {
            self.diags.push(unsupported(format!(
                "PWMA 是**单定时器四通道**（共用 PSCR/ARR）⇒ 同一程序里的多个 `Pwm` 句柄必须同频：\
                 已有 hz = {} 与 `{handle}` 的 hz = {hz} 不一致（各通道占空比独立、频率只能一个；\
                 §22.7.20 印刷 p.829 / §22.8.14 印刷 p.874-875）",
                self.pwm_group_hz.unwrap_or_default()
            )));
            return None;
        }
        let clock = self.target.clock_hz;
        if clock == 0 {
            self.diags.push(unsupported(
                "PWM 需要板级时钟（`[clock] sysclk_hz`）：PSCR = SYSclk/(hz*100) - 1",
            ));
            return None;
        }
        // ARR=99：边沿对齐一周期 = ARR+1 = 100 个计数；中心对齐一周期 = 上+下 = 2×(ARR+1) = 200
        //（推导，证据 B：§22.3.6 印刷 p.783 描述上/下计数；手册 §22.7.20 p.829 写作 ARR×2 ⇒
        // 差 1 个计数 ≈1%，真板未验证 ✗）。PSCR+1 = SYSclk/(hz×counts) 必须整除。
        let counts: u64 = if self.pwm_center_cms.is_some() {
            200
        } else {
            100
        };
        let denom = u64::from(hz) * counts;
        if u64::from(clock) % denom != 0 {
            self.diags.push(unsupported(format!(
                "PWM 的 `hz = {hz}` 在 SYSclk = {clock} Hz 下无法用 **100 级占空比分辨率**精确表示：\
                 PSCR+1 = SYSclk/(hz*{counts}) = {}/{} 不是整数（不猜/不夹；换一个能整除的 hz）",
                clock, denom
            )));
            return None;
        }
        let pscr1 = u64::from(clock) / denom;
        if !(1..=65536).contains(&pscr1) {
            self.diags.push(unsupported(format!(
                "PWM 的 `hz = {hz}` 需要预分频 {pscr1}，超出 PWMA_PSCR 的 1..=65536\
                 （手册 §22 印刷 p.775）"
            )));
            return None;
        }
        let pscr = (pscr1 - 1) as u16;
        let arr = 99u16; // TOP+1 = 100（spec 的 100 级量化）
        let bkr = 0x80u8; // MOE=1（§22.7.33 印刷 p.832）
        // CR1：CEN(B0)=1；中央对齐再写 CMS[1:0]（B6:B5）：01/10/11 ⇒ 0x21/0x41/0x61
        //（§22.7.4 印刷 p.811-812）。
        let cr1: u8 = match self.pwm_center_cms {
            Some(cms) => 0x01 | (cms << 5),
            None => 0x01,
        };
        // **通道分配 / 去重**：一个通道只能一个句柄；同一句柄多次调用复用。
        if let Some(prev) = self.pwm_handle_channel.get(handle) {
            if *prev != channel {
                self.diags.push(unsupported(format!(
                    "PWM 句柄 `{handle}` 之前解析到通道 {prev}、现在却是通道 {channel}\
                     （下译期不变量：句柄的引脚不会变）"
                )));
                return None;
            }
        } else if self.pwm_channels.contains(&channel) {
            self.diags.push(unsupported(format!(
                "PWMA 通道 {channel} 已被另一个 `Pwm` 句柄占用（一个通道只能一个句柄）：`{handle}`；\
                 多通道请换到别的脚（ch1 P1.0/P2.0、ch2 P1.2/P2.2、ch3 P1.4/P2.4、\
                 ch4 P1.6/P2.6/P3.4，§22.7.1 印刷 p.808）"
            )));
            return None;
        } else {
            self.pwm_channels.push(channel);
            self.pwm_handle_channel.insert(handle.to_string(), channel);
        }
        // `cc_irq = true` 的句柄：回填通道号（比较中断按通道选 `CCxIE`/`CCxIF` 位）。
        // **只做边沿对齐**（对齐=1）：手册 §22.7.9 印刷 p.817 对中心对齐的 `CCxIF` 置位方向
        // 有例外说明（§22.5.7 p.799 又说 CMS 决定方向）——两处表述不完全一致，且中心对齐下
        // 一次上/下计数可能置位两次 ⇒ 计数语义会变；本批不猜，中心对齐 + `cc_irq` ⇒ E8002。
        if self.pwm_cc_handle.as_deref() == Some(handle) {
            if self.pwm_center_cms.is_some() {
                self.diags.push(unsupported(format!(
                    "`{handle}(cc_irq = true)` 与中心对齐（`align = 2/3/4`）未做 ✗：\
                     `CCxIF` 在中心对齐模式下的置位方向手册表述有张力（§22.7.9 印刷 p.817\
                     的「中心对称模式下除外」 vs §22.5.7 p.799 的「CMS 决定方向」），本批只做\
                     边沿对齐（`align = 1`）⇒ 请去掉 align 或去掉 cc_irq"
                )));
            } else {
                self.pwm_cc_channel = Some(channel);
            }
        }
        let first_emit_for_channel = !self.pwm_init_channel_done.contains(&channel);
        if first_emit_for_channel {
            if channel == 1 {
                // **通道 1 仍走既有 `PwmInit`**（单通道程序的字节序列与老版本逐字节相同）。
                self.pwm_init.push(ir::Stmt::PwmInit {
                    pin: (port, bit),
                    ps,
                    pscr,
                    arr,
                    ccmr: 0x68, // OC1M=110（PWM 模式 1）+ OC1PE=1（§22 印刷 p.820）
                    ccer: 0x01 | if p.invert == Some(true) { 0x02 } else { 0 },
                    eno: 0x01, // ENO1P=1（§22.7.2 印刷 p.809）
                    bkr,
                    cr1,
                });
            } else {
                // **通道 2/3/4**：组级 + 通道级 + 末尾总闸（`PwmStart`）。
                if !self.pwm_group_done {
                    self.pwm_init.push(ir::Stmt::PwmGroupInit { pscr, arr });
                }
                self.pwm_init.push(ir::Stmt::PwmChannelInit {
                    channel,
                    pin: (port, bit),
                    ps,
                    invert: p.invert == Some(true),
                });
                self.pwm_need_start = true;
            }
            self.pwm_init_channel_done.push(channel);
            self.pwm_group_done = true;
            self.pwm_group_hz = Some(hz);
            self.pwm_bkr = bkr;
            self.pwm_cr1 = cr1;
        }
        Some((channel, (port, bit)))
    }

    /// E4001：`set_raw` 常量越界（spec：常量越界 ⇒ E4001 点名有效范围）。
    fn pwm_raw_out_of_range(&mut self, raw: i128, handle: &str) {
        let d = zl_diag::Diagnostic::new("E4001")
            .arg("what", format!("`{handle}.set_raw({raw})`"))
            .arg("type", "PWMA 通道的比较值范围 0..=99")
            .arg("value", raw.to_string())
            .note(
                "`set_raw` 的值超出该 PWM 的比较值范围 0..=99（ARR=99；`spec/stdlib.json` 的\
                 `Pwm.set_raw`）—— 本后端不夹取/不截断",
            );
        self.diags.push(d);
    }

    /// PWM 方法（set / set_raw / enable / disable）下译（task-123）。
    fn pwm_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        let Stmt::Expr(Expr::Periph {
            handle,
            method,
            args,
            fake,
            ..
        }) = s
        else {
            return None;
        };
        let kind = self.i2c_kind(handle)?;
        if !kind.starts_with("Pwm") {
            return None;
        }
        if kind.starts_with("PwmPair") {
            return self.pwm_pair_stmt(handle, method, args, fake.as_deref());
        }
        match method.as_str() {
            // **内部 `center` 初始化**（task-162）：MIR 仅对 `Pwm(align=2)` 在 `main` 开头注入；
            // 用户语法写不出（spec 没有这个方法）。这里只置位并触发初始化，不产生额外语句。
            m if m.starts_with("center") => {
                // MIR 传入模式号：align 2/3/4 ⇒ CMS=01/10/11（= align-1）。
                let align = match args.first() {
                    Some(Expr::Const(Const::Int(a), _)) => *a,
                    _ => {
                        self.diags.push(unsupported(
                            "内部 `center` 初始化语句缺模式参数（MIR 不变量；用户语法写不出）",
                        ));
                        return Some(Vec::new());
                    }
                };
                if !(2..=4).contains(&align) {
                    self.diags.push(unsupported(format!(
                        "内部 `center` 初始化语句的模式参数 align={align}（只允许 2/3/4 ⇒ CMS=01/10/11）"
                    )));
                    return Some(Vec::new());
                }
                let cms = (align - 1) as u8;
                if let Some(prev) = self.pwm_center_cms {
                    if prev != cms {
                        self.diags.push(unsupported(format!(
                            "PWMA 是单定时器四通道 ⇒ 同一程序里的多个 `Pwm` 必须同 `align`（共用\
                             CR1.CMS）：已有 CMS={prev}，`{handle}` 又要 CMS={cms} ⇒ E8002"
                        )));
                        return Some(Vec::new());
                    }
                }
                self.pwm_center_cms = Some(cms);
                let _ = self.pwm_setup(handle, fake.as_deref());
                Some(Vec::new())
            }
            "set" => {
                let Some((channel, _pin)) = self.pwm_setup(handle, fake.as_deref()) else {
                    return Some(Vec::new());
                };
                let Some(arg) = args.first() else {
                    self.diags
                        .push(unsupported(format!("`{handle}.set(…)` 缺实参")));
                    return Some(Vec::new());
                };
                if arg.ty() != Ty::U8 {
                    self.diags.push(unsupported(format!(
                        "`{handle}.set(…)` 的实参类型（百分比是 u8）"
                    )));
                    return Some(Vec::new());
                }
                if let Expr::Const(Const::Int(p), _) = arg {
                    if *p < 0 || *p > 100 {
                        let d = zl_diag::Diagnostic::new("E4001")
                            .arg("what", format!("`{handle}.set({p})`"))
                            .arg("type", "PWM 占空比百分比范围 0..=100")
                            .arg("value", p.to_string())
                            .note(
                                "`Pwm.set` 的百分比超出 0..=100（`spec/stdlib.json`）；\
                                 端点 0%/100% 由比较值 0/100 给出（STC8H PWM 模式 1，手册 p.820）",
                            );
                        self.diags.push(d);
                        return Some(Vec::new());
                    }
                }
                let Some(e) = self.expr(arg) else {
                    return Some(Vec::new());
                };
                {
                    self.pwm_ccr_written = true;
                    Some(vec![ir::Stmt::PwmSetPercent {
                        channel,
                        percent: e,
                    }])
                }
            }
            "set_raw" => {
                let Some((channel, _pin)) = self.pwm_setup(handle, fake.as_deref()) else {
                    return Some(Vec::new());
                };
                let Some(arg) = args.first() else {
                    self.diags
                        .push(unsupported(format!("`{handle}.set_raw(…)` 缺实参")));
                    return Some(Vec::new());
                };
                if arg.ty() != Ty::U16 {
                    self.diags.push(unsupported(format!(
                        "`{handle}.set_raw(…)` 的实参类型（比较值是 u16）"
                    )));
                    return Some(Vec::new());
                }
                if let Expr::Const(Const::Int(raw), _) = arg {
                    if *raw < 0 || *raw > 99 {
                        self.pwm_raw_out_of_range(*raw, handle);
                        return Some(Vec::new());
                    }
                }
                let Some(e) = self.expr(arg) else {
                    return Some(Vec::new());
                };
                {
                    self.pwm_ccr_written = true;
                    Some(vec![ir::Stmt::PwmSetRaw { channel, raw: e }])
                }
            }
            "enable" => {
                let Some((channel, _pin)) = self.pwm_setup(handle, fake.as_deref()) else {
                    return Some(Vec::new());
                };
                Some(vec![ir::Stmt::PwmEnable { channel }])
            }
            "disable" => {
                let Some((channel, pin)) = self.pwm_setup(handle, fake.as_deref()) else {
                    return Some(Vec::new());
                };
                Some(vec![ir::Stmt::PwmDisable { channel, pin }])
            }
            "hz" => {
                // **运行期改频**（task-149）：PWMA、ARR 固定 99；PSCR = (SYSclk/counts)/f - 1。
                // 中心对齐（task-162）时 counts = 2×(ARR+1) = 200（证据 B，真板未验证 ✗）。
                let Some(_setup) = self.pwm_setup(handle, fake.as_deref()) else {
                    return Some(Vec::new());
                };
                let Some(arg) = args.first() else {
                    self.diags
                        .push(unsupported(format!("`{handle}.hz(…)` 缺实参")));
                    return Some(Vec::new());
                };
                if arg.ty() != Ty::U32 {
                    self.diags.push(unsupported(format!(
                        "`{handle}.hz(…)` 的实参类型（频率是 u32）"
                    )));
                    return Some(Vec::new());
                }
                let clock = self.target.clock_hz;
                if clock == 0 {
                    self.diags.push(unsupported(
                        "PWM 运行期改频需要板级时钟（`[clock] sysclk_hz`）：SYSclk/100/hz 要算 PSCR",
                    ));
                    return Some(Vec::new());
                }
                let counts: u32 = if self.pwm_center_cms.is_some() {
                    200
                } else {
                    100
                };
                if clock % counts != 0 {
                    self.diags.push(unsupported(format!(
                        "PWM 运行期改频：SYSclk = {clock} Hz 不能被 **{counts}** 整除（ARR=99；\
                         边沿/中心对齐一周期分别 100/200 个计数），PSCR+1 = (SYSclk/{counts})/f \
                         无法定义 —— 8051 不猜"
                    )));
                    return Some(Vec::new());
                }
                let base = clock / counts;
                if let Expr::Const(Const::Int(v), _) = arg {
                    let f = *v;
                    // 范围：1..=SYSclk/100，且必须整除（0 / 越界 ⇒ E4001；不可整除 ⇒ E8002）。
                    if f <= 0 || f > i128::from(base) {
                        let d = zl_diag::Diagnostic::new("E4001")
                            .arg("what", format!("`{handle}.hz({f})`"))
                            .arg(
                                "type",
                                format!(
                                    "8051 PWM 运行期频率范围 1..={base} Hz\
                                     （SYSclk={clock}，每周期 {counts} 个计数；上限 = SYSclk/{counts}）"
                                ),
                            )
                            .arg("value", f.to_string())
                            .note(
                                "`Pwm.hz` 的频率超出该后端可达范围（不夹取；下限见 E8002 的整除约束）",
                            );
                        self.diags.push(d);
                        return Some(Vec::new());
                    }
                    if i128::from(base) % f != 0 {
                        self.diags.push(unsupported(format!(
                            "PWM 运行期改频：f = {f} Hz 无法用 SYSclk/{counts} = {base} 精确整除\
                             （避免四舍五入假装精确）⇒ 请换 f 或改声明期 `Pwm(hz = …)`"
                        )));
                        return Some(Vec::new());
                    }
                    let q = i128::from(base) / f;
                    if q > 65536 {
                        self.diags.push(unsupported(format!(
                            "PWM 运行期改频：f = {f} Hz 需要 PSCR+1 = {q} > 65536\
                             （PSCR 16 位，手册 §22 印刷 p.775）"
                        )));
                        return Some(Vec::new());
                    }
                }
                let Some(e) = self.expr(arg) else {
                    return Some(Vec::new());
                };
                Some(vec![ir::Stmt::PwmSetHz {
                    hz: e,
                    clock_hz: clock,
                    center: self.pwm_center_cms.is_some(),
                }])
            }
            other => {
                self.diags.push(unsupported(format!(
                    "8051 本批的 PWM 只做 `set`/`set_raw`/`enable`/`disable`/`hz`；\
                     `{handle}.{other}(…)` 未做 ✗（PWMB、捕获/比较中断、DMA 等未做；\
                     PWMA 通道 1~4 的正输出已支持，见手册 §22 印刷 p.775-880）"
                )));
                Some(Vec::new())
            }
        }
    }

    // ── STC8H 12 位 ADC（task-117）──────────────────────────────────

    /// ADC 脚 → `ADC_CHS[3:0]`（STC8H8K64U 列：ADC0..7 = P1.0..P1.7、ADC8..14 = P0.0..P0.6；
    /// 手册 §19.1.1 通道表 印刷 **p.678-679**；ADC15 = 内部 1.19V 不是普通脚 ⇒ 不映射）。
    fn adc_pin_channel(port: u8, bit: u8) -> Option<u8> {
        match (port, bit) {
            (1, 0..=7) => Some(bit),     // ADC0..7 = P1.0..P1.7
            (0, 0..=6) => Some(8 + bit), // ADC8..14 = P0.0..P0.6
            _ => None,
        }
    }

    /// ADC 外设 → (脚, 通道, ADCCFG 立即数)。
    ///
    /// `ADCCFG`（DEH，手册 §19.1.2 印刷 p.679-680）：B5=RESFMT（1 = 右对齐）、B3:0=SPEED，
    /// `FADC = SYSclk/2/(SPEED+1)`；12 位最快 800 kHz（§19 印刷 p.677）⇒
    /// `SPEED = ceil(SYSclk/2/800k) - 1`（超过 15 ⇒ 时钟太高，点名）。
    fn adc_setup(&mut self, handle: &str, fake: Option<&str>) -> Option<((u8, u8), u8, u8)> {
        if let Some(f) = fake {
            self.diags.push(unsupported(format!(
                "ADC 的测试替身 `{f}` 在真机后端不可用（8051 下译不发射宿主替身；请在 test 块里用 `bind` + `zl test` 跑替身）"
            )));
            return None;
        }
        let Some(p) = self.i2c_periph(handle).cloned() else {
            self.diags.push(unsupported(format!(
                "ADC 句柄 `{handle}` 找不到 periph 声明（内部不一致）"
            )));
            return None;
        };
        let kind = p.kind.clone();
        if !(kind.starts_with("Adc") || kind.starts_with("AnalogIn")) {
            return None;
        }
        // 分辨率：STC8H8K64U 是 12 位 ADC（手册 §19 表头 印刷 p.677）；
        // 10 位是 STC8H1K08/1K28 系列，本芯片包不适用 ⇒ 不猜、点名。
        if let Some(bits) = p.resolution_bits {
            if bits != 12 {
                self.diags.push(unsupported(format!(
                    "`{handle}` 的 `resolution_bits = {bits}`：STC8H8K64U 是 **12 位** ADC\
                     （手册 §19 印刷 p.677 的型号表）；10 位只存在于 STC8H1K08/1K28 系列 ⇒ 8051 不猜"
                )));
                return None;
            }
        }
        if self.adc_epwmt && p.continuous == Some(true) {
            self.diags.push(unsupported(format!(
                "`{handle}` 同时配了 `trigger = Pwm` 与 `continuous = true`：PWM 实时触发 ADC（\
                 ADC_EPWMT）与软件续转是两种互斥的采样驱动方式（§19.1.1 p.678 / §22.7.5 p.812-813）"
            )));
            return None;
        }
        if p.continuous == Some(true) {
            // **软件续转**（task-170）：STC8H ADC 无硬件连续位（ADC_CONTR/ADCCFG 位表
            // 印刷 p.678-680），只能按手册 ISR 例（印刷 p.690-691）在每次读完后续写 ADC_START。
            self.adc_continuous = true;
        }
        // **`Adc(irq = true)`（task-219b）**：ADC 完成中断采样（向量 002BH + `IE.EADC`）。
        // 与 `continuous`/`trigger` 互斥（三种采样驱动方式只能选一种）。
        let want_adc_irq = self.adc_irq_handles.iter().any(|h| h == handle);
        if want_adc_irq && self.adc_continuous {
            self.diags.push(unsupported(format!(
                "`{handle}` 同时配了 `irq = true` 与 `continuous = true`：中断驱动与软件续转\
                 是两种采样驱动方式（前者由 ISR 续转、后者由 read() 续转），只能选一个"
            )));
            return None;
        }
        if want_adc_irq && self.adc_epwmt {
            self.diags.push(unsupported(format!(
                "`{handle}` 同时配了 `irq = true` 与 `trigger = Pwm`：PWM 触发（ADC_EPWMT）由 TRGO\
                 启动转换，与 ADC 完成中断的 ISR 续转冲突，本批只能选一个"
            )));
            return None;
        }
        let Some((port, bit)) = p.pin else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有绑定模拟输入脚：8051 的 ADC 需要 `on chip.p1_0` 一类的脚绑定\
                 （通道号由 §19.1.1 的通道表给出，手册印刷 p.678-679）"
            )));
            return None;
        };
        let Some(channel) = Self::adc_pin_channel(port, bit) else {
            self.diags.push(unsupported(format!(
                "模拟输入脚 P{port}.{bit} 不是 STC8H8K64U 的 ADC 通道（§19.1.1 印刷 p.678-679：\
                 ADC0..7 = P1.0..P1.7、ADC8..14 = P0.0..P0.6）；换脚或改芯片包"
            )));
            return None;
        };
        let clock = self.target.clock_hz;
        if clock == 0 {
            self.diags.push(unsupported(
                "ADC 需要板级时钟（`[clock] sysclk_hz`）：SPEED = ceil(SYSclk/2/800k) - 1",
            ));
            return None;
        }
        // ADC 工作时钟 ≤ 12 位 ADC 最快 800 kHz（§19 印刷 p.677）。
        let need = u64::from(clock).div_ceil(2 * 800_000);
        if need > 16 {
            self.diags.push(unsupported(format!(
                "ADC 的 SYSclk = {clock} Hz 太高：`FADC = SYSclk/2/(SPEED+1)` 在 SPEED 最大 15 时\
                 仍 > 800 kHz（12 位 ADC 最快 800 kHz，手册 §19 印刷 p.677）"
            )));
            return None;
        }
        let speed = need.saturating_sub(1).min(15) as u8;
        let adccfg = 0x20 | speed; // RESFMT=1（右对齐）+ SPEED
        if self.adc_epwmt && self.adc_epwmt_init.is_empty() {
            // PWM 实时触发 ADC：ADC_CONTR = ADC_POWER|ADC_EPWMT|CHS（不写 START），
            // 电源稳定等待后由 PWM TRGO 置 START（官方范例 §22.8.18 印刷 p.877-878）。
            self.adc_epwmt_init.push(ir::Stmt::AdcInitEpwmt {
                pin: (port, bit),
                channel,
                adccfg,
            });
        }
        if self.adc_continuous && self.adc_init.is_empty() {
            // 第一次使用：开电源+选通道+启动第一次转换（之后 read() 续转）。
            self.adc_init.push(ir::Stmt::AdcInitContinuous {
                pin: (port, bit),
                channel,
                adccfg,
            });
        }
        if want_adc_irq {
            // 同一句柄的多个方法调用是正常的（read/read_mv/irq_count…）；只有**另一个句柄**
            // 也配了 irq 才报——否则 `let raw = adc.read(); let mv = adc.read_mv()` 会被误杀。
            match &self.adc_irq_handle {
                Some(h) if h != handle => {
                    self.diags.push(unsupported(format!(
                        "多个 ADC 配了 `irq = true`（已占用句柄 `{h}`，这里又用 `{handle}`）：\
                         8051 本批只做单 ADC 实例的完成中断（一个向量 002BH）"
                    )));
                }
                Some(_) => {}
                None => {
                    self.adc_irq_handle = Some(handle.to_string());
                    self.adc_irq_setup = Some(((port, bit), channel, adccfg));
                }
            }
        }
        Some(((port, bit), channel, adccfg))
    }

    /// union 的**成功变体**（唯一带 u16 载荷的变体；AnalogIn/Adc 的 `read()` 语义）。
    fn adc_success_variant(&mut self, idx: u16) -> Option<u16> {
        let Some(u) = self.program.union(idx) else {
            self.diags
                .push(unsupported("ADC 结果 union 的定义未知（下译期不变量）"));
            return None;
        };
        let mut found = None;
        for (i, v) in u.variants.iter().enumerate() {
            if matches!(v.payload, Some(Ty::U16)) {
                if found.is_some() {
                    self.diags.push(unsupported(format!(
                        "ADC 结果 union `{}` 有多个 u16 载荷变体：无法判断哪个是成功读数",
                        u.name
                    )));
                    return None;
                }
                found = Some(i as u16);
            }
        }
        match found {
            Some(i) => Some(i),
            None => {
                self.diags.push(unsupported(
                    "ADC 结果 union 里没有 u16 载荷变体（`read()` 的成功读数该落在哪个变体上？）",
                ));
                None
            }
        }
    }

    /// 一次 ADC 转换写入 `dst`（u16 变量，DATA）；返回 IR 语句。
    fn adc_read_ir(&mut self, setup: ((u8, u8), u8, u8), dst: String) -> Vec<ir::Stmt> {
        let (pin, channel, adccfg) = setup;
        if self.adc_irq_setup.is_some() {
            // 中断模式：ISR（002BH）已把最新结果搬进隐藏槽；这里只等"就绪"并取走。
            return vec![ir::Stmt::AdcReadLatest { dst }];
        }
        if self.adc_epwmt {
            // PWM 触发：只等 FLAG/清/读结果；不写 START、不续转（TRGO 每周期置 START）。
            return vec![ir::Stmt::AdcReadEpwmt { dst }];
        }
        if self.adc_continuous {
            // 软件续转：初始化已开电源/选通道/启动一次；这里等 FLAG→清→读→重写 START。
            return vec![ir::Stmt::AdcReadContinuous { channel, dst }];
        }
        vec![ir::Stmt::AdcRead {
            pin,
            channel,
            adccfg,
            dst,
        }]
    }

    /// **`read_mv()`**（task-144）：两次转换（先内部 BGV 通道 15、再目标通道）+ 毫伏换算，
    /// 底层能力见 `ir::Stmt::AdcReadMv`（task-141，公式/页号/证据等级都在那里）。
    /// 与 `read()` 共用同一套 `adc_setup` 推导（通道/`adccfg`/时钟）。
    fn adc_read_mv_ir(&mut self, setup: ((u8, u8), u8, u8), dst: String) -> Vec<ir::Stmt> {
        if self.adc_epwmt {
            // **`trigger = Pwm` + `read_mv()`（task-262）**：同中断/续转模式的口径——初始化时做
            // 一次轮询 BGV 校准（**必须插在 `AdcInitEpwmt` 之前**，即 PWM 触发开始之前），运行期
            // `read_mv()` = 等一次 TRGO 触发的转换（`AdcReadEpwmt`）→ 用校准值换算 ⇒ 不切通道、
            // 不改触发通道。**假定 VCC 运行期不变**（真板未验证 ✗）。
            let (_, _channel, adccfg) = setup;
            if !self.adc_bgv_declared {
                self.adc_bgv_declared = true;
                self.declare("__zl_adc_bgv", ir::Type::U16);
            }
            self.adc_mv_used = true;
            if !self
                .adc_epwmt_init
                .iter()
                .any(|s| matches!(s, ir::Stmt::AdcMvCalib { .. }))
            {
                self.adc_epwmt_init
                    .insert(0, ir::Stmt::AdcMvCalib { adccfg });
            }
            let tmp = format!("__zl_adc_mvraw_{}", self.aux_seq);
            self.aux_seq += 1;
            self.declare(&tmp, ir::Type::U16);
            return vec![
                ir::Stmt::AdcReadEpwmt { dst: tmp.clone() },
                ir::Stmt::AdcReadMvFromRaw {
                    raw: tmp,
                    dst: dst.clone(),
                },
            ];
        }
        if self.adc_irq_setup.is_some() {
            // **中断模式 `read_mv()`（task-260）**：初始化时做一次轮询 BGV 校准（存进隐藏槽
            // `__zl_adc_bgv`），`read_mv()` 只用 ISR 存的 `__zl_adc_latest` 换算 ⇒ 不切换通道、
            // 不与 ISR 续转冲突。**假定 VCC 运行期不变**（校准只做一次；真板未验证 ✗）。
            self.adc_mv_used = true;
            if !self.adc_bgv_declared {
                self.adc_bgv_declared = true;
                self.declare("__zl_adc_bgv", ir::Type::U16);
            }
            return vec![ir::Stmt::AdcReadMvIrq { dst }];
        }
        if self.adc_continuous {
            // **`continuous = true` + `read_mv()`（task-261）**：同中断模式的口径——初始化时做一次
            // 轮询 BGV 校准（**必须插在续转首次启动之前**），运行期先取一次续转读数、再用校准值
            // 换算 ⇒ 不切通道、不打断续转。**假定 VCC 运行期不变**（真板未验证 ✗）。
            let (_, channel, adccfg) = setup;
            if !self.adc_bgv_declared {
                self.adc_bgv_declared = true;
                self.declare("__zl_adc_bgv", ir::Type::U16);
            }
            self.adc_mv_used = true;
            if !self
                .adc_init
                .iter()
                .any(|s| matches!(s, ir::Stmt::AdcMvCalib { .. }))
            {
                self.adc_init.insert(0, ir::Stmt::AdcMvCalib { adccfg });
            }
            let tmp = format!("__zl_adc_mvraw_{}", self.aux_seq);
            self.aux_seq += 1;
            self.declare(&tmp, ir::Type::U16);
            return vec![
                ir::Stmt::AdcReadContinuous {
                    channel,
                    dst: tmp.clone(),
                },
                ir::Stmt::AdcReadMvFromRaw {
                    raw: tmp,
                    dst: dst.clone(),
                },
            ];
        }
        let (pin, channel, adccfg) = setup;
        vec![ir::Stmt::AdcReadMv {
            pin,
            channel,
            adccfg,
            dst,
        }]
    }

    /// 把 ADC 原始读数构造成 union 值（tag=成功变体、payload=原始 u16）。
    fn adc_union_stmts(
        &mut self,
        setup: ((u8, u8), u8, u8),
        name: &str,
        idx: u16,
    ) -> Option<Vec<ir::Stmt>> {
        let (tag, pl, plty) = self.union_slots(name, idx)?;
        let success = self.adc_success_variant(idx)?;
        let tmp = format!("__zl_adc_raw_{}", self.aux_seq);
        self.aux_seq += 1;
        self.declare(&tmp, Type::U16);
        let mut out = self.adc_read_ir(setup, tmp.clone());
        out.push(ir::Stmt::Assign {
            name: tag,
            value: ir::Expr::U8(success as u8),
        });
        let payload = if plty == Type::U16 {
            ir::Expr::Var(tmp)
        } else {
            ir::Expr::Cast(Box::new(ir::Expr::Var(tmp)), plty)
        };
        out.push(ir::Stmt::Assign {
            name: pl,
            value: payload,
        });
        Some(out)
    }

    /// ADC 结果 union 的隐藏槽（`match adc.read() { … }` 用）。
    fn adc_hidden_union(&mut self, idx: u16) -> Option<(String, String, Type)> {
        let tag = format!("__zl_adc_tag_{}", self.aux_seq);
        let pl = format!("__zl_adc_pl_{}", self.aux_seq);
        self.aux_seq += 1;
        let plty = self.union_payload_ty(idx)?;
        self.declare(&tag, Type::U8);
        self.declare(&pl, plty);
        Some((tag, pl, plty))
    }

    /// ADC 的 `read()` 下译（union/标量/`match` 三种上下文；task-117）。
    fn adc_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        // 取出 "ADC 读" 调用的 periph 表达式（方法名 read、族是 Adc/AnalogIn）。
        // `read()`（`ret` = 联合/原始码标量）与 `read_mv()`（`ret` = u16 毫伏）都归 ADC 语句。
        let is_adc_read = |e: &Expr| -> bool {
            matches!(
                e,
                Expr::Periph { method, ret, .. }
                    if (method == "read" || method == "read_mv")
                        && (matches!(ret, Ty::Union(_))
                            || matches!(ret, Ty::U8 | Ty::U16 | Ty::U32))
            )
        };
        // 方法名 → 底层 IR 语句（read = 一次转换；read_mv = 两次转换 + 毫伏换算）。
        let adc_ir = |this: &mut Self,
                      setup: ((u8, u8), u8, u8),
                      method: &str,
                      dst: String|
         -> Vec<ir::Stmt> {
            if method == "read_mv" {
                this.adc_read_mv_ir(setup, dst)
            } else {
                this.adc_read_ir(setup, dst)
            }
        };
        match s {
            // `let r: Reading = adc.read()`（union 上下文）
            Stmt::Let {
                name,
                ty: Ty::Union(idx),
                value: e,
            } if is_adc_read(e) => {
                let Expr::Periph { handle, fake, .. } = e else {
                    return None;
                };
                let kind = self.i2c_kind(handle)?;
                if !(kind.starts_with("Adc") || kind.starts_with("AnalogIn")) {
                    return None;
                }
                let setup = self.adc_setup(handle, fake.as_deref())?;
                self.adc_union_stmts(setup, name, *idx)
            }
            // `let x: u16 = adc.read()`（标量上下文，语义同 C 侧 `zl_any_u16`：取载荷）
            Stmt::Let {
                name,
                ty: Ty::U16,
                value: e,
            } if is_adc_read(e) => {
                let Expr::Periph { handle, fake, .. } = e else {
                    return None;
                };
                let kind = self.i2c_kind(handle)?;
                if !(kind.starts_with("Adc") || kind.starts_with("AnalogIn")) {
                    return None;
                }
                let Expr::Periph { method, .. } = e else {
                    return None;
                };
                let setup = self.adc_setup(handle, fake.as_deref())?;
                let ir_name = self.local_name(name);
                self.declare(&ir_name, Type::U16);
                Some(adc_ir(self, setup, method, ir_name))
            }
            // `state.x = adc.read()` / `x = adc.read()`（标量上下文）
            Stmt::Assign { target, value: e } if is_adc_read(e) => {
                let Expr::Periph { handle, fake, .. } = e else {
                    return None;
                };
                let kind = self.i2c_kind(handle)?;
                if !(kind.starts_with("Adc") || kind.starts_with("AnalogIn")) {
                    return None;
                }
                let setup = self.adc_setup(handle, fake.as_deref())?;
                let Expr::Periph { method, .. } = e else {
                    return None;
                };
                let Some(dst) = self.assign_target_name(target) else {
                    self.diags.push(unsupported(
                        "ADC `read()`/`read_mv()` 的赋值目标（只做局部变量/`state` 的 u16 字段）",
                    ));
                    return Some(Vec::new());
                };
                Some(adc_ir(self, setup, method, dst))
            }
            // `match adc.read() { Lux(v) => …, NoData => … }`（语句位置）
            Stmt::Match {
                scrutinee: e @ Expr::Periph { ret, .. },
                arms,
            } if is_adc_read(e) => {
                let Ty::Union(idx) = *ret else {
                    self.diags.push(unsupported(
                        "`match adc.read()` 的分支模式没能推出联合类型（请显式写 `let r: T = adc.read()` 再 match）",
                    ));
                    return Some(Vec::new());
                };
                let Expr::Periph { handle, fake, .. } = e else {
                    return None;
                };
                let setup = self.adc_setup(handle, fake.as_deref())?;
                let success = self.adc_success_variant(idx)?;
                let (tag, pl, plty) = self.adc_hidden_union(idx)?;
                let mut out = self.adc_read_ir(setup, pl.clone());
                out.push(ir::Stmt::Assign {
                    name: tag.clone(),
                    value: ir::Expr::U8(success as u8),
                });
                let chain = self.union_match_chain(&tag, Some((&pl, plty)), arms, None)?;
                out.extend(chain);
                Some(out)
            }
            // `let x = match adc.read() { … }` / `state.x = match adc.read() { … }`（值位置）
            Stmt::Let {
                name,
                ty,
                value:
                    Expr::Match {
                        scrutinee: boxed,
                        arms,
                        ..
                    },
            } if is_adc_read(boxed) => {
                let Expr::Periph {
                    handle, fake, ret, ..
                } = &**boxed
                else {
                    return None;
                };
                let Ty::Union(idx) = *ret else {
                    self.diags
                        .push(unsupported("`match adc.read()` 推不出联合类型"));
                    return Some(Vec::new());
                };
                let setup = self.adc_setup(handle, fake.as_deref())?;
                let success = self.adc_success_variant(idx)?;
                let Some(t) = ty_of(*ty) else {
                    self.diags.push(unsupported(format!(
                        "ADC 值位置 match 的结果类型 `{}`（8051 只做标量）",
                        ty_name(*ty)
                    )));
                    return Some(Vec::new());
                };
                let ir_name = self.local_name(name);
                self.declare(&ir_name, t);
                let (tag, pl, plty) = self.adc_hidden_union(idx)?;
                let mut out = self.adc_read_ir(setup, pl.clone());
                out.push(ir::Stmt::Assign {
                    name: tag.clone(),
                    value: ir::Expr::U8(success as u8),
                });
                out.extend(self.union_match_chain(
                    &tag,
                    Some((&pl, plty)),
                    arms,
                    Some((&ir_name, t)),
                )?);
                Some(out)
            }
            _ => None,
        }
    }

    // ── union 带载荷变体 + match 值位置（task-113）────────────────────

    /// union 定义里**载荷槽的类型**：按所有变体载荷的最大字节数取 `U8`/`U16`/`U32`
    /// （静态槽方案：每个 union 值 = 1 字节 tag ＋ 一个定宽 payload 槽）。
    ///
    /// 载荷类型只收 `u8/u16/u32`（8051 的标量寄存器宽度）；其它（数组/记录/联合/字符串）点名。
    fn union_payload_ty(&mut self, idx: u16) -> Option<Type> {
        let Some(u) = self.program.union(idx) else {
            self.diags
                .push(unsupported("union 定义未知（下译期不变量）"));
            return None;
        };
        let mut widest = Type::U8;
        for v in &u.variants {
            let Some(p) = v.payload else { continue };
            let Some(pt) = ty_of(p) else {
                self.diags.push(unsupported(format!(
                    "union `{}` 的变体 `{}` 的载荷类型 `{}`（8051 只做 u8/u16/u32 载荷）",
                    u.name,
                    v.name,
                    ty_name(p)
                )));
                return None;
            };
            if pt.size() > widest.size() {
                widest = pt;
            }
        }
        Some(widest)
    }

    /// union 是否有任何带载荷变体（全是无载荷变体 ⇒ **不分配 payload 槽**，
    /// 这样 tag-only union 的既有产物字节不变，见 task-113 的"既有产物逐字节不变"）。
    fn union_has_payload(&self, idx: u16) -> bool {
        self.program
            .union(idx)
            .is_some_and(|u| u.variants.iter().any(|v| v.payload.is_some()))
    }

    /// union 局部变量的两个槽：tag 变量名（`u8`）与 payload 变量名（定宽），必要时登记。
    ///
    /// 命名沿用 8051 后端的静态槽风格：tag 就是变量本身（`buf`），payload 是 `buf__pl`。
    fn union_slots(&mut self, name: &str, idx: u16) -> Option<(String, String, Type)> {
        let plty = self.union_payload_ty(idx)?;
        let tag = self.local_name(name);
        let pl = format!("{tag}__pl");
        self.declare(&tag, Type::U8);
        self.declare(&pl, plty);
        Some((tag, pl, plty))
    }

    /// 把 MIR 表达式转成 `want` 类型（不同宽度加 `Cast`；同宽不加）。
    fn cast_to(&mut self, e: &Expr, want: Type) -> Option<ir::Expr> {
        let v = self.expr(e)?;
        // MIR 的表达式类型决定是否需要显式 Cast。
        let have = ty_of(e.ty());
        match have {
            Some(t) if t == want => Some(v),
            Some(t) => {
                // u8/u16/u32 之间的零扩展/截断（8051 emit 的 Cast 语义：窄→宽零扩展，宽→窄取低字节）。
                let _ = t;
                Some(ir::Expr::Cast(Box::new(v), want))
            }
            None => {
                self.diags.push(unsupported(format!(
                    "union 载荷表达式 `{}` 的类型 `{}`（8051 只做 u8/u16/u32 载荷）",
                    e.name_hint(),
                    ty_name(e.ty())
                )));
                None
            }
        }
    }

    /// **构造带载荷变体**：`let x = Lux(300)` / `x = Lux(300)`（`x` 是 union 局部变量）。
    ///
    /// 机器码形状：`MOV tag,#variant` + payload 槽按变体载荷宽度写入（零扩展/截断见 [`Self::cast_to`]）。
    fn union_ctor_stmts(&mut self, target: &str, variant_expr: &Expr) -> Option<Vec<ir::Stmt>> {
        let Expr::Variant { ty, variant, arg } = variant_expr else {
            return None;
        };
        let Ty::Union(idx) = *ty else {
            self.diags
                .push(unsupported("变体构造的类型不是 union（下译期不变量）"));
            return None;
        };
        let (tag, pl, plty) = self.union_slots(target, idx)?;
        let mut out = vec![ir::Stmt::Assign {
            name: tag,
            value: ir::Expr::U8(*variant as u8),
        }];
        if let Some(a) = arg {
            let Some(v) = self.cast_to(a, plty) else {
                return Some(Vec::new());
            };
            out.push(ir::Stmt::Assign { name: pl, value: v });
        }
        Some(out)
    }

    /// union 值（局部变量 / `state` 字段）的槽：`(tag 槽, Option<(payload 槽, payload 类型)>)`。
    ///
    /// 命名与 task-113 一致：tag = 变量本名、payload = `<名>__pl`；`state` 字段是
    /// `state_<字段>` / `state_<字段>__pl`。tag-only union **不分配 payload 槽**（规则不变）。
    fn union_expr_slots(&mut self, e: &Expr) -> Option<(String, Option<(String, Type)>)> {
        let (tag, idx) = match e {
            Expr::Local(n, zl_mir::ir::Ty::Union(idx)) => {
                // **union 形参**：槽由 `Function.params` 分配（不 declare），直接复用。
                if let Some(slots) = self.param_union_slots.get(n) {
                    return Some(slots.clone());
                }
                (self.local_name(n), *idx)
            }
            Expr::StateField(n, zl_mir::ir::Ty::Union(idx)) => (format!("state_{n}"), *idx),
            _ => return None,
        };
        self.declare(&tag, Type::U8);
        if !self.union_has_payload(idx) {
            return Some((tag, None));
        }
        let plty = self.union_payload_ty(idx)?;
        let pl = format!("{tag}__pl");
        self.declare(&pl, plty);
        Some((tag, Some((pl, plty))))
    }

    /// `match` 的判别式若是 union 局部变量/`state` 字段，返回它的槽。
    fn union_scrutinee_slots(
        &mut self,
        scrutinee: &Expr,
    ) -> Option<(String, Option<(String, Type)>)> {
        self.union_expr_slots(scrutinee)
    }

    /// 赋值目标（局部变量 / `state` 字段）的 union 槽（tag 必登记；有载荷 union 再登记 payload）。
    fn union_target_slots(
        &mut self,
        target: &AssignTarget,
        idx: u16,
    ) -> Option<(String, Option<(String, Type)>)> {
        let tag = match target {
            AssignTarget::Local(n) => self.local_name(n),
            AssignTarget::StateField(n) => format!("state_{n}"),
            _ => return None,
        };
        self.declare(&tag, Type::U8);
        if !self.union_has_payload(idx) {
            return Some((tag, None));
        }
        let plty = self.union_payload_ty(idx)?;
        let pl = format!("{tag}__pl");
        self.declare(&pl, plty);
        Some((tag, Some((pl, plty))))
    }

    /// **union 复制**（task-145 L1）：tag ＋ payload 整块复制（tag-only union 只复制 1 字节）。
    ///
    /// tag/payload 槽都是 **DATA 标量**槽（本后端的静态槽恒在 DATA）⇒ `ir::Stmt::Assign`
    /// 在 emit 里发 `MOV A,direct`（E5）/ `MOV direct,A`（F5）各一次；不存在 DATA↔XDATA 混合。
    /// 指令出处：STC8H 手册指令集 `MOV A,direct`/`MOV direct,A` —— PDF **p.386-388**（印刷
    /// **p.364-366**）。tag+payload ≤ 5 字节（1 + u32 4），逐段直接复制，无循环/DMA。
    fn union_copy_stmts(
        &mut self,
        dst_tag: &str,
        dst_pl: Option<(&str, Type)>,
        src_tag: &str,
        src_pl: Option<(&str, Type)>,
    ) -> Vec<ir::Stmt> {
        let mut out = vec![ir::Stmt::Assign {
            name: dst_tag.to_string(),
            value: ir::Expr::Var(src_tag.to_string()),
        }];
        if let (Some((dp, _)), Some((sp, _))) = (dst_pl, src_pl) {
            out.push(ir::Stmt::Assign {
                name: dp.to_string(),
                value: ir::Expr::Var(sp.to_string()),
            });
        }
        out
    }

    /// **union 返回调用 + 立即复制**（task-174）：`let x: U = f(args)` / `state.u = f(args)`。
    ///
    /// 先发射 `Stmt::Call`（实参进被调方静态形参槽 + `LCALL`），再把被调方的静态返回槽
    /// `<fn>$ret` / `<fn>$ret__pl` **整块复制**到调用方目标槽。正确性：本后端禁止递归/重入
    ///（[`Lowerer::check_call_graph`] 的环检测 + Timer0 中断与主循环共用函数检查）且 union
    /// 返回值只允许立即消费位置 ⇒ 任一时刻最多一个尚未复制的返回值。真板未验证 ✗。
    fn union_call_into(
        &mut self,
        cname: &str,
        args: &[Expr],
        dst_tag: &str,
        dst_pl: Option<(&str, Type)>,
    ) -> Option<Vec<ir::Stmt>> {
        let ret_pl = {
            let Some(f) = self.program.fns.iter().find(|f| f.name == cname) else {
                self.diags.push(unsupported(format!(
                    "调用未定义的函数 `{cname}(…)`（8051 只做同程序内的用户函数）"
                )));
                return None;
            };
            let Ty::Union(idx) = f.ret else {
                self.diags.push(unsupported(format!(
                    "`{cname}(…)` 的返回类型不是 union，却用在 union 返回值位置（下译期不变量）"
                )));
                return None;
            };
            if self.union_has_payload(idx) {
                let plty = self.union_payload_ty(idx)?;
                Some((format!("{cname}$ret__pl"), plty))
            } else {
                None
            }
        };
        let args_ir = self.lower_call(cname, args)?;
        let mut out = vec![ir::Stmt::Call {
            name: cname.to_string(),
            args: args_ir,
        }];
        out.push(ir::Stmt::Assign {
            name: dst_tag.to_string(),
            value: ir::Expr::Var(format!("{cname}$ret")),
        });

        if let (Some((dp, _)), Some((sp, _))) = (dst_pl, ret_pl.as_ref()) {
            out.push(ir::Stmt::Assign {
                name: dp.to_string(),
                value: ir::Expr::Var(sp.clone()),
            });
        }
        Some(out)
    }

    /// 一条 `match` 分支的预处理：带载荷分支先把 payload 拷进绑定变量。
    fn union_arm_payload_copy(
        &mut self,
        arm: &zl_mir::ir::Arm,
        pl: Option<(&str, Type)>,
    ) -> Option<Vec<ir::Stmt>> {
        let Some((bname, bty)) = &arm.binding else {
            return Some(Vec::new());
        };
        let Some((pl, plty)) = pl else {
            self.diags.push(unsupported(format!(
                "union 分支绑定 `{bname}`：这个 union 没有任何带载荷变体，绑定无数据可取（下译期不变量）"
            )));
            return None;
        };
        let Some(bt) = ty_of(*bty) else {
            self.diags.push(unsupported(format!(
                "union 分支绑定 `{bname}` 的类型 `{}`（8051 只做 u8/u16/u32）",
                ty_name(*bty)
            )));
            return None;
        };
        // 分支绑定名在 8051 的平坦静态槽里必须唯一（不同分支可复用同名、类型还不同）。
        let base = self.local_name(bname);
        let ir_name = format!("{base}__b{}", self.aux_seq);
        self.aux_seq += 1;
        self.bind_alias.insert(bname.clone(), ir_name.clone());
        self.declare(&ir_name, bt);
        let value = if bt == plty {
            ir::Expr::Var(pl.to_string())
        } else {
            ir::Expr::Cast(Box::new(ir::Expr::Var(pl.to_string())), bt)
        };
        Some(vec![ir::Stmt::Assign {
            name: ir_name,
            value,
        }])
    }

    /// union `match` 的 If 链（带载荷绑定；`result = Some((名字, 类型))` 用于**值位置**）。
    ///
    /// 值位置：每个分支体必须是**单个表达式**（MIR 形状 `Stmt::Return(Some(e))`/`Stmt::Expr(e)`，
    /// 与 UART 的 `match` 值位置同口径），先写进 `result` 槽。
    fn union_match_chain(
        &mut self,
        tag: &str,
        pl: Option<(&str, Type)>,
        arms: &[zl_mir::ir::Arm],
        result: Option<(&str, Type)>,
    ) -> Option<Vec<ir::Stmt>> {
        let mut out = Vec::new();
        for arm in arms.iter().rev() {
            let mut body = self.union_arm_payload_copy(arm, pl)?;
            // 分支体在下面 `self.stmts`/`cast_to` 里求值（别名在作用域内）；出分支后解除。
            let alias_key = arm.binding.as_ref().map(|(n, _)| n.clone());
            match result {
                Some((rname, rty)) => {
                    let Some(e) = arm_value_expr(arm) else {
                        self.diags.push(unsupported(
                            "union `match` 的值位置：每个分支体只接受单个表达式（例如 `Lux(v) => v`）",
                        ));
                        return None;
                    };
                    let v = self.cast_to(&e, rty)?;
                    body.push(ir::Stmt::Assign {
                        name: rname.to_string(),
                        value: v,
                    });
                }
                None => body.extend(self.stmts(&arm.body)),
            }
            if let Some(k) = alias_key {
                self.bind_alias.remove(&k);
            }
            out = vec![ir::Stmt::If {
                cond: ir::Cond {
                    left: ir::Expr::Var(tag.to_string()),
                    op: ir::Cmp::Eq,
                    right: ir::Expr::U8(arm.variant as u8),
                },
                then: body,
                otherwise: out,
            }];
        }
        Some(out)
    }

    /// 值位置的 union `match`（`let x = match u { … }` / `state.x = match u { … }`）。
    ///
    /// 结果类型必须是标量（u8/u16/u32）；结果为 union 的值位置未做 ⇒ 点名。
    fn union_value_match_stmts(
        &mut self,
        result: &str,
        result_ty: Ty,
        scrutinee: &Expr,
        arms: &[zl_mir::ir::Arm],
    ) -> Option<Vec<ir::Stmt>> {
        let (tag, pl) = self.union_scrutinee_slots(scrutinee)?;
        let Some(rty) = ty_of(result_ty) else {
            self.diags.push(unsupported(format!(
                "union `match` 值位置的结果类型 `{}`（8051 只做标量结果；结果也是 union 的值位置未做）",
                ty_name(result_ty)
            )));
            return Some(Vec::new());
        };
        self.union_match_chain(
            &tag,
            pl.as_ref().map(|(p, t)| (p.as_str(), *t)),
            arms,
            Some((result, rty)),
        )
    }

    /// union 带载荷变体 + `match` 值位置的语句钩子（task-113）。
    fn union_payload_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        // **union 返回值立即消费**（task-174）：`let x: U = f()` / `state.u = f()`。
        // 只允许这两个位置；其它位置在 `expr()`/`return f()` 处 E8002 点名。
        if let Stmt::Let {
            name,
            ty: Ty::Union(idx),
            value: Expr::Call(cname, args, _),
        } = s
        {
            // 只处理**返回 union** 的调用；标量返回调用交回通用路径。
            if !self
                .program
                .fns
                .iter()
                .find(|f| f.name == *cname)
                .is_some_and(|f| matches!(f.ret, Ty::Union(_)))
            {
                return None;
            }
            let (dst_tag, dst_pl) =
                self.union_target_slots(&AssignTarget::Local(name.clone()), *idx)?;
            return self.union_call_into(
                cname,
                args,
                &dst_tag,
                dst_pl.as_ref().map(|(p, t)| (p.as_str(), *t)),
            );
        }
        if let Stmt::Assign {
            target,
            value: Expr::Call(cname, args, _),
        } = s
        {
            // 只处理**返回 union** 的调用；标量返回调用交回通用路径。
            let idx = match self
                .program
                .fns
                .iter()
                .find(|f| f.name == *cname)
                .map(|f| f.ret)
            {
                Some(Ty::Union(i)) => i,
                _ => return None,
            };
            let (dst_tag, dst_pl) = self.union_target_slots(target, idx)?;
            return self.union_call_into(
                cname,
                args,
                &dst_tag,
                dst_pl.as_ref().map(|(p, t)| (p.as_str(), *t)),
            );
        }
        match s {
            // `let x = Lux(300)`（x 的类型是 union）
            Stmt::Let {
                name,
                ty: Ty::Union(_),
                value: e @ Expr::Variant { .. },
            } => {
                let target = self.local_name(name);
                self.union_ctor_stmts(&target, e)
            }
            // `x = Lux(300)`（x 是 union 局部变量 / `state` 字段）
            Stmt::Assign {
                target,
                value: e @ Expr::Variant { .. },
            } => {
                let target = match target {
                    AssignTarget::Local(n) => self.local_name(n),
                    AssignTarget::StateField(n) => format!("state_{n}"),
                    _ => {
                        self.diags.push(unsupported(
                            "8051 的带载荷 union 构造只做局部变量 / `state` 字段目标",
                        ));
                        return Some(Vec::new());
                    }
                };
                self.union_ctor_stmts(&target, e)
            }
            // `let x = match u { … }`（结果是标量）
            Stmt::Let {
                name,
                ty,
                value: Expr::Match {
                    scrutinee, arms, ..
                },
            } => {
                // 判别式必须是 union 局部变量（不是就交回给通用路径点名）。
                let _ = self.union_scrutinee_slots(scrutinee)?;
                let Some(t) = ty_of(*ty) else {
                    self.diags.push(unsupported(format!(
                        "union `match` 值位置的局部变量 `{name}` 的类型 `{}`",
                        ty_name(*ty)
                    )));
                    return Some(Vec::new());
                };
                let ir_name = self.local_name(name);
                self.declare(&ir_name, t);
                self.union_value_match_stmts(&ir_name, *ty, scrutinee, arms)
            }
            // `state.x = match u { … }` / `x = match u { … }`（结果是标量）
            Stmt::Assign {
                target,
                value:
                    Expr::Match {
                        scrutinee,
                        arms,
                        ty: mty,
                    },
            } => {
                // 判别式必须是 union 局部变量（不是就交回给通用路径点名）。
                let _ = self.union_scrutinee_slots(scrutinee)?;
                let Some(dst) = self.assign_target_name(target) else {
                    self.diags.push(unsupported(
                        "union `match` 值位置的赋值目标（只做局部变量/`state` 标量字段）",
                    ));
                    return Some(Vec::new());
                };
                self.union_value_match_stmts(&dst, *mty, scrutinee, arms)
            }
            // **L1 复制**：`let b = a`（a 是 union 局部 / `state` 字段）
            Stmt::Let {
                name,
                ty: Ty::Union(idx),
                value: e,
            } if matches!(
                e,
                Expr::Local(_, zl_mir::ir::Ty::Union(_))
                    | Expr::StateField(_, zl_mir::ir::Ty::Union(_))
            ) =>
            {
                let (src_tag, src_pl) = self.union_expr_slots(e)?;
                let (dst_tag, dst_pl) =
                    self.union_target_slots(&AssignTarget::Local(name.clone()), *idx)?;
                Some(self.union_copy_stmts(
                    &dst_tag,
                    dst_pl.as_ref().map(|(p, t)| (p.as_str(), *t)),
                    &src_tag,
                    src_pl.as_ref().map(|(p, t)| (p.as_str(), *t)),
                ))
            }
            // **L1 复制**：`a = b` / `state.u = b` / `a = state.u`
            Stmt::Assign { target, value: e }
                if matches!(
                    e,
                    Expr::Local(_, zl_mir::ir::Ty::Union(_))
                        | Expr::StateField(_, zl_mir::ir::Ty::Union(_))
                ) =>
            {
                let idx = match e {
                    Expr::Local(_, zl_mir::ir::Ty::Union(i))
                    | Expr::StateField(_, zl_mir::ir::Ty::Union(i)) => *i,
                    _ => return None,
                };
                let (src_tag, src_pl) = self.union_expr_slots(e)?;
                let (dst_tag, dst_pl) = self.union_target_slots(target, idx)?;
                Some(self.union_copy_stmts(
                    &dst_tag,
                    dst_pl.as_ref().map(|(p, t)| (p.as_str(), *t)),
                    &src_tag,
                    src_pl.as_ref().map(|(p, t)| (p.as_str(), *t)),
                ))
            }
            // `match u { Lux(v) => {…} NoData => {…} }`（语句位置，带载荷绑定）
            Stmt::Match {
                scrutinee, arms, ..
            } => {
                let (tag, pl) = self.union_scrutinee_slots(scrutinee)?;
                self.union_match_chain(&tag, pl.as_ref().map(|(p, t)| (p.as_str(), *t)), arms, None)
            }
            _ => None,
        }
    }

    /// 赋值目标的 IR 名字（局部变量 / `state` 字段）；结果的 MIR 类型由调用方从 `Expr::Match.ty` 拿。
    fn assign_target_name(&mut self, target: &AssignTarget) -> Option<String> {
        match target {
            AssignTarget::Local(n) => Some(self.local_name(n)),
            AssignTarget::StateField(n) => Some(format!("state_{n}")),
            _ => None,
        }
    }

    /// 把 union tag 的 `match` 降成 `If` 链（tag 比较；只做**无载荷变体**）。
    ///
    /// * `scrutinee` 是 I²C 调用 ⇒ 先发事务语句，tag 落隐藏变量；
    /// * `scrutinee` 是 union 局部变量/`state` 字段 ⇒ 直接比它的 u8 tag。
    fn union_match_stmts(
        &mut self,
        scrutinee: &Expr,
        arms: &[zl_mir::ir::Arm],
    ) -> Option<Vec<ir::Stmt>> {
        // 判别式：**I²C 调用**（返回无载荷四变体联合；task-105）。union 局部变量的 match
        // （含带载荷变体）由 `union_payload_stmt`/`union_match_chain` 处理（task-113）。
        let (mut out, tag) = match scrutinee {
            Expr::Periph { .. } => {
                let (stmts, tag) = self.i2c_transaction(scrutinee)?;
                (stmts, tag)
            }
            other => {
                self.diags.push(unsupported(format!(
                    "8051 的 I²C union `match` 判别式只认 I²C 调用；这里是 `{}`",
                    other.name_hint()
                )));
                return Some(Vec::new());
            }
        };
        if tag.is_empty() {
            return Some(out); // 事务本身已点名
        }
        // 逐个分支：tag == variant ⇒ 分支体；否则看下一分支。
        for arm in arms.iter().rev() {
            if arm.binding.is_some() {
                self.diags.push(unsupported(
                    "8051 的 union 最小子集只做**无载荷变体**；带载荷分支（如 `Lux(u16)`）未做",
                ));
                return Some(Vec::new());
            }
            let body = self.stmts(&arm.body);
            out = vec![ir::Stmt::If {
                cond: ir::Cond {
                    left: ir::Expr::Var(tag.clone()),
                    op: ir::Cmp::Eq,
                    right: ir::Expr::U8(arm.variant as u8),
                },
                then: body,
                otherwise: out,
            }];
        }
        Some(out)
    }

    /// 句柄是不是 I²C 外设（`I2c.*`）。**其它外设的同名方法不能进 I²C 分支**
    /// （`console.read()`/`console.write(…)` 先经过本钩子，误判会把 UART 也当 I²C 报 E8002）。
    fn is_i2c_handle(&self, handle: &str) -> bool {
        self.i2c_kind(handle).is_some_and(|k| k.starts_with("I2c"))
    }

    /// 值/语句位置的 I²C union 方法（task-105）。
    fn i2c_union_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        match s {
            // 语句位置：`bus.write(addr, data)`（结果丢弃）
            Stmt::Expr(e @ Expr::Periph { handle, .. }) => {
                if !self.is_i2c_handle(handle) {
                    return None;
                }
                let (stmts, tag) = self.i2c_transaction(e)?;
                let _ = tag;
                Some(stmts)
            }
            // `let r = bus.write(…)`：本地 union 的 tag 表示就是 u8（无需载荷）。
            Stmt::Let {
                name,
                value: e @ Expr::Periph { handle, .. },
                ..
            } => {
                if !self.is_i2c_handle(handle) {
                    return None;
                }
                let (stmts, tag) = self.i2c_transaction(e)?;
                if tag.is_empty() {
                    return Some(stmts);
                }
                let ir_name = self.local_name(name);
                self.declare(&ir_name, Type::U8);
                let mut out = stmts;
                out.push(ir::Stmt::Assign {
                    name: ir_name,
                    value: ir::Expr::Var(tag),
                });
                Some(out)
            }
            // `match <I²C 调用或 union 变量> { Ok => … Nack => … }`（语句位置）
            Stmt::Match {
                scrutinee, arms, ..
            } => {
                let is_i2c = matches!(
                    scrutinee,
                    Expr::Periph { handle, method, .. }
                        if matches!(method.as_str(), "write" | "read" | "write_read")
                            && self.is_i2c_handle(handle)
                );
                if !is_i2c {
                    // union 变量的 `match`（无载荷/带载荷）由 task-113 的
                    // `union_payload_stmt` 统一处理（tag 槽 + payload 槽）。
                    return None;
                }
                self.union_match_stmts(scrutinee, arms)
            }
            _ => None,
        }
    }

    // ── SPI 主机（task-109：STC8H 硬件 SPI）────────────────────────────

    /// SCLK 脚 → (SPI_S, MOSI, MISO)（STC8H 手册 §20.1 印刷 **p.713** 的脚切换表：
    /// 00 ⇒ SCLK=P1.5/MOSI=P1.3/MISO=P1.4、01 ⇒ P2.5/P2.3/P2.4、10 ⇒ P4.3/P4.0/P4.1、
    /// 11 ⇒ P3.2/P3.4/P3.3；SS 脚在主机模式下由 `SSIG=1` 忽略，不占用）。
    fn spi_sclk_map(port: u8, bit: u8) -> Option<SpiPinMap> {
        match (port, bit) {
            (1, 5) => Some((0, (1, 3), (1, 4))),
            (2, 5) => Some((1, (2, 3), (2, 4))),
            (4, 3) => Some((2, (4, 0), (4, 1))),
            (3, 2) => Some((3, (3, 4), (3, 3))),
            _ => None,
        }
    }

    /// SPI 外设 → (SPI_S, SPCTL 立即数, MOSI 脚, MISO 脚, SCLK 脚)。
    ///
    /// `SPCTL = SSIG(1)|SPEN(1)|DORD(0)|MSTR(1)|CPOL|CPHA|SPR[1:0]`（§20.2.2 印刷 p.714）：
    /// 主机模式固定 `SSIG=1`（忽略 SS）、`MSTR=1`、MSB 先发（`DORD=0`）；
    /// `SPR` 由 `hz` 按 SCLK = SYSclk/{4,8,16,32} 选**不超过 hz 的最快档**（同页速度表）。
    /// **快速 SPI 的 `SPR=11 ⇒ SYSclk/2` 是 STC8H8K64U B/C/D 版本特性**（§20 印刷 p.713 的表头），
    /// 芯片包没有声明版本 ⇒ 不猜：`hz` 低于 SYSclk/16 时 E8002 点名。
    fn spi_setup(&mut self, handle: &str, fake: Option<&str>) -> Option<SpiSetup> {
        if let Some(f) = fake {
            self.diags.push(unsupported(format!(
                "SPI 的测试替身 `{f}` 在真机后端不可用（8051 下译不发射宿主替身；请在 test 块里用 `bind` + `zl test` 跑替身）"
            )));
            return None;
        }
        let Some(p) = self.i2c_periph(handle).cloned() else {
            self.diags.push(unsupported(format!(
                "SPI 句柄 `{handle}` 找不到 periph 声明（内部不一致）"
            )));
            return None;
        };
        if !p.kind.starts_with("Spi") {
            return None;
        }
        if !p.kind.starts_with("Spi.Master") {
            self.diags.push(unsupported(format!(
                "8051 本批只做 `Spi.Master`（硬件 SPI 主机）；`{}`（从机等）未做",
                p.kind
            )));
            return None;
        }
        let Some((port, bit)) = p.pin else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有绑定 SCLK 脚：8051 的硬件 SPI 需要 `on chip.p1_5` 一类的脚绑定\
                 （MOSI/MISO/SS 由 §20.1 的 SPI_S 表配对，手册印刷 p.713）"
            )));
            return None;
        };
        let Some((spi_s, mosi, miso)) = Self::spi_sclk_map(port, bit) else {
            self.diags.push(unsupported(format!(
                "SCLK 脚 P{port}.{bit} 不在 STC8H 的 SPI 脚表里（§20.1 印刷 p.713：\
                 P1.5/P2.5/P4.3/P3.2 四选一）；换脚或改芯片包"
            )));
            return None;
        };
        let Some(mode) = p.spi_mode else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有写 `mode = 0..3`：CPOL/CPHA 未定，8051 不猜时钟极性与相位"
            )));
            return None;
        };
        if mode > 3 {
            self.diags.push(unsupported(format!(
                "`{handle}` 的 `mode = {mode}`：SPI 模式只有 0..3（CPOL/CPHA）"
            )));
            return None;
        }
        let Some(hz) = p.hz else {
            self.diags.push(unsupported(format!(
                "`{handle}` 没有写 `hz`：SCLK 频率决定 SPCTL.SPR[1:0]，8051 不猜"
            )));
            return None;
        };
        let clock = self.target.clock_hz;
        if clock == 0 {
            self.diags.push(unsupported(
                "SPI 需要板级时钟（`[clock] sysclk_hz`）：SCLK = SYSclk / {{4,8,16,32}}",
            ));
            return None;
        }
        // 选不超过 hz 的最快档：div = 4<<spr（spr=0..=2；11 是快速 SPI 的 /2，版本未声明不猜）。
        let mut chosen = None;
        for spr in 0u8..=2 {
            let div = 4u32 << spr;
            if clock / div <= hz {
                chosen = Some(spr);
                break;
            }
        }
        let Some(spr) = chosen else {
            self.diags.push(unsupported(format!(
                "SPI 速度 {hz} Hz 低于 SYSclk/32 = {}：STC8H 普通档只到 /32；\
                 `SPR=11 ⇒ SYSclk/2` 是快速 SPI（STC8H8K64U B/C/D 版本，§20 印刷 p.713 表头），\
                 芯片包未声明版本 ⇒ 不猜",
                clock / 32
            )));
            return None;
        };
        let cpol = (mode >> 1) as u8 & 1;
        let cpha = (mode as u8) & 1;
        let spctl = 0x80 | 0x40 | 0x10 | (cpol << 3) | (cpha << 2) | spr;
        Some((spi_s, spctl, mosi, miso, (port, bit)))
    }

    /// SPI 的 `write`/`transfer` 实参 → IR `Stmt`（只做语句位置；方法返回 `()`）。
    fn spi_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        let Stmt::Expr(Expr::Periph {
            handle,
            method,
            args,
            fake,
            ..
        }) = s
        else {
            return None;
        };
        let kind = self.i2c_kind(handle)?;
        if !kind.starts_with("Spi") {
            return None;
        }
        let Some((spi_s, spctl, mosi, miso, sclk)) = self.spi_setup(handle, fake.as_deref()) else {
            return Some(Vec::new());
        };
        match method.as_str() {
            "write" => {
                let Some(tx) = args.first().and_then(|a| self.i2c_buf_arg(a)) else {
                    return Some(Vec::new());
                };
                Some(vec![ir::Stmt::SpiWrite {
                    spi_s,
                    spctl,
                    mosi,
                    miso,
                    sclk,
                    tx,
                }])
            }
            "transfer" => {
                let Some(tx) = args.first().and_then(|a| self.i2c_buf_arg(a)) else {
                    return Some(Vec::new());
                };
                let Some(rx) = args.get(1).and_then(|a| self.i2c_buf_arg(a)) else {
                    return Some(Vec::new());
                };
                // `spec/stdlib.json`：长度取两个缓冲里**较短**的那个。
                let len = tx.1.min(rx.1);
                Some(vec![ir::Stmt::SpiTransfer {
                    spi_s,
                    spctl,
                    mosi,
                    miso,
                    sclk,
                    tx,
                    rx,
                    len,
                }])
            }
            other => {
                self.diags.push(unsupported(format!(
                    "8051 本批的 SPI 只做 `Spi.Master.write(in u8[])` 与 `Spi.Master.transfer(in u8[], inout u8[])`；\
                     `{handle}.{other}(…)` 未做 ✗。从机模式/DMA/片选自动管理/多主机/非 8 位帧未做\
                     （手册 §20 印刷 p.713/716-717 只取证了主机 8 位帧）"
                )));
                Some(Vec::new())
            }
        }
    }

    /// I²C 的**其余形状**逐条点名（L2/L3/L4 未做项 + `if bus.probe(…)` 的位置限制）。
    fn i2c_named_unsupported_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        // 取出"被调用的 periph 表达式"（Let/Assign 的值、语句、match 判别式）。
        let periph = match s {
            Stmt::Let {
                value: Expr::Periph { .. },
                ..
            } => match s {
                Stmt::Let { value, .. } => Some(value),
                _ => None,
            },
            Stmt::Assign {
                value: Expr::Periph { .. },
                ..
            } => match s {
                Stmt::Assign { value, .. } => Some(value),
                _ => None,
            },
            Stmt::Expr(e @ Expr::Periph { .. }) => Some(e),
            Stmt::Match {
                scrutinee: e @ Expr::Periph { .. },
                ..
            } => Some(e),
            _ => None,
        }?;
        let Expr::Periph {
            handle,
            method,
            fake,
            ..
        } = periph
        else {
            return None;
        };
        let kind = self.i2c_kind(handle)?;
        if !kind.starts_with("I2c") {
            return None;
        }
        // probe 且位置正确 ⇒ 不是本分支的事
        if method == "probe" {
            self.diags.push(unsupported(format!(
                "`{handle}.probe(…)` 的位置：8051 只做 `let ok = bus.probe(addr)` / \
                 `state.ok = bus.probe(addr)` / 语句位置；`if bus.probe(…)`/子表达式里要先 `let`"
            )));
            return Some(Vec::new());
        }
        let _ = fake;
        if matches!(method.as_str(), "write" | "read" | "write_read") {
            self.diags.push(unsupported(format!(
                "`{handle}.{method}(…)` 的**位置**：8051 的 union 最小子集只做「语句位置」\
                 `{handle}.{method}(…)`、「`let r = {handle}.{method}(…)` 后再 `match r`」、\
                 「直接 `match {handle}.{method}(…) {{…}}`」三种；`if {handle}.{method}(…)`、\
                 赋给 `state` 字段、子表达式位置未做（tag 比较要是一条语句，不能塞进表达式）"
            )));
            return Some(Vec::new());
        }
        self.diags.push(unsupported(format!(
            "8051 本批的 I²C 只做 `probe`（bool）与 `write`/`read`/`write_read`（union tag 最小子集）；\
             `{handle}.{method}(…)` 未做 ✗。另外 STC8H 手册 §21 印刷 p.735 明确「发送 START 后\
             不进行仲裁」「SCL 停在低电平时不做超时检测」⇒ `ArbitrationLost`/`Timeout` 两个变体\
             永不返回（不是假实现，是硬件报不出）；多主机/从机模式、10 位地址、SMBus 同样未做"
        )));
        Some(Vec::new())
    }

    fn uart_read_value_stmt(&mut self, s: &Stmt) -> Option<Vec<ir::Stmt>> {
        match s {
            Stmt::Assign {
                target,
                value:
                    Expr::Match {
                        scrutinee,
                        arms,
                        ty,
                    },
            } => {
                let name = match target {
                    AssignTarget::Local(n) => self.local_name(n),
                    AssignTarget::StateField(n) => format!("state_{n}"),
                    _ => return None,
                };
                match self.uart_read_scrutinee(scrutinee) {
                    None => None,
                    Some(false) => Some(Vec::new()),
                    Some(true) => {
                        let (mut out, value) = self.uart_read_value(arms, *ty)?;
                        out.push(ir::Stmt::Assign { name, value });
                        Some(out)
                    }
                }
            }
            Stmt::Let {
                name,
                ty,
                value: Expr::Match {
                    scrutinee, arms, ..
                },
            } => {
                // `Let` 的类型先登记（`declare` 与 `stmt_one` 的 `Let` 同一条路径）。
                let Some(t) = ty_of(*ty) else {
                    self.diags.push(unsupported(format!(
                        "局部变量 `{name}` 的类型 `{}`（8051 只做 u8/u16/u32）",
                        ty_name(*ty)
                    )));
                    return Some(Vec::new());
                };
                match self.uart_read_scrutinee(scrutinee) {
                    None => None,
                    Some(false) => Some(Vec::new()),
                    Some(true) => {
                        let (mut out, value) = self.uart_read_value(arms, *ty)?;
                        // 先声明再赋值：`Let` 的初值给同类型的 0，随后 `If` 两个分支各写一次。
                        let ir_name = self.local_name(name);
                        self.declare(&ir_name, t);
                        out.insert(
                            0,
                            ir::Stmt::Let {
                                name: ir_name.clone(),
                                ty: t,
                                init: zero_of(t),
                            },
                        );
                        out.push(ir::Stmt::Assign {
                            name: ir_name,
                            value,
                        });
                        Some(out)
                    }
                }
            }
            _ => None,
        }
    }

    /// `for i in lo..hi { body }` 下沉（IR 里没有 `for`，用"两头同宽"的变量 ＋ `While` 表达）：
    ///
    /// ```text
    /// let i: T = lo          ; T = u8 或 u16（上下界**同宽**，混宽点名）
    /// let __zl_for_hi_N: T = hi   ; 上界只求值一次（ZL 语义：hi 在进入循环前求值）
    /// while i < __zl_for_hi_N { body; i = i + 1 }
    /// ```
    ///
    /// 边界：周期变量与界**必须同宽**（u8/u16/u32 各自；混宽点名）。周期变量 `u32` 时条件
    /// `i < hi` 走 4 字节无符号借位链（L1.5），增量是 `i = i + 1u32`。`break`/`continue` 已支持
    /// （`continue` 仍执行增量，见 [`ir::Stmt::ContinueTarget`]）；退化为 0 次的情形
    /// （`lo >= hi`）由 `While` 判据自然处理，不需要额外判断。
    fn for_range(&mut self, name: &str, lo: &Expr, hi: &Expr, body: &[Stmt]) -> Vec<ir::Stmt> {
        let (lt, ht) = (lo.ty(), hi.ty());
        let t = match (lt, ht) {
            (Ty::U8, Ty::U8) => Type::U8,
            (Ty::U16, Ty::U16) => Type::U16,
            // u32 界：条件 `i < hi` 走 4 字节无符号借位链（L1.5 起支持顺序比较）。
            (Ty::U32, Ty::U32) => Type::U32,
            (a, b) => {
                self.diags.push(unsupported(format!(
                    "`for` 循环 `{name}` 的上下界类型不同（{a:?} / {b:?}）：8051 要求同宽 \
                     （u8/u16/u32 三种都必须两边一致）"
                )));
                return Vec::new();
            }
        };
        let ir_var = self.local_name(name);
        self.declare(&ir_var, t);
        let hid = format!("__zl_for_hi_{}", self.for_seq);
        self.for_seq += 1;
        self.declare(&hid, t);
        let Some(init) = self.expr(lo) else {
            return Vec::new();
        };
        let Some(limit) = self.expr(hi) else {
            return Vec::new();
        };
        let one = match t {
            Type::U8 => ir::Expr::U8(1),
            Type::U16 => ir::Expr::U16(1),
            Type::U32 => ir::Expr::U32(1),
        };
        self.loop_depth += 1;
        let mut body_ir = self.stmts(body);
        self.loop_depth -= 1;
        // **`continue` 落点**：8051 的 IR 把 `for` 下沉成 `while` ＋"体末尾 `i = i + 1`"。
        // ZL 语义是「`for` + `continue` 会正常执行递增步」（`docs/14-gaps-decisions.md:243`
        // 决策 4 表；ARM 后端同样把 `continue` 目标放在递增步，见 `zl-arm` 的
        // `ForRange` 的 `top/cont/end` 三标签）。所以这里在增量语句**之前**插一个
        // `ContinueTarget`，`emit` 会把本循环的 `continue` 标签落在它上面 ——
        // 若像普通 `while` 那样回条件处，就会跳过递增步（死循环）。
        body_ir.push(ir::Stmt::ContinueTarget);
        body_ir.push(ir::Stmt::Assign {
            name: ir_var.clone(),
            value: ir::Expr::Add(Box::new(ir::Expr::Var(ir_var.clone())), Box::new(one)),
        });
        vec![
            ir::Stmt::Let {
                name: ir_var.clone(),
                ty: t,
                init,
            },
            ir::Stmt::Let {
                name: hid.clone(),
                ty: t,
                init: limit,
            },
            ir::Stmt::While {
                cond: ir::Cond {
                    left: ir::Expr::Var(ir_var),
                    op: ir::Cmp::Lt,
                    right: ir::Expr::Var(hid),
                },
                body: body_ir,
            },
        ]
    }

    fn stmt_one(&mut self, s: &Stmt) -> Option<ir::Stmt> {
        match s {
            Stmt::Let { name, ty, value } => {
                let Some(t) = ty_of(*ty) else {
                    self.diags.push(unsupported(format!(
                        "局部变量 `{name}` 的类型 `{}`（8051 只做 u8/u16/u32）",
                        ty_name(*ty)
                    )));
                    return None;
                };
                let ir_name = self.local_name(name);
                self.declare(&ir_name, t);
                // `let x = f(…)`：调用结果直接落 x 的静态槽（不需要中间变量）。
                if let Expr::Call(fname, args, _) = value {
                    let args = self.lower_call(fname, args)?;
                    return Some(ir::Stmt::CallAssign {
                        name: fname.clone(),
                        dst: ir_name,
                        args,
                    });
                }
                let init = self.expr(value)?;
                Some(ir::Stmt::Let {
                    name: ir_name,
                    ty: t,
                    init,
                })
            }
            Stmt::Assign { target, value } => {
                // **数组元素写**（L1）：`state.buf[i] = v` / `buf[i] = v`。
                // MIR 形状：`Target::Index { name, is_state, index, len, elem }`
                // （元素类型、长度在 MIR 里已带 ⇒ 先核对，再降到 `ir::Stmt::IndexAssign`）。
                if let AssignTarget::Index {
                    name,
                    is_state,
                    index,
                    len,
                    elem,
                } = target
                {
                    let Some(elem_ty) = ty_of(*elem) else {
                        self.diags.push(unsupported(format!(
                            "数组 `{name}` 的元素类型 `{}`（8051 的元素只做 u8/u16/u32；\
                             `bool` 按 u8；`i32`/`u64`/记录/浮点等点名未做）",
                            ty_name(*elem)
                        )));
                        return None;
                    };
                    let full = if *is_state {
                        format!("state_{name}")
                    } else {
                        self.local_name(name)
                    };
                    let index = self.index_expr(index, u16::try_from(*len).ok()?, &full)?;
                    let value = self.expr(value)?;
                    if self.type_of_ir(&value) != Some(elem_ty) {
                        self.diags.push(unsupported(format!(
                            "数组 `{full}` 的赋值值类型是 {:?}，元素是 {elem_ty:?}（先显式 `as`）",
                            self.type_of_ir(&value)
                        )));
                        return None;
                    }
                    return Some(ir::Stmt::IndexAssign {
                        name: full,
                        index,
                        value,
                    });
                }
                let name = match target {
                    AssignTarget::Local(n) => self.local_name(n),
                    AssignTarget::StateField(n) => format!("state_{n}"),
                    other => {
                        self.diags
                            .push(unsupported(format!("赋值目标 `{}`", target_kind(other))));
                        return None;
                    }
                };
                // `state.x = f(…)` / `x = f(…)`：调用结果直接落目标槽。
                if let Expr::Call(fname, args, _) = value {
                    let args = self.lower_call(fname, args)?;
                    return Some(ir::Stmt::CallAssign {
                        name: fname.clone(),
                        dst: name,
                        args,
                    });
                }
                let v = self.expr(value)?;
                Some(ir::Stmt::Assign { name, value: v })
            }
            Stmt::If { cond, then, els } => {
                let c = self.cond(cond)?;
                Some(ir::Stmt::If {
                    cond: c,
                    then: self.stmts(then),
                    otherwise: self.stmts(els),
                })
            }
            Stmt::While { cond, body } => {
                let c = self.cond(cond)?;
                self.loop_depth += 1;
                let body = self.stmts(body);
                self.loop_depth -= 1;
                Some(ir::Stmt::While { cond: c, body })
            }
            Stmt::Loop { body } => {
                self.loop_depth += 1;
                let body = self.stmts(body);
                self.loop_depth -= 1;
                Some(ir::Stmt::LoopForever { body })
            }
            // `break` / `continue`：只能出现在循环体内（HIR 已查，这里双保险）。
            Stmt::Break => {
                if self.loop_depth == 0 {
                    self.diags.push(unsupported(
                        "`break` 不在循环里（只能跳出最近一层 while/for/loop）",
                    ));
                    return None;
                }
                Some(ir::Stmt::Break)
            }
            Stmt::Continue => {
                if self.loop_depth == 0 {
                    self.diags.push(unsupported(
                        "`continue` 不在循环里（只能进入最近一层 while/for/loop 的下一轮）",
                    ));
                    return None;
                }
                Some(ir::Stmt::Continue)
            }
            // 函数返回：值先落到该函数的静态返回槽（`return f(…)` 已在 `stmt()` 里拆成
            // "调用到隐藏槽 + 返回该槽"两条语句）。
            Stmt::Return(value) => {
                if self.cur_fn.is_none() {
                    self.diags.push(unsupported(
                        "`Return` 出现在 `main`/ISR 里（8051 的入口没有调用者，不返回）",
                    ));
                    return None;
                }
                match value {
                    None => Some(ir::Stmt::Return(None)),
                    Some(v) => Some(ir::Stmt::Return(Some(self.expr(v)?))),
                }
            }
            Stmt::Expr(Expr::Periph {
                handle,
                fake,
                method,
                args,
                ..
            }) => self.periph_stmt(handle, fake.as_deref(), method, args),
            other => {
                self.diags
                    .push(unsupported(format!("语句 `{}`", stmt_kind(other))));
                None
            }
        }
    }

    /// `Gpio.Input` 句柄 → `(端口索引, 位号)`；不是输入类/没绑脚就点名。
    fn gpio_input_pin(&mut self, handle: &str) -> Option<(u8, u8)> {
        let Some(p) = self.program.periphs.iter().find(|p| p.name == handle) else {
            self.diags
                .push(unsupported(format!("未声明的外设 `{handle}`")));
            return None;
        };
        if !matches!(
            p.kind.as_str(),
            "Gpio.Input" | "Gpio.InputPullUp" | "Gpio.InputPullDown" | "Gpio.OpenDrain"
        ) {
            self.diags.push(unsupported(format!(
                "句柄 `{handle}` 的种类 `{}`：读引脚只认 `Gpio.Input`/`Gpio.InputPullUp`/`Gpio.InputPullDown`/`Gpio.OpenDrain`",
                p.kind
            )));
            return None;
        }
        let Some((port, bit)) = p.pin else {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 没有绑定引脚（`on chip.<pin>` 缺失）"
            )));
            return None;
        };
        Some((port, bit))
    }

    /// 读引脚时要不要取反：`want_high` = 想要"逻辑高"。
    ///
    /// 物理=>逻辑：`逻辑 = 物理 XOR active_low`。反过来：
    /// `is_high` 想要的物理电平 = `!active_low`，`is_low` 想要的物理电平 = `active_low`；
    /// 所以"要不要取反（即想要物理低）" = `active_low == want_high`。
    fn gpio_input_inverts(&mut self, handle: &str, want_high: bool) -> Option<bool> {
        let p = self.program.periphs.iter().find(|p| p.name == handle)?;
        Some(p.active_low == want_high)
    }

    /// 外设语句：GPIO 写/翻转、串口写。
    fn periph_stmt(
        &mut self,
        handle: &str,
        fake: Option<&str>,
        method: &str,
        args: &[Expr],
    ) -> Option<ir::Stmt> {
        if fake.is_some() {
            self.diags
                .push(unsupported("替身（FakeGpio/FakeUart）在真机后端不可用"));
            return None;
        }
        let p = self.program.periphs.iter().find(|p| p.name == handle)?;
        if p.kind.starts_with("Gpio.") {
            let Some((port, bit)) = p.pin else {
                self.diags.push(unsupported(format!(
                    "外设 `{handle}` 没有绑定引脚（`on chip.<pin>` 缺失）"
                )));
                return None;
            };
            // `Periph.pin` 的第一个字段是**端口索引**（`zl_pkg::port_index` 是唯一来源）：
            // STC8H 的 `[pin.pX_Y]` 端口字母写的是数字 `"0".."5"`，映射到 0..5。
            match method {
                "toggle" => Some(ir::Stmt::GpioToggle { port, bit }),
                "high" | "low" | "set" => {
                    let value = if method == "set" {
                        self.expr(args.first()?)?
                    } else {
                        ir::Expr::U8(u8::from(method == "high"))
                    };
                    Some(ir::Stmt::GpioWrite { port, bit, value })
                }
                "is_high" | "is_low" => {
                    self.diags.push(unsupported(format!(
                        "`{handle}.{method}()` 作为语句（读引脚的结果没被用；放进 `if` 或赋值里）"
                    )));
                    None
                }
                other => {
                    self.diags.push(unsupported(format!(
                        "GPIO 方法 `{handle}.{other}()`（本批只做 high/low/set/toggle，以及输入侧 is_high/is_low）"
                    )));
                    None
                }
            }
        } else if p.kind.starts_with("Uart") || p.kind.starts_with("Rs485") {
            let uart = uart_number(p.pin)?;
            if uart == 2 && uart2_pins(p.pin).is_none() {
                self.diags.push(unsupported(format!(
                    "串口 `{handle}` 的引脚 P{:?} 不是 UART2 的脚组（P1.0/P1.1 或 P4.6/P4.7；\
                     手册 §16.1 印刷 p.549-550 的 S2_S 表）",
                    p.pin
                )));
                return None;
            }
            if uart >= 3 && uart34_pins(p.pin).is_none() {
                self.diags.push(unsupported(format!(
                    "串口 `{handle}` 的引脚 P{:?} 不是 UART{uart} 的脚组（UART3: P0.0/P0.1 或 \
                     P5.0/P5.1；UART4: P0.2/P0.3 或 P5.2/P5.3；手册 §3.1.2 印刷 p.95-96）",
                    p.pin
                )));
                return None;
            }
            if uart >= 2 && p.baud.is_none_or(|b| b == 0) {
                self.diags.push(unsupported(format!(
                    "串口 `{handle}` 没有写 `baud`：UART2/3/4 的波特率由 Timer2 重装值给出\
                     （手册 UART2 §16.8.4 p.580-583 / UART3 §16.8.5 p.584-586 / UART4 §16.8.7 p.591-595），本后端不猜"
                )));
                return None;
            }
            if method != "write" {
                let note = match method {
                    "read" => format!(
                        "`{handle}.read()` 只能用在 `match`/赋值里（`match {handle}.read() {{ b => …                          Empty => … }}` 或 `let x = match {handle}.read() {{…}}`）；                         现在这个位置拿它的值没法落地"
                    ),
                    "take_line" => format!(
                        "`{handle}.take_line(inout buf)` 只能用在 `match`/赋值里：\
                         `match {handle}.take_line(inout state.buf) {{ got => … Empty => … }}` \
                         或 `let n = match {handle}.take_line(inout state.buf) {{…}}`"
                    ),
                    "take_frame" => format!(
                        "`{handle}.take_frame(inout buf)`：8051 没做帧接收（C 端真机运行时\
                         `zl_uart_poll_frame` 也明确返回 false）"
                    ),
                    "rx_len" | "rx_dropped" => format!(
                        "`{handle}.{method}()` 只能用在 `let`/赋值右值里（例如\
                         `state.n = {handle}.{method}()`）"
                    ),
                    "tx_dropped" => format!(
                        "`{handle}.tx_dropped()` 未做：8051 本批没有发送队列（只有单字节轮询写）"
                    ),
                    "flush" => format!(
                        "`{handle}.flush(…)` 未做：需要「等发送完成 + 超时」的 Duration 语义，\
                         本批只有单字节轮询写"
                    ),
                    "baud" | "clear_errors" => format!(
                        "`{handle}.{method}(…)` 未做：8051 本批只在初始化时按 `periph` 的\
                         `baud = …` 配一次 UART1"
                    ),
                    other => format!(
                        "串口方法 `{handle}.{other}()`（8051 本批只做 write，以及 read 的 match/值位置）"
                    ),
                };
                self.diags.push(unsupported(note));
                return None;
            }
            let Some(arg) = args.first() else {
                self.diags
                    .push(unsupported("`write()` 没有实参（下译期不变量）"));
                return None;
            };
            // **tx_interrupt 模式**（task-209）：写路径改为非阻塞入队（字面量字节）；
            // 队列满丢弃新字节、无计数 ✗；整数十进制打印未做（避免临时缓冲语义）。
            if let Some(st) = self.uart_tx_states.iter().find(|st| st.uart == uart) {
                let tx = ir::UartTxQueueSrc {
                    uart,
                    queue: st.queue.clone(),
                    head: st.head.clone(),
                    tail: st.tail.clone(),
                    idle: st.idle.clone(),
                    drop: st.drop.clone(),
                };
                let tx_write = |bytes: Vec<u8>, st: &UartTxState| ir::Stmt::UartTxWrite {
                    uart,
                    bytes,
                    queue: st.queue.clone(),
                    head: st.head.clone(),
                    tail: st.tail.clone(),
                    idle: st.idle.clone(),
                    drop: st.drop.clone(),
                };
                return match arg {
                    // 字符串字面量：逐字节入队（既有路径）。
                    Expr::StrLit(id) => Some(tx_write(
                        self.program.string(*id).cloned().unwrap_or_default(),
                        st,
                    )),
                    // 单字节数组字面量 `write([b])`：**原始字节**（与轮询模式同口径）。
                    Expr::ArrayLit { elems, .. } if elems.len() == 1 => {
                        let v = match &elems[0] {
                            Expr::Const(zl_mir::ir::Const::Int(v), Ty::U8)
                                if (0..=255).contains(v) =>
                            {
                                Some(*v as u8)
                            }
                            _ => None,
                        };
                        let Some(b) = v else {
                            self.diags.push(unsupported(
                                "`write([b])` 在 `tx_interrupt = true` 时只接 **u8 常量单字节**                                 （数组字面量 = 发原始字节）",
                            ));
                            return None;
                        };
                        Some(tx_write(vec![b], st))
                    }
                    // **十进制打印（task-241）**：标量整数 `u8`/`u16`/`u32` ⇒ 每位 ASCII 入队
                    // （与轮询模式同一算法、同一个 `ConsoleWriteDec`，只把"逐字节等 TI"
                    // 换成"入发送队列"）。**u8 常量也走十进制**（与轮询模式一致：`write(65u8)`
                    // 打印 "65"，不是原始字节 `A`；原始字节用 `write([65u8])`）。
                    other => {
                        let vt = other.ty();
                        if matches!(vt, Ty::U8 | Ty::U16 | Ty::U32) {
                            let value = self.expr(other)?;
                            Some(ir::Stmt::ConsoleWriteDec {
                                uart,
                                value,
                                tx: Some(tx),
                            })
                        } else {
                            self.diags.push(unsupported(format!(
                                "`{handle}.write(...)` 的实参 `{}`（tx_interrupt 模式只做字符串字面量、                                 单字节数组字面量、以及 u8/u16/u32 的十进制打印）",
                                expr_kind(other)
                            )));
                            None
                        }
                    }
                };
            }
            match arg {
                Expr::StrLit(id) => {
                    let bytes = self.program.string(*id).cloned().unwrap_or_default();
                    let text = String::from_utf8_lossy(&bytes).to_string();
                    Some(ir::Stmt::ConsoleWriteStr { uart, text })
                }
                Expr::ArrayLit { elems, .. } if elems.len() == 1 => {
                    let value = self.expr(&elems[0])?;
                    Some(ir::Stmt::ConsoleWrite { uart, value })
                }
                other => {
                    // 标量整数实参 ⇒ **十进制打印**（`ConsoleWriteDec`）：与 `write([b])`
                    // （数组字面量 = 发原始字节）区分，标量发的是十进制 ASCII 文本，
                    // 与其它后端 `console.write(n)` 的语义一致。u32 也走这里（L4）。
                    let vt = other.ty();
                    if matches!(vt, Ty::U8 | Ty::U16 | Ty::U32) {
                        let value = self.expr(other)?;
                        Some(ir::Stmt::ConsoleWriteDec {
                            uart,
                            value,
                            tx: None,
                        })
                    } else {
                        self.diags.push(unsupported(format!(
                            "`write(...)` 的实参 `{}`（本批只做字符串字面量、单字节数组字面量、\
                             以及 u8/u16/u32 整数的十进制打印）",
                            expr_kind(other)
                        )));
                        None
                    }
                }
            }
        } else {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的种类 `{}`（8051 本批只做 Gpio.Output 与 Uart 写）",
                p.kind
            )));
            None
        }
    }

    // ── 表达式 ──

    fn expr(&mut self, e: &Expr) -> Option<ir::Expr> {
        match e {
            Expr::Const(Const::Int(v), ty) => {
                let ty = self.scalar_ty(*ty)?;
                self.int_const(*v, ty)
            }
            // `bool` 常量：8051 这边 `bool` 就是一个 0/1 的 `u8`（`ty_of(Bool) = U8`），
            // 与标量 `state.f = true` / `bool[N]` 的元素初值同口径。
            Expr::Const(Const::Bool(b), _) => Some(ir::Expr::U8(u8::from(*b))),
            Expr::Local(name, ty) => {
                let ty = self.scalar_ty(*ty)?;
                let _ = ty;
                Some(ir::Expr::Var(self.local_name(name)))
            }
            Expr::StateField(name, ty) => {
                let ty = self.scalar_ty(*ty)?;
                let _ = ty;
                Some(ir::Expr::Var(format!("state_{name}")))
            }
            // **数组元素读** `buf[i]` / `state.buf[i]`（L0；元素 u8/u16/u32，`bool` 按 u8）。
            // MIR 形状：`Expr::Index { base: Local/StateField(.., Array(idx)), index, ty: Array(idx), elem }`。
            Expr::Index {
                base, index, elem, ..
            } => {
                if ty_of(*elem).is_none() {
                    self.diags.push(unsupported(format!(
                        "数组元素类型 `{}`（8051 的元素只做 u8/u16/u32；`bool` 按 u8；\
                         `i32`/`u64`/记录/浮点等点名未做）",
                        ty_name(*elem)
                    )));
                    return None;
                }
                let (name, len) = self.array_base(base)?;
                let idx = self.index_expr(index, len, &name)?;
                Some(ir::Expr::Index {
                    name,
                    index: Box::new(idx),
                })
            }
            // 函数调用只做**根位置**（`let x = f(…)` / `state.x = f(…)` / `f(…)` 语句 /
            // `return f(…)`）：8051 的静态帧模型不给"表达式里再来一次调用"的现场保存。
            Expr::Call(name, _, _) => {
                let union_ret = self
                    .program
                    .fns
                    .iter()
                    .find(|f| f.name == *name)
                    .is_some_and(|f| matches!(f.ret, Ty::Union(_)));
                if union_ret {
                    self.diags.push(unsupported(format!(
                        "union 返回值 `{name}(…)` 出现在子表达式/条件/实参位置：8051 的 union \
                         返回值只允许**立即消费**（`let x: U = {name}(…)` / \
                         `state.u = {name}(…)`）；嵌套/条件/实参位置未做 ✗"
                    )));
                } else {
                    self.diags.push(unsupported(format!(
                        "函数调用 `{name}(…)` 出现在子表达式里（8051 只做根位置调用：\
                         `let x = {name}(…)` / `state.x = {name}(…)` / `{name}(…)` 语句 / `{name}(…)` 作返回）"
                    )));
                }
                None
            }
            Expr::Bin(op, l, r, ty) => self.bin(*op, l, r, *ty),
            Expr::Cast(inner, to) => {
                // `as`：**窄化截断、宽化零扩展**（ZL 的整数 `as` 语义，`docs/03`）。
                // 形状下沉成 `ir::Expr::Cast`，由 `emit` 逐字节搬/补零 —— 不在 lower 里
                // 偷做折叠，保证"截断/扩展"这件事在产物里能找到对应字节。
                let to_t = self.scalar_ty(*to)?;
                let inner_ty = inner.ty();
                let Some(from_t) = ty_of(inner_ty) else {
                    self.diags.push(unsupported(format!(
                        "`as` 的源类型 `{}`（8051 只做 u8/u16/u32）",
                        ty_name(inner_ty)
                    )));
                    return None;
                };
                let e = self.expr(inner)?;
                if from_t == to_t {
                    Some(e)
                } else {
                    Some(ir::Expr::Cast(Box::new(e), to_t))
                }
            }
            // **`as` 宽 → 窄的运行期检查**（task-65）：判据在 MIR，这里原样下沉成
            // `ir::Expr::CastChecked`（emit 在截断前插"高字节全 0"检查，否则 `SJMP $`）。
            Expr::CastChecked(inner, to) => {
                let to_t = self.scalar_ty(*to)?;
                let inner_ty = inner.ty();
                let Some(from_t) = ty_of(inner_ty) else {
                    self.diags.push(unsupported(format!(
                        "`as` 窄化检查的源类型 `{}`（8051 只做 u8/u16/u32）",
                        ty_name(inner_ty)
                    )));
                    return None;
                };
                if from_t == to_t || to_t.size() >= from_t.size() {
                    // MIR 判据只管"宽→窄"；走到这属内部不一致（不静默降级成普通截断）。
                    self.diags.push(unsupported(
                        "`as` 窄化检查：目标不比源窄（MIR 判据不一致，内部错误）",
                    ));
                    return None;
                }
                let e = self.expr(inner)?;
                Some(ir::Expr::CastChecked(Box::new(e), to_t))
            }
            // `btn.is_high()` / `btn.is_low()`（Gpio.Input）：读端口引脚电平。
            // 逻辑电平 = 物理电平 XOR active_low（`active_low` 是编译期已知的 periph 配置）。
            Expr::Periph {
                handle,
                method,
                ret,
                ..
            } if matches!(method.as_str(), "is_high" | "is_low") => {
                let port_bit = self.gpio_input_pin(handle)?;
                let (port, bit) = port_bit;
                if *ret != Ty::Bool {
                    self.diags.push(unsupported(format!(
                        "`{handle}.{method}()` 的返回类型 `{}`（8051 只做 bool）",
                        ty_name(*ret)
                    )));
                    return None;
                }
                let raw = ir::Expr::GpioBit { port, bit };
                let invert = self.gpio_input_inverts(handle, method == "is_high")?;
                Some(if invert {
                    // 取反：`1 - bit`（IR 只有 + -，没有位运算/取反；两边都是 u8）
                    ir::Expr::Sub(Box::new(ir::Expr::U8(1)), Box::new(raw))
                } else {
                    raw
                })
            }
            other => {
                self.diags.push(unsupported(format!(
                    "表达式 `{}`（8051 本批只做 u8/u16/u32 的常量/变量/加减乘/常量移位/as/读引脚）",
                    expr_kind(other)
                )));
                None
            }
        }
    }

    fn bin(&mut self, op: BinOp, l: &Expr, r: &Expr, ty: Ty) -> Option<ir::Expr> {
        let t = self.scalar_ty(ty)?;
        match op {
            BinOp::Add | BinOp::AddWrap => {
                let a = self.expr(l)?;
                let b = self.expr(r)?;
                Some(ir::Expr::Add(Box::new(a), Box::new(b)))
            }
            BinOp::Sub | BinOp::SubWrap => {
                let a = self.expr(l)?;
                let b = self.expr(r)?;
                Some(ir::Expr::Sub(Box::new(a), Box::new(b)))
            }
            // `*` 与 `*%` 同一下沉：结果都是**模 2^位宽**（与既有 `+`/`+%`、`-`/`-%` 的
            // "机器就是回绕语义"同口径；检查档/saturate 档本骨架不实现，见下面的点名）。
            BinOp::Mul | BinOp::MulWrap => {
                let a = self.expr(l)?;
                let b = self.expr(r)?;
                Some(ir::Expr::Mul(Box::new(a), Box::new(b)))
            }
            // L3b：除法/取模走**移位-减长除**（u8 用 `DIV AB`；见 `emit::Emit::divmod_places`）。
            // **常量 0 除数 = 编译错误**（`docs/03:140`/`docs/04:111`）：
            // MIR 里字面量 0 在**这一层**就点名（比漏到 emit 报错更早、更好定位）；
            // 运行期除数为 0 由 emit 生成"检查 + 确定停机"（8051 没有 trap 机制，见报告）。
            BinOp::Div | BinOp::Rem => {
                if let Expr::Const(Const::Int(0), _) = r {
                    self.diags.push(unsupported(format!(
                        "常量除零/取模零（`{}` 的除数是 0）：ZL 规定常量除零是**编译错误**\
                         （`docs/03:140`/`docs/04:111`），8051 后端不生成代码",
                        op.c_op()
                    )));
                    return None;
                }
                let a = self.expr(l)?;
                let b = self.expr(r)?;
                Some(if op == BinOp::Div {
                    ir::Expr::Div(Box::new(a), Box::new(b))
                } else {
                    ir::Expr::Rem(Box::new(a), Box::new(b))
                })
            }
            BinOp::MulSat
            | BinOp::MulChk
            | BinOp::AddSat
            | BinOp::SubSat
            | BinOp::AddChk
            | BinOp::SubChk => {
                self.diags.push(unsupported(format!(
                    "二元运算 `{}`（饱和/检查档：8051 本批只做回绕语义的 + - *；不冒充 saturating/checked）",
                    op.c_op()
                )));
                None
            }
            BinOp::Shl | BinOp::Shr => {
                let Expr::Const(Const::Int(k), _) = r else {
                    self.diags.push(unsupported(
                        "变量移位量（8051 本批只做常量移位；变量移位要循环/库）",
                    ));
                    return None;
                };
                let k = *k;
                // 常量移位量必须 < 结果类型位宽（u8≤7 / u16≤15 / u32≤31）：超过就是 ZL 的
                // 编译错误级问题，这里点名而不是编出一个"移 0 位"的假结果。
                let bits = i128::from(size_of(t));
                if !(0..bits).contains(&k) {
                    self.diags.push(unsupported(format!(
                        "常量移位量 {k}（{t:?} 只有 {} 位；8051 按常量移位做，不做大移位）",
                        size_of(t)
                    )));
                    return None;
                }
                let a = self.expr(l)?;
                Some(if op == BinOp::Shl {
                    ir::Expr::Shl(Box::new(a), k as u8)
                } else {
                    ir::Expr::Shr(Box::new(a), k as u8)
                })
            }
            other => {
                self.diags.push(unsupported(format!(
                    "二元运算 `{}`（8051 本批只做 + - * 与常量移位；除法/取模/位运算未接）",
                    other.c_op()
                )));
                let _ = t;
                None
            }
        }
    }

    // ── 条件 ──

    fn cond(&mut self, e: &Expr) -> Option<Cond> {
        match e {
            Expr::Bin(op, l, r, _) if op.is_cmp() => {
                let left = self.expr(l)?;
                let right = self.expr(r)?;
                let op = match op {
                    BinOp::Eq => Cmp::Eq,
                    BinOp::Ne => Cmp::Ne,
                    BinOp::Lt => Cmp::Lt,
                    BinOp::Le => Cmp::Le,
                    BinOp::Gt => Cmp::Gt,
                    BinOp::Ge => Cmp::Ge,
                    _ => unreachable!("is_cmp 已限定"),
                };
                Some(Cond { left, op, right })
            }
            // `not (a < b)` ⇒ 取反比较符（IR 的 Cond 只有比较，没有布尔取反表达式）
            Expr::Un(UnOp::Not, inner, _) => {
                let c = self.cond(inner)?;
                let op = match c.op {
                    Cmp::Eq => Cmp::Ne,
                    Cmp::Ne => Cmp::Eq,
                    Cmp::Lt => Cmp::Ge,
                    Cmp::Le => Cmp::Gt,
                    Cmp::Gt => Cmp::Le,
                    Cmp::Ge => Cmp::Lt,
                };
                Some(Cond { op, ..c })
            }
            // `if btn.is_high() { … }` / `if btn.is_low()`：读引脚（`GpioBit != 0` 或 `== 0`，
            // 并叠加 `active_low`）。这样 IR 的 `Cond`（只有比较）不用扩形状。
            Expr::Periph { handle, method, .. }
                if matches!(method.as_str(), "is_high" | "is_low") =>
            {
                let (port, bit) = self.gpio_input_pin(handle)?;
                let want_high = method == "is_high";
                let invert = self.gpio_input_inverts(handle, want_high)?;
                Some(Cond {
                    left: ir::Expr::GpioBit { port, bit },
                    op: if invert { Cmp::Eq } else { Cmp::Ne },
                    right: ir::Expr::U8(0),
                })
            }
            // `if flag { … }`（bool 局部）⇒ `flag != 0`
            Expr::Local(name, Ty::Bool) => Some(Cond {
                left: ir::Expr::Var(self.local_name(name)),
                op: Cmp::Ne,
                right: ir::Expr::U8(0),
            }),
            Expr::StateField(name, Ty::Bool) => Some(Cond {
                left: ir::Expr::Var(format!("state_{name}")),
                op: Cmp::Ne,
                right: ir::Expr::U8(0),
            }),
            // `if bus.probe(…)`（I²C）：8051 的条件位置不能插寄存器序列 ⇒ 明确要求先 `let`。
            Expr::Periph { handle, method, .. }
                if method == "probe" && self.i2c_kind(handle).is_some() =>
            {
                self.diags.push(unsupported(format!(
                    "`if {handle}.probe(…)`：8051 的 I²C probe 要先把结果落到变量（寄存器序列不能                     塞进条件表达式）；请写 `let ok = {handle}.probe(addr)` 再 `if ok {{ … }}`"
                )));
                None
            }
            // 其它 **bool 值**当条件（例如 `state.flags[i]`、`let f = …` 的读取）：
            // 8051 的 bool 存成 0/1 的 u8 ⇒ `expr != 0`，与上面两条同一口径。
            other if other.ty() == Ty::Bool => {
                let e = self.expr(other)?;
                Some(Cond {
                    left: e,
                    op: Cmp::Ne,
                    right: ir::Expr::U8(0),
                })
            }
            other => {
                self.diags.push(unsupported(format!(
                    "条件 `{}`（8051 本批只做比较与 `not`；`and`/`or` 短路未接）",
                    expr_kind(other)
                )));
                None
            }
        }
    }

    // ── every / UART ──

    fn timer0(&mut self) -> Option<ir::Timer0> {
        let task: &Task = self.program.tasks.first()?;
        if self.target.clock_hz == 0 {
            self.diags.push(unsupported(
                "`every` 任务（Timer0 重装数需要板级 `[clock] sysclk_hz`；工程里没有）",
            ));
            return None;
        }
        let period_us = task.period_ms.saturating_mul(1000);
        let max_us = 65_536u64 * 1_000_000 / u64::from(self.target.clock_hz);
        if period_us == 0 || period_us > max_us {
            self.diags.push(unsupported(format!(
                "`every {}ms`（{} µs）超出 16 位重装上限 {} µs（{} Hz）：本批不做软件分频，\
                 请写 ≤ {} ms 的周期",
                task.period_ms,
                period_us,
                max_us,
                self.target.clock_hz,
                max_us / 1000
            )));
            return None;
        }
        let body = self.stmts(&task.body);
        Some(ir::Timer0 {
            period_us: period_us as u32,
            body,
        })
    }
    /// **PWM 实时触发 ADC 的前置校验**（task-191）：只做**单 ADC 实例 + 单 PWMA 单通道 Pwm**
    /// 触发（`ADC_CONTR.ADC_EPWMT` + `PWMA_CR2.MMSA=010` 更新事件为 TRGO）。
    /// 依据：§19.1.1 印刷 p.678（ADC_EPWMT）、§22.7.5 印刷 p.812-814（MMSA 表、只有 PWMA 的
    /// TRGO 可触发 ADC）、范例 §22.8.18 印刷 p.877-878。多通道/PwmPair/多 PWM ⇒ E8002。
    fn prepare_adc_trigger(&mut self) {
        if !self.adc_epwmt {
            return;
        }
        let adcs: Vec<zl_mir::ir::Periph> = self
            .program
            .periphs
            .iter()
            .filter(|p| p.kind.starts_with("Adc") || p.kind.starts_with("AnalogIn"))
            .cloned()
            .collect();
        if adcs.len() > 1 {
            self.diags.push(unsupported(format!(
                "程序里有 {} 个 ADC 外设：PWM 实时触发（`trigger = Pwm`）本批只做**单 ADC 实例** ✗",
                adcs.len()
            )));
            return;
        }
        let pwms: Vec<zl_mir::ir::Periph> = self
            .program
            .periphs
            .iter()
            .filter(|p| p.kind.starts_with("Pwm"))
            .cloned()
            .collect();
        let singles: Vec<&zl_mir::ir::Periph> = pwms.iter().filter(|p| p.kind == "Pwm").collect();
        if singles.len() != 1 || pwms.len() != 1 {
            self.diags.push(unsupported(format!(
                "`trigger = Pwm` 需要**恰好一个**单通道 `Pwm` 外设作触发源（PWMA 的 TRGO；\
                 手册 §22.7.5 p.812-814、范例 §22.8.18 p.877-878）；当前 Pwm 外设 {} 个 \
                （其中单通道 `Pwm` {} 个）⇒ PwmPair/多 PWM/无 PWM 未做 ✗",
                pwms.len(),
                singles.len()
            )));
            return;
        }
        if singles[0].hz.is_none() {
            self.diags.push(unsupported(format!(
                "PWM 触发 ADC 需要 `Pwm` 外设 `{}` 写 `hz`（PWM 周期 = ADC 触发周期，\
                 手册 §22.8.18 印刷 p.877-878）",
                singles[0].name
            )));
            return;
        }
        if !self.adc_epwmt_init.is_empty() {
            // **强制 PWM 初始化**：Pwm 可能只被当作触发源而从未 `set()`/`enable()`；PwmInit 原本
            // 是懒发射（首次 pwm_setup 时），这里显式触发一次，保证 ARR/CR1(CEN)/EAXFR 都配好
            //（官方范例 §22.8.18 印刷 p.877-878：先 `PWMA_CR1=0x01` 再周期触发）。
            // `PwmOc2/3/4Ref`（MMSA=101/110/111）需要 PWM 通道 2/3/4：本后端只有单通道 PWM1
            // ⇒ 明确点名未做（不许假实现；只有 §22.7.5 p.813 位表、无官方范例）。
            if self.adc_trigger_mmsa >= 0x50 {
                self.diags.push(unsupported(
                    "`trigger = PwmOc2Ref/PwmOc3Ref/PwmOc4Ref`：MMSA=101/110/111 需要 PWMA 的 \
                     通道 2/3/4 作 OCxREF 触发源，8051 本批只做**单通道 PWM1**（PwmInit 只配 \
                     CCMR1/CCER1/CCR1）⇒ 未做 ✗（§22.7.5 印刷 p.813 仅位表、无官方例序列）",
                ));
                return;
            }
            // `PwmCompare`(011)/`PwmOc1Ref`(100) 依赖 `CC1IF`/`OC1REF` 在 `CNT==CCR1` 时产生
            // 事件（§22.7.9 印刷 p.817；OC1M/OC1PE 见 §22.7.12 p.819-820）⇒ 必须由 `Pwm.set()`
            // 先写 CCR1；CCR1=0 时比较点在计数器 0，退化 ⇒ 未 set 时点名。
            if matches!(self.adc_trigger_mmsa, 0x30 | 0x40) && !self.pwm_ccr_written {
                self.diags.push(unsupported(format!(
                    "`trigger` 需要比较事件（MMSA={:#04X}）：请先对触发用 PWM 调用 `Pwm.set(percent)` \
                     写 CCR1（CCR1 = ARR×percent/100，OC1PE=1 预装载 + UG 生效；§22.7.9 p.817、\
                     §22.7.12 p.819-820）；否则 CCR1=0、比较点在计数器 0（退化）",
                    self.adc_trigger_mmsa
                )));
                return;
            }
            let handle = singles[0].name.clone();
            let _ = self.pwm_setup(&handle, None);
            self.pwma_trigger_cfg.push(ir::Stmt::PwmaTriggerAdc {
                mmsa: self.adc_trigger_mmsa,
            });
        }
    }

    /// **UART2/3/4 初始化预扫描**（task-182/185）：    /// **UART2/3/4 初始化预扫描**（task-182/185）：
    /// * **每个 UART 实例最多一个**（同一实例声明两次 ⇒ E8002）；不同实例可共存；
    /// * UART2/3/4 **共享 Timer2** 的波特率 ⇒ 同程序里它们的 `baud` 必须一致
    ///   （否则 E8002；手册 UART3/4 用 Timer2 的例子 §16.8.5 p.584-586、§16.8.7 p.591-595）；
    /// * UART1 用 Timer1，与它们互不冲突（本函数不处理 UART1，走 `uart1_baud`）。
    ///
    /// 公式（证据 B，由手册例推得）：`baud = SYSclk/(4×(65536−reload))`，**要求整除**
    /// （不整除 E8002，不四舍五入）。
    /// **UART1~4 接收中断前置校验 + 每实例环形缓冲全局**（task-199/206）：
    /// 按**句柄**（MIR 标记语句的 `handle` 字段，实例身份可靠）解析出 UART 实例号；
    /// 每实例生成独立全局：`__zl_uartN_ring_<seq>`（XDATA 32 B）、`__zl_uartN_rx_head/tail_<seq>`
    ///（DATA u8）。同一实例重复 ⇒ E8002；必须写 `baud`。
    /// 页号：UART1 向量 0023H（§12.3 p.372）、UART2/3/4 向量 0043H/008BH/0093H（同页）；
    /// `IE.ES`/`IE2.ES2~ES4`（§12.4.1 p.377）；`SxCON.B0=SxRI`（§16.2 p.550 / §16.4.1 p.559）。
    fn prepare_uart_rx_isr(&mut self) {
        let handles = self.uart_rx_handles.clone();
        for handle in handles {
            let Some(p) = self
                .program
                .periphs
                .iter()
                .find(|p| p.name == handle || handle.ends_with(&p.name))
                .cloned()
            else {
                self.diags.push(unsupported(format!(
                    "`Uart(rx_interrupt = true)` 的标记句柄 `{handle}` 找不到 periph 声明\
                     （下译期不变量）"
                )));
                continue;
            };
            let Some(uart) = uart_number(p.pin) else {
                self.diags.push(unsupported(format!(
                    "串口 `{}` 的 `rx_interrupt = true`：引脚 P{:?} 不是本批支持的 UART 脚组",
                    p.name, p.pin
                )));
                continue;
            };
            if !(1..=4).contains(&uart) {
                self.diags.push(unsupported(format!(
                    "串口 `{}` 的 `rx_interrupt = true`：只支持 UART1~4（解析到 UART{uart}）",
                    p.name
                )));
                continue;
            }
            // **固定波特率模式（task-254 的模式 0/2）没有 `baud`**：REN 由
            // `emit_uart1_fixed_init` 的 `SCON` 写（模式 0 = 10H、模式 2 = 90H，B4=1）给出，
            // ISR 只读 `SBUF` + 清 RI（task-255 起放开）⇒ 不要求 baud。
            // 注意本函数在 `uart_mode` 预扫描**之前**执行（预扫描在下面），这里直接看
            // `main` 开头的内部标记（标记的 `handle` 就是实例身份）。
            let fixed_mode = self
                .program
                .fns
                .iter()
                .find(|f| f.name == "main")
                .is_some_and(|m| {
                    m.body.iter().any(|s| {
                        matches!(
                            s,
                            Stmt::Expr(Expr::Periph { handle, method, .. })
                                if handle == &p.name
                                    && (method.starts_with("uart_mode0")
                                        || method.starts_with("uart_mode2"))
                        )
                    })
                });
            if !fixed_mode && p.baud.is_none_or(|b| b == 0) {
                self.diags.push(unsupported(format!(
                    "串口 `{}` 的 `rx_interrupt = true` 需要写 `baud`（接收初始化要开 REN；\
                     官方例 §16.8.3 p.576-577 / §16.8.4 p.580-583 / §16.8.5 p.584-586 / \
                     §16.8.7 p.591-595）",
                    p.name
                )));
                continue;
            }
            if self.uart_rx_states.iter().any(|st| st.uart == uart) {
                self.diags.push(unsupported(format!(
                    "UART{uart} 的接收中断被重复配置（句柄 `{}`）：同一 UART 实例最多一个 \
                     `rx_interrupt = true` 的外设，否则向量/IE2 位/环形缓冲会冲突 ⇒ E8002",
                    p.name
                )));
                continue;
            }
            let n = self.aux_seq;
            self.aux_seq += 1;
            let ring = format!("__zl_uart{uart}_ring_{n}");
            let head = format!("__zl_uart{uart}_rx_head_{n}");
            let tail = format!("__zl_uart{uart}_rx_tail_{n}");
            self.globals.push(ir::Global {
                name: ring.clone(),
                ty: Type::U8,
                len: 32,
                space: SpaceHint::Xdata,
            });
            for name in [&head, &tail] {
                self.globals.push(ir::Global {
                    name: name.clone(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                });
            }
            self.uart_rx_states.push(UartRxState {
                uart,
                ring,
                head,
                tail,
                drop: None,
            });
        }
    }

    /// **UART1~4 发送中断前置校验 + 发送队列全局**（task-209）：按句柄解析实例；每实例
    /// 队列 `__zl_uartN_txq_<seq>`（XDATA 32 B）+ head/tail/idle（DATA u8）；同实例重复 ⇒ E8002；
    /// 必须写 baud。页号：TI=SxCON.B1（§16.2 p.550 / §16.4.1 p.559）、TI 软件清（§16.3.1
    /// p.551）、官方发送中断例 §16.8.3 p.576-577。真板未验证 ✗。
    fn prepare_uart_tx_isr(&mut self) {
        let handles = self.uart_tx_handles.clone();
        for handle in handles {
            let Some(p) = self
                .program
                .periphs
                .iter()
                .find(|p| p.name == handle || handle.ends_with(&p.name))
                .cloned()
            else {
                self.diags.push(unsupported(format!(
                    "`Uart(tx_interrupt = true)` 的标记句柄 `{handle}` 找不到 periph 声明"
                )));
                continue;
            };
            let Some(uart) = uart_number(p.pin) else {
                self.diags.push(unsupported(format!(
                    "串口 `{}` 的 `tx_interrupt = true`：引脚 P{:?} 不是支持的 UART 脚组",
                    p.name, p.pin
                )));
                continue;
            };
            if !(1..=4).contains(&uart) {
                self.diags.push(unsupported(format!(
                    "串口 `{}` 的 `tx_interrupt = true`：只支持 UART1~4",
                    p.name
                )));
                continue;
            }
            if p.baud.is_none_or(|b| b == 0) {
                self.diags.push(unsupported(format!(
                    "串口 `{}` 的 `tx_interrupt = true` 需要写 `baud`（初始化要配 UART 时钟）",
                    p.name
                )));
                continue;
            }
            if self.uart_tx_states.iter().any(|st| st.uart == uart) {
                self.diags.push(unsupported(format!(
                    "UART{uart} 的发送中断被重复配置：同一实例最多一个 `tx_interrupt = true` 外设 ⇒ E8002"
                )));
                continue;
            }
            let n = self.aux_seq;
            self.aux_seq += 1;
            let queue = format!("__zl_uart{uart}_txq_{n}");
            let head = format!("__zl_uart{uart}_tx_head_{n}");
            let tail = format!("__zl_uart{uart}_tx_tail_{n}");
            let idle = format!("__zl_uart{uart}_tx_idle_{n}");
            self.globals.push(ir::Global {
                name: queue.clone(),
                ty: Type::U8,
                len: 32,
                space: SpaceHint::Xdata,
            });
            for name in [&head, &tail, &idle] {
                self.globals.push(ir::Global {
                    name: name.clone(),
                    ty: Type::U8,
                    len: 1,
                    space: SpaceHint::Auto,
                });
            }
            self.uart_tx_states.push(UartTxState {
                uart,
                queue,
                head,
                tail,
                idle,
                drop: None,
            });
        }
    }

    fn prepare_uart_instances(&mut self) {
        let mut per_inst: Vec<(u8, zl_mir::ir::Periph)> = Vec::new();
        for p in self
            .program
            .periphs
            .iter()
            .filter(|p| p.kind.starts_with("Uart") || p.kind.starts_with("Rs485"))
        {
            let uart = uart_number(p.pin).unwrap_or(1);
            if uart == 1 {
                continue;
            }
            if let Some((_, q)) = per_inst.iter().find(|(u, _)| *u == uart) {
                self.diags.push(unsupported(format!(
                    "UART{uart} 声明了两次（`{}` 与 `{}`）：8051 本批每个 UART 实例最多一个 \
                     （不同 UART 实例可以共存）",
                    q.name, p.name
                )));
                continue;
            }
            per_inst.push((uart, p.clone()));
        }
        per_inst.sort_by_key(|(u, _)| *u);

        // UART2/3/4 共享 Timer2：reload/baud 必须一致。
        let mut shared: Option<(u16, u8, bool)> = None; // (reload, 首个实例号, 是否 12T)
        let mut stmts: Vec<ir::Stmt> = Vec::new();
        for (uart, p) in per_inst {
            let (txd, rxd, s_sel) = if uart == 2 {
                let Some((txd, rxd, sel)) = uart2_pins(p.pin) else {
                    self.diags.push(unsupported(format!(
                        "串口 `{}` 的引脚 P{:?} 不是 UART2 的脚组（P1.0/P1.1 或 P4.6/P4.7；\
                         手册 §16.1 印刷 p.549-550）",
                        p.name, p.pin
                    )));
                    continue;
                };
                (txd, rxd, sel)
            } else {
                let Some((got, txd, rxd, sel)) = uart34_pins(p.pin) else {
                    self.diags.push(unsupported(format!(
                        "串口 `{}` 的引脚 P{:?} 不是 UART{uart} 的脚组（UART3: P0.0/P0.1 或 \
                         P5.0/P5.1；UART4: P0.2/P0.3 或 P5.2/P5.3；手册 §3.1.2 p.95-96）",
                        p.name, p.pin
                    )));
                    continue;
                };
                if got != uart {
                    self.diags.push(unsupported(format!(
                        "串口 `{}` 的引脚 P{:?} 属于 UART{got}（下译期不变量）",
                        p.name, p.pin
                    )));
                    continue;
                }
                (txd, rxd, sel)
            };
            // **专用波特率定时器选择**（task-188）：MIR 注入标记 `baud_timer = 3|4` 才启用；
            // 缺省/2 = 共享 Timer2（task-185 行为，逐字节不变）。
            let timer: u8 = self
                .uart_dedicated
                .iter()
                .find(|(h, _)| h == &p.name || h.ends_with(&p.name))
                .map(|(_, n)| *n as u8)
                .unwrap_or(2);
            if (timer == 3 && uart != 3) || (timer == 4 && uart != 4) {
                self.diags.push(unsupported(format!(
                    "串口 `{}` 是 UART{uart}，但 `baud_timer = {timer}`：`baud_timer=3` 只允许 \
                     UART3 实例、`baud_timer=4` 只允许 UART4 实例（UART2 只有 Timer2；\
                     手册 §16.8.6 p.587-590 / §16.8.8 p.595-598）",
                    p.name
                )));
                continue;
            }
            let Some(baud) = p.baud.filter(|b| *b > 0) else {
                self.diags.push(unsupported(format!(
                    "串口 `{}` 没有写 `baud`：UART2/3/4 的波特率由定时器重装值给出\
                     （共享 Timer2: UART3 §16.8.5 p.584-586 / UART4 §16.8.7 p.591-595；\
                     专用 T3/T4: §16.8.6 p.587-590 / §16.8.8 p.595-598），本后端不猜",
                    p.name
                )));
                continue;
            };
            let twelve = self.uart_12t.contains(&uart);
            let Some(reload) = self.uart_shared_reload(uart, &p.name, baud, twelve) else {
                continue;
            };
            if timer == 2 {
                if let Some((prev, first, prev12)) = shared {
                    if prev != reload || prev12 != twelve {
                        self.diags.push(unsupported(format!(
                            "UART{first} 与 UART{uart} 共享 Timer2 波特率发生器，但 `baud` 或 \
                             1T/12T（`baud_12t`）不同 ⇒ 重装值 {prev:#06X} vs {reload:#06X}、\
                             速度 {}/{}：同程序里共享 Timer2 的 UART2/3/4 必须**同波特率且同速** \
                             （否则 E8002；也可给 UART3/4 显式 `baud_timer = 3 / 4` 用专用 T3/T4）",
                            if prev12 { "12T" } else { "1T" },
                            if twelve { "12T" } else { "1T" }
                        )));
                        continue;
                    }
                } else {
                    shared = Some((reload, uart, twelve));
                }
            }
            if uart == 2 && timer != 2 {
                self.diags.push(unsupported(format!(
                    "串口 `{}` 是 UART2，但 `baud_timer = {timer}`：UART2 只有 Timer2 一种波特率源",
                    p.name
                )));
                continue;
            }
            stmts.push(if uart == 2 {
                ir::Stmt::Uart2Init {
                    txd,
                    rxd,
                    s2_sel: s_sel,
                    reload,
                    twelve_bit: twelve,
                }
            } else {
                ir::Stmt::Uart34Init {
                    uart,
                    txd,
                    rxd,
                    s_sel,
                    timer,
                    reload,
                    twelve_bit: twelve,
                }
            });
        }
        self.uart2_init = stmts;
    }

    /// 重装值（Timer2/T3/T4，16 位）：1T `65536 − SYSclk/(4×baud)`；12T `65536 − SYSclk/(12×4×baud)`
    ///（§16.4.3 印刷 p.560 / §16.5.3 p.563 / §16.6.3 p.566；本口径要求**整除**，不四舍五入）。
    fn uart_shared_reload(
        &mut self,
        uart: u8,
        handle: &str,
        baud: u32,
        twelve: bool,
    ) -> Option<u16> {
        let clock = self.target.clock_hz;
        if clock == 0 {
            self.diags.push(unsupported(
                "UART2/3/4 需要板级时钟（`[clock] sysclk_hz`）：Timer2 重装值 = 65536 − SYSclk/(4×baud)",
            ));
            return None;
        }
        let denom = u64::from(baud) * if twelve { 12 * 4 } else { 4 };
        let div = if twelve { "12×4×baud" } else { "4×baud" };
        if u64::from(clock) % denom != 0 {
            self.diags.push(unsupported(format!(
                "UART{uart}（`{handle}`）波特率 {baud} Bd 无法用 SYSclk={clock} Hz 的定时器精确表示：\
                 SYSclk/({div}) = {}/{} 不是整数（不四舍五入；请换 baud/时钟）",
                clock, denom
            )));
            return None;
        }
        let counts = u64::from(clock) / denom;
        if counts == 0 || counts > 65536 {
            self.diags.push(unsupported(format!(
                "UART{uart}（`{handle}`）波特率 {baud} Bd：Timer2 计数 {counts} 不在 1..=65536（16 位重装）"
            )));
            return None;
        }
        Some((65536 - counts) as u16)
    }

    fn uart1_baud(&mut self) -> Option<u32> {
        let p = self
            .program
            .periphs
            .iter()
            .find(|p| p.kind.starts_with("Uart") || p.kind.starts_with("Rs485"))?;
        let uart = uart_number(p.pin)?;
        if uart != 1 {
            // UART2 的波特率走 Timer2（`Uart2Init`），不进 UART1 初始化。
            return None;
        }
        p.baud
    }

    // ── 类型 ──

    fn scalar_ty(&mut self, ty: Ty) -> Option<Type> {
        match ty_of(ty) {
            Some(t) => Some(t),
            None => {
                self.diags.push(unsupported(format!(
                    "类型 `{}`（8051 本批只做 u8/u16/u32）",
                    ty_name(ty)
                )));
                None
            }
        }
    }
}

/// MIR 的标量类型 → 8051 IR 的类型；不支持返回 `None`。
///
/// `u32` **L1 支持**（变量/常量/赋值/`==`·`!=`/`+`·`-`/`as` 截断零扩展）。`i*`/`u64`/浮点
/// 仍然 `None`（各自要多字节有符号/64 位/浮点库，不是"慢慢都支持"）。
fn ty_of(ty: Ty) -> Option<Type> {
    match ty {
        Ty::U8 | Ty::Bool => Some(Type::U8),
        Ty::U16 => Some(Type::U16),
        Ty::U32 => Some(Type::U32),
        _ => None,
    }
}

fn size_of(t: Type) -> u8 {
    match t {
        Type::U8 => 8,
        Type::U16 => 16,
        Type::U32 => 32,
    }
}

/// `Periph.pin` → UART 号（STC8H：UART1 = P3.0/P3.1，UART2 = P3.6/P3.7；其它点名）。
///
/// 端口/位来自芯片包 `[pin.*]`；这里只认这两种配对（**不猜**：换引脚就是换芯片包事实，
/// 该在芯片包/下译里显式加，而不是"看着像就当日志口"）。
fn uart_number(pin: Option<(u8, u8)>) -> Option<u8> {
    match pin {
        Some((3, 0)) | Some((3, 1)) => Some(1),
        // **UART2**（task-182，手册 §16.1 印刷 p.549-550 的 S2_S 表）：
        // S2_S=0 ⇒ RxD2=P1.0 / TxD2=P1.1；S2_S=1 ⇒ P4.6 / P4.7。
        Some((1, 0)) | Some((1, 1)) | Some((4, 6)) | Some((4, 7)) => Some(2),
        // **UART3**（task-185）：S3_S=0 ⇒ RxD3=P0.0/TxD3=P0.1；1 ⇒ P5.0/P5.1
        //（§3.1.2 印刷 p.95-96、§16.1 印刷 p.549-550）。
        Some((0, 0)) | Some((0, 1)) | Some((5, 0)) | Some((5, 1)) => Some(3),
        // **UART4**：S4_S=0 ⇒ RxD4=P0.2/TxD4=P0.3；1 ⇒ P5.2/P5.3。
        Some((0, 2)) | Some((0, 3)) | Some((5, 2)) | Some((5, 3)) => Some(4),
        Some((3, 6)) | Some((3, 7)) => Some(2), // UART1 备用脚（S1_S=01）：本批未做，按 UART2 点名
        _ => Some(1), // 没绑引脚/其它引脚：按 UART1 处理，由 `finish_8051_build` 报告点名
    }
}

/// UART2 引脚组：`(TxD2, RxD2, S2_S)`。
type Uart2Pins = ((u8, u8), (u8, u8), u8);

/// UART2 的引脚组映射（手册 §16.1 印刷 p.549-550）：
/// S2_S=0 ⇒ TxD2=P1.1/RxD2=P1.0；S2_S=1 ⇒ TxD2=P4.7/RxD2=P4.6。
fn uart2_pins(pin: Option<(u8, u8)>) -> Option<Uart2Pins> {
    match pin {
        Some((1, 1)) => Some(((1, 1), (1, 0), 0)),
        Some((1, 0)) => Some(((1, 1), (1, 0), 0)),
        Some((4, 7)) => Some(((4, 7), (4, 6), 1)),
        Some((4, 6)) => Some(((4, 7), (4, 6), 1)),
        _ => None,
    }
}

/// UART3/4 引脚组：`(uart, TxD, RxD, Sx_S)`（手册 §3.1.2 印刷 p.95-96、§16.1 p.549-550）。
type Uart34Pins = (u8, (u8, u8), (u8, u8), u8);

fn uart34_pins(pin: Option<(u8, u8)>) -> Option<Uart34Pins> {
    match pin {
        // UART3：S3_S=0 ⇒ TxD3=P0.1/RxD3=P0.0；S3_S=1 ⇒ P5.1/P5.0。
        Some((0, 1)) => Some((3, (0, 1), (0, 0), 0)),
        Some((0, 0)) => Some((3, (0, 1), (0, 0), 0)),
        Some((5, 1)) => Some((3, (5, 1), (5, 0), 1)),
        Some((5, 0)) => Some((3, (5, 1), (5, 0), 1)),
        // UART4：S4_S=0 ⇒ TxD4=P0.3/RxD4=P0.2；S4_S=1 ⇒ P5.3/P5.2。
        Some((0, 3)) => Some((4, (0, 3), (0, 2), 0)),
        Some((0, 2)) => Some((4, (0, 3), (0, 2), 0)),
        Some((5, 3)) => Some((4, (5, 3), (5, 2), 1)),
        Some((5, 2)) => Some((4, (5, 3), (5, 2), 1)),
        _ => None,
    }
}

/// 值位置 `match` 的分支体 → 单个表达式。
///
/// MIR 里"要值的块"末尾那个表达式会变成 `[Stmt::Return(Some(e))]`（见
/// `zl-mir` 的 `arm_body`/`stmts_ret`）；这里也容忍不返回函数意义上的 `[Stmt::Expr(e)]`。
/// 更复杂的分支体（多语句/嵌套控制流）**不猜**：`uart_read_value` 会点名。
fn arm_value_expr(arm: &zl_mir::ir::Arm) -> Option<Expr> {
    match arm.body.as_slice() {
        [Stmt::Return(Some(e))] | [Stmt::Expr(e)] => Some(e.clone()),
        _ => None,
    }
}

/// 常量下标 → IR 下标（`u8` 能装就 `U8`，否则 `U16`；`lower` 已核对过越界）。
///
/// 为什么下标可能是 `U16`：数组长度上限由 XDATA（8192 B）决定，常量下标允许 > 255
/// （例如 `state.big[300]`）；**运行期**下标仍只收 u8（见 [`Lowerer::index_expr`]）。
fn const_index(i: usize) -> ir::Expr {
    if i <= 0xFF {
        ir::Expr::U8(i as u8)
    } else {
        ir::Expr::U16(i as u16)
    }
}

/// 某类型的 0 常量（`Let` 的占位初值：紧接着的 `if` 两个分支会各写一次真值）。
fn zero_of(t: Type) -> ir::Expr {
    match t {
        Type::U8 => ir::Expr::U8(0),
        Type::U16 => ir::Expr::U16(0),
        Type::U32 => ir::Expr::U32(0),
    }
}

fn ty_name(ty: Ty) -> &'static str {
    match ty {
        Ty::U8 => "u8",
        Ty::U16 => "u16",
        Ty::U32 => "u32",
        Ty::U64 => "u64",
        Ty::I8 => "i8",
        Ty::I16 => "i16",
        Ty::I32 => "i32",
        Ty::I64 => "i64",
        Ty::F32 => "f32",
        Ty::Bool => "bool",
        Ty::Void => "void",
        Ty::Error => "<error>",
        _ => "<复合类型>",
    }
}

fn expr_kind(e: &Expr) -> &'static str {
    match e {
        Expr::Const(..) => "常量",
        Expr::StateField(..) => "state 字段",
        Expr::Local(..) => "局部变量",
        Expr::ConstRef(..) => "命名常量",
        Expr::Bin(..) => "二元运算",
        Expr::Un(..) => "一元运算",
        Expr::Cast(..) | Expr::CastChecked(..) => "as",
        Expr::Call(..) => "函数调用",
        Expr::Intrinsic(..) => "内建调用",
        Expr::Field(..) => "记录字段",
        Expr::RecordLit(..) => "记录构造",
        Expr::Handle(..) => "外设句柄",
        Expr::Periph { .. } => "外设方法调用",
        Expr::If(..) => "if 表达式",
        Expr::Index { .. } => "下标",
        Expr::ArrayLit { .. } => "数组字面量",
        Expr::Variant { .. } => "变体构造",
        Expr::Match { .. } => "match",
        Expr::StrLit(..) => "字符串字面量",
        Expr::StrView { .. } => "字符串视图",
        Expr::BufCall { .. } => "Buf 方法",
        Expr::StrAsArray(..) => "str→数组",
    }
}

fn stmt_kind(s: &Stmt) -> &'static str {
    match s {
        Stmt::Bind { .. } => "bind",
        Stmt::Let { .. } => "let",
        Stmt::Assign { .. } => "赋值",
        Stmt::Expr(..) => "表达式语句",
        Stmt::If { .. } => "if",
        Stmt::While { .. } => "while",
        Stmt::ForRange { .. } => "for",
        Stmt::Break => "break",
        Stmt::Continue => "continue",
        Stmt::Loop { .. } => "loop",
        Stmt::Match { .. } => "match",
        Stmt::Critical(..) => "critical",
        Stmt::Assert(..) => "assert",
        Stmt::Dbg(..) => "dbg",
        Stmt::Panic(..) => "panic",
        Stmt::Return(..) => "return",
    }
}

fn target_kind(t: &AssignTarget) -> &'static str {
    match t {
        AssignTarget::StateField(..) => "state 字段",
        AssignTarget::StatePath { .. } => "state 字段路径",
        AssignTarget::LocalPath { .. } => "局部字段路径",
        AssignTarget::Local(..) => "局部变量",
        AssignTarget::Index { .. } => "下标",
        AssignTarget::BufIndex { .. } => "Buf 下标",
        AssignTarget::IndexPath { .. } => "下标路径",
    }
}

impl From<CgError> for Diagnostic {
    /// `CgError`（`emit` 的出口）→ 诊断：下译阶段把它转成 `E8002`。
    ///
    /// 为什么放在这里：`lower` 之后 `zl build` 会调 `compile`，那里的错误也要渲染成
    /// 同一种诊断；放一个 `From` 免得两个调用点各写一套。
    fn from(e: CgError) -> Self {
        unsupported(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    //! 下译本身的形状断言：**手搭 MIR**（不走 package 解析），逐条核 8051 IR 的形状。
    //!
    //! 端到端（真芯片包引脚 → `CPL P3.4`）在 `crates/zl/tests/mcs51_build.rs`。

    use super::*;
    use crate::regs;
    use zl_mir::ir::{Fn, Init, Periph, StateField, Task};

    /// UART1 外设（`periph console: Uart(baud = 115_200) on chip.p3_1` 的 MIR 形状）。
    fn uart_periph() -> Periph {
        Periph {
            name: "console".to_string(),
            prefix: String::new(),
            kind: "Uart".to_string(),
            pin: Some((3, 1)),
            active_low: false,
            open_drain: false,
            hz: None,
            baud: Some(115_200),
            spi_mode: None,
            i2c_hz: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        }
    }

    fn gpio_periph(name: &str, port: u8, bit: u8) -> Periph {
        Periph {
            name: name.to_string(),
            prefix: String::new(),
            kind: "Gpio.Output".to_string(),
            pin: Some((port, bit)),
            active_low: false,
            open_drain: false,
            hz: None,
            baud: None,
            spi_mode: None,
            i2c_hz: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        }
    }

    fn program_with(body: Vec<Stmt>) -> Program {
        Program {
            fns: vec![Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body,
            }],
            periphs: vec![gpio_periph("led", 3, 4)],
            ..Program::default()
        }
    }

    // ── 外设句柄形参 L1（task-125）──────────────────────────────────

    /// `fn drive(dev: Gpio.Output)` 被**两个不同 periph** 调用 ⇒ 两份无参实例，
    /// 各自的引脚位操作逐字节正确（`SETB P1.0` = D2 90 / `SETB P2.0` = D2 A0）。
    #[test]
    fn handle_param_monomorphizes_per_periph() {
        let mut p = program_with(vec![
            Stmt::Expr(Expr::Call(
                "drive".to_string(),
                vec![Expr::Handle("led".to_string())],
                Ty::Void,
            )),
            Stmt::Expr(Expr::Call(
                "drive".to_string(),
                vec![Expr::Handle("led2".to_string())],
                Ty::Void,
            )),
        ]);
        p.periphs.push(gpio_periph("led2", 2, 0));
        p.fns.push(Fn {
            name: "drive".to_string(),
            prefix: String::new(),
            params: vec![("dev".to_string(), Ty::Handle)],
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "dev".to_string(),
                kind: None,
                fake: None,
                method: "high".to_string(),
                args: vec![],
                ret: Ty::Void,
            })],
        });
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("句柄形参应能单态化下译");
        // 两份实例（按 periph 名排序：led < led2），形参已擦掉。
        let inst: Vec<&ir::Function> = ir
            .fns
            .iter()
            .filter(|f| f.name.starts_with("drive__h_"))
            .collect();
        assert_eq!(
            inst.len(),
            2,
            "应有两份实例：{:?}",
            ir.fns.iter().map(|f| &f.name).collect::<Vec<_>>()
        );
        assert_eq!(inst[0].name, "drive__h_led");
        assert_eq!(inst[1].name, "drive__h_led2");
        assert!(inst.iter().all(|f| f.params.is_empty()), "实例必须无参");
        // 实例体内的位操作落到各自引脚：led=P3.4（program_with 的默认）、led2=P2.0。
        assert!(
            matches!(
                &inst[0].body.as_slice(),
                [ir::Stmt::GpioWrite {
                    port: 3,
                    bit: 4,
                    ..
                }]
            ),
            "led 实例体不对：{:?}",
            inst[0].body
        );
        assert!(
            matches!(
                &inst[1].body.as_slice(),
                [ir::Stmt::GpioWrite {
                    port: 2,
                    bit: 0,
                    ..
                }]
            ),
            "led2 实例体不对：{:?}",
            inst[1].body
        );
        // 机器码逐字节：P3.4 = B4H ⇒ SETB B4 = D2 B4；P2.0 = A0H ⇒ SETB A0 = D2 A0。
        let img = crate::compile(&ir).expect("应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0xD2, 0xB4]),
            "缺少 `SETB P3.4`（led 实例）：{:02X?}",
            img.code
        );
        assert!(
            has(&[0xD2, 0xA0]),
            "缺少 `SETB P2.0`（led2 实例）：{:02X?}",
            img.code
        );
    }

    /// **L2a 多句柄形参**：`fn both(a, b: Gpio.Output)` 按调用点的**外设组合**单态化
    /// ⇒ 两种组合各一份实例（实例名按形参顺序拼），位操作逐字节对应。
    #[test]
    fn handle_param_multi_handle_combinations() {
        let mut p = program_with(vec![
            Stmt::Expr(Expr::Call(
                "both".to_string(),
                vec![
                    Expr::Handle("led".to_string()),
                    Expr::Handle("led2".to_string()),
                ],
                Ty::Void,
            )),
            Stmt::Expr(Expr::Call(
                "both".to_string(),
                vec![
                    Expr::Handle("led2".to_string()),
                    Expr::Handle("led".to_string()),
                ],
                Ty::Void,
            )),
        ]);
        p.periphs.push(gpio_periph("led2", 2, 0));
        p.fns.push(Fn {
            name: "both".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::Handle), ("b".to_string(), Ty::Handle)],
            ret: Ty::Void,
            body: vec![
                Stmt::Expr(Expr::Periph {
                    handle: "a".to_string(),
                    kind: None,
                    fake: None,
                    method: "high".to_string(),
                    args: vec![],
                    ret: Ty::Void,
                }),
                Stmt::Expr(Expr::Periph {
                    handle: "b".to_string(),
                    kind: None,
                    fake: None,
                    method: "high".to_string(),
                    args: vec![],
                    ret: Ty::Void,
                }),
            ],
        });
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("多句柄形参应能单态化");
        let names: Vec<&str> = ir
            .fns
            .iter()
            .map(|f| f.name.as_str())
            .filter(|n| n.starts_with("both__h_"))
            .collect();
        assert_eq!(
            names,
            vec!["both__h_led2_led", "both__h_led_led2"],
            "两个组合各一份、按实例名排序：{:?}",
            ir.fns.iter().map(|f| &f.name).collect::<Vec<_>>()
        );
        let inst_a = ir
            .fns
            .iter()
            .find(|f| f.name == "both__h_led_led2")
            .unwrap();
        assert!(
            matches!(
                &inst_a.body.as_slice(),
                [
                    ir::Stmt::GpioWrite {
                        port: 3,
                        bit: 4,
                        ..
                    },
                    ir::Stmt::GpioWrite {
                        port: 2,
                        bit: 0,
                        ..
                    }
                ]
            ),
            "{:?}",
            inst_a.body
        );
        let inst_b = ir
            .fns
            .iter()
            .find(|f| f.name == "both__h_led2_led")
            .unwrap();
        assert!(
            matches!(
                &inst_b.body.as_slice(),
                [
                    ir::Stmt::GpioWrite {
                        port: 2,
                        bit: 0,
                        ..
                    },
                    ir::Stmt::GpioWrite {
                        port: 3,
                        bit: 4,
                        ..
                    }
                ]
            ),
            "{:?}",
            inst_b.body
        );
        let img = crate::compile(&ir).expect("应能编码");
        let has = |seq: &[u8]| img.code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0xD2, 0xB4]) && has(&[0xD2, 0xA0]),
            "两组合的 SETB 位地址都要在"
        );
    }

    /// **L2b 值形参混用 + L2c 返回值**：实例保留值形参/返回类型，句柄形参被擦掉。
    #[test]
    fn handle_param_with_value_param_and_return() {
        let mut p = program_with(vec![
            Stmt::Let {
                name: "r".to_string(),
                ty: Ty::U8,
                value: Expr::Call(
                    "bump".to_string(),
                    vec![
                        Expr::Handle("led".to_string()),
                        Expr::Const(Const::Int(5), Ty::U8),
                    ],
                    Ty::U8,
                ),
            },
            Stmt::Expr(Expr::Periph {
                handle: "led".to_string(),
                kind: None,
                fake: None,
                method: "high".to_string(),
                args: vec![],
                ret: Ty::Void,
            }),
        ]);
        p.fns.push(Fn {
            name: "bump".to_string(),
            prefix: String::new(),
            params: vec![("dev".to_string(), Ty::Handle), ("n".to_string(), Ty::U8)],
            ret: Ty::U8,
            body: vec![
                Stmt::Expr(Expr::Periph {
                    handle: "dev".to_string(),
                    kind: None,
                    fake: None,
                    method: "high".to_string(),
                    args: vec![],
                    ret: Ty::Void,
                }),
                Stmt::Return(Some(Expr::Bin(
                    BinOp::Add,
                    Box::new(Expr::Local("n".to_string(), Ty::U8)),
                    Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                    Ty::U8,
                ))),
            ],
        });
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("L2b/L2c 应能下译");
        let inst = ir
            .fns
            .iter()
            .find(|f| f.name == "bump__h_led")
            .expect("应有 bump__h_led 实例");
        assert_eq!(inst.params.len(), 1, "只保留值形参：{:?}", inst.params);
        assert!(
            inst.params[0].name.ends_with("$n"),
            "值形参名：{}",
            inst.params[0].name
        );
        assert_eq!(inst.ret, Some(Type::U8), "返回类型保留");
        let img = crate::compile(&ir).expect("L2b/L2c 应能编码");
        assert!(
            img.code.windows(2).any(|w| w == [0xD2, 0xB4]),
            "实例体内 SETB P3.4"
        );
    }

    /// **L2d tasks 体内调用**：`every` 的任务体里调用句柄形参函数也被重写成实例。
    #[test]
    fn handle_param_in_task_body_is_rewritten() {
        let mut p = program_with(vec![]);
        p.tasks = vec![Task {
            name: "zl_task_1ms_0".to_string(),
            period_ms: 1,
            oneshot: false,
            body: vec![Stmt::Expr(Expr::Call(
                "drive".to_string(),
                vec![Expr::Handle("led".to_string())],
                Ty::Void,
            ))],
        }];
        p.fns.push(Fn {
            name: "drive".to_string(),
            prefix: String::new(),
            params: vec![("dev".to_string(), Ty::Handle)],
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "dev".to_string(),
                kind: None,
                fake: None,
                method: "high".to_string(),
                args: vec![],
                ret: Ty::Void,
            })],
        });
        let ir = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect("任务体应能下译");
        let timer = ir.timer0.expect("有 every 任务 ⇒ Timer0");
        assert!(
            ir.fns.iter().any(|f| f.name == "drive__h_led"),
            "任务体里的调用应产生 drive__h_led 实例"
        );
        fn has_call(body: &[ir::Stmt], name: &str) -> bool {
            body.iter().any(|s| match s {
                ir::Stmt::Call { name: n, .. } => n == name,
                ir::Stmt::If {
                    then, otherwise, ..
                } => has_call(then, name) || has_call(otherwise, name),
                _ => false,
            })
        }
        assert!(
            has_call(&timer.body, "drive__h_led"),
            "ISR 应调用实例：{:?}",
            timer.body
        );
    }

    /// 不支持的情形逐条 E8002 点名（递归 / 局部句柄实参 / main 带句柄形参）。
    #[test]
    fn handle_param_unsupported_shapes_are_named() {
        fn periph_call(handle: &str, method: &str) -> Expr {
            Expr::Periph {
                handle: handle.to_string(),
                kind: None,
                fake: None,
                method: method.to_string(),
                args: vec![],
                ret: Ty::Void,
            }
        }
        let target = LowerTarget { clock_hz: 0 };
        // ① 递归（f 调 f）
        let mut p = program_with(vec![]);
        p.fns.push(Fn {
            name: "rec".to_string(),
            prefix: String::new(),
            params: vec![("d".to_string(), Ty::Handle)],
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Call(
                "rec".to_string(),
                vec![Expr::Handle("led".to_string())],
                Ty::Void,
            ))],
        });
        let err = lower(&p, &target).expect_err("递归应被点名");
        assert!(err[0].message().contains("递归"), "{}", err[0].message());
        // ② 局部句柄实参（不是全局 periph 名）
        let p = program_with(vec![Stmt::Expr(Expr::Call(
            "drive".to_string(),
            vec![Expr::Local("x".to_string(), Ty::Handle)],
            Ty::Void,
        ))]);
        let mut p = p;
        p.fns.push(Fn {
            name: "drive".to_string(),
            prefix: String::new(),
            params: vec![("dev".to_string(), Ty::Handle)],
            ret: Ty::Void,
            body: vec![Stmt::Expr(periph_call("dev", "high"))],
        });
        let err = lower(&p, &target).expect_err("局部句柄实参应被点名");
        assert!(
            err[0].message().contains("全局外设"),
            "{}",
            err[0].message()
        );
        // ③ main 带句柄形参
        let mut p = program_with(vec![]);
        if let Some(m) = p.fns.iter_mut().find(|f| f.name == "main") {
            m.params = vec![("dev".to_string(), Ty::Handle)];
        }
        let err = lower(&p, &target).expect_err("main 带句柄形参应被点名");
        assert!(
            err.iter().any(|d| d.message().contains("main")),
            "{:?}",
            err
        );
    }

    fn gpio_call(method: &str, args: Vec<Expr>) -> Expr {
        Expr::Periph {
            handle: "led".to_string(),
            kind: None,
            fake: None,
            method: method.to_string(),
            args,
            ret: Ty::Void,
        }
    }

    #[test]
    fn gpio_high_low_toggle_lower_to_the_right_forms() {
        let p = program_with(vec![
            Stmt::Expr(gpio_call("high", vec![])),
            Stmt::Expr(gpio_call("low", vec![])),
            Stmt::Expr(gpio_call("toggle", vec![])),
        ]);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译");
        assert_eq!(
            ir.main,
            vec![
                ir::Stmt::GpioWrite {
                    port: 3,
                    bit: 4,
                    value: ir::Expr::U8(1)
                },
                ir::Stmt::GpioWrite {
                    port: 3,
                    bit: 4,
                    value: ir::Expr::U8(0)
                },
                ir::Stmt::GpioToggle { port: 3, bit: 4 },
            ]
        );
        assert!(ir.globals.is_empty(), "GPIO-only 程序不该占变量");
        assert!(ir.timer0.is_none());
        // **不需要时钟**：GPIO-only 程序 clock 0 也编（`emit` 那边同一条判据）
        assert_eq!(ir.clock_hz, 0);
        assert!(
            crate::compile(&ir).is_ok(),
            "GPIO-only、无时钟也要能出机器码"
        );
    }

    #[test]
    fn state_let_and_while_lower_to_the_8051_shapes() {
        let mut p = program_with(vec![
            Stmt::Let {
                name: "i".to_string(),
                ty: Ty::U16,
                value: Expr::Const(Const::Int(0), Ty::U16),
            },
            Stmt::While {
                cond: Expr::Bin(
                    BinOp::Lt,
                    Box::new(Expr::Local("i".to_string(), Ty::U16)),
                    Box::new(Expr::Const(Const::Int(10), Ty::U16)),
                    Ty::Bool,
                ),
                body: vec![
                    Stmt::Assign {
                        target: AssignTarget::Local("i".to_string()),
                        value: Expr::Bin(
                            BinOp::Add,
                            Box::new(Expr::Local("i".to_string(), Ty::U16)),
                            Box::new(Expr::Const(Const::Int(1), Ty::U16)),
                            Ty::U16,
                        ),
                    },
                    Stmt::Expr(gpio_call("toggle", vec![])),
                ],
            },
            Stmt::Loop {
                body: vec![Stmt::Expr(gpio_call("high", vec![]))],
            },
        ]);
        p.state = vec![StateField {
            name: "n".to_string(),
            ty: Ty::U8,
            init: Init::Scalar(Const::Int(0)),
        }];
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译");
        // 变量：state 前缀化 ＋ let 局部变量
        let names: Vec<(&str, Type)> = ir.globals.iter().map(|g| (g.name.as_str(), g.ty)).collect();
        assert!(names.contains(&("state_n", Type::U8)), "{names:?}");
        assert!(names.contains(&("i", Type::U16)), "{names:?}");
        // while 条件：i < 10（U16 常量）
        let ir::Stmt::While { cond, body } = &ir.main[1] else {
            panic!("第二条语句应当是 while：{:?}", ir.main);
        };
        assert_eq!(cond.op, Cmp::Lt);
        assert_eq!(cond.left, ir::Expr::Var("i".to_string()));
        assert_eq!(cond.right, ir::Expr::U16(10));
        assert!(matches!(body[0], ir::Stmt::Assign { .. }));
        // loop → LoopForever
        assert!(matches!(ir.main[2], ir::Stmt::LoopForever { .. }));
    }

    fn input_periph(name: &str, port: u8, bit: u8) -> Periph {
        Periph {
            name: name.to_string(),
            prefix: String::new(),
            kind: "Gpio.Input".to_string(),
            pin: Some((port, bit)),
            active_low: false,
            open_drain: false,
            hz: None,
            baud: None,
            spi_mode: None,
            i2c_hz: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        }
    }

    #[test]
    fn gpio_input_is_high_and_low_lower_to_a_pin_read() {
        // `if btn.is_high() { led.high() } else { led.low() }` ⇒ Cond{GpioBit{P3.2} != 0}
        let mut p = program_with(vec![Stmt::If {
            cond: Expr::Periph {
                handle: "btn".to_string(),
                kind: None,
                fake: None,
                method: "is_high".to_string(),
                args: Vec::new(),
                ret: Ty::Bool,
            },
            then: vec![Stmt::Expr(gpio_call("high", vec![]))],
            els: vec![Stmt::Expr(gpio_call("low", vec![]))],
        }]);
        p.periphs.push(input_periph("btn", 3, 2));
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译");
        // L2 起：先把输入脚配成高阻输入（§10 印刷 p.324 / §10.1.2 p.327），再跑用户语句。
        assert_eq!(
            ir.main[0],
            ir::Stmt::PortMode {
                port: 3,
                bit: 2,
                mode: ir::IoMode::HighZ
            }
        );
        let ir::Stmt::If { cond, .. } = &ir.main[1] else {
            panic!("第二条应是 if：{:?}", ir.main);
        };
        assert_eq!(
            cond,
            &ir::Cond {
                left: ir::Expr::GpioBit { port: 3, bit: 2 },
                op: Cmp::Ne,
                right: ir::Expr::U8(0),
            }
        );
        // 真出机器码，且含 `MOV C, bit`（A2 B2）、`CLR A`（E4）、`RLC A`（33）
        let img = crate::compile(&ir).expect("读引脚应能编码");
        let code = &img.code;
        let has = |seq: &[u8]| code.windows(seq.len()).any(|w| w == seq);
        assert!(
            has(&[0xA2, 0xB2]),
            "应有 `MOV C, P3.2`（A2 B2）：{code:02X?}"
        );
        assert!(
            has(&[0xE4, 0x33]),
            "应有 `CLR A; RLC A`（E4 33）：{code:02X?}"
        );
    }

    #[test]
    fn gpio_input_is_low_lowers_to_inverted_pin_read() {
        // `let v = btn.is_low()` ⇒ `1 - GpioBit`（active_low=false 时 is_low = !物理电平）
        let mut p = program_with(vec![Stmt::Let {
            name: "v".to_string(),
            ty: Ty::Bool,
            value: Expr::Periph {
                handle: "btn".to_string(),
                kind: None,
                fake: None,
                method: "is_low".to_string(),
                args: Vec::new(),
                ret: Ty::Bool,
            },
        }]);
        p.periphs.push(input_periph("btn", 3, 2));
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译");
        let ir::Stmt::Let { init, .. } = &ir.main[1] else {
            panic!("第二条应是 let：{:?}", ir.main);
        };
        assert_eq!(
            init,
            &ir::Expr::Sub(
                Box::new(ir::Expr::U8(1)),
                Box::new(ir::Expr::GpioBit { port: 3, bit: 2 })
            )
        );
        crate::compile(&ir).expect("取反读引脚应能编码");
    }

    #[test]
    fn gpio_input_active_low_flips_the_polarity() {
        // `active_low = true` 的输入：`is_high()` 应判**物理低**（`Eq 0`）
        let mut p = program_with(vec![Stmt::If {
            cond: Expr::Periph {
                handle: "btn".to_string(),
                kind: None,
                fake: None,
                method: "is_high".to_string(),
                args: Vec::new(),
                ret: Ty::Bool,
            },
            then: vec![],
            els: vec![],
        }]);
        let mut btn = input_periph("btn", 3, 2);
        btn.active_low = true;
        p.periphs.push(btn);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译");
        let ir::Stmt::If { cond, .. } = &ir.main[1] else {
            panic!("第二条应是 if：{:?}", ir.main);
        };
        assert_eq!(cond.op, Cmp::Eq, "active_low 的 is_high 应变成 `== 0`");
    }

    #[test]
    fn gpio_input_on_an_output_handle_is_named() {
        // 句柄是 `Gpio.Output` 却调 `is_high()` ⇒ 点名
        let mut p = program_with(vec![Stmt::Let {
            name: "v".to_string(),
            ty: Ty::Bool,
            value: Expr::Periph {
                handle: "led".to_string(),
                kind: None,
                fake: None,
                method: "is_high".to_string(),
                args: Vec::new(),
                ret: Ty::Bool,
            },
        }]);
        p.periphs.push(gpio_periph("led", 3, 4));
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("输出句柄读电平应点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("读引脚只认"), "{msg}");
    }

    #[test]
    fn for_range_lowers_to_two_lets_and_a_while() {
        // `for i in 0u8..3u8 { toggle }` ⇒ let i=0; let __zl_for_hi_N=3; while i < hi { toggle; i = i + 1 }
        let body = vec![Stmt::Expr(gpio_call("toggle", vec![]))];
        let p = program_with(vec![Stmt::ForRange {
            name: "i".to_string(),
            lo: Expr::Const(Const::Int(0), Ty::U8),
            hi: Expr::Const(Const::Int(3), Ty::U8),
            body,
        }]);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译");
        assert_eq!(ir.main.len(), 3, "下沉成三条语句：{:?}", ir.main);
        let ir::Stmt::Let { name, ty, init } = &ir.main[0] else {
            panic!("第一条应是 let i：{:?}", ir.main);
        };
        assert_eq!((name.as_str(), *ty), ("i", Type::U8));
        assert_eq!(*init, ir::Expr::U8(0));
        let ir::Stmt::Let {
            name: hi_name,
            ty: hi_ty,
            init: hi_init,
        } = &ir.main[1]
        else {
            panic!("第二条应是上界临时变量：{:?}", ir.main);
        };
        assert_eq!(*hi_ty, Type::U8);
        assert_eq!(*hi_init, ir::Expr::U8(3));
        assert!(hi_name.starts_with("__zl_for_hi_"), "{hi_name}");
        let ir::Stmt::While { cond, body } = &ir.main[2] else {
            panic!("第三条应是 while：{:?}", ir.main);
        };
        assert_eq!(cond.op, Cmp::Lt);
        assert_eq!(cond.left, ir::Expr::Var("i".to_string()));
        assert_eq!(cond.right, ir::Expr::Var(hi_name.clone()));
        assert_eq!(
            body.len(),
            3,
            "循环体 = 原 body ＋ continue 落点标记 ＋ 末尾的 i = i + 1：{body:?}"
        );
        // 倒数第二是 `ContinueTarget`、最后是增量：`continue` 落到标记处 ⇒ 增量一定执行。
        assert_eq!(body[1], ir::Stmt::ContinueTarget, "{body:?}");
        assert_eq!(
            body[2],
            ir::Stmt::Assign {
                name: "i".to_string(),
                value: ir::Expr::Add(
                    Box::new(ir::Expr::Var("i".to_string())),
                    Box::new(ir::Expr::U8(1)),
                ),
            }
        );
        // 两个变量都进了全局（静态分配），名字不冲突
        let names: Vec<&str> = ir.globals.iter().map(|g| g.name.as_str()).collect();
        assert!(
            names.contains(&"i") && names.contains(&hi_name.as_str()),
            "{names:?}"
        );
        // 能真的出机器码
        crate::compile(&ir).expect("for 下沉后的 IR 应能编");
    }

    /// `i < n`（u8）——循环条件/分支条件的公共构造。
    fn lt_u8(var: &str, n: i128) -> Expr {
        Expr::Bin(
            BinOp::Lt,
            Box::new(Expr::Local(var.to_string(), Ty::U8)),
            Box::new(Expr::Const(Const::Int(n), Ty::U8)),
            Ty::Bool,
        )
    }

    /// `i = i + 1`（u8）——for 下沉出来的增量语句的形状。
    fn inc_u8(var: &str) -> ir::Stmt {
        ir::Stmt::Assign {
            name: var.to_string(),
            value: ir::Expr::Add(
                Box::new(ir::Expr::Var(var.to_string())),
                Box::new(ir::Expr::U8(1)),
            ),
        }
    }

    /// `break` / `continue` 下译成 IR 的显式语句（不是"传标签"的形状）。
    #[test]
    fn break_and_continue_lower_to_explicit_ir_statements() {
        let p = program_with(vec![
            Stmt::Let {
                name: "i".to_string(),
                ty: Ty::U8,
                value: Expr::Const(Const::Int(0), Ty::U8),
            },
            Stmt::While {
                cond: lt_u8("i", 10),
                body: vec![
                    Stmt::If {
                        cond: lt_u8("i", 3),
                        then: vec![Stmt::Break],
                        els: vec![],
                    },
                    Stmt::If {
                        cond: lt_u8("i", 5),
                        then: vec![Stmt::Continue],
                        els: vec![],
                    },
                    Stmt::Assign {
                        target: AssignTarget::Local("i".to_string()),
                        value: Expr::Bin(
                            BinOp::Add,
                            Box::new(Expr::Local("i".to_string(), Ty::U8)),
                            Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                            Ty::U8,
                        ),
                    },
                ],
            },
        ]);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译");
        let ir::Stmt::While { body, .. } = &ir.main[1] else {
            panic!("第二条应为 while：{:?}", ir.main);
        };
        let ir::Stmt::If { then, .. } = &body[0] else {
            panic!("第一条应是 if：{body:?}");
        };
        assert_eq!(then, &vec![ir::Stmt::Break], "break 应原样进 IR");
        let ir::Stmt::If { then, .. } = &body[1] else {
            panic!("第二条应是 if：{body:?}");
        };
        assert_eq!(then, &vec![ir::Stmt::Continue], "continue 应原样进 IR");
        // 普通 `while` **不插** continue 落点标记（continue 回条件处即可）。
        assert!(
            !body.iter().any(|s| matches!(s, ir::Stmt::ContinueTarget)),
            "普通 while 不该有 ContinueTarget：{body:?}"
        );
        // 能真的出机器码（IR 自洽）
        crate::compile(&ir).expect("break/continue 的 IR 应能编");
    }

    /// `break` / `continue` 不在循环里 ⇒ `lower` 自己点名（HIR 之外的双保险）。
    #[test]
    fn break_and_continue_outside_a_loop_are_named() {
        for (stmt, want) in [(Stmt::Break, "break"), (Stmt::Continue, "continue")] {
            let p = program_with(vec![stmt]);
            let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("循环外应点名");
            let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
            assert!(msg.contains(want) && msg.contains("循环"), "{msg}");
            assert!(e.iter().all(|d| d.code() == "E8002"));
        }
    }

    /// **`for` 里的 `continue` 仍执行递增步**（`docs/14-gaps-decisions.md:243`）：
    /// IR 形状上就是"`ContinueTarget` 紧挨在增量语句之前"。
    #[test]
    fn for_continue_target_sits_right_before_the_increment() {
        let p = program_with(vec![Stmt::ForRange {
            name: "i".to_string(),
            lo: Expr::Const(Const::Int(0), Ty::U8),
            hi: Expr::Const(Const::Int(3), Ty::U8),
            body: vec![Stmt::If {
                cond: lt_u8("i", 1),
                then: vec![Stmt::Continue],
                els: vec![],
            }],
        }]);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译");
        let ir::Stmt::While { body, .. } = &ir.main[2] else {
            panic!("第三条应是 while：{:?}", ir.main);
        };
        let targets: Vec<usize> = body
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!(s, ir::Stmt::ContinueTarget))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(
            targets.len(),
            1,
            "每处 for 只该有一个 continue 落点：{body:?}"
        );
        let marker = targets[0];
        assert_eq!(
            body[marker + 1],
            inc_u8("i"),
            "continue 落点必须在增量语句**之前**（否则会跳过递增步）：{body:?}"
        );
        assert_eq!(
            body.last(),
            Some(&inc_u8("i")),
            "增量仍是循环体最后一条：{body:?}"
        );
        crate::compile(&ir).expect("for+continue 的 IR 应能编");
    }

    /// 嵌套循环：每个 `for` 各自一个 continue 落点；`break`/`continue` 不带任何标签
    /// （由 `emit` 的循环栈决定最近一层）。
    #[test]
    fn nested_loops_each_get_their_own_continue_target() {
        let p = program_with(vec![Stmt::ForRange {
            name: "i".to_string(),
            lo: Expr::Const(Const::Int(0), Ty::U8),
            hi: Expr::Const(Const::Int(3), Ty::U8),
            body: vec![
                Stmt::ForRange {
                    name: "j".to_string(),
                    lo: Expr::Const(Const::Int(0), Ty::U8),
                    hi: Expr::Const(Const::Int(2), Ty::U8),
                    body: vec![Stmt::Break, Stmt::Continue],
                },
                Stmt::Break,
            ],
        }]);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译");
        let ir::Stmt::While { body: outer, .. } = &ir.main[2] else {
            panic!("外层应是 while：{:?}", ir.main);
        };
        // 外层：内层 for 下沉出的 3 条语句 ＋ 一个 Break ＋ ContinueTarget ＋ 增量
        let markers: Vec<usize> = outer
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!(s, ir::Stmt::ContinueTarget))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(markers.len(), 1, "外层只有一个落点：{outer:?}");
        assert_eq!(outer[markers[0] + 1], inc_u8("i"));
        assert_eq!(outer.last(), Some(&inc_u8("i")));
        // 内层 While：Break/Continue 原样保留，自己的落点在增量前
        let ir::Stmt::While { body: inner, .. } = &outer[2] else {
            panic!("外层第 1..3 条里应有内层 while：{outer:?}");
        };
        assert_eq!(inner[0], ir::Stmt::Break);
        assert_eq!(inner[1], ir::Stmt::Continue);
        let inner_markers: Vec<usize> = inner
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!(s, ir::Stmt::ContinueTarget))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(inner_markers.len(), 1, "内层只有一个落点：{inner:?}");
        assert_eq!(inner[inner_markers[0] + 1], inc_u8("j"));
        crate::compile(&ir).expect("嵌套循环的 IR 应能编");
    }

    /// **u32（L1）IR 形状**：常量 → `Expr::U32`、`as` 改宽度 → `Expr::Cast`、加减 → `Add`/`Sub`。
    #[test]
    fn u32_lowers_to_u32_literals_cast_and_arithmetic() {
        let mut p = program_with(vec![
            Stmt::Let {
                name: "a".to_string(),
                ty: Ty::U32,
                value: Expr::Const(Const::Int(0x1234_5678), Ty::U32),
            },
            Stmt::Let {
                name: "b".to_string(),
                ty: Ty::U32,
                value: Expr::Bin(
                    BinOp::Add,
                    Box::new(Expr::Local("a".to_string(), Ty::U32)),
                    Box::new(Expr::Const(Const::Int(3), Ty::U32)),
                    Ty::U32,
                ),
            },
            Stmt::Let {
                name: "narrow".to_string(),
                ty: Ty::U16,
                value: Expr::Cast(Box::new(Expr::Local("b".to_string(), Ty::U32)), Ty::U16),
            },
            Stmt::Let {
                name: "wide".to_string(),
                ty: Ty::U32,
                value: Expr::Cast(
                    Box::new(Expr::Local("narrow".to_string(), Ty::U16)),
                    Ty::U32,
                ),
            },
        ]);
        p.state = vec![StateField {
            name: "acc".to_string(),
            ty: Ty::U32,
            init: Init::Scalar(Const::Int(0)),
        }];
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("u32 应当能下译");
        // state 字段 u32 → 4 B 全局
        let acc = ir
            .globals
            .iter()
            .find(|g| g.name == "state_acc")
            .expect("state_acc");
        assert_eq!(acc.ty, Type::U32);
        let ir::Stmt::Let { init, .. } = &ir.main[0] else {
            panic!("第一条应是 let a：{:?}", ir.main);
        };
        assert_eq!(*init, ir::Expr::U32(0x1234_5678), "u32 常量原样进 IR");
        let ir::Stmt::Let {
            init: ir::Expr::Add(a, b),
            ..
        } = &ir.main[1]
        else {
            panic!("第二条应是 u32 加法：{:?}", ir.main);
        };
        assert_eq!(**a, ir::Expr::Var("a".to_string()));
        assert_eq!(**b, ir::Expr::U32(3));
        let ir::Stmt::Let {
            init: ir::Expr::Cast(inner, to),
            ..
        } = &ir.main[2]
        else {
            panic!("第三条应是 `as u16`（窄化）：{:?}", ir.main);
        };
        assert_eq!(**inner, ir::Expr::Var("b".to_string()));
        assert_eq!(*to, Type::U16);
        let ir::Stmt::Let {
            init: ir::Expr::Cast(_, to),
            ..
        } = &ir.main[3]
        else {
            panic!("第四条应是 `as u32`（宽化）：{:?}", ir.main);
        };
        assert_eq!(*to, Type::U32);
        crate::compile(&ir).expect("u32 IR 应能出机器码");
    }

    /// u32 常量范围：`0..=2^32−1`；越界/负数**点名**（MIR 里是 i128，不能悄悄截断）。
    #[test]
    fn u32_constant_range_is_named() {
        for (v, want) in [(i128::from(u32::MAX) + 1, "2^32"), (-1i128, "负数")] {
            let p = program_with(vec![Stmt::Let {
                name: "x".to_string(),
                ty: Ty::U32,
                value: Expr::Const(Const::Int(v), Ty::U32),
            }]);
            let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("越界常量应点名");
            let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
            assert!(msg.contains(want), "诊断要点名 `{want}`：{msg}");
            assert!(e.iter().all(|d| d.code() == "E8002"));
        }
    }

    /// **L1.5/L3a/L3b**：u32 顺序比较 → `Cond`、`*`/`*%` → `Expr::Mul`、`/`/`%` → `Expr::Div`/`Rem`；
    /// 饱和/检查档仍点名，**常量 0 除数**按 ZL 规范点名（`docs/03:140`）。
    #[test]
    fn u32_order_compares_and_mul_lower_while_saturating_and_const_div_zero_are_named() {
        // L1.5：u32 的顺序比较下译成 `Cond{op: Lt, 两边 u32 Var}`（不再点名）。
        let mut p = program_with(vec![
            Stmt::Let {
                name: "a".to_string(),
                ty: Ty::U32,
                value: Expr::Const(Const::Int(1), Ty::U32),
            },
            Stmt::Let {
                name: "b".to_string(),
                ty: Ty::U32,
                value: Expr::Const(Const::Int(2), Ty::U32),
            },
            Stmt::If {
                cond: Expr::Bin(
                    BinOp::Lt,
                    Box::new(Expr::Local("a".to_string(), Ty::U32)),
                    Box::new(Expr::Local("b".to_string(), Ty::U32)),
                    Ty::Bool,
                ),
                then: vec![],
                els: vec![],
            },
        ]);
        p.periphs.clear();
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("u32 `<` 应能下译");
        let ir::Stmt::If { cond, .. } = &ir.main[2] else {
            panic!("第三条应是 if：{:?}", ir.main);
        };
        assert_eq!(cond.op, Cmp::Lt);
        assert_eq!(cond.left, ir::Expr::Var("a".to_string()));
        assert_eq!(cond.right, ir::Expr::Var("b".to_string()));

        // L3a：`*` / `*%` 都下译成 `Expr::Mul`（模 2^32 回绕）。
        for op in [BinOp::Mul, BinOp::MulWrap] {
            let p = program_with(vec![Stmt::Let {
                name: "m".to_string(),
                ty: Ty::U32,
                value: Expr::Bin(
                    op,
                    Box::new(Expr::Const(Const::Int(2), Ty::U32)),
                    Box::new(Expr::Const(Const::Int(3), Ty::U32)),
                    Ty::U32,
                ),
            }]);
            let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("u32 乘法应能下译");
            assert!(
                matches!(
                    &ir.main[0],
                    ir::Stmt::Let {
                        init: ir::Expr::Mul(..),
                        ..
                    }
                ),
                "`{}` 应下译成 Expr::Mul：{:?}",
                op.c_op(),
                ir.main
            );
        }

        // L3b：`/` 与 `%` 下译成 `Expr::Div` / `Expr::Rem`（非零除数）。
        for op in [BinOp::Div, BinOp::Rem] {
            let p = program_with(vec![Stmt::Let {
                name: "q".to_string(),
                ty: Ty::U32,
                value: Expr::Bin(
                    op,
                    Box::new(Expr::Const(Const::Int(7), Ty::U32)),
                    Box::new(Expr::Const(Const::Int(2), Ty::U32)),
                    Ty::U32,
                ),
            }]);
            let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("非零常量除数应能下译");
            let want_div = op == BinOp::Div;
            let ok = match &ir.main[0] {
                ir::Stmt::Let {
                    init: ir::Expr::Div(..),
                    ..
                } => want_div,
                ir::Stmt::Let {
                    init: ir::Expr::Rem(..),
                    ..
                } => !want_div,
                other => panic!("`{}` 应下译成 Div/Rem：{other:?}", op.c_op()),
            };
            assert!(ok, "`{}` 下译成了错误的变体：{:?}", op.c_op(), ir.main);
        }

        // 常量 0 除数 ⇒ 编译错误（`docs/03:140`/`docs/04:111`），不是静默 0。
        for op in [BinOp::Div, BinOp::Rem] {
            let p = program_with(vec![Stmt::Let {
                name: "q".to_string(),
                ty: Ty::U8,
                value: Expr::Bin(
                    op,
                    Box::new(Expr::Const(Const::Int(7), Ty::U8)),
                    Box::new(Expr::Const(Const::Int(0), Ty::U8)),
                    Ty::U8,
                ),
            }]);
            let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("常量除零应点名");
            let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
            assert!(msg.contains("除零"), "{msg}");
            assert!(e.iter().all(|d| d.code() == "E8002"), "{msg}");
        }

        // 饱和/检查档仍点名（不冒充 saturating/checked）。
        let p = program_with(vec![Stmt::Let {
            name: "s".to_string(),
            ty: Ty::U32,
            value: Expr::Bin(
                BinOp::MulSat,
                Box::new(Expr::Const(Const::Int(2), Ty::U32)),
                Box::new(Expr::Const(Const::Int(3), Ty::U32)),
                Ty::U32,
            ),
        }]);
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("饱和乘法应点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("饱和"), "{msg}");
    }

    /// **L1.5：u32 界的 `for` 打通**——下沉成 `u32` 的 2 条 `Let` ＋ 1 条 `While`，
    /// 条件 `i < hi` 是 u32 比较（emit 侧走 4 字节借位链），增量是 `i = i + 1u32`。
    #[test]
    fn u32_for_range_lowers_to_a_u32_while() {
        let p = program_with(vec![Stmt::ForRange {
            name: "i".to_string(),
            lo: Expr::Const(Const::Int(0), Ty::U32),
            hi: Expr::Const(Const::Int(3), Ty::U32),
            body: vec![],
        }]);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("u32 界应当能下译");
        let ir::Stmt::Let { name, ty, .. } = &ir.main[0] else {
            panic!("第一条应是 let i：{:?}", ir.main);
        };
        assert_eq!((name.as_str(), *ty), ("i", Type::U32));
        let ir::Stmt::Let { ty: hi_ty, .. } = &ir.main[1] else {
            panic!("第二条应是上界变量：{:?}", ir.main);
        };
        assert_eq!(*hi_ty, Type::U32);
        let ir::Stmt::While { cond, body } = &ir.main[2] else {
            panic!("第三条应是 while：{:?}", ir.main);
        };
        assert_eq!(cond.op, Cmp::Lt, "for 的条件是 i < hi");
        assert_eq!(
            body.last(),
            Some(&ir::Stmt::Assign {
                name: "i".to_string(),
                value: ir::Expr::Add(
                    Box::new(ir::Expr::Var("i".to_string())),
                    Box::new(ir::Expr::U32(1)),
                ),
            }),
            "增量必须是 u32 的 `i + 1`：{body:?}"
        );
        crate::compile(&ir).expect("u32 for 下沉后的 IR 应能出机器码");
    }

    #[test]
    fn for_range_mixed_bounds_are_named() {
        // 混宽（u8 界 / u16 界）点名；u8/u16/u32 三种都必须两边同宽。
        for (lo, hi, want) in [(Ty::U8, Ty::U16, "同宽"), (Ty::U16, Ty::U32, "同宽")] {
            let p = program_with(vec![Stmt::ForRange {
                name: "i".to_string(),
                lo: Expr::Const(Const::Int(0), lo),
                hi: Expr::Const(Const::Int(3), hi),
                body: vec![],
            }]);
            let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("混宽界应当点名");
            let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
            assert!(msg.contains(want), "{msg}");
        }
    }

    /// **L4：`console.write(<标量整数>)` → `ConsoleWriteDec`**（u8/u16/u32），非整数实参点名。
    ///
    /// **重要边界**：HIR 目前把 `Uart.write` 的实参收紧为 `u8[]`/`str`（`console.write(3u32)`
    /// 会在 HIR 报 `E3001 期望 u8[]`），所以这条映射今天**从源码到不了** —— 见
    /// `crates/zl/tests/mcs51_build.rs` 的 `mcs51_build_names_decimal_print_source_gap`。
    /// 这里保证"后端这一层"的映射是对的：一旦 HIR 放行整数（或接 `Buf.write_u32`），
    /// 8051 直接就能打印。
    #[test]
    fn scalar_console_write_lowers_to_console_write_dec() {
        for ty in [Ty::U8, Ty::U16, Ty::U32] {
            let mut p = program_with(vec![
                Stmt::Let {
                    name: "n".to_string(),
                    ty,
                    value: Expr::Const(Const::Int(7), ty),
                },
                Stmt::Expr(Expr::Periph {
                    handle: "console".to_string(),
                    kind: Some("Uart".to_string()),
                    fake: None,
                    method: "write".to_string(),
                    args: vec![Expr::Local("n".to_string(), ty)],
                    ret: Ty::Void,
                }),
            ]);
            p.periphs = vec![uart_periph()];
            let ir = lower(
                &p,
                &LowerTarget {
                    clock_hz: 24_000_000,
                },
            )
            .expect("标量整数 write 应能下译");
            assert_eq!(
                ir.main[1],
                ir::Stmt::ConsoleWriteDec {
                    uart: 1,
                    value: ir::Expr::Var("n".to_string()),
                    tx: None,
                },
                "{ty:?} 的 `console.write(n)` 应下译成 ConsoleWriteDec：{:?}",
                ir.main
            );
        }
        // 非整数实参仍点名（不产半成品）。
        let mut p = program_with(vec![Stmt::Expr(Expr::Periph {
            handle: "console".to_string(),
            kind: Some("Uart".to_string()),
            fake: None,
            method: "write".to_string(),
            args: vec![Expr::Const(Const::Bool(true), Ty::Bool)],
            ret: Ty::Void,
        })]);
        p.periphs = vec![uart_periph()];
        let e = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect_err("bool 实参应点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("十进制打印"), "{msg}");
    }

    #[test]
    fn unsupported_types_and_recursive_functions_are_named() {
        // i32 state：u32 自本轮起是 L1 支持，有符号类型仍点名
        let mut p = program_with(vec![]);
        p.state = vec![StateField {
            name: "r".to_string(),
            ty: Ty::I32,
            init: Init::Scalar(Const::Int(0)),
        }];
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("i32 应当被点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("i32"), "{msg}");
        assert!(e.iter().all(|d| d.code() == "E8002"));

        // 递归（直接）：8051 没有栈帧/重入 ⇒ 必须点名
        let mut p = program_with(vec![]);
        p.fns.push(Fn {
            name: "helper".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Call(
                "helper".to_string(),
                Vec::new(),
                Ty::Void,
            ))],
        });
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("递归应当被点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(
            msg.contains("递归") && msg.contains("helper"),
            "诊断要点名递归/可重入调用：{msg}"
        );
    }

    #[test]
    fn every_needs_a_clock_and_must_fit_the_16_bit_reload() {
        let mut p = program_with(vec![]);
        p.tasks = vec![Task {
            name: "zl_task_1ms_0".to_string(),
            period_ms: 1,
            oneshot: false,
            body: vec![Stmt::Expr(gpio_call("toggle", vec![]))],
        }];
        // 没有板级时钟 ⇒ 点名
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("缺时钟应当被点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("[clock]"), "{msg}");

        // 24 MHz / 1T：上限 ≈ 2730 µs ⇒ 1 ms 能装下，500 ms 不能
        let ir = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect("1 ms 应当能下译");
        assert_eq!(ir.timer0.as_ref().map(|t| t.period_us), Some(1000));
        assert_eq!(
            ir.timer0.as_ref().map(|t| t.body.clone()),
            Some(vec![ir::Stmt::GpioToggle { port: 3, bit: 4 }])
        );
        p.tasks[0].period_ms = 500;
        let e = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect_err("500 ms 应当被点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("16 位重装上限"), "{msg}");
    }

    // ─────────────────── L1 UART 接收（`match console.read()`） / L2 I/O 模式 ───────────────────

    /// 通用 GPIO 外设夹具（种类可指定；`gpio_periph` 只有 `Gpio.Output`）。
    fn gpio_kind(name: &str, kind: &str, port: u8, bit: u8) -> Periph {
        let mut p = gpio_periph(name, port, bit);
        p.kind = kind.to_string();
        p
    }

    /// `console.read()` 的 MIR 形状（`Expr::Periph`；返回值是内建联合，但 8051 下译只看
    /// 判别式形状，不读 `ret`——所以夹具里给 `Ty::Void`）。
    fn uart_read_call() -> Expr {
        Expr::Periph {
            handle: "console".to_string(),
            kind: None,
            fake: None,
            method: "read".to_string(),
            args: Vec::new(),
            ret: Ty::Void,
        }
    }

    /// `match console.read() { b => … Empty => … }` 的 MIR 形状。
    ///
    /// 变体序：内建联合 `ZlRet_Ok_u8_Empty` ⇒ 0 = `Ok`（载荷 u8）、1 = `Empty`。
    fn read_match(ok_name: &str, ok_body: Vec<Stmt>, empty_body: Vec<Stmt>) -> Stmt {
        Stmt::Match {
            scrutinee: uart_read_call(),
            arms: vec![
                zl_mir::ir::Arm {
                    variant: 0,
                    binding: Some((ok_name.to_string(), Ty::U8)),
                    body: ok_body,
                },
                zl_mir::ir::Arm {
                    variant: 1,
                    binding: None,
                    body: empty_body,
                },
            ],
        }
    }

    fn uart_program(body: Vec<Stmt>) -> Program {
        let mut p = program_with(body);
        p.periphs = vec![uart_periph()];
        // 夹具用 `state.v` 收字节：真实 MIR 里 `state` 字段会先登记成 `state_v` 全局，
        // 否则 `compile` 会报"变量 `state_v` 没有分配"（那是夹具缺东西，不是后端问题）。
        p.state = vec![StateField {
            name: "v".to_string(),
            ty: Ty::U8,
            init: Init::Scalar(Const::Int(0)),
        }];
        p
    }

    /// 语句位置的 `match console.read()`：下沉成 `UartRead` ＋ `if flag != 0`；
    /// `Ok` 分支体里绑定名就是 `UartRead.data` 那个变量（静态分配、与其它局部变量同一条路径）。
    #[test]
    fn uart_read_match_lowers_to_poll_and_if() {
        let p = uart_program(vec![read_match(
            "b",
            vec![Stmt::Assign {
                target: AssignTarget::StateField("v".to_string()),
                value: Expr::Local("b".to_string(), Ty::U8),
            }],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("v".to_string()),
                value: Expr::Const(Const::Int(0), Ty::U8),
            }],
        )]);
        let ir = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect("下译 UART 接收");
        assert_eq!(
            ir.uart1_baud,
            Some(115_200),
            "UART1 要在初始化时开接收（SCON=50H）"
        );
        assert_eq!(ir.main.len(), 2, "应当是 UartRead + If：{:?}", ir.main);
        let ir::Stmt::UartRead { flag, data } = &ir.main[0] else {
            panic!("第一条应当是 UartRead：{:?}", ir.main[0]);
        };
        assert_eq!(data, "b", "Ok 分支的绑定名就是收字节变量名");
        assert_eq!(flag, "__zl_uart_ok_0");
        // 两个隐藏/绑定变量都被登记成 u8 全局（静态分配）
        let ty_of_global = |n: &str| {
            ir.globals
                .iter()
                .find(|g| g.name == n)
                .map(|g| (g.ty, g.len, g.space))
        };
        assert_eq!(ty_of_global("b"), Some((Type::U8, 1, SpaceHint::Auto)));
        assert_eq!(
            ty_of_global(&flag.clone()),
            Some((Type::U8, 1, SpaceHint::Auto))
        );
        let ir::Stmt::If {
            cond,
            then,
            otherwise,
        } = &ir.main[1]
        else {
            panic!("第二条应当是 If：{:?}", ir.main[1]);
        };
        assert_eq!(cond.op, Cmp::Ne);
        assert_eq!(cond.left, ir::Expr::Var(flag.clone()));
        assert_eq!(cond.right, ir::Expr::U8(0));
        assert_eq!(
            then,
            &vec![ir::Stmt::Assign {
                name: "state_v".to_string(),
                value: ir::Expr::Var("b".to_string()),
            }]
        );
        assert_eq!(
            otherwise,
            &vec![ir::Stmt::Assign {
                name: "state_v".to_string(),
                value: ir::Expr::U8(0),
            }]
        );
        // 真出机器码：`JNB RI`/`MOV A,SBUF`/`CLR RI` 都在（形状断言在 lib.rs 再做逐字节）
        let img = crate::compile(&ir).expect("出机器码");
        for seq in [
            vec![0x30, regs::RI_BIT],
            vec![0xE5, regs::SBUF],
            vec![0xC2, regs::RI_BIT],
        ] {
            assert!(
                img.code.windows(seq.len()).any(|w| w == seq.as_slice()),
                "缺 {seq:02X?}：{:02X?}",
                img.code
            );
        }
    }

    /// 值位置的 `match console.read()`（`state.v = match … { b => b; Empty => 0 }`）：
    /// 下沉成 `UartRead` ＋ 给隐藏结果变量赋值的 `if` ＋ 一次正常赋值。
    #[test]
    fn uart_read_value_position_lowers_to_a_hidden_result() {
        let p = uart_program(vec![Stmt::Assign {
            target: AssignTarget::StateField("v".to_string()),
            value: Expr::Match {
                scrutinee: Box::new(uart_read_call()),
                arms: vec![
                    zl_mir::ir::Arm {
                        variant: 0,
                        binding: Some(("b".to_string(), Ty::U8)),
                        body: vec![Stmt::Return(Some(Expr::Local("b".to_string(), Ty::U8)))],
                    },
                    zl_mir::ir::Arm {
                        variant: 1,
                        binding: None,
                        body: vec![Stmt::Return(Some(Expr::Const(Const::Int(0), Ty::U8)))],
                    },
                ],
                ty: Ty::U8,
            },
        }]);
        let ir = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect("下译值位置接收");
        assert_eq!(
            ir.main.len(),
            3,
            "应当是 UartRead + If + Assign：{:?}",
            ir.main
        );
        assert!(matches!(&ir.main[0], ir::Stmt::UartRead { data, .. } if data == "b"));
        let ir::Stmt::If {
            then, otherwise, ..
        } = &ir.main[1]
        else {
            panic!("第二条应当是 If：{:?}", ir.main[1]);
        };
        // 两个分支各给同一个隐藏变量赋值（结果变量名 = `__zl_uart_val_1`）
        let then_name = match &then[0] {
            ir::Stmt::Assign { name, .. } => name.clone(),
            other => panic!("应当给结果变量赋值：{other:?}"),
        };
        assert!(then_name.starts_with("__zl_uart_val_"), "{then_name}");
        assert!(matches!(&otherwise[0], ir::Stmt::Assign { name, .. } if *name == then_name));
        assert_eq!(
            ir.main[2],
            ir::Stmt::Assign {
                name: "state_v".to_string(),
                value: ir::Expr::Var(then_name),
            }
        );
    }

    /// **L2：I/O 模式初始化**。手册 §10 印刷 p.324：除 P3.0/P3.1 外，其余 I/O 上电即**高阻输入**
    /// ⇒ 输入/上拉/开漏脚必须显式配 `PnM1/PnM0`（模式表 §10.1.2 印刷 p.327）。
    /// 输出脚不重复发（`emit_gpio_init` 已按语句里出现的脚配推挽）。
    #[test]
    fn io_modes_are_initialized_from_gpio_periphs() {
        let mut p = program_with(vec![]);
        p.periphs = vec![
            gpio_kind("in", "Gpio.Input", 0, 1),
            gpio_kind("up", "Gpio.InputPullUp", 1, 2),
            gpio_kind("od", "Gpio.OpenDrain", 4, 3),
            gpio_kind("out", "Gpio.Output", 3, 4),
        ];
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("下译 I/O 模式");
        assert_eq!(
            ir.main,
            vec![
                ir::Stmt::PortMode {
                    port: 0,
                    bit: 1,
                    mode: ir::IoMode::HighZ
                },
                ir::Stmt::PortMode {
                    port: 1,
                    bit: 2,
                    mode: ir::IoMode::QuasiBidirectional
                },
                ir::Stmt::PortMode {
                    port: 4,
                    bit: 3,
                    mode: ir::IoMode::OpenDrain
                },
            ],
            "输入=高阻、上拉=准双向/弱上拉、开漏=开漏；输出不重复"
        );
        // 机器码逐寄存器核对：P0M1 置 bit1 / P0M0 清 bit1；P1M1/P1M0 清 bit2；P4M1/P4M0 置 bit3
        let img = crate::compile(&ir).expect("出机器码");
        for seq in [
            vec![0x43, regs::P0M1, 0x02], // ORL P0M1,#02H
            vec![0x53, regs::P0M0, 0xFD], // ANL P0M0,#FDH
            vec![0x53, regs::P1M1, 0xFB], // ANL P1M1,#FBH（准双向：M1=0）
            vec![0x53, regs::P1M0, 0xFB], // ANL P1M0,#FBH（准双向：M0=0）
            vec![0x43, regs::P4M1, 0x08], // 开漏：M1=1
            vec![0x43, regs::P4M0, 0x08], // 开漏：M0=1
        ] {
            assert!(
                img.code.windows(seq.len()).any(|w| w == seq.as_slice()),
                "缺 {seq:02X?}：{:02X?}",
                img.code
            );
        }
    }

    /// 同一引脚两种模式 / Gpio 与 Uart 抢同一引脚 / 内部下拉 / 外部中断 ⇒ 逐条点名（不静默）。
    #[test]
    fn io_mode_conflicts_and_unsupported_kinds_are_named() {
        // 同一脚两种模式
        let mut p = program_with(vec![]);
        p.periphs = vec![
            gpio_kind("a", "Gpio.Input", 2, 3),
            gpio_kind("b", "Gpio.InputPullUp", 2, 3),
        ];
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("两种模式应当点名");
        assert!(
            e.iter().any(|d| d.message().contains("两种 I/O 模式")),
            "{e:?}"
        );

        // Gpio 与 Uart 抢同一脚
        let mut p = program_with(vec![]);
        p.periphs = vec![uart_periph(), gpio_kind("in", "Gpio.Input", 3, 1)];
        let e = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect_err("抢脚应当点名");
        assert!(
            e.iter().any(|d| d.message().contains("串口外设声明")),
            "{e:?}"
        );

        // 没有内部下拉 / 没有外部中断
        for (kind, needle) in [
            ("Gpio.InputPullDown", "没有内部下拉"),
            ("Gpio.Exti", "外部中断"),
        ] {
            let mut p = program_with(vec![]);
            p.periphs = vec![gpio_kind("x", kind, 1, 0)];
            let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("应当点名");
            assert!(
                e.iter()
                    .any(|d| d.notes().iter().any(|n| n.contains(needle))
                        || d.message().contains(needle)),
                "{kind} 应当点名「{needle}」：{e:?}"
            );
        }
    }

    /// **未做项点名**（把"没做"变成可断言的证据，而不是口头声明）：
    /// **有符号元素数组**（`i32[N]`：8051 后端整体没有有符号类型）、函数的调用约定、
    /// 串口的 `take_line`（要 `inout u8[]`）都报 `E8002`。
    ///
    /// **`u8[N]`（L0–L3）与 `u32[N]`/`u16[N]`（本轮）都支持**；`i32` 因为没有
    /// `i32` 标量下降路径（MIR → IR 只做无符号），所以 `i32[N]` 也只能点名。
    #[test]
    fn l3_gaps_are_named_not_silently_wrong() {
        // ① `state` 的 `i32[4]`：8051 没有有符号标量 ⇒ 元素类型点名
        let mut p = program_with(vec![]);
        let arr = p.intern_array(Ty::I32, 4);
        p.state = vec![StateField {
            name: "buf".to_string(),
            ty: arr,
            init: Init::Scalar(Const::Int(0)),
        }];
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("i32 元素数组应当点名");
        assert!(
            e.iter()
                .any(|d| d.message().contains("i32") && d.message().contains("u8/u16/u32")),
            "诊断要点名元素类型只做 u8/u16/u32（i32 未做）：{e:?}"
        );

        // ② `take_line(…)` 当**语句**用（结果没落到变量）：行缓冲已支持（task-94），但
        // 只做 `match`/赋值右值位置 ⇒ 位置不对仍然点名（不是"不支持"，是"位置不对"）。
        let mut p = uart_program(vec![Stmt::Expr(Expr::Periph {
            handle: "console".to_string(),
            kind: None,
            fake: None,
            method: "take_line".to_string(),
            args: vec![Expr::Local("buf".to_string(), Ty::U8)],
            ret: Ty::Void,
        })]);
        // `buf` 先声明成 u8（数组类型做不到时也要让代码走到 take_line 的方法分支）
        p.state = vec![StateField {
            name: "buf".to_string(),
            ty: Ty::U8,
            init: Init::Scalar(Const::Int(0)),
        }];
        let e = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect_err("语句位置的 take_line 应当点名");
        assert!(
            e.iter().any(|d| d.message().contains("take_line")
                && (d.message().contains("match") || d.message().contains("赋值"))),
            "诊断要点名 take_line 只能用在 match/赋值里：{e:?}"
        );

        // ③ 函数**返回数组** ⇒ 没有数组返回值（静态帧模型）⇒ 点名
        let mut p = program_with(vec![]);
        let args = p.intern_array(Ty::U8, 4);
        p.fns.push(Fn {
            name: "make".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: args,
            body: vec![Stmt::Return(Some(Expr::Const(Const::Int(1), Ty::U8)))],
        });
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("数组返回值应当点名");
        assert!(
            e.iter()
                .any(|d| d.message().contains("返回数组") && d.message().contains("make")),
            "诊断要点名函数返回数组未做：{e:?}"
        );
    }

    // ── 数组（L0/L1/L2/L3）──

    /// 造一个 `state` 数组程序：`buf: u8[4]`（零初值）。
    fn state_array_program(body: Vec<Stmt>) -> Program {
        let mut p = program_with(body);
        let arr = p.intern_array(Ty::U8, 4);
        p.state = vec![StateField {
            name: "buf".to_string(),
            ty: arr,
            init: Init::Scalar(Const::Int(0)),
        }];
        p
    }

    fn index_of(name: &str, ty: Ty, index: Expr) -> Expr {
        Expr::Index {
            base: Box::new(Expr::StateField(name.to_string(), ty)),
            index: Box::new(index),
            ty,
            elem: Ty::U8,
        }
    }

    /// **L0/L1**：`state.buf[i]` 读与写 → `ir::Expr::Index` / `ir::Stmt::IndexAssign`。
    #[test]
    fn state_u8_array_reads_and_writes_lower_to_index_ops() {
        let arr = Ty::Array(0); // `intern_array(U8, 4)` 返回的第一个数组类型
        let p = state_array_program(vec![
            // state.buf[2] = 0x5A
            Stmt::Assign {
                target: AssignTarget::Index {
                    name: "buf".to_string(),
                    is_state: true,
                    index: Box::new(Expr::Const(Const::Int(2), Ty::U32)),
                    len: 4,
                    elem: Ty::U8,
                },
                value: Expr::Const(Const::Int(0x5A), Ty::U8),
            },
            // let x: u8 = state.buf[1]
            Stmt::Let {
                name: "x".to_string(),
                ty: Ty::U8,
                value: index_of("buf", arr, Expr::Const(Const::Int(1), Ty::U32)),
            },
        ]);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("u8 数组应当能下译");
        assert_eq!(
            ir.globals[0],
            Global {
                name: "state_buf".to_string(),
                ty: Type::U8,
                len: 4,
                space: SpaceHint::Auto,
            },
            "state 数组要登记成 `Global {{ ty: U8, len: 4 }}`"
        );
        assert_eq!(ir.globals.len(), 2, "外加 `let x` 一个标量全局");
        assert_eq!(
            ir.main[0],
            ir::Stmt::IndexAssign {
                name: "state_buf".to_string(),
                index: ir::Expr::U8(2),
                value: ir::Expr::U8(0x5A),
            },
            "常量下标要折成立即数 `U8(2)`"
        );
        assert_eq!(
            ir.main[1],
            ir::Stmt::Let {
                name: "x".to_string(),
                ty: Type::U8,
                init: ir::Expr::Index {
                    name: "state_buf".to_string(),
                    index: Box::new(ir::Expr::U8(1)),
                },
            }
        );
        assert!(crate::compile(&ir).is_ok(), "数组程序应当能出机器码");
    }

    /// **L1 运行期下标**：`for i in 0..4 { state.buf[i] = i }` 的写要落到 `IndexAssign`，
    /// 下标是 `Var("i")`（`lower` 只收 u8 下标；u16/u32 点名）。
    #[test]
    fn runtime_u8_index_lowers_and_other_index_widths_are_named() {
        let p = state_array_program(vec![
            Stmt::Let {
                name: "i".to_string(),
                ty: Ty::U8,
                value: Expr::Const(Const::Int(0), Ty::U8),
            },
            Stmt::Assign {
                target: AssignTarget::Index {
                    name: "buf".to_string(),
                    is_state: true,
                    index: Box::new(Expr::Local("i".to_string(), Ty::U8)),
                    len: 4,
                    elem: Ty::U8,
                },
                value: Expr::Local("i".to_string(), Ty::U8),
            },
        ]);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("u8 运行期下标应当能下译");
        assert_eq!(
            ir.main[1],
            ir::Stmt::IndexAssign {
                name: "state_buf".to_string(),
                index: ir::Expr::Var("i".to_string()),
                value: ir::Expr::Var("i".to_string()),
            }
        );

        // u16 运行期下标：**从本轮起支持**（XDATA 16 位地址加）⇒ IR 里就是 U16 变量
        let p = state_array_program(vec![
            Stmt::Let {
                name: "i".to_string(),
                ty: Ty::U16,
                value: Expr::Const(Const::Int(0), Ty::U16),
            },
            Stmt::Assign {
                target: AssignTarget::Index {
                    name: "buf".to_string(),
                    is_state: true,
                    index: Box::new(Expr::Local("i".to_string(), Ty::U16)),
                    len: 4,
                    elem: Ty::U8,
                },
                value: Expr::Const(Const::Int(1), Ty::U8),
            },
        ]);
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("u16 运行期下标应当能下译");
        assert_eq!(
            ir.main[1],
            ir::Stmt::IndexAssign {
                name: "state_buf".to_string(),
                index: ir::Expr::Var("i".to_string()),
                value: ir::Expr::U8(1),
            }
        );
        assert_eq!(
            ir.globals[1].ty,
            Type::U16,
            "下标变量 `i` 要按 u16 分配（2 字节）"
        );
        assert!(
            crate::compile(&ir).is_ok(),
            "u16 下标（XDATA 数组）应当能出机器码"
        );

        // **u32 运行期下标**：点名（容量 ≤ 8192 B，u16 够用；不静默截断）
        let p = state_array_program(vec![
            Stmt::Let {
                name: "i".to_string(),
                ty: Ty::U32,
                value: Expr::Const(Const::Int(0), Ty::U32),
            },
            Stmt::Assign {
                target: AssignTarget::Index {
                    name: "buf".to_string(),
                    is_state: true,
                    index: Box::new(Expr::Local("i".to_string(), Ty::U32)),
                    len: 4,
                    elem: Ty::U8,
                },
                value: Expr::Const(Const::Int(1), Ty::U8),
            },
        ]);
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("u32 下标应当点名");
        assert!(
            e.iter()
                .any(|d| d.message().contains("下标") && d.message().contains("as u16")),
            "诊断要点名 u32 下标请先 `as u16`：{e:?}"
        );

        // 常量下标越界：点名（编译期就能抓）
        let p = state_array_program(vec![Stmt::Assign {
            target: AssignTarget::Index {
                name: "buf".to_string(),
                is_state: true,
                index: Box::new(Expr::Const(Const::Int(9), Ty::U32)),
                len: 4,
                elem: Ty::U8,
            },
            value: Expr::Const(Const::Int(1), Ty::U8),
        }]);
        let e = lower(&p, &LowerTarget { clock_hz: 0 }).expect_err("常量越界应当点名");
        assert!(
            e.iter().any(|d| d.message().contains("越界")),
            "诊断要点名常量下标越界：{e:?}"
        );
    }

    /// **常量下标 > 255**：`u8[300]` 的 `buf[299]` 必须降到 `Expr::U16(299)`，不能截成 43。
    ///
    /// 这是 task-84 遗留的一个静默错：`index_expr` 以前无条件 `*v as u8`。
    #[test]
    fn const_index_above_255_is_not_truncated() {
        let mut p = program_with(vec![]);
        let arr = p.intern_array(Ty::U8, 300);
        p.state = vec![StateField {
            name: "buf".to_string(),
            ty: arr,
            init: Init::Scalar(Const::Int(0)),
        }];
        p.fns[0].body = vec![
            Stmt::Assign {
                target: AssignTarget::Index {
                    name: "buf".to_string(),
                    is_state: true,
                    index: Box::new(Expr::Const(Const::Int(299), Ty::U32)),
                    len: 300,
                    elem: Ty::U8,
                },
                value: Expr::Const(Const::Int(0x5A), Ty::U8),
            },
            Stmt::Let {
                name: "x".to_string(),
                ty: Ty::U8,
                value: Expr::Index {
                    base: Box::new(Expr::StateField("buf".to_string(), arr)),
                    index: Box::new(Expr::Const(Const::Int(299), Ty::U32)),
                    ty: arr,
                    elem: Ty::U8,
                },
            },
        ];
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("u8[300] 应当能下译");
        assert_eq!(
            ir.main[0],
            ir::Stmt::IndexAssign {
                name: "state_buf".to_string(),
                index: ir::Expr::U16(299),
                value: ir::Expr::U8(0x5A),
            },
            "常量下标 299 必须保留成 U16(299)，不能截断成 u8"
        );
        assert!(crate::compile(&ir).is_ok(), "u8[300] 应当能出机器码");
    }

    /// **L2**：局部 `let buf: u8[4] = [1,2,3,4]` → `Global { len: 4 }` ＋ 4 条 `IndexAssign`。
    #[test]
    fn local_u8_array_let_lowers_to_global_plus_element_init() {
        let mut p = program_with(vec![]);
        let arr = p.intern_array(Ty::U8, 4);
        p.fns[0].body = vec![Stmt::Let {
            name: "buf".to_string(),
            ty: arr,
            value: Expr::ArrayLit {
                elems: (1..=4)
                    .map(|v| Expr::Const(Const::Int(v), Ty::U8))
                    .collect(),
                ty: arr,
            },
        }];
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("局部 u8 数组应当能下译");
        assert_eq!(
            ir.globals,
            vec![Global {
                name: "buf".to_string(),
                ty: Type::U8,
                len: 4,
                space: SpaceHint::Auto,
            }]
        );
        let inits: Vec<u8> = ir
            .main
            .iter()
            .filter_map(|s| match s {
                ir::Stmt::IndexAssign {
                    index: ir::Expr::U8(i),
                    value: ir::Expr::U8(v),
                    ..
                } => Some((*i, *v)),
                _ => None,
            })
            .map(|(i, v)| {
                assert_eq!(v, i + 1, "第 {i} 个元素应当初值是 {}", i + 1);
                v
            })
            .collect();
        assert_eq!(inits, vec![1, 2, 3, 4], "4 个元素逐条 IndexAssign");
        assert!(crate::compile(&ir).is_ok());
    }

    /// **L3**：`state` 数组的非零初值 → `main` 开头的逐元素 `IndexAssign`；
    /// 标量非零初值 → `Assign`；**零初值不落代码**（不依赖上电 RAM 值）。
    #[test]
    fn nonzero_state_init_lowers_to_stores_and_zero_init_stays_empty() {
        let mut p = program_with(vec![]);
        let arr = p.intern_array(Ty::U8, 2);
        p.state = vec![
            StateField {
                name: "n".to_string(),
                ty: Ty::U8,
                init: Init::Scalar(Const::Int(7)),
            },
            StateField {
                name: "z".to_string(),
                ty: Ty::U8,
                init: Init::Scalar(Const::Int(0)),
            },
            StateField {
                name: "buf".to_string(),
                ty: arr,
                init: Init::ArrayLit(vec![
                    Init::Scalar(Const::Int(9)),
                    Init::Scalar(Const::Int(0)),
                ]),
            },
        ];
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("非零初值应当能下译");
        assert_eq!(
            ir.main,
            vec![
                ir::Stmt::Assign {
                    name: "state_n".to_string(),
                    value: ir::Expr::U8(7),
                },
                ir::Stmt::IndexAssign {
                    name: "state_buf".to_string(),
                    index: ir::Expr::U8(0),
                    value: ir::Expr::U8(9),
                },
                ir::Stmt::IndexAssign {
                    name: "state_buf".to_string(),
                    index: ir::Expr::U8(1),
                    value: ir::Expr::U8(0),
                },
            ],
            "非零初值要写回（含数组里的 0 元素也写，初值才确定）；`state_z` 的零初值不落代码"
        );
        assert!(crate::compile(&ir).is_ok());
    }
    // ── 数组增强（task-86）：u16 下标 ＋ 2/4 字节元素 ＋ bool 数组 ──

    /// **宽元素数组**：`state` 的 `u32[2]` 与局部 `u16[2]` 都要按**元素类型**登记成
    /// `Global { ty: U32/U16, len }`；非零初值按元素类型逐元素写回（`U32(1)`/`U16(3)`…）。
    #[test]
    fn wide_element_arrays_lower_with_typed_elements_and_init() {
        let mut p = program_with(vec![]);
        let u32_arr = p.intern_array(Ty::U32, 2);
        let u16_arr = p.intern_array(Ty::U16, 2);
        p.state = vec![StateField {
            name: "buf".to_string(),
            ty: u32_arr,
            init: Init::ArrayLit(vec![
                Init::Scalar(Const::Int(1)),
                Init::Scalar(Const::Int(2)),
            ]),
        }];
        p.fns[0].body = vec![
            // 局部 `let w: u16[2] = [3u16, 4u16]`
            Stmt::Let {
                name: "w".to_string(),
                ty: u16_arr,
                value: Expr::ArrayLit {
                    elems: vec![
                        Expr::Const(Const::Int(3), Ty::U16),
                        Expr::Const(Const::Int(4), Ty::U16),
                    ],
                    ty: u16_arr,
                },
            },
            // `state.buf[1] = 5u32`
            Stmt::Assign {
                target: AssignTarget::Index {
                    name: "buf".to_string(),
                    is_state: true,
                    index: Box::new(Expr::Const(Const::Int(1), Ty::U32)),
                    len: 2,
                    elem: Ty::U32,
                },
                value: Expr::Const(Const::Int(5), Ty::U32),
            },
            // `let x: u32 = state.buf[0]`
            Stmt::Let {
                name: "x".to_string(),
                ty: Ty::U32,
                value: Expr::Index {
                    base: Box::new(Expr::StateField("buf".to_string(), u32_arr)),
                    index: Box::new(Expr::Const(Const::Int(0), Ty::U32)),
                    ty: u32_arr,
                    elem: Ty::U32,
                },
            },
        ];
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("宽元素数组应当能下译");
        let state_buf = ir
            .globals
            .iter()
            .find(|g| g.name == "state_buf")
            .expect("state 数组要登记");
        assert_eq!(
            (state_buf.ty, state_buf.len),
            (Type::U32, 2),
            "`state u32[2]` 的元素类型/个数"
        );
        let w = ir
            .globals
            .iter()
            .find(|g| g.name == "w")
            .expect("局部数组要登记");
        assert_eq!(
            (w.ty, w.len),
            (Type::U16, 2),
            "局部 `u16[2]` 的元素类型/个数"
        );
        // `main` 开头：state 数组初值（U32）→ 局部数组初值（U16）→ 用户语句。
        assert_eq!(
            ir.main[0],
            ir::Stmt::IndexAssign {
                name: "state_buf".to_string(),
                index: ir::Expr::U8(0),
                value: ir::Expr::U32(1),
            }
        );
        assert_eq!(
            ir.main[1],
            ir::Stmt::IndexAssign {
                name: "state_buf".to_string(),
                index: ir::Expr::U8(1),
                value: ir::Expr::U32(2),
            }
        );
        assert_eq!(
            ir.main[2],
            ir::Stmt::IndexAssign {
                name: "w".to_string(),
                index: ir::Expr::U8(0),
                value: ir::Expr::U16(3),
            }
        );
        assert_eq!(
            ir.main[3],
            ir::Stmt::IndexAssign {
                name: "w".to_string(),
                index: ir::Expr::U8(1),
                value: ir::Expr::U16(4),
            }
        );
        assert_eq!(
            ir.main[4],
            ir::Stmt::IndexAssign {
                name: "state_buf".to_string(),
                index: ir::Expr::U8(1),
                value: ir::Expr::U32(5),
            }
        );
        assert!(crate::compile(&ir).is_ok(), "宽元素数组应当能出机器码");
    }

    /// **`bool[N]`**：8051 这边 `bool` 存成 0/1 的 `u8`（与标量 `bool` 同口径）⇒
    /// 元素类型登记成 `U8`、初值 `true` → `U8(1)`；`if flags[i]` 也要能下译成 `!= 0`。
    #[test]
    fn bool_array_lowers_as_u8_and_bool_conditions_work() {
        let mut p = program_with(vec![]);
        let arr = p.intern_array(Ty::Bool, 3);
        p.state = vec![StateField {
            name: "flags".to_string(),
            ty: arr,
            init: Init::Scalar(Const::Int(0)),
        }];
        p.fns[0].body = vec![
            Stmt::Assign {
                target: AssignTarget::Index {
                    name: "flags".to_string(),
                    is_state: true,
                    index: Box::new(Expr::Const(Const::Int(1), Ty::U32)),
                    len: 3,
                    elem: Ty::Bool,
                },
                value: Expr::Const(Const::Bool(true), Ty::Bool),
            },
            Stmt::If {
                cond: Expr::Index {
                    base: Box::new(Expr::StateField("flags".to_string(), arr)),
                    index: Box::new(Expr::Const(Const::Int(1), Ty::U32)),
                    ty: arr,
                    elem: Ty::Bool,
                },
                then: vec![Stmt::Expr(gpio_call("high", vec![]))],
                els: vec![Stmt::Expr(gpio_call("low", vec![]))],
            },
        ];
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("bool 数组应当能下译");
        let flags = ir
            .globals
            .iter()
            .find(|g| g.name == "state_flags")
            .expect("登记");
        assert_eq!(
            (flags.ty, flags.len),
            (Type::U8, 3),
            "`bool[3]` 在 8051 这边是 3 个 0/1 的 u8（与标量 bool 同口径）"
        );
        // `flags[1] = true` ⇒ 写 U8(1)
        assert_eq!(
            ir.main[0],
            ir::Stmt::IndexAssign {
                name: "state_flags".to_string(),
                index: ir::Expr::U8(1),
                value: ir::Expr::U8(1),
            }
        );
        // `if flags[1]` ⇒ `读出的元素 != 0`
        let ir::Stmt::If { cond, .. } = &ir.main[1] else {
            panic!("第二条应当是 if：{:?}", ir.main[1]);
        };
        assert_eq!(
            cond,
            &ir::Cond {
                left: ir::Expr::Index {
                    name: "state_flags".to_string(),
                    index: Box::new(ir::Expr::U8(1)),
                },
                op: ir::Cmp::Ne,
                right: ir::Expr::U8(0),
            }
        );
        assert!(crate::compile(&ir).is_ok(), "bool 数组程序应当能出机器码");
    }
    // ── 数组参数 / `inout` 缓冲视图（task-92）──

    /// `fn fill(inout buf: u8[4])` / `fn sum(buf: u8[4]) -> u16` 调用的 IR 形状：
    /// * 形参登记成 `ir::Param`（标量 / `Array { elem, len }`），名字按 `<fn>$<name>` 隔离；
    /// * 被调方 `buf[i]` 读/写用的是**形参名**（emit 走静态槽基址）；
    /// * 调用点 `Call` / `CallAssign` 的数组实参是 `Arg::Array("state_buf")`；
    /// * 两个函数里的同名局部 `i` 各占一个全局（`fa$i`/`fb$i`，不撞车）。
    #[test]
    fn array_params_and_calls_lower_to_static_frame_shapes() {
        let mut p = program_with(vec![]);
        let arr = p.intern_array(Ty::U8, 4);
        p.state = vec![StateField {
            name: "buf".to_string(),
            ty: arr,
            init: Init::Scalar(Const::Int(0)),
        }];
        p.state.push(StateField {
            name: "s".to_string(),
            ty: Ty::U16,
            init: Init::Scalar(Const::Int(0)),
        });
        // fn fill(inout buf: u8[4]) { buf[0] = 7; let i: u8 = 0 }
        p.fns.push(Fn {
            name: "fill".to_string(),
            prefix: String::new(),
            params: vec![("buf".to_string(), arr)],
            ret: Ty::Void,
            body: vec![
                Stmt::Assign {
                    target: AssignTarget::Index {
                        name: "buf".to_string(),
                        is_state: false,
                        index: Box::new(Expr::Const(Const::Int(0), Ty::U32)),
                        len: 4,
                        elem: Ty::U8,
                    },
                    value: Expr::Const(Const::Int(7), Ty::U8),
                },
                Stmt::Let {
                    name: "i".to_string(),
                    ty: Ty::U8,
                    value: Expr::Const(Const::Int(0), Ty::U8),
                },
            ],
        });
        // fn sum(buf: u8[4]) -> u16 { let i: u8 = 0; buf[1] as u16 }
        p.fns.push(Fn {
            name: "sum".to_string(),
            prefix: String::new(),
            params: vec![("buf".to_string(), arr)],
            ret: Ty::U16,
            body: vec![
                Stmt::Let {
                    name: "i".to_string(),
                    ty: Ty::U8,
                    value: Expr::Const(Const::Int(0), Ty::U8),
                },
                Stmt::Return(Some(Expr::Cast(
                    Box::new(Expr::Index {
                        base: Box::new(Expr::Local("buf".to_string(), arr)),
                        index: Box::new(Expr::Const(Const::Int(1), Ty::U32)),
                        ty: arr,
                        elem: Ty::U8,
                    }),
                    Ty::U16,
                ))),
            ],
        });
        // main: fill(state.buf); state.s = sum(state.buf)
        p.fns[0].body.insert(
            0,
            Stmt::Expr(Expr::Call(
                "fill".to_string(),
                vec![Expr::StateField("buf".to_string(), arr)],
                Ty::Void,
            )),
        );
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("s".to_string()),
            value: Expr::Call(
                "sum".to_string(),
                vec![Expr::StateField("buf".to_string(), arr)],
                Ty::U16,
            ),
        });
        let ir = lower(&p, &LowerTarget { clock_hz: 0 }).expect("数组参数应当能下译");
        // 两个用户函数（顺序 = MIR 里除 main 外的顺序）
        assert_eq!(ir.fns.len(), 2, "两个用户函数");
        let fill = &ir.fns[0];
        assert_eq!(
            fill.params,
            vec![ir::Param {
                name: "fill$buf".to_string(),
                kind: ir::ParamKind::Array {
                    elem: Type::U8,
                    len: 4,
                },
            }]
        );
        assert!(
            fill.body.iter().any(|s| matches!(
                s,
                ir::Stmt::IndexAssign { name, .. } if name == "fill$buf"
            )),
            "被调方写形参数组用形参名：{:?}",
            fill.body
        );
        let sum = &ir.fns[1];
        assert_eq!(sum.ret, Some(Type::U16));
        assert!(
            sum.body
                .iter()
                .any(|s| matches!(s, ir::Stmt::Return(Some(ir::Expr::Cast(..))))),
            "sum 返回宽化后的读值：{:?}",
            sum.body
        );
        // main 的调用序列
        assert_eq!(
            ir.main[0],
            ir::Stmt::Call {
                name: "fill".to_string(),
                args: vec![ir::Arg::Array("state_buf".to_string())],
            }
        );
        assert_eq!(
            ir.main[1],
            ir::Stmt::CallAssign {
                name: "sum".to_string(),
                dst: "state_s".to_string(),
                args: vec![ir::Arg::Array("state_buf".to_string())],
            }
        );
        // 命名空间：两个函数各有 `i` 局部，互不撞车（main 的局部保持原名）。
        let names: Vec<&str> = ir.globals.iter().map(|g| g.name.as_str()).collect();
        assert!(names.contains(&"fill$i"), "fill 的局部 i：{names:?}");
        assert!(names.contains(&"sum$i"), "sum 的局部 i：{names:?}");
        assert!(crate::compile(&ir).is_ok(), "数组参数程序应当能出机器码");
    }
    // ── `take_line` 行缓冲（task-94）──

    /// `console.take_line(inout buf)` 的 MIR scrutinee。
    fn take_line_call(buf_arr: Ty) -> Expr {
        Expr::Periph {
            handle: "console".to_string(),
            kind: None,
            fake: None,
            method: "take_line".to_string(),
            args: vec![Expr::StateField("buf".to_string(), buf_arr)],
            ret: Ty::Void,
        }
    }

    /// 带 `state.buf: u8[cap]` 与 `state.n: u16` 的 UART 程序。
    fn take_line_program(cap: u32, body: Vec<Stmt>) -> Program {
        let mut p = program_with(body);
        p.periphs = vec![uart_periph()];
        let arr = p.intern_array(Ty::U8, cap);
        p.state = vec![
            StateField {
                name: "buf".to_string(),
                ty: arr,
                init: Init::Scalar(Const::Int(0)),
            },
            StateField {
                name: "n".to_string(),
                ty: Ty::U16,
                init: Init::Scalar(Const::Int(0)),
            },
        ];
        p
    }

    /// 值位置的 `state.n = match console.take_line(inout state.buf) { got => got; Empty => 0 }`：
    /// 下沉成 `UartTakeLine`（行缓冲，XDATA 32 B）＋ `if flag`（`Ok` 载荷 u16 先绑到
    /// `got`，`Empty` 走 0）＋ 一次正常赋值。
    #[test]
    fn uart_take_line_value_position_lowers_to_line_buffer_primitive() {
        let arr = Ty::Array(0);
        let p = take_line_program(
            8,
            vec![Stmt::Assign {
                target: AssignTarget::StateField("n".to_string()),
                value: Expr::Match {
                    scrutinee: Box::new(take_line_call(arr)),
                    arms: vec![
                        zl_mir::ir::Arm {
                            variant: 0,
                            binding: Some(("got".to_string(), Ty::U16)),
                            body: vec![Stmt::Return(Some(Expr::Local("got".to_string(), Ty::U16)))],
                        },
                        zl_mir::ir::Arm {
                            variant: 1,
                            binding: None,
                            body: vec![Stmt::Return(Some(Expr::Const(Const::Int(0), Ty::U16)))],
                        },
                    ],
                    ty: Ty::U16,
                },
            }],
        );
        let ir = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect("下译 `take_line`");
        assert_eq!(ir.uart1_baud, Some(115_200), "UART1 要初始化（开接收）");
        let ir::Stmt::UartTakeLine { buf, len, flag, .. } = &ir.main[0] else {
            panic!("第一条应当是 UartTakeLine：{:?}", ir.main[0]);
        };
        assert_eq!(buf, "state_buf", "目标缓冲是 state.buf");
        let ir::Stmt::If {
            cond,
            then,
            otherwise,
        } = &ir.main[1]
        else {
            panic!("第二条应当是 If：{:?}", ir.main[1]);
        };
        assert_eq!(
            (cond.op, &cond.left, &cond.right),
            (Cmp::Ne, &ir::Expr::Var(flag.clone()), &ir::Expr::U8(0))
        );
        // `Ok` 载荷（u16 行长）先绑到 `got`，再算分支值。
        assert_eq!(
            then[0],
            ir::Stmt::Assign {
                name: "got".to_string(),
                value: ir::Expr::Var(len.clone()),
            }
        );
        assert!(
            matches!(&then[1], ir::Stmt::Assign { value, .. } if *value == ir::Expr::Var("got".to_string()))
        );
        assert!(
            matches!(&otherwise[0], ir::Stmt::Assign { value, .. } if *value == ir::Expr::U16(0)),
            "`Empty` 分支给结果变量赋 u16 的 0：{otherwise:?}"
        );
        // 结果落到 state.n
        assert!(
            matches!(&ir.main[2], ir::Stmt::Assign { name, .. } if name == "state_n"),
            "第三条应当把结果赋给 state.n：{:?}",
            ir.main[2]
        );
        // 行缓冲槽 32 B XDATA（与 C 端 `ZL_UART_LINE_MAX` 同数）
        let img = crate::compile(&ir).expect("take_line 应当能出机器码");
        assert!(
            img.ram
                .lookup("$rxline")
                .is_some_and(|a| a.space == crate::mem::Space::Xdata && a.size == 32),
            "行缓冲要占 XDATA 32 B"
        );
        for seq in [
            vec![0x30, regs::RI_BIT],
            vec![0xE5, regs::SBUF],
            vec![0xC2, regs::RI_BIT],
            vec![0xB4, b'\n'],
            vec![0xB4, b'\r'],
        ] {
            assert!(
                img.code.windows(seq.len()).any(|w| w == seq.as_slice()),
                "缺 {seq:02X?}：{:02X?}",
                img.code
            );
        }
    }

    /// 语句位置的 `match take_line(…) { got => {…} Empty => {…} }` 也能下译（两个分支体
    /// 原样落到 `if` 的两支）。
    #[test]
    fn uart_take_line_match_statement_lowers() {
        let arr = Ty::Array(0);
        let p = take_line_program(
            8,
            vec![Stmt::Match {
                scrutinee: take_line_call(arr),
                arms: vec![
                    zl_mir::ir::Arm {
                        variant: 0,
                        binding: Some(("got".to_string(), Ty::U16)),
                        body: vec![Stmt::Assign {
                            target: AssignTarget::StateField("n".to_string()),
                            value: Expr::Local("got".to_string(), Ty::U16),
                        }],
                    },
                    zl_mir::ir::Arm {
                        variant: 1,
                        binding: None,
                        body: vec![Stmt::Assign {
                            target: AssignTarget::StateField("n".to_string()),
                            value: Expr::Const(Const::Int(0), Ty::U16),
                        }],
                    },
                ],
            }],
        );
        let ir = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect("下译语句位置 `take_line`");
        assert!(matches!(ir.main[0], ir::Stmt::UartTakeLine { .. }));
        let ir::Stmt::If {
            then, otherwise, ..
        } = &ir.main[1]
        else {
            panic!("第二条应当是 If：{:?}", ir.main[1]);
        };
        assert_eq!(
            then[0],
            ir::Stmt::Assign {
                name: "got".to_string(),
                value: ir::Expr::Var(match &ir.main[0] {
                    ir::Stmt::UartTakeLine { len, .. } => len.clone(),
                    _ => unreachable!(),
                }),
            }
        );
        assert!(
            otherwise
                .iter()
                .any(|s| matches!(s, ir::Stmt::Assign { name, .. } if name == "state_n")),
            "`Empty` 分支体要落到 else：{otherwise:?}"
        );
        assert!(crate::compile(&ir).is_ok());
    }

    /// `rx_len()` / `rx_dropped()` 在 `let`/赋值右值位置下译成对应 IR 语句（不再点名）。
    #[test]
    fn uart_line_counters_lower() {
        let mut p = take_line_program(
            8,
            vec![
                Stmt::Assign {
                    target: AssignTarget::StateField("n".to_string()),
                    value: Expr::Periph {
                        handle: "console".to_string(),
                        kind: None,
                        fake: None,
                        method: "rx_len".to_string(),
                        args: Vec::new(),
                        ret: Ty::Void,
                    },
                },
                Stmt::Let {
                    name: "d".to_string(),
                    ty: Ty::U32,
                    value: Expr::Periph {
                        handle: "console".to_string(),
                        kind: None,
                        fake: None,
                        method: "rx_dropped".to_string(),
                        args: Vec::new(),
                        ret: Ty::Void,
                    },
                },
            ],
        );
        // `state.d` 不存在 ⇒ 用局部 `d` 收丢弃计数即可（上面 `let d` 就是它）。
        p.state.truncate(2);
        let ir = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect("下译行缓冲计数");
        let kinds: Vec<&str> = ir
            .main
            .iter()
            .map(|s| match s {
                ir::Stmt::UartRxLen { .. } => "len",
                ir::Stmt::UartRxDropped { .. } => "dropped",
                _ => "other",
            })
            .collect();
        assert_eq!(kinds, vec!["len", "dropped"], "两条计数语句：{kinds:?}");
        assert!(
            ir.globals
                .iter()
                .any(|g| g.name == "d" && g.ty == Type::U32),
            "rx_dropped 的结果变量是 u32"
        );
        assert!(crate::compile(&ir).is_ok());
    }

    /// **L3 点名**：帧接收、`flush`、多串口行缓冲、DATA 目标缓冲都点名（不静默做半套）。
    #[test]
    fn uart_line_gaps_are_named() {
        // ① `take_frame`：帧接收 C 端本身也没实现（poll_frame 恒 false）
        let arr = Ty::Array(0);
        let mut p = take_line_program(
            8,
            vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: None,
                fake: None,
                method: "take_frame".to_string(),
                args: vec![Expr::StateField("buf".to_string(), arr)],
                ret: Ty::Void,
            })],
        );
        p.state.truncate(2);
        let e = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect_err("帧接收应当点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("take_frame") && msg.contains("帧"), "{msg}");

        // ② `flush`：需要 Duration/超时语义
        let mut p = take_line_program(
            8,
            vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: None,
                fake: None,
                method: "flush".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })],
        );
        p.state.truncate(2);
        let e = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect_err("flush 应当点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("flush"), "{msg}");

        // ③ 两个串口句柄都用行缓冲 ⇒ 只有一组隐藏槽，点名多实例
        let mut p = take_line_program(
            8,
            vec![Stmt::Assign {
                target: AssignTarget::StateField("n".to_string()),
                value: Expr::Match {
                    scrutinee: Box::new(Expr::Periph {
                        handle: "console2".to_string(),
                        kind: None,
                        fake: None,
                        method: "take_line".to_string(),
                        args: vec![Expr::StateField("buf".to_string(), arr)],
                        ret: Ty::Void,
                    }),
                    arms: vec![
                        zl_mir::ir::Arm {
                            variant: 0,
                            binding: Some(("got".to_string(), Ty::U16)),
                            body: vec![Stmt::Return(Some(Expr::Local("got".to_string(), Ty::U16)))],
                        },
                        zl_mir::ir::Arm {
                            variant: 1,
                            binding: None,
                            body: vec![Stmt::Return(Some(Expr::Const(Const::Int(0), Ty::U16)))],
                        },
                    ],
                    ty: Ty::U16,
                },
            }],
        );
        let arr2 = p.intern_array(Ty::U8, 8);
        p.state[0].ty = arr2;
        // 两个 Uart 句柄（同一个 UART1 引脚；第二个句柄是另一行）
        let mut p2 = uart_periph();
        p2.name = "console2".to_string();
        p.periphs.push(p2);
        // 先用 console 取一次、再用 console2 取一次 ⇒ 多实例点名
        let mut first = take_line_call(arr2);
        if let Expr::Periph { handle, .. } = &mut first {
            *handle = "console".to_string();
        }
        p.fns[0].body.insert(
            0,
            Stmt::Assign {
                target: AssignTarget::StateField("n".to_string()),
                value: Expr::Match {
                    scrutinee: Box::new(first),
                    arms: vec![
                        zl_mir::ir::Arm {
                            variant: 0,
                            binding: Some(("got".to_string(), Ty::U16)),
                            body: vec![Stmt::Return(Some(Expr::Local("got".to_string(), Ty::U16)))],
                        },
                        zl_mir::ir::Arm {
                            variant: 1,
                            binding: None,
                            body: vec![Stmt::Return(Some(Expr::Const(Const::Int(0), Ty::U16)))],
                        },
                    ],
                    ty: Ty::U16,
                },
            },
        );
        let e = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect_err("多实例应当点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("多实例") || msg.contains("多个串口"), "{msg}");
    }
    // ── UART 收尾（task-97）──

    /// `clear_errors()` 是 **no-op**（C 端真机档同口径）⇒ 不产 IR/机器码；
    /// `baud(9600u32)` ⇒ `UartSetBaud { reload: 64H }`；`tx_dropped()` ⇒ `UartTxDropped`；
    /// `match flush(…) { Ok/Timeout }` ⇒ `UartFlush` + `If`。
    #[test]
    fn uart_rest_methods_lower() {
        let mut p = take_line_program(
            8,
            vec![
                Stmt::Expr(Expr::Periph {
                    handle: "console".to_string(),
                    kind: None,
                    fake: None,
                    method: "clear_errors".to_string(),
                    args: Vec::new(),
                    ret: Ty::Void,
                }),
                Stmt::Expr(Expr::Periph {
                    handle: "console".to_string(),
                    kind: None,
                    fake: None,
                    method: "baud".to_string(),
                    args: vec![Expr::Const(Const::Int(9600), Ty::U32)],
                    ret: Ty::Void,
                }),
                Stmt::Assign {
                    target: AssignTarget::StateField("n".to_string()),
                    value: Expr::Periph {
                        handle: "console".to_string(),
                        kind: None,
                        fake: None,
                        method: "rx_len".to_string(),
                        args: Vec::new(),
                        ret: Ty::Void,
                    },
                },
                Stmt::Let {
                    name: "d".to_string(),
                    ty: Ty::U32,
                    value: Expr::Periph {
                        handle: "console".to_string(),
                        kind: None,
                        fake: None,
                        method: "tx_dropped".to_string(),
                        args: Vec::new(),
                        ret: Ty::Void,
                    },
                },
                Stmt::Match {
                    scrutinee: Expr::Periph {
                        handle: "console".to_string(),
                        kind: None,
                        fake: None,
                        method: "flush".to_string(),
                        args: vec![Expr::Const(Const::Int(10), Ty::Duration)],
                        ret: Ty::Void,
                    },
                    arms: vec![
                        zl_mir::ir::Arm {
                            variant: 0,
                            binding: None,
                            body: vec![Stmt::Assign {
                                target: AssignTarget::StateField("n".to_string()),
                                value: Expr::Const(Const::Int(1), Ty::U16),
                            }],
                        },
                        zl_mir::ir::Arm {
                            variant: 1,
                            binding: None,
                            body: vec![Stmt::Assign {
                                target: AssignTarget::StateField("n".to_string()),
                                value: Expr::Const(Const::Int(0), Ty::U16),
                            }],
                        },
                    ],
                },
            ],
        );
        p.state.truncate(2);
        let ir = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect("下译 UART 收尾方法");
        let kinds: Vec<&str> = ir
            .main
            .iter()
            .map(|s| match s {
                ir::Stmt::UartSetBaud { .. } => "baud",
                ir::Stmt::UartRxLen { .. } => "rx_len",
                ir::Stmt::UartTxDropped { .. } => "tx_dropped",
                ir::Stmt::UartFlush { .. } => "flush",
                ir::Stmt::If { .. } => "if",
                _ => "other",
            })
            .collect();
        // clear_errors 不产语句 ⇒ 第一条就是 baud
        assert_eq!(
            kinds,
            vec!["baud", "rx_len", "tx_dropped", "flush", "if"],
            "clear_errors 应当不产语句：{kinds:?}"
        );
        let ir::Stmt::UartSetBaud { reload, baud } = &ir.main[0] else {
            unreachable!()
        };
        assert_eq!((*reload, *baud), (0x64, 9600), "24 MHz/9600 ⇒ 重装 64H");
        assert!(crate::compile(&ir).is_ok());
    }

    /// `baud(…)` 的变参/不可达误差 ⇒ E8002 点名（不产半成品）。
    #[test]
    fn uart_baud_bad_rates_are_named() {
        // ① 变参实参
        let mut p = take_line_program(
            8,
            vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: None,
                fake: None,
                method: "baud".to_string(),
                args: vec![Expr::Local("x".to_string(), Ty::U32)],
                ret: Ty::Void,
            })],
        );
        p.state.truncate(2);
        let e = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect_err("变参改速应当点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("常量实参"), "{msg}");
        // ② 误差超 2%（24 MHz / 1 Bd ⇒ div 超 255）
        let mut p = take_line_program(
            8,
            vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: None,
                fake: None,
                method: "baud".to_string(),
                args: vec![Expr::Const(Const::Int(1), Ty::U32)],
                ret: Ty::Void,
            })],
        );
        p.state.truncate(2);
        let e = lower(
            &p,
            &LowerTarget {
                clock_hz: 24_000_000,
            },
        )
        .expect_err("不可达波特率应当点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("8 位重装") || msg.contains("超过 2%"), "{msg}");
    }
}
