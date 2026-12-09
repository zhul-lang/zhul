//! `zl-sim`（MIR 解释器）与 `zl-cgen-avr` + `zl-avr-sim`（AVR 机器码执行）双引擎语义对拍：
//! 验证 AVR 后端的 `/` 与 `%`（`u8` / `u16` / `u32` / `u64`）与 MIR 规范语义逐位一致
//! （对应缺陷 D2 / §6 批次 3）。

use std::collections::BTreeMap;

use zl_avr_sim::{Machine, Stop};
use zl_cgen_avr::{AvrTarget, Image, lower};
use zl_mir::ir::{BinOp, Const, Expr, Fn, Init, Program, StateField, Stmt, Target, Ty};
use zl_sim::{SimExit, Value, run_mir};

fn avr_target() -> AvrTarget {
    let mut regs = BTreeMap::new();
    regs.insert("SPL".to_string(), 0x5Du32);
    regs.insert("SPH".to_string(), 0x5Eu32);
    AvrTarget {
        flash_len: 32768,
        ram_origin: 0x0100,
        ram_len: 2048,
        page_size: 128,
        f_cpu_hz: 16_000_000,
        regs,
        vecs: BTreeMap::new(),
        spi: None,
        i2c: None,
        adc: None,
        pwm: None,
        exti: None,
    }
}

fn read_le(m: &Machine, addr: usize, bytes: usize) -> u64 {
    let mut acc = 0u64;
    for i in 0..bytes {
        let b = m.data((addr + i) as u16).expect("read sram");
        acc |= u64::from(b) << (i * 8);
    }
    acc
}

fn run_both_and_compare(ty: Ty, width: usize, a: u64, b: u64) {
    let mut prog = Program {
        state: vec![
            StateField {
                name: "lhs".to_string(),
                ty,
                init: Init::Scalar(Const::Int(i128::from(a))),
            },
            StateField {
                name: "rhs".to_string(),
                ty,
                init: Init::Scalar(Const::Int(i128::from(b))),
            },
            StateField {
                name: "q".to_string(),
                ty,
                init: Init::Scalar(Const::Int(0)),
            },
            StateField {
                name: "r".to_string(),
                ty,
                init: Init::Scalar(Const::Int(0)),
            },
        ],
        ..Program::default()
    };
    prog.fns.push(Fn {
        name: "main".to_string(),
        prefix: String::new(),
        params: Vec::new(),
        ret: Ty::Void,
        body: vec![
            Stmt::Assign {
                target: Target::StateField("q".to_string()),
                value: Expr::Bin(
                    BinOp::Div,
                    Box::new(Expr::StateField("lhs".to_string(), ty)),
                    Box::new(Expr::StateField("rhs".to_string(), ty)),
                    ty,
                ),
            },
            Stmt::Assign {
                target: Target::StateField("r".to_string()),
                value: Expr::Bin(
                    BinOp::Rem,
                    Box::new(Expr::StateField("lhs".to_string(), ty)),
                    Box::new(Expr::StateField("rhs".to_string(), ty)),
                    ty,
                ),
            },
        ],
    });

    // 1. zl-sim（MIR 规范语义）
    let sim = run_mir(&prog);
    assert_eq!(sim.exit, SimExit::Ok, "zl-sim 应正常结束：{sim:?}");
    let sim_q = match sim.state.get("q") {
        Some(Value::Int(v, _)) => *v as u64,
        other => panic!("意外的 sim q: {other:?}"),
    };
    let sim_r = match sim.state.get("r") {
        Some(Value::Int(v, _)) => *v as u64,
        other => panic!("意外的 sim r: {other:?}"),
    };

    // 2. zl-cgen-avr + zl-avr-sim（AVR 机器码真跑）
    let image: Image = lower(&prog, &avr_target()).unwrap_or_else(|ds| {
        panic!(
            "AVR 降级失败（{ty:?}, {a} / {b}）：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
    });
    let mut m = Machine::new(&image.code).expect("装载 AVR 机器码");
    match m.run(500_000).expect("执行 AVR 机器码") {
        Stop::Halted { .. } => {}
        Stop::StepLimit { steps } => {
            panic!("AVR 程序未停机（{steps} 步）：{ty:?} {a} / {b}");
        }
    }
    // state 字段按声明顺序紧邻排布在 ram_origin(0x0100)：lhs(0), rhs(w), q(2w), r(3w)
    let base = 0x0100usize;
    let avr_q = read_le(&m, base + width * 2, width);
    let avr_r = read_le(&m, base + width * 3, width);

    assert_eq!(
        avr_q, sim_q,
        "AVR 商与 zl-sim 不一致（{ty:?}: {a} / {b}）：avr={avr_q}, sim={sim_q}"
    );
    assert_eq!(
        avr_r, sim_r,
        "AVR 余数与 zl-sim 不一致（{ty:?}: {a} % {b}）：avr={avr_r}, sim={sim_r}"
    );
}

#[test]
fn avr_div_and_rem_match_zl_sim_across_u8_u16_u32_u64() {
    // u8
    for (a, b) in [
        (0, 1),
        (0, 7),
        (255, 1),
        (255, 255),
        (255, 13),
        (7, 10),
        (137, 11),
    ] {
        run_both_and_compare(Ty::U8, 1, a, b);
    }
    // u16
    for (a, b) in [(0, 13), (65535, 1), (65535, 257), (1000, 7), (43210, 123)] {
        run_both_and_compare(Ty::U16, 2, a, b);
    }
    // u32
    for (a, b) in [
        (0, 999),
        (1_000_000_000, 12345),
        (u64::from(u32::MAX), 65537),
        (0x1234_5678, 0x0001_0003),
    ] {
        run_both_and_compare(Ty::U32, 4, a, b);
    }
    // u64
    for (a, b) in [
        (100_000_000_000, 9_876_543),
        (0x0123_4567_89AB_CDEF, 0x1_0000_0001),
    ] {
        run_both_and_compare(Ty::U64, 8, a, b);
    }
}
