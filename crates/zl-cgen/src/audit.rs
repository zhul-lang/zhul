//! **生成出来的 C 用了哪些构造** —— 一份可执行的"方言审计"。
//!
//! 为什么要它：接一个新 C 编译器（SDCC/8051）时，第一个问题不是"参数怎么给"，而是
//! **"我们现在发出去的 C 里，有多少东西对方根本不认"**。靠人眼看示例回答不了这个问题：
//! `({…})` 只在该程序**恰好**有"值位置的 `if`/`match`"时才出现（`divmod` 一次都没有，
//! `blink` 有 1 次）—— 也就是说"哪个示例能编"根本不代表"生成器干净"。
//!
//! 所以把这个判断做成函数：输入生成的 C，输出**构造名 + 次数 + 首次出现的行号**。
//! 它只认字面形状（不做 C 语法分析），因此不会误判语义，但也**不是**"编译通过"的证明；
//! 它的用途是①进测试当回归护栏（数字变了就必须有人解释），②给方言表
//! [`crate::backend::CBackend::rejects`] 当输入。
//!
//! 与 `crates/zl/src/main.rs` 的分工：那边只管"把 C 写出去"，这里管"这 C 是什么形状"。

/// 一个 C 构造（审计的最小单位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// GNU 语句表达式 `({ … })`（`if`/`match` 表达式的实现方式）。
    StmtExpr,
    /// 复合字面量 `(u8[19]){…}`（数组字面量的实现方式）。
    CompoundLiteral,
    /// 内联汇编 `__asm__ volatile(…)`。
    InlineAsm,
    /// GNU 属性 `__attribute__((…))`。
    Attribute,
    /// 宿主专有头（`#include <stdio.h>`）—— 真机档不该出现。
    HostHeader,
    /// 64 位整数（8051 上很贵：`long long` 在 mcs51 手册里标"Incomplete"）。
    U64,
    /// 浮点（`f32` / `float` / `double`；8051 上是软件浮点）。
    Float,
}

impl Kind {
    /// 稳定名字（测试与文档表格用，别改）。
    pub fn name(self) -> &'static str {
        match self {
            Kind::StmtExpr => "stmt-expr",
            Kind::CompoundLiteral => "compound-literal",
            Kind::InlineAsm => "inline-asm",
            Kind::Attribute => "attribute",
            Kind::HostHeader => "host-header",
            Kind::U64 => "u64",
            Kind::Float => "float",
        }
    }

    /// 是不是 **GNU 扩展**（ISO C 里没有 ⇒ 只认 ISO 的编译器一定不认）。
    ///
    /// `compound-literal` 是 **C99** 的（不是 GNU 扩展），`u64`/`float` 是标准类型 ——
    /// 它们不在这条判据里，但不代表 SDCC 一定收（见 docs/15 §S66.3 的"待实测"清单）。
    pub fn gnu_only(self) -> bool {
        match self {
            Kind::StmtExpr | Kind::InlineAsm | Kind::Attribute => true,
            Kind::CompoundLiteral | Kind::HostHeader | Kind::U64 | Kind::Float => false,
        }
    }

    /// 出处/说明（进文档时直接抄）。
    pub fn note(self) -> &'static str {
        match self {
            Kind::StmtExpr => "GNU 扩展；SDCC 手册无此语法（§3.1 p.25 以 ISO C 为口径）",
            Kind::CompoundLiteral => {
                "C99 特性（SDCC 手册未单列，§3.1.3 p.27 声称支持 C99；`__code` 数组字面量还要另说）"
            }
            Kind::InlineAsm => "GNU 扩展；SDCC 是 __asm / _asm 另写一套",
            Kind::Attribute => "GNU 扩展；SDCC 有自己的 __attribute__ 子集（§3.1.5 p.27）",
            Kind::HostHeader => "宿主档专有；真机档不该出现 <stdio.h>",
            Kind::U64 => "mcs51 的 long long 64 位但手册标 Incomplete（§1.2 p.8）",
            Kind::Float => "8051 无 FPU，浮点是运行库",
        }
    }
}

/// 一种构造在**一份 C 源**里的统计。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Construct {
    /// 构造种类。
    pub kind: Kind,
    /// 出现次数。
    pub count: usize,
    /// 首次出现的行号（1 起）。
    pub first_line: usize,
}

/// 审计一份生成的 C 源。
///
/// 返回顺序固定（按 [`Kind`] 的声明序），且**只返回出现过的构造** ——
/// 于是"某构造消失了"这件事在测试里是一个长度变化，不会被空行淹没。
pub fn audit(src: &str) -> Vec<Construct> {
    let mut out = Vec::new();
    for kind in [
        Kind::StmtExpr,
        Kind::CompoundLiteral,
        Kind::InlineAsm,
        Kind::Attribute,
        Kind::HostHeader,
        Kind::U64,
        Kind::Float,
    ] {
        let hits = hits(src, kind);
        if !hits.is_empty() {
            out.push(Construct {
                kind,
                count: hits.len(),
                first_line: hits[0],
            });
        }
    }
    out
}

