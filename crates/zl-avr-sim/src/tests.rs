//! `zl-avr-sim` 自己的单测：**只测解释器本身**（手写机器码 → 执行 → 断言寄存器/内存/
//! 标志位）。"后端生成的代码在 sim 上跑出 ZL 语义"的测试在
//! `crates/zl-cgen-avr/tests/semantics.rs`（用 dev-dependency 引用本 crate）。
//!
//! 手写机器码用下面这组编码函数（与 `zl-cgen-avr` 的 `isa` **各自独立实现**：这里按
//! AVR Instruction Set Manual 的位模式重写一遍，正好当"编码 ↔ 解码"的交叉核对）。
//!
//! 页码指仓库内 `packages/chip/microchip/atmega328p/vendor/AVR-Instruction-Set-Manual.pdf`
//! （DS40002198A）的印刷页。
#![allow(clippy::bool_assert_comparison)]

use super::*;

/// 一串指令字 → 机器码字节（小端：低字节在前）。
fn bytes(words: &[u16]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

// ── 编码辅助（按手册位模式重写，独立于 zl-cgen-avr 的 isa）──
fn ldi(d: u8, k: u8) -> u16 {
    assert!((16..=31).contains(&d));
    0xE000 | ((u16::from(k) & 0xF0) << 4) | ((u16::from(d) - 16) << 4) | (u16::from(k) & 0x0F)
}
fn mov(d: u8, r: u8) -> u16 {
    assert!(d < 32 && r < 32);
    0x2C00 | ((u16::from(r) & 0x10) << 5) | ((u16::from(d) & 0x1F) << 4) | (u16::from(r) & 0x0F)
}
fn movw(d: u8, r: u8) -> u16 {
    assert!(d % 2 == 0 && r % 2 == 0);
    0x0100 | (((u16::from(d) / 2) & 0x0F) << 4) | ((u16::from(r) / 2) & 0x0F)
}
fn rr(base: u16, d: u8, r: u8) -> u16 {
    assert!(d < 32 && r < 32);
    base | ((u16::from(r) & 0x10) << 5) | ((u16::from(d) & 0x1F) << 4) | (u16::from(r) & 0x0F)
}
fn add(d: u8, r: u8) -> u16 {
    rr(0x0C00, d, r)
}
fn adc(d: u8, r: u8) -> u16 {
    rr(0x1C00, d, r)
}
fn sub(d: u8, r: u8) -> u16 {
    rr(0x1800, d, r)
}
fn sbc(d: u8, r: u8) -> u16 {
    rr(0x0800, d, r)
}
fn and(d: u8, r: u8) -> u16 {
    rr(0x2000, d, r)
}
fn or(d: u8, r: u8) -> u16 {
    rr(0x2800, d, r)
}
fn eor(d: u8, r: u8) -> u16 {
    rr(0x2400, d, r)
}
fn cp(d: u8, r: u8) -> u16 {
    rr(0x1400, d, r)
}
fn cpc(d: u8, r: u8) -> u16 {
    rr(0x0400, d, r)
}
fn mul(d: u8, r: u8) -> u16 {
    rr(0x9C00, d, r)
}
fn com(d: u8) -> u16 {
    0x9400 | (u16::from(d) << 4)
}
fn inc(d: u8) -> u16 {
    0x9403 | (u16::from(d) << 4)
}
fn lsr(d: u8) -> u16 {
    0x9406 | (u16::from(d) << 4)
}
fn ror(d: u8) -> u16 {
    0x9407 | (u16::from(d) << 4)
}
fn out(a: u8, r: u8) -> u16 {
    0xB800 | ((u16::from(a) & 0x30) << 5) | ((u16::from(r) & 0x1F) << 4) | (u16::from(a) & 0x0F)
}
fn inp(d: u8, a: u8) -> u16 {
    0xB000 | ((u16::from(a) & 0x30) << 5) | ((u16::from(d) & 0x1F) << 4) | (u16::from(a) & 0x0F)
}
fn lds(d: u8, k: u16) -> [u16; 2] {
    [0x9000 | (u16::from(d) << 4), k]
}
fn sts(r: u8, k: u16) -> [u16; 2] {
    [0x9200 | (u16::from(r) << 4), k]
}
fn push(r: u8) -> u16 {
    0x920F | (u16::from(r) << 4)
}
fn pop(d: u8) -> u16 {
    0x900F | (u16::from(d) << 4)
}
fn sbi(a: u8, b: u8) -> u16 {
    0x9A00 | ((u16::from(a) & 0x1F) << 3) | u16::from(b)
}
fn cbi(a: u8, b: u8) -> u16 {
    0x9800 | ((u16::from(a) & 0x1F) << 3) | u16::from(b)
}
fn sbic(a: u8, b: u8) -> u16 {
    0x9900 | ((u16::from(a) & 0x1F) << 3) | u16::from(b)
}
fn sbis(a: u8, b: u8) -> u16 {
    0x9B00 | ((u16::from(a) & 0x1F) << 3) | u16::from(b)
}
fn sbrc(r: u8, b: u8) -> u16 {
    0xFC00 | (u16::from(r) << 4) | u16::from(b)
}
fn sbrs(r: u8, b: u8) -> u16 {
    0xFE00 | (u16::from(r) << 4) | u16::from(b)
}
fn rjmp(k: i16) -> u16 {
    0xC000 | ((k as u16) & 0x0FFF)
}
fn rcall(k: i16) -> u16 {
    0xD000 | ((k as u16) & 0x0FFF)
}
fn breq(k: i8) -> u16 {
    0xF000 | (((k as u16) & 0x7F) << 3) | 0b001
}
fn brne(k: i8) -> u16 {
    0xF400 | (((k as u16) & 0x7F) << 3) | 0b001
}
fn brcc(k: i8) -> u16 {
    0xF400 | (((k as u16) & 0x7F) << 3)
}
fn brcs(k: i8) -> u16 {
    0xF000 | (((k as u16) & 0x7F) << 3)
}
fn subi(d: u8, k: u8) -> u16 {
    0x5000 | ((u16::from(k) & 0xF0) << 4) | ((u16::from(d) - 16) << 4) | (u16::from(k) & 0x0F)
}
fn sbci(d: u8, k: u8) -> u16 {
    0x4000 | ((u16::from(k) & 0xF0) << 4) | ((u16::from(d) - 16) << 4) | (u16::from(k) & 0x0F)
}
fn cpi(d: u8, k: u8) -> u16 {
    0x3000 | ((u16::from(k) & 0xF0) << 4) | ((u16::from(d) - 16) << 4) | (u16::from(k) & 0x0F)
}
fn sbiw(d: u8, k: u8) -> u16 {
    assert!(matches!(d, 24 | 26 | 28 | 30));
    0x9700
        | (((u16::from(k) & 0x30) << 2) | (((u16::from(d) - 24) / 2) << 4))
        | (u16::from(k) & 0x0F)
}

const RET: u16 = 0x9508;
const RETI: u16 = 0x9518;
const SEI: u16 = 0x9478;
const CLI: u16 = 0x94F8;

/// 建机器并跑到底（`RJMP .` 停机点）；返回机器供断言。
fn run(words: &[u16]) -> Machine {
    let mut m = Machine::new(&bytes(words)).expect("装载");
    m.run(10_000).expect("执行");
    m
}

/// 建机器、把栈顶设成 `0x08FF`（真实程序由复位入口的 `LDI/OUT SPL,SPH` 设）再跑到底。
fn run_with_sp(words: &[u16]) -> Machine {
    let mut m = Machine::new(&bytes(words)).expect("装载");
    m.set_data(0x5D, &[0xFF, 0x08]).expect("SPL/SPH");
    m.run(10_000).expect("执行");
    m
}

// ───────────────────────── 传送/内存 ─────────────────────────

/// `LDI/MOV/MOVW`（手册 LDI p.90 / MOV p.96 / MOVW p.97）：寄存器值搬对了。
#[test]
fn ldi_mov_movw_load_registers() {
    let mut m = run(&[
        ldi(16, 0x5A),
        mov(17, 16),
        ldi(18, 0x11),
        ldi(19, 0x22),
        movw(20, 18),
        rjmp(-1),
    ]);
    assert_eq!(m.reg(16), 0x5A);
    assert_eq!(m.reg(17), 0x5A);
    assert_eq!(m.reg(20), 0x11, "MOVW 低字节");
    assert_eq!(m.reg(21), 0x22, "MOVW 高字节");
    let _ = &mut m;
}

/// `LDS/STS`（手册 p.91/p.139）：数据地址是**第二字**，且 `0x0100+` 是 SRAM。
#[test]
fn lds_sts_direct_data_space() {
    let mut words = vec![ldi(16, 0xA5)];
    words.extend(sts(16, 0x0100));
    words.extend(lds(17, 0x0100));
    words.push(rjmp(-1));
    let m = run(&words);
    assert_eq!(m.reg(17), 0xA5, "LDS 读回 STS 写的值");
    assert_eq!(m.data(0x0100).unwrap(), 0xA5);
}

/// `IN/OUT`（手册 p.80/p.105）：`A` 是 **I/O 地址** ⇒ 数据地址 = `A + 0x20`。
#[test]
fn in_out_use_io_address_offset() {
    let words = [
        ldi(16, 0x0F),
        out(0x05, 16), // I/O 0x05 = 数据 0x25（PORTB）
        inp(17, 0x05),
        // SBI/CBI 也用 I/O 地址：I/O 0x08 = 数据 0x28（PORTC）
        sbi(0x08, 3),
        cbi(0x08, 0),
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!(m.reg(17), 0x0F, "OUT 后 IN 读回");
    assert_eq!(m.data(0x25).unwrap(), 0x0F, "OUT 写的是数据地址 0x05+0x20");
    assert_eq!(
        m.data(0x28).unwrap(),
        0b0000_1000,
        "SBI/CBI 也按 I/O 地址 +0x20 落到数据空间"
    );
}

/// `PUSH/POP`（手册 p.107/p.106）：后减/先增的栈语义与 LIFO 顺序。
#[test]
fn push_pop_stack_semantics() {
    let words = [
        ldi(16, 0x11),
        ldi(17, 0x22),
        ldi(28, 0xFF), // SPL = 0xFF
        out(0x3D, 28), // I/O 0x3D = 数据 0x5D（SPL）
        ldi(28, 0x08), // SPH = 0x08
        out(0x3E, 28), // 数据 0x5E
        push(16),
        push(17),
        pop(18),
        pop(19),
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!((m.reg(18), m.reg(19)), (0x22, 0x11), "LIFO：后进先出");
    // PUSH 先写 (SP) 再 SP-1：第一个 PUSH 写到 0x08FF、第二个到 0x08FE
    assert_eq!(m.data(0x08FF).unwrap(), 0x11);
    assert_eq!(m.data(0x08FE).unwrap(), 0x22);
    // 两次 PUSH + 两次 POP 后 SP 回到 0x08FF
    assert_eq!((m.data(0x5D).unwrap(), m.data(0x5E).unwrap()), (0xFF, 0x08));
}

// ───────────────────────── 算术 + 标志位 ─────────────────────────

/// `ADD/ADC`（手册 p.24/p.23）：16 位加法用 `ADD` 低字节 + `ADC` 高字节，进位链正确；
/// 同时核对 `C/Z` 标志（`Z` 是普通零判断，不是链式）。
#[test]
fn add_adc_chain_and_flags() {
    let words = [
        // r24:r25 = 0x12FF，r26:r27 = 0x0001 ⇒ 0x1300
        ldi(24, 0xFF),
        ldi(25, 0x12),
        ldi(26, 0x01),
        ldi(27, 0x00),
        add(24, 26), // 低字节：0xFF + 0x01 = 0x00，C=1
        adc(25, 27), // 高字节：0x12 + 0x00 + C = 0x13
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!(
        (m.reg(24), m.reg(25)),
        (0x00, 0x13),
        "0x12FF + 0x0001 = 0x1300"
    );
    assert!(
        !m.flag(sreg::C),
        "高字节 0x12+0+1=0x13 没有进位出 bit7 ⇒ C=0"
    );
    assert!(!m.flag(sreg::Z), "结果 0x1300 非 0 ⇒ Z=0");
}

/// `SUB/SBC`（手册 p.141/p.114）：16 位减法借位链；再核对 `CP/CPC`（p.64/p.65）的
/// **Z 链式**语义（多字节相等判断靠它：`CP` 与 `CPC` 都为 0 ⇒ Z=1）。
#[test]
fn sub_sbc_chain_and_cp_cpc_z_chain() {
    let words = [
        // r24:r25 = 0x0100，r26:r27 = 0x0001 ⇒ SUB 低字节借位 0x00-0x01 = 0xFF、C=1
        ldi(24, 0x00),
        ldi(25, 0x01),
        ldi(26, 0x01),
        ldi(27, 0x00),
        sub(24, 26),
        sbc(25, 27),
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!(
        (m.reg(24), m.reg(25)),
        (0xFF, 0x00),
        "0x0100 - 0x0001 = 0x00FF"
    );

    // CP/CPC：两字节都相等 ⇒ Z 必须保持 1（CPC 的 Z 与之前的 Z 相与）
    let words = [
        ldi(24, 0x34),
        ldi(25, 0x12),
        ldi(26, 0x34),
        ldi(27, 0x12),
        cp(24, 26),
        cpc(25, 27),
        breq(1), // 相等 ⇒ 跳过 RJMP 直接到停机点
        rjmp(-1),
        rjmp(-1),
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(1000).unwrap();
    assert!(
        m.flag(sreg::Z),
        "CP+CPC 两字节相等 ⇒ Z=1（CPC 的 Z 链式语义，手册 p.65）"
    );
    assert!(!m.flag(sreg::C), "相等 ⇒ 无借位 ⇒ C=0");

    // 高字节不等 ⇒ Z=0（CPC 的 Z 被清）
    let words = [
        ldi(24, 0x34),
        ldi(25, 0x12),
        ldi(26, 0x34),
        ldi(27, 0x13),
        cp(24, 26),
        cpc(25, 27),
        rjmp(-1),
    ];
    let m = run(&words);
    assert!(!m.flag(sreg::Z), "高字节不等 ⇒ Z=0");
    assert!(m.flag(sreg::C), "0x1234 < 0x1334 ⇒ 借位 C=1（无符号比较）");
}

/// `SUBI/SBCI/CPI`（手册 p.142/p.115/p.66）：立即数减法的借位链与立即数比较。
#[test]
fn subi_sbci_cpi_immediate() {
    let words = [
        ldi(24, 0x00),
        ldi(25, 0x01),
        subi(24, 0x01), // 0x00 - 0x01 ⇒ 0xFF、C=1
        sbci(25, 0x00), // 0x01 - 0x00 - C ⇒ 0x00
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!((m.reg(24), m.reg(25)), (0xFF, 0x00), "SBCI 的借位链");

    let words = [ldi(16, 42), cpi(16, 42), breq(1), rjmp(-1), rjmp(-1)];
    let m = run(&words);
    // 走到第二个 RJMP . 说明 BREQ 成立（Z=1）；用 PC 判断：停机在最后一条
    assert_eq!(
        m.pc(),
        4,
        "`CPI 42,42` ⇒ Z=1 ⇒ BREQ 跳过 RJMP，停在最后一个自环"
    );
}

/// `MUL`（手册 p.98）：8×8 → 16 位进 `R1:R0`；`C = R15`、`Z = 结果为 0`。
#[test]
fn mul_unsigned_8x8_into_r1_r0() {
    let words = [ldi(16, 0x10), ldi(17, 0x10), mul(16, 17), rjmp(-1)];
    let m = run(&words);
    assert_eq!((m.reg(0), m.reg(1)), (0x00, 0x01), "0x10 × 0x10 = 0x0100");
    assert!(!m.flag(sreg::C), "R15 = 0 ⇒ C=0");
    assert!(!m.flag(sreg::Z), "结果非 0 ⇒ Z=0");

    let words = [ldi(16, 0x00), ldi(17, 0x55), mul(16, 17), rjmp(-1)];
    let m = run(&words);
    assert!(m.flag(sreg::Z), "乘 0 ⇒ 结果 0 ⇒ Z=1");
}

/// `AND/OR/EOR/COM/INC/LSR/ROR`（手册 p.26/p.103/p.73/p.63/p.81/p.95/p.113）与标志。
#[test]
fn logic_shift_flags() {
    // EOR 自己 ⇒ 0 ⇒ Z=1；AND/OR 的 V 恒 0
    let words = [ldi(16, 0xAA), eor(16, 16), rjmp(-1)];
    let m = run(&words);
    assert_eq!(m.reg(16), 0);
    assert!(m.flag(sreg::Z) && !m.flag(sreg::V), "EOR 自身 ⇒ Z=1、V=0");

    // COM：0x0F ⇒ 0xF0；C=1、V=0（手册 p.63）
    let words = [ldi(16, 0x0F), com(16), rjmp(-1)];
    let m = run(&words);
    assert_eq!(m.reg(16), 0xF0);
    assert!(m.flag(sreg::C), "COM 置 C=1（手册 p.63）");

    // INC：0x7F ⇒ 0x80 ⇒ V=1（手册 p.81：V = (R == 0x80)）
    let words = [ldi(16, 0x7F), inc(16), rjmp(-1)];
    let m = run(&words);
    assert_eq!(m.reg(16), 0x80);
    assert!(m.flag(sreg::V), "0x7F+1 ⇒ 0x80 ⇒ 有符号溢出 V=1");

    // LSR：0x81 ⇒ 0x40、C=1（旧 bit0）、N=0、V=C=1（手册 p.95）
    let words = [ldi(16, 0x81), lsr(16), rjmp(-1)];
    let m = run(&words);
    assert_eq!(m.reg(16), 0x40);
    assert!(
        m.flag(sreg::C) && m.flag(sreg::V) && !m.flag(sreg::N),
        "LSR 的标志"
    );

    // ROR：带 C 右环移（先让 C=1，然后 0x00 ROR ⇒ 0x80）
    let words = [
        ldi(16, 0x01),
        ldi(17, 0xFF),
        add(16, 17), // C=1
        ldi(18, 0x00),
        ror(18),
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!(m.reg(18), 0x80, "ROR 把 C 移进 bit7（手册 p.113）");
}

/// `AND/OR`（手册 p.26/p.103）：逐位与/或；`V=0`、`H/C` 不受影响。
#[test]
fn and_or_bitwise_and_flags() {
    let words = [
        ldi(16, 0x0F),
        ldi(17, 0x30),
        and(16, 17), // 0x0F & 0x30 = 0x00 ⇒ Z=1
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!(m.reg(16), 0x00);
    assert!(
        m.flag(sreg::Z) && !m.flag(sreg::V),
        "AND：结果 0 ⇒ Z=1、V=0"
    );

    let words = [ldi(16, 0x0F), ldi(17, 0x30), or(16, 17), rjmp(-1)];
    let m = run(&words);
    assert_eq!(m.reg(16), 0x3F, "0x0F | 0x30 = 0x3F");
}

// ───────────────────────── 分支 / 调用 / 跳过 ─────────────────────────

/// `JMP`（手册 p.82）：22 位字地址、2 字指令。
fn jmp_words(target: u16) -> [u16; 2] {
    [0x940C, target]
}

/// `CALL`（手册 p.53）：22 位字地址；返回地址 = `PC+2`（2 字指令）。
fn call_words(target: u16) -> [u16; 2] {
    [0x940E, target]
}

/// `RCALL/RET`（手册 p.108/p.109）：压 `PC+1`、`RET` 弹回下一条。
#[test]
fn rcall_and_ret_roundtrip() {
    let words = [
        rcall(3),      // PC0：目标 = 0+1+3 = 4；压返回地址 1
        rjmp(-1),      // PC1：返回后停在这里
        rjmp(-1),      // PC2（不用）
        rjmp(-1),      // PC3（不用）
        ldi(16, 0x42), // PC4
        RET,           // PC5
    ];
    let m = run_with_sp(&words);
    let stop = Stop::Halted { steps: m.steps() };
    assert_eq!(
        stop,
        Stop::Halted { steps: 4 },
        "RCALL → LDI → RET → RJMP .（共 4 条）"
    );
    assert_eq!(m.reg(16), 0x42);
    assert_eq!(m.pc(), 1, "RET 回到 RCALL 的下一条（PC=1）");
}

/// `JMP`（p.82）：绝对跳到目标字地址。
#[test]
fn jmp_absolute() {
    let words = [
        jmp_words(3)[0],
        jmp_words(3)[1],
        rjmp(-1), // 不应执行
        ldi(16, 0x11),
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!(m.reg(16), 0x11, "JMP 到了 PC=3");
}

/// `CALL`（p.53）：压 `PC+2`，`RET` 回到 CALL 的下一条。
#[test]
fn call_absolute_and_return() {
    let words = [
        call_words(3)[0],
        call_words(3)[1],
        rjmp(-1), // 返回后停这里
        ldi(16, 0x77),
        RET,
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_data(0x5D, &[0xFF, 0x08]).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.reg(16), 0x77);
    assert_eq!(m.pc(), 2, "CALL 的返回地址是 PC+2（CALL 是 2 字指令）");
}

/// `BRBS/BRBC`（p.32/p.31）：`BRCS/BRCC`（C=1/C=0）与 `BREQ/BRNE`（Z）都按
/// "`PC ← PC + k + 1`（相对下一条）"跳。
#[test]
fn branch_conditions() {
    // 0x00 - 0x01 ⇒ C=1（借位）
    let words = [
        ldi(16, 0x00),
        ldi(17, 0x01),
        sub(16, 17), // C=1
        brcs(1),     // C=1 ⇒ 跳过下一条，去 PC=5
        rjmp(-1),    // PC4（不该停这里）
        rjmp(-1),    // PC5
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.pc(), 5, "BRCS 在 C=1 时跳");

    // 相等 ⇒ Z=1 ⇒ BREQ 跳；不相等 ⇒ BRNE 跳
    let words = [
        ldi(16, 0x05),
        cpi(16, 0x05), // Z=1
        breq(1),
        rjmp(-1),
        rjmp(-1),
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.pc(), 4, "BREQ 在 Z=1 时跳");

    let words = [
        ldi(16, 0x05),
        cpi(16, 0x06), // Z=0
        brne(1),
        rjmp(-1),
        rjmp(-1),
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.pc(), 4, "BRNE 在 Z=0 时跳");

    // BRCC（C=0）
    let words = [
        ldi(16, 0x05),
        ldi(17, 0x01),
        sub(16, 17), // 无借位 ⇒ C=0
        brcc(1),
        rjmp(-1),
        rjmp(-1),
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.pc(), 5, "BRCC 在 C=0 时跳");
}

/// **跳过指令要按"下一条指令的字数"跳**（手册 SBRS p.122 / SBIC p.117 等：
/// 若下一条是 2 字指令，则整条跳过）：`SBRS` 跳过一个 `LDS`（2 字）。
#[test]
fn skip_instructions_skip_whole_two_word_instruction() {
    let mut words = vec![ldi(16, 0x01), sbrs(16, 0)]; // bit0=1 ⇒ 跳过下一条
    words.extend(lds(17, 0x0100)); // 2 字指令：必须整条跳过
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_data(0x0100, &[0x55]).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.reg(17), 0, "被 SBRS 跳过的 LDS 没有执行");
    assert_eq!(
        m.pc(),
        4,
        "跳过 2 字指令后停在 PC=4（SBRS@1、LDS 占 PC2-3、RJMP@4）"
    );

    // SBRC：bit 为 0 时跳过
    let mut words = vec![ldi(16, 0x01), sbrc(16, 1)];
    words.extend(lds(17, 0x0100));
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_data(0x0100, &[0x66]).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.reg(17), 0, "SBRC 在 bit 清零时跳过 LDS");

    // SBIS/SBIC：I/O 地址（PIND = 数据 0x29 ⇒ I/O 0x09）
    let words = [
        sbis(0x09, 2), // PIND.2 = 1 ⇒ 跳过下一条
        ldi(16, 0x00),
        ldi(16, 0x01),
        rjmp(-1),
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_data(0x29, &[0b0000_0100]).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.reg(16), 0x01, "SBIS 在位置 1 时跳过 `LDI 0`");

    let words = [
        sbic(0x09, 3), // PIND.3 = 0 ⇒ 跳过下一条
        ldi(17, 0x00),
        ldi(17, 0x02),
        rjmp(-1),
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_data(0x29, &[0b0000_0000]).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.reg(17), 0x02, "SBIC 在位清零时跳过 `LDI 0`");

    // 最后：SBRS 跳过的若是 1 字指令，只跳 1 字
    let words = [
        ldi(16, 0x01),
        sbrs(16, 0),
        ldi(17, 0x00),
        ldi(17, 0x03),
        rjmp(-1),
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.reg(17), 0x03);
}

/// `SBIW`（p.119）：`R[d+1]:Rd ← R[d+1]:Rd - K`；循环计数器用它递减（后端 `every` 的
/// 软件计数器就靠 `SBIW` + `BRNE`）。
#[test]
fn sbiw_decrements_word() {
    let words = [
        ldi(24, 0x01),
        ldi(25, 0x00), // r25:r24 = 0x0001
        sbiw(24, 1),   // ⇒ 0x0000，Z=1
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!((m.reg(24), m.reg(25)), (0x00, 0x00));
    assert!(m.flag(sreg::Z), "SBIW 结果为零 ⇒ Z=1");

    let words = [
        ldi(24, 0x00),
        ldi(25, 0x01), // 0x0100
        sbiw(24, 1),   // ⇒ 0x00FF
        rjmp(-1),
    ];
    let m = run(&words);
    assert_eq!((m.reg(24), m.reg(25)), (0xFF, 0x00));
    assert!(!m.flag(sreg::C), "0x0100 >= 1 ⇒ 无借位");
}

// ───────────────────────── SEI/CLI/RETI ─────────────────────────

/// `SEI/CLI`（p.124/p.57）只改 `I` 位；`RETI`（p.110）弹返回地址并置 `I`。
#[test]
fn sei_cli_reti_touch_i_flag() {
    let words = [SEI, rjmp(-1)];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(10).unwrap();
    assert!(m.flag(sreg::I), "SEI 置 I");

    let words = [SEI, CLI, rjmp(-1)];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(10).unwrap();
    assert!(!m.flag(sreg::I), "CLI 清 I");

    let words = [
        rcall(3),
        rjmp(-1),
        rjmp(-1),
        rjmp(-1),
        CLI,  // 先把 I 清掉
        RETI, // 返回 + 置 I
    ];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_data(0x5D, &[0xFF, 0x08]).unwrap();
    m.run(100).unwrap();
    assert!(m.flag(sreg::I), "RETI 置 I（手册 p.110）");
    assert_eq!(m.pc(), 1);
}

// ───────────────────────── 停机 / 错误 / ADC 模型 / 轨迹 ─────────────────────────

/// `RJMP .` 是后端约定的停机点 ⇒ `run` 返回 [`Stop::Halted`]（而不是跑到步数上限）。
#[test]
fn run_detects_self_jump_as_halt() {
    let mut m = Machine::new(&bytes(&[rjmp(-1)])).unwrap();
    assert_eq!(m.run(100).unwrap(), Stop::Halted { steps: 1 });
}

/// 不在停机点、又跑不完的程序 ⇒ [`Stop::StepLimit`]（**不假装成功**）。
#[test]
fn run_reports_step_limit_for_endless_forward_loop() {
    let words = [rjmp(0), rjmp(-2)]; // PC0 → 1；PC1 → 0（回跳，不是自环）
    let mut m = Machine::new(&bytes(&words)).unwrap();
    assert_eq!(m.run(10).unwrap(), Stop::StepLimit { steps: 10 });
}

/// 未覆盖的指令必须**报错**（点名 PC 与机器字），绝不当 `NOP` 跳过。
#[test]
fn unknown_opcode_is_an_error_not_nop() {
    // 0x0000（NOP 之外的 0x0000 编码；本解释器不实现 NOP）⇒ 点名
    let mut m = Machine::new(&bytes(&[0x0000])).unwrap();
    assert_eq!(
        m.step(),
        Err(SimError::UnsupportedOpcode {
            pc: 0,
            word: 0x0000
        })
    );
    // 0x9600 = ADIW 段（后端没发射 ⇒ 本解释器有意不实现）⇒ 也要点名
    let mut m = Machine::new(&bytes(&[0x9600])).unwrap();
    assert!(matches!(
        m.step(),
        Err(SimError::UnsupportedOpcode {
            pc: 0,
            word: 0x9600
        })
    ));
    // 奇数长度的程序在装载期就报错
    assert!(matches!(
        Machine::new(&[0x00]),
        Err(SimError::OddProgramLength { bytes: 1 })
    ));
    // PC 跑出程序范围
    let mut m = Machine::new(&bytes(&[])).unwrap();
    assert!(matches!(
        m.step(),
        Err(SimError::PcOutOfRange { pc: 0, words: 0 })
    ));
}

/// **ADC 外设模型**：写 `ADCSRA.ADSC=1` ⇒ 立即完成（清 `ADSC`），结果按
/// `ADCL`（低 8 位）/`ADCH`（高 2 位）放好（见模块头"外设模型"与数据手册 §23.9.3 p.219）。
#[test]
fn adc_model_completes_conversion_and_splits_into_adcl_adch() {
    let mut words = vec![ldi(16, 0x80 | 0x07)]; // ADEN | ADPS=111（与后端初始化同形状）
    words.extend(sts(16, 0x7A));
    words.push(ldi(16, 0x80 | 0x07 | 0x40)); // 再置 ADSC 启动一次转换
    words.extend(sts(16, 0x7A));
    words.extend(lds(17, 0x78)); // ADCL
    words.extend(lds(18, 0x79)); // ADCH
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_adc_value(0x2A5);
    m.run(100).unwrap();
    assert_eq!(m.reg(17), 0xA5, "ADCL = 低 8 位");
    assert_eq!(m.reg(18), 0x02, "ADCH = 高 2 位");
    assert_eq!(
        m.data(0x7A).unwrap() & 0x40,
        0,
        "ADSC 被外设模型清零（否则后端轮询会死等）"
    );
}

/// 执行轨迹（[`Machine::set_trace`]）：记录执行过的**字地址**，用来断言"某段代码到底
/// 有没有被执行"（短路语义的语义级证据）。
#[test]
fn trace_records_executed_pc_word_addresses() {
    let words = [ldi(16, 0x01), rjmp(-1)];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_trace(true);
    m.run(10).unwrap();
    assert_eq!(m.trace(), &[0, 1], "记录的是字地址 0、1");
}

// ───────────────────────── Timer0 + 中断派发 + 周期模型（2026-11-01）─────────────────────────
//
// 寄存器数据地址与页号见模块头"外设模型"：TCCR0B=0x45（Table 14-9 p.87）、TCNT0=0x46、
// TIFR0=0x55（TOV0 bit0，写 1 清零，p.88）、TIMSK0=0x6E（TOIE0 bit0，p.88）；
// TIMER0 OVF 向量 = Vector No.17（0 起算 16）⇒ 字地址 32（Table 11-1 p.49）。

/// 把 `sts`（2 字）写成 Vec 的辅助：`ldi r16,val; STS addr,r16`。
fn write_reg(words: &mut Vec<u16>, addr: u16, val: u8) {
    words.push(ldi(16, val));
    words.extend(sts(16, addr));
}

/// 同 [`Machine::new`]，但先把栈顶设成 `0x08FF`（ISR 的 `RETI`/`PUSH/POP` 需要栈）。
fn machine_with_sp(words: &[u16]) -> Machine {
    let mut m = Machine::new(&bytes(words)).expect("装载");
    m.set_data(0x5D, &[0xFF, 0x08]).expect("SPL/SPH");
    m
}

/// **每条指令的周期数**（数据手册 §31 p.281-284 的 Cycles 列）：
/// `LDI`1 + `STS`2 + `LDS`2 + `ADD`1 + `PUSH`2 + `POP`2 + `MUL`2 + `RJMP`2 = 14。
#[test]
fn instruction_cycles_match_datasheet_table() {
    let mut words = vec![ldi(16, 1)];
    words.extend(sts(16, 0x0100));
    words.extend(lds(17, 0x0100));
    words.push(add(18, 17));
    words.push(push(18));
    words.push(pop(19));
    words.push(mul(16, 17));
    words.push(rjmp(-1)); // 自环 = 停机点（RJMP 2 周期）
    let mut m = machine_with_sp(&words);
    assert_eq!(m.run(10).unwrap(), Stop::Halted { steps: 8 });
    assert_eq!(m.cycles(), 1 + 2 + 2 + 1 + 2 + 2 + 2 + 2);
}

/// **分支/跳过的周期随"是否真的跳"变化**（数据手册 p.282：`BRBS/BRBC` 1/2；
/// `SBRS` 等跳过类 1/2/3）。
#[test]
fn branch_and_skip_cycles_depend_on_taken() {
    // `BREQ` 不跳（Z=0）1 周期；`BREQ` 跳（Z=1）2 周期
    let words = vec![ldi(16, 1), cpi(16, 2), breq(1), ldi(17, 0), rjmp(-1)];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(10).unwrap();
    assert_eq!(m.cycles(), 1 + 1 + 1 + 1 + 2, "未跳的分支算 1 周期");

    let words = vec![ldi(16, 1), cpi(16, 1), breq(1), ldi(17, 0), rjmp(-1)];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(10).unwrap();
    // 跳过分支 2 周期 + 跳过的那条 `LDI` 不执行
    assert_eq!(m.cycles(), 1 + 1 + 2 + 2, "跳的分支算 2 周期");

    // SBRS 跳过一条 1 字指令 = 2 周期；跳过一条 2 字 `LDS` = 3 周期（p.282）
    let words = vec![ldi(16, 1), sbrs(16, 0), ldi(17, 0), rjmp(-1)];
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(10).unwrap();
    assert_eq!(m.cycles(), 1 + 2 + 2, "SBRS 跳过 1 字指令 = 2 周期");

    let mut words = vec![ldi(16, 1), sbrs(16, 0)];
    words.extend(lds(17, 0x0100));
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(10).unwrap();
    assert_eq!(m.cycles(), 1 + 3 + 2, "SBRS 跳过 2 字 LDS = 3 周期");
}

/// **Timer0 计数与溢出**：`clk/1`（`CS=001`）+ `TCNT0=0xFE` ⇒ 2 个定时器时钟后
/// `255→0` 置 `TIFR0.TOV0`（数据手册 §14.9.7 p.88）。没有使能 `TIMSK0` ⇒ **不派发**。
#[test]
fn timer0_counts_and_sets_tov0_without_dispatch() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x01); // TCCR0B ← clk/1
    write_reg(&mut words, 0x46, 0xFE); // TCNT0 ← 0xFE
    words.push(ldi(17, 0)); // 第 1 个定时器时钟：0xFE→0xFF
    words.push(ldi(18, 0)); // 第 2 个定时器时钟：0xFF→0x00 ⇒ TOV0
    write_reg(&mut words, 0x45, 0x00); // TCCR0B ← 停止计时器
    write_reg(&mut words, 0x46, 0x00); // TCNT0 ← 0（冻在已知值，便于断言）
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.run(100).unwrap();
    assert_eq!(
        m.data(0x46).unwrap(),
        0x00,
        "TCNT0 溢出后回 0（随后停表冻住）"
    );
    assert_ne!(m.data(0x55).unwrap() & 0x01, 0, "TIFR0.TOV0 应当置位");
    assert_eq!(m.interrupts_taken(), 0, "TIMSK0.TOIE0=0 ⇒ 不派发");
    // 周期：写寄存器 4 组各 3（1+2）+ 两条 LDI 1 + RJMP 2 = 16
    assert_eq!(m.cycles(), 3 + 3 + 1 + 1 + 3 + 3 + 2);
}

/// **`TCCR0B` 的预分频选择真的生效**（Table 14-9 p.87）：`clk/8` 时每 8 个 CPU 周期 +1。
///
/// 注意：预分频器按手册是**自由运行**的（§16.2 p.114：与 CS 无关、Timer0/1 共享），所以
/// 使能后第一个计数出现在 1..N 个周期内、相位取决于使能时刻；本测试用**足够长的窗口**
/// 断言平均速率（窗口内计数 ≈ 窗口周期数 / N，允许 ±2 的相位/整指令边界误差）。
#[test]
fn timer0_prescaler_selects_rate() {
    // clk/8：800 个 CPU 周期 ≈ 100 个定时器时钟
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x02); // TCCR0B ← clk/8
    write_reg(&mut words, 0x46, 0x00); // TCNT0 ← 0
    words.extend(spin_loop()); // 不 halt，让时间继续走
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run(10).expect("执行初始化（step limit 正常）");
    let prev = m.data(0x46).expect("TCNT0");
    m.run_for_cycles(800).expect("800 个 CPU 周期");
    let now = m.data(0x46).expect("TCNT0");
    let ticks = now.wrapping_sub(prev);
    assert!(
        (98..=102).contains(&ticks),
        "clk/8：800 个 CPU 周期应当约 100 个定时器时钟（实际 {ticks}；从 {prev} 到 {now}）"
    );

    // clk/1：100 个 CPU 周期 ≈ 100 次计数
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x01);
    write_reg(&mut words, 0x46, 0x00);
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run(10).expect("执行初始化");
    let prev = m.data(0x46).expect("TCNT0");
    m.run_for_cycles(100).expect("100 个 CPU 周期");
    let now = m.data(0x46).expect("TCNT0");
    let ticks = now.wrapping_sub(prev);
    assert!(
        (98..=104).contains(&ticks),
        "clk/1：100 个 CPU 周期应当约 100 次计数（实际 {ticks}；从 {prev} 到 {now}）"
    );
}

/// **Timer0 溢出 ⇒ 真正派发中断**：`TIMSK0.TOIE0=1` + `SEI`，向量 16（字 32）放 `RETI`；
/// 断言 `interrupts_taken ≥ 1`、执行轨迹里出现向量字地址 32、且 flag 被硬件清掉。
#[test]
fn timer0_overflow_dispatches_to_vector_and_reti_returns() {
    let mut words = vec![jmp_words(3)[0], jmp_words(3)[1], 0x0000]; // 向量表头 3 字（main 在 3）
    let mut main = Vec::new();
    write_reg(&mut main, 0x45, 0x01); // TCCR0B ← clk/1
    write_reg(&mut main, 0x46, 0xFE); // TCNT0 ← 0xFE
    write_reg(&mut main, 0x6E, 0x01); // TIMSK0 ← TOIE0
    main.push(SEI);
    main.push(ldi(17, 0)); // 循环：1 周期
    main.push(rjmp(-2)); // 回上一条（2 周期）
    let main_at = words.len();
    assert_eq!(main_at, 3);
    words.extend(main);
    // 向量 16（Timer0 OVF）= 字地址 32：这里是 ISR 入口，只有 RETI
    while words.len() < 32 {
        words.push(0x0000);
    }
    words.push(RETI);
    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    // 循环不退出 ⇒ 跑满步数；期间应当多次溢出/派发
    assert!(matches!(m.run(5_000).unwrap(), Stop::StepLimit { .. }));
    assert!(
        m.interrupts_taken() >= 3,
        "clk/1 + TCNT0=0xFE 应当反复溢出派发（实际 {} 次）",
        m.interrupts_taken()
    );
    assert!(
        m.trace().contains(&32),
        "执行轨迹里应当出现向量字地址 32（ISR 入口）"
    );
    assert!(m.flag(sreg::I), "RETI 之后 I 应当重新为 1");
    assert_eq!(
        m.data(0x55).unwrap() & 0x01,
        0,
        "硬件响应向量时清 TOV0（p.15/p.88）"
    );
}

/// **`I=0` 时不派发，但 flag 会记住**（数据手册 p.15："if an interrupt condition occurs while
/// the global interrupt enable bit is cleared, the corresponding interrupt flag will be set and
/// remembered"）。
#[test]
fn timer0_interrupt_pends_while_i_cleared() {
    let mut words = vec![jmp_words(3)[0], jmp_words(3)[1], 0x0000];
    let mut main = Vec::new();
    write_reg(&mut main, 0x45, 0x01);
    write_reg(&mut main, 0x46, 0xFE);
    write_reg(&mut main, 0x6E, 0x01); // TOIE0 使能
    main.push(CLI); // 但全局中断关了
    main.push(ldi(17, 0));
    main.push(rjmp(-2));
    words.extend(main);
    while words.len() < 32 {
        words.push(0x0000);
    }
    words.push(RETI);
    let mut m = Machine::new(&bytes(&words)).unwrap();
    assert!(matches!(m.run(2_000).unwrap(), Stop::StepLimit { .. }));
    assert_eq!(m.interrupts_taken(), 0, "I=0 ⇒ 一次都不派发");
    assert_ne!(m.data(0x55).unwrap() & 0x01, 0, "TOV0 被记住（不会被清）");
}

/// **`SEI` 后那条指令先执行完才响应挂起中断**（数据手册 p.16 原句）。
#[test]
fn sei_delays_dispatch_by_one_instruction() {
    let mut words = vec![jmp_words(3)[0], jmp_words(3)[1], 0x0000];
    let mut main = Vec::new();
    write_reg(&mut main, 0x6E, 0x01); // TIMSK0 ← TOIE0（TIFR0.TOV0 由 set_data 预置）
    main.push(SEI);
    let marker_pc = (3 + main.len()) as u16;
    main.push(ldi(17, 0x42)); // SEI 后第一条指令：必须先执行
    main.push(rjmp(-2));
    words.extend(main);
    while words.len() < 32 {
        words.push(0x0000);
    }
    words.push(RETI);
    let mut m = machine_with_sp(&words);
    m.set_data(0x55, &[0x01]).unwrap(); // 预置 TIFR0.TOV0=1（挂起）
    m.set_trace(true);
    assert!(matches!(m.run(200).unwrap(), Stop::StepLimit { .. }));
    let trace = m.trace();
    let marker_at = trace
        .iter()
        .position(|pc| *pc == marker_pc)
        .expect("SEI 后那条 LDI 应当执行");
    let isr_at = trace.iter().position(|pc| *pc == 32).expect("应当进 ISR");
    assert!(
        isr_at > marker_at,
        "SEI 后面的指令（PC={marker_pc}）应当先于 ISR（PC=32）执行：{trace:?}"
    );
}

/// `TIFR0` 是**写 1 清零**（数据手册 p.88）：写 1 清 flag、写 0 不动。
#[test]
fn tifr0_write_one_clears_flag() {
    // 写 1 清 TOV0
    let mut words = Vec::new();
    write_reg(&mut words, 0x55, 0x01); // STS TIFR0,1
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_data(0x55, &[0b0000_0111]).unwrap(); // 三个 flag 都预置
    m.run(100).unwrap();
    assert_eq!(
        m.data(0x55).unwrap() & 0b111,
        0b110,
        "只有写 1 的 TOV0 被清"
    );

    // 写 0 不清（值仍是 0b101）
    let mut words = Vec::new();
    write_reg(&mut words, 0x55, 0x00);
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.set_data(0x55, &[0b101]).unwrap();
    m.run(100).unwrap();
    assert_eq!(m.data(0x55).unwrap() & 0b111, 0b101, "写 0 不是清除命令");
}

/// `RETI` 的周期是 4（数据手册 p.284）、并且置 `I`（p.15）。
#[test]
fn reti_costs_four_cycles_and_sets_i() {
    let words = [rcall(3), rjmp(-1), rjmp(-1), rjmp(-1), CLI, RETI];
    let m = run_with_sp(&words);
    // RCALL 3 + CLI 1 + RETI 4 + 返回后的 RJMP 2 = 10；中间被 RETI 返回后 PC=1 停
    assert_eq!(m.cycles(), 3 + 1 + 4 + 2);
    assert!(m.flag(sreg::I));
}

/// **`SREG` 真的映射在数据地址 0x5F（I/O 0x3F）**：`OUT SREG,r` 改的必须是 CPU 标志本身，
/// `IN r,SREG` 读到的也必须是它 —— ISR 的 `IN r0,SREG`/`OUT SREG,r0` 现场保存靠这条。
#[test]
fn sreg_is_mapped_at_io_0x3f_and_data_0x5f() {
    // OUT SREG ← 0x02（Z=1）⇒ 机器的 Z 标志真的置位；再 IN r16,SREG 读回 0x02
    let words = [ldi(16, 0x02), out(0x3F, 16), inp(17, 0x3F), rjmp(-1)];
    let m = run(&words);
    assert!(m.flag(sreg::Z), "`OUT SREG,r` 应当改到 CPU 的 Z 标志");
    assert_eq!(m.reg(17), 0x02, "`IN r,SREG` 应当读回同一份 SREG");
    assert_eq!(
        m.data(0x5F).unwrap(),
        0x02,
        "数据空间 0x5F 与 SREG 是同一份"
    );
}

// ────────────── ISR 现场保存 `Z` 的必要性（task-25 的机制验证）──────────────
//
// 背景：`zl-cgen-avr` 的 Timer0 ISR 在 `every` 存在时保存 `Z`（r30:r31，2026-11-01 起
// 无条件保存）。这两条测试用手写指令流把"保存 vs 不保存"的差别跑出来：
// 主程序把 `Z` 指向 SRAM 0x0300（里面是 0xAB）循环读它；Timer0 溢出中断进来后
// **故意把 Z 改成 0**。ISR 保存/恢复 Z ⇒ 主程序读到的始终是 0xAB；不保存 ⇒ 之后读到别处的 0。

/// `LD Rd,Z` 编码（`1000 000d dddd 0000`）。
fn ld_z(d: u8) -> u16 {
    0x8000 | (u16::from(d) << 4)
}

/// 主程序（`Z=0x0300`、循环 200 次累加 `(Z)`）+ Timer0 溢出中断；`isr` 是 ISR 的指令序列。
fn z_across_isr_program(isr: &[u16]) -> Machine {
    let mut words = vec![jmp_words(3)[0], jmp_words(3)[1], 0x0000]; // 跳到 main（字 3）
    let mut main = Vec::new();
    write_reg(&mut main, 0x45, 0x01); // TCCR0B ← clk/1
    write_reg(&mut main, 0x46, 0xFE); // TCNT0 ← 0xFE（很快溢出）
    write_reg(&mut main, 0x6E, 0x01); // TIMSK0 ← TOIE0
    main.push(SEI);
    main.push(ldi(30, 0x00)); // Z ← 0x0300
    main.push(ldi(31, 0x03));
    main.push(ldi(17, 0)); // 计数 = 0
    let loop_at = 3 + main.len();
    main.push(ld_z(16)); // L: LD r16,Z
    main.push(add(20, 16)); //    r20 += (Z)
    main.push(inc(17)); //    计数器++
    main.push(cpi(17, 200));
    main.push(brne(
        (loop_at as i16 - (loop_at as i16 + 5)).try_into().unwrap(),
    )); // 回 L
    main.push(rjmp(-1));
    words.extend(main);
    while words.len() < 32 {
        words.push(0x0000);
    }
    words.extend_from_slice(isr); // 向量 16（字 32）= ISR 入口
    let mut m = machine_with_sp(&words);
    m.set_data(0x0300, &[0xAB]).expect("SRAM 0x0300");
    m
}

/// **ISR 保存/恢复 `Z` ⇒ 主程序跨中断的间接读正确**：每次 `LD r16,Z` 都读到 0xAB，
/// 200 次累加 = `200 × 0xAB` 的低 8 位 = **0x98**。
#[test]
fn isr_that_saves_z_keeps_indirect_loads_correct() {
    // ISR：push r30/r31 → 故意把 Z 改成 0 → pop r31/r30 → RETI
    let isr = [
        push(30),
        push(31),
        ldi(30, 0x00),
        ldi(31, 0x00),
        pop(31),
        pop(30),
        RETI,
    ];
    let mut m = z_across_isr_program(&isr);
    assert!(matches!(m.run(100_000).unwrap(), Stop::Halted { .. }));
    assert!(m.interrupts_taken() >= 1, "期间应当发生过 Timer0 中断");
    assert_eq!(m.reg(17), 200, "主循环跑满 200 轮");
    assert_eq!(
        m.reg(20),
        (0xABu32 * 200 % 256) as u8,
        "ISR 保存了 Z ⇒ 200 次 `LD Z` 都读到 0xAB（0xAB×200 的低 8 位 = 0x98）"
    );
}

/// **ISR 不保存 `Z` ⇒ 主程序的间接读被 ISR 破坏**（这就是"必须保存 Z"的证据）：
/// 第一次中断之后 `Z` 变成 0、`LD r16,Z` 读到 `r0`（0）⇒ 累加结果不再是 0x98。
#[test]
fn isr_that_clobbers_z_corrupts_indirect_loads() {
    // ISR：故意把 Z 改成 0，**不**保存/恢复（模拟"少存 2 字节"的旧现场）
    let isr = [ldi(30, 0x00), ldi(31, 0x00), RETI];
    let mut m = z_across_isr_program(&isr);
    assert!(matches!(m.run(100_000).unwrap(), Stop::Halted { .. }));
    assert!(m.interrupts_taken() >= 1, "期间应当发生过 Timer0 中断");
    assert_ne!(
        m.reg(20),
        (0xABu32 * 200 % 256) as u8,
        "ISR 不保存 Z ⇒ 主程序后续 `LD Z` 读到错的数据（这正是必须保存 Z 的原因）"
    );
}

// ───────────────────────── USART0（收发 + 三个中断向量，task-29）─────────────────────────
//
// 寄存器数据地址与位/初值出处见模块头"USART0"：UCSR0A=0xC0（RXC0=bit7/TXC0=bit6/UDRE0=bit5，
// 初值 0x20）、UCSR0B=0xC1（RXCIE0=bit7/TXCIE0=bit6/UDRIE0=bit5/RXEN0=bit4/TXEN0=bit3）、
// UCSR0C=0xC2、UBRR0L/H=0xC4/0xC5、UDR0=0xC6（§19.10 p.159-162）；向量：USART RX=字 36、
// UDRE=字 38、TX=字 40（Table 11-1 p.49）。

/// 一小段忙等（`SUB1 r17; BRNE` ⇒ 每次迭代 3 周期），让 USART 时序往前走。
///
/// `n` 次迭代 = `1 + 3n` 周期左右（进出各 1 条指令）；默认 `UBRR0=0`/`U2X0=0` 时
/// 一位 16 周期、一帧 160 周期，所以 `n=100` 约 300 周期，够一帧。
fn usart_busy_loop(n: u8) -> Vec<u16> {
    vec![ldi(17, n), subi(17, 1), brne(-2)]
}

/// **写 `UDR0` 的时序**（L2，§19.6.3 p.151-152 / §19.10.1 p.159）：
/// 写下去只是装载**发送缓冲** ⇒ `UDRE0` **立刻变 0**、`TXC0=0`（还没发完）；
/// 一位时钟后数据搬进移位寄存器 ⇒ `UDRE0` 回 1；整帧（10 位）发完 ⇒ `TXC0=1`、字节进 TX 捕获。
#[test]
fn usart_tx_write_takes_udre_low_then_completes_frame() {
    let mut words = vec![ldi(16, b'A')];
    words.extend(sts(16, 0xC6)); // STS UDR0,r16（装载发送缓冲）
    words.extend(lds(18, 0xC0)); // LDS r18,UCSR0A：刚写完，UDRE0/TXC0 应当都是 0
    words.extend(usart_busy_loop(100)); // 忙等 ~300 周期 > 一帧 160
    words.extend(lds(19, 0xC0)); // LDS r19,UCSR0A：发完之后 UDRE0=1、TXC0=1
    words.push(rjmp(-1));
    let m = run(&words);
    assert_eq!(
        m.reg(18) & 0b0110_0000,
        0,
        "刚写 UDR0：UDRE0=0（缓冲占着）、TXC0=0（还没发完），实际 UCSR0A=0x{:02X}",
        m.reg(18)
    );
    assert_eq!(
        m.reg(19) & 0b0110_0000,
        0b0110_0000,
        "一帧发完：UDRE0=1、TXC0=1，实际 UCSR0A=0x{:02X}",
        m.reg(19)
    );
    assert_eq!(m.usart_tx_bytes(), b"A", "整帧发完的字节进 TX 捕获");
    assert!(m.usart_tx_idle(), "发完应当空闲");
}

/// **外部注入 RX：按波特率"到达"；`RXC0=1`；读 `UDR0` 弹字节、弹空后 `RXC0=0`**
/// （§19.7.3 p.154）。默认 `UBRR0=0`/`U2X0=0` ⇒ 一帧 160 周期；注入 2 字节 ⇒ ~160/320
/// 周期各到达一个。
#[test]
fn usart_inject_rx_arrives_over_time_and_read_pops() {
    let mut words = Vec::new();
    words.extend(usart_busy_loop(150)); // ~450 周期：两帧都到齐
    words.extend(lds(20, 0xC0)); // UCSR0A：RXC0=1、UDRE0=1、DOR0=0
    words.extend(lds(16, 0xC6)); // UDR0 → 'X'
    words.extend(lds(17, 0xC6)); // UDR0 → 'Y'
    words.extend(lds(18, 0xC6)); // UDR0 → 空 ⇒ 0
    words.extend(lds(19, 0xC0)); // UCSR0A：RXC0=0
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.inject_usart_rx(b"XY");
    assert_eq!(m.usart_rx_inflight(), 2, "注入后还在链路上（没到）");
    m.run(1_000).unwrap();
    assert_eq!(m.reg(20) & 0b1000_0000, 0b1000_0000, "到齐后 RXC0=1");
    assert_eq!(
        m.reg(20) & 0b0000_1000,
        0,
        "只到 2 个 ⇒ DOR0=0（2 级缓冲没溢出）"
    );
    assert_eq!(
        (m.reg(16), m.reg(17), m.reg(18)),
        (b'X', b'Y', 0),
        "读 UDR0 按到达顺序弹字节，空缓冲读 0"
    );
    assert_eq!(m.usart_rx_pending(), 0);
    assert_eq!(m.reg(19) & 0b1000_0000, 0, "弹空后 RXC0 回 0");
}

/// **L1：接收 2 级 FIFO + `DOR0`**（§19.10.1 p.159 / §19.7.4 p.154）：
/// 注入 3 个字节都不读 ⇒ 第 3 个到达时缓冲（2 级）已满 ⇒ **丢弃并置 `DOR0`**；
/// 读两次拿到前两个（顺序正确）、`DOR0` 由**读 `UDR0`** 清 0；第 3 个字节永远读不到。
#[test]
fn usart_rx_two_level_fifo_sets_dor_and_drops_third() {
    // 忙等 ~700 周期（3 帧 = 480）后：UCSR0A、读 2 次 UDR、UCSR0A（DOR 应已被读清）、再读 UDR
    let mut words = Vec::new();
    words.extend(usart_busy_loop(240)); // ~720 周期
    words.extend(lds(20, 0xC0)); // UCSR0A：RXC0=1、DOR0=1
    words.extend(lds(16, 0xC6)); // 读第 1 个
    words.extend(lds(17, 0xC6)); // 读第 2 个
    words.extend(lds(19, 0xC0)); // 读之后 UCSR0A：DOR0 清 0、RXC0=0
    words.extend(lds(18, 0xC6)); // 第 3 个已被丢弃 ⇒ 0
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.inject_usart_rx(b"ABC");
    m.run(2_000).unwrap();
    assert_eq!(
        m.reg(20) & 0b1000_0000,
        0b1000_0000,
        "第 3 个到达前：RXC0=1"
    );
    assert_eq!(
        m.reg(20) & 0b0000_1000,
        0b0000_1000,
        "第 3 个字节到达时 2 级缓冲已满 ⇒ DOR0=1（实际 UCSR0A=0x{:02X}）",
        m.reg(20)
    );
    assert_eq!(
        (m.reg(16), m.reg(17)),
        (b'A', b'B'),
        "前两个按顺序读出（第 3 个被丢弃）"
    );
    assert_eq!(
        m.reg(19) & 0b0000_1000,
        0,
        "读 `UDR0` 清 DOR0（§19.7.4 p.154）"
    );
    assert_eq!(m.reg(19) & 0b1000_0000, 0, "读完两个 ⇒ RXC0=0");
    assert_eq!(m.reg(18), 0, "第 3 个字节（'C'）被丢弃，读不到");
    assert_eq!(m.usart_rx_pending(), 0);
}

/// **`USART RX` 中断（向量 36）**：`RXCIE0=1` + 注入字节 ⇒ 真派发；ISR 读 `UDR0` 后
/// `RXC0` 清 0（§19.7.3 p.154），不会再持续中断。
#[test]
fn usart_rx_interrupt_dispatches_and_is_cleared_by_reading_udr() {
    let mut words = vec![jmp_words(3)[0], jmp_words(3)[1], 0x0000];
    let mut main = Vec::new();
    write_reg(&mut main, 0xC1, 0x80 | 0x10); // UCSR0B ← RXCIE0|RXEN0
    main.push(SEI);
    main.push(ldi(17, 0));
    main.push(rjmp(-2));
    words.extend(main);
    while words.len() < 36 {
        words.push(0x0000);
    }
    // ISR（向量 16 后面的 USART RX 在字 36）：读 UDR0（弹出）→ RETI
    words.extend(lds(16, 0xC6));
    words.push(RETI);
    let mut m = machine_with_sp(&words);
    m.inject_usart_rx(b"Z");
    m.set_trace(true);
    assert!(matches!(m.run(2_000).unwrap(), Stop::StepLimit { .. }));
    assert!(
        m.interrupts_taken() >= 1,
        "RXCIE0 + RXC0 ⇒ 应当派发 USART RX 中断"
    );
    assert!(
        m.trace().contains(&36),
        "执行轨迹里应当出现 USART RX 向量字地址 36"
    );
    assert_eq!(m.usart_rx_pending(), 0, "ISR 读 UDR0 把字节取走了");
    assert_eq!(
        m.data(0xC0).unwrap() & 0b1000_0000,
        0,
        "RXC0 由读 UDR0 清 0"
    );
}

/// **`USART UDRE` 中断（向量 38）**：`UDRIE0=1` ⇒ 派发；ISR 写一个字节并关 `UDRIE0`
/// 之后不再中断（§19.6.3 p.151："中断服务必须写新数据或关 UDRIE，否则会一直进"）。
#[test]
fn usart_udre_interrupt_sends_byte_and_stops() {
    let mut words = vec![jmp_words(3)[0], jmp_words(3)[1], 0x0000];
    let mut main = Vec::new();
    write_reg(&mut main, 0xC1, 0x20 | 0x08); // UCSR0B ← UDRIE0|TXEN0
    main.push(SEI);
    main.push(ldi(17, 0));
    main.push(rjmp(-2));
    words.extend(main);
    while words.len() < 38 {
        words.push(0x0000);
    }
    // ISR（字 38）：写 UDR0='Z' → 关 UDRIE0（UCSR0B ← TXEN0）→ RETI
    let mut isr = vec![ldi(16, b'Z')];
    isr.extend(sts(16, 0xC6));
    isr.push(ldi(16, 0x08));
    isr.extend(sts(16, 0xC1));
    isr.push(RETI);
    words.extend(isr);
    let mut m = machine_with_sp(&words);
    assert!(matches!(m.run(2_000).unwrap(), Stop::StepLimit { .. }));
    assert_eq!(
        m.usart_tx_bytes(),
        b"Z",
        "UDRE ISR 写出的字节应当被 TX 捕获"
    );
    assert_eq!(m.interrupts_taken(), 1, "关掉 UDRIE0 之后不应当再中断");
}

/// **`USART TX` 中断（向量 40）**：`TXCIE0=1` + `TXC0=1` ⇒ 派发，**硬件在响应时清 TXC0**
/// （§19.6.3 p.152）⇒ 只中断一次。
#[test]
fn usart_tx_interrupt_clears_txc_on_dispatch() {
    let mut words = vec![jmp_words(3)[0], jmp_words(3)[1], 0x0000];
    let mut main = Vec::new();
    write_reg(&mut main, 0xC6, b'A'); // UDR0 ← 'A' ⇒ TXC0=1
    write_reg(&mut main, 0xC1, 0x40 | 0x08); // UCSR0B ← TXCIE0|TXEN0
    main.push(SEI);
    main.push(ldi(17, 0));
    main.push(rjmp(-2));
    words.extend(main);
    while words.len() < 40 {
        words.push(0x0000);
    }
    words.push(RETI); // ISR（字 40）：什么都不做，TXC0 由硬件在响应时清
    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    assert!(matches!(m.run(2_000).unwrap(), Stop::StepLimit { .. }));
    assert_eq!(m.usart_tx_bytes(), b"A");
    assert_eq!(m.interrupts_taken(), 1, "TXC0 被硬件清掉 ⇒ 只中断一次");
    assert!(
        m.trace().contains(&40),
        "轨迹里应当出现 USART TX 向量字地址 40"
    );
    assert_eq!(m.data(0xC0).unwrap() & 0b0100_0000, 0, "响应后 TXC0=0");
}

/// **中断优先级**：Timer0 OVF（向量 32）与 USART RX（向量 36）同时挂起时，按向量号小的
/// 先响应（数据手册 §6.7 p.15）。
#[test]
fn usart_rx_has_lower_priority_than_timer0_ovf() {
    let mut words = vec![jmp_words(3)[0], jmp_words(3)[1], 0x0000];
    let mut main = Vec::new();
    write_reg(&mut main, 0x45, 0x00); // TCCR0B ← 停止（不产生新的溢出）
    write_reg(&mut main, 0x6E, 0x01); // TIMSK0 ← TOIE0（TIFR0.TOV0 由 set_data 预置）
    write_reg(&mut main, 0xC1, 0x80 | 0x10); // UCSR0B ← RXCIE0|RXEN0
    main.push(SEI);
    main.push(ldi(17, 0));
    main.push(rjmp(-2));
    words.extend(main);
    while words.len() < 32 {
        words.push(0x0000);
    }
    words.push(RETI); // 向量 32 = Timer0 ISR（只 RETI）
    while words.len() < 36 {
        words.push(0x0000);
    }
    words.extend(lds(16, 0xC6)); // 向量 36 = USART RX ISR：读 UDR0
    words.push(RETI);
    let mut m = machine_with_sp(&words);
    m.set_data(0x55, &[0x01]).unwrap(); // 预置 TOV0=1
    m.inject_usart_rx(b"Q");
    m.set_trace(true);
    assert!(matches!(m.run(2_000).unwrap(), Stop::StepLimit { .. }));
    let t = m.trace();
    let first_timer = t.iter().position(|p| *p == 32).expect("应当进 Timer0 ISR");
    let first_rx = t
        .iter()
        .position(|p| *p == 36)
        .expect("应当进 USART RX ISR");
    assert!(
        first_timer < first_rx,
        "TOV0(向量 32) 的优先级应当高于 USART RX(向量 36)：轨迹 {t:?}"
    );
}

/// **L2：`UDRE0=0` 时写 `UDR0` 被忽略**（§19.10.1 p.159 原句："Data written to UDRn when
/// the UDREn flag is not set, will be ignored by the USART transmitter"）。
///
/// 连写两次（不等待）：第一个装载发送缓冲、`UDRE0=0`；第二个在 `UDRE0=0` 期间写 ⇒ **丢失**。
/// 捕获流里只有第一个字节。
#[test]
fn usart_write_while_udre_low_is_ignored() {
    let mut words = vec![ldi(16, b'A')];
    words.extend(sts(16, 0xC6)); // 写 'A'（缓冲空 ⇒ 接受）
    words.push(ldi(16, b'B'));
    words.extend(sts(16, 0xC6)); // 紧接着写 'B'：UDRE0=0 ⇒ 被忽略
    words.extend(usart_busy_loop(200)); // 让 'A' 发完
    words.push(rjmp(-1));
    let m = run(&words);
    assert_eq!(
        m.usart_tx_bytes(),
        b"A",
        "`UDRE0=0` 期间写的 'B' 应当按手册被忽略"
    );
    assert_eq!(m.usart_tx_ignored_writes(), 1, "忽略次数应当记 1");
}

/// **L2：等到 `UDRE0=1` 再写就不会丢**（与后端轮询路径一致）：
/// 写 'A' → 等一位时钟（数据搬进移位寄存器、`UDRE0` 回 1）→ 写 'B' ⇒ 两个都发出去。
#[test]
fn usart_write_after_udre_ready_is_accepted() {
    let mut words = vec![ldi(16, b'A')];
    words.extend(sts(16, 0xC6));
    // 忙等 ~60 周期（> 一位 16 周期、< 一帧 160）：足够让 'A' 搬进移位寄存器
    words.extend(usart_busy_loop(20));
    words.push(ldi(16, b'B'));
    words.extend(sts(16, 0xC6));
    words.extend(usart_busy_loop(200));
    words.push(rjmp(-1));
    let m = run(&words);
    assert_eq!(m.usart_tx_bytes(), b"AB", "等 UDRE0 置位后再写 ⇒ 两个都发");
    assert_eq!(m.usart_tx_ignored_writes(), 0);
}

/// **L2：每字节时间由 `UBRR0`/`U2X0` 决定**（Table 19-1 p.146：一位 = divisor·(UBRR0+1)，
/// divisor = 16 普通 / 8 双速；8N1 一帧 = 10 位，§19.4 p.148）。
///
/// 同一段"写 3 个字节（每次都等 `UDRE0`）"的程序，跑两次：
/// * `UBRR0=2, U2X0=0` ⇒ 一位 48、一帧 480 周期；
/// * `UBRR0=2, U2X0=1` ⇒ 一位 24、一帧 240 周期。
///
/// 断言：相邻两个**发完时刻**之差 ≈ 一帧（`usart_tx_cycle_marks`），且 U2X 的帧间隔约为
/// 普通模式的一半；用范围断言而非精确值（指令边界让位时钟有不大于一条指令的抖动）。
#[test]
fn usart_byte_period_follows_ubrr_and_u2x() {
    // 程序：设 UBRR0L=2、可选 U2X0，再等 UDRE0 写 3 个字节
    let build = |u2x: bool| {
        let mut words = Vec::new();
        // UBRR0L ← 2（UBRR0H 保持 0）；U2X0 按参数
        write_reg(&mut words, 0xC4, 2);
        write_reg(&mut words, 0xC0, if u2x { 0x02 } else { 0x00 });
        for b in *b"ABC" {
            // 等 UDRE0：L: LDS r16,UCSR0A; SBRS r16,5; RJMP L
            let l = words.len() as i16;
            words.extend(lds(16, 0xC0));
            words.push(sbrs(16, 5));
            words.push(rjmp(l - (words.len() as i16 + 1)));
            words.push(ldi(16, b));
            words.extend(sts(16, 0xC6));
        }
        // ~1200 周期（两次 200 次迭代）：够发完最后两个字节（帧 480 / 240）
        for _ in 0..2 {
            words.extend(usart_busy_loop(200));
        }
        words.push(rjmp(-1));
        Machine::new(&bytes(&words)).unwrap()
    };
    let mut slow = build(false);
    let mut fast = build(true);
    assert!(matches!(slow.run(200_000).unwrap(), Stop::Halted { .. }));
    assert!(matches!(fast.run(200_000).unwrap(), Stop::Halted { .. }));
    assert_eq!(slow.usart_tx_bytes(), b"ABC");
    assert_eq!(fast.usart_tx_bytes(), b"ABC");
    let frame_slow = 10 * 16 * (2 + 1); // 480
    let frame_fast = 10 * 8 * (2 + 1); // 240
    for (m, frame, name) in [
        (&slow, frame_slow, "普通模式（divisor=16）"),
        (&fast, frame_fast, "双速模式（U2X=1, divisor=8）"),
    ] {
        let marks = m.usart_tx_cycle_marks();
        assert_eq!(marks.len(), 3, "{name}：应当有 3 个字节发完");
        for w in marks.windows(2) {
            let delta = w[1] - w[0];
            let diff = delta.abs_diff(frame);
            assert!(
                diff <= 64,
                "{name}：相邻字节发完间隔应当 ≈ 一帧 {frame} 周期（实际 {delta}，差 {diff}；marks={marks:?}）"
            );
        }
    }
    // U2X 的比例：两边的帧长差 2 倍（marks 的间隔分别 ≈480 / ≈240）
    let mark_delta = |m: &Machine| m.usart_tx_cycle_marks()[1] - m.usart_tx_cycle_marks()[0];
    let (ds, df) = (mark_delta(&slow), mark_delta(&fast));
    let ratio = ds as f64 / df as f64;
    assert!(
        (1.6..=2.4).contains(&ratio),
        "U2X 应当把每字节时间减半：慢帧间隔 {ds} / 快帧间隔 {df} = {ratio:.2}（期望 ≈2）"
    );
}

/// **L3：`FE0`/`UPE0` 按"读到的那个字节"置位、读下一次清**（§19.7.4 p.154 / §19.10.2 p.160：
/// "This bit is valid until the receive buffer (UDRn) is read"）。
#[test]
fn usart_rx_frame_and_parity_error_flags_follow_the_read_byte() {
    let mut words = Vec::new();
    words.extend(usart_busy_loop(150)); // 等注入的字节到达
    words.extend(lds(20, 0xC0)); // 到达后、读之前：FE0/UPE0 还没取出来（0）
    words.extend(lds(16, 0xC6)); // 读带错误标志的字节
    words.extend(lds(19, 0xC0)); // 读之后：FE0/UPE0 置位
    words.extend(lds(17, 0xC6)); // 再读（空）⇒ FE0/UPE0 清 0
    words.extend(lds(18, 0xC0));
    words.push(rjmp(-1));
    let mut m = Machine::new(&bytes(&words)).unwrap();
    m.inject_usart_rx_with_flags(b"E", true, true);
    m.run(2_000).unwrap();
    assert_eq!(m.reg(20) & 0b0001_0100, 0, "还没读出字节 ⇒ FE0/UPE0 为 0");
    assert_eq!(m.reg(16), b'E');
    assert_eq!(
        m.reg(19) & 0b0001_0100,
        0b0001_0100,
        "读到的字节带帧错误/校验错误 ⇒ FE0=1、UPE0=1（实际 UCSR0A=0x{:02X}）",
        m.reg(19)
    );
    assert_eq!(m.reg(18) & 0b0001_0100, 0, "再读一次（空）⇒ FE0/UPE0 清 0");
}

// ───────────────────────── 时序模型 L1/L2/L3（2026-11-03 task-62）─────────────────────────
//
// 事实与页号见模块头"Timer0/1/2 时序 + 波形模型"与"USART0"：
//   * Timer1 Fast PWM：WGM13:0=14（TOP=ICR1，Table 15-5 p.109）、TOP=15999 时一周期 16000 个
//     定时器时钟、非反相 BOTTOM 置位/比较匹配清零（§15.9.3 p.101）；CS=001 时 1 定时器时钟 =
//     1 CPU 周期（Table 15-6 p.110）；
//   * Timer0/Timer2 Fast PWM：WGM=3（TOP=0xFF，Table 14-8 p.86 / §17.7.3 p.122），周期 256；
//   * USART：一位 = 16·(UBRR+1) 或 8·(UBRR+1) 个 CPU 周期（Table 19-1 p.146），一帧 10 位
//     （起始低 + 8 数据 LSB 先 + 停止高，§19.4 p.147-148）。

/// 从引脚事件里量"高电平持续时间"（上升沿 → 下一个下降沿；单位 CPU 周期）。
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

/// 从引脚事件里量周期（相邻两个上升沿之间；单位 CPU 周期）。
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

/// 写一个 16 位寄存器：**高字节先、低字节后**（TEMP 写序，§15.3 p.91-93）。
fn write_reg16(words: &mut Vec<u16>, hi_addr: u16, lo_addr: u16, value: u16) {
    write_reg(words, hi_addr, (value >> 8) as u8);
    write_reg(words, lo_addr, value as u8);
}

/// 一段"原地跑"的死循环（**不是** `RJMP .` 自环：自环会被解释器当成停机点）：
/// `L: LDI r17,0; RJMP L` —— 每条迭代 3 个周期，让定时器/外设时钟继续走。
fn spin_loop() -> Vec<u16> {
    vec![ldi(17, 0), rjmp(-2)]
}

/// **L1：Timer1 Fast PWM 波形**（WGM13:0=14，TOP=ICR1=0x3E7F=15999、OCR1A=0x0F9F=3999 ⇒
/// 25% 占空比）。用机器码直接写 Timer1 寄存器，追踪 **PB1（OC1A）**：
/// * 一周期 = `TOP+1 = 16000` 个定时器时钟 = 16000 CPU 周期（CS=001）—— 断言周期 16000；
/// * 高电平 = `OCR+1?` 本模型按"BOTTOM 置位、比较匹配清零" ⇒ 3999 个周期；**目标 25% = 4000**，
///   允许 **±1 个定时器时钟**（这就是任务要的 ±1 tick 精度）。
#[test]
fn timer1_fast_pwm_waveform_is_25_percent() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00); // TCCR1B ← 0（停表）
    write_reg(&mut words, 0x80, 0x82); // TCCR1A ← COM1A=10 | WGM11=1（模式 14 的 WGM 低位）
    words.push(sbi(0x04, 1)); // DDRB.PB1 = 输出（OC1A 要 DDR=1 才驱动引脚）
    write_reg16(&mut words, 0x87, 0x86, 15_999); // ICR1 ← TOP（高字节 0x87 先写）
    write_reg16(&mut words, 0x89, 0x88, 3_999); // OCR1A ← 25%（高字节 0x89 先写）
    write_reg(&mut words, 0x81, 0x19); // TCCR1B ← WGM13|WGM12|CS=001（启动）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 1)]); // PB1 = OC1A
    m.run_for_cycles(40_000).expect("执行 2.5 个周期");
    let events = m.pin_events().to_vec();
    let highs = high_pulses(&events);
    let per = periods(&events);
    assert!(!highs.is_empty(), "应当至少量到一个高电平：{events:?}");
    for h in &highs {
        assert!(
            h.abs_diff(4_000) <= 1,
            "25% 占空比的高电平应当是 4000±1 个周期（实际 {h}；事件 {events:?}）"
        );
    }
    assert!(!per.is_empty(), "应当量到周期：{events:?}");
    for p in &per {
        assert!(
            p.abs_diff(16_000) <= 1,
            "PWM 周期应当是 16000±1 个周期（TOP=15999、CS=001；实际 {p}）"
        );
    }
    // 引脚电平也能从 PINB 读回（数据手册 §13.2.4 p.60：输出脚也能读 PINxn）
    assert!(m.pin_level(1, 1).is_some());
}

/// **L1 端点**：0%/100% 由后端用"COM 断开 + PORT 电平"表达 ⇒ 整个窗口内电平**恒定**。
#[test]
fn timer1_pwm_endpoints_are_constant_levels() {
    for high in [true, false] {
        let mut words = Vec::new();
        write_reg(&mut words, 0x81, 0x00);
        write_reg(&mut words, 0x80, 0x02); // WGM11，COM1A=00（端点：OC 断开）
        write_reg16(&mut words, 0x87, 0x86, 15_999);
        write_reg(&mut words, 0x81, 0x19);
        // DDRB.PB1 = 输出；PORTB.PB1 = 高/低
        words.push(sbi(0x04, 1));
        words.push(if high { sbi(0x05, 1) } else { cbi(0x05, 1) });
        words.extend(spin_loop());
        let mut m = Machine::new(&bytes(&words)).expect("装载");
        // 预置端口状态（DDR=输出、PORT=端点电平），让追踪基线就是最终电平
        m.set_data(0x24, &[0x02]).expect("DDRB");
        m.set_data(0x25, &[if high { 0x02 } else { 0x00 }])
            .expect("PORTB");
        m.trace_pins(&[(1, 1)]);
        m.run_for_cycles(40_000).expect("执行");
        let events = m.pin_events();
        assert_eq!(
            events.len(),
            1,
            "端点应当恒定电平（只有基线事件）：high={high} 实际 {events:?}"
        );
        assert_eq!(events[0].3, high, "端点电平应当是高/低：high={high}");
    }
}

/// **L2a：Timer2 Fast PWM 波形**（TOP 固定 0xFF ⇒ 周期 256；OCR2A=63 ⇒ 目标 25%=64）。
#[test]
fn timer2_fast_pwm_waveform_is_25_percent() {
    let mut words = Vec::new();
    write_reg(&mut words, 0xB1, 0x00); // TCCR2B ← 0（停表）
    write_reg(&mut words, 0xB0, 0x83); // TCCR2A ← COM2A=10 | WGM21:0=11（Fast PWM）
    words.push(sbi(0x04, 3)); // DDRB.PB3 = 输出（OC2A）
    write_reg(&mut words, 0xB3, 63); // OCR2A = 63 ⇒ 约 25%（64/256）
    write_reg(&mut words, 0xB1, 0x01); // TCCR2B ← CS=001（启动，WGM22=0）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 3)]); // PB3 = OC2A
    m.run_for_cycles(1_200).expect("执行约 4 个周期");
    let events = m.pin_events().to_vec();
    let highs = high_pulses(&events);
    let per = periods(&events);
    assert!(!highs.is_empty(), "应当量到高电平：{events:?}");
    for h in &highs {
        assert!(
            h.abs_diff(64) <= 2,
            "Timer2 25%（8 位量化）高电平应当 64±2（实际 {h}）"
        );
    }
    for p in &per {
        assert!(
            p.abs_diff(256) <= 2,
            "Timer2 PWM 周期应当 256±2（实际 {p}）"
        );
    }
}

/// **L2b：Timer0 Fast PWM 波形**（TOP 固定 0xFF ⇒ 周期 256；OCR0A=63 ⇒ 目标 25%=64）。
#[test]
fn timer0_fast_pwm_waveform_is_25_percent() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x00); // TCCR0B ← 0（停表）
    write_reg(&mut words, 0x44, 0x83); // TCCR0A ← COM0A=10 | WGM01:0=11
    words.push(sbi(0x0A, 6)); // DDRD.PD6 = 输出（OC0A）
    write_reg(&mut words, 0x47, 63); // OCR0A = 63
    write_reg(&mut words, 0x45, 0x01); // TCCR0B ← CS=001（启动）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(3, 6)]); // PD6 = OC0A
    m.run_for_cycles(1_200).expect("执行约 4 个周期");
    let events = m.pin_events().to_vec();
    let highs = high_pulses(&events);
    let per = periods(&events);
    assert!(!highs.is_empty(), "应当量到高电平：{events:?}");
    for h in &highs {
        assert!(
            h.abs_diff(64) <= 2,
            "Timer0 25% 高电平应当 64±2（实际 {h}）"
        );
    }
    for p in &per {
        assert!(
            p.abs_diff(256) <= 2,
            "Timer0 PWM 周期应当 256±2（实际 {p}）"
        );
    }
}

/// **L3：USART TX 逐位帧**——`UDR0='A'`（0x41）经 `UBRR0L=1`（一位 = 16·(1+1) = 32 周期）发送：
/// 追踪 **PD1（TXD）**，断言 10 位帧：起始位低、数据位 LSB 先 `0x41`、停止位高，位宽 32±1。
#[test]
fn usart_tx_frame_is_ten_bits_with_baud_timing() {
    let mut words = Vec::new();
    write_reg(&mut words, 0xC4, 0x01); // UBRR0L = 1 ⇒ 一位 32 个 CPU 周期（U2X=0）
    write_reg(&mut words, 0xC5, 0x00); // UBRR0H = 0
    write_reg(&mut words, 0xC1, 0x08); // UCSR0B ← TXEN0
    write_reg(&mut words, 0xC6, b'A'); // UDR0 ← 'A'
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(3, 1)]); // PD1 = TXD
    m.run_for_cycles(1_000).expect("执行");
    let events = m.pin_events().to_vec();
    // 找起始位（高→低）的下降沿
    let mut start = None;
    let mut prev = events.first().map(|e| e.3).unwrap_or(true);
    for &(cycle, _, _, level) in events.iter().skip(1) {
        if !level && prev {
            start = Some(cycle);
            break;
        }
        prev = level;
    }
    let start = start.expect("应当看到起始位下降沿");
    let bit = 32u64; // 16·(UBRR+1) = 16·2
    // 在每个位的**中点**采样电平（起止都远离边沿）
    let mut levels = Vec::new();
    for i in 0..10u64 {
        levels.push(m_level_at(&events, start + i * bit + bit / 2, true));
    }
    assert_eq!(levels[0], false, "起始位 = 低");
    let mut data = 0u8;
    for (i, level) in levels.iter().enumerate().skip(1).take(8) {
        if *level {
            data |= 1 << (i - 1);
        }
    }
    assert_eq!(
        data, b'A',
        "数据位按 LSB 先解码应当得到 'A'（实际 0x{data:02X}）"
    );
    assert_eq!(levels[9], true, "停止位 = 高");
    assert_eq!(m.usart_tx_bytes(), b"A", "整帧发完进 TX 捕获");
    // 位宽 = 起始位之后的相邻边沿间隔应当是位周期的整数倍
    let edges: Vec<u64> = events
        .iter()
        .filter(|e| e.0 >= start)
        .map(|e| e.0)
        .collect();
    for w in edges.windows(2) {
        let delta = w[1] - w[0];
        assert_eq!(
            delta % bit,
            0,
            "起始位之后的沿间隔应当是 32 周期的整数倍（实际 {delta}；事件 {events:?}）"
        );
    }
}

