//! AVR **运行时 f32 加/减软浮点（L1a）**：MIR 合成内部助手（task-201 规格 / task-205 落地）。
//!
//! 规格（task-201 已确认）：
//! * IEEE-754 binary32；**正正常数 + ±0 + Inf/NaN 策略 + RNE（G/R/S）**；
//! * 上溢 ⇒ ±Inf；
//! * **L1b（task-216，已做）gradual underflow**：非 0 非规格化**输入**在解包时归一化
//!   （内部指数 `u32 + E_OFF(512)`，允许负指数）；**非规格化结果**：`e<=0` ⇒ `k=1−e` 次
//!   `shr_sticky`（丢位并进 sticky）→ 再 RNE（尾数最低位偶）→ 进位到 2^23 ⇒ 最小正常数
//!   `e8=1,frac=0`；`D==0 ⇒ ±0`（保符号）。L1a 的 `RJMP .` trap 已**移除**。
//!   注：f32 加减的**精确结果总是 2^-149 的整数倍** ⇒ 最终 denormal 舍入的 fraction 位
//!   恒为 0，**sticky 对 add/sub 的 denormal 结果不可观测**（sticky 敏感反空转仍由 L1a
//!   的 `1.0+6.05e-8` 用例覆盖；L1b 用"下溢右移次数/输入归一化"两项反空转）。
//! * **乘/除、f32→i32** 仍 E8002。
//!
//! 路线 A2：把算法写成**普通 MIR 函数**，交给现有 AVR codegen（u32 加/减/比较/位运算 +
//! 唯一的移位 `>> 1`），不新增 ABI/指令编码。`alloc_temp` 在函数内单调累积 ⇒ 助手函数由
//! `Cg` 的"helper 模式"在**每条语句前**复位表达式临时游标（见 `Cg::stmt` 包装层）；
//! 助手局部变量在语句序列前部用 `let` 声明，temp 游标从它们之后开始。
//!
//! 助手集合（保留名 `__zl_*`，源码同名 ⇒ 调用方 E8002）：
//! ```text
//! __zl_u32_shr(x: u32, n: u8) -> u32   // while n>0 { x >>= 1; n-=1 }
//! __zl_u32_shl(x: u32, n: u8) -> u32   // while n>0 { x = x +% x; n-=1 }
//! __zl_f32_add(a: u32, b: u32) -> u32  // 两个 f32 位模式
//! __zl_f32_sub(a: u32, b: u32) -> u32  // add(a, b ^ 0x8000_0000)
//! ```
//!
//! ABI：完全复用既有 `FnSig`（2×u32 = 4 对寄存器：a→r24,r25,r22,r23；
//! b→r20,r21,r18,r19；返回 u32→r24,r25,r22,r23；不走栈、无隐藏返回）。

use zl_mir::ir::{BinOp, Const, Expr, Fn, Program, Stmt, Target, Ty};

const QNAN: u32 = 0x7FC0_0000;
/// 指数内部偏移（u32 无 i32）：非规格化输入归一化时 e 可为 −22；`E = raw_e + E_OFF`。
const E_OFF: u32 = 512;
const SIGN: u32 = 0x8000_0000;
const FRAC_MASK: u32 = 0x007F_FFFF;
const EXP_MASK: u32 = 0x7F80_0000;

fn u32c(v: u32) -> Expr {
    Expr::Const(Const::Int(v as i128), Ty::U32)
}
fn u8c(v: u8) -> Expr {
    Expr::Const(Const::Int(v as i128), Ty::U8)
}
fn lv(n: &str) -> Expr {
    Expr::Local(n.to_string(), Ty::U32)
}
fn bin(op: BinOp, l: Expr, r: Expr) -> Expr {
    Expr::Bin(op, Box::new(l), Box::new(r), Ty::U32)
}
fn cmpu(op: BinOp, l: Expr, r: Expr) -> Expr {
    Expr::Bin(op, Box::new(l), Box::new(r), Ty::Bool)
}
fn andb(l: Expr, r: Expr) -> Expr {
    Expr::Bin(BinOp::And, Box::new(l), Box::new(r), Ty::Bool)
}
fn orb(l: Expr, r: Expr) -> Expr {
    Expr::Bin(BinOp::Or, Box::new(l), Box::new(r), Ty::Bool)
}
fn call(name: &str, args: Vec<Expr>) -> Expr {
    Expr::Call(name.to_string(), args, Ty::U32)
}
fn shr1(x: Expr) -> Expr {
    Expr::Bin(BinOp::Shr, Box::new(x), Box::new(u8c(1)), Ty::U32)
}
fn shl1(x: Expr) -> Expr {
    bin(BinOp::AddWrap, x.clone(), x)
}
/// 常数左移 n（n ≤ 3）：展开成连续自加（u32 回绕 = 模 2^32，正好是左移 1 位）。
fn shl_small(x: Expr, n: u32) -> Expr {
    let mut y = x;
    for _ in 0..n {
        y = shl1(y);
    }
    y
}
/// 常数右移 n（任意 n）：AVR 后端的 u32 `>>` 只做 `>>1` ⇒ 展开成 n 次 `>>1`。
fn shr_n(x: Expr, n: u32) -> Expr {
    let mut y = x;
    for _ in 0..n {
        y = shr1(y);
    }
    y
}

/// 常数右移 n（n ≤ 3）：展开 `>> 1`。
fn shr_small(x: Expr, n: u32) -> Expr {
    let mut y = x;
    for _ in 0..n {
        y = shr1(y);
    }
    y
}
/// 左移 3 位 = 连续自加 3 次（mant<<3；结果 < 2^27，不会真溢出）。
fn shl3(x: Expr) -> Expr {
    shl_small(x, 3)
}

fn asg(n: &str, v: Expr) -> Stmt {
    Stmt::Assign {
        target: Target::Local(n.to_string()),
        value: v,
    }
}
fn if_(cond: Expr, then: Vec<Stmt>, els: Vec<Stmt>) -> Stmt {
    Stmt::If { cond, then, els }
}
fn wh(cond: Expr, body: Vec<Stmt>) -> Stmt {
    Stmt::While { cond, body }
}
fn ret(e: Expr) -> Stmt {
    Stmt::Return(Some(e))
}
const LOCALS: &[&str] = &[
    "sa", "sb", "ea", "eb", "ma", "mb", "E", "bm", "sm", "bs", "ss", "d", "G", "R", "S", "sig",
    "part", "cnt", "tmp", "sign", "lsb", "res",
    // 乘法（task-219d）：48 位积的 (hi,lo)、被乘数 (hi,lo)、乘数、循环计数、前导位位置。
    "p_hi", "p_lo", "x_hi", "x_lo", "y", "lead", "i", "rem", "q",
    // u32→f32 转换（task-247）：msb 下标、右移位数、round/sticky、被移出的位、指数。
    "p", "r", "round", "sticky", "bit",
    // u64→f32 转换（task-249）：归一位数、移位进位、64 位左移计数。
    "s", "carry",
];

fn locals_block() -> Vec<Stmt> {
    LOCALS
        .iter()
        .map(|n| Stmt::Let {
            name: (*n).to_string(),
            ty: Ty::U32,
            value: u32c(0),
        })
        .collect()
}

