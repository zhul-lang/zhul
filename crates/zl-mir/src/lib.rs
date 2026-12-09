//! zl-mir —— 目标无关 IR 与降级（[`spec/language-semantics.md`](../../spec/language-semantics.md)）。
//!
//! 输入是 CST + [`zl_hir::Analysis`]（类型表），输出是 [`ir::Program`]。
//! P1b 覆盖的构造：`const` / `state`（标量）/ `periph` / `fn` / `every`；
//! 其余构造报 `E8002`（**后端尚不支持**），不做"悄悄生成错代码"的事。
//!
//! [`spec/language-semantics.md`]: ../../spec/language-semantics.md

pub mod ir;

use std::collections::HashMap;

use zl_diag::Diagnostic;
use zl_hir::Analysis;
use zl_syntax::{Cst, NodeId, SyntaxKind as K, parse_int_literal};
use zl_text::{FileId, Span};

pub use ir::{
    Arm, BinOp, Const, ConstDef, DbgArg, DbgStmt, EventHandler, Expr, Fake, Fn, Init, Irq, Periph,
    Program, PwmCaptureCfg, PwmPairCarrier, PwmPairFault, PwmPairSync, RecordDef, StallHandler,
    StateField, Stmt, Target, Task, Ty, UnOp, UnionDef, VariantDef,
};

/// 降级结果。
#[derive(Debug, Clone, Default)]
pub struct Lowered {
    /// 目标无关程序。
    pub program: Program,
    /// 诊断（不支持/无法降级）。
    pub diagnostics: Vec<Diagnostic>,
}

/// 测试替身的注入数据（`FakeUart(rx = …)`）解析结果 —— 三态，缺一不可：
/// 空脚本是**正确语义**（`FakeGpio()` / `FakeUart()` 本来就没有注入数据），
/// 解析失败必须能跟它分开，否则又退回"静默 0 长度"。
#[derive(Debug, Clone)]
enum ScriptArg {
    /// 没给注入数据。
    Absent,
    /// 解析成功（字节 / 读数序列）。
    Ints(Vec<i32>),
    /// 给了，但解析不了 —— 调用方必须点名报错（理由在这里）。
    Bad(String),
    /// 写成了一个名字（`rx = S_GGA`）：待调用方按常量表解析。
    Name(Vec<String>),
}

