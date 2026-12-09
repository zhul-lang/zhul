//! **语义测试**：用 `zl-avr-sim`（dev-dependency）把 `zl-cgen-avr` 生成的机器码**真跑**一遍，
//! 断言执行结果与 ZL 语义一致 —— 把此前"编码形状断言"升级为"语义真跑"。
//!
//! **证据边界（必读）**：
//! * `zl-avr-sim` 是**开发机上的解释器**，不是真芯片、也不是周期精确模型；它证明的是
//!   "后端生成的指令序列在解释器按手册语义执行时给出预期结果"，**不证明**时序/外设/电气行为。
//! * 外设模型都是**简化**的（不是真芯片）：**ADC**（写 `ADCSRA.ADSC` 立即完成）、
//!   **Timer0 + 中断派发**（`every`）、**USART0**（按 `UBRR0`/`U2X0` 算位/帧时间、发送有缓冲+
//!   移位寄存器、接收有 **2 级 FIFO + `DOR0`**、`UDRE0=0` 的写被忽略、`FE0/UPE0` 只能注入；
//!   不做起始位采样/16× 过采样/校验位/9 位/同步/MPCM —— 见 `crates/zl-avr-sim` 模块头）；
//!   `PINx`/SRAM 是普通内存（测试直接预置）。SPI/TWI/Timer1/2 的时序**没有建模** ⇒ 本文件的
//!   程序都**不含**这些等待，否则 `run` 会停在步数上限（那是显式失败，不是假成功）。
//! * **真板一律"未验证 ✗"**。
//!
//! 页码指仓库内 `packages/chip/microchip/atmega328p/vendor/AVR-Instruction-Set-Manual.pdf`
//! （DS40002198A）与同目录数据手册；数据地址/寄存器位见芯片包 `SOURCE` §2/§9 与各后端注释。
//!
//! 每个测试的"程序"都写清了 ZL 形状（MIR）、期望值与 sim 实际值。

use std::collections::BTreeMap;

use zl_avr_sim::{Machine, Stop};
use zl_cgen_avr::{AvrAdc, AvrExti, AvrI2c, AvrPwm, AvrSpi, AvrTarget, Image, lower};
use zl_mir::ir::{BinOp, Const, Expr, Init, Program, Stmt, Target, Ty, UnOp};

/// ATmega328P 口径的 `AvrTarget`（寄存器地址与单元测试一致；出处见芯片包 `SOURCE` §2）。
fn target() -> AvrTarget {
    let mut regs = BTreeMap::new();
    for (k, v) in [
        ("PINB", 0x23u32),
        ("DDRB", 0x24),
        ("PORTB", 0x25),
        ("PINC", 0x26),
        ("DDRC", 0x27),
        ("PORTC", 0x28),
        ("PIND", 0x29),
        ("DDRD", 0x2A),
        ("PORTD", 0x2B),
        // Timer0（`every` 用）：数据地址见芯片包 `[avr.reg]` 与数据手册 Register Summary
        // p.279（TCCR0A/B、TCNT0）/ p.278（TIMSK0）
        ("TCCR0A", 0x44),
        ("TCCR0B", 0x45),
        ("TCNT0", 0x46),
        ("OCR0A", 0x47),
        ("OCR0B", 0x48),
        ("TIFR0", 0x55),
        ("TIMSK0", 0x6E),
        // Timer1 PWM（task-40）：数据地址见芯片包 `[avr.reg]` / 数据手册 Register Summary p.278
        ("TCCR1A", 0x80),
        ("TCCR1B", 0x81),
        ("TCCR1C", 0x82),
        ("TCNT1L", 0x84),
        ("TCNT1H", 0x85),
        ("ICR1L", 0x86),
        ("ICR1H", 0x87),
        ("OCR1AL", 0x88),
        ("OCR1AH", 0x89),
        ("OCR1BL", 0x8A),
        ("OCR1BH", 0x8B),
        ("TIMSK1", 0x6F),
        // Timer2 PWM（task-46）：数据地址见芯片包 `[avr.reg]` / 数据手册 Register Summary
        // p.277（TCCR2A 0xB0 / TCCR2B 0xB1 / TCNT2 0xB2 / OCR2A 0xB3 / OCR2B 0xB4）
        ("TCCR2A", 0xB0),
        ("TCCR2B", 0xB1),
        ("TCNT2", 0xB2),
        ("OCR2A", 0xB3),
        ("OCR2B", 0xB4),
        ("ASSR", 0xB6),
        ("TIMSK2", 0x70),
        ("SPL", 0x5D),
        ("SPH", 0x5E),
        ("ADCL", 0x78),
        ("ADCH", 0x79),
        ("ADCSRA", 0x7A),
        ("ADCSRB", 0x7B),
        ("ADMUX", 0x7C),
        ("DIDR0", 0x7E),
        // USART0（`console.write/read` 用）：数据地址见芯片包 `[avr.reg]` 与数据手册
        // Register Summary p.276；位/初值见 §19.10 p.159-162（UCSR0A 初值 0x20 ⇒ UDRE0=1）
        ("UCSR0A", 0xC0),
        ("UCSR0B", 0xC1),
        ("UCSR0C", 0xC2),
        ("UBRR0L", 0xC4),
        ("UBRR0H", 0xC5),
        ("UDR0", 0xC6),
        // 外部中断（task-138）：EICRA 0x69 / EIMSK 0x3D / EIFR 0x3C
        //（数据手册 §12.2 p.54-55 / Register Summary p.278/280）
        ("EICRA", 0x69),
        ("EIMSK", 0x3D),
        ("EIFR", 0x3C),
        // PCINT 组（task-150）：PCICR 0x68 / PCIFR 0x3B / PCMSK0/1/2 0x6B/0x6C/0x6D
        //（数据手册 §12.2.4-12.2.8 p.56-57 + Register Summary p.278-280）
        ("PCICR", 0x68),
        ("PCIFR", 0x3B),
        ("PCMSK0", 0x6B),
        ("PCMSK1", 0x6C),
        ("PCMSK2", 0x6D),
        // PCINT 组（task-150）：PCICR 0x68 / PCIFR 0x3B / PCMSK0/1/2 0x6B/0x6C/0x6D
        //（数据手册 §12.2.4-12.2.8 p.56-57 + Register Summary p.278-280）
        ("PCICR", 0x68),
        ("PCIFR", 0x3B),
        ("PCMSK0", 0x6B),
        ("PCMSK1", 0x6C),
        ("PCMSK2", 0x6D),
    ] {
        regs.insert(k.to_string(), v);
    }
    // 中断向量号来自芯片包 `[avr.vec]`（0 起算）：`TIMER0_OVF = 16`（avr-libc iom328p.h:845）；
    // 数据手册 Table 11-1 p.49 的 Vector No.17 与之一致。
    let mut vecs = BTreeMap::new();
    // 外部中断 INT0：Table 11-1 p.49 No.2（0 起算 1）
    vecs.insert("INT0".to_string(), 1);
    // 外部中断 INT1：Table 11-1 p.49 No.3（0 起算 2）
    vecs.insert("INT1".to_string(), 2);
    // PCINT0/1/2：Table 11-1 p.49 No.4/5/6（0 起算 3/4/5）
    vecs.insert("PCINT0".to_string(), 3);
    vecs.insert("PCINT1".to_string(), 4);
    vecs.insert("PCINT2".to_string(), 5);
    // 其余向量：Table 11-1 p.49 No.7..26（0 起算 = No.−1）
    for (name, v) in [
        ("WDT", 6u32),
        ("TIMER2_COMPA", 7),
        ("TIMER2_COMPB", 8),
        ("TIMER2_OVF", 9),
        ("TIMER1_CAPT", 10),
        ("TIMER1_COMPA", 11),
        ("TIMER1_COMPB", 12),
        ("TIMER1_OVF", 13),
        ("TIMER0_COMPA", 14),
        ("TIMER0_COMPB", 15),
        ("SPI_STC", 17),
        ("USART_TX", 20),
        ("ADC", 21),
        ("EE_READY", 22),
        ("ANALOG_COMP", 23),
        ("TWI", 24),
        ("SPM_READY", 25),
    ] {
        vecs.insert(name.to_string(), v);
    }
    vecs.insert("TIMER0_OVF".to_string(), 16);
    // USART 向量号（芯片包 `[avr.vec]`；数据手册 Table 11-1 p.49 的 Vector No.19/20）
    vecs.insert("USART_RX".to_string(), 18);
    vecs.insert("USART_UDRE".to_string(), 19);
    AvrTarget {
        flash_len: 32768,
        ram_origin: 0x0100,
        ram_len: 2048,
        page_size: 128,
        f_cpu_hz: 16_000_000,
        regs,
        vecs,
        spi: Some(AvrSpi::atmega328p()),
        i2c: Some(AvrI2c::atmega328p()),
        adc: Some(AvrAdc::atmega328p()),
        pwm: Some(AvrPwm::atmega328p()),
        exti: Some(AvrExti::atmega328p()),
    }
}

/// 一个外设声明（字段与 `zl_mir::ir::Periph` 对齐）。
fn periph(name: &str, kind: &str, pin: Option<(u8, u8)>, active_low: bool) -> zl_mir::ir::Periph {
    zl_mir::ir::Periph {
        name: name.to_string(),
        prefix: String::new(),
        kind: kind.to_string(),
        pin,
        active_low,
        open_drain: false,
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
    }
}

/// 一个 `state` 标量字段（整数初值）。
fn state_int(p: &mut Program, name: &str, ty: Ty, init: i128) {
    p.state.push(zl_mir::ir::StateField {
        name: name.to_string(),
        ty,
        init: Init::Scalar(Const::Int(init)),
    });
}

/// 一个 `state` bool 字段。
fn state_bool(p: &mut Program, name: &str, init: bool) {
    p.state.push(zl_mir::ir::StateField {
        name: name.to_string(),
        ty: Ty::Bool,
        init: Init::Scalar(Const::Bool(init)),
    });
}

/// 造一个 `main` + `periphs` 的程序。
fn program(periphs: Vec<zl_mir::ir::Periph>, body: Vec<Stmt>) -> Program {
    let mut p = Program {
        periphs,
        ..Program::default()
    };
    p.fns.push(zl_mir::ir::Fn {
        name: "main".to_string(),
        prefix: String::new(),
        params: Vec::new(),
        ret: Ty::Void,
        body,
    });
    p
}

/// 降级 + 装载 + 跑（直到 `RJMP .` 停机点）。
///
/// # Panics
/// 降级失败（诊断拼成字符串）、装载失败、执行报错、或**没跑到停机点**（停在步数上限 ⇒
/// 说明程序在等外设/死循环）都会 panic —— 这是测试的护栏，不会把"没跑完"当成成功。
fn run(program: &Program) -> Machine {
    let image = lower(program, &target()).unwrap_or_else(|ds| {
        let msgs: Vec<String> = ds
            .iter()
            .map(|d| format!("{}: {}", d.code(), d.message()))
            .collect();
        panic!("降级失败：{msgs:#?}");
    });
    let Image { code, .. } = image;
    let mut m = Machine::new(&code).expect("装载机器码");
    // 步数上限只是**死循环护栏**（不是性能断言）：u16 的 `for … 0..300` 一轮要几十条指令，
    // 5_000 步会误报；200_000 步内跑完 300 轮绰绰有余，超了就是真死循环/在等未建模外设。
    match m.run(200_000).expect("执行") {
        Stop::Halted { .. } => m,
        Stop::StepLimit { steps } => panic!(
            "程序没有跑到停机点（{steps} 步后放弃）—— 可能死循环或在等没建模的外设；\
             机器码：{code:02X?}"
        ),
    }
}

fn state_field(name: &str, ty: Ty) -> Expr {
    Expr::StateField(name.to_string(), ty)
}

fn int(v: i128, ty: Ty) -> Expr {
    Expr::Const(Const::Int(v), ty)
}

/// 赋值给 `state.<name>`。
fn assign(name: &str, value: Expr) -> Stmt {
    Stmt::Assign {
        target: Target::StateField(name.to_string()),
        value,
    }
}

/// 读 u16 小端（从数据空间），测试里用来核对 `state` 字段。
fn u16_at(m: &Machine, addr: u16) -> u16 {
    let b = m.data_range(addr, 2).expect("data");
    u16::from_le_bytes([b[0], b[1]])
}

// ═══════════════════════════ ① 减法（u8/u16，含回绕）═══════════════════════════

/// **程序**：`state.r = state.a - state.b`（u8，`0 - 1` 回绕；MIR `BinOp::Sub`）。
/// **期望**：`r = 0xFF`。**sim 实际**：断言 `r = 0xFF`。
///
/// 出处：`SUB`（手册 p.141，`Rd ← Rd - Rr`）；AVR 是模 2^8 的无符号减法。
#[test]
fn semantics_sub_u8_wraps() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U8, 0);
    state_int(&mut p, "b", Ty::U8, 1);
    state_int(&mut p, "r", Ty::U8, 0);
    // 槽位：a=0x0100、b=0x0101、r=0x0102（按声明顺序逐字节分配）
    p.fns[0].body.push(assign(
        "r",
        Expr::Bin(
            BinOp::Sub,
            Box::new(state_field("a", Ty::U8)),
            Box::new(state_field("b", Ty::U8)),
            Ty::U8,
        ),
    ));
    let m = run(&p);
    assert_eq!(m.data(0x0102).unwrap(), 0xFF, "u8: 0 - 1 应当回绕成 0xFF");
}

/// **程序**：`state.r = state.a - state.b`（u16：`0x0100 - 0x0001`，`SUB`+`SBC` 借位链）。
/// **期望**：`r = 0x00FF`（小端字节 `FF 00`）。**sim 实际**：断言两个字节。
#[test]
fn semantics_sub_u16_borrows_through_high_byte() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U16, 0x0100);
    state_int(&mut p, "b", Ty::U16, 0x0001);
    state_int(&mut p, "r", Ty::U16, 0);
    // 槽位：a=0x0100..01、b=0x0102..03、r=0x0104..05
    p.fns[0].body.push(assign(
        "r",
        Expr::Bin(
            BinOp::Sub,
            Box::new(state_field("a", Ty::U16)),
            Box::new(state_field("b", Ty::U16)),
            Ty::U16,
        ),
    ));
    let m = run(&p);
    assert_eq!(u16_at(&m, 0x0104), 0x00FF, "u16: 0x0100 - 0x0001 = 0x00FF");
}

// ═══════════════════════════ ② 乘法（u8/u16，含回绕）═══════════════════════════

/// **程序**：`state.r = state.a * state.b`（u8：`0x10 × 0x10`，结果回绕到 u8）。
/// **期望**：`r = 0x00`（`MUL` 得 `R1:R0 = 0x0100`，取低 8 位）。**sim 实际**：断言。
///
/// 出处：`MUL`（手册 p.98，8×8→16 位、结果在 `R1:R0`；`C = R15`）。
#[test]
fn semantics_mul_u8_wraps() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U8, 0x10);
    state_int(&mut p, "b", Ty::U8, 0x10);
    state_int(&mut p, "r", Ty::U8, 0);
    p.fns[0].body.push(assign(
        "r",
        Expr::Bin(
            BinOp::Mul,
            Box::new(state_field("a", Ty::U8)),
            Box::new(state_field("b", Ty::U8)),
            Ty::U8,
        ),
    ));
    let m = run(&p);
    assert_eq!(
        m.data(0x0102).unwrap(),
        0x00,
        "u8: 0x10 × 0x10 = 0x100 ⇒ 低 8 位 0x00（模 2^8 回绕）"
    );
}

/// **程序**：`state.r = state.a * state.b`（u16：`0x1234 × 0x0010 = 0x12340` ⇒ 模 2^16）。
/// **期望**：`r = 0x2340`。
///
/// **⚠️ 这里抓到一个后端真 bug（2026-11-01）**：`crates/zl-cgen-avr/src/lib.rs` 的
/// `BinOp::Mul` u16 分支先 `mov(ACC, 0)` 把 **b0 覆写**成 res0，然后再 `mul(OP+1, ACC)`、
/// `mul(OP, ACC+1)` —— 后两次 MUL 用的"b0"其实是 res0。**sim 实测 `0x8340`**（正确 `0x2340`；
/// 差异 `0x60` 正好是 `0x12 × (0x40 - 0x10)` 那部分）。既有形状单测只数 MUL 条数 + 一条
/// `mov(ACC,0)`，所以没发现。修法（一行）：第一句 MUL 之前把 b0 存到 `OP+3`，后两次 MUL 用
/// `OP+3` 而不是 `ACC`。**按任务约束（cgen-avr 只允许加测试）本处先 `#[ignore]` 记录，
/// 修好后去掉 `ignore` 即成为回归测试。**
#[test]
fn semantics_mul_u16_wraps() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U16, 0x1234);
    state_int(&mut p, "b", Ty::U16, 0x0010);
    state_int(&mut p, "r", Ty::U16, 0);
    // 槽位：a=0x0100..01、b=0x0102..03、r=0x0104..05
    p.fns[0].body.push(assign(
        "r",
        Expr::Bin(
            BinOp::Mul,
            Box::new(state_field("a", Ty::U16)),
            Box::new(state_field("b", Ty::U16)),
            Ty::U16,
        ),
    ));
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0104),
        0x2340,
        "u16: 0x1234 × 0x0010 = 0x12340 ⇒ 低 16 位 0x2340"
    );
}

// ═══════════════════ ③ bool `or` / `and` 的**短路**（语义级证据）═══════════════════

/// 在生成代码里找出**所有** `SBIS A=0x09(→PIND) bit=2` 的**字地址**（读 PD2 电平）。
///
/// `SBIS` 编码 = `1001 1011 AAAA Abbb`（手册 p.118）：`A` 是 I/O 地址 0x09 ⇒ 数据 0x29
/// = `PIND`（芯片包 `[avr.reg]`），`b = 2` = `PD2`（`periph btn: Gpio.InputPullUp on chip.pd2`）。
fn sbis_pind2_pcs(image: &Image) -> Vec<u16> {
    let words: Vec<u16> = image
        .code
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    words
        .iter()
        .enumerate()
        .filter(|(_, w)| {
            (**w & 0xFF00) == 0x9B00 && ((**w >> 3) & 0x1F) == 0x09 && (**w & 0x07) == 2
        })
        .map(|(i, _)| i as u16)
        .collect()
}

/// **程序**：`state.flag = btn.is_high() or btn.is_low()`（bool `or`，`docs/03`/`docs/04`
/// 规定**短路**）。
///
/// * **运行 A**：`PIND.2 = 1` ⇒ `is_high()` 为真 ⇒ **must not** 执行 rhs 的 `is_low()`
///   （rhs 的读引脚 `SBIS` 不在执行轨迹里）；`flag = 1`。
/// * **运行 B**：`PIND.2 = 0` ⇒ lhs 假 ⇒ **执行** rhs（`is_low()` 为真）；`flag = 1`。
///
/// 期望/实际：A 的 trace 里 rhs `SBIS` 缺失、B 的 trace 里有它 —— 断言两者都成立。
/// 这是**真跑出来的短路证据**（不是只看代码里有没有分支）。
#[test]
fn semantics_bool_or_short_circuits_rhs() {
    let mut p = program(
        vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
        vec![],
    );
    state_bool(&mut p, "flag", false);
    let call = |m: &str| Expr::Periph {
        handle: "btn".to_string(),
        kind: Some("Gpio.InputPullUp".to_string()),
        fake: None,
        method: m.to_string(),
        args: Vec::new(),
        ret: Ty::Bool,
    };
    p.fns[0].body.push(assign(
        "flag",
        Expr::Bin(
            BinOp::Or,
            Box::new(call("is_high")),
            Box::new(call("is_low")),
            Ty::Bool,
        ),
    ));
    let image = lower(&p, &target()).expect("降级");
    let pcs = sbis_pind2_pcs(&image);
    assert_eq!(pcs.len(), 2, "`or` 两侧各有一处读引脚（{pcs:?}）");
    let (lhs_pc, rhs_pc) = (pcs[0], pcs[1]);

    // 运行 A：PIND.2 = 1 ⇒ lhs 真 ⇒ 短路，不执行 rhs
    let mut m = Machine::new(&image.code).unwrap();
    m.set_data(0x29, &[0b0000_0100]).unwrap();
    m.set_trace(true);
    assert!(matches!(m.run(5_000).unwrap(), Stop::Halted { .. }));
    assert_eq!(m.data(0x0100).unwrap() & 1, 1, "A：true or … ⇒ flag = 1");
    assert!(
        m.trace().contains(&lhs_pc),
        "A：lhs 的读引脚应当执行（轨迹 {:#?}）",
        m.trace()
    );
    assert!(
        !m.trace().contains(&rhs_pc),
        "A：lhs 已为真 ⇒ rhs 的读引脚**不应**执行（短路！实际轨迹含它：{:#?}）",
        m.trace()
    );

    // 运行 B：PIND.2 = 0 ⇒ lhs 假 ⇒ 必须求值 rhs
    let mut m = Machine::new(&image.code).unwrap();
    m.set_data(0x29, &[0]).unwrap();
    m.set_trace(true);
    assert!(matches!(m.run(5_000).unwrap(), Stop::Halted { .. }));
    assert_eq!(
        m.data(0x0100).unwrap() & 1,
        1,
        "B：false or is_low() ⇒ flag = 1"
    );
    assert!(
        m.trace().contains(&rhs_pc),
        "B：lhs 为假 ⇒ rhs 的读引脚应当执行（轨迹 {:#?}）",
        m.trace()
    );
}

/// **程序**：`state.flag = btn.is_high() and btn.is_low()`（bool `and`，短路）。
///
/// * **运行 A**：`PIND.2 = 0` ⇒ `is_high()` 假 ⇒ **不执行** rhs（`is_low()` 不会跑）；
///   `flag = 0`。
/// * **运行 B**：`PIND.2 = 1` ⇒ `is_high()` 真 ⇒ 执行 rhs（`is_low()` 假）；`flag = 0`。
#[test]
fn semantics_bool_and_short_circuits_rhs() {
    let mut p = program(
        vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
        vec![],
    );
    state_bool(&mut p, "flag", true);
    let call = |m: &str| Expr::Periph {
        handle: "btn".to_string(),
        kind: Some("Gpio.InputPullUp".to_string()),
        fake: None,
        method: m.to_string(),
        args: Vec::new(),
        ret: Ty::Bool,
    };
    p.fns[0].body.push(assign(
        "flag",
        Expr::Bin(
            BinOp::And,
            Box::new(call("is_high")),
            Box::new(call("is_low")),
            Ty::Bool,
        ),
    ));
    let image = lower(&p, &target()).expect("降级");
    let pcs = sbis_pind2_pcs(&image);
    assert_eq!(pcs.len(), 2, "`and` 两侧各有一处读引脚");
    let (lhs_pc, rhs_pc) = (pcs[0], pcs[1]);

    // 运行 A：PIND.2 = 0 ⇒ lhs 假 ⇒ 短路（rhs 不执行）
    let mut m = Machine::new(&image.code).unwrap();
    m.set_data(0x29, &[0]).unwrap();
    m.set_trace(true);
    assert!(matches!(m.run(5_000).unwrap(), Stop::Halted { .. }));
    assert_eq!(m.data(0x0100).unwrap() & 1, 0, "A：false and … ⇒ flag = 0");
    assert!(m.trace().contains(&lhs_pc), "A：lhs 应当执行");
    assert!(
        !m.trace().contains(&rhs_pc),
        "A：lhs 已为假 ⇒ rhs 的读引脚**不应**执行（短路！实际轨迹含它：{:#?}）",
        m.trace()
    );

    // 运行 B：PIND.2 = 1 ⇒ lhs 真 ⇒ 求值 rhs
    let mut m = Machine::new(&image.code).unwrap();
    m.set_data(0x29, &[0b0000_0100]).unwrap();
    m.set_trace(true);
    assert!(matches!(m.run(5_000).unwrap(), Stop::Halted { .. }));
    assert_eq!(
        m.data(0x0100).unwrap() & 1,
        0,
        "B：true and is_low() ⇒ flag = 0"
    );
    assert!(m.trace().contains(&rhs_pc), "B：rhs 应当执行");
}

// ═══════════════════════════ ④ `~x`（u8/u16/u32）═══════════════════════════

/// **程序**：`state.r = ~state.a`，三种宽度各跑一次（`UnOp::BitNot`，`spec/syntax.md`
/// 的"按位取反、仅整数"）。
///
/// **期望 / sim 实际**：`~0x0F = 0xF0`（u8）、`~0x1234 = 0xEDCB`（u16）、
/// `~0x12345678 = 0xEDCBA987`（u32）。
///
/// 出处：`COM`（手册 p.63，`Rd ← $FF - Rd`，逐字节）。
#[test]
fn semantics_bit_not_u8_u16_u32() {
    // u8：a=0x0F、r 在 a 后一字节
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U8, 0x0F);
    state_int(&mut p, "r", Ty::U8, 0);
    p.fns[0].body.push(assign(
        "r",
        Expr::Un(UnOp::BitNot, Box::new(state_field("a", Ty::U8)), Ty::U8),
    ));
    let m = run(&p);
    assert_eq!(m.data(0x0101).unwrap(), 0xF0, "u8: ~0x0F = 0xF0");

    // u16：a=0x0100..01、r=0x0102..03
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U16, 0x1234);
    state_int(&mut p, "r", Ty::U16, 0);
    p.fns[0].body.push(assign(
        "r",
        Expr::Un(UnOp::BitNot, Box::new(state_field("a", Ty::U16)), Ty::U16),
    ));
    let m = run(&p);
    assert_eq!(u16_at(&m, 0x0102), 0xEDCB, "u16: ~0x1234 = 0xEDCB");

    // u32：a=0x0100..03、r=0x0104..07
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U32, 0x1234_5678);
    state_int(&mut p, "r", Ty::U32, 0);
    p.fns[0].body.push(assign(
        "r",
        Expr::Un(UnOp::BitNot, Box::new(state_field("a", Ty::U32)), Ty::U32),
    ));
    let m = run(&p);
    let b = m.data_range(0x0104, 4).unwrap();
    let got = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    assert_eq!(got, 0xEDCB_A987, "u32: ~0x12345678 = 0xEDCBA987");
}

// ═══════════════════════════ ⑤ 值位置 `if`（两分支各跑一次）═══════════════════════════

/// **程序**：`state.r = if state.flag { 0x11 } else { 0x22 }`（`Expr::If`）。
///
/// **期望 / sim 实际**：`flag = true` 时 `r = 0x11`；`flag = false` 时 `r = 0x22`
/// —— 两条分支各被真跑一次。
#[test]
fn semantics_if_expression_takes_both_branches() {
    for (flag, want) in [(true, 0x11u8), (false, 0x22u8)] {
        let mut p = program(vec![], vec![]);
        state_bool(&mut p, "flag", flag);
        state_int(&mut p, "r", Ty::U8, 0);
        // 槽位：flag=0x0100（bool 1 字节）、r=0x0101
        p.fns[0].body.push(assign(
            "r",
            Expr::If(
                Box::new(state_field("flag", Ty::Bool)),
                vec![Stmt::Return(Some(int(0x11, Ty::U8)))],
                vec![Stmt::Return(Some(int(0x22, Ty::U8)))],
                Ty::U8,
            ),
        ));
        let m = run(&p);
        assert_eq!(
            m.data(0x0101).unwrap(),
            want,
            "flag = {flag} ⇒ 值位置 if 应当取 {want:#04X}"
        );
    }
}

// ═══════════════════════════ ⑥ ADC 读序（预置 ADCL/ADCH）═══════════════════════════

/// **程序**：`periph adc: AnalogIn on chip.pc0; state.r = adc.read()`（u16）。
///
/// **期望**：sim 的 ADC 模型给出 `0x2A5` ⇒ `state.r = 0x02A5`（`ADCL = 0xA5`、
/// `ADCH = 0x02`）。**sim 实际**：断言 `state.r` 与 ADMUX/ADCSRA 的初始化痕迹。
///
/// 这条同时验证**读序**：模型一次写好 `ADCL`/`ADCH`，若后端把 `ADCH` 先读，结果会变成
/// `0xA502` ⇒ 断言能抓住顺序写反（手册 §23.2 p.206："ADCL must be read first, then ADCH"）。
///
/// **⚠️ 这里抓到第二个后端真 bug（2026-11-01）**：`Cg::adc_wait_done` 用
/// `isa::sbrs(OP, ADCSRA_ADSC_BIT)` —— `SBRS` 是"位为 **1** 则跳过下一条"，所以这条循环
/// 是"等 ADSC **置位**才退出"，而手册 §23.3 p.207 说转换**进行中** ADSC 读回 1、**完成时
/// 硬件清零** ⇒ 应当等**清零**（正确指令是 `sbrc`：位为 0 才跳过）。真板上：写完 ADSC 立刻
/// 读到 1 ⇒ 轮询**立即退出**、可能读到未完成/上一次的结果；本 sim 的 ADC 模型"写 ADSC 即
/// 完成（清 0）"⇒ 变成**死循环**（`run` 返回 StepLimit，测试会 panic）。**按任务约束
/// （cgen-avr 只允许加测试）先 `#[ignore]` 记录**；修好后去掉 `ignore` 即成为回归测试。
#[test]
fn semantics_adc_read_returns_result_in_adcl_adch_order() {
    let mut p = program(vec![periph("adc", "AnalogIn", Some((2, 0)), false)], vec![]);
    state_int(&mut p, "r", Ty::U16, 0);
    p.fns[0].body.push(assign(
        "r",
        Expr::Periph {
            handle: "adc".to_string(),
            kind: None,
            fake: None,
            method: "read".to_string(),
            args: Vec::new(),
            ret: Ty::U16,
        },
    ));
    let image = lower(&p, &target()).expect("降级");
    let mut m = Machine::new(&image.code).unwrap();
    m.set_adc_value(0x2A5);
    assert!(matches!(m.run(5_000).unwrap(), Stop::Halted { .. }));
    assert_eq!(
        u16_at(&m, 0x0100),
        0x02A5,
        "adc.read() 应当把 ADCL/ADCH 按低/高拼回 0x02A5"
    );
    // 初始化痕迹：ADMUX 的 MUX=0（PC0 = ADC0）、ADCSRA 的 ADEN=1（数据手册 §23.9 p.217-218）
    assert_eq!(m.data(0x7C).unwrap() & 0x0F, 0x00, "ADMUX.MUX = 0（ADC0）");
    assert_ne!(m.data(0x7A).unwrap() & 0x80, 0, "ADCSRA.ADEN = 1");
}

// ═══════════════════════════ ⑦ GPIO 输入分支（预置 PINx）═══════════════════════════

/// **程序**：`if btn.is_high() { state.r = 1 } else { state.r = 2 }`
/// （`Gpio.InputPullUp on chip.pd2`）。
///
/// **期望 / sim 实际**：预置 `PIND.2 = 1` ⇒ `r = 1`；预置 `PIND.2 = 0` ⇒ `r = 2`。
///
/// 出处：`PINx` 读引脚（数据手册 §13.2.4 p.60）、内部上拉 `PORTxn=1`（§13.2.1 p.59）。
#[test]
fn semantics_gpio_input_branches_on_pin_level() {
    for (pind, want) in [(0b0000_0100u8, 1u8), (0u8, 2u8)] {
        let mut p = program(
            vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
            vec![],
        );
        state_int(&mut p, "r", Ty::U8, 0);
        p.fns[0].body.push(Stmt::If {
            cond: Expr::Periph {
                handle: "btn".to_string(),
                kind: Some("Gpio.InputPullUp".to_string()),
                fake: None,
                method: "is_high".to_string(),
                args: Vec::new(),
                ret: Ty::Bool,
            },
            then: vec![assign("r", int(1, Ty::U8))],
            els: vec![assign("r", int(2, Ty::U8))],
        });
        let image = lower(&p, &target()).expect("降级");
        let mut m = Machine::new(&image.code).unwrap();
        m.set_data(0x29, &[pind]).unwrap(); // PIND
        assert!(matches!(m.run(5_000).unwrap(), Stop::Halted { .. }));
        assert_eq!(
            m.data(0x0100).unwrap(),
            want,
            "PIND.2 = {} ⇒ 期望 r = {want}",
            if pind & 0x04 != 0 {
                "1（高）"
            } else {
                "0（低）"
            }
        );
    }
}

// ═══════════════════════════ ⑧ 循环：while / loop / for / break / continue ═══════════════════════════
//
// 语义依据：
// * `while 条件 { }`：条件在**循环头**每轮重算（用户可见的语义；C 后端生成 C 的 `while`，
//   ARM 后端同）；
// * `loop { }`：唯一出口是 `break`；
// * `for i in lo..hi { }`：整数半开区间（`docs/14-gaps-decisions.md` 决策 4 表："✅ 已实现"），
//   等价于 `let i = lo; while i < hi { body; i += 1 }`；**`hi` 每轮重算**（C 后端生成
//   `for (; i < hi; i++)`、ARM 后端 `top/cont/end` 三标签都是这个口径）；
// * **`for` + `continue` 会正常执行递增步**（`docs/14` 决策 4 表原句）⇒ `continue` 落到递增步，
//   不是条件处；
// * 嵌套循环里 `break`/`continue` 只作用于**最近一层**（`docs/04`/`docs/03`：`break` 打断最近
//   一层循环；8051/ARM 后端同）。
//
// 每条都写明"程序 / 期望 / sim 实际"，且都用 `zl-avr-sim` **真跑**后端生成的机器码。

/// 一个循环变量/条件的整数字面量（方便写 MIR）。
fn lit(v: i128, ty: Ty) -> Expr {
    Expr::Const(Const::Int(v), ty)
}

/// `local <name> < ty` 的表达式。
fn local(name: &str, ty: Ty) -> Expr {
    Expr::Local(name.to_string(), ty)
}

/// `a < b` / `a == b` 这样的比较（结果类型 `bool`，MIR 的 `Expr::Bin` 第 4 字段）。
fn cmp_expr(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b), Ty::Bool)
}

/// `a + b`（同型）。
fn add_expr(a: Expr, b: Expr, ty: Ty) -> Expr {
    Expr::Bin(BinOp::Add, Box::new(a), Box::new(b), ty)
}

/// **程序 1**（`while` 计数求和）：
///
/// ```zl
/// state S = { i: u8 = 0, sum: u8 = 0 }
/// fn main() {
///   while state.i < 5 { state.sum = state.sum + state.i; state.i = state.i + 1 }
/// }
/// ```
///
/// **期望**：`state.sum = 0+1+2+3+4 = 10`、`state.i = 5`（循环跑 5 轮）。
/// **sim 实际**：断言 `sum = 10`、`i = 5`。
/// （槽位：i = 0x0100、sum = 0x0101。）
#[test]
fn semantics_while_counts_and_sums() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "i", Ty::U8, 0);
    state_int(&mut p, "sum", Ty::U8, 0);
    p.fns[0].body.push(Stmt::While {
        cond: cmp_expr(BinOp::Lt, state_field("i", Ty::U8), lit(5, Ty::U8)),
        body: vec![
            assign(
                "sum",
                add_expr(state_field("sum", Ty::U8), state_field("i", Ty::U8), Ty::U8),
            ),
            assign(
                "i",
                add_expr(state_field("i", Ty::U8), lit(1, Ty::U8), Ty::U8),
            ),
        ],
    });
    let m = run(&p);
    assert_eq!(m.data(0x0101).unwrap(), 10, "while：sum = 0+1+2+3+4 = 10");
    assert_eq!(m.data(0x0100).unwrap(), 5, "while：i 应当是 5（跑 5 轮）");
}

/// **程序 2**（`loop` + `break`）：
///
/// ```zl
/// state S = { n: u8 = 0 }
/// fn main() { loop { state.n = state.n + 1; if state.n == 3 { break } } }
/// ```
///
/// **期望**：`n = 3`（第 3 次进 if 时 break 退出）。
/// **sim 实际**：断言 `n = 3`。
#[test]
fn semantics_loop_breaks_out() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "n", Ty::U8, 0);
    p.fns[0].body.push(Stmt::Loop {
        body: vec![
            assign(
                "n",
                add_expr(state_field("n", Ty::U8), lit(1, Ty::U8), Ty::U8),
            ),
            Stmt::If {
                cond: cmp_expr(BinOp::Eq, state_field("n", Ty::U8), lit(3, Ty::U8)),
                then: vec![Stmt::Break],
                els: vec![],
            },
        ],
    });
    let m = run(&p);
    assert_eq!(
        m.data(0x0100).unwrap(),
        3,
        "loop：应当在第 3 次迭代 break 退出"
    );
}

/// **程序 3**（`for` + `continue` ⇒ 递增步仍执行 —— 8051/Xtensa 都踩过的坑）：
///
/// ```zl
/// state S = { sum: u8 = 0 }
/// fn main() { for i in 0..4 { if i == 1 { continue }; state.sum = state.sum + i } }
/// ```
///
/// **期望**：`sum = 0 + 2 + 3 = 5`（i=1 被 continue 跳过加法，但递增值 1→2 照常执行）。
/// **sim 实际**：断言 `sum = 5`；若 `continue` 落到条件处而跳过递增，会**死循环**
/// （`run` 返回 StepLimit ⇒ 测试 panic），所以这条同时证明"不会跳过递增"。
#[test]
fn semantics_for_continue_still_runs_increment() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "sum", Ty::U8, 0);
    p.fns[0].body.push(Stmt::ForRange {
        name: "i".to_string(),
        lo: lit(0, Ty::U8),
        hi: lit(4, Ty::U8),
        body: vec![
            Stmt::If {
                cond: cmp_expr(BinOp::Eq, local("i", Ty::U8), lit(1, Ty::U8)),
                then: vec![Stmt::Continue],
                els: vec![],
            },
            assign(
                "sum",
                add_expr(state_field("sum", Ty::U8), local("i", Ty::U8), Ty::U8),
            ),
        ],
    });
    let m = run(&p);
    assert_eq!(
        m.data(0x0100).unwrap(),
        5,
        "for+continue：sum = 0+2+3 = 5（continue 后递增步照常执行）"
    );
}