/// `__zl_f32_add(a,b)` 的 `Stmt` 序列。
fn add_body() -> Vec<Stmt> {
    let mut v: Vec<Stmt> = locals_block();
    // 解包
    v.push(asg("sa", bin(BinOp::And, lv("a"), u32c(SIGN))));
    v.push(asg("sb", bin(BinOp::And, lv("b"), u32c(SIGN))));
    // 内联："x >> 23" 用循环（避免子函数调用踩槽）
    v.push(asg("ea", lv("a")));
    v.push(asg("cnt", u32c(23)));
    v.push(wh(
        cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
        vec![
            asg("ea", shr1(lv("ea"))),
            asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
        ],
    ));
    v.push(asg("ea", bin(BinOp::And, lv("ea"), u32c(0xFF))));
    v.push(asg("eb", lv("b")));
    v.push(asg("cnt", u32c(23)));
    v.push(wh(
        cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
        vec![
            asg("eb", shr1(lv("eb"))),
            asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
        ],
    ));
    v.push(asg("eb", bin(BinOp::And, lv("eb"), u32c(0xFF))));
    v.push(asg("ma", bin(BinOp::And, lv("a"), u32c(FRAC_MASK))));
    v.push(asg("mb", bin(BinOp::And, lv("b"), u32c(FRAC_MASK))));
    // NaN：exp=0xFF 且 frac!=0
    v.push(if_(
        andb(
            cmpu(BinOp::Eq, lv("ea"), u32c(0xFF)),
            cmpu(BinOp::Ne, lv("ma"), u32c(0)),
        ),
        vec![ret(u32c(QNAN))],
        vec![],
    ));
    v.push(if_(
        andb(
            cmpu(BinOp::Eq, lv("eb"), u32c(0xFF)),
            cmpu(BinOp::Ne, lv("mb"), u32c(0)),
        ),
        vec![ret(u32c(QNAN))],
        vec![],
    ));
    // Inf a：b 也 Inf 且符号不同 ⇒ NaN，否则返回 a
    v.push(if_(
        cmpu(BinOp::Eq, lv("ea"), u32c(0xFF)),
        vec![
            if_(
                andb(
                    cmpu(BinOp::Eq, lv("eb"), u32c(0xFF)),
                    cmpu(BinOp::Ne, lv("sa"), lv("sb")),
                ),
                vec![ret(u32c(QNAN))],
                vec![],
            ),
            ret(lv("a")),
        ],
        vec![],
    ));
    v.push(if_(
        cmpu(BinOp::Eq, lv("eb"), u32c(0xFF)),
        vec![ret(lv("b"))],
        vec![],
    ));
    // ±0：两边都是 0（含 -0）⇒ 符号 = sa & sb；一边 0 ⇒ 返回另一边（denormal 直通）
    v.push(if_(
        andb(
            cmpu(
                BinOp::Eq,
                bin(BinOp::And, lv("a"), u32c(0x7FFF_FFFF)),
                u32c(0),
            ),
            cmpu(
                BinOp::Eq,
                bin(BinOp::And, lv("b"), u32c(0x7FFF_FFFF)),
                u32c(0),
            ),
        ),
        vec![ret(bin(BinOp::And, lv("sa"), lv("sb")))],
        vec![],
    ));
    v.push(if_(
        cmpu(
            BinOp::Eq,
            bin(BinOp::And, lv("a"), u32c(0x7FFF_FFFF)),
            u32c(0),
        ),
        vec![ret(lv("b"))],
        vec![],
    ));
    v.push(if_(
        cmpu(
            BinOp::Eq,
            bin(BinOp::And, lv("b"), u32c(0x7FFF_FFFF)),
            u32c(0),
        ),
        vec![ret(lv("a"))],
        vec![],
    ));
    // **L1b：非 0 非规格化输入归一化**（e8=0 ⇒ 尾数左移到 bit23，指数从 1 递减，
    // 内部 `E = raw_e + E_OFF` 允许负指数）；正常数直接加隐式 1 并偏移。
    for (en, mn, mn_out) in [("ea", "ma", "ma"), ("eb", "mb", "mb")] {
        v.push(if_(
            cmpu(BinOp::Eq, lv(en), u32c(0)),
            vec![
                asg(en, u32c(E_OFF + 1)),
                wh(
                    cmpu(BinOp::Eq, bin(BinOp::And, lv(mn), u32c(0x80_0000)), u32c(0)),
                    vec![
                        asg(mn_out, shl1(lv(mn))),
                        asg(en, bin(BinOp::Sub, lv(en), u32c(1))),
                    ],
                ),
            ],
            vec![
                asg(en, bin(BinOp::Add, lv(en), u32c(E_OFF))),
                asg(mn_out, bin(BinOp::Or, lv(mn), u32c(0x80_0000))),
            ],
        ));
    }
    // 选大/小（指数大的一边）
    v.push(asg("bs", lv("sa")));
    v.push(asg("ss", lv("sb")));
    v.push(asg("bm", lv("ma")));
    v.push(asg("sm", lv("mb")));
    v.push(asg("E", lv("ea")));
    v.push(asg("d", bin(BinOp::Sub, lv("ea"), lv("eb"))));
    v.push(if_(
        cmpu(BinOp::Lt, lv("ea"), lv("eb")),
        vec![
            asg("bs", lv("sb")),
            asg("ss", lv("sa")),
            asg("bm", lv("mb")),
            asg("sm", lv("ma")),
            asg("E", lv("eb")),
            asg("d", bin(BinOp::Sub, lv("eb"), lv("ea"))),
        ],
        vec![],
    ));
    // 对齐：小尾数右移 d，记录 G/R/S；d > 26 ⇒ 小尾数全丢（S=1）
    v.push(if_(
        cmpu(BinOp::Gt, lv("d"), u32c(26)),
        vec![asg("sm", u32c(0)), asg("S", u32c(1))],
        vec![
            asg("cnt", lv("d")),
            wh(
                cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
                vec![
                    asg("tmp", bin(BinOp::And, lv("sm"), u32c(1))),
                    asg("sm", shr1(lv("sm"))),
                    // **RNE 权重方向**：丢掉的 d 位里，**最后丢的是 guard（0.5）**、
                    // 倒数第二是 round（0.25）、更低的是 sticky。用 `cnt==1/2` 判定。
                    if_(
                        cmpu(BinOp::Eq, lv("cnt"), u32c(1)),
                        vec![asg("G", lv("tmp"))],
                        vec![if_(
                            cmpu(BinOp::Eq, lv("cnt"), u32c(2)),
                            vec![asg("R", lv("tmp"))],
                            vec![asg("S", bin(BinOp::Or, lv("S"), lv("tmp")))],
                        )],
                    ),
                    asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
                ],
            ),
        ],
    ));
    // 27 位定点：big = bm<<3；small = sm<<3 | (G<<2 | R<<1 | S)
    v.push(asg("sig", shl3(lv("bm"))));
    v.push(asg("part", shl3(lv("sm"))));
    v.push(asg(
        "tmp",
        bin(
            BinOp::Or,
            shl_small(lv("G"), 2),
            bin(BinOp::Or, shl_small(lv("R"), 1), lv("S")),
        ),
    ));
    v.push(asg("part", bin(BinOp::Or, lv("part"), lv("tmp"))));
    // 同号加 / 异号减
    v.push(if_(
        cmpu(BinOp::Eq, lv("bs"), lv("ss")),
        vec![
            asg("sig", bin(BinOp::Add, lv("sig"), lv("part"))),
            asg("sign", lv("bs")),
            if_(
                cmpu(
                    BinOp::Ne,
                    bin(BinOp::And, lv("sig"), u32c(0x0800_0000)),
                    u32c(0),
                ),
                vec![
                    // 右移 1 并把丢位并进 S（sticky）
                    asg("tmp", bin(BinOp::And, lv("sig"), u32c(1))),
                    asg("sig", shr1(lv("sig"))),
                    asg("sig", bin(BinOp::Or, lv("sig"), lv("tmp"))),
                    asg("E", bin(BinOp::Add, lv("E"), u32c(1))),
                ],
                vec![],
            ),
        ],
        vec![
            if_(
                cmpu(BinOp::Ge, lv("sig"), lv("part")),
                vec![
                    asg("sig", bin(BinOp::Sub, lv("sig"), lv("part"))),
                    asg("sign", lv("bs")),
                ],
                vec![
                    asg("sig", bin(BinOp::Sub, lv("part"), lv("sig"))),
                    asg("sign", lv("ss")),
                ],
            ),
            if_(
                cmpu(BinOp::Eq, lv("sig"), u32c(0)),
                vec![ret(u32c(0))],
                vec![],
            ),
        ],
    ));
    // 前导零规范化：bit26 是 24 位尾数的最高位；E <= E_OFF（raw e<=0）走下面的 L1b 下溢分支
    v.push(wh(
        cmpu(
            BinOp::Eq,
            bin(BinOp::And, lv("sig"), u32c(0x0400_0000)),
            u32c(0),
        ),
        vec![
            asg("sig", shl1(lv("sig"))),
            asg("E", bin(BinOp::Sub, lv("E"), u32c(1))),
        ],
    ));
    // **L1b：非规格化结果**（e<=0）：k = E_OFF + 1 − E 次右移（丢位并进 sticky），
    // 再对整数位 D = sig>>3 做 RNE；D 进位到 2^23 ⇒ 最小正常数（e8=1, frac=0），
    // D==0 ⇒ ±0（保符号）。这一步替换 L1a 的 `RJMP .` trap。
    v.push(if_(
        cmpu(BinOp::Le, lv("E"), u32c(E_OFF)),
        vec![
            asg("cnt", bin(BinOp::Sub, u32c(E_OFF + 1), lv("E"))),
            wh(
                cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
                vec![
                    asg("tmp", bin(BinOp::And, lv("sig"), u32c(1))),
                    asg("sig", shr1(lv("sig"))),
                    asg("sig", bin(BinOp::Or, lv("sig"), lv("tmp"))),
                    asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
                ],
            ),
            asg("G", bin(BinOp::And, shr_small(lv("sig"), 2), u32c(1))),
            asg("R", bin(BinOp::And, shr_small(lv("sig"), 1), u32c(1))),
            asg("S", bin(BinOp::And, lv("sig"), u32c(1))),
            asg("lsb", bin(BinOp::And, shr_small(lv("sig"), 3), u32c(1))),
            if_(
                andb(
                    cmpu(BinOp::Ne, lv("G"), u32c(0)),
                    orb(
                        orb(
                            cmpu(BinOp::Ne, lv("R"), u32c(0)),
                            cmpu(BinOp::Ne, lv("S"), u32c(0)),
                        ),
                        cmpu(BinOp::Ne, lv("lsb"), u32c(0)),
                    ),
                ),
                vec![asg("sig", bin(BinOp::Add, lv("sig"), u32c(8)))],
                vec![],
            ),
            // D 的 bit23 置位 ⇒ 最小正常数
            if_(
                cmpu(
                    BinOp::Ne,
                    bin(BinOp::And, lv("sig"), u32c(0x0400_0000)),
                    u32c(0),
                ),
                vec![ret(bin(BinOp::Or, lv("sign"), u32c(0x0080_0000)))],
                vec![],
            ),
            // D == 0 ⇒ ±0（保符号）
            if_(
                cmpu(
                    BinOp::Eq,
                    bin(BinOp::And, shr_small(lv("sig"), 3), u32c(0x7F_FFFF)),
                    u32c(0),
                ),
                vec![ret(lv("sign"))],
                vec![],
            ),
            ret(bin(
                BinOp::Or,
                lv("sign"),
                bin(BinOp::And, shr_small(lv("sig"), 3), u32c(FRAC_MASK)),
            )),
        ],
        vec![],
    ));
    // RNE：G,R,S + 尾数最低位（bit3）
    v.push(asg("G", bin(BinOp::And, shr_small(lv("sig"), 2), u32c(1))));
    v.push(asg("R", bin(BinOp::And, shr_small(lv("sig"), 1), u32c(1))));
    v.push(asg("S", bin(BinOp::And, lv("sig"), u32c(1))));
    v.push(asg(
        "lsb",
        bin(BinOp::And, shr_small(lv("sig"), 3), u32c(1)),
    ));
    v.push(if_(
        andb(
            cmpu(BinOp::Ne, lv("G"), u32c(0)),
            orb(
                orb(
                    cmpu(BinOp::Ne, lv("R"), u32c(0)),
                    cmpu(BinOp::Ne, lv("S"), u32c(0)),
                ),
                cmpu(BinOp::Ne, lv("lsb"), u32c(0)),
            ),
        ),
        vec![
            asg("sig", bin(BinOp::Add, lv("sig"), u32c(8))),
            if_(
                cmpu(
                    BinOp::Ne,
                    bin(BinOp::And, lv("sig"), u32c(0x0800_0000)),
                    u32c(0),
                ),
                vec![
                    asg("tmp", bin(BinOp::And, lv("sig"), u32c(1))),
                    asg("sig", shr1(lv("sig"))),
                    asg("sig", bin(BinOp::Or, lv("sig"), lv("tmp"))),
                    asg("E", bin(BinOp::Add, lv("E"), u32c(1))),
                ],
                vec![],
            ),
        ],
        vec![],
    ));
    // 上溢 ⇒ ±Inf（E 是 raw_e + E_OFF）
    v.push(if_(
        cmpu(BinOp::Ge, lv("E"), u32c(E_OFF + 0xFF)),
        vec![ret(bin(BinOp::Or, lv("sign"), u32c(EXP_MASK)))],
        vec![],
    ));
    // 打包：sign | ((E-E_OFF)<<23) | ((sig>>3)&0x7FFFFF)
    v.push(asg("tmp", bin(BinOp::Sub, lv("E"), u32c(E_OFF))));
    v.push(asg("cnt", u32c(23)));
    v.push(wh(
        cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
        vec![
            asg("tmp", shl1(lv("tmp"))),
            asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
        ],
    ));
    v.push(asg(
        "res",
        bin(
            BinOp::Or,
            bin(BinOp::Or, lv("sign"), lv("tmp")),
            bin(BinOp::And, shr_small(lv("sig"), 3), u32c(FRAC_MASK)),
        ),
    ));
    v.push(ret(lv("res")));
    v
}

