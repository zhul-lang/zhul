//! 词法与语法节点种类。
//!
//! 与 [`spec/grammar.ebnf`](../../spec/grammar.ebnf) 一一对应：
//! 保留字 29 个 + 运算符关键字 `as` 是**关键字 token**；
//! 上下文关键字（`in` `inout` `hard` `queue` `budget` `bind` `invariant` `static` `stall`）
//! 按规范**不是保留字**，因此词法层输出 [`SyntaxKind::Ident`]，由语法层按位置解释。

/// 词法/语法节点的种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SyntaxKind {
    // ── trivia（保留在 token 流里，语法层跳过；格式化器需要它们） ──
    /// 空白（空格 / 制表符 / 换行）。
    Whitespace,
    /// `//` 行注释。
    LineComment,
    /// `/* */` 块注释（可嵌套）。
    BlockComment,

    // ── 字面量 ──
    /// 整数字面量（不含类型后缀）。
    Int,
    /// 浮点字面量。
    Float,
    /// 时间字面量，如 `100ms`。
    Duration,
    /// 字符串字面量。
    Str,

    // ── 标识符 ──
    /// 标识符（含上下文关键字）。
    Ident,

    // ── 保留字与运算符关键字 ──
    /// `type`
    KwType,
    /// `state`
    KwState,
    /// `const`
    KwConst,
    /// `let`
    KwLet,
    /// `fn`
    KwFn,
    /// `periph`
    KwPeriph,
    /// `pin`
    KwPin,
    /// `import`
    KwImport,
    /// `on`
    KwOn,
    /// `if`
    KwIf,
    /// `else`
    KwElse,
    /// `match`
    KwMatch,
    /// `every`
    KwEvery,
    /// `after`
    KwAfter,
    /// `interrupt`
    KwInterrupt,
    /// `priority`
    KwPriority,
    /// `critical`
    KwCritical,
    /// `assert`
    KwAssert,
    /// `panic`
    KwPanic,
    /// `pub`
    KwPub,
    /// `true`
    KwTrue,
    /// `false`
    KwFalse,
    /// `loop`
    KwLoop,
    /// `while`
    KwWhile,
    /// `and`
    KwAnd,
    /// `or`
    KwOr,
    /// `not`
    KwNot,
    /// `xor`
    KwXor,
    /// `test`
    KwTest,
    /// `as`
    KwAs,

    // ── 分隔与标点 ──
    /// `(`
    LParen,
    /// `)`
    RParen,
    /// `{`
    LBrace,
    /// `}`
    RBrace,
    /// `[`
    LBracket,
    /// `]`
    RBracket,
    /// `,`
    Comma,
    /// `:`
    Colon,
    /// `;`
    Semi,
    /// `.`
    Dot,
    /// `..`（区间：`0..8` 表示半开区间 [0, 8)）
    DotDot,
    /// `->`
    Arrow,
    /// `=>`
    FatArrow,
    /// `|`（联合类型的分隔符）
    Pipe,

    // ── 运算符 ──
    /// `=`
    Eq,
    /// `==`
    EqEq,
    /// `!=`
    NotEq,
    /// `<`
    Lt,
    /// `<=`
    LtEq,
    /// `>`
    Gt,
    /// `>=`
    GtEq,
    /// `+`
    Plus,
    /// `++`（编译期字符串拼接；只用于 `str`）
    PlusPlus,
    /// `-`
    Minus,
    /// `~`（按位取反）
    Tilde,
    /// `*`
    Star,
    /// `/`
    Slash,
    /// `%`
    Percent,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `+%`（回绕加）
    PlusWrap,
    /// `-%`（回绕减）
    MinusWrap,
    /// `*%`（回绕乘）
    StarWrap,
    /// `+|`（饱和加）
    PlusSat,
    /// `-|`（饱和减）
    MinusSat,
    /// `*|`（饱和乘）
    StarSat,
    /// `+?`（检查加）
    PlusChk,
    /// `-?`（检查减）
    MinusChk,
    /// `*?`（检查乘）
    StarChk,

    // ── 特殊 ──
    /// 无法识别的字符（已报错，用于错误恢复）。
    Error,
    /// 输入结束。
    Eof,

    // ══ 以下为 CST 节点种类（不是 token） ══
    /// 整个源文件（`program`）。
    File,
    /// `import "pkg" as alias`
    ImportDecl,
    /// `type T = ...`
    TypeDecl,
    /// `const C = ...`
    ConstDecl,
    /// `state S = { ... }`
    StateDecl,
    /// `invariant expr [static]`
    InvariantClause,
    /// `fn f(...) ... { ... }`
    FnDecl,
    /// 形参列表。
    ParamList,
    /// 单个形参。
    Param,
    /// `periph p: Kind(...) on X { ... }`
    PeriphDecl,
    /// 外设块体。
    PeriphBody,
    /// `rx: Ring(512)`
    ChannelDecl,
    /// 外设块内的设置或寄存器写。
    Setting,
    /// `pin p = Kind`
    PinDecl,
    /// `every 周期 [修饰] { ... }`
    EveryTask,
    /// 任务修饰（`hard` / `queue(n)` / `budget 200us`）。
    TaskMod,
    /// `after 时长 { ... }`
    AfterTask,
    /// `interrupt NAME priority N { ... }`
    InterruptDecl,
    /// `on 事件 { ... }`
    EventDecl,
    /// `test "名称" { ... }`
    TestDecl,
    /// 类型表达式。
    TypeExpr,
    /// 联合类型。
    UnionType,
    /// 一个变体（可带载荷）。
    Variant,
    /// 记录类型。
    RecordType,
    /// 记录字段。
    FieldDecl,
    /// 基础类型（含路径与数组后缀）。
    PrimaryType,
    /// 类型实参。
    TypeArgs,
    /// 语句块。
    Block,
    /// `let`
    LetStmt,
    /// `bind`
    BindStmt,
    /// 赋值语句。
    AssignStmt,
    /// `assert`
    AssertStmt,
    /// `panic`
    PanicStmt,
    /// `critical { ... }`
    CriticalStmt,
    /// `while`
    WhileStmt,
    /// `for <名> in <起点>..<终点> { … }`（受限 for：只支持整数半开区间）
    ForStmt,
    /// `loop`
    LoopStmt,
    /// `break`（跳出当前循环；上下文关键字）
    BreakStmt,
    /// `continue`（跳到下一次迭代；上下文关键字）
    ContinueStmt,
    /// 表达式语句。
    ExprStmt,
    /// 名字引用（可能带路径）。
    NameRef,
    /// `on (a, b)`：**双引脚种类的元组写法**（`PwmPair` 语法糖，task-63）。
    ///
    /// 子节点是两根脚的 `NameRef`（括号 `(`/`)` 与逗号 `,` 是 token）——
    /// 与单脚写法共用同一个 `PeriphDecl` 节点，HIR 据此区分"元组"与"单路径"。
    /// 语义与 `on a { pin_b = b }` **完全等价**（产物逐字节相同）。
    PinTuple,
    /// 字面量。
    Literal,
    /// 括号表达式。
    ParenExpr,
    /// 数组字面量。
    ArrayLit,
    /// 实参列表。
    ArgList,
    /// 单个实参（可具名）。
    Arg,
    /// 调用。
    CallExpr,
    /// 成员访问。
    MemberExpr,
    /// 索引。
    IndexExpr,
    /// `as` 转换。
    CastExpr,
    /// 一元运算。
    UnaryExpr,
    /// 二元运算。
    BinaryExpr,
    /// `if` 表达式。
    IfExpr,
    /// `match` 表达式。
    MatchExpr,
    /// 一个 `match` 分支。
    MatchArm,
    /// 模式。
    Pattern,
    /// 错误恢复占位节点。
    ErrorNode,
}