/// **程序 4**（`for` + `break` 提前退出）：
///
/// ```zl
/// state S = { sum: u8 = 0 }
/// fn main() { for i in 0..10 { if i == 3 { break }; state.sum = state.sum + i } }
/// ```
///
/// **期望**：`sum = 0+1+2 = 3`（i=3 直接 break，不加、也不继续）。
/// **sim 实际**：断言 `sum = 3`。
#[test]
fn semantics_for_break_exits_early() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "sum", Ty::U8, 0);
    p.fns[0].body.push(Stmt::ForRange {
        name: "i".to_string(),
        lo: lit(0, Ty::U8),
        hi: lit(10, Ty::U8),
        body: vec![
            Stmt::If {
                cond: cmp_expr(BinOp::Eq, local("i", Ty::U8), lit(3, Ty::U8)),
                then: vec![Stmt::Break],
                els: vec![],
            },
            assign(
                "sum",
                add_expr(state_field("sum", Ty::U8), local("i", Ty::U8), Ty::U8),
            ),
        ],
    });
    let m = run(&p);
    assert_eq!(m.data(0x0100).unwrap(), 3, "for+break：sum = 0+1+2 = 3");
}

/// **程序 5**（嵌套循环：`break` 只跳**最近一层**）：
///
/// ```zl
/// state S = { sum: u16 = 0 }
/// fn main() {
///   for i in 0..3 {
///     for j in 0..3 {
///       if j == 1 { break }         // 只跳出内层
///       state.sum = state.sum + 1   // 每外层轮执行 1 次
///     }
///     state.sum = state.sum + 10    // 外层标记：证明外层没被 break 掉
///   }
/// }
/// ```
///
/// **期望**：每轮外层：内层 +1（j=0）然后 break；外层 +10 ⇒ 每轮 11，共 `3 × 11 = 33`。
/// 若 `break` 误跳外层 ⇒ 只跑 1 轮 ⇒ `11`（测试会红）。
/// **sim 实际**：断言 `sum = 33`。
#[test]
fn semantics_nested_loops_break_only_inner() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "sum", Ty::U16, 0);
    let inner = Stmt::ForRange {
        name: "j".to_string(),
        lo: lit(0, Ty::U8),
        hi: lit(3, Ty::U8),
        body: vec![
            Stmt::If {
                cond: cmp_expr(BinOp::Eq, local("j", Ty::U8), lit(1, Ty::U8)),
                then: vec![Stmt::Break],
                els: vec![],
            },
            assign(
                "sum",
                add_expr(state_field("sum", Ty::U16), lit(1, Ty::U16), Ty::U16),
            ),
        ],
    };
    p.fns[0].body.push(Stmt::ForRange {
        name: "i".to_string(),
        lo: lit(0, Ty::U8),
        hi: lit(3, Ty::U8),
        body: vec![
            inner,
            assign(
                "sum",
                add_expr(state_field("sum", Ty::U16), lit(10, Ty::U16), Ty::U16),
            ),
        ],
    });
    let m = run(&p);
    // sum 是 u16：0x0100..0x0101
    assert_eq!(
        u16_at(&m, 0x0100),
        33,
        "嵌套 break：每轮外层 1 + 10，共 3 轮 = 33（break 误跳外层会得 11）"
    );
}

/// **程序 6**（`while` + `continue`：`continue` 回循环头**重算条件**）：
///
/// ```zl
/// state S = { i: u8 = 0, sum: u8 = 0 }
/// fn main() {
///   while state.i < 5 {
///     state.i = state.i + 1
///     if state.i == 3 { continue }
///     state.sum = state.sum + state.i
///   }
/// }
/// ```
///
/// **期望**：`i = 1..=5` 中跳过 3 ⇒ `sum = 1+2+4+5 = 12`、`i = 5`。
/// **sim 实际**：断言 `sum = 12`、`i = 5`。
#[test]
fn semantics_while_continue_rechecks_condition() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "i", Ty::U8, 0);
    state_int(&mut p, "sum", Ty::U8, 0);
    p.fns[0].body.push(Stmt::While {
        cond: cmp_expr(BinOp::Lt, state_field("i", Ty::U8), lit(5, Ty::U8)),
        body: vec![
            assign(
                "i",
                add_expr(state_field("i", Ty::U8), lit(1, Ty::U8), Ty::U8),
            ),
            Stmt::If {
                cond: cmp_expr(BinOp::Eq, state_field("i", Ty::U8), lit(3, Ty::U8)),
                then: vec![Stmt::Continue],
                els: vec![],
            },
            assign(
                "sum",
                add_expr(state_field("sum", Ty::U8), state_field("i", Ty::U8), Ty::U8),
            ),
        ],
    });
    let m = run(&p);
    assert_eq!(
        m.data(0x0101).unwrap(),
        12,
        "while+continue：sum = 1+2+4+5 = 12"
    );
    assert_eq!(m.data(0x0100).unwrap(), 5, "while+continue：i 应当到 5");
}

/// **程序 7**（`for` 的 u16 循环变量 + u16 累加；覆盖递增步的 ADD/ADC 进位链）：
///
/// ```zl
/// state S = { sum: u16 = 0 }
/// fn main() { for i in 0..300 { state.sum = state.sum + 1 } }
/// ```
///
/// **期望**：循环 300 轮 ⇒ `sum = 300`（u16 的 `i = i + 1` 要跨高低字节进位）。
/// **sim 实际**：断言 `sum = 300`。
#[test]
fn semantics_for_u16_loop_var_counts_300() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "sum", Ty::U16, 0);
    p.fns[0].body.push(Stmt::ForRange {
        name: "i".to_string(),
        lo: lit(0, Ty::U16),
        hi: lit(300, Ty::U16),
        body: vec![assign(
            "sum",
            add_expr(state_field("sum", Ty::U16), lit(1, Ty::U16), Ty::U16),
        )],
    });
    let m = run(&p);
    assert_eq!(u16_at(&m, 0x0100), 300, "u16 for：300 轮 ⇒ sum = 300");
}

/// **程序 8**（`for` 里 `break` 与 `continue` 混用）：
///
/// ```zl
/// state S = { sum: u8 = 0 }
/// fn main() { for i in 0..6 { if i == 2 { continue }; if i == 4 { break }; state.sum = state.sum + i } }
/// ```
///
/// **期望**：i=0,1 加（1）、i=2 continue、i=3 加（+3）、i=4 break ⇒ `sum = 0+1+3 = 4`。
/// **sim 实际**：断言 `sum = 4`。
#[test]
fn semantics_for_break_and_continue_combined() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "sum", Ty::U8, 0);
    p.fns[0].body.push(Stmt::ForRange {
        name: "i".to_string(),
        lo: lit(0, Ty::U8),
        hi: lit(6, Ty::U8),
        body: vec![
            Stmt::If {
                cond: cmp_expr(BinOp::Eq, local("i", Ty::U8), lit(2, Ty::U8)),
                then: vec![Stmt::Continue],
                els: vec![],
            },
            Stmt::If {
                cond: cmp_expr(BinOp::Eq, local("i", Ty::U8), lit(4, Ty::U8)),
                then: vec![Stmt::Break],
                els: vec![],
            },
            assign(
                "sum",
                add_expr(state_field("sum", Ty::U8), local("i", Ty::U8), Ty::U8),
            ),
        ],
    });
    let m = run(&p);
    assert_eq!(m.data(0x0100).unwrap(), 4, "for 混用：sum = 0+1+3 = 4");
}

/// **程序 9**（`for` 的 u32 循环变量：`u32` 的 `<` 与 `i = i + 1` 是 CP/CPC 4 字节链）：
///
/// ```zl
/// state S = { sum: u32 = 0 }
/// fn main() { for i in 0u32..300u32 { state.sum = state.sum + 1 } }
/// ```
///
/// **期望**：300 轮 ⇒ `sum = 300`。**sim 实际**：断言（u32 的 `<` 用 `CP/CPC` 4 字节，
/// `C` = 无符号借位，和 u8/u16 同一口径；`for` 的递增走 `ADD/ADC` 4 字节链）。
#[test]
fn semantics_for_u32_loop_var_counts_300() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "sum", Ty::U32, 0);
    p.fns[0].body.push(Stmt::ForRange {
        name: "i".to_string(),
        lo: lit(0, Ty::U32),
        hi: lit(300, Ty::U32),
        body: vec![assign(
            "sum",
            add_expr(state_field("sum", Ty::U32), lit(1, Ty::U32), Ty::U32),
        )],
    });
    let m = run(&p);
    let b = m.data_range(0x0100, 4).unwrap();
    assert_eq!(
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]),
        300,
        "u32 for：300 轮"
    );
}

/// **程序 10**（`while` 的 `<=` / `>` 条件：值位置比较的"两条分支组合"模板）：
///
/// ```zl
/// state S = { i: u8 = 0, sum: u8 = 0 }
/// fn main() { while state.i <= 4 { state.sum = state.sum + state.i; state.i = state.i + 1 } }
/// ```
/// ⇒ `sum = 0+1+2+3+4 = 10`（`<=` = `C=1 或 Z=1` 两条分支）；
///
/// ```zl
/// state S = { n: u8 = 5 }
/// fn main() { while state.n > 0 { state.n = state.n - 1 } }
/// ```
/// ⇒ `n = 0`（`>` = `C=0 且 Z=0` 两条分支）。
#[test]
fn semantics_while_le_and_gt_conditions() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "i", Ty::U8, 0);
    state_int(&mut p, "sum", Ty::U8, 0);
    p.fns[0].body.push(Stmt::While {
        cond: cmp_expr(BinOp::Le, state_field("i", Ty::U8), lit(4, Ty::U8)),
        body: vec![
            assign(
                "sum",
                add_expr(state_field("sum", Ty::U8), state_field("i", Ty::U8), Ty::U8),
            ),
            assign(
                "i",
                add_expr(state_field("i", Ty::U8), lit(1, Ty::U8), Ty::U8),
            ),
        ],
    });
    let m = run(&p);
    assert_eq!(m.data(0x0101).unwrap(), 10, "while i <= 4：sum = 10");

    let mut p = program(vec![], vec![]);
    state_int(&mut p, "n", Ty::U8, 5);
    p.fns[0].body.push(Stmt::While {
        cond: cmp_expr(BinOp::Gt, state_field("n", Ty::U8), lit(0, Ty::U8)),
        body: vec![assign(
            "n",
            Expr::Bin(
                BinOp::Sub,
                Box::new(state_field("n", Ty::U8)),
                Box::new(lit(1, Ty::U8)),
                Ty::U8,
            ),
        )],
    });
    let m = run(&p);
    assert_eq!(m.data(0x0100).unwrap(), 0, "while n > 0：n 递减到 0");
}

/// **程序 11**（嵌套 `for` 用**同名**循环变量：作用域遮罩正确性）：
///
/// ```zl
/// state S = { sum: u8 = 0 }
/// fn main() {
///   for i in 0..2 {
///     for i in 0..2 { state.sum = state.sum + 1 }   // 内层 i 遮蔽外层 i
///   }
/// }
/// ```
///
/// **期望**：外层 2 轮 × 内层 2 轮 = 4；且内层结束后外层 `i` 恢复自己的槽（否则外层条件
/// 读到内层的 2 会**提前退出** ⇒ 只有 2，或死循环）。
/// **sim 实际**：断言 `sum = 4`。
/// 实现依据：`Cg::for_range` 用"临时遮罩"保存/恢复同名槽位映射（不是简单覆盖）。
#[test]
fn semantics_nested_for_with_shadowed_same_name() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "sum", Ty::U8, 0);
    let inner = Stmt::ForRange {
        name: "i".to_string(),
        lo: lit(0, Ty::U8),
        hi: lit(2, Ty::U8),
        body: vec![assign(
            "sum",
            add_expr(state_field("sum", Ty::U8), lit(1, Ty::U8), Ty::U8),
        )],
    };
    p.fns[0].body.push(Stmt::ForRange {
        name: "i".to_string(),
        lo: lit(0, Ty::U8),
        hi: lit(2, Ty::U8),
        body: vec![inner],
    });
    let m = run(&p);
    assert_eq!(
        m.data(0x0100).unwrap(),
        4,
        "嵌套同名 for：2 × 2 = 4（内层遮蔽外层、结束后恢复）"
    );
}

// ═══════════════════ ⑨ `every`（Timer0 溢出中断）：sim 真跑（Timer0 + 中断派发）═══════════════════
//
// 事实与页号（ATmega328P 数据手册）：
// * Timer0 寄存器数据地址见芯片包 `[avr.reg]` + Register Summary p.278-280：
//   `TCCR0A/B=0x44/0x45`、`TCNT0=0x46`、`OCR0A/B=0x47/0x48`、`TIFR0=0x55`、`TIMSK0=0x6E`；
// * 时钟选择 `TCCR0B.CS02:0` 的 `101` = clk/1024（Table 14-9 **p.87**）——后端固定用它，
//   reload = `256 − round(F_CPU·ms/(1000·1024))`（`Cg::timer0_ticks`，§14.9 p.87）；
// * `TIMSK0.TOIE0`（bit0）使能溢出中断、`TIFR0.TOV0`（bit0）是溢出标志、**写 1 清零**
//   （§14.9.6-14.9.7 **p.88**）；
// * 中断响应：清 `SREG.I`、压返回地址、跳向量；`RETI` 弹 PC 并置 `I`（§6.7 **p.15**、
//   §6.7.1 **p.16**）；"SEI 之后那条指令先执行完"（p.16）；响应 4 周期（p.16）；
// * 向量表：`TIMER0 OVF` = Vector No.17（0 起算 16）⇒ 32 KB 设备用 4 字节 `JMP` 向量
//   （`flash_len > 8192`）⇒ **字地址 32**（Table 11-1 **p.49**；芯片包 `[avr.vec] = 16`）。
//
// **sim 是简化模型**：Timer0 只做"普通模式计数 + 溢出/比较匹配 flag + 中断派发"，
// 不做其它定时器/外设时序、不做周期精确的预分频相位；真板**未验证 ✗**。

/// 一个 `every` 任务。
fn every(period_ms: u64, body: Vec<Stmt>) -> zl_mir::ir::Task {
    zl_mir::ir::Task {
        name: "tick".to_string(),
        period_ms,
        oneshot: false,
        body,
    }
}

/// `state.<name> = state.<name> + 1`（u8）。
fn bump(name: &str, ty: Ty) -> Stmt {
    assign(name, add_expr(state_field(name, ty), lit(1, ty), ty))
}

/// **程序 A**（`every 1ms` 计数，主循环等它到 3）：
///
/// ```zl
/// state S = { ticks: u8 = 0 }
/// every 1 ms { state.ticks = state.ticks + 1u8 }
/// fn main() { while state.ticks < 3 { } }
/// ```
///
/// **期望**：`ticks == 3`（证明中断真的被派发、且主循环读到 ISR 写的值退出）；
/// `interrupts_taken >= 3`；周期 `>= 3 × 16 × 1024`（1 ms = 16 tick × clk/1024 = 16384 周期）。
/// **sim 实际**：断言三条都成立。
#[test]
fn semantics_every_ticks_visible_to_main_loop() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "ticks", Ty::U8, 0);
    p.tasks.push(every(1, vec![bump("ticks", Ty::U8)]));
    p.fns[0].body.push(Stmt::While {
        cond: cmp_expr(BinOp::Lt, state_field("ticks", Ty::U8), lit(3, Ty::U8)),
        body: vec![],
    });
    let m = run(&p);
    assert_eq!(
        m.data(0x0100).unwrap(),
        3,
        "every 1ms：主循环退出时 ticks == 3"
    );
    assert!(
        m.interrupts_taken() >= 3,
        "应当至少派发 3 次 Timer0 溢出中断（实际 {}）",
        m.interrupts_taken()
    );
    assert!(
        m.cycles() >= 3 * 16 * 1024,
        "1ms ≈ 16 tick × clk/1024 = 16384 周期；3 次溢出应当 ≥ 49152 周期（实际 {}）",
        m.cycles()
    );
}

/// **程序 B**（ISR 置 flag，主循环等待后置 done）：
///
/// ```zl
/// state S = { flag: bool = false, done: u8 = 0 }
/// every 1 ms { state.flag = true }
/// fn main() { while state.flag == false { }; state.done = 1u8 }
/// ```
///
/// **期望**：`done == 1`（主循环真在等、看到 ISR 写的 flag 才往下走）、`flag == true`、
/// `interrupts_taken >= 1`。**sim 实际**：断言三条。
#[test]
fn semantics_every_isr_mutates_state_main_observes() {
    let mut p = program(vec![], vec![]);
    state_bool(&mut p, "flag", false);
    state_int(&mut p, "done", Ty::U8, 0);
    p.tasks.push(every(
        1,
        vec![assign("flag", Expr::Const(Const::Bool(true), Ty::Bool))],
    ));
    p.fns[0].body.push(Stmt::While {
        cond: cmp_expr(
            BinOp::Eq,
            state_field("flag", Ty::Bool),
            Expr::Const(Const::Bool(false), Ty::Bool),
        ),
        body: vec![],
    });
    p.fns[0].body.push(assign("done", lit(1, Ty::U8)));
    let m = run(&p);
    assert_eq!(
        m.data(0x0100).unwrap() & 1,
        1,
        "ISR 把 flag 置 true（主循环看到才能退出）"
    );
    assert_eq!(
        m.data(0x0101).unwrap(),
        1,
        "主循环等到 flag 后写下 done = 1"
    );
    assert!(m.interrupts_taken() >= 1, "至少一次 Timer0 中断");
}

/// **程序 C**（中断**打断**主循环的长计算，但不破坏结果 —— ISR 现场保存/恢复的运行时证据）：
///
/// ```zl
/// state S = { i: u32 = 0, sum: u32 = 0, ticks: u8 = 0 }
/// every 1 ms { state.ticks = state.ticks + 1u8 }
/// fn main() { while state.i < 1500u32 { state.sum = state.sum + state.i; state.i = state.i + 1u32 } }
/// ```
///
/// **期望**：`sum = 0+1+…+1499 = 1124250`、`i = 1500`（**中断多次插进来也没有算错一个字节**
/// —— 主循环的表达式求值用 `r16..r19`/`r24..r27`，ISR 入口把它们全压栈、出口镜像恢复）；
/// `ticks > 0` 且 `interrupts_taken >= 3`（证明中断真的在计算过程中发生过）。
/// **sim 实际**：断言四条。
#[test]
fn semantics_isr_interrupts_main_computation_without_corrupting_it() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "i", Ty::U32, 0);
    state_int(&mut p, "sum", Ty::U32, 0);
    state_int(&mut p, "ticks", Ty::U8, 0);
    p.tasks.push(every(1, vec![bump("ticks", Ty::U8)]));
    p.fns[0].body.push(Stmt::While {
        cond: cmp_expr(BinOp::Lt, state_field("i", Ty::U32), lit(1500, Ty::U32)),
        body: vec![
            assign(
                "sum",
                add_expr(
                    state_field("sum", Ty::U32),
                    state_field("i", Ty::U32),
                    Ty::U32,
                ),
            ),
            bump("i", Ty::U32),
        ],
    });
    let m = run(&p);
    // 槽位：i=0x0100..03、sum=0x0104..07、ticks=0x0108
    let i = {
        let b = m.data_range(0x0100, 4).unwrap();
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    };
    let sum = {
        let b = m.data_range(0x0104, 4).unwrap();
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    };
    assert_eq!(i, 1500, "主循环结束时 i == 1500");
    assert_eq!(
        sum,
        (0..1500u32).sum::<u32>(),
        "主循环的 u32 累加结果必须完全正确（ISR 打断多次也不能错）"
    );
    assert_ne!(m.data(0x0108).unwrap(), 0, "ISR 的 ticks 也必须在涨");
    assert!(
        m.interrupts_taken() >= 3,
        "这段计算跨了多个 1ms ⇒ 至少 3 次中断（实际 {}）",
        m.interrupts_taken()
    );
}

/// **程序 D**（周期性任务调度：两个 `every` 共用一个 Timer0，靠 ISR 里的软件计数器）：
///
/// ```zl
/// state S = { a: u8 = 0, b: u8 = 0 }
/// every 1 ms { state.a = state.a + 1u8 }
/// every 2 ms { state.b = state.b + 1u8 }
/// fn main() { while state.a < 6 { } }
/// ```
///
/// **期望**：基准周期 = gcd(1,2) = 1 ms；`2 ms` 任务用 16 位软件计数器（`SBIW` 递减到 0
/// 才跑、跑完重装）⇒ 6 次溢出后 `a = 6`、`b = 3`。**sim 实际**：断言 `a == 6 && b == 3`。
#[test]
fn semantics_multiple_every_tasks_share_timer0_counter() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U8, 0);
    state_int(&mut p, "b", Ty::U8, 0);
    p.tasks.push(every(1, vec![bump("a", Ty::U8)]));
    p.tasks.push(zl_mir::ir::Task {
        name: "slow".to_string(),
        period_ms: 2,
        oneshot: false,
        body: vec![bump("b", Ty::U8)],
    });
    p.fns[0].body.push(Stmt::While {
        cond: cmp_expr(BinOp::Lt, state_field("a", Ty::U8), lit(6, Ty::U8)),
        body: vec![],
    });
    let m = run(&p);
    // 槽位：`2ms` 任务的 16 位软件计数器先分到 0x0100..0x0101（`Cg::alloc_counter` 在
    // state 字段之前分配）⇒ `a` = 0x0102、`b` = 0x0103
    assert_eq!(m.data(0x0102).unwrap(), 6, "1ms 任务：6 次溢出 ⇒ a = 6");
    assert_eq!(
        m.data(0x0103).unwrap(),
        3,
        "2ms 任务：软件计数器每 2 次溢出跑一次 ⇒ b = 3"
    );
}

// ═══════════════════ ⑩ UART（USART0）：sim 真跑（收发 + 2 级 FIFO/DOR + UDRE 写语义 + 帧时间）═══════════════════
//
// 事实与页号（ATmega328P 数据手册）：
// * 寄存器数据地址见芯片包 `[avr.reg]` + Register Summary p.276；位/初值见 §19.10 p.159-162
//   （`UCSR0A` = RXC0 bit7 / TXC0 bit6 / UDRE0 bit5（初值 1）/ FE0 bit4 / DOR0 bit3 / UPE0 bit2 /
//   U2X0 bit1；`UCSR0B` = RXCIE0 bit7 / TXCIE0 bit6 / UDRIE0 bit5 / RXEN0 bit4 / TXEN0 bit3）；
// * **写 `UDR0`** = 装载 TX 缓冲，`UDRE0=1` 才接受、`UDRE0=0` 时数据被忽略（§19.10.1 p.159）；
//   `UDRE0` 由写 `UDR0` 清、在数据搬进移位寄存器后回 1（§19.6.3 p.151）；整帧发完置 `TXC0`（p.152）；
// * **读 `UDR0`** = 从 **2 级接收 FIFO** 弹一级，弹空后 `RXC0=0`（§19.10.1 p.159 / §19.7.3 p.154）；
//   缓冲满（2 个未读）时又到新字节 ⇒ **置 `DOR0`、新字节丢弃**（§19.7.4 p.154），`DOR0` 由读 `UDR0` 清；
// * **时间**：一位 = divisor·(UBRR0+1)（divisor 16 普通 / 8 双速，Table 19-1 p.146）；一帧 10 位
//   （1 起始+8 数据+1 停止，§19.4 p.148）；向量：`USART RX`=18（字 36）、`USART UDRE`=19（字 38)
//   （Table 11-1 p.49）；
// * **sim 是简化模型**：不做起始位检测/16× 过采样/校验位/9 位/同步/MPCM；`FE0/UPE0` 只能注入；
//   真板**未验证 ✗**（见 `crates/zl-avr-sim` 模块头"USART0"）。

/// `periph console: Uart(baud = …)` 的 MIR 形状。
fn uart_periph(baud: u32) -> zl_mir::ir::Periph {
    let mut p = periph("console", "Uart", Some((3, 1)), false);
    p.baud = Some(baud);
    p
}

/// `console.<method>(args…)` 的外设方法表达式。
fn uart_call(method: &str, args: Vec<Expr>) -> Expr {
    let read = method == "read";
    Expr::Periph {
        handle: "console".to_string(),
        kind: Some("Uart".to_string()),
        fake: None,
        method: method.to_string(),
        args,
        ret: if read { Ty::Union(0) } else { Ty::Void },
    }
}

/// `match console.read() { Ok(byte) => ok, Empty => empty }`。
fn uart_read_match(ok: Vec<Stmt>, empty: Vec<Stmt>) -> Stmt {
    Stmt::Match {
        scrutinee: uart_call("read", vec![]),
        arms: vec![
            zl_mir::ir::Arm {
                variant: 0,
                binding: Some(("byte".to_string(), Ty::U8)),
                body: ok,
            },
            zl_mir::ir::Arm {
                variant: 1,
                binding: None,
                body: empty,
            },
        ],
    }
}

/// 一个 `u8` 局部绑定 `byte` 的读法。
fn binding() -> Expr {
    Expr::Local("byte".to_string(), Ty::U8)
}

/// 一段空转忙等（`for __d in 0..n { }`）：给 USART 的**时间**（按帧长）往前走。
/// 编译器不会优化掉循环（MIR 直接下沉成指令）。
fn busy_loop(n: i128) -> Stmt {
    Stmt::ForRange {
        name: "__usart_delay".to_string(),
        lo: lit(0, Ty::U16),
        hi: lit(n, Ty::U16),
        body: vec![],
    }
}

/// **程序 A**（直写路径的 `write` + **`write_line`**，TX 时序）：
///
/// ```zl
/// periph console: Uart(baud = 115200) on chip.pd1
/// fn main() { console.write("AB"); console.write_line("CD"); for __d in 0..1000 { } }
/// ```
///
/// **期望**：捕获的 TX 字节流 = `"AB"` + `"CD"` + **`\r\n`**（`spec/stdlib.md` G1：语言层行结束符
/// 是 `\r\n`），且**后端从不忽略写**（每次都等 `UDRE0`，§19.10.1 p.159）。
/// **sim 实际**：`usart_tx_bytes() == b"ABCD\r\n"`、`usart_tx_ignored_writes() == 0`。
#[test]
fn semantics_uart_write_and_write_line_capture_tx_bytes() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    let ab = p.intern_str(b"AB".to_vec());
    let cd = p.intern_str(b"CD".to_vec());
    p.fns[0]
        .body
        .push(Stmt::Expr(uart_call("write", vec![Expr::StrLit(ab)])));
    p.fns[0]
        .body
        .push(Stmt::Expr(uart_call("write_line", vec![Expr::StrLit(cd)])));
    p.fns[0].body.push(busy_loop(1000)); // 让最后几帧发完
    let m = run(&p);
    assert_eq!(
        m.usart_tx_bytes(),
        b"ABCD\r\n",
        "write 发 \"AB\"、write_line 发 \"CD\" + CRLF（行结束符 \\r\\n）"
    );
    assert_eq!(
        m.usart_tx_ignored_writes(),
        0,
        "后端每次都等 UDRE0 再写 UDR0 ⇒ 没有一次被忽略"
    );
}

/// **程序 B**（外部注入 RX ⇒ `match read()` 读到并写进 `state`；字节按波特率**过一会儿**才到）：
///
/// ```zl
/// periph console: Uart(baud = 115200) on chip.pd1
/// state S = { b: u8 = 0, empty: u8 = 0 }
/// fn main() {
///   loop { match console.read() { byte => { state.b = byte; break }, Empty => {} } }
/// }
/// ```
///
/// **期望**：仿真先 `inject_usart_rx(b"X")` ⇒ 主循环在字节**到达前**会走几次 `Empty`
/// （这是真时序：字节按波特率过一会儿才到），等到之后 `read()` 走 `Ok`、`state.b = 0x58`。
/// **sim 实际**：`b = 0x58`、`empty ≤ 1`（Empty 分支被走到过也别当失败——正常时序）。
#[test]
fn semantics_uart_rx_injected_byte_is_read() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "b", Ty::U8, 0);
    state_int(&mut p, "empty", Ty::U8, 0);
    p.fns[0].body.push(Stmt::Loop {
        body: vec![uart_read_match(
            vec![assign("b", binding()), Stmt::Break],
            vec![assign("empty", lit(1, Ty::U8))],
        )],
    });
    let image = lower(&p, &target()).expect("降级");
    let mut m = Machine::new(&image.code).expect("装载");
    m.inject_usart_rx(b"X");
    assert!(matches!(m.run(200_000).unwrap(), Stop::Halted { .. }));
    assert_eq!(
        m.data(0x0100).unwrap(),
        0x58,
        "read() 应当读到注入的 'X'（0x58）"
    );
    assert!(
        m.data(0x0101).unwrap() <= 1,
        "字节到达前走 Empty、到达后走 Ok（empty 是 0/1，不影响读到字节）"
    );
    assert_eq!(m.usart_rx_pending(), 0, "sim 侧 2 级 FIFO 应当已读空");
}

/// **程序 C**（RX 多字节不丢：循环读到固定个数才退出）：
///
/// ```zl
/// periph console: Uart(baud = 115200) on chip.pd1
/// state S = { total: u8 = 0, count: u8 = 0, last: u8 = 0, done: u8 = 0 }
/// fn main() {
///   loop { match console.read() { byte => {
///       total += byte; count += 1; last = byte; if count == 10 { break }
///   }, Empty => {} } }
///   done = 1
/// }
/// ```
///
/// **期望**：注入 `b"Hello,AVR!"`（10 字节，按波特率逐个到达）⇒ `count = 10`、
/// `last = '!' = 0x21`、`total = (Σ字节) & 0xFF = 810 & 0xFF = 42 (0x2A)`、`done = 1`，
/// 且 sim 的 2 级 FIFO/在途队列都空（一个都没丢；后端 RX ISR 每次都及时把 FIFO 读空）。
#[test]
fn semantics_uart_rx_multi_byte_no_loss() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "total", Ty::U8, 0);
    state_int(&mut p, "count", Ty::U8, 0);
    state_int(&mut p, "last", Ty::U8, 0);
    state_int(&mut p, "done", Ty::U8, 0);
    p.fns[0].body.push(Stmt::Loop {
        body: vec![uart_read_match(
            vec![
                assign(
                    "total",
                    add_expr(state_field("total", Ty::U8), binding(), Ty::U8),
                ),
                assign(
                    "count",
                    add_expr(state_field("count", Ty::U8), lit(1, Ty::U8), Ty::U8),
                ),
                assign("last", binding()),
                Stmt::If {
                    cond: cmp_expr(BinOp::Eq, state_field("count", Ty::U8), lit(10, Ty::U8)),
                    then: vec![Stmt::Break],
                    els: vec![],
                },
            ],
            vec![],
        )],
    });
    p.fns[0].body.push(assign("done", lit(1, Ty::U8)));
    let image = lower(&p, &target()).expect("降级");
    let mut m = Machine::new(&image.code).expect("装载");
    let injected = b"Hello,AVR!";
    m.inject_usart_rx(injected);
    assert!(matches!(m.run(200_000).unwrap(), Stop::Halted { .. }));
    let expect_total: u8 = injected.iter().fold(0u8, |a, b| a.wrapping_add(*b));
    // 槽位：total=0x0100、count=0x0101、last=0x0102、done=0x0103
    assert_eq!(
        m.data(0x0101).unwrap(),
        10,
        "10 个字节应当都读到（count = 10）"
    );
    assert_eq!(m.data(0x0102).unwrap(), b'!', "最后一个字节是 '!'");
    assert_eq!(m.data(0x0100).unwrap(), expect_total, "字节和（u8 回绕）");
    assert_eq!(m.data(0x0103).unwrap(), 1, "读完 10 个后 done = 1");
    assert_eq!(m.usart_rx_pending(), 0, "sim 的 2 级 FIFO 也应当被读空");
    assert_eq!(m.usart_rx_inflight(), 0, "注入的字节都应当已经到达");
}

/// **程序 D**（空环 ⇒ `Empty` 分支）：
///
/// ```zl
/// periph console: Uart(baud = 115200) on chip.pd1
/// state S = { b: u8 = 0, empty: u8 = 0 }
/// fn main() { match console.read() { byte => state.b = byte, Empty => state.empty = 1 } }
/// ```
///
/// **期望**：不注入任何字节 ⇒ 走 `Empty` 分支、`state.empty = 1`、`state.b = 0`。
#[test]
fn semantics_uart_read_empty_branch() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "b", Ty::U8, 0);
    state_int(&mut p, "empty", Ty::U8, 0);
    p.fns[0].body.push(uart_read_match(
        vec![assign("b", binding())],
        vec![assign("empty", lit(1, Ty::U8))],
    ));
    let m = run(&p);
    assert_eq!(m.data(0x0101).unwrap(), 1, "没有字节 ⇒ Empty 分支");
    assert_eq!(m.data(0x0100).unwrap(), 0, "Empty 分支不写 b");
}

/// **程序 E**（TX 环 + `USART_UDRE` ISR 多字节不丢；`write_line` 的 CRLF 也走环）：
///
/// ```zl
/// periph console: Uart(baud = 115200) on chip.pd1
/// state S = { done: u8 = 0, b: u8 = 0 }
/// fn main() {
///   match console.read() { byte => state.b = byte, Empty => {} }   // 强制分配 UART 环
///   console.write("abc"); console.write_line("de")                 // "de\r\n"
///   for __d in 0..2000 { }                                         // 给 UDRE ISR 排空的时间
///   state.done = 1
/// }
/// ```
///
/// **期望**：TX 环经 `USART_UDRE` 中断逐字节搬进 `UDR0` ⇒ 捕获字节流 = `b"abcde\r\n"`
/// （一个都不丢、也没有写被忽略），期间 UDRE 中断 ≥7 次，发送最终空闲。
#[test]
fn semantics_uart_tx_ring_drained_by_udre_isr() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "done", Ty::U8, 0);
    state_int(&mut p, "b", Ty::U8, 0);
    p.fns[0]
        .body
        .push(uart_read_match(vec![assign("b", binding())], vec![]));
    let abc = p.intern_str(b"abc".to_vec());
    let de = p.intern_str(b"de".to_vec());
    p.fns[0]
        .body
        .push(Stmt::Expr(uart_call("write", vec![Expr::StrLit(abc)])));
    p.fns[0]
        .body
        .push(Stmt::Expr(uart_call("write_line", vec![Expr::StrLit(de)])));
    p.fns[0].body.push(busy_loop(2000));
    p.fns[0].body.push(assign("done", lit(1, Ty::U8)));
    let image = lower(&p, &target()).expect("降级");
    let mut m = Machine::new(&image.code).expect("装载");
    assert!(matches!(m.run(200_000).unwrap(), Stop::Halted { .. }));
    assert_eq!(
        m.usart_tx_bytes(),
        b"abcde\r\n",
        "TX 环经 UDRE ISR 逐个字节发出（含 write_line 的 CRLF），一个都不丢"
    );
    assert_eq!(
        m.usart_tx_ignored_writes(),
        0,
        "UDRE ISR 写前已确认缓冲空 ⇒ 没有忽略"
    );
    assert!(m.interrupts_taken() >= 7, "7 个字节 ⇒ 至少 7 次 UDRE 中断");
    assert!(m.usart_tx_idle(), "程序结束时发送应当完全空闲");
    assert_eq!(m.data(0x0100).unwrap(), 1, "done = 1");
}

/// **新 1（后端行为 + L2 时间）**：`RX` 的字节**按波特率逐帧到达**，主循环等到 4 个字节：
///
/// ```zl
/// periph console: Uart(baud = 115200) on chip.pd1
/// state S = { count: u8 = 0, sum: u8 = 0 }
/// fn main() { loop { match console.read() { byte => { sum += byte; count += 1; if count == 4 { break } }, Empty => {} } } }
/// ```
///
/// **期望**：注入 `b"WXYZ"` ⇒ `count = 4`、`sum = 'W'+'X'+'Y'+'Z' mod 256`；且总周期
/// **≥ 4 × 一帧**（一帧 = 10 位，位长 = 16·(UBRR0+1) 或 8·(UBRR0+1)，Table 19-1 p.146 / §19.4 p.148）
/// —— 证明 sim 的接收**真的按时间**到、不是"一次性塞进去"。
/// **sim 实际**：`count=4`、`sum` 正确、`cycles >= 4*frame`（frame 由寄存器现算）。
#[test]
fn semantics_uart_rx_timing_follows_baud() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "count", Ty::U8, 0);
    state_int(&mut p, "sum", Ty::U8, 0);
    p.fns[0].body.push(Stmt::Loop {
        body: vec![uart_read_match(
            vec![
                assign(
                    "sum",
                    add_expr(state_field("sum", Ty::U8), binding(), Ty::U8),
                ),
                assign(
                    "count",
                    add_expr(state_field("count", Ty::U8), lit(1, Ty::U8), Ty::U8),
                ),
                Stmt::If {
                    cond: cmp_expr(BinOp::Eq, state_field("count", Ty::U8), lit(4, Ty::U8)),
                    then: vec![Stmt::Break],
                    els: vec![],
                },
            ],
            vec![],
        )],
    });
    let image = lower(&p, &target()).expect("降级");
    let mut m = Machine::new(&image.code).expect("装载");
    let injected = b"WXYZ";
    m.inject_usart_rx(injected);
    assert!(matches!(m.run(200_000).unwrap(), Stop::Halted { .. }));
    let expect_sum: u8 = injected.iter().fold(0u8, |a, b| a.wrapping_add(*b));
    assert_eq!(m.data(0x0100).unwrap(), 4, "4 个字节都应当被主循环读到");
    assert_eq!(m.data(0x0101).unwrap(), expect_sum, "字节和正确");
    let frame = m.usart_frame_cycles();
    assert!(
        m.cycles() >= 4 * frame,
        "4 个字节按波特率到达 ⇒ 总周期至少 4 帧（{frame} 周期/帧），实际 {} 周期",
        m.cycles()
    );
}

/// **新 2（后端行为 + L2 时间）**：后端**直写路径**每次都等 `UDRE0` 再写 `UDR0`
/// （`uart_send_polled`；§19.10.1 p.159 要求），所以：
/// * 发送字节流正确、**没有任何一次写被忽略**（`usart_tx_ignored_writes()==0`）；
/// * 相邻两个字节**发完时刻之差 ≈ 一帧**（发送被波特率"限速"，Table 19-1 p.146 / §19.4 p.148）。
///
/// **程序**：`write("LMNO")` + 忙等（让最后几帧发完）。**期望/实际**：见断言。
#[test]
fn semantics_uart_tx_polling_frame_timing_and_no_ignored_writes() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    let lmno = p.intern_str(b"LMNO".to_vec());
    p.fns[0]
        .body
        .push(Stmt::Expr(uart_call("write", vec![Expr::StrLit(lmno)])));
    p.fns[0].body.push(busy_loop(1000));
    let m = run(&p);
    assert_eq!(m.usart_tx_bytes(), b"LMNO");
    assert_eq!(
        m.usart_tx_ignored_writes(),
        0,
        "直写路径先等 UDRE0 ⇒ 不应该出现被忽略的写"
    );
    let frame = m.usart_frame_cycles();
    let bit = m.usart_bit_cycles();
    let marks = m.usart_tx_cycle_marks();
    assert_eq!(marks.len(), 4, "4 个字节都应当发完");
    for w in marks.windows(2) {
        let delta = w[1] - w[0];
        assert!(
            delta >= frame && delta <= frame + 2 * bit,
            "相邻字节发完间隔应当 ≈ 一帧（{frame} 周期，位长 {bit}）：实际 {delta}（marks={marks:?}）"
        );
    }
    assert!(
        m.cycles() >= 4 * frame,
        "按波特率发送 4 字节 ⇒ 总周期至少 4 帧（实际 {}）",
        m.cycles()
    );
}