/// `__zl_f32_add(a,b)`。
fn helper_add() -> Fn {
    Fn {
        name: "__zl_f32_add".to_string(),
        prefix: String::new(),
        params: vec![("a".to_string(), Ty::U32), ("b".to_string(), Ty::U32)],
        ret: Ty::U32,
        body: add_body(),
    }
}

/// `__zl_f32_div(a,b)`：IEEE-754 binary32 除法（RNE + gradual underflow）。
///
/// AVR 无 u64/无变量移位 ⇒ 用 **26 步恢复除法**（被除数尾数逐位试商），再按商的前导位
/// 归一化、RNE、上溢/下溢（与 `mul_body` 尾段同口径）。**性能未优化 ✗**（真机数万周期/次）。
fn div_body() -> Vec<Stmt> {
    let mut v: Vec<Stmt> = locals_block();
    v.push(asg("sa", bin(BinOp::And, lv("a"), u32c(SIGN))));
    v.push(asg("sb", bin(BinOp::And, lv("b"), u32c(SIGN))));
    for (en, src) in [("ea", "a"), ("eb", "b")] {
        v.push(asg(en, lv(src)));
        v.push(asg("cnt", u32c(23)));
        v.push(wh(
            cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
            vec![
                asg(en, shr1(lv(en))),
                asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
            ],
        ));
        v.push(asg(en, bin(BinOp::And, lv(en), u32c(0xFF))));
    }
    v.push(asg("ma", bin(BinOp::And, lv("a"), u32c(FRAC_MASK))));
    v.push(asg("mb", bin(BinOp::And, lv("b"), u32c(FRAC_MASK))));
    v.push(asg("sign", bin(BinOp::Xor, lv("sa"), lv("sb"))));
    // NaN / Inf 特判
    for (en, mn) in [("ea", "ma"), ("eb", "mb")] {
        v.push(if_(
            andb(
                cmpu(BinOp::Eq, lv(en), u32c(0xFF)),
                cmpu(BinOp::Ne, lv(mn), u32c(0)),
            ),
            vec![ret(u32c(QNAN))],
            vec![],
        ));
    }
    // Inf / x
    v.push(if_(
        cmpu(BinOp::Eq, lv("ea"), u32c(0xFF)),
        vec![
            if_(
                cmpu(BinOp::Eq, lv("eb"), u32c(0xFF)),
                vec![ret(u32c(QNAN))],
                vec![],
            ),
            ret(bin(BinOp::Or, lv("sign"), u32c(EXP_MASK))),
        ],
        vec![],
    ));
    // x / Inf ⇒ ±0
    v.push(if_(
        cmpu(BinOp::Eq, lv("eb"), u32c(0xFF)),
        vec![ret(lv("sign"))],
        vec![],
    ));
    // 除以 0：0/0 ⇒ NaN，否则 ±Inf
    v.push(if_(
        cmpu(
            BinOp::Eq,
            bin(BinOp::And, lv("b"), u32c(0x7FFF_FFFF)),
            u32c(0),
        ),
        vec![
            if_(
                cmpu(
                    BinOp::Eq,
                    bin(BinOp::And, lv("a"), u32c(0x7FFF_FFFF)),
                    u32c(0),
                ),
                vec![ret(u32c(QNAN))],
                vec![],
            ),
            ret(bin(BinOp::Or, lv("sign"), u32c(EXP_MASK))),
        ],
        vec![],
    ));
    // 0 / x ⇒ ±0
    v.push(if_(
        cmpu(
            BinOp::Eq,
            bin(BinOp::And, lv("a"), u32c(0x7FFF_FFFF)),
            u32c(0),
        ),
        vec![ret(lv("sign"))],
        vec![],
    ));
    // 非规格化输入归一化（与 mul/add 同口径）
    for (en, mn) in [("ea", "ma"), ("eb", "mb")] {
        v.push(if_(
            cmpu(BinOp::Eq, lv(en), u32c(0)),
            vec![
                asg(en, u32c(E_OFF + 1)),
                wh(
                    cmpu(BinOp::Eq, bin(BinOp::And, lv(mn), u32c(0x80_0000)), u32c(0)),
                    vec![
                        asg(mn, shl1(lv(mn))),
                        asg(en, bin(BinOp::Sub, lv(en), u32c(1))),
                    ],
                ),
            ],
            vec![
                asg(en, bin(BinOp::Add, lv(en), u32c(E_OFF))),
                asg(mn, bin(BinOp::Or, lv(mn), u32c(0x80_0000))),
            ],
        ));
    }
    // **26 步恢复除法**：q = floor((ma/mb)·2^26)，rem 为余数（不用 u64/变量移位）
    // **先把 ratio 归一到 [0.5,1)**：ma >= mb ⇒ ma>>1、把丢掉的 LSB 记进 sticky、指数 adj=+1。
    // 这样 27 步恢复除法的商一定落在 [2^26,2^27)（bit26 置位），不会超位数。
    v.push(asg("S", u32c(0)));
    v.push(asg("tmp", u32c(0)));
    v.push(if_(
        cmpu(BinOp::Ge, lv("ma"), lv("mb")),
        vec![
            asg("S", bin(BinOp::And, lv("ma"), u32c(1))),
            asg("ma", shr1(lv("ma"))),
            asg("tmp", u32c(1)),
        ],
        vec![],
    ));
    v.push(asg("rem", lv("ma")));
    v.push(asg("q", u32c(0)));
    v.push(asg("i", u32c(0)));
    // **27 步**：ratio ∈ (0.5,2) ⇒ q27 = floor(ratio×2^27) ∈ (2^26, 2^28)，最高位是 bit27
    //（ratio≥1）或 bit26（ratio<1）。
    v.push(wh(
        cmpu(BinOp::Lt, lv("i"), u32c(27)),
        vec![
            asg("q", shl1(lv("q"))),
            asg("rem", shl1(lv("rem"))),
            if_(
                cmpu(BinOp::Ge, lv("rem"), lv("mb")),
                vec![
                    asg("rem", bin(BinOp::Sub, lv("rem"), lv("mb"))),
                    asg("q", bin(BinOp::Or, lv("q"), u32c(1))),
                ],
                vec![],
            ),
            asg("i", bin(BinOp::Add, lv("i"), u32c(1))),
        ],
    ));
    // 商归一化：ratio∈[0.5,1) ⇒ q27 ∈ [2^26,2^27) ⇒ M = q>>3 = ratio·2^24（bit23 置位）；
    // G/R/S = q 的 bit2/1/0 + rem≠0 + 前面 halve 时丢的 LSB。
    v.push(asg("sig", shr_small(lv("q"), 3)));
    v.push(asg("G", bin(BinOp::And, shr_small(lv("q"), 2), u32c(1))));
    v.push(asg("R", bin(BinOp::And, shr_small(lv("q"), 1), u32c(1))));
    v.push(asg(
        "S",
        bin(
            BinOp::Or,
            bin(BinOp::Or, lv("S"), bin(BinOp::And, lv("q"), u32c(1))),
            bin(BinOp::Or, lv("tmp"), bin(BinOp::And, lv("rem"), u32c(1))),
        ),
    ));
    // E_raw = rawA - rawB + 126 + adj（内部 E = E_raw + E_OFF）
    v.push(asg(
        "E",
        bin(
            BinOp::Add,
            bin(
                BinOp::Add,
                bin(BinOp::Sub, lv("ea"), lv("eb")),
                u32c(126 + E_OFF),
            ),
            lv("tmp"),
        ),
    ));
    // RNE
    v.push(if_(
        andb(
            cmpu(BinOp::Ne, lv("G"), u32c(0)),
            orb(
                orb(
                    cmpu(BinOp::Ne, lv("R"), u32c(0)),
                    cmpu(BinOp::Ne, lv("S"), u32c(0)),
                ),
                cmpu(BinOp::Ne, bin(BinOp::And, lv("sig"), u32c(1)), u32c(0)),
            ),
        ),
        vec![
            asg("sig", bin(BinOp::Add, lv("sig"), u32c(1))),
            if_(
                cmpu(BinOp::Eq, lv("sig"), u32c(0x0100_0000)),
                vec![
                    asg("sig", shr1(lv("sig"))),
                    asg("E", bin(BinOp::Add, lv("E"), u32c(1))),
                ],
                vec![],
            ),
        ],
        vec![],
    ));
    // 上溢 ⇒ ±Inf
    v.push(if_(
        cmpu(BinOp::Ge, lv("E"), u32c(E_OFF + 0xFF)),
        vec![ret(bin(BinOp::Or, lv("sign"), u32c(EXP_MASK)))],
        vec![],
    ));
    // 下溢/非规格化（与 mul 同口径：k=1-E_raw 次 shr，guard=最后移出位、其余 sticky）
    v.push(if_(
        cmpu(BinOp::Lt, lv("E"), u32c(E_OFF + 1)),
        vec![
            asg("cnt", bin(BinOp::Sub, u32c(E_OFF + 1), lv("E"))),
            asg("G", u32c(0)),
            asg("S", u32c(0)),
            wh(
                cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
                vec![
                    asg("tmp", bin(BinOp::And, lv("sig"), u32c(1))),
                    asg("sig", shr1(lv("sig"))),
                    if_(
                        cmpu(BinOp::Eq, lv("cnt"), u32c(1)),
                        vec![asg("G", lv("tmp"))],
                        vec![asg("S", bin(BinOp::Or, lv("S"), lv("tmp")))],
                    ),
                    asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
                ],
            ),
            if_(
                andb(
                    cmpu(BinOp::Ne, lv("G"), u32c(0)),
                    orb(
                        cmpu(BinOp::Ne, lv("S"), u32c(0)),
                        cmpu(BinOp::Ne, bin(BinOp::And, lv("sig"), u32c(1)), u32c(0)),
                    ),
                ),
                vec![asg("sig", bin(BinOp::Add, lv("sig"), u32c(1)))],
                vec![],
            ),
            if_(
                cmpu(BinOp::Ge, lv("sig"), u32c(0x80_0000)),
                vec![asg("E", u32c(0x0080_0000)), asg("sig", u32c(0))],
                vec![asg("E", u32c(0))],
            ),
            ret(bin(
                BinOp::Or,
                lv("sign"),
                bin(
                    BinOp::Or,
                    lv("E"),
                    bin(BinOp::And, lv("sig"), u32c(FRAC_MASK)),
                ),
            )),
        ],
        vec![],
    ));
    // 正常打包
    v.push(asg("tmp", bin(BinOp::Sub, lv("E"), u32c(E_OFF))));
    v.push(asg("cnt", u32c(23)));
    v.push(wh(
        cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
        vec![
            asg("tmp", shl1(lv("tmp"))),
            asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
        ],
    ));
    v.push(asg(
        "res",
        bin(
            BinOp::Or,
            bin(BinOp::Or, lv("sign"), lv("tmp")),
            bin(BinOp::And, lv("sig"), u32c(FRAC_MASK)),
        ),
    ));
    v.push(ret(lv("res")));
    v
}