/// 在事件时间线里取 `cycle` 时刻的引脚电平（`default` 为事件开始前的初始电平）。
fn m_level_at(events: &[(u64, u8, u8, bool)], cycle: u64, default: bool) -> bool {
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

/// **L3：USART 多字节帧**——写 'A'，轮询 `UDRE0` 后再写 'B'：两帧**连续**（帧间无空拍，
/// §19.6.1 p.150），每帧 10 位、位宽 32 周期 ⇒ 第二帧起始位在第一帧起始位 + 320 周期。
#[test]
fn usart_two_bytes_are_back_to_back_frames() {
    let mut words = Vec::new();
    write_reg(&mut words, 0xC4, 0x01);
    write_reg(&mut words, 0xC5, 0x00);
    write_reg(&mut words, 0xC1, 0x08); // TXEN0
    write_reg(&mut words, 0xC6, b'A');
    // 轮询 UDRE0（UCSR0A bit5）：L: LDS r16,0xC0; SBRS r16,5; RJMP L
    let l = words.len() as i16;
    words.extend(lds(16, 0xC0));
    words.push(sbrs(16, 5));
    words.push(rjmp(l - (words.len() as i16 + 1)));
    write_reg(&mut words, 0xC6, b'B');
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(3, 1)]);
    m.run_for_cycles(1_500).expect("执行");
    let events = m.pin_events().to_vec();
    // 第一帧起始位 = 第一个"高→低"沿；第二帧起始位应当正好 +10 位 × 32 周期 = 320
    let mut starts: Vec<u64> = Vec::new();
    let mut prev = true;
    for &(c, _, _, level) in &events {
        if !level && prev {
            starts.push(c);
        }
        prev = level;
    }
    assert!(!starts.is_empty(), "应当有起始位下降沿：{events:?}");
    let first = starts[0];
    assert!(
        starts.iter().any(|s| *s == first + 320),
        "两帧应当连续：第二帧起始位 = 第一帧 + 320 周期（实际沿 {starts:?}）"
    );
    // 在两帧各自的位中点采样解码
    for (frame, want) in [(0u64, b'A'), (1, b'B')] {
        let s0 = first + frame * 320;
        let mut data = 0u8;
        for bit_idx in 0..8u64 {
            if m_level_at(&events, s0 + (bit_idx + 1) * 32 + 16, false) {
                data |= 1 << bit_idx;
            }
        }
        assert_eq!(data, want, "第 {} 帧解码失败", frame + 1);
        assert!(
            !m_level_at(&events, s0 + 16, true),
            "第 {} 帧起始位应当为低",
            frame + 1
        );
        assert!(
            m_level_at(&events, s0 + 9 * 32 + 16, false),
            "第 {} 帧停止位应当为高",
            frame + 1
        );
    }
    assert_eq!(m.usart_tx_bytes(), b"AB");
}