/// **新 3（后端行为 + L1 一致性）**：后端的 `__isr_usart_rx__` **每次进中断只读一个 `UDR0`**
/// （一个中断消掉 FIFO 一级）⇒ 只要 CPU 跟得上，2 级 FIFO 不会溢出、字节按顺序全收到。
///
/// **程序**：循环读到 6 个字节才退出（同程序 C 的结构）。**期望**：注入 6 字节 ⇒ 全部按序读到；
/// `usart_rx_pending()==0`、`usart_rx_inflight()==0`（没有丢字节）。
///
/// **注意**：**DOR 溢出本身**无法用"后端生成的程序"构造 —— 后端 RX ISR 的现场保存/恢复约
/// 100 周期，而 `ubrr_of` 的最小分频是 `UBRR0=1` ⇒ 一帧最小 160 周期（`divisor=16`），
/// ISR 总能在一个字节到达前把 FIFO 读空（这是本 sim 周期模型下的结论）。所以 DOR 的**真跑**
/// 证据在 `crates/zl-avr-sim/src/tests.rs` 的 `usart_rx_two_level_fifo_sets_dor_and_drops_third`
/// （手写指令流：注入 3 字节不读 ⇒ DOR0=1、读两次拿到前两个）；这条测试只验证后端侧一致。
#[test]
fn semantics_uart_rx_irq_drains_two_level_fifo_without_loss() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "count", Ty::U8, 0);
    p.fns[0].body.push(Stmt::Loop {
        body: vec![uart_read_match(
            vec![
                assign(
                    "count",
                    add_expr(state_field("count", Ty::U8), lit(1, Ty::U8), Ty::U8),
                ),
                Stmt::If {
                    cond: cmp_expr(BinOp::Eq, state_field("count", Ty::U8), lit(6, Ty::U8)),
                    then: vec![Stmt::Break],
                    els: vec![],
                },
            ],
            vec![],
        )],
    });
    let image = lower(&p, &target()).expect("降级");
    let mut m = Machine::new(&image.code).expect("装载");
    m.inject_usart_rx(b"012345");
    assert!(matches!(m.run(200_000).unwrap(), Stop::Halted { .. }));
    assert_eq!(m.data(0x0100).unwrap(), 6, "6 个字节应当全部读到（无丢失）");
    assert_eq!(m.usart_rx_pending(), 0);
    assert_eq!(m.usart_rx_inflight(), 0);
}

// ═══════════════════ ⑪ UART 十进制打印（console.write(u8/u16/u32)）═══════════════════
//
// 后端实现：**10 的幂重复减法**（AVR 没有硬件除法）——见 `Cg::uart_write_decimal` 的推导。
// 这里用 `zl-avr-sim` 的 `usart_tx_bytes()` 捕获 TX 字节流，与 Rust `format!` 的字节**逐字节**
// 对比（含 `write_line` 的 CRLF 规则）。真板**未验证 ✗**。

/// `console.write(<u8>)` 的边界值（常量实参）：`0/9/10/99/100/255`。
///
/// **期望字节流**：`"0" "9" "10" "99" "100" "255"` 拼接 = `b"091099100255"`
/// （前导零抑制 + 最低位强制输出：0 打 `"0"` 而不是空串）。
/// **sim 实际**：捕获字节流逐字节相等。
#[test]
fn semantics_uart_decimal_write_u8_boundaries() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    for v in [0u8, 9, 10, 99, 100, 255] {
        p.fns[0].body.push(Stmt::Expr(uart_call(
            "write",
            vec![Expr::Const(Const::Int(i128::from(v)), Ty::U8)],
        )));
    }
    p.fns[0].body.push(busy_loop(3000));
    let m = run(&p);
    let expected = "091099100255";
    assert_eq!(
        m.usart_tx_bytes(),
        expected.as_bytes(),
        "u8 边界十进制打印：期望 {expected:?}，实际 {:?}",
        String::from_utf8_lossy(m.usart_tx_bytes())
    );
    assert_eq!(m.usart_tx_ignored_writes(), 0);
    assert!(m.usart_tx_idle(), "忙等之后应当发送空闲");
}

/// `console.write(state.n)`（**运行期 u32 值**，不折叠成常量）：`0xFFFF_FFFF` ⇒ `"4294967295"`。
///
/// **期望**：10 位最大 u32，逐字节等于 `u32::MAX.to_string()`；**sim 实际**一致。
#[test]
fn semantics_uart_decimal_write_u32_runtime_max() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "n", Ty::U32, 0xFFFF_FFFF);
    p.fns[0].body.push(Stmt::Expr(uart_call(
        "write",
        vec![state_field("n", Ty::U32)],
    )));
    p.fns[0].body.push(busy_loop(3000));
    let m = run(&p);
    let expected = format!("{}", u32::MAX);
    assert_eq!(expected, "4294967295");
    assert_eq!(m.usart_tx_bytes(), expected.as_bytes(), "u32 最大值十进制");
}

/// `console.write_line(state.m)`（运行期 u16 = 65535）⇒ `"65535"` + **CRLF**。
///
/// **期望**：`b"65535\r\n"`（`write_line` 追加 `\r\n` 的规则不变）；**sim 实际**一致。
#[test]
fn semantics_uart_decimal_write_line_u16_runtime() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "m", Ty::U16, 65535);
    p.fns[0].body.push(Stmt::Expr(uart_call(
        "write_line",
        vec![state_field("m", Ty::U16)],
    )));
    p.fns[0].body.push(busy_loop(2000));
    let m = run(&p);
    let expected = "65535\r\n";
    assert_eq!(
        m.usart_tx_bytes(),
        expected.as_bytes(),
        "write_line(u16) 应当打成 \"65535\" + CRLF"
    );
}

/// **运行期计算出来的值**（不是常量、也不是 state 直接读）：
/// `state.n = state.a + state.b`（u32：300 + 45）再 `console.write(state.n)` ⇒ `"345"`。
#[test]
fn semantics_uart_decimal_write_runtime_computed_value() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "a", Ty::U32, 300);
    state_int(&mut p, "b", Ty::U32, 45);
    state_int(&mut p, "n", Ty::U32, 0);
    p.fns[0].body.push(assign(
        "n",
        add_expr(
            state_field("a", Ty::U32),
            state_field("b", Ty::U32),
            Ty::U32,
        ),
    ));
    p.fns[0].body.push(Stmt::Expr(uart_call(
        "write",
        vec![state_field("n", Ty::U32)],
    )));
    p.fns[0].body.push(busy_loop(2000));
    let m = run(&p);
    let expected = format!("{}", 300u32 + 45);
    assert_eq!(expected, "345");
    assert_eq!(
        m.usart_tx_bytes(),
        expected.as_bytes(),
        "运行期 u32 加法结果的十进制"
    );
}

// ═══════════════════ ⑫ 除法/取余（软件 8n 轮移位-减长除）═══════════════════
//
// 后端实现见 `Cg::eval_bin` 的 `BinOp::Div|Rem` 分支：**恢复余数法**（AVR 无除法指令）。
// 除零语义：`docs/03:140`/`docs/04:111` = 常量 → 编译错误、运行期 → trap；AVR 无 trap
// 设施 ⇒ 运行期 0 落成 `RJMP .` 自旋停机（trap 近似，绝不静默返回 0）。
// 以下全部用 **state 字段作操作数**（运行期值，不是常量折叠），与 Rust 的 `/` `%` 对拍。

/// 读一个 `u32`（小端）——除法结果的断言用。
fn u32_at(m: &Machine, addr: u16) -> u32 {
    let b = m.data_range(addr, 4).expect("data");
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// 造一个"`q = a / b; r = a % b`"的 u8 程序（操作数都是 state 字段 ⇒ 运行期路径）。
fn divmod_u8_program(a: u8, b: u8) -> Program {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U8, i128::from(a));
    state_int(&mut p, "b", Ty::U8, i128::from(b));
    state_int(&mut p, "q", Ty::U8, 0);
    state_int(&mut p, "r", Ty::U8, 0);
    p.fns[0].body.push(assign(
        "q",
        Expr::Bin(
            BinOp::Div,
            Box::new(state_field("a", Ty::U8)),
            Box::new(state_field("b", Ty::U8)),
            Ty::U8,
        ),
    ));
    p.fns[0].body.push(assign(
        "r",
        Expr::Bin(
            BinOp::Rem,
            Box::new(state_field("a", Ty::U8)),
            Box::new(state_field("b", Ty::U8)),
            Ty::U8,
        ),
    ));
    p
}

/// 造一个"`q = a / b; r = a % b`"的 u16 程序。
fn divmod_u16_program(a: u16, b: u16) -> Program {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U16, i128::from(a));
    state_int(&mut p, "b", Ty::U16, i128::from(b));
    state_int(&mut p, "q", Ty::U16, 0);
    state_int(&mut p, "r", Ty::U16, 0);
    p.fns[0].body.push(assign(
        "q",
        Expr::Bin(
            BinOp::Div,
            Box::new(state_field("a", Ty::U16)),
            Box::new(state_field("b", Ty::U16)),
            Ty::U16,
        ),
    ));
    p.fns[0].body.push(assign(
        "r",
        Expr::Bin(
            BinOp::Rem,
            Box::new(state_field("a", Ty::U16)),
            Box::new(state_field("b", Ty::U16)),
            Ty::U16,
        ),
    ));
    p
}

/// 造一个"`q = a / b; r = a % b`"的 u32 程序。
fn divmod_u32_program(a: u32, b: u32) -> Program {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U32, i128::from(a));
    state_int(&mut p, "b", Ty::U32, i128::from(b));
    state_int(&mut p, "q", Ty::U32, 0);
    state_int(&mut p, "r", Ty::U32, 0);
    p.fns[0].body.push(assign(
        "q",
        Expr::Bin(
            BinOp::Div,
            Box::new(state_field("a", Ty::U32)),
            Box::new(state_field("b", Ty::U32)),
            Ty::U32,
        ),
    ));
    p.fns[0].body.push(assign(
        "r",
        Expr::Bin(
            BinOp::Rem,
            Box::new(state_field("a", Ty::U32)),
            Box::new(state_field("b", Ty::U32)),
            Ty::U32,
        ),
    ));
    p
}

/// **u8 的 `/` 与 `%`**：0/x、x/1、x/x、最大/次大、被除数<除数、跨字节边界；
/// 每个 case 的 `q`/`r` 与 Rust `a / b`、`a % b` **逐字节**对拍。
#[test]
fn semantics_division_u8_matches_rust() {
    for (a, b) in [
        (0u8, 7u8),
        (255, 16),
        (7, 200), // 被除数 < 除数
        (99, 9),
        (1, 255),
        (254, 127),
        (128, 2),
        (200, 1), // x / 1 特化
    ] {
        let p = divmod_u8_program(a, b);
        let m = run(&p);
        // 槽位：a=0x0100、b=0x0101、q=0x0102、r=0x0103
        assert_eq!(
            m.data(0x0102).unwrap(),
            a / b,
            "u8: {a} / {b} 期望 {}（实际 {}）",
            a / b,
            m.data(0x0102).unwrap()
        );
        assert_eq!(
            m.data(0x0103).unwrap(),
            a % b,
            "u8: {a} % {b} 期望 {}（实际 {}）",
            a % b,
            m.data(0x0103).unwrap()
        );
    }
}

/// **u16 的 `/` 与 `%`**：含最大/次大、x/x、被除数<除数、跨字节（0x12FF 等）。
#[test]
fn semantics_division_u16_matches_rust() {
    for (a, b) in [
        (0u16, 7u16),
        (65535, 256),
        (7, 65535),
        (65535, 65535),
        (1000, 1000),
        (0x1234, 1),
        (0x1234, 0x00FF),
        (0x12FF, 0x0100), // 跨字节：0x12FF / 0x0100
        (0x8000, 0x0101),
        (0x00FF, 0x0010),
    ] {
        let p = divmod_u16_program(a, b);
        let m = run(&p);
        // 槽位：a=0x0100-01、b=0x0102-03、q=0x0104-05、r=0x0106-07
        assert_eq!(u16_at(&m, 0x0104), a / b, "u16: {a} / {b}");
        assert_eq!(u16_at(&m, 0x0106), a % b, "u16: {a} % {b}");
    }
}

/// **u32 的 `/` 与 `%`**：10 位最大值、跨字节、被除数<除数、x/x、次大等。
#[test]
fn semantics_division_u32_matches_rust() {
    for (a, b) in [
        (0u32, 3u32),
        (u32::MAX, 3),
        (u32::MAX, 0xFFFF),
        (0x1234_5678, 0x9ABC),
        (0x8000_0000, 2),
        (1, u32::MAX),
        (0xDEAD_BEEF, 0x10001),
        (u32::MAX, u32::MAX),
        (0x0001_0000, 0x0000_0100),
    ] {
        let p = divmod_u32_program(a, b);
        let m = run(&p);
        // 槽位：a=0x0100-03、b=0x0104-07、q=0x0108-0B、r=0x010C-0F
        assert_eq!(u32_at(&m, 0x0108), a / b, "u32: {a} / {b}");
        assert_eq!(u32_at(&m, 0x010C), a % b, "u32: {a} % {b}");
    }
}

/// **运行期除数为 0 ⇒ `RJMP .` 自旋停机（trap 近似），绝不静默返回 0**：
///
/// ```zl
/// state S = { a: u16 = 1000, b: u16 = 0, q: u16 = 0xAA55, r: u16 = 0x5A5A }
/// fn main() { state.q = state.a / state.b; state.r = state.a % state.b }
/// ```
///
/// `b` 是**运行期值**（state 读，不是常量 0 ⇒ 不会触发编译期错误）⇒ 模拟器应当停在
/// 除零自旋点（`Stop::Halted`），`q`/`r` 的哨兵值**保持不变**（没有静默写 0）。
#[test]
fn semantics_division_by_runtime_zero_traps() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U16, 1000);
    state_int(&mut p, "b", Ty::U16, 0);
    state_int(&mut p, "q", Ty::U16, 0xAA55);
    state_int(&mut p, "r", Ty::U16, 0x5A5A);
    p.fns[0].body.push(assign(
        "q",
        Expr::Bin(
            BinOp::Div,
            Box::new(state_field("a", Ty::U16)),
            Box::new(state_field("b", Ty::U16)),
            Ty::U16,
        ),
    ));
    p.fns[0].body.push(assign(
        "r",
        Expr::Bin(
            BinOp::Rem,
            Box::new(state_field("a", Ty::U16)),
            Box::new(state_field("b", Ty::U16)),
            Ty::U16,
        ),
    ));
    let image = lower(&p, &target()).expect("运行期 0 除数应当在运行期检查（不是编译错误）");
    let mut m = Machine::new(&image.code).expect("装载");
    assert!(
        matches!(m.run(200_000).unwrap(), Stop::Halted { .. }),
        "运行期除数为 0 ⇒ 应当停在 `RJMP .` 自旋点"
    );
    assert_eq!(
        u16_at(&m, 0x0104),
        0xAA55,
        "除零停机后 q 的哨兵值不应被改写（不静默返回 0）"
    );
}

// ═══════════════════ ⑬ PWM（Timer1/OC1A-OC1B，寄存器级真跑）═══════════════════
//
// 后端实现见 `Cg::pwm_set` 的推演；数据手册事实与页号见芯片包 `SOURCE` §10：
//   * Fast PWM WGM13:0 = 14（TOP = ICR1，Table 15-5 p.109）；f = F_CPU/(N·(TOP+1))
//     （§15.9.3 p.102）；预分频 CS12:0 见 Table 15-6 p.110；
//   * 非反相：BOTTOM 置位、比较匹配清零（§15.9.3 p.101）⇒ 高电平 = OCR+1 个定时器时钟；
//   * 0%/100% 端点用 GPIO 电平表达（清 COM、写 PORT），不用 OCR（避免 §15.11.1 p.108 的特例歧义）。
//
// **这些是"寄存器级真跑"**：sim 执行生成的机器码后，直接读回 Timer1 的寄存器值；
// `zl-avr-sim` **没有建模** Timer1 计数/OC 输出 ⇒ **没有波形时序真跑**（真板未验证 ✗），
// 这一点在报告/模块头里如实登记。

/// `Pwm(hz = …) on chip.<pin>` 的外设声明。
fn pwm_periph(name: &str, pin: (u8, u8), hz: u32, invert: bool) -> zl_mir::ir::Periph {
    let mut p = periph(name, "Pwm", Some(pin), false);
    p.hz = Some(hz);
    p.invert = invert.then_some(true);
    p
}

/// `lamp.set(<arg>)` 的语句。
fn pwm_set(handle: &str, arg: Expr) -> Stmt {
    Stmt::Expr(Expr::Periph {
        handle: handle.to_string(),
        kind: Some("Pwm".to_string()),
        fake: None,
        method: "set".to_string(),
        args: vec![arg],
        ret: Ty::Void,
    })
}

/// `set(25)`（常量）：F_CPU = 16 MHz、hz = 1 kHz ⇒ N=1、TOP=15999（0x3E7F）、CS=001、
/// high = round(25·16000/100) = 4000 ⇒ **OCR1A = 3999（0x0F9F）**、COM1A = 非反相（0b10）。
/// **期望**：`TCCR1A=0x82`（WGM11|COM1A1）、`TCCR1B=0x19`（WGM13|WGM12|CS=1）、
/// `ICR1=15999`、`OCR1A=3999`、`DDRB` 的 PB1 置 1、`PORTB` 的 PB1 = 0。
#[test]
fn semantics_pwm_const_duty_writes_timer1_registers() {
    let p = program(
        vec![pwm_periph("lamp", (1, 1), 1_000, false)],
        vec![pwm_set("lamp", Expr::Const(Const::Int(25), Ty::U8))],
    );
    let m = run(&p);
    // 寄存器数据地址（芯片包 `[avr.reg]` / 数据手册 Register Summary p.278）
    assert_eq!(
        m.data(0x80).unwrap(),
        0x82,
        "TCCR1A = WGM11(0x02) | COM1A1(0x80)"
    );
    assert_eq!(m.data(0x81).unwrap(), 0x19, "TCCR1B = WGM13|WGM12|CS=001");
    assert_eq!(
        u16_at(&m, 0x86),
        15_999,
        "ICR1（TOP）= 16000−1（§15.9.3 p.102）"
    );
    assert_eq!(u16_at(&m, 0x88), 3_999, "OCR1A = round(25·16000/100) − 1");
    assert_eq!(
        m.data(0x24).unwrap() & 0x02,
        0x02,
        "DDRB.PB1=1（OC1A 输出）"
    );
    assert_eq!(
        m.data(0x25).unwrap() & 0x02,
        0,
        "PORTB.PB1=0（OC 接管前的电平）"
    );
}

/// `set(40)` 的**运行期**路径（state 字段作实参，不是常量）：
/// high = round(40·16000/100) = 6400 ⇒ **OCR1A = 6399（0x18FF）**。
/// 另跑一次"运行期算出来的值"（`a + b`，u8 30+10）⇒ 同一个寄存器值。
#[test]
fn semantics_pwm_runtime_percent_computes_ocr() {
    // ① state.p = 40 直接读
    let mut p = program(vec![pwm_periph("lamp", (1, 1), 1_000, false)], vec![]);
    state_int(&mut p, "p", Ty::U8, 40);
    p.fns[0]
        .body
        .push(pwm_set("lamp", state_field("p", Ty::U8)));
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x88),
        6_399,
        "运行期 40% ⇒ OCR1A = round(40·16000/100) − 1"
    );
    assert_eq!(m.data(0x80).unwrap(), 0x82, "COM1A = 非反相");

    // ② 运行期表达式：a + b（30+10）
    let mut p = program(vec![pwm_periph("lamp", (1, 1), 1_000, false)], vec![]);
    state_int(&mut p, "a", Ty::U8, 30);
    state_int(&mut p, "b", Ty::U8, 10);
    p.fns[0].body.push(pwm_set(
        "lamp",
        add_expr(state_field("a", Ty::U8), state_field("b", Ty::U8), Ty::U8),
    ));
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x88),
        6_399,
        "运行期 (30+10)% ⇒ 与 40% 相同的 OCR1A"
    );
}

/// 运行期端点与越界：
/// * `set(0)` ⇒ 清 COM（TCCR1A=0x02）、PORTB.PB1=0（低）、不写 OCR；
/// * `set(100)` ⇒ PORTB.PB1=1（高）；
/// * `set(101)` ⇒ **自旋停机**（`percent > 100` ⇒ trap 近似，不夹取）。
#[test]
fn semantics_pwm_runtime_endpoints_and_gt100_traps() {
    // 0%
    let mut p = program(vec![pwm_periph("lamp", (1, 1), 1_000, false)], vec![]);
    state_int(&mut p, "p", Ty::U8, 0);
    p.fns[0]
        .body
        .push(pwm_set("lamp", state_field("p", Ty::U8)));
    let m = run(&p);
    assert_eq!(
        m.data(0x80).unwrap(),
        0x02,
        "0% ⇒ 端点模式（COM 清 0，只剩 WGM11）"
    );
    assert_eq!(m.data(0x25).unwrap() & 0x02, 0, "0% ⇒ PORTB.PB1 = 0");
    assert_eq!(u16_at(&m, 0x88), 0, "0% 不写 OCR1A（留 0）");

    // 100%
    let mut p = program(vec![pwm_periph("lamp", (1, 1), 1_000, false)], vec![]);
    state_int(&mut p, "p", Ty::U8, 100);
    p.fns[0]
        .body
        .push(pwm_set("lamp", state_field("p", Ty::U8)));
    let m = run(&p);
    assert_eq!(m.data(0x80).unwrap(), 0x02, "100% ⇒ 端点模式（COM 清 0）");
    assert_eq!(m.data(0x25).unwrap() & 0x02, 0x02, "100% ⇒ PORTB.PB1 = 1");

    // 101 ⇒ trap（自旋停机）
    let mut p = program(vec![pwm_periph("lamp", (1, 1), 1_000, false)], vec![]);
    state_int(&mut p, "p", Ty::U8, 101);
    p.fns[0]
        .body
        .push(pwm_set("lamp", state_field("p", Ty::U8)));
    let image = lower(&p, &target()).expect("运行期 101% 应当在运行期检查");
    let mut m = Machine::new(&image.code).expect("装载");
    assert!(
        matches!(m.run(200_000).unwrap(), Stop::Halted { .. }),
        "percent > 100 ⇒ 应当停在 `RJMP .` 自旋点"
    );
    assert_eq!(
        m.data(0x80).unwrap(),
        0x02,
        "停机前不应当打开 COM（不夹取、不假装 PWM）"
    );
}

/// **反相 + 第二个通道（OC1B=PB2）**：`Pwm(hz=1_000, invert=true) on chip.pb2`、`set(25)`：
/// 反相 COM = `0b11` ⇒ `TCCR1A = 0x02|0xC0 = 0xC2`；OCR1B = TOP − round(25·16000/100)
/// = 15999 − 4000 = **11999（0x2EDF）**；DDRB.PB2=1、PORTB.PB2=0。
#[test]
fn semantics_pwm_invert_second_channel_registers() {
    let p = program(
        vec![pwm_periph("lamp", (1, 2), 1_000, true)],
        vec![pwm_set("lamp", Expr::Const(Const::Int(25), Ty::U8))],
    );
    let m = run(&p);
    assert_eq!(
        m.data(0x80).unwrap(),
        0x32,
        "TCCR1A = WGM11 | COM1B=0b11（反相，COM1B 在 bit5:4）"
    );
    assert_eq!(
        u16_at(&m, 0x8A),
        11_999,
        "OCR1B = TOP − high = 15999 − 4000"
    );
    assert_eq!(
        m.data(0x24).unwrap() & 0x04,
        0x04,
        "DDRB.PB2=1（OC1B 输出）"
    );
    assert_eq!(m.data(0x25).unwrap() & 0x04, 0, "PORTB.PB2=0");
}

// ═══════════════════ ⑭ PWM 补全：Timer2（PB3/PD3）/ Timer0（PD6/PD5，未被 every 占用）═══════════════════
//
// 事实/页号见芯片包 `SOURCE` §10.2b/§10.2c：
//   * Timer2（8 位，§17 p.116 起）：Fast PWM WGM22:0=3（TOP=0xFF，§17.7.3 p.122），
//     f = F_CPU/(N·256)；CS22:0 见 Table 17-9 p.131（001=/1、010=/8、011=/32、100=/64、
//     101=/128、110=/256、111=/1024）；COM2A=PB3 / COM2B=PD3（p.3 引脚表）；
//   * Timer0（8 位，§14 p.74 起）：Fast PWM WGM02:0=3（TOP=0xFF，§14.9.3 p.80），
//     f = F_CPU/(N·256)；CS02:0 见 Table 14-9 p.87（001=/1、010=/8、011=/64、100=/256、
//     101=/1024）；OC0A=PD6 / OC0B=PD5（p.3 引脚表）；
//   * 0%/100% 端点仍用 COM 断开 + GPIO 电平（避免 OCR=0/TOP 的手册特例歧义）；
//   * Timer0 的**资源仲裁**：有 `every` ⇒ E8002（单元测试覆盖）；没有 `every` ⇒ 允许。
// 这些同样是"寄存器级真跑"（sim 没有计时器计数/OC 输出模型 ⇒ 没有波形时序真跑；真板未验证 ✗）。

/// Timer2 / Timer0 的寄存器地址（Register Summary p.277 / p.279）。
const TCCR2A: u16 = 0xB0;
const TCCR2B: u16 = 0xB1;
const OCR2A: u16 = 0xB3;
const OCR2B: u16 = 0xB4;
const TCCR0A: u16 = 0x44;
const TCCR0B: u16 = 0x45;
const OCR0A: u16 = 0x47;

/// `on chip.pb3`（OC2A）+ `Pwm(hz = 62_500)`（Table 17-9 p.131 的 CS=001，恰好 62.5 kHz）
/// 再 `set(25)`：期望 `TCCR2A = 0x83`（WGM21:0=11、COM2A=非反相）、`TCCR2B = 0x01`（CS=001）、
/// `OCR2A = round(25·256/100) − 1 = 63`、`DDRB.PB3=1`、`PORTB.PB3=0`。
#[test]
fn semantics_pwm_timer2_const_duty_writes_registers() {
    let p = program(
        vec![pwm_periph("lamp", (1, 3), 62_500, false)],
        vec![pwm_set("lamp", Expr::Const(Const::Int(25), Ty::U8))],
    );
    let m = run(&p);
    assert_eq!(
        m.data(TCCR2A).unwrap(),
        0x83,
        "TCCR2A = WGM21:0(0x03) | COM2A1(0x80)"
    );
    assert_eq!(
        m.data(TCCR2B).unwrap(),
        0x01,
        "TCCR2B = CS=001（Table 17-9 p.131）"
    );
    assert_eq!(m.data(OCR2A).unwrap(), 63, "OCR2A = round(25·256/100) − 1");
    assert_eq!(
        m.data(0x24).unwrap() & 0x08,
        0x08,
        "DDRB.PB3=1（OC2A 输出）"
    );
    assert_eq!(
        m.data(0x25).unwrap() & 0x08,
        0,
        "PORTB.PB3=0（OC 接管前的电平）"
    );
}

/// Timer2 的**运行期** `set(state.p=50)` ⇒ `OCR2A = round(50·256/100) − 1 = 127`。
#[test]
fn semantics_pwm_timer2_runtime_percent_writes_ocr() {
    let mut p = program(vec![pwm_periph("lamp", (1, 3), 62_500, false)], vec![]);
    state_int(&mut p, "p", Ty::U8, 50);
    p.fns[0]
        .body
        .push(pwm_set("lamp", state_field("p", Ty::U8)));
    let m = run(&p);
    assert_eq!(m.data(OCR2A).unwrap(), 127, "运行期 50% ⇒ OCR2A = 128 − 1");
    assert_eq!(m.data(TCCR2A).unwrap(), 0x83, "COM2A = 非反相");
}

/// Timer2 运行期端点与越界：`set(0)` ⇒ COM 断开（TCCR2A=0x03）+ PORTB.PB3=0；
/// `set(100)` ⇒ PORTB.PB3=1；`set(101)` ⇒ 自旋停机（trap 近似，不夹取）。
#[test]
fn semantics_pwm_timer2_runtime_endpoints_and_gt100_traps() {
    // 0%
    let mut p = program(vec![pwm_periph("lamp", (1, 3), 62_500, false)], vec![]);
    state_int(&mut p, "p", Ty::U8, 0);
    p.fns[0]
        .body
        .push(pwm_set("lamp", state_field("p", Ty::U8)));
    let m = run(&p);
    assert_eq!(m.data(TCCR2A).unwrap(), 0x03, "0% ⇒ 端点模式（COM 清 0）");
    assert_eq!(m.data(0x25).unwrap() & 0x08, 0, "0% ⇒ PORTB.PB3 = 0");
    assert_eq!(m.data(OCR2A).unwrap(), 0, "0% 不写 OCR2A");

    // 100%
    let mut p = program(vec![pwm_periph("lamp", (1, 3), 62_500, false)], vec![]);
    state_int(&mut p, "p", Ty::U8, 100);
    p.fns[0]
        .body
        .push(pwm_set("lamp", state_field("p", Ty::U8)));
    let m = run(&p);
    assert_eq!(m.data(TCCR2A).unwrap(), 0x03, "100% ⇒ 端点模式（COM 清 0）");
    assert_eq!(m.data(0x25).unwrap() & 0x08, 0x08, "100% ⇒ PORTB.PB3 = 1");

    // 101 ⇒ trap
    let mut p = program(vec![pwm_periph("lamp", (1, 3), 62_500, false)], vec![]);
    state_int(&mut p, "p", Ty::U8, 101);
    p.fns[0]
        .body
        .push(pwm_set("lamp", state_field("p", Ty::U8)));
    let image = lower(&p, &target()).expect("运行期 101% 应当在运行期检查");
    let mut m = Machine::new(&image.code).expect("装载");
    assert!(
        matches!(m.run(200_000).unwrap(), Stop::Halted { .. }),
        "percent > 100 ⇒ 应当停在 `RJMP .` 自旋点"
    );
    assert_eq!(
        m.data(TCCR2A).unwrap(),
        0x03,
        "停机前不应当打开 COM（不夹取）"
    );
}

/// Timer2 通道 B + 反相（`on chip.pd3`，OC2B）：`TCCR2A = 0x03 | COM2B=0b11<<4 = 0x33`、
/// `OCR2B = TOP − high = 255 − 64 = 191`、`DDRD.PD3=1`、`PORTD.PD3=0`。
#[test]
fn semantics_pwm_timer2_channel_b_invert_registers() {
    let p = program(
        vec![pwm_periph("lamp", (3, 3), 62_500, true)],
        vec![pwm_set("lamp", Expr::Const(Const::Int(25), Ty::U8))],
    );
    let m = run(&p);
    assert_eq!(
        m.data(TCCR2A).unwrap(),
        0x33,
        "TCCR2A = WGM21:0 | COM2B=0b11（bit5:4）"
    );
    assert_eq!(m.data(OCR2B).unwrap(), 191, "OCR2B = TOP − high = 255 − 64");
    assert_eq!(
        m.data(0x2A).unwrap() & 0x08,
        0x08,
        "DDRD.PD3=1（OC2B 输出）"
    );
    assert_eq!(m.data(0x2B).unwrap() & 0x08, 0, "PORTD.PD3=0");
}

/// Timer0 PWM 在**没有 `every`** 时允许（真实资源仲裁）：`on chip.pd6`（OC0A）+ `hz=62_500`
/// 再 `set(25)` ⇒ `TCCR0A = 0x83`、`TCCR0B = 0x01`（CS=001）、`OCR0A = 63`、
/// `DDRD.PD6=1`、`PORTD.PD6=0`。
#[test]
fn semantics_pwm_timer0_allowed_without_every() {
    let p = program(
        vec![pwm_periph("lamp", (3, 6), 62_500, false)],
        vec![pwm_set("lamp", Expr::Const(Const::Int(25), Ty::U8))],
    );
    let m = run(&p);
    assert_eq!(
        m.data(TCCR0A).unwrap(),
        0x83,
        "TCCR0A = WGM01:0(0x03) | COM0A1(0x80)"
    );
    assert_eq!(
        m.data(TCCR0B).unwrap(),
        0x01,
        "TCCR0B = CS=001（Table 14-9 p.87）"
    );
    assert_eq!(m.data(OCR0A).unwrap(), 63, "OCR0A = round(25·256/100) − 1");
    assert_eq!(
        m.data(0x2A).unwrap() & 0x40,
        0x40,
        "DDRD.PD6=1（OC0A 输出）"
    );
    assert_eq!(m.data(0x2B).unwrap() & 0x40, 0, "PORTD.PD6=0");
}

// ═══════════════════ ⑮ 时序真跑：PWM 波形 + USART 帧（2026-11-03 task-62）═══════════════════
//
// 这是**唯一能给出时序证据**的一层：`zl-avr-sim` 按手册建了 Timer0/1/2 的计数/输出比较/
// 引脚电平时间线（模块头"Timer0/1/2 时序 + 波形模型"），以及 USART 的逐位 TX/RX。
// 事实/页号：Timer1 Fast PWM WGM13:0=14（Table 15-5 p.109）、f=F_CPU/(N·(TOP+1))
// （§15.9.3 p.102）、非反相 BOTTOM 置位/比较匹配清零（§15.9.3 p.101）；Timer0/2 8 位
// Fast PWM WGM=3（TOP=0xFF，Table 14-8 p.86 / §17.7.3 p.122）；USART 一帧 10 位
// （起始低+8 数据 LSB 先+停止高，§19.4 p.147-148）、位宽 = divisor·(UBRR+1)
// （Table 19-1 p.146）。**不是真板等价**：sim 不建模电气/晶振误差（见报告"未建模"）。
// 真板一律未验证 ✗。

/// 一段"原地跑"的死循环：`loop { state.tick = state.tick + 1 }`（让仿真时间继续走）。
fn spin_loop_stmt() -> Stmt {
    Stmt::Loop {
        body: vec![assign(
            "tick",
            add_expr(state_field("tick", Ty::U16), lit(1, Ty::U16), Ty::U16),
        )],
    }
}

/// 从引脚事件里量高电平持续时间（上升沿→下一个下降沿，单位 CPU 周期）。
fn high_pulses(events: &[(u64, u8, u8, bool)]) -> Vec<u64> {
    let mut out = Vec::new();
    let mut rise: Option<u64> = None;
    let mut prev = events.first().map(|e| e.3).unwrap_or(false);
    for &(cycle, _, _, level) in events.iter().skip(1) {
        if level && !prev {
            rise = Some(cycle);
        } else if !level && prev {
            if let Some(r) = rise.take() {
                out.push(cycle - r);
            }
        }
        prev = level;
    }
    out
}

/// 从引脚事件里量周期（相邻两个上升沿，单位 CPU 周期）。
fn periods(events: &[(u64, u8, u8, bool)]) -> Vec<u64> {
    let mut rises = Vec::new();
    let mut prev = events.first().map(|e| e.3).unwrap_or(false);
    if prev {
        rises.push(events[0].0);
    }
    for &(cycle, _, _, level) in events.iter().skip(1) {
        if level && !prev {
            rises.push(cycle);
        }
        prev = level;
    }
    rises.windows(2).map(|w| w[1] - w[0]).collect()
}

/// 在事件时间线里取 `cycle` 时刻的电平（事件开始前按 `default`）。
fn level_at(events: &[(u64, u8, u8, bool)], cycle: u64, default: bool) -> bool {
    let mut level = default;
    for &(c, _, _, l) in events {
        if c <= cycle {
            level = l;
        } else {
            break;
        }
    }
    level
}

/// 造一个 `Pwm` 句柄 + `set(percent)` + 死循环的程序；返回 `(程序, tick 地址)`。
fn pwm_wave_program(name: &str, pin: (u8, u8), hz: u32, percent_arg: Expr) -> (Program, u16) {
    let mut p = program(vec![pwm_periph(name, pin, hz, false)], vec![]);
    state_int(&mut p, "tick", Ty::U16, 0);
    p.fns[0].body.push(pwm_set(name, percent_arg));
    p.fns[0].body.push(spin_loop_stmt());
    (p, 0x0100)
}