/// `__zl_f32_div(a,b)`：f32 除法（见 [`div_body`]）。
fn helper_div() -> Fn {
    Fn {
        name: "__zl_f32_div".to_string(),
        prefix: String::new(),
        params: vec![("a".to_string(), Ty::U32), ("b".to_string(), Ty::U32)],
        ret: Ty::U32,
        body: div_body(),
    }
}

/// `__zl_f32_mul(a,b)`：f32 乘法（见 [`mul_body`]）。
fn helper_mul() -> Fn {
    Fn {
        name: "__zl_f32_mul".to_string(),
        prefix: String::new(),
        params: vec![("a".to_string(), Ty::U32), ("b".to_string(), Ty::U32)],
        ret: Ty::U32,
        body: mul_body(),
    }
}

/// **`u32 → f32` 转换（task-247）**：`__zl_u32_to_f32(a: u32) -> u32`（返回 f32 位模式）。
///
/// 语义 = **Rust/ IEEE-754 的 `u32 as f32`**（round-to-nearest, ties-to-even）。AVR 没有
/// 浮点单元、也没有变量移位指令 ⇒ 全部用 u32 的 `+`/`-`/`>>1`/`+x` 与 `while` 循环展开：
///   1. `a == 0` ⇒ `+0.0`（位模式 0）；
///   2. 循环右移求 **msb 下标 p**（`while res >= 2 { res >>= 1; p += 1 }`）；
///   3. `p <= 23`：尾数 = `a << (23−p)`（精确、无舍入）；
///      `p > 23`：尾数 = `a >> (p−23)`，被移出的位按 **RNE** 处理（`round` = 最后一位、
///      `sticky` = 更低位或；`round && (sticky || 尾数奇)` ⇒ 尾数 +1），进位到 bit24 ⇒ 再右移一位、`p += 1`；
///   4. 指数 `E = p + 127`，位模式 = `(E << 23) | (尾数 & 0x7F_FFFF)`。
///
/// **证据等级**：语言语义（Rust `as` 的 RNE 取整）＋ `tests/semantics.rs` 的 host 对拍
/// （边界/半值/粘滞位三类值）；**性能未优化 ✗**（循环实现，真机数十~数百周期）。
fn u32_to_f32_body() -> Vec<Stmt> {
    let mut v: Vec<Stmt> = locals_block();
    v.push(asg("res", lv("a")));
    v.push(if_(
        cmpu(BinOp::Eq, lv("res"), u32c(0)),
        vec![ret(u32c(0))],
        vec![],
    ));
    // p = msb 下标
    v.push(asg("p", u32c(0)));
    v.push(wh(
        cmpu(BinOp::Ge, lv("res"), u32c(2)),
        vec![
            asg("res", shr1(lv("res"))),
            asg("p", bin(BinOp::Add, lv("p"), u32c(1))),
        ],
    ));
    v.push(asg("res", lv("a")));
    v.push(asg("r", bin(BinOp::Sub, lv("p"), u32c(23))));
    // p <= 23：精确左移；否则右移 + RNE
    let left = vec![
        asg("cnt", bin(BinOp::Sub, u32c(23), lv("p"))),
        wh(
            cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
            vec![
                asg("res", shl1(lv("res"))),
                asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
            ],
        ),
    ];
    let right: Vec<Stmt> = vec![
        asg("round", u32c(0)),
        asg("sticky", u32c(0)),
        wh(
            cmpu(BinOp::Ne, lv("r"), u32c(0)),
            vec![
                asg("bit", bin(BinOp::And, lv("res"), u32c(1))),
                asg("res", shr1(lv("res"))),
                asg("r", bin(BinOp::Sub, lv("r"), u32c(1))),
                if_(
                    cmpu(BinOp::Eq, lv("r"), u32c(0)),
                    vec![asg("round", lv("bit"))],
                    vec![asg("sticky", bin(BinOp::Or, lv("sticky"), lv("bit")))],
                ),
            ],
        ),
        if_(
            andb(
                cmpu(BinOp::Ne, lv("round"), u32c(0)),
                orb(
                    cmpu(BinOp::Ne, lv("sticky"), u32c(0)),
                    cmpu(BinOp::Ne, bin(BinOp::And, lv("res"), u32c(1)), u32c(0)),
                ),
            ),
            vec![asg("res", bin(BinOp::Add, lv("res"), u32c(1)))],
            vec![],
        ),
        if_(
            cmpu(BinOp::Ge, lv("res"), u32c(0x0100_0000)),
            vec![
                asg("res", shr1(lv("res"))),
                asg("p", bin(BinOp::Add, lv("p"), u32c(1))),
            ],
            vec![],
        ),
    ];
    v.push(if_(cmpu(BinOp::Le, lv("p"), u32c(23)), left, right));
    // E = p + 127；位模式 = (E << 23) | (尾数 & 0x7F_FFFF)
    v.push(asg("E", bin(BinOp::Add, lv("p"), u32c(127))));
    v.push(asg("G", lv("E")));
    v.push(asg("cnt", u32c(23)));
    v.push(wh(
        cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
        vec![
            asg("G", shl1(lv("G"))),
            asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
        ],
    ));
    v.push(asg(
        "G",
        bin(
            BinOp::Or,
            lv("G"),
            bin(BinOp::And, lv("res"), u32c(FRAC_MASK)),
        ),
    ));
    v.push(ret(lv("G")));
    v
}