/// 一种构造在源里的行号列表（内部用；`Vec<usize>` 而不是计数，是为了同时给出首次行号）。
fn hits(src: &str, kind: Kind) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, line) in src.lines().enumerate() {
        let n = match kind {
            // 语句表达式：`({`（生成器写出来就是紧挨着的两个字符；`(` 与 `{` 之间不留空格）。
            Kind::StmtExpr => line.matches("({").count(),
            // 复合字面量：`(u8[19]){…}` / `(Kind){ .tag = 0 }`。
            //
            // 判据是 **`)` 与 `{` 紧挨着**（`){`）：生成器发复合字面量时不写空格，而控制流的
            // `if (x) {` / `for (…) {` / `switch (x) {` 一律有空格。
            // 以前这里认的是 `]){`，把"数组形参 + 函数体花括号"（`u8 v_xs[2]) {`）也算进去了
            // —— 实测把 `str-demo` 的 58 处错数成 15 处，**少数了**，方向正好反了。
            Kind::CompoundLiteral => line.matches("){").count(),
            // 内联汇编：`__asm__` / `__asm` / `asm volatile`（我们只用前两种）。
            Kind::InlineAsm => count_tokens(line, &["__asm__", "__asm", "asm volatile"]),
            // 属性：`__attribute__`。
            Kind::Attribute => line.matches("__attribute__").count(),
            // 宿主专有头：`#include <stdio.h>`（生成器只在这一处用 stdio）。
            Kind::HostHeader => count_tokens(line, &["<stdio.h>"]),
            // 64 位整数：按**标识符词**数，避免 `u64x` 这种误命中。
            Kind::U64 => count_ident(line, "u64"),
            // 浮点。
            Kind::Float => {
                count_ident(line, "f32") + count_ident(line, "float") + count_ident(line, "double")
            }
        };
        for _ in 0..n {
            out.push(i + 1);
        }
    }
    out
}

/// 字面量出现次数（不去重）。
fn count_tokens(line: &str, pats: &[&str]) -> usize {
    pats.iter().map(|p| line.matches(p).count()).sum()
}

/// **标识符**出现次数：前后都不能是标识符字符（`u64` 命中 `u64 x`、`(u64)1u`，不命中 `u64x`）。
fn count_ident(line: &str, name: &str) -> usize {
    let b = line.as_bytes();
    let mut i = 0;
    let mut n = 0;
    while let Some(pos) = line[i..].find(name) {
        let start = i + pos;
        let end = start + name.len();
        let before_ok = start == 0 || !is_ident_byte(b[start - 1]);
        let after_ok = end >= b.len() || !is_ident_byte(b[end]);
        if before_ok && after_ok {
            n += 1;
        }
        i = start + name.len();
        if i >= b.len() {
            break;
        }
    }
    n
}

fn is_ident_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_source_has_no_construct() {
        assert!(audit("").is_empty());
        assert!(audit("int main(void) { return 0; }\n").is_empty());
    }

    #[test]
    fn counts_stmt_expr_and_reports_first_line() {
        let src =
            "/* 头 */\nvoid f(void) {\n  x = ({ u8 t = 0; t; });\n  y = ({ u8 t = 1; t; });\n}\n";
        let a = audit(src);
        let s = a
            .iter()
            .find(|c| c.kind == Kind::StmtExpr)
            .expect("要有语句表达式");
        assert_eq!((s.count, s.first_line), (2, 3));
    }

    /// 复合字面量只认 `){`：数组形参后面的函数体花括号（`u8 v_xs[2]) {`）**不算**。
    #[test]
    fn counts_compound_literal_but_not_array_parameter() {
        let src = "  buf = (u8[19]){1u, 2u};\n  v = (Kind){ .tag = 0 };\n\
                   static u8 f(u8 v_xs[2]) {\n  return 0;\n}\n";
        let a = audit(src);
        let c = a
            .iter()
            .find(|c| c.kind == Kind::CompoundLiteral)
            .expect("要有复合字面量");
        assert_eq!((c.count, c.first_line), (2, 1));
    }

    #[test]
    fn u64_hit_needs_identifier_boundaries() {
        assert_eq!(count_ident("u64 x; (u64)1u;", "u64"), 2);
        assert_eq!(count_ident("u64x; my_u64;", "u64"), 0);
    }

    #[test]
    fn host_header_is_flagged_but_not_gnu_only() {
        let a = audit("#include <stdio.h>\nprintf(\"x\");\n");
        let h = a
            .iter()
            .find(|c| c.kind == Kind::HostHeader)
            .expect("要有 host-header");
        assert_eq!(h.count, 1);
        assert!(!Kind::HostHeader.gnu_only());
        assert!(Kind::StmtExpr.gnu_only());
    }

    #[test]
    fn audit_order_is_fixed() {
        let src = "({ 1; });\n__attribute__((used)) void f(void);\n__asm__ volatile(\"nop\");\n";
        let names: Vec<&str> = audit(src).iter().map(|c| c.kind.name()).collect();
        assert_eq!(names, vec!["stmt-expr", "inline-asm", "attribute"]);
    }
}