/// 跑一段"预热"（执行 init + `set()`），再开追踪、跑一个时间窗，返回事件时间线。
fn waveform_events(
    p: &Program,
    pin: (u8, u8),
    warmup_cycles: u64,
    window_cycles: u64,
) -> (Machine, Vec<(u64, u8, u8, bool)>) {
    let image = lower(p, &target()).expect("PWM 程序应当能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(warmup_cycles).expect("预热执行");
    m.trace_pins(&[pin]);
    m.run_for_cycles(window_cycles).expect("时间窗执行");
    let events = m.pin_events().to_vec();
    (m, events)
}

/// **L1 真跑：Timer1 PWM 25% 波形**。程序：`periph lamp: Pwm(hz = 1_000) on chip.pb1` +
/// `lamp.set(25u8)` + 死循环。一周期 = `TOP+1 = 16000` 个 CPU 周期（CS=001，Table 15-6 p.110）；
/// **期望**：PB1 高电平 ≈ 25%×16000 = 4000 周期（本模型/后端按 OCR+1 口径是 3999，
/// **允许 ±1 tick**）；周期 = 16000（±1）。
#[test]
fn semantics_pwm_timer1_waveform_is_25_percent() {
    let (p, _) = pwm_wave_program("lamp", (1, 1), 1_000, Expr::Const(Const::Int(25), Ty::U8));
    let (_m, events) = waveform_events(&p, (1, 1), 5_000, 40_000);
    let highs = high_pulses(&events);
    let per = periods(&events);
    assert!(!highs.is_empty(), "应当量到 PB1 的高电平：{events:?}");
    for h in &highs {
        assert!(
            h.abs_diff(4_000) <= 2,
            "Timer1 25% 高电平应当 ≈4000 个 CPU 周期（±1 tick；实际 {h}，事件 {events:?}）"
        );
    }
    for p in &per {
        assert!(
            p.abs_diff(16_000) <= 2,
            "Timer1 PWM 周期应当 =16000（实际 {p}）"
        );
    }
    assert!(_m.usart_tx_bytes().is_empty(), "PWM 程序不应有 UART 输出");
}

/// **L2 真跑：Timer2 PWM 25% 波形**。`Pwm(hz = 62_500) on chip.pb3` + `set(25u8)`：
/// 8 位 Fast PWM（TOP=0xFF）⇒ 周期 256 个 CPU 周期；25% ⇒ 高 ≈64（OCR=63，8 位量化 +1 tick）。
#[test]
fn semantics_pwm_timer2_waveform_is_25_percent() {
    let (p, _) = pwm_wave_program("lamp", (1, 3), 62_500, Expr::Const(Const::Int(25), Ty::U8));
    let (_m, events) = waveform_events(&p, (1, 3), 2_000, 3_000);
    let highs = high_pulses(&events);
    let per = periods(&events);
    assert!(!highs.is_empty(), "应当量到 PB3 的高电平：{events:?}");
    for h in &highs {
        assert!(
            h.abs_diff(64) <= 2,
            "Timer2 25% 高电平应当 ≈64（实际 {h}；8 位量化 + ±1 tick）"
        );
    }
    for p in &per {
        assert!(p.abs_diff(256) <= 2, "Timer2 PWM 周期应当 =256（实际 {p}）");
    }
}

/// **L2 真跑：Timer0 PWM 25% 波形**（程序无 `every`，Timer0 未被占用）：
/// `Pwm(hz = 62_500) on chip.pd6` + `set(25u8)` ⇒ 周期 256、高 ≈64。
#[test]
fn semantics_pwm_timer0_waveform_is_25_percent() {
    let (p, _) = pwm_wave_program("lamp", (3, 6), 62_500, Expr::Const(Const::Int(25), Ty::U8));
    let (_m, events) = waveform_events(&p, (3, 6), 2_000, 3_000);
    let highs = high_pulses(&events);
    let per = periods(&events);
    assert!(!highs.is_empty(), "应当量到 PD6 的高电平：{events:?}");
    for h in &highs {
        assert!(h.abs_diff(64) <= 2, "Timer0 25% 高电平应当 ≈64（实际 {h}）");
    }
    for p in &per {
        assert!(p.abs_diff(256) <= 2, "Timer0 PWM 周期应当 =256（实际 {p}）");
    }
}

/// **端点真跑：`set(0)` / `set(100)` 是恒定电平**（后端用 COM 断开 + GPIO 电平表达，
/// 避开 OCR=0/TOP 的手册特例歧义）：整个时间窗内 PB1 不应有跳变。
#[test]
fn semantics_pwm_endpoints_are_constant_levels() {
    for (percent, want_high) in [(0i128, false), (100, true)] {
        let (p, _) = pwm_wave_program(
            "lamp",
            (1, 1),
            1_000,
            Expr::Const(Const::Int(percent), Ty::U8),
        );
        let (m, events) = waveform_events(&p, (1, 1), 5_000, 40_000);
        assert_eq!(
            events.len(),
            1,
            "set({percent}) 端点应当恒定（只有基线事件）：{events:?}"
        );
        assert_eq!(
            events[0].3, want_high,
            "set({percent}) 端点电平应当 = {want_high}"
        );
        assert_eq!(m.pin_level(1, 1), Some(want_high));
    }
}

/// 造一个"写 UART + 死循环"的程序（直接写路径，无 RX 环）。
fn uart_write_program(baud: u32, text: &[u8], line: bool) -> Program {
    let mut p = program(vec![uart_periph(baud)], vec![]);
    state_int(&mut p, "tick", Ty::U16, 0);
    let idx = p.intern_str(text.to_vec());
    p.fns[0].body.push(Stmt::Expr(uart_call(
        if line { "write_line" } else { "write" },
        vec![Expr::StrLit(idx)],
    )));
    p.fns[0].body.push(spin_loop_stmt());
    p
}

/// 从 TXD 事件时间线解码一帧（在 `start` 处的下降沿开始采 8 个数据位 + 停止位）。
fn decode_frame(events: &[(u64, u8, u8, bool)], start: u64, bit: u64) -> (u8, bool) {
    assert!(!level_at(events, start + bit / 2, true), "起始位应当为低");
    let mut data = 0u8;
    for i in 0..8u64 {
        if level_at(events, start + (i + 1) * bit + bit / 2, false) {
            data |= 1 << i;
        }
    }
    let stop = level_at(events, start + 9 * bit + bit / 2, false);
    (data, stop)
}

/// **L3 真跑：USART `console.write("AB")` 的帧时间线**。
/// 程序：`Uart(baud = 115_200)` + `console.write("AB")` + 死循环。sim 逐位发送 TXD：
/// **期望**：两个字节 = 两帧，每帧 **10 位 × `divisor·(UBRR0+1)` 个 CPU 周期**
/// （位宽由寄存器现值算：`UBRR0` 与 `U2X0`，Table 19-1 p.146），数据位 LSB 先解码得到
/// `'A'=0x41`、`'B'=0x42`，停止位高；帧间隔 = 10 个位周期（帧间无空拍，§19.6.1 p.150）。
#[test]
fn semantics_uart_write_frames_have_ten_bits_each() {
    let p = uart_write_program(115_200, b"AB", false);
    let image = lower(&p, &target()).expect("UART 写程序应当能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.trace_pins(&[(3, 1)]); // PD1 = TXD
    m.run_for_cycles(10_000).expect("跑两帧时间");
    let events = m.pin_events().to_vec();
    // 位宽：从寄存器现值算（model 与后端写进寄存器的配置一致）
    let ubrr = u64::from(m.data(0xC4).unwrap()) | (u64::from(m.data(0xC5).unwrap() & 0x0F) << 8);
    let u2x = m.data(0xC0).unwrap() & 0x02 != 0;
    let bit = if u2x { 8 } else { 16 } * (ubrr + 1);
    // 找第一帧起始位（第一个高→低沿）
    let mut first = None;
    let mut prev = true;
    for &(c, _, _, level) in events.iter() {
        if !level && prev {
            first = Some(c);
            break;
        }
        prev = level;
    }
    let first = first.expect("应当看到起始位下降沿");
    // 连续两帧：第二帧起始 = 第一帧 + 10·bit（§19.6.1 p.150 帧间无空拍）
    let (a, a_stop) = decode_frame(&events, first, bit);
    let (b, b_stop) = decode_frame(&events, first + 10 * bit, bit);
    assert_eq!(a, b'A', "第一帧数据位按 LSB 先解码应当是 'A'");
    assert_eq!(b, b'B', "第二帧数据位按 LSB 先解码应当是 'B'");
    assert!(a_stop, "第一帧停止位应当为高");
    assert!(b_stop, "第二帧停止位应当为高");
    assert_eq!(m.usart_tx_bytes(), b"AB", "TX 捕获的字节流");
    // 位宽：TXD 的边沿都应当落在位边界上（起点 + n·bit）
    for &(c, _, _, _) in &events {
        if c >= first {
            let d = c - first;
            assert_eq!(
                d % bit,
                0,
                "边沿 {c} 不在位边界上（first={first}, bit={bit}）"
            );
        }
    }
}

/// **L3 真跑：`write_line` 的 CRLF**：`console.write_line("A")` ⇒ **3 帧**（`'A'`、`'\r'`、
/// `'\n'`），每帧 10 位；解码三帧数据 = `A` + `0x0D` + `0x0A`（`spec/stdlib.md` G1：
/// 语言层行结束符 `\r\n`）。
#[test]
fn semantics_uart_write_line_sends_crlf_frames() {
    let p = uart_write_program(115_200, b"A", true);
    let image = lower(&p, &target()).expect("write_line 程序应当能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.trace_pins(&[(3, 1)]);
    m.run_for_cycles(15_000).expect("跑三帧时间");
    let events = m.pin_events().to_vec();
    let ubrr = u64::from(m.data(0xC4).unwrap()) | (u64::from(m.data(0xC5).unwrap() & 0x0F) << 8);
    let u2x = m.data(0xC0).unwrap() & 0x02 != 0;
    let bit = if u2x { 8 } else { 16 } * (ubrr + 1);
    let mut first = None;
    let mut prev = true;
    for &(c, _, _, level) in events.iter() {
        if !level && prev {
            first = Some(c);
            break;
        }
        prev = level;
    }
    let first = first.expect("应当看到起始位下降沿");
    let frames: Vec<u8> = (0..3)
        .map(|i| decode_frame(&events, first + i * 10 * bit, bit).0)
        .collect();
    assert_eq!(
        frames,
        vec![b'A', b'\r', b'\n'],
        "write_line(\"A\") 应当发 'A' + CRLF 三帧（实际 {frames:?}）"
    );
    assert_eq!(m.usart_tx_bytes(), b"A\r\n");
}

/// **L3 真跑：接收的到达时刻**——字节到达前 `read()` 走 `Empty`、到达后拿到字节。
/// 程序：`Uart(baud = 115_200)` + `loop { match read() { b => {state.b=b; state.done=1; break},
/// Empty => {state.empty += 1} } }` + 死循环；注入 `b"X"`。
/// **期望**：注入后第 100 个 CPU 周期（< 一帧 = 10 位 × 136 周期）时 `state.b` 仍为 0、
/// sim 的接收 FIFO 为空（Empty）；跑过一个帧时间后 `state.b = 0x58`（'X'）、`done = 1`。
#[test]
fn semantics_uart_read_is_empty_before_arrival_and_byte_after() {
    let mut p = program(vec![uart_periph(115_200)], vec![]);
    state_int(&mut p, "b", Ty::U8, 0);
    state_int(&mut p, "done", Ty::U8, 0);
    state_int(&mut p, "empty", Ty::U8, 0);
    state_int(&mut p, "tick", Ty::U16, 0);
    p.fns[0].body.push(Stmt::Loop {
        body: vec![uart_read_match(
            vec![
                assign("b", binding()),
                assign("done", lit(1, Ty::U8)),
                Stmt::Break,
            ],
            vec![assign(
                "empty",
                add_expr(state_field("empty", Ty::U8), lit(1, Ty::U8), Ty::U8),
            )],
        )],
    });
    p.fns[0].body.push(spin_loop_stmt());
    let image = lower(&p, &target()).expect("UART 读程序应当能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.inject_usart_rx(b"X");
    // 槽位：b=0x0100、done=0x0101、empty=0x0102、tick=0x0103
    m.run_for_cycles(100).expect("跑 100 周期（< 一帧时间）");
    assert_eq!(m.data(0x0100).unwrap(), 0, "字节到达前 state.b 应当还是 0");
    assert_eq!(
        m.usart_rx_pending(),
        0,
        "字节到达前接收 FIFO 应当为空（Empty）"
    );
    m.run_for_cycles(3_000).expect("跑过一个多帧时间");
    assert_eq!(
        m.data(0x0100).unwrap(),
        0x58,
        "到达后 read() 应当拿到 'X'（0x58）"
    );
    assert_eq!(m.data(0x0101).unwrap(), 1, "拿到字节后 done = 1");
}

// ═══════════════════ ⑳ `as` 宽→窄的运行期检查（task-65） ═══════════════════

/// **越界窄化 ⇒ 自旋停机**（`spec/type-system.md §3`：宽→窄要运行期检查、越界 trap）。
///
/// AVR 没有 trap/异常设施，本后端的出口与运行期除零**同一套**：`RJMP .` 原地自旋
/// （`Stop::Halted`，可观测停机，trap 的近似，报告里如实登记；真板未验证 ✗）。
///
/// 程序：`state.n: u16 = 300; state.b: u8 = 0; b = n as u8` —— 300 装不进 u8 ⇒ 停机，
/// 且**赋值没有发生**（`b` 保持初值 0，不是静默截断成 44）。
#[test]
fn semantics_narrowing_cast_out_of_range_halts() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "n", Ty::U16, 300);
    state_int(&mut p, "b", Ty::U8, 0);
    // 槽位：n=0x0100（2 B）、b=0x0102（1 B）
    p.fns[0].body.push(assign(
        "b",
        Expr::CastChecked(Box::new(state_field("n", Ty::U16)), Ty::U8),
    ));
    let m = run(&p);
    assert!(m.is_halted(), "越界窄化应当停机（RJMP . 自旋）");
    assert_eq!(
        m.data(0x0102).expect("读 b"),
        0,
        "停机发生在赋值之前 ⇒ b 保持初值（不是静默截断成 44）"
    );
}

/// **合法窄化 ⇒ 通过并给出截断结果**（`200u16 as u8 = 200`）：不停机、值正确。
///
/// 这也是"检查没有把合法路径弄坏"的证据：检查通过后结果与普通 `as` 完全一致。
#[test]
fn semantics_narrowing_cast_in_range_passes() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "n", Ty::U16, 200);
    state_int(&mut p, "b", Ty::U8, 0);
    p.fns[0].body.push(assign(
        "b",
        Expr::CastChecked(Box::new(state_field("n", Ty::U16)), Ty::U8),
    ));
    let m = run(&p);
    assert!(m.is_halted(), "程序应当正常跑到停机点");
    assert_eq!(m.data(0x0102).expect("读 b"), 200, "200 装得进 u8 ⇒ 值不变");
}

// ═══════════════════ ⑬ 值形参 / 返回值（task-121，真跑语义）═══════════════════

/// 读形参（MIR 里形参与局部变量同形：`Expr::Local`；不与文件既有 `local` 帮手重名）。
fn param_read(name: &str, ty: Ty) -> Expr {
    Expr::Local(name.to_string(), ty)
}

/// `Expr::Call` 简写。
fn call(name: &str, args: Vec<Expr>, ty: Ty) -> Expr {
    Expr::Call(name.to_string(), args, ty)
}

/// 追加一个用户函数。
fn user_fn(p: &mut Program, name: &str, params: Vec<(&str, Ty)>, ret: Ty, body: Vec<Stmt>) {
    p.fns.push(zl_mir::ir::Fn {
        name: name.to_string(),
        prefix: String::new(),
        params: params
            .into_iter()
            .map(|(n, t)| (n.to_string(), t))
            .collect(),
        ret,
        body,
    });
}

/// **L1**：`fn setn(v: u8) { state.x = v }` + `setn(7); setn(9)` ⇒ 最后 `state.x = 9`。
/// 调用约定：u8 形参在 r24（AVR273 §2.1 槽 0 的低字节）。
/// **反空转**：如果实参没装进 r24（或序言没把 r24 存进形参槽），`state.x` 不会是 9。
#[test]
fn semantics_u8_param_void_fn_changes_state() {
    let mut p = program(
        vec![],
        vec![
            Stmt::Expr(call("setn", vec![int(7, Ty::U8)], Ty::Void)),
            Stmt::Expr(call("setn", vec![int(9, Ty::U8)], Ty::Void)),
        ],
    );
    state_int(&mut p, "x", Ty::U8, 0);
    user_fn(
        &mut p,
        "setn",
        vec![("v", Ty::U8)],
        Ty::Void,
        vec![assign("x", param_read("v", Ty::U8))],
    );
    let m = run(&p);
    assert_eq!(m.data(0x0100).unwrap(), 9, "两次 setn 后 state.x 应为 9");
}

/// **L2 + L3**：`fn add1(a: u16) -> u16 { return a + 1 }` + `state.y = add1(300)` ⇒ 301。
/// 调用约定：u16 形参在 r25:r24（槽 0），返回 u16 在 r24:r25。
#[test]
fn semantics_u16_param_u16_return_adds_one() {
    let mut p = program(
        vec![],
        vec![assign("y", call("add1", vec![int(300, Ty::U16)], Ty::U16))],
    );
    state_int(&mut p, "y", Ty::U16, 0);
    user_fn(
        &mut p,
        "add1",
        vec![("a", Ty::U16)],
        Ty::U16,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("a", Ty::U16)),
            Box::new(int(1, Ty::U16)),
            Ty::U16,
        )))],
    );
    let m = run(&p);
    assert_eq!(u16_at(&m, 0x0100), 301, "add1(300) 应返回 301");
}

/// **L3 + 同一函数两个不同实参**：`fn inc(x: u8) -> u8 { return x + 1 }` +
/// `state.a = inc(5); state.b = inc(200)` ⇒ 6 与 201（证明按实参调用、没有常量折叠）。
/// **反空转**：如果形参寄存器/返回寄存器接错，两个值里至少一个不对。
#[test]
fn semantics_u8_return_two_different_args() {
    let mut p = program(
        vec![],
        vec![
            assign("a", call("inc", vec![int(5, Ty::U8)], Ty::U8)),
            assign("b", call("inc", vec![int(200, Ty::U8)], Ty::U8)),
        ],
    );
    state_int(&mut p, "a", Ty::U8, 0);
    state_int(&mut p, "b", Ty::U8, 0);
    user_fn(
        &mut p,
        "inc",
        vec![("x", Ty::U8)],
        Ty::U8,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("x", Ty::U8)),
            Box::new(int(1, Ty::U8)),
            Ty::U8,
        )))],
    );
    let m = run(&p);
    assert_eq!(m.data(0x0100).unwrap(), 6, "inc(5) 应返回 6");
    assert_eq!(m.data(0x0101).unwrap(), 201, "inc(200) 应返回 201");
}

/// **L2 多槽**：`fn sum3(a: u8, b: u8, c: u8) -> u8 { return a + b + c }` +
/// `state.r = sum3(1, 2, 3)` ⇒ 6（槽 0/1/2 = r24/r22/r20，AVR273 §2.1）。
#[test]
fn semantics_three_u8_params_in_slots() {
    let mut p = program(
        vec![],
        vec![assign(
            "r",
            call(
                "sum3",
                vec![int(1, Ty::U8), int(2, Ty::U8), int(3, Ty::U8)],
                Ty::U8,
            ),
        )],
    );
    state_int(&mut p, "r", Ty::U8, 0);
    user_fn(
        &mut p,
        "sum3",
        vec![("a", Ty::U8), ("b", Ty::U8), ("c", Ty::U8)],
        Ty::U8,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(Expr::Bin(
                BinOp::Add,
                Box::new(param_read("a", Ty::U8)),
                Box::new(param_read("b", Ty::U8)),
                Ty::U8,
            )),
            Box::new(param_read("c", Ty::U8)),
            Ty::U8,
        )))],
    );
    let m = run(&p);
    assert_eq!(m.data(0x0100).unwrap(), 6, "sum3(1,2,3) 应返回 6");
}

// ═══════════════ ⑭ 栈传参（>4 参数）＋ 嵌套函数调用实参（task-126，真跑）═══════════════
//
// ABI 原文（Microchip **AVR273 §2.1 "GCC Calling Convention"**，task-126 重新核对）：
// "Arguments in a fixed argument list are assigned, from left to right, to registers r25
//  through r18. All arguments use an even number of registers. This results in char arguments
//  consuming two registers. Additional arguments beyond that, which will fit in the registers,
//  are passed on the stack."
// "Arguments in a variable argument list are pushed on the stack in right to left order.
//  Char arguments consume two bytes."
// ⇒ 前 4 个参数进寄存器槽（u8 也占两个寄存器，只用低字节）；第 5 个起走栈，每参数 **2 字节**
//   槽；栈参数**从右往左**压栈（与 §2.1 对变参的 right-to-left 同序）。AVR273 §2.1 **未规定**
//   清理方 ⇒ 本后端内部约定：被调用者序言 `POP` 出返回地址 → `POP` 出各栈参数存 SRAM
//   形参槽 → 把返回地址 `PUSH` 回去（复用栈参数槽）；`CALL` 返回后 SP 自然回到压参前，
//   **调用者无需清理**。指令页号：PUSH DS40002198 p.107、POP p.105、CALL p.53、RET p.109；
//   SPL/SPH 数据地址 0x5D/0x5E（数据手册 Register Summary p.279）。**真板未验证 ✗**。

/// **L1：6 个 u16 参数（第 5/6 个走栈）**：`fn sum6(a..f: u16) -> u16 { a+b+…+f }` +
/// `state.r = sum6(1000,2000,3000,4000,5000,6000)` ⇒ 21000。
/// **反空转**：栈参数压栈顺序/字节序/被调方 POP 顺序任一接错，结果都不是 21000。
#[test]
fn semantics_six_u16_params_use_stack_for_extra_args() {
    let mut p = program(
        vec![],
        vec![assign(
            "r",
            call(
                "sum6",
                vec![
                    int(1000, Ty::U16),
                    int(2000, Ty::U16),
                    int(3000, Ty::U16),
                    int(4000, Ty::U16),
                    int(5000, Ty::U16),
                    int(6000, Ty::U16),
                ],
                Ty::U16,
            ),
        )],
    );
    state_int(&mut p, "r", Ty::U16, 0);
    let add = |a: Expr, b: Expr| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b), Ty::U16);
    let sum = ["a", "b", "c", "d", "e", "f"]
        .iter()
        .map(|n| param_read(n, Ty::U16))
        .reduce(add)
        .expect("至少一个参数");
    user_fn(
        &mut p,
        "sum6",
        vec![
            ("a", Ty::U16),
            ("b", Ty::U16),
            ("c", Ty::U16),
            ("d", Ty::U16),
            ("e", Ty::U16),
            ("f", Ty::U16),
        ],
        Ty::U16,
        vec![Stmt::Return(Some(sum))],
    );
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0100),
        21000,
        "sum6(1000..6000) 应返回 21000（第 5/6 个参数走栈）"
    );
}

/// **L1（u8 栈参数）**：`fn sum5u8(a,b,c,d,e: u8) -> u8 { a+b+c+d+e }` +
/// `state.r = sum5u8(1,2,3,4,5)` ⇒ 15。u8 栈参数也占 2 字节槽（AVR273 §2.1："char arguments
/// consume two registers" ⇒ 栈上同样 2 B）。
#[test]
fn semantics_five_u8_params_use_stack_for_extra_arg() {
    let mut p = program(
        vec![],
        vec![assign(
            "r",
            call(
                "sum5u8",
                vec![
                    int(1, Ty::U8),
                    int(2, Ty::U8),
                    int(3, Ty::U8),
                    int(4, Ty::U8),
                    int(5, Ty::U8),
                ],
                Ty::U8,
            ),
        )],
    );
    state_int(&mut p, "r", Ty::U8, 0);
    let sum = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|n| param_read(n, Ty::U8))
        .reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b), Ty::U8))
        .expect("参数");
    user_fn(
        &mut p,
        "sum5u8",
        vec![
            ("a", Ty::U8),
            ("b", Ty::U8),
            ("c", Ty::U8),
            ("d", Ty::U8),
            ("e", Ty::U8),
        ],
        Ty::U8,
        vec![Stmt::Return(Some(sum))],
    );
    let m = run(&p);
    assert_eq!(
        m.data(0x0100).unwrap(),
        15,
        "sum5u8(1,2,3,4,5) = 15（第 5 个参数走栈）"
    );
}

/// **L2：嵌套函数调用作为实参**：`add2(add1(5), 2)`、`add1(add1(9))`。
/// 内层调用结果先落 SRAM 临时槽，再装外层参数寄存器（外层的实参求值不会踩掉已求值结果）。
#[test]
fn semantics_nested_call_arguments_are_evaluated_into_temps() {
    let mut p = program(
        vec![],
        vec![
            assign(
                "s",
                call(
                    "add2",
                    vec![call("add1", vec![int(5, Ty::U8)], Ty::U8), int(2, Ty::U8)],
                    Ty::U8,
                ),
            ),
            assign(
                "t",
                call(
                    "add1",
                    vec![call("add1", vec![int(9, Ty::U8)], Ty::U8)],
                    Ty::U8,
                ),
            ),
        ],
    );
    state_int(&mut p, "s", Ty::U8, 0);
    state_int(&mut p, "t", Ty::U8, 0);
    user_fn(
        &mut p,
        "add1",
        vec![("x", Ty::U8)],
        Ty::U8,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("x", Ty::U8)),
            Box::new(int(1, Ty::U8)),
            Ty::U8,
        )))],
    );
    user_fn(
        &mut p,
        "add2",
        vec![("a", Ty::U8), ("b", Ty::U8)],
        Ty::U8,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("a", Ty::U8)),
            Box::new(param_read("b", Ty::U8)),
            Ty::U8,
        )))],
    );
    let m = run(&p);
    assert_eq!(m.data(0x0100).unwrap(), 8, "add2(add1(5), 2) = 8");
    assert_eq!(m.data(0x0101).unwrap(), 11, "add1(add1(9)) = 11");
}

/// **L1+L2 组合**：第 5 个参数（栈参数）本身是嵌套调用：`sum5u8(1,2,3,4, add1(5))` ⇒ 15。
/// 验证"内层调用（自己的 CALL/RET + 自己的栈参数）完成后，外层再压自己的栈参数"。
#[test]
fn semantics_nested_call_as_stack_argument() {
    let mut p = program(
        vec![],
        vec![assign(
            "r",
            call(
                "sum5u8",
                vec![
                    int(1, Ty::U8),
                    int(2, Ty::U8),
                    int(3, Ty::U8),
                    int(4, Ty::U8),
                    call("add1", vec![int(5, Ty::U8)], Ty::U8),
                ],
                Ty::U8,
            ),
        )],
    );
    state_int(&mut p, "r", Ty::U8, 0);
    user_fn(
        &mut p,
        "add1",
        vec![("x", Ty::U8)],
        Ty::U8,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("x", Ty::U8)),
            Box::new(int(1, Ty::U8)),
            Ty::U8,
        )))],
    );
    let sum = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|n| param_read(n, Ty::U8))
        .reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b), Ty::U8))
        .expect("参数");
    user_fn(
        &mut p,
        "sum5u8",
        vec![
            ("a", Ty::U8),
            ("b", Ty::U8),
            ("c", Ty::U8),
            ("d", Ty::U8),
            ("e", Ty::U8),
        ],
        Ty::U8,
        vec![Stmt::Return(Some(sum))],
    );
    let m = run(&p);
    assert_eq!(m.data(0x0100).unwrap(), 16, "sum5u8(1,2,3,4,add1(5)) = 16");
}

/// **L1 混合宽度参数列表（u8/u16 混排，栈参数按 2 字节槽）**：
/// `fn mix(a:u8,b:u16,c:u8,d:u16,e:u16,f:u16) -> u16 { f - e }` +
/// `state.r = mix(1,2,3,4,500,600)` ⇒ **100**。
/// 这条只做 u16 算术（避免暴露与任务无关的 u16∓u8 混合运算既有问题），但参数列表混排
/// 能验证：① 前 4 个寄存器槽的类型/顺序（u8 占槽但只用低字节）；② 第 5/6 个 u16 栈参数
/// 各占 2 字节且栈上顺序正确（交换 e/f 会得到借位的巨大数，不是 100）。
#[test]
fn semantics_stack_args_mixed_width_layout() {
    let mut p = program(
        vec![],
        vec![assign(
            "r",
            call(
                "mix",
                vec![
                    int(1, Ty::U8),
                    int(2, Ty::U16),
                    int(3, Ty::U8),
                    int(4, Ty::U16),
                    int(500, Ty::U16),
                    int(600, Ty::U16),
                ],
                Ty::U16,
            ),
        )],
    );
    state_int(&mut p, "r", Ty::U16, 0);
    user_fn(
        &mut p,
        "mix",
        vec![
            ("a", Ty::U8),
            ("b", Ty::U16),
            ("c", Ty::U8),
            ("d", Ty::U16),
            ("e", Ty::U16),
            ("f", Ty::U16),
        ],
        Ty::U16,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Sub,
            Box::new(param_read("f", Ty::U16)),
            Box::new(param_read("e", Ty::U16)),
            Ty::U16,
        )))],
    );
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0100),
        100,
        "mix(1,2,3,4,500,600) 应返回 600-500=100"
    );
}

// ═══════════════ ⑮ 混合宽度算术（u16 ∓ u8 等）回归 —— task-129 ═══════════════
//
// 背景：task-126 收尾发现既有 bug —— `u16 ∓ u8` 中 u8 操作数只装低字节（r24），
// **ACC 高字节 r25 残留左操作数的高字节**，`e - f`（e=500,f=7）真跑得到 237 而不是 493。
// 语言层允许隐式混合宽度（不需要 `.as`）：HIR/MIR 里 `Expr::Bin(op, lhs: u16, rhs: u8, U16)`。
// 根因在 AVR codegen 的 `eval`/`eval_bin`：按**结果宽度**求值窄操作数时，"叶子"只加载
// 自己宽度的字节、没把 ACC 的高字节清零（u8→u16 零扩展缺失）。
// 修复：`eval_bin`/`cmp` 的操作数改用 `eval_operand`（先按操作数自身类型求值，再对
// ACC[own_w..want_w] 发 `LDI 0`）。**真板未验证 ✗**。

/// `fn sub(a: u16, b: u8) -> u16 { a - b }` + `state.r = sub(500, 7)` ⇒ **493**。
/// **旧值**：修复前真跑得到 237（=0x00ED，高字节借位/残值错误）。
#[test]
fn semantics_mixed_width_u16_minus_u8() {
    let mut p = program(
        vec![],
        vec![assign(
            "r",
            call("sub", vec![int(500, Ty::U16), int(7, Ty::U8)], Ty::U16),
        )],
    );
    state_int(&mut p, "r", Ty::U16, 0);
    user_fn(
        &mut p,
        "sub",
        vec![("a", Ty::U16), ("b", Ty::U8)],
        Ty::U16,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Sub,
            Box::new(param_read("a", Ty::U16)),
            Box::new(param_read("b", Ty::U8)),
            Ty::U16,
        )))],
    );
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0100),
        493,
        "sub(500, 7) = 500 - 7 = 493（混合宽度 u16 - u8）"
    );
}

/// `fn add(a: u8, b: u16) -> u16 { a + b }` + `state.r = add(7, 500)` ⇒ **507**
/// （u8 是**左**操作数，进 OP 前要零扩展；一旦高字节残留，加出的高位就错）。
#[test]
fn semantics_mixed_width_u8_plus_u16() {
    let mut p = program(
        vec![],
        vec![assign(
            "r",
            call("add", vec![int(7, Ty::U8), int(500, Ty::U16)], Ty::U16),
        )],
    );
    state_int(&mut p, "r", Ty::U16, 0);
    user_fn(
        &mut p,
        "add",
        vec![("a", Ty::U8), ("b", Ty::U16)],
        Ty::U16,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("a", Ty::U8)),
            Box::new(param_read("b", Ty::U16)),
            Ty::U16,
        )))],
    );
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0100),
        507,
        "add(7, 500) = 507（混合宽度 u8 + u16）"
    );
}

/// `fn mul(a: u16, b: u8) -> u16 { a * b }` + `state.r = mul(300, 3)` ⇒ **900**
/// （u16 乘法是 3 次 MUL；窄操作数高字节残留会进 `a1*b0`/`a0*b1` 项）。
#[test]
fn semantics_mixed_width_u16_times_u8() {
    let mut p = program(
        vec![],
        vec![assign(
            "r",
            call("mul", vec![int(300, Ty::U16), int(3, Ty::U8)], Ty::U16),
        )],
    );
    state_int(&mut p, "r", Ty::U16, 0);
    user_fn(
        &mut p,
        "mul",
        vec![("a", Ty::U16), ("b", Ty::U8)],
        Ty::U16,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Mul,
            Box::new(param_read("a", Ty::U16)),
            Box::new(param_read("b", Ty::U8)),
            Ty::U16,
        )))],
    );
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0100),
        900,
        "mul(300, 3) = 900（混合宽度 u16 * u8）"
    );
}

/// 混合宽度**比较**（走 `cmp` 的 CP/CPC 链）：`fn gt(a:u16, b:u8) { if a > b { state.r=1 } else { state.r=2 } }`
/// + `gt(256, 7)` ⇒ **1**（256 > 7 为真）。
///
/// 修复前：函数序言把 a 的高字节留在 r25，`cmp` 求值 u8 的 b 时只装低字节、高字节残留
/// ⇒ b 被当成 256+7=263，`256 > 263` 判假 ⇒ `state.r=2`（真跑抓到过 237 类错误）。
#[test]
fn semantics_mixed_width_comparison_u16_vs_u8() {
    let mut p = program(
        vec![],
        vec![Stmt::Expr(call(
            "gt",
            vec![int(256, Ty::U16), int(7, Ty::U8)],
            Ty::Void,
        ))],
    );
    state_int(&mut p, "r", Ty::U8, 0);
    user_fn(
        &mut p,
        "gt",
        vec![("a", Ty::U16), ("b", Ty::U8)],
        Ty::Void,
        vec![Stmt::If {
            cond: Expr::Bin(
                BinOp::Gt,
                Box::new(param_read("a", Ty::U16)),
                Box::new(param_read("b", Ty::U8)),
                Ty::Bool,
            ),
            then: vec![assign("r", int(1, Ty::U8))],
            els: vec![assign("r", int(2, Ty::U8))],
        }],
    );
    let m = run(&p);
    assert_eq!(
        m.data(0x0100).unwrap(),
        1,
        "gt(256, 7)：256u16 > 7u8 应当为真（混合宽度比较）"
    );
}

/// **语言层合法写法（显式 `as`）**：HIR 对 `u16 - u8` 直接报 E3001（"类型不匹配"），
/// 用户必须写 `b as u16`（docs/03：「无隐式数值转换」）。这条验证**合法路径**的真实数值：
/// `fn sub(a: u16, b: u8) -> u16 { a - (b as u16) }` + `state.r = sub(500, 7)` ⇒ 493。
/// （`Expr::Cast` 的宽化路径本来就会 `LDI ACC+1,0` 零扩展 ⇒ 合法路径未受 task-129 bug 影响；
///  bug 在 cgen 直接被喂"混合宽度 `Expr::Bin`"的 MIR 路径，见上面四条回归。）
#[test]
fn semantics_explicit_cast_widening_is_correct() {
    let mut p = program(
        vec![],
        vec![assign(
            "r",
            call("sub", vec![int(500, Ty::U16), int(7, Ty::U8)], Ty::U16),
        )],
    );
    state_int(&mut p, "r", Ty::U16, 0);
    user_fn(
        &mut p,
        "sub",
        vec![("a", Ty::U16), ("b", Ty::U8)],
        Ty::U16,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Sub,
            Box::new(param_read("a", Ty::U16)),
            Box::new(Expr::Cast(Box::new(param_read("b", Ty::U8)), Ty::U16)),
            Ty::U16,
        )))],
    );
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0100),
        493,
        "sub(500, 7) 用显式 b as u16 应当 = 493"
    );
}

// ═══════════════ ⑯ 外部中断 INT0（Gpio.Exti.edge）真 ISR —— task-138 ═══════════════
//
// 手册事实：INT0 向量 Table 11-1 **p.49** No.2（32KB 4 字节 JMP ⇒ 字地址 2）；
// `EICRA` **§12.2.1 p.54**（ISC01:0 = bit1:0：00 低电平 / 01 任意逻辑变化 / 10 下降沿 /
// 11 上升沿，Table 12-2 p.54）；`EIMSK` **§12.2.2 p.55**（bit0=INT0 使能）；
// `EIFR` **§12.2.3 p.55**（bit0=INTF0，写 1 清、执行向量时清）；PD2=INT0
// （p.3 Figure 1-1 / §13.3.3 p.70）。**真板未验证 ✗**。

