//! zl-syntax —— 词法 + 错误恢复递归下降 → CST。
//!
//! 设计依据：[`spec/grammar.ebnf`](../../spec/grammar.ebnf) ｜ [`spec/syntax.md`](../../spec/syntax.md)
//! ｜ [`docs/02-总体架构与工程结构.md`](../../docs/02-总体架构与工程结构.md)（crate 分层）
//!
//! 分层约定：本 crate **只依赖 `zl-text`**。词法与语法错误以 [`SyntaxError`]（码 + 位置 + 占位符）
//! 表达，由 `zl-hir` 或 LSP 转成 `zl-diag` 的 `Diagnostic`，因此语法层不关心渲染与语言。
//!
//! 当前状态：**词法与解析器均已完成**（P0）。解析器按 `grammar.ebnf` 做错误恢复递归下降，
//! 产出无损 CST；两条不变式（无损、必然前进）由测试守住。

use zl_text::Span;

pub mod cst;
pub mod kinds;
pub mod lexer;
pub mod parser;

pub use cst::{Cst, Element, NodeId};
pub use kinds::SyntaxKind;
pub use lexer::{Lexed, Token, lex};
pub use parser::{Parse, parse};

/// 解析整数字面量的**唯一实现**：返回（值, 后缀）。
///
/// 为什么在**语法层**：`0x`/`0b` 前缀与 `_` 分隔符、以及 `u16`/`i32` 这类后缀都是
/// **词法**事实，而 HIR（定型）与 MIR（取值）都要用它。以前两边各写一份，行为还不一样：
/// MIR 那份跳过进制前缀（正确），HIR 那份从位置 0 找第一个字母 —— `0xFFFFu16` 被拆成
/// `"0"` + `"xFFFFu16"`，于是**后缀认不出来、值算成 0**（十六进制字面量在表达式位置
/// 一旦上下文类型偏窄就被静默截断，`0x123456789ABu64` 在只收 u32 的位置算成 0x456789AB）。
/// 同一个东西写两处就会漂移 —— 这里收敛成一处。
///
/// 规则：先按前缀定基数，其后**只吃该进制的数字与 `_`**，第一个非数字字符起算后缀。
pub fn parse_int_literal(text: &str) -> (Option<i128>, Option<&str>) {
    let (radix, prefix_len) = if text.starts_with("0x") || text.starts_with("0X") {
        (16u32, 2usize)
    } else if text.starts_with("0b") || text.starts_with("0B") {
        (2u32, 2usize)
    } else {
        (10u32, 0usize)
    };
    let mut end = prefix_len;
    for (i, c) in text.char_indices() {
        if i < prefix_len {
            continue;
        }
        if c == '_' || c.is_digit(radix) {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    let body = &text[..end];
    let suffix = if end < text.len() {
        Some(&text[end..])
    } else {
        None
    };
    let digits: String = body[prefix_len..].chars().filter(|c| *c != '_').collect();
    (i128::from_str_radix(&digits, radix).ok(), suffix)
}

/// 一条词法/语法错误：错误码 + 位置 + 占位符实参 + 说明。
///
/// 之所以不直接产出 `zl-diag::Diagnostic`，是为了保持「语法层不依赖诊断呈现」的分层。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError {
    /// 错误码（见 `spec/diagnostics.json`）。
    pub code: &'static str,
    /// 位置。
    pub span: Span,
    /// 占位符实参（填充消息模板）。
    pub args: Vec<(&'static str, String)>,
    /// 附加说明。
    pub notes: Vec<String>,
}

impl SyntaxError {
    /// 用码与位置构造。
    pub fn new(code: &'static str, span: Span) -> Self {
        Self {
            code,
            span,
            args: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// 填充一个占位符。
    pub fn arg(mut self, key: &'static str, value: impl Into<String>) -> Self {
        self.args.push((key, value.into()));
        self
    }

    /// 追加一条说明。
    pub fn note(mut self, text: impl Into<String>) -> Self {
        self.notes.push(text.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zl_text::FileId;

    fn kinds(src: &str) -> Vec<SyntaxKind> {
        lex(FileId(0), src)
            .non_trivia()
            .map(|t| t.kind)
            .filter(|k| *k != Eof)
            .collect()
    }

    fn codes(src: &str) -> Vec<&'static str> {
        lex(FileId(0), src).errors.iter().map(|e| e.code).collect()
    }

    use SyntaxKind::*;

    /// **`on` 事件声明不能被上一个 `periph` 吞掉**（task-136 回归）：
    /// 语法没有分号 ⇒ periph 的可选 `on` 子句只在**同一行**成立；换行后的顶层
    /// `on <periph>.<event> { … }` 必须是独立的 `EventDecl`（以前会被当作 periph 的
    /// `on` 目标 + body，导致 HIR 报"绑两根引脚"/跨包别名 E2001）。
    #[test]
    fn event_decl_after_periph_is_not_swallowed_by_periph() {
        let src = "state S = { x: u16 = 0 }\n\n\
                   periph bus: Can(bitrate = 500_000)\n\n\
                   on bus.frame {\n}\n";
        let p = parse(FileId(0), src);
        assert!(p.errors.is_empty(), "{:?}", p.errors);
        let root = p.cst.root();
        let kinds: Vec<SyntaxKind> = p.cst.node_children(root).map(|n| p.cst.kind(n)).collect();
        assert_eq!(
            kinds,
            vec![StateDecl, PeriphDecl, EventDecl],
            "顶层结构应是 state / periph / on 事件三个独立项（实际 {kinds:?}）"
        );
        // periph 内部不能有 `on` 目标（KwOn token / 额外 NameRef）
        let periph = p
            .cst
            .node_children(root)
            .find(|n| p.cst.kind(*n) == PeriphDecl)
            .expect("PeriphDecl");
        let has_on = p.cst.token_children(periph).any(|t| t.kind == KwOn);
        assert!(!has_on, "periph 声明里不该有 `on` 子句");
        // 事件声明存在且形状完整（`on` + NameRef + Block）
        let event = p
            .cst
            .node_children(root)
            .find(|n| p.cst.kind(*n) == EventDecl)
            .expect("EventDecl");
        assert!(
            p.cst.child_of_kind(event, Block).is_some(),
            "事件体 Block 应在事件声明内"
        );
    }

    #[test]
    fn spec_pair_1_duration_vs_two_tokens() {
        // spec/syntax.md §8 第 1 行
        assert_eq!(kinds("100ms"), vec![Duration]);
        assert_eq!(kinds("100 ms"), vec![Int, Ident]);
        assert!(codes("100 ms").is_empty()); // 词法层无错；这是语法层的 E1000
    }

    #[test]
    fn spec_pair_2_digit_separators() {
        // §8 第 2 行
        assert_eq!(kinds("1_000"), vec![Int]);
        assert!(codes("1_000").is_empty());
        assert_eq!(kinds("_1000"), vec![Ident]); // `_` 是标识符起始字符
        assert_eq!(codes("1000_"), vec!["E1002"]);
        assert_eq!(codes("1__0"), vec!["E1002"]);
        assert_eq!(kinds("0xFFu32"), vec![Int]);
        assert_eq!(kinds("0b1010_1010"), vec![Int]);
    }

    #[test]
    fn spec_pair_3_time_unit_vs_unknown_suffix() {
        // §8 第 3 行
        assert_eq!(kinds("1s"), vec![Duration]);
        assert_eq!(codes("1apple"), vec!["E1003"]);
        assert_eq!(kinds("1apple"), vec![Error]);
        assert_eq!(kinds("2s 500ns 10us"), vec![Duration, Duration, Duration]);
    }

    #[test]
    fn spec_pair_10_and_11_strings_and_comments() {
        // §8 第 10、11 行
        assert_eq!(kinds(r#""AT\r\n""#), vec![Str]);
        assert!(codes(r#""AT\r\n""#).is_empty());
        assert_eq!(codes(r#""AT\q""#), vec!["E1005"]);
        assert_eq!(codes("\"abc"), vec!["E1000"]); // 未闭合
        // 注释是 trivia：整段嵌套注释应只产生一个 BlockComment
        let nested = lex(FileId(0), "/* a /* b */ c */");
        let comments: Vec<Token> = nested
            .tokens
            .iter()
            .copied()
            .filter(|t| t.kind == BlockComment)
            .collect();
        assert_eq!(comments.len(), 1);
        assert_eq!(comments[0].text("/* a /* b */ c */"), "/* a /* b */ c */");
        assert!(nested.errors.is_empty());
        assert!(kinds("/* a /* b */ c */").is_empty()); // trivia 不进入语法层
        assert_eq!(codes("/* a /* b */"), vec!["E1001"]);
        // 注释与空白都是 trivia，不进入语法层
        assert!(kinds(" // x\n state").contains(&KwState));
    }

    #[test]
    fn spec_pair_15_floats() {
        // §8 第 15 行
        assert_eq!(kinds("87.5"), vec![Float]);
        assert_eq!(kinds("1.0e-3"), vec![Float]);
        assert_eq!(kinds("2.5f32"), vec![Float]);
        assert!(codes("87.5").is_empty());
        // 小数点两侧都必须有数字 → 不是浮点字面量
        assert_eq!(kinds("1."), vec![Int, Dot]);
        assert_eq!(kinds(".5"), vec![Dot, Int]);
    }

    #[test]
    fn malformed_numbers_are_reported_once() {
        assert_eq!(codes("0x"), vec!["E1000"]); // 基数前缀后没有数字
        assert_eq!(codes("0b"), vec!["E1000"]);
        assert_eq!(codes("1.5ms"), vec!["E1000"]); // 时间字面量必须是整数
        assert!(codes("0xFF").is_empty());
        assert!(codes("0b1010").is_empty());
    }

    #[test]
    fn keywords_vs_contextual_keywords() {
        // 保留字
        assert_eq!(
            kinds("state type const let fn periph pin import on test"),
            vec![
                KwState, KwType, KwConst, KwLet, KwFn, KwPeriph, KwPin, KwImport, KwOn, KwTest
            ]
        );
        // 上下文关键字按规范**不是保留字** → Ident
        for w in [
            "in",
            "inout",
            "hard",
            "queue",
            "budget",
            "bind",
            "invariant",
            "static",
            "stall",
        ] {
            assert_eq!(kinds(w), vec![Ident], "{w} 应作为标识符");
        }
        assert_eq!(kinds("as"), vec![KwAs]);
        assert_eq!(
            kinds("true false not and or xor"),
            vec![KwTrue, KwFalse, KwNot, KwAnd, KwOr, KwXor]
        );
    }

    /// 记录类型的字段访问不应产生任何解析错误（`p.x` 是普通成员访问）
    #[test]
    fn record_field_access_parses_cleanly() {
        let src = "type P = { x: i16 }\nfn g(p: P) -> i16 {\n  p.x\n}\n";
        let lexed = lex(FileId(0), src);
        assert!(lexed.errors.is_empty(), "词法错误：{:?}", lexed.errors);
        let p = parse(FileId(0), src);
        assert!(p.errors.is_empty(), "语法错误：{:?}", p.errors);
    }

    #[test]
    fn overflow_operators_and_arrows() {
        assert_eq!(
            kinds("+ - * / % +% -% *% +| -| *| +? -? *?"),
            vec![
                Plus, Minus, Star, Slash, Percent, PlusWrap, MinusWrap, StarWrap, PlusSat,
                MinusSat, StarSat, PlusChk, MinusChk, StarChk
            ]
        );
        assert_eq!(
            kinds("-> => = == != < <= << > >= >> |"),
            vec![
                Arrow, FatArrow, Eq, EqEq, NotEq, Lt, LtEq, Shl, Gt, GtEq, Shr, Pipe
            ]
        );
    }

    #[test]
    fn unknown_character_is_reported_once_with_note() {
        let lexed = lex(FileId(0), "let x = @");
        assert_eq!(lexed.errors.len(), 1);
        assert_eq!(lexed.errors[0].code, "E1000");
        assert!(lexed.errors[0].notes[0].contains("无法识别的字符"));
        assert!(lexed.non_trivia().any(|t| t.kind == Error));
    }

    #[test]
    fn cjk_outside_strings_does_not_panic() {
        let src = "// 中文注释\nlet 中文 = 1\n";
        let lexed = lex(FileId(0), src);
        // 注释与 CJK 标识符都不应 panic；CJK 不在标识符字符集内 → 报错但不崩
        assert!(!lexed.tokens.is_empty());
        assert!(
            lexed
                .tokens
                .iter()
                .all(|t| src.is_char_boundary(t.start as usize))
        );
    }

    #[test]
    fn realistic_snippet_lexes_cleanly() {
        let src = r#"
import "st/stm32f103c8t6" as chip

type Phase = Red | Green | Yellow

state StreetLight = {
  phase: Phase = Red
  lux: u16 = 0
} invariant phase != Green or lux >= 30

pub const THRESHOLD: u16 = 30

periph lamp: Pwm(hz = 1_000) on board.pwm1

every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  lamp.set(if state.phase == Green { 100 } else { 0 })
}

on stall(state.phase, 5s) { state.phase = Red }
"#;
        let lexed = lex(FileId(0), src);
        assert!(lexed.errors.is_empty(), "意外错误：{:?}", lexed.errors);
        let ks: Vec<SyntaxKind> = lexed.non_trivia().map(|t| t.kind).collect();
        assert!(ks.contains(&KwImport));
        assert!(ks.contains(&KwPeriph));
        assert!(ks.contains(&KwEvery));
        assert!(ks.contains(&KwOn));
        assert!(ks.contains(&Duration)); // 100ms / 5s
        assert!(ks.contains(&Pipe)); // 联合类型
        assert_eq!(ks.last(), Some(&Eof));
        // token 之间无缝隙、无重叠（无损覆盖）
        let all: Vec<Token> = lexed.tokens.clone();
        for w in all.windows(2) {
            assert_eq!(w[0].end, w[1].start, "token 之间存在缝隙或重叠");
        }
        assert_eq!(all[0].start, 0);
        assert_eq!(all.last().unwrap().end as usize, src.len());
    }

    #[test]
    fn newline_between_tokens_is_detectable() {
        let src = "let a = 1\nlet b = 2";
        let lexed = lex(FileId(0), src);
        let toks: Vec<Token> = lexed.non_trivia().collect();
        // 找到 `1` 与 `let` 之间
        let one = toks.iter().position(|t| t.kind == Int).unwrap();
        assert!(lexed.has_newline_between(src, toks[one].end, toks[one + 1].start));
        assert!(!lexed.has_newline_between(src, toks[0].end, toks[1].start));
    }

    // ── 解析器 ──────────────────────────────────────────────────────────

    fn parse_src(src: &str) -> Parse {
        parse(FileId(0), src)
    }

    fn item_kinds(p: &Parse) -> Vec<SyntaxKind> {
        p.cst
            .node_children(p.cst.root())
            .map(|n| p.cst.kind(n))
            .collect()
    }

    /// 无损性：非 trivia token 在树中恰好出现一次且顺序与源码一致。
    fn assert_lossless(p: &Parse) {
        let expected: Vec<u32> = p
            .lexed
            .tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.is_trivia())
            .map(|(i, _)| i as u32)
            .collect();
        assert_eq!(
            p.cst.significant_token_indices(),
            expected,
            "CST 未无损覆盖非 trivia token"
        );
    }

    const APP: &str = r#"// 应用：src/sensor.zl
import "st/stm32f103c8t6" as chip
import "zhul/bluepill"  as board

type Phase   = Red | Green | Yellow
type Reading = Lux(u16) | NoData

state StreetLight = {
  phase: Phase = Red
  lux: u16 = 0
  presses: u16 = 0
  line: u8[80] = 0
} invariant phase != Green or lux >= 30

pub const THRESHOLD: u16 = 30

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1
periph console: Uart(baud = 115_200, parity = None) on board.usart1 {
  rx: Ring(512)
  tx: Queue(256)
  rx_overflow = "drop_oldest"
}

fn decide(lux: u16) -> Phase {
  if lux < THRESHOLD { Yellow } else { Red }
}

every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  state.phase = decide(state.lux)
  led.set(state.phase == Green)
  lamp.set(if state.phase == Green { 100 } else { 0 })
}

on console.rx_line(max = 80) {
  let n = console.take_line(inout state.line)
  assert n <= 80
}

on stall(state.phase, 5s) { state.phase = Red }

interrupt EXTI0 priority 2 {
  critical {
    state.presses = state.presses +% 1
  }
}

test "夜间自动开灯" {
  bind led = FakeGpio()
  bind sun = FakeAnalog(series = [120, 25, 5])
  step(10ms)
  assert led.last_write() == true
}
"#;

    const BOARD: &str = r#"pub periph led1: Gpio.Output      on chip.pc13
pub pin    pa5  = Gpio.Output
pub const  clock: ClockConfig = ClockConfig(source = "hse", hz = 8_000_000, pll = 9)
"#;

    /// **双引脚的元组写法**（task-63）：`on (a, b)` 解析成 `PinTuple`（两个 `NameRef`）；
    /// 单路径写法保持旧 CST 形状（无 `PinTuple`）；`on (a)` 缺第二根脚 ⇒ 语法错误 `E1000`。
    #[test]
    fn periph_on_accepts_pin_tuple() {
        // 元组写法：`PwmPair(hz=…, dead_time_ns=…) on (chip.gpio4, chip.gpio5)`
        let src =
            "periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio5)\n";
        let p = parse_src(src);
        assert!(p.is_ok(), "元组写法应当能解析：{:?}", p.errors);
        let decl = p
            .cst
            .descendants(p.cst.root())
            .into_iter()
            .find(|n| p.cst.kind(*n) == PeriphDecl)
            .expect("应有 periph 声明");
        let tuples: Vec<NodeId> = p
            .cst
            .node_children(decl)
            .filter(|n| p.cst.kind(*n) == PinTuple)
            .collect();
        assert_eq!(tuples.len(), 1, "应有一个 PinTuple 节点");
        let names: Vec<&str> = p
            .cst
            .node_children(tuples[0])
            .filter(|n| p.cst.kind(*n) == NameRef)
            .flat_map(|n| {
                p.cst
                    .token_children(n)
                    .filter(|t| t.kind == Ident)
                    .map(move |t| t.text(src))
            })
            .collect();
        assert_eq!(names, vec!["chip", "gpio4", "chip", "gpio5"], "{names:?}");

        // 旧写法（单路径 + 体内 pin_b）：**CST 形状不变**（没有 PinTuple 节点）
        let old = "periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n";
        let q = parse_src(old);
        assert!(q.is_ok(), "旧写法应当能解析：{:?}", q.errors);
        assert!(
            !q.cst
                .descendants(q.cst.root())
                .into_iter()
                .any(|n| q.cst.kind(n) == PinTuple),
            "旧写法不该出现 PinTuple"
        );

        // 元组必须两根脚：`on (a)` 在解析期就报 E1000（不许 HIR 拿到半截元组再猜）
        let bad = parse_src("periph drv: PwmPair(hz = 20_000) on (chip.gpio4)\n");
        assert!(!bad.is_ok(), "`on (a)` 应当报语法错误");
        assert!(
            bad.errors.iter().any(|e| e.code == "E1000"),
            "应是 E1000：{:?}",
            bad.errors
        );
    }

    /// **跨包 `bind` 左值**（task-50）：`bind board.led1 = FakeGpio()` 必须能解析
    ///（`bind` 从"只收单个名字"放宽到"名字或路径"）；单名的旧形状保持不变。
    #[test]
    fn bind_lhs_accepts_name_or_path() {
        // 单名：解析器仍然只放一个裸 `Ident` token（HIR/MIR 的既有读法不变）
        let single = parse_src("test \"t\" {\n  bind led = FakeGpio()\n}\n");
        assert!(single.is_ok(), "单名 bind 应当能解析：{:?}", single.errors);
        let one: Vec<NodeId> = single
            .cst
            .descendants(single.cst.root())
            .into_iter()
            .filter(|n| single.cst.kind(*n) == BindStmt)
            .collect();
        assert_eq!(one.len(), 1);
        let idents: Vec<&str> = single
            .cst
            .token_children(one[0])
            .filter(|t| t.kind == Ident)
            .map(|t| t.text("test \"t\" {\n  bind led = FakeGpio()\n}\n"))
            .collect();
        assert!(idents.contains(&"led"), "单名应是裸 Ident：{idents:?}");

        // 路径：`board.led1` 是一个 `NameRef` 节点（两段）
        let src = "test \"t\" {\n  bind board.led1 = FakeGpio()\n}\n";
        let path = parse_src(src);
        assert!(
            path.is_ok(),
            "跨包 bind 的路径左值应当能解析（以前 E1000）：{:?}",
            path.errors
        );
        let multi: Vec<NodeId> = path
            .cst
            .descendants(path.cst.root())
            .into_iter()
            .filter(|n| path.cst.kind(*n) == BindStmt)
            .collect();
        assert_eq!(multi.len(), 1);
        let refs: Vec<NodeId> = path
            .cst
            .node_children(multi[0])
            .filter(|n| path.cst.kind(*n) == NameRef)
            .collect();
        assert_eq!(refs.len(), 1, "路径左值应是一个 NameRef 节点");
        let names: Vec<&str> = path
            .cst
            .token_children(refs[0])
            .filter(|t| t.kind == Ident)
            .map(|t| t.text(src))
            .collect();
        assert_eq!(names, vec!["board", "led1"], "路径两段都要在 CST 里");
    }

    #[test]
    fn parses_application_example() {
        let p = parse_src(APP);
        assert!(p.is_ok(), "出现错误：{:?}", p.errors);
        let kinds = item_kinds(&p);
        assert_eq!(
            kinds,
            vec![
                ImportDecl,
                ImportDecl,
                TypeDecl,
                TypeDecl,
                StateDecl,
                ConstDecl,
                PeriphDecl,
                PeriphDecl,
                PeriphDecl,
                PeriphDecl,
                FnDecl,
                EveryTask,
                EventDecl,
                EventDecl,
                InterruptDecl,
                TestDecl
            ]
        );
        assert_eq!(p.cst.kind(p.cst.root()), File);
        assert_lossless(&p);

        // 关键结构确实建成
        let ds = p.cst.descendants(p.cst.root());
        for want in [
            UnionType,
            RecordType,
            InvariantClause,
            PeriphBody,
            ChannelDecl,
            Setting,
            MatchExpr,
            MatchArm,
            IfExpr,
            CriticalStmt,
            BindStmt,
            ArrayLit,
            ArgList,
        ] {
            assert!(
                ds.iter().any(|n| p.cst.kind(*n) == want),
                "CST 中缺少 {want:?}"
            );
        }
        // `critical` 内含赋值语句
        let critical = ds
            .iter()
            .find(|n| p.cst.kind(**n) == CriticalStmt)
            .copied()
            .unwrap();
        assert!(
            p.cst
                .descendants(critical)
                .iter()
                .any(|n| p.cst.kind(*n) == AssignStmt)
        );
        // 联合类型有 3 个成员
        let union = ds
            .iter()
            .find(|n| p.cst.kind(**n) == UnionType)
            .copied()
            .unwrap();
        assert_eq!(p.cst.children_of_kind(union, PrimaryType).len(), 3);
    }

    #[test]
    fn parses_board_package_example() {
        let p = parse_src(BOARD);
        assert!(p.is_ok(), "出现错误：{:?}", p.errors);
        assert_eq!(item_kinds(&p), vec![PeriphDecl, PinDecl, ConstDecl]);
        assert_lossless(&p);
    }

    #[test]
    fn parse_error_recovery_keeps_later_items() {
        // 第 1 项坏掉，后面的项仍应被解析出来
        let src = "type = 1
type Good = A | B
fn f() { }
";
        let p = parse_src(src);
        assert!(!p.is_ok());
        assert!(p.errors.iter().any(|e| e.code == "E1000"));
        let kinds = item_kinds(&p);
        assert!(kinds.contains(&ErrorNode), "{kinds:?}");
        assert!(kinds.contains(&TypeDecl));
        assert!(kinds.contains(&FnDecl));
        assert_lossless(&p);
    }

    #[test]
    fn parse_never_loops_on_garbage() {
        for src in [
            "",
            "}",
            ")))",
            "let",
            "@@@",
            "fn",
            "state S = {",
            "if if if",
        ] {
            let p = parse_src(src);
            assert_lossless(&p); // 必然前进 + 无损
        }
    }

    #[test]
    fn spec_pair_1_missing_space_between_number_and_unit() {
        // `100 ms` 在词法上无错，但在语法上不是合法的 `every` 周期
        let p = parse_src("every 100 ms { }");
        assert!(p.errors.iter().any(|e| e.code == "E1000"), "{:?}", p.errors);
    }

    #[test]
    fn spec_pair_9_comparison_is_not_chainable() {
        let p = parse_src("fn f() { let x = a < b < c }");
        assert!(p.errors.iter().any(|e| e.code == "E1000"), "{:?}", p.errors);
        // 合法的单个比较没有错误
        let ok = parse_src("fn f() { let x = a < b }");
        assert!(ok.is_ok(), "{:?}", ok.errors);
    }

    #[test]
    fn spec_pair_15_float_then_dot_is_error() {
        let p = parse_src("fn f() { let x = 1. }");
        assert!(p.errors.iter().any(|e| e.code == "E1000"), "{:?}", p.errors);
        let ok = parse_src("fn f() { let x = 87.5 }");
        assert!(ok.is_ok(), "{:?}", ok.errors);
    }

    #[test]
    fn newline_ends_statement() {
        // 两行各一条语句，不应被解析成一条调用链
        let p = parse_src("fn f() {\n  g()\n  h()\n}");
        assert!(p.is_ok(), "{:?}", p.errors);
        let ds = p.cst.descendants(p.cst.root());
        let calls = ds.iter().filter(|n| p.cst.kind(**n) == CallExpr).count();
        assert_eq!(calls, 2, "换行必须结束语句");
    }

    /// 整数字面量解析：**进制前缀要先跳过**再找后缀。
    ///
    /// 回归的是"同一逻辑写两处、HIR 那份没跟上"那类漂移：`0xFFFFu16` 曾被拆成
    /// `"0"` + `"xFFFFu16"`（值 0、后缀认不出来）⇒ 上下文类型偏窄时静默截断。
    #[test]
    fn int_literals_parse_prefix_before_suffix() {
        assert_eq!(parse_int_literal("0xFFFF"), (Some(0xFFFF), None));
        assert_eq!(parse_int_literal("0xFFFFu16"), (Some(0xFFFF), Some("u16")));
        assert_eq!(
            parse_int_literal("0x0123_4567_89ABu64"),
            (Some(0x0123_4567_89AB), Some("u64"))
        );
        assert_eq!(parse_int_literal("0b1010u8"), (Some(0b1010), Some("u8")));
        assert_eq!(parse_int_literal("255u16"), (Some(255), Some("u16")));
        assert_eq!(parse_int_literal("1_000"), (Some(1000), None));
        // 非数字字符之后立即是后缀（没有数字的进制前缀不该 panic）
        assert_eq!(parse_int_literal("0x"), (None, None));
    }

    #[test]
    fn cst_dump_is_stable() {
        let p = parse_src("type T = A | B\n");
        let dump = p.cst.dump("type T = A | B\n");
        assert!(dump.starts_with("File\n"), "{dump}");
        for want in ["TypeDecl", "TypeExpr", "UnionType", "PrimaryType", "\"A\""] {
            assert!(dump.contains(want), "dump 缺少 {want}：{dump}");
        }
    }
}
