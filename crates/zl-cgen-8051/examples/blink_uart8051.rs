//! **真闪灯 + UART 每秒一行** 的 8051 示例（STC8H8K64U @ 24 MHz）。
//!
//! 运行：`cargo run -p zl-cgen-8051 --example blink_uart8051`
//!
//! 产物是一个可以直接烧进 STC8H8K64U 的 Intel HEX：
//!
//! * **P3.4**（这块最小系统板的板载 LED，**低电平点亮**）每 **0.5 s** 翻转一次；
//! * UART1（**显式** `P_SW1 = 00H` ⇒ **P3.0 = RxD / P3.1 = TxD**）每 **1 s** 发一行
//!   ASCII：`ZL-8051 TICK:<n>\r\n`，`<n>` 从 1 开始递增。
//!
//! # 为什么打印**不在** ISR 里（上一版真板的坑）
//!
//! 上一版把整行 `console.write` 放在 2 ms 的 Timer0 ISR 里。按 115200 8N1 算：
//! 一帧 10 bit，一个字节 = `10 / 115200 = 86.8 µs`；`ZL-8051 TICK:1\r\n` 是 **16 B**
//! ⇒ **16 × 86.8 µs = 1.39 ms**，占掉 2 ms 中断预算的 **69 %**（两位数时 17 B ≈ 1.48 ms、
//! 4 位数时 19 B ≈ 1.65 ms）。这不是"偶尔晚一点"：ISR 里 69 %~82 % 的时间在**等**
//! `TI`，中断几乎连轴转，主循环没有机会跑，任何一点额外延迟都会把下一次中断挤到打印中间。
//!
//! 现在的形状是**中断只置标志、主循环打印**：
//!
//! * ISR（2 ms）：`ticks_2ms += 1`；到 250 翻 `P3.4`；到 500 再翻一次、清零、
//!   `print_pending = 1` —— 连 PUSH/POP 一起 144 个时钟，**约 6 µs**（见 `.lst`）；
//! * `main`：`loop { if print_pending { 清标志; tick_sec += 1; 发一行 } }`。
//!
//! # 为什么 `main` 必须有一个 `loop {}`
//!
//! 8051 复位后从 `0000H` 开始跑，跑完 `main` 的语句就"继续往下"（在没有任何运行时的情况下
//! 那是未定义行为）。所以要有一个不退出、反复查标志的循环 —— [`Stmt::LoopForever`]。
//!
//! # 串口引脚：**显式写 P_SW1**（不依赖复位值）
//!
//! 手册 §3.1.1（**印刷 p.95**）把 `P_SW1` 的复位值写成 `nnxx,000x`，图例（**印刷 p.323**）说
//! `n` = **初始值与 ISP 下载时的硬件选项有关**；`S1_S[1:0]`（`P_SW1` 的 B7:B6）在 §18.1
//! （**印刷 p.1267**）的表里是：`00` = P3.0/P3.1、`01` = P3.6/P3.7、`10` = P1.6/P1.7、
//! `11` = P4.3/P4.4。所以"复位后 TX 一定在 P3.1"**不是**能依赖的事实，必须 `MOV P_SW1,#00H`。
//!
//! 同理 `P3.1` 的端口模式也显式写：§10（**印刷 p.324**）说 P3.0/P3.1 上电是准双向，
//! 但 §10.1（**印刷 p.325**）的复位值 `P3M1 = 1111,1100` 只是芯片自己的复位值 ——
//! USB-ISP 引导程序是拿 P3.0/P3.1 当 USB 的 D-/D+ 用的（**印刷 p.54** 的引脚表：
//! `P3.0 = D-/RxD/INT4`、`P3.1 = D+/TxD`），不能假设它跳进用户程序时端口模式一定回到准双向。
//! 所以这两条都写死（见 `emit_uart1_init`）：`P_SW1 = 00H` + `P3.1` 推挽（M1:M0 = 01）。
//!
//! # 500 ms 与 1 s 都由同一串 2 ms 中断驱动
//!
//! Timer0 模式 0 是 **16 位自动重装**（手册 §16 p.1146-1148）。24 MHz、`T0x12 = 1`（1T）时
//! 一个计数就是一个系统时钟，16 位最多数 65536 个 ⇒ 单次中断上限 **2730.7 µs**。所以这里用
//! **2 ms 硬件中断 + `u16` 软件计数器**：第 250 次（= 500 ms）翻 `P3.4`；第 500 次（= 1 s）
//! **也翻一拍**再清零，这样 LED 是稳定的 0.5 s 亮 / 0.5 s 灭，不会因为 1 s 清零漏掉一次翻转。
//!
//! # UART 波特率
//!
//! Timer1 模式 2（8 位自动重装）+ 1T + `SMOD = 1`：
//! `重装值 = 256 - 2^SMOD × SYSclk / (32 × baud)`（22 MB 副本 §16.3.6 印刷 p.555，
//! `SMOD` 在 §16.3.3 p.552）。24 MHz / 115200 ⇒ `256 - 13.02 = 242.98` ⇒ **F3H**，
//! 实际 **115384 Bd（+0.16%）**。
//!
//! # 每字节等待 `TI` 是**有界**的
//!
//! `JNB TI,$` 是死等：串口没接、P_SW1 跑偏、Timer1 没跑，任何一条都会让程序永久卡在
//! 那条指令上（连灯都不闪）。所以 `emit` 改成 `R6:R7` 倒计数的轮询，上界 = **4 个字节时间**
//! （24 MHz / 115200 ⇒ 2083 圈 ≈ 347 µs），超时清 `TI` 继续。真发一个字节只要 86.8 µs。