/// **`on btn.edge` 真跑**：`Gpio.Exti on pd2` + 处理器体 `state.n = state.n +% 1u8`；
/// 注入 PD2 **上升沿/下降沿**（EICRA 配"任意逻辑变化"）⇒ ISR 每次跑一遍 ⇒ `state.n` 递增。
/// **反空转**：不写 EIMSK / 不置向量 / 不配 EICRA 任一，`state.n` 都不会变（见 task-138 报告）。
#[test]
fn semantics_exti_edge_int0_runs_real_isr() {
    let mut p = program(
        vec![zl_mir::ir::Periph {
            name: "btn".to_string(),
            prefix: String::new(),
            kind: "Gpio.Exti".to_string(),
            pin: Some((3, 2)), // PD2 = INT0（p.3 / §13.3.3 p.70）
            active_low: false,
            open_drain: false,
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
        }],
        // main 不能是空 `loop {}`：那会编成 `RJMP .`（后端约定的停机点，sim 不再派发中断）
        // ⇒ 用一个真的忙循环（每次改一个 state 字段），让 CPU 持续执行、中断能在指令边界响应。
        vec![Stmt::Loop {
            body: vec![Stmt::Assign {
                target: Target::StateField("tick".to_string()),
                value: Expr::Bin(
                    BinOp::AddWrap,
                    Box::new(Expr::StateField("tick".to_string(), Ty::U8)),
                    Box::new(int(1, Ty::U8)),
                    Ty::U8,
                ),
            }],
        }],
    );
    state_int(&mut p, "n", Ty::U8, 0);
    state_int(&mut p, "tick", Ty::U8, 0);
    p.handlers.push(zl_mir::ir::EventHandler {
        handle: "btn".to_string(),
        event: "edge".to_string(),
        body: vec![Stmt::Assign {
            target: Target::StateField("n".to_string()),
            value: Expr::Bin(
                BinOp::AddWrap,
                Box::new(Expr::StateField("n".to_string(), Ty::U8)),
                Box::new(int(1, Ty::U8)),
                Ty::U8,
            ),
        }],
    });
    let image = lower(&p, &target()).expect("Gpio.Exti.edge 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.set_trace(true);
    m.run_for_cycles(200)
        .expect("执行 reset 初始化（含 EICRA/EIFR/EIMSK/SEI）");
    assert_eq!(m.data(0x0100).unwrap(), 0, "还没有边沿 ⇒ 处理器不应跑");
    assert_eq!(
        m.data(0x69).unwrap() & 0x03,
        0x01,
        "EICRA.ISC01:0 应为 01（任意逻辑变化）"
    );
    assert_ne!(m.data(0x3D).unwrap() & 0x01, 0, "EIMSK.INT0 应已使能");
    m.set_pin_input(3, 2, true); // PD2 上升沿
    m.run_for_cycles(300).expect("等 INT0 ISR");
    assert_eq!(m.data(0x0100).unwrap(), 1, "第一个边沿后 state.n 应为 1");
    assert!(m.trace().contains(&2), "执行轨迹应含 INT0 向量字地址 2");
    m.set_pin_input(3, 2, false); // PD2 下降沿（任意变化模式也触发）
    m.run_for_cycles(300).expect("等第二次 INT0 ISR");
    assert_eq!(m.data(0x0100).unwrap(), 2, "第二个边沿后 state.n 应为 2");
}

// ═══════════ ⑰ `Gpio.Exti(edge = 1|2|3)` spec 级源码真跑三档 —— task-140 ═══════════
//
// spec/stdlib.json 的 `Gpio.config.edge: u32`（1 上升 / 2 下降 / 3 任意，缺省 3）经
// HIR/MIR 到 AVR `EICRA.ISC01:0`（数据手册 §12.2.1 p.54 / Table 12-2 p.54：
// 1→`11` 上升、2→`10` 下降、3|缺省→`01` 任意逻辑变化）。本测试**走完整前端**
// （`zl_mir::compile`：语法→HIR→MIR）再交给 AVR 后端 + `zl-avr-sim` 真跑，
// 不是手搭 MIR。**真板未验证 ✗**。

/// 编译一份 spec 级源码（三档 `edge` 之一）并真跑：
/// 返回 `(初始化后 EICRA 值, 上升沿后 state.n, 下降沿后 state.n)`。
fn run_exti_edge_source(edge: u32) -> (u8, u8, u8) {
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  n: u8 = 0\n  tick: u8 = 0\n}}\n\
         \n\
         periph btn: Gpio.Exti(edge = {edge}) on chip.pd2\n\
         \n\
         on btn.edge {{\n  state.n = state.n +% 1u8\n}}\n\
         \n\
         fn main() {{\n  loop {{\n    state.tick = state.tick +% 1u8\n  }}\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "spec 级源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    // `zl_mir::compile` 是**单文件**便捷入口：它不做多包/引脚表装载（`pins` 由 CLI 的
    // `lower_units` 从包事实填）⇒ 单文件降级出的 periph `pin` 是 `None`。这里把
    // `chip.pd2` 的**芯片引脚事实**补上（PD2=INT0，p.3 / §13.3.3 p.70）；`edge` 配置
    // 仍由 spec→HIR→MIR 全链路解析（`exti_edge` 由 `lower_periph` 从源码读出）。
    let mut program = lowered.program;
    assert_eq!(
        program.exti_edge.get("btn").copied(),
        Some(edge),
        "spec 的 `edge = {edge}` 应原样降到 MIR"
    );
    let btn = program
        .periphs
        .iter_mut()
        .find(|p| p.name == "btn")
        .expect("应有 periph btn");
    btn.pin = Some((3, 2)); // PD2 = INT0
    let image = lower(&program, &target()).expect("AVR 后端应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(300)
        .expect("reset 初始化 + 进 main 忙循环");
    let eicra = m.data(0x69).expect("EICRA") & 0x03;
    // 初始 PD2 低电平：先注入上升沿，再注入下降沿
    m.set_pin_input(3, 2, true);
    m.run_for_cycles(300).expect("上升沿");
    let after_rise = m.data(0x0100).expect("state.n");
    m.set_pin_input(3, 2, false);
    m.run_for_cycles(300).expect("下降沿");
    let after_fall = m.data(0x0100).expect("state.n");
    (eicra, after_rise, after_fall)
}

/// **`edge = 1`（上升沿）**：上升沿进 ISR（n=1），下降沿不进（n 保持 1）。
#[test]
fn semantics_exti_edge_config_rising_only() {
    let (eicra, rise, fall) = run_exti_edge_source(1);
    assert_eq!(eicra, 0b11, "edge=1 应写 EICRA.ISC01:0 = 11（上升沿）");
    assert_eq!(rise, 1, "上升沿应触发 state.n=1");
    assert_eq!(fall, 1, "edge=1 时下降沿不应再触发");
}

/// **`edge = 2`（下降沿）**：上升沿不进（n=0），下降沿进（n=1）。
#[test]
fn semantics_exti_edge_config_falling_only() {
    let (eicra, rise, fall) = run_exti_edge_source(2);
    assert_eq!(eicra, 0b10, "edge=2 应写 EICRA.ISC01:0 = 10（下降沿）");
    assert_eq!(rise, 0, "edge=2 时上升沿不应触发");
    assert_eq!(fall, 1, "下降沿应触发 state.n=1");
}

/// **`edge = 3`（任意逻辑变化，缺省等价）**：上升沿 n=1、下降沿 n=2。
#[test]
fn semantics_exti_edge_config_any_change() {
    let (eicra, rise, fall) = run_exti_edge_source(3);
    assert_eq!(
        eicra, 0b01,
        "edge=3 应写 EICRA.ISC01:0 = 01（任意逻辑变化）"
    );
    assert_eq!(rise, 1, "任意变化模式：上升沿应触发");
    assert_eq!(fall, 2, "任意变化模式：下降沿应再触发");
}

// ═══════════ ⑱ INT1（PD3）与 INT0+INT1 双处理器 —— task-146 ═══════════
//
// 手册事实：INT1 向量 Table 11-1 **p.49** No.3（程序地址 0x0004；0 起算 2 ⇒ 32KB 4 字节
// JMP 字地址 **4**）；`EICRA` **ISC11:10 = bit3:2**（§12.2.1 p.54 / Table 12-1 p.54）；
// `EIMSK` bit1（§12.2.2 p.55）；`EIFR` bit1 INTF1（§12.2.3 p.55）；**PD3=INT1**
// （p.3 Figure 1-1 / §13.3.3 p.70 Table 13-9）。**真板未验证 ✗**。

/// 编译 spec 级源码（只开 INT1、`edge = {edge}`、处理器递增 `state.n0`）并真跑；
/// 返回 `(EICRA, EIMSK, EIFR, 上升沿后 n0, 下降沿后 n0)`。
fn run_int1_source(edge: u32) -> (u8, u8, u8, u8, u8) {
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  n0: u8 = 0\n  tick: u8 = 0\n}}\n\
         \n\
         periph b1: Gpio.Exti(edge = {edge}) on chip.pd3\n\
         \n\
         on b1.edge {{\n  state.n0 = state.n0 +% 1u8\n}}\n\
         \n\
         fn main() {{\n  loop {{\n    state.tick = state.tick +% 1u8\n  }}\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "spec 级源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let mut program = lowered.program;
    assert_eq!(program.exti_edge.get("b1").copied(), Some(edge));
    let p = program
        .periphs
        .iter_mut()
        .find(|p| p.name == "b1")
        .expect("应有 periph b1");
    p.pin = Some((3, 3)); // PD3 = INT1
    let image = lower(&program, &target()).expect("AVR 后端应能编（INT1）");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(300)
        .expect("reset 初始化 + 进 main 忙循环");
    let eicra = m.data(0x69).expect("EICRA");
    let eimsk = m.data(0x3D).expect("EIMSK");
    let eifr = m.data(0x3C).expect("EIFR");
    // 初始 PD3 低电平：先注入上升沿，再注入下降沿
    m.set_pin_input(3, 3, true);
    m.run_for_cycles(300).expect("上升沿");
    let after_rise = m.data(0x0100).expect("state.n0");
    m.set_pin_input(3, 3, false);
    m.run_for_cycles(300).expect("下降沿");
    let after_fall = m.data(0x0100).expect("state.n0");
    (eicra, eimsk, eifr, after_rise, after_fall)
}

/// **spec 级 INT1 真跑（edge = 3 任意逻辑变化）**：EICRA 只有 INT1 nibble（0b0100）、
/// EIMSK/EIFR bit1；PD3 上升/下降沿各触发一次 ⇒ state.n0 = 1 → 2。
#[test]
fn semantics_exti_int1_any_change_runs_real_isr() {
    let (eicra, eimsk, eifr, rise, fall) = run_int1_source(3);
    assert_eq!(eicra, 0b0100, "INT1 edge=3 应写 ISC11:10=01（bit3:2）");
    assert_eq!(eimsk & 0x03, 0x02, "EIMSK 应只使能 INT1（bit1）");
    assert_eq!(eifr & 0x03, 0, "EIFR 初始化应写 1 清 INTF1（写后读回 0）");
    assert_eq!(rise, 1, "PD3 上升沿应触发 INT1 ISR（state.n0=1）");
    assert_eq!(fall, 2, "PD3 下降沿应再次触发（任意变化模式，state.n0=2）");
}

/// **spec 级 INT1 边沿极性（edge = 1 上升沿）**：上升沿触发、下降沿不触发 ⇒ 1 → 1。
#[test]
fn semantics_exti_int1_rising_only() {
    let (eicra, _eimsk, _eifr, rise, fall) = run_int1_source(1);
    assert_eq!(eicra, 0b1100, "INT1 edge=1 应写 ISC11:10=11（bit3:2）");
    assert_eq!(rise, 1, "上升沿应触发");
    assert_eq!(fall, 1, "edge=1 时下降沿不应再触发");
}

/// **spec 级 INT0+INT1 两个处理器各自触发**：`b0`(pd2) + `b1`(pd3) 各一个 `on ….edge`；
/// 初始化必须是**一次写两 nibble**（EICRA=0b0101）、EIFR/EIMSK 两位（0b11）；
/// PD2 边沿只动 n0、PD3 边沿只动 n1；向量轨迹含 2 与 4。
#[test]
fn semantics_exti_int0_int1_two_handlers_run_independently() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n0: u8 = 0\n  n1: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               periph b0: Gpio.Exti(edge = 3) on chip.pd2\n\
               periph b1: Gpio.Exti(edge = 3) on chip.pd3\n\
               \n\
               on b0.edge {\n  state.n0 = state.n0 +% 1u8\n}\n\
               \n\
               on b1.edge {\n  state.n1 = state.n1 +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let mut program = lowered.program;
    for (name, pin) in [("b0", (3u8, 2u8)), ("b1", (3, 3))] {
        let p = program
            .periphs
            .iter_mut()
            .find(|p| p.name == name)
            .unwrap_or_else(|| panic!("应有 periph {name}"));
        p.pin = Some(pin);
    }
    let image = lower(&program, &target()).expect("AVR 后端应能编（INT0+INT1）");
    let mut m = Machine::new(&image.code).expect("装载");
    m.set_trace(true);
    m.run_for_cycles(400)
        .expect("reset 初始化 + 进 main 忙循环");
    assert_eq!(
        m.data(0x69).expect("EICRA"),
        0b0101,
        "EICRA 应一次写两 nibble（INT0=01 | INT1=01<<2）"
    );
    assert_eq!(
        m.data(0x3D).expect("EIMSK") & 0x03,
        0x03,
        "EIMSK 应使能两位"
    );
    assert_eq!(
        m.data(0x3C).expect("EIFR") & 0x03,
        0,
        "EIFR 初始化应两位写 1 清（写后读回 0）"
    );
    // PD2 边沿：只应走 INT0 处理器
    m.set_pin_input(3, 2, true);
    m.run_for_cycles(300).expect("PD2 上升沿");
    assert_eq!(
        m.data(0x0100).expect("state.n0"),
        1,
        "PD2 边沿应只触发 INT0 处理器"
    );
    assert_eq!(
        m.data(0x0101).expect("state.n1"),
        0,
        "PD2 边沿不应触发 INT1 处理器"
    );
    // PD3 边沿：只应走 INT1 处理器
    m.set_pin_input(3, 3, true);
    m.run_for_cycles(300).expect("PD3 上升沿");
    assert_eq!(
        m.data(0x0100).expect("state.n0"),
        1,
        "PD3 边沿不应再触发 INT0 处理器"
    );
    assert_eq!(
        m.data(0x0101).expect("state.n1"),
        1,
        "PD3 边沿应触发 INT1 处理器"
    );
    let trace = m.trace();
    assert!(
        trace.contains(&2) && trace.contains(&4),
        "轨迹里应有 INT0 字 2 与 INT1 字 4：{trace:?}"
    );
}

// ═══════════ ⑲ PCINT0/1/2 引脚变化中断组 —— task-150 ═══════════
//
// 手册事实：PCINT0/1/2 向量 Table 11-1 **p.49** No.4/5/6（0x0006/0x0008/0x000A；0 起算
// 3/4/5 ⇒ 32KB 4 字节 JMP 字地址 **6/8/10**）；`PCICR` **§12.2.4 p.56** 数据地址 0x68
// （bit0/1/2 使能组）；`PCIFR` **§12.2.5 p.56** 数据地址 0x3B（I/O 0x1B，写 1 清、
// 执行向量清）；`PCMSK0/1/2` **§12.2.6-12.2.8 p.57** 数据地址 0x6B/0x6C/0x6D
// （组 0 = PB0..PB7、组 1 = PC0..PC6、组 2 = PD0..PD7）；**任意逻辑变化、无极性**
// （§12 p.53）。**真板未验证 ✗**。

/// 编译 spec 级 PCINT 源码（一个 `Gpio.Exti(edge = 3)` 句柄 + 一个处理器，递增 `state.n0`）
/// 并真跑；`pin` 是要补进 MIR 的芯片引脚事实（单文件 `zl_mir::compile` 不装载包引脚表）。
/// 返回 `(PCMSK0, PCMSK1, PCMSK2, PCICR, PCIFR, 上升沿后 n0, 下降沿后 n0)`。
fn run_pcint_source(periph_line: &str, pin: (u8, u8)) -> (u8, u8, u8, u8, u8, u8, u8) {
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  n0: u8 = 0\n  tick: u8 = 0\n}}\n\
         \n\
         {periph_line} on chip.{pin_name}\n\
         \n\
         on k.edge {{\n  state.n0 = state.n0 +% 1u8\n}}\n\
         \n\
         fn main() {{\n  loop {{\n    state.tick = state.tick +% 1u8\n  }}\n}}\n",
        pin_name = if pin == (1, 0) { "pb0" } else { "pd4" }
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "spec 级 PCINT 源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let mut program = lowered.program;
    let p = program
        .periphs
        .iter_mut()
        .find(|p| p.name == "k")
        .expect("应有 periph k");
    p.pin = Some(pin);
    let image = lower(&program, &target()).expect("AVR 后端应能编（PCINT）");
    let mut m = Machine::new(&image.code).expect("装载");
    m.set_trace(true);
    m.run_for_cycles(400)
        .expect("reset 初始化 + 进 main 忙循环");
    let pcmsk0 = m.data(0x6B).expect("PCMSK0");
    let pcmsk1 = m.data(0x6C).expect("PCMSK1");
    let pcmsk2 = m.data(0x6D).expect("PCMSK2");
    let pcicr = m.data(0x68).expect("PCICR");
    let pcifr = m.data(0x3B).expect("PCIFR");
    m.set_pin_input(pin.0, pin.1, true);
    m.run_for_cycles(400).expect("上升沿");
    let after_rise = m.data(0x0100).expect("state.n0");
    m.set_pin_input(pin.0, pin.1, false);
    m.run_for_cycles(400).expect("下降沿");
    let after_fall = m.data(0x0100).expect("state.n0");
    (pcmsk0, pcmsk1, pcmsk2, pcicr, pcifr, after_rise, after_fall)
}

/// **spec 级 PCINT0 真跑（PB0）**：`PCMSK0=0x01`、`PCICR=0x01`、`PCIFR` 初始化写 1 清；
/// PB0 上升/下降沿各触发一次 ⇒ `state.n0` 1 → 2；向量轨迹含字 6。
#[test]
fn semantics_exti_pcint0_pb0_any_change_runs_real_isr() {
    let (pcmsk0, pcmsk1, pcmsk2, pcicr, pcifr, rise, fall) =
        run_pcint_source("periph k: Gpio.Exti(edge = 3)", (1, 0));
    assert_eq!(pcmsk0, 0x01, "PCMSK0 应选 PB0（bit0）");
    assert_eq!(pcmsk1, 0, "PCMSK1 不应被写");
    assert_eq!(pcmsk2, 0, "PCMSK2 不应被写");
    assert_eq!(pcicr, 0x01, "PCICR 应使能 PCINT0 组（bit0）");
    assert_eq!(pcifr, 0, "PCIFR 初始化写 1 清（读回 0）");
    assert_eq!(rise, 1, "PB0 上升沿应触发 PCINT0 ISR（state.n0=1）");
    assert_eq!(fall, 2, "PB0 下降沿应再次触发（任意变化，state.n0=2）");
}

/// **spec 级 PCINT2 真跑（PD4）**：`PCMSK2=0x10`、`PCICR=0x04`、PCIFR 清；
/// PD4 上升/下降沿 ⇒ `state.n0` 1 → 2；向量轨迹含字 10。
#[test]
fn semantics_exti_pcint2_pd4_any_change_runs_real_isr() {
    let (pcmsk0, _pcmsk1, pcmsk2, pcicr, pcifr, rise, fall) =
        run_pcint_source("periph k: Gpio.Exti(edge = 3)", (3, 4));
    assert_eq!(pcmsk0, 0, "PCMSK0 不应被写");
    assert_eq!(pcmsk2, 0x10, "PCMSK2 应选 PD4（bit4）");
    assert_eq!(pcicr, 0x04, "PCICR 应使能 PCINT2 组（bit2）");
    assert_eq!(pcifr, 0, "PCIFR 初始化写 1 清（读回 0）");
    assert_eq!(rise, 1, "PD4 上升沿应触发 PCINT2 ISR（state.n0=1）");
    assert_eq!(fall, 2, "PD4 下降沿应再次触发（任意变化，state.n0=2）");
}

/// **spec 级 INT0 + PCINT0 共存**：PD2（INT0）与 PB0（PCINT0）各一个处理器；
/// 两套寄存器独立（EICRA/EIMSK/EIFR 与 PCMSK0/PCICR/PCIFR）、向量字 2 与 6 都存在；
/// PD2 边沿只动 n0、PB0 边沿只动 n1。
#[test]
fn semantics_exti_int0_and_pcint0_coexist_real_run() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n0: u8 = 0\n  n1: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               periph b0: Gpio.Exti(edge = 3) on chip.pd2\n\
               periph k: Gpio.Exti(edge = 3) on chip.pb0\n\
               \n\
               on b0.edge {\n  state.n0 = state.n0 +% 1u8\n}\n\
               \n\
               on k.edge {\n  state.n1 = state.n1 +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let mut program = lowered.program;
    for (name, pin) in [("b0", (3u8, 2u8)), ("k", (1, 0))] {
        let p = program
            .periphs
            .iter_mut()
            .find(|p| p.name == name)
            .unwrap_or_else(|| panic!("应有 periph {name}"));
        p.pin = Some(pin);
    }
    let image = lower(&program, &target()).expect("AVR 后端应能编（INT0+PCINT0）");
    let mut m = Machine::new(&image.code).expect("装载");
    m.set_trace(true);
    m.run_for_cycles(500)
        .expect("reset 初始化 + 进 main 忙循环");
    assert_eq!(
        m.data(0x69).expect("EICRA"),
        0b01,
        "INT0 的 EICRA 应写 0b01"
    );
    assert_eq!(
        m.data(0x3D).expect("EIMSK") & 0x01,
        0x01,
        "EIMSK 应使能 INT0"
    );
    assert_eq!(m.data(0x6B).expect("PCMSK0"), 0x01, "PCMSK0 应选 PB0");
    assert_eq!(m.data(0x68).expect("PCICR"), 0x01, "PCICR 应使能 PCINT0 组");
    // PD2 边沿：只触发 INT0 处理器
    m.set_pin_input(3, 2, true);
    m.run_for_cycles(300).expect("PD2 边沿");
    assert_eq!(
        m.data(0x0100).expect("state.n0"),
        1,
        "PD2 应触发 INT0 处理器"
    );
    assert_eq!(
        m.data(0x0101).expect("state.n1"),
        0,
        "PD2 不应触发 PCINT0 处理器"
    );
    // PB0 边沿：只触发 PCINT0 处理器
    m.set_pin_input(1, 0, true);
    m.run_for_cycles(300).expect("PB0 边沿");
    assert_eq!(
        m.data(0x0100).expect("state.n0"),
        1,
        "PB0 不应触发 INT0 处理器"
    );
    assert_eq!(
        m.data(0x0101).expect("state.n1"),
        1,
        "PB0 应触发 PCINT0 处理器"
    );
    let trace = m.trace();
    assert!(
        trace.contains(&2) && trace.contains(&6),
        "轨迹应有 INT0 字 2 与 PCINT0 字 6：{trace:?}"
    );
}

// ═══════════ ⑳ 自定义 `interrupt <向量>`（TIMER0_OVF）—— task-154 ═══════════
//
// 手册事实：TIMER0_OVF 向量 **Table 11-1 p.49 No.17**（程序地址 0x0020；0 起算 16 ⇒ 32KB
// 4 字节 JMP 字地址 **32**）；`TIMSK0` 数据地址 0x6E、`TOIE0`=bit0（§14.9.6 p.88）；
// `TCCR0A=0x44`/`TCCR0B=0x45`/`TCNT0=0x46`（Register Summary p.278-280；`TCCR0B` clk/1024 =
// CS02:0=0b101，Table 14-9 p.87）；`SREG.I` bit7（p.279）、`RETI`（指令集 p.112）。
// **真板未验证 ✗**（模拟器只按手册寄存器/向量语义建模）。

/// **spec 级自定义 ISR 真跑**：`interrupt TIMER0_OVF priority 0 { state.n = state.n +% 1 }`
/// 在**没有 `every`** 时由后端自开 Timer0（Normal、clk/1024、TCNT0=0），溢出后进自定义
/// 向量 ISR ⇒ `state.n` 递增；轨迹含向量字 32。
#[test]
fn semantics_custom_irq_timer0_ovf_runs_real_isr() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               interrupt TIMER0_OVF priority 0 {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("自定义 TIMER0_OVF ISR 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.set_trace(true);
    // Timer0：clk/1024、TCNT0=0 ⇒ 256×1024 = 262144 周期后溢出（16.38 ms @16 MHz）
    m.run_for_cycles(300_000)
        .expect("跑到 Timer0 溢出并进自定义 ISR");
    assert_eq!(
        m.data(0x006E).expect("TIMSK0") & 0x01,
        0x01,
        "TIMSK0.TOIE0 应已使能"
    );
    assert!(
        m.data(0x0100).expect("state.n") >= 1,
        "自定义 ISR 应执行 ⇒ state.n ≥ 1"
    );
    assert!(
        m.trace().contains(&32),
        "轨迹里应出现 TIMER0_OVF 向量字地址 32：{:?}",
        &m.trace()[m.trace().len().saturating_sub(16)..]
    );
}

/// **spec 级冲突点名**：`every` 与 `interrupt TIMER0_OVF` 同向量 ⇒ 后端 E8002 冲突。
#[test]
fn semantics_custom_irq_conflicts_with_every() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n}\n\
               \n\
               interrupt TIMER0_OVF priority 0 {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               every 10ms {\n}\n\
               \n\
               fn main() {\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行（冲突由后端点名）：{ds:?}");
    let e = lower(&lowered.program, &target()).unwrap_err();
    assert!(
        e.iter().any(|d| {
            d.code() == "E8002"
                && (d.message().contains("every") || d.notes().iter().any(|n| n.contains("every")))
        }),
        "every 与 interrupt 同向量应 E8002 冲突：{e:?}"
    );
}

/// **spec 级未登记向量点名**：`interrupt NOT_A_VECTOR` ⇒ 后端 E8002（芯片包 `[avr.vec]` 没有）。
#[test]
fn semantics_custom_irq_unknown_vector_point_named() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               interrupt NOT_A_VECTOR priority 0 {\n}\n\
               \n\
               fn main() {\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "前端不校验 AVR 向量名（没有 interrupts.h），应由后端点名：{ds:?}"
    );
    let e = lower(&lowered.program, &target()).unwrap_err();
    assert!(
        e.iter().any(|d| {
            d.code() == "E8002"
                && (d.message().contains("没有这个中断向量")
                    || d.notes().iter().any(|n| n.contains("没有这个中断向量")))
        }),
        "未登记向量应 E8002：{e:?}"
    );
}

// ═══════════ ㉑ 自定义 `interrupt TIMER1_OVF/TIMER2_OVF`（多 interrupt 共存）—— task-159 ═══════════
//
// 手册事实：TIMER2_OVF 向量 **Table 11-1 p.49 No.10**（0x0012；0 起算 9 ⇒ 字地址 **18**）、
// TIMER1_OVF **No.14**（0x001A；0 起算 13 ⇒ 字 **26**）、TIMER0_OVF **No.17**（0x0020；
// 0 起算 16 ⇒ 字 **32**）；TIMSK1 **§15.11.8 p.112**（TOIE1=bit0）、TIFR1 **§15.11.9 p.113**
// （TOV1=bit0）、TIMSK2 **§17.11.6 p.132**（TOIE2=bit0）、TIFR2 **§17.11.7 p.132**（TOV2=bit0）；
// TCCR1B clk/1024 = CS12:0=0b101（Table 15-6 **p.110**）、TCCR2B clk/1024 = CS22:0=0b101
// （§17.11.2 **p.130** / Table 17-9 p.131）；Timer1 16 位 TCNT1H/L（§15.11.4 p.111）。
// 溢出周期：Timer1 = 65536×1024/F_CPU ≈ **4.19 s @16 MHz**、Timer2 = 256×1024/F_CPU ≈
// **16.38 ms @16 MHz**（本测试用 `Machine::set_timer_counter` 注入计数器，把 4.19 s 压到几个周期）。
// **真板未验证 ✗**。

/// **spec 级 TIMER2_OVF 真跑**：注入 `TCNT2=0xFF` ⇒ 下一拍溢出（clk/1024）⇒ 自定义 ISR
/// 执行（state.n 递增），轨迹含向量字 18。
#[test]
fn semantics_custom_irq_timer2_ovf_runs_real_isr() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               interrupt TIMER2_OVF priority 0 {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("TIMER2_OVF 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.set_trace(true);
    m.run_for_cycles(200).expect("初始化");
    assert_eq!(
        m.data(0x0070).expect("TIMSK2") & 0x01,
        0x01,
        "TIMSK2.TOIE2 应使能"
    );
    m.set_timer_counter(2, 0xFF).expect("注入 TCNT2");
    m.run_for_cycles(5000).expect("等 Timer2 溢出并进 ISR");
    assert!(
        m.data(0x0100).expect("state.n") >= 1,
        "TIMER2_OVF 自定义 ISR 应执行"
    );
    assert!(m.trace().contains(&18), "轨迹里应出现 TIMER2_OVF 向量字 18");
}

/// **spec 级 TIMER1_OVF 真跑**：注入 `TCNT1=0xFFFE` ⇒ 2 个定时器时钟后溢出 ⇒ 自定义 ISR
/// 执行，轨迹含向量字 26。
#[test]
fn semantics_custom_irq_timer1_ovf_runs_real_isr() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               interrupt TIMER1_OVF priority 0 {\n  state.n = state.n +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("TIMER1_OVF 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.set_trace(true);
    m.run_for_cycles(200).expect("初始化");
    assert_eq!(
        m.data(0x006F).expect("TIMSK1") & 0x01,
        0x01,
        "TIMSK1.TOIE1 应使能"
    );
    m.set_timer_counter(1, 0xFFFE).expect("注入 TCNT1");
    m.run_for_cycles(5000).expect("等 Timer1 溢出并进 ISR");
    assert!(
        m.data(0x0100).expect("state.n") >= 1,
        "TIMER1_OVF 自定义 ISR 应执行"
    );
    assert!(m.trace().contains(&26), "轨迹里应出现 TIMER1_OVF 向量字 26");
}

/// **spec 级三颗定时器 OVF 共存真跑**：TIMER2/TIMER1/TIMER0 三个 `interrupt` 同时存在，
/// 各自独立使能/向量/ISR；注入三个计数器同时将溢出 ⇒ 三个 ISR 各执行一次（state.n=3），
/// 且按向量地址优先级 **18 < 26 < 32** 依次响应。
#[test]
fn semantics_custom_irq_multi_timers_coexist_real_run() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n2: u8 = 0\n  n1: u8 = 0\n  n0: u8 = 0\n  tick: u8 = 0\n}\n\
               \n\
               interrupt TIMER2_OVF priority 0 {\n  state.n2 = state.n2 +% 1u8\n}\n\
               interrupt TIMER1_OVF priority 1 {\n  state.n1 = state.n1 +% 1u8\n}\n\
               interrupt TIMER0_OVF priority 2 {\n  state.n0 = state.n0 +% 1u8\n}\n\
               \n\
               fn main() {\n  loop {\n    state.tick = state.tick +% 1u8\n  }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("三颗定时器 OVF 应能共存");
    let mut m = Machine::new(&image.code).expect("装载");
    m.set_trace(true);
    m.run_for_cycles(300)
        .expect("初始化（三套定时器初始化都在 SEI 之前）");
    assert_eq!(m.data(0x006E).expect("TIMSK0") & 0x01, 0x01);
    assert_eq!(m.data(0x006F).expect("TIMSK1") & 0x01, 0x01);
    assert_eq!(m.data(0x0070).expect("TIMSK2") & 0x01, 0x01);
    // 三颗定时器都注入到"下一拍溢出"（Timer2/Timer0 8 位、Timer1 16 位）
    m.set_timer_counter(0, 0xFF).expect("注入 TCNT0");
    m.set_timer_counter(1, 0xFFFF).expect("注入 TCNT1");
    m.set_timer_counter(2, 0xFF).expect("注入 TCNT2");
    m.run_for_cycles(10_000).expect("等三个中断派发");
    // state 字段顺序：n2(0x0100) / n1(0x0101) / n0(0x0102)；每个 ISR 只写自己的字段
    // （同一字段被多个 ISR 写会被 HIR E6001 要求 `critical`，所以分开）
    assert_eq!(
        m.data(0x0100).expect("state.n2"),
        1,
        "TIMER2_OVF ISR 应执行一次"
    );
    assert_eq!(
        m.data(0x0101).expect("state.n1"),
        1,
        "TIMER1_OVF ISR 应执行一次"
    );
    assert_eq!(
        m.data(0x0102).expect("state.n0"),
        1,
        "TIMER0_OVF ISR 应执行一次"
    );
    let trace = m.trace();
    let at = |v: u16| trace.iter().position(|x| *x == v);
    let (t2, t1, t0) = (at(18), at(26), at(32));
    assert!(
        t2.is_some() && t1.is_some() && t0.is_some(),
        "三个向量都应出现：{trace:?}"
    );
    assert!(
        t2 < t1 && t1 < t0,
        "应按向量地址 18 < 26 < 32 响应（§6.7 p.15）：{trace:?}"
    );
}

// ═══════════ ㉒ u32 值形参 + 返回 u32（AVR273 §2.1 Table 2-1）—— task-163 ═══════════
//
// ABI：参数/返回寄存器按 **AVR273 §2.1 Table 2-1** 的字节序
// `b0=r24, b1=r25, b2=r22, b3=r23, b4=r20, b5=r21, b6=r18, b7=r19`；
// **u32 占两个寄存器对（4 B ⇒ r24,r25,r22,r23）**、返回 u32 也用 r24:r25:r22:r23；
// 超出寄存器槽的参数走栈，且每个参数占**偶数个字节**（"All arguments use an even number of
// registers" ⇒ u8/u16=2 B、u32=4 B）。**真板未验证 ✗**。

/// 编译 spec 级源码并真跑，返回 `state.x`（第一个 state 字段，u32）的 4 字节。
fn run_u32_source(src: &str) -> u32 {
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("u32 值形参/返回值应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(1000).expect("跑完 main");
    let b = [
        m.data(0x0100).expect("state.x byte0"),
        m.data(0x0101).expect("state.x byte1"),
        m.data(0x0102).expect("state.x byte2"),
        m.data(0x0103).expect("state.x byte3"),
    ];
    u32::from_le_bytes(b)
}

/// 同 [`run_u32_source`]，但给足**模拟周期**：`__zl_u32_mul` 是 32 轮"移位加"循环，
/// 远超默认 1000 周期的预算（**性能未优化 ✗**：真机约数百~上千周期/乘法）。
fn run_u32_source_with_cycles(src: &str, cycles: u64) -> u32 {
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("u32 值形参/返回值应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(cycles).expect("跑完 main");
    let b = [
        m.data(0x0100).expect("state.x byte0"),
        m.data(0x0101).expect("state.x byte1"),
        m.data(0x0102).expect("state.x byte2"),
        m.data(0x0103).expect("state.x byte3"),
    ];
    u32::from_le_bytes(b)
}

/// **u32 + u32 ⇒ u32**：`add32(100000, 250000) = 350000` 写回 state.x（u32 返回 + 4 字节写回）。
#[test]
fn semantics_u32_add32_returns_u32() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u32 = 0\n}\n\
               \n\
               fn add32(a: u32, b: u32) -> u32 {\n  a + b\n}\n\
               \n\
               fn main() {\n  state.x = add32(100000u32, 250000u32)\n}\n";
    assert_eq!(run_u32_source(src), 350_000);
}

/// **u32 + u8 ⇒ u32**（混合宽度：u8 形参走第二个寄存器对的低字节，`b as u32` 宽化在函数内做）：
/// `mix(70000, 7) = 70007`。
#[test]
fn semantics_u32_mix_u8_param() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u32 = 0\n}\n\
               \n\
               fn mix(a: u32, b: u8) -> u32 {\n  a + b as u32\n}\n\
               \n\
               fn main() {\n  state.x = mix(70000u32, 7u8)\n}\n";
    assert_eq!(run_u32_source(src), 70_007);
}

/// **>2 个 u32 形参 ⇒ 第三个走栈（4 字节）**：`sum3(100000, 200000, 300000) = 600000`。
#[test]
fn semantics_u32_stack_params() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u32 = 0\n}\n\
               \n\
               fn sum3(a: u32, b: u32, c: u32) -> u32 {\n  a + b + c\n}\n\
               \n\
               fn main() {\n  state.x = sum3(100000u32, 200000u32, 300000u32)\n}\n";
    assert_eq!(run_u32_source(src), 600_000);
}

/// **嵌套调用（u32 实参）**：`add32(add32(1,2), 3) = 6` —— 外层实参含内层调用时走
/// "先压硬件栈、求完再 POP 回 SRAM 临时槽"的 4 字节路径。
#[test]
fn semantics_u32_nested_call_args() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u32 = 0\n}\n\
               \n\
               fn add32(a: u32, b: u32) -> u32 {\n  a + b\n}\n\
               \n\
               fn main() {\n  state.x = add32(add32(1u32, 2u32), 3u32)\n}\n";
    assert_eq!(run_u32_source(src), 6);
}

// ═══════════ ㉓ f32 值形参 + 返回 f32（AVR273 §2.1 两对寄存器；透传/存储子集）—— task-167 ═══════════
//
// ABI：f32 是 32 位类型，按 **AVR273 §2.1** 的"每个参数占偶数个寄存器"占**两对**
// （r24,r25 + r22,r23），字节序用 **Table 2-1** `b0=r24,b1=r25,b2=r22,b3=r23`；返回 f32
// 同序（r24:r25:r22:r23）。**字节序证据等级**：AVR273 §2.1/Table 2-1 明确"32 位值占两对
// 寄存器、字节序 b0..b3"；"f32 的位模式按 IEEE-754 binary32 小端、与 u32 同序"来自语言层
// `f32` 定义（spec/type-system.md、docs/03）—— AVR273 没有单独写 float 的字节序，本后端
// 按"与 u32 同 4 字节槽序"实现（报告里标注这一点）。
// **本后端 f32 只做值传递/存储**（形参、返回值、state 字段、f32 常量）；算术/比较/转换 E8002。
// **真板未验证 ✗**。

/// 编译 spec 级 f32 源码并真跑；返回 `state.b` 的 4 字节（`state S = { a: f32, b: f32 }`，
/// a 在 0x0100、b 在 0x0104）。
fn run_f32_source(src: &str) -> u32 {
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级 f32 源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("f32 透传/存储应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(2000).expect("跑完 main");
    let b = [
        m.data(0x0104).expect("state.b byte0"),
        m.data(0x0105).expect("state.b byte1"),
        m.data(0x0106).expect("state.b byte2"),
        m.data(0x0107).expect("state.b byte3"),
    ];
    u32::from_le_bytes(b)
}

/// **f32 透传**：`fn pick(x: f32) -> f32 { x }`；`state.b = pick(state.a)`（a 初值 1.5）
/// ⇒ b 的位模式 = `1.5f32.to_bits()`（IEEE-754 binary32 小端）。
#[test]
fn semantics_f32_pick_passthrough() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: f32 = 1.5\n  b: f32 = 0.0\n}\n\
               \n\
               fn pick(x: f32) -> f32 {\n  x\n}\n\
               \n\
               fn main() {\n  state.b = pick(state.a)\n}\n";
    assert_eq!(run_f32_source(src), 1.5f32.to_bits());
}

/// **f32 常量存储**：`state.b = 2.5`（无函数调用）⇒ 2.5 的 IEEE-754 位模式。
#[test]
fn semantics_f32_literal_store() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: f32 = 0.0\n  b: f32 = 0.0\n}\n\
               \n\
               fn main() {\n  state.b = 2.5\n}\n";
    assert_eq!(run_f32_source(src), 2.5f32.to_bits());
}

/// **f32 栈参数**：>2 个 f32 形参 ⇒ 第三个走栈（4 字节，偶数个寄存器规则）；
/// `pick3(1.0, 2.0, 3.5)` 返回 3.5。
#[test]
fn semantics_f32_stack_param() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: f32 = 0.0\n  b: f32 = 0.0\n}\n\
               \n\
               fn pick3(a: f32, b: f32, c: f32) -> f32 {\n  c\n}\n\
               \n\
               fn main() {\n  state.b = pick3(1.0, 2.0, 3.5)\n}\n";
    assert_eq!(run_f32_source(src), 3.5f32.to_bits());
}

/// **f32 嵌套调用透传**：`pick(pick(state.a))` 仍保持位模式（嵌套实参 4 字节压/弹路径）。
#[test]
fn semantics_f32_nested_passthrough() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: f32 = 1.25\n  b: f32 = 0.0\n}\n\
               \n\
               fn pick(x: f32) -> f32 {\n  x\n}\n\
               \n\
               fn main() {\n  state.b = pick(pick(state.a))\n}\n";
    assert_eq!(run_f32_source(src), 1.25f32.to_bits());
}

/// 编译并真跑 `state.b = state.a / b`（运行期除法）⇒ 返回 `state.b` 位模式。
/// 周期预算 3_000_000（26 步恢复除法，**性能未优化 ✗**）。
fn run_f32_div(a: f32, b: f32) -> u32 {
    let (fa, fb) = (zl_f32(a), zl_f32(b));
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  a: f32 = {fa}\n  b: f32 = 0.0\n}}\n\
         \n\
         fn main() {{\n  state.b = state.a / {fb}\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(ds.is_empty(), "spec 级 f32 除法源码应能过前端：{ds:?}");
    let image = match lower(&lowered.program, &target()) {
        Ok(i) => i,
        Err(e) => panic!("f32 除法应能编: {e:?}"),
    };
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3_000_000).expect("跑完 main");
    let b = [
        m.data(0x0104).expect("state.b byte0"),
        m.data(0x0105).expect("state.b byte1"),
        m.data(0x0106).expect("state.b byte2"),
        m.data(0x0107).expect("state.b byte3"),
    ];
    u32::from_le_bytes(b)
}