/// **L3：RX 到达前 `RXC0=0`（Empty）、到达后 `RXC0=1` 且读得到字节**。
/// 默认 `UBRR0=0`/`U2X0=0` ⇒ 一位 16 周期、一帧 10 位 ⇒ 字节在注入后约 176 周期交付
/// （起始位在第一个位时钟开始；模型逐位推进）。
#[test]
fn usart_rx_arrives_after_frame_time() {
    let mut m = Machine::new(&bytes(&spin_loop())).expect("装载");
    m.inject_usart_rx(b"X");
    m.run_for_cycles(32).expect("执行 2 位时间（还没到帧尾）");
    assert_eq!(m.usart_rx_pending(), 0, "到达前接收 FIFO 应当是空（Empty）");
    assert_eq!(m.data(0xC0).expect("UCSR0A") & 0x80, 0, "到达前 RXC0=0");
    m.run_for_cycles(400).expect("再执行一个多帧时间");
    assert_eq!(m.usart_rx_pending(), 1, "到达后接收 FIFO 应当有一个字节");
    assert_ne!(m.data(0xC0).expect("UCSR0A") & 0x80, 0, "到达后 RXC0=1");
    // 用一个"LDS UDR0"的程序验证 CPU 读会弹出这个字节（并清 RXC0）
    let mut words: Vec<u16> = Vec::new();
    // 轮询 RXC0（UCSR0A bit7）直到置位，再读 UDR0
    let l = words.len() as i16;
    words.extend(lds(16, 0xC0));
    words.push(sbrs(16, 7));
    words.push(rjmp(l - (words.len() as i16 + 1)));
    words.extend(lds(17, 0xC6));
    words.push(mov(18, 17));
    words.extend(spin_loop());
    let mut m2 = Machine::new(&bytes(&words)).expect("装载");
    m2.inject_usart_rx(b"X");
    m2.run_for_cycles(400).expect("执行到字节到达");
    assert_eq!(
        m2.reg(18),
        b'X',
        "到达后读 UDR0 应当拿到注入的字节（搬到 r18 保存）"
    );
    assert_eq!(m2.usart_rx_pending(), 0, "读 UDR0 弹空 FIFO");
}