use zl_cgen_8051::{Cmp, Cond, Expr, Global, Program, SpaceHint, Stmt, Timer0, Type, compile};

/// 硬件定时器中断周期（µs）。24 MHz / 1T 下 48,000 个计数，16 位装得下。
const TICK_US: u32 = 2_000;
/// 每 250 次 2 ms 中断 = 500 ms：翻转一次 LED。
const HALF_SECOND_TICKS: u16 = 250;
/// 每 500 次 2 ms 中断 = 1 s：置一次"该打印了"的标志。
const ONE_SECOND_TICKS: u16 = 500;
/// 板载 LED：P3.4，低电平点亮。
const LED_PORT: u8 = 3;
const LED_BIT: u8 = 4;

fn main() {
    let program = Program {
        fns: Vec::new(),
        globals: vec![
            Global {
                name: "ticks_2ms".into(),
                ty: Type::U16,
                len: 1,
                space: SpaceHint::Data,
            },
            Global {
                name: "tick_sec".into(),
                ty: Type::U16,
                len: 1,
                space: SpaceHint::Data,
            },
            // `u8` 标志：ISR 里只 `MOV print_pending,#01H`，主循环里清 0。
            Global {
                name: "print_pending".into(),
                ty: Type::U8,
                len: 1,
                space: SpaceHint::Data,
            },
        ],
        main: vec![
            // 上电先把 LED 拉高（灭）：低电平点亮。0.5 s 后 ISR 第一次 `CPL` 才亮。
            Stmt::GpioWrite {
                port: LED_PORT,
                bit: LED_BIT,
                value: Expr::U8(1),
            },
            // **主循环**：只在中断置了标志时打印一行；打印完回来再等下一次。
            Stmt::LoopForever {
                body: vec![Stmt::If {
                    cond: Cond {
                        left: Expr::Var("print_pending".into()),
                        op: Cmp::Ne,
                        right: Expr::U8(0),
                    },
                    then: vec![
                        // 先清标志再打印：打印要 1.4 ms，期间中断还会再来一次；先清就不会
                        // 把"打印期间到达的那一拍"整段吃掉（下一次循环还会再打一行）。
                        // 如实说：判断与清标志之间还有 2 条指令的窗口（约 0.1 µs / 秒），
                        // 极端情况下会少/多打一行；要绝对不丢得用 `JBC bit,rel`（本轮不做）。
                        Stmt::Assign {
                            name: "print_pending".into(),
                            value: Expr::U8(0),
                        },
                        // `tick_sec` 只在这里改 ⇒ 16 位读不会被中断撕开。
                        Stmt::Assign {
                            name: "tick_sec".into(),
                            value: Expr::Add(
                                Box::new(Expr::Var("tick_sec".into())),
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
                            value: Expr::Var("tick_sec".into()),
                        },
                        Stmt::ConsoleWriteStr {
                            uart: 1,
                            text: "\r\n".into(),
                        },
                    ],
                    otherwise: vec![],
                }],
            },
        ],
        timer0: Some(Timer0 {
            period_us: TICK_US,
            body: vec![
                // ticks_2ms += 1（u16：ADD/ADDC，不是常量写）
                Stmt::Assign {
                    name: "ticks_2ms".into(),
                    value: Expr::Add(
                        Box::new(Expr::Var("ticks_2ms".into())),
                        Box::new(Expr::U16(1)),
                    ),
                },
                // 每 250 次 = 500 ms：翻转 P3.4
                Stmt::If {
                    cond: Cond {
                        left: Expr::Var("ticks_2ms".into()),
                        op: Cmp::Eq,
                        right: Expr::U16(HALF_SECOND_TICKS),
                    },
                    then: vec![Stmt::GpioToggle {
                        port: LED_PORT,
                        bit: LED_BIT,
                    }],
                    otherwise: vec![],
                },
                // 每 500 次 = 1 s：**也要翻转**（否则 500 次这里清零会漏掉一次翻转，
                // 变成 1 s 亮 / 1 s 灭）；然后清零、置"该打印了"。**打印不在这里**。
                Stmt::If {
                    cond: Cond {
                        left: Expr::Var("ticks_2ms".into()),
                        op: Cmp::Eq,
                        right: Expr::U16(ONE_SECOND_TICKS),
                    },
                    then: vec![
                        Stmt::GpioToggle {
                            port: LED_PORT,
                            bit: LED_BIT,
                        },
                        Stmt::Assign {
                            name: "ticks_2ms".into(),
                            value: Expr::U16(0),
                        },
                        Stmt::Assign {
                            name: "print_pending".into(),
                            value: Expr::U8(1),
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

    let image = compile(&program).expect("闪灯 + UART 示例必须能编译");
    println!("code: {} B", image.code.len());
    print!("{}", image.hex);
    for note in &image.notes {
        println!("# {note}");
    }
}