/// **f32 除法（task-219e）**：基础商、循环小数（RNE）、负数、上溢/下溢、x/0 ⇒ ±Inf、
/// 0/0 ⇒ NaN —— 全部与 host `f32` **逐位相同**。
#[test]
fn semantics_f32_div_matches_host() {
    for (a, b) in [
        (6.0f32, 3.0f32),
        (1.0, 3.0),
        (-6.0, 3.0),
        (-6.0, -3.0),
        (2.5, 0.5),
        (1e-30, 1e30), // 下溢 ⇒ 0
        (1e30, 1e-30), // 上溢 ⇒ +Inf
        (1.0, 0.0),    // x/0 ⇒ +Inf
        (-1.0, 0.0),   // ⇒ -Inf
        (0.0, 0.0),    // 0/0 ⇒ NaN
    ] {
        let want = (a / b).to_bits();
        assert_eq!(run_f32_div(a, b), want, "{a}/{b} 位模式应与 host f32 相同");
    }
}

// ═══════════ ㉔ u64 值形参 + 返回 u64（AVR273 §2.1 四对寄存器/8 字节栈）—— task-171 ═══════════
//
// ABI：**AVR273 §2.1** "All arguments use an even number of registers" ⇒ 64 位类型占
// **四对（8 个）寄存器**；**Table 2-1** 字节序 b0..b7 = `r24,r25,r22,r23,r20,r21,r18,r19`；
// 返回 u64 用同一组 8 个寄存器；**栈上 u64 = 8 字节**。第二个 u64 参数放不下（四对已满）
// ⇒ 走栈 8 字节。**真板未验证 ✗**。

/// 编译 spec 级 u64 源码并真跑；返回 `state.x`（第一个 state 字段，u64）的 8 字节。
fn run_u64_source(src: &str) -> u64 {
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级 u64 源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("u64 形参/返回值应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(4000).expect("跑完 main");
    let mut b = [0u8; 8];
    for (i, x) in b.iter_mut().enumerate() {
        *x = m.data(0x0100 + i as u16).expect("state.x byte");
    }
    u64::from_le_bytes(b)
}

/// **u64 + u64 ⇒ u64（第二个参数走 8 字节栈）**：`0x1_0000_0001 + 0x2_0000_0002 =
/// 0x3_0000_0003`（高 32 位参与运算，证明不是只搬低 4 字节）。
#[test]
fn semantics_u64_add64_with_stack_param() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u64 = 0\n}\n\
               \n\
               fn add64(a: u64, b: u64) -> u64 {\n  a + b\n}\n\
               \n\
               fn main() {\n  state.x = add64(4294967297u64, 8589934594u64)\n}\n";
    assert_eq!(run_u64_source(src), 0x3_0000_0003);
}

/// **u64 透传**：`fn pass64(a: u64) -> u64 { a }` ⇒ state.x 保持完整 64 位。
#[test]
fn semantics_u64_passthrough() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u64 = 0\n}\n\
               \n\
               fn pass64(a: u64) -> u64 {\n  a\n}\n\
               \n\
               fn main() {\n  state.x = pass64(18446744073709551615u64)\n}\n";
    assert_eq!(run_u64_source(src), u64::MAX);
}

/// **u64 减法（借位链跨 4 字节）**：`0x1_0000_0001 - 2 = 0xFFFF_FFFF`（低 32 位借位到高位）。
#[test]
fn semantics_u64_sub_borrow_chain() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u64 = 0\n}\n\
               \n\
               fn sub64(a: u64, b: u64) -> u64 {\n  a - b\n}\n\
               \n\
               fn main() {\n  state.x = sub64(4294967297u64, 2u64)\n}\n";
    assert_eq!(run_u64_source(src), 0xFFFF_FFFF);
}

/// **u64 逐位 xor**：`0xFFFF_0000_0000_FFFF ^ 0x0000_FFFF_FFFF_0000 = u64::MAX`。
#[test]
fn semantics_u64_bitxor() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u64 = 0\n}\n\
               \n\
               fn xor64(a: u64, b: u64) -> u64 {\n  a xor b\n}\n\
               \n\
               fn main() {\n  state.x = xor64(18446462598732906495u64, 281474976645120u64)\n}\n";
    assert_eq!(run_u64_source(src), u64::MAX);
}

// ═══════════ ㉕ 记录值形参 + 返回记录（AVR273 §2.1 未规定聚合 ⇒ 内部约定）—— task-175 ═══════════
//
// **AVR273 §2.1 原文**（实抽，https://onlinedocs.microchip.com/.../GUID-90D8712B-...）：
// 只有"参数从左到右进 r25..r18、每个参数占偶数个寄存器、超出走栈、返回值用 r25..r18"
// 这几条，**没有提到结构体/联合/数组参数**（也没有 by-reference/隐藏指针/大小阈值）。
// ⇒ 本后端采**内部约定**（证据等级：ABI 未规定聚合，内部约定、不承诺 avr-gcc/C 互操作）：
//   · 记录值 = **SRAM 地址**（r24:r25 存 16 位地址）；
//   · 记录形参 = 调用方把实参**按值拷贝**到自己的 SRAM 临时缓冲，传缓冲地址（一对寄存器）；
//   · 记录返回值 = 调用方分配返回缓冲、地址作为**最后一个隐藏参数**传；被调方把返回记录
//     字节拷进去；调用方拿到缓冲地址；
//   · 布局：spec/type-system.md §5 —— 声明序、自然对齐、不打包（u8=1/u16=2/u32=4/u64=8，
//     末尾按最大对齐补齐）；字段只支持标量（嵌套记录/数组未实现）。
// **记录最大 32 字节**（拷贝/偏移展开代码量上限；大记录未做 ✗）。**真板未验证 ✗**。

/// **spec 级记录形参真跑**：`P{a:u8,b:u16}`；`sum(P(a=1,b=0x0203)) = 0x0204`。
#[test]
fn semantics_record_param_sum() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: u8, b: u16 }\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn sum(p: P) -> u16 {\n  p.a as u16 + p.b\n}\n\
               \n\
               fn main() {\n  state.x = sum(P(a = 1, b = 0x0203))\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级记录源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("记录值形参应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(2000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 0x0204);
}

/// **spec 级记录返回值真跑**：`fn mk(a:u8,b:u16)->P { P(a=a,b=b) }`；
/// `mk(7,0x1234).b` 经返回记录 + 字段读 = 0x1234。
#[test]
fn semantics_record_return_and_field() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: u8, b: u16 }\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn mk(a: u8, b: u16) -> P {\n  P(a = a, b = b)\n}\n\
               \n\
               fn main() {\n  state.x = mk(7, 0x1234).b\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("记录返回值应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(2000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 0x1234);
}

// ═══════════ ㉖ 定长数组形参（u8[N]，传地址 + 下标寻址）—— task-179 ═══════════
//
// **ABI**：AVR273 §2.1 原文（task-175 已实抽）**没有**结构体/联合/数组参数的规定
// （只有 r25→r18、偶数寄存器、超出走栈、返回值 r25→r18）⇒ 采内部约定（证据等级：ABI 未规定
// 聚合；**不承诺 avr-gcc/C 互操作**）：
//   · 数组值 = **SRAM 地址**（16 位地址放 r24:r25，一对寄存器）；
//   · 数组形参 = 调用方把实参**按值拷贝**到自己的 SRAM 外部缓冲（RAMEND−64 向下），传缓冲地址；
//   · 被调方按下标寻址：常量下标 = 地址 + 偏移后 `LD Z`；运行期下标 = 地址 + 下标（越界 →
//     自旋 trap，与 `as` 窄化检查同一近似）；只支持 **u8 元素**、N 为编译期常量；
//   · 数组形参最大 **32 字节**（拷贝/下标展开代码量上限；大数组/数组返回/指针形参未做 ✗）。
// **真板未验证 ✗**。

/// **spec 级数组字面量实参真跑**：`fn sum(xs: u8[3])`；`sum([1, 2, 3]) = 6`。
#[test]
fn semantics_array_literal_param_sum() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn sum(xs: u8[3]) -> u16 {\n  xs[0] as u16 + xs[1] as u16 + xs[2] as u16\n}\n\
               \n\
               fn main() {\n  state.x = sum([1, 2, 3])\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级数组源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("数组形参应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 6);
}

/// **state 数组变量做实参真跑**：`state.a: u8[3] = [1,2,3]`；`sum(state.a) = 6`。
#[test]
fn semantics_array_state_variable_param() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n  a: u8[3] = [1, 2, 3]\n}\n\
               \n\
               fn sum(xs: u8[3]) -> u16 {\n  xs[0] as u16 + xs[1] as u16 + xs[2] as u16\n}\n\
               \n\
               fn main() {\n  state.x = sum(state.a)\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("state 数组实参应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 6);
}

/// **局部数组变量做实参真跑**：`let xs: u8[3] = [4,5,6]`；`sum(xs) = 15`。
#[test]
fn semantics_array_local_variable_param() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn sum(xs: u8[3]) -> u16 {\n  xs[0] as u16 + xs[1] as u16 + xs[2] as u16\n}\n\
               \n\
               fn main() {\n  let xs: u8[3] = [4, 5, 6]\n  state.x = sum(xs)\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("局部数组实参应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 15);
}

/// **运行期下标 + 越界检查**：`fn at(xs: u8[3], i: u8) -> u8 { xs[i] }`；`at([10,20,30],1)=20`。
#[test]
fn semantics_array_dynamic_index() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u8 = 0\n}\n\
               \n\
               fn at(xs: u8[3], i: u8) -> u8 {\n  xs[i]\n}\n\
               \n\
               fn main() {\n  state.x = at([10, 20, 30], 1)\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("动态下标应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    assert_eq!(m.data(0x0100).expect("state.x"), 20);
}

// ═══════════ ㉗ 数组元素写 `xs[i] = v`（Target::Index）—— task-183 ═══════════
//
// 沿用 task-179 的内部约定（AVR273 §2.1 未规定聚合；不承诺 avr-gcc/C 互操作）：
// 数组值 = SRAM 地址；元素写 = 值先求值到临时槽 → 算元素地址（基址 + 下标；运行期下标
// 先 `CPI` 越界检查、越界自旋 trap，再 `ADD ZL,idx`）→ `ST Z`。
// **注意值语义**：数组形参是**调用方拷贝**，被调方写自己的拷贝；调用方原数组不变
// （所以 `fill` 测试在**被调方内部**写完后读回求和，而不是指望调用方数组被改）。
// **真板未验证 ✗**。

/// **常量下标元素写 + 读回**：`let xs: u8[3] = [0,0,0]; xs[0]=7; xs[1]=8; xs[2]=9;
/// xs[0]+xs[1]+xs[2]` = 24。
///
/// **注意（调研发现）**：**数组形参在 HIR 层是只读的**（"写数组形参 `xs`（数组形参是只读的：
/// 能读、不能写；要写请等受限 `inout`）"）——所以任务里"`fn fill(xs: u8[3]) { xs[i]=… }`"
/// 在**前端就**被拒绝，与本后端能力无关；这里用**局部数组**验证元素写 lowering
/// （state 数组见下一个测试）。后端对"数组形参写"的 path 由 crate 单测按 MIR 直接构造覆盖。
#[test]
fn semantics_local_array_constant_write() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn main() {\n  let xs: u8[3] = [0, 0, 0]\n  xs[0] = 7\n  xs[1] = 8\n  xs[2] = 9\n  state.x = xs[0] as u16 + xs[1] as u16 + xs[2] as u16\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级局部数组写应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("局部数组元素写应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 24);
}

/// **state 数组元素写**：`state.a[1] = 5`；随后读回 `state.a[1] = 5`。
#[test]
fn semantics_state_array_element_write() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n  a: u8[3] = [1, 2, 3]\n}\n\
               \n\
               fn main() {\n  state.a[1] = 5\n  state.x = state.a[1] as u16\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("state 数组元素写应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 5);
}

/// **运行期下标写**：`let ys: u8[3] = [0,0,0]; let i: u8 = 1; ys[i] = 42; ys[i]` = 42
/// （`CPI` 越界检查 + `ADD ZL,idx` + `ST Z`）。
#[test]
fn semantics_array_dynamic_write() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn main() {\n  let ys: u8[3] = [0, 0, 0]\n  let i: u8 = 1\n  ys[i] = 42\n  state.x = ys[i] as u16\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("局部数组运行期下标写应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 42);
}

/// **局部数组元素写**：`let ys: u8[3] = [1,2,3]; ys[2] = 9; ys[2] = 9`。
#[test]
fn semantics_local_array_element_write() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u8 = 0\n}\n\
               \n\
               fn main() {\n  let ys: u8[3] = [1, 2, 3]\n  ys[2] = 9\n  state.x = ys[2]\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("局部数组元素写应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    assert_eq!(m.data(0x0100).expect("state.x"), 9);
}

// ═══════════ ㉘ 定长数组返回（隐藏返回缓冲指针 + 逐字节拷贝）—— task-186 ═══════════
//
// 沿用 task-175 记录返回的内部约定（AVR273 §2.1 未规定聚合；不承诺 avr-gcc/C 互操作）：
// **数组返回值 = 调用方分配的返回缓冲地址（隐藏参数，最后一个参数、一对寄存器）；
// 被调方把返回数组字节逐字节拷进缓冲；调用点结果 = 返回缓冲地址（与数组形参同表示）。
// 只支持定长 `u8[N]`（N 为编译期常量）且 ≤32 字节。
//
// **task-186 时的边界**：当时 MIR 拒绝"数组作返回值"，所以先用 **MIR 直接构造 Program**
// 做 `zl-avr-sim` 真跑；**task-189 已开放 MIR/HIR**，源码级测试见下面 ㉙。**真板未验证 ✗**。

fn array_program() -> zl_mir::ir::Program {
    use zl_mir::ir::{
        ArrayDef, BinOp, Const, Expr, Fn, Init, Program, StateField, Stmt, Target, Ty,
    };
    let mut p = Program::default();
    p.arrays.push(ArrayDef {
        elem: Ty::U8,
        len: 3,
    });
    p.state.push(StateField {
        name: "x".to_string(),
        ty: Ty::U16,
        init: Init::Scalar(Const::Int(0)),
    });
    p.fns.push(Fn {
        name: "make".to_string(),
        prefix: String::new(),
        params: vec![],
        ret: Ty::Array(0),
        body: vec![Stmt::Return(Some(Expr::ArrayLit {
            ty: Ty::Array(0),
            elems: vec![
                Expr::Const(Const::Int(7), Ty::U8),
                Expr::Const(Const::Int(8), Ty::U8),
                Expr::Const(Const::Int(9), Ty::U8),
            ],
        }))],
    });
    let idx = |k: i128| Expr::Index {
        base: Box::new(Expr::Local("xs".to_string(), Ty::Array(0))),
        index: Box::new(Expr::Const(Const::Int(k), Ty::U8)),
        ty: Ty::Array(0),
        elem: Ty::U8,
    };
    p.fns.push(Fn {
        name: "main".to_string(),
        prefix: String::new(),
        params: vec![],
        ret: Ty::Void,
        body: vec![
            Stmt::Let {
                name: "xs".to_string(),
                ty: Ty::Array(0),
                value: Expr::Call("make".to_string(), vec![], Ty::Array(0)),
            },
            Stmt::Assign {
                target: Target::StateField("x".to_string()),
                value: Expr::Bin(
                    BinOp::Add,
                    Box::new(Expr::Bin(
                        BinOp::Add,
                        Box::new(Expr::Cast(Box::new(idx(0)), Ty::U16)),
                        Box::new(Expr::Cast(Box::new(idx(1)), Ty::U16)),
                        Ty::U16,
                    )),
                    Box::new(Expr::Cast(Box::new(idx(2)), Ty::U16)),
                    Ty::U16,
                ),
            },
            Stmt::Loop { body: vec![] },
        ],
    });
    p
}

/// **数组返回真跑（MIR 级）**：`let xs: u8[3] = make()`（make 返回 `[7,8,9]`）；
/// `xs[0]+xs[1]+xs[2] = 24`。
#[test]
fn semantics_array_return_to_local_mir() {
    let p = array_program();
    let image = lower(&p, &target()).expect("数组返回应能编（MIR 级）");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(4000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 24);
}

/// **数组返回赋给 state 数组（MIR 级）**：`state.a = make()` 后按值拷贝进 state 内联数组；
/// 写 `state.a[1]=8` 再读回 8。
#[test]
fn semantics_array_return_to_state_mir() {
    use zl_mir::ir::{ArrayDef, Const, Expr, Fn, Init, Program, StateField, Stmt, Target, Ty};
    let mut p = Program::default();
    p.arrays.push(ArrayDef {
        elem: Ty::U8,
        len: 3,
    });
    p.state.push(StateField {
        name: "x".to_string(),
        ty: Ty::U16,
        init: Init::Scalar(Const::Int(0)),
    });
    p.state.push(StateField {
        name: "a".to_string(),
        ty: Ty::Array(0),
        init: Init::ArrayLit(vec![
            Init::Scalar(Const::Int(1)),
            Init::Scalar(Const::Int(2)),
            Init::Scalar(Const::Int(3)),
        ]),
    });
    p.fns.push(Fn {
        name: "make".to_string(),
        prefix: String::new(),
        params: vec![],
        ret: Ty::Array(0),
        body: vec![Stmt::Return(Some(Expr::ArrayLit {
            ty: Ty::Array(0),
            elems: vec![
                Expr::Const(Const::Int(7), Ty::U8),
                Expr::Const(Const::Int(8), Ty::U8),
                Expr::Const(Const::Int(9), Ty::U8),
            ],
        }))],
    });
    p.fns.push(Fn {
        name: "main".to_string(),
        prefix: String::new(),
        params: vec![],
        ret: Ty::Void,
        body: vec![
            Stmt::Assign {
                target: Target::StateField("a".to_string()),
                value: Expr::Call("make".to_string(), vec![], Ty::Array(0)),
            },
            Stmt::Assign {
                target: Target::Index {
                    name: "a".to_string(),
                    is_state: true,
                    index: Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                    len: 3,
                    elem: Ty::U8,
                },
                value: Expr::Const(Const::Int(8), Ty::U8),
            },
            Stmt::Assign {
                target: Target::StateField("x".to_string()),
                value: Expr::Cast(
                    Box::new(Expr::Index {
                        base: Box::new(Expr::StateField("a".to_string(), Ty::Array(0))),
                        index: Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                        ty: Ty::Array(0),
                        elem: Ty::U8,
                    }),
                    Ty::U16,
                ),
            },
            Stmt::Loop { body: vec![] },
        ],
    });
    let image = lower(&p, &target()).expect("数组返回赋 state 应能编（MIR 级）");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(4000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 8);
}

/// **数组返回直接作实参（MIR 级）**：`sum(make()) = 24`（返回缓冲地址立即按值拷贝）。
#[test]
fn semantics_array_return_as_argument_mir() {
    use zl_mir::ir::{ArrayDef, Const, Expr, Fn, Stmt, Ty};
    let mut p = array_program();
    p.fns.insert(
        1,
        Fn {
            name: "sum".to_string(),
            prefix: String::new(),
            params: vec![("xs".to_string(), Ty::Array(0))],
            ret: Ty::U16,
            body: vec![Stmt::Return(Some(Expr::Bin(
                zl_mir::ir::BinOp::Add,
                Box::new(Expr::Bin(
                    zl_mir::ir::BinOp::Add,
                    Box::new(Expr::Cast(
                        Box::new(Expr::Index {
                            base: Box::new(Expr::Local("xs".to_string(), Ty::Array(0))),
                            index: Box::new(Expr::Const(Const::Int(0), Ty::U8)),
                            ty: Ty::Array(0),
                            elem: Ty::U8,
                        }),
                        Ty::U16,
                    )),
                    Box::new(Expr::Cast(
                        Box::new(Expr::Index {
                            base: Box::new(Expr::Local("xs".to_string(), Ty::Array(0))),
                            index: Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                            ty: Ty::Array(0),
                            elem: Ty::U8,
                        }),
                        Ty::U16,
                    )),
                    Ty::U16,
                )),
                Box::new(Expr::Cast(
                    Box::new(Expr::Index {
                        base: Box::new(Expr::Local("xs".to_string(), Ty::Array(0))),
                        index: Box::new(Expr::Const(Const::Int(2), Ty::U8)),
                        ty: Ty::Array(0),
                        elem: Ty::U8,
                    }),
                    Ty::U16,
                )),
                Ty::U16,
            )))],
        },
    );
    // main 改成 state.x = sum(make())（保留 loop）
    p.fns[2].body = vec![
        Stmt::Assign {
            target: Target::StateField("x".to_string()),
            value: Expr::Call(
                "sum".to_string(),
                vec![Expr::Call("make".to_string(), vec![], Ty::Array(0))],
                Ty::U16,
            ),
        },
        Stmt::Loop { body: vec![] },
    ];
    p.arrays.push(ArrayDef {
        elem: Ty::U8,
        len: 3,
    });
    let image = lower(&p, &target()).expect("数组返回作实参应能编（MIR 级）");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(4000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 24);
}

// ═══════════ ㉙ 数组返回：**spec 源码**真跑（MIR/HIR 开放后；task-189） ═══════════
// task-186 实现了后端 ABI；task-189 起 MIR 不再拒绝 `fn f() -> u8[N]`，所以这里用
// **spec 级源码**（`zl_mir::compile`）真跑，与 task-186 的 MIR 构造测试互补。
// 约定同 task-175/186：AVR273 §2.1 未规定聚合 ⇒ 内部约定（隐藏返回缓冲指针 + 逐字节拷贝；
// 不承诺 avr-gcc/C 互操作）。**真板未验证 ✗**。

/// **spec 源码数组返回（局部）**：`fn make() -> u8[3] { [7,8,9] }`；
/// `let xs: u8[3] = make(); sum(xs) = 24`。
#[test]
fn semantics_array_return_spec_source_local() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn make() -> u8[3] {\n  [7, 8, 9]\n}\n\
               \n\
               fn sum(xs: u8[3]) -> u16 {\n  xs[0] as u16 + xs[1] as u16 + xs[2] as u16\n}\n\
               \n\
               fn main() {\n  let xs: u8[3] = make()\n  state.x = sum(xs)\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级数组返回源码应能过前端（task-189 起 MIR 放行）：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("数组返回应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(4000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 24);
}

/// **spec 源码数组返回（state 赋值 + 元素写）**：`state.a = make()` 后写/读 `a[1]`。
#[test]
fn semantics_array_return_spec_source_state() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u8 = 0\n  a: u8[3] = [1, 2, 3]\n}\n\
               \n\
               fn make() -> u8[3] {\n  [7, 8, 9]\n}\n\
               \n\
               fn main() {\n  state.a = make()\n  state.a[1] = 8\n  state.x = state.a[1]\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("数组返回赋 state 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(4000).expect("跑完 main");
    assert_eq!(m.data(0x0100).expect("state.x"), 8);
}

// ═══════════ ㉚ 语言层可变数组形参 `inout xs: u8[N]`（AVR 直传调用方地址）—— task-192 ═══════════
//
// **前端早已支持**（spec/type-system.md §6：`inout` 形参是可写引用；HIR 做「实参必须是可写
// 位置 + 同一次调用不得互为别名（E7002）」；MIR 对 inout 形参豁免"数组只读"写保护）。
// AVR 后端此前把数组形参一律按值拷贝到外部缓冲 ⇒ 被调方写的是副本、调用方看不见（错误语义）。
// task-192 起：**inout 数组形参直传调用方存储地址（零拷贝），写穿指针即写回**；非 inout
// 数组形参保持按值拷贝（既有产物逐字节不变）。**真板未验证 ✗**。

/// **`inout` 写回局部数组**：`fn fill(inout xs: u8[3]) { xs[0]=7; xs[1]=8; xs[2]=9 }`；
/// `let ys=[0,0,0]; fill(inout ys); sum(ys) = 24`（调用方数组被改）。
#[test]
fn semantics_inout_array_writes_back_to_caller() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn fill(inout xs: u8[3]) {\n  xs[0] = 7\n  xs[1] = 8\n  xs[2] = 9\n}\n\
               \n\
               fn main() {\n  let ys: u8[3] = [0, 0, 0]\n  fill(inout ys)\n  state.x = ys[0] as u16 + ys[1] as u16 + ys[2] as u16\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级 inout 数组源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("inout 数组应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(4000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 24, "inout 写回应可见（24）");
}

/// **`inout` 写回 state 数组**：`fill(inout state.a)` 后 `state.a[0] = 7`。
#[test]
fn semantics_inout_array_writes_state_array() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u8 = 0\n  a: u8[3] = [0, 0, 0]\n}\n\
               \n\
               fn fill(inout xs: u8[3]) {\n  xs[0] = 7\n}\n\
               \n\
               fn main() {\n  fill(inout state.a)\n  state.x = state.a[0]\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("state 数组 inout 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(4000).expect("跑完 main");
    assert_eq!(m.data(0x0100).expect("state.x"), 7);
}

/// **`inout` 字面量实参 ⇒ 后端 `E8002` 点名**（必须是可写数组存储）。
/// HIR/MIR 目前都放行字面量（`inout [0,0,0]`），由后端兜底点名 —— 不静默写临时量
/// （写了调用方也看不见，属于"看起来能编、语义悄悄错"）。
#[test]
fn semantics_inout_array_literal_arg_rejected() {
    let src = "state S = {\n  x: u8 = 0\n}\n\
               fn fill(inout xs: u8[3]) {\n  xs[0] = 7\n}\n\
               fn main() {\n  fill(inout [0, 0, 0])\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端目前放行（后端兜底点名）：{ds:?}");
    let e = lower(&lowered.program, &target()).unwrap_err();
    assert!(
        e.iter().any(|d| {
            d.code() == "E8002"
                && (d.message().contains("inout") || d.notes().iter().any(|n| n.contains("inout")))
        }),
        "inout 字面量实参应 E8002 点名：{e:?}"
    );
}

// ═══════════ ㉛ 记录字段写（state/局部记录 `p.a = v`）—— task-195 ═══════════
//
// 约定（来自 task-175）：**记录值 = SRAM 地址**；`state` 记录字段是**内联字节**（常量偏移），
// 局部记录变量是指针槽（值=地址）；记录**形参**按值拷贝 ⇒ 写它的字段只会改副本，必须
// `E8002` 点名（不静默写副本）。字段写只支持 u8/u16 单层标量字段；嵌套记录/记录数组/
// 其它宽度 ⇒ E8002。**真板未验证 ✗**。

/// **state 记录字段写**：`state.p.a = 7`、`state.p.b = 0x1234`，读回求和 = 0x123B。
#[test]
fn semantics_state_record_field_write() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: u8, b: u16 }\n\
               \n\
               state S = {\n  x: u16 = 0\n  p: P = P(a = 1, b = 2)\n}\n\
               \n\
               fn main() {\n  state.p.a = 7\n  state.p.b = 0x1234\n  \
               state.x = state.p.a as u16 + state.p.b\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "spec 级记录字段写源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("state 记录字段写应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 0x123B);
}

/// **局部记录字段写**：`let q: P = P(a=0,b=0); q.a=9; q.b=0x5678;` 读回求和 = 0x5681。
#[test]
fn semantics_local_record_field_write() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: u8, b: u16 }\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn main() {\n  let q: P = P(a = 0, b = 0)\n  q.a = 9\n  q.b = 0x5678\n  \
               state.x = q.a as u16 + q.b\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("局部记录字段写应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let lo = m.data(0x0100).expect("state.x lo");
    let hi = m.data(0x0101).expect("state.x hi");
    assert_eq!(u16::from_le_bytes([lo, hi]), 0x5681);
}

/// **记录形参字段写 ⇒ E8002 点名**（按值拷贝，写副本调用方看不见；不静默）。
#[test]
fn semantics_record_param_field_write_point_named() {
    let src = "type P = { a: u8, b: u16 }\n\
               state S = {\n  x: u16 = 0\n}\n\
               fn f(p: P) {\n  p.a = 1\n}\n\
               fn main() {\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行（后端点名）：{ds:?}");
    let e = lower(&lowered.program, &target()).unwrap_err();
    assert!(
        e.iter().any(|d| {
            d.code() == "E8002"
                && (d.message().contains("记录形参")
                    || d.notes().iter().any(|n| n.contains("按值拷贝")))
        }),
        "记录形参字段写应 E8002 点名：{e:?}"
    );
}

// ═══════════ ㉜ f32 常量折叠 + 取负（task-198；运行时算术仍未实现，E8002 点名） ═══════════
//
// 现状（task-167 边界）：AVR f32 只做值传递/存储。task-198 增补**常量表达式**的 f32 运算：
// host（Rust）f32 = IEEE-754 binary32 round-to-nearest-even（含 NaN/Inf 的宿主语义），编译期
// 折叠成 32 位位模式；**运行时** f32 加/减/乘/除/比较/转换**仍未实现**（没有软浮点运行时，
// E8002 点名，不假装）。**取负**运行时 = 翻转符号位（对全部位型正确，含 ±0/Inf/NaN 的取负）。
// **未做 ✗**：运行时 f32 乘/除、f32→i32（AVR 无 i32）、运行时舍入/非规格化结果（L1b）、
// 非规格化数的运行时运算、乘除运行时、真板。**真板未验证 ✗**。

/// **f32 常量算术对照 host Rust f32**：30 组（符号/零/质数、规格化-非规格化边界、舍入边界
/// 等）编译成位模式，sim 跑后逐组与 host `f32::to_bits()` 比较。
#[test]
fn semantics_f32_const_arith_matches_host() {
    let cases: Vec<(&str, f32)> = vec![
        ("1.5 + 2.25", 1.5f32 + 2.25),
        ("1.0 + 0.0", 1.0f32 + 0.0),
        ("-1.0 + 1.0", -1.0f32 + 1.0),
        ("0.0 + -0.0", 0.0f32 + -0.0),
        ("-0.0 + -0.0", -0.0f32 + -0.0),
        ("3.5 - 1.25", 3.5f32 - 1.25),
        ("1.0 - 1.0", 1.0f32 - 1.0),
        ("-1.0 - 1.0", -1.0f32 - 1.0),
        ("2.0 * 0.5", 2.0f32 * 0.5),
        ("-2.0 * 0.25", -2.0f32 * 0.25),
        ("3.0 / 2.0", 3.0f32 / 2.0),
        ("1.0 / 3.0", 1.0f32 / 3.0),
        ("-1.0 / 4.0", -1.0f32 / 4.0),
        ("16777216.0 + 1.0", 16777216.0f32 + 1.0),
        ("8388608.0 + 1.0", 8388608.0f32 + 1.0),
        ("33554432.0 + 4.0", 33554432.0f32 + 4.0),
        (
            "1.17549435e-38 * 1.0",
            "1.17549435e-38".parse::<f32>().unwrap() * 1.0,
        ),
        (
            "3.4028235e38 + 0.0",
            "3.4028235e38".parse::<f32>().unwrap() + 0.0,
        ),
        ("1.0e-40 * 1.0", 1.0e-40f32 * 1.0),
        ("-1.0e-40 + 0.0", -1.0e-40f32 + 0.0),
        ("0.1 + 0.2", 0.1f32 + 0.2),
        ("1.5 - 2.25", 1.5f32 - 2.25),
        ("-1.5 + 2.25", -1.5f32 + 2.25),
        ("100.0 / 8.0", 100.0f32 / 8.0),
        ("-0.5 - -0.5", -0.5f32 - -0.5),
        ("2.5 * 2.0", 2.5f32 * 2.0),
        ("1.0 + 2.0 + 3.0", 1.0f32 + 2.0 + 3.0),
        ("(1.0 + 2.0) * 3.0", (1.0f32 + 2.0) * 3.0),
        ("-1.0 * -1.0", -1.0f32 * -1.0),
        ("1.0e-38 / 2.0", 1.0e-38f32 / 2.0),
    ];
    let mut src = String::from(
        "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\nstate S = {\n",
    );
    for i in 0..cases.len() {
        src.push_str(&format!("  x{i}: f32 = 0.0\n"));
    }
    src.push_str("}\n\nfn main() {\n");
    for (i, (expr, _)) in cases.iter().enumerate() {
        src.push_str(&format!("  state.x{i} = {expr}\n"));
    }
    src.push_str("  loop { }\n}\n");
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "spec 级 f32 常量算术源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("f32 常量算术应能编（host 折叠）");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(6000).expect("跑完 main");
    for (i, (expr, want)) in cases.iter().enumerate() {
        let at = 0x0100 + 4 * i as u16;
        let b = [
            m.data(at).unwrap(),
            m.data(at + 1).unwrap(),
            m.data(at + 2).unwrap(),
            m.data(at + 3).unwrap(),
        ];
        let got = u32::from_le_bytes(b);
        assert_eq!(
            got,
            want.to_bits(),
            "第 {i} 组 `{expr}`：sim 位模式 0x{got:08X} ≠ host 0x{:08X}",
            want.to_bits()
        );
    }
}

/// **f32 常量比较**（host IEEE，含 ±0 与 NaN 语义）：
/// `3.4 > 2.9` true、`0.0 == -0.0` true、`-0.0 < 0.0` false、`1.0/0.0 > 1.0e38` true（Inf）、
/// `(0.0/0.0) == (0.0/0.0)` false（NaN）。
#[test]
fn semantics_f32_const_compare_matches_host() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: bool = false\n  b: bool = false\n  c: bool = false\n  d: bool = false\n  e: bool = false\n}\n\
               \n\
               fn main() {\n  state.a = (3.4 > 2.9)\n  state.b = (0.0 == -0.0)\n  \
               state.c = (-0.0 < 0.0)\n  state.d = (1.0 / 0.0 > 1.0e38)\n  \
               state.e = ((0.0 / 0.0) == (0.0 / 0.0))\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("f32 常量比较应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let get = |i: u16| m.data(0x0100 + i).unwrap();
    assert_eq!(
        [get(0), get(1), get(2), get(3), get(4)],
        [1, 1, 0, 1, 0],
        "常量比较应匹配 host IEEE 语义（3.4>2.9、+0==-0、-0<0 假、Inf、NaN!=NaN）"
    );
    let (a, b) = (std::hint::black_box(3.4f32), std::hint::black_box(2.9f32));
    assert!(a > b);
    let (z, nz) = (std::hint::black_box(0.0f32), std::hint::black_box(-0.0f32));
    assert!(z == nz, "+0 == -0");
    assert!(
        !matches!(nz.partial_cmp(&z), Some(std::cmp::Ordering::Less)),
        "-0 < +0 为假"
    );
    let (inf, big) = (
        std::hint::black_box(1.0f32) / std::hint::black_box(0.0f32),
        std::hint::black_box(1.0e38f32),
    );
    assert!(inf > big, "Inf > 1e38");
    let nan = std::hint::black_box(0.0f32) / std::hint::black_box(0.0f32);
    assert!(!(nan == nan), "NaN != NaN");
}

/// **f32 常量 → u32（截断向零）**：`2.7 ⇒ 2`、`0.5 ⇒ 0`、`3.0 ⇒ 3`。
#[test]
fn semantics_f32_const_cast_u32() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: u32 = 0\n  b: u32 = 0\n  c: u32 = 0\n}\n\
               \n\
               fn main() {\n  state.a = 2.7 as u32\n  state.b = 0.5 as u32\n  state.c = 3.0 as u32\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("f32→u32 常量转换应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let word = |at: u16| {
        let b = [
            m.data(at).unwrap(),
            m.data(at + 1).unwrap(),
            m.data(at + 2).unwrap(),
            m.data(at + 3).unwrap(),
        ];
        u32::from_le_bytes(b)
    };
    assert_eq!((word(0x0100), word(0x0104), word(0x0108)), (2, 0, 3));
    assert_eq!(2.7f32 as u32, 2);
    assert_eq!(0.5f32 as u32, 0);
}

/// **运行时 f32 取负**：`fn neg(v: f32) -> f32 { -v }`；`neg(1.5) = -1.5`、
/// `neg(-0.0)` 符号位为 1（位模式 0x80000000）。
#[test]
fn semantics_f32_neg_runtime_sign_flip() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: f32 = 0.0\n  b: f32 = 0.0\n}\n\
               \n\
               fn neg(v: f32) -> f32 {\n  -v\n}\n\
               \n\
               fn main() {\n  state.a = neg(1.5)\n  state.b = neg(0.0)\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("运行时 f32 取负应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3000).expect("跑完 main");
    let word = |at: u16| {
        let b = [
            m.data(at).unwrap(),
            m.data(at + 1).unwrap(),
            m.data(at + 2).unwrap(),
            m.data(at + 3).unwrap(),
        ];
        u32::from_le_bytes(b)
    };
    assert_eq!(word(0x0100), (-1.5f32).to_bits());
    assert_eq!(word(0x0104), (-0.0f32).to_bits());
}

/// **运行时 f32 加/减自 task-205 起已实现（L1a 软浮点助手）**；运行时比较与 `f32→u32`
/// 自 task-200 起已实现
/// （见下面 ㉝）。
#[test]
fn semantics_f32_runtime_ops_point_named() {
    // ① 运行时加法：task-205 L1a 起**能编**（语义由上面的真跑用例覆盖）
    let src = "state S = {\n  x: u32 = 0\n}\n\
               fn addf(a: f32, b: f32) -> f32 {\n  a + b\n}\n\
               fn main() {\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    lower(&lowered.program, &target()).expect("运行时 f32 加法应能编（L1a）");
    // 乘法（task-219d）**也能编**（语义由 `semantics_f32_mul_*` 真跑覆盖）
    let src = "fn mulf(a: f32, b: f32) -> f32 {\n  a * b\n}\nfn main() {\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    lower(&lowered.program, &target()).expect("运行时 f32 乘法应能编（task-219d 软浮点助手）");
    // **除法（task-219e）也能编**（语义由 `semantics_f32_div_matches_host` 真跑覆盖）
    let src = "fn divf(a: f32, b: f32) -> f32 {\n  a / b\n}\nfn main() {\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    lower(&lowered.program, &target()).expect("运行时 f32 除法应能编（task-219e）");
    // ② 运行时比较（task-200 A）现在**能编**（不再 E8002）；语义由
    //    `semantics_f32_runtime_compare_matches_host` 真跑覆盖。
    let src = "fn cmpf(a: f32, b: f32) {\n  if a > b {\n  }\n}\n\
               fn main() {\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    lower(&lowered.program, &target()).expect("运行时 f32 比较应能编（task-200）");
}

// ═══════════ ㉝ 运行时 f32 比较 + f32→u32 截断（task-200 A+C） ═══════════
//
// **A**：IEEE 顺序键（非负 `bits ^ 0x8000_0000`、负数 `~bits`）→ u32 无符号比较（CP/CPC 链）；
// 非 NaN 全覆盖（±0 特判相等、Inf、非规格化）；**NaN 按 IEEE 语义**（`==`/`<`/`<=`/`>`/`>=`
// 全 false、`!=` true —— 比"E8002 点名"更强，不静默按位比较）。
// **C**：运行时 `f32→u32` 向零截断；负（非 -0）/Inf/NaN/≥2^32 ⇒ `RJMP .` 自旋 trap 近似
// （可观测停机；AVR 无异常）。
// **未做 ✗**：运行时加/减/乘/除（task-201）、f32→i32（AVR 无 i32）、舍入、真板。**真板 ✗**。

fn run_simple(src: &str) -> Machine {
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "前端应放行：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(4000).expect("跑完 main");
    m
}

fn run_f32_program(src: &str) -> Machine {
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "前端应放行：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = match lower(&lowered.program, &target()) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("DEBUG SRC:\n{src}");
            panic!("应能编: {e:?}");
        }
    };
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(20000).expect("跑完 main");
    m
}