/// **L3：`UBRR0 = 0` 是合法的最快档**（一位 = 16 个 CPU 周期，普通模式；§19.3.2 p.146 的
/// 分频器是 `16·(UBRR+1)`，`UBRR=0` ⇒ 16）。断言 TX 位宽 = 16 周期、帧长 = 160 周期。
#[test]
fn usart_ubrr_zero_is_fastest_legal_baud() {
    let mut words = Vec::new();
    write_reg(&mut words, 0xC4, 0x00); // UBRR0L = 0
    write_reg(&mut words, 0xC5, 0x00);
    write_reg(&mut words, 0xC1, 0x08); // TXEN0
    write_reg(&mut words, 0xC6, b'Z');
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(3, 1)]);
    m.run_for_cycles(400).expect("执行两帧时间");
    let events = m.pin_events().to_vec();
    let mut start = None;
    let mut prev = true;
    for &(c, _, _, level) in events.iter().skip(1) {
        if !level && prev {
            start = Some(c);
            break;
        }
        prev = level;
    }
    let start = start.expect("应当有起始位下降沿");
    // 位中点采样：起始位低、数据 = 'Z'（0x5A，LSB 先）、停止位高
    let bit = 16u64;
    assert!(!m_level_at(&events, start + bit / 2, true), "起始位低");
    let mut data = 0u8;
    for i in 0..8 {
        if m_level_at(&events, start + (i + 1) * bit + bit / 2, false) {
            data |= 1 << i;
        }
    }
    assert_eq!(
        data, b'Z',
        "UBRR=0 时数据位按 LSB 先解码（实际 0x{data:02X}）"
    );
    assert!(
        m_level_at(&events, start + 9 * bit + bit / 2, false),
        "停止位高"
    );
    // 帧长 = 10 位 × 16 周期 = 160：起始位之后 160 周期应当已经回到空闲高
    assert!(
        m_level_at(&events, start + 160 + bit / 2, true),
        "一帧 10 位 × 16 周期"
    );
}

