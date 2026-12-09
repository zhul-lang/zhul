//! 8051 代码生成：从 [`Program`] 到机器码 + Intel HEX。
//!
//! 这一层只做"骨架能保证对"的事：常量/变量/加减/按常量移位/比较、GPIO 输出、
//! Timer0 中断、UART 轮询写。**没有函数调用、没有指针、没有 u32、没有除法** ——
//! 遇到就 [`CgError::unsupported`] 点名，不生成"看起来能跑"的半个镜像。
//!
//! 寄存器使用（地址全部来自手册附录 DD p.2023-2039）：
//! `ACC(E0H)`、`B(F0H)`、`DPTR(DPL 82H/DPH 83H)`、`PSW(D0H)`；变量按 [`crate::mem`] 分配。
//! 每个函数只用一个累加器，没有寄存器分配器（骨架的取舍，不是"最优"）。

use std::collections::{BTreeMap, BTreeSet};

use crate::CgError;
use crate::asm::Assembler;
use crate::hex::intel_hex;
use crate::ir::{
    Arg, Cmp, Cond, Expr, Function, Global, IoMode, ParamKind, Program, SpaceHint, Stmt, Timer0,
    Type,
};
use crate::mem::{Allocation, MemoryPlan, Space};
use crate::regs;

/// 编译产物。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// 机器码（地址 `0x0000` 起；含中断向量区）。
    pub code: Vec<u8>,
    /// **我们自己的** Intel HEX（每条记录 16 字节，含结束记录）。
    pub hex: String,
    /// 内存分配计划（DATA / XDATA 水位、是否有溢出）。
    pub ram: MemoryPlan,
    /// 符号表：名字 → (地址, 空间)。
    pub symbols: Vec<(String, u16, Space)>,
    /// 如实记录的说明（DATA/XDATA 用量、溢出、未初始化的 UART……）。
    pub notes: Vec<String>,
    /// 标签表：标签名 → 代码内绝对地址（**crate 内部**：只给测试/排错用，产物里没有它）。
    ///
    /// 为什么带出来：`break`/`continue` 的正确性证据是"`LJMP` 的目标等于某个循环标签"，
    /// 而 `0x02`（`LJMP`）也可能出现在操作数里 ⇒ 光在字节流里扫窗口会有假阳性。
    /// 有了这张表，测试可以精确断言 `break` 跳到 `while_end_N`、`for` 里的 `continue`
    /// 跳到增量语句起点（`while_cont_N`）—— 见 `lib.rs` 的 `break`/`continue` 测试。
    pub(crate) labels: BTreeMap<String, u16>,
    /// 已回填的跳转表：`(目标标签, 跳转指令地址, 目标地址)`（**crate 内部**，产物里没有）。
    ///
    /// 为什么要有它：从字节流里扫 `02 hi lo` 会把操作数里的 `0x02` 当成 `LJMP`（假阳性），
    /// 而"`continue` 的 `LJMP` 目标 = 增量落点"这种断言必须**精确**。测试直接用这张表。
    pub(crate) jumps: Vec<(String, u16, u16)>,
}

/// UART **行缓冲**的隐藏槽（每实例固定一块；只在程序真的用到行缓冲 API 时分配）。
///
/// 出处/口径对齐 C 端真机运行时：`crates/zl-rt/runtime/zl_rt.h` 的
/// `#define ZL_UART_LINE_MAX 32u`、`zl_rt_bare.c` 的 `uart_buf/uart_len/uart_line_ready/
/// uart_rx_drop` 与 `uart_drain()`/`zl_uart_take_line()`。8051 只有 UART1（单实例），
/// 所以这里只留一组固定槽；多实例/其它串口在 `lower` 点名。
const RX_LINE: &str = "$rxline"; // XDATA 32 B 行缓冲
const RX_LEN: &str = "$rxlen"; // DATA u8 当前行长
const RX_READY: &str = "$rxready"; // DATA u8 有完整行待取
const RX_DROP: &str = "$rxdrop"; // DATA u16 rx_dropped（饱和到 65535）
const RX_I: &str = "$rxi"; // DATA u8 拷贝下标
const RX_N: &str = "$rxn"; // DATA u8 本次交付长度
const RX_BYTE: &str = "$rxbyte"; // DATA u8 转存字节
/// 发送超时丢弃计数（u16 饱和；`tx_dropped()` 零扩展成 u32）。
const TX_DROP: &str = "$txdrop";

/// 这段语句用不用 UART 行缓冲（`take_line`/`rx_len`/`rx_dropped`）。
fn stmts_use_uart_line(body: &[Stmt]) -> bool {
    body.iter().any(|s| match s {
        Stmt::UartTakeLine { .. } | Stmt::UartRxLen { .. } | Stmt::UartRxDropped { .. } => true,
        Stmt::If {
            then, otherwise, ..
        } => stmts_use_uart_line(then) || stmts_use_uart_line(otherwise),
        Stmt::While { body, .. } | Stmt::LoopForever { body } => stmts_use_uart_line(body),
        _ => false,
    })
}

/// 这段语句要不要 `$txdrop` 槽（`tx_dropped()` 取值，或任何 UART 写——写超时会自增）。
fn stmts_use_tx_drop(body: &[Stmt]) -> bool {
    body.iter().any(|s| match s {
        Stmt::UartTxDropped { .. }
        | Stmt::ConsoleWrite { .. }
        | Stmt::ConsoleWriteStr { .. }
        | Stmt::ConsoleWriteDec { .. } => true,
        Stmt::If {
            then, otherwise, ..
        } => stmts_use_tx_drop(then) || stmts_use_tx_drop(otherwise),
        Stmt::While { body, .. } | Stmt::LoopForever { body } => stmts_use_tx_drop(body),
        _ => false,
    })
}

/// 程序里所有**出现过的波特率**：初始化值 + 每个 `baud(…)` 调用的值。
///
/// 改速后"等 TI 上界"必须按**最慢**的波特率算（慢波特率下一位发得久），否则改速后会误超时。
fn program_uart_bauds(program: &Program) -> Vec<u32> {
    fn walk(body: &[Stmt], out: &mut Vec<u32>) {
        for s in body {
            match s {
                Stmt::UartSetBaud { baud, .. } => out.push(*baud),
                Stmt::If {
                    then, otherwise, ..
                } => {
                    walk(then, out);
                    walk(otherwise, out);
                }
                Stmt::While { body, .. } | Stmt::LoopForever { body } => walk(body, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    if let Some(b) = program.uart1_baud {
        out.push(b);
    }
    // **模式 0/2 是固定波特率**（task-254）：等 TI 的上界按等效波特率算——模式 0 = SYSclk/12、
    // 模式 2 = SYSclk/64（`UART_M0x6=0`/`SMOD=0` 是本批固定值；手册 §16.3.5 印刷 p.552-553、
    // §16.3.7 p.556）。缺板级时钟时不加（写路径另有 `E8002` 缺时钟检查）。
    if program.clock_hz > 0 {
        match program.uart1_mode {
            0 => out.push(program.clock_hz / 12),
            2 => out.push(program.clock_hz / 64),
            _ => {}
        }
    }
    walk(&program.main, &mut out);
    if let Some(t) = &program.timer0 {
        walk(&t.body, &mut out);
    }
    for f in &program.fns {
        walk(&f.body, &mut out);
    }
    out
}

/// 整个程序（main/ISR/所有函数体）用不用行缓冲。
fn program_uses_uart_line(program: &Program) -> bool {
    stmts_use_uart_line(&program.main)
        || program
            .timer0
            .as_ref()
            .is_some_and(|t| stmts_use_uart_line(&t.body))
        || program.fns.iter().any(|f| stmts_use_uart_line(&f.body))
}

/// 这个程序用不用得到系统时钟（Timer0 重装数 / UART 等待上界）。
///
/// 只扫语句形状：`ConsoleWrite*` 与 `timer0` 需要时钟；`GpioWrite`/`GpioToggle` 不需要。
fn program_needs_clock(program: &Program) -> bool {
    fn stmts_need_clock(body: &[Stmt]) -> bool {
        body.iter().any(|s| match s {
            Stmt::ConsoleWrite { .. }
            | Stmt::ConsoleWriteStr { .. }
            | Stmt::ConsoleWriteDec { .. } => true,
            Stmt::If {
                then, otherwise, ..
            } => stmts_need_clock(then) || stmts_need_clock(otherwise),
            Stmt::While { body, .. } | Stmt::LoopForever { body } => stmts_need_clock(body),
            Stmt::Let { init, .. } | Stmt::Assign { value: init, .. } => {
                // 表达式里没有串口写（那在 IR 里是语句形状），所以这里只看语句形状。
                let _ = init;
                false
            }
            Stmt::GpioWrite { .. } | Stmt::GpioToggle { .. } => false,
            // 数组元素写：纯内存寻址（`MOVX`/`@R0`），不碰时基。
            Stmt::IndexAssign { .. } => false,
            // 配 I/O 模式：两条 `ORL/ANL direct,#imm`，不碰任何时基。
            Stmt::PortMode { .. } => false,
            // 硬件 I²C probe：MSSPEED 已在**下译期**按 SYSclk 算成常量（§21.3.1 p.737），
            // 运行期只写寄存器/轮询 MSIF，不再需要时基。
            Stmt::I2cProbe { .. } => false,
            Stmt::I2cWrite { .. } | Stmt::I2cRead { .. } | Stmt::I2cWriteRead { .. } => false,
            // 硬件 SPI：SPR 在下译期按 SYSclk 算成常量（§20.2.2 p.714），运行期只写寄存器/轮询 SPIF。
            Stmt::SpiWrite { .. } | Stmt::SpiTransfer { .. } => false,
            // UART2 初始化/接收：寄存器在下译期算好（Timer2 重装值），运行期不碰时基
            //（发送等待上界由 `ConsoleWrite*` 的时钟需求覆盖）。
            Stmt::Uart2Init { .. } | Stmt::Uart2Read { .. } => false,
            Stmt::Uart34Init { .. } | Stmt::Uart34Read { .. } => false,
            Stmt::UartRingInit { .. } | Stmt::UartIsr { .. } | Stmt::UartRingRead { .. } => false,
            Stmt::UartTxInit { .. }
            | Stmt::UartTxWrite { .. }
            | Stmt::UartTxQueueDropped { .. } => false,
            Stmt::UartRingDropped { .. } => false,
            Stmt::UartIrqPriority { .. } | Stmt::Timer0IrqPriority { .. } => false,
            Stmt::AdcInitEpwmt { .. } | Stmt::PwmaTriggerAdc { .. } | Stmt::AdcReadEpwmt { .. } => {
                false
            }
            // ADC：SPEED 已在**下译期**按 SYSclk 算成常量（§19.1.2 p.680），运行期只写寄存器/轮询 flag。
            Stmt::AdcRead { .. }
            | Stmt::AdcReadMv { .. }
            | Stmt::AdcMvCalib { .. }
            | Stmt::AdcReadMvIrq { .. }
            | Stmt::AdcReadMvFromRaw { .. }
            | Stmt::AdcInitContinuous { .. }
            | Stmt::AdcReadContinuous { .. } => false,
            // ADC 中断模式：初始化要 `adc_power_wait`（按 SYSclk 的粗略等待）⇒ 需要时钟；
            // `read()` 只是等就绪标志/搬字节，与时钟无关。
            Stmt::AdcIrqInit { .. } => true,
            Stmt::AdcReadLatest { .. } | Stmt::AdcIrqPriority { .. } => false,
            Stmt::PwmIrqInit
            | Stmt::PwmIrqCount { .. }
            | Stmt::PwmIrqCountReset { .. }
            | Stmt::AdcIrqCount { .. }
            | Stmt::PwmIrqPriority { .. } => false,
            // ADC 中断计数「取走」（task-235）：只 `MOV A,direct`/`MOV direct,A` + `CLR A`，
            // 不读时钟、不写 XFR（计数槽在 DATA）。
            Stmt::AdcIrqCountReset { .. } => false,
            // PWM：PSCR/ARR 都已在下译期算成常量（§22 印刷 p.775/830），运行期只写寄存器。
            Stmt::PwmInit { .. }
            | Stmt::PwmPairInit { .. }
            | Stmt::PwmGroupInit { .. }
            | Stmt::PwmChannelInit { .. }
            | Stmt::PwmStart { .. }
            | Stmt::PwmSetPercent { .. }
            | Stmt::PwmSetRaw { .. }
            | Stmt::PwmEnable { .. }
            | Stmt::PwmDisable { .. }
            | Stmt::PwmSetHz { .. }
            | Stmt::PwmCcIrqInit { .. }
            | Stmt::PwmCcIsr { .. }
            | Stmt::PwmPairEnable
            | Stmt::PwmPairDisable { .. } => false,
            // 轮询 `SCON.RI`：只取决于"有没有字节"，与时钟无关（**非阻塞**，不等）；
            // UART 本身的初始化（波特率）才是要时钟的那一步，由 `compile` 单独判。
            Stmt::UartRead { .. } => false,
            // `break` / `continue` / `continue` 落点标记 = 纯跳转，不需要时钟。
            Stmt::Break | Stmt::Continue | Stmt::ContinueTarget => false,
            // `return`/调用本身不碰时基；被调函数体在下面单独扫（保守：全部函数都扫）。
            Stmt::Return(_) | Stmt::Call { .. } | Stmt::CallAssign { .. } => false,
            // 行缓冲/发送收尾：UART1 的初始化（波特率）才是要时钟的那一步，由 `compile` 单独判。
            Stmt::UartTakeLine { .. }
            | Stmt::UartRxLen { .. }
            | Stmt::UartRxDropped { .. }
            | Stmt::UartFlush { .. }
            | Stmt::UartSetBaud { .. }
            | Stmt::UartTxDropped { .. } => false,
        })
    }
    program.timer0.is_some()
        || stmts_need_clock(&program.main)
        || program.fns.iter().any(|f| stmts_need_clock(&f.body))
}

/// **ADC 完成中断 ISR 的内部函数名**（task-219b）：`lower` 合成一个空体函数、emit 在
/// 向量 `002BH` 放 `LJMP isr_adc` 并按中断包装发射（清 ADC_FLAG → 读结果 → 置就绪 →
/// 重写 ADC_START 续转）。用户语法写不出。
pub const ADC_ISR_FN: &str = "__zl_adc_isr";

/// **PWM 更新中断 ISR 的内部函数名**（task-219b 收尾）：`lower` 合成一个空体函数、emit 在
/// 向量 `00D3H` 放 `LJMP isr_pwm` 并按中断包装发射（写 0 清 `UIF` → 32 位计数 +1 → `RETI`）。
/// 用户语法写不出。
pub const PWM_ISR_FN: &str = "__zl_pwm_isr";

/// **PWMA 比较中断 ISR 的内部函数名**（task-257）：`lower` 合成一个空体函数、emit 在向量
/// `00D3H`（与更新中断共用）放 `LJMP isr_pwm_cc` 并按中断包装发射：保存 ACC/PSW/DPL/DPH →
/// **清本通道 CCxIF**（`PWMA_SR1` = FEC5H，写 0 清）→ 32 位计数 +1 → `RETI`。用户语法写不出。
pub const PWM_CC_ISR_FN: &str = "__zl_pwm_cc_isr";

/// 编译一个 [`Program`]。
pub fn compile(program: &Program) -> Result<Image, CgError> {
    // 时钟**只在真正需要它的时候**才要求：Timer0 的重装数、UART 的"等 TI 上界"。
    // 纯 GPIO 程序（闪灯/翻转）不需要任何时基 —— 以前无条件拒绝 clock_hz = 0，会把
    // "GPIO-only、没有板级 [clock]" 的程序挡在门外，而它其实完全编得出来。
    // 声明了 Uart ⇒ 一定会初始化 UART1（波特率重装数 + `SCON` 的 `REN`）：
    // 这一步需要系统时钟。以前只有"写"才会触发 `program_needs_clock`，于是
    // **只收不发**的程序会走到 `emit_uart1_init` 里算出 0 Bd 才报"波特率误差"——
    // 那个报错说的是错的那件事（真因是缺板级时钟）。
    if program.uart1_baud.is_some() && program.clock_hz == 0 {
        return Err(CgError::unsupported(
            "时钟未知",
            "程序声明了 `Uart`：UART1 初始化（`TH1/TL1` 重装数、`SCON` 的 `REN=1`）需要系统时钟，\
             而 `Program.clock_hz` 是 0（板级事实缺失）",
        ));
    }
    if program.clock_hz == 0 && program_needs_clock(program) {
        return Err(CgError::unsupported(
            "时钟未知",
            "程序用到 Timer0（`every`）或串口写，而 `Program.clock_hz` 是 0：             重装数与等待上界都必须有系统时钟（板级事实）",
        ));
    }
    let mut globals = program.globals.clone();
    collect_lets(&program.main, &mut globals)?;
    if let Some(t) = &program.timer0 {
        collect_lets(&t.body, &mut globals)?;
    }
    for f in &program.fns {
        collect_lets(&f.body, &mut globals)?;
    }
    let mut types: BTreeMap<String, Type> = BTreeMap::new();
    for g in &globals {
        if let Some(prev) = types.insert(g.name.clone(), g.ty)
            && prev != g.ty
        {
            return Err(CgError::unsupported(
                "同名不同类型",
                format!("变量 `{}` 同时被声明为 {prev:?} 与 {:?}", g.name, g.ty),
            ));
        }
    }

    let mut plan = MemoryPlan::new();
    // 临时变量的池子（8 个 2 B 槽，DATA 的 30H 起）：二元运算按**栈**取一对，
    // 嵌套表达式用更深的一对，兄弟表达式复用同一对 —— 不会出现"右操作数把左操作数冲掉"。
    for i in 0..crate::emit::TEMP_SLOTS {
        plan.alloc(&format!("$t{i}"), 2, Space::Data)?;
    }
    for g in &globals {
        match g.space {
            SpaceHint::Auto => {
                plan.alloc_auto(&g.name, g.bytes(), g.is_buffer())?;
            }
            SpaceHint::Data => {
                plan.alloc(&g.name, g.bytes(), Space::Data)?;
            }
            SpaceHint::Xdata => {
                plan.alloc(&g.name, g.bytes(), Space::Xdata)?;
            }
        }
    }

    // ── UART 发送超时丢弃计数（写超时路径自增；只在程序有 UART 写/`tx_dropped()` 时分配）──
    if stmts_use_tx_drop(&program.main)
        || program
            .timer0
            .as_ref()
            .is_some_and(|t| stmts_use_tx_drop(&t.body))
        || program.fns.iter().any(|f| stmts_use_tx_drop(&f.body))
    {
        plan.alloc(TX_DROP, 2, Space::Data)?;
        types.insert(TX_DROP.to_string(), Type::U16);
    }
    // 等 TI 上界按**程序里出现过的所有波特率里最慢的那个**算（改速后不会误超时）。
    let ti_wait_count = program_uart_bauds(program)
        .into_iter()
        .filter(|b| *b != 0)
        .map(|b| {
            let cycles = 10u64 * u64::from(program.clock_hz) / u64::from(b);
            cycles.clamp(1, u64::from(u16::MAX)) as u16
        })
        .max()
        .unwrap_or(u16::MAX);

    // ── UART 行缓冲（每实例固定 32 B XDATA；只在用到 `take_line`/`rx_len`/`rx_dropped`
    // 时分配 —— 不用行缓冲的程序产物逐字节不变，见 `stmts_use_uart_line`）──
    if program_uses_uart_line(program) {
        plan.alloc(RX_LINE, u16::from(crate::mem::UART_LINE_MAX), Space::Xdata)?;
        for (name, ty) in [
            (RX_LEN, Type::U8),
            (RX_READY, Type::U8),
            (RX_DROP, Type::U16),
            (RX_I, Type::U8),
            (RX_N, Type::U8),
            (RX_BYTE, Type::U8),
        ] {
            plan.alloc(name, ty.size(), Space::Data)?;
            types.insert(name.to_string(), ty);
        }
    }

    // ── 8051 的"静态帧"：形参槽 / 返回值槽（每函数**固定地址**，不做栈帧/重入）──
    //
    // 全部放 **DATA**：形参数组基址要能被 `MOV A,direct` 读出来拼 DPTR；DATA 不够就报错
    // （`CgError::out_of_memory`），不静默挪到 XDATA（那要多一层 `MOVX` 取值）。
    for f in &program.fns {
        for p in &f.params {
            let size = match p.kind {
                ParamKind::Scalar(t) => t.size(),
                ParamKind::Array { .. } => 2, // 数组基址（u16 XDATA 地址）
            };
            plan.alloc(&p.name, size, Space::Data)?;
        }
        if let Some(ret) = f.ret {
            plan.alloc(&format!("{}$ret", f.name), ret.size(), Space::Data)?;
        }
    }
    // 形参标量/返回槽也要进类型表（`place()`/`type_of()` 靠它查类型）。
    for f in &program.fns {
        for p in &f.params {
            match p.kind {
                ParamKind::Scalar(t) => {
                    if let Some(prev) = types.insert(p.name.clone(), t)
                        && prev != t
                    {
                        return Err(CgError::internal(format!(
                            "形参 `{}` 类型不一致（{prev:?} / {t:?}）",
                            p.name
                        )));
                    }
                }
                ParamKind::Array { .. } => {}
            }
        }
        if let Some(ret) = f.ret {
            types.insert(format!("{}$ret", f.name), ret);
        }
    }
    let mut fns: BTreeMap<String, Function> = BTreeMap::new();
    let mut param_arrays: BTreeMap<String, (u16, Type, u16)> = BTreeMap::new();
    for f in &program.fns {
        for p in &f.params {
            if let ParamKind::Array { elem, len } = p.kind {
                let slot = plan
                    .lookup(&p.name)
                    .ok_or_else(|| CgError::internal(format!("形参 `{}` 没分配槽", p.name)))?
                    .addr;
                param_arrays.insert(p.name.clone(), (len, elem, slot));
            }
        }
        if fns.insert(f.name.clone(), f.clone()).is_some() {
            return Err(CgError::internal(format!("函数 `{}` 重复定义", f.name)));
        }
    }

    let mut e = Emit {
        asm: Assembler::new(),
        plan: &plan,
        types,
        globals: globals
            .iter()
            .map(|g| (g.name.clone(), g.clone()))
            .collect(),
        fns,
        param_arrays,
        cur_fn: None,
        ti_wait_count,
        clock_hz: program.clock_hz,
        uart1_baud: program.uart1_baud,
        label_seq: 0,
        temp_top: 0,
        loops: Vec::new(),
        fn_epilogue: None,
        notes: Vec::new(),
    };

    // 复位向量 + Timer0 向量（000BH，见 §10.1 p.833）。
    e.asm.label("reset")?;
    e.asm.ljmp("main");
    e.asm.pad_to(0x0B);
    if program.timer0.is_some() {
        e.asm.ljmp("isr_timer0");
    }
    // UART1~4 中断向量（§12.3 中断列表 印刷 p.372：UART1=0023H/次序4/ES、UART2=0043H/
    // 次序8/ES2、UART3=008BH/次序17/ES3、UART4=0093H/次序18/ES4；请求位 SxRI||SxTI）。
    // 只有存在对应内部合成 ISR（`__zl_uartN_rx_isr`）时才放 LJMP。
    let has_isr = |u: u8| {
        program
            .fns
            .iter()
            .any(|f| uart_isr_fn_uart(&f.name) == Some(u))
    };
    for (addr, u) in [(0x23usize, 1u8), (0x43, 2), (0x8B, 3), (0x93, 4)] {
        if has_isr(u) {
            e.asm.pad_to(addr);
            e.asm.ljmp(&uart_isr_label(u));
        }
    }
    // **ADC 完成中断向量 `002BH`**（task-219b；§12.3 中断列表 印刷 p.372：ADC 次序 5、
    // 请求位 ADC_FLAG、允许位 EADC）。`002BH + 3 = 002EH < 0030H` ⇒ 不影响主代码起点。
    if program.fns.iter().any(|f| f.name == ADC_ISR_FN) {
        e.asm.pad_to(0x2B);
        e.asm.ljmp("isr_adc");
    }
    // **PWM 更新中断向量 `00D3H`**（task-219b 收尾；§12.3 印刷 p.373：PWMA 次序 26、
    // 请求位 PWMA_SR、允许位 PWMA_IER）。`00D3H+3 = 00D6H` 在 0x30 之后 ⇒ 主代码起点
    // 要顺延到 0xD6（否则 main 与向量重叠）。
    if program.fns.iter().any(|f| f.name == PWM_ISR_FN) {
        e.asm.pad_to(0xD3);
        e.asm.ljmp("isr_pwm");
    }
    // **PWMA 比较中断向量 `00D3H`**（task-257）：与更新中断**共用**同一向量（§12.3 印刷 p.373
    // 的 PWMA 行只有一条），本批两者互斥 ⇒ 同一条 `LJMP` 只指向一个 ISR。
    if program.fns.iter().any(|f| f.name == PWM_CC_ISR_FN) {
        e.asm.pad_to(0xD3);
        e.asm.ljmp("isr_pwm_cc");
    }
    // 主代码起点：无 UART2~4 ISR 时仍是 0x30（既有产物逐字节不变）；有则顺延到最高
    // 向量之后（0043H/008BH/0093H 在 0x30 之后，不能与 main 重叠）。
    let mut code_start = 0x30usize;
    if program
        .fns
        .iter()
        .any(|f| f.name == PWM_ISR_FN || f.name == PWM_CC_ISR_FN)
    {
        code_start = code_start.max(0xD3 + 3);
    }
    for (addr, u) in [(0x43usize, 2u8), (0x8B, 3), (0x93, 4)] {
        if has_isr(u) {
            code_start = code_start.max(addr + 3);
        }
    }
    e.asm.pad_to(code_start);

    // **`main` 从 0x30 起**：复位向量的 `LJMP main` 必须落在初始化代码之前，
    // 否则 GPIO 模式 / Timer0 / UART 的初始化会被整段跳过（示例 `blink8051` 抓到过）。
    e.asm.label("main")?;

    // 初始化：GPIO 推挽、UART1（可选）、Timer0（可选）。
    let pins = collect_pins(&program.main, program.timer0.as_ref(), &program.fns);
    e.emit_gpio_init(&pins);
    // 模式 1（缺省）走定时器路径；模式 0/2 是固定波特率、不占用定时器（task-254）。
    if program.uart1_mode == 1 {
        if let Some(baud) = program.uart1_baud {
            e.emit_uart1_init(baud, program.uart1_12t)?;
        }
    } else {
        e.emit_uart1_fixed_init(program.uart1_mode)?;
    }
    if let Some(t) = &program.timer0 {
        e.emit_timer0_init(t)?;
    }

    e.emit_stmts(&program.main)?;
    e.asm.label("main_end")?;
    e.asm.sjmp("main_end");

    // 用户函数：`main` 之后、ISR 之前发射（ISR 保持在镜像最后，既有"最后一条是 RETI"断言不变）。
    for f in &program.fns {
        if uart_isr_fn_uart(&f.name).is_some() || f.name == PWM_ISR_FN || f.name == PWM_CC_ISR_FN {
            continue; // ISR 在镜像最后、按中断包装发射（见下）
        }
        e.emit_function(f)?;
    }

    if let Some(t) = &program.timer0 {
        e.asm.label("isr_timer0")?;
        // 8051 的中断**只压 PC**：`ACC`、`PSW`（`CY`）、以及本后端的临时变量区（DATA）
        // 都会被 ISR 覆盖。ISR 只要真的用了它们，入口/出口就必须自己保存/恢复 ——
        // 否则主循环里 `MOV A,lo; SUBB A,hi` 这种两条指令一组的序列被中断切开就会算错。
        // 分析是"保守的白名单"：只有确定不碰 ACC/PSW/temp 的语句才不触发保存，
        // 所以 `blink8051` 那种"ISR 里只有一条 `CLR P3.4`"的产物**逐字节不变**。
        let clob = isr_clobber(&t.body, e.plan);
        let tmp_base = e.plan.lookup("$t0").map(|a| a.addr as u8).unwrap_or(0x30);
        if clob.acc {
            e.asm.push(regs::ACC);
            e.asm.push(regs::PSW);
        }
        if clob.temps {
            for i in 0..(2 * crate::emit::TEMP_SLOTS) as u8 {
                e.asm.push(tmp_base + i);
            }
            e.asm.push(0x06); // R6
            e.asm.push(0x07); // R7
        }
        if clob.dptr {
            e.asm.push(regs::DPL);
            e.asm.push(regs::DPH);
        }
        // `@R0` 间接寻址只用 R0（`@Ri` 只认 R0/R1）；bank 0 的 R0 直接地址是 00H
        // （本后端从不写 PSW，RS0/RS1 保持复位值 = bank 0，手册 §10.2.1 p.834）。
        if clob.r0 {
            e.asm.push(0x00); // PUSH R0
        }
        e.emit_stmts(&t.body)?;
        if clob.r0 {
            e.asm.pop(0x00); // POP R0
        }
        if clob.dptr {
            e.asm.pop(regs::DPH);
            e.asm.pop(regs::DPL);
        }
        if clob.temps {
            e.asm.pop(0x07); // R7
            e.asm.pop(0x06); // R6
            for i in (0..(2 * crate::emit::TEMP_SLOTS) as u8).rev() {
                e.asm.pop(tmp_base + i);
            }
        }
        if clob.acc {
            e.asm.pop(regs::PSW);
            e.asm.pop(regs::ACC);
        }
        e.asm.reti();
    }

    for u in 1..=4u8 {
        let Some(f) = program
            .fns
            .iter()
            .find(|f| uart_isr_fn_uart(&f.name) == Some(u))
        else {
            continue;
        };
        e.asm.label(&uart_isr_label(u))?;
        // 8051 中断只压 PC：ISR 体用 ACC/R7/DPTR（环形缓冲在 XDATA）⇒ 自己保存/恢复。
        e.asm.push(regs::ACC);
        e.asm.push(regs::PSW);
        e.asm.push(regs::DPL);
        e.asm.push(regs::DPH);
        e.asm.push(0x07); // R7（bank 0 直接地址 07H；本后端从不写 PSW）
        e.emit_stmts(&f.body)?;
        e.asm.pop(0x07);
        e.asm.pop(regs::DPH);
        e.asm.pop(regs::DPL);
        e.asm.pop(regs::PSW);
        e.asm.pop(regs::ACC);
        e.asm.reti();
    }

    // **ADC 完成中断 ISR**（task-219b）：向量 002BH。8051 中断只压 PC ⇒ 自己保存 ACC/PSW；
    // 体 = 清 ADC_FLAG（B5 写 0，p.678）→ 读 12 位结果写隐藏槽 → 就绪=1 → 重写 ADC_START
    // 续转（手册 ISR 例 印刷 p.690-691）→ 恢复 → RETI。
    if program.fns.iter().any(|f| f.name == ADC_ISR_FN) {
        let latest = e.place("__zl_adc_latest")?;
        let ready = e.place("__zl_adc_ready")?.addr as u8;
        // **lazy 计数（task-235）**：只有程序里真的用过 `AnalogIn.irq_count_reset()` 时
        // `lower` 才分配 `__zl_adc_irqs`；没用过 ⇒ 下面的 INC 链整段不出现 ⇒ 既有
        // ADC 中断产物逐字节不变（与 `tx_dropped()`/`rx_dropped()` 的 lazy 插桩同口径）。
        let adc_cnt = e.plan.lookup("__zl_adc_irqs").map(|a| a.addr as u8);
        e.asm.label("isr_adc")?;
        e.asm.push(regs::ACC);
        e.asm.push(regs::PSW);
        e.asm.anl_direct_imm(0xBC, 0xDF); // 清 ADC_FLAG（软件写 0）
        e.adc_read_result_into(latest);
        e.asm.mov_direct_imm(ready, 1);
        if let Some(base) = adc_cnt {
            // 32 位计数 +1（INC 链：低字节回绕则进下一位；与 PWM ISR 同形）。
            // ACC 已在 ISR 入口 PUSH ⇒ 这里可以自由用 `MOV A,direct`。
            e.asm.inc_direct(base);
            let skip: Vec<String> = (0..3).map(|_| e.new_label("adc_cnt_skip")).collect();
            e.asm.mov_a_direct(base);
            e.asm.jnz(&skip[0]);
            e.asm.inc_direct(base + 1);
            e.asm.mov_a_direct(base + 1);
            e.asm.jnz(&skip[1]);
            e.asm.inc_direct(base + 2);
            e.asm.mov_a_direct(base + 2);
            e.asm.jnz(&skip[2]);
            e.asm.inc_direct(base + 3);
            for s in &skip {
                e.asm.label(s)?;
            }
        }
        e.asm.orl_direct_imm(0xBC, 0x40); // 重写 ADC_START 续转
        e.asm.pop(regs::PSW);
        e.asm.pop(regs::ACC);
        e.asm.reti();
    }

    // **PWM 更新中断 ISR**（task-219b 收尾）：向量 00D3H。8051 中断只压 PC ⇒ 自己保存
    // ACC/PSW/DPL/DPH（ISR 用 MOVX 读/写 XFR）。体 = **写 0 清 `UIF`**
    //（`PWMx_SR1 = FEC5H` 的 B0"由软件清 0"，§22.7.9 印刷 p.817；**不是写 1 清**）
    // → 32 位隐藏计数 +1 → 恢复 → RETI。
    if program.fns.iter().any(|f| f.name == PWM_ISR_FN) {
        let cnt = e.place("__zl_pwm_irqs")?;
        e.asm.label("isr_pwm")?;
        e.asm.push(regs::ACC);
        e.asm.push(regs::PSW);
        e.asm.push(regs::DPL);
        e.asm.push(regs::DPH);
        // 写 0 清 UIF（SR1 = FEC5H）：CLR A（E4）+ MOVX @DPTR,A
        e.asm.mov_dptr(0xFEC5);
        e.asm.clr_a();
        e.asm.movx_dptr_a();
        // 32 位计数 +1（INC 链：低字节回绕则进下一位）
        let base = cnt.addr as u8;
        e.asm.inc_direct(base);
        let skip: Vec<String> = (0..3).map(|_| e.new_label("pwm_cnt_skip")).collect();
        e.asm.mov_a_direct(base);
        e.asm.jnz(&skip[0]);
        e.asm.inc_direct(base + 1);
        e.asm.mov_a_direct(base + 1);
        e.asm.jnz(&skip[1]);
        e.asm.inc_direct(base + 2);
        e.asm.mov_a_direct(base + 2);
        e.asm.jnz(&skip[2]);
        e.asm.inc_direct(base + 3);
        for s in &skip {
            e.asm.label(s)?;
        }
        e.asm.pop(regs::DPH);
        e.asm.pop(regs::DPL);
        e.asm.pop(regs::PSW);
        e.asm.pop(regs::ACC);
        e.asm.reti();
    }

    // **PWMA 比较中断 ISR**（task-257）：向量 00D3H（与更新中断共用）。体 =
    // **清本通道 `CCxIF`**（`PWMA_SR1` = FEC5H；**写 0 清** ⇒ 读-改-写 `A & ~(1<<ch)`，
    // 其余位写 1 不受影响）→ 32 位隐藏计数 +1（与更新中断同一个 `__zl_pwm_irqs`）→ RETI。
    if program.fns.iter().any(|f| f.name == PWM_CC_ISR_FN) {
        let channel = program
            .fns
            .iter()
            .find(|f| f.name == PWM_CC_ISR_FN)
            .and_then(|f| {
                f.body.iter().find_map(|s| match s {
                    Stmt::PwmCcIsr { channel } => Some(*channel),
                    _ => None,
                })
            })
            .ok_or_else(|| CgError::internal("PWM 比较中断 ISR 缺通道参数（下译期不变量）"))?;
        let cnt = e.place("__zl_pwm_irqs")?;
        let mask = 1u8 << channel; // CC1IF=B1 … CC4IF=B4（与 CCxIE 同位号）
        e.asm.label("isr_pwm_cc")?;
        e.asm.push(regs::ACC);
        e.asm.push(regs::PSW);
        e.asm.push(regs::DPL);
        e.asm.push(regs::DPH);
        // 读 SR1 → 清本通道位（写 0 清）→ 写回。
        e.asm.mov_dptr(0xFEC5);
        e.asm.movx_a_dptr();
        e.asm.anl_a_imm(!mask);
        e.asm.movx_dptr_a();
        // 32 位计数 +1（与更新中断同形：低字节回绕则进下一位）。
        let base = cnt.addr as u8;
        e.asm.inc_direct(base);
        let skip: Vec<String> = (0..3).map(|_| e.new_label("pwm_cc_cnt_skip")).collect();
        e.asm.mov_a_direct(base);
        e.asm.jnz(&skip[0]);
        e.asm.inc_direct(base + 1);
        e.asm.mov_a_direct(base + 1);
        e.asm.jnz(&skip[1]);
        e.asm.inc_direct(base + 2);
        e.asm.mov_a_direct(base + 2);
        e.asm.jnz(&skip[2]);
        e.asm.inc_direct(base + 3);
        for s in &skip {
            e.asm.label(s)?;
        }
        e.asm.pop(regs::DPH);
        e.asm.pop(regs::DPL);
        e.asm.pop(regs::PSW);
        e.asm.pop(regs::ACC);
        e.asm.reti();
    }

    let resolved = e.asm.finish_resolved()?;
    let code = resolved.code;
    if code.len() > 0x1_0000 {
        return Err(CgError::out_of_memory(format!(
            "代码有 {} B，超过 8051 的 64 KB 程序空间（Intel HEX 的 16 位地址装不下）",
            code.len()
        )));
    }
    let hex = intel_hex(0x0000, &code);
    let symbols = plan
        .allocations()
        .iter()
        .map(|a| (a.name.clone(), a.addr, a.space))
        .collect::<Vec<_>>();
    let mut notes = e.notes;
    notes.push(format!(
        "DATA 用户区已用 {} B / {} B（{:02X}H..{:02X}H）",
        plan.data_used(),
        crate::mem::DATA_END - crate::mem::DATA_FIRST,
        crate::mem::DATA_FIRST,
        crate::mem::DATA_END
    ));
    notes.push(format!(
        "XDATA 已用 {} B / {} B",
        plan.xdata_used(),
        crate::mem::XDATA_LEN
    ));
    let spilled: Vec<String> = plan
        .allocations()
        .iter()
        .filter(|a| a.spilled)
        .map(|a| a.name.clone())
        .collect();
    if !spilled.is_empty() {
        notes.push(format!(
            "DATA 装不下、已**溢出到 XDATA** 的变量：{}（不是静默丢弃）",
            spilled.join(", ")
        ));
    }
    Ok(Image {
        code,
        hex,
        ram: plan,
        symbols,
        notes,
        labels: resolved
            .labels
            .into_iter()
            .map(|(n, a)| (n, a as u16))
            .collect(),
        jumps: resolved
            .jumps
            .into_iter()
            .map(|j| (j.label, j.at as u16, j.target as u16))
            .collect(),
    })
}

/// 用户函数的机器码标签（`zl_fn_<源码名>`；加前缀避免与 `main`/`reset`/`isr_timer0` 撞名）。
fn fn_label(name: &str) -> String {
    format!("zl_fn_{name}")
}

/// 把 `let` 也收进静态分配（骨架不做栈上局部变量；不递归/不重入）。
fn collect_lets(stmts: &[Stmt], out: &mut Vec<Global>) -> Result<(), CgError> {
    for s in stmts {
        match s {
            Stmt::Let { name, ty, .. } => {
                if !out.iter().any(|g| &g.name == name) {
                    out.push(Global {
                        name: name.clone(),
                        ty: *ty,
                        len: 1,
                        space: SpaceHint::Auto,
                    });
                }
            }
            Stmt::If {
                then, otherwise, ..
            } => {
                collect_lets(then, out)?;
                collect_lets(otherwise, out)?;
            }
            Stmt::While { body, .. } => collect_lets(body, out)?,
            Stmt::LoopForever { body } => collect_lets(body, out)?,
            // 返回/调用/取行：没有新的 `let`（值表达式里的变量都已在别处声明）。
            Stmt::Return(_) | Stmt::Call { .. } | Stmt::CallAssign { .. } => {}
            Stmt::UartTakeLine { .. } | Stmt::UartRxLen { .. } | Stmt::UartRxDropped { .. } => {}
            Stmt::UartFlush { .. } | Stmt::UartSetBaud { .. } | Stmt::UartTxDropped { .. } => {}
            _ => {}
        }
    }
    Ok(())
}

/// 收集所有用到的 GPIO（端口, 位），用于初始化推挽模式。
///
/// 扫描 `main`、ISR **与所有用户函数体**（函数里的 `led.high()` 同样要先把脚配成推挽）。
fn collect_pins(stmts: &[Stmt], timer0: Option<&Timer0>, fns: &[Function]) -> BTreeSet<(u8, u8)> {
    fn walk(stmts: &[Stmt], out: &mut BTreeSet<(u8, u8)>) {
        for s in stmts {
            match s {
                Stmt::GpioWrite { port, bit, .. } | Stmt::GpioToggle { port, bit } => {
                    out.insert((*port, *bit));
                }
                Stmt::If {
                    then, otherwise, ..
                } => {
                    walk(then, out);
                    walk(otherwise, out);
                }
                Stmt::While { body, .. } => walk(body, out),
                Stmt::LoopForever { body } => walk(body, out),
                _ => {}
            }
        }
    }
    let mut out = BTreeSet::new();
    walk(stmts, &mut out);
    if let Some(t) = timer0 {
        walk(&t.body, &mut out);
    }
    for f in fns {
        walk(&f.body, &mut out);
    }
    out
}

/// 中断服务程序会覆盖哪些"主循环正在用的东西"（**保守估计**：拿不准就算要保存）。
///
/// 8051 的硬件中断只把 PC 压栈 —— `ACC`、`PSW`（含 `CY`）、以及所有 RAM（本后端的临时
/// 变量区在 DATA 的 `30H` 起）都保持原样、会被 ISR 直接改写。所以 ISR 入口/出口必须
/// 自己保存/恢复它真正用到的那几样，否则主循环里 `MOV A,lo` / `SUBB A,hi` 这种
/// "两条指令一算"的序列被中断切开就会算错（打印出错误的数字、甚至走错分支）。
///
/// 这里的策略是**白名单**：只有能一眼看出"不碰 ACC/PSW/RAM"的语句才返回"不用保存"，
/// 其余一律算"要保存"。这样一来：
///
/// * `blink8051`（ISR 里只有 `CLR P3.4`）的 ISR 仍然只有 `C2 B4 32`，产物**逐字节不变**；
/// * 任何真的在 ISR 里做算术/打印的程序都会自动带上 `PUSH ACC/PSW` 与临时变量区的保存。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Clobber {
    /// 覆盖 `ACC` **和** `PSW`（`CY` 在 PSW 里，两者一起保存；保守但一条不落）。
    acc: bool,
    /// 覆盖临时变量区（`$t0..$t7`）与 `R6`/`R7`（[`Emit::emit_uart_byte_from_a`] 的超时计数）。
    temps: bool,
    /// 覆盖 `DPTR`（只有 XDATA 访问会用到）。
    dptr: bool,
    /// 覆盖 `R0`（只有 **DATA 数组的 `@R0` 间接寻址**会用到；`@Ri` 只认 R0/R1）。
    ///
    /// 为什么必须单独记：8051 的 `@R0` 寻址是"两条指令一组"（`MOV R0,A` 之后才是
    /// `MOV A,@R0`），中间被中断且 ISR 也用 `@R0` 就会把地址改掉。ISR 只要碰 R0，
    /// 入口/出口就得自己 `PUSH/POP 00H`。
    r0: bool,
}

impl Clobber {
    fn merge(&mut self, other: Clobber) {
        self.acc |= other.acc;
        self.temps |= other.temps;
        self.dptr |= other.dptr;
        self.r0 |= other.r0;
    }
}

/// 表达式里有没有 **DATA 数组的 `@R0` 间接访问**（⇒ 会改 R0）。
///
/// 保守：查不到分配就按"会"算（宁多存一个字节，不算错）。
fn expr_uses_at_r0(e: &Expr, plan: &MemoryPlan) -> bool {
    match e {
        Expr::Index { name, index } => {
            plan.lookup(name)
                .map(|a| a.space == Space::Data)
                .unwrap_or(true)
                || expr_uses_at_r0(index, plan)
        }
        Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) | Expr::Div(a, b) | Expr::Rem(a, b) => {
            expr_uses_at_r0(a, plan) || expr_uses_at_r0(b, plan)
        }
        Expr::Shl(a, _) | Expr::Shr(a, _) => expr_uses_at_r0(a, plan),
        Expr::Cast(a, _) | Expr::CastChecked(a, _) => expr_uses_at_r0(a, plan),
        Expr::U8(_) | Expr::U16(_) | Expr::U32(_) | Expr::Var(_) | Expr::GpioBit { .. } => false,
    }
}

/// 语句里有没有 DATA 数组的 `@R0` 间接访问（⇒ 会改 R0）。结构同 [`s_may_use_xdata`]。
fn s_uses_at_r0(s: &Stmt, plan: &MemoryPlan) -> bool {
    let cond_uses = |c: &Cond| expr_uses_at_r0(&c.left, plan) || expr_uses_at_r0(&c.right, plan);
    match s {
        Stmt::Let { init, .. } => expr_uses_at_r0(init, plan),
        Stmt::Assign { value, .. } => expr_uses_at_r0(value, plan),
        Stmt::IndexAssign { name, index, value } => {
            plan.lookup(name)
                .map(|a| a.space == Space::Data)
                .unwrap_or(true)
                || expr_uses_at_r0(index, plan)
                || expr_uses_at_r0(value, plan)
        }
        Stmt::GpioWrite { value, .. } => expr_uses_at_r0(value, plan),
        Stmt::ConsoleWrite { value, .. } | Stmt::ConsoleWriteDec { value, .. } => {
            expr_uses_at_r0(value, plan)
        }
        Stmt::ConsoleWriteStr { .. }
        | Stmt::GpioToggle { .. }
        | Stmt::PortMode { .. }
        | Stmt::I2cProbe { .. }
        | Stmt::I2cWrite { .. }
        | Stmt::I2cRead { .. }
        | Stmt::I2cWriteRead { .. }
        | Stmt::SpiWrite { .. }
        | Stmt::SpiTransfer { .. }
        | Stmt::AdcRead { .. }
        | Stmt::AdcReadMv { .. }
        | Stmt::AdcMvCalib { .. }
        | Stmt::AdcReadMvIrq { .. }
        | Stmt::AdcReadMvFromRaw { .. }
        | Stmt::AdcInitContinuous { .. }
        | Stmt::AdcReadContinuous { .. }
        | Stmt::AdcIrqInit { .. }
        | Stmt::AdcReadLatest { .. }
        | Stmt::AdcIrqPriority { .. }
        | Stmt::PwmIrqInit
        | Stmt::PwmIrqPriority { .. }
        | Stmt::PwmIrqCount { .. }
        | Stmt::PwmIrqCountReset { .. }
        | Stmt::AdcIrqCountReset { .. }
        | Stmt::AdcIrqCount { .. }
        | Stmt::PwmInit { .. }
        | Stmt::PwmPairInit { .. }
        | Stmt::PwmGroupInit { .. }
        | Stmt::PwmChannelInit { .. }
        | Stmt::PwmStart { .. }
        | Stmt::PwmSetPercent { .. }
        | Stmt::PwmSetRaw { .. }
        | Stmt::PwmEnable { .. }
        | Stmt::PwmDisable { .. }
        | Stmt::PwmSetHz { .. }
        | Stmt::PwmCcIrqInit { .. }
        | Stmt::PwmCcIsr { .. }
        | Stmt::PwmPairEnable
        | Stmt::PwmPairDisable { .. }
        | Stmt::Break
        | Stmt::Continue
        | Stmt::ContinueTarget
        | Stmt::UartRead { .. }
        | Stmt::Uart2Init { .. }
        | Stmt::Uart2Read { .. }
        | Stmt::Uart34Init { .. }
        | Stmt::Uart34Read { .. }
        | Stmt::AdcInitEpwmt { .. }
        | Stmt::PwmaTriggerAdc { .. }
        | Stmt::AdcReadEpwmt { .. }
        | Stmt::UartRingInit { .. }
        | Stmt::UartIsr { .. }
        | Stmt::UartRingRead { .. }
        | Stmt::UartTxInit { .. }
        | Stmt::UartTxWrite { .. } => false,
        Stmt::UartIrqPriority { .. } | Stmt::Timer0IrqPriority { .. } => false,
        Stmt::If {
            cond,
            then,
            otherwise,
        } => {
            cond_uses(cond)
                || then.iter().any(|s| s_uses_at_r0(s, plan))
                || otherwise.iter().any(|s| s_uses_at_r0(s, plan))
        }
        Stmt::While { cond, body } => cond_uses(cond) || body.iter().any(|s| s_uses_at_r0(s, plan)),
        Stmt::LoopForever { body } => body.iter().any(|s| s_uses_at_r0(s, plan)),
        // `return e`：值表达式可能用 `@R0`。
        Stmt::Return(Some(e)) => expr_uses_at_r0(e, plan),
        Stmt::Return(None) => false,
        // 调用：被调函数可能用 `@R0`（保守按"用"算）。
        Stmt::Call { .. } | Stmt::CallAssign { .. } => true,
        // 行缓冲走 DPTR/MOVX，不用 `@R0`；flush 只碰 R6/R7/TI；改速/计数是 `MOV direct,#imm`。
        Stmt::UartTakeLine { .. } | Stmt::UartRxLen { .. } | Stmt::UartRxDropped { .. } => false,
        Stmt::UartFlush { .. } | Stmt::UartSetBaud { .. } | Stmt::UartTxDropped { .. } => false,
        // 发送队列丢弃计数：只 `MOV A,direct`/`MOV direct,A` + 两条 `MOV direct,#0`。
        Stmt::UartTxQueueDropped { .. } => false,
        // 环形缓冲覆盖计数读取：同形（只碰 ACC 与 DATA 槽）。
        Stmt::UartRingDropped { .. } => false,
    }
}

/// 写一个变量会覆盖什么：常量写 DATA 是 `MOV direct,#imm`（什么都不碰）；
/// 常量写 XDATA 要过 `ACC` + `DPTR`；非常量一律过 `ACC` + 临时槽。
fn store_clobber(name: &str, value: &Expr, plan: &MemoryPlan) -> Clobber {
    // 查不到分配就按最坏情况算（宁多存几个字节，不算错）。
    let xdata = plan
        .lookup(name)
        .map(|a| a.space == Space::Xdata)
        .unwrap_or(true);
    match value {
        Expr::U8(_) | Expr::U16(_) | Expr::U32(_) => Clobber {
            acc: xdata,
            temps: false,
            dptr: xdata,
            r0: false,
        },
        _ => Clobber {
            acc: true,
            temps: true,
            dptr: xdata,
            r0: false,
        },
    }
}

/// 一整段 ISR 语句的破坏面（见 [`Clobber`]）。
fn isr_clobber(stmts: &[Stmt], plan: &MemoryPlan) -> Clobber {
    let mut out = Clobber::default();
    for s in stmts {
        let mut c = match s {
            // 一条 `CPL bit`：不碰 ACC/PSW/RAM。
            Stmt::GpioToggle { .. } => Clobber::default(),
            // 硬件 I²C probe：`MOV A/MOV DPTR/MOVX/ANL A` ⇒ 破坏 A 与 DPTR（不动临时槽/R0）。
            Stmt::I2cProbe { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: true,
                r0: false,
            },
            // 写/读/写读：除 A/DPTR 外还用下标临时槽（循环计数）。
            Stmt::I2cWrite { .. } | Stmt::I2cRead { .. } | Stmt::I2cWriteRead { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: true,
                r0: false,
            },
            // SPI：同上（A/DPTR/临时槽；要访问 XDATA 缓冲）。
            Stmt::SpiWrite { .. } | Stmt::SpiTransfer { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: true,
                r0: false,
            },
            // ADC：A + 两个循环计数临时槽（上电稳定等待），不用 DPTR。
            // ADC 中断模式：初始化同样有上电等待循环（两个 DATA 临时槽）；`read()` 只读
            // 隐藏槽/写目标（都在 DATA），只用 A。
            Stmt::AdcRead { .. }
            | Stmt::AdcReadMv { .. }
            | Stmt::AdcMvCalib { .. }
            | Stmt::AdcReadMvIrq { .. }
            | Stmt::AdcReadMvFromRaw { .. }
            | Stmt::AdcInitContinuous { .. }
            | Stmt::AdcReadContinuous { .. }
            | Stmt::AdcIrqInit { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: false,
                r0: false,
            },
            Stmt::AdcReadLatest { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: false,
                r0: false,
            },
            Stmt::AdcIrqPriority { .. } => Clobber {
                acc: false,
                temps: false,
                dptr: false,
                r0: false,
            },
            // PWM 更新中断：初始化/计数用 DPTR（XFR 访问）。这些语句只在 main 里发射；
            // 若将来进 ISR，这里保守按"碰 DPTR"处理。
            // 「取走」变体（task-235）只 `MOV A,direct`/`MOV direct,A` + `CLR A` + EA 位，
            // **不碰 DPTR**（计数槽在 DATA）⇒ 只需保存 ACC。
            Stmt::PwmIrqCountReset { .. }
            | Stmt::AdcIrqCountReset { .. }
            | Stmt::AdcIrqCount { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            Stmt::PwmIrqInit | Stmt::PwmIrqCount { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: true,
                r0: false,
            },
            // PWM 中断优先级：两条 `ORL/ANL direct,#imm`，不碰 ACC/DPTR/临时槽。
            Stmt::PwmIrqPriority { .. } => Clobber {
                acc: false,
                temps: false,
                dptr: false,
                r0: false,
            },
            // UART2 初始化/接收（task-182）：只碰 ACC 与 SFR（无 DPTR/临时槽）。
            Stmt::Uart2Init { .. } | Stmt::Uart2Read { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            // UART3/4 初始化/接收（task-185）：同 UART2，只碰 ACC 与 SFR。
            Stmt::Uart34Init { .. } | Stmt::Uart34Read { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            // PWM 触发 ADC（task-191）：初始化有电源稳定等待（临时槽）；TRGO 配置用 XFR/DPTR。
            Stmt::AdcInitEpwmt { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: false,
                r0: false,
            },
            Stmt::PwmaTriggerAdc { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: true,
                r0: false,
            },
            Stmt::AdcReadEpwmt { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            // UART1 接收中断（task-199）：环形缓冲在 XDATA（DPTR）；ISR 体还要 ACC。
            Stmt::UartRingInit { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            Stmt::UartTxInit { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            Stmt::UartTxWrite { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: true,
                r0: false,
            },
            // 读队列丢弃计数：只碰 ACC 与 DATA 槽。
            Stmt::UartTxQueueDropped { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            Stmt::UartRingDropped { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            Stmt::UartIrqPriority { .. } | Stmt::Timer0IrqPriority { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            Stmt::UartIsr { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: true,
                r0: false,
            },
            Stmt::UartRingRead { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: true,
                r0: false,
            },
            // PWM：XFR 访问用 DPTR/MOVX；set/raw 用临时槽求值。
            Stmt::PwmInit { .. }
            | Stmt::PwmPairInit { .. }
            | Stmt::PwmGroupInit { .. }
            | Stmt::PwmChannelInit { .. }
            | Stmt::PwmStart { .. }
            | Stmt::PwmSetPercent { .. }
            | Stmt::PwmSetRaw { .. }
            | Stmt::PwmEnable { .. }
            | Stmt::PwmDisable { .. }
            | Stmt::PwmSetHz { .. }
            | Stmt::PwmCcIrqInit { .. }
            | Stmt::PwmCcIsr { .. }
            | Stmt::PwmPairEnable
            | Stmt::PwmPairDisable { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: true,
                r0: false,
            },
            // 常量 0/1 是 `CLR/SETB bit`；其它值要先算到临时槽再 `ANL A,#01`。
            Stmt::GpioWrite { value, .. } => match value {
                Expr::U8(0) | Expr::U8(1) => Clobber::default(),
                _ => Clobber {
                    acc: true,
                    temps: true,
                    dptr: false,
                    r0: false,
                },
            },
            Stmt::Let { name, init, .. } => store_clobber(name, init, plan),
            Stmt::Assign { name, value } => store_clobber(name, value, plan),
            // 数组元素写：地址计算要用 A（XDATA 还要 DPTR；DATA 要 R0）；下标/值走临时槽。
            Stmt::IndexAssign { name, .. } => Clobber {
                acc: true,
                temps: true,
                dptr: plan
                    .lookup(name)
                    .map(|a| a.space == Space::Xdata)
                    .unwrap_or(true),
                r0: false,
            },
            // 字符串：`MOV A,#imm` + `MOV SBUF,A` + 有界等待里的 `R6`/`R7`。
            Stmt::ConsoleWriteStr { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: false,
                r0: false,
            },
            // 一个字节：先求值到临时槽，再 `MOV A,temp`。
            Stmt::ConsoleWrite { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: false,
                r0: false,
            },
            // 十进制：临时槽里做重复减法（`CLR C` / `SUBB` ⇒ C 也被改）。发送中断模式
            // （`tx: Some`，task-241）每个 ASCII 字节还要走 `MOVX` 入队 ⇒ 碰 DPTR；
            // R7 用来暂存字节，已被 `temps`（R6/R7 一起保存）覆盖。
            Stmt::ConsoleWriteDec { tx, .. } => Clobber {
                acc: true,
                temps: true,
                dptr: tx.is_some(),
                r0: false,
            },
            // 条件本身就要 ACC + 临时槽（`XRL` / `SUBB`），分支体再叠上去。
            Stmt::If {
                then, otherwise, ..
            } => {
                let mut c = Clobber {
                    acc: true,
                    temps: true,
                    dptr: false,
                    r0: false,
                };
                c.merge(isr_clobber(then, plan));
                c.merge(isr_clobber(otherwise, plan));
                c
            }
            Stmt::While { body, .. } => {
                let mut c = Clobber {
                    acc: true,
                    temps: true,
                    dptr: false,
                    r0: false,
                };
                c.merge(isr_clobber(body, plan));
                c
            }
            Stmt::LoopForever { body } => isr_clobber(body, plan),
            // 配 I/O 模式是 `ORL/ANL direct,#imm`（SFR 直接寻址）：不碰 ACC/PSW/RAM。
            Stmt::PortMode { .. } => Clobber::default(),
            // 收字节：`JNB RI` 不碰 ACC；`MOV A,SBUF` + `MOV direct,A` 碰 ACC（**要不要存
            // PSW**？`JNB` 不改标志，`MOV` 也不改，但保守起见仍按 acc 记 ⇒ 存 ACC/PSW）。
            Stmt::UartRead { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: false,
                r0: false,
            },
            // 循环控制语句本身不动 ACC/PSW/RAM（只发一条 `LJMP`）；真出现在 ISR 里
            // 会由 `emit_stmts` 的循环栈判"不在循环内"并点名。
            Stmt::Break | Stmt::Continue | Stmt::ContinueTarget => Clobber::default(),
            // `return` 只求值 + 跳转（ISR 里不该有 return；保持保守）。
            Stmt::Return(Some(e)) => store_clobber("$ret", e, plan),
            Stmt::Return(None) => Clobber::default(),
            // **调用**：被调函数可能动 ACC/PSW/临时槽/DPTR/R0/它自己的静态局部 ⇒ 全保守。
            // （ISR 里调函数还要求"不与主循环调用链重叠"，那条在 `lower` 里点名。）
            Stmt::Call { .. } | Stmt::CallAssign { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: true,
                r0: true,
            },
            // 取行：RI/SBUF + 行缓冲（XDATA ⇒ DPTR）+ ACC；`rx_len`/`rx_dropped` 只搬 DATA。
            Stmt::UartTakeLine { .. } => Clobber {
                acc: true,
                temps: true,
                dptr: true,
                r0: false,
            },
            Stmt::UartRxLen { .. } | Stmt::UartRxDropped { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
            // flush 用 R6/R7 做有界等待（⇒ temps，ISR 要保存 R6/R7）；不改 DPTR/R0。
            Stmt::UartFlush { .. } => Clobber {
                acc: false,
                temps: true,
                dptr: false,
                r0: false,
            },
            // 改速：两条 `MOV direct,#imm`；取 tx_dropped：只碰 ACC。
            Stmt::UartSetBaud { .. } => Clobber::default(),
            Stmt::UartTxDropped { .. } => Clobber {
                acc: true,
                temps: false,
                dptr: false,
                r0: false,
            },
        };
        if s_may_use_xdata(s, plan) {
            c.dptr = true;
            c.acc = true;
        }
        if s_uses_at_r0(s, plan) {
            c.r0 = true;
            c.acc = true;
            c.temps = true;
        }
        out.merge(c);
    }
    out
}

/// 语句里有没有可能碰 XDATA（⇒ 会改 `DPTR`）。保守：条件/循环体里的变量都算。
fn s_may_use_xdata(s: &Stmt, plan: &MemoryPlan) -> bool {
    fn var_is_xdata(e: &Expr, plan: &MemoryPlan) -> bool {
        match e {
            Expr::Var(n) => plan
                .lookup(n)
                .map(|a| a.space == Space::Xdata)
                .unwrap_or(true),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Rem(a, b) => var_is_xdata(a, plan) || var_is_xdata(b, plan),
            Expr::Shl(a, _) | Expr::Shr(a, _) => var_is_xdata(a, plan),
            Expr::Cast(a, _) | Expr::CastChecked(a, _) => var_is_xdata(a, plan),
            // 数组元素读：XDATA 数组要 DPTR（查不到分配就按"要"算，保守）。
            Expr::Index { name, .. } => plan
                .lookup(name)
                .map(|a| a.space == Space::Xdata)
                .unwrap_or(true),
            Expr::U8(_) | Expr::U16(_) | Expr::U32(_) => false,
            // 读引脚不碰变量（只是 `MOV C, bit`），不会用到 DPTR
            Expr::GpioBit { .. } => false,
        }
    }
    fn cond_is_xdata(c: &Cond, plan: &MemoryPlan) -> bool {
        var_is_xdata(&c.left, plan) || var_is_xdata(&c.right, plan)
    }
    match s {
        Stmt::Let { name, init, .. } => {
            var_is_xdata(init, plan) || store_clobber(name, init, plan).dptr
        }
        Stmt::Assign { name, value } => {
            var_is_xdata(value, plan) || store_clobber(name, value, plan).dptr
        }
        Stmt::GpioWrite { value, .. } => var_is_xdata(value, plan),
        // 数组元素写：XDATA 数组本身 ＋ 下标/值的表达式都可能用 DPTR。
        Stmt::IndexAssign { name, index, value } => {
            plan.lookup(name)
                .map(|a| a.space == Space::Xdata)
                .unwrap_or(true)
                || var_is_xdata(index, plan)
                || var_is_xdata(value, plan)
        }
        Stmt::ConsoleWrite { value, .. } | Stmt::ConsoleWriteDec { value, .. } => {
            var_is_xdata(value, plan)
        }
        Stmt::If {
            cond,
            then,
            otherwise,
        } => {
            cond_is_xdata(cond, plan)
                || then.iter().any(|s| s_may_use_xdata(s, plan))
                || otherwise.iter().any(|s| s_may_use_xdata(s, plan))
        }
        Stmt::While { cond, body } => {
            cond_is_xdata(cond, plan) || body.iter().any(|s| s_may_use_xdata(s, plan))
        }
        Stmt::LoopForever { body } => body.iter().any(|s| s_may_use_xdata(s, plan)),
        Stmt::GpioToggle { .. } | Stmt::ConsoleWriteStr { .. } => false,
        // 配模式只写 SFR（PnM0/PnM1），永远不碰 XDATA。
        Stmt::PortMode { .. } => false,
        // 硬件 I²C probe 一律用 `MOVX @DPTR` 访问 XFR（0xFE80 起）⇒ 一定用 DPTR。
        Stmt::I2cProbe { .. } => true,
        Stmt::I2cWrite { .. } | Stmt::I2cRead { .. } | Stmt::I2cWriteRead { .. } => true,
        Stmt::SpiWrite { .. } | Stmt::SpiTransfer { .. } => true,
        // ADC 只碰 SFR 与 DATA 变量（不用 DPTR）。
        Stmt::AdcRead { .. }
        | Stmt::AdcReadMv { .. }
        | Stmt::AdcMvCalib { .. }
        | Stmt::AdcReadMvIrq { .. }
        | Stmt::AdcReadMvFromRaw { .. }
        | Stmt::AdcInitContinuous { .. }
        | Stmt::AdcReadContinuous { .. } => false,
        // 收字节：flag/data 若溢出到 XDATA 才用 DPTR。
        Stmt::UartRead { flag, data } => [flag, data].iter().any(|n| {
            plan.lookup(n)
                .map(|a| a.space == Space::Xdata)
                .unwrap_or(true)
        }),
        // UART2/3/4：初始化只碰 SFR；接收的 flag/data 若溢出到 XDATA 才用 DPTR。
        Stmt::Uart2Init { .. } | Stmt::Uart34Init { .. } => false,
        // EPWMT 初始化/触发配置只碰 SFR/XFR 与 DATA 结果变量（不用 DPTR 访 XDATA）。
        Stmt::AdcInitEpwmt { .. } | Stmt::PwmaTriggerAdc { .. } => false,
        // UART1 接收中断：环形缓冲在 XDATA ⇒ ISR 体/取字节用 DPTR；初始化只碰 DATA/IE。
        Stmt::UartRingInit { .. } => false,
        Stmt::UartIsr { .. } | Stmt::UartRingRead { .. } => true,
        Stmt::UartTxInit { .. } => false,
        Stmt::UartTxWrite { .. } | Stmt::UartTxQueueDropped { .. } => true,
        Stmt::UartRingDropped { .. } => true,
        Stmt::UartIrqPriority { .. } | Stmt::Timer0IrqPriority { .. } => false,
        Stmt::AdcIrqInit { .. } => false,
        Stmt::AdcReadLatest { .. } | Stmt::AdcIrqPriority { .. } => false,
        // PWM 更新中断：初始化/计数只碰 XFR（`MOVX @DPTR`，用 DPTR）与 DATA 计数。
        Stmt::PwmIrqInit | Stmt::PwmIrqCount { .. } => true,
        // 「取走」变体（task-235）：计数槽在 DATA、清零用 `CLR A`/`MOV direct,A` ⇒ 不用 DPTR。
        Stmt::PwmIrqCountReset { .. }
        | Stmt::AdcIrqCountReset { .. }
        | Stmt::AdcIrqCount { .. } => false,
        Stmt::PwmIrqPriority { .. } => false,
        Stmt::AdcReadEpwmt { dst } => plan
            .lookup(dst)
            .map(|a| a.space == Space::Xdata)
            .unwrap_or(true),
        Stmt::Uart2Read { flag, data } | Stmt::Uart34Read { flag, data, .. } => {
            [flag, data].iter().any(|n| {
                plan.lookup(n)
                    .map(|a| a.space == Space::Xdata)
                    .unwrap_or(true)
            })
        }
        Stmt::Break | Stmt::Continue | Stmt::ContinueTarget => false,
        // `return e`：值表达式可能读 XDATA。
        Stmt::Return(Some(e)) => var_is_xdata(e, plan),
        Stmt::Return(None) => false,
        // 调用：被调函数可能碰 XDATA（保守按"碰"算，ISR 里就保存 DPTR）。
        Stmt::Call { .. } | Stmt::CallAssign { .. } => true,
        // 取行要读写 XDATA 的行缓冲/目标缓冲 ⇒ 碰 DPTR；`rx_len`/`rx_dropped` 只读 DATA。
        Stmt::UartTakeLine { .. } => true,
        Stmt::UartRxLen { .. } | Stmt::UartRxDropped { .. } => false,
        Stmt::UartFlush { .. } | Stmt::UartSetBaud { .. } | Stmt::UartTxDropped { .. } => false,
        // PWM 的 PWMA 寄存器是 XFR（0xFEB0..FEDF），全部用 `MOVX @DPTR` 访问。
        Stmt::PwmInit { .. }
        | Stmt::PwmPairInit { .. }
        | Stmt::PwmGroupInit { .. }
        | Stmt::PwmChannelInit { .. }
        | Stmt::PwmStart { .. }
        | Stmt::PwmSetPercent { .. }
        | Stmt::PwmSetRaw { .. }
        | Stmt::PwmEnable { .. }
        | Stmt::PwmDisable { .. }
        | Stmt::PwmSetHz { .. }
        | Stmt::PwmCcIrqInit { .. }
        | Stmt::PwmCcIsr { .. }
        | Stmt::PwmPairEnable
        | Stmt::PwmPairDisable { .. } => true,
    }
}

/// `P<port>.<bit>` 的**位地址**（`SETB` / `CLR` / `CPL` 用）。
///
/// 端口号、位号、以及"SFR 必须可位寻址"三件事都在这里点名报错；`GpioWrite` 与
/// `GpioToggle` 共用同一套校验，避免两条路径的位地址算法走偏。
fn gpio_bit_address(port: u8, bit: u8) -> Result<u8, CgError> {
    if bit > 7 {
        return Err(CgError::unsupported(
            "GPIO 位号",
            format!("P{port}.{bit}：位号必须在 0..=7"),
        ));
    }
    let sfr = regs::port_sfr(port).ok_or_else(|| {
        CgError::unsupported(
            "GPIO 端口",
            format!("P{port}：STC8H8K64U 只有 P0..P7（附录 DD p.2023-2027）"),
        )
    })?;
    regs::bit_address(sfr, bit)
        .ok_or_else(|| CgError::internal(format!("P{port}.{bit} 不可位寻址")))
}

/// 一个可读写的位置（变量或临时变量）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
    space: Space,
    addr: u16,
    ty: Type,
}

/// 一个数组的分配事实。
///
/// 放哪由 [`MemoryPlan::alloc_auto`] 决定（`Global::is_buffer()` ⇒ XDATA），这里**照实**
/// 用，不把 DATA 数组硬当 XDATA：两条寻址路径的机器码不同（`@R0` vs `MOVX`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ArrayFacts {
    /// 元素个数（不是字节数）。
    len: u16,
    /// 地址空间。
    space: Space,
    /// 元素类型（`U8`/`U16`/`U32`；`bool` 在 8051 这边按 `U8` 存，与标量 `bool` 同口径）。
    elem: Type,
    /// 基址从哪来：全局/局部数组 = 编译期常量地址；**数组形参** = 调用期写进静态槽的地址。
    base: ArrayBase,
}

/// 数组基址的来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArrayBase {
    /// 编译期常量地址（全局/局部数组的分配地址）。
    Const(u16),
    /// **形参槽**里的 16 位地址（DATA 里的两个连续字节：`槽`/`槽+1`）。
    Slot(u16),
}

impl ArrayFacts {
    /// 常量数组的起始地址（DATA 直接寻址那几条路径要用；形参数组一定是 XDATA ⇒ 不会走到）。
    fn const_addr(&self) -> u16 {
        match self.base {
            ArrayBase::Const(a) => a,
            ArrayBase::Slot(s) => {
                debug_assert!(false, "形参数组没有编译期常量地址（槽 {s:#06X}）");
                s
            }
        }
    }
}

struct Emit<'a> {
    asm: Assembler,
    plan: &'a MemoryPlan,
    types: BTreeMap<String, Type>,
    globals: BTreeMap<String, Global>,
    /// 用户函数（按名字；调用点按它查形参类别/返回类型）。
    fns: BTreeMap<String, Function>,
    /// **数组形参槽**：形参名 → `(元素个数, 元素类型, 基址槽的 DATA 地址)`。
    ///
    /// 数组形参在 IR 里长得和全局/局部数组一样（`Expr::Index { name, .. }` 按下标读写），
    /// 区别只在"基址从哪来"：全局数组是**编译期常量地址**，数组形参是**调用期写进静态槽的地址**。
    param_arrays: BTreeMap<String, (u16, Type, u16)>,
    /// 当前正在发射的函数名（`Return` 要落到它的返回值槽/出口标签；`main`/ISR 里是 `None`）。
    cur_fn: Option<String>,
    /// 等 `TI` 的有界轮询上界（按程序里出现过的**最慢**波特率算；见 `program_uart_bauds`）。
    ti_wait_count: u16,
    /// 当前函数的出口标签（`Return` 的 `LJMP` 目标）。
    clock_hz: u32,
    /// UART1 的波特率（`Program::uart1_baud`）：**只用来算"等 `TI` 的上界"**，
    /// 让 `JNB TI,$` 变成有界轮询而不是死等。`None` = 波特率由调用方负责 ⇒ 用保守上界。
    uart1_baud: Option<u32>,
    label_seq: usize,
    /// 临时变量池的栈顶（以 2 B 槽为单位）。
    temp_top: usize,
    /// **循环栈**：`(continue 标签, break 标签)`。`While`/`LoopForever` 发射循环体时压栈，
    /// `Break`/`Continue` 取栈顶 ⇒ 嵌套循环天然只作用于最近一层；循环外出现就是 `CgError`。
    loops: Vec<(String, String)>,
    /// 函数出口标签（`Return` 的 `LJMP` 目标；只在发射某个函数体时是 `Some`）。
    fn_epilogue: Option<String>,
    notes: Vec<String>,
}

/// 临时变量池的槽数（每个槽 2 B，够放一个 u16）。
pub const TEMP_SLOTS: usize = 8;

/// **UART1~4 接收中断的内部合成函数名**（task-199/206）：`lower` 把每实例 ISR 体放进
/// `Program.fns` 的同名函数里；`emit` 在向量 `0023H/0043H/008BH/0093H` 放
/// `LJMP isr_uartN`，并在镜像末尾按中断包装发射（现场保存 ACC/PSW/DPL/DPH/R7 + `RETI`）。
/// **实例身份由函数名携带**（`__zl_uartN_rx_isr`），用户语法写不出。
pub fn uart_isr_fn_name(uart: u8) -> String {
    format!("__zl_uart{uart}_rx_isr")
}

/// 内部合成 ISR 函数名 → 串口号（不是该模式的名字 ⇒ `None`）。
pub fn uart_isr_fn_uart(name: &str) -> Option<u8> {
    let rest = name.strip_prefix("__zl_uart")?;
    let n = rest.strip_suffix("_rx_isr")?;
    match n {
        "1" => Some(1),
        "2" => Some(2),
        "3" => Some(3),
        "4" => Some(4),
        _ => None,
    }
}

/// ISR 标签名（`isr_uart1`..`isr_uart4`）。
pub fn uart_isr_label(uart: u8) -> String {
    format!("isr_uart{uart}")
}

/// UART2~4 接收中断使能位（`IE2 = AFH`）：ES2=B0(0x01)、ES3=B3(0x08)、ES4=B4(0x10)
/// —— §12.4.1 印刷 p.377；位值由 §16.8.4/16.8.5/16.8.7 官方例 `IE2=0x01/0x08/0x10` 交叉确认。
fn uart_ie2_bit(uart: u8) -> Option<u8> {
    match uart {
        2 => Some(0x01),
        3 => Some(0x08),
        4 => Some(0x10),
        _ => None,
    }
}

impl Emit<'_> {
    fn new_label(&mut self, prefix: &str) -> String {
        self.label_seq += 1;
        format!("{prefix}_{}", self.label_seq)
    }

    fn alloc(&self, name: &str) -> Result<&Allocation, CgError> {
        self.plan.lookup(name).ok_or_else(|| {
            CgError::unsupported(
                "未声明变量",
                format!("变量 `{name}` 没有分配（先 let/全局声明）"),
            )
        })
    }

    fn place(&self, name: &str) -> Result<Place, CgError> {
        // 数组形参（`fn f(buf: u8[4])`）的槽里存的是**基址**，不能当标量读。
        if self.param_arrays.contains_key(name) {
            return Err(CgError::unsupported(
                "数组形参作标量",
                format!("`{name}` 是数组形参，不能整个当标量用：请按下标访问（`{name}[i]`）"),
            ));
        }
        let a = self.alloc(name)?;
        let ty = *self
            .types
            .get(name)
            .ok_or_else(|| CgError::internal(format!("变量 `{name}` 有分配但没有类型")))?;
        // 数组（`len > 1`）不能整个当标量读：MIR 层不会这么产生，但手写 IR/将来的路径
        // 一旦这么写，静默取前几个字节就是错数据 ⇒ 点名。
        if self.globals.get(name).is_some_and(|g| g.len > 1) {
            return Err(CgError::unsupported(
                "数组作标量",
                format!(
                    "`{name}` 是数组（长度 {}），不能整个当标量用：请按下标访问（`{name}[i]`）",
                    self.globals[name].len
                ),
            ));
        }
        if a.size > 4 {
            return Err(CgError::unsupported(
                "缓冲作标量",
                format!(
                    "`{name}` 是 {} B 的缓冲区，不能整个当标量用：请按下标访问",
                    a.size
                ),
            ));
        }
        Ok(Place {
            space: a.space,
            addr: a.addr,
            ty,
        })
    }

    fn temp(&self, index: usize, ty: Type) -> Place {
        let name = format!("$t{index}");
        let a = self.plan.lookup(&name).expect("临时变量必须先分配");
        Place {
            space: a.space,
            addr: a.addr,
            ty,
        }
    }

    /// IR 层的**字面量 0**（除数为常量 0 ⇒ 编译错误；见 `Emit::eval` 的 Div/Rem 分支）。
    fn is_literal_zero(e: &Expr) -> bool {
        matches!(e, Expr::U8(0) | Expr::U16(0) | Expr::U32(0))
    }

    /// 一个类型要占几个 2 B 临时槽（u8/u16 = 1 个槽，u32 = 2 个槽 = 4 B）。
    fn slots_for(ty: Type) -> usize {
        match ty {
            Type::U8 | Type::U16 => 1,
            Type::U32 => 2,
        }
    }

    /// 从池子里取一对临时变量（栈式；调用方用完必须 [`Emit::release_pair`]）。
    ///
    /// 槽池按 **2 B 槽**编号（[`TEMP_SLOTS`] 个）；一对 = 2 个同类型的位置。
    /// `u32` 的每个位置要 4 B ⇒ 占 2 个槽 ⇒ 一对占 4 个槽（`$t{k}..$t{k+2}` 连续）。
    fn temp_pair(&mut self, ty: Type) -> Result<(Place, Place), CgError> {
        let slots = Self::slots_for(ty);
        if self.temp_top + 2 * slots > TEMP_SLOTS {
            return Err(CgError::unsupported(
                "表达式过深",
                format!(
                    "嵌套的加减/移位超过 {TEMP_SLOTS} 个 2 B 临时槽（u32 一个值占 2 个槽）；\
                     拆成几条语句（骨架没有寄存器分配器）"
                ),
            ));
        }
        let a = self.temp(self.temp_top, ty);
        let b = self.temp(self.temp_top + slots, ty);
        self.temp_top += 2 * slots;
        Ok((a, b))
    }

    fn release_pair(&mut self, ty: Type) {
        self.temp_top -= 2 * Self::slots_for(ty);
    }

    /// 取**一个**临时位置（u32 占 2 个 2 B 槽）；用完必须 [`Emit::release_place`]。
    ///
    /// 乘法要三个位置（左操作数、右操作数、累加器）—— 一对 ＋ 一个。
    fn temp_place(&mut self, ty: Type) -> Result<Place, CgError> {
        let slots = Self::slots_for(ty);
        if self.temp_top + slots > TEMP_SLOTS {
            return Err(CgError::unsupported(
                "表达式过深",
                format!(
                    "嵌套的乘/加减/移位超过 {TEMP_SLOTS} 个 2 B 临时槽（u32 一个值占 2 个槽）；\
                     拆成几条语句（骨架没有寄存器分配器）"
                ),
            ));
        }
        let p = self.temp(self.temp_top, ty);
        self.temp_top += slots;
        Ok(p)
    }

    fn release_place(&mut self, ty: Type) {
        self.temp_top -= Self::slots_for(ty);
    }

    fn type_of(&self, e: &Expr) -> Result<Type, CgError> {
        Ok(match e {
            // 引脚电平读出来就是 0/1（u8）：`MOV C, bit` → `CLR A` → `RLC A`
            Expr::GpioBit { .. } => Type::U8,
            Expr::U8(_) => Type::U8,
            Expr::U16(_) => Type::U16,
            Expr::U32(_) => Type::U32,
            Expr::Var(n) => *self.types.get(n).ok_or_else(|| {
                CgError::unsupported("未声明变量", format!("变量 `{n}` 没有声明"))
            })?,
            // `as` 的**结果**类型就是目标类型（截断/零扩展在 `eval` 里逐字节做）。
            Expr::Cast(_, to) | Expr::CastChecked(_, to) => *to,
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Rem(a, b) => {
                let ta = self.type_of(a)?;
                let tb = self.type_of(b)?;
                if ta != tb {
                    return Err(CgError::unsupported(
                        "混合类型运算",
                        format!("{ta:?} 与 {tb:?} 混算：骨架要求两边同类型（先显式转换）"),
                    ));
                }
                ta
            }
            // 数组元素读出的就是**数组的元素类型**（u8/u16/u32；`bool` 按 u8 存）。
            // 全局/局部数组与**数组形参**都走 `array_facts`（后者基址在静态槽里）。
            Expr::Index { name, .. } => self.array_facts(name)?.elem,
            Expr::Shl(a, k) | Expr::Shr(a, k) => {
                let t = self.type_of(a)?;
                if u16::from(*k) >= t.size() * 8 {
                    return Err(CgError::unsupported(
                        "移位量超宽",
                        format!("对 {t:?} 移 {k} 位超过位宽；骨架按常量移位、不做大移位"),
                    ));
                }
                t
            }
        })
    }

    fn load_a(&mut self, p: Place, off: u16) {
        match p.space {
            Space::Data => self.asm.mov_a_direct((p.addr + off) as u8),
            Space::Xdata => {
                self.asm.mov_dptr(p.addr + off);
                self.asm.movx_a_dptr();
            }
        }
    }

    fn store_a(&mut self, p: Place, off: u16) {
        match p.space {
            Space::Data => self.asm.mov_direct_a((p.addr + off) as u8),
            Space::Xdata => {
                self.asm.mov_dptr(p.addr + off);
                self.asm.movx_dptr_a();
            }
        }
    }

    fn store_imm(&mut self, p: Place, value: u32) {
        let bytes = value.to_le_bytes();
        for off in 0..p.ty.size() {
            let b = bytes[off as usize];
            match p.space {
                Space::Data => self.asm.mov_direct_imm((p.addr + off) as u8, b),
                Space::Xdata => {
                    self.asm.mov_a_imm(b);
                    self.asm.mov_dptr(p.addr + off);
                    self.asm.movx_dptr_a();
                }
            }
        }
    }

    fn copy_place(&mut self, src: Place, dst: Place) {
        for off in 0..src.ty.size() {
            self.load_a(src, off);
            self.store_a(dst, off);
        }
    }

    // ── 数组按下标寻址（元素 u8/u16/u32；下标 u8/u16）──

    /// 数组的分配事实（元素类型/个数/基址来源/空间），并核对分配大小自洽。
    ///
    /// **两种数组**：
    /// * 全局/局部数组（`Global { len }`）：基址是编译期常量，放哪由 `alloc_auto` 决定；
    /// * **数组形参**（`fn f(buf: u8[4])` / `inout`）：调用期把实参数组的基址写进该形参的
    ///   静态槽（DATA 两个字节）；空间固定按 **XDATA** 处理（数组实参必须是缓冲 ⇒ 落 XDATA，
    ///   DATA 数组当实参被 `lower`/`emit` 点名）。
    fn array_facts(&self, name: &str) -> Result<ArrayFacts, CgError> {
        if let Some(&(len, elem, slot)) = self.param_arrays.get(name) {
            return Ok(ArrayFacts {
                len,
                space: Space::Xdata,
                elem,
                base: ArrayBase::Slot(slot),
            });
        }
        self.array_facts_global(name)
    }

    /// 全局/局部数组的分配事实（原 `array_facts` 的逻辑）。
    fn array_facts_global(&self, name: &str) -> Result<ArrayFacts, CgError> {
        let g = self
            .globals
            .get(name)
            .ok_or_else(|| CgError::unsupported("未声明数组", format!("数组 `{name}` 没有声明")))?;
        if g.len == 0 {
            return Err(CgError::internal(format!("数组 `{name}` 的长度是 0")));
        }
        let a = self.alloc(name)?;
        let bytes = u32::from(g.len) * u32::from(g.ty.size());
        // 分配大小必须恰好等于 `len * elem_size`：手搭 IR 写错 Global 时**不静默越界**。
        if u32::from(a.size) != bytes {
            return Err(CgError::internal(format!(
                "数组 `{name}` 的分配 {} B 与 `len*size` = {bytes} B 不一致（内部不变量）",
                a.size
            )));
        }
        let limit = match a.space {
            Space::Data => u32::from(crate::mem::DATA_END),
            Space::Xdata => u32::from(crate::mem::XDATA_LEN),
        };
        if u32::from(a.addr) + bytes > limit {
            return Err(CgError::internal(format!(
                "数组 `{name}` 的字节范围 {:#06X}..{:#06X} 越出{:?}空间（分配器不该给这种结果）",
                a.addr,
                u32::from(a.addr) + bytes - 1,
                a.space
            )));
        }
        Ok(ArrayFacts {
            len: g.len,
            space: a.space,
            elem: g.ty,
            base: ArrayBase::Const(a.addr),
        })
    }

    /// 下标表达式的**编译期常量**（`lower` 把常量 MIR 下标折成 `Expr::U8`/`Expr::U16`）。
    fn index_const(index: &Expr) -> Option<u16> {
        match index {
            Expr::U8(v) => Some(u16::from(*v)),
            Expr::U16(v) => Some(*v),
            _ => None,
        }
    }

    /// 运行期下标的**字节宽度**：`u8` = 1、`u16` = 2。
    ///
    /// **u32 下标不做**：数组容量受 XDATA 8192 B 限制，`u16` 已经能寻完整个地址空间；
    /// u32 只会多出用不到的高 16 位 ⇒ 点名让调用方 `as u16`（绝不静默截断）。
    fn index_width(&self, name: &str, index: &Expr) -> Result<u8, CgError> {
        match self.type_of(index)? {
            Type::U8 => Ok(1),
            Type::U16 => Ok(2),
            other => Err(CgError::unsupported(
                "数组下标类型",
                format!(
                    "`{name}[…]` 的运行期下标是 {other:?}：只做 u8/u16                      （u32 下标请先 `as u16`；数组容量 ≤ 8192 B ⇒ 16 位下标够用）"
                ),
            )),
        }
    }

    /// **常量下标**的字节偏移 `k * elem_size`，顺手查编译期越界。
    fn const_byte_offset(name: &str, k: u16, facts: &ArrayFacts) -> Result<u16, CgError> {
        if k >= facts.len {
            return Err(CgError::unsupported(
                "数组下标越界",
                format!("`{name}[{k}]`：常量下标越界（长度 {}）", facts.len),
            ));
        }
        // (len-1)*size < 分配大小 ≤ 8192 ⇒ u16 不可能溢出。
        Ok(k * facts.elem.size())
    }

    /// **运行期下标越界检查**：`idx < len` 才继续；否则 `SJMP $` 确定停机（trap 近似）。
    ///
    /// 判据（`docs/04:110`「数组越界 → 运行期检查 → trap」，与运行期除零/`as` 窄化检查同一
    /// 出口 —— 8051 没有 trap/非法指令编码）：
    /// * `u8` 下标：`CLR C` ＋ `SUBB A,#len` ⇒ `C = (idx < len)`；`len >= 256` 时 u8 必合法 ⇒ 免检。
    /// * `u16` 下标：两字节 `SUBB` 借位链 `CLR C; A=lo; SUBB #len_lo; A=hi; SUBB #len_hi`
    ///   ⇒ `C = (idx < len)`（16 位无符号比较；`SUBB A,#imm` 见手册 §11 PDF 386 / 印刷 p.364）。
    ///
    /// `len` 是**元素个数**：地址 = base + idx*elem_size，所以 `idx < len` 与
    /// 「字节偏移 < len*elem_size」等价（任务说的"按字节数比较"就是这条）。
    fn emit_index_bounds(&mut self, idx: Place, width: u8, len: u16) -> Result<(), CgError> {
        match width {
            1 => {
                if len >= 256 {
                    return Ok(()); // u8 下标 < 256 ≤ len ⇒ 必在范围内
                }
                let ok = self.new_label("idx_in_range");
                self.asm.mov_a_direct(idx.addr as u8);
                self.asm.clr_c();
                self.asm.subb_a_imm(len as u8);
                self.asm.jc(&ok);
                self.asm.halt_loop();
                self.asm.label(&ok)?;
            }
            2 => {
                let ok = self.new_label("idx_in_range");
                self.asm.clr_c();
                self.asm.mov_a_direct(idx.addr as u8);
                self.asm.subb_a_imm(len as u8);
                self.asm.mov_a_direct(idx.addr as u8 + 1);
                self.asm.subb_a_imm((len >> 8) as u8);
                self.asm.jc(&ok);
                self.asm.halt_loop();
                self.asm.label(&ok)?;
            }
            _ => return Err(CgError::internal(format!("下标宽度 {width}"))),
        }
        Ok(())
    }

    /// 16 位左移 1 位（`(lo,hi)` 是 DATA 里两个连续字节）：
    /// `CLR C; MOV A,lo; RLC A; MOV lo,A; MOV A,hi; RLC A; MOV hi,A`。
    ///
    /// 用 `RLC A`（带进位循环左移）把低字节移出的位带进高字节。出处：STC8H 手册 §11
    /// 指令系统 **PDF 第 387 页（印刷 p.365）** `CLR C` / `RLC A` / `MOV A,direct` /
    /// `MOV direct,A` 四行。
    fn shift_left_16(&mut self, lo: u8, hi: u8) {
        self.asm.clr_c();
        self.asm.mov_a_direct(lo);
        self.asm.rlc_a();
        self.asm.mov_direct_a(lo);
        self.asm.mov_a_direct(hi);
        self.asm.rlc_a();
        self.asm.mov_direct_a(hi);
    }

    /// 把数组基址装进 `DPTR`：全局/局部数组 = 编译期常量；**数组形参** = 从 DATA 形参槽
    /// 直接抄两个字节进 `DPL/DPH`（`MOV direct,direct`，`85 src dst`，手册 PDF 388 / 印刷 p.366）。
    fn emit_dptr_load_base(&mut self, facts: &ArrayFacts) {
        match facts.base {
            ArrayBase::Const(a) => self.asm.mov_dptr(a),
            ArrayBase::Slot(s) => {
                debug_assert!(self.plan.lookup("").is_none() || true);
                self.asm.mov_direct_direct(s as u8, regs::DPL);
                self.asm.mov_direct_direct(s as u8 + 1, regs::DPH);
            }
        }
    }

    /// `DPTR += 常量 off`（16 位：低位 `ADD`、高位 `ADDC`；off=0 时不发指令）。
    fn emit_dptr_add_const(&mut self, off: u16) {
        if off == 0 {
            return;
        }
        self.asm.mov_a_direct(regs::DPL);
        self.asm.add_a_imm(off as u8);
        self.asm.mov_direct_a(regs::DPL);
        self.asm.mov_a_direct(regs::DPH);
        self.asm.addc_a_imm((off >> 8) as u8);
        self.asm.mov_direct_a(regs::DPH);
    }

    /// 常量下标：把 `DPTR` 设成元素地址（常量基址 + 常量偏移）。
    fn emit_dptr_const_elem(&mut self, facts: &ArrayFacts, off: u16) {
        match facts.base {
            ArrayBase::Const(a) => self.asm.mov_dptr(a + off),
            ArrayBase::Slot(_) => {
                self.emit_dptr_load_base(facts);
                self.emit_dptr_add_const(off);
            }
        }
    }

    /// `DPTR = base16 + 下标（DATA 里的一个字节）`（**既有 `u8[N]` 路径**，机器码保持不变）。
    ///
    /// 8051 **没有 `ADD DPTR`**：必须拆开 `DPL/DPH` 自己串进位 ——
    /// `MOV DPTR,#base` → `MOV A,DPL` → `ADD A,idx` → `MOV DPL,A` → `MOV A,DPH`
    /// → `ADDC A,#0` → `MOV DPH,A`。
    /// **`ADDC A,#0` 这一步不能省**：漏了它，`base 低字节 + idx >= 256` 时高位不进位、
    /// 地址会落回低 256 B（反空转测试专抓这条）。出处：STC8H 手册 §11
    /// `MOV DPTR,#data16`/`MOVX A,@DPTR`/`MOVX @DPTR,A` **PDF 第 388 页**（印刷 p.366），
    /// `ADD A,direct`/`ADDC A,#data` **PDF 第 386 页**（印刷 p.364）。
    fn emit_dptr_base_plus(&mut self, base: u16, idx: Place) {
        debug_assert_eq!(idx.space, Space::Data, "下标临时变量必须在 DATA");
        debug_assert!(base <= crate::mem::XDATA_LEN, "基址必须是已分配的常量地址");
        self.asm.mov_dptr(base);
        self.asm.mov_a_direct(regs::DPL);
        self.asm.add_a_direct(idx.addr as u8);
        self.asm.mov_direct_a(regs::DPL);
        self.asm.mov_a_direct(regs::DPH);
        self.asm.addc_a_imm(0);
        self.asm.mov_direct_a(regs::DPH);
    }

    /// 运行期下标 → **XDATA 元素地址进 `DPTR`**：`DPTR = base + idx * elem_size`。
    ///
    /// * `idx` 是 DATA 临时：`u8` 一个字节（`lo`）、`u16` 两个连续字节（`lo`/`hi`）；
    /// * `elem_size = 2/4` 时先把下标**左移 1/2 位**（16 位 `RLC` 链，见 [`Self::shift_left_16`]）；
    /// * 最后 `MOV DPTR,#base; MOV A,DPL; ADD A,off_lo; MOV DPL,A; MOV A,DPH;
    ///   ADDC A,off_hi; MOV DPH,A` —— **`ADDC` 把低位进位带进高字节**（u16 base+idx 必须）。
    /// * **不会溢出**：`array_facts` 已核对 `addr + len*elem_size ≤ 8192` ⇒
    ///   `base + (len-1)*size + size ≤ 0x2000`，远小于 `0xFFFF`。
    fn emit_dptr_indexed(
        &mut self,
        facts: &ArrayFacts,
        idx: Place,
        width: u8,
    ) -> Result<(), CgError> {
        debug_assert_eq!(idx.space, Space::Data, "下标临时变量必须在 DATA");
        if width == 1
            && facts.elem.size() == 1
            && let ArrayBase::Const(base) = facts.base
        {
            // 既有 `u8[N]` 路径：机器码逐字节不变（L0 回归要求）。
            self.emit_dptr_base_plus(base, idx);
            return Ok(());
        }
        let off = self.temp_place(Type::U16)?;
        let (lo, hi) = (off.addr as u8, off.addr as u8 + 1);
        if width == 1 {
            self.asm.mov_direct_direct(idx.addr as u8, lo);
            self.asm.mov_direct_imm(hi, 0);
        } else {
            self.asm.mov_direct_direct(idx.addr as u8, lo);
            self.asm.mov_direct_direct(idx.addr as u8 + 1, hi);
        }
        for _ in 0..facts.elem.size().trailing_zeros() {
            self.shift_left_16(lo, hi);
        }
        self.emit_dptr_load_base(facts);
        self.asm.mov_a_direct(regs::DPL);
        self.asm.add_a_direct(lo);
        self.asm.mov_direct_a(regs::DPL);
        self.asm.mov_a_direct(regs::DPH);
        self.asm.addc_a_direct(hi);
        self.asm.mov_direct_a(regs::DPH);
        self.release_place(Type::U16);
        Ok(())
    }

    /// 运行期 **u8** 下标 → **DATA 数组元素地址进 `R0`**（`@Ri` 只认 R0/R1）。
    ///
    /// * 元素 1 字节：**既有路径逐字节不变**（`MOV A,#base; ADD A,idx; MOV R0,A`）。
    /// * 元素 2/4 字节：`MOV A,idx; RL A`×1/2; `ADD A,#base; MOV R0,A`。
    ///   DATA 数组整体 ≤ 80 B（`30H..7FH`）⇒ `base + idx*size ≤ 7FH`；`RL A` 是**循环**
    ///   左移，此时高 3 位本来就是 0 ⇒ 移 1/2 位不会把位绕回低字节。
    ///
    /// 只接受 u8 下标：DATA 只有 8 位地址，u16 下标在 [`Self::read_index`]/[`Self::write_index`]
    /// 里已点名（见那里的错误）。
    fn emit_r0_indexed(&mut self, facts: &ArrayFacts, idx: Place) -> Result<(), CgError> {
        let base = facts.const_addr();
        debug_assert_eq!(
            facts.space,
            Space::Data,
            "只有 DATA 数组用 `@R0`（数组形参一律 XDATA）"
        );
        if facts.elem.size() == 1 {
            self.asm.mov_a_imm(base as u8);
            self.asm.add_a_direct(idx.addr as u8);
            self.asm.mov_r_a(0); // MOV R0,A（F8）
            return Ok(());
        }
        let total = u32::from(base) + u32::from(facts.len) * u32::from(facts.elem.size());
        debug_assert!(
            total <= u32::from(crate::mem::DATA_END),
            "DATA 数组必须整块在 DATA 内"
        );
        self.asm.mov_a_direct(idx.addr as u8);
        for _ in 0..facts.elem.size().trailing_zeros() {
            self.asm.rl_a();
        }
        self.asm.add_a_imm(base as u8);
        self.asm.mov_r_a(0); // MOV R0,A（F8）
        Ok(())
    }

    /// 把 A 存进 `tmp`（读元素时的 DATA 中转槽）或直接存进 `dst` 的第 `off` 字节。
    fn store_byte(&mut self, tmp: Option<Place>, dst: Place, off: u16) {
        match tmp {
            Some(t) => self.asm.mov_direct_a(t.addr as u8 + off as u8),
            None => self.store_a(dst, off),
        }
    }

    /// **常量下标 + 多字节元素**：地址编译期算好，逐字节读进 `dst`。
    fn read_const_bytes(
        &mut self,
        facts: &ArrayFacts,
        off: u16,
        dst: Place,
    ) -> Result<(), CgError> {
        let n = facts.elem.size();
        let direct = dst.space == Space::Data;
        let tmp = if direct {
            None
        } else {
            Some(self.temp_place(facts.elem)?)
        };
        match facts.space {
            Space::Xdata => {
                self.emit_dptr_const_elem(facts, off);
                for b in 0..n {
                    self.asm.movx_a_dptr();
                    self.store_byte(tmp, dst, b);
                    if b + 1 < n {
                        self.asm.inc_dptr(); // INC DPTR（A3）
                    }
                }
            }
            Space::Data => {
                let base = facts.const_addr();
                for b in 0..n {
                    self.asm.mov_a_direct((base + off + b) as u8);
                    self.store_byte(tmp, dst, b);
                }
            }
        }
        if let Some(t) = tmp {
            self.copy_place(t, dst);
            self.release_place(facts.elem);
        }
        Ok(())
    }

    /// **运行期下标 + 多字节元素**：先算地址，再逐字节读进 `dst`。
    fn read_indexed_bytes(
        &mut self,
        facts: &ArrayFacts,
        idx: Place,
        width: u8,
        dst: Place,
    ) -> Result<(), CgError> {
        let n = facts.elem.size();
        let direct = dst.space == Space::Data;
        let tmp = if direct {
            None
        } else {
            Some(self.temp_place(facts.elem)?)
        };
        match facts.space {
            Space::Xdata => {
                self.emit_dptr_indexed(facts, idx, width)?;
                for b in 0..n {
                    self.asm.movx_a_dptr();
                    self.store_byte(tmp, dst, b);
                    if b + 1 < n {
                        self.asm.inc_dptr(); // INC DPTR（A3）
                    }
                }
            }
            Space::Data => {
                self.emit_r0_indexed(facts, idx)?;
                for b in 0..n {
                    self.asm.mov_a_at_r0(); // MOV A,@R0（E6）
                    self.store_byte(tmp, dst, b);
                    if b + 1 < n {
                        // INC 00H = INC R0（bank 0 的 R0 直接地址是 00H；手册 PDF 386 / 印刷 p.364）
                        self.asm.inc_direct(0x00);
                    }
                }
            }
        }
        if let Some(t) = tmp {
            self.copy_place(t, dst);
            self.release_place(facts.elem);
        }
        Ok(())
    }

    /// 读 `name[index]` 进 `dst`（元素 u8/u16/u32；`dst` 可在 DATA 或 XDATA）。
    fn read_index(&mut self, name: &str, index: &Expr, dst: Place) -> Result<(), CgError> {
        let facts = self.array_facts(name)?;
        if dst.ty != facts.elem {
            return Err(CgError::unsupported(
                "数组元素类型",
                format!(
                    "读 `{name}[…]` 的元素是 {:?}，目标是 {:?}",
                    facts.elem, dst.ty
                ),
            ));
        }
        let n = facts.elem.size();
        // ① 常量下标：地址编译期算好。
        if let Some(k) = Self::index_const(index) {
            let off = Self::const_byte_offset(name, k, &facts)?;
            if n == 1 {
                // 既有 `u8[N]` 路径：机器码逐字节不变（L0 回归要求）。
                match facts.space {
                    Space::Xdata => {
                        self.emit_dptr_const_elem(&facts, off);
                        self.asm.movx_a_dptr();
                    }
                    Space::Data => self.asm.mov_a_direct((facts.const_addr() + off) as u8),
                }
                self.store_a(dst, 0);
            } else {
                self.read_const_bytes(&facts, off, dst)?;
            }
            return Ok(());
        }
        // ② 运行期下标：先求值 + 越界检查，再逐字节读。
        let width = self.index_width(name, index)?;
        if facts.space == Space::Data && width == 2 {
            return Err(CgError::unsupported(
                "u16 下标的 DATA 数组",
                format!(
                    "数组 `{name}` 在 DATA（8 位地址）：u16 运行期下标只支持 XDATA 数组；                     把数组放大到缓冲（落 XDATA），或改用 u8 下标"
                ),
            ));
        }
        let it = if width == 1 { Type::U8 } else { Type::U16 };
        let idx = self.temp_place(it)?;
        self.eval(index, idx)?;
        self.emit_index_bounds(idx, width, facts.len)?;
        if n == 1 {
            // 既有 `u8[N]` 路径：机器码逐字节不变（L0 回归要求）。
            match facts.space {
                Space::Xdata => {
                    if width == 1
                        && let ArrayBase::Const(base) = facts.base
                    {
                        // 既有 u8 下标路径：机器码逐字节不变（L0 回归要求）。
                        self.emit_dptr_base_plus(base, idx);
                    } else {
                        // u16 下标 / 形参基址：16 位地址加（低字节 `ADD`、高字节 `ADDC` 带进位）。
                        self.emit_dptr_indexed(&facts, idx, width)?;
                    }
                    self.asm.movx_a_dptr();
                }
                Space::Data => {
                    self.emit_r0_indexed(&facts, idx)?;
                    self.asm.mov_a_at_r0();
                }
            }
            self.store_a(dst, 0);
        } else {
            self.read_indexed_bytes(&facts, idx, width, dst)?;
        }
        self.release_place(it);
        Ok(())
    }

    /// 写 `name[index] = value`（元素 u8/u16/u32；`value` 先求值到临时槽，再算地址、最后取 A 写回）。
    ///
    /// 顺序要紧：**先算值**再算地址 —— 算地址会破坏 `A`/`DPTR`（XDATA 下标加法要用 A）。
    fn write_index(&mut self, name: &str, index: &Expr, value: &Expr) -> Result<(), CgError> {
        let facts = self.array_facts(name)?;
        let vt = self.type_of(value)?;
        if vt != facts.elem {
            return Err(CgError::unsupported(
                "数组元素类型",
                format!(
                    "写 `{name}[…]` 的值是 {vt:?}：元素是 {:?}，先显式 `as{:?}`",
                    facts.elem, facts.elem
                ),
            ));
        }
        let n = facts.elem.size();
        let val = self.temp_place(facts.elem)?;
        self.eval(value, val)?;
        // ① 常量下标：地址编译期算好。
        if let Some(k) = Self::index_const(index) {
            let off = Self::const_byte_offset(name, k, &facts)?;
            match facts.space {
                Space::Xdata => {
                    self.emit_dptr_const_elem(&facts, off);
                    for b in 0..n {
                        self.asm.mov_a_direct(val.addr as u8 + b as u8);
                        self.asm.movx_dptr_a();
                        if b + 1 < n {
                            self.asm.inc_dptr();
                        }
                    }
                }
                Space::Data => {
                    let base = facts.const_addr();
                    for b in 0..n {
                        self.asm.mov_a_direct(val.addr as u8 + b as u8);
                        self.asm.mov_direct_a((base + off + b) as u8);
                    }
                }
            }
            self.release_place(facts.elem);
            return Ok(());
        }
        // ② 运行期下标。
        let width = self.index_width(name, index)?;
        if facts.space == Space::Data && width == 2 {
            return Err(CgError::unsupported(
                "u16 下标的 DATA 数组",
                format!(
                    "数组 `{name}` 在 DATA（8 位地址）：u16 运行期下标只支持 XDATA 数组；                     把数组放大到缓冲（落 XDATA），或改用 u8 下标"
                ),
            ));
        }
        let it = if width == 1 { Type::U8 } else { Type::U16 };
        let idx = self.temp_place(it)?;
        self.eval(index, idx)?;
        self.emit_index_bounds(idx, width, facts.len)?;
        match facts.space {
            Space::Xdata => {
                self.emit_dptr_indexed(&facts, idx, width)?;
                for b in 0..n {
                    self.asm.mov_a_direct(val.addr as u8 + b as u8);
                    self.asm.movx_dptr_a();
                    if b + 1 < n {
                        self.asm.inc_dptr();
                    }
                }
            }
            Space::Data => {
                self.emit_r0_indexed(&facts, idx)?;
                for b in 0..n {
                    self.asm.mov_a_direct(val.addr as u8 + b as u8);
                    self.asm.mov_at_r0_a(); // MOV @R0,A（F6）
                    if b + 1 < n {
                        self.asm.inc_direct(0x00); // INC R0（bank 0 R0 = 00H）
                    }
                }
            }
        }
        self.release_place(it);
        self.release_place(facts.elem);
        Ok(())
    }

    /// 读引脚电平：`MOV C, P<port>.<bit>` → `CLR A` → `RLC A` → 存 A。
    ///
    /// `RLC A` 把进位（刚才的引脚电平）移进 ACC 的 bit0，于是 A ∈ {0,1}。
    /// 位地址由 `gpio_bit_address` 给（沿用输出侧的点名规则：端口必须 P0..P7、
    /// SFR 必须可位寻址）。手册事实：§10.1.1 印刷 **p.327**（PDF p.349）「读：直接读
    /// 端口管脚上的电平」；`MOV C, bit` = `A2 bit`。
    fn eval_gpio_bit(&mut self, port: u8, bit: u8, dst: Place) -> Result<(), CgError> {
        let bitaddr = gpio_bit_address(port, bit)?;
        self.asm.mov_c_bit(bitaddr);
        self.asm.clr_a();
        self.asm.rlc_a();
        self.store_a(dst, 0);
        Ok(())
    }

    fn eval(&mut self, e: &Expr, dst: Place) -> Result<(), CgError> {
        let ty = self.type_of(e)?;
        if ty != dst.ty {
            return Err(CgError::unsupported(
                "类型不匹配",
                format!("表达式是 {ty:?}，目标是 {:?}", dst.ty),
            ));
        }
        match e {
            Expr::U8(v) => self.store_imm(dst, u32::from(*v)),
            Expr::U16(v) => self.store_imm(dst, u32::from(*v)),
            Expr::U32(v) => self.store_imm(dst, *v),
            Expr::Var(name) => {
                let src = self.place(name)?;
                if src.ty != dst.ty {
                    return Err(CgError::unsupported(
                        "类型不匹配",
                        format!("变量 `{name}` 是 {:?}，目标是 {:?}", src.ty, dst.ty),
                    ));
                }
                self.copy_place(src, dst);
            }
            // 数组元素读：`buf[i]`（元素 u8/u16/u32；常量下标地址编译期算好，运行期下标
            // 先查越界再算地址）。u8[N] 的既有路径机器码不变，见 `read_index`。
            Expr::Index { name, index } => self.read_index(name, index, dst)?,
            Expr::Add(a, b) | Expr::Sub(a, b) => {
                let (t0, t1) = self.temp_pair(ty)?;
                self.eval(a, t0)?;
                self.eval(b, t1)?;
                if matches!(e, Expr::Add(..)) {
                    self.add_places(t0, t1, dst);
                } else {
                    self.sub_places(t0, t1, dst);
                }
                self.release_pair(ty);
            }
            // 乘法：两个操作数求值到临时位置，再用 `MUL AB` 做部分积、累加到累加器，
            // 最后整块搬进目标（dst 可以在 DATA 或 XDATA；累加器恒在 DATA）。
            Expr::Mul(a, b) => {
                let (t0, t1) = self.temp_pair(ty)?;
                self.eval(a, t0)?;
                self.eval(b, t1)?;
                let acc = self.temp_place(ty)?;
                self.mul_places(t0, t1, acc);
                self.copy_place(acc, dst);
                self.release_place(ty);
                self.release_pair(ty);
            }
            // 除法/取模：同一套**移位-减长除**（u8 用 `DIV AB`）；除数为常量 0 ⇒ 编译错误；
            // 运行期除数为 0 ⇒ 确定停机（8051 没有 trap 机制，见 `divmod_places` 的说明）。
            Expr::Div(a, b) | Expr::Rem(a, b) => {
                if Self::is_literal_zero(b) {
                    return Err(CgError::unsupported(
                        "除零/取模零",
                        "除数是常量 0：ZL 规定这是**编译错误**（`docs/03:140`/`docs/04:111`），8051 后端不生成代码",
                    ));
                }
                let want_rem = matches!(e, Expr::Rem(..));
                // D = 被除数（长除结束后它就是商）；V = 除数；R = 余数。
                let d = self.temp_place(ty)?;
                self.eval(a, d)?;
                let v = self.temp_place(ty)?;
                self.eval(b, v)?;
                let r = self.temp_place(ty)?;
                self.divmod_places(d, v, r, want_rem, dst)?;
                self.release_place(ty);
                self.release_place(ty);
                self.release_place(ty);
            }
            Expr::GpioBit { port, bit } => {
                self.eval_gpio_bit(*port, *bit, dst)?;
                return Ok(());
            }
            Expr::Shl(a, k) => {
                let (t0, _) = self.temp_pair(ty)?;
                self.eval(a, t0)?;
                self.shift_place(t0, true, *k);
                self.copy_place(t0, dst);
                self.release_pair(ty);
            }
            Expr::Shr(a, k) => {
                let (t0, _) = self.temp_pair(ty)?;
                self.eval(a, t0)?;
                self.shift_place(t0, false, *k);
                self.copy_place(t0, dst);
                self.release_pair(ty);
            }
            // **`as` 宽 → 窄的运行期检查**（`spec/type-system.md §3`：越界 → trap）。
            // 8051 没有 trap/异常编码 ⇒ 与运行期除零同一出口：**确定的可观测停机**
            // `SJMP $`（`80 FE`，原地自旋）。判据：被丢掉的**高字节必须全 0**，
            // 否则就是"源值装不进目标类型"⇒ 停机（绝不静默截断）。
            Expr::CastChecked(inner, to) => {
                let from = self.type_of(inner)?;
                let src_n = from.size();
                let n = to.size();
                if n >= src_n {
                    // 判据在 MIR（只有宽→窄才发）；走到这属内部不一致，点名。
                    return Err(CgError::unsupported(
                        "as 窄化检查",
                        "目标不比源窄（MIR 判据不一致，内部错误）",
                    ));
                }
                let (t0, _) = self.temp_pair(from)?;
                self.eval(inner, t0)?;
                let ok = self.new_label("cast_ok");
                let trap = self.new_label("cast_trap");
                for off in n..src_n {
                    self.load_a(t0, off);
                    self.asm.jnz(&trap);
                }
                self.asm.sjmp(&ok);
                self.asm.label(&trap)?;
                self.asm.halt_loop();
                self.asm.label(&ok)?;
                for off in 0..n {
                    self.load_a(t0, off);
                    self.store_a(dst, off);
                }
                self.release_pair(from);
            }
            // `as`：普通（不需要检查的）转换——窄化截断、宽化零扩展。逐字节搬
            // min(from, to) 个字节，多出来的目标字节清 0。**宽 → 窄**的运行期检查在
            // `Expr::CastChecked`（上面那段，task-65）：8051 没有 trap 编码 ⇒ 用
            // `SJMP $` 确定停机（与运行期除零同一出口）。
            Expr::Cast(inner, to) => {
                let from = self.type_of(inner)?;
                if from == *to {
                    return self.eval(inner, dst);
                }
                let (t0, _) = self.temp_pair(from)?;
                self.eval(inner, t0)?;
                let n = to.size();
                let src_n = from.size();
                for off in 0..n {
                    if off < src_n {
                        self.load_a(t0, off);
                    } else {
                        self.asm.clr_a();
                    }
                    self.store_a(dst, off);
                }
                self.release_pair(from);
            }
        }
        Ok(())
    }

    /// **多字节加法**：低字节 `ADD`，高字节 `ADDC`（进位链），逐字节存回 `dst`。
    ///
    /// 8051 的 `ADD A,direct`（`25 direct`）/`ADDC A,direct`（`35 direct`）都是 **8 位**运算，
    /// 多字节必须自己串进位 —— 这就是 u16/u32 唯一需要"多字"的地方（出处：STC8H 手册
    /// 第 11 章指令表，`STC8H-manual-cn.pdf` 指令集 PDF 第 364–367 页，用户确认）。
    /// 左右操作数必须是 **DATA 临时变量**（`ADD A,direct` 只认直接地址；本后端的临时槽
    /// 恒在 DATA —— 见 `temp_pair` 的槽布局；`dst` 可以在 DATA 或 XDATA，`store_a` 各自处理）。
    fn add_places(&mut self, left: Place, right: Place, dst: Place) {
        debug_assert_eq!(left.space, Space::Data, "左操作数临时变量必须在 DATA");
        debug_assert_eq!(right.space, Space::Data, "右操作数临时变量必须在 DATA");
        let (l, r) = (left.addr as u8, right.addr as u8);
        let n = dst.ty.size();
        self.asm.mov_a_direct(l);
        self.asm.add_a_direct(r);
        self.store_a(dst, 0);
        for off in 1..n {
            self.asm.mov_a_direct(l + off as u8);
            self.asm.addc_a_direct(r + off as u8);
            self.store_a(dst, off);
        }
    }

    /// **多字节减法**：先 `CLR C`，低字节 `SUBB`，高字节继续 `SUBB`（借位链）。
    fn sub_places(&mut self, left: Place, right: Place, dst: Place) {
        debug_assert_eq!(left.space, Space::Data, "左操作数临时变量必须在 DATA");
        debug_assert_eq!(right.space, Space::Data, "右操作数临时变量必须在 DATA");
        let (l, r) = (left.addr as u8, right.addr as u8);
        let n = dst.ty.size();
        self.asm.clr_c();
        for off in 0..n {
            self.asm.mov_a_direct(l + off as u8);
            self.asm.subb_a_direct(r + off as u8);
            self.store_a(dst, off);
        }
    }

    /// **除法/取模：移位-减长除**（u8 走 `DIV AB`；u16/u32 走 8n 轮"左移 + 试减"）。
    ///
    /// 记号：`D` = 被除数（长除过程里**同时当商 Q 用**）、`V` = 除数、`R` = 余数，
    /// 三者各 `n` 字节（u16：n=2、u32：n=4），都在 DATA 临时槽里（[`Emit::temp_place`]）。
    ///
    /// **算法**（无符号 restoring division，教科书式）：
    /// ```text
    ///   R = 0; Q = D
    ///   for bit in 0..8n:
    ///       (R:Q) <<= 1          ; 左移一位：Q 的最高位进 R 的最低位
    ///       if R >= V { R -= V; Q |= 1 }
    ///   ; 结束后 Q = D / V，R = D % V
    /// ```
    /// 每轮用 8051 指令表达（bit 级推演）：
    /// 1. `CLR C; MOV A,Q[n-1]; RLC A` —— 把 **Q 的最高位**取进 C（RLC 的 C_in=0，
    ///    C_out=原 bit7；A 的中间值丢弃）；
    /// 2. `for i in 0..n { MOV A,R[i]; RLC A; MOV R[i],A }`（**低字节→高字节**）：
    ///    第一字节的 C_in 就是第 1 步取出的位 ⇒ `R = (R<<1)|bit`；之后每字节的 C_out
    ///    是它自己的 bit7 ⇒ 整块左移；
    /// 3. `CLR C; for i in 0..n { MOV A,Q[i]; RLC A; MOV Q[i],A }` —— Q 左移、低位补 0；
    /// 4. `CLR C; for i in 0..n { MOV A,R[i]; SUBB A,V[i] }` —— n 字节**借位链**（与
    ///    `cond_unsigned` 同一形状）：最终 `C=1 ⇔ R < V`；
    /// 5. `JC skip`（R<V ⇒ 这一位商为 0，跳过减法）；
    /// 6. `CLR C; for i in 0..n { MOV A,R[i]; SUBB A,V[i]; MOV R[i],A }` —— `R -= V`；
    /// 7. `ORL Q[0],#1` —— 这一位商为 1（Q 刚才左移过，bit0 必为 0）；
    /// 8. `INC count; MOV A,count; CJNE A,#8n,loop` —— 循环计数（count 是 1 字节 DATA 临时）。
    ///
    /// 结束时 `Q`（就是 `D` 的位置）= 商、`R` = 余数：`/` 取 Q、`%` 取 R。
    ///
    /// **u8 用 `DIV AB`**（`84`，A÷B ⇒ A=商、B=余数；手册 PDF 第 364–367 页 p.364）：
    /// `MOV B,A` 把除数放进 B，被除数进 A，一条指令出商/余数 —— 比 8 轮循环短得多，
    /// 且语义与长除完全一致（8 位无符号）。
    ///
    /// **除零**（先查规范再定，见报告）：
    /// * `docs/03:140` / `docs/04:111`：`/` `%` **常量除零 → 编译错误**；**运行期 → trap**。
    /// * 常量 0 除数：`lower`（MIR 常量）与 `emit`（IR 字面量）两层点名 **`E8002`/`CgError`**。
    /// * 运行期除数为 0：8051 **没有 trap/异常机制**（也没有可引用的非法指令编码）；
    ///   本后端落成**确定的可观测停机** —— 检查除数 n 个字节全 0 后 `SJMP $`（`80 FE`，
    ///   原地自旋），**绝不静默返回 0**。这是"trap 的近似"，与真 trap（复位/异常向量）
    ///   不同，报告里如实登记。检查本身也在 `Exec8051` 的语义测试里验证过（会停在停机点）。
    fn divmod_places(
        &mut self,
        d: Place,
        v: Place,
        r: Place,
        want_rem: bool,
        dst: Place,
    ) -> Result<(), CgError> {
        debug_assert_eq!(d.space, Space::Data, "被除数临时变量必须在 DATA");
        debug_assert_eq!(v.space, Space::Data, "除数临时变量必须在 DATA");
        debug_assert_eq!(r.space, Space::Data, "余数临时变量必须在 DATA");
        let n = d.ty.size() as u8;
        let (d0, v0, r0) = (d.addr as u8, v.addr as u8, r.addr as u8);
        // ── 运行期除零检查：n 个字节全 0 ⇒ 停机（trap 近似；不静默返回 0）──
        let nonzero = self.new_label("div_nonzero");
        for i in 0..n {
            self.asm.mov_a_direct(v0 + i);
            self.asm.jnz(&nonzero);
        }
        self.asm.halt_loop();
        self.asm.label(&nonzero)?;

        if n == 1 {
            // ── u8：`DIV AB`（A=商，B=余数）──
            self.asm.mov_a_direct(v0);
            self.asm.mov_direct_a(regs::B); // B = 除数
            self.asm.mov_a_direct(d0);
            self.asm.div_ab(); // A = 商，B = 余数
            if want_rem {
                self.asm.mov_a_direct(regs::B); // A = 余数
                self.asm.mov_direct_a(r0); // 余数暂存到 R 位置
                self.copy_place(r, dst);
            } else {
                self.asm.mov_direct_a(d0); // 商存回 D 位置
                self.copy_place(d, dst);
            }
            return Ok(());
        }
        // ── u16 / u32：8n 轮移位-减 ──
        // R = 0
        for i in 0..n {
            self.asm.mov_direct_imm(r0 + i, 0);
        }
        // 循环计数（1 字节 DATA 临时槽）
        let count = self.temp_place(Type::U8)?;
        self.asm.mov_direct_imm(count.addr as u8, 0);
        let loop_top = self.new_label("div_bit");
        let skip_sub = self.new_label("div_skip");
        self.asm.label(&loop_top)?;
        // 1) C = Q(=D) 的最高位
        self.asm.clr_c();
        self.asm.mov_a_direct(d0 + n - 1);
        self.asm.rlc_a();
        // 2) R = (R<<1) | C（低字节→高字节，整体左移一位）
        for i in 0..n {
            self.asm.mov_a_direct(r0 + i);
            self.asm.rlc_a();
            self.asm.mov_direct_a(r0 + i);
        }
        // 3) Q <<= 1（低位补 0）
        self.asm.clr_c();
        for i in 0..n {
            self.asm.mov_a_direct(d0 + i);
            self.asm.rlc_a();
            self.asm.mov_direct_a(d0 + i);
        }
        // 4) 比较 R 与 V（借位链：C=1 ⇔ R<V）
        self.asm.clr_c();
        for i in 0..n {
            self.asm.mov_a_direct(r0 + i);
            self.asm.subb_a_direct(v0 + i);
        }
        // 5) R<V ⇒ 这一位商 0
        self.asm.jc(&skip_sub);
        // 6) R -= V
        self.asm.clr_c();
        for i in 0..n {
            self.asm.mov_a_direct(r0 + i);
            self.asm.subb_a_direct(v0 + i);
            self.asm.mov_direct_a(r0 + i);
        }
        // 7) 这一位商 1（Q 的 bit0 刚被左移清 0）
        self.asm.orl_direct_imm(d0, 1);
        self.asm.label(&skip_sub)?;
        // 8) 循环 8n 次
        self.asm.inc_direct(count.addr as u8);
        self.asm.mov_a_direct(count.addr as u8);
        self.asm.cjne_a_imm(n * 8, &loop_top);
        self.release_place(Type::U8);
        // ── 取结果 ──
        if want_rem {
            self.copy_place(r, dst);
        } else {
            self.copy_place(d, dst);
        }
        Ok(())
    }

    /// **多字节乘法：8×8 部分积累加**（u8/u16/u32 共用；只保留低 `n` 字节 = 模 2^(8n)）。
    ///
    /// 8051 只有 8×8→16 位的 `MUL AB`（`A4`，A×B ⇒ **A=低字节、B=高字节**）。n 字节乘
    /// 就是 n² 个 8×8 部分积，但只有字节位置 `pos = i+j ≤ n-1` 的项会落进低 n 字节
    /// （u32：**10 项**；u16：3 项；u8：1 项），其余项只影响第 n 字节及更高 ⇒ **丢弃**
    /// （模 2^(8n)；与 ZL 的 `*`/`*%` 在本后端的回绕口径一致，见 `+`/`-` 的既有约定）。
    ///
    /// 每个部分积是 16 位，按 `pos` 字节位置加到累加器：
    /// ```text
    ///   B:A ← a_i × b_j              ; MUL AB（A=lo 低字节，B=hi 高字节）
    ///   acc[pos]   += lo             ; ADD A,acc[pos] —— 产生进位 C
    ///   acc[pos+1] += hi + C         ; ADDC A,B（35 F0）
    ///   acc[pos+2..n-1] += C         ; ADDC A,#0（34 00）沿高位字节把进位传完
    /// ```
    /// * `pos = n-1` 时：只加 lo —— hi 和它带出的进位都在第 n 字节及更高 ⇒ 模 2^(8n) 丢弃；
    /// * 进位**立刻**传完（而不是攒着），所以累加器只需 n 字节、**不需要第 n 字节/33 位**；
    /// * `i+j > n-1` 的项整体跳过（例：u32 的 a3b1..a3b3 不影响低 32 位）。
    ///
    /// 为什么不用 `DA A`/`DIV AB`：`MUL AB` 已经足够；`DA A` 是十进制调整、`DIV AB` 是 8 位
    /// 除法，都与 32 位乘法无关（手册指令表 PDF 第 364–367 页）。
    ///
    /// 正确性：每个项贡献 `(a_i·b_j) << 8(i+j)`；低 n 字节内的项全部累加、进位不漏，
    /// 更高位按模 2^(8n) 丢弃 ⇒ 结果 = (a×b) mod 2^(8n)。**语义验证见 `lib.rs` 的
    /// `Exec8051` 对拍测试**（u32 30+ 组、u16/u8 回归；不是只靠形状）。
    fn mul_places(&mut self, left: Place, right: Place, acc: Place) {
        debug_assert_eq!(left.space, Space::Data, "乘数临时变量必须在 DATA");
        debug_assert_eq!(right.space, Space::Data, "乘数临时变量必须在 DATA");
        debug_assert_eq!(acc.space, Space::Data, "乘法累加器必须在 DATA");
        let n = acc.ty.size() as u8;
        let acc0 = acc.addr as u8;
        // 累加器清零（临时槽恒在 DATA ⇒ `MOV direct,#0` 直址可写）。
        for k in 0..n {
            self.asm.mov_direct_imm(acc0 + k, 0);
        }
        for i in 0..n {
            for j in 0..n {
                let pos = i + j;
                if pos >= n {
                    continue; // 只影响第 n 字节及更高 ⇒ 模 2^(8n) 丢弃
                }
                // B:A = left[i] × right[j]：先 `MOV B,A` 把左字节放进 B，再把右字节读进 A。
                self.asm.mov_a_direct(left.addr as u8 + i);
                self.asm.mov_direct_a(regs::B);
                self.asm.mov_a_direct(right.addr as u8 + j);
                self.asm.mul_ab(); // A=lo, B=hi
                // acc[pos] += lo
                self.asm.add_a_direct(acc0 + pos);
                self.asm.mov_direct_a(acc0 + pos);
                if pos + 1 < n {
                    // acc[pos+1] += hi + 进位，并把进位沿 acc[pos+2..n-1] 传完
                    self.asm.mov_a_direct(acc0 + pos + 1);
                    self.asm.addc_a_direct(regs::B);
                    self.asm.mov_direct_a(acc0 + pos + 1);
                    for k in (pos + 2)..n {
                        self.asm.mov_a_direct(acc0 + k);
                        self.asm.addc_a_imm(0);
                        self.asm.mov_direct_a(acc0 + k);
                    }
                }
            }
        }
    }

    fn shift_place(&mut self, p: Place, left: bool, k: u8) {
        debug_assert_eq!(p.space, Space::Data);
        match p.ty {
            Type::U8 => {
                self.asm.mov_a_direct(p.addr as u8);
                for _ in 0..k {
                    if left {
                        self.asm.rl_a();
                    } else {
                        self.asm.rr_a();
                    }
                }
                self.asm.mov_direct_a(p.addr as u8);
            }
            Type::U16 => {
                let (lo, hi) = (p.addr as u8, (p.addr + 1) as u8);
                for _ in 0..k {
                    if left {
                        // 低字节 ADD 自己：进位进 C；高字节 RLC 把 C 移进来。
                        self.asm.mov_a_direct(lo);
                        self.asm.add_a_direct(lo);
                        self.asm.mov_direct_a(lo);
                        self.asm.mov_a_direct(hi);
                        self.asm.rlc_a();
                        self.asm.mov_direct_a(hi);
                    } else {
                        // 高字节 RRC 把最低位移进 C；低字节 RRC 把 C 移进最高位。
                        self.asm.clr_c();
                        self.asm.mov_a_direct(hi);
                        self.asm.rrc_a();
                        self.asm.mov_direct_a(hi);
                        self.asm.mov_a_direct(lo);
                        self.asm.rrc_a();
                        self.asm.mov_direct_a(lo);
                    }
                }
            }
            Type::U32 => {
                // u32 常量移位（L2）：逐位移，每次 1 位 = 低字节自加出进位、高 3 字节 RLC 串起来
                // （右移反过来：高字节 RRC 出位、低字节 RRC 串进来）。最坏 31 次 × 4 字节，
                // 没有 DIV/MUL 依赖；常量移位量由 `type_of` 限 `<32`。
                let bytes: [u8; 4] = [
                    p.addr as u8,
                    (p.addr + 1) as u8,
                    (p.addr + 2) as u8,
                    (p.addr + 3) as u8,
                ];
                for _ in 0..k {
                    if left {
                        // bit7(byte0) → C
                        self.asm.mov_a_direct(bytes[0]);
                        self.asm.add_a_direct(bytes[0]);
                        self.asm.mov_direct_a(bytes[0]);
                        // C → bit0(byte1..3)
                        for &byte in bytes.iter().skip(1) {
                            self.asm.mov_a_direct(byte);
                            self.asm.rlc_a();
                            self.asm.mov_direct_a(byte);
                        }
                    } else {
                        self.asm.clr_c();
                        // bit0(byte3) → C，高字节先移
                        for &byte in bytes.iter().rev() {
                            self.asm.mov_a_direct(byte);
                            self.asm.rrc_a();
                            self.asm.mov_direct_a(byte);
                        }
                    }
                }
            }
        }
    }

    fn emit_cond(&mut self, cond: &Cond, on_true: &str, on_false: &str) -> Result<(), CgError> {
        let ty = self.type_of(&cond.left)?;
        let tr = self.type_of(&cond.right)?;
        if ty != tr {
            return Err(CgError::unsupported(
                "混合类型比较",
                format!("{ty:?} 与 {tr:?} 比较：骨架要求两边同类型"),
            ));
        }
        let (t0, t1) = self.temp_pair(ty)?;
        self.eval(&cond.left, t0)?;
        self.eval(&cond.right, t1)?;
        let (l, r) = (t0.addr as u8, t1.addr as u8);
        match ty {
            Type::U8 => self.cond_u8(cond.op, l, r, on_true, on_false),
            Type::U16 => self.cond_u16(cond.op, l, r, on_true, on_false),
            Type::U32 => self.cond_u32(cond.op, l, r, on_true, on_false)?,
        }
        self.release_pair(ty);
        Ok(())
    }

    /// u32 比较（**L1 只做 `==` / `!=`**）：逐字节 `XRL`，第一个"不等字节"就该决定结果；
    /// 全部相等（Z 一直为 1）再给另一个结论。
    ///
    /// 顺序比较（`<`/`<=`/`>`/`>=`）要用 4 字节 `SUBB` 借位链，本批**未做** ⇒ 点名
    /// （不是"编一个看起来像的"）。
    fn cond_u32(
        &mut self,
        op: Cmp,
        l: u8,
        r: u8,
        on_true: &str,
        on_false: &str,
    ) -> Result<(), CgError> {
        match op {
            Cmp::Eq | Cmp::Ne => {
                for off in 0..4 {
                    self.asm.mov_a_direct(l + off);
                    self.asm.xrl_a_direct(r + off);
                    // 第一个不等字节：Eq 直接判假、Ne 直接判真。
                    if op == Cmp::Eq {
                        self.asm.jnz(on_false);
                    } else {
                        self.asm.jnz(on_true);
                    }
                }
                self.asm
                    .sjmp(if op == Cmp::Eq { on_true } else { on_false });
                Ok(())
            }
            Cmp::Lt | Cmp::Ge | Cmp::Gt | Cmp::Le => {
                self.cond_unsigned(op, l, r, 4, on_true, on_false);
                Ok(())
            }
        }
    }

    fn cond_u8(&mut self, op: Cmp, l: u8, r: u8, on_true: &str, on_false: &str) {
        match op {
            Cmp::Eq | Cmp::Ne => {
                // `XRL A,direct`（65 direct）：A ← 左 XOR 右，Z 标志直接可用。
                self.asm.mov_a_direct(l);
                self.asm.xrl_a_direct(r);
                if op == Cmp::Eq {
                    self.asm.jz(on_true);
                } else {
                    self.asm.jnz(on_true);
                }
                self.asm.sjmp(on_false);
            }
            Cmp::Lt | Cmp::Ge | Cmp::Le | Cmp::Gt => {
                self.asm.clr_c();
                self.asm.mov_a_direct(l);
                self.asm.subb_a_direct(r);
                self.branch_by_c(op, on_true, on_false);
            }
        }
    }

    fn cond_u16(&mut self, op: Cmp, l: u8, r: u8, on_true: &str, on_false: &str) {
        match op {
            Cmp::Eq | Cmp::Ne => {
                self.asm.mov_a_direct(l);
                self.asm.xrl_a_direct(r);
                self.asm.jnz(on_false);
                self.asm.mov_a_direct(l + 1);
                self.asm.xrl_a_direct(r + 1);
                if op == Cmp::Eq {
                    self.asm.jz(on_true);
                } else {
                    self.asm.jnz(on_true);
                }
                self.asm.sjmp(on_false);
            }
            Cmp::Lt | Cmp::Ge | Cmp::Gt | Cmp::Le => {
                // 多字节比较走共用形状：从低字节到高字节的 `SUBB` 借位链，**只判 C**。
                // （以前这里是"链 + 再看最后一个字节的 Z"实现 `<=`/`>`，见 `cond_unsigned`
                //  的推演：那个 Z 只说明**最后一个字节差为 0**，不等于整体相等，是错的。）
                self.cond_unsigned(op, l, r, 2, on_true, on_false);
            }
        }
    }

    /// **无符号多字节比较**（u16/u32 共用；u8 单字节仍走 [`Emit::branch_by_c`]）。
    ///
    /// 8051 没有 `CMP`/`CP`，标准做法是**做一次多字节减法看借位**：
    /// * `SUBB A,direct`（`95 direct`）的语义 = **`A ← A − direct − C`，借位存进 C**
    ///   （C 进 = 上一次的借位；C 出 = 这次不够减）；
    /// * 从**低字节到高字节**连做 `n` 次（先 `CLR C`），最终 C = 整个 n 字节无符号减法的借位：
    ///   `C = 1 ⇔ lhs < rhs`，`C = 0 ⇔ lhs >= rhs`（低位借位会一路传到最高字节）。
    ///
    /// **`>` / `<=` 为什么交换操作数**：不能"再看 Z"——最后一个字节的 Z 只说明**该字节**
    /// 差为 0，不等于两数相等。反例（u16）：`0x0100 − 0x0001`：
    /// 低字节 `00 − 01` ⇒ 借位 C=1、结果 FF；高字节 `01 − 00 − 1` ⇒ 结果 **00、Z=1、C=0**。
    /// 若按"JC 或 JZ 就算 ≤"会误判 `0x0100 <= 0x0001` 为真（实际 256 > 1）。
    /// 所以 `lhs > rhs` 就等价于 `rhs < lhs`、`lhs <= rhs` 就等价于 `rhs >= lhs`：
    /// **交换左右操作数**算 `rhs − lhs`，仍然只判 C —— 不需要额外的相等判定，也不会误判。
    ///
    /// 边界：`0 vs 0`（C=0，全零）、`0xFFFF_FFFF vs 0`（最高字节借位 C=1）、
    /// `0x8000_0000`（最高位为 1）都只看 C，与有符号无关 —— 无符号比较正确。
    fn cond_unsigned(&mut self, op: Cmp, l: u8, r: u8, n: u8, on_true: &str, on_false: &str) {
        match op {
            // lhs < rhs ⇔ (lhs − rhs) 借位
            Cmp::Lt => {
                self.emit_sub_chain(l, r, n);
                self.asm.jc(on_true);
                self.asm.sjmp(on_false);
            }
            // lhs >= rhs ⇔ 不借位
            Cmp::Ge => {
                self.emit_sub_chain(l, r, n);
                self.asm.jnc(on_true);
                self.asm.sjmp(on_false);
            }
            // lhs > rhs ⇔ rhs < lhs ⇔ (rhs − lhs) 借位
            Cmp::Gt => {
                self.emit_sub_chain(r, l, n);
                self.asm.jc(on_true);
                self.asm.sjmp(on_false);
            }
            // lhs <= rhs ⇔ rhs >= lhs ⇔ (rhs − lhs) 不借位
            Cmp::Le => {
                self.emit_sub_chain(r, l, n);
                self.asm.jnc(on_true);
                self.asm.sjmp(on_false);
            }
            Cmp::Eq | Cmp::Ne => unreachable!("Eq/Ne 走 XRL 路径，不进借位链"),
        }
    }

    /// `n` 字节 `lhs − rhs` 的借位链（`CLR C` + n 次 `MOV A,lhs_i`/`SUBB A,rhs_i`）。
    /// 退出时 **C = 1 ⇔ lhs < rhs**（n 字节无符号）。
    fn emit_sub_chain(&mut self, lhs: u8, rhs: u8, n: u8) {
        self.asm.clr_c();
        for off in 0..n {
            self.asm.mov_a_direct(lhs + off);
            self.asm.subb_a_direct(rhs + off);
        }
    }

    /// 单字节（u8）的 `<`/`<=`/`>`/`>=`：一次 `SUBB` 后 C/Z 都来自**同一次**减法，
    /// 所以 C（小于）和 Z（相等）可以直接组合；**多字节不能用这个组合**（见 [`Emit::cond_unsigned`]）。
    fn branch_by_c(&mut self, op: Cmp, on_true: &str, on_false: &str) {
        match op {
            Cmp::Lt => {
                self.asm.jc(on_true);
                self.asm.sjmp(on_false);
            }
            Cmp::Ge => {
                self.asm.jnc(on_true);
                self.asm.sjmp(on_false);
            }
            Cmp::Le => {
                self.asm.jc(on_true);
                self.asm.jz(on_true);
                self.asm.sjmp(on_false);
            }
            Cmp::Gt => {
                self.asm.jc(on_false);
                self.asm.jz(on_false);
                self.asm.sjmp(on_true);
            }
            Cmp::Eq | Cmp::Ne => unreachable!("Eq/Ne 不走 C 分支"),
        }
    }

    /// 等一个字节发完的**上界**（`R6:R7` 的初值，单位 = 一次 4 时钟的轮询）。
    ///
    /// 为什么要有上界：`JNB TI,$` 是**死等**。真板上只要有一样不对（P_SW1 把 TX 映射到
    /// 别的脚、Timer1 没跑、串口没接），`TI` 就永远不置位，程序会卡在这条指令上，
    /// 连 `P3.4` 的闪灯都停 —— 那不是"没打印"，那是"整块板卡死"。
    ///
    /// 上界取 **4 个字节时间**：模式 1 一帧 10 bit（1 起始 + 8 数据 + 1 停止），
    /// 一个字节 = `10 × SYSclk / 波特率` 个时钟；轮询一圈 `JNB`(2) + `DJNZ`(2) = 4 个时钟，
    /// 所以 `count = (4 × 10 × SYSclk / 波特率) / 4 = 10 × SYSclk / 波特率`。
    /// 24 MHz / 115200 ⇒ **2083** 圈 ≈ 8333 个时钟 ≈ **347 µs**（真发一个字节只要 86.8 µs）。
    ///
    /// 波特率未知（`Program::uart1_baud = None`，或 UART2 的波特率来自 Timer2）时
    /// 取满 65535 圈：24 MHz 下约 **11 ms** —— 仍然是"有界"，只是比已知波特率时宽。
    fn uart_wait_count(&self, uart: u8) -> u16 {
        if uart == 1 {
            // 改速（`baud(…)`）后仍要覆盖最慢波特率 ⇒ 用编译期算好的最大上界。
            return self.ti_wait_count;
        }
        let known = match uart {
            1 => self.uart1_baud,
            _ => None,
        };
        match known {
            Some(baud) if baud != 0 => {
                let cycles = 10u64 * u64::from(self.clock_hz) / u64::from(baud);
                cycles.clamp(1, u64::from(u16::MAX)) as u16
            }
            _ => u16::MAX,
        }
    }

    /// 轮询把 **A 里的一个字节**写进 UART1 / UART2，写完后清发送标志。
    ///
    /// UART1：`MOV SBUF,A` → **有界**等 `TI` → `CLR TI`（`TI` 是 `SCON^1`，可位寻址）。
    /// UART2：`S2CON(9AH)` **不可位寻址**，所以每一轮都要重新 `MOV A,S2CON` 再测
    /// `ACC.1`；把"读 S2CON"放在循环标签**里面**（放外面只会读一次，没置位就死等）。
    ///
    /// 两边的等待都不是 `JNB x,$` 死等，而是 `R6:R7` 倒计数：
    /// `JNB → SJMP done` / `DJNZ R7 → wait` / `DJNZ R6 → wait`，计数值由
    /// [`Emit::uart_wait_count`] 按波特率算出（见那里的公式）。超时后照样 `CLR TI` /
    /// 清 `S2TI` 继续往下走 —— **超时不会把程序卡死**，只是这一帧没发出去。
    ///
    /// `R6`/`R7` 是本后端唯一用到的两个工作寄存器（其余变量都在 DATA 里），
    /// 前提是 `PSW` 保持复位值（bank 0），本后端从不写 `PSW`。
    fn emit_uart_byte_from_a(&mut self, uart: u8) -> Result<(), CgError> {
        let wait = self.new_label("uart_wait");
        let poll = self.new_label("uart_poll");
        let done = self.new_label("uart_done");
        let count = self.uart_wait_count(uart);
        match uart {
            1 => {
                self.asm.mov_direct_a(regs::SBUF);
                let ok = self.new_label("uart_ok");
                self.emit_wait_loop(
                    uart,
                    count,
                    regs::TI_BIT,
                    &wait,
                    &poll,
                    &ok,
                    &done,
                    true, // Ok：清 TI
                    true, // 超时：计 tx_dropped
                )?;
            }
            2 => {
                self.asm.mov_direct_a(regs::S2BUF);
                let ok = self.new_label("uart_ok");
                self.emit_wait_loop(
                    uart,
                    count,
                    regs::ACC_BIT1,
                    &wait,
                    &poll,
                    &ok,
                    &done,
                    false, // UART2 的清标志在下面单独做
                    true,
                )?;
                // `S2CON(9AH)` 不可位寻址：`CLR ACC.1` 只清累加器，**清不掉 S2TI**。
                // 必须对 S2CON 本体做 `ANL direct,#0FDH`。
                self.asm.anl_direct_imm(regs::S2CON, 0xFD);
            }
            3 | 4 => {
                let (buf, con) = if uart == 3 {
                    (regs::S3BUF, regs::S3CON)
                } else {
                    (regs::S4BUF, regs::S4CON)
                };
                self.asm.mov_direct_a(buf);
                let ok = self.new_label("uart_ok");
                self.emit_wait_loop(
                    uart,
                    count,
                    regs::ACC_BIT1,
                    &wait,
                    &poll,
                    &ok,
                    &done,
                    false, // S3TI/S4TI 的清标志在下面单独做
                    true,
                )?;
                // `S3CON(ACH)`/`S4CON(84H)` 都不可位寻址 ⇒ 对本体 `ANL direct,#0FDH` 清 SxTI。
                self.asm.anl_direct_imm(con, 0xFD);
            }
            other => {
                return Err(CgError::unsupported(
                    "console.write 串口",
                    format!("UART{other}：本后端只做 UART1/UART2/UART3/UART4"),
                ));
            }
        }
        Ok(())
    }

    /// 串口控制寄存器地址（UART2/3/4 的 `SxCON` 都不可位寻址，轮询前要 `MOV A,SxCON`）。
    fn serial_con(&self, uart: u8) -> Result<u8, CgError> {
        match uart {
            2 => Ok(regs::S2CON),
            3 => Ok(regs::S3CON),
            4 => Ok(regs::S4CON),
            other => Err(CgError::unsupported(
                "串口控制寄存器",
                format!("UART{other} 没有可轮询的 SxCON"),
            )),
        }
    }

    /// 有界等待：`wait: [读状态] JNB flag,poll; SJMP done; poll: DJNZ R7,wait; DJNZ R6,wait; done:`
    ///
    /// UART1 的 `TI` 可位寻址，直接用 `JNB TI,poll`；UART2 的 `S2TI` 在 `ACC.1` 里，
    /// 每圈先 `MOV A,S2CON`（不可位寻址，见 [`Emit::emit_uart_byte_from_a`]）。
    /// 有界等待：`wait: [读状态] JNB flag,poll; SJMP ok; poll: DJNZ R7,wait; DJNZ R6,wait;
    /// 超时路径; SJMP done; ok: 成功路径; done:`
    ///
    /// * 成功 = 标志位在计数用完前置位 ⇒ 跑 `ok` 动作；
    /// * 超时 = 计数耗尽 ⇒ 跑 `timeout` 动作（写路径在这里给 `$txdrop` 饱和自增）；
    /// * `uart == 2` 时每圈先 `MOV A,S2CON`（`S2TI` 不在可位寻址 SFR 里）。
    #[allow(clippy::too_many_arguments)]
    fn emit_wait_loop(
        &mut self,
        uart: u8,
        count: u16,
        flag_bit: u8,
        wait: &str,
        poll: &str,
        ok: &str,
        done: &str,
        ok_clear_ti: bool,
        count_drop: bool,
    ) -> Result<(), CgError> {
        self.asm.mov_r_imm(6, (count >> 8) as u8);
        self.asm.mov_r_imm(7, count as u8);
        self.asm.label(wait)?;
        if uart >= 2 {
            self.asm.mov_a_direct(self.serial_con(uart)?);
        }
        self.asm.jnb(flag_bit, poll);
        self.asm.sjmp(ok);
        self.asm.label(poll)?;
        self.asm.djnz_r(7, wait);
        self.asm.djnz_r(6, wait);
        // 超时：这一帧没等到 TI。
        if count_drop {
            self.emit_tx_drop_increment()?;
        }
        self.asm.sjmp(done);
        self.asm.label(ok)?;
        if ok_clear_ti && uart == 1 {
            self.asm.clr(regs::TI_BIT);
        }
        self.asm.label(done)?;
        Ok(())
    }

    /// `$txdrop += 1`（u16 **饱和**到 65535，与 C 端 `uart_rx_drop`/`uart_tx_drop` 的饱和口径一致）。
    fn emit_tx_drop_increment(&mut self) -> Result<(), CgError> {
        let Some(drop) = self.plan.lookup(TX_DROP) else {
            return Ok(()); // 没有槽（调用方不该走到；防御性跳过）
        };
        let lo = drop.addr as u8;
        let hi = lo + 1;
        let l_inc_lo = self.new_label("txdrop_lo");
        let l_inc_hi = self.new_label("txdrop_hi");
        let l_skip = self.new_label("txdrop_skip");
        self.asm.mov_a_direct(lo);
        self.asm.cjne_a_imm(0xFF, &l_inc_lo);
        self.asm.mov_a_direct(hi);
        self.asm.cjne_a_imm(0xFF, &l_inc_hi);
        self.asm.sjmp(&l_skip); // 已饱和
        self.asm.label(&l_inc_lo)?;
        self.asm.inc_direct(lo);
        self.asm.sjmp(&l_skip);
        self.asm.label(&l_inc_hi)?;
        self.asm.mov_direct_imm(lo, 0);
        self.asm.inc_direct(hi);
        self.asm.label(&l_skip)?;
        Ok(())
    }

    /// 立即数字节：`MOV A,#imm` 然后走轮询写。
    fn emit_uart_imm(&mut self, uart: u8, byte: u8) -> Result<(), CgError> {
        self.asm.mov_a_imm(byte);
        self.emit_uart_byte_from_a(uart)
    }

    /// 十进制打印：把 `value` 求值到临时 `u16`，再用**重复减法**逐位输出。
    ///
    /// 为什么不用 `DIV AB`：`DIV AB` 只除 8 位，`u16` 要先写 16 位长除法；
    /// 重复减法最多减 6 次（65535/10000），代码更小、每个分支都可单独断言。
    /// 前导零抑制用 `flag`（DATA 里的一个字节）：`flag=1` 表示已经输出过非零位。
    /// 十进制打印（`console.write(n)`）：把 `u8`/`u16`/`u32` 值写成 **1..=10 位十进制 ASCII**。
    ///
    /// **算法：重复减法，从最高位往低位打（不需要缓冲）**。
    /// 对一串 10 的幂（`1e9 … 1`，u32；u16 用 `1e4 … 1`；u8 先零扩展到 u16）：
    /// 反复把"当前值"减去这个幂，能减几次就是这一位的数字（0..=9），减一次 `INC` 一位计数；
    /// 减不动了就输出这一位（前导零抑制：数字 0 且还没输出过任何非零位 ⇒ 跳过；
    /// **最低位强制输出**，保证 `n = 0` 打印 `"0"` 而不是空串）。
    ///
    /// 为什么不用 `/10 %10` 循环再逆序：那需要**最多 10 字节的缓冲**（IR/内存计划里没有
    /// 局部字节缓冲设施，只有全局/state；在 `emit` 里偷偷加隐藏全局会破坏内存计划的语义）。
    /// 重复减法**不需要缓冲、不破坏 `n`**（先求值到临时变量），代价是每位最多 9 次减法 ——
    /// 对调试打印完全不敏感。这与既有 u8/u16 的实现同一条算法（见 `emit_dec_digit`）。
    fn emit_console_dec(
        &mut self,
        uart: u8,
        value: &Expr,
        tx: Option<&crate::ir::UartTxQueueSrc>,
    ) -> Result<(), CgError> {
        let ty = self.type_of(value)?;
        match ty {
            Type::U8 | Type::U16 => {
                let (t0, t1) = self.temp_pair(Type::U16)?;
                if ty == Type::U16 {
                    self.eval(value, t0)?;
                } else {
                    // 先按 u8 求值到低字节，再把高字节清 0（零扩展）。
                    let low = Place {
                        space: t0.space,
                        addr: t0.addr,
                        ty: Type::U8,
                    };
                    self.eval(value, low)?;
                    self.asm.mov_direct_imm((t0.addr + 1) as u8, 0);
                }
                let (lo, hi) = (t0.addr as u8, (t0.addr + 1) as u8);
                let digit = t1.addr as u8;
                let flag = (t1.addr + 1) as u8;
                self.asm.mov_direct_imm(flag, 0);
                // (高字节, 低字节, 是否强制输出)：10000 / 1000 / 100 / 10 / 1。
                // 最后一位强制输出，保证 n = 0 时打印 "0" 而不是空字符串。
                for (dhi, dlo, force) in [
                    (0x27u8, 0x10u8, false),
                    (0x03, 0xE8, false),
                    (0x00, 0x64, false),
                    (0x00, 0x0A, false),
                    (0x00, 0x01, true),
                ] {
                    self.emit_dec_digit(uart, lo, hi, digit, flag, dhi, dlo, force, tx)?;
                }
                self.release_pair(Type::U16);
            }
            Type::U32 => {
                // 32 位临时值占 2 个槽（4 B）；`t1` 的低两字节当"数字计数 + 已输出标志"。
                let (t0, t1) = self.temp_pair(Type::U32)?;
                self.eval(value, t0)?;
                let base = t0.addr as u8;
                let digit = t1.addr as u8;
                let flag = (t1.addr + 1) as u8;
                self.asm.mov_direct_imm(flag, 0);
                // 10 的幂从 1e9 到 1（u32 最多 10 位）；最低位强制输出。
                for pow in [
                    1_000_000_000u32,
                    100_000_000,
                    10_000_000,
                    1_000_000,
                    100_000,
                    10_000,
                    1_000,
                    100,
                    10,
                    1,
                ] {
                    self.emit_dec_digit32(uart, base, digit, flag, pow, pow == 1, tx)?;
                }
                self.release_pair(Type::U32);
            }
        }
        Ok(())
    }

    /// **4 字节**一位十进制（u32 打印专用；与 u16 的 [`Emit::emit_dec_digit`] 同一思路）：
    /// 把 `base..base+3` 里能减多少个 `pow` 数出来（0..=9），必要时把数字打成 ASCII 发出去。
    ///
    /// 比较用 **4 字节 `SUBB` 借位链**（`CLR C` + 4×`MOV A,base[i]`/`SUBB A,#pow_i`；
    /// 最后 `C=1 ⇔ 值 < pow` ⇒ 减不动了）；减法同样是 4 字节 `SUBB` 链并写回。
    /// `pow` 是**编译期常量** ⇒ 每字节用 `SUBB A,#imm`（`94 imm`），不需要再占临时变量。
    #[allow(clippy::too_many_arguments)]
    fn emit_dec_digit32(
        &mut self,
        uart: u8,
        base: u8,
        digit: u8,
        flag: u8,
        pow: u32,
        force: bool,
        tx: Option<&crate::ir::UartTxQueueSrc>,
    ) -> Result<(), CgError> {
        let pow_bytes = pow.to_le_bytes();
        let loop_l = self.new_label("dec32_loop");
        let done = self.new_label("dec32_done");
        let print = self.new_label("dec32_print");
        let skip = self.new_label("dec32_skip");
        self.asm.mov_direct_imm(digit, 0);
        self.asm.label(&loop_l)?;
        // 值 >= pow ?（4 字节借位链：C=1 ⇔ 值 < pow）
        self.asm.clr_c();
        for i in 0..4 {
            self.asm.mov_a_direct(base + i);
            self.asm.subb_a_imm(pow_bytes[i as usize]);
        }
        self.asm.jc(&done);
        // 值 -= pow（4 字节借位链，写回）
        self.asm.clr_c();
        for i in 0..4 {
            self.asm.mov_a_direct(base + i);
            self.asm.subb_a_imm(pow_bytes[i as usize]);
            self.asm.mov_direct_a(base + i);
        }
        self.asm.inc_direct(digit);
        self.asm.sjmp(&loop_l);
        self.asm.label(&done)?;
        // 输出：数字非 0，或之前已经输出过（flag=1），或这是最低位（force）。
        self.asm.mov_a_direct(digit);
        self.asm.jnz(&print);
        if !force {
            self.asm.mov_a_direct(flag);
            self.asm.jz(&skip);
        }
        self.asm.label(&print)?;
        self.asm.mov_a_direct(digit);
        self.asm.add_a_imm(b'0');
        match tx {
            // 轮询模式：逐字节等 TI 的阻塞写（既有行为，字节序列不变）。
            None => self.emit_uart_byte_from_a(uart)?,
            // 发送中断模式（task-241）：**非阻塞入队**（每个 ASCII 字节）。
            Some(q) => self.emit_tx_enqueue_from_a(q)?,
        }
        self.asm.mov_direct_imm(flag, 1);
        self.asm.label(&skip)?;
        Ok(())
    }

    /// 一位十进制：把 `hi:lo` 里能减多少个 `(dhi,dlo)` 数出来（0..=9），必要时输出。
    #[allow(clippy::too_many_arguments)]
    fn emit_dec_digit(
        &mut self,
        uart: u8,
        lo: u8,
        hi: u8,
        digit: u8,
        flag: u8,
        dhi: u8,
        dlo: u8,
        force: bool,
        tx: Option<&crate::ir::UartTxQueueSrc>,
    ) -> Result<(), CgError> {
        let loop_l = self.new_label("dec_loop");
        let sub_l = self.new_label("dec_sub");
        let hi_ne = self.new_label("dec_hi_ne");
        let lo_ne = self.new_label("dec_lo_ne");
        let done = self.new_label("dec_done");
        let print = self.new_label("dec_print");
        let skip = self.new_label("dec_skip");

        self.asm.mov_direct_imm(digit, 0);
        self.asm.label(&loop_l)?;
        // 无符号比较 hi:lo 与 dhi:dlo；`CJNE` 同时给"不等"和 C（A < imm）。
        self.asm.mov_a_direct(hi);
        self.asm.cjne_a_imm(dhi, &hi_ne);
        self.asm.mov_a_direct(lo);
        self.asm.cjne_a_imm(dlo, &lo_ne);
        self.asm.sjmp(&sub_l); // 相等 ⇒ 减
        self.asm.label(&hi_ne)?;
        self.asm.jc(&done); // hi < dhi ⇒ 不够减
        self.asm.sjmp(&sub_l); // hi > dhi ⇒ 减
        self.asm.label(&lo_ne)?;
        self.asm.jc(&done); // hi 相等且 lo < dlo ⇒ 不够减
        self.asm.label(&sub_l)?;
        self.asm.clr_c();
        self.asm.mov_a_direct(lo);
        self.asm.subb_a_imm(dlo);
        self.asm.mov_direct_a(lo);
        self.asm.mov_a_direct(hi);
        self.asm.subb_a_imm(dhi);
        self.asm.mov_direct_a(hi);
        self.asm.inc_direct(digit);
        self.asm.sjmp(&loop_l);
        self.asm.label(&done)?;
        self.asm.mov_a_direct(digit);
        self.asm.jnz(&print);
        if !force {
            self.asm.mov_a_direct(flag);
            self.asm.jz(&skip);
        }
        self.asm.label(&print)?;
        self.asm.mov_a_direct(digit);
        self.asm.add_a_imm(b'0');
        match tx {
            // 轮询模式：逐字节等 TI 的阻塞写（既有行为，字节序列不变）。
            None => self.emit_uart_byte_from_a(uart)?,
            // 发送中断模式（task-241）：**非阻塞入队**（每个 ASCII 字节）。
            Some(q) => self.emit_tx_enqueue_from_a(q)?,
        }
        self.asm.mov_direct_imm(flag, 1);
        self.asm.label(&skip)?;
        Ok(())
    }

    /// 数组实参的基址来源：`(是否形参槽, 地址)`。
    ///
    /// * 实参是全局/局部数组 ⇒ 编译期常量地址（必须是 XDATA；DATA 数组当数组实参点名）；
    /// * 实参是**调用方自己的数组形参** ⇒ 把调用方的基址槽原样抄给被调方（缓冲继续往下传）。
    fn array_arg_base(&self, name: &str) -> Result<(bool, u16), CgError> {
        if let Some(&(_, elem, slot)) = self.param_arrays.get(name) {
            if elem != Type::U8 {
                return Err(CgError::unsupported(
                    "数组实参",
                    format!("数组形参 `{name}` 的元素类型是 {elem:?}（只做 u8 缓冲）"),
                ));
            }
            return Ok((true, slot));
        }
        let g = self.globals.get(name).ok_or_else(|| {
            CgError::unsupported(
                "数组实参",
                format!("数组实参 `{name}` 不是已分配的数组（只做全局/局部/state 数组与数组形参）"),
            )
        })?;
        let a = self.alloc(name)?;
        if a.space != Space::Xdata {
            return Err(CgError::unsupported(
                "DATA 数组当数组实参",
                format!(
                    "数组实参 `{name}` 分配在 DATA：数组形参的基址按 XDATA 16 位地址传 \
                     （DATA 只有 8 位地址）；把它放大成缓冲（落 XDATA）再传"
                ),
            ));
        }
        let _ = g;
        Ok((false, a.addr))
    }

    /// 发射一次调用：实参写进被调函数的**静态形参槽** ⇒ `LCALL` ⇒ 需要时把返回值槽搬进 `dst`。
    ///
    /// 为什么形参槽是固定全局地址：8051 这份代码生成没有栈帧/重入（局部变量静态分配），
    /// 递归/重入已由 `lower` 点名禁止 ⇒ 同一时刻只有一个调用在飞。
    fn emit_call(&mut self, name: &str, args: &[Arg], dst: Option<&str>) -> Result<(), CgError> {
        let f = self.fns.get(name).cloned().ok_or_else(|| {
            CgError::unsupported("未定义函数", format!("调用 `{name}()` 没有定义"))
        })?;
        if f.params.len() != args.len() {
            return Err(CgError::internal(format!(
                "调用 `{name}()` 的实参 {} 个与形参 {} 个不一致",
                args.len(),
                f.params.len()
            )));
        }
        for (p, arg) in f.params.iter().zip(args) {
            match (p.kind, arg) {
                (ParamKind::Scalar(t), Arg::Value(e)) => {
                    let a = self.alloc(&p.name)?.clone();
                    let dst = Place {
                        space: a.space,
                        addr: a.addr,
                        ty: t,
                    };
                    if self.type_of(e)? != t {
                        return Err(CgError::unsupported(
                            "调用实参类型",
                            format!("`{name}({}(…))` 的实参类型与形参 {t:?} 不一致", p.name),
                        ));
                    }
                    self.eval(e, dst)?;
                }
                (ParamKind::Array { elem, len }, Arg::Array(arg_name)) => {
                    let (is_slot, addr) = self.array_arg_base(arg_name)?;
                    // 元素类型/长度必须与形参一致（MIR 已类型检查过；这里双保险）。
                    if is_slot {
                        if let Some(&(alen, aelem, _)) = self.param_arrays.get(arg_name)
                            && (alen != len || aelem != elem)
                        {
                            return Err(CgError::internal(format!(
                                "数组形参 `{arg_name}` 的长度/元素类型与 `{name}` 的形参不一致"
                            )));
                        }
                    } else {
                        let af = self.array_facts_global(arg_name)?;
                        if af.len != len || af.elem != elem {
                            return Err(CgError::internal(format!(
                                "数组 `{arg_name}` 的长度/元素类型与 `{name}` 的形参不一致"
                            )));
                        }
                    }
                    let slot = self.alloc(&p.name)?.addr as u8;
                    if is_slot {
                        // 把调用方自己的基址槽抄给被调方（`MOV direct,direct`）。
                        self.asm.mov_direct_direct(addr as u8, slot);
                        self.asm.mov_direct_direct(addr as u8 + 1, slot + 1);
                    } else {
                        let [hi, lo] = addr.to_be_bytes();
                        self.asm.mov_direct_imm(slot, lo);
                        self.asm.mov_direct_imm(slot + 1, hi);
                    }
                }
                (kind, arg) => {
                    return Err(CgError::unsupported(
                        "调用实参",
                        format!("`{name}()` 的形参类别 {kind:?} 与实参 {arg:?} 不匹配"),
                    ));
                }
            }
        }
        self.asm.lcall(&fn_label(name));
        if let Some(dst) = dst {
            let ret_name = format!("{name}$ret");
            let ra = self.alloc(&ret_name)?.clone();
            let ty = *self.types.get(&ret_name).ok_or_else(|| {
                CgError::internal(format!(
                    "`{name}` 的返回槽没有类型（void 函数不该有返回值）"
                ))
            })?;
            let src = Place {
                space: ra.space,
                addr: ra.addr,
                ty,
            };
            let dstp = self.place(dst)?;
            self.copy_place(src, dstp);
        }
        Ok(())
    }

    /// 发射一个用户函数：`label:` 函数体 → 出口标签 → `RET`。
    ///
    /// 形参槽/返回值槽/局部变量都是**静态地址**（见 [`crate::ir::Function`]）；
    /// 硬件栈只用于 `LCALL` 的返回地址（每层 2 B）。
    fn emit_function(&mut self, f: &Function) -> Result<(), CgError> {
        let label = fn_label(&f.name);
        self.asm.label(&label)?;
        self.cur_fn = Some(f.name.clone());
        self.fn_epilogue = Some(format!("{label}_end"));
        self.temp_top = 0;
        self.loops.clear();
        self.emit_stmts(&f.body)?;
        let end = self
            .fn_epilogue
            .clone()
            .ok_or_else(|| CgError::internal("函数出口标签丢了"))?;
        self.asm.label(&end)?;
        self.fn_epilogue = None;
        self.cur_fn = None;
        self.asm.ret(); // RET（22）
        Ok(())
    }

    /// 硬件 I²C 的公共前缀：EAXFR=1 / I2C_S 选脚 / I2CCFG（ENI2C|MSSL|MSSPEED）。
    ///
    /// 出处同 [`crate::ir::Stmt::I2cProbe`] 的文档（手册印刷 p.735/736/737）。
    fn i2c_begin(&mut self, scl: (u8, u8), i2c_s: u8, msspeed: u8) -> Result<(), CgError> {
        let want = match scl {
            (1, 5) => Some(0u8),
            (2, 5) => Some(1u8),
            (7, 7) => Some(2u8),
            (3, 2) => Some(3u8),
            _ => None,
        };
        if want != Some(i2c_s) {
            return Err(CgError::internal(format!(
                "I²C：I2C_S={i2c_s} 与 SCL 脚 P{}.{} 不匹配（手册 §21.1 p.735）",
                scl.0, scl.1
            )));
        }
        self.asm.orl_direct_imm(0xBA, 0x80); // EAXFR=1（§3.1.2 印刷 p.96）
        self.asm.anl_direct_imm(0xBA, 0xCF); // 清 I2C_S[1:0]
        if i2c_s != 0 {
            self.asm.orl_direct_imm(0xBA, i2c_s << 4);
        }
        self.asm.mov_dptr(0xFE80); // I2CCFG
        self.asm.mov_a_imm(0xC0 | (msspeed & 0x3F));
        self.asm.movx_dptr_a();
        Ok(())
    }

    /// 把地址（u8 常量/变量）装进 A 并左移 1 位、bit0 = R/W（`addr<<1 | rw`）。
    fn i2c_load_addr_bits(&mut self, addr: &Expr, rw: bool) -> Result<(), CgError> {
        match addr {
            Expr::U8(v) => {
                self.asm.mov_a_imm((v << 1) | u8::from(rw));
                Ok(())
            }
            Expr::Var(n) => {
                let p = self.place(n)?;
                if p.space == Space::Data {
                    self.asm.mov_a_direct(p.addr as u8);
                } else {
                    self.asm.mov_dptr(p.addr);
                    self.asm.movx_a_dptr();
                }
                self.asm.clr_c();
                self.asm.rlc_a(); // bit0 必为 0
                if rw {
                    self.asm.inc_a(); // bit0 = 1 ⇒ 读方向
                }
                Ok(())
            }
            other => Err(CgError::unsupported(
                "I²C 地址实参",
                format!("`{other:?}` 不是 u8 常量/变量（8051 本批只做这两种）"),
            )),
        }
    }

    /// 发送 A 里的一个字节（`I2CTXD` + MSCMD=1010）→ 等 MSIF → 判 ACK。
    ///
    /// ACK（`MSACKI=0`）跳到 `ok`；NACK（`MSACKI=1`，手册 §21.3.4 印刷 p.739-740）跳到 `nack`。
    fn i2c_send_byte_check_ack(&mut self, ok: &str, nack: &str) -> Result<(), CgError> {
        self.asm.mov_dptr(0xFE86); // I2CTXD
        self.asm.movx_dptr_a();
        self.i2c_cmd(0x0A)?; // 发送+接收 ACK（§21.3.2 印刷 p.738）
        self.asm.mov_dptr(0xFE82); // I2CMSST
        self.asm.movx_a_dptr();
        self.asm.jnb(0xE1, ok); // MSACKI=0 ⇒ ACK（近跳到 ok）
        // NACK 分支可能落在 128 字节之外（write_read 的两段事务）⇒ 用 LJMP，不用 SJMP。
        self.asm.ljmp(nack);
        Ok(())
    }

    /// **10 位地址阶段第一字节**（task-178）：`11110 A9 A8 R/W` = `0xF0 | (A9:A8)<<1 | R/W`。
    ///
    /// 10 位地址协议按 I²C 标准（NXP UM10204 §3.1.2）；STC8H 手册**没有 10 位地址寄存器**
    ///（`I2CSLADR` 是从机 7 位地址，印刷 p.736/741），主机侧只能按 §21.3.2 的逐字节命令
    ///（`I2CTXD` + MSCMD=1010，印刷 p.738）手工发。地址实参可以是 u16 常量/变量（10 位）或
    /// u8（零扩展）。**真板未验证 ✗**。
    fn i2c_10bit_first(&mut self, addr: &Expr, rw: bool) -> Result<(), CgError> {
        match addr {
            Expr::U8(v) => {
                self.asm
                    .mov_a_imm(0xF0 | (((*v as u16 >> 7) as u8) & 0x06) | u8::from(rw));
            }
            Expr::U16(v) => {
                self.asm
                    .mov_a_imm(0xF0 | (((*v >> 7) as u8) & 0x06) | u8::from(rw));
            }
            Expr::Var(n) => {
                let p = self.place(n)?;
                let is_u16 = self.types.get(n) == Some(&Type::U16);
                if p.space == Space::Data {
                    if is_u16 {
                        self.asm.mov_a_direct(p.addr as u8 + 1); // 高字节
                    } else {
                        self.asm.clr_a();
                    }
                } else {
                    self.asm.mov_dptr(p.addr + 1);
                    self.asm.movx_a_dptr();
                }
                self.asm.anl_a_imm(0x03); // A9:A8
                self.asm.clr_c();
                self.asm.rlc_a(); // <<1
                if rw {
                    self.asm.inc_a();
                }
                self.asm.add_a_imm(0xF0);
            }
            other => {
                return Err(CgError::unsupported(
                    "I²C 10 位地址实参",
                    format!("`{other:?}` 不是 u8/u16 常量或变量"),
                ));
            }
        }
        Ok(())
    }

    /// **10 位地址阶段低 8 位**（第二个字节 = 地址低 8 位）。
    fn i2c_10bit_low(&mut self, addr: &Expr) -> Result<(), CgError> {
        match addr {
            Expr::U8(v) => {
                self.asm.mov_a_imm(*v);
            }
            Expr::U16(v) => {
                self.asm.mov_a_imm(*v as u8);
            }
            Expr::Var(n) => {
                let p = self.place(n)?;
                if p.space == Space::Data {
                    self.asm.mov_a_direct(p.addr as u8);
                } else {
                    self.asm.mov_dptr(p.addr);
                    self.asm.movx_a_dptr();
                }
            }
            other => {
                return Err(CgError::unsupported(
                    "I²C 10 位地址实参",
                    format!("`{other:?}` 不是 u8/u16 常量或变量"),
                ));
            }
        }
        Ok(())
    }

    /// 10 位 **probe**：`S <11110xx0> <low8> P`（两字节都等 ACK）。
    fn emit_i2c_probe10(
        &mut self,
        scl: (u8, u8),
        i2c_s: u8,
        msspeed: u8,
        addr: &Expr,
        dst: &str,
    ) -> Result<(), CgError> {
        self.i2c_begin(scl, i2c_s, msspeed)?;
        self.i2c_cmd(0x01)?; // START
        let nack = self.new_label("i2c_p10_nack");
        let end = self.new_label("i2c_p10_end");
        let a1 = self.new_label("i2c_p10_a1");
        let a2 = self.new_label("i2c_p10_a2");
        self.i2c_10bit_first(addr, false)?;
        self.i2c_send_byte_check_ack(&a1, &nack)?;
        self.asm.label(&a1)?;
        self.i2c_10bit_low(addr)?;
        self.i2c_send_byte_check_ack(&a2, &nack)?;
        self.asm.label(&a2)?;
        self.i2c_set_tag(dst, 1)?;
        self.i2c_cmd(0x06)?; // STOP
        self.asm.sjmp(&end);
        self.asm.label(&nack)?;
        self.i2c_set_tag(dst, 0)?;
        self.i2c_cmd(0x06)?;
        self.asm.label(&end)?;
        Ok(())
    }

    /// 10 位 **write**：`S <11110xx0> <low8> <data…> P`。
    #[allow(clippy::too_many_arguments)]
    fn emit_i2c_write10(
        &mut self,
        scl: (u8, u8),
        i2c_s: u8,
        msspeed: u8,
        addr: &Expr,
        data: &(String, u16),
        tag_ok: u8,
        tag_nack: u8,
        dst: &str,
    ) -> Result<(), CgError> {
        let (base, len) = self.i2c_buffer(&data.0)?;
        self.i2c_begin(scl, i2c_s, msspeed)?;
        self.i2c_cmd(0x01)?; // START
        let nack = self.new_label("i2c_w10_nack");
        let end = self.new_label("i2c_w10_end");
        let a1 = self.new_label("i2c_w10_a1");
        let a2 = self.new_label("i2c_w10_a2");
        self.i2c_10bit_first(addr, false)?;
        self.i2c_send_byte_check_ack(&a1, &nack)?;
        self.asm.label(&a1)?;
        self.i2c_10bit_low(addr)?;
        self.i2c_send_byte_check_ack(&a2, &nack)?;
        self.asm.label(&a2)?;
        self.i2c_emit_tx_loop(base, len, &nack)?;
        self.i2c_set_tag(dst, tag_ok)?;
        self.i2c_cmd(0x06)?;
        self.asm.sjmp(&end);
        self.asm.label(&nack)?;
        self.i2c_set_tag(dst, tag_nack)?;
        self.i2c_cmd(0x06)?;
        self.asm.label(&end)?;
        Ok(())
    }

    /// 10 位 **read**：`S <11110xx0> <low8> Sr <11110xx1> <data…> P`（读方向必须重复起始）。
    #[allow(clippy::too_many_arguments)]
    fn emit_i2c_read10(
        &mut self,
        scl: (u8, u8),
        i2c_s: u8,
        msspeed: u8,
        addr: &Expr,
        buf: &(String, u16),
        tag_ok: u8,
        tag_nack: u8,
        dst: &str,
    ) -> Result<(), CgError> {
        let (base, len) = self.i2c_buffer(&buf.0)?;
        self.i2c_begin(scl, i2c_s, msspeed)?;
        self.i2c_cmd(0x01)?; // START
        let nack = self.new_label("i2c_r10_nack");
        let end = self.new_label("i2c_r10_end");
        let a1 = self.new_label("i2c_r10_a1");
        let a2 = self.new_label("i2c_r10_a2");
        let a3 = self.new_label("i2c_r10_a3");
        self.i2c_10bit_first(addr, false)?; // 先写方向发地址
        self.i2c_send_byte_check_ack(&a1, &nack)?;
        self.asm.label(&a1)?;
        self.i2c_10bit_low(addr)?;
        self.i2c_send_byte_check_ack(&a2, &nack)?;
        self.asm.label(&a2)?;
        self.i2c_cmd(0x01)?; // **重复起始 SR**
        self.i2c_10bit_first(addr, true)?; // 读方向
        self.i2c_send_byte_check_ack(&a3, &nack)?;
        self.asm.label(&a3)?;
        self.i2c_emit_rx_loop(base, len, &nack)?;
        self.i2c_set_tag(dst, tag_ok)?;
        self.i2c_cmd(0x06)?;
        self.asm.sjmp(&end);
        self.asm.label(&nack)?;
        self.i2c_set_tag(dst, tag_nack)?;
        self.i2c_cmd(0x06)?;
        self.asm.label(&end)?;
        Ok(())
    }

    /// 10 位 **write_read**：`S <11110xx0> <low8> <w…> Sr <11110xx1> <r…> P`。
    #[allow(clippy::too_many_arguments)]
    fn emit_i2c_write_read10(
        &mut self,
        scl: (u8, u8),
        i2c_s: u8,
        msspeed: u8,
        addr: &Expr,
        wdata: &(String, u16),
        rbuf: &(String, u16),
        tag_ok: u8,
        tag_nack: u8,
        dst: &str,
    ) -> Result<(), CgError> {
        let (wbase, wlen) = self.i2c_buffer(&wdata.0)?;
        let (rbase, rlen) = self.i2c_buffer(&rbuf.0)?;
        self.i2c_begin(scl, i2c_s, msspeed)?;
        self.i2c_cmd(0x01)?; // START
        let nack = self.new_label("i2c_wr10_nack");
        let end = self.new_label("i2c_wr10_end");
        let a1 = self.new_label("i2c_wr10_a1");
        let a2 = self.new_label("i2c_wr10_a2");
        let a3 = self.new_label("i2c_wr10_a3");
        self.i2c_10bit_first(addr, false)?;
        self.i2c_send_byte_check_ack(&a1, &nack)?;
        self.asm.label(&a1)?;
        self.i2c_10bit_low(addr)?;
        self.i2c_send_byte_check_ack(&a2, &nack)?;
        self.asm.label(&a2)?;
        self.i2c_emit_tx_loop(wbase, wlen, &nack)?;
        self.i2c_cmd(0x01)?; // **重复起始 SR**
        self.i2c_10bit_first(addr, true)?;
        self.i2c_send_byte_check_ack(&a3, &nack)?;
        self.asm.label(&a3)?;
        self.i2c_emit_rx_loop(rbase, rlen, &nack)?;
        self.i2c_set_tag(dst, tag_ok)?;
        self.i2c_cmd(0x06)?;
        self.asm.sjmp(&end);
        self.asm.label(&nack)?;
        self.i2c_set_tag(dst, tag_nack)?;
        self.i2c_cmd(0x06)?;
        self.asm.label(&end)?;
        Ok(())
    }

    /// 计算 `DPTR = base + idx`（base 是 XDATA 数组基址，idx 是 u8 局部/临时槽）。
    fn i2c_dptr_base_plus_idx(&mut self, base: u16, idx: u8) -> Result<(), CgError> {
        // 顺序必须是 `MOV A,DPL` → `ADD A,idx`（**不要** `ADD A,DPL`：8051 没有这条，
        // 且执行器对 `ADD A,direct` 的 DPL 读取不特殊处理；`MOV A,DPL` 是标准写法）。
        self.asm.mov_dptr(base);
        self.asm.mov_a_direct(crate::regs::DPL);
        self.asm.add_a_direct(idx);
        self.asm.mov_direct_a(crate::regs::DPL);
        self.asm.mov_a_direct(crate::regs::DPH);
        self.asm.addc_a_imm(0);
        self.asm.mov_direct_a(crate::regs::DPH);
        Ok(())
    }

    /// 缓冲区（XDATA）地址与长度：只做 u8 元素的 XDATA 数组（DATA 数组点名）。
    fn i2c_buffer(&self, buf: &str) -> Result<(u16, u16), CgError> {
        let a = self.alloc(buf)?;
        if a.space != Space::Xdata {
            return Err(CgError::unsupported(
                "I²C 缓冲",
                format!(
                    "缓冲 `{buf}` 落在 DATA 段：I²C 的逐字节收发用 DPTR 间接寻址，只做 XDATA 数组"
                ),
            ));
        }
        let len = self
            .globals
            .get(buf)
            .map(|g| g.len)
            .ok_or_else(|| CgError::internal(format!("缓冲 `{buf}` 没有全局登记")))?;
        Ok((a.addr, len))
    }

    /// `write` 的发送循环：`for i in 0..len { I2CTXD = buf[i]; MSCMD=1010; wait; ACK? }`。
    fn i2c_emit_tx_loop(&mut self, base: u16, len: u16, nack: &str) -> Result<(), CgError> {
        let (idx, _) = self.temp_pair(Type::U8)?;
        let idx_addr = idx.addr as u8;
        self.asm.mov_a_imm(0);
        self.asm.mov_direct_a(idx_addr);
        let start = self.new_label("i2c_tx_loop");
        let body = self.new_label("i2c_tx_body");
        let done = self.new_label("i2c_tx_done");
        let ack = self.new_label("i2c_tx_ack");
        self.asm.label(&start)?;
        self.asm.mov_a_direct(idx_addr);
        self.asm.cjne_a_imm(len as u8, &body);
        self.asm.sjmp(&done);
        self.asm.label(&body)?;
        self.i2c_dptr_base_plus_idx(base, idx_addr)?;
        self.asm.movx_a_dptr(); // A = buf[i]
        self.i2c_send_byte_check_ack(&ack, nack)?;
        self.asm.label(&ack)?;
        self.asm.inc_direct(idx_addr);
        self.asm.sjmp(&start);
        self.asm.label(&done)?;
        self.release_pair(Type::U8);
        Ok(())
    }

    /// `read` 的接收循环：逐字节 MSCMD=1011（ACK）/末字节 1100（NAK）→ 读 I2CRXD → 存缓冲。
    fn i2c_emit_rx_loop(&mut self, base: u16, len: u16, nack: &str) -> Result<(), CgError> {
        let (idx, spare) = self.temp_pair(Type::U8)?;
        let (idx_addr, spare_addr) = (idx.addr as u8, spare.addr as u8);
        self.asm.mov_a_imm(0);
        self.asm.mov_direct_a(idx_addr);
        let start = self.new_label("i2c_rx_loop");
        let body = self.new_label("i2c_rx_body");
        let done = self.new_label("i2c_rx_done");
        let use_nak = self.new_label("i2c_rx_last");
        let cmd_go = self.new_label("i2c_rx_cmd");
        let ack = self.new_label("i2c_rx_ack");
        self.asm.label(&start)?;
        self.asm.mov_a_direct(idx_addr);
        self.asm.cjne_a_imm(len as u8, &body);
        self.asm.sjmp(&done);
        self.asm.label(&body)?;
        // 最后一字节发 NAK（MSCMD=1100），其它字节发 ACK（MSCMD=1011）。
        self.asm.mov_a_direct(idx_addr);
        self.asm.cjne_a_imm(len.wrapping_sub(1) as u8, &use_nak);
        self.asm.mov_a_imm(0x0B); // 接收数据 + 发 ACK(0)
        self.asm.sjmp(&cmd_go);
        self.asm.label(&use_nak)?;
        self.asm.mov_a_imm(0x0C); // 接收数据 + 发 NAK(1)
        self.asm.label(&cmd_go)?;
        self.asm.mov_dptr(0xFE81); // I2CMSCR
        self.asm.movx_dptr_a();
        // 等 MSIF。
        let wait = self.new_label("i2c_rx_wait");
        let ready = self.new_label("i2c_rx_ready");
        self.asm.label(&wait)?;
        self.asm.mov_dptr(0xFE82);
        self.asm.movx_a_dptr();
        self.asm.jb(0xE6, &ready);
        self.asm.sjmp(&wait);
        self.asm.label(&ready)?;
        self.asm.anl_a_imm(0xBF); // 清 MSIF（写回）
        self.asm.movx_dptr_a();
        self.asm.mov_dptr(0xFE87); // I2CRXD
        self.asm.movx_a_dptr();
        self.asm.mov_direct_a(spare_addr); // 暂存收到的字节
        self.i2c_dptr_base_plus_idx(base, idx_addr)?;
        self.asm.mov_a_direct(spare_addr);
        self.asm.movx_dptr_a(); // buf[i] = byte
        self.asm.inc_direct(idx_addr);
        self.asm.sjmp(&start);
        self.asm.label(&done)?;
        let _ = (&ack, &nack);
        self.release_pair(Type::U8);
        Ok(())
    }

    /// 把结果 tag 写进 `dst`（u8，DATA）。
    fn i2c_set_tag(&mut self, dst: &str, tag: u8) -> Result<(), CgError> {
        let d = self.place(dst)?;
        if d.space != Space::Data {
            return Err(CgError::internal("I²C 结果变量必须在 DATA"));
        }
        self.asm.mov_direct_imm(d.addr as u8, tag);
        Ok(())
    }

    /// **硬件 I²C `write`**（task-105 L2）：见 [`crate::ir::Stmt::I2cWrite`]。
    #[allow(clippy::too_many_arguments)] // IR 语句字段原样展开（地址/缓冲/tag/结果各自独立）
    fn emit_i2c_write(
        &mut self,
        scl: (u8, u8),
        i2c_s: u8,
        msspeed: u8,
        addr: &Expr,
        ten_bit: bool,
        data: &(String, u16),
        tag_ok: u8,
        tag_nack: u8,
        dst: &str,
    ) -> Result<(), CgError> {
        if ten_bit {
            return self.emit_i2c_write10(scl, i2c_s, msspeed, addr, data, tag_ok, tag_nack, dst);
        }
        let (base, len) = self.i2c_buffer(&data.0)?;
        self.i2c_begin(scl, i2c_s, msspeed)?;
        self.i2c_cmd(0x01)?; // START
        let nack_lbl = self.new_label("i2c_write_nack");
        let end_lbl = self.new_label("i2c_write_end");
        let ack_lbl = self.new_label("i2c_write_ack");
        self.i2c_load_addr_bits(addr, false)?;
        self.i2c_send_byte_check_ack(&ack_lbl, &nack_lbl)?;
        self.asm.label(&ack_lbl)?;
        self.i2c_emit_tx_loop(base, len, &nack_lbl)?;
        self.i2c_set_tag(dst, tag_ok)?;
        self.i2c_cmd(0x06)?; // STOP
        self.asm.sjmp(&end_lbl);
        self.asm.label(&nack_lbl)?;
        self.i2c_set_tag(dst, tag_nack)?;
        self.i2c_cmd(0x06)?;
        self.asm.label(&end_lbl)?;
        Ok(())
    }

    /// **硬件 I²C `read`**（task-105 L3）：见 [`crate::ir::Stmt::I2cRead`]。
    #[allow(clippy::too_many_arguments)] // IR 语句字段原样展开（地址/缓冲/tag/结果各自独立）
    fn emit_i2c_read(
        &mut self,
        scl: (u8, u8),
        i2c_s: u8,
        msspeed: u8,
        addr: &Expr,
        ten_bit: bool,
        buf: &(String, u16),
        tag_ok: u8,
        tag_nack: u8,
        dst: &str,
    ) -> Result<(), CgError> {
        if ten_bit {
            return self.emit_i2c_read10(scl, i2c_s, msspeed, addr, buf, tag_ok, tag_nack, dst);
        }
        let (base, len) = self.i2c_buffer(&buf.0)?;
        self.i2c_begin(scl, i2c_s, msspeed)?;
        self.i2c_cmd(0x01)?; // START
        let nack_lbl = self.new_label("i2c_read_nack");
        let end_lbl = self.new_label("i2c_read_end");
        let ack_lbl = self.new_label("i2c_read_ack");
        self.i2c_load_addr_bits(addr, true)?; // 读方向
        self.i2c_send_byte_check_ack(&ack_lbl, &nack_lbl)?;
        self.asm.label(&ack_lbl)?;
        self.i2c_emit_rx_loop(base, len, &nack_lbl)?;
        self.i2c_set_tag(dst, tag_ok)?;
        self.i2c_cmd(0x06)?; // STOP
        self.asm.sjmp(&end_lbl);
        self.asm.label(&nack_lbl)?;
        self.i2c_set_tag(dst, tag_nack)?;
        self.i2c_cmd(0x06)?;
        self.asm.label(&end_lbl)?;
        Ok(())
    }

    /// **硬件 I²C `write_read`**（task-105 L3）：写阶段 → 重复 START → 读阶段 → STOP。
    #[allow(clippy::too_many_arguments)] // IR 语句字段原样展开（地址/缓冲/tag/结果各自独立）
    fn emit_i2c_write_read(
        &mut self,
        scl: (u8, u8),
        i2c_s: u8,
        msspeed: u8,
        addr: &Expr,
        ten_bit: bool,
        wdata: &(String, u16),
        rbuf: &(String, u16),
        tag_ok: u8,
        tag_nack: u8,
        dst: &str,
    ) -> Result<(), CgError> {
        if ten_bit {
            return self.emit_i2c_write_read10(
                scl, i2c_s, msspeed, addr, wdata, rbuf, tag_ok, tag_nack, dst,
            );
        }
        let (wbase, wlen) = self.i2c_buffer(&wdata.0)?;
        let (rbase, rlen) = self.i2c_buffer(&rbuf.0)?;
        self.i2c_begin(scl, i2c_s, msspeed)?;
        self.i2c_cmd(0x01)?; // START（写阶段）
        let nack_lbl = self.new_label("i2c_wr_nack");
        let end_lbl = self.new_label("i2c_wr_end");
        let ack1 = self.new_label("i2c_wr_ack1");
        self.i2c_load_addr_bits(addr, false)?;
        self.i2c_send_byte_check_ack(&ack1, &nack_lbl)?;
        self.asm.label(&ack1)?;
        self.i2c_emit_tx_loop(wbase, wlen, &nack_lbl)?;
        // 重复 START（手册 §21.3.2 印刷 p.738：忙状态下写 START 命令即触发重复起始）。
        self.i2c_cmd(0x01)?;
        let ack2 = self.new_label("i2c_wr_ack2");
        self.i2c_load_addr_bits(addr, true)?;
        self.i2c_send_byte_check_ack(&ack2, &nack_lbl)?;
        self.asm.label(&ack2)?;
        self.i2c_emit_rx_loop(rbase, rlen, &nack_lbl)?;
        self.i2c_set_tag(dst, tag_ok)?;
        self.i2c_cmd(0x06)?; // STOP
        self.asm.sjmp(&end_lbl);
        self.asm.label(&nack_lbl)?;
        self.i2c_set_tag(dst, tag_nack)?;
        self.i2c_cmd(0x06)?;
        self.asm.label(&end_lbl)?;
        Ok(())
    }

    /// 硬件 SPI 的公共前缀（task-109，STC8H §20 印刷 p.713-714 / §10.1.2 p.327）：
    ///
    /// 1. `P_SW1.SPI_S` 选脚（`P_SW1=A2H`，B3:B2；只改这两位，保留 S1_S 等）；
    /// 2. 三根功能脚模式：**MOSI/SCLK 推挽输出、MISO 高阻输入**（复位默认全是高阻，
    ///    不显式配置的话主机根本驱动不了总线）；
    /// 3. `SPCTL = SSIG|SPEN|DORD|MSTR|CPOL|CPHA|SPR`（主机模式：`SSIG=1, MSTR=1`，§20.2.2 p.714）；
    /// 4. 写 `SPSTAT` 的 SPIF/WCOL = 1 清标志（W1C，§20.2.1 p.713-714）。
    fn spi_begin(
        &mut self,
        spi_s: u8,
        spctl: u8,
        mosi: (u8, u8),
        miso: (u8, u8),
        sclk: (u8, u8),
    ) -> Result<(), CgError> {
        self.asm.anl_direct_imm(0xA2, 0xF3); // P_SW1：清 SPI_S[1:0]
        if spi_s != 0 {
            self.asm.orl_direct_imm(0xA2, spi_s << 2);
        }
        self.emit_port_mode(mosi.0, mosi.1, IoMode::PushPull)?;
        self.emit_port_mode(sclk.0, sclk.1, IoMode::PushPull)?;
        self.emit_port_mode(miso.0, miso.1, IoMode::HighZ)?;
        self.asm.mov_direct_imm(0xCE, spctl); // SPCTL
        self.asm.mov_direct_imm(0xCD, 0xC0); // SPSTAT：SPIF/WCOL 写 1 清
        Ok(())
    }

    /// SPI 缓冲（XDATA 数组名）→ (基址, 长度)；DATA 数组点名。
    fn spi_buffer(&self, buf: &str) -> Result<(u16, u16), CgError> {
        let a = self.alloc(buf)?;
        if a.space != Space::Xdata {
            return Err(CgError::unsupported(
                "SPI 缓冲",
                format!(
                    "缓冲 `{buf}` 落在 DATA 段：SPI 逐字节收发用 DPTR 间接寻址，只做 XDATA 数组"
                ),
            ));
        }
        let len = self
            .globals
            .get(buf)
            .map(|g| g.len)
            .ok_or_else(|| CgError::internal(format!("缓冲 `{buf}` 没有全局登记")))?;
        Ok((a.addr, len))
    }

    /// 写一个 XFR 字节（PWMA 寄存器都是扩展 SFR，`MOV DPTR,#addr; MOV A,#imm; MOVX @DPTR,A`）。
    fn pwm_xfr_imm(&mut self, addr: u16, v: u8) {
        self.asm.mov_dptr(addr);
        self.asm.mov_a_imm(v);
        self.asm.movx_dptr_a();
    }

    /// 无条件停机（`SJMP $`）：运行期越界用，**不夹取/不截断**（spec 的 `set`/`set_raw` 口径）。
    fn pwm_trap(&mut self) -> Result<(), CgError> {
        let trap = self.new_label("pwm_trap");
        self.asm.label(&trap)?;
        self.asm.sjmp(&trap);
        Ok(())
    }

    /// **PWMA 通道 1 初始化**（task-123，L0）：见 [`crate::ir::Stmt::PwmInit`] 的寄存器/页号表。
    #[allow(clippy::too_many_arguments)] // IR 字段原样展开（脚/PS/PSCR/ARR/CCMR/CCER/ENO/BKR）
    fn emit_pwm_init(
        &mut self,
        pin: (u8, u8),
        ps: u8,
        pscr: u16,
        arr: u16,
        ccmr: u8,
        ccer: u8,
        eno: u8,
        bkr: u8,
        cr1: u8,
    ) -> Result<(), CgError> {
        // **PWMA 寄存器在 FEC0H 起的扩展 SFR（XFR）⇒ 访问前必须 `EAXFR=1`**
        //（`P_SW2.B7`，手册 §3.1.2 印刷 **p.96**）。task-158 修：此前单路 Pwm 漏了这一步，
        // Exec8051 不校验所以一直绿，但真板上所有 PWMA 写都不会生效。
        self.asm.orl_direct_imm(0xBA, 0x80);
        self.emit_port_mode(pin.0, pin.1, IoMode::PushPull)?;
        self.pwm_xfr_imm(0xFEB2, ps); // PWMA_PS：C1PS 选通道 1 输出脚（p.808）
        // 16 位寄存器必须**先写高字节**（p.780/830）。
        self.pwm_xfr_imm(0xFED0, (pscr >> 8) as u8); // PWMA_PSCRH
        self.pwm_xfr_imm(0xFED1, pscr as u8); // PWMA_PSCRL
        self.pwm_xfr_imm(0xFED2, (arr >> 8) as u8); // PWMA_ARRH
        self.pwm_xfr_imm(0xFED3, arr as u8); // PWMA_ARRL
        self.pwm_xfr_imm(0xFEC8, ccmr); // PWMA_CCMR1：OC1M=110 PWM 模式 1 + OC1PE=1（p.820）
        self.pwm_xfr_imm(0xFECC, ccer); // PWMA_CCER1：CC1E=1（+ CC1P 反相）（p.816/地址表 p.316）
        self.pwm_xfr_imm(0xFEDD, bkr); // PWMA_BKR：MOE=1 主输出使能（p.832）
        self.pwm_xfr_imm(0xFEB1, eno); // PWMA_ENO：ENO1P=1（p.809）
        self.pwm_xfr_imm(0xFED5, 0); // CCR1H = 0（初始 0%，p.830）
        self.pwm_xfr_imm(0xFED6, 0); // CCR1L
        self.pwm_xfr_imm(0xFEC7, 0x01); // PWMA_EGR：UG 产生更新事件（预装载 → 影子）
        self.pwm_xfr_imm(0xFEC0, cr1); // PWMA_CR1：CEN=1；align=2 时 CMS=01（0x21，p.811-812）
        Ok(())
    }

    /// **通道 → 寄存器表**（task-256 多通道）：`(CCMRx, CCERx, CCER 半字节位移, ENOxP 掩码, CCRx 高字节, CCRx 低字节)`。
    ///
    /// 手册事实（印刷页 = PDF 索引 − 21）：`PWMA_CCMR1/2/3/4` = **FEC8/9/A/BH**（每通道**独立**
    /// 8 位寄存器，不是「CCMR2 高半字节放 OC3M/OC4M」）；`PWMA_CCER1` = **FECCH**（B7:B4 = 通道 2
    /// 的 CC2NP..CC2E）、`PWMA_CCER2` = **FECDH**（B3:B0 = 通道 3、B7:B4 = 通道 4）；
    /// `PWMA_ENO` = **FEB1H**（B0=ENO1P、B2=ENO2P、B4=ENO3P、B6=ENO4P）；`CCR1~4` = **FED5H..FEDCH**
    /// （各 16 位、高字节先写）。寄存器总表 印刷 p.315-317；§22.7.13-17 p.823-828；§22.7.2 p.809。
    fn pwm_ch_regs(channel: u8) -> Result<(u16, u16, u8, u8, u16, u16), CgError> {
        Ok(match channel {
            1 => (0xFEC8, 0xFECC, 0, 0x01, 0xFED5, 0xFED6),
            2 => (0xFEC9, 0xFECC, 4, 0x04, 0xFED7, 0xFED8),
            3 => (0xFECA, 0xFECD, 0, 0x10, 0xFED9, 0xFEDA),
            4 => (0xFECB, 0xFECD, 4, 0x40, 0xFEDB, 0xFEDC),
            n => {
                return Err(CgError::internal(format!(
                    "PWMA 通道 {n} 不存在（只做 1..=4 的正输出）"
                )));
            }
        })
    }

    /// **XFR 读-改-写**（task-256 多通道必需）：`A = MOVX(addr); A = A&clear | set; MOVX(addr) = A`。
    /// 为什么要 RMW：`PWMA_PS`/`PWMA_CCER1`/`PWMA_ENO` 是**多通道共享的一个字节**
    /// （PS：C1PS=B1:0…C4PS=B7:6；ENO：ENO1P=B0…ENO4N=B7；CCER1：通道 1 低 4 位 + 通道 2 高 4 位）
    /// ⇒ 直接写整字节会把别的通道的配置踩掉。
    fn pwm_xfr_rmw(&mut self, addr: u16, clear: u8, set: u8) {
        self.asm.mov_dptr(addr);
        self.asm.movx_a_dptr();
        if clear != 0xFF {
            self.asm.anl_a_imm(clear);
        }
        if set != 0 {
            self.asm.orl_a_imm(set);
        }
        self.asm.movx_dptr_a();
    }

    /// **PWMA 组级初始化**（task-256）：`EAXFR=1`（P_SW2.B7，§3.1.2 印刷 p.96）→ `IOAUX=0`
    /// （**必须 0**，否则 PWMxP 还要过 BKR 门控，§22.7.3 印刷 p.810-811）→ `PSCR`（FED0/1，高字节先）
    /// → `ARR`（FED2/3，高字节先；§22.3.2 p.780）。
    fn emit_pwm_group_init(&mut self, pscr: u16, arr: u16) {
        self.asm.orl_direct_imm(0xBA, 0x80); // EAXFR=1
        self.pwm_xfr_imm(0xFEB3, 0x00); // PWMA_IOAUX = 0（PWMxP 直接由 ENOxP 控制）
        self.pwm_xfr_imm(0xFED0, (pscr >> 8) as u8); // PWMA_PSCRH
        self.pwm_xfr_imm(0xFED1, pscr as u8); // PWMA_PSCRL
        self.pwm_xfr_imm(0xFED2, (arr >> 8) as u8); // PWMA_ARRH
        self.pwm_xfr_imm(0xFED3, arr as u8); // PWMA_ARRL
    }

    /// **PWMA 单通道初始化**（task-256，通道 1~4 正输出）：脚推挽 → `PS` 两-bit（读-改-写）
    /// → `CCMRx`（PWM 模式 1 + 预装载 ⇒ `0x68`，§22.5.7 p.798 / §22.7.12 p.820）
    /// → `CCERx` 半字节（CCxE=1，`invert` 时 CCxP=1；§22.7.16/17 p.826-828）→ `ENOxP`（OR）
    /// → `CCRx = 0`（初始 0%）。
    fn emit_pwm_channel_init(
        &mut self,
        channel: u8,
        pin: (u8, u8),
        ps: u8,
        invert: bool,
    ) -> Result<(), CgError> {
        let (ccmr, ccer, ccer_shift, eno_mask, ccr_hi, ccr_lo) = Self::pwm_ch_regs(channel)?;
        // `PWMA_IOAUX = 0`：PWMxP 直接由 ENOxP 控制（若为 1 还要过 BKR 门控，§22.7.3 印刷
        // p.810-811）。**必须每次通道初始化都写**：通道 1 走既有 `PwmInit`（不写 IOAUX、
        // 为保单通道字节不变），多通道时后面的通道要把它补成 0。
        self.pwm_xfr_imm(0xFEB3, 0x00);
        self.emit_port_mode(pin.0, pin.1, IoMode::PushPull)?;
        let ps_shift = (channel - 1) * 2;
        let ps_clear = !((0b11u8) << ps_shift);
        self.pwm_xfr_rmw(0xFEB2, ps_clear, ps << ps_shift); // PWMA_PS：CxPS 两-bit
        self.pwm_xfr_imm(ccmr, 0x68); // OCxM=110（PWM 模式 1）+ OCxPE=1
        let nibble = 0x0F << ccer_shift;
        let ccer_bits = ((u8::from(invert) << 1) | 0x01) << ccer_shift; // CCxP(可选) + CCxE
        self.pwm_xfr_rmw(ccer, !nibble, ccer_bits);
        self.pwm_xfr_rmw(0xFEB1, 0xFF, eno_mask); // ENO：置 ENOxP
        self.pwm_xfr_imm(ccr_hi, 0);
        self.pwm_xfr_imm(ccr_lo, 0);
        Ok(())
    }

    /// **PWMA 输出总闸**（task-256）：`BKR.MOE=1`（§22.7.33 p.832）→ `EGR.UG=1`
    /// （启动前把预装载值送影子，§22.5.7 p.798）→ `CR1`（CEN=1；中央对齐含 CMS，§22.7.4 p.811-812）。
    fn emit_pwm_start(&mut self, bkr: u8, cr1: u8) {
        self.pwm_xfr_imm(0xFEDD, bkr);
        self.pwm_xfr_imm(0xFEC7, 0x01);
        self.pwm_xfr_imm(0xFEC0, cr1);
    }

    /// **PWM `set(percent)`**（task-123/256）：`CCRx = percent`（ARR=99 ⇒ 100 级量化），
    /// 运行期 `percent > 100` ⇒ 停机 trap；写完后 `EGR.UG` 把预装载值送影子寄存器。
    fn emit_pwm_set_percent(&mut self, channel: u8, percent: &Expr) -> Result<(), CgError> {
        let p = self.temp_place(Type::U8)?;
        self.eval(percent, p)?;
        let addr = p.addr as u8;
        let not100 = self.new_label("pwm_p_not100");
        let ok = self.new_label("pwm_p_ok");
        self.asm.mov_a_direct(addr);
        self.asm.cjne_a_imm(100, &not100);
        self.asm.sjmp(&ok); // 恰好 100 ⇒ 合法（CCR=100 > ARR ⇒ 恒高 = 100%）
        self.asm.label(&not100)?;
        self.asm.jc(&ok); // < 100 合法
        self.pwm_trap()?; // > 100 ⇒ 停机（不夹取）
        self.asm.label(&ok)?;
        let (_, _, _, _, ccr_hi, ccr_lo) = Self::pwm_ch_regs(channel)?;
        // CCRxH=0、CCRxL=percent（`pwm_xfr_imm` 会改 A，所以先写高字节再重新装低字节）。
        self.pwm_xfr_imm(ccr_hi, 0);
        self.asm.mov_a_direct(addr);
        self.asm.mov_dptr(ccr_lo);
        self.asm.movx_dptr_a();
        self.pwm_xfr_imm(0xFEC7, 0x01); // EGR.UG：预装载 → 影子（OCxPE=1，p.820）
        self.release_place(Type::U8);
        Ok(())
    }

    /// **PWM `set_raw(raw)`**（task-123，L1）：运行期范围检查 `0..=ARR(99)`，越界停机；
    /// 范围内 `CCR = raw` 并 UG 生效。
    fn emit_pwm_set_raw(&mut self, channel: u8, raw: &Expr) -> Result<(), CgError> {
        let r = self.temp_place(Type::U16)?;
        self.eval(raw, r)?;
        let (lo, hi) = (r.addr as u8, r.addr as u8 + 1);
        let bad = self.new_label("pwm_raw_bad");
        let good = self.new_label("pwm_raw_good");
        // hi != 0 ⇒ 一定 > 99 ⇒ trap。
        self.asm.mov_a_direct(hi);
        self.asm.jnz(&bad);
        let not99 = self.new_label("pwm_raw_not99");
        self.asm.mov_a_direct(lo);
        self.asm.cjne_a_imm(99, &not99);
        self.asm.sjmp(&good);
        self.asm.label(&not99)?;
        self.asm.jc(&good);
        self.asm.label(&bad)?;
        self.pwm_trap()?;
        self.asm.label(&good)?;
        // CCRx = raw（hi 已确认 0）。
        let (_, _, _, _, ccr_hi, ccr_lo) = Self::pwm_ch_regs(channel)?;
        self.pwm_xfr_imm(ccr_hi, 0);
        self.asm.mov_a_direct(lo);
        self.asm.mov_dptr(ccr_lo);
        self.asm.movx_dptr_a();
        self.pwm_xfr_imm(0xFEC7, 0x01);
        self.release_place(Type::U16);
        Ok(())
    }

    /// **`PwmPair` 互补+死区初始化**（task-155）：PWMA 通道 1 的 PWM1P/PWM1N。
    ///
    /// 顺序（全部 XFR 写 ⇒ 先置 `EAXFR=1`，§3.1.2 印刷 p.96）：两脚推挽 → `PS`（C1PS）→
    /// `PSCR/ARR`（高字节先）→ `CCMR1`（PWM 模式 1）→ `CCER1`（CC1E|CC1NE）→ `ENO`（ENO1P|ENO1N）
    /// → `DTR`（死区）→ `BKR.MOE` → `CCR1=0` → `EGR.UG` → `CR1.CEN`。
    fn emit_pwm_pair_init(&mut self, stmt: &Stmt) -> Result<(), CgError> {
        let Stmt::PwmPairInit {
            p_pin,
            n_pin,
            ps,
            pscr,
            arr,
            ccmr,
            ccer,
            eno,
            bkr,
            dtr,
        } = stmt
        else {
            return Err(CgError::internal("PwmPairInit 分发错误"));
        };
        // XFR（PWMA 寄存器 FEC0H 起）访问要求 EAXFR=1（P_SW2.B7，§3.1.2 印刷 p.96）。
        self.asm.orl_direct_imm(0xBA, 0x80);
        self.emit_port_mode(p_pin.0, p_pin.1, IoMode::PushPull)?;
        self.emit_port_mode(n_pin.0, n_pin.1, IoMode::PushPull)?;
        self.pwm_xfr_imm(0xFEB2, *ps); // PWMA_PS：C1PS
        self.pwm_xfr_imm(0xFED0, (*pscr >> 8) as u8); // PWMA_PSCRH
        self.pwm_xfr_imm(0xFED1, *pscr as u8); // PWMA_PSCRL
        self.pwm_xfr_imm(0xFED2, (*arr >> 8) as u8); // PWMA_ARRH
        self.pwm_xfr_imm(0xFED3, *arr as u8); // PWMA_ARRL
        self.pwm_xfr_imm(0xFEC8, *ccmr); // PWMA_CCMR1：PWM 模式 1（OC1M=110）+ 预装载
        self.pwm_xfr_imm(0xFECC, *ccer); // PWMA_CCER1：CC1E|CC1NE（互补）
        self.pwm_xfr_imm(0xFEB1, *eno); // PWMA_ENO：ENO1P|ENO1N
        self.pwm_xfr_imm(0xFEDE, *dtr); // PWMA_DTR：DTGA[7:0] 死区编码（§22.7.34 p.833）
        self.pwm_xfr_imm(0xFEDD, *bkr); // PWMA_BKR（FEDDH，地址表 印刷 p.316）：MOE=1
        self.pwm_xfr_imm(0xFED5, 0); // PWMA_CCR1H = 0
        self.pwm_xfr_imm(0xFED6, 0); // PWMA_CCR1L = 0
        self.pwm_xfr_imm(0xFEC7, 0x01); // PWMA_EGR.UG：影子生效
        self.pwm_xfr_imm(0xFEC0, 0x01); // PWMA_CR1.CEN=1（边沿对齐）
        Ok(())
    }

    /// **`PwmPair.enable()`**（task-258）：`PWMA_ENO` 读-改-写置 `ENO1P|ENO1N`（0x03）。
    /// 与单路 `Pwm.enable()` 同口径：只动本通道位（ENO 是多通道共享字节）。
    fn emit_pwm_pair_enable(&mut self) {
        self.pwm_xfr_rmw(0xFEB1, 0xFF, 0x03);
    }

    /// **`PwmPair.disable()`**（task-258）：`PWMA_ENO` 清 `ENO1P|ENO1N`（读-改-写，清 0xFC），
    /// 并把 PWM1P/PWM1N **两脚拉物理低**（`CLR bit`；spec：与 `invert` 无关、比较值保留）。
    fn emit_pwm_pair_disable(&mut self, p_pin: (u8, u8), n_pin: (u8, u8)) -> Result<(), CgError> {
        self.pwm_xfr_rmw(0xFEB1, !0x03, 0);
        for pin in [p_pin, n_pin] {
            let bit_addr = gpio_bit_address(pin.0, pin.1)?;
            self.asm.clr(bit_addr);
        }
        Ok(())
    }

    /// 写 PSCR 影子寄存器（高字节先，手册 §22.3.3 印刷 p.780）+ `EGR.UG` 生效（地址表 p.316）。
    fn pwm_write_pscr_ug(&mut self, pscr: u16) {
        self.pwm_xfr_imm(0xFED0, (pscr >> 8) as u8); // PWMA_PSCRH
        self.pwm_xfr_imm(0xFED1, pscr as u8); // PWMA_PSCRL
        self.pwm_xfr_imm(0xFEC7, 0x01); // PWMA_EGR.UG：更新事件 → 影子生效
    }

    /// **`Pwm.hz(f)` 运行期改频**（task-149）：见 [`crate::ir::Stmt::PwmSetHz`] 的公式/页号/误差口径。
    ///
    /// * **常量 hz**：编译期算 `PSCR+1 = (SYSclk/100)/hz`（要求 `SYSclk % 100 == 0` 且整除、
    ///   范围 1..=65536）⇒ 直接写 PSCR 影子 + UG；**频率误差 = 0**（不可达值 lower 已点名）。
    /// * **运行期 hz**：`hz(u32)` → `num = SYSclk/100`（u32 常量）→ `q,r = num / hz`（u32 长除）
    ///   → 余数非 0 / q==0 / q>65536 ⇒ **停机 trap**（不四舍五入）；`PSCR = q-1` 写影子 + UG。
    /// * **CCR1 不动** ⇒ 占空比（100 级计数语义）保持不变；ARR 仍 99（不重写）。
    fn emit_pwm_set_hz(&mut self, hz: &Expr, clock_hz: u32, center: bool) -> Result<(), CgError> {
        // 边沿对齐一周期 = ARR+1 = 100 个 CK_CNT；中心对齐 = 上+下 = 2×(ARR+1) = 200（证据 B，
        // 若硬件按 2×ARR 计则偏差 ≈1%，真板未验证 ✗）。
        let counts: u32 = if center { 200 } else { 100 };
        let base = clock_hz / counts;
        if clock_hz == 0 || clock_hz % counts != 0 {
            return Err(CgError::unsupported(
                "PWM 改频的 SYSclk",
                format!(
                    "SYSclk = {clock_hz} Hz 不能被 {counts} 整除：ARR=99 下 PSCR+1 = \
                     (SYSclk/{counts})/f 需要 SYSclk/{counts} 为整数，否则 8051 不猜"
                ),
            ));
        }
        // 常量：编译期精确算。
        if let Expr::U32(v) = hz {
            let f = u64::from(*v);
            if f == 0 || u64::from(base) % f != 0 {
                return Err(CgError::unsupported(
                    "PWM 改频的 hz 常量",
                    format!(
                        "f = {f} Hz 无法用 SYSclk={clock_hz} 的 100 级计数精确表示\
                         （要求 SYSclk/100 = {base} 能被 f 整除；不四舍五入）"
                    ),
                ));
            }
            let q = u64::from(base) / f;
            if !(1..=65536).contains(&q) {
                return Err(CgError::unsupported(
                    "PWM 改频的 hz 范围",
                    format!(
                        "f = {f} Hz 需要的预分频 PSCR+1 = {q} 超出 1..=65536（PSCR 16 位）；\
                         可达范围 {base}/65536 ..= {base} Hz"
                    ),
                ));
            }
            self.pwm_write_pscr_ug((q - 1) as u16);
            return Ok(());
        }
        // 运行期：hz32 = hz；num = SYSclk/100；q,r = num/hz。
        let hz32 = self.temp_place(Type::U32)?;
        self.eval(hz, hz32)?;
        let num = self.temp_place(Type::U32)?;
        self.store_imm(num, base);
        let r = self.temp_place(Type::U32)?;
        self.divmod_places(num, hz32, r, false, num)?;
        let bad = self.new_label("pwm_hz_bad");
        let ok = self.new_label("pwm_hz_ok");
        // 余数全 0（必须整除）。
        for i in 0..4u16 {
            self.load_a(r, i);
            self.asm.jnz(&bad);
        }
        // q == 0 ⇒ hz > SYSclk/100 ⇒ 停机。
        let q_nonzero = self.new_label("pwm_hz_qnz");
        for i in 0..4u16 {
            self.load_a(num, i);
            self.asm.jnz(&q_nonzero);
        }
        self.asm.sjmp(&bad);
        self.asm.label(&q_nonzero)?;
        // q <= 65536：高 2 字节 0；num[1] ≤ 1，且 num[1]==1 时 num[0]==0。
        self.load_a(num, 3);
        self.asm.jnz(&bad);
        self.load_a(num, 2);
        self.asm.jnz(&bad);
        self.load_a(num, 1);
        let not_one = self.new_label("pwm_hz_notone");
        let cond_ok = self.new_label("pwm_hz_cond_ok");
        self.asm.cjne_a_imm(1, &not_one);
        self.load_a(num, 0);
        self.asm.jnz(&bad);
        self.asm.sjmp(&cond_ok);
        self.asm.label(&not_one)?;
        self.asm.jc(&cond_ok); // A==0 ⇒ q < 65536，合法
        self.asm.sjmp(&bad);
        self.asm.label(&cond_ok)?;
        // PSCR = q - 1（u32 减法，借位链）。
        self.asm.clr_c();
        self.load_a(num, 0);
        self.asm.subb_a_imm(1);
        self.store_a(num, 0);
        for i in 1..4u16 {
            self.load_a(num, i);
            self.asm.subb_a_imm(0);
            self.store_a(num, i);
        }
        // 写 PSCR（低 2 字节）高字节先 + UG。
        self.load_a(num, 1);
        self.asm.mov_dptr(0xFED0);
        self.asm.movx_dptr_a();
        self.load_a(num, 0);
        self.asm.mov_dptr(0xFED1);
        self.asm.movx_dptr_a();
        self.asm.sjmp(&ok);
        self.asm.label(&bad)?;
        self.asm.halt_loop();
        self.asm.label(&ok)?;
        self.pwm_xfr_imm(0xFEC7, 0x01); // EGR.UG（常量路径同一条）
        self.release_place(Type::U32); // r
        self.release_place(Type::U32); // num
        self.release_place(Type::U32); // hz32
        Ok(())
    }

    /// **PWM `enable()`**（L2）：重新使能输出（比较值/定时器保留）。
    fn emit_pwm_enable(&mut self, channel: u8) -> Result<(), CgError> {
        let (_, _, _, eno_mask, _, _) = Self::pwm_ch_regs(channel)?;
        self.pwm_xfr_rmw(0xFEB1, 0xFF, eno_mask); // 只置本通道的 ENOxP（其余通道不动）
        Ok(())
    }

    /// **PWM `disable()`**（L2/256）：清本通道 `ENOxP` 并把引脚拉**物理低**（与 invert 无关；
    /// 定时器继续跑、比较值保留）。
    fn emit_pwm_disable(&mut self, channel: u8, pin: (u8, u8)) -> Result<(), CgError> {
        let (_, _, _, eno_mask, _, _) = Self::pwm_ch_regs(channel)?;
        self.pwm_xfr_rmw(0xFEB1, !eno_mask, 0);
        let bit_addr = gpio_bit_address(pin.0, pin.1)?;
        self.asm.clr(bit_addr);
        Ok(())
    }

    /// **STC8H 12 位 ADC 单次转换**（task-117）：见 [`crate::ir::Stmt::AdcRead`]。
    ///
    /// 机器码序列（寄存器地址/位定义：手册 §19 印刷 p.678-680）：
    /// ```text
    /// PxM0/PxM1 设高阻输入        ; 选中通道的脚必须是高阻输入（p.678）
    /// 75 DE <adccfg>              ; ADCCFG：RESFMT=1（右对齐）+ SPEED
    /// 75 BC <80H|ch>              ; ADC_CONTR：ADC_POWER=1 + 通道
    /// （约 1ms 上电稳定等待：25×250 简化软件循环，手册 p.678「建议等待约 1ms」，非精确）
    /// 75 BC <C0H|ch>              ; ADC_CONTR：ADC_START=1（硬件完成后自动清）
    /// E5 BC / 30 E5 rel           ; MOV A,ADC_CONTR; JNB ACC.5（ADC_FLAG）等转换完成
    /// 53 BC DF                    ; ANL ADC_CONTR,#DFH：ADC_FLAG 写 0（软件清零，p.678）
    /// E5 BD / 54 0F / 75 hi       ; 高 4 位：D11:D8 = ADC_RES[3:0]
    /// E5 BE / 75 lo               ; 低 8 位：D7:D0 = ADC_RESL
    /// ```
    /// ADC 上电稳定等待（约 1ms 的简化软件循环：25×250 次 DEC/MOV/JNZ；非精确延时）。
    /// 手册 §19.1.1 印刷 p.678：打开 ADC 电源后需等待约 1ms 再让 ADC 工作。
    fn adc_power_wait(&mut self) -> Result<(), CgError> {
        let outer = self.temp_place(Type::U8)?;
        let inner = self.temp_place(Type::U8)?;
        let (outer_addr, inner_addr) = (outer.addr as u8, inner.addr as u8);
        let outer_loop = self.new_label("adc_pw_outer");
        let inner_loop = self.new_label("adc_pw_inner");
        self.asm.mov_direct_imm(outer_addr, 25);
        self.asm.label(&outer_loop)?;
        self.asm.mov_direct_imm(inner_addr, 250);
        self.asm.label(&inner_loop)?;
        self.asm.dec_direct(inner_addr);
        self.asm.mov_a_direct(inner_addr);
        self.asm.jnz(&inner_loop);
        self.asm.dec_direct(outer_addr);
        self.asm.mov_a_direct(outer_addr);
        self.asm.jnz(&outer_loop);
        self.release_place(Type::U8);
        self.release_place(Type::U8);
        Ok(())
    }

    /// 把 12 位右对齐结果（`ADC_RES`=D11:D8、`ADC_RESL`=D7:D0）组装进 `dst`（DATA 里的 u16）。
    fn adc_read_result_into(&mut self, dst: Place) {
        let (lo, hi) = (dst.addr as u8, dst.addr as u8 + 1);
        self.asm.mov_a_direct(0xBD); // ADC_RES
        self.asm.anl_a_imm(0x0F);
        self.asm.mov_direct_a(hi);
        self.asm.mov_a_direct(0xBE); // ADC_RESL
        self.asm.mov_direct_a(lo);
    }

    /// **ADC 连续采样初始化**（task-170）：ADCCFG → 开电源+选通道 → ~1ms 稳定等待 →
    /// 启动**第一次**转换（之后每次 `read()` 负责续转）。页号/语义见
    /// [`crate::ir::Stmt::AdcInitContinuous`]（无硬件连续位，软件续转）。
    fn emit_adc_continuous_init(
        &mut self,
        pin: (u8, u8),
        channel: u8,
        adccfg: u8,
    ) -> Result<(), CgError> {
        // 1) 选中通道的 I/O 设高阻输入（§19.1.1 p.678 要求）。
        self.emit_port_mode(pin.0, pin.1, IoMode::HighZ)?;
        // 2) ADCCFG：RESFMT=1 右对齐 + SPEED（p.679-680）。
        self.asm.mov_direct_imm(0xDE, adccfg);
        // 3) 开电源 + 选通道（ADC_POWER=1、ADC_CHS）。
        self.asm.mov_direct_imm(0xBC, 0x80 | (channel & 0x0F));
        // 4) 上电稳定等待（约 1ms，p.678）。
        self.adc_power_wait()?;
        // 5) 启动第一次转换（ADC_START=1；完成后硬件自动清）。
        self.asm.mov_direct_imm(0xBC, 0xC0 | (channel & 0x0F));
        Ok(())
    }

    /// **UART1 接收中断初始化**（task-199）：head/tail 清零，`IE` 置 `ES|EA`（`ORL IE,#90H`）。
    /// 页号：`IE=A8H` 的 ES=B4/EA=B7（§12.4.1 印刷 p.377）、UART1 向量 0023H（§12.3 p.372）。
    fn emit_uart_ring_init(
        &mut self,
        uart: u8,
        ring: &str,
        head: &str,
        tail: &str,
    ) -> Result<(), CgError> {
        let (ring_space, _) = {
            let a = self.alloc(ring)?;
            (a.space, a.addr)
        };
        if ring_space != Space::Xdata {
            return Err(CgError::internal("UART 接收环形缓冲必须在 XDATA"));
        }
        let h = self.place(head)?;
        let tl = self.place(tail)?;
        if h.space != Space::Data || tl.space != Space::Data {
            return Err(CgError::internal("UART 环形缓冲 head/tail 必须在 DATA"));
        }
        self.asm.mov_direct_imm(h.addr as u8, 0);
        self.asm.mov_direct_imm(tl.addr as u8, 0);
        // UART1：`IE.ES(B4)|EA(B7)=0x90`（§12.4.1 p.377）。
        // UART2~4：`IE2` 的 ES2/ES3/ES4（0x01/0x08/0x10，§12.4.1 p.377 + 官方例
        // §16.8.4/16.8.5/16.8.7 的 `IE2=0x01/0x08/0x10`）+ `IE.EA(B7)=0x80`。
        match uart {
            1 => self.asm.orl_direct_imm(regs::IE, 0x90),
            u => {
                let Some(bit) = uart_ie2_bit(u) else {
                    return Err(CgError::internal(format!("UART{u} 没有 IE2 接收中断位")));
                };
                self.asm.orl_direct_imm(regs::IE2, bit);
                self.asm.orl_direct_imm(regs::IE, 0x80);
            }
        }
        Ok(())
    }

    /// **UART1 接收中断 ISR 体**（task-199，入口现场保存由 ISR 包装负责）：
    /// `MOV A,SBUF` → `ring[head] = A` → `head=(head+1)&0x1F` → `ANL SCON,#0FEH` 清 RI。
    /// `SBUF=99H`、`SCON=98H`（§16.2 p.550；RI 软件清 §16.3.3 p.554）；官方 ISR 例 §16.8.3
    /// p.576-577。真板未验证 ✗。
    /// **接收中断模式下的 `read()`**（task-199/206）：`head==tail` ⇒ flag=0（Empty）；否则取
    /// `ring[tail]`、`tail=(tail+1)&0x1F`、flag=1。非阻塞，语言语义同原 `UartRead`。
    fn emit_uart_ring_read(
        &mut self,
        ring: &str,
        head: &str,
        tail: &str,
        flag: &str,
        data: &str,
    ) -> Result<(), CgError> {
        let (ring_addr, ring_space) = {
            let a = self.alloc(ring)?;
            (a.addr, a.space)
        };
        if ring_space != Space::Xdata {
            return Err(CgError::internal("UART 接收环形缓冲必须在 XDATA"));
        }
        let h = self.place(head)?;
        let tl = self.place(tail)?;
        let f = self.place(flag)?;
        let d = self.place(data)?;
        if h.space != Space::Data
            || tl.space != Space::Data
            || f.space != Space::Data
            || d.space != Space::Data
        {
            return Err(CgError::internal(
                "UART 环形缓冲 head/tail/flag/data 必须在 DATA",
            ));
        }
        let not_empty = self.new_label("uart_ring_not_empty");
        let done = self.new_label("uart_ring_done");
        self.asm.mov_a_direct(h.addr as u8);
        self.asm.cjne_a_direct(tl.addr as u8, &not_empty);
        self.asm.mov_direct_imm(f.addr as u8, 0);
        self.asm.sjmp(&done);
        self.asm.label(&not_empty)?;
        self.dptr_base_plus_direct(ring_addr, tl.addr as u8);
        self.asm.movx_a_dptr();
        self.asm.mov_direct_a(d.addr as u8);
        self.asm.inc_direct(tl.addr as u8);
        self.asm.mov_a_direct(tl.addr as u8);
        self.asm.anl_a_imm(0x1F);
        self.asm.mov_direct_a(tl.addr as u8);
        self.asm.mov_direct_imm(f.addr as u8, 1);
        self.asm.label(&done)?;
        Ok(())
    }

    /// 使能某实例的接收/发送中断位：UART1 `IE.ES|EA=0x90`；UART2~4 `IE2` 的 ES2/ES3/ES4
    ///（0x01/0x08/0x10，§12.4.1 p.377 + 官方例）+ `IE.EA`（0x80）。
    fn emit_uart_irq_enable(&mut self, uart: u8) -> Result<(), CgError> {
        match uart {
            1 => self.asm.orl_direct_imm(regs::IE, 0x90),
            u => {
                let Some(bit) = uart_ie2_bit(u) else {
                    return Err(CgError::internal(format!("UART{u} 没有 IE2 中断位")));
                };
                self.asm.orl_direct_imm(regs::IE2, bit);
                self.asm.orl_direct_imm(regs::IE, 0x80);
            }
        }
        Ok(())
    }

    /// `DPTR = base + direct[idx]`（16 位加法，carry 进 DPH）。
    fn dptr_base_plus_direct(&mut self, base: u16, idx: u8) {
        self.asm.mov_dptr(base);
        self.asm.mov_a_direct(idx);
        self.asm.add_a_direct(regs::DPL);
        self.asm.mov_direct_a(regs::DPL);
        self.asm.mov_a_direct(regs::DPH);
        self.asm.addc_a_imm(0);
        self.asm.mov_direct_a(regs::DPH);
    }

    /// 实例的 `(SxBUF, SxCON)`（§16.2 p.550）。
    fn uart_buf_con(uart: u8) -> Result<(u8, u8), CgError> {
        Ok(match uart {
            1 => (regs::SBUF, regs::SCON),
            2 => (regs::S2BUF, regs::S2CON),
            3 => (regs::S3BUF, regs::S3CON),
            4 => (regs::S4BUF, regs::S4CON),
            other => return Err(CgError::internal(format!("UART{other} 没有收发寄存器"))),
        })
    }

    /// **UART 静态中断优先级**（task-217）：写 2 位 `IPxH:IPx`（0..=3）。
    /// 地址/位：`IP=B8H`(PS=B4)/`IPH=B7H`(PSH=B4)；`IP2=B5H`(PS2=B0)/`IP2H=B6H`(PS2H=B0)；
    /// `IP3=DFH`(PS3=B0,PS4=B1)/`IP3H=EEH`(PS3H=B0,PS4H=B1)—— §12.4 表 印刷 p.375。
    /// **只写自己那两位，其它源位用 ORL/ANL 保持**（不同源不互踩）；不建模嵌套时序。
    fn emit_uart_irq_priority(&mut self, uart: u8, prio: u8) -> Result<(), CgError> {
        let (low_reg, high_reg, bit) = match uart {
            1 => (regs::IP, regs::IPH, 4u8),
            2 => (regs::IP2, regs::IP2H, 0),
            3 => (regs::IP3, regs::IP3H, 0),
            4 => (regs::IP3, regs::IP3H, 1),
            other => return Err(CgError::internal(format!("UART{other} 没有优先级位"))),
        };
        let mask = 1u8 << bit;
        let prio = prio & 0x03;
        for (reg, hi) in [(low_reg, prio & 1 != 0), (high_reg, prio & 2 != 0)] {
            if hi {
                self.asm.orl_direct_imm(reg, mask);
            } else {
                self.asm.anl_direct_imm(reg, !mask);
            }
        }
        Ok(())
    }

    /// **`every` 任务的静态中断优先级**（task-219a）：`IP.B1 = PT0`、`IPH.B1 = PT0H`
    /// 写 2 位优先级 0..=3（0 最低/3 最高）。寄存器/位：`IP=B8H`（PT0=B1）、`IPH=B7H`
    /// （PT0H=B1）—— §12.4 表 印刷 **p.375**。只改这两位（其余位保持），与 UART 的
    /// PS/PSH/PS2/PS3/PS4 互不干扰。**不建模嵌套抢占/排队时序**；真板未验证 ✗。
    fn emit_timer0_irq_priority(&mut self, prio: u8) -> Result<(), CgError> {
        let prio = prio & 0x03;
        let mask = 0x02u8; // PT0/PT0H = B1（p.375）
        for (reg, hi) in [(regs::IP, prio & 1 != 0), (regs::IPH, prio & 2 != 0)] {
            if hi {
                self.asm.orl_direct_imm(reg, mask);
            } else {
                self.asm.anl_direct_imm(reg, !mask);
            }
        }
        self.notes.push(format!(
            "Timer0 中断优先级 = {prio}（IP.1=PT0 / IPH.1=PT0H，§12.4 印刷 p.375；             只配置静态位，不建模嵌套抢占 ✗）"
        ));
        Ok(())
    }

    /// **UART 发送中断初始化**（task-209）：队列 head/tail=0、`idle=1`、使能位。
    fn emit_uart_tx_init(
        &mut self,
        uart: u8,
        queue: &str,
        head: &str,
        tail: &str,
        idle: &str,
    ) -> Result<(), CgError> {
        let qspace = { self.alloc(queue)?.space };
        if qspace != Space::Xdata {
            return Err(CgError::internal("UART 发送队列必须在 XDATA"));
        }
        for (name, v) in [(head, 0u8), (tail, 0), (idle, 1)] {
            let p = self.place(name)?;
            if p.space != Space::Data {
                return Err(CgError::internal("UART 发送队列指针/空闲标志必须在 DATA"));
            }
            self.asm.mov_direct_imm(p.addr as u8, v);
        }
        self.emit_uart_irq_enable(uart)?;
        Ok(())
    }

    /// **tx_interrupt 模式的写**（task-209）：非阻塞入队 + 空闲时启动首字节；
    /// 队列满（next head == tail）**丢弃该字节、无丢失计数 ✗**。
    // 参数多：队列/头/尾/空闲/计数槽 5 个名字 + 串口号 + 字节串；拆结构体反而更绕。
    /// **把 ACC 里的一个字节入发送队列**（发送中断模式；task-241）：与 `emit_uart_tx_write`
    /// 的入队序列同义 —— `(head+1)&0x1F == tail` ⇒ 满、丢新字节（`tx_dropped()` 被用到时
    /// lazy 计数）；否则 `queue[head] = A`、`head = (head+1)&0x1F`；`idle=1` ⇒ 立即把
    /// `queue[tail]` 写 `SxBUF` 启动发送（tail 前进、idle=0）。
    ///
    /// 字节先存 **R7**（`MOV R7,A`），因为后面算 `next=head+1` 要用 ACC；主代码里十进制打印
    /// 不调用其它函数 ⇒ R7 不跨调用存活；若这段出现在 ISR 里，`isr_clobber` 把
    /// `ConsoleWriteDec { tx: Some }` 记为 `temps: true`（R6/R7 一起保存）。
    fn emit_tx_enqueue_from_a(&mut self, q: &crate::ir::UartTxQueueSrc) -> Result<(), CgError> {
        let (buf, _) = Self::uart_buf_con(q.uart)?;
        let qaddr = {
            let a = self.alloc(&q.queue)?;
            if a.space != Space::Xdata {
                return Err(CgError::internal("UART 发送队列必须在 XDATA"));
            }
            a.addr
        };
        let h = self.place(&q.head)?.addr as u8;
        let tl = self.place(&q.tail)?.addr as u8;
        let id = self.place(&q.idle)?.addr as u8;
        let skip = self.new_label("txdec_skip");
        let has_space = self.new_label("txdec_space");
        // 字节暂存到 R7（A 要拿去算 next）。
        self.asm.mov_r_a(7);
        // next = (head+1) & 0x1F；next == tail ⇒ 满 ⇒ 丢新字节。
        self.asm.mov_a_direct(h);
        self.asm.add_a_imm(1);
        self.asm.anl_a_imm(0x1F);
        self.asm.cjne_a_direct(tl, &has_space);
        if let Some(counter) = &q.drop {
            let c = self.place(counter)?.addr as u8;
            let done = self.new_label("txdec_drop_done");
            self.asm.inc_direct(c);
            self.asm.mov_a_direct(c);
            self.asm.jnz(&done);
            self.asm.inc_direct(c + 1);
            self.asm.label(&done)?;
        }
        self.asm.sjmp(&skip);
        self.asm.label(&has_space)?;
        // queue[head] = R7
        self.dptr_base_plus_direct(qaddr, h);
        self.asm.mov_a_r(7);
        self.asm.movx_dptr_a();
        // head = (head+1) & 0x1F
        self.asm.mov_a_direct(h);
        self.asm.add_a_imm(1);
        self.asm.anl_a_imm(0x1F);
        self.asm.mov_direct_a(h);
        // 空闲？idle=1 ⇒ 立即启动首字节。
        self.asm.mov_a_direct(id);
        self.asm.jz(&skip);
        self.dptr_base_plus_direct(qaddr, tl);
        self.asm.movx_a_dptr();
        self.asm.mov_direct_a(buf);
        self.asm.inc_direct(tl);
        self.asm.mov_a_direct(tl);
        self.asm.anl_a_imm(0x1F);
        self.asm.mov_direct_a(tl);
        self.asm.mov_direct_imm(id, 0);
        self.asm.label(&skip)?;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_uart_tx_write(
        &mut self,
        uart: u8,
        bytes: &[u8],
        queue: &str,
        head: &str,
        tail: &str,
        idle: &str,
        drop: Option<&str>,
    ) -> Result<(), CgError> {
        let (buf, _) = Self::uart_buf_con(uart)?;
        let qaddr = {
            let a = self.alloc(queue)?;
            if a.space != Space::Xdata {
                return Err(CgError::internal("UART 发送队列必须在 XDATA"));
            }
            a.addr
        };
        let h = self.place(head)?.addr as u8;
        let tl = self.place(tail)?.addr as u8;
        let id = self.place(idle)?.addr as u8;
        for &b in bytes {
            let skip = self.new_label("tx_skip");
            let has_space = self.new_label("tx_space");
            // next = (head+1) & 0x1F；next == tail ⇒ 满 ⇒ 丢弃新字节（无计数）。
            self.asm.mov_a_direct(h);
            self.asm.add_a_imm(1);
            self.asm.anl_a_imm(0x1F);
            self.asm.cjne_a_direct(tl, &has_space);
            // 队列满 ⇒ 丢弃新字节；若 `tx_dropped()` 被用到（lazy 插桩）则计数饱和 +1。
            if let Some(counter) = drop {
                // u16 计数 +1（低字节回绕进位；**不饱和**：65535 后回绕 —— 与行缓冲
                // `$rxdrop` 的"饱和"口径不同，如实点名 ✗）。
                let c = self.place(counter)?.addr as u8;
                let done = self.new_label("txdrop_done");
                self.asm.inc_direct(c);
                self.asm.mov_a_direct(c);
                self.asm.jnz(&done);
                self.asm.inc_direct(c + 1);
                self.asm.label(&done)?;
            }
            self.asm.sjmp(&skip);
            self.asm.label(&has_space)?;
            // queue[head] = byte
            self.dptr_base_plus_direct(qaddr, h);
            self.asm.mov_a_imm(b);
            self.asm.movx_dptr_a();
            // head = next
            self.asm.mov_a_direct(h);
            self.asm.add_a_imm(1);
            self.asm.anl_a_imm(0x1F);
            self.asm.mov_direct_a(h);
            // 空闲？（idle=1 ⇒ 立即启动首字节）
            self.asm.mov_a_direct(id);
            self.asm.jz(&skip);
            self.dptr_base_plus_direct(qaddr, tl);
            self.asm.movx_a_dptr();
            self.asm.mov_direct_a(buf);
            self.asm.inc_direct(tl);
            self.asm.mov_a_direct(tl);
            self.asm.anl_a_imm(0x1F);
            self.asm.mov_direct_a(tl);
            self.asm.mov_direct_imm(id, 0);
            self.asm.label(&skip)?;
        }
        Ok(())
    }

    /// **UART 共用向量 ISR 体**（task-209）：**先 TI 后 RI**。`tx` 存在 ⇒ 清 TI、从发送队列取
    /// 下一字节写 `SxBUF`、空则置空闲；`rx` 存在 ⇒ 清 RI、读 `SxBUF` 进接收环。
    fn emit_uart_isr(
        &mut self,
        uart: u8,
        rx: Option<(&str, &str)>,
        tx: Option<(&str, &str, &str, &str)>,
        rx_drop: Option<(&str, &str)>,
    ) -> Result<(), CgError> {
        let (buf, con) = Self::uart_buf_con(uart)?;
        let rx_is_only = tx.is_none();
        let done = self.new_label("uart_isr_done");
        if let Some((queue, head, tail, idle)) = tx {
            let qaddr = {
                let a = self.alloc(queue)?;
                if a.space != Space::Xdata {
                    return Err(CgError::internal("UART 发送队列必须在 XDATA"));
                }
                a.addr
            };
            let h = self.place(head)?.addr as u8;
            let tl = self.place(tail)?.addr as u8;
            let id = self.place(idle)?.addr as u8;
            let tx_done = self.new_label("tx_done");
            let nonempty = self.new_label("tx_nonempty");
            self.asm.mov_a_direct(con);
            self.asm.jnb(crate::regs::ACC_BIT1, &tx_done);
            self.asm.anl_direct_imm(con, 0xFD); // 软件清 TI（SxCON.B1）
            self.asm.mov_a_direct(h);
            self.asm.cjne_a_direct(tl, &nonempty);
            self.asm.mov_direct_imm(id, 1); // 队列空 ⇒ 空闲
            self.asm.sjmp(&tx_done);
            self.asm.label(&nonempty)?;
            self.dptr_base_plus_direct(qaddr, tl);
            self.asm.movx_a_dptr();
            self.asm.mov_direct_a(buf); // 下一字节写 SxBUF
            self.asm.inc_direct(tl);
            self.asm.mov_a_direct(tl);
            self.asm.anl_a_imm(0x1F);
            self.asm.mov_direct_a(tl);
            self.asm.label(&tx_done)?;
        }
        if let Some((ring, rhead)) = rx {
            let raddr = {
                let a = self.alloc(ring)?;
                if a.space != Space::Xdata {
                    return Err(CgError::internal("UART 接收环形缓冲必须在 XDATA"));
                }
                a.addr
            };
            let rh = self.place(rhead)?.addr as u8;
            // **纯接收中断也要做中断源判定**（task-284/287，2026-11-16）：8051 的串口中断请求是
            // `RI || TI`（§16.3.1 p.551，两者都不被硬件清）。rx-only 的 ISR 原来入口即默认
            // "是 RI"，于是主循环 `MOV SBUF,A` 触发的 TI 也会进这个 ISR、读走 SBUF 并往 RX 环
            // 塞垃圾——zhul-simulation 的 zs-mcs51 联调抓到的固件缺陷（见 zhul-simulation
            // `PROGRESS §209/§211`）。修法：先看 RI；RI=0 ⇒ 是 TI 误触发，清 TI 后直接返回。
            if rx_is_only {
                let rx_ok = self.new_label("uart_rx_is_ri");
                self.asm.mov_a_direct(con);
                self.asm.jb(crate::regs::ACC_BIT0, &rx_ok); // RI=1 ⇒ 真的是接收中断
                self.asm.anl_direct_imm(con, 0xFD); // TI 误触发：清掉，避免中断风暴
                self.asm.sjmp(&done);
                self.asm.label(&rx_ok)?;
                if let Some((tail, counter)) = rx_drop {
                    let tl = self.place(tail)?.addr as u8;
                    let c = self.place(counter)?.addr as u8;
                    let not_full = self.new_label("uart_rx_notfull");
                    let counted = self.new_label("uart_rx_counted");
                    // next = (head+1)&0x1F；next == tail ⇒ 环满（本次会覆盖最旧字节）⇒ 计数 +1。
                    self.asm.mov_a_direct(rh);
                    self.asm.add_a_imm(1);
                    self.asm.anl_a_imm(0x1F);
                    self.asm.cjne_a_direct(tl, &not_full);
                    self.asm.inc_direct(c);
                    self.asm.mov_a_direct(c);
                    self.asm.jnz(&counted);
                    self.asm.inc_direct(c + 1);
                    self.asm.label(&counted)?;
                    self.asm.label(&not_full)?;
                }
                self.asm.mov_a_direct(buf);
                self.asm.mov_r_a(7);
                self.dptr_base_plus_direct(raddr, rh);
                self.asm.mov_a_r(7);
                self.asm.movx_dptr_a();
                self.asm.inc_direct(rh);
                self.asm.mov_a_direct(rh);
                self.asm.anl_a_imm(0x1F);
                self.asm.mov_direct_a(rh);
                self.asm.anl_direct_imm(con, 0xFE); // 软件清 RI（SxCON.B0）
                self.asm.label(&done)?;
                return Ok(());
            }
            self.asm.mov_a_direct(con);
            self.asm.jnb(crate::regs::ACC_BIT0, &done);
            self.asm.anl_direct_imm(con, 0xFE); // 软件清 RI（SxCON.B0）
            if let Some((tail, counter)) = rx_drop {
                let tl = self.place(tail)?.addr as u8;
                let c = self.place(counter)?.addr as u8;
                let not_full = self.new_label("uart_rx_notfull");
                let counted = self.new_label("uart_rx_counted");
                self.asm.mov_a_direct(rh);
                self.asm.add_a_imm(1);
                self.asm.anl_a_imm(0x1F);
                self.asm.cjne_a_direct(tl, &not_full);
                self.asm.inc_direct(c);
                self.asm.mov_a_direct(c);
                self.asm.jnz(&counted);
                self.asm.inc_direct(c + 1);
                self.asm.label(&counted)?;
                self.asm.label(&not_full)?;
            }
            self.asm.mov_a_direct(buf);
            self.asm.mov_r_a(7);
            self.dptr_base_plus_direct(raddr, rh);
            self.asm.mov_a_r(7);
            self.asm.movx_dptr_a();
            self.asm.inc_direct(rh);
            self.asm.mov_a_direct(rh);
            self.asm.anl_a_imm(0x1F);
            self.asm.mov_direct_a(rh);
        }
        self.asm.label(&done)?;
        Ok(())
    }

    /// **PWM 实时触发 ADC 初始化**（task-191）：脚高阻 → `ADCCFG` → `ADC_CONTR =
    /// ADC_POWER|ADC_EPWMT|CHS` → ~1ms 电源稳定等待；**不写 ADC_START**（TRGO 硬件置位）。
    /// 页号/语义见 [`crate::ir::Stmt::AdcInitEpwmt`]。真板未验证 ✗。
    fn emit_adc_epwmt_init(
        &mut self,
        pin: (u8, u8),
        channel: u8,
        adccfg: u8,
    ) -> Result<(), CgError> {
        self.emit_port_mode(pin.0, pin.1, IoMode::HighZ)?;
        self.asm.mov_direct_imm(0xDE, adccfg);
        // B7 POWER | B4 EPWMT | ADC_CHS（§19.1.1 p.678 的位表）。
        self.asm.mov_direct_imm(0xBC, 0x90 | (channel & 0x0F));
        self.adc_power_wait()?;
        Ok(())
    }

    /// **PWMA 的 TRGO = 更新事件**（task-191）：`PWMA_CR2 = FEC1H` 的 `MMSA[2:0]=010`（0x20），
    /// 每周期更新事件自动触发 ADC（官方范例 §22.8.18 印刷 p.877-878）。前置条件：PWMA 已初始化
    ///（`emit_pwm_init` 已置 `EAXFR=1`，见 §22.7.5 p.812）。
    fn emit_pwma_trigger_adc(&mut self, mmsa: u8) -> Result<(), CgError> {
        self.asm.mov_dptr(0xFEC1); // PWMA_CR2（§22.7.5 印刷 p.812）
        self.asm.mov_a_imm(mmsa); // MMSA[2:0] 编码（001/010/011/100…，见 ir::Stmt::PwmaTriggerAdc）
        self.asm.movx_dptr_a();
        Ok(())
    }

    /// **PWM 触发模式的一次 ADC 读取**（task-191）：等 `ADC_FLAG`（`MOV A,ADC_CONTR; JNB ACC.5`）
    /// → 软件清 FLAG → 读 12 位右对齐结果；**不写 ADC_START、不续转**（触发由 PWM TRGO 产生；
    /// 官方 ISR 例 §22.8.17/22.8.18 p.876-878 只清 FLAG）。真板未验证 ✗。
    fn emit_adc_epwmt_read(&mut self, dst: &str) -> Result<(), CgError> {
        let d = self.adc_target_place(dst)?;
        let wait = self.new_label("adc_epwmt_wait");
        self.asm.label(&wait)?;
        self.asm.mov_a_direct(0xBC);
        self.asm.jnb(0xE5, &wait);
        self.asm.anl_direct_imm(0xBC, 0xDF); // 清 ADC_FLAG（p.678）
        self.adc_read_result_into(d);
        Ok(())
    }

    /// **ADC 连续采样的一次 `read()`**（task-170）：等 `ADC_FLAG` → 清 FLAG → 读结果 →
    /// **重写 `ADC_START` 续转**（手册 ISR 例 印刷 p.690-691；一次只有一个转换在飞）。
    fn emit_adc_continuous_read(&mut self, _channel: u8, dst: &str) -> Result<(), CgError> {
        let d = self.adc_target_place(dst)?;
        // 1) 等 ADC_FLAG（ADC_CONTR.B5）：`MOV A,ADC_CONTR; JNB ACC.5, wait`。
        let wait = self.new_label("adc_cont_wait");
        self.asm.label(&wait)?;
        self.asm.mov_a_direct(0xBC);
        self.asm.jnb(0xE5, &wait);
        // 2) 软件清 ADC_FLAG（写 0，p.678）。
        self.asm.anl_direct_imm(0xBC, 0xDF);
        // 3) 读 12 位右对齐结果（p.679）。
        self.adc_read_result_into(d);
        // 4) 重写 ADC_START 续转（ISR 例：`ADC_CONTR |= 0x40`，p.690-691）。
        self.asm.orl_direct_imm(0xBC, 0x40);
        Ok(())
    }

    /// **ADC 完成中断模式初始化**（task-219b）：脚高阻 → `ADCCFG` → 开电源+选通道 → 稳定等待
    /// → 启动第一次转换 → `IE |= A0H`（B5 EADC、B7 EA）。出处：§12.3 印刷 p.372（向量
    /// 002BH/次序 5/ADC_FLAG/EADC）、§12.4.1 印刷 p.377（`IE=A8H` 位表）、§19.1.1 p.678
    /// （`ADC_CONTR` 位表）。**不建模中断时序/嵌套**（Exec8051 无派发）。真板未验证 ✗。
    fn emit_adc_irq_init(&mut self, pin: (u8, u8), channel: u8, adccfg: u8) -> Result<(), CgError> {
        self.emit_port_mode(pin.0, pin.1, IoMode::HighZ)?;
        self.asm.mov_direct_imm(0xDE, adccfg); // ADCCFG：RESFMT=1 + SPEED
        self.asm.mov_direct_imm(0xBC, 0x80 | (channel & 0x0F)); // 上电 + 选通道
        self.adc_power_wait()?;
        self.asm.mov_direct_imm(0xBC, 0xC0 | (channel & 0x0F)); // 启动第一次转换
        self.asm.orl_direct_imm(regs::IE, 0xA0); // IE |= EADC | EA（p.377）
        self.notes.push(
            "ADC 完成中断：向量 002BH（§12.3 印刷 p.372，次序 5，ADC_FLAG/EADC）\
             只配置静态使能位 + 后台 ISR 续转，不建模中断时序/嵌套 ✗"
                .to_string(),
        );
        Ok(())
    }

    /// **ADC 中断模式的一次 `read()`**（task-219b）：等隐藏就绪标志（ISR 置 1）→ 取结果 →
    /// 清就绪。语义仍是阻塞到有值（与非中断模式一致），只是"搬结果"由 ISR 做。
    fn emit_adc_read_latest(&mut self, dst: &str) -> Result<(), CgError> {
        let d = self.adc_target_place(dst)?;
        let ready = self.place("__zl_adc_ready")?.addr as u8;
        let latest = self.place("__zl_adc_latest")?.addr as u8;
        let wait = self.new_label("adc_irq_wait");
        self.asm.label(&wait)?;
        self.asm.mov_a_direct(ready);
        self.asm.jz(&wait);
        self.asm.mov_a_direct(latest);
        self.asm.mov_direct_a(d.addr as u8);
        self.asm.mov_a_direct(latest + 1);
        self.asm.mov_direct_a(d.addr as u8 + 1);
        self.asm.mov_direct_imm(ready, 0);
        Ok(())
    }

    /// **`Adc(irq = true)` + `read_mv()` 的校准（task-260）**：上电后先做一次**轮询**的
    /// BGV（通道 15）转换，原始码存进隐藏槽 `__zl_adc_bgv`。`read_mv()` 之后用这份校准值
    /// 换算（**假定 VCC 运行期不变**；校准只做一次 ⇒ 不增加 ISR 负担）。真板未验证 ✗。
    fn emit_adc_mv_calib(&mut self, adccfg: u8) -> Result<(), CgError> {
        let bgv = self.place("__zl_adc_bgv")?;
        self.emit_adc_convert(15, adccfg, bgv)
    }

    /// **中断模式 `read_mv()`（task-260）**：raw = ISR 存的 `__zl_adc_latest`、
    /// BGV = 初始化校准的 `__zl_adc_bgv`；公式与 [`Self::emit_adc_read_mv`] 一致
    ///（`mV = raw × 1190 / bgv`；BGV=0 或商 > 65535 ⇒ 停机 trap，不夹取）。
    fn emit_adc_read_mv_irq(&mut self, dst: &str) -> Result<(), CgError> {
        self.emit_adc_read_mv_from_raw("__zl_adc_latest", dst)
    }

    /// **从已读到的 raw 换算 mV**（task-260/261 共用）：raw 由调用方给（ISR 槽或续转临时槽），
    /// BGV 取初始化校准槽 `__zl_adc_bgv`；`mV = raw × 1190 / bgv`（BGV=0 或商 >65535 ⇒ 停机）。
    fn emit_adc_read_mv_from_raw(&mut self, raw_name: &str, dst: &str) -> Result<(), CgError> {
        let d = self.adc_target_place(dst)?;
        let raw = self.place(raw_name)?;
        let bgv = self.place("__zl_adc_bgv")?;
        // ③ 常量 1190；④ prod = raw × 1190（u16→u32）。
        let c16 = self.temp_place(Type::U16)?;
        self.store_imm(c16, 1190);
        let prod = self.temp_place(Type::U32)?;
        self.mul_u16_to_u32(raw, c16, prod);
        // ⑤ 长除：v = BGV（只读）、r = 余数（复用 c16 槽）。
        let v = Place {
            space: Space::Data,
            addr: bgv.addr,
            ty: Type::U16,
        };
        let r = Place {
            space: Space::Data,
            addr: c16.addr,
            ty: Type::U16,
        };
        let bgv_nonzero = self.new_label("adc_mv_irq_bgv_ok");
        for i in 0..2u16 {
            self.load_a(v, i);
            self.asm.jnz(&bgv_nonzero);
        }
        self.asm.halt_loop();
        self.asm.label(&bgv_nonzero)?;
        self.divmod_u32_by_u16(prod, v, r)?;
        // ⑥ 商 > 65535（高 2 字节非 0）⇒ 停机；⑦ 低 16 位写进 dst。
        let ok = self.new_label("adc_mv_irq_ok");
        let bad = self.new_label("adc_mv_irq_bad");
        for off in 2..4u16 {
            self.load_a(prod, off);
            self.asm.jnz(&bad);
        }
        self.asm.sjmp(&ok);
        self.asm.label(&bad)?;
        self.asm.halt_loop();
        self.asm.label(&ok)?;
        for i in 0..2u16 {
            self.load_a(prod, i);
            self.store_a(d, i);
        }
        self.release_place(Type::U32); // prod
        self.release_place(Type::U16); // c16
        Ok(())
    }

    /// **ADC 完成中断的静态优先级**（task-219b 续）：`IP.B5 = PADC`、`IPH.B5 = PADCH`
    /// （§12.4 表 印刷 p.375），2 位编码 0..=3。只改这两位（其余位保持），与 UART 的
    /// PS/PSH/PS2..4 以及 Timer0 的 PT0/PT0H **不互踩**。**不建模嵌套抢占/排队时序**；
    /// 真板未验证 ✗。
    fn emit_adc_irq_priority(&mut self, prio: u8) -> Result<(), CgError> {
        let prio = prio & 0x03;
        let mask = 0x20u8; // PADC/PADCH = B5（p.375）
        for (reg, hi) in [(regs::IP, prio & 1 != 0), (regs::IPH, prio & 2 != 0)] {
            if hi {
                self.asm.orl_direct_imm(reg, mask);
            } else {
                self.asm.anl_direct_imm(reg, !mask);
            }
        }
        self.notes.push(format!(
            "ADC 中断优先级 = {prio}（IP.5=PADC / IPH.5=PADCH，§12.4 印刷 p.375；\
             只配置静态位，不建模嵌套抢占 ✗）"
        ));
        Ok(())
    }

    /// **PWM 更新中断初始化**（task-219b 收尾）：`PWMA_IER` 的 **UIE（B0）**置 1 + `EA=1`。
    ///
    /// `PWMA_IER = FEC4H` 在 **XFR 空间**（§12.4 印刷 p.375）⇒ `MOVX @DPTR`，且 `EAXFR=1`
    /// （`P_SW2.B7`，§3.1.2 印刷 p.96；PWM 初始化已置位）。中断向量 **00D3H**、次序 26、
    /// 请求位 `PWMA_SR`/允许 `PWMA_IER`（§12.3 印刷 p.373）。**只配静态使能，不建模中断
    /// 时序/嵌套**（Exec8051 无中断派发）；真板未验证 ✗。
    fn emit_pwm_irq_init(&mut self) -> Result<(), CgError> {
        // **EAXFR=1**（`P_SW2`=BAH 的 B7，§3.1.2 印刷 p.96）：XFR 访问的前置条件。
        // 正常流程里 PWM 初始化已经置过，这里再置一次**幂等**（ORL，1 字节）；这样
        // 这段初始化自身就够用，不依赖"PWM 初始化一定在它之前"的隐含假设。
        self.asm.orl_direct_imm(0xBA, 0x80);
        self.asm.mov_dptr(0xFEC4); // PWMA_IER
        self.asm.mov_a_imm(0x01); // UIE（B0）
        self.asm.movx_dptr_a();
        self.asm.setb(regs::EA_BIT); // EA（IE.B7，§12.4.1 印刷 p.377）
        self.notes.push(
            "PWM 更新中断：PWMA_IER.UIE=1（FEC4H，§12.4 印刷 p.375）+ EA；向量 00D3H\
             （§12.3 印刷 p.373）；只配静态使能，不建模中断时序/嵌套 ✗"
                .to_string(),
        );
        Ok(())
    }

    /// **PWMA 比较中断初始化**（task-257）：`PWMA_IER` 的 **CCxIE（Bx，x=通道号）**置 1 + `EA=1`。
    /// `PWMA_IER = FEC4H` 在 XFR 空间 ⇒ `MOVX @DPTR` 且 `EAXFR=1`（`P_SW2.B7`，§3.1.2 印刷 p.96；这里幂等再置一次）。
    /// 中断向量 **00D3H** 与更新中断**共用**（§12.3 印刷 p.373 的 PWMA 行）；ISR 见 [`PWM_CC_ISR_FN`]。
    /// 只配静态使能，不建模时序/嵌套（Exec8051 无中断派发）；真板未验证 ✗。
    fn emit_pwm_cc_irq_init(&mut self, channel: u8) -> Result<(), CgError> {
        if !(1..=4).contains(&channel) {
            return Err(CgError::internal(format!(
                "PWMA 比较中断的通道号 {channel} 不存在（只做 1..=4）"
            )));
        }
        let mask = 1u8 << channel;
        self.asm.orl_direct_imm(0xBA, 0x80); // EAXFR=1（幂等）
        self.asm.mov_dptr(0xFEC4); // PWMA_IER
        self.asm.mov_a_imm(mask); // CCxIE
        self.asm.movx_dptr_a();
        self.asm.setb(regs::EA_BIT);
        self.notes.push(format!(
            "PWM 比较中断（通道 {channel}）：PWMA_IER 的 CC{channel}IE（FEC4H 的 B{channel}）=1 + EA；\
             向量 00D3H（与更新中断共用）；ISR 清 CC{channel}IF（PWMA_SR1=FEC5H 写 0 清）并把\
             `__zl_pwm_irqs` +1（`irq_count()` 读同一个计数）；只配静态使能，不建模时序/嵌套 ✗"
        ));
        Ok(())
    }

    /// **PWM 更新中断的静态优先级**（task-219b 收尾续）：`IP2.B2 = PPWMA`、`IP2H.B2 = PPWMAH`
    /// （`IP2=B5H`/`IP2H=B6H`，§12.4.3 印刷 **p.386**），2 位编码 0..=3。只改 B2，与 UART2 的
    /// PS2（B0）、SPI 的 PSPI（B1）、PWMB 的 PPWMB（B3）不互踩。不建模嵌套抢占；真板 ✗。
    fn emit_pwm_irq_priority(&mut self, prio: u8) -> Result<(), CgError> {
        let prio = prio & 0x03;
        let mask = 0x04u8; // PPWMA/PPWMAH = B2（§12.4.3 印刷 p.386）
        for (reg, hi) in [(regs::IP2, prio & 1 != 0), (regs::IP2H, prio & 2 != 0)] {
            if hi {
                self.asm.orl_direct_imm(reg, mask);
            } else {
                self.asm.anl_direct_imm(reg, !mask);
            }
        }
        self.notes.push(format!(
            "PWM 中断优先级 = {prio}（IP2.2=PPWMA / IP2H.2=PPWMAH，§12.4.3 印刷 p.386；\
             只配置静态位，不建模嵌套抢占 ✗）"
        ));
        Ok(())
    }

    /// **中断计数只读 peek 的公共实现**（task-219b 收尾 / task-237）：把 DATA 里的 32 位计数槽
    /// `slot` 原样搬进 `dst`（u32，DATA），**不清零、不关 EA**。
    ///
    /// **读 4 字节不是原子快照**：ISR 在字节之间插入时可能读到撕裂值（**不会丢计数**）；
    /// 要强一致用「取走」变体（[`Self::emit_irq_count_reset`] 关 EA 包住）。真板未验证 ✗。
    fn emit_irq_count_peek(&mut self, slot: &str, what: &str, dst: &str) -> Result<(), CgError> {
        let d = self.place(dst)?;
        if d.space != Space::Data || self.types.get(dst) != Some(&Type::U32) {
            return Err(CgError::internal(format!(
                "{what}的计数目标必须是 DATA 里的 u32"
            )));
        }
        let src = self.place(slot)?;
        if src.space != Space::Data || self.types.get(slot) != Some(&Type::U32) {
            return Err(CgError::internal(format!(
                "{what}的计数槽必须在 DATA 里的 u32"
            )));
        }
        for k in 0..4u8 {
            self.asm.mov_a_direct(src.addr as u8 + k);
            self.asm.mov_direct_a(d.addr as u8 + k);
        }
        Ok(())
    }

    /// **PWM 更新中断累计次数读取**（task-219b 收尾）：把隐藏 32 位计数 `__zl_pwm_irqs`
    /// 搬进 `dst`（u32，DATA）。计数由 ISR 维护、不清零。真板未验证 ✗。
    fn emit_pwm_irq_count(&mut self, dst: &str) -> Result<(), CgError> {
        self.emit_irq_count_peek("__zl_pwm_irqs", "PWM 更新中断", dst)
    }

    /// **ADC 完成中断计数：只读 peek**（task-237）：读 lazy 槽 `__zl_adc_irqs` 4 字节，不清零。
    fn emit_adc_irq_count(&mut self, dst: &str) -> Result<(), CgError> {
        self.emit_irq_count_peek("__zl_adc_irqs", "ADC 完成中断", dst)
    }

    /// **中断计数「取走」的公共实现**（task-235）：把 DATA 里的 32 位计数槽 `slot` 搬进
    /// `dst`（u32，DATA），随后清零。
    ///
    /// **读+清不是原子的**：ISR 可能在「读 4 字节」与「清 4 字节」之间插入并把计数 +1，
    /// 那一次就会丢 ⇒ 用 `CLR EA`（`C2 AF`）把整段包住、末尾 `SETB EA`（`D2 AF`）恢复
    ///（`irq = true` 时 ISR 初始化必然已 `SETB EA` ⇒ 恢复成 SETB 是对的）。
    ///
    /// **清零编码**：`CLR A`（`E4`）+ 4× `MOV direct,A`（`F5 lo`）= 9 B —— 8051 **没有**
    /// AVR 的 `LDI`/`STS`；计数槽在 DATA（不是 XFR）⇒ **不用 MOVX**。真板未验证 ✗
    ///（Exec8051 无中断派发 ⇒ 上面这条 EA 竞态只按实现保守处理，不写成已验证）。
    fn emit_irq_count_reset(&mut self, slot: &str, what: &str, dst: &str) -> Result<(), CgError> {
        let d = self.place(dst)?;
        if d.space != Space::Data || self.types.get(dst) != Some(&Type::U32) {
            return Err(CgError::internal(format!(
                "{what}的计数目标必须是 DATA 里的 u32"
            )));
        }
        let src = self.place(slot)?;
        if src.space != Space::Data || self.types.get(slot) != Some(&Type::U32) {
            return Err(CgError::internal(format!(
                "{what}的计数槽必须在 DATA 里的 u32"
            )));
        }
        let base = src.addr as u8;
        self.asm.clr(regs::EA_BIT); // CLR EA（C2 AF）
        for k in 0..4u8 {
            self.asm.mov_a_direct(base + k);
            self.asm.mov_direct_a(d.addr as u8 + k);
        }
        self.asm.clr_a();
        for k in 0..4u8 {
            self.asm.mov_direct_a(base + k);
        }
        self.asm.setb(regs::EA_BIT); // SETB EA（D2 AF）
        Ok(())
    }

    /// **PWM 更新中断计数「取走」**（task-235）：槽 `__zl_pwm_irqs`（IrqInit 时必已分配）。
    fn emit_pwm_irq_count_reset(&mut self, dst: &str) -> Result<(), CgError> {
        self.emit_irq_count_reset("__zl_pwm_irqs", "PWM 更新中断", dst)
    }

    /// **ADC 完成中断计数「取走」**（task-235）：槽 `__zl_adc_irqs`（lazy：只有用过本方法才分配）。
    fn emit_adc_irq_count_reset(&mut self, dst: &str) -> Result<(), CgError> {
        self.emit_irq_count_reset("__zl_adc_irqs", "ADC 完成中断", dst)
    }

    /// **一次 ADC 转换**（task-117/task-141）：ADCCFG → 上电给通道 → 约 1ms 等待 →
    /// START → 等/清 ADC_FLAG → 读 RES/RESL（右对齐组装 u16）写进 `dst`。
    ///
    /// `dst` 必须是 DATA 里的 u16；**不负责引脚模式**（`read()` 在调用前设选中脚高阻；
    /// `read_mv()` 的通道 15 是内部通道，没有脚）。机器码与 task-117 的 `read()` 完全相同。
    fn emit_adc_convert(&mut self, channel: u8, adccfg: u8, dst: Place) -> Result<(), CgError> {
        let (lo, hi) = (dst.addr as u8, dst.addr as u8 + 1);
        // 2) ADCCFG（RESFMT=1 右对齐 + SPEED）。
        self.asm.mov_direct_imm(0xDE, adccfg);
        // 3) 上电 + 选通道（ADC_CONTR 的 B7=ADC_POWER、B3:0=ADC_CHS）。
        self.asm.mov_direct_imm(0xBC, 0x80 | (channel & 0x0F));
        // 4) 上电稳定等待（手册 p.678 建议约 1ms；简化软件循环，非精确延时）。
        self.adc_power_wait()?;
        // 5) 启动转换（B6=ADC_START）。
        self.asm.mov_direct_imm(0xBC, 0xC0 | (channel & 0x0F));
        // 6) 等 ADC_FLAG（ADC_CONTR 的 B5）：`MOV A,ADC_CONTR; JNB ACC.5, wait`。
        let wait = self.new_label("adc_wait");
        self.asm.label(&wait)?;
        self.asm.mov_a_direct(0xBC);
        self.asm.jnb(0xE5, &wait);
        // 7) 清 ADC_FLAG（软件写 0，手册 p.678）。
        self.asm.anl_direct_imm(0xBC, 0xDF);
        // 8) 组装 12 位结果（右对齐：RES=D11:D8、RESL=D7:D0）。
        let _ = (lo, hi);
        self.adc_read_result_into(dst);
        Ok(())
    }

    /// 目标脚 → 高阻输入（手册 p.678：被选为 ADC 输入的 I/O 必须设高阻）。
    fn adc_target_place(&self, dst: &str) -> Result<Place, CgError> {
        let d = self.place(dst)?;
        if d.space != Space::Data || self.types.get(dst) != Some(&Type::U16) {
            return Err(CgError::internal("ADC 结果变量必须是 DATA 里的 u16"));
        }
        Ok(d)
    }

    /// **`Adc.read()`**（task-117）：脚高阻 → 一次转换。
    fn emit_adc_read(
        &mut self,
        pin: (u8, u8),
        channel: u8,
        adccfg: u8,
        dst: &str,
    ) -> Result<(), CgError> {
        let d = self.adc_target_place(dst)?;
        // 1) 选中通道的 I/O 设高阻输入（手册 p.678 明确要求）。
        self.emit_port_mode(pin.0, pin.1, IoMode::HighZ)?;
        self.emit_adc_convert(channel, adccfg, d)
    }

    /// **u16 × u16 → u32**（`mul_places` 要求三个位置同宽，而这里乘数是两个 u16 临时槽）：
    /// 与 [`Emit::mul_places`] 同一套 8×8 部分积累加，只做低 4 字节（16 位乘数不会超出）。
    fn mul_u16_to_u32(&mut self, left: Place, right: Place, acc: Place) {
        debug_assert_eq!(left.ty, Type::U16);
        debug_assert_eq!(right.ty, Type::U16);
        debug_assert_eq!(acc.ty, Type::U32);
        let acc0 = acc.addr as u8;
        for k in 0..4u8 {
            self.asm.mov_direct_imm(acc0 + k, 0);
        }
        let (l0, r0) = (left.addr as u8, right.addr as u8);
        for i in 0..2u8 {
            for j in 0..2u8 {
                let pos = i + j;
                self.asm.mov_a_direct(l0 + i);
                self.asm.mov_direct_a(regs::B);
                self.asm.mov_a_direct(r0 + j);
                self.asm.mul_ab();
                self.asm.add_a_direct(acc0 + pos);
                self.asm.mov_direct_a(acc0 + pos);
                if pos + 1 < 4 {
                    self.asm.mov_a_direct(acc0 + pos + 1);
                    self.asm.addc_a_direct(regs::B);
                    self.asm.mov_direct_a(acc0 + pos + 1);
                    for k in (pos + 2)..4u8 {
                        self.asm.mov_a_direct(acc0 + k);
                        self.asm.addc_a_imm(0);
                        self.asm.mov_direct_a(acc0 + k);
                    }
                }
            }
        }
    }

    /// **u32 ÷ u16（恢复余数长除）**：`d` 同时是商（就地），`v` 是 u16 除数，`r` 是 u16 余数。
    ///
    /// 为什么不用 [`Emit::divmod_places`]：那个通用版需要 3 个 u32 临时槽 + 一个 u8 计数槽，
    /// `read_mv` 的临时槽预算不够；这里的余数恒 < v（u16）⇒ 用 u16 余数 + 进位位处理
    /// 17 位中间值，**所需槽更少**（v 与 r 复用乘法的两个 u16 临时槽）。
    /// 除数=0 时由调用方先检查（本函数内会死循环，故调用方保证 v ≠ 0）。
    fn divmod_u32_by_u16(&mut self, d: Place, v: Place, r: Place) -> Result<(), CgError> {
        debug_assert_eq!(d.ty, Type::U32);
        debug_assert_eq!(v.ty, Type::U16);
        debug_assert_eq!(r.ty, Type::U16);
        let (d0, v0, r0) = (d.addr as u8, v.addr as u8, r.addr as u8);
        // r = 0；count = 0；flag = 0
        self.asm.mov_direct_imm(r0, 0);
        self.asm.mov_direct_imm(r0 + 1, 0);
        let count = self.temp_place(Type::U8)?;
        let flag = self.temp_place(Type::U8)?;
        self.asm.mov_direct_imm(count.addr as u8, 0);
        self.asm.mov_direct_imm(flag.addr as u8, 0);
        let top = self.new_label("div16_top");
        let need_sub = self.new_label("div16_sub");
        let no_sub = self.new_label("div16_nosub");
        let skip_bit = self.new_label("div16_skipbit");
        self.asm.label(&top)?;
        // 1) C = bit31(d)
        self.asm.clr_c();
        self.asm.mov_a_direct(d0 + 3);
        self.asm.rlc_a();
        // 2) r = (r << 1) | C（C_out = 余数第 17 位）
        for i in 0..2u8 {
            self.asm.mov_a_direct(r0 + i);
            self.asm.rlc_a();
            self.asm.mov_direct_a(r0 + i);
        }
        // 3) 17 位溢出 ⇒ 一定 r >= v ⇒ 减；否则比较 r < v。
        self.asm.jc(&need_sub);
        self.asm.clr_c();
        for i in 0..2u8 {
            self.asm.mov_a_direct(r0 + i);
            self.asm.subb_a_direct(v0 + i);
        }
        self.asm.jc(&no_sub); // r < v ⇒ 这一位商 0
        self.asm.label(&need_sub)?;
        self.asm.clr_c();
        for i in 0..2u8 {
            self.asm.mov_a_direct(r0 + i);
            self.asm.subb_a_direct(v0 + i);
            self.asm.mov_direct_a(r0 + i);
        }
        self.asm.mov_direct_imm(flag.addr as u8, 1);
        self.asm.label(&no_sub)?;
        // 4) 商左移一位（低位补 0），然后按 flag 置 bit0。
        self.asm.clr_c();
        for i in 0..4u8 {
            self.asm.mov_a_direct(d0 + i);
            self.asm.rlc_a();
            self.asm.mov_direct_a(d0 + i);
        }
        self.asm.mov_a_direct(flag.addr as u8);
        self.asm.jz(&skip_bit);
        self.asm.orl_direct_imm(d0, 1);
        self.asm.mov_direct_imm(flag.addr as u8, 0);
        self.asm.label(&skip_bit)?;
        // 5) 下一轮（32 位）
        self.asm.inc_direct(count.addr as u8);
        self.asm.mov_a_direct(count.addr as u8);
        self.asm.cjne_a_imm(32, &top);
        self.release_place(Type::U8);
        self.release_place(Type::U8);
        Ok(())
    }

    /// **`Adc.read_mv()` 的底层实现**（task-141）：两次转换（通道 15 = BGV，再目标通道）+
    /// `mv = raw_adc * 1190 / raw_bgv`（整数截断；手册示例公式的代数等价形）。
    ///
    /// 位宽：`raw_adc*1190 ≤ 4,873,050` ⇒ u32（`mul_u16_to_u32`）；除以 BGV 用 u32÷u16 长除
    /// （`divmod_u32_by_u16`，**除数为 0 ⇒ 停机 trap**）；商 > 65535 ⇒ **停机 trap**（不夹取）。
    /// 临时槽严格 LIFO：adc16(1) → 1190(1) → prod(2)；除法复用这两个 u16 槽做 v/r。
    fn emit_adc_read_mv(
        &mut self,
        pin: (u8, u8),
        channel: u8,
        adccfg: u8,
        dst: &str,
    ) -> Result<(), CgError> {
        if channel == 15 {
            return Err(CgError::unsupported(
                "ADC 通道 15",
                "通道 15 专用于内部 1.19V 基准（BGV），不能作为 read_mv 的目标通道",
            ));
        }
        let d = self.adc_target_place(dst)?;
        self.emit_port_mode(pin.0, pin.1, IoMode::HighZ)?;
        // ① BGV 读数（通道 15）→ 暂存进 dst(u16)。
        let bgv16 = self.temp_place(Type::U16)?;
        self.emit_adc_convert(15, adccfg, bgv16)?;
        for i in 0..2u16 {
            self.load_a(bgv16, i);
            self.store_a(d, i);
        }
        self.release_place(Type::U16); // bgv16（LIFO）
        // ② 目标通道读数；③ 常量 1190；④ prod = raw_adc * 1190。
        let adc16 = self.temp_place(Type::U16)?;
        self.emit_adc_convert(channel, adccfg, adc16)?;
        let c16 = self.temp_place(Type::U16)?;
        self.store_imm(c16, 1190);
        let prod = self.temp_place(Type::U32)?;
        self.mul_u16_to_u32(adc16, c16, prod);
        // ⑤ 除法：v = BGV（复用 adc16 槽，u16）、r = 余数（复用 c16 槽）。
        let v = Place {
            space: Space::Data,
            addr: adc16.addr,
            ty: Type::U16,
        };
        for i in 0..2u16 {
            self.load_a(
                Place {
                    space: Space::Data,
                    addr: d.addr,
                    ty: Type::U16,
                },
                i,
            );
            self.store_a(v, i);
        }
        let r = Place {
            space: Space::Data,
            addr: c16.addr,
            ty: Type::U16,
        };
        // BGV=0 时先停机（长除内部不做除零检查：会原地循环）。
        let bgv_nonzero = self.new_label("adc_mv_bgv_ok");
        for i in 0..2u16 {
            self.load_a(v, i);
            self.asm.jnz(&bgv_nonzero);
        }
        self.asm.halt_loop();
        self.asm.label(&bgv_nonzero)?;
        self.divmod_u32_by_u16(prod, v, r)?;
        // ⑥ 商 > 65535（高 2 字节非 0）⇒ 停机（不夹取）。
        let ok = self.new_label("adc_mv_ok");
        let bad = self.new_label("adc_mv_bad");
        for off in 2..4u16 {
            self.load_a(prod, off);
            self.asm.jnz(&bad);
        }
        self.asm.sjmp(&ok);
        self.asm.label(&bad)?;
        self.asm.halt_loop();
        self.asm.label(&ok)?;
        // ⑦ 低 16 位写回 dst（覆盖 ① 暂存的 BGV）。
        for i in 0..2u16 {
            self.load_a(prod, i);
            self.store_a(d, i);
        }
        self.release_place(Type::U32); // prod
        self.release_place(Type::U16); // c16
        self.release_place(Type::U16); // adc16
        Ok(())
    }

    /// **硬件 SPI `write` / `transfer`**（task-109）：主机逐字节收发。
    ///
    /// `rx = None` ⇒ 只发（`write`，MISO 丢弃）；`Some(buf)` ⇒ 全双工写回 `buf`
    ///（`transfer`，长度由 lower 按"两缓冲较短"算好传进来）。
    #[allow(clippy::too_many_arguments)] // IR 字段原样展开（选脚/SPCTL/三根脚/两缓冲/长度）
    fn emit_spi(
        &mut self,
        spi_s: u8,
        spctl: u8,
        mosi: (u8, u8),
        miso: (u8, u8),
        sclk: (u8, u8),
        tx: &(String, u16),
        rx: Option<&(String, u16)>,
        len: u16,
    ) -> Result<(), CgError> {
        let (tx_base, tx_len) = self.spi_buffer(&tx.0)?;
        if tx_len < len {
            return Err(CgError::internal("SPI 传输长度超过发送缓冲长度"));
        }
        let rx_base = match rx {
            Some(r) => Some(self.spi_buffer(&r.0)?.0),
            None => None,
        };
        self.spi_begin(spi_s, spctl, mosi, miso, sclk)?;
        let (idx, spare) = self.temp_pair(Type::U8)?;
        let (idx_addr, spare_addr) = (idx.addr as u8, spare.addr as u8);
        self.asm.mov_a_imm(0);
        self.asm.mov_direct_a(idx_addr);
        let start = self.new_label("spi_loop");
        let body = self.new_label("spi_body");
        let done = self.new_label("spi_done");
        let wait = self.new_label("spi_wait");
        let ready = self.new_label("spi_ready");
        self.asm.label(&start)?;
        self.asm.mov_a_direct(idx_addr);
        self.asm.cjne_a_imm(len as u8, &body);
        self.asm.sjmp(&done);
        self.asm.label(&body)?;
        // MOSI：[idx] → SPDAT（写 SPDAT 启动一个字节的传输，§20.4 印刷 p.718）。
        self.i2c_dptr_base_plus_idx(tx_base, idx_addr)?;
        self.asm.movx_a_dptr();
        self.asm.mov_direct_a(0xCF); // SPDAT
        // 等 SPIF（SPSTAT.B7）：`MOV A,SPSTAT; JNB ACC.7, wait`。
        self.asm.label(&wait)?;
        self.asm.mov_a_direct(0xCD);
        self.asm.jnb(0xE7, &wait);
        self.asm.mov_direct_imm(0xCD, 0x80); // SPIF 写 1 清（W1C）
        self.asm.label(&ready)?;
        // MISO：读 SPDAT → rx[idx]（只在 transfer 时）。
        if let Some(base) = rx_base {
            self.asm.mov_a_direct(0xCF);
            self.asm.mov_direct_a(spare_addr);
            self.i2c_dptr_base_plus_idx(base, idx_addr)?;
            self.asm.mov_a_direct(spare_addr);
            self.asm.movx_dptr_a();
        }
        self.asm.inc_direct(idx_addr);
        self.asm.sjmp(&start);
        self.asm.label(&done)?;
        self.release_pair(Type::U8);
        Ok(())
    }

    /// **硬件 I²C `probe(addr7)`**（task-102）：STC8H 硬件 I²C 的 L1。
    ///
    /// 逐条出处见 [`crate::ir::Stmt::I2cProbe`] 的文档（手册印刷页 p.735/736/737/738-739/739-740）。
    /// 访问 XFR 用 `MOVX @DPTR` + `P_SW2.EAXFR=1`；命令完成靠轮询 `I2CMSST.MSIF`（B6）。
    fn emit_i2c_probe(
        &mut self,
        scl: (u8, u8),
        i2c_s: u8,
        msspeed: u8,
        addr: &Expr,
        ten_bit: bool,
        dst: &str,
    ) -> Result<(), CgError> {
        if ten_bit {
            return self.emit_i2c_probe10(scl, i2c_s, msspeed, addr, dst);
        }
        // 引脚与 I2C_S 的映射（手册 §21.1 印刷 p.735）：lower 已按表查过，这里双保险。
        let want = match scl {
            (1, 5) => Some(0u8),
            (2, 5) => Some(1u8),
            (7, 7) => Some(2u8),
            (3, 2) => Some(3u8),
            _ => None,
        };
        if want != Some(i2c_s) {
            return Err(CgError::internal(format!(
                "I²C：I2C_S={i2c_s} 与 SCL 脚 P{}.{} 不匹配（手册 §21.1 p.735）",
                scl.0, scl.1
            )));
        }
        // ① EAXFR=1（P_SW2 在 BAH，B7；§3.1.2 印刷 p.96）；② I2C_S 选脚（§21.1 p.735）。
        self.asm.orl_direct_imm(0xBA, 0x80);
        self.asm.anl_direct_imm(0xBA, 0xCF);
        if i2c_s != 0 {
            self.asm.orl_direct_imm(0xBA, i2c_s << 4);
        }
        // ③ I2CCFG = ENI2C(B7) | MSSL(B6) | MSSPEED[5:0]（§21.3.1 p.737）。
        self.asm.mov_dptr(0xFE80);
        self.asm.mov_a_imm(0xC0 | (msspeed & 0x3F));
        self.asm.movx_dptr_a();
        // ④ START（MSCMD=0001）。
        self.i2c_cmd(0x01)?;
        // ⑤ I2CTXD = addr7 << 1（写事务）；再 MSCMD=1010（发送+接收 ACK）。
        match addr {
            Expr::U8(v) => {
                self.asm.mov_a_imm(v << 1);
            }
            Expr::Var(n) => {
                let p = self.place(n)?;
                if p.space == Space::Data {
                    self.asm.mov_a_direct(p.addr as u8);
                } else {
                    self.asm.mov_dptr(p.addr);
                    self.asm.movx_a_dptr();
                }
                self.asm.clr_c();
                self.asm.rlc_a(); // addr << 1（RLC 把最高位丢进 C，本处不用）
            }
            other => {
                return Err(CgError::unsupported(
                    "I²C probe 的地址实参",
                    format!("`{other:?}` 不是 u8 常量/变量（8051 本批只做这两种）"),
                ));
            }
        }
        self.asm.mov_dptr(0xFE86); // I2CTXD
        self.asm.movx_dptr_a();
        self.i2c_cmd(0x0A)?; // 发送+接收 ACK（§21.3.2 p.738）
        // ⑥ MSACKI（I2CMSST.B1，0=ACK）⇒ dst = ACK ? 1 : 0。
        let d = self.place(dst)?;
        if d.space != Space::Data {
            return Err(CgError::internal("I²C probe 的结果变量必须在 DATA"));
        }
        // `MSACKI`（B1）= 0 表示从机应答（ACK），= 1 是 NACK。先按 ACK 写 1，
        // 再在 MSACKI=1 时改成 0（不要写反：手册 §21.3.4 印刷 p.739-740 的极性）。
        let nack = self.new_label("i2c_probe_nack");
        let done = self.new_label("i2c_probe_done");
        self.asm.mov_dptr(0xFE82); // I2CMSST
        self.asm.movx_a_dptr();
        self.asm.mov_direct_imm(d.addr as u8, 1);
        self.asm.jb(0xE1, &nack); // ACC.1（MSACKI）= 1 ⇒ NACK
        self.asm.sjmp(&done);
        self.asm.label(&nack)?;
        self.asm.mov_direct_imm(d.addr as u8, 0);
        self.asm.label(&done)?;
        // ⑦ STOP（MSCMD=0110）。
        self.i2c_cmd(0x06)?;
        Ok(())
    }

    /// 写 `I2CMSCR`（0xFE81）命令 → 等 `I2CMSST.MSIF`（B6）→ 清 `MSIF`。
    fn i2c_cmd(&mut self, cmd: u8) -> Result<(), CgError> {
        self.asm.mov_dptr(0xFE81);
        self.asm.mov_a_imm(cmd);
        self.asm.movx_dptr_a();
        let wait = self.new_label("i2c_wait");
        let ready = self.new_label("i2c_ready");
        self.asm.label(&wait)?;
        self.asm.mov_dptr(0xFE82);
        self.asm.movx_a_dptr();
        self.asm.jb(0xE6, &ready); // MSIF = ACC.6
        self.asm.sjmp(&wait);
        self.asm.label(&ready)?;
        self.asm.anl_a_imm(0xBF); // MSIF 写 1 清（这里整字节写回，B6=0）
        self.asm.movx_dptr_a();
        Ok(())
    }

    fn emit_stmts(&mut self, stmts: &[Stmt]) -> Result<(), CgError> {
        for s in stmts {
            match s {
                Stmt::Let { name, init, .. } => {
                    let dst = self.place(name)?;
                    self.eval(init, dst)?;
                }
                Stmt::Assign { name, value } => {
                    let dst = self.place(name)?;
                    self.eval(value, dst)?;
                }
                // 数组元素写：`buf[i] = v`（元素 u8；运行期下标先查越界）。
                Stmt::IndexAssign { name, index, value } => {
                    self.write_index(name, index, value)?;
                }
                // 函数返回：值进该函数的**静态返回值槽**，再跳到出口的 `RET`。
                Stmt::Return(value) => {
                    let Some(fname) = self.cur_fn.clone() else {
                        return Err(CgError::unsupported(
                            "函数返回",
                            "`Return` 出现在 `main`/ISR 里（8051 的 `main` 没有调用者，不返回）",
                        ));
                    };
                    if let Some(e) = value {
                        let slot = format!("{fname}$ret");
                        let a = self.alloc(&slot)?.clone();
                        let ty = *self.types.get(&slot).ok_or_else(|| {
                            CgError::internal(format!("`{fname}` 的返回槽没有类型"))
                        })?;
                        let dst = Place {
                            space: a.space,
                            addr: a.addr,
                            ty,
                        };
                        self.eval(e, dst)?;
                    }
                    let end = self
                        .fn_epilogue
                        .clone()
                        .ok_or_else(|| CgError::internal("`Return` 不在函数体里"))?;
                    self.asm.ljmp(&end);
                }
                // 调用（返回值丢弃 / void）。
                Stmt::Call { name, args } => self.emit_call(name, args, None)?,
                // 调用并把返回值存进目标变量。
                Stmt::CallAssign { name, dst, args } => self.emit_call(name, args, Some(dst))?,
                Stmt::GpioWrite { port, bit, value } => {
                    let bitaddr = gpio_bit_address(*port, *bit)?;
                    match value {
                        Expr::U8(0) => self.asm.clr(bitaddr),
                        Expr::U8(1) => self.asm.setb(bitaddr),
                        _ => {
                            let ty = self.type_of(value)?;
                            if ty != Type::U8 {
                                return Err(CgError::unsupported(
                                    "GPIO 值类型",
                                    "Gpio.Output 只认 u8（取最低位）",
                                ));
                            }
                            let (t0, _) = self.temp_pair(Type::U8)?;
                            self.eval(value, t0)?;
                            let set = self.new_label("gpio_set");
                            let end = self.new_label("gpio_end");
                            self.asm.mov_a_direct(t0.addr as u8);
                            self.asm.anl_a_imm(0x01);
                            self.asm.jnz(&set);
                            self.asm.clr(bitaddr);
                            self.asm.sjmp(&end);
                            self.asm.label(&set)?;
                            self.asm.setb(bitaddr);
                            self.asm.label(&end)?;
                            self.release_pair(Type::U8);
                        }
                    }
                }
                Stmt::GpioToggle { port, bit } => {
                    let bitaddr = gpio_bit_address(*port, *bit)?;
                    // 一条 `CPL bit`（`B2 bit`）：不读端口、不经过 A，也不破坏别的位。
                    self.asm.cpl(bitaddr);
                }
                Stmt::PortMode { port, bit, mode } => {
                    self.emit_port_mode(*port, *bit, *mode)?;
                }
                // 硬件 I²C probe（task-102）：寄存器序列见 ir::Stmt::I2cProbe 的文档。
                Stmt::I2cProbe {
                    scl,
                    i2c_s,
                    msspeed,
                    addr,
                    ten_bit,
                    dst,
                } => self.emit_i2c_probe(*scl, *i2c_s, *msspeed, addr, *ten_bit, dst)?,
                // 硬件 PWM（task-123）：寄存器序列见 ir::Stmt::PwmInit 等文档。
                Stmt::PwmInit {
                    pin,
                    ps,
                    pscr,
                    arr,
                    ccmr,
                    ccer,
                    eno,
                    bkr,
                    cr1,
                } => self.emit_pwm_init(*pin, *ps, *pscr, *arr, *ccmr, *ccer, *eno, *bkr, *cr1)?,
                Stmt::PwmSetPercent { channel, percent } => {
                    self.emit_pwm_set_percent(*channel, percent)?
                }
                Stmt::PwmSetRaw { channel, raw } => self.emit_pwm_set_raw(*channel, raw)?,
                Stmt::PwmEnable { channel } => self.emit_pwm_enable(*channel)?,
                Stmt::PwmDisable { channel, pin } => self.emit_pwm_disable(*channel, *pin)?,
                Stmt::PwmGroupInit { pscr, arr } => self.emit_pwm_group_init(*pscr, *arr),
                Stmt::PwmChannelInit {
                    channel,
                    pin,
                    ps,
                    invert,
                } => self.emit_pwm_channel_init(*channel, *pin, *ps, *invert)?,
                Stmt::PwmStart { bkr, cr1 } => self.emit_pwm_start(*bkr, *cr1),
                // 硬件 PwmPair 互补+死区初始化（task-155）：见 ir::Stmt::PwmPairInit 的页号文档。
                Stmt::PwmPairInit { .. } => self.emit_pwm_pair_init(s)?,
                // 硬件 PWM 运行期改频（task-149）：见 ir::Stmt::PwmSetHz 的公式/页号文档。
                Stmt::PwmSetHz {
                    hz,
                    clock_hz,
                    center,
                } => self.emit_pwm_set_hz(hz, *clock_hz, *center)?,
                // 硬件 ADC（task-117）：寄存器序列见 ir::Stmt::AdcRead 的文档。
                Stmt::AdcRead {
                    pin,
                    channel,
                    adccfg,
                    dst,
                } => self.emit_adc_read(*pin, *channel, *adccfg, dst)?,
                Stmt::AdcReadMv {
                    pin,
                    channel,
                    adccfg,
                    dst,
                } => self.emit_adc_read_mv(*pin, *channel, *adccfg, dst)?,
                // ADC 连续采样初始化（task-170）：开电源+选通道+启动第一次转换。
                Stmt::AdcInitContinuous {
                    pin,
                    channel,
                    adccfg,
                } => self.emit_adc_continuous_init(*pin, *channel, *adccfg)?,
                // ADC 连续采样的一次 read()（task-170）：等 FLAG→清→读→重写 START 续转。
                Stmt::AdcReadContinuous { channel, dst } => {
                    self.emit_adc_continuous_read(*channel, dst)?
                }
                Stmt::AdcIrqInit {
                    pin,
                    channel,
                    adccfg,
                } => self.emit_adc_irq_init(*pin, *channel, *adccfg)?,
                Stmt::AdcReadLatest { dst } => self.emit_adc_read_latest(dst)?,
                Stmt::AdcMvCalib { adccfg } => self.emit_adc_mv_calib(*adccfg)?,
                Stmt::AdcReadMvIrq { dst } => self.emit_adc_read_mv_irq(dst)?,
                Stmt::AdcReadMvFromRaw { raw, dst } => self.emit_adc_read_mv_from_raw(raw, dst)?,
                Stmt::AdcIrqPriority { prio } => self.emit_adc_irq_priority(*prio)?,
                // `PwmCcIsr` 只出现在合成的 PWM 比较中断 ISR 函数体里（emit 按中断包装特殊发射，
                // 不走 `emit_stmts`）⇒ 走到这里是内部不一致。
                Stmt::PwmCcIsr { .. } => {
                    return Err(CgError::internal(
                        "`PwmCcIsr` 只能出现在合成的 PWM 比较中断 ISR 里（下译期不变量）",
                    ));
                }
                Stmt::PwmIrqInit => self.emit_pwm_irq_init()?,
                Stmt::PwmCcIrqInit { channel } => self.emit_pwm_cc_irq_init(*channel)?,
                Stmt::PwmPairEnable => self.emit_pwm_pair_enable(),
                Stmt::PwmPairDisable { p_pin, n_pin } => {
                    self.emit_pwm_pair_disable(*p_pin, *n_pin)?
                }
                Stmt::PwmIrqPriority { prio } => self.emit_pwm_irq_priority(*prio)?,
                Stmt::PwmIrqCount { dst } => self.emit_pwm_irq_count(dst)?,
                // 计数「取走」（task-235）：读 4 字节到目标 → 清零；CLR EA/SETB EA 包住。
                Stmt::PwmIrqCountReset { dst } => self.emit_pwm_irq_count_reset(dst)?,
                Stmt::AdcIrqCountReset { dst } => self.emit_adc_irq_count_reset(dst)?,
                Stmt::AdcIrqCount { dst } => self.emit_adc_irq_count(dst)?,
                // 硬件 SPI（task-109）：寄存器序列见 ir 里 SpiWrite/SpiTransfer 的文档。
                Stmt::SpiWrite {
                    spi_s,
                    spctl,
                    mosi,
                    miso,
                    sclk,
                    tx,
                } => self.emit_spi(*spi_s, *spctl, *mosi, *miso, *sclk, tx, None, tx.1)?,
                Stmt::SpiTransfer {
                    spi_s,
                    spctl,
                    mosi,
                    miso,
                    sclk,
                    tx,
                    rx,
                    len,
                } => self.emit_spi(*spi_s, *spctl, *mosi, *miso, *sclk, tx, Some(rx), *len)?,
                // 硬件 I²C write/read/write_read（task-105）：寄存器序列见 ir 里各 Stmt 的文档。
                Stmt::I2cWrite {
                    scl,
                    i2c_s,
                    msspeed,
                    addr,
                    ten_bit,
                    data,
                    tag_ok,
                    tag_nack,
                    dst,
                } => self.emit_i2c_write(
                    *scl, *i2c_s, *msspeed, addr, *ten_bit, data, *tag_ok, *tag_nack, dst,
                )?,
                Stmt::I2cRead {
                    scl,
                    i2c_s,
                    msspeed,
                    addr,
                    ten_bit,
                    buf,
                    tag_ok,
                    tag_nack,
                    dst,
                } => self.emit_i2c_read(
                    *scl, *i2c_s, *msspeed, addr, *ten_bit, buf, *tag_ok, *tag_nack, dst,
                )?,
                Stmt::I2cWriteRead {
                    scl,
                    i2c_s,
                    msspeed,
                    addr,
                    ten_bit,
                    wdata,
                    rbuf,
                    tag_ok,
                    tag_nack,
                    dst,
                } => self.emit_i2c_write_read(
                    *scl, *i2c_s, *msspeed, addr, *ten_bit, wdata, rbuf, *tag_ok, *tag_nack, dst,
                )?,
                // UART2 初始化/接收（task-182）：寄存器序列见 ir::Stmt::Uart2Init。
                Stmt::Uart2Init {
                    txd,
                    rxd,
                    s2_sel,
                    reload,
                    twelve_bit,
                } => self.emit_uart2_init(*txd, *rxd, *s2_sel, *reload, *twelve_bit)?,
                Stmt::Uart2Read { flag, data } => self.emit_uart2_read(flag, data)?,
                // UART3/4 初始化/接收（task-185）：寄存器序列见 ir::Stmt::Uart34Init。
                Stmt::Uart34Init {
                    uart,
                    txd,
                    rxd,
                    s_sel,
                    timer,
                    reload,
                    twelve_bit,
                } => {
                    self.emit_uart34_init(*uart, *txd, *rxd, *s_sel, *timer, *reload, *twelve_bit)?
                }
                Stmt::Uart34Read { uart, flag, data } => {
                    self.emit_uart34_read(*uart, flag, data)?
                }
                // PWM 实时触发 ADC（task-191）：寄存器序列见 ir::Stmt::AdcInitEpwmt 等文档。
                Stmt::AdcInitEpwmt {
                    pin,
                    channel,
                    adccfg,
                } => self.emit_adc_epwmt_init(*pin, *channel, *adccfg)?,
                Stmt::PwmaTriggerAdc { mmsa } => self.emit_pwma_trigger_adc(*mmsa)?,
                Stmt::AdcReadEpwmt { dst } => self.emit_adc_epwmt_read(dst)?,
                // UART1 接收中断（task-199）：环形缓冲初始化/ISR 体/主循环取字节。
                Stmt::UartRingInit {
                    uart,
                    ring,
                    head,
                    tail,
                } => self.emit_uart_ring_init(*uart, ring, head, tail)?,
                Stmt::UartTxInit {
                    uart,
                    queue,
                    head,
                    tail,
                    idle,
                } => self.emit_uart_tx_init(*uart, queue, head, tail, idle)?,
                Stmt::UartIrqPriority { uart, prio } => {
                    self.emit_uart_irq_priority(*uart, *prio)?
                }
                Stmt::Timer0IrqPriority { prio } => self.emit_timer0_irq_priority(*prio)?,
                Stmt::UartTxWrite {
                    uart,
                    bytes,
                    queue,
                    head,
                    tail,
                    idle,
                    drop,
                } => {
                    self.emit_uart_tx_write(*uart, bytes, queue, head, tail, idle, drop.as_deref())?
                }
                Stmt::UartTxQueueDropped { dst, counter } => {
                    self.emit_uart_tx_queue_dropped(dst, counter)?
                }
                Stmt::UartIsr {
                    uart,
                    rx,
                    tx,
                    rx_drop,
                } => self.emit_uart_isr(
                    *uart,
                    rx.as_ref().map(|(r, h)| (r.as_str(), h.as_str())),
                    tx.as_ref()
                        .map(|(q, h, t, i)| (q.as_str(), h.as_str(), t.as_str(), i.as_str())),
                    rx_drop.as_ref().map(|(t, c)| (t.as_str(), c.as_str())),
                )?,
                Stmt::UartRingDropped { dst, counter } => {
                    self.emit_uart_ring_dropped(dst, counter)?
                }
                Stmt::UartRingRead {
                    ring,
                    head,
                    tail,
                    flag,
                    data,
                } => self.emit_uart_ring_read(ring, head, tail, flag, data)?,
                Stmt::UartRead { flag, data } => {
                    self.emit_uart_read(flag, data)?;
                }
                // 取行（非阻塞）／行缓冲长度／接收丢弃计数（C 端同口径，见方法文档）。
                Stmt::UartTakeLine {
                    buf,
                    len,
                    flag,
                    ring,
                } => {
                    self.emit_uart_take_line(buf, len, flag, ring.as_ref())?;
                }
                Stmt::UartRxLen { dst } => self.emit_uart_rx_len(dst)?,
                Stmt::UartRxDropped { dst } => self.emit_uart_rx_dropped(dst)?,
                Stmt::UartFlush { flag } => self.emit_uart_flush(flag)?,
                Stmt::UartSetBaud { reload, .. } => self.emit_uart_set_baud(*reload)?,
                Stmt::UartTxDropped { dst } => self.emit_uart_tx_dropped(dst)?,
                Stmt::ConsoleWrite { uart, value } => {
                    let ty = self.type_of(value)?;
                    if ty != Type::U8 {
                        return Err(CgError::unsupported(
                            "console.write 类型",
                            "console.write 只认一个 u8",
                        ));
                    }
                    let (t0, _) = self.temp_pair(Type::U8)?;
                    self.eval(value, t0)?;
                    self.asm.mov_a_direct(t0.addr as u8);
                    self.emit_uart_byte_from_a(*uart)?;
                    self.release_pair(Type::U8);
                }
                Stmt::ConsoleWriteStr { uart, text } => {
                    // 字符串按 UTF-8 字节逐个发；每个字节都等 TI / S2TI，绝不覆盖发送缓冲。
                    for byte in text.as_bytes() {
                        self.emit_uart_imm(*uart, *byte)?;
                    }
                }
                Stmt::ConsoleWriteDec { uart, value, tx } => {
                    self.emit_console_dec(*uart, value, tx.as_ref())?;
                }
                Stmt::If {
                    cond,
                    then,
                    otherwise,
                } => {
                    let l_then = self.new_label("if_then");
                    let l_else_near = self.new_label("if_else_near");
                    let l_else = self.new_label("if_else");
                    let l_end = self.new_label("if_end");
                    // `emit_cond` 只用 `SJMP`（±127）跳到"假"分支；如果 then 体超过 127 B
                    // （例如一整段十进制/字符串 UART 输出），直接 `SJMP l_else` 会越界。
                    // 所以"假"先落到**紧挨着**的 trampoline，再用 `LJMP`（16 位绝对地址）
                    // 跳到 then 体之后。条件为真的路径不受影响。
                    self.emit_cond(cond, &l_then, &l_else_near)?;
                    self.asm.label(&l_else_near)?;
                    self.asm.ljmp(&l_else);
                    self.asm.label(&l_then)?;
                    self.emit_stmts(then)?;
                    if !otherwise.is_empty() {
                        self.asm.ljmp(&l_end);
                    }
                    self.asm.label(&l_else)?;
                    self.emit_stmts(otherwise)?;
                    self.asm.label(&l_end)?;
                }
                Stmt::While { cond, body } => {
                    let l_start = self.new_label("while_start");
                    let l_body = self.new_label("while_body");
                    let l_end_near = self.new_label("while_end_near");
                    let l_end = self.new_label("while_end");
                    let l_cont = self.new_label("while_cont");
                    // **`for` 下沉出的 `While`**（循环体末尾是 `i = i + 1`）由 `lower` 在增量
                    // 语句前插了一个 [`Stmt::ContinueTarget`]：本循环的 `continue` 要落在那里
                    // （= 增量之前），否则会跳过递增步（`docs/14-gaps-decisions.md:243`：
                    // 「`for` + `continue` 会正常执行递增步」）。普通 `while` 没有这个标记，
                    // `continue` 回条件处（与普通 `while` 一致：重新判条件）。
                    let cont = if body.iter().any(|s| matches!(s, Stmt::ContinueTarget)) {
                        l_cont
                    } else {
                        l_start.clone()
                    };
                    self.asm.label(&l_start)?;
                    // 与 `if` 同样的理由：`emit_cond` 的 `SJMP` 只有 ±127，
                    // 循环体超过 127 B 时先跳到近处 trampoline，再 `LJMP` 出循环。
                    self.emit_cond(cond, &l_body, &l_end_near)?;
                    self.asm.label(&l_end_near)?;
                    self.asm.ljmp(&l_end);
                    self.asm.label(&l_body)?;
                    // 循环体期间压"循环栈"：`break` 取 break 标签、`continue` 取 continue 标签。
                    self.loops.push((cont, l_end.clone()));
                    self.emit_stmts(body)?;
                    self.loops.pop();
                    self.asm.ljmp(&l_start);
                    self.asm.label(&l_end)?;
                }
                Stmt::LoopForever { body } => {
                    // `label: body; LJMP label` —— 主循环的唯一形状。
                    // 用 `LJMP`（16 位）而不是 `SJMP`（±127）：体里可能有一整行 UART 输出。
                    // 出口标签 `l_end` 只为 `break` 存在：没有 `break` 时它不产生任何字节，
                    // 所以既有程序的产物逐字节不变。
                    let l_start = self.new_label("loop");
                    let l_end = self.new_label("loop_end");
                    self.asm.label(&l_start)?;
                    self.loops.push((l_start.clone(), l_end.clone()));
                    self.emit_stmts(body)?;
                    self.loops.pop();
                    self.asm.ljmp(&l_start);
                    self.asm.label(&l_end)?;
                }
                // `break`：跳出**最近一层**循环（循环栈顶的 break 标签）。
                // 用 `LJMP`（3 B，16 位绝对地址）而不是 `SJMP`（±127）：循环体稍微长一点
                // `break` 就可能在 127 字节之外 —— 那是"编译期超范围"，不是能接受的边界。
                Stmt::Break => {
                    let Some((_, brk)) = self.loops.last().cloned() else {
                        return Err(CgError::unsupported(
                            "break",
                            "`break` 不在循环里：只能跳出最近一层 `while`/`for`/`loop`",
                        ));
                    };
                    self.asm.ljmp(&brk);
                }
                // `continue`：进入**最近一层**循环的下一轮（循环栈顶的 continue 标签）。
                Stmt::Continue => {
                    let Some((cont, _)) = self.loops.last().cloned() else {
                        return Err(CgError::unsupported(
                            "continue",
                            "`continue` 不在循环里：只能进入最近一层 `while`/`for`/`loop` 的下一轮",
                        ));
                    };
                    self.asm.ljmp(&cont);
                }
                // `for` 下沉出的 `While` 的 `continue` 落点：把当前循环的 continue 标签
                // 放在这里（增量语句之前）。用户 IR 不该手写它 ⇒ 循环外出现按内部错误点名。
                Stmt::ContinueTarget => {
                    let Some((cont, _)) = self.loops.last().cloned() else {
                        return Err(CgError::internal(
                            "`ContinueTarget` 出现在循环之外（它只该由 `lower` 插进 for 下沉出的 While 体里）",
                        ));
                    };
                    self.asm.label(&cont)?;
                }
            }
        }
        Ok(())
    }

    fn emit_gpio_init(&mut self, pins: &BTreeSet<(u8, u8)>) {
        let mut by_port: BTreeMap<u8, u8> = BTreeMap::new();
        for (port, bit) in pins {
            *by_port.entry(*port).or_default() |= 1 << bit;
        }
        for (port, mask) in by_port {
            if let Some((m1, m0)) = regs::port_mode_sfr(port) {
                // 推挽：M0 = 1, M1 = 0（手册 §12 p.936）。
                self.asm.orl_direct_imm(m0, mask);
                self.asm.anl_direct_imm(m1, !mask);
            }
        }
    }

    /// 把一个引脚配成 [`IoMode`]：只动 `PnM1.x`/`PnM0.x` 这一位（按位 `ORL`/`ANL`）。
    ///
    /// 出处：手册 §10.1.2 印刷 **p.327**（模式表 `M1:M0` = `00` 准双向 / `01` 推挽 /
    /// `10` 高阻 / `11` 开漏；`PnM0/PnM1` 的地址表同页）＋ §10 印刷 **p.324**
    /// （4 种模式与**复位状态**：`P3.0/P3.1` 准双向、其余全部高阻输入 ⇒ 不能依赖复位值）。
    /// `ORL direct,#imm` = `43 direct imm`、`ANL direct,#imm` = `53 direct imm`。
    fn emit_port_mode(&mut self, port: u8, bit: u8, mode: IoMode) -> Result<(), CgError> {
        if bit > 7 {
            return Err(CgError::unsupported(
                "GPIO 位号",
                format!("P{port}.{bit}：位号必须在 0..=7"),
            ));
        }
        let (m1, m0) = regs::port_mode_sfr(port).ok_or_else(|| {
            CgError::unsupported(
                "GPIO 端口",
                format!("P{port}：STC8H8K64U 只有 P0..P7（附录 DD p.2023-2027）"),
            )
        })?;
        let mask = 1u8 << bit;
        // `IoMode` 的判别值就是 `M1:M0`（见 ir::IoMode 的出处注释）。
        let bits = mode as u8;
        if bits & 0b10 != 0 {
            self.asm.orl_direct_imm(m1, mask);
        } else {
            self.asm.anl_direct_imm(m1, !mask);
        }
        if bits & 0b01 != 0 {
            self.asm.orl_direct_imm(m0, mask);
        } else {
            self.asm.anl_direct_imm(m0, !mask);
        }
        Ok(())
    }

    /// `console.read()`：**非阻塞**轮询 `SCON.RI`（位地址 98H）。
    ///
    /// 机器码形状（`RI` = `SCON^0` = **98H**、`SBUF` = **99H**，§16.2 印刷 p.550）：
    ///
    /// ```text
    /// 30 98 rel   JNB RI, empty      ; 没收到 ⇒ 直接走 Empty（不等）
    /// E5 99       MOV A, SBUF        ; 读接收缓冲区（§16.3.1 p.551：读 SBUF 读的是接收缓冲）
    /// F5 <data>   MOV data, A
    /// C2 98       CLR RI             ; 「响应中断后 RI 必须由软件清零」（p.551 / p.554）
    /// 75 <flag> 01                    ; flag = 1（Ok 分支）
    /// 80 rel      SJMP done
    /// empty: 75 <flag> 00             ; flag = 0（Empty 分支）
    /// done:
    /// ```
    fn emit_uart_read(&mut self, flag: &str, data: &str) -> Result<(), CgError> {
        let flag_p = self.place(flag)?;
        let data_p = self.place(data)?;
        if flag_p.ty != Type::U8 || data_p.ty != Type::U8 {
            return Err(CgError::internal(format!(
                "`UartRead` 的 flag/data 必须是 u8（实际 {:?}/{:?}）——下译期不变量",
                flag_p.ty, data_p.ty
            )));
        }
        let l_empty = self.new_label("uart_rx_empty");
        let l_done = self.new_label("uart_rx_done");
        self.asm.jnb(regs::RI_BIT, &l_empty);
        self.asm.mov_a_direct(regs::SBUF);
        self.store_a(data_p, 0);
        self.asm.clr(regs::RI_BIT);
        self.store_imm(flag_p, 1);
        self.asm.sjmp(&l_done);
        self.asm.label(&l_empty)?;
        self.store_imm(flag_p, 0);
        self.asm.label(&l_done)?;
        Ok(())
    }

    /// **`Uart.rx_len()`**：把当前行长（DATA u8）零扩展成 u16 落到 `dst`。
    fn emit_uart_rx_len(&mut self, dst: &str) -> Result<(), CgError> {
        let p = self.place(dst)?;
        if p.ty != Type::U16 {
            return Err(CgError::internal(format!(
                "`UartRxLen` 的目标 `{dst}` 必须是 u16（实际 {:?}）",
                p.ty
            )));
        }
        let len = self.place(RX_LEN)?.addr as u8;
        self.asm.mov_a_direct(len);
        self.asm.mov_direct_a(p.addr as u8);
        self.asm.mov_direct_imm(p.addr as u8 + 1, 0);
        Ok(())
    }

    /// **`Uart.rx_dropped()`**：把 16 位饱和计数零扩展成 u32 落到 `dst`。
    fn emit_uart_rx_dropped(&mut self, dst: &str) -> Result<(), CgError> {
        let p = self.place(dst)?;
        if p.ty != Type::U32 {
            return Err(CgError::internal(format!(
                "`UartRxDropped` 的目标 `{dst}` 必须是 u32（实际 {:?}）",
                p.ty
            )));
        }
        let lo = self.place(RX_DROP)?.addr as u8;
        self.asm.mov_a_direct(lo);
        self.asm.mov_direct_a(p.addr as u8);
        self.asm.mov_a_direct(lo + 1);
        self.asm.mov_direct_a(p.addr as u8 + 1);
        self.asm.mov_direct_imm(p.addr as u8 + 2, 0);
        self.asm.mov_direct_imm(p.addr as u8 + 3, 0);
        Ok(())
    }

    /// **`Uart.flush(Duration)`**：8051 的写是同步等 TI 完成的（没有后台发送队列）⇒ 调用时
    /// 没有挂起字节：清掉残留 `TI`、`flag = 1`（Ok）。见 [`crate::ir::Stmt::UartFlush`]。
    fn emit_uart_flush(&mut self, flag: &str) -> Result<(), CgError> {
        let p = self.place(flag)?;
        if p.ty != Type::U8 {
            return Err(CgError::internal(format!(
                "`UartFlush` 的目标 `{flag}` 必须是 u8（实际 {:?}）",
                p.ty
            )));
        }
        self.asm.clr(regs::TI_BIT); // 清掉可能残留的"发送完成"标志
        self.store_imm(p, 1); // Ok：没有挂起字节（写路径已经同步等过 TI）
        Ok(())
    }

    /// **`Uart.baud(u32)` 运行期改速**：`TH1 = TL1 = reload`（定时器 1 模式 2 自动重装）。
    ///
    /// `AUXR.T1x12=1`（1T）与 `PCON.7=1`（SMOD=1）在初始化里已经定死，运行期只需改重装值；
    /// 公式与容差校验在下译层（[`crate::lower`]）按 `Program::clock_hz` 算好再进来。
    fn emit_uart_set_baud(&mut self, reload: u8) -> Result<(), CgError> {
        self.asm.mov_direct_imm(regs::TH1, reload);
        self.asm.mov_direct_imm(regs::TL1, reload);
        Ok(())
    }

    /// **`Uart.tx_dropped()`**：把 16 位饱和计数零扩展成 u32 落到 `dst`。
    /// **UART 环形缓冲覆盖计数读取**（task-219b 收尾续）：把 `counter`（DATA u16）零扩展搬进
    /// `dst`（DATA u32）。计数语义 = 环满后**覆盖最旧未读字节的事件次数**（既有覆盖策略不变）。
    fn emit_uart_ring_dropped(&mut self, dst: &str, counter: &str) -> Result<(), CgError> {
        let d = self.place(dst)?;
        if d.space != Space::Data || self.types.get(dst) != Some(&Type::U32) {
            return Err(CgError::internal("rx_dropped 的目标必须是 DATA 里的 u32"));
        }
        let c = self.place(counter)?.addr as u8;
        self.asm.mov_a_direct(c);
        self.asm.mov_direct_a(d.addr as u8);
        self.asm.mov_a_direct(c + 1);
        self.asm.mov_direct_a(d.addr as u8 + 1);
        self.asm.mov_direct_imm(d.addr as u8 + 2, 0);
        self.asm.mov_direct_imm(d.addr as u8 + 3, 0);
        Ok(())
    }

    /// **UART 发送队列丢弃计数读取**（task-219b 收尾续）：把 `counter`（DATA u16）**零扩展**
    /// 搬进 `dst`（DATA u32，语言层 `tx_dropped() -> u32`）。计数只在用户调用过
    /// `tx_dropped()` 时由 `emit_uart_tx_write` 在队列满（`(head+1)&0x1F == tail`）时饱和 +1。
    /// 真板未验证 ✗。
    fn emit_uart_tx_queue_dropped(&mut self, dst: &str, counter: &str) -> Result<(), CgError> {
        let d = self.place(dst)?;
        if d.space != Space::Data || self.types.get(dst) != Some(&Type::U32) {
            return Err(CgError::internal("tx_dropped 的目标必须是 DATA 里的 u32"));
        }
        let c = self.place(counter)?.addr as u8;
        self.asm.mov_a_direct(c);
        self.asm.mov_direct_a(d.addr as u8);
        self.asm.mov_a_direct(c + 1);
        self.asm.mov_direct_a(d.addr as u8 + 1);
        self.asm.mov_direct_imm(d.addr as u8 + 2, 0);
        self.asm.mov_direct_imm(d.addr as u8 + 3, 0);
        Ok(())
    }

    fn emit_uart_tx_dropped(&mut self, dst: &str) -> Result<(), CgError> {
        let p = self.place(dst)?;
        if p.ty != Type::U32 {
            return Err(CgError::internal(format!(
                "`UartTxDropped` 的目标 `{dst}` 必须是 u32（实际 {:?}）",
                p.ty
            )));
        }
        let Some(drop) = self.plan.lookup(TX_DROP) else {
            return Err(CgError::internal("`tx_dropped()` 用了但没有 `$txdrop` 槽"));
        };
        let lo = drop.addr as u8;
        self.asm.mov_a_direct(lo);
        self.asm.mov_direct_a(p.addr as u8);
        self.asm.mov_a_direct(lo + 1);
        self.asm.mov_direct_a(p.addr as u8 + 1);
        self.asm.mov_direct_imm(p.addr as u8 + 2, 0);
        self.asm.mov_direct_imm(p.addr as u8 + 3, 0);
        Ok(())
    }

    /// **`Uart.take_line(inout buf)`（非阻塞取行）**。
    ///
    /// 一个语句里做两件事：
    /// 1. **把硬件里已有的字节抽干**（`while RI { CLR RI; b = SBUF; 收进行缓冲 }`）——
    ///    与 C 端真机档 `uart_drain()` 的"主上下文每拍抽干、非阻塞"同一模型；
    /// 2. 若行缓冲里有完整行 ⇒ 拷进目标缓冲（`n = min(行长, 容量)`）、`len = n`、`flag = 1`，
    ///    并清空行缓冲；否则 `flag = 0`（`Empty`）。
    ///
    /// 换行判据/溢出/丢弃计数与 C 端 `zl_rt_bare.c` 逐条对齐（`\n` 或 `\r`、空行不交付、
    /// 行满先交付再丢字节并计 `rx_dropped` 饱和）——见 [`crate::ir::Stmt::UartTakeLine`]。
    fn emit_uart_take_line(
        &mut self,
        buf: &str,
        len: &str,
        flag: &str,
        ring: Option<&crate::ir::UartRingSrc>,
    ) -> Result<(), CgError> {
        let facts = self.array_facts(buf)?;
        if facts.elem != Type::U8 {
            return Err(CgError::unsupported(
                "`take_line` 缓冲",
                format!(
                    "目标缓冲 `{buf}` 的元素类型是 {:?}（`take_line` 只收 `u8[N]`）",
                    facts.elem
                ),
            ));
        }
        if facts.space != Space::Xdata {
            return Err(CgError::unsupported(
                "`take_line` 缓冲",
                format!(
                    "目标缓冲 `{buf}` 分配在 DATA（只有 {} B）：`take_line` 的缓冲必须是 XDATA 数组\
                     （落 XDATA 的数组/数组形参）",
                    facts.len
                ),
            ));
        }
        let cap = facts.len;
        let len_p = self.place(len)?;
        let flag_p = self.place(flag)?;
        if len_p.ty != Type::U16 || flag_p.ty != Type::U8 {
            return Err(CgError::internal(
                "`UartTakeLine` 的 len 必须是 u16、flag 必须是 u8（下译期不变量）",
            ));
        }
        // 行缓冲是**数组**（XDATA 32 B），不是标量 ⇒ 用分配表直接取基址（不经 `place`）。
        let line_base = self.alloc(RX_LINE)?.addr;
        let lenb = self.place(RX_LEN)?.addr as u8;
        let ready = self.place(RX_READY)?.addr as u8;
        let drop_lo = self.place(RX_DROP)?.addr as u8;
        let drop_hi = drop_lo + 1;
        let i_p = self.place(RX_I)?.addr as u8;
        let n_p = self.place(RX_N)?.addr as u8;
        let byte_p = self.place(RX_BYTE)?.addr as u8;

        let l_drain = self.new_label("uart_line_drain");
        let l_have_byte = self.new_label("uart_line_have_byte");
        let l_drain_end = self.new_label("uart_line_drain_end");
        let l_chk_cr = self.new_label("uart_line_chk_cr");
        let l_end_line = self.new_label("uart_line_end");
        let l_store = self.new_label("uart_line_store");
        let l_len_ok = self.new_label("uart_line_len_ok");
        let l_drop_lo = self.new_label("uart_line_drop_lo");
        let l_drop_hi = self.new_label("uart_line_drop_hi");
        let l_empty = self.new_label("uart_line_empty");
        let l_after = self.new_label("uart_line_after");
        let l_copy = self.new_label("uart_line_copy");
        let l_copy_body = self.new_label("uart_line_copy_body");
        let l_copy_done = self.new_label("uart_line_copy_done");
        let l_use_len = self.new_label("uart_line_use_len");
        let l_have_n = self.new_label("uart_line_have_n");

        // ① 抽干来源（非阻塞）：
        //   · 轮询模式（`ring = None`）：`RI=0` 立刻退出，先读 SBUF 再清 RI
        //     （与 `read()` 的既有顺序一致，也是手册 §16.3.1 印刷 p.551「读 SBUF 取走
        //     字节，RI 由软件清零」的写法；**不能先清 RI**：下一字节可能在 RI 清零的瞬间
        //     就装进 SBUF，执行器按这个时序建模）；
        //   · 中断模式（`ring = Some`，task-239）：ISR 已把字节放进接收环 ⇒ 从环 pop
        //     （`head == tail` ⇒ 空、退出；否则 `byte = ring[tail & 0x1F]`、
        //     `tail = (tail+1) & 0x1F`，与 `UartRingRead` 同一套指针规则）。
        self.asm.label(&l_drain)?;
        match ring {
            None => {
                self.asm.jnb(regs::RI_BIT, &l_drain_end); // 30 98 rel
                self.asm.mov_a_direct(regs::SBUF); // E5 99
                self.asm.mov_direct_a(byte_p); // F5：先把字节转存（A 要拿去算地址）
                self.asm.clr(regs::RI_BIT); // C2 98：RI 必须软件清零
            }
            Some(src) => {
                let (ring_addr, ring_space) = {
                    let a = self.alloc(&src.ring)?;
                    (a.addr, a.space)
                };
                if ring_space != Space::Xdata {
                    return Err(CgError::internal("UART 接收环必须在 XDATA"));
                }
                let h = self.place(&src.head)?;
                let tl = self.place(&src.tail)?;
                if h.space != Space::Data || tl.space != Space::Data {
                    return Err(CgError::internal("UART 接收环的 head/tail 必须在 DATA"));
                }
                self.asm.mov_a_direct(h.addr as u8);
                self.asm.cjne_a_direct(tl.addr as u8, &l_have_byte);
                self.asm.sjmp(&l_drain_end);
                self.asm.label(&l_have_byte)?;
                self.dptr_base_plus_direct(ring_addr, tl.addr as u8);
                self.asm.movx_a_dptr();
                self.asm.mov_direct_a(byte_p);
                self.asm.inc_direct(tl.addr as u8);
                self.asm.mov_a_direct(tl.addr as u8);
                self.asm.anl_a_imm(0x1F);
                self.asm.mov_direct_a(tl.addr as u8);
                // 环模式下 A 刚被 tail 掩码覆盖 ⇒ 把字节取回 ACC，供下面的换行判定使用。
                self.asm.mov_a_direct(byte_p);
            }
        }
        self.asm.cjne_a_imm(b'\n', &l_chk_cr);
        self.asm.sjmp(&l_end_line);
        self.asm.label(&l_chk_cr)?;
        self.asm.cjne_a_imm(b'\r', &l_store);
        // ② 行结束：`\n` 或 `\r`（两者等价；空行不交付 —— C 端 `uart_len > 0` 才置位）。
        self.asm.label(&l_end_line)?;
        self.asm.mov_a_direct(lenb);
        self.asm.jz(&l_drain);
        self.asm.mov_direct_imm(ready, 1);
        self.asm.sjmp(&l_drain);
        // ③ 普通字节：未满则追加；满了先交付、再丢这一个字节并计 `rx_dropped`（饱和）。
        self.asm.label(&l_store)?;
        self.asm.mov_a_direct(lenb);
        self.asm.cjne_a_imm(crate::mem::UART_LINE_MAX, &l_len_ok);
        self.asm.mov_direct_imm(ready, 1);
        self.asm.mov_a_direct(drop_lo);
        self.asm.cjne_a_imm(0xFF, &l_drop_lo);
        self.asm.mov_a_direct(drop_hi);
        self.asm.cjne_a_imm(0xFF, &l_drop_hi);
        self.asm.sjmp(&l_drain); // 已饱和（65535）
        self.asm.label(&l_drop_lo)?;
        self.asm.inc_direct(drop_lo);
        self.asm.sjmp(&l_drain);
        self.asm.label(&l_drop_hi)?;
        self.asm.mov_direct_imm(drop_lo, 0);
        self.asm.inc_direct(drop_hi);
        self.asm.sjmp(&l_drain);
        self.asm.label(&l_len_ok)?;
        // `rxline[len] = byte; len += 1`：DPTR = 行缓冲基址 + len。
        let len_place = Place {
            space: Space::Data,
            addr: u16::from(lenb),
            ty: Type::U8,
        };
        self.emit_dptr_base_plus(line_base, len_place);
        self.asm.mov_a_direct(byte_p);
        self.asm.movx_dptr_a();
        self.asm.inc_direct(lenb);
        self.asm.sjmp(&l_drain);
        self.asm.label(&l_drain_end)?;

        // ④ 交付：无完整行 ⇒ flag = 0（Empty）。
        self.asm.mov_a_direct(ready);
        self.asm.jz(&l_empty);
        // n = min(行长, 目标容量)。行长 ≤ 32：容量 ≥ 32 时恒等于行长，不必比。
        if cap >= u16::from(crate::mem::UART_LINE_MAX) {
            self.asm.mov_a_direct(lenb);
            self.asm.mov_direct_a(n_p);
        } else {
            self.asm.mov_a_direct(lenb);
            self.asm.clr_c();
            self.asm.subb_a_imm(cap as u8);
            self.asm.jc(&l_use_len); // 行长 < 容量 ⇒ n = 行长
            self.asm.mov_direct_imm(n_p, cap as u8);
            self.asm.sjmp(&l_have_n);
            self.asm.label(&l_use_len)?;
            self.asm.mov_a_direct(lenb);
            self.asm.mov_direct_a(n_p);
            self.asm.label(&l_have_n)?;
        }
        // ⑤ 逐字节拷贝（两个 XDATA 指针交替：先读行缓冲，再写目标缓冲）。
        self.asm.mov_direct_imm(i_p, 0);
        let i_place = Place {
            space: Space::Data,
            addr: u16::from(i_p),
            ty: Type::U8,
        };
        self.asm.label(&l_copy)?;
        self.asm.mov_a_direct(i_p);
        self.asm.cjne_a_direct(n_p, &l_copy_body);
        self.asm.sjmp(&l_copy_done);
        self.asm.label(&l_copy_body)?;
        self.emit_dptr_base_plus(line_base, i_place);
        self.asm.movx_a_dptr();
        self.asm.mov_direct_a(byte_p);
        self.emit_dptr_indexed(&facts, i_place, 1)?;
        self.asm.mov_a_direct(byte_p);
        self.asm.movx_dptr_a();
        self.asm.inc_direct(i_p);
        self.asm.sjmp(&l_copy);
        self.asm.label(&l_copy_done)?;
        // ⑥ 交付完成：len = n、flag = 1、行缓冲清空。
        self.asm.mov_a_direct(n_p);
        self.asm.mov_direct_a(len_p.addr as u8);
        self.asm.mov_direct_imm(len_p.addr as u8 + 1, 0);
        self.store_imm(flag_p, 1);
        self.asm.mov_direct_imm(lenb, 0);
        self.asm.mov_direct_imm(ready, 0);
        self.asm.sjmp(&l_after);
        self.asm.label(&l_empty)?;
        self.store_imm(flag_p, 0);
        self.asm.label(&l_after)?;
        Ok(())
    }

    /// UART1 模式 1（8N1）+ **Timer1 模式 2（8 位自动重装）+ 1T + SMOD=1**。
    ///
    /// # 公式与页码
    ///
    /// 手册（22 MB 副本）§16.3.6 的"串口 1 模式 1 波特率计算公式"表，Timer1 / 模式 2 /
    /// 1T 一行（**印刷 p.555**）：
    ///
    /// `重装值 = 256 - 2^SMOD × SYSclk / (32 × 波特率)`
    /// `波特率 = 2^SMOD × SYSclk / (32 × (256 - 重装值))`
    ///
    /// `SMOD` 是 `PCON.7`（§16.3.3 **印刷 p.552**）。72 MB 全本把同一张表放在 §18 章
    /// （现有引用是 §18.3.10 p.1275；两版页序不能互换，见芯片包 `SOURCE` §3.1）。
    ///
    /// 24 MHz / 115200：`256 - 2×24e6/(32×115200) = 256 - 13.02 = 242.98` ⇒ 重装 **243 =
    /// F3H**；实际 `2×24e6/(32×13) = 115384.6 Bd`（**+0.16%**，在 2% 以内）。
    ///
    /// 注意：**不能用** `SYSclk/(4×baud)` —— 那是 Timer2 / Timer1 模式 0 的 16 位公式；
    /// 模式 2 是 8 位重装，必须走上面的 `/32`（SMOD=0）或 `/16`（SMOD=1）形式。
    /// **UART2 初始化**（task-182）：`S2CON=0x10`（模式 0 8 位 + `S2REN=1`）、
    /// **Timer2 作波特率发生器**（`AUXR` 的 T2R/T2x12、`T2H:T2L` 重装值）、`P_SW2.S2_S` 选脚
    /// 与 TxD2/RxD2 的 I/O 模式。页号/公式见 [`crate::ir::Stmt::Uart2Init`]。
    fn emit_uart2_init(
        &mut self,
        txd: (u8, u8),
        rxd: (u8, u8),
        s2_sel: u8,
        reload: u16,
        twelve_bit: bool,
    ) -> Result<(), CgError> {
        // ① `P_SW2.S2_S`（BAH.B0）：0 ⇒ P1.0/P1.1、1 ⇒ P4.6/P4.7（§3.1.2 印刷 p.95-96）。
        self.asm.anl_direct_imm(0xBA, 0xFE); // 清 S2_S
        if s2_sel & 1 != 0 {
            self.asm.orl_direct_imm(0xBA, 0x01);
        }
        // ② 引脚模式：TxD2 推挽输出、RxD2 准双向（手册 §16 例把 P1M0/P1M1 清 0）。
        self.emit_port_mode(txd.0, txd.1, IoMode::PushPull)?;
        self.emit_port_mode(rxd.0, rxd.1, IoMode::QuasiBidirectional)?;
        // ③ `S2CON = 0x10`：S2SM0=0（模式 0，8 位可变波特率）+ S2REN=1（允许接收）；
        //    S2TI/S2RI 复位为 0（§16.2 p.550 复位值 0100,0000；§16.4.1 p.559）。
        self.asm.mov_direct_imm(regs::S2CON, 0x10);
        // ④ Timer2 波特率发生器（手册 SetTimer2Baudraye 顺序，§16.8.4 p.580-583）：
        //    先停 T2R → T2_C/T=0（定时器）→ T2x12=1（1T）→ 写 T2H/T2L → 再开 T2R。
        self.asm.anl_direct_imm(regs::AUXR, 0xEF); // T2R=0
        self.asm.anl_direct_imm(regs::AUXR, 0xF7); // T2_C/T=0（定时器模式）
        if twelve_bit {
            // 12T：清 T2x12（B2=0；§14.2 p.453 的 AUXR 位表）。
            self.asm.anl_direct_imm(regs::AUXR, 0xFB);
        } else {
            self.asm.orl_direct_imm(regs::AUXR, 0x04); // T2x12=1（1T，§16.2 p.550 的 AUXR 位表）
        }
        self.asm.mov_direct_imm(regs::T2H, (reload >> 8) as u8);
        self.asm.mov_direct_imm(regs::T2L, reload as u8);
        self.asm.orl_direct_imm(regs::AUXR, 0x10); // T2R=1（开始计数）
        Ok(())
    }

    /// **UART2 非阻塞接收**（task-182）：`S2CON(9AH)` 不可位寻址 ⇒ `MOV A,S2CON` + `JNB ACC.0`；
    /// 有字节读 `S2BUF`、软件清 `S2RI`（`ANL S2CON,#0FEH`）并置 flag=1，否则 flag=0。
    fn emit_uart2_read(&mut self, flag: &str, data: &str) -> Result<(), CgError> {
        let f = self.place(flag)?;
        let d = self.place(data)?;
        if f.space != Space::Data || d.space != Space::Data {
            return Err(CgError::internal("UART2 read 的 flag/data 必须在 DATA"));
        }
        let empty = self.new_label("uart2_empty");
        let done = self.new_label("uart2_done");
        self.asm.mov_a_direct(regs::S2CON);
        self.asm.jnb(crate::regs::ACC_BIT0, &empty);
        self.asm.mov_a_direct(regs::S2BUF);
        self.asm.mov_direct_a(d.addr as u8);
        self.asm.anl_direct_imm(regs::S2CON, 0xFE); // 软件清 S2RI
        self.asm.mov_direct_imm(f.addr as u8, 1);
        self.asm.sjmp(&done);
        self.asm.label(&empty)?;
        self.asm.mov_direct_imm(f.addr as u8, 0);
        self.asm.label(&done)?;
        Ok(())
    }

    /// **UART3/4 初始化**（task-185）：选脚（`P_SW2.S3_S`/`S4_S`）、`SxCON=10H`
    /// （模式 0 8 位 + `SxREN=1`）与**共享 Timer2** 波特率发生器（UART2/3/4 共用）。
    /// 页号/公式见 [`crate::ir::Stmt::Uart34Init`]。真板未验证 ✗。
    #[allow(clippy::too_many_arguments)]
    fn emit_uart34_init(
        &mut self,
        uart: u8,
        txd: (u8, u8),
        rxd: (u8, u8),
        s_sel: u8,
        timer: u8,
        reload: u16,
        twelve_bit: bool,
    ) -> Result<(), CgError> {
        let (con, mask) = match uart {
            3 => (regs::S3CON, 0xFD_u8), // S3_S = P_SW2.B1
            4 => (regs::S4CON, 0xFB_u8), // S4_S = P_SW2.B2
            other => {
                return Err(CgError::unsupported(
                    "UART3/4 初始化",
                    format!("只做 UART3/UART4（收到 UART{other}）"),
                ));
            }
        };
        // ① `P_SW2` 对应选择位：清 0（组 0）或置 1（组 1）——§3.1.2 印刷 p.95-96。
        self.asm.anl_direct_imm(0xBA, mask);
        if s_sel & 1 != 0 {
            self.asm.orl_direct_imm(0xBA, !mask);
        }
        // ② 引脚模式：TxD 推挽、RxD 准双向（与 UART2 同口径）。
        self.emit_port_mode(txd.0, txd.1, IoMode::PushPull)?;
        self.emit_port_mode(rxd.0, rxd.1, IoMode::QuasiBidirectional)?;
        if timer == 2 {
            // ③ `SxCON = 0x10`：SxSM0=0（模式 0，8 位）+ SxREN=1；SxTI/SxRI 复位 0。
            self.asm.mov_direct_imm(con, 0x10);
            // ④ **共享 Timer2** 波特率发生器（官方 UART3/4 例：T2L/T2H + AUXR=14H）：
            //    同 UART2 的顺序（T2R=0 → T2_C/T=0 → T2x12=（1T?1:0）→ T2H/T2L → T2R=1）。
            self.asm.anl_direct_imm(regs::AUXR, 0xEF);
            self.asm.anl_direct_imm(regs::AUXR, 0xF7);
            if twelve_bit {
                self.asm.anl_direct_imm(regs::AUXR, 0xFB); // 12T：清 T2x12（B2=0）
            } else {
                self.asm.orl_direct_imm(regs::AUXR, 0x04);
            }
            self.asm.mov_direct_imm(regs::T2H, (reload >> 8) as u8);
            self.asm.mov_direct_imm(regs::T2L, reload as u8);
            self.asm.orl_direct_imm(regs::AUXR, 0x10);
            return Ok(());
        }
        // ③ **专用 T3/T4 波特率**（task-188）：`SxCON=50H`（B6 SxSTx=1 选 T3/T4 + SxREN=1）。
        //    官方例：UART3 `S3CON=50H`+`T3L/T3H`+`T4T3M=0AH`（§16.8.6 p.587-590）；
        //    UART4 `S4CON=50H`+`T4L/T4H`+`T4T3M=0A0H`（§16.8.8 p.595-598）。
        self.asm.mov_direct_imm(con, 0x50);
        // ④ T4T3M：先停运行位并清 C/T、CLKO（T4T3M 位序见 §14.2 p.453 / §14.5.1 p.465），
        //    再置 1T（T3x12/T4x12=1），写 16 位重装（T3R/T4R=0 时写的是隐藏 RL 寄存器），
        //    最后置运行位。**T3CLKO/T4CLKO 保持 0**（不输出时钟）。
        let (run, ct, clko, x12, lo, hi) = if uart == 3 {
            (0x08u8, 0x04u8, 0x01u8, 0x02u8, regs::T3L, regs::T3H)
        } else {
            (0x80u8, 0x40u8, 0x10u8, 0x20u8, regs::T4L, regs::T4H)
        };
        self.asm.anl_direct_imm(regs::T4T3M, !run);
        self.asm.anl_direct_imm(regs::T4T3M, !ct);
        self.asm.anl_direct_imm(regs::T4T3M, !clko);
        if twelve_bit {
            // 12T：清 Tx12（T3x12=B1 / T4x12=B5；§14.2 p.453 / §14.5.1 p.465）。
            self.asm.anl_direct_imm(regs::T4T3M, !x12);
        } else {
            self.asm.orl_direct_imm(regs::T4T3M, x12);
        }
        self.asm.mov_direct_imm(lo, reload as u8);
        self.asm.mov_direct_imm(hi, (reload >> 8) as u8);
        self.asm.orl_direct_imm(regs::T4T3M, run);
        Ok(())
    }

    /// **UART3/4 非阻塞接收**（task-185）：同 UART2 的 `MOV A,SxCON` + `JNB ACC.0`、
    /// 读 `SxBUF`、`ANL SxCON,#0FEH` 清 `SxRI`。真板未验证 ✗。
    fn emit_uart34_read(&mut self, uart: u8, flag: &str, data: &str) -> Result<(), CgError> {
        let (con, buf) = match uart {
            3 => (regs::S3CON, regs::S3BUF),
            4 => (regs::S4CON, regs::S4BUF),
            other => {
                return Err(CgError::unsupported(
                    "UART3/4 接收",
                    format!("只做 UART3/UART4（收到 UART{other}）"),
                ));
            }
        };
        let f = self.place(flag)?;
        let d = self.place(data)?;
        if f.space != Space::Data || d.space != Space::Data {
            return Err(CgError::internal("UART3/4 read 的 flag/data 必须在 DATA"));
        }
        let empty = self.new_label("uart34_empty");
        let done = self.new_label("uart34_done");
        self.asm.mov_a_direct(con);
        self.asm.jnb(crate::regs::ACC_BIT0, &empty);
        self.asm.mov_a_direct(buf);
        self.asm.mov_direct_a(d.addr as u8);
        self.asm.anl_direct_imm(con, 0xFE); // 软件清 SxRI
        self.asm.mov_direct_imm(f.addr as u8, 1);
        self.asm.sjmp(&done);
        self.asm.label(&empty)?;
        self.asm.mov_direct_imm(f.addr as u8, 0);
        self.asm.label(&done)?;
        Ok(())
    }

    fn emit_uart1_init(&mut self, baud: u32, twelve_bit: bool) -> Result<(), CgError> {
        if baud == 0 {
            return Err(CgError::unsupported("UART 波特率", "波特率不能是 0"));
        }
        let clock = u64::from(self.clock_hz);
        let baud64 = u64::from(baud);
        // SMOD = 1。
        //   * 1T：baud = 2^SMOD×SYSclk/(32×(256−reload)) ⇒ div = round(SYSclk/(16×baud))；
        //   * 12T：baud = 2^SMOD×SYSclk/(12×32×(256−reload)) ⇒ div = round(SYSclk/(192×baud))
        //     （手册 §16.3.6 表「定时器1 模式2 / 12T」行；印刷 p.555 / 22 MB 副本 PDF 页 577）。
        let div = if twelve_bit {
            (clock + baud64 * 96) / (baud64 * 192)
        } else {
            (clock + baud64 * 8) / (baud64 * 16)
        };
        if div == 0 || div > 255 {
            return Err(CgError::unsupported(
                "UART 波特率",
                format!(
                    "{} Hz / ({} × {baud}) = {div}，不在 1..=255（Timer1 模式 2 是 8 位重装）；\
                     换更低的时钟或更高的波特率",
                    self.clock_hz,
                    if twelve_bit { "192" } else { "16" }
                ),
            ));
        }
        let reload = (256 - div) as u8;
        let actual = if twelve_bit {
            clock / (192 * div)
        } else {
            clock / (16 * div)
        };
        let err_ppm = (i128::from(actual) - i128::from(baud))
            .unsigned_abs()
            .saturating_mul(1_000_000)
            / u128::from(baud);
        if err_ppm > 20_000 {
            return Err(CgError::unsupported(
                "UART 波特率误差",
                format!(
                    "{actual} Bd 与目标 {baud} Bd 相差 {err_ppm} ppm，超过 2%；\
                     换一个能被 {baud} 整除的时钟（例如 11.0592/22.1184 MHz）"
                ),
            ));
        }
        self.notes.push(format!(
            "UART1 轮询模式 1：SCON=50H，T1 模式 2（8 位自动重装）+ {} + SMOD=1，\
             TH1=TL1={reload:02X}H，实际 {actual} Bd（{err_ppm} ppm）；\
             AUXR.T1x12={}、S1ST2=0（22 MB 副本 §16.3.6 p.555 的 Timer1 模式 2 表\
             [1T 与 12T 两行]、§16.3.3 p.552 的 SMOD；72 MB 全本同表 §18.3.10 p.1275）",
            if twelve_bit { "12T" } else { "1T" },
            if twelve_bit {
                "0（12T）"
            } else {
                "1（1T）"
            }
        ));
        self.notes.push(
            "UART1 引脚：显式 `MOV P_SW1,#00H` 把 S1_S 写成 00 ⇒ RxD=P3.0、TxD=P3.1。\
             **不能依赖复位值**：手册 §3.1.1（印刷 p.95）把 P_SW1 的复位值写作 `nnxx,000x`，\
             而图例（印刷 p.323）说 `n` = 初始值与 **ISP 下载时的硬件选项**有关；\
             §18.1（印刷 p.1267）同一张 S1_S 表（00=P3.0/P3.1、01=P3.6/P3.7、\
             10=P1.6/P1.7、11=P4.3/P4.4）。P3.1 同时显式设成推挽（M1:M0=01，\
             §10 p.324 的四种模式、§10.1 p.325 的 P3M1/P3M0 复位值 1111,1100），\
             不依赖 USB-ISP 引导程序留下的端口状态"
                .to_string(),
        );
        self.notes.push(format!(
            "UART1 每字节等 TI 是**有界**的：最多 {} 圈 `JNB`+`DJNZ` ≈ {} µs（4 个字节时间）；\
             超时后清 TI 继续，不会把程序卡在 `JNB TI,$` 上",
            self.uart_wait_count(1),
            u64::from(self.uart_wait_count(1)) * 4 * 1_000_000 / u64::from(self.clock_hz)
        ));
        self.emit_uart1_pins();
        self.asm.mov_direct_imm(regs::SCON, 0x50);
        self.asm.anl_direct_imm(regs::TMOD, 0x0F);
        self.asm.orl_direct_imm(regs::TMOD, 0x20);
        // SMOD=1：PCON.7（PCON 不可位寻址，用 ORL direct,#imm）。
        self.asm.orl_direct_imm(regs::PCON, 0x80);
        if twelve_bit {
            // 12T：清 T1x12（B6=0）与 S1ST2（B0=0）⇒ 一条 `ANL AUXR,#0BEH`（两位一起清）。
            self.asm.anl_direct_imm(regs::AUXR, 0xBE);
        } else {
            self.asm.anl_direct_imm(regs::AUXR, 0xFE);
            self.asm.orl_direct_imm(regs::AUXR, 0x40);
        }
        self.asm.mov_direct_imm(regs::TH1, reload);
        self.asm.mov_direct_imm(regs::TL1, reload);
        self.asm.setb(regs::TR1_BIT);
        Ok(())
    }

    /// **UART1 功能脚（P3.0=RxD / P3.1=TxD）+ 引脚模式**——模式 1/0/2 共用（task-254 抽出）。
    ///
    /// **先把功能脚钉死**：S1_S 的复位值与 ISP 硬件选项有关（§3.1.1 印刷 p.95 + 图例 p.323），
    /// 不写就可能把 TX 留在 P3.7 / P1.7 / P4.4 上（真板症状：P3.1 恒高、一个字节都没有）。
    /// TxD = P3.1：先清掉 P3.0/P3.1 的 M1/M0（不管 ISP 引导程序留下什么），再把 P3.1 设成推挽
    /// （M1:M0 = 01）；P3.0 留在准双向（M1:M0 = 00）做 RxD（模式 0 收发都走 P3.0 的数据口，
    /// 准双向能出能入；手册 §16.3.5 印刷 p.552「RxD 为串行通讯的数据口」）。
    fn emit_uart1_pins(&mut self) {
        self.asm.mov_direct_imm(regs::P_SW1, 0x00);
        self.asm.anl_direct_imm(regs::P3M1, 0xFC);
        self.asm.anl_direct_imm(regs::P3M0, 0xFC);
        self.asm.orl_direct_imm(regs::P3M0, 0x02);
    }

    /// **UART1 模式 0 / 模式 2：固定波特率（不占用定时器）**（task-254）。
    ///
    /// * **模式 0**（同步移位寄存器）：`SCON = 10H`（SM0:SM1=00 + REN=1），帧长 8 位、低位在先、无起始/停止位；**数据从 RxD(P3.0) 出入、同步移位脉冲从 TxD(P3.1) 输出**（方向与模式 1 相反！§16.3.5 印刷 p.552）；波特率固定 `SYSclk/12`——显式清 `AUXR.UART_M0x6`（B5；位表 §16.2 印刷 p.550、§16.3.4 p.552；复位值本是 0，但 ISP 引导程序会留下状态）；模式 0 要求 `SM2=0`（§16.3.1 p.551）——`SCON=10H` 已满足；TB8/RB8 不用（同页）。
    /// * **模式 2**（9 位 UART）：`SCON = 90H`（SM0=1/SM1=0 + REN=1），11 位帧 = 1 起始 + 8 数据 + 1 可编程位 + 1 停止；波特率固定 `SYSclk/64`——显式清 `PCON.SMOD`（B7）；`SMOD` 位表见 §16.2 p.550 与 §16.3.3 p.552（复位 0，但不依赖它）。
    ///
    /// 两条路径都**不动 Timer1**（`TMOD`/`TH1`/`TL1`/`TR1`）：手册原文「由于波特率固定为 SYSclk/12 或 SYSclk/2，无需定时器提供，直接由单片机的时钟作为同步移位脉冲」（§16.3.5 印刷 p.553）。`TI`/`RI` 语义与其它模式相同（模式 0 在「第 8 位结束」置位，§16.3.1 p.551）⇒ 写/读路径复用 `emit_uart_byte_from_a`/`emit_uart_read`。
    ///
    /// **如实记录 ✗**：§16.8 **没有**模式 0/2 的官方例程——16.8.2/16.8.3 标题里的「模式 0/2」指**定时器 1** 的工作模式、两例 `SCON` 都是 `50H`（UART 模式 1）；本函数只按 §16.3.5/§16.3.7 正文写。真板未验证 ✗。
    fn emit_uart1_fixed_init(&mut self, mode: u8) -> Result<(), CgError> {
        self.emit_uart1_pins();
        match mode {
            0 => {
                self.asm.mov_direct_imm(regs::SCON, 0x10);
                // UART_M0x6 = AUXR.B5 ⇒ 0（SYSclk/12）；同时清 S1ST2=B0（只影响模式 1，一并定死）。
                self.asm.anl_direct_imm(regs::AUXR, 0xDE);
                self.notes.push(
                    "UART1 模式 0（同步移位寄存器，固定 SYSclk/12）：SCON=10H（SM0:SM1=00 + REN=1）、AUXR.UART_M0x6=0（B5，ANL AUXR,#0DEH）；**数据从 RxD(P3.0) 出入、同步移位脉冲从 TxD(P3.1) 输出**（方向与模式 1 相反！）；不占用定时器（§16.3.5 印刷 p.552-553）"
                        .to_string(),
                );
            }
            2 => {
                self.asm.mov_direct_imm(regs::SCON, 0x90);
                // SMOD = PCON.B7 ⇒ 0（SYSclk/64）；PCON 不可位寻址 ⇒ ANL direct,#imm。
                self.asm.anl_direct_imm(regs::PCON, 0x7F);
                self.notes.push(
                    "UART1 模式 2（9 位 UART，固定 SYSclk/64）：SCON=90H（SM0=1/SM1=0 + REN=1）、PCON.SMOD=0（B7，ANL PCON,#7FH）；11 位帧、不占用定时器（§16.3.7 印刷 p.556）"
                        .to_string(),
                );
            }
            m => {
                return Err(CgError::unsupported(
                    "UART1 工作模式",
                    format!("模式 {m} 未实现（只做 1 = 可变波特率、0/2 = 固定波特率）"),
                ));
            }
        }
        Ok(())
    }

    fn emit_timer0_init(&mut self, t: &Timer0) -> Result<(), CgError> {
        if t.period_us == 0 {
            return Err(CgError::unsupported("every 周期", "周期不能是 0"));
        }
        let ticks = u64::from(self.clock_hz) * u64::from(t.period_us) / 1_000_000;
        if ticks == 0 || ticks > 65_536 {
            let max_us = 65_536u64 * 1_000_000 / u64::from(self.clock_hz);
            return Err(CgError::unsupported(
                "every 周期",
                format!(
                    "{} Hz 下 {} µs = {ticks} 个 1T 计数，超出 16 位定时器（1..=65536）；\
                     这个时钟的硬件单次上限是 {max_us} µs（约 {:.2} ms）。长周期请在 body 里\
                     用 u16 计数器做软件分频（例如 2 ms × 250 = 0.5 s）",
                    self.clock_hz,
                    t.period_us,
                    max_us as f64 / 1000.0
                ),
            ));
        }
        let reload = (65_536 - ticks) as u16;
        let [hi, lo] = reload.to_be_bytes();
        self.notes.push(format!(
            "Timer0 模式 0（16 位自动重装）+ 1T：重装数 {reload:04X}H（{} 个计数 @ {} Hz），\
             向量 000BH（手册 §16 p.1146-1148、§10.1 p.833）",
            ticks, self.clock_hz
        ));
        self.asm.anl_direct_imm(regs::TMOD, 0xF0);
        self.asm.orl_direct_imm(regs::AUXR, 0x80);
        self.asm.mov_direct_imm(regs::TH0, hi);
        self.asm.mov_direct_imm(regs::TL0, lo);
        self.asm.setb(regs::TR0_BIT);
        self.asm.setb(regs::ET0_BIT);
        self.asm.setb(regs::EA_BIT);
        Ok(())
    }
}