/// **运行时 f32 比较 ≥12 组对照 host**：`fn lt(a,b,i)` 等把 `if a<b` 的 0/1 写进
/// `state.rs[i]`（数组运行期下标写，task-183），所有比较都在**函数形参**上做（运行期值）。
#[test]
fn semantics_f32_runtime_compare_matches_host() {
    let mut src = String::from(
        "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\nstate S = {\n  rs: u8[32] = 0\n}\n\n",
    );
    for (name, op) in [
        ("c_lt", "<"),
        ("c_le", "<="),
        ("c_gt", ">"),
        ("c_ge", ">="),
        ("c_eq", "=="),
        ("c_ne", "!="),
    ] {
        src.push_str(&format!(
            "fn {name}(a: f32, b: f32, i: u8) {{\n  if a {op} b {{\n    state.rs[i] = 1\n  }} else {{\n    state.rs[i] = 0\n  }}\n}}\n\n"
        ));
    }
    // host 期望值用 black_box 包一下（否则 clippy 会把 NaN 自比较/常量顺序比较当 lint）
    let nan = std::hint::black_box(f32::NAN);
    let one = std::hint::black_box(1.0f32);
    let inf = std::hint::black_box(f32::INFINITY);
    let ninf = std::hint::black_box(f32::NEG_INFINITY);
    let min = std::hint::black_box(f32::MIN);
    // (op, a 源, b 源, host 期望)
    let cases: Vec<(&str, &str, &str, bool)> = vec![
        ("c_lt", "1.5", "2.0", 1.5f32 < 2.0),
        ("c_le", "2.0", "2.0", 2.0f32 <= 2.0),
        ("c_gt", "3.4", "2.9", 3.4f32 > 2.9),
        ("c_ge", "-1.0", "0.0", -1.0f32 >= 0.0),
        ("c_eq", "0.0", "-0.0", 0.0f32 == -0.0),
        ("c_ne", "0.0", "-0.0", 0.0f32 != -0.0),
        // Inf / -Inf / f32::MIN（最大有限负数）
        ("c_lt", "1.0", "1.0 / 0.0", 1.0f32 < inf),
        ("c_lt", "-1.0 / 0.0", "0.0", ninf < 0.0),
        ("c_lt", "-3.4028235e38", "0.0", min < 0.0),
        ("c_eq", "1.0 / 0.0", "1.0 / 0.0", inf == inf),
        ("c_lt", "1.0 / 0.0", "1.0 / 0.0", inf < inf),
        // 非规格化数
        ("c_lt", "1.0e-40", "1.0e-39", 1.0e-40f32 < 1.0e-39f32),
        ("c_gt", "1.0e-39", "1.0e-40", 1.0e-39f32 > 1.0e-40f32),
        // -0 与 +0 的顺序比较（IEEE：相等 ⇒ 既非 < 也非 >）
        ("c_lt", "-0.0", "0.0", -0.0f32 < 0.0),
        ("c_gt", "-0.0", "0.0", -0.0f32 > 0.0),
        // NaN（IEEE：只有 != 真）
        ("c_eq", "0.0 / 0.0", "0.0 / 0.0", nan == nan),
        ("c_ne", "0.0 / 0.0", "1.0", nan != one),
        ("c_lt", "0.0 / 0.0", "1.0", nan < one),
        ("c_le", "0.0 / 0.0", "1.0", nan <= one),
        ("c_gt", "0.0 / 0.0", "1.0", nan > one),
        ("c_ge", "0.0 / 0.0", "1.0", nan >= one),
    ];
    src.push_str("fn main() {\n");
    for (i, (f, a, b, _)) in cases.iter().enumerate() {
        src.push_str(&format!("  {f}({a}, {b}, {i})\n"));
    }
    src.push_str("  loop { }\n}\n");
    let m = run_f32_program(&src);
    for (i, (f, a, b, want)) in cases.iter().enumerate() {
        let got = m.data(0x0100 + i as u16).unwrap();
        assert_eq!(
            got,
            u8::from(*want),
            "第 {i} 组 `{f}({a}, {b})`：sim {got} ≠ host {}",
            u8::from(*want)
        );
    }
    // 值位置比较也走同一实现：`state.flag = (x == y)`（**形参名不要与 state 字段同名**：
    // AVR 后端 `slots` 以名字为键，同名会覆盖 —— 已知边界，测试用不同名字）。
    let src = "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\n\
               state S = {\n  flag: bool = false\n}\n\n\
               fn eqv(x: f32, y: f32) {\n  state.flag = (x == y)\n}\n\n\
               fn main() {\n  eqv(0.0, -0.0)\n  loop { }\n}\n";
    let m = run_f32_program(src);
    assert_eq!(m.data(0x0100).unwrap(), 1, "值位置 `+0 == -0` 应为真");
}

/// **运行时 `f32 → u32` 截断 ≥8 组对照 host**（非负有限；向零截断）。
#[test]
fn semantics_f32_runtime_to_u32_matches_host() {
    let cases: Vec<(&str, u32)> = vec![
        ("2.7", 2.7f32 as u32),
        ("0.5", 0.5f32 as u32),
        ("3.0", 3.0f32 as u32),
        ("1.0e9", 1.0e9f32 as u32),
        ("16777216.0", 16777216.0f32 as u32),
        ("3.0e9", 3.0e9f32 as u32),
        ("1.0e-40", 1.0e-40f32 as u32),
        ("-0.0", (-0.0f32) as u32),
        ("0.0", 0.0f32 as u32),
    ];
    let mut src = String::from(
        "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\nstate S = {\n",
    );
    for i in 0..cases.len() {
        src.push_str(&format!("  c{i}: u32 = 0\n"));
    }
    src.push_str("}\n\nfn conv(v: f32) -> u32 {\n  v as u32\n}\n\nfn main() {\n");
    for (i, (v, _)) in cases.iter().enumerate() {
        src.push_str(&format!("  state.c{i} = conv({v})\n"));
    }
    src.push_str("  loop { }\n}\n");
    let m = run_f32_program(&src);
    for (i, (v, want)) in cases.iter().enumerate() {
        let at = 0x0100 + 4 * i as u16;
        let got = u32::from_le_bytes([
            m.data(at).unwrap(),
            m.data(at + 1).unwrap(),
            m.data(at + 2).unwrap(),
            m.data(at + 3).unwrap(),
        ]);
        assert_eq!(got, *want, "`{v} as u32`：sim {got} ≠ host {want}");
    }
}

/// **越界行为明确**：负（非 -0）/Inf/NaN/≥2^32 ⇒ **运行期 `RJMP .` 自旋 trap**（可观测停机，
/// 不静默给错值）；用 `state.ok` 证明 trap 后代码没继续执行。
#[test]
fn semantics_f32_to_u32_out_of_range_traps() {
    for bad in ["5.0e9", "-2.7", "1.0 / 0.0", "0.0 / 0.0"] {
        let src = format!(
            "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\n\
             state S = {{\n  c: u32 = 0\n  ok: u8 = 0\n}}\n\n\
             fn conv(v: f32) -> u32 {{\n  v as u32\n}}\n\n\
             fn main() {{\n  state.c = conv({bad})\n  state.ok = 1\n  loop {{ }}\n}}\n"
        );
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
        assert!(ds.is_empty(), "前端应放行：{ds:?}");
        let image = lower(&lowered.program, &target()).expect("越界转换应能编（运行期 trap）");
        let mut m = Machine::new(&image.code).expect("装载");
        // 跑够周期：trap 会 `RJMP .` 自旋，ok 不会被置 1。
        m.run_for_cycles(20000).expect("跑");
        assert_eq!(
            m.data(0x0104).unwrap(),
            0,
            "`{bad} as u32` 应运行期 trap（state.ok 仍为 0）"
        );
    }
}

// ═══════════ ㉞ AVR `slots` 同名覆盖（task-203）═══════════
//
// 现状 bug：`Cg.slots` 以**名字**为键，`state` 字段与函数形参/局部同名时互相覆盖。
// 修复后：`state` 字段独立 `state_slots` 命名空间；形参/局部仍按函数作用域（函数 lowering
// 前清空/结束后恢复）⇒ 同名互不干扰。**真板未验证 ✗**。

/// **复现红**：`fn g(n: u8) { state.n = n }` —— 函数内 `state.n` 之前解析成形参槽。
#[test]
fn semantics_slots_state_vs_param_same_name() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 5\n}\n\
               \n\
               fn g(n: u8) {\n  state.n = n\n}\n\
               \n\
               fn main() {\n  g(7)\n  loop { }\n}\n";
    let m = run_simple(src);
    assert_eq!(
        m.data(0x0100).unwrap(),
        7,
        "`state.n` 与形参 `n` 同名应互不干扰"
    );
}

/// **复现红（局部同名）**：`fn h() { let n = 9; state.n = n }`。
#[test]
fn semantics_slots_state_vs_local_same_name() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  n: u8 = 5\n}\n\
               \n\
               fn h() {\n  let n: u8 = 9\n  state.n = n\n}\n\
               \n\
               fn main() {\n  h()\n  loop { }\n}\n";
    let m = run_simple(src);
    assert_eq!(
        m.data(0x0100).unwrap(),
        9,
        "`state.n` 与局部 `n` 同名应互不干扰"
    );
}

/// **数组形参名与 state 数组字段同名**：函数内 `state.buf` 仍指向全局 state 数组。
#[test]
fn semantics_slots_array_param_shadows_state_array_name() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  buf: u8[3] = [1, 2, 3]\n  x: u8 = 0\n}\n\
               \n\
               fn f(buf: u8[3]) -> u8 {\n  buf[0] + state.buf[0]\n}\n\
               \n\
               fn main() {\n  state.x = f([10, 20, 30])\n  loop { }\n}\n";
    let m = run_simple(src);
    assert_eq!(
        m.data(0x0103).unwrap(),
        11,
        "`state.buf[0]` 不能解析成形参指针槽"
    );
}

/// **记录形参名与 state 记录字段同名**：函数内 `state.p` 仍指向全局 state 记录。
#[test]
fn semantics_slots_record_param_shadows_state_record_name() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: u8, b: u16 }\n\
               \n\
               state S = {\n  p: P = P(a = 1, b = 2)\n  x: u8 = 0\n}\n\
               \n\
               fn f(p: P) -> u8 {\n  p.a + state.p.a\n}\n\
               \n\
               fn main() {\n  state.x = f(P(a = 10, b = 20))\n  loop { }\n}\n";
    let m = run_simple(src);
    assert_eq!(
        m.data(0x0104).unwrap(),
        11,
        "`state.p.a` 不能解析成形参指针槽"
    );
}

/// **两个函数各自局部同名**：互不干扰（函数作用域 restore）。
#[test]
fn semantics_slots_locals_same_name_in_different_functions() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u8 = 0\n  y: u8 = 0\n}\n\
               \n\
               fn a() {\n  let t: u8 = 1\n  state.x = t\n}\n\
               \n\
               fn b() {\n  let t: u8 = 2\n  state.y = t\n}\n\
               \n\
               fn main() {\n  a()\n  b()\n  loop { }\n}\n";
    let m = run_simple(src);
    assert_eq!(m.data(0x0100).unwrap(), 1);
    assert_eq!(m.data(0x0101).unwrap(), 2);
}

// ═══════════ ㊱ 帧区/竞技场"不重叠"正例（task-215 B 的 sim 对照组） ═══════════
//
// task-215 B（Lead 落地）在 `lib.rs` 用户函数发射后加了一条 `next_slot > record_hi ⇒ E8002`
// 的相遇检查；那条 e2e 证明**重叠会报错**。这里补**反方向对照组**：记录形参/数组实参 +
// 跨 CALL 活跃局部，帧区与 `RAMEND−64` 向下分配的外部缓冲竞技场**不相遇**时，
// 程序必须真跑出正确结果（否则"检查"可能把合法程序也挡掉）。**真板未验证 ✗**。

/// **记录值形参 + 跨 CALL 活跃局部**：`let t` 在 CALL 前活跃、CALL 后仍要用 ⇒ 走
/// task-212 的"全局唯一帧"路径；记录形参 `p` 走外部缓冲竞技场。两者都在预算内 ⇒ 真跑 103。
#[test]
fn semantics_arena_not_colliding_with_record_param_and_locals() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: u8, b: u16 }\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn sum(p: P) -> u16 {\n  let t: u16 = 100\n  p.a as u16 + p.b + t\n}\n\
               \n\
               fn main() {\n  state.x = sum(P(a = 1, b = 2))\n  loop { }\n}\n";
    let m = run_simple(src);
    assert_eq!(
        u16_at(&m, 0x0100),
        103,
        "`sum` 应返回 1 + 2 + 100（记录形参 + 局部）"
    );
}

/// **两个记录形参 + 数组实参 + 局部**：外部缓冲竞技场里同时有记录形参拷贝与数组实参缓冲，
/// 帧区（`u: u16` 等）仍在低地址、两者不相遇 ⇒ 真跑 1005。
#[test]
fn semantics_arena_not_colliding_with_two_records_and_array() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: u8, b: u16 }\n\
               \n\
               state S = {\n  x: u16 = 0\n}\n\
               \n\
               fn f(p: P, q: P) -> u16 {\n  let u: u16 = 1000\n  p.a as u16 + q.b + u\n}\n\
               \n\
               fn main() {\n  state.x = f(P(a = 1, b = 2), P(a = 3, b = 4))\n  loop { }\n}\n";
    let m = run_simple(src);
    assert_eq!(
        u16_at(&m, 0x0100),
        1005,
        "`f` 应返回 1 + 4 + 1000（两记录形参 + 局部）"
    );
}

// ═══════════ ㉟ 运行时 f32 加/减 L1a（task-205：软浮点助手 + G/R/S + RNE） ═══════════
//
// 合成助手 `__zl_f32_add`/`__zl_f32_sub`（MIR 合成，复用 u32 codegen；保留名 `__zl_*`）：
// IEEE-754 binary32、**正常数 + ±0 + Inf/NaN 策略 + RNE**；上溢 ⇒ ±Inf；**非规格化结果 ⇒
// `RJMP .` trap**（L1a ✗）；非 0 非规格化输入同样 trap（L1a ✗）；乘/除/`f32→i32` 仍 E8002。
// NaN 统一 canonical `0x7FC00000`（payload/signaling ✗）。**真板未验证 ✗**。
//
// 真跑对照 host Rust f32（`to_bits`）；NaN 只比较 canonical 位模式。

fn f32_sim_addsub(cases: &[(&str, &str, &str, u32)]) -> Machine {
    let mut src = String::from(
        "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\nstate S = {\n",
    );
    for i in 0..cases.len() {
        src.push_str(&format!("  x{i}: f32 = 0.0\n"));
    }
    src.push_str("}\n\nfn addf(a: f32, b: f32) -> f32 {\n  a + b\n}\n\nfn subf(a: f32, b: f32) -> f32 {\n  a - b\n}\n\nfn main() {\n");
    for (i, (op, a, b, _)) in cases.iter().enumerate() {
        let f = if *op == "sub" { "subf" } else { "addf" };
        src.push_str(&format!("  state.x{i} = {f}({a}, {b})\n"));
    }
    src.push_str("  loop { }\n}\n");
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "前端应放行：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("运行时 f32 加/减应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(2_000_000).expect("跑完 main");
    m
}

#[test]
fn semantics_f32_runtime_add_sub_l1a_matches_host() {
    let inf = f32::INFINITY;
    let nan = f32::NAN;
    // (op, a 源, b 源, host 结果位模式；NaN 统一用 canonical)
    let host = |v: f32| if v.is_nan() { 0x7FC0_0000 } else { v.to_bits() };
    let cases: Vec<(&str, &str, &str, u32)> = vec![
        ("add", "1.5", "2.25", host(1.5 + 2.25)),
        ("add", "0.1", "0.2", host(0.1 + 0.2)),
        // RNE tie：2^24 + 1 → 2^24（尾数最低位为偶）
        ("add", "16777216.0", "1.0", host(16777216.0 + 1.0)),
        ("add", "16777216.0", "3.0", host(16777216.0 + 3.0)),
        ("add", "1.0", "5.9604645e-8", host(1.0 + 5.9604645e-8)),
        ("add", "1.0", "1.7881393e-7", host(1.0 + 1.7881393e-7)),
        // guard=1、round=0、sticky=1：RNE 必须进 1（丢掉 sticky 就会错）
        (
            "add",
            "1.0",
            "6.0535967e-8",
            host(1.0 + "6.0535967e-8".parse::<f32>().unwrap()),
        ),
        ("add", "1.0", "1.0e-8", host(1.0 + 1.0e-8)),
        ("sub", "1.0", "1.0e-8", host(1.0 - 1.0e-8)),
        // ±0 规则
        ("add", "0.0", "-0.0", host(0.0 + -0.0)),
        ("add", "-0.0", "-0.0", host(-0.0 + -0.0)),
        ("add", "1.0", "-1.0", host(1.0 + -1.0)),
        ("sub", "1.0", "1.0", host(1.0 - 1.0)),
        ("sub", "-0.0", "0.0", host(-0.0 - 0.0)),
        ("sub", "0.0", "-0.0", host(0.0 - -0.0)),
        ("sub", "1.0", "0.5", host(1.0 - 0.5)),
        ("add", "-1.5", "2.25", host(-1.5 + 2.25)),
        // 大数/上溢
        ("add", "1.0e38", "1.0e38", host(1.0e38 + 1.0e38)),
        (
            "add",
            "3.4028235e38",
            "3.4028235e38",
            host(3.4028235e38 + 3.4028235e38),
        ),
        (
            "add",
            "-3.4028235e38",
            "-3.4028235e38",
            host(-3.4028235e38 + -3.4028235e38),
        ),
        (
            "add",
            "3.4028235e38",
            "-3.4028235e38",
            host(3.4028235e38 + -3.4028235e38),
        ),
        // 非规格化输入直通（另一个操作数 0；不走 L1b）
        ("add", "1.0e-40", "0.0", host(1.0e-40 + 0.0)),
        ("sub", "-1.0e-40", "0.0", host(-1.0e-40 - 0.0)),
        // Inf
        ("add", "1.0 / 0.0", "1.0", host(inf + 1.0)),
        ("add", "-1.0 / 0.0", "-1.0", host(-inf + -1.0)),
        ("add", "1.0 / 0.0", "1.0 / 0.0", host(inf + inf)),
        ("sub", "1.0 / 0.0", "-1.0 / 0.0", host(inf - -inf)),
        ("add", "1.0 / 0.0", "-1.0 / 0.0", host(inf + -inf)),
        ("sub", "1.0 / 0.0", "1.0 / 0.0", host(inf - inf)),
        // NaN（canonical quiet NaN）
        ("add", "0.0 / 0.0", "1.0", host(nan + 1.0)),
        ("add", "1.0", "0.0 / 0.0", host(1.0 + nan)),
        ("sub", "0.0 / 0.0", "0.0 / 0.0", host(nan - nan)),
        ("add", "0.0 / 0.0", "1.0 / 0.0", host(nan + inf)),
        // 减法专项
        ("sub", "0.5", "0.25", host(0.5 - 0.25)),
        ("sub", "-0.5", "0.25", host(-0.5 - 0.25)),
        ("sub", "1.0e38", "1.0e38", host(1.0e38 - 1.0e38)),
        ("sub", "3.4028235e38", "1.0e38", host(3.4028235e38 - 1.0e38)),
        ("sub", "1.0 / 0.0", "1.0", host(inf - 1.0)),
        ("sub", "-1.0 / 0.0", "1.0 / 0.0", host(-inf - inf)),
    ];
    let m = f32_sim_addsub(&cases);
    for (i, (op, a, b, want)) in cases.iter().enumerate() {
        let at = 0x0100 + 4 * i as u16;
        let got = u32::from_le_bytes([
            m.data(at).unwrap(),
            m.data(at + 1).unwrap(),
            m.data(at + 2).unwrap(),
            m.data(at + 3).unwrap(),
        ]);
        assert_eq!(
            got, *want,
            "第 {i} 组 `{op}({a}, {b})`：sim 0x{got:08X} ≠ host 0x{want:08X}"
        );
    }
}

/// **嵌套 3 层 / state 字段 / 局部变量 / 记录字段作操作数**（同一助手路径）。
#[test]
fn semantics_f32_runtime_add_composition() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               type P = { a: f32, b: u16 }\n\
               \n\
               state S = {\n  x: f32 = 0.0\n  y: f32 = 1.5\n  p: P = P(a = 2.25, b = 0)\n}\n\
               \n\
               fn addf(a: f32, b: f32) -> f32 {\n  a + b\n}\n\
               \n\
               fn main() {\n  state.x = addf(addf(state.y, state.p.a), 0.25)\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "前端应放行：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("嵌套 f32 加法应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(500_000).expect("跑完 main");
    let got = u32::from_le_bytes([
        m.data(0x0100).unwrap(),
        m.data(0x0101).unwrap(),
        m.data(0x0102).unwrap(),
        m.data(0x0103).unwrap(),
    ]);
    let want = (1.5f32 + 2.25 + 0.25).to_bits();
    assert_eq!(got, want, "嵌套/state/局部/记录字段操作数应 = 4.0");
}
/// **task-205 实测数字**（打印，不断言硬阈值）：运行时 f32 加的
/// **flash 增量 / SRAM 高水位增量 / sim 周期增量**（与"只写常量"的基线程序对照）。
#[test]
fn semantics_f32_l1a_measure_size_sram_cycles() {
    fn lit_src(with_addf: bool, rhs: &str) -> String {
        let helper = if with_addf {
            "fn addf(a: f32, b: f32) -> f32 {\n  a + b\n}\n"
        } else {
            ""
        };
        format!(
            "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\
             state S = {{\n  z: f32 = 0.0\n  ok: u8 = 0\n}}\n\
             {helper}\
             fn main() {{\n  state.z = {rhs}\n  state.ok = 1\n  loop {{ }}\n}}\n"
        )
    }
    fn compile_run(src: &str) -> (Vec<u16>, u64) {
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
        assert!(ds.is_empty(), "{ds:?}");
        let image = lower(&lowered.program, &target()).expect("应能编");
        let words: Vec<u16> = image
            .code
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let mut m = Machine::new(&image.code).expect("装载");
        for _ in 0..500_000 {
            if m.data(0x0104).unwrap() == 1 {
                break;
            }
            m.step().expect("步进");
        }
        (words, m.cycles())
    }
    fn max_direct_addr(words: &[u16]) -> u16 {
        let mut max = 0u16;
        for i in 0..words.len().saturating_sub(1) {
            let w = words[i];
            // LDS 0x9000 族 / STS 0x9200 族：第二字是数据地址
            let op = w & 0xFE0F;
            if op == 0x9000 || op == 0x9200 {
                max = max.max(words[i + 1]);
            }
        }
        max
    }
    let (base_words, base_cycles) = compile_run(&lit_src(false, "1.5"));
    let (add_words, add_cycles) = compile_run(&lit_src(true, "addf(1.5, 2.25)"));
    let baseline_flash = base_words.len() * 2;
    let add_flash = add_words.len() * 2;
    let base_sram = max_direct_addr(&base_words);
    let add_sram = max_direct_addr(&add_words);
    eprintln!(
        "MEASURE flash: baseline={baseline_flash}B add={add_flash}B delta={}B; \
         SRAM 高水位: baseline=0x{base_sram:04X} add=0x{add_sram:04X} delta={}B; \
         cycles: baseline={base_cycles} add={add_cycles} delta={}",
        add_flash as i64 - baseline_flash as i64,
        add_sram as i64 - base_sram as i64,
        add_cycles as i64 - base_cycles as i64
    );
    assert!(
        add_flash > baseline_flash + 3_000,
        "助手 flash 增量应显著（实测见打印）"
    );
    assert!(add_sram > base_sram, "助手会抬高 SRAM 高水位（实测见打印）");
    assert!(
        add_cycles > base_cycles + 100,
        "一次软浮点加应明显慢于常量写（实测见打印）"
    );
}

// ═══════════ ㊱ 记录 f32 字段作操作数（task-208 A：根因 = 助手调用 ABI 寄存器映射 bug） ═══════════
//
// 根因（已修）：`emit_f32_helper_call` 把第一个 u32 实参装进了求值器 ACC（r24,r25,**r26,r27**），
// 而 AVR273 u32 形参 ABI 是 r24,r25,**r22,r23**。函数体内 r22/r23 恰好残留入口参数高字节
// ⇒ 旧 L1a 用例"碰巧对"；main/直接表达式里 r22/r23 是被别的值污染 ⇒ 记录 f32 字段
// /state f32 字段直接做操作数时结果错（task-205 报告里"记录字段异常"的真实原因；
// `record_layout`（f32 对齐 4/宽度 4）与 `Field` 读（4 字节 LD Z+）本身是对的）。
// 修复：A 装 ABI 寄存器 + 调用后把 ABI 返回高字节 r22/r23 归一化回 ACC。
// **真板未验证 ✗**。

#[test]
fn semantics_f32_record_field_operands() {
    let cases: &[(&str, &str)] = &[
        // (表达式, 期望值表达式)
        ("addf(1.5, state.p.a)", "1.5f32 + 2.25"),
        ("addf(state.p.a, 1.5)", "2.25f32 + 1.5"),
        ("subf(state.p.a, 1.5)", "2.25f32 - 1.5"),
        ("subf(1.5, state.p.a)", "1.5f32 - 2.25"),
        ("addf(r.a, 0.5)", "2.25f32 + 0.5"),
        ("subf(r.a, state.p.a)", "2.25f32 - 2.25"),
    ];
    for (i, (expr, want_expr)) in cases.iter().enumerate() {
        let src = format!(
            "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\
             type P = {{ a: f32, b: u16 }}\n\
             state S = {{\n  x: f32 = 0.0\n  p: P = P(a = 2.25, b = 0)\n}}\n\
             fn addf(a: f32, b: f32) -> f32 {{\n  a + b\n}}\n\
             fn subf(a: f32, b: f32) -> f32 {{\n  a - b\n}}\n\
             fn main() {{\n  let r: P = P(a = 2.25, b = 0)\n  state.x = {expr}\n  loop {{ }}\n}}\n"
        );
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
        assert!(ds.is_empty(), "前端应放行：{ds:?}");
        let image = lower(&lowered.program, &target()).expect("记录 f32 字段操作数应能编");
        let mut m = Machine::new(&image.code).expect("装载");
        m.run_for_cycles(2_000_000).expect("跑完 main");
        let got = u32::from_le_bytes([
            m.data(0x0100).unwrap(),
            m.data(0x0101).unwrap(),
            m.data(0x0102).unwrap(),
            m.data(0x0103).unwrap(),
        ]);
        let want = match i {
            0 => (1.5f32 + 2.25).to_bits(),
            1 => (2.25f32 + 1.5).to_bits(),
            2 => (2.25f32 - 1.5).to_bits(),
            3 => (1.5f32 - 2.25).to_bits(),
            4 => (2.25f32 + 0.5).to_bits(),
            _ => (2.25f32 - 2.25).to_bits(),
        };
        let _ = want_expr;
        assert_eq!(got, want, "记录 f32 字段操作数第 {i} 组 `{expr}`");
    }
    // 记录 f32 字段**读**本身（无运算）也独立钉一次：state / 局部
    for body in [
        "state.x = state.p.a",
        "let r: P = P(a = 2.25, b = 0)\n  state.x = r.a",
    ] {
        let src = format!(
            "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\
             type P = {{ a: f32, b: u16 }}\n\
             state S = {{\n  x: f32 = 0.0\n  p: P = P(a = 2.25, b = 0)\n}}\n\
             fn main() {{\n  {body}\n  loop {{ }}\n}}\n"
        );
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
        assert!(ds.is_empty(), "前端应放行：{ds:?}");
        let image = lower(&lowered.program, &target()).expect("记录 f32 字段读应能编");
        let mut m = Machine::new(&image.code).expect("装载");
        m.run_for_cycles(500_000).expect("跑完 main");
        let got = u32::from_le_bytes([
            m.data(0x0100).unwrap(),
            m.data(0x0101).unwrap(),
            m.data(0x0102).unwrap(),
            m.data(0x0103).unwrap(),
        ]);
        assert_eq!(got, 2.25f32.to_bits(), "记录 f32 字段读：`{body}`");
    }
}

/// **直接表达式位置**的运行时 f32 加减（task-208 A 的 ABI 回归钉）：
/// `state.p.a + 1.5` / `state.y + 1.5` 等**不再依赖函数入口残留的 r22/r23**。
#[test]
fn semantics_f32_direct_binop_field_operands() {
    let cases: &[(&str, f32)] = &[
        ("state.p.a + 1.5", 2.25f32 + 1.5),
        ("1.5 + state.p.a", 1.5f32 + 2.25),
        ("state.p.a - 1.5", 2.25f32 - 1.5),
        ("state.y + 1.5", 2.25f32 + 1.5),
        ("1.5 + state.y", 1.5f32 + 2.25),
        ("state.y - 2.0", 2.25f32 - 2.0),
    ];
    for (i, (body, want)) in cases.iter().enumerate() {
        let src = format!(
            "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\
             type P = {{ a: f32, b: u16 }}\n\
             state S = {{\n  x: f32 = 0.0\n  y: f32 = 2.25\n  p: P = P(a = 2.25, b = 0)\n}}\n\
             fn main() {{\n  state.x = {body}\n  loop {{ }}\n}}\n"
        );
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
        assert!(ds.is_empty(), "前端应放行：{ds:?}");
        let image = lower(&lowered.program, &target()).expect("直接表达式 f32 加减应能编");
        let mut m = Machine::new(&image.code).expect("装载");
        m.run_for_cycles(2_000_000).expect("跑完 main");
        let got = u32::from_le_bytes([
            m.data(0x0100).unwrap(),
            m.data(0x0101).unwrap(),
            m.data(0x0102).unwrap(),
            m.data(0x0103).unwrap(),
        ]);
        assert_eq!(got, want.to_bits(), "直接表达式第 {i} 组 `{body}`");
    }
}

// ═══════════ ㊲ 【已知 bug，未修】AVR 调用帧槽重叠：callee 形参槽覆盖 caller 局部 ═══════════
//
// task-210 调查（**只交复现/根因，修复未做 ✗**）。数值证据（`lower` 临时代码插桩，
// 源码 `let z: f32 = 0.25; state.x = addf(addf(1.5,2.25), z)`，state x/y 占 0x0100..0x0107）：
//   · `addf` 在 main **之前** lowering：`save_next=0x0108`，frame 0x0108..0x0117
//     （形参 a 槽 = 0x0108..0x010B、b 槽 = 0x010C..0x010F，…）；
//   · `main` 随后 lowering：`let z` 也被分到 **0x0108..0x010B**（与 addf 形参 a 槽重合），
//     main end next_slot=0x010C；
//   · `__zl_f32_add`（f32 助手）frame 0x010C..0x016B、`__zl_f32_sub` 0x010C..0x0113
//     （助手之间也互相重叠；顺序调用侥幸无事）。
// 运行时内层 `addf(1.5,2.25)` 把形参 a=1.5 写进 0x0108 ⇒ 覆盖 caller 的 z（0.25 → 1.5）
// ⇒ `addf(addf(...), z)` 得 **5.25**（应 4.0）。与 f32 无关；任何"局部跨 CALL 活跃"都可能中招。
// 修复方向（报告给取舍）：①按调用图深度分帧区（depth*FRAME_MAX，需量帧大小/上限）；
// ②全局唯一帧（main 先 lowering + 不恢复帧游标；改代码布局/地址、SRAM 用量变）；③AVR 栈帧
// （SPL/SPH，最正确但大改）；④跨调用活跃局部静态上提（需 liveness 分析）。
// **task-212 已修**：去掉 `#[ignore]` 保留断言（修复前红：5.25 ≠ 4.0；修复后应 4.0）。
#[test]
fn semantics_bug_caller_local_clobbered_by_callee_frame() {
    let src = "import \"arduino/uno\" as board\nimport \"microchip/atmega328p\" as chip\n\
               state S = {\n  x: f32 = 0.0\n  y: f32 = 1.5\n}\n\
               fn addf(a: f32, b: f32) -> f32 {\n  a + b\n}\n\
               fn main() {\n  let z: f32 = 0.25\n  state.x = addf(addf(1.5, 2.25), z)\n  loop { }\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "{ds:?}");
    let image = lower(&lowered.program, &target()).expect("应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(2_000_000).expect("跑");
    let got = u32::from_le_bytes([
        m.data(0x0100).unwrap(),
        m.data(0x0101).unwrap(),
        m.data(0x0102).unwrap(),
        m.data(0x0103).unwrap(),
    ]);
    assert_eq!(
        got,
        4.0f32.to_bits(),
        "caller 局部 z 不应被 callee 形参槽覆盖"
    );
}

/// **task-212**：两个 caller 局部跨 CALL 后都仍然正确（frame 唯一化后 caller/callee 不重叠）。
/// `fn add(a: u16, b: u16) -> u16 { a + b }`；main 里 `p=10,q=20`，`add(add(p,q),p)` = 40。
#[test]
fn semantics_two_caller_locals_survive_nested_calls() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "r", Ty::U16, 0);
    user_fn(
        &mut p,
        "add",
        vec![("a", Ty::U16), ("b", Ty::U16)],
        Ty::U16,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("a", Ty::U16)),
            Box::new(param_read("b", Ty::U16)),
            Ty::U16,
        )))],
    );
    p.fns[0].body = vec![
        Stmt::Let {
            name: "p".to_string(),
            ty: Ty::U16,
            value: int(10, Ty::U16),
        },
        Stmt::Let {
            name: "q".to_string(),
            ty: Ty::U16,
            value: int(20, Ty::U16),
        },
        Stmt::Let {
            name: "t".to_string(),
            ty: Ty::U16,
            value: call(
                "add",
                vec![
                    Expr::Local("p".to_string(), Ty::U16),
                    Expr::Local("q".to_string(), Ty::U16),
                ],
                Ty::U16,
            ),
        },
        assign(
            "r",
            call(
                "add",
                vec![
                    Expr::Local("t".to_string(), Ty::U16),
                    Expr::Local("p".to_string(), Ty::U16),
                ],
                Ty::U16,
            ),
        ),
    ];
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0100),
        40,
        "add(add(10,20),10) 应为 40（p/q 跨 CALL 不得被覆盖）"
    );
}

/// **task-212**：**≥3 层嵌套**调用后 caller 局部仍正确。
/// `leaf(a)=a+1`；`mid(a)` 先置局部 `t=5`、再 `leaf(a)`；`top(x)` 先置局部 `u=2`、再 `mid(x)`；
/// main `z=3` → `top(z) = ((3+1)+5)+2 = 11`，再 `w+z = 11+3 = 14`（z 跨 3 层 CALL 存活）。
#[test]
fn semantics_three_level_nesting_keeps_caller_locals() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "r", Ty::U16, 0);
    // leaf
    user_fn(
        &mut p,
        "leaf",
        vec![("a", Ty::U16)],
        Ty::U16,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("a", Ty::U16)),
            Box::new(int(1, Ty::U16)),
            Ty::U16,
        )))],
    );
    // mid
    user_fn(
        &mut p,
        "mid",
        vec![("a", Ty::U16)],
        Ty::U16,
        vec![
            Stmt::Let {
                name: "t".to_string(),
                ty: Ty::U16,
                value: int(5, Ty::U16),
            },
            Stmt::Let {
                name: "r1".to_string(),
                ty: Ty::U16,
                value: call("leaf", vec![param_read("a", Ty::U16)], Ty::U16),
            },
            Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("r1".to_string(), Ty::U16)),
                Box::new(Expr::Local("t".to_string(), Ty::U16)),
                Ty::U16,
            ))),
        ],
    );
    // top
    user_fn(
        &mut p,
        "top",
        vec![("x", Ty::U16)],
        Ty::U16,
        vec![
            Stmt::Let {
                name: "u".to_string(),
                ty: Ty::U16,
                value: int(2, Ty::U16),
            },
            Stmt::Let {
                name: "r2".to_string(),
                ty: Ty::U16,
                value: call("mid", vec![param_read("x", Ty::U16)], Ty::U16),
            },
            Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("r2".to_string(), Ty::U16)),
                Box::new(Expr::Local("u".to_string(), Ty::U16)),
                Ty::U16,
            ))),
        ],
    );
    p.fns[0].body = vec![
        Stmt::Let {
            name: "z".to_string(),
            ty: Ty::U16,
            value: int(3, Ty::U16),
        },
        Stmt::Let {
            name: "w".to_string(),
            ty: Ty::U16,
            value: call("top", vec![Expr::Local("z".to_string(), Ty::U16)], Ty::U16),
        },
        assign(
            "r",
            Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("w".to_string(), Ty::U16)),
                Box::new(Expr::Local("z".to_string(), Ty::U16)),
                Ty::U16,
            ),
        ),
    ];
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0100),
        14,
        "3 层嵌套后 w+z 应为 14（z 不得被 callee frame 覆盖）"
    );
}