// ─────────── 时序模型二次补强：CTC / 相位修正 PWM / 输入捕获 / Timer1-2 中断 / FOC / OCR 双缓冲 ───────────
//
// 页号（仓库内 ATmega328P 数据手册 7810D-AVR-01/15）：
//   * CTC：Timer0 §14.7.2 p.79（WGM=2，TOP=OCR0A；Table 14-8 p.86）；
//     Timer1 §15.9.2 p.100（WGM=4 TOP=OCR1A / WGM=12 TOP=ICR1；Table 15-5 p.109）；
//     Timer2 §17.7.2 p.121（WGM=2，TOP=OCR2A；Table 17-8 p.130）；
//   * Phase Correct PWM：Timer0 §14.7.4 p.81（WGM=1 TOP=0xFF / WGM=5 TOP=OCR0A）、
//     Timer1 §15.9.4 p.103（WGM=1/2/3/10/11）、Timer2 §17.7.4 p.123（WGM=1/5）；
//     "非反相 = 上计数比较清零、下计数比较置位；TOP 保持一个时钟、周期 = 2·TOP"；
//   * 输入捕获：§15.6 p.95-97（ICP1=PB0（p.3）；ICR1 ← TCNT1、置 ICF1；ICNC1 降噪延迟 4 个
//     系统时钟 §15.6.2 p.97；ICES1 选边沿 §15.11.2 p.110）；TIFR1.ICF1 p.113；
//   * 中断向量：Table 11-1 p.49（Timer2 COMPA No.8⇒字14 / COMPB No.9⇒16 / OVF No.10⇒18；
//     Timer1 CAPT No.11⇒20 / COMPA No.12⇒22 / COMPB No.13⇒24 / OVF No.14⇒26；
//     4 字节 JMP 向量 ⇒ 字地址 = 2×(VectorNo−1)）；
//   * FOC：§14.9.2 p.86（TCCR0B FOC0A/B，bit7/6）、§15.11.3 p.111（TCCR1C FOC1A/B）、
//     §17.11.2 p.130（TCCR2B FOC2A/B）：只在非 PWM 模式生效、是 strobe、不置中断 flag、不清计数器；
//   * OCR 双缓冲：§15.4 p.98（PWM 模式 OCR1x 双缓冲、Normal/CTC 关闭），更新点 BOTTOM
//     （Fast PWM，p.101）/ TOP（Phase Correct，p.103-104）。
// **真板未验证 ✗**（本文件是开发机解释器的模型验证，不是真板等价）。

/// 读一个 16 位数据寄存器（小端：低地址 = 低字节）。
fn u16_at(m: &Machine, addr: u16) -> u16 {
    let b = m.data_range(addr, 2).expect("data");
    u16::from_le_bytes([b[0], b[1]])
}

/// **L1a：Timer1 CTC（WGM=4，TOP=OCR1A=999）+ COM1A=01（toggle）**：
/// 计数器每次到 TOP 清零（§15.9.2 p.100），OC1A 在比较匹配时翻转 ⇒ **每 1000 个 CPU 周期翻转一次**。
#[test]
fn timer1_ctc_toggle_period_is_top_plus_one() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00); // TCCR1B ← 0（停表）
    write_reg(&mut words, 0x80, 0x40); // TCCR1A ← COM1A=01（toggle），WGM11:10=00
    write_reg16(&mut words, 0x89, 0x88, 999); // OCR1A = TOP = 999
    write_reg(&mut words, 0x81, 0x09); // TCCR1B ← WGM12(CTC OCR1A) | CS=001
    words.push(sbi(0x04, 1)); // DDRB.PB1 = 输出（OC1A）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 1)]);
    m.run_for_cycles(4_000).expect("执行约 4 个 CTC 周期");
    let ev = m.pin_events().to_vec();
    let times: Vec<u64> = ev.iter().map(|e| e.0).collect();
    let deltas: Vec<u64> = times.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(deltas.len() >= 3, "应当至少翻转 3 次：{ev:?}");
    for d in &deltas[1..] {
        assert_eq!(
            *d, 1_000,
            "CTC：每 1000 个 CPU 周期一次比较匹配/翻转（实际 {d}；事件 {ev:?}）"
        );
    }
    assert_ne!(
        m.data(0x36).expect("TIFR1") & 0x02,
        0,
        "OCF1A 应当置位（比较匹配）"
    );
}

/// **L1b：Timer1 CTC（WGM=12，TOP=ICR1=499）**：每 500 周期翻转；ICR1 作 TOP 时计数器到 TOP
/// 还应当置 **`ICF1`**（§15.11.9 p.113）。`TOV1` 不该置（TOP≠MAX，Table 15-5 p.109 的 TOV=MAX）。
#[test]
fn timer1_ctc_with_icr1_top_toggles_and_sets_icf1() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x80, 0x40); // COM1A=01 toggle
    write_reg16(&mut words, 0x87, 0x86, 499); // ICR1 = TOP = 499
    write_reg(&mut words, 0x81, 0x19); // TCCR1B ← WGM13|WGM12（CTC ICR1）| CS=1
    words.push(sbi(0x04, 1));
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 1)]);
    m.run_for_cycles(2_200).expect("执行约 4 个 CTC 周期");
    let ev = m.pin_events().to_vec();
    let times: Vec<u64> = ev.iter().map(|e| e.0).collect();
    let deltas: Vec<u64> = times.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(deltas.len() >= 3, "应当至少翻转 3 次：{ev:?}");
    for d in &deltas[1..] {
        assert_eq!(*d, 500, "ICR1 作 TOP 的 CTC：每 500 周期翻转（实际 {d}）");
    }
    let tifr1 = m.data(0x36).expect("TIFR1");
    assert_ne!(
        tifr1 & 0x20,
        0,
        "ICF1 置位：ICR1 作 TOP 时计数器到 TOP（p.113）"
    );
    assert_eq!(
        tifr1 & 0x01,
        0,
        "TOV1 不置位：CTC 的 TOV 在 MAX 才置（TOP=499≠MAX）"
    );
}

/// **L1c：Timer0 CTC（WGM=2，TOP=OCR0A=249）+ COM0A=01（toggle）**：每 250 周期翻转 PD6。
#[test]
fn timer0_ctc_toggle_period_is_top_plus_one() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x00); // TCCR0B ← 0
    write_reg(&mut words, 0x44, 0x42); // TCCR0A ← COM0A=01 | WGM01:0=10（CTC）
    write_reg(&mut words, 0x47, 249); // OCR0A = TOP = 249
    write_reg(&mut words, 0x45, 0x01); // TCCR0B ← CS=001
    words.push(sbi(0x0A, 6)); // DDRD.PD6 = 输出（OC0A）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(3, 6)]);
    m.run_for_cycles(1_100).expect("执行约 4 个 CTC 周期");
    let ev = m.pin_events().to_vec();
    let times: Vec<u64> = ev.iter().map(|e| e.0).collect();
    let deltas: Vec<u64> = times.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(deltas.len() >= 3, "应当至少翻转 3 次：{ev:?}");
    for d in &deltas[1..] {
        assert_eq!(*d, 250, "Timer0 CTC：每 250 周期翻转（实际 {d}）");
    }
    assert_ne!(m.data(0x55).expect("TIFR0") & 0x02, 0, "OCF0A 置位");
}

/// **L1d：Timer2 CTC（WGM=2，TOP=OCR2A=199）+ COM2A=01（toggle）**：每 200 周期翻转 PB3。
#[test]
fn timer2_ctc_toggle_period_is_top_plus_one() {
    let mut words = Vec::new();
    write_reg(&mut words, 0xB1, 0x00); // TCCR2B ← 0
    write_reg(&mut words, 0xB0, 0x42); // TCCR2A ← COM2A=01 | WGM21:0=10（CTC）
    write_reg(&mut words, 0xB3, 199); // OCR2A = TOP = 199
    write_reg(&mut words, 0xB1, 0x01); // TCCR2B ← CS=001
    words.push(sbi(0x04, 3)); // DDRB.PB3 = 输出（OC2A）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 3)]);
    m.run_for_cycles(900).expect("执行约 4 个 CTC 周期");
    let ev = m.pin_events().to_vec();
    let times: Vec<u64> = ev.iter().map(|e| e.0).collect();
    let deltas: Vec<u64> = times.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(deltas.len() >= 3, "应当至少翻转 3 次：{ev:?}");
    for d in &deltas[1..] {
        assert_eq!(*d, 200, "Timer2 CTC：每 200 周期翻转（实际 {d}）");
    }
    assert_ne!(m.data(0x37).expect("TIFR2") & 0x02, 0, "OCF2A 置位");
}

/// **L2a：Timer1 相位修正 PWM（WGM=1，TOP=0xFF）+ OCR1A=64（≈25%）**：
/// 周期 = **2·TOP = 510** 个定时器时钟（fast PWM 的一半）；非反相高电平 = 2·OCR = 128 个时钟
/// ⇒ 高 ≈ 25%（§15.9.4 p.103：上计数比较清零、下计数比较置位）。
#[test]
fn timer1_phase_correct_pwm_is_25_percent_at_half_frequency() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x80, 0x81); // COM1A=10（非反相）| WGM11:10=01（phase correct 8-bit）
    write_reg16(&mut words, 0x89, 0x88, 64); // OCR1A = 64
    write_reg(&mut words, 0x81, 0x01); // TCCR1B ← CS=001（WGM13:12=00）
    words.push(sbi(0x04, 1));
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 1)]);
    m.run_for_cycles(3_000).expect("执行约 5 个周期");
    let ev = m.pin_events().to_vec();
    let highs = high_pulses(&ev);
    let per = periods(&ev);
    assert!(!highs.is_empty(), "应当量到高电平：{ev:?}");
    for h in &highs {
        assert!(
            h.abs_diff(128) <= 2,
            "相位修正 PWM 25%：高电平 = 2·OCR1A = 128 个时钟（实际 {h}；事件 {ev:?}）"
        );
    }
    for p in &per {
        assert!(
            p.abs_diff(510) <= 2,
            "相位修正 PWM 周期 = 2·TOP = 510（fast PWM 是 256 的两倍；实际 {p}）"
        );
    }
}

/// **L2b：Timer2 相位修正 PWM（WGM=1，TOP=0xFF）+ OCR2A=64**：周期 510、高 128。
#[test]
fn timer2_phase_correct_pwm_is_25_percent_at_half_frequency() {
    let mut words = Vec::new();
    write_reg(&mut words, 0xB1, 0x00);
    write_reg(&mut words, 0xB0, 0x81); // COM2A=10 | WGM21:0=01（phase correct 8-bit）
    write_reg(&mut words, 0xB3, 64); // OCR2A = 64
    write_reg(&mut words, 0xB1, 0x01); // CS=001
    words.push(sbi(0x04, 3));
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 3)]);
    m.run_for_cycles(3_000).expect("执行约 5 个周期");
    let ev = m.pin_events().to_vec();
    let highs = high_pulses(&ev);
    let per = periods(&ev);
    assert!(!highs.is_empty(), "应当量到高电平：{ev:?}");
    for h in &highs {
        assert!(
            h.abs_diff(128) <= 2,
            "Timer2 相位修正 25% 高电平应当 128（实际 {h}）"
        );
    }
    for p in &per {
        assert!(
            p.abs_diff(510) <= 2,
            "Timer2 相位修正周期应当 510（实际 {p}）"
        );
    }
}

/// **L3a：Timer1 输入捕获（ICP1=PB0）**：`ICES1=1`（上升沿）时，把 PB0 拉高 ⇒
/// `ICR1 = 当时 TCNT1`、置 `ICF1`（§15.6 p.95-96）；**极性不匹配的边沿不触发**；
/// 改成 `ICES1=0` 后下降沿才触发。
#[test]
fn timer1_input_capture_edges_and_polarity() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x81, 0x41); // TCCR1B ← ICES1=1（上升沿）| CS=001
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run_for_cycles(20).expect("跑 20 周期");
    // 先确保 ICP1 为低（无捕获；ICES=1 只认上升沿）
    m.set_pin_input(1, 0, false);
    m.run_for_cycles(15).expect("再跑 15 周期");
    let before = u16_at(&m, 0x84); // TCNT1
    m.set_pin_input(1, 0, true); // 上升沿
    // §15.6.1 p.96 / §16.3 p.114：ICP1 先过同步器（模型 2 个 CPU 周期）⇒ 立刻还不更新
    assert_eq!(u16_at(&m, 0x86), 0, "同步器：边沿后 ICR1 不应立即更新");
    assert_eq!(
        m.data(0x36).expect("TIFR1") & 0x20,
        0,
        "同步器：ICF1 还不应置位"
    );
    m.run_for_cycles(2).expect("2 个 CPU 周期后同步完成");
    assert_eq!(
        u16_at(&m, 0x86),
        before.wrapping_add(2),
        "同步 2 周期后捕获：ICR1 = 边沿后 +2 的 TCNT1（期望 {}，实际 {}）",
        before.wrapping_add(2),
        u16_at(&m, 0x86)
    );
    assert_ne!(m.data(0x36).expect("TIFR1") & 0x20, 0, "ICF1 置位");
    // 极性不匹配：ICES=1 时下降沿不触发
    m.set_data(0x36, &[0x00]).expect("清 TIFR1"); // 直接清数据（测试观测用）
    let icr = u16_at(&m, 0x86);
    m.set_pin_input(1, 0, false);
    m.run_for_cycles(2).expect("同步后检查");
    assert_eq!(u16_at(&m, 0x86), icr, "ICES=1 时下降沿不应更新 ICR1");
    assert_eq!(
        m.data(0x36).expect("TIFR1") & 0x20,
        0,
        "ICF1 不应被下降沿置位"
    );
    // 改成 ICES1=0（下降沿捕获）
    m.set_data(0x81, &[0x01]).expect("TCCR1B ← CS=1, ICES=0");
    m.run_for_cycles(10).expect("再跑 10 周期");
    m.set_pin_input(1, 0, true); // 上升沿：不触发
    m.run_for_cycles(2).expect("同步后检查");
    assert_eq!(
        m.data(0x36).expect("TIFR1") & 0x20,
        0,
        "ICES=0 时上升沿不触发"
    );
    let before_fall = u16_at(&m, 0x84);
    m.set_pin_input(1, 0, false); // 下降沿：触发（同步 2 周期后）
    m.run_for_cycles(2).expect("同步 2 周期");
    assert_eq!(
        u16_at(&m, 0x86),
        before_fall.wrapping_add(2),
        "ICES=0 时下降沿经 2 周期同步后捕获 TCNT1（期望 {}，实际 {}）",
        before_fall.wrapping_add(2),
        u16_at(&m, 0x86)
    );
    assert_ne!(m.data(0x36).expect("TIFR1") & 0x20, 0, "下降沿应当置 ICF1");
}

/// **L3b：输入捕获降噪器（`ICNC1=1`）**：边沿先过同步器（模型 2 周期，§15.6.1 p.96），
/// 再经降噪器 **4 个系统时钟**（§15.6.2 p.97）才更新 ICR1 ⇒ 共 6 个 CPU 周期；
/// 捕获值 = 触发时 TCNT1 + 6。
#[test]
fn timer1_input_capture_noise_canceler_delays_four_cycles() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x81, 0xC1); // ICNC1=1 | ICES1=1 | CS=001
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run_for_cycles(20).expect("跑 20 周期");
    let c0 = u16_at(&m, 0x84);
    m.set_pin_input(1, 0, true); // 上升沿（同步 2 + ICNC 4 ⇒ 共 6）
    assert_eq!(u16_at(&m, 0x86), 0, "降噪器：边沿后 ICR1 还不应立即更新");
    assert_eq!(m.data(0x36).expect("TIFR1") & 0x20, 0, "ICF1 还不应置位");
    m.run_for_cycles(3).expect("3 个周期后仍未更新");
    assert_eq!(u16_at(&m, 0x86), 0, "3 个周期后仍未更新（需要 6 个）");
    m.run_for_cycles(10).expect("跑到第 6 个周期之后");
    assert_eq!(
        u16_at(&m, 0x86),
        c0.wrapping_add(6),
        "ICNC1：同步 2 + 降噪 4 = 6 个系统时钟后 ICR1 = 触发时 TCNT1 + 6（期望 {}，实际 {}）",
        c0.wrapping_add(6),
        u16_at(&m, 0x86)
    );
    assert_ne!(m.data(0x36).expect("TIFR1") & 0x20, 0, "ICF1 置位");
}

/// 一段带中断向量表的程序：`reset → main`、`vector_word → isr`，ISR 只 `INC r18; RETI`。
///
/// 返回 `(words, main_word, isr_word)`；`vector_word` 是给定时器中断的向量字地址
/// （Table 11-1 p.49：字地址 = 2×(VectorNo−1)）。
fn interrupt_program(vector_word: u16, main: Vec<u16>) -> (Vec<u16>, u16, u16) {
    let main_word = 30u16;
    let isr_word = 60u16;
    let mut words: Vec<u16> = Vec::new();
    words.extend(jmp_words(main_word)); // 0..1：RESET → main
    while (words.len() as u16) < vector_word {
        words.push(0x0000);
    }
    words.extend(jmp_words(isr_word)); // 该定时器向量 → ISR
    while (words.len() as u16) < main_word {
        words.push(0x0000);
    }
    words.extend(main);
    while (words.len() as u16) < isr_word {
        words.push(0x0000);
    }
    words.push(inc(18));
    words.push(RETI);
    (words, main_word, isr_word)
}

/// **L4a：Timer1 COMPA 中断真的派发**（`TIMSK1.OCIE1A`，向量字地址 **22** = Table 11-1 p.49 的
/// TIMER1 COMPA No.12 ⇒ 字 2×(12−1)=22）：CTC（OCR1A=9、CS=1）⇒ 每 10 周期比较匹配，
/// 清 `I`/压栈/跳向量/`RETI` 后继续；断言 `interrupts_taken ≥ 3`、轨迹含 22、ISR 计数器递增。
#[test]
fn timer1_compa_interrupt_dispatches_to_vector_22() {
    let mut main = Vec::new();
    write_reg(&mut main, 0x81, 0x00); // TCCR1B 停表
    write_reg16(&mut main, 0x89, 0x88, 9); // OCR1A = 9（TOP）
    write_reg(&mut main, 0x6F, 0x02); // TIMSK1 ← OCIE1A（bit1）
    write_reg(&mut main, 0x81, 0x09); // TCCR1B ← CTC OCR1A | CS=1
    main.push(SEI);
    main.extend(spin_loop());
    let (words, _main_word, isr_word) = interrupt_program(22, main);
    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    assert!(matches!(m.run(5_000).unwrap(), Stop::StepLimit { .. }));
    assert!(
        m.interrupts_taken() >= 3,
        "CTC 每 10 周期匹配 ⇒ 应当多次派发（实际 {}）",
        m.interrupts_taken()
    );
    assert!(
        m.trace().contains(&22),
        "执行轨迹里应当出现 Timer1 COMPA 向量字地址 22"
    );
    assert!(m.trace().contains(&isr_word), "ISR 入口应当被执行");
    assert!(
        m.reg(18) >= 3,
        "ISR 里的 INC r18 应当递增（实际 {}）",
        m.reg(18)
    );
    assert_eq!(
        m.data(0x36).expect("TIFR1") & 0x02,
        0,
        "响应向量时硬件清 OCF1A（§15.11.9 p.113）"
    );
}

/// **L4b：Timer2 COMPA 中断派发**（向量字地址 **14** = TIMER2 COMPA No.8 ⇒ 2×7）：
/// CTC（OCR2A=9、CS=1）+ `TIMSK2.OCIE2A` ⇒ 每 10 周期中断。
#[test]
fn timer2_compa_interrupt_dispatches_to_vector_14() {
    let mut main = Vec::new();
    write_reg(&mut main, 0xB1, 0x00);
    write_reg(&mut main, 0xB0, 0x02); // TCCR2A ← WGM21:0=10（CTC）
    write_reg(&mut main, 0xB3, 9); // OCR2A = TOP
    write_reg(&mut main, 0x70, 0x02); // TIMSK2 ← OCIE2A（bit1）
    write_reg(&mut main, 0xB1, 0x01); // CS=1
    main.push(SEI);
    main.extend(spin_loop());
    let (words, _main_word, isr_word) = interrupt_program(14, main);
    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    assert!(matches!(m.run(5_000).unwrap(), Stop::StepLimit { .. }));
    assert!(
        m.interrupts_taken() >= 3,
        "应当多次派发（实际 {}）",
        m.interrupts_taken()
    );
    assert!(
        m.trace().contains(&14),
        "执行轨迹里应当出现 Timer2 COMPA 向量字地址 14"
    );
    assert!(m.trace().contains(&isr_word));
    assert!(m.reg(18) >= 3);
    assert_eq!(m.data(0x37).expect("TIFR2") & 0x02, 0, "响应时硬件清 OCF2A");
}

/// **L4c：Timer1 输入捕获中断派发**（`TIMSK1.ICIE1` bit5，向量字地址 **20** =
/// TIMER1 CAPT No.11 ⇒ 2×10）：ICP1 上升沿 ⇒ ICF1 ⇒ 跳捕获向量。
#[test]
fn timer1_capture_interrupt_dispatches_to_vector_20() {
    let mut main = Vec::new();
    write_reg(&mut main, 0x81, 0x00);
    write_reg(&mut main, 0x81, 0x41); // ICES1=1 | CS=1
    write_reg(&mut main, 0x6F, 0x20); // TIMSK1 ← ICIE1（bit5）
    main.push(SEI);
    main.extend(spin_loop());
    let (words, _main_word, isr_word) = interrupt_program(20, main);
    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    m.run_for_cycles(20).expect("跑 20 周期");
    m.set_pin_input(1, 0, true); // 上升沿 ⇒ 捕获 + 中断
    assert!(matches!(m.run(1_000).unwrap(), Stop::StepLimit { .. }));
    assert!(
        m.interrupts_taken() >= 1,
        "捕获应当派发中断（实际 {}）",
        m.interrupts_taken()
    );
    assert!(
        m.trace().contains(&20),
        "轨迹里应当出现 Timer1 CAPT 向量字地址 20"
    );
    assert!(m.trace().contains(&isr_word));
    assert_eq!(
        m.data(0x36).expect("TIFR1") & 0x20,
        0,
        "响应时硬件清 ICF1（§15.11.9 p.113）"
    );
}