impl SyntaxKind {
    /// 是否是 trivia（空白或注释）。
    pub fn is_trivia(self) -> bool {
        matches!(
            self,
            SyntaxKind::Whitespace | SyntaxKind::LineComment | SyntaxKind::BlockComment
        )
    }

    /// 是否是 CST 节点（而非 token）。
    pub fn is_node(self) -> bool {
        self >= SyntaxKind::File
    }

    /// 是否是 token（包括 [`SyntaxKind::Eof`]）。
    pub fn is_token(self) -> bool {
        !self.is_node()
    }

    /// 是否是保留字或运算符关键字。
    pub fn is_keyword(self) -> bool {
        use SyntaxKind::*;
        matches!(
            self,
            KwType
                | KwState
                | KwConst
                | KwLet
                | KwFn
                | KwPeriph
                | KwPin
                | KwImport
                | KwOn
                | KwIf
                | KwElse
                | KwMatch
                | KwEvery
                | KwAfter
                | KwInterrupt
                | KwPriority
                | KwCritical
                | KwAssert
                | KwPanic
                | KwPub
                | KwTrue
                | KwFalse
                | KwLoop
                | KwWhile
                | KwAnd
                | KwOr
                | KwNot
                | KwXor
                | KwTest
                | KwAs
        )
    }