/// `__zl_u32_to_f32(a)`：见 [`u32_to_f32_body`]。
fn helper_u32_to_f32() -> Fn {
    Fn {
        name: "__zl_u32_to_f32".to_string(),
        prefix: String::new(),
        params: vec![("a".to_string(), Ty::U32)],
        ret: Ty::U32,
        body: u32_to_f32_body(),
    }
}

/// **`u64 → f32` 转换（task-249）**：`__zl_u64_to_f32(lo: u32, hi: u32) -> u32`（返回 f32 位模式）。
///
/// 语义 = host `u64 as f32`（IEEE-754 RNE）。AVR 没有 64 位变量移位 ⇒ 用「左移归一到 bit63」
/// 的循环（64 位左移 1 位 = 低半 `<<1`、高半 `<<1 | 进位`）：
///   1. `hi == 0` ⇒ 直接调 `__zl_u32_to_f32(lo)`（含 `+0.0`）；
///   2. `while hi < 0x8000_0000 { (hi:lo) <<= 1; s += 1 }`（最多 31 次；q = 63 − s）；
///   3. 归一后：尾数 = `hi >> 8`（24 位，bit23=1）、**round** = `(hi>>7)&1`、
///      **sticky** = `((hi & 0x7F) | lo) != 0`；
///   4. RNE：`round && (sticky || 尾数奇)` ⇒ 尾数 +1；进位到 bit24 ⇒ 尾数右移一位、q += 1；
///   5. `E = q + 127`、位模式 = `(E << 23) | (尾数 & 0x7F_FFFF)`。
///
/// **证据等级**：语言语义（Rust `as f32` RNE）＋ `tests/semantics.rs` 的 host 逐位对拍。
fn u64_to_f32_body() -> Vec<Stmt> {
    let mut v: Vec<Stmt> = locals_block();
    v.push(if_(
        cmpu(BinOp::Eq, lv("hi"), u32c(0)),
        vec![ret(call("__zl_u32_to_f32", vec![lv("lo")]))],
        vec![],
    ));
    v.push(asg("s", u32c(0)));
    v.push(wh(
        cmpu(BinOp::Lt, lv("hi"), u32c(0x8000_0000)),
        vec![
            // 64 位左移 1 位：低半的 bit31 进高半 bit0（先算 carry，再各自左移）。
            asg("carry", shr_n(lv("lo"), 31)),
            asg("hi", bin(BinOp::Or, shl1(lv("hi")), lv("carry"))),
            asg("lo", shl1(lv("lo"))),
            asg("s", bin(BinOp::Add, lv("s"), u32c(1))),
        ],
    ));
    // q = 63 − s；尾数/round/sticky
    v.push(asg("p", bin(BinOp::Sub, u32c(63), lv("s"))));
    v.push(asg("res", shr_n(lv("hi"), 8)));
    v.push(asg("round", bin(BinOp::And, shr_n(lv("hi"), 7), u32c(1))));
    v.push(asg(
        "sticky",
        bin(BinOp::Or, bin(BinOp::And, lv("hi"), u32c(0x7F)), lv("lo")),
    ));
    v.push(if_(
        andb(
            cmpu(BinOp::Ne, lv("round"), u32c(0)),
            orb(
                cmpu(BinOp::Ne, lv("sticky"), u32c(0)),
                cmpu(BinOp::Ne, bin(BinOp::And, lv("res"), u32c(1)), u32c(0)),
            ),
        ),
        vec![asg("res", bin(BinOp::Add, lv("res"), u32c(1)))],
        vec![],
    ));
    v.push(if_(
        cmpu(BinOp::Ge, lv("res"), u32c(0x0100_0000)),
        vec![
            asg("res", shr1(lv("res"))),
            asg("p", bin(BinOp::Add, lv("p"), u32c(1))),
        ],
        vec![],
    ));
    // E = p + 127；位模式 = (E << 23) | (尾数 & 0x7F_FFFF)
    v.push(asg("E", bin(BinOp::Add, lv("p"), u32c(127))));
    v.push(asg("G", lv("E")));
    v.push(asg("cnt", u32c(23)));
    v.push(wh(
        cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
        vec![
            asg("G", shl1(lv("G"))),
            asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
        ],
    ));
    v.push(asg(
        "G",
        bin(
            BinOp::Or,
            lv("G"),
            bin(BinOp::And, lv("res"), u32c(FRAC_MASK)),
        ),
    ));
    v.push(ret(lv("G")));
    v
}

