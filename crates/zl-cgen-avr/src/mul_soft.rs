//! AVR **运行时 u32 乘法（低 32 位，模 2³²）软实现**（task-219c）。
//!
//! AVR 只有 8 位 `MUL Rd,Rr`（结果 `R1:R0`）。u16 乘法用 3 条 MUL 内联做（既有实现），
//! **u32 原本 E8002 点名**（"要 10 次 MUL + 4 字节进位链，本骨架不做"）。本批改用
//! **MIR 助手 + 移位加**（完全复用既有 u32 加/移位/比较/循环能力，不新增指令编码）：
//!
//! ```text
//! __zl_u32_mul(a: u32, b: u32) -> u32
//!   r = 0; x = a; y = b;
//!   while y != 0 { if y & 1 != 0 { r = r +% x }; x = x +% x; y = y >> 1 }
//!   return r
//! ```
//!
//! * 语义 = **模 2³²**（与 AVR 的 u16 `MUL` 低 16 位一致口径；`+%`/`<<1` 都按模 2³² 回绕）；
//! * 复杂度：32 轮循环、每轮最多一次 4 字节加法 ⇒ **不是最优**（真机约几百周期），
//!   但正确、可读、复用现有代码生成；**性能未优化 ✗**；
//! * 常量乘法仍由 MIR 常量折叠（本助手只处理**运行时** `*`）；
//! * 仅 u32（u8/u16 仍走内联 MUL）；u64 乘法、u32 除法的软实现**仍未做 ✗**；
//! * 真板未验证 ✗（宿主 `zl-avr-sim` 可跑真机器码）。
//!
//! 助手名 `__zl_*` 为保留名：源码占用同名函数 ⇒ `lower` 报 E8002（不静默改名）。

use zl_mir::ir::{BinOp, Const, Expr, Fn, Program, Stmt, Target, Ty};

fn u32c(v: u32) -> Expr {
    Expr::Const(Const::Int(v as i128), Ty::U32)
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
fn asg(n: &str, v: Expr) -> Stmt {
    Stmt::Assign {
        target: Target::Local(n.to_string()),
        value: v,
    }
}
fn decl(n: &str, v: Expr) -> Stmt {
    Stmt::Let {
        name: n.to_string(),
        ty: Ty::U32,
        value: v,
    }
}

fn helper_mul() -> Fn {
    // 局部变量名故意用 `m${...}` 前缀：与 f32 助手的 locals 不共享（每个函数 lowering
    // 的 `slots` 名表按函数隔离，但同名前缀不冲突更省心）。
    let body = vec![
        decl("m_r", u32c(0)),
        decl("m_x", lv("a")),
        decl("m_y", lv("b")),
        Stmt::While {
            cond: cmpu(BinOp::Ne, lv("m_y"), u32c(0)),
            body: vec![
                Stmt::If {
                    cond: cmpu(BinOp::Ne, bin(BinOp::And, lv("m_y"), u32c(1)), u32c(0)),
                    then: vec![asg("m_r", bin(BinOp::AddWrap, lv("m_r"), lv("m_x")))],
                    els: Vec::new(),
                },
                asg("m_x", bin(BinOp::AddWrap, lv("m_x"), lv("m_x"))),
                asg(
                    "m_y",
                    Expr::Bin(
                        BinOp::Shr,
                        Box::new(lv("m_y")),
                        Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                        Ty::U32,
                    ),
                ),
            ],
        },
        Stmt::Return(Some(lv("m_r"))),
    ];
    Fn {
        name: "__zl_u32_mul".to_string(),
        prefix: String::new(),
        params: vec![("a".to_string(), Ty::U32), ("b".to_string(), Ty::U32)],
        ret: Ty::U32,
        body,
    }
}

/// 全部助手（目前只有 mul；保留给后续 div/u64 扩展）。
pub fn synth_helpers() -> Vec<Fn> {
    vec![helper_mul()]
}

// ── 触发检测：只有程序里存在**运行时** u32 `*` 才追加助手（否则产物逐字节不变） ──

fn expr_needs(e: &Expr) -> bool {
    match e {
        Expr::Bin(op, a, b, ty) => {
            let is_u32_mul = matches!(op, BinOp::Mul | BinOp::MulWrap)
                && (*ty == Ty::U32 || a.ty() == Ty::U32 || b.ty() == Ty::U32);
            // 常量乘法由 MIR 折叠；只有"至少一个非常量"才需要助手。
            let const_operand = matches!(**a, Expr::Const(..)) && matches!(**b, Expr::Const(..));
            if is_u32_mul && !const_operand {
                return true;
            }
            expr_needs(a) || expr_needs(b)
        }
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::StrAsArray(a) => {
            expr_needs(a)
        }
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => args.iter().any(expr_needs),
        Expr::Field(a, _, _) => expr_needs(a),
        Expr::RecordLit(_, args) => args.iter().any(expr_needs),
        Expr::If(_, then, els, _) => then.iter().any(stmt_needs) || els.iter().any(stmt_needs),
        Expr::Index { base, index, .. } => expr_needs(base) || expr_needs(index),
        Expr::ArrayLit { elems, .. } => elems.iter().any(expr_needs),
        Expr::Variant { arg, .. } => arg.as_deref().is_some_and(expr_needs),
        Expr::Match {
            scrutinee, arms, ..
        } => expr_needs(scrutinee) || arms.iter().any(|a| a.body.iter().any(stmt_needs)),
        Expr::StrView { ptr, len } => expr_needs(ptr) || expr_needs(len),
        Expr::BufCall { base, args, .. } => expr_needs(base) || args.iter().any(expr_needs),
        Expr::Periph { args, .. } => args.iter().any(expr_needs),
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::Handle(..)
        | Expr::StrLit(_) => false,
    }
}

fn stmt_needs(s: &Stmt) -> bool {
    match s {
        Stmt::Let { value, .. } | Stmt::Assign { value, .. } => expr_needs(value),
        Stmt::Expr(e) | Stmt::Assert(e) | Stmt::Return(Some(e)) => expr_needs(e),
        Stmt::If { cond, then, els } => {
            expr_needs(cond) || then.iter().any(stmt_needs) || els.iter().any(stmt_needs)
        }
        Stmt::While { cond, body } => expr_needs(cond) || body.iter().any(stmt_needs),
        Stmt::Loop { body } => body.iter().any(stmt_needs),
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_needs(lo) || expr_needs(hi) || body.iter().any(stmt_needs)
        }
        Stmt::Match { scrutinee, arms } => {
            expr_needs(scrutinee) || arms.iter().any(|a| a.body.iter().any(stmt_needs))
        }
        Stmt::Critical(body) => body.iter().any(stmt_needs),
        Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Bind { .. } | Stmt::Panic(_) => {
            false
        }
        Stmt::Dbg(_) => false,
    }
}

/// 程序里是否有**运行时** u32 `*`（常量乘法由 MIR 折叠，不需要助手）。
pub fn needs_helpers(p: &Program) -> bool {
    p.fns.iter().any(|f| f.body.iter().any(stmt_needs))
        || p.tasks.iter().any(|t| t.body.iter().any(stmt_needs))
}