/// 把已通过类型检查的文件降级为目标无关 IR。
/// **`Pwm(align = 2)` 的内部初始化注入**（task-162）：在 `main` 开头插一条 MIR 内部
/// `center` 语句（用户语法写不出它；`align` 缺省/1 时不注入 ⇒ 旧程序产物逐字节不变）。
///
/// 8051 在 `pwm_setup` 里消费（`CR1.CMS=01` + 中心对齐 PSCR）；C/AVR/Xtensa 走各自的
/// "未知方法"路径 ⇒ `E8002` 点名（方法名自带 `center（中心对齐 align=2）`，报告里贴实际文案）。
fn inject_center_stmts(program: &mut Program, handles: &[(String, u32)]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|(h, a)| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                // 方法名带可读说明：其它后端的"未知方法"诊断里会原样出现
                // "center（中心对齐 align=3）" 这类文案，满足"必须点名中心对齐/align"的要求。
                method: format!("center（中心对齐 align={a}）"),
                // 模式号作为内部参数传给 8051：align 2/3/4 ⇒ CMS=01/10/11。
                args: vec![Expr::Const(Const::Int(i128::from(*a)), Ty::U32)],
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`I2c(addr_bits = 10)` 的内部初始化注入**（task-178）：在 `main` 开头插一条 MIR 内部
/// `i2c10（10 位地址 addr_bits=10）` 语句（用户语法写不出；缺省/7 不注入）。8051 预扫描置位后
/// 走 10 位地址阶段；其它后端按未知方法 E8002 点名（C 不会生成 undefined symbol）。
fn inject_i2c10_stmts(program: &mut Program, handles: &[String]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|h| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: "i2c10（10 位地址 addr_bits=10）".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Uart(baud_timer = 3|4)` 的内部标记注入**（task-188）：在 `main` 开头插一条 MIR 内部
/// `uart_baud_timer（专用波特率定时器 = N）` 语句（用户语法写不出；缺省/2 不注入）。
/// 8051 预扫描识别后走专用 T3/T4 初始化；其它后端按未知方法 E8002 点名。
fn inject_uart_timer_stmts(program: &mut Program, handles: &[(String, u32)]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|(h, timer)| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: format!("uart_baud_timer（专用波特率定时器 = {timer}）"),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Uart(baud_12t = true)` 的内部标记注入**（task-243）：在 `main` 开头插一条 MIR 内部
/// `uart_12t（12T 波特率模式）` 语句（用户语法写不出；缺省/false 不注入）。
/// 8051 预扫描后按 12T 行重算 Timer1 重装值并清 `AUXR.T1x12`；其它后端按未知方法 E8002 点名。
fn inject_uart_12t_stmts(program: &mut Program, handles: &[String]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|h| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: "uart_12t（12T 波特率模式）".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Uart(mode = 0|2)` 的内部标记注入**（task-254）：在 `main` 开头插一条 MIR 内部
/// `uart_mode0（模式0固定波特率）` / `uart_mode2（模式2固定波特率）` 语句（用户语法写不出；
/// 缺省/模式 1 不注入）。8051 预扫描后按固定波特率模式写 `SCON`（模式 0/2 不占用定时器）；
/// 其它后端按未知方法 E8002 点名。
fn inject_uart_mode_stmts(program: &mut Program, modes: &[(String, u32)]) {
    if modes.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = modes
        .iter()
        .map(|(h, m)| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: if *m == 0 {
                    "uart_mode0（模式0固定波特率）".to_string()
                } else {
                    "uart_mode2（模式2固定波特率）".to_string()
                },
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Adc(trigger = Pwm)` 的内部标记注入**（task-191）：在 `main` 开头插一条 MIR 内部
/// `adc_trigger（PWM 实时触发 ADC）` 语句（用户语法写不出；缺省/`None` 不注入）。8051 预扫描
/// 识别后生成 `ADC_EPWMT` + `PWMA_CR2.MMSA=010`；其它后端按未知方法 E8002 点名。
fn inject_adc_trigger_stmts(program: &mut Program, handles: &[(String, String)]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|(h, marker)| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: marker.clone(),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Uart(rx_interrupt = true)` 的内部标记注入**（task-199）：在 `main` 开头插一条 MIR 内部
/// `uart_rx_isr（UART1 接收中断）` 语句（用户语法写不出；缺省/false 不注入）。8051 预扫描
/// 识别后生成真 ISR + 环形缓冲；其它后端按未知方法 E8002 点名。
fn inject_uart_rx_isr_stmts(program: &mut Program, handles: &[String]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|h| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: "uart_rx_isr（UART1 接收中断）".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Uart(tx_interrupt = true)` 的内部标记注入**（task-209）：在 `main` 开头插内部语句
/// `uart_tx_isr（UARTx 发送中断）`（用户语法写不出；handle 字段携带实例身份）。
/// 8051 预扫描识别后生成共用向量的 RI/TI 双路 ISR + 32 B 环形发送队列；其它后端 E8002。
fn inject_uart_tx_isr_stmts(program: &mut Program, handles: &[String]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|h| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: "uart_tx_isr（UARTx 发送中断）".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Adc(irq = true)` 的内部标记注入**（task-219b）：在 `main` 开头插一条 MIR 内部语句
/// `adc_irq（ADC 中断采样）`（用户语法写不出；缺省/false 不注入）。8051 预扫描识别后生成
/// ADC 完成中断 ISR（向量 002BH、`IE.B5=EADC`）+ 隐藏结果槽；其它后端按未知方法 E8002 点名。
fn inject_adc_irq_stmts(program: &mut Program, handles: &[String]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|h| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: "adc_irq（ADC 中断采样）".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Adc(irq_priority = N)` 的内部标记注入**（task-219b 续）：在 `main` 开头插内部语句
/// `adc_irq_priority（中断优先级 = N）`（用户语法写不出）。8051 预扫描后写 `IP/IPH.B5`
///（PADC/PADCH，§12.4 印刷 p.375）；其它后端按未知方法 E8002 点名。
fn inject_adc_irq_prio_stmts(program: &mut Program, handles: &[(String, u8)]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|(h, p)| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: format!("adc_irq_priority（中断优先级 = {p}）"),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Pwm(irq = true)` 的内部标记注入**（task-219b 收尾）：在 `main` 开头插内部语句
/// `pwm_irq（PWM 更新中断）`（用户语法写不出）。8051 预扫描后生成 PWMA 更新中断 ISR
///（向量 00D3H、`PWMA_IER.UIE`）+ 32 位隐藏计数；其它后端按未知方法 E8002 点名。
fn inject_pwm_irq_stmts(program: &mut Program, handles: &[String]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|h| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: "pwm_irq（PWM 更新中断）".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Pwm(cc_irq = true)` 的内部标记注入**（task-257）：在 `main` 开头插内部语句
/// `pwm_cc_irq（PWM 比较中断）`（用户语法写不出）。8051 预扫描后按该句柄所在通道置
/// `PWMA_IER` 的 `CCxIE` + 合成比较中断 ISR（与更新中断共用向量 00D3H 和同一个计数）；
/// 其它后端按未知方法 E8002 点名。
fn inject_pwm_cc_irq_stmts(program: &mut Program, handles: &[String]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|h| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: "pwm_cc_irq（PWM 比较中断）".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// **`Pwm(irq_priority = N)` 的内部标记注入**（task-219b 收尾续）：在 `main` 开头插内部语句
/// `pwm_irq_priority（中断优先级 = N）`（用户语法写不出）。8051 预扫描后写 `IP2/IP2H` 的
/// **PPWMA/PPWMAH（B2）**（§12.4.3 印刷 p.386）；其它后端按未知方法 E8002 点名。
fn inject_pwm_irq_prio_stmts(program: &mut Program, handles: &[(String, u8)]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|(h, p)| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: format!("pwm_irq_priority（中断优先级 = {p}）"),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

fn inject_uart_prio_stmts(program: &mut Program, handles: &[(String, u32)]) {
    if handles.is_empty() {
        return;
    }
    let Some(main) = program.fns.iter_mut().find(|f| f.name == "main") else {
        return;
    };
    let stmts: Vec<Stmt> = handles
        .iter()
        .map(|(h, p)| {
            Stmt::Expr(Expr::Periph {
                handle: h.clone(),
                kind: None,
                fake: None,
                method: format!("uart_irq_priority（中断优先级 = {p}）"),
                args: Vec::new(),
                ret: Ty::Void,
            })
        })
        .collect();
    main.body.splice(0..0, stmts);
}

/// 把**单个模块**降级成目标程序（测试/单模块工具用；真实构建走 [`lower_units`]）。
pub fn lower(src: &str, cst: &Cst, hir: &Analysis) -> Lowered {
    let mut l = Lowerer {
        src,
        cst,
        hir,
        out: Program::default(),
        diagnostics: Vec::new(),
        scopes: Vec::new(),
        fake_binds: Vec::new(),
        ret: Ty::Void,
        task_seq: 0,
        prefix: String::new(),
        imports: HashMap::new(),
        pins: HashMap::new(),
        readonly_params: std::collections::HashSet::new(),
        handle_params: std::collections::HashMap::new(),
        handle_locals: std::collections::HashMap::new(),
        pwm_center: Vec::new(),
        i2c10: Vec::new(),
        uart_baud_timer: Vec::new(),
        uart_12t: Vec::new(),
        uart_mode: Vec::new(),
        adc_trigger: Vec::new(),
        uart_rx_isr: Vec::new(),
        uart_tx_isr: Vec::new(),
        adc_irq: Vec::new(),
        adc_irq_prio: Vec::new(),
        pwm_irq: Vec::new(),
        pwm_cc_irq: Vec::new(),
        pwm_irq_prio: Vec::new(),
        uart_irq_prio: Vec::new(),
        inout_params: std::collections::HashSet::new(),
        debug_bindings: &[],
        debug: true,
    };
    l.run_root();
    // **`Pwm(align = 2)`：在 `main` 开头合成内部 `center` 初始化语句**（task-162）。
    inject_center_stmts(&mut l.out, &l.pwm_center);
    // **`I2c(addr_bits = 10)`：`main` 开头注入内部 `i2c10` 初始化语句**（task-178）。
    inject_i2c10_stmts(&mut l.out, &l.i2c10);
    inject_uart_timer_stmts(&mut l.out, &l.uart_baud_timer);
    inject_uart_12t_stmts(&mut l.out, &l.uart_12t);
    inject_uart_mode_stmts(&mut l.out, &l.uart_mode);
    inject_adc_trigger_stmts(&mut l.out, &l.adc_trigger);
    inject_uart_rx_isr_stmts(&mut l.out, &l.uart_rx_isr);
    inject_uart_tx_isr_stmts(&mut l.out, &l.uart_tx_isr);
    inject_adc_irq_stmts(&mut l.out, &l.adc_irq);
    inject_adc_irq_prio_stmts(&mut l.out, &l.adc_irq_prio);
    inject_pwm_irq_stmts(&mut l.out, &l.pwm_irq);
    inject_pwm_cc_irq_stmts(&mut l.out, &l.pwm_cc_irq);
    inject_pwm_irq_prio_stmts(&mut l.out, &l.pwm_irq_prio);
    inject_uart_prio_stmts(&mut l.out, &l.uart_irq_prio);
    Lowered {
        program: l.out,
        diagnostics: l.diagnostics,
    }
}

struct Lowerer<'a> {
    src: &'a str,
    cst: &'a Cst,
    hir: &'a Analysis,
    out: Program,
    diagnostics: Vec<Diagnostic>,
    scopes: Vec<HashMap<String, Ty>>,
    /// 当前作用域里"哪个外设被 bind 成了哪个替身"（与 `scopes` **同步 push/pop**）。
    ///
    /// 为什么 MIR 也要知道：方法签名是按**能力族**查的（`Gpio` 没有 `writes`）。
    /// 只有知道"这个句柄此刻是替身"，`led1.writes()` 才能解析到 `FakeGpio` 的方法，
    /// 否则会退回"未知调用"——那就是**静默生成错代码**（实测生成过常量 0）。
    fake_binds: Vec<HashMap<String, String>>,
    ret: Ty,
    task_seq: usize,
    /// C 符号前缀（所属模块；根模块为空串）。
    prefix: String,
    /// 别名 → 被导入模块的前缀。
    imports: HashMap<String, String>,
    /// 引脚绑定：periph 名 → （端口, 位, 低电平有效）。
    pins: HashMap<String, PinTuple>,
    /// `inout` 形参的名字（可写引用）。
    inout_params: std::collections::HashSet<String>,
    /// 句柄形参：名字 → 外设种类路径（`Gpio.Output`）。
    ///
    /// 句柄在运行期只是一个值，但**方法签名要按种类查**，所以种类得记着。
    handle_params: std::collections::HashMap<String, String>,
    /// **局部句柄变量**：`let x = pick()`（`fn pick() -> Gpio.Output`）之后 `x` 也是句柄 ——
    /// 名字 → 外设种类路径（从 HIR 的类型表取）。与形参同一套方法解析，只是 C 侧是局部变量。
    handle_locals: std::collections::HashMap<String, String>,
    /// `Pwm(align = 2/3/4)` 的 `(外设名, align 值)`：降级末尾在 `main` 开头合成内部
    /// `center` 初始化语句（不新增 `Periph` 字段，避免破坏所有后端的既有字面量；其它后端
    /// 按未知方法 E8002 点名）。`align` 2/3/4 分别映射 `CMS=01/10/11`（§22.7.4 p.811-812）。
    pwm_center: Vec<(String, u32)>,
    /// `I2c(addr_bits = 10)` 的外设句柄（qualified 名）：10 位地址由各后端点名/实现；
    /// `lower()` 末尾在 `main` 开头注入内部 `i2c10` 初始化语句（用户语法写不出）。
    i2c10: Vec<String>,
    /// `Uart(baud_timer = 3|4)` 的（qualified handle, 定时器号）：专用 T3/T4 方案。
    /// `lower()` 末尾在 `main` 开头注入内部标记 `uart_baud_timer（专用波特率定时器 = N）`；
    /// 8051 预扫描识别（用户语法写不出），其它后端按未知方法 E8002 点名。
    uart_baud_timer: Vec<(String, u32)>,
    /// **`Uart(baud_12t = true)` 的句柄**（task-243）：MIR 注入内部标记 `uart_12t（12T 波特率模式）`；
    /// 8051 据此改走 12T 行（UART1 清 `AUXR.T1x12`），其它后端按未知方法 E8002。
    uart_12t: Vec<String>,
    /// **`Uart(mode = 0|2)` 的（qualified handle, 模式号）**（task-254）：模式 0/2 是**固定波特率**
    /// （`SCON` 的模式位 + 系统时钟分频，**不占用定时器**）；`lower()` 末尾在 `main` 开头注入
    /// 内部标记 `uart_mode0（…）/uart_mode2（…）`，8051 预扫描识别（只做 UART1），其它后端 E8002。
    uart_mode: Vec<(String, u32)>,
    /// `Adc(trigger = Pwm)` 的（qualified handle）：PWM 实时触发 ADC（`ADC_EPWMT`）。
    /// `lower()` 末尾在 `main` 开头注入内部标记 `adc_trigger（PWM 实时触发 ADC）`；
    /// 8051 预扫描识别（用户语法写不出），其它后端按未知方法 E8002 点名。
    adc_trigger: Vec<(String, String)>,
    /// `Uart(rx_interrupt = true)` 的（qualified handle）：UART1 接收中断 ISR（环形缓冲）。
    /// `lower()` 末尾在 `main` 开头注入内部标记 `uart_rx_isr（UART1 接收中断）`；
    /// 8051 预扫描识别（用户语法写不出），其它后端按未知方法 E8002 点名。
    uart_rx_isr: Vec<String>,
    /// `Uart(tx_interrupt = true)` 的（qualified handle）：TI 发送完成中断（共用向量）。
    uart_tx_isr: Vec<String>,
    /// `Adc(irq = true)`：MIR 注入的内部标记（task-219b）——8051 预扫描后生成 ADC 完成
    /// 中断 ISR（向量 002BH）+ 隐藏结果槽；其它后端未知方法 ⇒ E8002。
    adc_irq: Vec<String>,
    /// `Adc(irq_priority = 1..=3)`：ADC 完成中断的静态优先级（task-219b 续）。
    adc_irq_prio: Vec<(String, u8)>,
    /// `Pwm(irq = true)`：PWM 更新中断（task-219b 收尾）。
    pwm_irq: Vec<String>,
    /// **`Pwm(cc_irq = true)` 的句柄**（task-257）：PWMA 比较中断（按句柄所在通道的 CCxIF）。
    /// MIR 注入内部标记 `pwm_cc_irq（PWM 比较中断）`；与 `irq` 互斥（共用向量 00D3H + 同一计数）。
    pwm_cc_irq: Vec<String>,
    /// `Pwm(irq_priority = 1..=3)`：PWM 更新中断的静态优先级（task-219b 收尾续）。
    pwm_irq_prio: Vec<(String, u8)>,
    /// `Uart(irq_priority = 1..=3)` 的（qualified handle, 优先级）。
    uart_irq_prio: Vec<(String, u32)>,
    /// **只读形参**的名字（数组形参）。
    ///
    /// 只读是关键：正因为被调方写不了，才不需要别名分析；
    /// 写了就报错并说清「要写请等 inout」。
    readonly_params: std::collections::HashSet<String>,
    /// 调试打印绑定（来自 HIR）：`Dbg` 外设名 → （串口外设名, 是否本模块局部）。
    debug_bindings: &'a [(String, String, bool)],
    /// debug 档吗；为假时 `Stmt::Dbg` 不产生（release 整段剔除）。
    debug: bool,
}

impl<'a> Lowerer<'a> {
    // ── 小工具 ──────────────────────────────────────────────────────────

    fn span(&self, node: NodeId) -> Span {
        self.cst.span(node)
    }

    fn token_text(&self, node: NodeId, kind: K) -> Option<&'a str> {
        self.cst
            .token_children(node)
            .find(|t| t.kind == kind)
            .map(|t| t.text(self.src))
    }

    /// 路径 → 常量在 IR 里的全名。
    ///
    /// 一处实现、两处使用（`name()` 的常量引用与注入数据里的 `const` 数组）：
    /// 本模块的裸名加本模块前缀；导入包的 `alias.NAME` 经别名换成对方的符号前缀。
    /// 各写一遍的下场是"常量声明处认得、注入处认不得" —— 于是同一个常量在
    /// `console.feed(X)` 里能用、在 `FakeUart(rx = X)` 里静默变成 0 长度。
    fn const_qualified(&self, path: &[&str]) -> Option<String> {
        // `alias.NAME` 只认真的导入别名（否则退回"跨模块引用"那条诊断）；
        // 其余一律是本模块的裸名，加本模块前缀。
        if path.len() == 2 {
            return self.imports.get(path[0]).map(|p| format!("{p}{}", path[1]));
        }
        path.first()
            .map(|first| format!("{}{}", self.prefix, first))
    }

    /// 注入数据实参（`FakeUart(rx = …)` / `FakeAnalog(series = …)`）的解析结果。
    ///
    /// 为什么要有这个形状（而不是 `Option<Vec<i32>>`）：三种情况必须能分开 ——
    /// **没给**（`FakeGpio()`，空脚本是正确语义）、**给了且解析成功**、
    /// **给了但解析不了**（必须点名报错）。混用 `Option` 时"没给"与"解析失败"
    /// 都退化成空表，于是注入了一个字节都没有、测试断言在空气上而仍报"通过"。
    fn script_data(&self, node: NodeId) -> ScriptArg {
        /// 扫子树找**第一个**注入数据的来源：数组/字符串字面量，或引用 `const` 的名字。
        fn scan(cst: &zl_syntax::Cst, node: NodeId, src: &str) -> Option<ScriptArg> {
            // 字符串字面量（`FakeUart(rx = "AT\r\n")`）：按**解码后的字节**展开，与数组
            // 字面量是同一条"原始字节"语义（转义表与 UTF-8 已由 HIR 校验）。
            if let Some(t) = cst.token_children(node).find(|t| t.kind == K::Str) {
                let bytes = zl_hir::decode_str_literal(t.text(src));
                return Some(ScriptArg::Ints(
                    bytes.iter().map(|b| i32::from(*b)).collect(),
                ));
            }
            if cst.kind(node) == K::ArrayLit {
                // 元素是 `Arg → Literal` **节点**，不是直接 token —— 必须遍历整棵子树
                fn ints(cst: &zl_syntax::Cst, n: NodeId, src: &str, out: &mut Vec<i32>) -> bool {
                    for t in cst.token_children(n) {
                        if t.kind == K::Int {
                            // 复用**同一个**字面量解析器（进制与后缀的规则只有一处）
                            match parse_int_literal(t.text(src))
                                .0
                                .and_then(|v| i32::try_from(v).ok())
                            {
                                Some(v) => out.push(v),
                                None => return false,
                            }
                        }
                    }
                    for c in cst.node_children(n) {
                        if !ints(cst, c, src, out) {
                            return false;
                        }
                    }
                    true
                }
                let mut out = Vec::new();
                if !ints(cst, node, src, &mut out) {
                    return Some(ScriptArg::Bad(
                        "有个元素不是整数字面量（解析不了就报错，不许静默当 0）".to_string(),
                    ));
                }
                // 元素个数必须与"解析出来的整数个数"一致：否则 `[esp.CR, esp.LF]` 这种
                // 非字面量元素会被**静默当成空脚本**（于是注入了一个字节都没有，
                // 而测试里的 `Timeout` 断言照样过 —— 典型的"断言在空气上"）。
                let elems = cst
                    .node_children(node)
                    .filter(|c| cst.kind(*c) == K::Arg)
                    .count();
                if elems != out.len() {
                    return Some(ScriptArg::Bad(
                        "有个元素不是整数字面量（解析不了就报错，不许静默当 0）".to_string(),
                    ));
                }
                return Some(ScriptArg::Ints(out));
            }
            // `const` 数组作注入数据（`FakeUart(rx = S_GGA)`）：字面量扫描看不见名字，
            // 名字**必须是待解析的线索**而不是"没给注入数据"。以前这里直接返回
            // "空脚本" ⇒ 静默 0 长度：一个字节都收不到，`served()` 恒 0、`read()` 立刻 Empty，
            // 且**没有任何诊断**（实测）。解析留给调用方（它持有常量表与模块前缀）。
            if cst.kind(node) == K::NameRef {
                let path: Vec<&str> = cst
                    .token_children(node)
                    .filter(|t| matches!(t.kind, K::Ident | K::KwState))
                    .map(|t| t.text(src))
                    .collect();
                if !path.is_empty() {
                    return Some(ScriptArg::Name(
                        path.into_iter().map(str::to_string).collect(),
                    ));
                }
            }
            for c in cst.node_children(node) {
                if let Some(r) = scan(cst, c, src) {
                    return Some(r);
                }
            }
            None
        }
        match scan(self.cst, node, self.src) {
            None => ScriptArg::Absent,
            Some(ScriptArg::Name(path)) => self.script_from_const(&path),
            Some(other) => other,
        }
    }

    /// 注入数据只从**实参值**里取（命名参数 `rx = …` 与位置参数都认）。
    ///
    /// 不能扫整棵 `FakeUart(…)` 子树：被调名 `FakeUart` 自己就是个名字节点，
    /// 扫进来会被当成"注入数据写成了名字"⇒ 报一条莫名其妙的错。
    fn script_arg_of(&self, call: NodeId) -> ScriptArg {
        let Some(args) = self.cst.child_of_kind(call, K::ArgList) else {
            return ScriptArg::Absent;
        };
        for a in self.cst.children_of_kind(args, K::Arg) {
            let Some(value) = self.cst.node_children(a).last() else {
                continue;
            };
            match self.script_data(value) {
                ScriptArg::Absent => continue,
                other => return other,
            }
        }
        ScriptArg::Absent
    }

    /// 注入数据写成常量名（`rx = S_GGA` / `rx = gps.S_GGA`）时，把**常量表里那份**
    /// 数组初值取出来 —— 与数组字面量实参走同一条路（值、长度都来自常量本身）。
    ///
    /// 拿不到就**点名报错**，绝不退回"空脚本"。
    fn script_from_const(&self, path: &[String]) -> ScriptArg {
        let parts: Vec<&str> = path.iter().map(String::as_str).collect();
        let shown = parts.join(".");
        let Some(q) = self.const_qualified(&parts) else {
            return ScriptArg::Bad(format!(
                "`{shown}` 解析不到常量（跨模块引用要用导入别名，如 `pkg.NAME`）"
            ));
        };
        // `const RX: str = "…"`：与数组常量走同一条路，按**字节**展开。
        if let Some(bytes) = self.out.str_const_of(&q) {
            return ScriptArg::Ints(bytes.iter().map(|b| i32::from(*b)).collect());
        }
        let Some(def) = self.out.const_of(&q) else {
            return ScriptArg::Bad(format!(
                "`{shown}` 不是常量：注入数据只能是整数字面量数组、字符串字面量或 `const` 常量"
            ));
        };
        let Some(elems) = def.value.elems() else {
            return ScriptArg::Bad(format!(
                "`{shown}` 不是数组常量（注入数据要 `u8[N]` 数组常量，实际是标量）"
            ));
        };
        let mut out = Vec::with_capacity(elems.len());
        for (i, e) in elems.iter().enumerate() {
            match e {
                Init::Scalar(Const::Int(v)) => match i32::try_from(*v) {
                    Ok(v) => out.push(v),
                    Err(_) => {
                        return ScriptArg::Bad(format!(
                            "数组常量 `{shown}` 的第 {} 个元素 {v} 超出 i32",
                            i + 1
                        ));
                    }
                },
                _ => {
                    return ScriptArg::Bad(format!(
                        "数组常量 `{shown}` 的第 {} 个元素不是整数常量",
                        i + 1
                    ));
                }
            }
        }
        ScriptArg::Ints(out)
    }

    /// 名字是**类型名**时给出"该怎么写"的提示（`S.n` → `state.n`）。
    ///
    /// 一处实现、多处使用：读路径与赋值路径都要给同一句话，否则用户在不同位置
    /// 看到不同措辞，还得自己拼出真因。
    ///
    /// **主站点在 HIR**（`name_ty` 里报 `E2001` + `note`）：那里是 `zl check` 与编辑器的路径，
    /// 而这条规则本来就与后端无关。改措辞时**改 HIR 那处**；这里只是生成阶段的兜底，
    /// 正常走不到（HIR 已经报错就不会进代码生成）。
    fn type_name_hint(&self, first: &str) -> Option<String> {
        let is_type = self.out.records.iter().any(|r| r.name == first)
            || self.out.unions.iter().any(|u| u.name == first)
            || self.out.state_type_name.as_deref() == Some(first);
        if !is_type {
            return None;
        }
        Some(format!(
            "`{first}` 是**类型名**，不能这样取字段：状态字段请写 `state.<字段>`；             若它是个局部值，先 `let x: {first} = …` 再用 `x.<字段>`"
        ))
    }

    fn idents(&self, node: NodeId) -> Vec<&'a str> {
        self.cst
            .token_children(node)
            .filter(|t| t.kind == K::Ident)
            .map(|t| t.text(self.src))
            .collect()
    }

    /// `bind` 的左值路径：单名（`led`）或跨包路径（`board.led1`，task-50）。
    ///
    /// 与 HIR 的 `bind_lhs` 同一条读法：单名是裸 `Ident` token（旧形状），
    /// 路径是 `NameRef` 节点。
    fn bind_lhs(&self, st: NodeId) -> Vec<String> {
        if let Some(n) = self.cst.node_children(st).next()
            && self.cst.kind(n) == K::NameRef
        {
            return self.path_names(n).into_iter().map(str::to_string).collect();
        }
        self.idents(st)
            .into_iter()
            .filter(|n| *n != "bind")
            .map(str::to_string)
            .collect()
    }

    fn path_names(&self, node: NodeId) -> Vec<&'a str> {
        self.cst
            .token_children(node)
            .filter(|t| matches!(t.kind, K::Ident | K::KwState))
            .map(|t| t.text(self.src))
            .collect()
    }

    fn unsupported(&mut self, span: Span, what: &str) {
        self.diagnostics
            .push(Diagnostic::new("E8002").span(span).arg("what", what));
    }

    /// `Dbg` 外设名（裸名）→ 它**显式绑定**的那个串口句柄的全局名（带模块前缀）。
    ///
    /// 一处实现、三处使用（`lower_periph` 的 `debug_target`、`dbg_stmt()` 的写路径句柄、
    /// 以及 `dbg.dropped()` 的取值句柄）：三者**必须是同一个名字** —— 写路径记在一个句柄上、
    /// 计数从另一个句柄取，`dropped()` 就恒为 0（实测踩过）。
    ///
    /// 绑定的解析与校验在 HIR（`periph dbg: Dbg on console` → `debug_bindings`），
    /// 这里只做名字的**跨模块限定**：本模块的裸名加本模块前缀；导入包的 `pub periph`
    /// 加那个包的前缀。
    fn debug_target_of(&self, name: &str) -> Option<String> {
        self.debug_bindings.iter().find_map(|(n, target, local)| {
            if n != name {
                return None;
            }
            Some(if *local {
                format!("{}{}", self.prefix, target)
            } else {
                format!(
                    "{}{}",
                    self.imports
                        .get(target.as_str())
                        .cloned()
                        .unwrap_or_default(),
                    target
                )
            })
        })
    }

    /// HIR 类型 → IR 类型（联合按名字查表）。
    fn map_ty(&self, t: &zl_hir::Type) -> Option<Ty> {
        match t {
            zl_hir::Type::Union(u) => self.out.union_index(&u.name).map(Ty::Union),
            // 定长数组按（元素, 长度）查表；长度未知（`u8[]`）留给切片形参
            zl_hir::Type::Array(_, None) => None,
            other => Ty::from_hir(other),
        }
    }

    /// HIR 类型 → IR 类型，数组与联合需要登记（因此要 `&mut self`）。
    fn map_ty_mut(&mut self, t: &zl_hir::Type) -> Option<Ty> {
        match t {
            zl_hir::Type::Array(elem, Some(len)) => {
                // **递归**用 map_ty_mut：元素本身可能是记录、联合或嵌套数组
                //（用 map_ty 的话，记录元素会走到 `from_hir` 拿到 None —— `P[2]` 曾因此被拒）
                let e = self.map_ty_mut(elem)?;
                Some(self.out.intern_array(e, *len))
            }
            // 声明的联合已在 lower_unions 登记；合成联合（内建返回类型）在这里登记
            zl_hir::Type::Union(u) => Some(self.intern_union(u)),
            zl_hir::Type::Record(r) => Some(self.intern_record(r)),
            other => self.map_ty(other),
        }
    }

    /// 保证记录在表里（按名字去重）。
    fn intern_record(&mut self, r: &zl_hir::RecordTy) -> Ty {
        if let Some(i) = self.out.record_index(&r.name) {
            return Ty::Record(i as u16);
        }
        // 先登记占位，避免自引用（记录不能直接含自身，但字段类型可能互相引用）
        self.out.records.push(RecordDef {
            name: r.name.clone(),
            fields: Vec::new(),
        });
        let idx = self.out.records.len() - 1;
        let mut fields = Vec::new();
        for (fname, fty) in &r.fields {
            let t = self.map_ty_mut(fty).unwrap_or(Ty::Error);
            fields.push((fname.clone(), t));
        }
        self.out.records[idx].fields = fields;
        Ty::Record(idx as u16)
    }

    /// 保证联合在表里（按名字去重）。
    fn intern_union(&mut self, u: &zl_hir::UnionTy) -> Ty {
        if let Some(i) = self.out.union_index(&u.name) {
            return Ty::Union(i);
        }
        let mut variants = Vec::new();
        for (vn, vp) in &u.variants {
            let p = match vp {
                None => None,
                Some(t) => self.map_ty_mut(t),
            };
            variants.push(VariantDef {
                name: vn.clone(),
                payload: p,
            });
        }
        self.out.unions.push(UnionDef {
            name: u.name.clone(),
            variants,
        });
        Ty::Union((self.out.unions.len() - 1) as u16)
    }

    /// 节点类型（数组会登记到表里）。
    fn hir_ty_mut(&mut self, node: NodeId) -> Option<Ty> {
        let t = self.hir.type_of(node)?.clone();
        self.map_ty_mut(&t)
    }

    /// CST 节点在 HIR 类型表里的类型。
    fn hir_ty(&self, node: NodeId) -> Option<Ty> {
        self.hir.type_of(node).and_then(|t| self.map_ty(t))
    }

    fn require_ty(&mut self, node: NodeId, what: &str) -> Ty {
        match self.hir_ty_mut(node) {
            // 未知类型不是"不支持"：带下去由上下文决定
            Some(Ty::Error) => Ty::Error,
            Some(t) => t,
            None => {
                let desc = self
                    .hir
                    .type_of(node)
                    .map(|t| t.name())
                    .unwrap_or_else(|| what.to_string());
                let span = self.span(node);
                self.unsupported(span, &desc);
                Ty::U8
            }
        }
    }

    // ── 入口 ────────────────────────────────────────────────────────────

    /// 依赖模块：只降级常量、函数、外设与任务（`state`/事件/不变式属于应用）
    fn run_dep(&mut self) {
        let items: Vec<(K, NodeId)> = self
            .cst
            .node_children(self.cst.root())
            .map(|n| (self.cst.kind(n), n))
            .collect();
        for (kind, node) in &items {
            match kind {
                K::ConstDecl => self.lower_const(*node),
                // 依赖包的外设/引脚是**绑定能力**（HIR 的导出表可见），不占运行时句柄
                K::FnDecl => self.lower_fn(*node),
                K::EveryTask => self.lower_every(*node),
                K::AfterTask => self.lower_after(*node),
                _ => {}
            }
        }
    }

    fn run_root(&mut self) {
        let items: Vec<(K, NodeId)> = self
            .cst
            .node_children(self.cst.root())
            .map(|n| (self.cst.kind(n), n))
            .collect();
        // 联合类型先建表（C 的 typedef 与变体宏都要它）
        self.lower_unions(&items);
        // 再常量与外设（表达式里会引用）
        for (kind, node) in &items {
            match kind {
                K::ConstDecl => self.lower_const(*node),
                K::PeriphDecl | K::PinDecl => self.lower_periph(*node),
                _ => {}
            }
        }
        // 状态、函数、任务
        for (kind, node) in &items {
            match kind {
                K::StateDecl => self.lower_state(*node),
                K::FnDecl => self.lower_fn(*node),
                K::EveryTask => self.lower_every(*node),
                K::AfterTask => self.lower_after(*node),
                K::InterruptDecl => self.lower_interrupt(*node),
                K::EventDecl => self.lower_event(*node),
                K::TestDecl => self.lower_test(*node),
                K::ImportDecl | K::TypeDecl => {}
                _ => {}
            }
        }
    }

    /// 收集联合类型定义（名义类型；变体下标即 C 的判别值）。
    fn lower_unions(&mut self, items: &[(K, NodeId)]) {
        for (kind, node) in items {
            if *kind != K::TypeDecl {
                continue;
            }
            let Some(name) = self.idents(*node).first().copied() else {
                continue;
            };
            let Some(zl_hir::Type::Union(u)) = self.hir.type_of(*node) else {
                continue; // 别名 / 记录：P1c 只把联合当值用
            };
            let variants_hir = u.variants.clone();
            let mut variants = Vec::new();
            let mut ok = true;
            for (vname, payload) in &variants_hir {
                let p = match payload {
                    None => None,
                    Some(pt) => match self.map_ty(pt) {
                        Some(t) => Some(t),
                        None => {
                            let span = self.span(*node);
                            let desc = pt.name();
                            self.unsupported(span, &format!("变体 {vname} 的载荷类型 {desc}"));
                            ok = false;
                            None
                        }
                    },
                };
                variants.push(VariantDef {
                    name: vname.clone(),
                    payload: p,
                });
            }
            if ok {
                self.out.unions.push(UnionDef {
                    name: name.to_string(),
                    variants,
                });
            }
        }
    }

    fn lower_const(&mut self, node: NodeId) {
        let Some(name) = self.idents(node).first().copied() else {
            return;
        };
        let Some(value) = self.cst.node_children(node).last() else {
            return;
        };
        // 用 `hir_ty_mut`（会**登记**定长数组）：不可变版对数组走 `Ty::from_hir`，
        // 那里没有登记入口 ⇒ 数组字面量必然拿不到类型。这条是 `pub const` 数组
        // 之前报「非常量类型的常量值」的**真因**（报错文字指向"类型"，实际是没登记）。
        let ty = match self.hir_ty_mut(value) {
            Some(t) => t,
            None => {
                let span = self.span(value);
                self.unsupported(span, "非常量类型的常量值");
                return;
            }
        };
        // `const <名字>: str = …`：**不发 `ConstDef`**（C 侧的 `#define` 装不下字节序列）。
        // 把字节记进程序表，引用点（含跨模块）由 [`Lowerer::str_expr`] 登记成静态数组。
        if ty == Ty::Str {
            if let Some(bytes) = self.str_value_of(value) {
                let q = format!("{}{}", self.prefix, name);
                self.out.str_consts.push((q, bytes));
            }
            return;
        }
        // **定长数组常量**：`pub const FONT: u8[475] = [ … ]`。
        //
        // 以前这里只有标量一条路（`const_value` → `Const`），数组字面量落到
        // "非常量类型的常量值"，于是 5×7 字库只能写成 95 条 `if/else`
        // （solomon/ssd1306 被这条限制逼出来的形状）。
        // 语法**没有新造**：用的就是语言已有的数组字面量 `[a, b, c]`，
        // 类型就是已有的定长数组 `u8[N]`。
        if let Ty::Array(_) = ty {
            if let Some(v) = self.const_array_init(value, ty) {
                self.out.consts.push(ConstDef {
                    name: format!("{}{}", self.prefix, name),
                    prefix: self.prefix.clone(),
                    ty,
                    value: v,
                });
            }
            return;
        }
        match self.const_value(value) {
            Some(c) => self.out.consts.push(ConstDef {
                name: format!("{}{}", self.prefix, name),
                prefix: self.prefix.clone(),
                ty,
                value: Init::Scalar(c),
            }),
            None => {
                let span = self.span(value);
                self.unsupported(span, "非常量初始值（P1b 只支持字面量）");
            }
        }
    }

    /// 数组常量的初值：**元素个数必须与类型长度相同**，每个元素必须是编译期常量。
    ///
    /// 不合法形态一律点名（E8002 + 具体数字/下标），不静默补 0、不截断：
    /// · 个数不符 → 「数组常量的元素个数（写了 N 个，类型要求 M 个）」；
    /// · 元素非常量 → 「数组常量的第 i 个元素不是编译期常量」；
    /// · 不是数组字面量 → 「数组常量的值必须是数组字面量 `[…]`」。
    fn const_array_init(&mut self, node: NodeId, ty: Ty) -> Option<Init> {
        let Ty::Array(idx) = ty else {
            return None;
        };
        let Some(def) = self.out.array(idx) else {
            let span = self.span(node);
            self.unsupported(span, "数组常量的类型没有登记（内部错误）");
            return None;
        };
        let (elem_ty, len) = (def.elem, def.len as usize);
        if self.cst.kind(node) != K::ArrayLit {
            let span = self.span(node);
            self.unsupported(
                span,
                "数组常量的值必须是数组字面量 `[…]`（例如 `[0x7Cu8, 0x12u8]`）",
            );
            return None;
        }
        let elems: Vec<NodeId> = self
            .cst
            .children_of_kind(node, K::Arg)
            .into_iter()
            .filter_map(|a| self.cst.node_children(a).last())
            .collect();
        if elems.len() != len {
            let span = self.span(node);
            self.unsupported(
                span,
                &format!(
                    "数组常量的元素个数（写了 {} 个，类型要求 {} 个）",
                    elems.len(),
                    len
                ),
            );
            return None;
        }
        let mut out = Vec::with_capacity(elems.len());
        for (i, e) in elems.iter().enumerate() {
            let v = self.const_value(*e).or_else(|| self.const_ref_value(*e));
            match v {
                Some(c) => out.push(Init::Scalar(c)),
                None => {
                    let span = self.span(*e);
                    self.unsupported(
                        span,
                        &format!(
                            "数组常量的第 {i} 个元素不是编译期常量（元素类型 {}）",
                            elem_ty.c_name()
                        ),
                    );
                    return None;
                }
            }
        }
        Some(Init::ArrayLit(out))
    }

    /// **I²C 地址实参 vs `addr_bits` 校验**（task-178）：`u16` 地址只允许在
    /// `I2c(addr_bits = 10)` 下使用（否则其它后端可能静默截断成 u8）⇒ MIR 层 E8002 点名。
    fn check_i2c_addr_bits(&mut self, handle: &str, method: &str, args: &[Expr]) {
        // 只作用于 **I2c 族**：`Uart.write` 等也有同名 `write`（不能误伤）。
        let is_i2c = self
            .out
            .periphs
            .iter()
            .find(|p| p.name == handle)
            .and_then(|p| zl_spec::kind_of_path(&p.kind))
            .map(|k| k.family == "I2c")
            .unwrap_or(false);
        if !is_i2c || !matches!(method, "probe" | "write" | "read" | "write_read") {
            return;
        }
        let Some(first) = args.first() else {
            return;
        };
        if first.ty() != Ty::U16 {
            return;
        }
        if self.i2c10.iter().any(|h| h == handle) {
            return;
        }
        self.unsupported(
            self.span(self.cst.root()), // 下译期无精确 span：用根节点（诊断里写清外设/方法）
            &format!(
                "`{handle}.{method}(…)` 的地址实参是 `u16`，但该外设没有 `addr_bits = 10`：\
             u16 地址只允许在 10 位地址模式下使用（7 位模式请用 u8 地址）；\
             否则其它后端可能静默截断"
            ),
        );
    }

    fn lower_periph(&mut self, node: NodeId) {
        let Some(name) = self.idents(node).first().copied() else {
            return;
        };
        let kind = self
            .cst
            .node_children(node)
            .find(|n| self.cst.kind(*n) == K::NameRef)
            .map(|n| self.idents(n).join("."))
            .unwrap_or_default();
        // 引脚与极性来自绑定链（应用 → 板级包 → 芯片引脚）
        let bound = self.pins.get(name).copied();
        let pin = bound.map(|(port, bit, _, _)| (port, bit));
        // 极性：绑定链继承（板级包声明）优先，其次看本模块自己的声明
        let active_low = bound.map(|(_, _, inv, _)| inv).unwrap_or(false)
            || node_has_true_setting(self.cst, self.src, node, "active_low");
        // 开漏：绑定链继承（板级包/上游 periph 声明）优先，其次看本模块自己的声明。
        // `Gpio.OpenDrain` 种类本身也按开漏处理（cgen 里 OR 上，见 `emit_pin_table`）。
        let open_drain = bound.map(|(_, _, _, od)| od).unwrap_or(false)
            || node_has_true_setting(self.cst, self.src, node, "open_drain");
        // PWM 频率来自声明的配置参数 `Pwm(hz = 1_000)`
        let hz = node_setting_u32(self.cst, self.src, node, "hz");
        let baud = node_setting_u32(self.cst, self.src, node, "baud");
        // I²C 的速率是**符号值**（`speed = Standard | Fast`，`spec/stdlib.json` 的 I2c 配置），
        // 语言层根本没有"直接写 Hz"的入口 ⇒ 在这里把符号翻成 Hz（Standard = 100 kHz、
        // Fast = 400 kHz，见 spec/stdlib.md §4 的配置表；出处 I²C-bus Specification UM10204
        // 的两个标准档）。代码生成据此调 `zl_i2c_init_pin(…, hz)`。
        // **不猜**：没写 `speed` ⇒ `None` ⇒ 真机档初始化时点名停机（不默认一个速率）。
        let i2c_hz = node_setting_ident(self.cst, self.src, node, "speed").and_then(|w| match w {
            "Standard" => Some(100_000u32),
            "Fast" => Some(400_000u32),
            _ => None,
        });
        // SPI 的模式（`mode = 0`，CPOL/CPHA 组合）；同样没写就是 `None`
        let spi_mode = node_setting_u32(self.cst, self.src, node, "mode");
        // **ADC 的两条配置**（`spec/stdlib.json` 的 `AnalogIn.config`）：
        // `resolution_bits: u32` 与 `continuous: bool`（默认 false）。
        //
        // 以前这两条只到 HIR 就被丢掉（MIR 的 `Periph` 没有字段）⇒ 后端读不到、配置被
        // **静默忽略**。现在原样带进 MIR（`None` = 没写），由各后端按自己芯片的硬件事实
        // 判定支持范围并 `E8002` 点名：
        // * `continuous = true` 两后端都点名（连续转换要定时器/DMA/仲裁器，未取证）；
        // * `resolution_bits` 不在该芯片支持的档位里就点名（不许静默按满分辨率跑）。
        //
        // 为什么仍从 CST 读（不读 HIR）：本函数里 `hz`/`baud`/`speed`/`mode` 全是这条
        // 既有做法——HIR 的职责是**类型/名字校验**（E9210/E9211 已按 spec 的 config 表
        // 检查过名字与类型），这里只做"原样搬运"，不重复解释值。
        let resolution_bits = node_setting_u32(self.cst, self.src, node, "resolution_bits");
        let continuous = node_setting_bool(self.cst, self.src, node, "continuous");
        // **`irq: bool`（task-219b）**：ADC 完成中断采样（8051 实现；其它端点名）。
        let adc_irq = node_setting_bool(self.cst, self.src, node, "irq");
        // **`irq_priority: u32`（task-219b 续）**：ADC 完成中断的静态优先级 0..=3。
        let adc_irq_priority = node_setting_u32(self.cst, self.src, node, "irq_priority");
        // **PWM 的三条配置**（`spec/stdlib.json` 的 `Pwm.config`）：
        // `invert: bool`（默认 false）、`complementary: bool`（默认 false）、
        // `dead_time_ns: u32`（无默认值）。与上面 ADC 两条同样的道理——以前 MIR 的
        // `Periph` 没有字段 ⇒ "写了配置却被静默忽略"（链路里没有任何 ERROR/WARN）。
        // 现在原样带进 MIR（`None` = 没写），由各后端按自己芯片的事实实现或 `E8002` 点名。
        let invert = node_setting_bool(self.cst, self.src, node, "invert");
        let complementary = node_setting_bool(self.cst, self.src, node, "complementary");
        let dead_time_ns = node_setting_u32(self.cst, self.src, node, "dead_time_ns");
        // **`irq: bool`（task-219b 收尾）**：PWM 更新中断（8051 实现；其它端点名）。
        let pwm_irq = node_setting_bool(self.cst, self.src, node, "irq");
        // **`Pwm(cc_irq = bool)`**（task-257）：PWMA **比较中断**（该句柄所在通道的 CCxIF）。
        // 与更新中断 `irq` 共用向量 00D3H 与同一个计数 ⇒ 二选一；只做单路 `Pwm`。
        let pwm_cc_irq = node_setting_bool(self.cst, self.src, node, "cc_irq");
        // **`irq_priority: u32`（task-219b 收尾续）**：PWM 更新中断的静态优先级 0..=3。
        let pwm_irq_priority = node_setting_u32(self.cst, self.src, node, "irq_priority");
        // **`Pwm(align = …)`**（task-162）：1=边沿（缺省）/2=中心；其它值 E8002。
        // 不新增 `Periph` 字段：align=2 时记下句柄，`lower()` 末尾在 `main` 开头合成一条
        // 内部 `center` 初始化语句（8051 在 `pwm_setup` 里消费；其它后端按未知方法点名）。
        let align = node_setting_u32(self.cst, self.src, node, "align");
        // **`I2c(addr_bits = …)`**（task-178）：7=标准 7 位（缺省）/10=10 位地址。
        // 不新增 `Periph` 字段：addr_bits=10 时记下句柄，`lower()` 末尾在 `main` 开头注入
        // 内部 `i2c10` 语句；各后端据此实现或 E8002 点名（C/AVR/Xtensa 走未知方法）。
        let addr_bits = node_setting_u32(self.cst, self.src, node, "addr_bits");
        // **`Uart(baud_timer = …)`**（task-188）：2=共享 Timer2（缺省）/3=UART3 专用 T3/4=UART4 专用 T4。
        // 同样不新增 `Periph` 字段：≠2 时记下句柄，`lower()` 末尾注入内部标记语句；
        // 各后端据此实现或 E8002 点名（缺省/2 不注入 ⇒ 旧产物逐字节不变）。
        let baud_timer = node_setting_u32(self.cst, self.src, node, "baud_timer");
        // **`Uart(baud_12t = …)`**（task-243）：true = 12T（传统 8051 速度）；本批只对 UART1 生效
        // （Timer1 模式 2 的 12T 行）——不新增 `Periph` 字段：true 时注入内部标记语句。
        let baud_12t = node_setting_bool(self.cst, self.src, node, "baud_12t");
        // **`Uart(mode = 0|1|2)`**（task-254）：8051 UART 工作模式。1 = 模式 1（缺省，
        // 8 位 UART + 可变波特率，旧产物逐字节不变）；0 = 模式 0（同步移位寄存器，
        // **固定波特率 SYSclk/12**）；2 = 模式 2（9 位 UART，**固定波特率 SYSclk/64**）。
        // 模式 0/2 不占用定时器 ⇒ 与 `baud`/`baud_12t`/专用 `baud_timer`/接收·发送中断
        // 互斥（下面点名）。值域与互斥在这里校验（带 span）；实例限制（只做 UART1）由 8051
        // 后端按引脚判定，其它后端按未知内部标记 E8002 点名。
        let uart_mode = if zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("Uart") {
            node_setting_u32(self.cst, self.src, node, "mode")
        } else {
            None // SPI 的 `mode` 走 `spi_mode`，不在这里管
        };
        // **`Uart(rx_interrupt = …)`**（task-199）：true ⇒ UART1 接收中断 ISR（环形缓冲）。
        // 不新增 `Periph` 字段：true 时注入内部标记；其它后端按未知方法 E8002 点名。
        let rx_interrupt = node_setting_bool(self.cst, self.src, node, "rx_interrupt");
        // **`Uart(tx_interrupt = …)`**（task-209）：true ⇒ TI 发送完成中断（与 RX 共用向量）。
        let tx_interrupt = node_setting_bool(self.cst, self.src, node, "tx_interrupt");
        let irq_priority = node_setting_u32(self.cst, self.src, node, "irq_priority");
        // **`Adc(trigger = …)`**（task-191）：`None`=软件启动（缺省）/`Pwm`=PWMA TRGO 实时触发
        //（ADC_EPWMT）。同样不新增 `Periph` 字段：`Pwm` 时注入内部标记语句；各后端点名。
        let adc_trigger = node_setting_ident(self.cst, self.src, node, "trigger");
        // **`Gpio.Exti` 的边沿极性**（`edge: u32`，task-140）：1 上升 / 2 下降 / 3 任意（缺省 3）。
        //
        // 注意 `PwmCapture` 也有一个同名的 `edge` 配置（编号不同），所以这里**只在 Gpio 族**
        // 读取；其它族原样留在各自的 `PwmCaptureCfg` 里。
        // 非法值/写错种类/非字面量都在 MIR 降级时 `E8002` 点名（前端 HIR 只校验名字与类型，
        // 值域是语义约束）：
        //   * `0` = 低电平触发（电平语义，与 `on … .edge` 的"每条边沿一次"不同）⇒ 不支持；
        //   * 其它值 ⇒ 只支持 1/2/3；
        //   * 写在非 `Gpio.Exti` 的 `Gpio.*` 上 ⇒ 没有意义，点名（不静默忽略）。
        let is_gpio_family = zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("Gpio");
        let edge_setting = is_gpio_family.then(|| {
            self.cst
                .child_of_kind(node, K::ArgList)
                .and_then(|args| {
                    self.cst
                        .children_of_kind(args, K::Arg)
                        .into_iter()
                        .find(|a| {
                            self.cst
                                .token_children(*a)
                                .find(|t| t.kind == K::Ident)
                                .map(|t| t.text(self.src) == "edge")
                                .unwrap_or(false)
                        })
                })
                .is_some()
        });
        let exti_edge: Option<u32> = if edge_setting == Some(true) {
            let span = self.span(node);
            if kind != "Gpio.Exti" {
                self.unsupported(
                    span,
                    &format!(
                        "`edge` 配置（外设 `{}`，种类 `{kind}`）：`edge` 只对 `Gpio.Exti` 有意义                         （`Gpio.Input`/`Gpio.Output` 没有边沿中断语义）",
                        name
                    ),
                );
                None
            } else {
                match node_setting_u32(self.cst, self.src, node, "edge") {
                    Some(n @ 1..=3) => Some(n),
                    Some(0) => {
                        self.unsupported(
                            span,
                            &format!(
                                "`Gpio.Exti(edge = 0)`（外设 `{}`）：0 是**低电平触发**（电平语义，                                 与 `on {} .edge`「每条边沿一次」不同）⇒ 本任务不支持；可用 1 上升 /                                  2 下降 / 3 任意（缺省 3）",
                                name, name
                            ),
                        );
                        None
                    }
                    Some(n) => {
                        self.unsupported(
                            span,
                            &format!(
                                "`Gpio.Exti(edge = {n})`（外设 `{}`）：只支持 1 上升 / 2 下降 /                                  3 任意（缺省 3）",
                                name
                            ),
                        );
                        None
                    }
                    None => {
                        self.unsupported(
                            span,
                            &format!(
                                "`Gpio.Exti(edge = …)`（外设 `{}`）：`edge` 必须是整数字面量                                  1/2/3（常量表达式未实现）",
                                name
                            ),
                        );
                        None
                    }
                }
            }
        } else {
            None
        };
        if let Some(n) = exti_edge {
            self.out
                .exti_edge
                .insert(format!("{}{}", self.prefix, name), n);
        }
        // release 档：**不把 `Dbg` 外设推进程序**。生成的 C 里连 `ZL_PERIPH_dbg` 与那几行
        // 描述符注释都不该出现（字面验收：release 的生成 C 与 ELF 里搜不到 `dbg`）。
        // `dbg.*` 语句仍能在 `dbg_stmt()` 里被识别并整段剔除 —— 它按 HIR 给出的
        // `debug_bindings` 判断句柄，**不依赖** `program.periphs`（否则 release 会退化成
        // 「外部命名空间调用 dbg.println」的假报错）。绑定校验一直由 HIR 承担（E2006）。
        if !self.debug && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("Dbg") {
            return;
        }
        // 调试打印：`Dbg` 种类绑定到一个串口句柄（HIR 已解析并检查过 `Uart` 族）
        let debug_target = self.debug_target_of(name);
        // **双引脚种类的第二根脚**（`PwmPair` 的 `pin_b = chip.gpio5`）：HIR 已解析成
        // （端口字母, 位），这里转成端口索引后记进 `Program::periph_pin_b`（`Periph` 只有
        // 一根 `pin`，见 `Periph`/`Program` 的文档）。
        let pin_b = self
            .hir
            .pair_pins
            .get(name)
            .map(|(port, bit)| (port_index_of(*port), *bit));
        // **`PwmPair` 的 carrier 三条配置**（task-72）：与 pin_b 同一理由放 `Program` 级
        // 映射（`Periph` 加字段会破坏 AVR/8051 后端测试的手搭 literal）。只原样搬运，
        // 支持性由 Xtensa 后端按 TRM 判定。
        let carrier = PwmPairCarrier {
            carrier_hz: node_setting_u32(self.cst, self.src, node, "carrier_hz"),
            carrier_duty: node_setting_u32(self.cst, self.src, node, "carrier_duty"),
            carrier_first_pulse: node_setting_u32(self.cst, self.src, node, "carrier_first_pulse"),
        };
        if carrier != PwmPairCarrier::default() {
            self.out
                .pwm_pair_carrier
                .insert(format!("{}{}", self.prefix, name), carrier);
        }
        // **`PwmPair` 的真实故障源配置**（task-85）：同样原样搬运。
        let fault = PwmPairFault {
            fault_gpio: node_setting_u32(self.cst, self.src, node, "fault_gpio"),
            fault_polarity: node_setting_u32(self.cst, self.src, node, "fault_polarity"),
            fault_mode: node_setting_u32(self.cst, self.src, node, "fault_mode"),
            fault_cbc_pulse: node_setting_u32(self.cst, self.src, node, "fault_cbc_pulse"),
        };
        if fault != PwmPairFault::default() {
            self.out
                .pwm_pair_fault
                .insert(format!("{}{}", self.prefix, name), fault);
        }
        // **`PwmPair` 的 timer 同步/相位配置**（task-95）：同样原样搬运。
        // **`PwmCapture` 配置**（task-98）。
        if kind.split('.').next() == Some("PwmCapture") {
            let cfg = PwmCaptureCfg {
                edge: node_setting_u32(self.cst, self.src, node, "edge"),
                prescale: node_setting_u32(self.cst, self.src, node, "prescale"),
                timer: node_setting_u32(self.cst, self.src, node, "timer"),
                timer_phase: node_setting_u32(self.cst, self.src, node, "timer_phase"),
                invert: node_has_true_setting(self.cst, self.src, node, "invert").then_some(true),
            };
            if cfg != PwmCaptureCfg::default() {
                self.out
                    .pwm_capture_cfg
                    .insert(format!("{}{}", self.prefix, name), cfg);
            }
        }
        let sync = PwmPairSync {
            sync_group: node_setting_u32(self.cst, self.src, node, "sync_group"),
            phase_ticks: node_setting_u32(self.cst, self.src, node, "phase_ticks"),
        };
        if sync != PwmPairSync::default() {
            self.out
                .pwm_pair_sync
                .insert(format!("{}{}", self.prefix, name), sync);
        }
        let qualified = format!("{}{}", self.prefix, name);
        if let Some(trig) = adc_trigger {
            // 触发变体 → 内部标记（用户语法写不出；8051 预扫描识别；其它后端未知方法 E8002）。
            // 标记名必须与既有 `Pwm` 的 `adc_trigger（PWM 实时触发 ADC）` 完全一致，
            // 以保证 task-191 产物逐字节不变（MMSA=010）。
            let marker = match trig {
                "None" => None,
                "Pwm" => Some("adc_trigger（PWM 实时触发 ADC）"),
                "PwmCen" => Some("adc_trigger_cen（PWM CEN 触发 ADC）"),
                "PwmCompare" => Some("adc_trigger_compare（PWM 比较脉冲触发 ADC）"),
                "PwmOc1Ref" => Some("adc_trigger_oc1ref（PWM OC1REF 触发 ADC）"),
                "PwmOc2Ref" | "PwmOc3Ref" | "PwmOc4Ref" => {
                    Some("adc_trigger_ocx（PWM OCxREF 触发 ADC）")
                }
                other => {
                    self.unsupported(
                        self.span(node),
                        &format!(
                            "`trigger` 配置（外设 `{name}`，值 `{other}`）：ADC 触发源只做 \
                             None/Pwm/PwmCen/PwmCompare/PwmOc1Ref（PwmOc2Ref..PwmOc4Ref 由后端点名）"
                        ),
                    );
                    None
                }
            };
            if let Some(marker) = marker
                && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("AnalogIn")
            {
                self.adc_trigger
                    .push((qualified.clone(), marker.to_string()));
            }
        }
        if adc_irq == Some(true)
            && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("AnalogIn")
        {
            self.adc_irq.push(qualified.clone());
        }
        // `PwmPair` 在 8051 是 PWMA 通道 1 的互补对 ⇒ 更新中断就是 **PWMA 更新中断**
        // （同一条向量 00D3H / 同一个 `PWMA_IER.UIE` / 同一套计数）⇒ 标记同名、后端合并。
        if pwm_irq == Some(true)
            && matches!(
                zl_spec::kind_of_path(&kind).map(|k| k.family),
                Some("Pwm") | Some("PwmPair")
            )
        {
            self.pwm_irq.push(qualified.clone());
        }
        if pwm_cc_irq == Some(true) {
            let fam = zl_spec::kind_of_path(&kind).map(|k| k.family);
            if fam != Some("Pwm") {
                self.unsupported(
                    self.span(node),
                    &format!(
                        "`{name}(cc_irq = true)`：PWMA **比较中断**本批只做单路 `Pwm`（kind 是 \
                         `{kind}`）；`PwmPair`/`PwmCapture` 未做 ✗"
                    ),
                );
            } else if pwm_irq == Some(true) {
                self.unsupported(
                    self.span(node),
                    &format!(
                        "`{name}` 同时开了 `irq = true`（更新事件中断）与 `cc_irq = true`（比较中断）：\
                         两者共用 PWMA 向量 00D3H 与同一个 32 位计数 ⇒ 本批二选一"
                    ),
                );
            } else {
                self.pwm_cc_irq.push(qualified.clone());
            }
        }
        if let Some(prio) = pwm_irq_priority {
            if prio > 3 {
                self.unsupported(
                    self.span(node),
                    &format!(
                        "`irq_priority` 配置（外设 `{name}`，值 {prio}）：PWM 中断静态优先级只做 0..=3"
                    ),
                );
            } else if prio > 0
                && matches!(
                    zl_spec::kind_of_path(&kind).map(|k| k.family),
                    Some("Pwm") | Some("PwmPair")
                )
            {
                self.pwm_irq_prio.push((qualified.clone(), prio as u8));
            }
        }
        if let Some(prio) = adc_irq_priority {
            if prio > 3 {
                self.unsupported(
                    self.span(node),
                    &format!(
                        "`irq_priority` 配置（外设 `{name}`，值 {prio}）：ADC 中断静态优先级只做 0..=3"
                    ),
                );
            } else if prio > 0 && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("AnalogIn")
            {
                self.adc_irq_prio.push((qualified.clone(), prio as u8));
            }
        }
        if rx_interrupt == Some(true)
            && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("Uart")
        {
            self.uart_rx_isr.push(qualified.clone());
        }
        if tx_interrupt == Some(true)
            && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("Uart")
        {
            self.uart_tx_isr.push(qualified.clone());
        }
        if let Some(prio) = irq_priority {
            if prio > 3 {
                self.unsupported(
                    self.span(node),
                    &format!("`irq_priority` 配置（外设 `{name}`，值 {prio}）：只做 0..=3"),
                );
            } else if prio > 0 && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("Uart") {
                self.uart_irq_prio.push((qualified.clone(), prio));
            }
        }
        // **`Uart(mode = 0|2)` 的语义/互斥校验**（task-254）：模式 0/2 是固定波特率
        // （`SCON` 模式位 + SYSclk 分频），**不占用定时器** ⇒ 再写 `baud`（与固定波特率矛盾）、
        // `baud_12t`（改的是定时器速度）、专用 `baud_timer`、或在固定波特率下开接收/发送中断
        // 都无意义/未实现 —— 一律 E8002 点名，不静默忽略其中一个配置。
        if let Some(m) = uart_mode {
            let fixed = matches!(m, 0 | 2);
            if !matches!(m, 0..=2) {
                self.unsupported(
                    self.span(node),
                    &format!(
                        "`mode` 配置（外设 `{name}`，值 {m}）：8051 只做 0（同步移位寄存器，\
                         固定 SYSclk/12）/1（8 位 UART，可变波特率，缺省）/2（9 位 UART，\
                         固定 SYSclk/64）；模式 3（9 位 + 可变波特率）未做 ✗"
                    ),
                );
            } else if fixed {
                let what = if m == 0 {
                    "模式 0（同步移位寄存器，固定 SYSclk/12）"
                } else {
                    "模式 2（9 位 UART，固定 SYSclk/64）"
                };
                if baud.is_some() {
                    self.unsupported(
                        self.span(node),
                        &format!(
                            "`{name}(mode = {m})`：{what} 是**固定波特率**（由系统时钟分频得到），\
                             不能再写 `baud`（写 `baud` 会被忽略或与硬件矛盾）；请删掉 baud"
                        ),
                    );
                }
                if baud_12t == Some(true) {
                    self.unsupported(
                        self.span(node),
                        &format!(
                            "`{name}(mode = {m})`：{what} 不占用定时器，`baud_12t`（改定时器速度）\
                             在这里没有意义；请删掉 baud_12t"
                        ),
                    );
                }
                if baud_timer.is_some_and(|t| t != 2) {
                    self.unsupported(
                        self.span(node),
                        &format!(
                            "`{name}(mode = {m})`：{what} 不占用定时器，`baud_timer` 在这里没有意义；\
                             请删掉 baud_timer"
                        ),
                    );
                }
                // **中断在模式 0/2 下可用（task-255 起放开）**：ISR 与模式 1 完全同路径——
                // 只读写 `SBUF`、清 `RI`/`TI`，不依赖定时器。模式 0 的 `TI`/`RI` 在「第 8 位结束」
                // 置位（§16.3.1 印刷 p.551）、模式 2 的接收条件同模式 1（§16.3.7 p.556）；
                // 中断初始化只碰 `IE`（+ 环形缓冲指针），不改 `SCON` 的模式位。
                // 中断优先级仍只在**真开了中断**时才有意义（否则 E8002）。
                if irq_priority.is_some_and(|p| p > 0)
                    && rx_interrupt != Some(true)
                    && tx_interrupt != Some(true)
                {
                    self.unsupported(
                        self.span(node),
                        &format!(
                            "`{name}(mode = {m})`：{what} 的 `irq_priority` 只在开了 \
                             `rx_interrupt`/`tx_interrupt` 时才有意义（没有中断就没有优先级）"
                        ),
                    );
                }
                self.uart_mode.push((qualified.clone(), m));
            }
        }
        if let Some(timer) = baud_timer {
            if !matches!(timer, 2..=4) {
                self.unsupported(
                    self.span(node),
                    &format!(
                        "`baud_timer` 配置（外设 `{name}`，值 {timer}）：8051 只做 2（共享 Timer2，缺省）/\
                         3（UART3 专用 Timer3）/4（UART4 专用 Timer4）"
                    ),
                );
            } else if timer != 2 && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("Uart") {
                self.uart_baud_timer.push((qualified.clone(), timer));
            }
        }
        if baud_12t == Some(true) && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("Uart")
        {
            self.uart_12t.push(qualified.clone());
        }
        if let Some(bits) = addr_bits {
            if bits != 7 && bits != 10 {
                self.unsupported(
                    self.span(node),
                    &format!(
                        "`addr_bits` 配置（外设 `{name}`，值 {bits}）：8051 只做 7（标准 7 位地址）\\
                         或 10（10 位地址，主机侧手工两字节地址阶段），其它值未定义"
                    ),
                );
            } else if bits == 10 && zl_spec::kind_of_path(&kind).map(|k| k.family) == Some("I2c") {
                self.i2c10.push(qualified.clone());
            }
        }
        if let Some(a) = align {
            if !(1..=4).contains(&a) {
                self.unsupported(
                    self.span(node),
                    &format!(
                        "`align` 配置（外设 `{name}`，值 {a}）：8051 PWM 只做 1=边沿对齐、\
                         2/3/4=中央对齐模式 1/2/3（`PWMA_CR1.CMS=01/10/11`，手册 §22.7.4 \
                         印刷 p.811-812）；其它值未定义"
                    ),
                );
            } else if a >= 2 {
                // 只有单路 `Pwm` 支持中央对齐（`PwmPair` 的 spec 没有 align 配置）。
                if kind == "Pwm" || kind.starts_with("Pwm.") {
                    self.pwm_center.push((qualified.clone(), a));
                }
            }
        }
        if let Some(q) = pin_b {
            self.out.periph_pin_b.insert(qualified.clone(), q);
        }
        self.out.periphs.push(Periph {
            name: qualified,
            prefix: self.prefix.clone(),
            kind,
            pin,
            active_low,
            open_drain,
            hz,
            baud,
            i2c_hz,
            spi_mode,
            resolution_bits,
            continuous,
            invert,
            complementary,
            dead_time_ns,
            debug_target,
        });
    }

    /// 为**跨包外设**合成一个运行时句柄（`board.led1` → `zhul_bluepill__led1`）。
    ///
    /// 为什么能合成：跨包外设本来**不占运行时句柄**（`run_dep` 跳过依赖包的外设声明 ——
    /// 它们只是绑定能力），但 HIR 已经在 `cross_binds` 里记下了它的**导出属性**
    ///（种类 / 引脚 / 极性 / 开漏）。这里按用途补一个 [`Periph`]：
    ///
    /// * `real == false`（只被 `bind` 用到，task-50）：`pin: None` 的**替身专用**句柄。
    ///   替身在宿主运行时只按句柄下标存取（`zl_fake_gpio(h)` 之后的
    ///   `zl_gpio_write(h, …)` / `zl_fake_gpio_writes(h)` 全是数组索引）、**不碰引脚**；
    ///   真机档不发射 test 块函数，所以固件里没有引脚初始化（只有句柄常量占位）。
    /// * `real == true`（**生产驱动**，task-52）：带上导出表里的 `pin`/`active_low`/
    ///   `open_drain`，与 `periph led: Gpio.Output on board.led1` 的语义一致 ——
    ///   真机档按普通外设初始化引脚（`zl_pins[]` / `zl_kind_flags` 都按这个句柄走）。
    ///
    /// 同一外设**两种用途都有**时以 `real` 为准（后到的 `real` 会把已有的 `pin` 补上；
    /// `bind` 后到则**不降级**已有真外设）。句柄名两处同一拼法：导入包 C 前缀 + 外设名。
    fn ensure_cross_periph(
        &mut self,
        name: &str,
        kind: &str,
        pin: Option<(u8, u8)>,
        active_low: bool,
        open_drain: bool,
        real: bool,
    ) {
        if let Some(p) = self.out.periphs.iter_mut().find(|p| p.name == name) {
            if real {
                // 生产驱动优先：没有引脚/属性的补上（bind 先降级出来的占位会被升级）。
                if p.pin.is_none() {
                    p.pin = pin;
                }
                p.active_low |= active_low;
                p.open_drain |= open_drain;
            }
            return;
        }
        self.out.periphs.push(Periph {
            name: name.to_string(),
            // 前缀已在句柄里（`format!("{prefix}{periph}")`），这里不再重复加。
            prefix: String::new(),
            kind: kind.to_string(),
            pin: if real { pin } else { None },
            active_low: real && active_low,
            open_drain: real && open_drain,
            hz: None,
            baud: None,
            i2c_hz: None,
            spi_mode: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        });
    }

    fn lower_state(&mut self, node: NodeId) {
        let Some(rec) = self.cst.child_of_kind(node, K::RecordType) else {
            return;
        };
        // `state S = { … }` 的类型名（`state` 是关键字，也是 Ident，要滤掉）
        if let Some(name) = self.idents(node).into_iter().find(|n| *n != "state") {
            self.out.state_type_name = Some(name.to_string());
        }
        for f in self.cst.children_of_kind(rec, K::FieldDecl) {
            let Some(name) = self.idents(f).first().copied() else {
                continue;
            };
            let Some(pt) = self.cst.child_of_kind(f, K::PrimaryType) else {
                continue;
            };
            let Some(ty) = self.hir_ty_mut(pt) else {
                let desc = self
                    .hir
                    .type_of(pt)
                    .map(|t| t.name())
                    .unwrap_or_else(|| "状态字段".to_string());
                let span = self.span(pt);
                self.unsupported(span, &format!("状态字段 {} 的类型 {desc}", name));
                continue;
            };
            let init = match self.cst.node_children(f).last() {
                Some(d) => self.init_of(d, ty),
                None => Init::Scalar(Const::Int(0)),
            };
            self.out.state.push(StateField {
                name: name.to_string(),
                ty,
                init,
            });
        }
        // 不变式：裸字段名经 `name()` 的回落解析成 `state.字段`
        if let Some(inv) = self.cst.child_of_kind(node, K::InvariantClause) {
            if let Some(e) = self.cst.node_children(inv).next() {
                let text = self.src[self.span(e).start as usize..self.span(e).end as usize]
                    .trim()
                    .to_string();
                let lowered = self.expr(e, Some(Ty::Bool));
                self.out.invariants.push((text, lowered));
            }
        }
    }

    fn lower_fn(&mut self, node: NodeId) {
        let Some(name) = self.idents(node).first().copied() else {
            return;
        };
        // 局部句柄变量是按函数算的（形参表 `handle_params` 也按函数重建）
        self.handle_locals.clear();
        let ret = match self.cst.child_of_kind(node, K::TypeExpr) {
            Some(t) => {
                // **数组作返回值（task-189 起开放）**：语言层允许 `fn f() -> u8[N]`；
                // ABI 已定（值语义、返回即拷贝；见 spec/abi-and-targets.md §2 与本仓库
                // AVR 后端 task-186 的隐藏返回缓冲实现）。**后端能力各自负责**：不支持的后端
                // 必须在后端 E8002 点名（不在这里用"前端全拒"代替，否则 AVR 永远不可达）。
                self.require_ty(t, "返回类型")
            }
            None => Ty::Void,
        };
        let mut params = Vec::new();
        let mut inout_flags: Vec<bool> = Vec::new();
        if let Some(list) = self.cst.child_of_kind(node, K::ParamList) {
            for p in self.cst.children_of_kind(list, K::Param) {
                let pname = self
                    .idents(p)
                    .into_iter()
                    .find(|n| !matches!(*n, "in" | "inout"))
                    .unwrap_or("<参数>")
                    .to_string();
                // `inout` 形参（可写引用）由 HIR 做别名检查；这里只需要知道
                // **它不属于只读**，于是写它不会被下面的写保护拦住。
                let is_inout = self.idents(p).contains(&"inout");
                let type_node = self.cst.child_of_kind(p, K::TypeExpr);
                // 类型注解取**语法**判定：HIR 的类型表只记表达式，类型节点上查不到。
                // 认得出来的外设种类就是句柄形参（`fn f(dev: Gpio.Output)`）。
                // 类型注解是个路径（`Gpio.Output`），而它藏在**子节点**里
                //（直接 token 只有标点，取出来是空串）。所以递归收集标识符、按位置排序。
                let kind_text: Option<String> = type_node.map(|t| {
                    let mut parts: Vec<(u32, String)> = Vec::new();
                    let mut stack = vec![t];
                    while let Some(n) = stack.pop() {
                        for tok in self.cst.token_children(n) {
                            if tok.kind == K::Ident {
                                parts.push((tok.start, tok.text(self.src).to_string()));
                            }
                        }
                        stack.extend(self.cst.node_children(n));
                    }
                    parts.sort_by_key(|(start, _)| *start);
                    parts
                        .into_iter()
                        .map(|(_, text)| text)
                        .collect::<Vec<_>>()
                        .join(".")
                });
                let periph_kind = kind_text
                    .clone()
                    .filter(|k| zl_spec::kind_of_path(k).is_some());
                let pty = match (&periph_kind, type_node) {
                    // 句柄形参：MIR 里就是句柄值，种类记下来给方法解析用
                    (Some(kind), _) => {
                        self.handle_params.insert(pname.clone(), kind.clone());
                        Ty::Handle
                    }
                    (None, Some(t)) => self.require_ty(t, "形参类型"),
                    (None, None) => Ty::U8,
                };
                // 数组形参：**只读**（决策 1 路线 A 的第一步）。
                //
                // 传的是调用方那份数组的引用（零拷贝），但被调方**不能写** ——
                // 写不了就没有别名导致的写冲突，于是"受限引用"不需要完整的借用检查。
                // 真要写请等 `inout`（那是路线的第二步）。
                if pty.is_array() && !is_inout {
                    self.readonly_params.insert(pname.clone());
                }
                params.push((pname, pty));
                inout_flags.push(is_inout);
            }
        }
        // 只读形参是**每个函数各自**的，先清空再登记（不然会串到下一个函数）
        self.readonly_params.clear();
        self.inout_params.clear();
        for p in self
            .cst
            .child_of_kind(node, K::ParamList)
            .map(|l| self.cst.children_of_kind(l, K::Param))
            .unwrap_or_default()
        {
            if self.idents(p).contains(&"inout") {
                if let Some(n) = self
                    .idents(p)
                    .into_iter()
                    .find(|n| !matches!(*n, "in" | "inout"))
                {
                    self.inout_params.insert(n.to_string());
                }
            }
        }
        for (n, t) in &params {
            if t.is_array() && !self.inout_params.contains(n) {
                self.readonly_params.insert(n.clone());
            }
        }
        self.scopes.push(params.iter().cloned().collect());
        self.ret = ret;
        let body = match self.cst.child_of_kind(node, K::Block) {
            Some(b) => self.stmts(b, Some(ret)),
            None => Vec::new(),
        };
        self.scopes.pop();
        let full_name = format!("{}{}", self.prefix, name);
        if inout_flags.iter().any(|x| *x) {
            self.out
                .inout_params
                .insert(full_name.clone(), inout_flags.clone());
        }
        self.out.fns.push(Fn {
            name: full_name,
            prefix: self.prefix.clone(),
            params,
            ret,
            body,
        });
    }

    /// `test "名称" { … }` → 一个无参函数 + 测试清单里的一项。
    ///
    /// 为什么不在这里跑：运行需要宿主档真跑一遍（`zl test` 做的事），
    /// 这里只负责把它变成**可调用的函数**，与普通函数同一条代码生成路径。
    fn lower_test(&mut self, node: NodeId) {
        let name = self
            .cst
            .token_children(node)
            .find(|t| t.kind == K::Str)
            .map(|t| {
                let raw = t.text(self.src).trim();
                raw.trim_matches('"').to_string()
            })
            .unwrap_or_else(|| format!("test {}", self.out.tests.len() + 1));
        let func = format!("{}__zl_test_{}", self.prefix, self.out.tests.len());
        let body = match self.cst.child_of_kind(node, K::Block) {
            Some(b) => self.stmts(b, None),
            None => Vec::new(),
        };
        self.out.fns.push(Fn {
            name: func.clone(),
            prefix: self.prefix.clone(),
            params: Vec::new(),
            ret: Ty::Void,
            body,
        });
        self.out.tests.push(crate::ir::Test { name, func });
    }

    /// `interrupt NAME priority N { … }`
    fn lower_interrupt(&mut self, node: NodeId) {
        let Some(name) = self.idents(node).first().copied() else {
            return;
        };
        let priority = self
            .cst
            .node_children(node)
            .find(|n| self.cst.kind(*n) != K::Block)
            .and_then(|p| self.const_value(p))
            .and_then(|c| match c {
                Const::Int(v) => u8::try_from(v).ok(),
                Const::Bool(_) | Const::Float(_) => None,
            })
            .unwrap_or(0);
        let body = match self.cst.child_of_kind(node, K::Block) {
            Some(b) => self.stmts(b, None),
            None => Vec::new(),
        };
        self.out.irqs.push(Irq {
            name: name.to_string(),
            priority,
            body,
        });
    }

    /// `on stall(state.f, 5s) { … }`（外设事件见 P2，先报 `E8002`）
    fn lower_event(&mut self, node: NodeId) {
        let is_stall = self
            .cst
            .token_children(node)
            .any(|t| t.kind == K::Ident && t.text(self.src) == "stall");
        if !is_stall {
            // `on handle.event(args) { … }`：main 上下文轮询触发
            let Some(target) = self.cst.node_children(node).next() else {
                return;
            };
            let path = self.path_names(target);
            let (handle, event) = if path.len() == 2 {
                (format!("{}{}", self.prefix, path[0]), path[1].to_string())
            } else if path.len() == 3 {
                // 跨包事件 `on <别名>.<外设>.<事件>`（task-172）：HIR 已校验导出 + 事件闭集并
                // 在 `cross_binds` 记下导出属性；这里按同一拼法（导入包 C 前缀 + 外设名）合成
                // **带引脚的真外设**（与 `board.led1.high()` 的生产驱动路径一致）。
                let Some(prefix) = self.imports.get(path[0]).cloned() else {
                    let span = self.span(target);
                    self.unsupported(
                        span,
                        &format!("跨包事件 `{}`（别名未解析）", path.join(".")),
                    );
                    return;
                };
                let handle = format!("{prefix}{}", path[1]);
                if self.out.periph_of(&handle).is_none()
                    && let Some(cb) = self
                        .hir
                        .cross_binds
                        .iter()
                        .find(|b| b.alias == path[0] && b.name == path[1])
                        .cloned()
                {
                    self.ensure_cross_periph(
                        &handle,
                        &cb.kind,
                        cb.pin.map(|(p, b)| (port_index_of(p), b)),
                        cb.active_low,
                        cb.open_drain,
                        true,
                    );
                }
                (handle, path[2].to_string())
            } else {
                let span = self.span(node);
                self.unsupported(
                    span,
                    "该事件目标（应为 <外设>.<事件> 或 <别名>.<外设>.<事件>）",
                );
                return;
            };
            if self.out.periph_of(&handle).is_none() {
                let span = self.span(target);
                self.unsupported(
                    span,
                    &format!("事件目标 {}（不是本模块的外设）", path.join(".")),
                );
                return;
            }
            // 配置实参（如 `max = 80`）：签名未知，不做类型要求
            self.check_args_unknown(self.cst.child_of_kind(node, K::ArgList));
            let body = match self.cst.child_of_kind(node, K::Block) {
                Some(b) => self.stmts(b, None),
                None => Vec::new(),
            };
            self.out.handlers.push(EventHandler {
                handle,
                event,
                body,
            });
            return;
        }
        let Some(target) = self.cst.node_children(node).next() else {
            return;
        };
        let path = self.path_names(target);
        let field = path.get(1).copied().unwrap_or("?").to_string();
        let ty = self
            .out
            .state
            .iter()
            .find(|f| f.name == field)
            .map(|f| f.ty)
            .unwrap_or(Ty::U8);
        let timeout_ms = match self
            .token_text(node, K::Duration)
            .and_then(parse_duration_ms)
        {
            Some(ms) => ms,
            None => {
                let span = self.span(node);
                self.unsupported(span, "非整数毫秒的 stall 时长");
                return;
            }
        };
        let body = match self.cst.child_of_kind(node, K::Block) {
            Some(b) => self.stmts(b, None),
            None => Vec::new(),
        };
        self.out.stalls.push(StallHandler {
            field,
            ty,
            timeout_ms,
            body,
        });
    }

    /// `after D { … }`：一次性延时任务（相对启动时刻）。
    fn lower_after(&mut self, node: NodeId) {
        let delay_ms = match self
            .token_text(node, K::Duration)
            .and_then(parse_duration_ms)
        {
            Some(ms) => ms,
            None => {
                let span = self.span(node);
                self.unsupported(span, "非整数毫秒的 after 延时");
                return;
            }
        };
        let body = match self.cst.child_of_kind(node, K::Block) {
            Some(b) => self.stmts(b, None),
            None => Vec::new(),
        };
        let name = format!("zl_{}after_{delay_ms}ms_{}", self.prefix, self.task_seq);
        self.task_seq += 1;
        self.out.tasks.push(Task {
            name,
            period_ms: delay_ms,
            oneshot: true,
            body,
        });
    }

    fn lower_every(&mut self, node: NodeId) {
        let period_ms = match self
            .token_text(node, K::Duration)
            .and_then(parse_duration_ms)
        {
            Some(ms) => ms,
            None => {
                let span = self.span(node);
                self.unsupported(span, "非整数毫秒的任务周期");
                return;
            }
        };
        // 任务修饰（hard/queue/budget）在 P1b 不影响生成，仅记录；
        // **`priority N`**（task-219a）例外：它是**静态中断优先级**，必须带下去
        // （8051 用它写 `IP/IPH.B1`，其它后端 E8002 点名 —— 不许静默丢弃）。
        let mut priority: Option<u8> = None;
        for m in self.cst.children_of_kind(node, K::TaskMod) {
            let text: String = self
                .cst
                .token_children(m)
                .map(|t| t.text(self.src))
                .collect::<Vec<_>>()
                .join("");
            if text.trim() != "priority" {
                continue;
            }
            let Some(expr) = self.cst.node_children(m).last() else {
                continue;
            };
            match self.const_value(expr) {
                Some(Const::Int(v)) if (0..=3).contains(&v) => priority = Some(v as u8),
                _ => {
                    let span = self.span(expr);
                    self.unsupported(
                        span,
                        "`every … priority N` 的 N（中断优先级）必须是常量 0..=3",
                    );
                }
            }
        }
        let body = match self.cst.child_of_kind(node, K::Block) {
            Some(b) => self.stmts(b, None),
            None => Vec::new(),
        };
        let name = format!("zl_{}task_{period_ms}ms_{}", self.prefix, self.task_seq);
        self.task_seq += 1;
        if let Some(p) = priority {
            self.out.task_irq_priority.insert(name.clone(), p);
        }
        self.out.tasks.push(Task {
            name,
            period_ms,
            oneshot: false,
            body,
        });
    }

    // ── 语句 ────────────────────────────────────────────────────────────

    fn stmts(&mut self, block: NodeId, ret: Option<Ty>) -> Vec<Stmt> {
        self.scopes.push(HashMap::new());
        self.fake_binds.push(HashMap::new());
        let mut out = Vec::new();
        let kids: Vec<NodeId> = self.cst.node_children(block).collect();
        for (i, st) in kids.iter().enumerate() {
            let is_last = i + 1 == kids.len();
            let mut lowered = self.stmt(*st, ret, is_last);
            out.append(&mut lowered);
        }
        self.scopes.pop();
        self.fake_binds.pop();
        out
    }

    fn stmt(&mut self, st: NodeId, ret: Option<Ty>, is_last: bool) -> Vec<Stmt> {
        match self.cst.kind(st) {
            K::LetStmt => {
                let Some(value) = self.cst.node_children(st).last() else {
                    return Vec::new();
                };
                let annotated = self.cst.child_of_kind(st, K::TypeExpr);
                let ty = match annotated {
                    Some(t) => self.require_ty(t, "局部变量类型"),
                    None => self.require_ty(value, "局部变量类型"),
                };
                let name = self.idents(st).first().copied().unwrap_or("v").to_string();
                // 句柄值绑到局部变量（`let x = pick()`）：后面 `x.high()` 要按种类解析方法，
                // 种类来自 HIR 对这个值节点的类型（`Type::Periph(...)`）。
                if ty == Ty::Handle
                    && let Some(zl_hir::Type::Periph(kind)) = self.hir.type_of(value)
                {
                    self.handle_locals.insert(name.clone(), kind.clone());
                }
                let v = self.expr(value, Some(ty));
                if let Some(scope) = self.scopes.last_mut() {
                    scope.insert(name.clone(), ty);
                }
                vec![Stmt::Let { name, ty, value: v }]
            }
            K::AssignStmt => {
                let kids: Vec<NodeId> = self.cst.node_children(st).collect();
                let (Some(lhs), Some(rhs)) = (kids.first(), kids.last()) else {
                    return Vec::new();
                };
                // `state.ps[i].x = v`：后缀链里带下标，**不能**按"路径"处理 ——
                // `path_names` 会给出 `["state","ps","x"]`，下标被静默丢掉，
                // 赋值会写到 `state.ps.x`（实测自研后端无效果、C 端生成未声明的 `v_x`）。
                if self.cst.kind(*lhs) == K::MemberExpr
                    && self
                        .cst
                        .node_children(*lhs)
                        .any(|c| self.cst.kind(c) == K::IndexExpr)
                {
                    match self.index_path_target(*lhs) {
                        Some(t) => {
                            let value = self.expr(*rhs, None);
                            return vec![Stmt::Assign { target: t, value }];
                        }
                        None => return Vec::new(),
                    }
                }
                let target = if self.cst.kind(*lhs) == K::IndexExpr {
                    match self.index_target(*lhs) {
                        Some(t) => t,
                        None => return Vec::new(),
                    }
                } else {
                    let path = self.path_names(*lhs);
                    if path.first().copied() == Some("state") {
                        if path.len() > 2 {
                            // `state.p.x = …`：state 字段的字段路径
                            Target::StatePath {
                                field: path[1].to_string(),
                                path: path[2..].iter().map(|s| s.to_string()).collect(),
                            }
                        } else {
                            Target::StateField(path.get(1).copied().unwrap_or("?").to_string())
                        }
                    } else if path.len() == 1 {
                        Target::Local(path[0].to_string())
                    } else if self.lookup_local(path[0]).is_some() {
                        // `p.x = …`：局部/形参的字段路径
                        Target::LocalPath {
                            name: path[0].to_string(),
                            path: path[1..].iter().map(|s| s.to_string()).collect(),
                        }
                    } else {
                        let span = self.span(*lhs);
                        // 与读路径共用同一句提示：拿类型名当命名空间是最常见的写法错误
                        match self.type_name_hint(path[0]) {
                            Some(hint) => self.unsupported(span, &hint),
                            None => self.unsupported(span, "该赋值目标"),
                        }
                        return Vec::new();
                    }
                };
                // **数组整体赋值**（`state.buf = 0` / `state.buf = OTHER_ARRAY`）：HIR 认这类
                // （`0` 是数组的零填充，数组常量/数组字面量本来就有数组类型），但 C 里
                // **数组不可赋值** —— 以前生成 `zl_state.buf = (zl_array)0u;`，那个类型不存在，
                // 整份 C 编不过（实测）。判据是**右值的类型**（不是某种字面量的特例），
                // 零初始化只在 `let` 声明处有意义。
                if self.hir_ty_mut(*rhs).is_some_and(|t| t.is_array()) {
                    // 例外（task-189）：**函数调用返回数组**（`state.a = make()`）现在允许
                    // —— 数组返回值 ABI 已定（值语义、返回即拷贝；AVR 后端已实现隐藏返回缓冲
                    // 指针，task-186/189）。**其它形态**（`state.a = other_array` / `= 0`）
                    // 仍点名：C 里数组不可赋值，别的后端也没实现整体赋值。
                    if self.cst.kind(*rhs) != K::CallExpr {
                        let span = self.span(*rhs);
                        self.unsupported(
                            span,
                            "数组整体赋值（C 里数组不可赋值）：请逐个下标赋值；要清零请在 `let` \
                             声明处写零初始化（`let buf: u8[16] = 0`）",
                        );
                        return Vec::new();
                    }
                }
                let value = self.expr(*rhs, None);
                vec![Stmt::Assign { target, value }]
            }
            K::ExprStmt => {
                let Some(e) = self.cst.node_children(st).last() else {
                    return Vec::new();
                };
                // `dbg.println(…)` / `dbg.print_hex(…)`：调试打印语句（**先于**一切表达式
                // 降级 —— release 档要在这里整段剔除，实参根本不求值）
                if let Some(s) = self.dbg_stmt(e) {
                    return s;
                }
                // 语句位置的 `if` 直接降成语句，生成更干净的 C
                // 需要值的位置（函数体末尾/分支末尾）不能降成语句，否则丢了返回值
                let want_value = is_last && ret.is_some_and(|t| t != Ty::Void);
                if !want_value {
                    if self.cst.kind(e) == K::IfExpr {
                        return vec![self.if_stmt(e)];
                    }
                    if self.cst.kind(e) == K::MatchExpr {
                        return vec![self.match_stmt(e)];
                    }
                }
                let is_call_void =
                    matches!(self.cst.kind(e), K::CallExpr) && self.hir_ty(e) == Some(Ty::Void);
                // 末尾表达式是函数返回值：把**返回类型**传下去当期望类型（task-71）。
                // 关键作用是 `fn led() -> Gpio.Output { led }` —— 句柄名只有"期望类型是句柄"
                // 时才降级成 `Expr::Handle`（`drive(led)` 那条边界）；末尾表达式以前用
                // `expected=None` 降级，于是返回句柄被当成"外设名当值用"报 E8002。
                let expr = self.expr(e, if want_value { ret } else { None });
                if is_call_void || expr.ty() == Ty::Void {
                    vec![Stmt::Expr(expr)]
                } else if is_last && ret.is_some() && ret != Some(Ty::Void) {
                    vec![Stmt::Return(Some(expr))]
                } else {
                    vec![Stmt::Expr(expr)]
                }
            }
            // `for i in 起点..终点 { body }`：**不脱糖成 while** ——
            // `continue` 必须跳到递增步而不是跳过它，而 `while` 没有"递增"这个概念。
            // 交给后端各自实现（C 直接用 `for`，自研后端显式标签），语义只有这一处定义。
            K::ForStmt => {
                let idents: Vec<String> = self
                    .cst
                    .token_children(st)
                    .filter(|t| t.kind == K::Ident)
                    .map(|t| t.text(self.src).to_string())
                    .collect();
                let var = idents.get(1).cloned().unwrap_or_else(|| "_".to_string());
                let bounds: Vec<NodeId> = self
                    .cst
                    .node_children(st)
                    .filter(|n| self.cst.kind(*n) != K::Block)
                    .collect();
                let (lo, hi) = match bounds.as_slice() {
                    [a, b] => (*a, *b),
                    _ => {
                        let span = self.span(st);
                        self.unsupported(span, "for 的区间（需要 `起点..终点`）");
                        return Vec::new();
                    }
                };
                let lo_e = self.expr(lo, None);
                let ty = self.hir_ty(lo).unwrap_or(Ty::U16);
                let hi_e = self.expr(hi, Some(ty));
                self.scopes
                    .push(std::collections::HashMap::from([(var.clone(), ty)]));
                let body = match self.cst.child_of_kind(st, K::Block) {
                    Some(b) => self.stmts(b, None),
                    None => Vec::new(),
                };
                self.scopes.pop();
                vec![Stmt::ForRange {
                    name: var,
                    lo: lo_e,
                    hi: hi_e,
                    body,
                }]
            }
            K::BreakStmt => vec![Stmt::Break],
            K::ContinueStmt => vec![Stmt::Continue],
            K::WhileStmt => {
                let cond = self
                    .cst
                    .node_children(st)
                    .find(|n| self.cst.kind(*n) != K::Block)
                    .map(|c| self.expr(c, Some(Ty::Bool)))
                    .unwrap_or(Expr::Const(Const::Bool(false), Ty::Bool));
                let body = match self.cst.child_of_kind(st, K::Block) {
                    Some(b) => self.stmts(b, None),
                    None => Vec::new(),
                };
                vec![Stmt::While { cond, body }]
            }
            K::LoopStmt => {
                let body = match self.cst.child_of_kind(st, K::Block) {
                    Some(b) => self.stmts(b, None),
                    None => Vec::new(),
                };
                vec![Stmt::Loop { body }]
            }
            K::CriticalStmt => {
                let body = match self.cst.child_of_kind(st, K::Block) {
                    Some(b) => self.stmts(b, None),
                    None => Vec::new(),
                };
                vec![Stmt::Critical(body)]
            }
            K::AssertStmt => {
                let e = self
                    .cst
                    .node_children(st)
                    .next()
                    .map(|c| self.expr(c, Some(Ty::Bool)))
                    .unwrap_or(Expr::Const(Const::Bool(true), Ty::Bool));
                vec![Stmt::Assert(e)]
            }
            K::PanicStmt => {
                let msg = self
                    .token_text(st, K::Str)
                    .unwrap_or("\"panic\"")
                    .to_string();
                vec![Stmt::Panic(msg)]
            }
            K::BindStmt => {
                // `bind <外设> = Fake…(…)`：只在 test 块里、只对已实现的替身放行。
                let span = self.span(st);
                // 左值：单名（`led`）或**跨包路径**（`board.led1`，task-50）。
                let lhs = self.bind_lhs(st);
                let name = match lhs.as_slice() {
                    // 本包外设：名字就是运行时句柄名（根模块前缀为空）。
                    [one] => one.clone(),
                    // 跨包外设：句柄 = 导入包 C 前缀 + 外设名（跨包外设本来**不占**
                    // 运行时句柄 —— 见 `ensure_fake_periph` 的说明）。
                    [alias, periph] => {
                        let Some(prefix) = self.imports.get(alias.as_str()).cloned() else {
                            self.unsupported(span, &format!("bind 的导入别名 `{alias}` 无法解析"));
                            return Vec::new();
                        };
                        let Some(cb) = self
                            .hir
                            .cross_binds
                            .iter()
                            .find(|b| b.alias == *alias && b.name == *periph)
                            .cloned()
                        else {
                            // HIR 已在 bind 处解析并做过族校验；走到这里说明内部不同步，
                            // 点名而不是猜一个种类（猜错会生成错方法表）。
                            self.unsupported(
                                span,
                                &format!(
                                    "跨包 bind `{alias}.{periph}` 缺少 HIR 解析结果（内部不一致）"
                                ),
                            );
                            return Vec::new();
                        };
                        let handle = format!("{prefix}{periph}");
                        self.ensure_cross_periph(
                            &handle,
                            &cb.kind,
                            cb.pin.map(|(p, b)| (port_index_of(p), b)),
                            cb.active_low,
                            cb.open_drain,
                            false,
                        );
                        handle
                    }
                    _ => {
                        self.unsupported(
                            span,
                            &format!(
                                "bind 的左值 `{}`：只支持本包外设名或 `别名.外设名` 两段路径",
                                lhs.join(".")
                            ),
                        );
                        return Vec::new();
                    }
                };
                // 右值是一个调用：`FakeGpio()` / `FakeAnalog(series = [...])`
                let Some(rhs) = self.cst.node_children(st).last() else {
                    self.unsupported(span, "bind 缺少右值");
                    return Vec::new();
                };
                // 名字在**子树**里（`FakeGpio()` 的 `FakeGpio` 是子节点，不是直接 token）
                let fake_name = self
                    .cst
                    .first_ident_where(rhs, self.src, zl_spec::is_fake)
                    .unwrap_or_default();
                if name.is_empty() {
                    self.unsupported(span, "bind 缺少外设名（写法：bind led = FakeGpio()）");
                    return Vec::new();
                }
                if !zl_spec::is_fake(&fake_name) {
                    self.unsupported(
                        span,
                        &format!(
                            "bind 的右值必须是测试替身（可用：{}），实际是 `{fake_name}`",
                            zl_spec::fakes().join(" / ")
                        ),
                    );
                    return Vec::new();
                }
                if !zl_spec::fake_implemented(&fake_name) {
                    self.unsupported(
                        span,
                        &format!(
                            "替身 `{fake_name}` 尚未实现（已实现：{}）—— 现在只支持这两类外设的替身",
                            zl_spec::fakes_implemented().join(" / ")
                        ),
                    );
                    return Vec::new();
                }
                let fake = Fake::parse(&fake_name).expect("已在上面校验");
                // 替身的**注入数据**：取第一个注入实参里的整数 ——
                //   FakeAnalog(series = [120, 25]) —— 注入读数序列
                //   FakeUart(rx = [79, 75, 13, 10]) —— 注入**脚本化接收/应答流**（原始字节）
                //   FakeI2c(rx = [0x42, 0x00])     —— 读事务按它逐字节应答
                //   FakeSpi(miso = [0x3C, 0x00])   —— transfer 的 MISO 按它逐字节回放
                // 命名参数与位置参数都认（只看实参值，不看参数名）。
                //
                // **`const` 数组与字面量走同一条路**：`FakeUart(rx = S_GGA)` 从常量表
                // 取元素与长度。以前这里只认字面量、名字被当成"没给注入数据" ⇒
                // 静默按 0 长度（一个字节都收不到，且无任何诊断）。
                let series = if fake.takes_script() {
                    match self.script_arg_of(rhs) {
                        ScriptArg::Ints(v) => v,
                        ScriptArg::Absent => Vec::new(),
                        ScriptArg::Bad(why) => {
                            self.unsupported(span, &format!("{} 的注入数据：{why}", fake.name()));
                            return Vec::new();
                        }
                        // `script_data` 已经把名字解析掉了；这里兜底成"点名报错"而不是空表
                        ScriptArg::Name(path) => {
                            self.unsupported(
                                span,
                                &format!(
                                    "{} 的注入数据：`{}` 解析不到常量数组",
                                    fake.name(),
                                    path.join(".")
                                ),
                            );
                            return Vec::new();
                        }
                    }
                } else {
                    Vec::new()
                };
                if fake == Fake::Analog && series.is_empty() {
                    self.unsupported(
                        span,
                        "FakeAnalog 需要注入序列：FakeAnalog(series = [120, 25, 5])",
                    );
                    return Vec::new();
                }
                // 串口 / I²C / SPI 的注入是**字节**：越界不许静默截断
                //（截断会把协议流改坏，而测试还"过"）。
                if fake.injects_bytes() {
                    for (i, v) in series.iter().enumerate() {
                        if !(0..=255).contains(v) {
                            self.unsupported(
                                span,
                                &format!(
                                    "{} 的注入字节必须落在 0..=255：注入数组里第 {} 个是 {}",
                                    fake.name(),
                                    i + 1,
                                    v
                                ),
                            );
                            return Vec::new();
                        }
                    }
                }
                if let Some(scope) = self.fake_binds.last_mut() {
                    scope.insert(name.clone(), fake.name().to_string());
                }
                // `FakeUart(stall_tx = true)`：这个假串口的发送路径不交付字节
                //（"没有接收方"的唯一 ZL 写法；`true` 的判定复用 periph 设置那套
                // `node_has_true_setting`，不另写一遍）
                let stall_tx = fake == Fake::Uart
                    && node_has_true_setting(self.cst, self.src, rhs, "stall_tx");
                vec![Stmt::Bind {
                    name,
                    fake,
                    series,
                    stall_tx,
                }]
            }
            _ => Vec::new(),
        }
    }

    /// `dbg.println(…)` / `dbg.print_hex(…)`：**调试打印语句**（不是普通方法调用）。
    ///
    /// 为什么单独一条路（而不是走 `Expr::Periph` 的定参 C 模板）：① 它是**变参**
    /// （多参数拼接），而方法调用的模板只有 `{0}`/`{1}` 两个定参占位符；② release 档要能
    /// **整段剔除** —— 剔除点放在降级阶段最省事：实参**根本不求值**，于是"只为调试存在的
    /// 临时量"不会逼着 release 也去解析它（HIR 那边同样不查未解析名，见 `ModuleInput::debug`）。
    ///
    /// `Some(stmts)` = 「这条语句由调试打印接管」：debug 档给出 `Stmt::Dbg`，
    /// release 档给出**空表**（整段消失 ⇒ 生成的 C 里一个 `zl_dbg_*` 都不出现）；
    /// `None` = 不是调试打印（照常按普通表达式语句降级，比如取计数的 `dbg.dropped()`）。
    fn dbg_stmt(&mut self, node: NodeId) -> Option<Vec<Stmt>> {
        if self.cst.kind(node) != K::CallExpr {
            return None;
        }
        let callee = self.cst.node_children(node).next()?;
        let path = self.path_names(callee);
        if path.len() != 2 {
            return None;
        }
        let (base, method) = (path[0], path[1]);
        // 句柄必须是**本模块的 `Dbg` 外设**（`periph dbg: Dbg on console`）。
        // 判据是 HIR 给出的绑定表，**不是** `program.periphs`：release 档不把 `Dbg`
        // 外设推进程序（生成的 C 里不该有 `ZL_PERIPH_dbg`），但语句仍必须在这里被识别并
        // 整段剔除 —— 否则会退化成「外部命名空间调用 dbg.println」的假报错。
        let target = self.debug_target_of(base)?;
        let sig = zl_spec::method("Dbg", method)?;
        if sig.variadic.is_empty() {
            // `dropped()` 是**取值**表达式：走普通方法调用（C 模板 `zl_dbg_dropped`）
            return None;
        }
        // release（`--release`）：整段剔除，实参不求值
        if !self.debug {
            return Some(Vec::new());
        }
        let mut args: Vec<DbgArg> = Vec::new();
        let arg_nodes: Vec<NodeId> = self
            .cst
            .child_of_kind(node, K::ArgList)
            .map(|l| self.cst.children_of_kind(l, K::Arg))
            .unwrap_or_default();
        for a in arg_nodes {
            let Some(v) = self.cst.node_children(a).last() else {
                continue;
            };
            // 字符串字面量 → 标签：**在 MIR 侧按 `spec/syntax.md` 的转义表解码成字节**
            // （以前把裸文本交给 C 编译器解释，而 cgen 又把 `\` 转义成 `\\` ⇒ 转义根本不生效，
            //  `"A\x41B"` 会原样打印 `A\x41B`；见下面 `decode_str_literal` 的注释）
            if let Some(raw) = self
                .cst
                .token_children(v)
                .find(|t| t.kind == K::Str)
                .map(|t| t.text(self.src))
            {
                args.push(DbgArg::Label(decode_str_literal(raw)));
                continue;
            }
            // 值：类型与宽度由 HIR 的变参检查定死（裸整数字面量默认 u32）
            let ty = self.hir_ty(v).unwrap_or(Ty::U32);
            let e = self.expr(v, Some(ty));
            // `str`（常量或运行期视图）按**字节 + 显式长度**打印，不靠 NUL
            if ty == Ty::Str {
                args.push(DbgArg::Value(e, Ty::Str));
                continue;
            }
            args.push(DbgArg::Value(e, ty));
        }
        Some(vec![Stmt::Dbg(DbgStmt {
            handle: target,
            flavor: sig.variadic.to_string(),
            args,
        })])
    }

    fn if_stmt(&mut self, node: NodeId) -> Stmt {
        let kids: Vec<NodeId> = self.cst.node_children(node).collect();
        let cond = kids
            .first()
            .map(|c| self.expr(*c, Some(Ty::Bool)))
            .unwrap_or(Expr::Const(Const::Bool(false), Ty::Bool));
        let then = kids
            .get(1)
            .map(|b| self.stmts(*b, None))
            .unwrap_or_default();
        let els = kids
            .get(2)
            .map(|e| match self.cst.kind(*e) {
                K::Block => self.stmts(*e, None),
                _ => vec![self.if_stmt(*e)],
            })
            .unwrap_or_default();
        Stmt::If { cond, then, els }
    }

    // ── 表达式 ──────────────────────────────────────────────────────────

    /// 表达式降级（**唯一的入口**）：在 `expr_inner` 之后把"数组类型上的 `0`"落成
    /// **显式全零数组字面量**。
    ///
    /// 为什么要有这一步：HIR 有一条语言规则"数组字段可用 `0` 零填充"
    /// （`literal_ty`：期望类型是 `u8[N]` 且字面量是 `0` ⇒ 表达式的类型就是数组），
    /// 而 MIR/cgen 里**没有对应的实现** —— 于是这个 `0` 按标量拼成了 `(zl_array)0u`，
    /// 而 C 里没有 `zl_array` 这个类型 ⇒ **生成的 C 编不过**（`let f: u8[16] = 0`、
    /// `state.buf = 0`、`f(0)` 三个位置实测都是这样）。`Const(Int(0), Ty::Array(_))`
    /// 只可能由那条规则产生，语义就是"整块 0"，所以这里忠实展开成定长全零字面量：
    /// C 后端发复合字面量（声明处还压成 `{0}`），自研后端遇到它会**明确报不支持**
    /// （而不是把 0 当指针写进栈数组的基址）。
    fn expr(&mut self, node: NodeId, expected: Option<Ty>) -> Expr {
        let e = self.expr_inner(node, expected);
        if let Expr::Const(Const::Int(0), Ty::Array(i)) = &e {
            if let Some(a) = self.out.array(*i) {
                let zero = Expr::Const(Const::Int(0), a.elem);
                return Expr::ArrayLit {
                    elems: vec![zero; a.len as usize],
                    ty: Ty::Array(*i),
                };
            }
        }
        // `Buf = 0`：整块零初始化（数据区全 0、长度 0）。`zl_buf_zero()` 是 C 侧
        // 的 `static inline`，与 `ArrayLit` 同一条"显式零值"路线，不依赖 `{0}` 推断。
        if let Expr::Const(Const::Int(0), Ty::Buf) = &e {
            return Expr::Intrinsic("zl_buf_zero".to_string(), Vec::new(), Ty::Buf);
        }
        e
    }

    fn expr_inner(&mut self, node: NodeId, expected: Option<Ty>) -> Expr {
        match self.cst.kind(node) {
            K::Literal => self.literal(node, expected),
            K::NameRef => {
                // 句柄作值（`drive(led)`）：只在**期望类型是句柄**时允许 ——
                // 于是"外设名当值用"那条边界没有被顺手放开。
                if expected == Some(Ty::Handle) {
                    let path = self.path_names(node);
                    if path.len() == 1 && self.out.periph_of(path[0]).is_some() {
                        return Expr::Handle(path[0].to_string());
                    }
                    // **跨包外设句柄作值**（`blink(board.led1)`，task-71）：
                    // 解析器把 `board.led1` 摊成带点的 NameRef ⇒ 与 MemberExpr 同一套处理。
                    if path.len() == 2
                        && let Some(e) = self.cross_handle_value(node)
                    {
                        return e;
                    }
                }
                self.name(node)
            }
            K::ParenExpr => match self.cst.node_children(node).next() {
                Some(inner) => self.expr(inner, expected),
                None => Expr::Const(Const::Int(0), Ty::U8),
            },
            K::UnaryExpr => {
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let op = if self.cst.token_children(node).any(|t| t.kind == K::KwNot) {
                    UnOp::Not
                } else if self.cst.token_children(node).any(|t| t.kind == K::Tilde) {
                    UnOp::BitNot
                } else {
                    UnOp::Neg
                };
                let ty = self.require_ty(node, "一元运算");
                let inner = kids
                    .last()
                    .map(|e| self.expr(*e, Some(ty)))
                    .unwrap_or(Expr::Const(Const::Int(0), ty));
                Expr::Un(op, Box::new(inner), ty)
            }
            K::BinaryExpr => {
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let op_kind = self.cst.token_children(node).next().map(|t| t.kind);
                // `++`：编译期折叠（HIR 已经算好字节），这里只有静态数组、没有运行期拼接
                if op_kind == Some(K::PlusPlus) {
                    return self.str_expr(node);
                }
                let ty = self.require_ty(node, "二元运算");
                let lhs_ty = kids.first().and_then(|l| self.hir_ty(*l));
                let (Some(l), Some(r)) = (kids.first(), kids.last()) else {
                    return Expr::Const(Const::Int(0), ty);
                };
                let l = self.expr(*l, lhs_ty);
                let r = self.expr(*r, lhs_ty);
                let Some(op) = op_kind.and_then(bin_op) else {
                    let span = self.span(node);
                    self.unsupported(span, "该二元运算");
                    return Expr::Const(Const::Int(0), ty);
                };
                Expr::Bin(op, Box::new(l), Box::new(r), ty)
            }
            K::CastExpr => {
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let target = kids
                    .iter()
                    .rev()
                    .find(|n| self.cst.kind(**n) == K::TypeExpr)
                    .and_then(|t| {
                        self.cst
                            .node_children(*t)
                            .next()
                            .and_then(|p| self.hir_ty(p))
                    });
                let Some(target) = target else {
                    let span = self.span(node);
                    self.unsupported(span, "该类型转换");
                    return Expr::Const(Const::Int(0), Ty::U8);
                };
                let inner = kids
                    .first()
                    .map(|e| self.expr(*e, Some(target)))
                    .unwrap_or(Expr::Const(Const::Int(0), target));
                // **宽 → 窄**要运行期检查（`spec/type-system.md §3`），其余 `as` 不插检查：
                // 等宽是位重解释（`-1i8 as u8` = 255，不 trap）、窄→宽是数值扩展 ——
                // 两者按定义不会越界 ⇒ 仍用 `Expr::Cast`，**产物逐字节不变**。
                if cast_needs_runtime_check(inner.ty(), target) {
                    Expr::CastChecked(Box::new(inner), target)
                } else {
                    Expr::Cast(Box::new(inner), target)
                }
            }
            K::CallExpr => self.call(node),
            K::IfExpr => {
                let ty = self.require_ty(node, "if 表达式");
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let cond = kids
                    .first()
                    .map(|c| self.expr(*c, Some(Ty::Bool)))
                    .unwrap_or(Expr::Const(Const::Bool(false), Ty::Bool));
                let then = kids
                    .get(1)
                    .map(|b| self.stmts_ret(*b, ty))
                    .unwrap_or_default();
                let els = kids
                    .get(2)
                    .map(|e| match self.cst.kind(*e) {
                        K::Block => self.stmts_ret(*e, ty),
                        _ => vec![Stmt::Return(Some(self.expr(*e, Some(ty))))],
                    })
                    .unwrap_or_default();
                Expr::If(Box::new(cond), then, els, ty)
            }
            K::IndexExpr => {
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let (Some(b), Some(i)) = (kids.first(), kids.get(1)) else {
                    return Expr::Const(Const::Int(0), Ty::U8);
                };
                let bt = self.hir_ty_mut(*b);
                let (arr_ty, elem, base) = match bt {
                    Some(Ty::Array(idx)) => match self.out.array(idx) {
                        Some(a) => (Ty::Array(idx), a.elem, self.expr(*b, None)),
                        None => (Ty::Error, Ty::Error, self.expr(*b, None)),
                    },
                    // `Buf` 的下标读的是数据区：`b[i]` → `b.d[i]`（容量做越界边界）
                    Some(Ty::Buf) => {
                        let cap = match self.hir.type_of(*b) {
                            Some(zl_hir::Type::Buf(n)) => *n,
                            _ => 0,
                        };
                        let arr_ty = self.out.intern_array(Ty::U8, cap);
                        let Ty::Array(arr) = arr_ty else {
                            return Expr::Const(Const::Int(0), Ty::U8);
                        };
                        let b_expr = self.expr(*b, None);
                        let field = Expr::Field(Box::new(b_expr), "d".to_string(), Ty::Array(arr));
                        (Ty::Array(arr), Ty::U8, field)
                    }
                    _ => (Ty::Error, Ty::Error, self.expr(*b, None)),
                };
                let index = self.expr(*i, Some(Ty::U32));
                Expr::Index {
                    base: Box::new(base),
                    index: Box::new(index),
                    ty: arr_ty,
                    elem,
                }
            }
            K::ArrayLit => {
                let ty = self.require_ty(node, "数组字面量");
                let elem = match ty {
                    Ty::Array(idx) => self.out.array(idx).map(|a| a.elem),
                    _ => None,
                };
                let elems: Vec<NodeId> = self
                    .cst
                    .children_of_kind(node, K::Arg)
                    .into_iter()
                    .filter_map(|a| self.cst.node_children(a).last())
                    .collect();
                let lowered = elems.iter().map(|e| self.expr(*e, elem)).collect();
                Expr::ArrayLit { elems: lowered, ty }
            }
            // 后缀字段访问：`state.ps[1].x`（基底是下标表达式，不是路径）
            K::MemberExpr => {
                // **跨包外设句柄作值**（`blink(board.led1)`，task-71）：只在期望类型是句柄时
                // 允许；句柄合成与 `board.led1.high()` 走同一套（`ensure_cross_periph`）。
                if expected == Some(Ty::Handle)
                    && let Some(e) = self.cross_handle_value(node)
                {
                    return e;
                }
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let Some(b) = kids.first() else {
                    return Expr::Const(Const::Int(0), Ty::U8);
                };
                // 字段名是**记号**不是子节点：`state.ps[1].x` 的标识符是 `ps` 与 `x`，
                // 最后一个才是字段名。
                let fname = self
                    .cst
                    .token_children(node)
                    .filter(|t| t.kind == K::Ident)
                    .map(|t| t.text(self.src).to_string())
                    .last()
                    .unwrap_or_else(|| "?".to_string());
                let base_ty = self.hir_ty_mut(*b);
                let (fty, _rec) = match base_ty {
                    Some(Ty::Record(ri)) => self
                        .out
                        .records
                        .get(ri as usize)
                        .and_then(|r| r.fields.iter().find(|(n, _)| *n == fname).map(|(_, t)| *t))
                        .map(|t| (t, ()))
                        .unwrap_or((Ty::Error, ())),
                    _ => (Ty::Error, ()),
                };
                let base = self.expr(*b, None);
                Expr::Field(Box::new(base), fname, fty)
            }
            K::MatchExpr => {
                let ty = self.require_ty(node, "match 表达式");
                let (scrutinee, arms, _) = self.match_parts(node, Some(ty));
                Expr::Match {
                    scrutinee: Box::new(scrutinee),
                    arms,
                    ty,
                }
            }
            _ => {
                let span = self.span(node);
                self.unsupported(span, "该表达式");
                Expr::Const(Const::Int(0), Ty::U8)
            }
        }
    }

    fn match_stmt(&mut self, node: NodeId) -> Stmt {
        let (scrutinee, arms, _) = self.match_parts(node, None);
        Stmt::Match { scrutinee, arms }
    }

    /// 降级 `match`：判别式 + 分支（含载荷绑定作用域）。
    fn match_parts(&mut self, node: NodeId, want: Option<Ty>) -> (Expr, Vec<Arm>, Ty) {
        let ty = want.or_else(|| self.hir_ty(node)).unwrap_or(Ty::Void);
        let scrutinee = self
            .cst
            .node_children(node)
            .next()
            .map(|s| self.expr(s, None))
            .unwrap_or(Expr::Const(Const::Int(0), Ty::U8));
        let mut arms = Vec::new();
        for arm in self.cst.children_of_kind(node, K::MatchArm) {
            let pat = self.cst.child_of_kind(arm, K::Pattern);
            let (variant, binding) = self.arm_pattern(pat, &scrutinee);
            let body_node = self.cst.node_children(arm).last();
            self.scopes
                .push(binding.iter().cloned().collect::<HashMap<_, _>>());
            // **不要**把 `Void` 当成"需要值"传下去：语句位置的 match 里，
            // 分支体是普通块（末尾常是赋值），按"要产出值"处理会让赋值去要值，
            // 报出与真因无关的错（实测：`A => { state.n = 1u16 }` 报「字面量」）。
            let arm_want = want.filter(|t| *t != Ty::Void);
            let body = match body_node {
                Some(b) => self.arm_body(b, arm_want),
                None => Vec::new(),
            };
            self.scopes.pop();
            arms.push(Arm {
                variant,
                binding,
                body,
            });
        }
        (scrutinee, arms, ty)
    }

    /// 把模式解析成（变体下标, 载荷绑定）。
    fn arm_pattern(
        &mut self,
        pat: Option<NodeId>,
        scrutinee: &Expr,
    ) -> (u16, Option<(String, Ty)>) {
        let Some(p) = pat else {
            return (0, None);
        };
        let names = self.path_names(p);
        let Some(vname) = names.first().copied() else {
            return (0, None);
        };
        let Ty::Union(idx) = scrutinee.ty() else {
            // 判别式不是联合（如整数）：退化为字面量分支
            return (0, names.first().map(|n| (n.to_string(), Ty::U8)));
        };
        let Some(u) = self.out.union(idx) else {
            return (0, None);
        };
        if let Some(vi) = u.variants.iter().position(|v| v.name == vname) {
            let payload = u.variants[vi].payload;
            let binding = names
                .get(1)
                .and_then(|b| payload.map(|t| (b.to_string(), t)));
            return (vi as u16, binding);
        }
        // 裸绑定：`T | Empty` 的 `n => n` 等价于 `Ok(n) => …`（docs/05 §4）
        if names.len() == 1 {
            if let Some(vi) = u.variants.iter().position(|v| v.name == "Ok") {
                let payload = u.variants[vi].payload;
                let binding = payload.map(|t| (vname.to_string(), t));
                return (vi as u16, binding);
            }
        }
        (0, None)
    }

    /// 分支体：块、表达式，按「是否需要值」决定末尾是 `Return` 还是语句。
    fn arm_body(&mut self, node: NodeId, want: Option<Ty>) -> Vec<Stmt> {
        match self.cst.kind(node) {
            K::Block => match want {
                Some(t) => self.stmts_ret(node, t),
                None => self.stmts(node, None),
            },
            K::IfExpr if want.is_none() => vec![self.if_stmt(node)],
            K::MatchExpr if want.is_none() => vec![self.match_stmt(node)],
            // 分支体是语句（赋值/let/断言…）时走语句路径
            K::LetStmt
            | K::AssignStmt
            | K::AssertStmt
            | K::PanicStmt
            | K::CriticalStmt
            | K::WhileStmt
            | K::LoopStmt
            | K::BindStmt
            | K::ExprStmt
                if want.is_none() =>
            {
                self.stmt(node, None, true)
            }
            _ => {
                let e = self.expr(node, want);
                match want {
                    Some(_) => vec![Stmt::Return(Some(e))],
                    None => vec![Stmt::Expr(e)],
                }
            }
        }
    }

    /// 块作为「需要值」的容器：把末尾表达式的类型标出来。
    fn stmts_ret(&mut self, block: NodeId, ty: Ty) -> Vec<Stmt> {
        let mut out = self.stmts(block, Some(ty));
        if let Some(last) = out.last_mut() {
            if let Stmt::Expr(e) = last {
                let e = e.clone();
                *last = Stmt::Return(Some(e));
            }
        }
        out
    }

    fn literal(&mut self, node: NodeId, expected: Option<Ty>) -> Expr {
        let kind = self.cst.token_children(node).next().map(|t| t.kind);
        // 定型顺序：HIR 记录的类型 → 上下文期望 → **字面量自己的后缀**。
        //
        // 加最后一步是因为 HIR 有条路径不给分支体里的字面量定型（`A => { state.n = 1u16 }`
        // 就是这么漏的），而 `1u16` 的后缀本来就是权威信息，不该反过来求 HIR。
        let ty = match self.hir_ty(node) {
            Some(t) => t,
            None => match expected {
                Some(Ty::Error) => Ty::Error,
                Some(t) => t,
                None => self
                    .literal_suffix_ty(node)
                    .unwrap_or_else(|| self.require_ty(node, "字面量")),
            },
        };
        // `str` 字面量：HIR 已解好字节（含 UTF-8 校验），这里登记成静态数组
        if ty == Ty::Str {
            return self.str_expr(node);
        }
        match kind {
            Some(K::KwTrue) => Expr::Const(Const::Bool(true), Ty::Bool),
            Some(K::KwFalse) => Expr::Const(Const::Bool(false), Ty::Bool),
            Some(K::Int) => {
                let text = self.token_text(node, K::Int).unwrap_or("0");
                let (v, _) = parse_int_literal(text);
                Expr::Const(Const::Int(v.unwrap_or(0)), ty)
            }
            Some(K::Duration) => {
                let ms = self
                    .token_text(node, K::Duration)
                    .and_then(parse_duration_ms)
                    .unwrap_or(0);
                Expr::Const(Const::Int(i128::from(ms)), Ty::Duration)
            }
            Some(K::Float) => {
                let text = self.token_text(node, K::Float).unwrap_or("0");
                let v: f64 = text
                    .trim_end_matches(|c: char| c.is_ascii_alphabetic())
                    .parse()
                    .unwrap_or(0.0);
                // 保住小数：以前这里 `as i128`，`1.5` 会**静默变成** `1.0f`
                Expr::Const(Const::Float(v), ty)
            }
            _ => {
                let span = self.span(node);
                self.unsupported(span, "该字面量");
                Expr::Const(Const::Int(0), ty)
            }
        }
    }

    /// 从字面量的**后缀**（`1u16` / `1.5f32`）取类型。
    ///
    /// 这是字面量自带的权威信息：HIR 万一没定型，也不该让整个编译失败。
    fn literal_suffix_ty(&self, node: NodeId) -> Option<Ty> {
        let text = self
            .cst
            .token_children(node)
            .map(|t| t.text(self.src))
            .collect::<String>();
        // 取结尾的类型后缀（字母 + 数字）
        let run: String = text
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        // 这一段通常是 `1u16` / `1.5f32`：剥掉开头的数字才是类型后缀
        let suffix = run.trim_start_matches(|c: char| c.is_ascii_digit());
        let suffix = suffix.strip_prefix('.').unwrap_or(suffix);
        // 整数字面量：后缀是 `u8`…；浮点：`f32`/`f64`
        match suffix {
            "u8" => Some(Ty::U8),
            "u16" => Some(Ty::U16),
            "u32" => Some(Ty::U32),
            "u64" => Some(Ty::U64),
            "i8" => Some(Ty::I8),
            "i16" => Some(Ty::I16),
            "i32" => Some(Ty::I32),
            "i64" => Some(Ty::I64),
            "f32" | "f64" => Some(Ty::F32),
            _ => None,
        }
    }

    fn name(&mut self, node: NodeId) -> Expr {
        let path = self.path_names(node);
        let Some(first) = path.first().copied() else {
            return Expr::Const(Const::Int(0), Ty::U8);
        };
        // `str`：常量（含跨模块）在 HIR 里已有字节值，局部/形参是运行期视图。
        if self.hir.type_of(node) == Some(&zl_hir::Type::Str) {
            return self.str_expr(node);
        }
        // 记录字段访问：`p.x` / `state.p.x` / 更深的链（逐级取字段）
        if let Some(e) = self.field_chain(&path) {
            return e;
        }
        if first == "state" {
            let field = path.get(1).copied().unwrap_or("?");
            let ty = self
                .out
                .state
                .iter()
                .find(|f| f.name == field)
                .map(|f| f.ty)
                .unwrap_or(Ty::U8);
            return Expr::StateField(field.to_string(), ty);
        }
        // 常量：本模块直接用，跨模块经别名解析到带前缀的名字
        let qualified = self.const_qualified(&path);
        if let Some(q) = &qualified {
            if let Some(c) = self.out.const_of(q) {
                let n = c.name.clone();
                let t = c.ty;
                return Expr::ConstRef(n, t);
            }
        }
        if path.len() == 2 {
            let span = self.span(node);
            // 最常见的真因：拿**类型名**当命名空间用了（`S.lamp` 而不是 `state.lamp`）。
            // 报「跨模块引用」等于没说 —— 这里点名真因与改法（与赋值路径共用同一句）。
            match self.type_name_hint(first) {
                Some(hint) => self.unsupported(span, &hint),
                None => self.unsupported(span, &format!("跨模块引用 {}", path.join("."))),
            }
            return Expr::Const(Const::Int(0), Ty::U8);
        }
        // 裸变体当值：`state.phase = Red`
        if let Some(ty) = self.hir_ty(node) {
            if let Ty::Union(idx) = ty {
                if let Some(vi) = self
                    .out
                    .union(idx)
                    .and_then(|u| u.variants.iter().position(|v| v.name == first))
                {
                    return Expr::Variant {
                        ty,
                        variant: vi as u16,
                        arg: None,
                    };
                }
            }
        }
        if path.len() == 1 {
            if let Some(t) = self.lookup_local(first) {
                return Expr::Local(first.to_string(), t);
            }
            // 不变式作用域里的裸字段名（普通代码里 HIR 已报 E2001，走不到这里）
            if let Some(f) = self.out.state.iter().find(|f| f.name == first) {
                return Expr::StateField(first.to_string(), f.ty);
            }
        }
        // 外设名当值用（或板级/芯片包路径）：后端尚不支持
        let span = self.span(node);
        self.unsupported(span, &format!("把 {} 当值使用", path.join(".")));
        Expr::Const(Const::Int(0), Ty::U8)
    }

    /// 跨包外设 `别名.外设名` 当**句柄值**用（`blink(board.led1)`，task-71）。
    ///
    /// 返回 `Some(Expr::Handle(合成句柄名))`；不是这个形状（或 HIR 没解析到导出属性）
    /// 就返回 `None`，让调用方照旧走字段访问/报错。句柄名 = 导入包 C 前缀 + 外设名，
    /// 与 `board.led1.high()` 的 `Expr::Periph.handle` **同一个名字**。
    fn cross_handle_value(&mut self, node: NodeId) -> Option<Expr> {
        let path = self.path_names(node);
        if path.len() != 2 {
            return None;
        }
        let (alias, periph) = (path[0], path[1]);
        let prefix = self.imports.get(alias)?.clone();
        let cb = self
            .hir
            .cross_binds
            .iter()
            .find(|b| b.alias == alias && b.name == periph)?
            .clone();
        let handle = format!("{prefix}{periph}");
        self.ensure_cross_periph(
            &handle,
            &cb.kind,
            cb.pin.map(|(p, b)| (port_index_of(p), b)),
            cb.active_low,
            cb.open_drain,
            true,
        );
        Some(Expr::Handle(handle))
    }

    fn lookup_local(&self, name: &str) -> Option<Ty> {
        self.scopes.iter().rev().find_map(|s| s.get(name).copied())
    }

    // ── 字符串与固定缓冲（语言内建类型）──────────────────────────────────

    /// 编译期可求值的 `str` 表达式 → 字节。
    ///
    /// HIR 已经在**类型检查时**算过一遍（转义表、UTF-8 校验、跨模块常量、`++` 折叠），
    /// 这里只做一次 literal 兜底，避免"HIR 没登记"这种内部错误变成静默的空字符串。
    fn str_value_of(&mut self, node: NodeId) -> Option<Vec<u8>> {
        if let Some(v) = self.hir.str_values.get(&node) {
            return Some(v.clone());
        }
        self.cst
            .token_children(node)
            .find(|t| t.kind == K::Str)
            .map(|t| zl_hir::decode_str_literal(t.text(self.src)))
    }

    /// `str` 表达式降级：能编译期求值的 → [`Expr::StrLit`]（静态数组）；
    /// 否则是运行期视图（局部/形参/`Buf.as_str()`）。
    fn str_expr(&mut self, node: NodeId) -> Expr {
        if let Some(bytes) = self.str_value_of(node) {
            let id = self.out.intern_str(bytes);
            return Expr::StrLit(id);
        }
        match self.cst.kind(node) {
            K::ParenExpr => match self.cst.node_children(node).next() {
                Some(inner) => self.str_expr(inner),
                None => Expr::StrLit(self.out.intern_str(Vec::new())),
            },
            K::NameRef => {
                let path = self.path_names(node);
                match path.as_slice() {
                    [one] => {
                        if let Some(t) = self.lookup_local(one) {
                            return Expr::Local((*one).to_string(), t);
                        }
                        // 不变式作用域里的裸字段名
                        if let Some(f) = self.out.state.iter().find(|f| f.name == *one) {
                            return Expr::StateField((*one).to_string(), f.ty);
                        }
                        let q = format!("{}{}", self.prefix, one);
                        if let Some(b) = self.out.str_const_of(&q).cloned() {
                            let id = self.out.intern_str(b);
                            return Expr::StrLit(id);
                        }
                    }
                    ["state", f] => return Expr::StateField((*f).to_string(), Ty::Str),
                    [alias, name] => {
                        if let Some(p) = self.imports.get(*alias).cloned() {
                            let q = format!("{p}{name}");
                            if let Some(b) = self.out.str_const_of(&q).cloned() {
                                let id = self.out.intern_str(b);
                                return Expr::StrLit(id);
                            }
                        }
                    }
                    _ => {}
                }
                let span = self.span(node);
                self.unsupported(span, "运行期 str 的求值（只支持字面量/常量/局部/形参）");
                Expr::StrLit(self.out.intern_str(Vec::new()))
            }
            _ => {
                let span = self.span(node);
                self.unsupported(
                    span,
                    "该 str 表达式的运行期求值（字面量/常量/`++` 之外的形态）",
                );
                Expr::StrLit(self.out.intern_str(Vec::new()))
            }
        }
    }

    /// 方法接收者的 IR 类型（`s.len()` 的 `s`、`state.b` 的 `b`）。
    fn receiver_ty(&self, recv: &[&str]) -> Option<Ty> {
        let first = *recv.first()?;
        if first == "state" {
            if recv.len() == 2 {
                return self
                    .out
                    .state
                    .iter()
                    .find(|f| f.name == recv[1])
                    .map(|f| f.ty);
            }
            return None;
        }
        if recv.len() == 1 {
            if let Some(t) = self.lookup_local(first) {
                return Some(t);
            }
            let q = format!("{}{}", self.prefix, first);
            if let Some(c) = self.out.const_of(&q) {
                return Some(c.ty);
            }
            if self.out.str_const_of(&q).is_some() {
                return Some(Ty::Str);
            }
            return None;
        }
        if recv.len() == 2
            && let Some(p) = self.imports.get(first)
        {
            let q = format!("{p}{}", recv[1]);
            if let Some(c) = self.out.const_of(&q) {
                return Some(c.ty);
            }
            if self.out.str_const_of(&q).is_some() {
                return Some(Ty::Str);
            }
        }
        None
    }

    /// 接收者表达式（lvalue 或常量值）。
    fn lower_receiver(&mut self, recv: &[&str]) -> Expr {
        if recv.len() == 1 {
            if let Some(t) = self.lookup_local(recv[0]) {
                return Expr::Local(recv[0].to_string(), t);
            }
            let q = format!("{}{}", self.prefix, recv[0]);
            if let Some(b) = self.out.str_const_of(&q).cloned() {
                let id = self.out.intern_str(b);
                return Expr::StrLit(id);
            }
            if let Some(c) = self.out.const_of(&q).cloned() {
                return Expr::ConstRef(c.name, c.ty);
            }
        } else if recv.len() == 2 {
            if recv[0] == "state" {
                if let Some(f) = self.out.state.iter().find(|f| f.name == recv[1]) {
                    return Expr::StateField(recv[1].to_string(), f.ty);
                }
            } else if let Some(p) = self.imports.get(recv[0]).cloned() {
                let q = format!("{p}{}", recv[1]);
                if let Some(b) = self.out.str_const_of(&q).cloned() {
                    let id = self.out.intern_str(b);
                    return Expr::StrLit(id);
                }
                if let Some(c) = self.out.const_of(&q).cloned() {
                    return Expr::ConstRef(c.name, c.ty);
                }
            }
        }
        let span = self.cst.span(self.cst.root());
        self.unsupported(span, &format!("`{}` 作为方法接收者", recv.join(".")));
        Expr::Const(Const::Int(0), Ty::U8)
    }

    /// `str` 方法调用：`len` / `bytes` / `eq` / `has_prefix`。
    ///
    /// `len` 在长度编译期已知时**折成常量**（`"AT\r\n".len()` 不产生运行期代码）；
    /// `bytes` 就是把同一个视图交出去（零拷贝）；`eq`/`has_prefix` 走 C 侧
    /// `static inline` 的逐字节比较。
    fn str_method_call(&mut self, method: &str, path: &[&str], node: NodeId) -> Expr {
        let recv = &path[..path.len() - 1];
        let base = self.lower_receiver(recv);
        self.str_method_on(method, base, node)
    }

    /// `str` 方法调用（接收者已经是一个值的形态）。
    fn str_method_on(&mut self, method: &str, base: Expr, node: NodeId) -> Expr {
        let args = self.arg_nodes(node);
        match method {
            "len" => {
                if let Expr::StrLit(id) = &base
                    && let Some(b) = self.out.string(*id)
                {
                    return Expr::Const(Const::Int(b.len() as i128), Ty::U32);
                }
                Expr::Intrinsic("zl_str_len".to_string(), vec![base], Ty::U32)
            }
            "bytes" => base,
            "eq" | "has_prefix" => {
                let want = if method == "eq" {
                    "zl_str_eq"
                } else {
                    "zl_str_has_prefix"
                };
                let a = args
                    .first()
                    .map(|n| self.expr(*n, Some(Ty::Str)))
                    .unwrap_or(Expr::Const(Const::Int(0), Ty::Str));
                Expr::Intrinsic(want.to_string(), vec![base, a], Ty::Bool)
            }
            _ => {
                let span = self.span(node);
                self.unsupported(span, &format!("str.{method}"));
                Expr::Const(Const::Int(0), Ty::U8)
            }
        }
    }

    /// `Buf` 方法调用：`write_*` / `len` / `as_str` / `bytes` / `clear`。
    ///
    /// C 侧辅助函数都收**缓冲的地址**（`&zl_state.buf` / `&b`），写入一律有界
    /// （装不下返回 `false`，一个字节都不写）。
    fn buf_method_call(&mut self, method: &str, path: &[&str], node: NodeId) -> Expr {
        let recv = &path[..path.len() - 1];
        let base = self.lower_receiver(recv);
        self.buf_method_on(method, base, node)
    }

    /// `Buf` 方法调用（接收者已经是一个值的形态）。
    fn buf_method_on(&mut self, method: &str, base: Expr, node: NodeId) -> Expr {
        let args = self.arg_nodes(node);
        let (method, args, ret) = match method {
            "write_str" => {
                let a = args
                    .first()
                    .map(|n| self.expr(*n, None))
                    .unwrap_or(Expr::Const(Const::Int(0), Ty::Str));
                ("write_str", vec![a], Ty::Bool)
            }
            "write_u8" => {
                let a = args
                    .first()
                    .map(|n| self.expr(*n, Some(Ty::U8)))
                    .unwrap_or(Expr::Const(Const::Int(0), Ty::U8));
                ("write_u8", vec![a], Ty::Bool)
            }
            "write_u32" => {
                let a = args
                    .first()
                    .map(|n| self.expr(*n, Some(Ty::U32)))
                    .unwrap_or(Expr::Const(Const::Int(0), Ty::U32));
                ("write_u32", vec![a], Ty::Bool)
            }
            "write_i32" => {
                let a = args
                    .first()
                    .map(|n| self.expr(*n, Some(Ty::I32)))
                    .unwrap_or(Expr::Const(Const::Int(0), Ty::I32));
                ("write_i32", vec![a], Ty::Bool)
            }
            "write_hex" => {
                let a = args
                    .first()
                    .map(|n| self.expr(*n, Some(Ty::U32)))
                    .unwrap_or(Expr::Const(Const::Int(0), Ty::U32));
                let b = args
                    .get(1)
                    .map(|n| self.expr(*n, Some(Ty::U8)))
                    .unwrap_or(Expr::Const(Const::Int(0), Ty::U8));
                ("write_hex", vec![a, b], Ty::Bool)
            }
            "len" => ("len", Vec::new(), Ty::U16),
            // `as_str` / `bytes` 都产出一个**只读视图**（指针 + 长度），零拷贝；
            // 交给收 `in u8[]` 的位置，或继续 `write_str(...)`。
            "as_str" | "bytes" => ("as_str", Vec::new(), Ty::Str),
            "clear" => ("clear", Vec::new(), Ty::Void),
            _ => {
                let span = self.span(node);
                self.unsupported(span, &format!("Buf.{method}"));
                return Expr::Const(Const::Int(0), Ty::U8);
            }
        };
        Expr::BufCall {
            base: Box::new(base),
            method: method.to_string(),
            args,
            ret,
        }
    }

    /// 调用的实参节点（`Arg` 包装里最后一个子节点）。
    fn arg_nodes(&self, node: NodeId) -> Vec<NodeId> {
        self.cst
            .child_of_kind(node, K::ArgList)
            .map(|a| {
                self.cst
                    .children_of_kind(a, K::Arg)
                    .into_iter()
                    .filter_map(|g| self.cst.node_children(g).last())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn call(&mut self, node: NodeId) -> Expr {
        let Some(callee) = self.cst.node_children(node).next() else {
            return Expr::Const(Const::Int(0), Ty::U8);
        };
        let args: Vec<NodeId> = self
            .cst
            .child_of_kind(node, K::ArgList)
            .map(|a| {
                self.cst
                    .children_of_kind(a, K::Arg)
                    .into_iter()
                    .filter_map(|g| self.cst.node_children(g).last())
                    .collect()
            })
            .unwrap_or_default();
        let path = self.path_names(callee);
        // 后缀链里的方法（`state.buf.as_str().len()`）：callee 是 `MemberExpr`，
        // 基底是一个调用表达式 —— 先把基底降级成值，再按值的类型派发。
        if self.cst.kind(callee) == K::MemberExpr {
            let method = self
                .cst
                .token_children(callee)
                .filter(|t| t.kind == K::Ident)
                .map(|t| t.text(self.src))
                .last()
                .unwrap_or("")
                .to_string();
            if let Some(b) = self.cst.node_children(callee).next() {
                let base = self.expr(b, None);
                match base.ty() {
                    Ty::Str => {
                        return self.str_method_on(&method, base, node);
                    }
                    Ty::Buf => {
                        return self.buf_method_on(&method, base, node);
                    }
                    _ => {}
                }
            }
        }
        // 内建类型的方法（`str` / `Buf`）——必须在"跨模块/外设"之前判定：
        // `s.len()` 的路径是 `["s","len"]`，但 `s` 不是 import 别名、也不是外设句柄。
        if path.len() >= 2 {
            let method = *path.last().unwrap();
            let known = matches!(
                method,
                "len"
                    | "bytes"
                    | "eq"
                    | "has_prefix"
                    | "write_str"
                    | "write_u8"
                    | "write_u32"
                    | "write_i32"
                    | "write_hex"
                    | "as_str"
                    | "clear"
            );
            if known {
                match self.receiver_ty(&path[..path.len() - 1]) {
                    Some(Ty::Str) => return self.str_method_call(method, &path, node),
                    Some(Ty::Buf) => return self.buf_method_call(method, &path, node),
                    _ => {}
                }
            }
        }
        // 跨模块函数：`sensor.adjust(...)`
        if path.len() == 2 {
            if let Some(p) = self.imports.get(path[0]).cloned() {
                let q = format!("{p}{}", path[1]);
                if let Some(ret) = self.out.fn_of(&q).map(|f| f.ret) {
                    let params: Vec<Ty> = self
                        .out
                        .fn_of(&q)
                        .map(|f| f.params.iter().map(|(_, t)| *t).collect())
                        .unwrap_or_default();
                    let lowered = args
                        .iter()
                        .enumerate()
                        .map(|(i, a)| {
                            // 句柄形参要传期望类型，否则 `drive(led)` 里的 `led` 认不出是句柄
                            let want = params.get(i).copied().filter(|t| *t == Ty::Handle);
                            let e = self.expr(*a, want);
                            // `str` 传给 `u8[N]` 形参：C 侧取视图指针（零拷贝）
                            match params.get(i) {
                                Some(Ty::Array(_))
                                    if self.hir.type_of(*a) == Some(&zl_hir::Type::Str) =>
                                {
                                    Expr::StrAsArray(Box::new(e))
                                }
                                _ => e,
                            }
                        })
                        .collect::<Vec<_>>();
                    return Expr::Call(q, lowered, ret);
                }
                let span = self.span(node);
                self.unsupported(span, &format!("跨模块调用 {}", path.join(".")));
                return Expr::Const(Const::Int(0), Ty::U8);
            }
        }
        // **跨包外设方法**：`board.led1.high()` / `board.led1.writes()`（task-50）。
        //
        // 跨包外设不占运行时句柄，所以以前这里没有分支（降级到"外部命名空间调用"报错）。
        // 现在按 HIR 记录的 `cross_binds` 找到句柄（导入包 C 前缀 + 外设名）；
        // 方法表：`bind board.led1 = FakeGpio()` 之后按**替身族**查（`fake_binds` 按块压栈，
        // 与单名 bind 同一套作用域规则），没 bind 时按该外设的真实种类查 —— 后者能通过
        // 类型检查，但**运行期仍然没有这个句柄**，所以在 `ensure_fake_periph` 之外
        // 不合成外设：真机档/宿主档都不该把跨包外设当真实设备去驱动（见下）。
        if path.len() == 3
            && let Some(prefix) = self.imports.get(path[0]).cloned()
            && let Some(cb) = self
                .hir
                .cross_binds
                .iter()
                .find(|b| b.alias == path[0] && b.name == path[1])
                .cloned()
        {
            let handle = format!("{prefix}{}", path[1]);
            let method = path[2].to_string();
            let bound_fake = self
                .fake_binds
                .iter()
                .rev()
                .find_map(|s| s.get(&handle).cloned());
            // **生产驱动**（task-52）：没有 bind 覆盖 ⇒ 这是当**真外设**用（等价于
            // `periph led: Gpio.Output on board.led1`）。按 HIR 记的导出属性合成一个
            // **带引脚的真 periph**（pin/active_low/open_drain 来自板级包导出链）：
            // 真机档代码生成会像普通外设一样初始化引脚（`zl_pins[]` / `zl_kind_flags`），
            // 宿主档同样可跑（引脚寄存器是宿主运行时的一层记账）。
            //
            // 与 bind 的分工：test 里 `bind` 之后 `fake_binds` 命中 ⇒ 走替身句柄（上面已
            // 合成过 pin=None 的占位，这里不再升级）；生产调用 ⇒ `bound_fake == None`，
            // 必要时把占位升级成真外设（`ensure_cross_periph(real=true)`）。
            if bound_fake.is_none() {
                self.ensure_cross_periph(
                    &handle,
                    &cb.kind,
                    cb.pin.map(|(p, b)| (port_index_of(p), b)),
                    cb.active_low,
                    cb.open_drain,
                    true,
                );
            }
            let family = match &bound_fake {
                Some(f) => Some(f.as_str()),
                None => zl_spec::kind_of_path(&cb.kind).map(|k| k.family),
            };
            let Some(sig) = family.and_then(|f| zl_spec::method(f, &method)) else {
                self.check_args_unknown(self.cst.child_of_kind(node, K::ArgList));
                return Expr::Const(Const::Int(0), Ty::Error);
            };
            let ret = self
                .hir_ty_mut(node)
                .or_else(|| std_ret_ty(&sig.ret))
                .unwrap_or(Ty::Void);
            let want: Vec<Option<Ty>> = sig.params.iter().map(|p| Ty::from_std(p.ty)).collect();
            let lowered = args
                .iter()
                .enumerate()
                .map(|(i, a)| self.expr(*a, want.get(i).copied().flatten()))
                .collect::<Vec<_>>();
            self.check_i2c_addr_bits(&handle, &method, &lowered);
            return Expr::Periph {
                handle,
                kind: None,
                fake: bound_fake,
                method,
                args: lowered,
                ret,
            };
        }
        // 外设方法：签名来自 spec/stdlib.json
        //
        // 句柄有两种来源：全局 `periph` 声明，或**句柄形参**（`fn f(dev: Gpio.Output)`）。
        // 后者的种类不在 `program.periphs` 里，而是记在形参表上。
        if path.len() == 2 {
            let local_handle = self
                .handle_params
                .get(path[0])
                .or_else(|| self.handle_locals.get(path[0]))
                .cloned();
            let mut handle = if local_handle.is_some() {
                path[0].to_string()
            } else {
                format!("{}{}", self.prefix, path[0])
            };
            let method = path[1].to_string();
            // `dbg.dropped()`（R13）：**取值也必须落在写路径那个句柄上**。
            // 写路径（`Stmt::Dbg.handle`）用的是 `periph dbg: Dbg on console` 绑定的 `console`，
            // 丢行计数也记在 `console` 上；句柄不换，`dropped()` 就恒为 0（实测踩过：
            // 生成 C 里是 `zl_dbg_dropped(ZL_PERIPH_dbg)`，而丢的是 `ZL_PERIPH_console`）。
            // 换算与 `lower_periph`/`dbg_stmt()` 同源（`debug_target_of`）。
            let dbg_dropped = local_handle.is_none()
                && method == "dropped"
                && self.debug_target_of(path[0]).is_some();
            if dbg_dropped {
                if !self.debug {
                    // release 档：`dbg.*` 的写路径整段剔除 ⇒ **没有任何输出会被丢**，
                    // 所以计数就是 0（这是正确值，不是"猜一个"）。这里必须给**常量**：
                    // `test` 块的函数体在非 test 档也会被降级，若在这里报错，
                    // `zl build --release` 就编不过任何带 `dbg.dropped()` 断言的工程
                    //（本仓库的 `examples/dbg-print` 正是这种写法）。生成的 C 里因此
                    // 连 `zl_dbg_dropped` 都不会出现（release 的字面验收）。
                    let ty = self.hir_ty(node).unwrap_or(Ty::U32);
                    return Expr::Const(Const::Int(0), ty);
                }
                if let Some(target) = self.debug_target_of(path[0]) {
                    handle = target;
                }
            }
            let kind_path = if dbg_dropped {
                // 句柄换成了串口，但**方法表仍按 `Dbg` 查**（`dropped` 在 `Dbg` 族里）
                "Dbg".to_string()
            } else {
                match &local_handle {
                    Some(kind) => kind.clone(),
                    None => match self.out.periph_of(&handle) {
                        Some(periph) => periph.kind.clone(),
                        None => {
                            let span = self.span(node);
                            self.unsupported(span, &format!("外部命名空间调用 {}", path.join(".")));
                            return Expr::Const(Const::Int(0), Ty::U8);
                        }
                    },
                }
            };
            // 替身覆盖优先：`bind led1 = FakeGpio()` 之后，本作用域里 `led1` 的方法
            // 按 `FakeGpio` 查（`also` 链让它同时拥有 Gpio 的方法）。
            //
            // `dbg.dropped()` 的句柄刚被换成绑定目标（`console`），但**替身要按 `dbg` 自己查**：
            // 测试里常写 `bind console = FakeUart(stall_tx = true)`，若按 `console` 查就会把
            // 方法族认成 `FakeUart`（那里没有 `dropped`）⇒ 静默降级成一个常量 0。
            let fake_handle = if dbg_dropped {
                format!("{}{}", self.prefix, path[0])
            } else {
                handle.clone()
            };
            let bound_fake = self
                .fake_binds
                .iter()
                .rev()
                .find_map(|s| s.get(&fake_handle).cloned());
            let family = match &bound_fake {
                Some(fake) => Some(fake.as_str()),
                None => zl_spec::kind_of_path(&kind_path).map(|k| k.family),
            };
            let sig = family.and_then(|f| zl_spec::method(f, &method));
            let Some(sig) = sig else {
                // HIR 已报未解析；这里给未知类型，避免级联
                self.check_args_unknown(self.cst.child_of_kind(node, K::ArgList));
                return Expr::Const(Const::Int(0), Ty::Error);
            };
            // 返回类型一律用 HIR 记录的（`ctx` 由上下文、内建联合已合成）
            let ret = self
                .hir_ty_mut(node)
                .or_else(|| std_ret_ty(&sig.ret))
                .unwrap_or(Ty::Void);
            // 切片形参的期望类型给元素类型（用于字面量定型）；数组实参通常不是字面量
            let want: Vec<Option<Ty>> = sig.params.iter().map(|p| Ty::from_std(p.ty)).collect();
            let lowered = args
                .iter()
                .enumerate()
                .map(|(i, a)| self.expr(*a, want.get(i).copied().flatten()))
                .collect::<Vec<_>>();
            self.check_i2c_addr_bits(&handle, &method, &lowered);
            return Expr::Periph {
                handle,
                kind: local_handle,
                fake: bound_fake,
                method,
                args: lowered,
                ret,
            };
        }
        let Some(first) = path.first().copied() else {
            return Expr::Const(Const::Int(0), Ty::U8);
        };
        // 本模块函数调用：只对**句柄形参**传期望类型（不改动其它实参的类型推断）
        {
            let q = format!("{}{}", self.prefix, first);
            if let Some(f) = self.out.fn_of(&q).cloned() {
                let lowered = args
                    .iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let want = f
                            .params
                            .get(i)
                            .map(|(_, t)| *t)
                            .filter(|t| *t == Ty::Handle);
                        let e = self.expr(*a, want);
                        match f.params.get(i).map(|(_, t)| *t) {
                            Some(Ty::Array(_))
                                if self.hir.type_of(*a) == Some(&zl_hir::Type::Str) =>
                            {
                                Expr::StrAsArray(Box::new(e))
                            }
                            _ => e,
                        }
                    })
                    .collect();
                return Expr::Call(q, lowered, f.ret);
            }
        }
        if path.len() == 1 {
            let name = first.to_string();
            // 变体构造：`Lux(v)`
            if let Some(ty) = self.hir_ty(node) {
                if let Ty::Union(idx) = ty {
                    if let Some((vi, payload)) = self.out.union(idx).and_then(|u| {
                        u.variants
                            .iter()
                            .position(|v| v.name == name)
                            .map(|i| (i, u.variants[i].payload))
                    }) {
                        let arg = args.first().map(|a| Box::new(self.expr(*a, payload)));
                        return Expr::Variant {
                            ty,
                            variant: vi as u16,
                            arg,
                        };
                    }
                }
            }
            // 用户函数（本模块前缀）
            let qualified = format!("{}{}", self.prefix, name);
            if let Some(f) = self.out.fn_of(&qualified) {
                let ret = f.ret;
                let lowered = args.iter().map(|a| self.expr(*a, None)).collect();
                return Expr::Call(qualified, lowered, ret);
            }
        }
        // 记录构造：`Point(x = 1, y = 2)` —— 值按**声明序**排好
        //
        // **判据是"被调名就是记录类型名"**，不是"这个调用表达式的类型是记录"。
        // 后者对**任何返回记录的函数调用**都成立 —— 于是 `let x: T = later()` 会被当成
        // "记录构造"、字段全走默认值 ⇒ **静默零值且没有任何诊断**（实测：`lat_e7` 一直是 0）。
        // 前向引用（被调函数声明在后面）在 MIR 的函数表里还查不到，本来会在
        // 下面的兜底里报 `E8002 调用 later`；被这条误吞之后连报错都没了。
        if path.len() == 1 {
            let rec_ty = match self.record_ty_by_name(path[0]) {
                Some(t) => Some(t),
                // 记录可能还没登记（首个提及就是构造点）：只有**名字相同**才认，
                // 不能因为"表达式类型是记录"就认（那正是静默零值的入口）。
                None => self
                    .hir_ty_mut(node)
                    .filter(|t| matches!(t, Ty::Record(_)))
                    .filter(|t| match *t {
                        Ty::Record(i) => self.out.records.get(i as usize).is_some_and(|r| {
                            r.name == path[0] || r.name == format!("{}{}", self.prefix, path[0])
                        }),
                        _ => false,
                    }),
            };
            if let Some(ty) = rec_ty {
                if let Ty::Record(idx) = ty {
                    let fields = self
                        .out
                        .records
                        .get(idx as usize)
                        .map(|r| r.fields.clone())
                        .unwrap_or_default();
                    let rec_name = self
                        .out
                        .records
                        .get(idx as usize)
                        .map(|r| r.name.clone())
                        .unwrap_or_default();
                    let args = self.named_args(node);
                    let mut vals: Vec<Expr> = Vec::new();
                    for (fname, fty) in &fields {
                        match args.iter().find(|(n, _)| n == fname) {
                            Some((_, a)) => {
                                let e = self.expr(*a, Some(*fty));
                                vals.push(e);
                            }
                            None => {
                                // 有默认值就用默认值补齐（没有默认值的，HIR 已报错，补零避免级联）
                                vals.push(self.default_expr(&rec_name, fname, *fty));
                            }
                        }
                    }
                    return Expr::RecordLit(ty, vals);
                }
            }
        }
        // 内建函数（spec/stdlib.json 的 builtins）→ 类型化运行时辅助
        if path.len() == 1 {
            let name = path[0];
            if name == "now" {
                return Expr::Intrinsic("zl_now".to_string(), Vec::new(), Ty::U32);
            }
            // ── `str` 的四个最小操作（`spec/stdlib.json` 的 builtins）──
            //
            // 自由函数与方法（`s.len()`）走**同一条**降级路径：`len` 在长度编译期已知时
            // 折成常量，其余交给 C 侧 `static inline` 的逐字节比较。
            if matches!(name, "len" | "bytes" | "eq" | "has_prefix") {
                let a = args.first().map(|n| self.expr(*n, Some(Ty::Str)));
                return match (name, a) {
                    ("len", Some(e)) => {
                        if let Expr::StrLit(id) = &e
                            && let Some(b) = self.out.string(*id)
                        {
                            Expr::Const(Const::Int(b.len() as i128), Ty::U32)
                        } else {
                            Expr::Intrinsic("zl_str_len".to_string(), vec![e], Ty::U32)
                        }
                    }
                    ("bytes", Some(e)) => e,
                    ("eq", Some(a)) => {
                        let b = args
                            .get(1)
                            .map(|n| self.expr(*n, Some(Ty::Str)))
                            .unwrap_or(Expr::Const(Const::Int(0), Ty::Str));
                        Expr::Intrinsic("zl_str_eq".to_string(), vec![a, b], Ty::Bool)
                    }
                    ("has_prefix", Some(a)) => {
                        let b = args
                            .get(1)
                            .map(|n| self.expr(*n, Some(Ty::Str)))
                            .unwrap_or(Expr::Const(Const::Int(0), Ty::Str));
                        Expr::Intrinsic("zl_str_has_prefix".to_string(), vec![a, b], Ty::Bool)
                    }
                    _ => {
                        let span = self.span(node);
                        self.unsupported(span, &format!("内建 {name} 的实参"));
                        Expr::Const(Const::Int(0), Ty::U8)
                    }
                };
            }
            // **阻塞式微秒等待**（本轮补的语言层原语）：`busy_wait_us(n)`。
            // 宿主档的 `zl_busy_wait_us` 只写假微秒时钟（**不真的 sleep**）；
            // 真机档由 cgen 的 glue 转调芯片包的 `zl_delay_us`（STM32F1 = DWT）。
            if name == "busy_wait_us" {
                let a: Vec<Expr> = args.iter().map(|a| self.expr(*a, Some(Ty::U32))).collect();
                return Expr::Intrinsic("zl_busy_wait_us".to_string(), a, Ty::Void);
            }
            // **微秒时基**：`us_now()` 读自由运行的 µs 计数器（宿主 = 假微秒时钟、
            // 真机 = cgen glue → 芯片包的 DWT `CYCCNT`），`us_since(t)` 是**回绕安全**的差。
            //
            // 为什么 `us_since` 也走**运行时辅助**、不在这里降成 `Expr::Bin(Sub, …)`：
            // debug 档的 `u32` 减法走 `zl_sub_chk`（下溢就 trap），而"时钟跨过 2^32"
            // 恰恰是这个原语的**正常输入** —— 降成减法就把唯一的用途编成了停机
            // （`t = 0xFFFF_FFF0; advance 32` 必炸）。`zl_us_since` 是 `zl_rt.h` 里的
            // `static inline`（C 的无符号减法天然回绕），两档同一份实现。
            if name == "us_now" {
                return Expr::Intrinsic("zl_us_now".to_string(), Vec::new(), Ty::U32);
            }
            if name == "us_since" {
                let a: Vec<Expr> = args.iter().map(|a| self.expr(*a, Some(Ty::U32))).collect();
                return Expr::Intrinsic("zl_us_since".to_string(), a, Ty::U32);
            }
            // 假微秒时钟的查询/推进（宿主档、仅 test 块；HIR 已按 `step` 同一条规矩拦在 test 里）
            if matches!(name, "fake_clock_us" | "fake_waited_us") {
                return Expr::Intrinsic(format!("zl_{name}"), Vec::new(), Ty::U32);
            }
            if name == "fake_wait_us" {
                let a: Vec<Expr> = args.iter().map(|a| self.expr(*a, Some(Ty::U32))).collect();
                return Expr::Intrinsic("zl_fake_wait_us".to_string(), a, Ty::U32);
            }
            if name == "fake_clock_advance_us" {
                let a: Vec<Expr> = args.iter().map(|a| self.expr(*a, Some(Ty::U32))).collect();
                return Expr::Intrinsic("zl_fake_clock_advance_us".to_string(), a, Ty::Void);
            }
            if name == "fake_clock_reset" {
                return Expr::Intrinsic("zl_fake_clock_reset".to_string(), Vec::new(), Ty::Void);
            }
            if name == "step" {
                // `step(dt)`：推进**虚拟时间**（仅宿主档、仅 test 块）。
                // 时长在 MIR 里是**毫秒整数**（`Duration` 没有 MIR 类型），所以只收字面量；
                // 变量时长会明确报错，而不是静默当 0。
                let ms = match args.first().map(|a| self.expr(*a, Some(Ty::Duration))) {
                    Some(Expr::Const(Const::Int(v), _)) if v >= 0 => v as u32,
                    _ => {
                        let span = self.span(node);
                        self.unsupported(
                            span,
                            "step 的参数必须是时长字面量（如 `step(10ms)`）—— 变量时长尚未支持",
                        );
                        return Expr::Const(Const::Int(0), Ty::U8);
                    }
                };
                return Expr::Intrinsic(
                    "zl_step_ms".to_string(),
                    vec![Expr::Const(Const::Int(ms as i128), Ty::U32)],
                    Ty::Void,
                );
            }
            if matches!(name, "min" | "max" | "clamp" | "abs") {
                // 类型由实参（或 HIR 记录的返回类型）决定：`ctx` 是多态的
                let lowered: Vec<Expr> = args.iter().map(|a| self.expr(*a, None)).collect();
                // 表达式类型：HIR 已按实参定型（`abs` 还会转无符号）
                let arg_ty = lowered.first().map(|e| e.ty()).unwrap_or(Ty::Error);
                let res_ty = self
                    .hir_ty_mut(node)
                    .filter(|t| *t != Ty::Error)
                    .unwrap_or(arg_ty);
                // 辅助名按**实参类型**选：`abs(-7i16)` 要调 `zl_abs_i16`（结果是 u16）
                let helper_ty = if name == "abs" { arg_ty } else { res_ty };
                if let Some(suffix) = intrinsic_suffix(helper_ty) {
                    let helper = format!("zl_{name}_{suffix}");
                    return Expr::Intrinsic(helper, lowered, res_ty);
                }
                let span = self.span(node);
                self.unsupported(span, &format!("内建 {name} 的类型 {}", helper_ty.c_name()));
                return Expr::Const(Const::Int(0), Ty::U8);
            }
        }
        // 其它（板级/芯片包路径等）：后端尚不支持
        let span = self.span(node);
        // 变体构造（首字母大写）落到这里，几乎总是"联合类型没解析出来"：
        // 单独说「调用 Lux」指不到真因，这里把这两件事都说清楚。
        let looks_like_variant = path.len() == 1
            && path[0]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_uppercase());
        if looks_like_variant {
            self.unsupported(
                span,
                &format!(
                    "变体构造 `{}`：联合类型没有解析出来（该名字既不是已知变体、也不是本模块函数）——\
                     若联合声明在**依赖包**里，见待办 S8",
                    path.join(".")
                ),
            );
        } else {
            self.unsupported(span, &format!("调用 {}", path.join(".")));
        }
        Expr::Const(Const::Int(0), Ty::U8)
    }

    /// 字面量常量求值（常量与状态初值用）。
    /// 下标赋值的目标：`state.buf[i]` / `local[i]`。
    fn index_target(&mut self, node: NodeId) -> Option<Target> {
        let kids: Vec<NodeId> = self.cst.node_children(node).collect();
        let (Some(base), Some(index)) = (kids.first(), kids.get(1)) else {
            return None;
        };
        let path = self.path_names(*base);
        // 数组形参是**只读**的：写不了，所以不需要别名分析。
        // 真要写（`inout`）是决策 1 路线的第二步，这里如实报错、说清原因。
        if path.len() == 1 && self.readonly_params.contains(path[0]) {
            let span = self.span(node);
            self.unsupported(
                span,
                &format!(
                    "写数组形参 `{}`（数组形参目前是**只读**的：能读、不能写。要写请等受限 `inout` 支持）",
                    path[0]
                ),
            );
            return None;
        }
        let (name, is_state) = if path.first().copied() == Some("state") {
            (path.get(1).copied().unwrap_or("?").to_string(), true)
        } else if path.len() == 1 {
            (path[0].to_string(), false)
        } else {
            let span = self.span(node);
            self.unsupported(span, "该赋值目标（只支持 state.字段[i] 与 局部数组[i]）");
            return None;
        };
        let bt = self.hir_ty_mut(*base);
        if bt == Some(Ty::Buf) {
            let cap = match self.hir.type_of(*base) {
                Some(zl_hir::Type::Buf(n)) => *n,
                _ => 0,
            };
            let index = self.expr(*index, Some(Ty::U32));
            return Some(Target::BufIndex {
                name,
                is_state,
                index: Box::new(index),
                cap,
            });
        }
        let Some(Ty::Array(idx)) = bt else {
            let span = self.span(node);
            self.unsupported(span, "下标赋值的基底不是数组或 Buf");
            return None;
        };
        let (len, elem) = self
            .out
            .array(idx)
            .map(|a| (a.len, a.elem))
            .unwrap_or((1, Ty::U8));
        let index = self.expr(*index, Some(Ty::U32));
        Some(Target::Index {
            name,
            is_state,
            index: Box::new(index),
            len,
            elem,
        })
    }

    /// `state.ps[i].x = …`：下标 + 字段路径。
    ///
    /// 按后缀链剥：最外层是字段名，往里是 `IndexExpr(基底, 下标)`。
    fn index_path_target(&mut self, node: NodeId) -> Option<Target> {
        // 字段路径：从最外层往里收集字段名，直到遇到下标表达式
        let mut path: Vec<String> = Vec::new();
        let mut cur = node;
        loop {
            match self.cst.kind(cur) {
                K::MemberExpr => {
                    let fname = self
                        .cst
                        .token_children(cur)
                        .filter(|t| t.kind == K::Ident)
                        .map(|t| t.text(self.src).to_string())
                        .last()?;
                    path.push(fname);
                    cur = self.cst.node_children(cur).next()?;
                }
                K::IndexExpr => break,
                _ => {
                    let span = self.span(cur);
                    self.unsupported(
                        span,
                        "该赋值目标（数组元素字段的基底要能追到 `state.数组字段[下标]`）",
                    );
                    return None;
                }
            }
        }
        path.reverse();
        let kids: Vec<NodeId> = self.cst.node_children(cur).collect();
        let (Some(base), Some(index)) = (kids.first(), kids.get(1)) else {
            return None;
        };
        let base_path = self.path_names(*base);
        if base_path.first().copied() != Some("state") || base_path.len() != 2 {
            let span = self.span(cur);
            self.unsupported(
                span,
                "该赋值目标（元素字段的赋值目前只支持 `state.数组字段[下标].字段 = …`）",
            );
            return None;
        }
        let field = base_path[1].to_string();
        let bt = self.hir_ty_mut(*base);
        let Some(Ty::Array(idx)) = bt else {
            let span = self.span(cur);
            self.unsupported(span, "下标赋值的基底不是数组");
            return None;
        };
        let (len, elem) = self
            .out
            .array(idx)
            .map(|a| (a.len, a.elem))
            .unwrap_or((1, Ty::U8));
        // 字段路径必须能在元素类型里逐级查到（查不到就报出来，别留给后端）
        let mut cur_ty = elem;
        for f in &path {
            let Ty::Record(ri) = cur_ty else {
                let span = self.span(node);
                self.unsupported(span, &format!("`{f}` 的基底不是记录：{cur_ty:?}"));
                return None;
            };
            let fty = self
                .out
                .records
                .get(ri as usize)
                .and_then(|r| r.fields.iter().find(|(n, _)| n == f).map(|(_, t)| *t));
            let Some(fty) = fty else {
                let span = self.span(node);
                self.unsupported(span, &format!("记录里没有字段 `{f}`"));
                return None;
            };
            cur_ty = fty;
        }
        let index = self.expr(*index, Some(Ty::U32));
        Some(Target::IndexPath {
            field,
            index: Box::new(index),
            len,
            path,
        })
    }

    /// 检查「签名未知」的实参：期望类型未知（`Ty::Error`），不做类型检查。
    fn check_args_unknown(&mut self, args: Option<NodeId>) {
        if let Some(a) = args {
            for arg in self.cst.children_of_kind(a, K::Arg) {
                if let Some(e) = self.cst.node_children(arg).last() {
                    self.expr(e, Some(Ty::Error));
                }
            }
        }
    }

    /// 状态字段初值：标量字面量或联合变体。
    fn init_of(&mut self, node: NodeId, ty: Ty) -> Init {
        // 数组字面量初值：`buf: u16[3] = [1u16, 2u16, 3u16]`
        // （以前这里没有分支，落到 `const_value` 返回 None，被报成"非常量的状态初值"）
        if let Ty::Array(elem_idx) = ty {
            let Some(def) = self.out.array(elem_idx) else {
                let span = self.span(node);
                self.unsupported(span, "未知的数组类型");
                return Init::Scalar(Const::Int(0));
            };
            let (elem_ty, len) = (def.elem, def.len as usize);
            if self.cst.kind(node) == K::ArrayLit {
                let elems: Vec<NodeId> = self
                    .cst
                    .children_of_kind(node, K::Arg)
                    .into_iter()
                    .filter_map(|a| self.cst.node_children(a).last())
                    .collect();
                if elems.len() != len {
                    let span = self.span(node);
                    self.unsupported(
                        span,
                        &format!(
                            "数组初值的元素个数（写了 {} 个，类型要求 {} 个）",
                            elems.len(),
                            len
                        ),
                    );
                }
                let inits: Vec<Init> = elems.iter().map(|e| self.init_of(*e, elem_ty)).collect();
                return Init::ArrayLit(inits);
            }
        }
        // `Buf` 的状态初值：只接受 `0`（整块零初始化）。运行期构造请用局部变量。
        if ty == Ty::Buf {
            if let Some(Const::Int(0)) = self.const_value(node) {
                return Init::Scalar(Const::Int(0));
            }
            let span = self.span(node);
            self.unsupported(
                span,
                "Buf 状态字段的初值（目前只支持 `0` 零初始化；要拼内容请在函数里 `write_*`）",
            );
            return Init::Scalar(Const::Int(0));
        }
        if let Ty::Union(idx) = ty {
            let path = self.path_names(node);
            if let (Some(v), Some(u)) = (path.first(), self.out.union(idx)) {
                if let Some(i) = u.variants.iter().position(|vd| vd.name == *v) {
                    return Init::Variant(i as u16);
                }
            }
            let span = self.span(node);
            self.unsupported(span, "联合字段的初值（需写明变体名）");
            return Init::Variant(0);
        }
        if let Ty::Record(idx) = ty {
            let fields = self
                .out
                .records
                .get(idx as usize)
                .map(|r| r.fields.clone())
                .unwrap_or_default();
            let rec_name = self
                .out
                .records
                .get(idx as usize)
                .map(|r| r.name.clone())
                .unwrap_or_default();
            let args = self.named_args(node);
            let mut inits: Vec<Init> = Vec::new();
            let mut all_const = true;
            for (fname, fty) in &fields {
                match args.iter().find(|(n, _)| n == fname) {
                    Some((_, a)) => {
                        let i = self.init_of(*a, *fty);
                        // `RecordLit` / `ArrayLit` 也算常量：嵌套记录 `Out(i = In(a = 7i16))`
                        // 与记录里的数组 `W(buf = [1, 2, 3])` 的各层若真非常量，
                        // 会在递归的 `init_of` 里各自报出 E8002。
                        if !matches!(
                            i,
                            Init::Scalar(_)
                                | Init::Variant(_)
                                | Init::RecordLit(_)
                                | Init::ArrayLit(_)
                        ) {
                            all_const = false;
                        }
                        inits.push(i);
                    }
                    None => {
                        // 有默认值的字段可以省：默认值必须是编译期常量（HIR 已求好），
                        // 所以它本身就是合法的常量初值。
                        match self
                            .hir
                            .record_defaults
                            .get(&rec_name)
                            .and_then(|m| m.get(fname))
                        {
                            Some(zl_hir::ConstDefault::Int(v)) => {
                                inits.push(Init::Scalar(Const::Int(*v)))
                            }
                            Some(zl_hir::ConstDefault::Bool(b)) => {
                                inits.push(Init::Scalar(Const::Bool(*b)))
                            }
                            None => {
                                all_const = false;
                                inits.push(Init::Scalar(Const::Int(0)));
                            }
                        }
                    }
                }
            }
            if all_const {
                return Init::RecordLit(inits);
            }
            let span = self.span(node);
            self.unsupported(span, "记录初值（各字段必须是编译期常量）");
            return Init::RecordLit(inits);
        }
        match self.const_value(node) {
            Some(c) => Init::Scalar(c),
            // 常量引用（含跨模块 `driver.DEFAULT`）：初值内联该常量的值
            None if self.const_ref_value(node).is_some() => {
                Init::Scalar(self.const_ref_value(node).unwrap_or(Const::Int(0)))
            }
            None => {
                let span = self.span(node);
                self.unsupported(span, "非常量的状态初值");
                Init::Scalar(Const::Int(0))
            }
        }
    }

    /// 字面量常量求值（常量与状态初值用）。
    /// 按名字找记录类型（`Type::Record` 的 C 名 = HIR 里的限定名）。
    fn record_ty_by_name(&self, name: &str) -> Option<Ty> {
        let qualified = format!("{}{}", self.prefix, name);
        self.out
            .records
            .iter()
            .position(|r| r.name == qualified || r.name == name)
            .map(|i| Ty::Record(i as u16))
    }

    /// 调用式里的具名实参：`Point(x = 1, y = 2)` → [(x, 节点), (y, 节点)]。
    /// 取某个记录字段的默认值表达式（没有默认值就补零 —— HIR 已经报过错了）。
    fn default_expr(&self, record: &str, field: &str, fty: Ty) -> Expr {
        match self
            .hir
            .record_defaults
            .get(record)
            .and_then(|m| m.get(field))
        {
            Some(zl_hir::ConstDefault::Int(v)) => Expr::Const(Const::Int(*v), fty),
            Some(zl_hir::ConstDefault::Bool(b)) => Expr::Const(Const::Bool(*b), fty),
            None => Expr::Const(Const::Int(0), fty),
        }
    }

    fn named_args(&self, node: NodeId) -> Vec<(String, NodeId)> {
        let Some(args) = self.cst.child_of_kind(node, K::ArgList) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for a in self.cst.children_of_kind(args, K::Arg) {
            let name = self
                .cst
                .token_children(a)
                .find(|t| t.kind == K::Ident)
                .map(|t| t.text(self.src).to_string());
            let value = self.cst.node_children(a).last();
            if let (Some(n), Some(v)) = (name, value) {
                out.push((n, v));
            }
        }
        out
    }

    /// 记录字段访问链：`p.x`、`state.p.x`、`state.p.q.x` → 逐级取字段的表达式。
    fn field_chain(&mut self, path: &[&str]) -> Option<Expr> {
        let (mut ty, rest, base): (Ty, &[&str], Expr) = if path.first().copied() == Some("state") {
            if path.len() < 3 {
                return None;
            }
            let f = path[1];
            let ty = self
                .out
                .state
                .iter()
                .find(|s| s.name == f)
                .map(|s| s.ty)
                .or_else(|| {
                    // 状态字段可能尚未登记（函数体先于 state 降级）：从 HIR 查
                    self.hir
                        .items
                        .iter()
                        .find(|i| i.kind == zl_hir::ItemKind::State)
                        .and_then(|i| self.cst.child_of_kind(i.node, K::RecordType))
                        .and_then(|rt| {
                            self.cst
                                .children_of_kind(rt, K::FieldDecl)
                                .into_iter()
                                .find(|d| self.idents(*d).first().copied() == Some(f))
                        })
                        .and_then(|d| self.cst.child_of_kind(d, K::TypeExpr))
                        .and_then(|te| self.hir.type_of(te).cloned())
                        .and_then(|t| self.map_ty_mut(&t))
                })?;
            (ty, &path[2..], Expr::StateField(f.to_string(), ty))
        } else {
            let mut it = path.iter();
            let name = it.next()?;
            let ty = self.lookup_local_ir(name)?;
            (ty, &path[1..], Expr::Local(name.to_string(), ty))
        };
        let mut cur = base;
        for f in rest {
            let Ty::Record(i) = ty else {
                return None;
            };
            let (_, ft) = self
                .out
                .records
                .get(i as usize)?
                .fields
                .iter()
                .find(|(n, _)| n == f)?
                .clone();
            cur = Expr::Field(Box::new(cur), f.to_string(), ft);
            ty = ft;
        }
        Some(cur)
    }

    /// 局部变量的 IR 类型。
    fn lookup_local_ir(&self, name: &str) -> Option<Ty> {
        self.scopes.iter().rev().find_map(|s| s.get(name).copied())
    }

    /// 名字（或 `别名.名字`）指向的**标量**常量值。
    ///
    /// 数组常量返回 `None`：这条路径的用途是"把常量引用内联成标量初值"，
    /// 数组没有标量形态（见 `zl_mir::Init::scalar`）。
    fn const_ref_value(&self, node: NodeId) -> Option<Const> {
        let path = self.path_names(node);
        let q = match path.len() {
            1 => format!("{}{}", self.prefix, path[0]),
            2 => format!("{}{}", self.imports.get(path[0])?, path[1]),
            _ => return None,
        };
        self.out.const_of(&q).and_then(|c| c.value.scalar())
    }

    fn const_value(&self, node: NodeId) -> Option<Const> {
        match self.cst.kind(node) {
            K::Literal => {
                let kind = self.cst.token_children(node).next().map(|t| t.kind)?;
                match kind {
                    K::KwTrue => Some(Const::Bool(true)),
                    K::KwFalse => Some(Const::Bool(false)),
                    K::Int => {
                        let text = self.token_text(node, K::Int)?;
                        Some(Const::Int(parse_int_literal(text).0.unwrap_or(0)))
                    }
                    K::Float => {
                        let text = self.token_text(node, K::Float)?;
                        let v: f64 = text
                            .trim_end_matches(|c: char| c.is_ascii_alphabetic())
                            .parse()
                            .ok()?;
                        Some(Const::Float(v))
                    }
                    // 时间字面量（`0ms` / `1s` / `500us`）：本质是**毫秒整数**，
                    // 所以它是编译期常量。少了这一支，`t: Duration = 0ms` 会被报成
                    // 「非常量的状态初值」（两个后端都编不过）。
                    K::Duration => {
                        let text = self.token_text(node, K::Duration)?;
                        Some(Const::Int(i128::from(parse_duration_ms(text)?)))
                    }
                    _ => None,
                }
            }
            K::ParenExpr => self
                .cst
                .node_children(node)
                .next()
                .and_then(|n| self.const_value(n)),
            // 一元负号：`-3i16` —— 常量折叠要认，否则状态初值里的负数会被报成"非常量"
            K::UnaryExpr => {
                let text: String = self
                    .cst
                    .token_children(node)
                    .map(|t| t.text(self.src))
                    .collect::<Vec<_>>()
                    .join("");
                if text.trim() != "-" {
                    return None;
                }
                let inner = self.cst.node_children(node).next()?;
                match self.const_value(inner)? {
                    Const::Int(v) => Some(Const::Int(-v)),
                    // **f32 负常量**（task-219d 发现）：以前 `Const::Float` 落进 `other`
                    // 分支**原样返回** ⇒ 状态初值 `a: f32 = -2.0` 被静默存成 **+2.0**
                    // （AVR sim 实测 0x40000000）。这里必须真的取负。
                    Const::Float(v) => Some(Const::Float(-v)),
                    other => Some(other),
                }
            }
            _ => None,
        }
    }
}

/// 内建辅助函数名的类型后缀（`min`/`max`/`clamp`/`abs` 的类型化实现）。
fn intrinsic_suffix(ty: Ty) -> Option<&'static str> {
    match ty {
        Ty::U8 => Some("u8"),
        Ty::U16 => Some("u16"),
        Ty::U32 => Some("u32"),
        Ty::I8 => Some("i8"),
        Ty::I16 => Some("i16"),
        Ty::I32 => Some("i32"),
        Ty::F32 => Some("f32"),
        _ => None,
    }
}

/// 规范返回类型 → IR 类型（`ctx` 与内建联合返回 `None`，由 HIR 记录的类型决定）。
fn std_ret_ty(ret: &zl_spec::StdRet) -> Option<Ty> {
    match ret {
        zl_spec::StdRet::Ty(t) => Ty::from_std(*t),
        zl_spec::StdRet::Ctx => None,
        zl_spec::StdRet::Union(_) => None,
    }
}

/// `SyntaxKind` → 二元运算。
fn bin_op(k: K) -> Option<BinOp> {
    Some(match k {
        K::Plus => BinOp::Add,
        K::Minus => BinOp::Sub,
        K::Star => BinOp::Mul,
        K::Slash => BinOp::Div,
        K::Percent => BinOp::Rem,
        K::PlusWrap => BinOp::AddWrap,
        K::MinusWrap => BinOp::SubWrap,
        K::StarWrap => BinOp::MulWrap,
        K::PlusSat => BinOp::AddSat,
        K::MinusSat => BinOp::SubSat,
        K::StarSat => BinOp::MulSat,
        K::PlusChk => BinOp::AddChk,
        K::MinusChk => BinOp::SubChk,
        K::StarChk => BinOp::MulChk,
        K::Shl => BinOp::Shl,
        K::Shr => BinOp::Shr,
        K::KwAnd => BinOp::And,
        K::KwOr => BinOp::Or,
        K::KwXor => BinOp::Xor,
        K::EqEq => BinOp::Eq,
        K::NotEq => BinOp::Ne,
        K::Lt => BinOp::Lt,
        K::LtEq => BinOp::Le,
        K::Gt => BinOp::Gt,
        K::GtEq => BinOp::Ge,
        _ => return None,
    })
}

/// `100ms` / `2s` / `500us` → 毫秒（必须能整除到整数毫秒）。
fn parse_duration_ms(text: &str) -> Option<u64> {
    let digits: String = text
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '_')
        .collect();
    let unit: String = text
        .chars()
        .skip_while(|c| c.is_ascii_digit() || *c == '_')
        .collect();
    let v: u64 = digits.replace('_', "").parse().ok()?;
    match unit.as_str() {
        "ms" => Some(v),
        "s" => v.checked_mul(1000),
        "us" if v % 1000 == 0 => Some(v / 1000),
        _ => None,
    }
}

/// 把字符串字面量的**原始文本**（含两侧引号）按 `spec/syntax.md` §1.2 的转义表解码成字节。
///
/// 转义表：`\n` `\r` `\t` `\\` `\"` `\0` `\xNN` `\u{...}`；其它 → `E1005`（**词法**报，
/// 到不了这里）。`\xNN` 恰好两位（词法保证），`\u{...}` 是码点 → UTF-8 字节。
///
/// **为什么必须在这里解码、不能在 C 侧"交给 C 编译器解释"**（实测踩过）：
/// 生成 C 里字符串要经过 cgen 的**重新编码**（每个字节写成 C 字面量），而只要重新编码就
/// 必须先把源码的转义解出来，否则 `\` 会被转义成 `\\`、`"A\x41B"` 原样打印 `A\x41B`；
/// 反过来若真的原样塞进 C 字面量，C 的 `\x` 是**贪婪的**：`"\x41B"` 会被并成 `0x41B`
/// 再截断成一个字节 —— 两种后果都是静默错。唯一自洽的做法：**MIR 解码成字节、
/// cgen 逐字节重编码**（八进制，见 `zl-cgen::c_bytes`）。
///
/// 词法已经校验过转义合法性（非法即 `E1005`，编译到不了这里）；本函数对残缺输入
/// 采取"保留原字节"的保守处理，不 panic、不猜。
fn decode_str_literal(raw: &str) -> Vec<u8> {
    let body = raw.strip_prefix('"').unwrap_or(raw);
    let body = body.strip_suffix('"').unwrap_or(body);
    let b = body.as_bytes();
    let hex = |c: u8| (c as char).to_digit(16);
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0usize;
    while i < b.len() {
        if b[i] != b'\\' {
            // 逐字节复制：非 ASCII 的 UTF-8 序列原样保留（续字节都 ≥ 0x80，不会误判 `\`）
            out.push(b[i]);
            i += 1;
            continue;
        }
        i += 1;
        let Some(&c) = b.get(i) else { break };
        i += 1;
        match c {
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'\\' => out.push(b'\\'),
            b'"' => out.push(b'"'),
            b'0' => out.push(0),
            b'x' => {
                let hi = b.get(i).copied().and_then(hex);
                let lo = b.get(i + 1).copied().and_then(hex);
                match (hi, lo) {
                    (Some(hi), Some(lo)) => {
                        out.push((hi * 16 + lo) as u8);
                        i += 2;
                    }
                    // 词法已报 E1005；保留原字节，不猜
                    _ => out.push(b'\\'),
                }
            }
            b'u' => {
                let mut j = i;
                let mut v: u32 = 0;
                let mut n = 0u32;
                let closed = if b.get(j) == Some(&b'{') {
                    j += 1;
                    while let Some(d) = b.get(j).copied().and_then(hex) {
                        v = v.saturating_mul(16).saturating_add(d);
                        n += 1;
                        j += 1;
                    }
                    n > 0 && b.get(j) == Some(&b'}')
                } else {
                    false
                };
                match (closed, char::from_u32(v)) {
                    (true, Some(ch)) => {
                        let mut buf = [0u8; 4];
                        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        i = j + 1;
                    }
                    // 非法码点/残缺：词法已报 E1005；保留原字节
                    _ => out.push(b'\\'),
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// 降级选项。
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// **debug 档**吗（`zl build` 不带 `--release` 时为真）。
    ///
    /// 为假时 `dbg.*`（`Stmt::Dbg`）**整段剔除**：release 档零体积、零运行开销，
    /// 而且生成的 C 里一个 `zl_dbg_*` 都不出现（可执行断言）。
    pub debug: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options { debug: true }
    }
}

/// 一条引脚绑定（传给 MIR）：`(端口, 位, 低电平有效, 开漏输出)`。
///
/// 与 `zl_hir::PinBinding` 的前四个字段同序（名字在外层 map 的 key 里）；单列成别名
/// 是因为 `HashMap<String, (u8, u8, bool, bool)>` 会触发 `clippy::type_complexity`，
/// 而且"后两个 bool 是电气形态"值得有个名字。
pub type PinTuple = (u8, u8, bool, bool);

/// 一个模块的降级输入。
pub struct UnitInput<'a> {
    /// C 符号前缀（根模块为空）。
    pub prefix: &'a str,
    /// 别名 → 被导入模块的前缀（跨模块引用用）。
    pub imports: &'a HashMap<String, String>,
    /// 本模块的引脚绑定：periph 名 → （端口, 位, 低电平有效）。
    pub pins: &'a HashMap<String, PinTuple>,
    /// 源码。
    pub src: &'a str,
    /// CST。
    pub cst: &'a Cst,
    /// 该模块的类型分析。
    pub hir: &'a Analysis,
    /// 该模块的**调试打印绑定**：`Dbg` 外设名 → （串口外设名, 是否本模块局部）。
    pub debug_bindings: &'a [(String, String, bool)],
    /// 是否是应用（根）模块。
    pub is_root: bool,
}

/// 把多个模块降级成**一个**目标程序（依赖在前，根在最后）。
pub fn lower_units(units: &[UnitInput<'_>], opts: Options) -> Lowered {
    let mut out = Program::default();
    let mut diagnostics = Vec::new();
    for u in units {
        let mut l = Lowerer {
            src: u.src,
            cst: u.cst,
            hir: u.hir,
            out: std::mem::take(&mut out),
            diagnostics: Vec::new(),
            scopes: Vec::new(),
            fake_binds: Vec::new(),
            ret: Ty::Void,
            task_seq: l_next_seq(&out),
            prefix: u.prefix.to_string(),
            imports: u.imports.clone(),
            pins: u.pins.clone(),
            readonly_params: std::collections::HashSet::new(),
            handle_params: std::collections::HashMap::new(),
            handle_locals: std::collections::HashMap::new(),
            pwm_center: Vec::new(),
            i2c10: Vec::new(),
            uart_baud_timer: Vec::new(),
            uart_12t: Vec::new(),
            uart_mode: Vec::new(),
            adc_trigger: Vec::new(),
            uart_rx_isr: Vec::new(),
            uart_tx_isr: Vec::new(),
            adc_irq: Vec::new(),
            adc_irq_prio: Vec::new(),
            pwm_irq: Vec::new(),
            pwm_cc_irq: Vec::new(),
            pwm_irq_prio: Vec::new(),
            uart_irq_prio: Vec::new(),
            inout_params: std::collections::HashSet::new(),
            debug_bindings: u.debug_bindings,
            debug: opts.debug,
        };
        if u.is_root {
            l.run_root();
            inject_center_stmts(&mut l.out, &l.pwm_center);
            inject_i2c10_stmts(&mut l.out, &l.i2c10);
            inject_uart_timer_stmts(&mut l.out, &l.uart_baud_timer);
            inject_uart_12t_stmts(&mut l.out, &l.uart_12t);
            inject_uart_mode_stmts(&mut l.out, &l.uart_mode);
            inject_adc_trigger_stmts(&mut l.out, &l.adc_trigger);
            inject_uart_rx_isr_stmts(&mut l.out, &l.uart_rx_isr);
            inject_uart_tx_isr_stmts(&mut l.out, &l.uart_tx_isr);
            inject_adc_irq_stmts(&mut l.out, &l.adc_irq);
            inject_adc_irq_prio_stmts(&mut l.out, &l.adc_irq_prio);
            inject_pwm_irq_stmts(&mut l.out, &l.pwm_irq);
            inject_pwm_cc_irq_stmts(&mut l.out, &l.pwm_cc_irq);
            inject_pwm_irq_prio_stmts(&mut l.out, &l.pwm_irq_prio);
            inject_uart_prio_stmts(&mut l.out, &l.uart_irq_prio);
        } else {
            l.run_dep();
        }
        out = l.out;
        diagnostics.append(&mut l.diagnostics);
    }
    Lowered {
        program: out,
        diagnostics,
    }
}

/// **端口字母/数字 → 端口索引**（`zl_mir::Periph.pin` 第一个字段的口径）。
///
/// ⚠️ **与 `zl_pkg::port_index` 是同一张映射表**（`A`=0、`B`=1、`C`=2、`D`=3、
/// `'0'..'9'` → 0..9、其余 `0xFF`）。为什么不直接调它：`zl-pkg` 是**构建层**
///（它反过来依赖 `zl-hir`），而 `zl-mir` 是目标无关 IR —— 让 IR 依赖包管理器会把
/// `zl-pkg` → `zl-hir` → `zl-mir`?? 这是反向依赖链（会成环）。所以这里只保留这一件
/// 小映射；**测试钉住它**（`port_index_matches_pkg_contract` 与本文件的跨包 e2e
/// 同时断言 `PC13 → (2, 13)`，一旦 `zl_pkg::port_index` 变口径就会红）。
fn port_index_of(letter: char) -> u8 {
    match letter {
        '0'..='9' => letter as u8 - b'0',
        _ => match letter.to_ascii_uppercase() {
            'A' => 0,
            'B' => 1,
            'C' => 2,
            'D' => 3,
            _ => 0xFF,
        },
    }
}

/// **`as` 需要运行期检查吗？**（`spec/type-system.md §3` 的转换表）
///
/// 规范把整数 `as` 分成三类：
/// * **窄 → 宽（同/跨符号性）**：先按数值扩展、无损 ⇒ **不检查**；
/// * **等宽（含跨符号性）**：位模式重解释（`-1i8 as u8 = 255`）⇒ **不检查**；
/// * **宽 → 窄**：数值语义、可能越界 ⇒ **运行期检查**（越界 trap `E4001`）。
///
/// 所以判据只有一条：两端都是整数且 `dst.bits() < src.bits()`。
/// 浮点转换（`i32 as f32` / `f32 as i32`）本轮不在范围内（`spec` 要求启用浮点；
/// 现有四后端对浮点各自点名/未实现），保持原 `Cast` 路径不动。
///
/// 这个函数是**四后端共用的唯一判据**（各后端只消费 `Expr::CastChecked`，不自己判）——
/// 少一处复制就少一处"某个后端忘了检查"。
fn cast_needs_runtime_check(from: Ty, to: Ty) -> bool {
    let bits = |t: Ty| match t {
        Ty::U8 | Ty::I8 => Some(8u32),
        Ty::U16 | Ty::I16 => Some(16),
        Ty::U32 | Ty::I32 => Some(32),
        Ty::U64 | Ty::I64 => Some(64),
        _ => None,
    };
    match (bits(from), bits(to)) {
        (Some(f), Some(t)) => t < f,
        _ => false,
    }
}

/// 读取 `periph` 声明里 `NAME = <整数字面量>` 的值。
fn node_setting_u32(cst: &Cst, src: &str, node: NodeId, key: &str) -> Option<u32> {
    let args = cst.child_of_kind(node, K::ArgList)?;
    for a in cst.children_of_kind(args, K::Arg) {
        let named = cst
            .token_children(a)
            .find(|t| t.kind == K::Ident)
            .map(|t| t.text(src) == key)
            .unwrap_or(false);
        if !named {
            continue;
        }
        let value = cst.node_children(a).last()?;
        let text = cst
            .token_children(value)
            .find(|t| t.kind == K::Int)
            .map(|t| t.text(src))?;
        return parse_int_literal(text)
            .0
            .and_then(|v| u32::try_from(v).ok());
    }
    None
}

/// 读取 `periph` 声明里 `NAME = <标识符>` 的符号值（如 `speed = Fast`、`parity = None`）。
///
/// 与 `node_setting_u32` 的区别只在取值形状：符号值是 `NameRef`（`spec/stdlib.json` 的
/// `config[].values`），不是整数字面量。取不到 / 不是标识符 ⇒ `None`（调用方决定怎么处理）。
fn node_setting_ident<'a>(cst: &Cst, src: &'a str, node: NodeId, key: &str) -> Option<&'a str> {
    let args = cst.child_of_kind(node, K::ArgList)?;
    for a in cst.children_of_kind(args, K::Arg) {
        let named = cst
            .token_children(a)
            .find(|t| t.kind == K::Ident)
            .map(|t| t.text(src) == key)
            .unwrap_or(false);
        if !named {
            continue;
        }
        let value = cst.node_children(a).last()?;
        return cst
            .token_children(value)
            .find(|t| t.kind == K::Ident)
            .map(|t| t.text(src));
    }
    None
}

/// 判断 `periph` 声明里是否有 `NAME = true` 这样的设置。
fn node_has_true_setting(cst: &Cst, src: &str, node: NodeId, key: &str) -> bool {
    let Some(args) = cst.child_of_kind(node, K::ArgList) else {
        return false;
    };
    for a in cst.children_of_kind(args, K::Arg) {
        let named = cst
            .token_children(a)
            .find(|t| t.kind == K::Ident)
            .map(|t| t.text(src) == key)
            .unwrap_or(false);
        if !named {
            continue;
        }
        let truthy = cst.token_children(a).any(|t| t.kind == K::KwTrue)
            || cst
                .node_children(a)
                .last()
                .map(|v| cst.token_children(v).any(|t| t.kind == K::KwTrue))
                .unwrap_or(false);
        if truthy {
            return true;
        }
    }
    false
}

/// 读取 `periph` 声明里 `NAME = true|false` 的**三态**布尔值：
/// `None` = 没写这一项、`Some(true)` / `Some(false)` = 写了的那个值。
///
/// 与 [`node_has_true_setting`] 的区别：那个只回答"是不是 true"（用于 `active_low`/
/// `open_drain` 这类"写了 true 才有意义"的开关）；这个要区分"**没写**"（后端按默认/单次）
/// 与"**显式写了 false**"（用户明确要求关闭），诊断才能说清是谁要求的。
fn node_setting_bool(cst: &Cst, src: &str, node: NodeId, key: &str) -> Option<bool> {
    let args = cst.child_of_kind(node, K::ArgList)?;
    for a in cst.children_of_kind(args, K::Arg) {
        let named = cst
            .token_children(a)
            .find(|t| t.kind == K::Ident)
            .map(|t| t.text(src) == key)
            .unwrap_or(false);
        if !named {
            continue;
        }
        // 值可能在 `Arg` 的直接 token 里，也可能在最后一个子节点里（与
        // `node_has_true_setting` 同一套取值形状），`true`/`false` 两种关键字都认。
        let mut kws = cst.token_children(a).map(|t| t.kind).chain(
            cst.node_children(a)
                .last()
                .into_iter()
                .flat_map(|v| cst.token_children(v).map(|t| t.kind)),
        );
        for k in &mut kws {
            match k {
                K::KwTrue => return Some(true),
                K::KwFalse => return Some(false),
                _ => {}
            }
        }
    }
    None
}

/// 追加模块时的任务序号（避免同名）。
fn l_next_seq(p: &Program) -> usize {
    p.tasks.len()
}

/// 便捷入口：解析 + 分析 + 降级。
pub fn compile(file: FileId, src: &str) -> (Lowered, Vec<Diagnostic>) {
    let p = zl_syntax::parse(file, src);
    let mut diags: Vec<Diagnostic> = p
        .errors
        .iter()
        .map(|e| {
            let mut d = Diagnostic::new(e.code).span(e.span);
            for (k, v) in &e.args {
                d = d.arg(k, v);
            }
            for n in &e.notes {
                d = d.note(n.clone());
            }
            d
        })
        .collect();
    if !p.errors.is_empty() {
        return (Lowered::default(), diags);
    }
    let hir = zl_hir::analyze(file, src, &p.cst);
    diags.extend(hir.diagnostics.iter().cloned());
    if !diags.is_empty() {
        return (Lowered::default(), diags);
    }
    let lowered = lower(src, &p.cst, &hir);
    diags.extend(lowered.diagnostics.iter().cloned());
    (lowered, diags)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zl_text::FileId;

    const APP: &str = r#"import "zhul/bluepill" as board

type Level = Dim | Bright

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1

const LIMIT: u16 = 30

state Night = {
  lux: u16 = 120
  bright: u8 = 0
  events: u16 = 0
}

fn dark(lux: u16) -> bool {
  lux <= LIMIT
}

every 100ms hard {
  state.lux = sun.read()
  state.bright = if dark(state.lux) { 100 } else { 0 }
  state.events = state.events +% 1
  led.set(dark(state.lux))
  lamp.set(state.bright)
}
"#;

    fn compile(src: &str) -> (Lowered, Vec<Diagnostic>) {
        super::compile(FileId(0), src)
    }

    fn codes(ds: &[Diagnostic]) -> Vec<&'static str> {
        ds.iter().map(|d| d.code()).collect()
    }

    /// **跨包外设的生产驱动**（task-52）：MIR 按 HIR 记录的导出属性合成
    /// **带引脚的真 periph**（`pin: Some((2, 13))`、`active_low` 继承板级包）；
    /// 生产调用降级成普通的 `Expr::Periph`（`fake: None`），走真实发射路径。
    /// **句柄作形参/返回值**（task-71）：MIR 里句柄就是 `Ty::Handle`，
    /// 返回值降成 `Stmt::Return(Some(Expr::Local(dev, Handle)))`，调用点传句柄形参。
    #[test]
    fn handle_param_and_return_are_lowered_as_handle_values() {
        let src = "fn use_(dev: Gpio.Output) {\n  dev.high()\n}\n\
                   fn id(dev: Gpio.Output) -> Gpio.Output {\n  dev\n}\n\
                   fn fwd(dev: Gpio.Output) {\n  use_(dev)\n}\n";
        let (p, ds) = compile(src);
        assert!(ds.is_empty(), "{:?}", codes(&ds));
        let fns = &p.program.fns;
        let id = fns.iter().find(|f| f.name == "id").expect("应有 id");
        assert_eq!(id.ret, Ty::Handle, "返回类型应是句柄");
        assert_eq!(id.params[0].1, Ty::Handle, "形参类型应是句柄");
        let ret_expr = match id.body.last() {
            Some(Stmt::Return(Some(e))) => e,
            other => panic!("返回句柄应降成 Return(...)：{other:?}"),
        };
        assert!(
            matches!(ret_expr, Expr::Local(n, Ty::Handle) if n == "dev"),
            "返回句柄应降成 Local(dev, Handle)：{ret_expr:?}"
        );
        let fwd = fns.iter().find(|f| f.name == "fwd").expect("应有 fwd");
        let call = fwd
            .body
            .iter()
            .find_map(|s| match s {
                Stmt::Expr(Expr::Call(_, args, _)) => args.first().cloned(),
                _ => None,
            })
            .expect("fwd 应有函数调用");
        assert!(
            matches!(call, Expr::Local(ref n, Ty::Handle) if n == "dev"),
            "转发句柄形参应是 Local/dev/Handle：{call:?}"
        );
    }

    #[test]
    fn cross_package_production_use_synthesizes_real_periph() {
        let board = "import \"st/stm32f103c8t6\" as chip\n\
                     pub periph led1: Gpio.Output(active_low = true) on chip.pc13\n";
        let app = "import \"zhul/bluepill\" as board\n\
                   fn main() { board.led1.high() }\n";
        let chip = zl_hir::ChipInfo {
            package: "st/stm32f103c8t6".to_string(),
            interrupts: Vec::new(),
            pins: [(
                "pc13".to_string(),
                zl_hir::ChipPinInfo {
                    port: 'C',
                    bit: 13,
                    caps: vec!["Gpio.Output".to_string()],
                },
            )]
            .into_iter()
            .collect(),
        };
        let parsed: Vec<_> = [board, app]
            .iter()
            .map(|src| zl_syntax::parse(FileId(0), src))
            .collect();
        let inputs: Vec<zl_hir::ModuleInput<'_>> = vec![
            zl_hir::ModuleInput {
                debug: true,
                package: "zhul/bluepill",
                prefix: "zhul_bluepill__",
                src: board,
                cst: &parsed[0].cst,
                is_root: false,
                chip: Some(&chip),
                import_aliases: &[],
            },
            zl_hir::ModuleInput {
                debug: true,
                package: "app",
                prefix: "",
                src: app,
                cst: &parsed[1].cst,
                is_root: true,
                chip: Some(&chip),
                import_aliases: &[],
            },
        ];
        let proj = zl_hir::analyze_project(&inputs);
        assert!(
            proj.diagnostics.is_empty(),
            "{:?}",
            proj.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        let imports: HashMap<String, String> =
            [("board".to_string(), "zhul_bluepill__".to_string())]
                .into_iter()
                .collect();
        let empty_pins: HashMap<String, PinTuple> = HashMap::new();
        let no_imports: HashMap<String, String> = HashMap::new();
        let units = vec![
            UnitInput {
                prefix: "zhul_bluepill__",
                imports: &no_imports,
                pins: &empty_pins,
                src: board,
                cst: &parsed[0].cst,
                hir: &proj.modules[0],
                debug_bindings: &[],
                is_root: false,
            },
            UnitInput {
                prefix: "",
                imports: &imports,
                pins: &empty_pins,
                src: app,
                cst: &parsed[1].cst,
                hir: &proj.modules[1],
                debug_bindings: &[],
                is_root: true,
            },
        ];
        let l = lower_units(&units, Options { debug: true });
        assert!(
            l.diagnostics.is_empty(),
            "{:?}",
            l.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        // 合成的是**真外设**：引脚 + 极性来自板级包导出链
        let p = l
            .program
            .periph_of("zhul_bluepill__led1")
            .expect("应合成 zhul_bluepill__led1 句柄");
        assert_eq!(p.kind, "Gpio.Output");
        assert_eq!(p.pin, Some((2, 13)), "PC13 → 端口索引 2、位 13");
        assert!(p.active_low, "低电平有效要随导出链继承");
        // 方法调用是普通 periph 调用（没有替身）
        let main_fn = l
            .program
            .fns
            .iter()
            .find(|f| f.name == "main" || f.name.ends_with("main"))
            .expect("应有 main");
        let has_real_call = format!("{:?}", main_fn.body).contains("zhul_bluepill__led1")
            && format!("{:?}", main_fn.body).contains("fake: None");
        assert!(
            has_real_call,
            "生产调用应降级成普通外设调用：{:?}",
            main_fn.body
        );
    }

    /// **`as` 检查的类型判定表**（task-65）：只有"宽 → 窄"才发 `CastChecked`；
    /// 等宽（含跨符号性，位重解释）与窄→宽（数值扩展）保持普通 `Cast` —— 后者是
    /// `spec/type-system.md §3` 的承诺，也是"合法路径产物逐字节不变"的前提。
    #[test]
    fn cast_check_only_for_narrowing() {
        let lower = |src: &str| {
            let (l, ds) = compile(src);
            assert!(
                ds.is_empty(),
                "{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            );
            format!("{:?}", l.program.fns)
        };
        // 宽 → 窄：u16→u8 / u32→u8 / i16→u8 / i32→i8 都要检查
        for (src, want) in [
            (
                "fn f(x: u16) -> u8 { x as u8 }\nfn main() { let _ = f(1u16) }\n",
                true,
            ),
            (
                "fn f(x: u32) -> u8 { x as u8 }\nfn main() { let _ = f(1u32) }\n",
                true,
            ),
            (
                "fn f(x: i16) -> u8 { x as u8 }\nfn main() { let _ = f(1i16) }\n",
                true,
            ),
            (
                "fn f(x: i32) -> i8 { x as i8 }\nfn main() { let _ = f(1i32) }\n",
                true,
            ),
            // 窄 → 宽：不检查
            (
                "fn f(x: u8) -> u16 { x as u16 }\nfn main() { let _ = f(1u8) }\n",
                false,
            ),
            (
                "fn f(x: u8) -> u32 { x as u32 }\nfn main() { let _ = f(1u8) }\n",
                false,
            ),
            (
                "fn f(x: i8) -> i32 { x as i32 }\nfn main() { let _ = f(1i8) }\n",
                false,
            ),
            // 等宽（含跨符号性）：位重解释，不检查
            (
                "fn f(x: i8) -> u8 { x as u8 }\nfn main() { let _ = f(1i8) }\n",
                false,
            ),
            (
                "fn f(x: u16) -> i16 { x as i16 }\nfn main() { let _ = f(1u16) }\n",
                false,
            ),
            (
                "fn f(x: u32) -> i32 { x as i32 }\nfn main() { let _ = f(1u32) }\n",
                false,
            ),
        ] {
            let dbg = lower(src);
            assert_eq!(
                dbg.contains("CastChecked"),
                want,
                "{}：\n{dbg}",
                if want {
                    "宽→窄应发 CastChecked"
                } else {
                    "等宽/扩展不该发 CastChecked"
                }
            );
        }
    }

    /// **`test` 块直接读 `state`**（task-81）：`test` 降级成普通 MIR 函数，
    /// 块内 `state.n` 就是 `Expr::StateField`（不再需要只读访问器绕）。
    #[test]
    fn test_block_state_access_lowers_to_state_field() {
        let (l, ds) = compile(
            "state S = { n: u16 = 3 }\nfn main() {}\ntest \"t\" { assert state.n == 3u16 }",
        );
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert_eq!(l.program.tests.len(), 1, "应收集到 1 个 test");
        let func = l.program.tests[0].func.clone();
        let f = l
            .program
            .fns
            .iter()
            .find(|f| f.name == func)
            .expect("test 应降级成 MIR 函数");
        let dbg = format!("{:?}", f.body);
        assert!(
            dbg.contains("StateField(\"n\""),
            "test 块里的 state.n 应是 StateField：{dbg}"
        );
    }

    /// **`Can.recv() -> CanFrame | Empty`**（task-111）：`CanFrame` 是内建记录 ⇒
    /// 只有用到 `recv` 的程序才在 `program.records` 里登记它（懒登记），联合
    /// `ZlRet_Ok_CanFrame_Empty` 的载荷是 `Ty::Record`。**不用 `recv` 的程序表不变**。
    #[test]
    fn can_recv_registers_builtin_canframe_lazily() {
        let (l, ds) = compile(
            "periph bus: Can(bitrate = 500_000)\nstate S = { n: u32 = 0 }\n\
             fn main() {\n  match bus.recv() {\n    Ok(f) => { state.n = f.id }\n    Empty => { state.n = 0u32 }\n  }\n}\n",
        );
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let rec = l
            .program
            .records
            .iter()
            .find(|r| r.name == "CanFrame")
            .expect("用到 recv() 时应当登记 CanFrame 记录");
        let names: Vec<&str> = rec.fields.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["id", "ext", "rtr", "len", "data"], "字段声明序");
        // 联合载荷是记录
        let u = l
            .program
            .unions
            .iter()
            .find(|u| u.name == "ZlRet_Ok_CanFrame_Empty")
            .expect("应有 ZlRet_Ok_CanFrame_Empty 联合");
        assert!(
            matches!(
                u.variants
                    .iter()
                    .find(|v| v.name == "Ok")
                    .and_then(|v| v.payload),
                Some(Ty::Record(_))
            ),
            "Ok 载荷应是 Ty::Record：{:?}",
            u.variants
        );
        // 不用 recv 的程序不登记 CanFrame
        let (l2, ds2) = compile("periph bus: Can(bitrate = 500_000)\nfn main() {}\n");
        assert!(
            ds2.is_empty(),
            "{:?}",
            ds2.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            !l2.program.records.iter().any(|r| r.name == "CanFrame"),
            "不用 recv() 的程序不该登记 CanFrame（产物不变的前提）"
        );
    }

    /// **`CanFrame` 显式标注/别名**（task-115）：MIR 按名去重 intern 同一条记录
    /// （多处标注只登记一次）；不用 `CanFrame` 的程序 records 表为空（产物不变）。
    #[test]
    fn canframe_annotation_interns_record_once() {
        let (l, ds) = compile(
            "periph bus: Can(bitrate = 500_000)\n\
             fn id_of(f: CanFrame) -> u32 { f.id }\n\
             type Frame = CanFrame\n\
             fn id2(f: Frame) -> u32 { f.id }\n\
             fn main() {}\n",
        );
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let n = l
            .program
            .records
            .iter()
            .filter(|r| r.name == "CanFrame")
            .count();
        assert_eq!(
            n, 1,
            "多处标注（含别名）也只登记一条 CanFrame：{:?}",
            l.program.records
        );
        // 不用 CanFrame 的程序：records 表为空
        let (l2, ds2) = compile("fn main() {}\n");
        assert!(
            ds2.is_empty(),
            "{:?}",
            ds2.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            l2.program.records.is_empty(),
            "不用 CanFrame 的程序不该登记记录"
        );
    }

    #[test]
    fn lowers_demo_program() {
        let (l, ds) = compile(APP);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let p = &l.program;
        assert_eq!(p.periphs.len(), 3);
        assert_eq!(p.consts.len(), 1);
        assert_eq!(p.state.len(), 3);
        assert_eq!(p.fns.len(), 1);
        assert_eq!(p.tasks.len(), 1);
        assert_eq!(p.tasks[0].period_ms, 100);
        // 种类路径保留（方法签名按它查 spec/stdlib.json）
        assert_eq!(p.periphs[0].kind, "Gpio.Output");
        assert_eq!(
            zl_spec::kind_of_path(&p.periphs[1].kind).map(|k| k.family),
            Some("AnalogIn")
        );
        assert_eq!(
            zl_spec::kind_of_path(&p.periphs[2].kind).map(|k| k.family),
            Some("Pwm")
        );
        // 任务体：5 条语句
        assert_eq!(p.tasks[0].body.len(), 5);
        // `if` 表达式被降成 Expr::If
        let assign = &p.tasks[0].body[1];
        match assign {
            Stmt::Assign { value, .. } => assert!(matches!(value, Expr::If(..))),
            other => panic!("期望赋值，实际 {other:?}"),
        }
        // 函数体末尾是 return
        assert!(matches!(p.fns[0].body.last(), Some(Stmt::Return(Some(_)))));
        // 外设方法调用的返回类型
        match &p.tasks[0].body[3] {
            Stmt::Expr(Expr::Periph { ret, .. }) => assert_eq!(*ret, Ty::Void),
            other => panic!("期望外设调用，实际 {other:?}"),
        }
    }

    #[test]
    fn adc_configs_reach_the_periph_struct() {
        // `spec/stdlib.json` 的 `AnalogIn.config`：`resolution_bits: u32`、`continuous: bool`
        // （默认 false）。以前这两条配置**只到 HIR 就丢了**（MIR 的 `Periph` 没有字段）⇒
        // 后端读不到、配置被静默忽略。这条测试钉住"原样搬进 MIR"这一段：
        //   * 写了多少位就存多少（不是"支持/不支持"的判断——那是后端的事）；
        //   * `continuous` 是三态：没写 = None、显式 false = Some(false)、true = Some(true)
        //     （`None` 与 `Some(false)` 语义上都等于单次，但保留区别才能让诊断说清是谁要的）。
        let src = "periph lux:   AnalogIn(resolution_bits = 10, continuous = false) on board.ldr1\n\
                   periph raw:   Adc(resolution_bits = 12) on board.ldr2\n\
                   periph cont:  Adc(continuous = true) on board.ldr3\n\
                   periph plain: AnalogIn on board.ldr4\n\n\
                   fn main() {\n}\n";
        let (l, ds) = compile(src);
        assert!(
            ds.is_empty(),
            "配置应由 MIR 原样搬运（对不对由后端按芯片事实判断）：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let find = |name: &str| {
            l.program
                .periphs
                .iter()
                .find(|p| p.name == name)
                .unwrap_or_else(|| panic!("缺外设 {name}"))
        };
        let lux = find("lux");
        assert_eq!(
            lux.resolution_bits,
            Some(10),
            "resolution_bits 写 10 就存 10"
        );
        assert_eq!(
            lux.continuous,
            Some(false),
            "显式 false 要保留（不是 None）"
        );
        let raw = find("raw");
        assert_eq!(raw.resolution_bits, Some(12));
        assert_eq!(raw.continuous, None, "没写 continuous ⇒ None");
        let cont = find("cont");
        assert_eq!(cont.resolution_bits, None, "没写 resolution_bits ⇒ None");
        assert_eq!(cont.continuous, Some(true), "true 要原样带下去（后端点名）");
        let plain = find("plain");
        assert_eq!(plain.resolution_bits, None);
        assert_eq!(plain.continuous, None);
    }

    #[test]
    fn pwm_pair_carrier_configs_reach_the_program() {
        // `spec/stdlib.json` 的 `PwmPair.config` 在 task-72 新增三条 PCM carrier 配置
        // （`carrier_hz`/`carrier_duty`/`carrier_first_pulse`，TRM §36.3.3.3 p.1356-1358 与
        // `MCPWM_CARRIERx_CFG` p.1380）。它们**不放在 `Periph` 上**（加字段会破坏 AVR/8051
        // 后端测试的手搭 struct literal），而是原样搬进 `Program::pwm_pair_carrier`
        // （与 `periph_pin_b` 同一理由）；后端按 TRM 判定支持范围。
        let src = "periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, carrier_hz = 40_000_000, \
                   carrier_duty = 4, carrier_first_pulse = 2) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\n\
                   fn main() {\n}\n";
        let (l, ds) = compile(src);
        assert!(
            ds.is_empty(),
            "配置应由 MIR 原样搬运（对不对由后端按芯片事实判断）：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let c = l
            .program
            .pwm_pair_carrier
            .get("drv")
            .expect("carrier 配置应记进 Program::pwm_pair_carrier");
        assert_eq!(c.carrier_hz, Some(40_000_000), "carrier_hz 原样带下去");
        assert_eq!(c.carrier_duty, Some(4), "carrier_duty 原样带下去");
        assert_eq!(
            c.carrier_first_pulse,
            Some(2),
            "carrier_first_pulse 原样带下去"
        );
        // 没写 carrier ⇒ 映射里没有这个句柄（不会凭空产生默认值）
        let plain = "periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\nfn main() {\n}\n";
        let (l, ds) = compile(plain);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            l.program.pwm_pair_carrier.is_empty(),
            "没写 carrier 时不该有承载条目：{:?}",
            l.program.pwm_pair_carrier
        );
    }

    #[test]
    fn pwm_pair_fault_configs_reach_the_program() {
        // `PwmPair.config` 的 `fault_gpio`/`fault_polarity`/`fault_mode`（task-85）：
        // 原样搬进 `Program::pwm_pair_fault`（与 carrier 同一理由放 Program 级）。
        let src = "periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 6, \
                   fault_polarity = 0, fault_mode = 1, fault_cbc_pulse = 1) on chip.gpio4 {\n  \
                   pin_b = chip.gpio5\n}\n\n\
                   fn main() {\n}\n";
        let (l, ds) = compile(src);
        assert!(
            ds.is_empty(),
            "配置应由 MIR 原样搬运（支持性由后端判断）：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let f = l
            .program
            .pwm_pair_fault
            .get("drv")
            .expect("fault 配置应记进 Program::pwm_pair_fault");
        assert_eq!(f.fault_gpio, Some(6), "fault_gpio 原样带下去");
        assert_eq!(f.fault_polarity, Some(0), "fault_polarity 原样带下去");
        assert_eq!(f.fault_mode, Some(1), "fault_mode 原样带下去（1=CBC）");
        assert_eq!(
            f.fault_cbc_pulse,
            Some(1),
            "fault_cbc_pulse 原样带下去（1=TEP）"
        );
        // 没写 fault_* ⇒ 映射为空（不凭空产生默认值）
        let plain = "periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\nfn main() {\n}\n";
        let (l, ds) = compile(plain);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        assert!(
            l.program.pwm_pair_fault.is_empty(),
            "没写 fault 配置时不该有条目：{:?}",
            l.program.pwm_pair_fault
        );
    }

    #[test]
    fn pwm_configs_reach_the_periph_struct() {
        // `spec/stdlib.json` 的 `Pwm.config`：`hz: u32`、`invert: bool`（默认 false）、
        // `complementary: bool`（默认 false）、`dead_time_ns: u32`（无默认值）。
        // 在 task-28 之前，`invert`/`complementary`/`dead_time_ns` 三条**只到 HIR 就丢了**
        // （MIR 的 `Periph` 没有字段）⇒ 后端读不到、配置被静默忽略。这条测试钉住
        // "原样搬进 MIR"这一段（支持/不支持是后端的事）：
        //   * bool 配置是三态：没写 = None、显式 false = Some(false)、true = Some(true)；
        //   * `dead_time_ns` 写了就存数值（不是 0/1 布尔化）。
        // 每个程序单独 `compile` 一次：蓝丸板只有一个 `board.pwm1` 脚，同一声明里挂两个
        // `Pwm` 会命中"一个物理引脚只能被一个 kind 占用"（E9110）。
        let one = "import \"zhul/bluepill\" as board\n\n\
                   periph lamp: Pwm(hz = 1_000, invert = true, complementary = true, dead_time_ns = 500) on board.pwm1\n\n\
                   fn main() {\n}\n";
        let (l, ds) = compile(one);
        assert!(
            ds.is_empty(),
            "配置应由 MIR 原样搬运（对不对由后端按芯片事实判断）：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let lamp = l
            .program
            .periphs
            .iter()
            .find(|p| p.name == "lamp")
            .expect("缺外设 lamp");
        assert_eq!(lamp.hz, Some(1_000), "hz 仍按既有路径带下去");
        assert_eq!(lamp.invert, Some(true), "invert = true 要原样带下去");
        assert_eq!(lamp.complementary, Some(true), "complementary 也是三态");
        assert_eq!(lamp.dead_time_ns, Some(500), "dead_time_ns 存数值");

        // 显式 false 与"没写"要能区分（保留区别才能让诊断说清"是你显式要求的"）
        let explicit_false = "import \"zhul/bluepill\" as board\n\n\
                              periph lamp: Pwm(hz = 2_000, invert = false, complementary = false) on board.pwm1\n\n\
                              fn main() {\n}\n";
        let (l, ds) = compile(explicit_false);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let lamp = l.program.periphs.iter().find(|p| p.name == "lamp").unwrap();
        assert_eq!(lamp.invert, Some(false), "显式 false 不能变成 None");
        assert_eq!(lamp.complementary, Some(false));
        assert_eq!(lamp.dead_time_ns, None, "没写 dead_time_ns ⇒ None");

        // 全都没写 ⇒ 三个字段都是 None（默认极性/单路/无死区）
        let plain = "import \"zhul/bluepill\" as board\n\n\
                     periph lamp: Pwm(hz = 3_000) on board.pwm1\n\n\
                     fn main() {\n}\n";
        let (l, ds) = compile(plain);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let lamp = l.program.periphs.iter().find(|p| p.name == "lamp").unwrap();
        assert_eq!(lamp.invert, None);
        assert_eq!(lamp.complementary, None);
        assert_eq!(lamp.dead_time_ns, None);
    }

    #[test]
    fn reports_unsupported_constructs() {
        // 后端尚不支持：报 E8002（不静默生成错代码）
        // 剩下的是"后端尚不支持"的构造。
        // **数组作返回值自 task-189 起已开放**（语言层允许；AVR 后端已实现，其它后端在
        // 后端 E8002 点名）⇒ 它不再是 MIR 的"不支持"用例。
        let src = "every 500us {\n}";
        let (_, ds) = compile(src);
        assert!(
            codes(&ds).contains(&"E8002"),
            "{src} → {:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn reports_unknown_kind_and_method() {
        // 种类不在 spec/stdlib.json → E9208
        let (_, ds) = compile("periph p: Nope on board.x\n");
        assert!(
            codes(&ds).contains(&"E9208"),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        // 方法不在该种类上 → E2001（未解析的引用）
        let (_, ds) =
            compile("periph led: Gpio.Output on board.led1\nfn f() {\n  led.frobnicate()\n}\n");
        assert!(
            codes(&ds).contains(&"E2001"),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        // 实参个数/类型不符 → E3001
        let (_, ds) = compile("periph led: Gpio.Output on board.led1\nfn f() {\n  led.set(1)\n}\n");
        assert!(
            codes(&ds).contains(&"E3001"),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
    }

    #[test]
    fn lowers_union_and_match() {
        let src = r#"type Reading = Lux(u16) | NoData
type Phase = Red | Green
periph sun: AnalogIn on board.ldr1
state S = {
  phase: Phase = Red
  lux: u16 = 0
}
every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  state.phase = if state.lux < 30 { Red } else { Green }
}
"#;
        let (l, ds) = compile(src);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let p = &l.program;
        assert_eq!(p.unions.len(), 2);
        assert_eq!(p.unions[0].name, "Reading");
        assert_eq!(p.unions[0].variants[0].name, "Lux");
        assert_eq!(p.unions[0].variants[0].payload, Some(Ty::U16));
        assert_eq!(p.unions[0].variants[1].payload, None);
        // 状态初值是变体
        assert_eq!(p.state[0].init, Init::Variant(0));
        // 第一条语句是 match 表达式赋值
        match &p.tasks[0].body[0] {
            Stmt::Assign {
                value: Expr::Match { arms, ty, .. },
                ..
            } => {
                assert_eq!(*ty, Ty::U16);
                assert_eq!(arms.len(), 2);
                assert_eq!(arms[0].variant, 0);
                assert_eq!(
                    arms[0].binding.as_ref().map(|(n, t)| (n.as_str(), *t)),
                    Some(("v", Ty::U16))
                );
                assert_eq!(arms[1].variant, 1);
                assert!(arms[1].binding.is_none());
            }
            other => panic!("期望 match 赋值，实际 {other:?}"),
        }
        // 第二条里的 if 表达式分支是变体构造
        match &p.tasks[0].body[1] {
            Stmt::Assign {
                value: Expr::If(_, then, els, _),
                ..
            } => {
                assert!(
                    matches!(then.first(), Some(Stmt::Return(Some(Expr::Variant { .. })))),
                    "{then:?}"
                );
                assert!(
                    matches!(els.first(), Some(Stmt::Return(Some(Expr::Variant { .. })))),
                    "{els:?}"
                );
            }
            other => panic!("期望 if 赋值，实际 {other:?}"),
        }
    }

    #[test]
    fn lowers_after_oneshot_and_invariants() {
        let src = r#"type Phase = Red | Green
state S = {
  phase: Phase = Red
  n: u16 = 0
} invariant phase != Green or n >= 30
every 100ms {
  state.n = state.n +% 1
}
after 500ms {
  state.phase = Green
}
"#;
        let (l, ds) = compile(src);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let p = &l.program;
        assert_eq!(p.tasks.len(), 2);
        assert!(!p.tasks[0].oneshot, "every 不是一次性任务");
        assert_eq!(p.tasks[0].period_ms, 100);
        assert!(p.tasks[1].oneshot, "after 是一次性任务");
        assert_eq!(p.tasks[1].period_ms, 500);
        // 不变式带了源码文本，表达式引用的是 state 字段而不是局部变量
        assert_eq!(p.invariants.len(), 1);
        let (text, expr) = &p.invariants[0];
        assert_eq!(text, "phase != Green or n >= 30");
        assert!(
            format!("{expr:?}").contains("StateField"),
            "不变式应引用状态字段：{expr:?}"
        );
    }

    #[test]
    fn lowers_arrays_and_slices() {
        let src = r#"periph c: Uart(baud = 115_200) on board.usart1
state S = {
  buf: u8[16] = 0
}
every 100ms {
  let n: u16 = match c.take_line(inout state.buf) {
    got => got
    Empty => 0
  }
  c.write(state.buf)
}
"#;
        let (l, ds) = compile(src);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let p = &l.program;
        assert_eq!(p.arrays.len(), 1);
        assert_eq!(p.arrays[0].elem, Ty::U8);
        assert_eq!(p.arrays[0].len, 16);
        assert!(p.state[0].ty.is_array(), "{:?}", p.state[0].ty);
        assert_eq!(p.tasks[0].body.len(), 2);
        // 第一条：`let n: u16 = match take_line(inout state.buf) { … }`，实参是数组
        match &p.tasks[0].body[0] {
            Stmt::Let { name, ty, value } => {
                assert_eq!(name, "n");
                assert_eq!(*ty, Ty::U16);
                match value {
                    Expr::Match { scrutinee, .. } => match &**scrutinee {
                        Expr::Periph { method, args, .. } => {
                            assert_eq!(method, "take_line");
                            assert!(args[0].ty().is_array(), "{:?}", args[0].ty());
                        }
                        other => panic!("期望外设调用，实际 {other:?}"),
                    },
                    other => panic!("期望 match，实际 {other:?}"),
                }
            }
            other => panic!("期望 let，实际 {other:?}"),
        }
        // 第二条：`write(state.buf)`
        match &p.tasks[0].body[1] {
            Stmt::Expr(Expr::Periph { method, ret, .. }) => {
                assert_eq!(method, "write");
                assert_eq!(*ret, Ty::Void);
            }
            other => panic!("期望外设调用，实际 {other:?}"),
        }
    }

    #[test]
    fn lowers_event_handlers() {
        let src = r#"import "zhul/bluepill" as board
periph console: Uart(baud = 115_200) on board.usart1
state S = {
  lines: u16 = 0
  phase: u8 = 0
}
on console.rx_line(max = 80) {
  state.lines = state.lines +% 1
}
on stall(state.phase, 5s) {
  state.lines = 0
}
"#;
        let (l, ds) = compile(src);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let p = &l.program;
        assert_eq!(p.handlers.len(), 1);
        assert_eq!(p.handlers[0].handle, "console");
        assert_eq!(p.handlers[0].event, "rx_line");
        assert_eq!(p.handlers[0].body.len(), 1);
        // stall 走另一条路径
        assert_eq!(p.stalls.len(), 1);
        assert_eq!(p.stalls[0].field, "phase");
        assert_eq!(p.stalls[0].timeout_ms, 5000);
    }

    #[test]
    fn lowers_builtin_union_returns() {
        let src = r#"import "zhul/bluepill" as board
periph console: Uart(baud = 115_200) on board.usart1
state S = {
  buf: u8[16] = 0
  n: u16 = 0
}
every 100ms {
  state.n = match console.take_line(inout state.buf) {
    got => got
    Empty => 0
  }
}
"#;
        let (l, ds) = compile(src);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let p = &l.program;
        // 合成联合：Ok(u16) + Empty（声明序即 tag）
        let u = p
            .unions
            .iter()
            .find(|u| u.name == "ZlRet_Ok_u16_Empty")
            .expect("合成联合");
        assert_eq!(u.variants.len(), 2);
        assert_eq!(u.variants[0].name, "Ok");
        assert_eq!(u.variants[0].payload, Some(Ty::U16));
        assert_eq!(u.variants[1].name, "Empty");
        assert_eq!(u.variants[1].payload, None);
        // 分支：裸绑定落在 Ok（下标 0），绑定类型是载荷
        match &p.tasks[0].body[0] {
            Stmt::Assign {
                value: Expr::Match { arms, .. },
                ..
            } => {
                assert_eq!(arms.len(), 2);
                assert_eq!(arms[0].variant, 0);
                assert_eq!(
                    arms[0].binding.as_ref().map(|(n, t)| (n.as_str(), *t)),
                    Some(("got", Ty::U16))
                );
                assert_eq!(arms[1].variant, 1);
                assert!(arms[1].binding.is_none());
            }
            other => panic!("期望 match 赋值，实际 {other:?}"),
        }
    }

    #[test]
    fn duration_parsing() {
        assert_eq!(parse_duration_ms("100ms"), Some(100));
        assert_eq!(parse_duration_ms("2s"), Some(2000));
        assert_eq!(parse_duration_ms("1_000ms"), Some(1000));
        assert_eq!(parse_duration_ms("500us"), None);
        assert_eq!(parse_duration_ms("1500us"), None);
        assert_eq!(parse_duration_ms("2ms"), Some(2));
    }

    #[test]
    fn stopping_at_first_stage_matters() {
        // 语法错误时不应继续降级
        let (l, ds) = compile("type = 1");
        assert!(!ds.is_empty());
        assert!(l.program.state.is_empty() && l.program.fns.is_empty());
    }

    /// **S19 的那条扫描**：`/` 与 `%` 要被认出来，而 `+%`（加法档位）**不许**被误认成除法。
    ///
    /// 为什么单独钉：这个函数决定两件事 —— ①要不要把软除法编进真机档、
    /// ②缺软除法时要不要在编译期报 `E9313`。把 `+%`/`*|` 这些"加乘的档位"也算成除法，
    /// 会让每个用了 `+%` 的程序白背一份软除法（体积）；反过来漏掉 `%` 就会退回
    /// 链接期的 `undefined symbol`。
    #[test]
    fn uses_int_div_sees_slash_and_percent_but_not_wrapping_ops() {
        let base = "state S = { n: u32 = 1 }\n\nfn bench() -> u32 { state.n }\n";
        let (l, ds) = compile(base);
        assert!(ds.is_empty(), "{ds:?}");
        assert!(
            !l.program.uses_int_div(),
            "没有除法/取余的程序不该被判成用了除法"
        );

        // `%` 取余：算
        let (l, ds) = compile("state S = { n: u32 = 1 }\n\nfn bench() -> u32 { state.n % 7u32 }\n");
        assert!(ds.is_empty(), "{ds:?}");
        assert!(l.program.uses_int_div(), "`%` 应被认出来");

        // `/` 除法：算
        let (l, ds) = compile("state S = { n: u32 = 1 }\n\nfn bench() -> u32 { state.n / 7u32 }\n");
        assert!(ds.is_empty(), "{ds:?}");
        assert!(l.program.uses_int_div(), "`/` 应被认出来");

        // `+%`（加法档位）与 `*%`（乘法档位）：**不算**除法
        let (l, ds) =
            compile("state S = { n: u32 = 1 }\n\nfn bench() -> u32 { state.n +% 1u32 *% 2u32 }\n");
        assert!(ds.is_empty(), "{ds:?}");
        assert!(
            !l.program.uses_int_div(),
            "`+%`/`*%` 是加乘的档位，不是除法"
        );

        // 藏在任务体、嵌套在 if 里也要扫得到
        let (l, ds) = compile(
            "state S = { n: u32 = 1 }\n\nevery 1ms {\n  if state.n > 1u32 { state.n = state.n / 3u32 }\n}\n",
        );
        assert!(ds.is_empty(), "{ds:?}");
        assert!(l.program.uses_int_div(), "任务体里的除法也要扫得到");
    }

    /// **同一事实的护栏**（S1）：`Fake` 枚举必须与 `spec/stdlib.json` 里"已实现"的替身集合一致。
    ///
    /// 替身名单的唯一来源是规范（经 `tools/gen-stdlib.py` 生成 `TEST_DOUBLES`）。
    /// 枚举本身是代码（两个变体不值得代码生成），所以这里把它变成**受检查的重复**：
    /// 将来在规范里把一个替身标成已实现、却忘了加枚举变体，这条测试立刻红。
    #[test]
    fn fake_enum_matches_the_spec() {
        for name in zl_spec::fakes_implemented() {
            assert!(
                Fake::parse(name).is_some(),
                "规范说 `{name}` 已实现，但 zl-mir 的 Fake 枚举没有它"
            );
        }
        for f in [Fake::Gpio, Fake::Analog, Fake::Uart, Fake::I2c, Fake::Spi] {
            assert!(
                zl_spec::fake_implemented(f.name()),
                "枚举里有 {}，但规范没把它标成已实现",
                f.name()
            );
        }
    }

    /// **task-140 `Gpio.Exti(edge = …)`**：HIR 按 spec 的 config 表放行 `edge: u32`，MIR
    /// 原样带下来（`exti_edge`）并在降级期做**值域/适用种类**校验：
    /// * 1 上升 / 2 下降 / 3 任意（缺省 3，旧写法 = 3 ⇒ 产物不变）；
    /// * `0` 低电平（电平语义 ≠ "每条边沿一次"）⇒ `E8002`；
    /// * 其它值 ⇒ `E8002`；
    /// * 写在非 `Gpio.Exti` 的 `Gpio.*` 上 ⇒ `E8002`（无意义配置不静默忽略）。
    #[test]
    fn gpio_exti_edge_config_reaches_mir_and_is_validated() {
        let base = |cfg: &str| {
            format!(
                "import \"st/stm32f103c8t6\" as chip\n\n\
                 periph btn: Gpio.Exti{cfg} on chip.pc13\n\n\
                 fn main() {{}}\n"
            )
        };
        // ① 三个合法值都原样进 MIR
        for (v, _meaning) in [(1u32, "上升"), (2, "下降"), (3, "任意")] {
            let (l, ds) = compile(&base(&format!("(edge = {v})")));
            assert!(
                ds.is_empty(),
                "edge={v} 应当合法：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            );
            assert_eq!(l.program.exti_edge.get("btn").copied(), Some(v));
        }
        // ② 缺省 = 不写 ⇒ None（AVR/C 后端按 3 处理，旧写法产物不变）
        let (l, ds) = compile(&base(""));
        assert!(ds.is_empty());
        assert!(
            !l.program.exti_edge.contains_key("btn"),
            "缺省时侧表不应有条目"
        );
        // ③ 0 = 低电平触发 ⇒ 点名（与 `on … .edge` 语义不同）
        let (_l, ds) = compile(&base("(edge = 0)"));
        assert!(codes(&ds).contains(&"E8002"), "edge=0 应 E8002：{ds:?}");
        assert!(
            ds.iter().any(|d| d.message().contains("低电平")),
            "edge=0 的诊断应解释低电平触发：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        // ④ 其它值 ⇒ 点名
        for v in [4u32, 9] {
            let (_l, ds) = compile(&base(&format!("(edge = {v})")));
            assert!(codes(&ds).contains(&"E8002"), "edge={v} 应 E8002：{ds:?}");
        }
        // ⑤ 写在 `Gpio.Input` 上 ⇒ 点名（edge 只对 Gpio.Exti 有意义）
        let src = "import \"st/stm32f103c8t6\" as chip\n\n\
                   periph btn: Gpio.Input(edge = 1) on chip.pc13\n\n\
                   fn main() {}\n";
        let (_l, ds) = compile(src);
        assert!(
            codes(&ds).contains(&"E8002"),
            "Gpio.Input(edge=1) 应 E8002：{ds:?}"
        );
        assert!(
            ds.iter().any(|d| d.message().contains("只对 `Gpio.Exti`")),
            "应说明 edge 只对 Gpio.Exti 有意义：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
    }
}