/// **L5a：FOC 强制输出比较**（Normal 模式、COM=toggle）：写 `TCCR1C.FOC1A` / `TCCR0B.FOC0A`
/// 立即翻转 OC 引脚（§15.11.3 p.111 / §14.9.2 p.86）；**不置中断 flag、不清计数器**；
/// FOC 位读回 0（strobe）。
#[test]
fn foc_force_compare_toggles_output_without_flag() {
    // Timer1：Normal 模式 + COM1A=01，PB1 输出；FOC1A 写 1 ⇒ 翻转一次
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x80, 0x40); // COM1A=01（toggle）、WGM=0（Normal）
    write_reg(&mut words, 0x81, 0x01); // CS=1
    words.push(sbi(0x04, 1)); // DDRB.PB1 输出
    write_reg(&mut words, 0x82, 0x80); // TCCR1C ← FOC1A
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 1)]);
    m.run_for_cycles(100).expect("执行");
    let ev = m.pin_events().to_vec();
    assert_eq!(
        ev.len(),
        2,
        "FOC1A 应当让 PB1 翻转一次（基线 + 一次变化）：{ev:?}"
    );
    assert_eq!(ev[0].3, false, "基线为低");
    assert_eq!(ev[1].3, true, "FOC1A 后翻转为高");
    assert_eq!(
        m.data(0x36).expect("TIFR1") & 0x02,
        0,
        "FOC 不置 OCF1A（p.111 原句）"
    );
    assert_eq!(m.data(0x82).expect("TCCR1C"), 0, "FOC 位读回 0（strobe）");
    // Timer0：Normal 模式 + COM0A=01，PD6 输出；写 TCCR0B=0x81（FOC0A | CS=1）⇒ 翻转一次
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x00);
    write_reg(&mut words, 0x44, 0x40); // COM0A=01（toggle）
    write_reg(&mut words, 0x45, 0x01); // CS=1
    words.push(sbi(0x0A, 6)); // DDRD.PD6 输出
    write_reg(&mut words, 0x45, 0x81); // TCCR0B ← FOC0A | CS=1
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(3, 6)]);
    m.run_for_cycles(100).expect("执行");
    let ev = m.pin_events().to_vec();
    assert_eq!(ev.len(), 2, "FOC0A 应当让 PD6 翻转一次：{ev:?}");
    assert_eq!(ev[1].3, true, "翻转后为高");
    assert_eq!(
        m.data(0x45).expect("TCCR0B") & 0xC0,
        0,
        "FOC 位读回 0（strobe）"
    );
}

/// **L5b：OCR 双缓冲**（§15.4 p.98：PWM 模式 OCR1x 双缓冲、更新点在 BOTTOM）：
/// Fast PWM（TOP=255）运行时写 OCR1A：**当前周期仍用旧值 63（25%）**，下一个 BOTTOM 后
/// 新值 127（约 50%）才生效 ⇒ 量到的两个高电平依次 ≈63、≈127。
#[test]
fn pwm_ocr_write_is_double_buffered() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x80, 0x82); // COM1A=10 非反相 | WGM11=1
    write_reg16(&mut words, 0x87, 0x86, 255); // ICR1 = TOP = 255（周期 256）
    write_reg16(&mut words, 0x89, 0x88, 63); // 旧 OCR1A = 63（≈25%）
    write_reg(&mut words, 0x81, 0x19); // 启动（WGM14 | CS=1）
    words.push(sbi(0x04, 1));
    // 先跑 ~60 个周期（第一帧内），再写新 OCR1A = 127（双缓冲：BOTTOM 时生效）
    words.push(ldi(17, 99)); // 99 次 SUBI/BRNE ≈ 298 周期（> 第一个 BOTTOM=256）
    let l = words.len() as i16;
    words.push(subi(17, 1));
    words.push(brne((l - (words.len() as i16 + 1)) as i8));
    write_reg16(&mut words, 0x89, 0x88, 127); // 写新 OCR1A（运行中 ⇒ 进 pending）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 1)]);
    m.run_for_cycles(1_500).expect("执行约 6 个周期");
    let ev = m.pin_events().to_vec();
    let highs = high_pulses(&ev);
    assert!(highs.len() >= 2, "应当量到至少两个高电平：{ev:?}");
    assert!(
        highs[0].abs_diff(63) <= 2,
        "双缓冲：写新 OCR 的当前周期仍用旧值 63（实际 {}）",
        highs[0]
    );
    assert!(
        highs[1].abs_diff(127) <= 2,
        "双缓冲：下一个 BOTTOM 后新值 127 生效（实际 {}）",
        highs[1]
    );
}

// ─────────── 三次补强：phase & frequency correct / 模拟比较器捕获 / TCNT 写屏蔽 + TIFR 延迟 + 预分频相位 ───────────
//
// 页号（仓库内 ATmega328P 7810D 数据手册）：
//   * phase & frequency correct PWM：Timer1 §15.9.5 **p.104-105**（WGM=8/9；双斜率；非反相
//     "上计数比较清零、下计数比较置位"；与 phase correct 的**唯一区别**是 OCR1x 缓冲在
//     **BOTTOM** 更新；频率公式 p.105：f = fclk/(2·N·TOP)）；WGM 表 Table 15-5 p.109。
//   * 模拟比较器：**ACSR = 0x50**（Register Summary p.279，`0x30 (0x50)`），位序
//     ACD=7/ACBG=6/ACO=5/ACI=4/ACIE=3/ACIC=2/ACIS1:0=1:0（§22.3.2 p.203）；`ACIC=1` 时
//     Timer1 输入捕获源从 ICP1 切到 **ACO**（§15.6.1 p.96 / §22.3.2 p.204）。
//   * 写 TCNTx 屏蔽下一个比较匹配：Timer0 §14.9.3 **p.87**、Timer1 §15.11.3 **p.111**、
//     Timer2 §17.11.3 **p.131**（"Writing to the TCNTn register blocks (removes) the compare
//     match on the following timer clock."）。
//   * OCF 硬件延迟：比较匹配在定时器时钟 T 发生，**下一个定时器时钟**才置 OCF
//     （Timer0 §14.6 **p.76**、Timer1 §15.5 **p.97**、Timer2 §17.5 **p.118**）。
//   * 预分频器**自由运行**且 Timer0/1 共享：§16.2 **p.114**（"The prescaler is free running,
//     i.e., operates independently of the clock select logic … shared by Timer/Counter1 and
//     Timer/Counter0"；使能后第一个计数出现在 1..N 个系统时钟内）。
// **真板未验证 ✗**（本文件验证的是解释器模型，不是真板等价）。

/// **L1a：Timer1 phase & frequency correct PWM（WGM=8，TOP=ICR1=255，OCR1A=64）**：
/// 双斜率 ⇒ 周期 = **2·TOP = 510** 个 CPU 周期；非反相高电平 = 2·OCR1A = **128**
/// （§15.9.5 p.104："cleared on compare match while upcounting, set while downcounting"）。
#[test]
fn timer1_phase_frequency_correct_pwm_wgm8_period_and_duty() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x80, 0x80); // COM1A=10（非反相），WGM11:10=00
    write_reg16(&mut words, 0x87, 0x86, 255); // ICR1 = TOP = 255
    write_reg16(&mut words, 0x89, 0x88, 64); // OCR1A = 64
    write_reg(&mut words, 0x81, 0x11); // TCCR1B ← WGM13=1,WGM12=0（WGM=8）| CS=001
    words.push(sbi(0x04, 1)); // DDRB.PB1 输出
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 1)]);
    m.run_for_cycles(3_000).expect("执行约 5 个周期");
    let ev = m.pin_events().to_vec();
    let highs = high_pulses(&ev);
    let per = periods(&ev);
    assert!(!highs.is_empty(), "应当量到高电平：{ev:?}");
    for h in &highs {
        assert!(
            h.abs_diff(128) <= 2,
            "phase&freq correct：高 = 2·OCR1A = 128（实际 {h}；事件 {ev:?}）"
        );
    }
    for p in &per {
        assert!(
            p.abs_diff(510) <= 2,
            "phase&freq correct 周期 = 2·TOP = 510（实际 {p}）"
        );
    }
}

/// **L1b：Timer1 phase & frequency correct PWM（WGM=9，TOP=OCR1A=255）+ 通道 B 占空比**：
/// 与 WGM=8 同周期（510），OC1B（PB2）高 = 2·OCR1B = 128（§15.9.5 p.104；TOP=OCR1A 的 WGM=9）。
#[test]
fn timer1_phase_frequency_correct_wgm9_uses_ocr1a_as_top() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x80, 0x21); // COM1B=10（bit5:4）| WGM10=1（WGM=9 的低位）
    write_reg16(&mut words, 0x89, 0x88, 255); // OCR1A = TOP = 255（WGM=9 的 TOP）
    write_reg16(&mut words, 0x8B, 0x8A, 64); // OCR1B = 64
    write_reg(&mut words, 0x81, 0x11); // WGM=9（WGM13=1,WGM12=0）| CS=1
    words.push(sbi(0x04, 2)); // DDRB.PB2 输出（OC1B）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.trace_pins(&[(1, 2)]);
    m.run_for_cycles(3_000).expect("执行约 5 个周期");
    let ev = m.pin_events().to_vec();
    let highs = high_pulses(&ev);
    let per = periods(&ev);
    assert!(!highs.is_empty(), "应当量到 PB2 高电平：{ev:?}");
    for h in &highs {
        assert!(
            h.abs_diff(128) <= 2,
            "WGM=9：OC1B 高 = 2·OCR1B = 128（实际 {h}）"
        );
    }
    for p in &per {
        assert!(
            p.abs_diff(510) <= 2,
            "WGM=9：周期 = 2·OCR1A(TOP) = 510（实际 {p}）"
        );
    }
}

/// 造一个"跑双斜率 PWM、在约第 205 个 CPU 周期把 OCR1A 从 63 改成 127、然后死循环"的程序；
/// `tccr1b` 决定 WGM（0x11 = WGM=8 phase & frequency correct；0x01 = WGM=1 phase correct）。
fn pwm_update_program(tccr1b: u8, tccr1a: u8) -> Vec<u16> {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x80, tccr1a); // COM1A=10 非反相 + 对应 WGM 低位
    write_reg16(&mut words, 0x87, 0x86, 255); // ICR1 = TOP = 255
    write_reg16(&mut words, 0x89, 0x88, 63); // 旧 OCR1A = 63
    write_reg(&mut words, 0x81, tccr1b); // 启动双斜率 PWM
    words.push(sbi(0x04, 1));
    words.push(ldi(17, 60)); // 延迟 ≈ 1 + 3·60 = 181 周期（写新值时约在第 205 周期，第一 TOP 之前）
    let l = words.len() as i16;
    words.push(subi(17, 1));
    words.push(brne((l - (words.len() as i16 + 1)) as i8));
    write_reg16(&mut words, 0x89, 0x88, 127); // 运行中写新 OCR1A = 127
    words.extend(spin_loop());
    words
}

/// **L1c：OCR 更新点**：phase correct（WGM=1）在 **TOP** 更新 OCR1x，phase & frequency
/// correct（WGM=8）在 **BOTTOM** 更新（§15.9.5 p.104："The main difference … is the time the
/// OCR1x register is updated by the OCR1x buffer register"）。
///
/// 程序在第一周期上升段（约第 205 周期、TOP=255 之前）把 OCR1A 从 63 改成 127；两种模式的
/// 第一个高电平不同：
/// * WGM=1（TOP 更新）：TOP(255) 时就换成 127 ⇒ 下计数比较在 127 置位 ⇒ 第一个高 = 2·127 = **254**；
/// * WGM=8（BOTTOM 更新）：第一周期下计数比较仍用旧 63 ⇒ 高从 63 的比较开始；第一个 BOTTOM(510)
///   才换 127，高延续到下一次上计数比较 127 ⇒ 第一个高 = (510 - 447) + 127 = **190**；
///   第二周期起高 = 2·127 = **254**。
#[test]
fn phase_freq_correct_updates_ocr_at_bottom_phase_correct_at_top() {
    for (tccr1b, tccr1a, want_first) in [(0x01u8, 0x81u8, 254u64), (0x11, 0x80, 190)] {
        let words = pwm_update_program(tccr1b, tccr1a);
        let mut m = Machine::new(&bytes(&words)).expect("装载");
        m.trace_pins(&[(1, 1)]);
        m.run_for_cycles(2_000).expect("执行约 4 个周期");
        let ev = m.pin_events().to_vec();
        let highs = high_pulses(&ev);
        assert!(highs.len() >= 2, "应当量到至少两个高电平：{ev:?}");
        assert!(
            highs[0].abs_diff(want_first) <= 4,
            "WGM={}：第一个高电平应当 ≈{want_first}（实际 {}；事件 {ev:?}）",
            if tccr1b == 0x11 { 8 } else { 1 },
            highs[0]
        );
        assert!(
            highs[1].abs_diff(254) <= 4,
            "WGM={}：第二周期起高 = 2·127 = 254（实际 {}）",
            if tccr1b == 0x11 { 8 } else { 1 },
            highs[1]
        );
    }
}

/// **L2a：`ACSR.ACIC=1` ⇒ Timer1 捕获源是 ACO**（§15.6.1 p.96 / §22.3.2 p.204）：
/// 注入 ACO 上升沿 ⇒ `ICR1 = TCNT1`、`ICF1` 置位；`ACSR.ACO` 读回注入值；
/// `ACSR.ACI` 置位；写 `ACSR` 的 ACI=1 清它（顺带保留 ACIC）。
#[test]
fn analog_comparator_capture_uses_aco_when_acic_set() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x81, 0x41); // TCCR1B ← ICES1=1（上升沿）| CS=1
    write_reg(&mut words, 0x50, 0x04); // ACSR ← ACIC=1（捕获源切到 ACO）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run_for_cycles(20).expect("跑 20 周期");
    let before = u16_at(&m, 0x84); // TCNT1
    // ICP1 的边沿在 ACIC=1 时**不该**触发捕获（源是 ACO）
    m.set_pin_input(1, 0, true);
    assert_eq!(
        m.data(0x36).expect("TIFR1") & 0x20,
        0,
        "ACIC=1 时 ICP1 边沿不该置 ICF1"
    );
    // 注入 ACO 上升沿 ⇒ 捕获
    m.set_analog_comparator_output(true);
    assert_eq!(
        u16_at(&m, 0x86),
        before,
        "ACIC=1：ACO 上升沿应当捕获触发时刻的 TCNT1（期望 {before}）"
    );
    assert_ne!(
        m.data(0x36).expect("TIFR1") & 0x20,
        0,
        "ACO 边沿应当置 ICF1"
    );
    assert_ne!(
        m.data(0x50).expect("ACSR") & 0x20,
        0,
        "ACSR.ACO 读回注入的高电平"
    );
    assert_ne!(
        m.data(0x50).expect("ACSR") & 0x10,
        0,
        "比较器输出变化应当置 ACI（bit4）"
    );
}

/// **L2b：`ACIC=0` 时 ACO 不参与捕获（捕获源仍是 ICP1）**：注入 ACO 跳变 ⇒ 无捕获；
/// 把 `TCCR1B.ICES1` 置 1 后 ICP1 上升沿 ⇒ 捕获（§15.6.1 p.96）。
#[test]
fn analog_comparator_ignored_when_acic_clear() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x81, 0x41); // ICES1=1 | CS=1（ACSR.ACIC=0，默认）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run_for_cycles(20).expect("跑 20 周期");
    m.set_analog_comparator_output(true); // ACO 跳变：ACIC=0 ⇒ 不捕获
    assert_eq!(
        m.data(0x36).expect("TIFR1") & 0x20,
        0,
        "ACIC=0 时 ACO 不该触发捕获"
    );
    assert_eq!(u16_at(&m, 0x86), 0, "ACIC=0 时 ICR1 不该被 ACO 更新");
    let before = u16_at(&m, 0x84);
    m.set_pin_input(1, 0, true); // ICP1 上升沿 ⇒ 同步 2 周期后捕获
    m.run_for_cycles(2).expect("ICP1 同步 2 周期");
    assert_eq!(
        u16_at(&m, 0x86),
        before.wrapping_add(2),
        "ACIC=0：ICP1 上升沿同步 2 周期后应当捕获 TCNT1（期望 {}）",
        before.wrapping_add(2)
    );
    assert_ne!(
        m.data(0x36).expect("TIFR1") & 0x20,
        0,
        "ICP1 上升沿应当置 ICF1"
    );
}

/// **L3a：写 `TCNT0` 屏蔽下一个定时器时钟的比较匹配**（§14.9.3 p.87）：
/// 程序把 `OCR0A=3`、`TCNT0=2` 后进入死循环 —— 紧接着的一拍计数器到 3，但这个比较匹配
/// 被**屏蔽**（`OCF0A` 不置）；之后计数器继续走，下一圈再到 3 时才置 `OCF0A`。
#[test]
fn writing_tcnt_blocks_the_next_compare_match() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x01); // clk/1
    write_reg(&mut words, 0x47, 0x03); // OCR0A = 3（正常模式下立即生效）
    write_reg(&mut words, 0x46, 0x02); // TCNT0 = 2 ⇒ 下一拍到 3（比较匹配被屏蔽）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run_for_cycles(5).expect("跑过被屏蔽的那一拍");
    assert_eq!(
        m.data(0x55).expect("TIFR0") & 0x02,
        0,
        "写 TCNT0 后的第一个比较匹配应当被屏蔽（OCF0A 不置位）"
    );
    m.run_for_cycles(400).expect("等计数器绕一圈再到 3");
    assert_ne!(
        m.data(0x55).expect("TIFR0") & 0x02,
        0,
        "绕一圈后正常的比较匹配应当置 OCF0A"
    );
}

/// **L3b：`OCF` 在比较匹配的**下一个定时器时钟**才置位**（§14.6 p.76 / §15.5 p.97 /
/// §17.5 p.118："A match will set the output compare flag at the next timer clock cycle"）。
///
/// 用 clk/8 把定时器时钟拉开（8 个 CPU 周期），逐指令采样 `TCNT0`：
/// 计数器第一次变成 `OCR0A=5` 的那一拍 `OCF0A` 仍是 0；下一次定时器时钟（计数器到 6）才置 1。
#[test]
fn ocf_is_set_at_the_next_timer_clock() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x02); // clk/8（定时器时钟间隔 8 个 CPU 周期）
    write_reg(&mut words, 0x47, 0x05); // OCR0A = 5
    write_reg(&mut words, 0x46, 0x00); // TCNT0 = 0
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run(10).expect("执行初始化");
    let mut at_match: Option<u8> = None;
    let mut after: Option<u8> = None;
    for _ in 0..200 {
        m.step().expect("单步");
        let c = m.data(0x46).expect("TCNT0");
        let flag = m.data(0x55).expect("TIFR0") & 0x02;
        if c == 5 && at_match.is_none() {
            at_match = Some(flag);
        }
        if c == 6 && at_match.is_some() {
            after = Some(flag);
            break;
        }
    }
    assert_eq!(
        at_match,
        Some(0),
        "比较匹配那一拍 OCF0A 还不该置位（延迟一个定时器时钟）"
    );
    assert_eq!(
        after,
        Some(0x02),
        "下一个定时器时钟（计数器到 6）应当置 OCF0A"
    );
}

/// **L3c：预分频器自由运行、Timer0/Timer1 共享同一相位**（§16.2 p.114）：
/// 两个定时器都选 clk/8，同时运行后每个指令步内两个 `TCNT` 的增量应当**相同**
/// （它们在同样的 CPU 周期得到定时器时钟）。
#[test]
fn timer0_and_timer1_share_free_running_prescaler_phase() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x02); // Timer0 ← clk/8
    write_reg(&mut words, 0x46, 0x00); // TCNT0 = 0
    write_reg(&mut words, 0x81, 0x02); // Timer1 ← clk/8
    write_reg(&mut words, 0x85, 0x00); // TCNT1H = 0
    write_reg(&mut words, 0x84, 0x00); // TCNT1L = 0
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run(20).expect("执行初始化");
    let (mut c0, mut c1) = (u16_at(&m, 0x46), u16_at(&m, 0x84));
    let mut total = 0u16;
    for _ in 0..60 {
        m.step().expect("单步");
        let (n0, n1) = (u16_at(&m, 0x46), u16_at(&m, 0x84));
        let (d0, d1) = (n0.wrapping_sub(c0), n1.wrapping_sub(c1));
        assert_eq!(
            d0, d1,
            "共享预分频：同一步内 Timer0/Timer1 的计数增量应当相同（Timer0 +{d0}，Timer1 +{d1}）"
        );
        total += d0;
        c0 = n0;
        c1 = n1;
    }
    assert!(
        total >= 5,
        "60 步（约 100+ 周期）内应当累计到多个 /8 定时器时钟（实际 {total}）"
    );
}

// ─────────── 四次补强：模拟比较器中断 / GTCCR 预分频复位 / ICP1 同步 / T0-T1 外部时钟 ───────────
//
// 页号（仓库内 ATmega328P 7810D 数据手册）：
//   * 模拟比较器：`ACSR`=0x50（Register Summary p.279；§22.3.2 **p.203**：ACD=7/ACBG=6/ACO=5/
//     ACI=4/ACIE=3/ACIC=2/ACIS1:0=1:0；ACI 由 ACIS 选的事件置位、**执行中断向量时硬件清 ACI**
//     也可写 1 清；ACO 同步延迟 1-2 时钟）；`ACIS` 触发模式 Table 22-2 **p.204**
//     （00 翻转 / 01 保留 / 10 下降沿 / 11 上升沿）；中断向量 `ANALOG COMP` = Table 11-1
//     **p.49** No.24（字节 0x002E）⇒ 4 字节 JMP 向量的字地址 = 2×(24−1) = **46**。
//   * `GTCCR`=0x43（p.279）：`TSM`=7 / `PSRASY`=1（Timer2）/ `PSRSYNC`=0（Timer0/1 共享）
//     —— §16.4.1 **p.115**：写 PSR 位复位预分频器；TSM=1 时写进 PSR 的值被**保持**（复位信号
//     一直有效、定时器停住），TSM 写 0 时硬件清 PSR 位、定时器同时开始计数。
//   * ICP1 同步：§15.6.1 **p.96**（ICP1/ACO 用与 T1 相同的同步+边沿检测）；§16.3 **p.114**
//     （T1/T0 引脚每系统时钟采样一次，同步+边沿检测引入 **2.5-3.5** 个系统时钟延迟；
//     模型按任务要求取 **2 个 CPU 周期**）。
//   * 外部时钟：`T0=PD4` / `T1=PD5`（p.3）；`CS=110` = 下降沿、`CS=111` = 上升沿
//     （Table 14-9 **p.87** / Table 15-6 **p.110**；"transitions on the T0/T1 pin will clock the
//     counter even if the pin is configured as an output"，p.87/p.110）；同步延迟 §16.3 p.114。
// **真板未验证 ✗**（本文件验证解释器模型，不是真板等价）。