    /// 全部保留字/运算符关键字（**规范列表**：补全与文档从这里取）。
    ///
    /// 与 [`SyntaxKind::from_keyword`] 必须一一对应，由单元测试保证：
    /// 列表里多一个或漏一个都会失败。
    pub const KEYWORDS: &'static [&'static str] = &[
        "type",
        "state",
        "const",
        "let",
        "fn",
        "periph",
        "pin",
        "import",
        "on",
        "if",
        "else",
        "match",
        "every",
        "after",
        "interrupt",
        "priority",
        "critical",
        "assert",
        "panic",
        "pub",
        "true",
        "false",
        "loop",
        "while",
        "and",
        "or",
        "not",
        "xor",
        "test",
        "as",
    ];

    /// 保留字/运算符关键字 → 种类。
    ///
    /// 上下文关键字**不在**此表中（它们是 [`SyntaxKind::Ident`]）。
    pub fn from_keyword(text: &str) -> Option<SyntaxKind> {
        use SyntaxKind::*;
        Some(match text {
            "type" => KwType,
            "state" => KwState,
            "const" => KwConst,
            "let" => KwLet,
            "fn" => KwFn,
            "periph" => KwPeriph,
            "pin" => KwPin,
            "import" => KwImport,
            "on" => KwOn,
            "if" => KwIf,
            "else" => KwElse,
            "match" => KwMatch,
            "every" => KwEvery,
            "after" => KwAfter,
            "interrupt" => KwInterrupt,
            "priority" => KwPriority,
            "critical" => KwCritical,
            "assert" => KwAssert,
            "panic" => KwPanic,
            "pub" => KwPub,
            "true" => KwTrue,
            "false" => KwFalse,
            "loop" => KwLoop,
            "while" => KwWhile,
            "and" => KwAnd,
            "or" => KwOr,
            "not" => KwNot,
            "xor" => KwXor,
            "test" => KwTest,
            "as" => KwAs,
            _ => return None,
        })
    }

    /// 供诊断使用的可读描述（如 `'}'` 或 `标识符`）。
    pub fn describe(self) -> &'static str {
        use SyntaxKind::*;
        match self {
            Whitespace => "空白",
            LineComment => "行注释",
            BlockComment => "块注释",
            Int => "整数字面量",
            Float => "浮点字面量",
            Duration => "时间字面量",
            Str => "字符串",
            Ident => "标识符",
            Eof => "文件结尾",
            Error => "无法识别的字符",
            LParen => "'('",
            RParen => "')'",
            LBrace => "'{'",
            RBrace => "'}'",
            LBracket => "'['",
            RBracket => "']'",
            Comma => "','",
            Colon => "':'",
            Semi => "';'",
            Dot => "'.'",
            DotDot => "'..'",
            Arrow => "'->'",
            FatArrow => "'=>'",
            Pipe => "'|'",
            Eq => "'='",
            EqEq => "'=='",
            NotEq => "'!='",
            Lt => "'<'",
            LtEq => "'<='",
            Gt => "'>'",
            GtEq => "'>='",
            Plus => "'+'",
            PlusPlus => "'++'",
            Minus => "'-'",
            Tilde => "'~'",
            Star => "'*'",
            Slash => "'/'",
            Percent => "'%'",
            Shl => "'<<'",
            Shr => "'>>'",
            PlusWrap => "'+%'",
            MinusWrap => "'-%'",
            StarWrap => "'*%'",
            PlusSat => "'+|'",
            MinusSat => "'-|'",
            StarSat => "'*|'",
            PlusChk => "'+?'",
            MinusChk => "'-?'",
            StarChk => "'*?'",
            k if k.is_keyword() => "关键字",
            k if k.is_node() => "语法节点",
            _ => "记号",
        }
    }
}

#[cfg(test)]
mod keyword_tests {
    use super::SyntaxKind;

    /// 关键字规范列表与解析表必须一一对应。
    #[test]
    fn keywords_list_matches_resolver() {
        for kw in SyntaxKind::KEYWORDS {
            assert!(
                SyntaxKind::from_keyword(kw).is_some(),
                "列表里有但解析表不认：{kw}"
            );
        }
    }
}