/// `__zl_u64_to_f32(lo,hi)`：见 [`u64_to_f32_body`]。
fn helper_u64_to_f32() -> Fn {
    Fn {
        name: "__zl_u64_to_f32".to_string(),
        prefix: String::new(),
        params: vec![("lo".to_string(), Ty::U32), ("hi".to_string(), Ty::U32)],
        ret: Ty::U32,
        body: u64_to_f32_body(),
    }
}

/// `__zl_f32_sub(a,b)` = `add(a, b ^ 0x8000_0000)`。
fn helper_sub() -> Fn {
    Fn {
        name: "__zl_f32_sub".to_string(),
        prefix: String::new(),
        params: vec![("a".to_string(), Ty::U32), ("b".to_string(), Ty::U32)],
        ret: Ty::U32,
        body: vec![ret(call(
            "__zl_f32_add",
            vec![lv("a"), bin(BinOp::Xor, lv("b"), u32c(SIGN))],
        ))],
    }
}

/// `__zl_f32_mul(a,b)`：IEEE-754 binary32 乘法（RNE + gradual underflow）。
///
/// **实现约束**（AVR 无 u64、无变量移位指令）：48 位积用 **24 轮移位加**逐位累加
/// （只用到 u32 加/`>>1`/`+x` 左移），规格化/RNE/非规格化结果都按 f32 add（L1b）同口径。
/// **性能未优化 ✗**：真实机器码约数万周期/次（每轮含 31 次单比特右移判断）。
fn mul_body() -> Vec<Stmt> {
    let mut v: Vec<Stmt> = locals_block();
    // 解包 sign / exp / frac
    v.push(asg("sa", bin(BinOp::And, lv("a"), u32c(SIGN))));
    v.push(asg("sb", bin(BinOp::And, lv("b"), u32c(SIGN))));
    for (en, src) in [("ea", "a"), ("eb", "b")] {
        v.push(asg(en, lv(src)));
        v.push(asg("cnt", u32c(23)));
        v.push(wh(
            cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
            vec![
                asg(en, shr1(lv(en))),
                asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
            ],
        ));
        v.push(asg(en, bin(BinOp::And, lv(en), u32c(0xFF))));
    }
    v.push(asg("ma", bin(BinOp::And, lv("a"), u32c(FRAC_MASK))));
    v.push(asg("mb", bin(BinOp::And, lv("b"), u32c(FRAC_MASK))));
    v.push(asg("sign", bin(BinOp::Xor, lv("sa"), lv("sb"))));
    // 特判：NaN / Inf / 0
    for (en, mn) in [("ea", "ma"), ("eb", "mb")] {
        v.push(if_(
            andb(
                cmpu(BinOp::Eq, lv(en), u32c(0xFF)),
                cmpu(BinOp::Ne, lv(mn), u32c(0)),
            ),
            vec![ret(u32c(QNAN))],
            vec![],
        ));
    }
    // Inf × 0 ⇒ NaN；Inf × 非 0 ⇒ ±Inf（两个方向都要判）
    v.push(if_(
        cmpu(BinOp::Eq, lv("ea"), u32c(0xFF)),
        vec![
            if_(
                andb(
                    cmpu(BinOp::Eq, lv("eb"), u32c(0)),
                    cmpu(BinOp::Eq, lv("mb"), u32c(0)),
                ),
                vec![ret(u32c(QNAN))],
                vec![],
            ),
            ret(bin(BinOp::Or, lv("sign"), u32c(EXP_MASK))),
        ],
        vec![],
    ));
    v.push(if_(
        cmpu(BinOp::Eq, lv("eb"), u32c(0xFF)),
        vec![
            if_(
                andb(
                    cmpu(BinOp::Eq, lv("ea"), u32c(0)),
                    cmpu(BinOp::Eq, lv("ma"), u32c(0)),
                ),
                vec![ret(u32c(QNAN))],
                vec![],
            ),
            ret(bin(BinOp::Or, lv("sign"), u32c(EXP_MASK))),
        ],
        vec![],
    ));
    // 0 × 有限 ⇒ ±0（sign 已算好；返回 sign 即 ±0）
    v.push(if_(
        orb(
            cmpu(
                BinOp::Eq,
                bin(BinOp::And, lv("a"), u32c(0x7FFF_FFFF)),
                u32c(0),
            ),
            cmpu(
                BinOp::Eq,
                bin(BinOp::And, lv("b"), u32c(0x7FFF_FFFF)),
                u32c(0),
            ),
        ),
        vec![ret(lv("sign"))],
        vec![],
    ));
    // 非规格化输入归一化（与 add 的 L1b 同口径）
    for (en, mn) in [("ea", "ma"), ("eb", "mb")] {
        v.push(if_(
            cmpu(BinOp::Eq, lv(en), u32c(0)),
            vec![
                asg(en, u32c(E_OFF + 1)),
                wh(
                    cmpu(BinOp::Eq, bin(BinOp::And, lv(mn), u32c(0x80_0000)), u32c(0)),
                    vec![
                        asg(mn, shl1(lv(mn))),
                        asg(en, bin(BinOp::Sub, lv(en), u32c(1))),
                    ],
                ),
            ],
            vec![
                asg(en, bin(BinOp::Add, lv(en), u32c(E_OFF))),
                asg(mn, bin(BinOp::Or, lv(mn), u32c(0x80_0000))),
            ],
        ));
    }
    // **24×24 ⇒ 48 位积**：24 轮移位加（p = p + (x << i)，x 每次左移 1 位）
    v.push(asg("p_hi", u32c(0)));
    v.push(asg("p_lo", u32c(0)));
    v.push(asg("x_hi", u32c(0)));
    v.push(asg("x_lo", lv("ma")));
    v.push(asg("y", lv("mb")));
    v.push(asg("i", u32c(0)));
    v.push(wh(
        cmpu(BinOp::Lt, lv("i"), u32c(24)),
        vec![
            if_(
                cmpu(BinOp::Ne, bin(BinOp::And, lv("y"), u32c(1)), u32c(0)),
                vec![
                    // (p_hi,p_lo) += (x_hi,x_lo)，带进位
                    asg("tmp", bin(BinOp::Add, lv("p_lo"), lv("x_lo"))),
                    asg("cnt", u32c(0)),
                    if_(
                        cmpu(BinOp::Lt, lv("tmp"), lv("p_lo")),
                        vec![asg("cnt", u32c(1))],
                        vec![],
                    ),
                    asg("p_lo", lv("tmp")),
                    asg(
                        "p_hi",
                        bin(
                            BinOp::Add,
                            bin(BinOp::Add, lv("p_hi"), lv("x_hi")),
                            lv("cnt"),
                        ),
                    ),
                ],
                vec![],
            ),
            // x <<= 1（48 位）：先取 bit31 再左移
            asg("tmp", u32c(0)),
            if_(
                cmpu(BinOp::Ge, lv("x_lo"), u32c(0x8000_0000)),
                vec![asg("tmp", u32c(1))],
                vec![],
            ),
            asg("x_lo", shl1(lv("x_lo"))),
            asg("x_hi", bin(BinOp::Add, shl1(lv("x_hi")), lv("tmp"))),
            asg("y", shr1(lv("y"))),
            asg("i", bin(BinOp::Add, lv("i"), u32c(1))),
        ],
    ));
    // lead：积 < 2^48，前导位在 46 或 47（p_hi 的 bit15 决定）
    v.push(asg("lead", u32c(46)));
    v.push(if_(
        cmpu(
            BinOp::Ne,
            bin(BinOp::And, lv("p_hi"), u32c(0x8000)),
            u32c(0),
        ),
        vec![asg("lead", u32c(47))],
        vec![],
    ));
    // 右移 (lead-26) 位得到 27 位 [M|G|R|S]，移出的低位并进 S（sticky）
    v.push(asg("S", u32c(0)));
    v.push(asg("cnt", bin(BinOp::Sub, lv("lead"), u32c(26))));
    v.push(wh(
        cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
        vec![
            asg(
                "S",
                bin(BinOp::Or, lv("S"), bin(BinOp::And, lv("p_lo"), u32c(1))),
            ),
            // p_lo = (p_lo>>1) | ((p_hi&1)<<31)
            asg("tmp", u32c(0)),
            if_(
                cmpu(BinOp::Ne, bin(BinOp::And, lv("p_hi"), u32c(1)), u32c(0)),
                vec![asg("tmp", u32c(0x8000_0000))],
                vec![],
            ),
            asg("p_lo", bin(BinOp::Or, shr1(lv("p_lo")), lv("tmp"))),
            asg("p_hi", shr1(lv("p_hi"))),
            asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
        ],
    ));
    v.push(asg("sig", shr_small(lv("p_lo"), 3)));
    v.push(asg("G", bin(BinOp::And, shr_small(lv("p_lo"), 2), u32c(1))));
    v.push(asg("R", bin(BinOp::And, shr_small(lv("p_lo"), 1), u32c(1))));
    v.push(asg(
        "S",
        bin(BinOp::Or, lv("S"), bin(BinOp::And, lv("p_lo"), u32c(1))),
    ));
    // E_raw = rawA+rawB+lead−173 ⇒ 内部 E = E_raw + E_OFF = ea+eb+lead−1197+E_OFF
    v.push(asg(
        "E",
        bin(
            BinOp::Add,
            bin(BinOp::Add, lv("ea"), lv("eb")),
            bin(BinOp::Add, lv("lead"), u32c(E_OFF)),
        ),
    ));
    v.push(asg("E", bin(BinOp::Sub, lv("E"), u32c(1197))));
    // RNE
    v.push(if_(
        andb(
            cmpu(BinOp::Ne, lv("G"), u32c(0)),
            orb(
                orb(
                    cmpu(BinOp::Ne, lv("R"), u32c(0)),
                    cmpu(BinOp::Ne, lv("S"), u32c(0)),
                ),
                cmpu(BinOp::Ne, bin(BinOp::And, lv("sig"), u32c(1)), u32c(0)),
            ),
        ),
        vec![
            asg("sig", bin(BinOp::Add, lv("sig"), u32c(1))),
            if_(
                cmpu(BinOp::Eq, lv("sig"), u32c(0x0100_0000)),
                vec![
                    asg("sig", shr1(lv("sig"))),
                    asg("E", bin(BinOp::Add, lv("E"), u32c(1))),
                ],
                vec![],
            ),
        ],
        vec![],
    ));
    // 上溢 ⇒ ±Inf（E_raw >= 0xFF ⇔ E >= E_OFF+0xFF）
    v.push(if_(
        cmpu(BinOp::Ge, lv("E"), u32c(E_OFF + 0xFF)),
        vec![ret(bin(BinOp::Or, lv("sign"), u32c(EXP_MASK)))],
        vec![],
    ));
    // 下溢/非规格化结果（E_raw <= 0）
    v.push(if_(
        cmpu(BinOp::Le, lv("E"), u32c(E_OFF)),
        vec![
            // k = 1 - E_raw = E_OFF+1-E 次右移；第一次丢的是 guard，其余进 sticky
            asg("cnt", bin(BinOp::Sub, u32c(E_OFF + 1), lv("E"))),
            asg("G", u32c(0)),
            asg("S", u32c(0)),
            asg("i", u32c(0)),
            wh(
                cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
                vec![
                    asg("tmp", bin(BinOp::And, lv("sig"), u32c(1))),
                    asg("sig", shr1(lv("sig"))),
                    // **guard 是最后丢出的那一位**（cnt==1 时），更低的位进 sticky。
                    if_(
                        cmpu(BinOp::Eq, lv("cnt"), u32c(1)),
                        vec![asg("G", lv("tmp"))],
                        vec![asg("S", bin(BinOp::Or, lv("S"), lv("tmp")))],
                    ),
                    asg("i", bin(BinOp::Add, lv("i"), u32c(1))),
                    asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
                ],
            ),
            if_(
                andb(
                    cmpu(BinOp::Ne, lv("G"), u32c(0)),
                    orb(
                        cmpu(BinOp::Ne, lv("S"), u32c(0)),
                        cmpu(BinOp::Ne, bin(BinOp::And, lv("sig"), u32c(1)), u32c(0)),
                    ),
                ),
                vec![asg("sig", bin(BinOp::Add, lv("sig"), u32c(1)))],
                vec![],
            ),
            // 舍入到 2^23 ⇒ 变成最小正常数（E_raw=1, frac=0）
            // 舍入到 2^23 ⇒ 变成最小正常数（E_raw=1, frac=0）；否则仍是非规格化
            if_(
                cmpu(BinOp::Ge, lv("sig"), u32c(0x80_0000)),
                vec![asg("E", u32c(0x0080_0000)), asg("sig", u32c(0))],
                vec![asg("E", u32c(0))],
            ),
            ret(bin(
                BinOp::Or,
                lv("sign"),
                bin(
                    BinOp::Or,
                    lv("E"),
                    bin(BinOp::And, lv("sig"), u32c(FRAC_MASK)),
                ),
            )),
        ],
        vec![],
    ));
    // 正常结果打包：sign | ((E-E_OFF)<<23) | (sig & 0x7FFFFF)
    v.push(asg("tmp", bin(BinOp::Sub, lv("E"), u32c(E_OFF))));
    v.push(asg("cnt", u32c(23)));
    v.push(wh(
        cmpu(BinOp::Ne, lv("cnt"), u32c(0)),
        vec![
            asg("tmp", shl1(lv("tmp"))),
            asg("cnt", bin(BinOp::Sub, lv("cnt"), u32c(1))),
        ],
    ));
    v.push(asg(
        "res",
        bin(
            BinOp::Or,
            bin(BinOp::Or, lv("sign"), lv("tmp")),
            bin(BinOp::And, lv("sig"), u32c(FRAC_MASK)),
        ),
    ));
    v.push(ret(lv("res")));
    v
}