/// **L1a：模拟比较器中断真的派发到 `ANALOG COMP` 向量（字地址 46）**：
/// `ACSR.ACIE=1` + `ACIS=11`（上升沿）+ `SEI`；注入 ACO 上升沿 ⇒ ACI 置位 ⇒
/// 跳向量 46、跑 ISR、响应时硬件清 ACI（§22.3.2 p.203 / Table 11-1 p.49）。
#[test]
fn analog_comparator_interrupt_dispatches_to_vector_46() {
    let main_word = 60u16;
    let isr_word = 80u16;
    let mut main = Vec::new();
    write_reg(&mut main, 0x50, 0x0B); // ACSR ← ACIE(bit3) | ACIS1:0=11（上升沿）
    main.push(SEI);
    main.extend(spin_loop());
    let mut words: Vec<u16> = Vec::new();
    words.extend(jmp_words(main_word)); // 0..1：RESET → main
    while (words.len() as u16) < 46 {
        words.push(0x0000);
    }
    words.extend(jmp_words(isr_word)); // 46..47：ANALOG COMP 向量 → ISR
    while (words.len() as u16) < main_word {
        words.push(0x0000);
    }
    words.extend(main);
    while (words.len() as u16) < isr_word {
        words.push(0x0000);
    }
    words.push(inc(18));
    words.push(RETI);
    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    m.run_for_cycles(40).expect("执行初始化"); // 写完 ACSR + SEI
    m.set_analog_comparator_output(true); // ACO 上升沿 ⇒ ACI
    assert_ne!(
        m.data(0x50).expect("ACSR") & 0x10,
        0,
        "ACO 上升沿应当置 ACI（ACIS=11）"
    );
    m.run_for_cycles(200).expect("等待中断派发");
    assert!(
        m.interrupts_taken() >= 1,
        "模拟比较器中断应当派发（实际 {}）",
        m.interrupts_taken()
    );
    assert!(
        m.trace().contains(&46),
        "执行轨迹里应当出现 ANALOG COMP 向量字地址 46"
    );
    assert!(m.trace().contains(&isr_word), "ISR 入口应当被执行");
    assert!(m.reg(18) >= 1, "ISR 里的 INC r18 应当递增");
    assert_eq!(
        m.data(0x50).expect("ACSR") & 0x10,
        0,
        "响应向量时硬件清 ACI（§22.3.2 p.203）"
    );
}

/// **L1b：`ACIS1:0` 三种触发模式 + 保留模式**（Table 22-2 p.204）：
/// 00 = 输出翻转（任意沿）、01 = 保留（不触发）、10 = 下降沿、11 = 上升沿。
/// 每个组合用一台干净机器，只注入一次边沿后看 `ACSR.ACI`。
#[test]
fn analog_comparator_acis_trigger_modes_follow_the_table() {
    // (ACIS 值, 初始电平, 新电平, 期望 ACI)
    let cases: [(u8, bool, bool, bool); 5] = [
        (0b00, false, true, true),  // 翻转：上升沿也触发
        (0b01, false, true, false), // 保留：不触发
        (0b11, false, true, true),  // 上升沿：触发
        (0b11, true, false, false), // 上升沿：下降沿不触发
        (0b10, true, false, true),  // 下降沿：触发
    ];
    for (acis, initial, next, want_aci) in cases {
        let mut words = Vec::new();
        write_reg(&mut words, 0x50, acis | 0x10); // ACSR ← ACIS | ACI=1（清旧 flag）
        words.extend(spin_loop());
        let mut m = Machine::new(&bytes(&words)).expect("装载");
        // 若需要初始高电平，先在程序执行前注入（随后程序写 ACSR 会清 ACI）
        if initial {
            m.set_analog_comparator_output(true);
        }
        m.run_for_cycles(30).expect("执行初始化");
        assert_eq!(
            m.data(0x50).expect("ACSR") & 0x10,
            0,
            "初始化后 ACI 应当已清"
        );
        m.set_analog_comparator_output(next);
        let got = m.data(0x50).expect("ACSR") & 0x10 != 0;
        assert_eq!(
            got,
            want_aci,
            "ACIS={acis:02b}：{initial}→{next} 时 ACI 应当 {}（实际 {}）",
            if want_aci { "置位" } else { "不置位" },
            if got { "置位" } else { "不置位" }
        );
    }
}

/// **L1c：`ACBG` 可写读回、`ACI` 写 1 清**（§22.3.2 p.203）：
/// 写 ACSR=0x40 ⇒ 读回 bit6=1；再写 0x00 ⇒ bit6=0。另：ACO 变化置 ACI 后，向 ACSR 写
/// ACI=1 能把 flag 清掉（程序里 `ldi 0x13; sts 0x50`）。
#[test]
fn acbg_is_read_write_and_aci_write_one_clears() {
    // ACBG 读回
    for (value, want) in [(0x40u8, true), (0x00, false)] {
        let mut words = Vec::new();
        write_reg(&mut words, 0x50, value); // ACSR ← value
        words.extend(spin_loop());
        let mut m = Machine::new(&bytes(&words)).expect("装载");
        m.run_for_cycles(20).expect("执行初始化");
        let got = m.data(0x50).expect("ACSR") & 0x40 != 0;
        assert_eq!(got, want, "ACBG 写 {value:#04X} 后读回应当 {want}");
    }
    // ACI 写 1 清：程序先设 ACIS=11、延迟，再写 ACSR=0x13（ACIS=11 | ACI=1）清 flag
    let mut words = Vec::new();
    write_reg(&mut words, 0x50, 0x03); // ACIS=11（上升沿），ACIE=0
    words.push(ldi(17, 20)); // 延迟 ≈61 周期
    let l = words.len() as i16;
    words.push(subi(17, 1));
    words.push(brne((l - (words.len() as i16 + 1)) as i8));
    write_reg(&mut words, 0x50, 0x13); // ACSR ← ACIS=11 | ACI=1（写 1 清 ACI）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run_for_cycles(30).expect("执行到延迟中");
    m.set_analog_comparator_output(true); // 上升沿 ⇒ ACI 置位
    assert_ne!(m.data(0x50).expect("ACSR") & 0x10, 0, "注入后 ACI 应当置位");
    m.run_for_cycles(200).expect("执行到写 ACSR 清 flag");
    assert_eq!(
        m.data(0x50).expect("ACSR") & 0x10,
        0,
        "向 ACI 写 1 应当清 flag（§22.3.2 p.203）"
    );
}

/// **L2a：`GTCCR.PSRSYNC` 复位 Timer0/1 共享预分频相位、不动 Timer2**（§16.4.1 p.115）：
/// 程序让 Timer0/Timer2 都跑 clk/8，延迟后写 `GTCCR=0x01`（PSRSYNC）。
/// 复位后 Timer0 的计数相位被清零（此后每 8 个周期一次），Timer2 相位保持原样（从机器启动
/// 起每 8 周期一次）—— 两者的"计数周期相位"因此不同：实测 Timer0 变化发生在 `cycle%8==5`，
/// Timer2 在 `cycle%8==0`。
#[test]
fn gtccr_psrsync_resets_shared_prescaler_phase_only() {
    // 用**引脚事件**（CPU 周期精确）观察相位：Timer0/Timer2 都跑 CTC /8、OCR=3、
    // COM=01（toggle）⇒ OC 每 4 个定时器时钟 = 32 个 CPU 周期翻转一次。
    // 比较"不写 PSR 位（GTCCR=0x00）"与"写 PSRSYNC（0x01）/ PSRASY（0x02）"两次运行的事件周期：
    // PSRSYNC ⇒ Timer0 相位变、Timer2 不变；PSRASY ⇒ Timer2 相位变、Timer0 不变（§16.4.1 p.115）。
    let run = |gtccr_value: u8| -> (Vec<u64>, Vec<u64>) {
        let mut words = Vec::new();
        write_reg(&mut words, 0x44, 0x42); // Timer0: COM0A=01 toggle | WGM01:0=10（CTC）
        write_reg(&mut words, 0x47, 0x03); // OCR0A = 3
        write_reg(&mut words, 0x45, 0x02); // Timer0 ← clk/8
        write_reg(&mut words, 0xB0, 0x42); // Timer2: COM2A=01 toggle | WGM21:0=10（CTC）
        write_reg(&mut words, 0xB3, 0x03); // OCR2A = 3
        write_reg(&mut words, 0xB1, 0x02); // Timer2 ← clk/8
        words.push(sbi(0x0A, 6)); // DDRD.PD6 输出（OC0A）
        words.push(sbi(0x04, 3)); // DDRB.PB3 输出（OC2A）
        words.push(ldi(17, 5)); // 延迟
        let l = words.len() as i16;
        words.push(subi(17, 1));
        words.push(brne((l - (words.len() as i16 + 1)) as i8));
        write_reg(&mut words, 0x43, gtccr_value); // GTCCR（基线 0x00 / PSRSYNC 0x01 / PSRASY 0x02）
        words.extend(spin_loop());
        let mut m = Machine::new(&bytes(&words)).expect("装载");
        m.trace_pins(&[(3, 6), (1, 3)]);
        m.run_for_cycles(2_000).expect("执行约 60 个 OC 翻转周期");
        let mut t0 = Vec::new();
        let mut t2 = Vec::new();
        for &(cycle, port, bit, _) in m.pin_events() {
            if (port, bit) == (3, 6) {
                t0.push(cycle);
            } else if (port, bit) == (1, 3) {
                t2.push(cycle);
            }
        }
        (t0, t2)
    };
    let (base0, base2) = run(0x00);
    let (sync0, sync2) = run(0x01); // PSRSYNC：复位 Timer0/1 共享预分频
    let (async0, async2) = run(0x02); // PSRASY：复位 Timer2 预分频
    assert!(
        base0.len() >= 5 && base2.len() >= 5,
        "应当量到足够多的 OC 翻转：{base0:?} {base2:?}"
    );
    assert_eq!(
        sync2, base2,
        "PSRSYNC 不应改变 Timer2（独立预分频）的 OC 相位"
    );
    assert_ne!(
        sync0, base0,
        "PSRSYNC 应当改变 Timer0（共享预分频）的 OC 相位"
    );
    assert_eq!(
        async0, base0,
        "PSRASY 不应改变 Timer0/1（共享预分频）的 OC 相位"
    );
    assert_ne!(
        async2, base2,
        "PSRASY 应当改变 Timer2（独立预分频）的 OC 相位"
    );
}

/// **L2b：`GTCCR.TSM=1` 保持预分频复位、定时器停住；TSM 写 0 后同时释放**（§16.4.1 p.115）：
/// 程序写 `GTCCR=0x81`（TSM|PSRSYNC）⇒ Timer0 停住、`GTCCR` 读回 0x81；延迟后写 0x00 ⇒
/// 硬件清 PSR 位、Timer0 恢复计数。
#[test]
fn gtccr_tsm_holds_reset_until_released() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x02); // Timer0 ← clk/8
    write_reg(&mut words, 0x46, 0x00);
    write_reg(&mut words, 0x43, 0x81); // GTCCR ← TSM | PSRSYNC（保持复位）
    words.push(ldi(17, 30)); // 保持约 91 周期
    let l = words.len() as i16;
    words.push(subi(17, 1));
    words.push(brne((l - (words.len() as i16 + 1)) as i8));
    write_reg(&mut words, 0x43, 0x00); // GTCCR ← 0（释放复位）
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    // 先跑到 TSM 置位之后
    m.run_for_cycles(20).expect("执行到 TSM 置位");
    assert_ne!(m.data(0x43).expect("GTCCR") & 0x80, 0, "TSM 应当读回 1");
    assert_eq!(
        m.data(0x43).expect("GTCCR") & 0x01,
        1,
        "TSM=1 时 PSRSYNC 位保持可读"
    );
    let held = m.data(0x46).expect("TCNT0");
    m.run_for_cycles(30).expect("保持期间");
    assert_eq!(
        m.data(0x46).expect("TCNT0"),
        held,
        "TSM=1 保持预分频复位期间 Timer0 应当停住"
    );
    // 等到 TSM 释放（程序写 GTCCR=0）
    m.run_for_cycles(200).expect("释放后继续跑");
    assert_eq!(
        m.data(0x43).expect("GTCCR") & 0x80,
        0,
        "TSM 释放后应当读回 0"
    );
    let released = m.data(0x46).expect("TCNT0");
    m.run_for_cycles(100).expect("释放后计数");
    assert_ne!(
        m.data(0x46).expect("TCNT0"),
        released,
        "TSM 释放后 Timer0 应当恢复计数"
    );
}

/// **L3：ICP1 同步器 2 个 CPU 周期延迟**（§15.6.1 p.96 / §16.3 p.114）：
/// 注入 ICP1 上升沿后立刻、以及 1 个周期后 ICR1 都不更新；第 2 个周期后捕获，
/// 捕获值 = 边沿后 +2 的 TCNT1。
#[test]
fn icp1_synchronizer_delays_capture_by_two_cycles() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x81, 0x41); // ICES1=1 | CS=1
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run_for_cycles(20).expect("跑 20 周期");
    let c0 = u16_at(&m, 0x84);
    m.set_pin_input(1, 0, true);
    assert_eq!(u16_at(&m, 0x86), 0, "同步器：边沿后立即不更新 ICR1");
    m.run_for_cycles(1).expect("1 个周期后");
    assert_eq!(u16_at(&m, 0x86), 0, "同步器：1 个周期后仍未更新");
    m.run_for_cycles(2).expect("过 2 个周期");
    assert_eq!(
        u16_at(&m, 0x86),
        c0.wrapping_add(2),
        "同步 2 个 CPU 周期后捕获 ICR1 = 边沿时刻 TCNT1 + 2（期望 {}，实际 {}）",
        c0.wrapping_add(2),
        u16_at(&m, 0x86)
    );
    assert_ne!(m.data(0x36).expect("TIFR1") & 0x20, 0, "ICF1 置位");
}

/// **L4a：外部时钟 `CS=111`（T0 引脚上升沿计数）**（Table 14-9 p.87）：
/// `TCCR0B=0x07` 后内部时钟不再推进计数器（跑 100 周期 TCNT0 仍 0）；
/// 给 PD4（T0）3 个上升沿 ⇒ TCNT0=3；下降沿不计数。
#[test]
fn timer0_external_clock_counts_t0_rising_edges() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x45, 0x07); // TCCR0B ← CS=111（外部时钟，T0 上升沿）
    write_reg(&mut words, 0x46, 0x00);
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run_for_cycles(100).expect("无引脚边沿时不计数");
    assert_eq!(
        m.data(0x46).expect("TCNT0"),
        0,
        "外部时钟模式不应被内部时钟推进"
    );
    // 3 个上升沿（每次低→高，经 2 周期同步后 +1）
    for i in 1..=3u8 {
        m.set_pin_input(3, 4, false);
        m.run_for_cycles(2).expect("低电平");
        m.set_pin_input(3, 4, true);
        m.run_for_cycles(4).expect("上升沿 + 同步");
        assert_eq!(
            m.data(0x46).expect("TCNT0"),
            i,
            "T0 第 {i} 个上升沿应当让 TCNT0 = {i}"
        );
    }
    // 下降沿不计数（CS=111 只认上升沿）
    m.set_pin_input(3, 4, false);
    m.run_for_cycles(10).expect("下降沿不计数");
    assert_eq!(m.data(0x46).expect("TCNT0"), 3, "下降沿不应计数（CS=111）");
}

/// **L4b：外部时钟 `CS=110`（T1 引脚下降沿计数）**（Table 15-6 p.110）：
/// `TCCR1B=0x06` 后跑 100 周期 TCNT1 仍 0；PD5（T1）2 个下降沿 ⇒ TCNT1=2；上升沿不计数。
#[test]
fn timer1_external_clock_counts_t1_falling_edges() {
    let mut words = Vec::new();
    write_reg(&mut words, 0x81, 0x00);
    write_reg(&mut words, 0x81, 0x06); // TCCR1B ← CS=110（外部时钟，T1 下降沿）
    write_reg(&mut words, 0x85, 0x00);
    write_reg(&mut words, 0x84, 0x00);
    words.extend(spin_loop());
    let mut m = Machine::new(&bytes(&words)).expect("装载");
    m.run_for_cycles(100).expect("无引脚边沿时不计数");
    assert_eq!(u16_at(&m, 0x84), 0, "外部时钟模式不应被内部时钟推进");
    for i in 1..=2u16 {
        m.set_pin_input(3, 5, true);
        m.run_for_cycles(2).expect("高电平");
        m.set_pin_input(3, 5, false);
        m.run_for_cycles(4).expect("下降沿 + 同步");
        assert_eq!(u16_at(&m, 0x84), i, "T1 第 {i} 个下降沿应当让 TCNT1 = {i}");
    }
    // 上升沿不计数（CS=110 只认下降沿）
    m.set_pin_input(3, 5, true);
    m.run_for_cycles(10).expect("上升沿不计数");
    assert_eq!(u16_at(&m, 0x84), 2, "上升沿不应计数（CS=110）");
}

// ─────────── 外部中断 INT0（task-138：`on btn.edge` 的真 ISR 执行器侧）───────────
//
// 手册事实（ATmega328P 7810D）：
//   * INT0 向量：Table 11-1 **p.49** No.2（程序地址 0x0002；0 起算 1）⇒ 32KB 的 4 字节 JMP
//     向量字地址 **2**；
//   * `EICRA` 数据地址 **0x69**（§12.2.1 **p.54** 位表；ISC01:0 = bit1:0：00 低电平 /
//     01 任意逻辑变化 / 10 下降沿 / 11 上升沿，Table 12-2 p.54）；
//   * `EIMSK` 数据地址 **0x3D**（I/O 0x1D；§12.2.2 **p.55**，bit0=INT0）；
//   * `EIFR` 数据地址 **0x3C**（I/O 0x1C；§12.2.3 **p.55**，bit0=INTF0，写 1 清、执行向量时清）；
//   * 引脚 **PD2=INT0**（p.3 Figure 1-1 / §13.3.3 p.70 Table 13-9）。
// **真板未验证 ✗**（模拟器只按手册的寄存器/向量语义建模）。

/// 造一段"EICRA 设为 `isc`、EIFR 写 1 清、EIMSK 使能 INT0、SEI、死循环"的程序；
/// `INT0` 向量（字 2）指向 `INC r18; RETI`（ISR 在 word 20）。
fn int0_program(isc: u8) -> Vec<u16> {
    let mut words: Vec<u16> = Vec::new();
    words.extend(jmp_words(8)); // word0..1：RESET → main(word 8)
    words.extend(jmp_words(20)); // word2..3：INT0 向量 → ISR(word 20)
    while words.len() < 8 {
        words.push(0x0000);
    }
    write_reg(&mut words, 0x69, isc); // EICRA ← ISC01:0
    write_reg(&mut words, 0x3C, 0x01); // EIFR ← 1（写 1 清 INTF0）
    write_reg(&mut words, 0x3D, 0x01); // EIMSK ← INT0 使能
    words.push(SEI);
    words.extend(spin_loop());
    while words.len() < 20 {
        words.push(0x0000);
    }
    words.push(inc(18)); // ISR：r18++
    words.push(RETI);
    words
}

/// **INT0 任意逻辑变化（ISC01:0=01）+ 向量 2 真派发**：注入 PD2 上升沿 ⇒ INTF0 置位、
/// `SEI` 后跳到字 2 的向量、执行 `INC r18; RETI`；响应时硬件清 INTF0；再来下降沿 ⇒ 再进一次。
#[test]
fn int0_any_change_dispatches_vector_2_and_clears_flag() {
    let words = int0_program(0x01);
    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    m.run_for_cycles(50)
        .expect("执行初始化（EICRA/EIFR/EIMSK/SEI）");
    assert_eq!(m.interrupts_taken(), 0, "还没有边沿 ⇒ 不应进中断");
    m.set_pin_input(3, 2, true); // PD2 上升沿
    assert_ne!(
        m.data(0x3C).expect("EIFR") & 0x01,
        0,
        "任意变化模式：上升沿应置 INTF0"
    );
    m.run_for_cycles(200).expect("等待中断派发");
    assert!(
        m.interrupts_taken() >= 1,
        "INT0 应当派发（实际 {}）",
        m.interrupts_taken()
    );
    assert!(
        m.trace().contains(&2),
        "执行轨迹里应当出现 INT0 向量字地址 2"
    );
    assert!(m.reg(18) >= 1, "ISR 里的 INC r18 应当执行");
    assert_eq!(
        m.data(0x3C).expect("EIFR") & 0x01,
        0,
        "响应向量时硬件清 INTF0（§12.2.3 p.55）"
    );
    let taken = m.interrupts_taken();
    m.set_pin_input(3, 2, false); // PD2 下降沿：任意变化模式也触发
    m.run_for_cycles(200).expect("等第二次派发");
    assert!(
        m.interrupts_taken() > taken,
        "任意变化模式：下降沿也应再进一次中断（实际 {}）",
        m.interrupts_taken()
    );
}

/// **INT0 边沿选择**：`EICRA=0x03`（上升沿）只认上升沿、`EICRA=0x02`（下降沿）只认下降沿；
/// 不匹配的边沿不置 INTF0、不派发（Table 12-2 p.54）。
#[test]
fn int0_sense_control_selects_edge_direction() {
    // 上升沿：上升触发；下降不触发
    let mut m = machine_with_sp(&int0_program(0x03));
    m.run_for_cycles(50).expect("初始化");
    m.set_pin_input(3, 2, true);
    m.run_for_cycles(200).expect("等派发");
    assert!(m.interrupts_taken() >= 1, "上升沿模式：上升沿应派发");
    let after_rise = m.interrupts_taken();
    m.set_pin_input(3, 2, false); // 下降沿：不触发
    m.run_for_cycles(200).expect("等（不应派发）");
    assert_eq!(
        m.interrupts_taken(),
        after_rise,
        "上升沿模式：下降沿不应再派发（INTF0 不置位）"
    );
    // 下降沿：先拉高（不触发），再拉低（触发）
    let mut m = machine_with_sp(&int0_program(0x02));
    m.run_for_cycles(50).expect("初始化");
    m.set_pin_input(3, 2, true);
    m.run_for_cycles(100).expect("上升沿（不触发）");
    assert_eq!(m.interrupts_taken(), 0, "下降沿模式：上升沿不应派发");
    m.set_pin_input(3, 2, false);
    m.run_for_cycles(200).expect("下降沿应派发");
    assert!(m.interrupts_taken() >= 1, "下降沿模式：下降沿应派发");
}