/// **task-212**：局部 + `state` 混合读写在跨 CALL 后仍正确。
#[test]
fn semantics_local_and_state_mix_across_call() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U16, 100);
    state_int(&mut p, "r", Ty::U16, 0);
    user_fn(
        &mut p,
        "inc",
        vec![("x", Ty::U16)],
        Ty::U16,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("x", Ty::U16)),
            Box::new(int(1, Ty::U16)),
            Ty::U16,
        )))],
    );
    p.fns[0].body = vec![
        Stmt::Let {
            name: "l".to_string(),
            ty: Ty::U16,
            value: int(7, Ty::U16),
        },
        Stmt::Let {
            name: "t".to_string(),
            ty: Ty::U16,
            value: call("inc", vec![state_field("a", Ty::U16)], Ty::U16),
        },
        assign(
            "r",
            Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("t".to_string(), Ty::U16)),
                Box::new(Expr::Local("l".to_string(), Ty::U16)),
                Ty::U16,
            ),
        ),
    ];
    let m = run(&p);
    assert_eq!(
        u16_at(&m, 0x0102),
        108,
        "inc(state.a)+local = 101+7 = 108（local 跨 CALL 存活）"
    );
}

/// **task-212**：u8 形参（槽 0 低字节）调用后 caller 局部仍正确（不同 ABI 宽度同样受帧隔离保护）。
#[test]
fn semantics_u8_call_keeps_caller_local() {
    let mut p = program(vec![], vec![]);
    state_int(&mut p, "a", Ty::U8, 100);
    state_int(&mut p, "r", Ty::U8, 0);
    user_fn(
        &mut p,
        "inc8",
        vec![("x", Ty::U8)],
        Ty::U8,
        vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(param_read("x", Ty::U8)),
            Box::new(int(1, Ty::U8)),
            Ty::U8,
        )))],
    );
    p.fns[0].body = vec![
        Stmt::Let {
            name: "l".to_string(),
            ty: Ty::U8,
            value: int(7, Ty::U8),
        },
        Stmt::Let {
            name: "t".to_string(),
            ty: Ty::U8,
            value: call("inc8", vec![state_field("a", Ty::U8)], Ty::U8),
        },
        assign(
            "r",
            Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("t".to_string(), Ty::U8)),
                Box::new(Expr::Local("l".to_string(), Ty::U8)),
                Ty::U8,
            ),
        ),
    ];
    let m = run(&p);
    assert_eq!(
        m.data(0x0101).unwrap(),
        108,
        "inc8(100)+7 = 108（u8 局部跨 CALL 存活）"
    );
}

// ═══════════ ㊳ L1b：非规格化输入/结果（gradual underflow + sticky + RNE）—— task-216 ═══════════
//
// 在 task-205 L1a 之上：非 0 非规格化输入在解包时归一化（内部指数 u32+E_OFF=512，允许负指数）；
// 结果 raw_e<=0 ⇒ k=1−e 次 `shr_sticky`（丢位并进 sticky）→ 再 RNE（尾数最低位偶）→
// 进位到 2^23 ⇒ 最小正常数 e8=1/frac=0；D==0 ⇒ ±0（保符号）。**乘/除、f32→i32、NaN payload、
// 异常标志/其它舍入模式、性能、真板 ✗**。NaN 仍 canonical 0x7FC00000。
#[test]
#[allow(clippy::excessive_precision)] // 这些十进制字面量刻意写成 f32 的精确值
fn semantics_f32_runtime_add_sub_l1b_denormals_match_host() {
    let host = |v: f32| if v.is_nan() { 0x7FC0_0000 } else { v.to_bits() };
    let cases: Vec<(&str, &str, &str, u32)> = vec![
        ("add", "1.0e-40", "1.0e-40", host(1.0e-40f32 + 1.0e-40)),
        (
            "add",
            "1.40129846e-45",
            "1.40129846e-45",
            host(1.40129846e-45f32 + 1.40129846e-45),
        ),
        ("sub", "1.0e-40", "1.0e-40", host(1.0e-40f32 - 1.0e-40)),
        ("sub", "1.0e-40", "1.0e-41", host(1.0e-40f32 - 1.0e-41)),
        ("add", "1.0e-40", "0.0", host(1.0e-40f32 + 0.0)),
        ("add", "-1.0e-40", "-1.0e-40", host(-1.0e-40f32 + -1.0e-40)),
        ("add", "-1.0e-40", "1.0e-40", host(-1.0e-40f32 + 1.0e-40)),
        ("add", "1.0e-40", "1.0", host(1.0e-40f32 + 1.0)),
        (
            "add",
            "1.0",
            "1.40129846e-45",
            host(1.0f32 + 1.40129846e-45),
        ),
        ("add", "1.0e-40", "1.0e-41", host(1.0e-40f32 + 1.0e-41)),
        (
            "sub",
            "1.17549435e-38",
            "1.17549430e-38",
            host(1.17549435e-38f32 - 1.17549430e-38),
        ),
        (
            "sub",
            "1.17549435e-38",
            "1.0e-45",
            host(1.17549435e-38f32 - 1.0e-45),
        ),
        (
            "sub",
            "1.40129846e-45",
            "1.40129846e-45",
            host(1.40129846e-45f32 - 1.40129846e-45),
        ),
        (
            "sub",
            "1.1754942e-38",
            "1.17549435e-38",
            host(1.1754942e-38f32 - 1.17549435e-38),
        ),
        ("add", "1.0e-38", "0.0", host(1.0e-38f32 + 0.0)),
        ("add", "-1.0e-45", "0.0", host(-1.0e-45f32 + 0.0)),
        ("sub", "1.0e-38", "1.0e-38", host(1.0e-38f32 - 1.0e-38)),
        (
            "add",
            "1.17549435e-38",
            "1.17549435e-38",
            host(1.17549435e-38f32 + 1.17549435e-38),
        ),
        // 下溢 rounding/sticky 敏感候选（denormal 结果低位不完全为 0）
        (
            "sub",
            "1.17549435e-38",
            "1.1754942e-38",
            host(1.17549435e-38f32 - 1.1754942e-38),
        ),
        (
            "sub",
            "1.17549435e-38",
            "1.17549425e-38",
            host(1.17549435e-38f32 - 1.17549425e-38),
        ),
        ("sub", "1.5e-38", "1.45e-38", host(1.5e-38f32 - 1.45e-38)),
        (
            "sub",
            "1.0e-38",
            "9.999999e-39",
            host(1.0e-38f32 - 9.999999e-39),
        ),
        ("add", "1.0e-40", "1.0e-45", host(1.0e-40f32 + 1.0e-45)),
        ("sub", "2.0e-40", "1.9e-40", host(2.0e-40f32 - 1.9e-40)),
    ];
    // 复用 L1a 的源码生成器（同一个 addf/subf 运行时路径）
    let m = f32_sim_addsub(&cases);
    for (i, (op, a, b, want)) in cases.iter().enumerate() {
        let at = 0x0100 + 4 * i as u16;
        let got = u32::from_le_bytes([
            m.data(at).unwrap(),
            m.data(at + 1).unwrap(),
            m.data(at + 2).unwrap(),
            m.data(at + 3).unwrap(),
        ]);
        assert_eq!(
            got, *want,
            "L1b 第 {i} 组 `{op}({a}, {b})`：sim 0x{got:08X} ≠ host 0x{want:08X}"
        );
    }
}

// ═════════════ u32 乘法（task-219c：`__zl_u32_mul` 助手，模 2³²）═════════════

/// **u32 `*` 运行时（助手真跑）**：`mul32(100000, 30) = 3_000_000`。
/// 形参 ⇒ 不常量折叠 ⇒ 一定走 `__zl_u32_mul` 的"移位加"循环（sim 跑真机器码）。
#[test]
fn semantics_u32_mul_runtime() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u32 = 0\n}\n\
               \n\
               fn mul32(a: u32, b: u32) -> u32 {\n  a * b\n}\n\
               \n\
               fn main() {\n  state.x = mul32(100000u32, 30u32)\n}\n";
    assert_eq!(run_u32_source_with_cycles(src, 200_000), 3_000_000);
}

/// **u32 乘法模 2³²**：`mul32(0xFFFF_FFFF, 2) = 0xFFFF_FFFE`（高位溢出丢掉、不 trap）。
#[test]
fn semantics_u32_mul_wraps_mod_2_32() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u32 = 0\n}\n\
               \n\
               fn mul32(a: u32, b: u32) -> u32 {\n  a * b\n}\n\
               \n\
               fn main() {\n  state.x = mul32(4294967295u32, 2u32)\n}\n";
    assert_eq!(run_u32_source_with_cycles(src, 200_000), 0xFFFF_FFFE);
}

/// **u32 乘法跨 2³² 边界取低 32 位**：`0x1_0000 × 0x1_0001 = 0x1_0001_0000` ⇒ 低 32 位
/// `0x0001_0000`（这条同时验证进位链在 4 个字节间都走对）。
#[test]
fn semantics_u32_mul_crosses_32_bit_boundary() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u32 = 0\n}\n\
               \n\
               fn mul32(a: u32, b: u32) -> u32 {\n  a * b\n}\n\
               \n\
               fn main() {\n  state.x = mul32(65536u32, 65537u32)\n}\n";
    assert_eq!(run_u32_source_with_cycles(src, 200_000), 0x0001_0000);
}

/// **u32 乘法与加/移位混合**：`a * b + a`（`mul32(1000, 1000) + 1000 = 1_001_000`）。
#[test]
fn semantics_u32_mul_mixes_with_add() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u32 = 0\n}\n\
               \n\
               fn mul_add(a: u32, b: u32) -> u32 {\n  a * b + a\n}\n\
               \n\
               fn main() {\n  state.x = mul_add(1000u32, 1000u32)\n}\n";
    assert_eq!(run_u32_source_with_cycles(src, 200_000), 1_001_000);
}

// ═════════════ f32 乘法（task-219d：`__zl_f32_mul` 软浮点助手，RNE + gradual underflow）═════════════

/// 编译并真跑 `state.b = state.a * b`（`a`/`b` 都是 f32 字面量，运行期乘）⇒ 返回 `state.b` 位模式。
/// **周期预算放宽到 3_000_000**：助手是 24 轮移位加（性能未优化 ✗，真机数万周期/次）。
fn zl_f32(v: f32) -> String {
    let t = format!("{v}");
    // Display 对整数会输出 "2"（不是浮点字面量）⇒ 补 ".0"。
    if t.contains('.') { t } else { format!("{t}.0") }
}

fn run_f32_mul(a: f32, b: f32) -> u32 {
    let (fa, fb) = (zl_f32(a), zl_f32(b));
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  a: f32 = {fa}\n  b: f32 = 0.0\n}}\n\
         \n\
         fn main() {{\n  state.b = state.a * {fb}\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "spec 级 f32 乘法源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = match lower(&lowered.program, &target()) {
        Ok(i) => i,
        Err(e) => panic!("f32 乘法应能编: {e:?}"),
    };
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3_000_000).expect("跑完 main");
    let b = [
        m.data(0x0104).expect("state.b byte0"),
        m.data(0x0105).expect("state.b byte1"),
        m.data(0x0106).expect("state.b byte2"),
        m.data(0x0107).expect("state.b byte3"),
    ];
    u32::from_le_bytes(b)
}

/// **f32 乘法基础**：`2.0×3.0`、`1.5×2.5`、`-2.0×3.0`、`0.0×3.0` —— 与 host `f32` 逐位相同。
#[test]
fn semantics_f32_mul_basics_match_host() {
    for (a, b) in [
        (2.0f32, 3.0f32),
        (1.5, 2.5),
        (-2.0, 3.0),
        (-2.0, -3.0),
        (0.0, 3.0),
        (-0.0, 3.0),
        // 上溢 ⇒ +Inf（1e30 的 f32 平方 = 1e60，超出 f32 范围）
        (1e30, 1e30),
    ] {
        let want = (a * b).to_bits();
        assert_eq!(run_f32_mul(a, b), want, "{a}×{b} 位模式应与 host f32 相同");
    }
}

/// **f32 乘法非规格化/下溢**：`1e-20 × 1e-20 = 1e-40`（非规格化结果）、`1e-30 × 1e-20 → 0`
/// （低于最小非规格化数 ⇒ ±0）；两者都要与 host `f32` 逐位相同。
#[test]
fn semantics_f32_mul_subnormal_and_underflow() {
    for (a, b) in [(1e-20f32, 1e-20f32), (1e-30, 1e-20), (1e-30, -1e-20)] {
        let want = (a * b).to_bits();
        assert_eq!(run_f32_mul(a, b), want, "{a}×{b} 位模式应与 host f32 相同");
    }
}

/// **f32 乘法与加法混合**：`(state.a × 0.5) + 0.25`（两个助手串联）。
#[test]
fn semantics_f32_mul_then_add_matches_host() {
    let a = 3.5f32;
    let fa = zl_f32(a);
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  a: f32 = {fa}\n  b: f32 = 0.0\n}}\n\
         \n\
         fn main() {{\n  state.b = state.a * 0.5 + 0.25\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(ds.is_empty(), "{ds:?}");
    let image = lower(&lowered.program, &target()).expect("应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3_000_000).expect("跑完 main");
    let b = [
        m.data(0x0104).unwrap(),
        m.data(0x0105).unwrap(),
        m.data(0x0106).unwrap(),
        m.data(0x0107).unwrap(),
    ];
    assert_eq!(u32::from_le_bytes(b), (a * 0.5f32 + 0.25f32).to_bits());
}

/// **f32 负常量作状态初值必须保号**（task-219d 发现的 MIR 常量折叠 bug 的回归测试）：
/// 修复前 `state S = { a: f32 = -2.0 }` 被静默存成 **+2.0**（0x40000000）——
/// 根因在 `zl_mir` 的常量折叠：`Const::Float` 落进 `other` 分支原样返回、没取负。
#[test]
fn semantics_f32_negative_init_literal_keeps_sign() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: f32 = -2.0\n  b: f32 = 0.0\n}\n\
               \n\
               fn main() {\n  state.b = state.a\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "{ds:?}");
    let image = lower(&lowered.program, &target()).expect("compile");
    let mut m = Machine::new(&image.code).expect("load");
    m.run_for_cycles(2000).unwrap();
    let b = [
        m.data(0x0104).unwrap(),
        m.data(0x0105).unwrap(),
        m.data(0x0106).unwrap(),
        m.data(0x0107).unwrap(),
    ];
    assert_eq!(
        u32::from_le_bytes(b),
        (-2.0f32).to_bits(),
        "状态初值 `-2.0f32` 必须存成 0xC0000000（修复前是 0x40000000）"
    );
}

// ═════════════ u64 常量移位（task-219f）═════════════

/// 编译并真跑 `state.x = shl(A)` / `shr(A)`（`A` 作形参 ⇒ 运行期值，`k` 是常量）⇒ state.x(u64)。
fn run_u64_shift(a: u64, k: u32, left: bool) -> u64 {
    let op = if left { "<<" } else { ">>" };
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  x: u64 = 0\n}}\n\
         \n\
         fn shift(a: u64) -> u64 {{\n  a {op} {k}\n}}\n\
         \n\
         fn main() {{\n  state.x = shift({a}u64)\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(ds.is_empty(), "spec 级 u64 移位应能过前端：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("u64 常量移位应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(200_000).expect("跑完 main");
    let b: Vec<u8> = (0..8).map(|i| m.data(0x0100 + i).unwrap()).collect();
    u64::from_le_bytes(b.try_into().unwrap())
}

/// **u64 `<< k` / `>> k`（k 常量）**：`0x0102030405060708` 移位 1/3/8/13/63 两个方向，
/// 与 host `u64` 完全相同（值位置、经函数形参 ⇒ 运行期）。
#[test]
fn semantics_u64_const_shifts_match_host() {
    let x: u64 = 0x0102_0304_0506_0708;
    for k in [0u32, 1, 3, 8, 13, 63] {
        assert_eq!(
            run_u64_shift(x, k, true),
            x << k,
            "u64 {x:#x} << {k} 应与 host 相同"
        );
        assert_eq!(
            run_u64_shift(x, k, false),
            x >> k,
            "u64 {x:#x} >> {k} 应与 host 相同"
        );
    }
    // 0 移位 / 全 1 值 / 高位边界
    let y: u64 = 0xFFFF_FFFF_FFFF_FFFF;
    for k in [1u32, 8, 16, 63] {
        assert_eq!(run_u64_shift(y, k, true), y << k, "全 1 左移 {k}");
        assert_eq!(run_u64_shift(y, k, false), y >> k, "全 1 右移 {k}");
    }
}

// ═════════════ u64 乘法（task-219g：64 轮移位加，模 2^64）═════════════

fn run_u64_mul(a: u64, b: u64) -> u64 {
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  x: u64 = 0\n}}\n\
         \n\
         fn mul(a: u64, b: u64) -> u64 {{\n  a * b\n}}\n\
         \n\
         fn main() {{\n  state.x = mul({a}u64, {b}u64)\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(ds.is_empty(), "spec 级 u64 乘法应能过前端：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("u64 乘法应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(2_000_000).expect("跑完 main");
    let bts: Vec<u8> = (0..8).map(|i| m.data(0x0100 + i).unwrap()).collect();
    u64::from_le_bytes(bts.try_into().unwrap())
}

/// **u64 乘法（模 2^64）**：一般值、0、1、全 1、以及 `2^32×2^32 ≡ 0` 的回绕 ——
/// 与 host `u64::wrapping_mul` 逐位相同（值位置、经函数形参 ⇒ 运行期）。
#[test]
fn semantics_u64_mul_matches_host_mod_2_64() {
    let cases: [(u64, u64); 6] = [
        (2, 3),
        (0, 12345),
        (1, 0xFFFF_FFFF_FFFF_FFFF),
        (0xFFFF_FFFF_FFFF_FFFF, 2),
        (123_456_789, 987_654_321),
        (0x1_0000_0000, 0x1_0000_0000),
    ];
    for (a, b) in cases {
        assert_eq!(
            run_u64_mul(a, b),
            a.wrapping_mul(b),
            "u64 {a:#x} * {b:#x} 应与 host wrapping_mul 相同"
        );
    }
}

// ═════════════ u64 比较（task-219h：8 字节 CP/CPC 链）═════════════

fn run_u64_cmp(a: u64, b: u64, op: &str) -> u8 {
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  x: u8 = 0\n}}\n\
         \n\
         fn f(a: u64, b: u64) -> u8 {{\n  if a {op} b {{\n    1\n  }} else {{\n    0\n  }}\n}}\n\
         \n\
         fn main() {{\n  state.x = f({a}u64, {b}u64)\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(ds.is_empty(), "spec 级 u64 比较应能过前端：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("u64 比较应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(20_000).expect("跑完 main");
    m.data(0x0100).expect("state.x")
}

/// **u64 六种比较**（`== != < <= > >=`，无符号）：多个边界对（相等、差 1、跨 32 位进位、
/// 全 1 vs 0、只差最高位），结果与 host `u64` 比较一致。
#[test]
fn semantics_u64_comparisons_match_host() {
    let pairs: [(u64, u64); 7] = [
        (0, 0),
        (1, 0),
        (0, 1),
        (0xFFFF_FFFF, 0x1_0000_0000),
        (0xFFFF_FFFF_FFFF_FFFF, 0),
        (0, 0xFFFF_FFFF_FFFF_FFFF),
        (0x8000_0000_0000_0000, 0x7FFF_FFFF_FFFF_FFFF),
    ];
    for (a, b) in pairs {
        for (op, want) in [
            ("==", a == b),
            ("!=", a != b),
            ("<", a < b),
            ("<=", a <= b),
            (">", a > b),
            (">=", a >= b),
        ] {
            assert_eq!(
                run_u64_cmp(a, b, op),
                u8::from(want),
                "u64 {a:#x} {op} {b:#x} 应与 host 相同"
            );
        }
    }
}

// ═════════════ u64 除法/取余（task-219i：64 轮恢复余数长除）═════════════

fn run_u64_divrem(a: u64, b: u64, rem: bool) -> u64 {
    let op = if rem { "%" } else { "/" };
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  x: u64 = 0\n}}\n\
         \n\
         fn f(a: u64, b: u64) -> u64 {{\n  a {op} b\n}}\n\
         \n\
         fn main() {{\n  state.x = f({a}u64, {b}u64)\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(ds.is_empty(), "spec 级 u64 除法应能过前端：{ds:?}");
    let image = lower(&lowered.program, &target()).expect("u64 除法应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(500_000).expect("跑完 main");
    let bts: Vec<u8> = (0..8).map(|i| m.data(0x0100 + i).unwrap()).collect();
    u64::from_le_bytes(bts.try_into().unwrap())
}

/// **u64 除法 `x/1` / `x%1` 常量特化**（不跑长除，直接返回 x / 0）。
#[test]
fn semantics_u64_divrem_by_one_constant() {
    let x: u64 = 0x1234_5678_9ABC_DEF0;
    assert_eq!(run_u64_divrem(x, 1, false), x);
    assert_eq!(run_u64_divrem(x, 1, true), 0);
}

/// **u64 除法/取余（64 轮恢复余数长除）**：一般值、0、整除、自身、全 1、最高位与跨 32 位
/// 边界 —— 与 host `u64` 的 `/`、`%` 逐位相同。
#[test]
fn semantics_u64_divrem_match_host() {
    let cases: [(u64, u64); 8] = [
        (12, 3),
        (100, 7),
        (0, 5),
        (0xFFFF_FFFF_FFFF_FFFF, 2),
        (0xFFFF_FFFF_FFFF_FFFF, 0x1_0000_0001),
        (0x8000_0000_0000_0000, 3),
        (u64::MAX, 0xFFFF_FFFF),
        (123_456_789_012_345_678, 987_654_321),
    ];
    for (a, b) in cases {
        assert_eq!(run_u64_divrem(a, b, false), a / b, "u64 {a:#x} / {b:#x}");
        assert_eq!(run_u64_divrem(a, b, true), a % b, "u64 {a:#x} % {b:#x}");
    }
    // 自身相除 / 余 0
    let x: u64 = 0xDEAD_BEEF_CAFE_F00D;
    assert_eq!(run_u64_divrem(x, x, false), 1);
    assert_eq!(run_u64_divrem(x, x, true), 0);
}

// ═════════════ u64 除零 trap 证据（task-219i 声称"运行期 0 ⇒ RJMP . 自旋停机"）═════════════

/// **u64 `/`、`%` 运行期除零 ⇒ 可观测停机**（与 u8/u16/u32 同口径的 trap 近似）：
/// 商/余数都**不会**被写回（`state.x` 保持初值 0），**不静默返回 0 继续跑**。
#[test]
fn semantics_u64_div_by_runtime_zero_traps() {
    for (op, name) in [("/", "div"), ("%", "rem")] {
        let src = format!(
            "import \"arduino/uno\" as board\n\
             import \"microchip/atmega328p\" as chip\n\
             \n\
             state S = {{\n  x: u64 = 0\n}}\n\
             \n\
             fn f(a: u64, b: u64) -> u64 {{\n  a {op} b\n}}\n\
             \n\
             fn main() {{\n  state.x = f(7u64, 0u64)\n}}\n"
        );
        let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
        assert!(ds.is_empty(), "{} 应能过前端：{ds:?}", name);
        let image = lower(&lowered.program, &target()).expect("应能编（trap 在运行期）");
        let mut m = Machine::new(&image.code).expect("装载");
        // 预算内跑不完 ⇒ 卡在 `RJMP .`（trap）
        m.run_for_cycles(50_000).expect("跑满预算（应已停机）");
        let b: Vec<u8> = (0..8).map(|i| m.data(0x0100 + i).unwrap()).collect();
        assert_eq!(
            u64::from_le_bytes(b.try_into().unwrap()),
            0,
            "u64 `{op}` 除零应 trap（不写回结果），不能静默返回 0"
        );
    }
}

// u64 运行期移位（第一步：循环验证，暂不含 k≥64 trap）
fn run_u64_rtshift(a: u64, k: u64, left: bool) -> u64 {
    let op = if left { "<<" } else { ">>" };
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  x: u64 = 0\n}}\n\
         \n\
         fn sh(a: u64, b: u64) -> u64 {{\n  a {op} b\n}}\n\
         \n\
         fn main() {{\n  state.x = sh({a}u64, {k}u64)\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(ds.is_empty(), "{ds:?}");
    let image = lower(&lowered.program, &target()).expect("应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(200_000).expect("跑完 main");
    let b: Vec<u8> = (0..8).map(|i| m.data(0x0100 + i).unwrap()).collect();
    u64::from_le_bytes(b.try_into().unwrap())
}

#[test]
fn semantics_u64_runtime_shift_loop_only() {
    let x: u64 = 0x0102_0304_0506_0708;
    for k in [0u64, 1, 3, 8, 13, 63] {
        assert_eq!(
            run_u64_rtshift(x, k, true),
            x.wrapping_shl(k as u32),
            "shl {k}"
        );
        assert_eq!(
            run_u64_rtshift(x, k, false),
            x.wrapping_shr(k as u32),
            "shr {k}"
        );
    }
}

#[test]
fn semantics_u64_runtime_shift_by_64_traps() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  x: u64 = 0\n}\n\
               \n\
               fn sh(a: u64, b: u64) -> u64 {\n  a >> b\n}\n\
               \n\
               fn main() {\n  state.x = sh(0xFFFF_FFFF_FFFF_FFFFu64, 64u64)\n}\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(ds.is_empty(), "{ds:?}");
    let image = lower(&lowered.program, &target()).expect("应能编（trap 在运行期）");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(50_000).expect("跑满预算（应已停机）");
    let b: Vec<u8> = (0..8).map(|i| m.data(0x0100 + i).unwrap()).collect();
    assert_eq!(
        u64::from_le_bytes(b.try_into().unwrap()),
        0,
        "移位量 64 应 trap，不 mod 64"
    );
}

// ═══════════ ㉔ u32 → f32 运行时转换（RNE；task-247）══════════════════════════
//
// AVR 无浮点单元 ⇒ 合成助手 `__zl_u32_to_f32`（u32 循环归一化 + RNE）。本组测试用
// **host Rust 的 `u32 as f32`（同为 IEEE-754 RNE）** 当 oracle：同一份 ZL 源码在
// `zl-avr-sim` 上跑出的位模式必须逐位相同。

/// 编译并真跑 `state.b = (state.a as f32)`；返回 `state.b` 的 4 字节位模式。
/// 布局：`state S = { a: u32, b: f32 }` ⇒ a 在 0x0100、b 在 0x0104。
fn run_u32_to_f32_source(v: u32) -> u32 {
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  a: u32 = {v}\n  b: f32 = 0.0\n}}\n\
         \n\
         fn main() {{\n  state.b = (state.a as f32)\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "u32→f32 源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("u32→f32 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(200_000).expect("跑完 main");
    let b = [
        m.data(0x0104).expect("state.b byte0"),
        m.data(0x0105).expect("state.b byte1"),
        m.data(0x0106).expect("state.b byte2"),
        m.data(0x0107).expect("state.b byte3"),
    ];
    u32::from_le_bytes(b)
}

/// **u32 → f32 与 host 的 `as f32` 逐位一致**：覆盖 0/1、2^23/2^24 边界、半值（ties-even）、
/// 粘滞位（sticky）、以及大数（含 0xFFFF_FFFF ⇒ 2^32）。
#[test]
fn semantics_u32_to_f32_matches_host() {
    let cases: &[u32] = &[
        0,
        1,
        2,
        3,
        0x00FF_FFFF,
        0x01FF_FFFF, // 2^25-1 ⇒ 半值附近
        0x0080_0000, // 2^23
        0x0080_0001, // 2^23+1（精确可表示，尾数奇数）
        0x0080_0002, // 2^23+2
        0x00FF_FFFF, // 2^24-1
        0x0100_0000, // 2^24
        0x0100_0001, // 2^24+1 ⇒ ties-even 向下
        0x0100_0003, // 2^24+3 ⇒ ties-even 向上
        0x0100_0005, // 2^24+5
        0x0200_0003, // 2^25+3 ⇒ sticky 向上（无 tie）
        0x7FFF_FFFF, // 2^31-1
        0x8000_0000, // 2^31
        0xFFFF_FFFF, // 2^32-1 ⇒ 2^32（向上）
        123_456_789,
        0x1234_5678,
    ];
    for &v in cases {
        let got = run_u32_to_f32_source(v);
        let want = (v as f32).to_bits();
        assert_eq!(
            got, want,
            "u32 {v:#010X} → f32：got {got:#010X}、host {want:#010X}"
        );
    }
}

// ═══════════ ㉕ u64 → f32 运行时转换（RNE；task-249）══════════════════════════
//
// 64 位归一化 + RNE，编译器把 `(hi:lo)` 直接按 u32 ABI 交给 `__zl_u64_to_f32`。
// oracle = host Rust 的 `u64 as f32`（同为 IEEE-754 RNE）。

/// 编译并真跑 `state.b = (state.a as f32)`（`a: u64`）；返回 `state.b` 的 4 字节位模式。
/// 布局：`state S = { a: u64, b: f32 }` ⇒ a 在 0x0100（8 B）、b 在 0x0108。
fn run_u64_to_f32_source(v: u64) -> u32 {
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  a: u64 = {v}\n  b: f32 = 0.0\n}}\n\
         \n\
         fn main() {{\n  state.b = (state.a as f32)\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "u64→f32 源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("u64→f32 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(400_000).expect("跑完 main");
    let b = [
        m.data(0x0108).expect("state.b byte0"),
        m.data(0x0109).expect("state.b byte1"),
        m.data(0x010A).expect("state.b byte2"),
        m.data(0x010B).expect("state.b byte3"),
    ];
    u32::from_le_bytes(b)
}

/// **u64 → f32 与 host 的 `as f32` 逐位一致**：覆盖 0/1（走 u32 助手分支）、2^32 边界、
/// 2^53 半值（ties-even）、RNE 的 sticky 位、以及 u64::MAX（⇒ 2^64）。
#[test]
fn semantics_u64_to_f32_matches_host() {
    let cases: &[u64] = &[
        0,
        1,
        3,
        u64::from(u32::MAX),
        0x0000_0001_0000_0000, // 2^32
        0x0000_0001_0000_0001, // 2^32+1（间距 512 ⇒ 向下）
        0x0000_0001_0000_0200, // 2^32+512（间距 512 ⇒ 精确）
        0x0000_0100_0000_0000, // 2^40
        0x0020_0000_0000_0000, // 2^53
        0x0020_0000_0000_0001, // 2^53+1（tie ⇒ 偶 ⇒ 向下）
        0x0020_0000_0000_0003, // 2^53+3（tie ⇒ 偶 ⇒ 向上到 +4）
        0x0000_0200_0000_0001, // sticky：低 32 位非 0
        0x0000_0200_0000_0002,
        0x0000_0100_0001_0001, // round=1 且 sticky=1（RNE 必须向上；反空转锚点）
        0x7FFF_FFFF_FFFF_FFFF, // 2^63−1
        0x8000_0000_0000_0000, // 2^63
        0xFFFF_FFFF_0000_0000,
        u64::MAX, // ⇒ 2^64（RNE 进位）
        123_456_789_012_345_678,
    ];
    for &v in cases {
        let got = run_u64_to_f32_source(v);
        let want = (v as f32).to_bits();
        assert_eq!(
            got, want,
            "u64 {v:#018X} → f32：got {got:#010X}、host {want:#010X}"
        );
    }
}

// ═══════════ ㉖ u8/u16/u32 → u64 零扩展（task-252）══════════════════════════════
//
// AVR 的 u64 ABI 八寄存器；小整数转 u64 以前 E8002。零扩展语义与 host `as u64` 一致。

/// 编译并真跑 `state.b = (state.a as u64)`；`a` 的类型/初值由 `ty`/`lit` 给出。
/// 布局：`state S = { a: <ty>, b: u64 }` —— state 字段**紧排**（无对齐填充）⇒
/// b 从 `0x0100 + size(ty)` 开始（u8:0x0101 / u16:0x0102 / u32:0x0104；tmp 探针实测）。
fn run_zx_to_u64_source(ty: &str, lit: &str, off: u16) -> u64 {
    let src = format!(
        "import \"arduino/uno\" as board\n         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  a: {ty} = {lit}\n  b: u64 = 0\n}}\n\
         \n\
         fn main() {{\n  state.b = (state.a as u64)\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "小整数→u64 源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("小整数→u64 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(400_000).expect("跑完 main");
    let b: [u8; 8] =
        std::array::from_fn(|i| m.data(0x0100 + off + i as u16).expect("state.b byte"));
    u64::from_le_bytes(b)
}

/// **u8/u16/u32 → u64 零扩展**：三组类型各取边界值（0、最大、典型），与 host 一致。
#[test]
fn semantics_small_uint_to_u64_zero_extends() {
    let cases: &[(&str, &str, u16, u64)] = &[
        ("u8", "0", 1, 0),
        ("u8", "255", 1, 255),
        ("u8", "200", 1, 200),
        ("u16", "0", 2, 0),
        ("u16", "65535", 2, 65535),
        ("u16", "12345", 2, 12345),
        ("u32", "0", 4, 0),
        ("u32", "4294967295", 4, 4294967295),
        ("u32", "305419896", 4, 305419896),
    ];
    for &(ty, lit, off, want) in cases {
        let got = run_zx_to_u64_source(ty, lit, off);
        assert_eq!(got, want, "{ty} {lit} → u64：got {got}、host {want}");
    }
}

// ═══════════ ㉗ f32 → u64 运行时截断（饱和；task-253）══════════════════════════
//
// AVR 无 FPU、也没有 8 字节 ACC ⇒ **行内 codegen**：解包指数 → 四个饱和出口
// （负 ⇒ 0 / NaN ⇒ 0 / |v|<1 ⇒ 0 / ≥2^64 ⇒ MAX）→ 24 位尾数左/右移到 u64 ABI 组。
// oracle = host Rust 的 `f32 as u64`（IEEE-754 → u64 的**饱和**转换：NaN⇒0、负数⇒0）。
// 上一轮（task-251）走 IR 助手失败（`1.0 → 0`、根因未定位、已回退）⇒ 本批改回行内。

/// 编译并真跑 `state.b = (state.a as u64)`（`a: f32` 是**运行期**状态字段 ⇒ 走行内截断）；
/// 返回 `state.b` 的 8 字节。布局：`state S = { a: f32, b: u64 }` ⇒ a 在 0x0100（4 B）、
/// b 紧排在 **0x0104**（state 字段紧排、无对齐填充）。
fn run_f32_to_u64_source(v: f32) -> u64 {
    let fv = zl_f32(v);
    let src = format!(
        "import \"arduino/uno\" as board\n\
         import \"microchip/atmega328p\" as chip\n\
         \n\
         state S = {{\n  a: f32 = {fv}\n  b: u64 = 0\n}}\n\
         \n\
         fn main() {{\n  state.b = (state.a as u64)\n}}\n"
    );
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), &src);
    assert!(
        ds.is_empty(),
        "f32→u64 源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("f32→u64 应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(400_000).expect("跑完 main");
    let b: [u8; 8] = std::array::from_fn(|i| m.data(0x0104 + i as u16).expect("state.b byte"));
    u64::from_le_bytes(b)
}

/// **f32 → u64 与 host 的 `as u64` 逐位一致**：覆盖 0/−0、|v|<1（⇒0）、2^63/2^64 边界、
/// 指数边界（2^23、2^24）、负数饱和、以及 1e30/3.4e38（⇒ `u64::MAX`）。
#[test]
fn semantics_f32_to_u64_matches_host() {
    let cases: &[f32] = &[
        0.0,
        -0.0,
        0.5,
        0.999_999_94, // 比 1 小 ⇒ 0
        -0.5,
        -1.5, // 负数饱和 ⇒ 0
        1.0,
        1.9,
        2.7,
        16_777_216.0,    // 2^24
        16_777_217.0,    // 2^24+1（f32 无法表示 ⇒ 舍到 16777216）
        2_147_483_648.0, // 2^31
        4_294_967_296.0, // 2^32
        123_456_789.0,
        1.0e19,
        9_223_372_036_854_775_808.0, // 2^63（u64 里可表示的最大量级）
        1.844_674_4e19,              // ⇒ 2^64（饱和到 u64::MAX）
        1.0e30,
        3.4e38,
    ];
    for &v in cases {
        let got = run_f32_to_u64_source(v);
        let want = v as u64;
        assert_eq!(got, want, "f32 {v:e} → u64：got {got}、host {want}");
    }
}

/// **f32 → u64 的三个特殊出口（运行期）**：`+Inf ⇒ u64::MAX`、`−Inf ⇒ 0`、`NaN ⇒ 0`。
/// 三个值都由**运行期**软浮点运算产生（`state.a * state.b` ⇒ Inf；`0 − Inf` ⇒ −Inf；
/// `Inf − Inf` ⇒ NaN）——常量表达式会被 codegen 折叠掉，测不到 `E==0xFF` 分支。
#[test]
fn semantics_f32_to_u64_specials_match_host() {
    let src = "import \"arduino/uno\" as board\n\
               import \"microchip/atmega328p\" as chip\n\
               \n\
               state S = {\n  a: f32 = 1.0e30\n  b: f32 = 1.0e30\n  infv: f32 = 0.0\n  ninfv: f32 = 0.0\n  nanv: f32 = 0.0\n  ri: u64 = 0\n  rn: u64 = 0\n  rni: u64 = 0\n}\n\
               \n\
               fn main() {\n\
                 state.infv = state.a * state.b\n\
                 state.ri = (state.infv as u64)\n\
                 state.ninfv = 0.0 - state.infv\n\
                 state.rni = (state.ninfv as u64)\n\
                 state.nanv = state.infv - state.infv\n\
                 state.rn = (state.nanv as u64)\n\
               }\n";
    let (lowered, ds) = zl_mir::compile(zl_text::FileId(0), src);
    assert!(
        ds.is_empty(),
        "特殊值源码应能过前端：{:?}",
        ds.iter()
            .map(|d| format!("{} {}", d.code(), d.message()))
            .collect::<Vec<_>>()
    );
    let image = lower(&lowered.program, &target()).expect("特殊值应能编");
    let mut m = Machine::new(&image.code).expect("装载");
    m.run_for_cycles(3_000_000).expect("跑完 main");
    // 布局：a@0x0100 b@0x0104 infv@0x0108 ninfv@0x010C nanv@0x0110
    //       ri@0x0114 rn@0x011C rni@0x0124（u64 紧排、无对齐填充）。
    let read_u64 = |base: u16| -> u64 {
        let b: [u8; 8] = std::array::from_fn(|i| m.data(base + i as u16).expect("u64 byte"));
        u64::from_le_bytes(b)
    };
    assert_eq!(read_u64(0x0114), u64::MAX, "+Inf as u64 应饱和到 u64::MAX");
    assert_eq!(read_u64(0x011C), 0, "NaN as u64 应为 0");
    assert_eq!(read_u64(0x0124), 0, "-Inf as u64 应为 0");
}