// ── 触发检测：只当程序里存在**运行时** f32 Add/Sub 才追加助手（否则产物逐字节不变） ──

fn is_const_f32(e: &Expr) -> bool {
    match e {
        Expr::Const(Const::Float(_), _) => true,
        Expr::Un(zl_mir::ir::UnOp::Neg, a, _) => is_const_f32(a),
        Expr::Bin(op, a, b, _) => {
            matches!(
                op,
                BinOp::Add
                    | BinOp::AddWrap
                    | BinOp::Sub
                    | BinOp::SubWrap
                    | BinOp::Mul
                    | BinOp::MulWrap
                    | BinOp::Div
            ) && is_const_f32(a)
                && is_const_f32(b)
        }
        _ => false,
    }
}

/// **按需求选择性合成助手**（task-219e）：以前只要有任何 f32 运行时运算就**一次性追加
/// add+sub+mul+div 四个助手** ⇒ 仅一个 f32 除法的程序也会把四个助手都编进去，实测
/// **33600 B > ATmega328P 的 32 KB flash**。现在按程序实际用到的运算选助手：
/// * `+` ⇒ add；`-` ⇒ add + sub（sub 调 add）；
/// * `*` ⇒ mul；`/` ⇒ div（mul/div 自包含，互不调用）。
pub fn needed_helpers(p: &Program) -> Vec<Fn> {
    #[derive(Default)]
    struct Need {
        add: bool,
        sub: bool,
        mul: bool,
        div: bool,
        u32_to_f32: bool,
        u64_to_f32: bool,
    }
    fn walk_expr(e: &Expr, n: &mut Need) {
        match e {
            Expr::Bin(op, a, b, ty) => {
                let f32_runtime = (*ty == Ty::F32 || a.ty() == Ty::F32 || b.ty() == Ty::F32)
                    && !(is_const_f32(a) && is_const_f32(b));
                if f32_runtime {
                    match op {
                        BinOp::Add | BinOp::AddWrap => n.add = true,
                        BinOp::Sub | BinOp::SubWrap => n.sub = true,
                        BinOp::Mul | BinOp::MulWrap => n.mul = true,
                        BinOp::Div => n.div = true,
                        _ => {}
                    }
                }
                walk_expr(a, n);
                walk_expr(b, n);
            }
            Expr::Cast(a, Ty::F32) if a.ty() == Ty::U32 => {
                n.u32_to_f32 = true;
                walk_expr(a, n)
            }
            Expr::Cast(a, Ty::F32) if a.ty() == Ty::U64 => {
                // u64→f32 依赖 u32→f32（`hi==0` 分支直接调用）。
                n.u64_to_f32 = true;
                n.u32_to_f32 = true;
                walk_expr(a, n)
            }
            Expr::Un(_, a, _)
            | Expr::Cast(a, _)
            | Expr::CastChecked(a, _)
            | Expr::StrAsArray(a) => walk_expr(a, n),
            Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => {
                for a in args {
                    walk_expr(a, n);
                }
            }
            Expr::Field(a, _, _) | Expr::Variant { arg: Some(a), .. } => walk_expr(a, n),
            Expr::RecordLit(_, es) | Expr::ArrayLit { elems: es, .. } => {
                for x in es {
                    walk_expr(x, n);
                }
            }
            Expr::Variant { arg: None, .. } => {}
            Expr::Index { base, index, .. } => {
                walk_expr(base, n);
                walk_expr(index, n);
            }
            Expr::If(c, then, els, _) => {
                walk_expr(c, n);
                walk_stmts(then, n);
                walk_stmts(els, n);
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                walk_expr(scrutinee, n);
                for a in arms {
                    walk_stmts(&a.body, n);
                }
            }
            Expr::StrView { ptr, len } => {
                walk_expr(ptr, n);
                walk_expr(len, n);
            }
            Expr::BufCall { base, args, .. } => {
                walk_expr(base, n);
                for a in args {
                    walk_expr(a, n);
                }
            }
            Expr::Periph { args, .. } => {
                for a in args {
                    walk_expr(a, n);
                }
            }
            Expr::Const(..)
            | Expr::StateField(..)
            | Expr::Local(..)
            | Expr::ConstRef(..)
            | Expr::Handle(..)
            | Expr::StrLit(_) => {}
        }
    }
    fn walk_stmts(stmts: &[Stmt], n: &mut Need) {
        for st in stmts {
            match st {
                Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
                    walk_expr(value, n)
                }
                Stmt::If { cond, then, els } => {
                    walk_expr(cond, n);
                    walk_stmts(then, n);
                    walk_stmts(els, n);
                }
                Stmt::While { cond, body } => {
                    walk_expr(cond, n);
                    walk_stmts(body, n);
                }
                Stmt::Loop { body } | Stmt::Critical(body) => walk_stmts(body, n),
                Stmt::ForRange { lo, hi, body, .. } => {
                    walk_expr(lo, n);
                    walk_expr(hi, n);
                    walk_stmts(body, n);
                }
                Stmt::Match { scrutinee, arms } => {
                    walk_expr(scrutinee, n);
                    for a in arms {
                        walk_stmts(&a.body, n);
                    }
                }
                Stmt::Assert(e) => walk_expr(e, n),
                Stmt::Return(Some(e)) => walk_expr(e, n),
                Stmt::Return(None)
                | Stmt::Break
                | Stmt::Continue
                | Stmt::Bind { .. }
                | Stmt::Panic(..)
                | Stmt::Dbg(_) => {}
            }
        }
    }
    let mut n = Need::default();
    for f in &p.fns {
        walk_stmts(&f.body, &mut n);
    }
    for t in &p.tasks {
        walk_stmts(&t.body, &mut n);
    }
    let mut out: Vec<Fn> = Vec::new();
    if n.add || n.sub {
        out.push(helper_add());
    }
    if n.sub {
        out.push(helper_sub());
    }
    if n.mul {
        out.push(helper_mul());
    }
    if n.div {
        out.push(helper_div());
    }
    if n.u32_to_f32 {
        out.push(helper_u32_to_f32());
    }
    if n.u64_to_f32 {
        out.push(helper_u64_to_f32());
    }
    out
}
