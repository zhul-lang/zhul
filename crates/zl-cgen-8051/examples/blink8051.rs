//! 最小 8051 产物示例：P1.0 拉高 + Timer0 每 1 ms 把 P1.0 写低（**只用来打印 HEX**）。
//!
//! 运行：`cargo run -p zl-cgen-8051 --example blink8051`
//!
//! 这不是"能点灯的完整程序"：没有启动代码、没有链接、没有烧写；它只证明本 crate 能
//! 从最小 IR 出**机器码 + 自己的 Intel HEX**。

use zl_cgen_8051::{Expr, Program, Stmt, Timer0, compile};

fn main() {
    let program = Program {
        fns: Vec::new(),
        globals: vec![],
        main: vec![Stmt::GpioWrite {
            port: 3,
            bit: 4,
            value: Expr::U8(0),
        }],
        timer0: Some(Timer0 {
            period_us: 1000,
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
    let image = compile(&program).expect("最小程序必须能编译");
    println!("code: {} B", image.code.len());
    print!("{}", image.hex);
    for note in &image.notes {
        println!("# {note}");
    }
}