/// **INT0 低电平模式（ISC01:0=00）**：`EIFR.INTF0` 恒为 0（§12.2.3 p.55），中断请求按
/// **引脚低电平**产生（Table 12-2 p.54）——注入电平默认低 ⇒ 使能 + `SEI` 后应当立即进中断。
#[test]
fn int0_level_mode_requests_while_pin_low() {
    let words = int0_program(0x00);
    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    m.run_for_cycles(300).expect("初始化后低电平应持续请求");
    assert!(
        m.interrupts_taken() >= 1,
        "低电平模式：PD2 低电平应派发 INT0"
    );
    assert!(m.trace().contains(&2), "轨迹里应有 INT0 向量字地址 2");
    assert_eq!(
        m.data(0x3C).expect("EIFR") & 0x01,
        0,
        "低电平模式下 INTF0 恒为 0（§12.2.3 p.55）"
    );
    // 拉高后不再请求：清掉计数再跑一段，不应新增
    m.set_pin_input(3, 2, true);
    m.run_for_cycles(100).expect("高电平");
    let high_taken = m.interrupts_taken();
    m.run_for_cycles(200).expect("高电平期间");
    assert_eq!(
        m.interrupts_taken(),
        high_taken,
        "PD2 高电平后不应再请求 INT0"
    );
}

/// **`EIFR` 写 1 清**（§12.2.3 p.55）：EIMSK 关着时边沿置 INTF0，程序向 EIFR 写 1 之后清 0。
#[test]
fn eifr_write_one_clears_intf0() {
    let mut words: Vec<u16> = Vec::new();
    words.extend(jmp_words(8));
    words.extend(jmp_words(20));
    while words.len() < 8 {
        words.push(0x0000);
    }
    write_reg(&mut words, 0x69, 0x01); // EICRA 任意变化
    words.push(ldi(17, 60)); // 延迟（等注入边沿）
    let l = words.len() as i16;
    words.push(subi(17, 1));
    words.push(brne((l - (words.len() as i16 + 1)) as i8));
    write_reg(&mut words, 0x3C, 0x01); // EIFR ← 1（写 1 清 INTF0）
    words.extend(spin_loop());
    while words.len() < 20 {
        words.push(0x0000);
    }
    // EIMSK 保持 0（不使能中断）⇒ 只观察标志
    let mut m = machine_with_sp(&words);
    m.run_for_cycles(40).expect("执行到延迟中");
    m.set_pin_input(3, 2, true); // 边沿 ⇒ INTF0
    assert_ne!(m.data(0x3C).expect("EIFR") & 0x01, 0, "边沿应置 INTF0");
    m.run_for_cycles(300).expect("执行到写 EIFR");
    assert_eq!(
        m.data(0x3C).expect("EIFR") & 0x01,
        0,
        "写 1 清 INTF0（§12.2.3 p.55）"
    );
}

// ─────────── 外部中断 INT1（task-146：`on b1.edge` → INT1/PD3 真 ISR）───────────
//
// 手册事实（ATmega328P 7810D）：
//   * INT1 向量：Table 11-1 **p.49** No.3（程序地址 0x0004；0 起算 2）⇒ 32KB 的 4 字节 JMP
//     向量字地址 **4**；
//   * `EICRA` **§12.2.1 p.54**：`ISC11:10 = bit3:2`（00 低电平 / 01 任意 / 10 下降 / 11 上升，
//     Table 12-1 p.54）；`EIMSK` **§12.2.2 p.55** bit1=INT1；`EIFR` **§12.2.3 p.55**
//     bit1=INTF1（写 1 清、执行向量清）；**PD3=INT1**（p.3 Figure 1-1 / §13.3.3 p.70）。
// **真板未验证 ✗**（模拟器只按手册寄存器/向量语义建模）。

/// 造一段"只开 INT1（PD3）、EICRA 的 `ISC11:10 = isc`、SEI、死循环"的程序：
/// 向量表 word4 → `INC r18; RETI`（ISR 在 word 20）。
fn int1_program(isc: u8) -> Vec<u16> {
    let mut words: Vec<u16> = Vec::new();
    words.extend(jmp_words(8)); // word0..1：RESET → main(word 8)
    words.extend(jmp_words(8)); // word2..3：INT0（未用）→ 8（不会触发）
    words.extend(jmp_words(20)); // word4..5：INT1 向量 → ISR(word 20)
    while words.len() < 8 {
        words.push(0x0000);
    }
    write_reg(&mut words, 0x69, isc << 2); // EICRA：ISC11:10（bit3:2）
    write_reg(&mut words, 0x3C, 0x02); // EIFR ← 0b10（写 1 清 INTF1）
    write_reg(&mut words, 0x3D, 0x02); // EIMSK ← 0b10（使能 INT1）
    words.push(SEI);
    words.extend(spin_loop());
    while words.len() < 20 {
        words.push(0x0000);
    }
    words.push(inc(18)); // ISR：r18++
    words.push(RETI);
    words
}

/// **INT1 任意逻辑变化（ISC11:10=01）+ 向量字 4 真派发**：注入 PD3 上升沿 ⇒ INTF1 置位、
/// `SEI` 后跳到字 4 的向量、执行 `INC r18; RETI`；响应时硬件清 INTF1；再来下降沿 ⇒ 再进一次。
#[test]
fn int1_any_change_dispatches_vector_4_and_clears_intf1() {
    let mut m = machine_with_sp(&int1_program(0x01));
    m.set_trace(true);
    m.run_for_cycles(50)
        .expect("执行初始化（EICRA/EIFR/EIMSK/SEI）");
    assert_eq!(m.interrupts_taken(), 0, "还没有边沿 ⇒ 不应进中断");
    m.set_pin_input(3, 3, true); // PD3 上升沿
    assert_ne!(
        m.data(0x3C).expect("EIFR") & 0x02,
        0,
        "任意变化模式：上升沿应置 INTF1"
    );
    m.run_for_cycles(200).expect("等待中断派发");
    assert!(
        m.interrupts_taken() >= 1,
        "INT1 应当派发（实际 {}）",
        m.interrupts_taken()
    );
    assert!(
        m.trace().contains(&4),
        "执行轨迹里应当出现 INT1 向量字地址 4"
    );
    assert!(m.reg(18) >= 1, "ISR 里的 INC r18 应当执行");
    assert_eq!(
        m.data(0x3C).expect("EIFR") & 0x02,
        0,
        "响应向量时硬件清 INTF1（§12.2.3 p.55）"
    );
    let taken = m.interrupts_taken();
    m.set_pin_input(3, 3, false); // 下降沿：任意变化模式也触发
    m.run_for_cycles(200).expect("等第二次派发");
    assert!(
        m.interrupts_taken() > taken,
        "任意变化模式：下降沿也应再进一次中断"
    );
}

/// **INT1 边沿选择**：`ISC11:10 = 11`（上升）只认上升沿、`= 10`（下降）只认下降沿
/// （Table 12-1 p.54）。
#[test]
fn int1_sense_control_selects_edge_direction() {
    // 上升沿：上升触发；下降不触发
    let mut m = machine_with_sp(&int1_program(0x03));
    m.run_for_cycles(50).expect("初始化");
    m.set_pin_input(3, 3, true);
    m.run_for_cycles(200).expect("等派发");
    assert!(m.interrupts_taken() >= 1, "上升沿模式：上升沿应派发");
    let after_rise = m.interrupts_taken();
    m.set_pin_input(3, 3, false);
    m.run_for_cycles(200).expect("下降沿（不触发）");
    assert_eq!(
        m.interrupts_taken(),
        after_rise,
        "上升沿模式：下降沿不应再派发"
    );
    // 下降沿：先拉高（不触发），再拉低（触发）
    let mut m = machine_with_sp(&int1_program(0x02));
    m.run_for_cycles(50).expect("初始化");
    m.set_pin_input(3, 3, true);
    m.run_for_cycles(100).expect("上升沿（不触发）");
    assert_eq!(m.interrupts_taken(), 0, "下降沿模式：上升沿不应派发");
    m.set_pin_input(3, 3, false);
    m.run_for_cycles(200).expect("下降沿应派发");
    assert!(m.interrupts_taken() >= 1, "下降沿模式：下降沿应派发");
}

/// **INT0/INT1 同时 pending 的优先级**：INT0 向量字 2 < INT1 向量字 4 ⇒ INT0 先响应
/// （数据手册 §6.7 p.15 "lower address … higher priority"）。两个 ISR 分别 `INC r18`/`INC r19`。
#[test]
fn int0_and_int1_pending_int0_dispatches_first() {
    let mut words: Vec<u16> = Vec::new();
    words.extend(jmp_words(8)); // word0..1：RESET → main(8)
    words.extend(jmp_words(40)); // word2..3：INT0 → ISR0(40)
    words.extend(jmp_words(42)); // word4..5：INT1 → ISR1(42)
    while words.len() < 8 {
        words.push(0x0000);
    }
    write_reg(&mut words, 0x69, 0b0101); // EICRA：INT0=01 任意、INT1=01 任意
    write_reg(&mut words, 0x3C, 0x03); // EIFR：两位写 1 清
    write_reg(&mut words, 0x3D, 0x03); // EIMSK：两位使能
    // 延迟循环：给注入两条边沿的时间（SEI 之前就把两个 flag 置上）
    words.push(ldi(17, 120));
    let l = words.len() as i16;
    words.push(subi(17, 1));
    words.push(brne((l - (words.len() as i16 + 1)) as i8));
    words.push(SEI);
    words.extend(spin_loop());
    while words.len() < 40 {
        words.push(0x0000);
    }
    words.push(inc(18)); // INT0 ISR
    words.push(RETI);
    words.push(inc(19)); // INT1 ISR
    words.push(RETI);

    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    m.run_for_cycles(20).expect("执行到延迟循环");
    m.set_pin_input(3, 2, true); // INT0 边沿
    m.set_pin_input(3, 3, true); // INT1 边沿
    assert_ne!(m.data(0x3C).expect("EIFR") & 0x03, 0, "两位 flag 都应置位");
    m.run_for_cycles(400).expect("等两个中断派发");
    let trace = m.trace();
    let first_int0 = trace.iter().position(|v| *v == 2);
    let first_int1 = trace.iter().position(|v| *v == 4);
    assert!(
        first_int0.is_some() && first_int1.is_some(),
        "两个向量都应出现：{trace:?}"
    );
    assert!(
        first_int0 < first_int1,
        "INT0（字 2）应先于 INT1（字 4）响应（§6.7 p.15）：{trace:?}"
    );
    assert_eq!(m.reg(18), 1, "INT0 ISR 应执行一次");
    assert_eq!(m.reg(19), 1, "INT1 ISR 应执行一次");
    assert_eq!(
        m.data(0x3C).expect("EIFR") & 0x03,
        0,
        "响应后两位 flag 都应被硬件清"
    );
}

// ─────────── PCINT0/1/2 引脚变化中断组（task-150）───────────
//
// 手册事实（ATmega328P 7810D）：
//   * PCINT0/1/2 向量：Table 11-1 **p.49** No.4/5/6（0x0006/0x0008/0x000A；0 起算 3/4/5）
//     ⇒ 32KB 的 4 字节 JMP 向量字地址 **6/8/10**；
//   * `PCICR` **§12.2.4 p.56** 数据地址 0x68（bit0/1/2 = PCIE0/1/2 使能组）；
//   * `PCIFR` **§12.2.5 p.56** 数据地址 0x3B（I/O 0x1B；bit0/1/2 = PCIF0/1/2，**写 1 清**、
//     执行向量时清）；
//   * `PCMSK0/1/2` **§12.2.6-12.2.8 p.57** 数据地址 0x6B/0x6C/0x6D（每组引脚掩码：
//     组 0 = PB0..PB7、组 1 = PC0..PC6、组 2 = PD0..PD7）；
//   * 语义 **§12 p.53**：任意逻辑变化触发、**没有极性选择**、即使配成输出也会触发。
// **真板未验证 ✗**（模拟器只按手册寄存器/向量语义建模）。

/// 造一段"PCINT0 组、PB0 变化、SEI、死循环"的程序：向量字 6 → `INC r18; RETI`（ISR 在 word 20）。
fn pcint0_program(pcmsk0: u8, pcicr: u8) -> Vec<u16> {
    let mut words: Vec<u16> = Vec::new();
    words.extend(jmp_words(8)); // word0..1：RESET → main(8)
    words.extend(jmp_words(8)); // word2..3：INT0（未用）
    words.extend(jmp_words(8)); // word4..5：INT1（未用）
    words.extend(jmp_words(20)); // word6..7：PCINT0 → ISR(20)
    while words.len() < 8 {
        words.push(0x0000);
    }
    write_reg(&mut words, 0x6B, pcmsk0); // PCMSK0：选 PB0..PB7
    write_reg(&mut words, 0x3B, 0x07); // PCIFR：三组写 1 清
    write_reg(&mut words, 0x68, pcicr); // PCICR：使能组
    words.push(SEI);
    words.extend(spin_loop());
    while words.len() < 20 {
        words.push(0x0000);
    }
    words.push(inc(18));
    words.push(RETI);
    words
}

/// **PCINT0 任意变化派发（向量字 6）+ 响应清 PCIF0**：PB0 上升/下降沿各触发一次。
#[test]
fn pcint0_any_change_dispatches_vector_6_and_clears_pcif0() {
    let mut m = machine_with_sp(&pcint0_program(0x01, 0x01));
    m.set_trace(true);
    m.run_for_cycles(50)
        .expect("执行初始化（PCMSK0/PCIFR/PCICR/SEI）");
    assert_eq!(m.interrupts_taken(), 0);
    m.set_pin_input(1, 0, true); // PB0 上升沿
    assert_ne!(m.data(0x3B).expect("PCIFR") & 0x01, 0, "PB0 变化应置 PCIF0");
    m.run_for_cycles(200).expect("等派发");
    assert!(m.interrupts_taken() >= 1, "PCINT0 应派发");
    assert!(m.trace().contains(&6), "轨迹里应出现 PCINT0 向量字地址 6");
    assert!(m.reg(18) >= 1);
    assert_eq!(
        m.data(0x3B).expect("PCIFR") & 0x01,
        0,
        "响应向量时硬件清 PCIF0"
    );
    let taken = m.interrupts_taken();
    m.set_pin_input(1, 0, false); // 下降沿：任意变化也应触发
    m.run_for_cycles(200).expect("等第二次派发");
    assert!(m.interrupts_taken() > taken, "任意变化：下降沿也应再触发");
}

/// **组使能与引脚掩码门控**：`PCMSK0=0`（没选 PB0）⇒ 变化不置 PCIF0、不派发；
/// `PCICR=0`（组没使能）⇒ 置了 PCIF0 也不派发（标志可观察）；两者都开才派发。
#[test]
fn pcint_group_mask_and_enable_gate_the_interrupt() {
    // ① PCMSK0 没选 PB0：变化不置标志
    let mut m = machine_with_sp(&pcint0_program(0x00, 0x01));
    m.run_for_cycles(50).expect("初始化");
    m.set_pin_input(1, 0, true);
    assert_eq!(
        m.data(0x3B).expect("PCIFR") & 0x01,
        0,
        "PB0 未被 PCMSK0 选中 ⇒ 不置 PCIF0"
    );
    m.run_for_cycles(100).expect("不应派发");
    assert_eq!(m.interrupts_taken(), 0);
    // ② PCICR 没使能组：置标志但不派发
    let mut m = machine_with_sp(&pcint0_program(0x01, 0x00));
    m.run_for_cycles(50).expect("初始化");
    m.set_pin_input(1, 0, true);
    assert_ne!(
        m.data(0x3B).expect("PCIFR") & 0x01,
        0,
        "PCMSK0 选中 ⇒ 置 PCIF0"
    );
    m.run_for_cycles(100).expect("PCICR 关 ⇒ 不派发");
    assert_eq!(m.interrupts_taken(), 0, "PCICR.PCIE0=0 时不应派发");
    // ③ 两者都开：派发
    let mut m = machine_with_sp(&pcint0_program(0x01, 0x01));
    m.run_for_cycles(50).expect("初始化");
    m.set_pin_input(1, 0, true);
    m.run_for_cycles(200).expect("派发");
    assert!(m.interrupts_taken() >= 1);
}

/// **优先级**：INT0(字 2) < INT1(字 4) < PCINT0(字 6) < PCINT1(字 8)（§6.7 p.15）。
/// 三个 pending（INT0 + PCINT0 + PCINT1）按地址顺序响应；ISR 分别 `INC r18/r19/r20`。
#[test]
fn int_and_pcint_priority_follows_vector_address() {
    let mut words: Vec<u16> = Vec::new();
    words.extend(jmp_words(10)); // word0..1：RESET → main(10)
    words.extend(jmp_words(40)); // word2..3：INT0 → ISR_INT0(40)
    words.extend(jmp_words(10)); // word4..5：INT1 未用
    words.extend(jmp_words(42)); // word6..7：PCINT0 → ISR_PC0(42)
    words.extend(jmp_words(44)); // word8..9：PCINT1 → ISR_PC1(44)
    // 向量表占 word0..9 ⇒ main 从 word10 开始
    while words.len() < 10 {
        words.push(0x0000);
    }
    write_reg(&mut words, 0x69, 0b0001); // EICRA：INT0 任意变化
    write_reg(&mut words, 0x3C, 0x03); // EIFR 清
    write_reg(&mut words, 0x3D, 0x01); // EIMSK：INT0
    write_reg(&mut words, 0x6B, 0x01); // PCMSK0：PB0
    write_reg(&mut words, 0x6C, 0x01); // PCMSK1：PC0
    write_reg(&mut words, 0x3B, 0x07); // PCIFR 清
    write_reg(&mut words, 0x68, 0x03); // PCICR：组 0/1
    // 延迟循环：SEI 之前把三个 flag 都置上
    words.push(ldi(17, 160));
    let l = words.len() as i16;
    words.push(subi(17, 1));
    words.push(brne((l - (words.len() as i16 + 1)) as i8));
    words.push(SEI);
    words.extend(spin_loop());
    while words.len() < 40 {
        words.push(0x0000);
    }
    words.push(inc(18)); // INT0 ISR
    words.push(RETI);
    words.push(inc(19)); // PCINT0 ISR
    words.push(RETI);
    words.push(inc(20)); // PCINT1 ISR
    words.push(RETI);

    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    m.run_for_cycles(30).expect("执行到延迟循环");
    m.set_pin_input(3, 2, true); // INT0/PD2 边沿
    m.set_pin_input(1, 0, true); // PB0（PCINT0）边沿
    m.set_pin_input(2, 0, true); // PC0（PCINT1）边沿
    m.run_for_cycles(3000).expect("等三个中断派发");
    let trace = m.trace();
    let at = |v: u16| trace.iter().position(|x| *x == v);
    let (i0, p0, p1) = (at(2), at(6), at(8));
    assert!(
        i0.is_some() && p0.is_some() && p1.is_some(),
        "三个向量都应出现：{trace:?}"
    );
    assert!(i0 < p0 && p0 < p1, "优先级应按字地址 2 < 6 < 8：{trace:?}");
    assert_eq!(m.reg(18), 1, "INT0 ISR 应执行一次");
    assert_eq!(m.reg(19), 1, "PCINT0 ISR 应执行一次");
    assert_eq!(m.reg(20), 1, "PCINT1 ISR 应执行一次");
}

// ─────────── Timer1（16 位）Normal 溢出检测（task-159 修的模拟器 bug）───────────
//
// `TIMER1_OVF` 向量：Table 11-1 **p.49** No.14（0x001A；0 起算 13 ⇒ 字地址 **26**）；
// `TIMSK1.TOIE1`=bit0（§15.11.8 p.112）、`TIFR1.TOV1`=bit0（§15.11.9 p.113）；
// `TCCR1B` clk/1024 = CS12:0=0b101（Table 15-6 p.110）。**真板未验证 ✗**。

/// **16 位计数器 `0xFFFF + 1` 的溢出必须被检测到**（回归 task-159 修掉的模拟器 bug：
/// 旧实现用"回绕后 > max"判断，`0xFFFF + 1` 在 u16 里回绕成 0 永远不触发 TOV1）。
#[test]
fn timer1_normal_overflow_sets_tov1_and_dispatches_vector_26() {
    let mut words: Vec<u16> = Vec::new();
    words.extend(jmp_words(30)); // word0..1：RESET → main(30)
    for v in 1..=13u16 {
        // word2..27：INT0..TIMER1_CAPT 未用 → main；word26..27（v=13）→ ISR(60)
        let target = if v == 13 { 60 } else { 30 };
        words.extend(jmp_words(target));
    }
    while words.len() < 30 {
        words.push(0x0000);
    }
    write_reg(&mut words, 0x80, 0x00); // TCCR1A：Normal
    write_reg(&mut words, 0x81, 0x05); // TCCR1B：clk/1024
    write_reg16(&mut words, 0x85, 0x84, 0x0000); // TCNT1H:TCNT1L ← 0
    write_reg(&mut words, 0x6F, 0x01); // TIMSK1：TOIE1=1
    words.push(SEI);
    words.extend(spin_loop());
    while words.len() < 60 {
        words.push(0x0000);
    }
    words.push(inc(18)); // ISR：r18++
    words.push(RETI);

    let mut m = machine_with_sp(&words);
    m.set_trace(true);
    m.run_for_cycles(100)
        .expect("执行初始化（TCCR1/TCNT1/TIMSK1/SEI）");
    // 注入"已经数到 0xFFFD"：再过 2 个定时器时钟（2×1024 CPU 周期）溢出
    m.set_timer_counter(1, 0xFFFD).expect("注入 TCNT1");
    m.run_for_cycles(4000).expect("等 Timer1 溢出");
    assert_ne!(
        m.interrupts_taken(),
        0,
        "Timer1 溢出应派发 TIMER1_OVF 中断（16 位溢出检测）"
    );
    assert!(m.trace().contains(&26), "轨迹里应出现 TIMER1_OVF 向量字 26");
    assert!(m.reg(18) >= 1, "TIMER1_OVF ISR 应执行");
    assert_eq!(
        m.data(0x36).expect("TIFR1") & 0x01,
        0,
        "响应向量时硬件清 TOV1"
    );
}
