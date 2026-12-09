//! 错误恢复递归下降解析器：token 流 → CST。
//!
//! 文法来源：[`spec/grammar.ebnf`](../../spec/grammar.ebnf)；歧义规则见
//! [`spec/syntax.md`](../../spec/syntax.md)§7。
//!
//! 两条不变式（有测试守着）：
//! 1. **无损**：每个非 trivia token 在树中恰好出现一次，且顺序与源码一致。
//! 2. **必然前进**：任何输入下解析都会推进，不会死循环（顶层循环有进度检查）。

use zl_text::{FileId, Span};

use crate::SyntaxError;
use crate::cst::{Cst, Element, NodeData, NodeId};
use crate::kinds::SyntaxKind::{self, *};
use crate::lexer::{Lexed, Token, lex};

/// 解析结果：词法产物、CST、全部错误（词法 + 语法，按位置排序）。
#[derive(Debug, Clone)]
pub struct Parse {
    /// 词法产物（含全部 token 与词法错误）。
    pub lexed: Lexed,
    /// 具体语法树。
    pub cst: Cst,
    /// 全部错误（按位置排序）。
    pub errors: Vec<SyntaxError>,
}

impl Parse {
    /// 是否没有错误。
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// 解析一个源文件。
pub fn parse(file: FileId, src: &str) -> Parse {
    let lexed = lex(file, src);
    let (nodes, root, mut syntax_errors) = {
        let mut p = Parser::new(file, src, &lexed);
        let root = p.file();
        (p.nodes, root, p.errors)
    };
    let mut errors = lexed.errors.clone();
    errors.append(&mut syntax_errors);
    errors.sort_by_key(|e| (e.span.start, e.span.end));
    let cst = Cst::new(nodes, lexed.tokens.clone(), root);
    Parse { lexed, cst, errors }
}

const CMP_OPS: &[SyntaxKind] = &[EqEq, NotEq, Lt, LtEq, Gt, GtEq];
const ADD_OPS: &[SyntaxKind] = &[
    Plus, PlusPlus, Minus, PlusWrap, MinusWrap, PlusSat, MinusSat, PlusChk, MinusChk,
];
const MUL_OPS: &[SyntaxKind] = &[Star, Slash, Percent, StarWrap, StarSat, StarChk];
const SHIFT_OPS: &[SyntaxKind] = &[Shl, Shr];

/// 能否开始一个顶层项。
fn is_item_start(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        KwImport
            | KwPub
            | KwType
            | KwConst
            | KwState
            | KwFn
            | KwPeriph
            | KwPin
            | KwEvery
            | KwAfter
            | KwInterrupt
            | KwOn
            | KwTest
    )
}

struct Parser<'a> {
    file: FileId,
    src: &'a str,
    tokens: &'a [Token],
    /// 非 trivia token 在 `tokens` 中的下标。
    sig: Vec<usize>,
    /// 在 `sig` 中的位置。
    pos: usize,
    nodes: Vec<NodeData>,
    errors: Vec<SyntaxError>,
    /// 错误抑制：同一条语句/项内只报第一个错，避免级联噪声。
    panic_mode: bool,
}

impl<'a> Parser<'a> {
    fn new(file: FileId, src: &'a str, lexed: &'a Lexed) -> Self {
        let sig = lexed
            .tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.is_trivia())
            .map(|(i, _)| i)
            .collect();
        Self {
            file,
            src,
            tokens: &lexed.tokens,
            sig,
            pos: 0,
            nodes: Vec::new(),
            errors: Vec::new(),
            panic_mode: false,
        }
    }

    // ── 游标 ────────────────────────────────────────────────────────────

    fn cur(&self) -> SyntaxKind {
        self.nth(0)
    }

    fn nth(&self, n: usize) -> SyntaxKind {
        self.sig
            .get(self.pos + n)
            .map(|i| self.tokens[*i].kind)
            .unwrap_or(Eof)
    }

    fn cur_token(&self) -> Option<Token> {
        self.sig.get(self.pos).map(|i| self.tokens[*i])
    }

    fn cur_text(&self) -> &'a str {
        self.cur_token().map(|t| t.text(self.src)).unwrap_or("")
    }

    fn cur_start(&self) -> u32 {
        self.cur_token()
            .map(|t| t.start)
            .unwrap_or(self.src.len() as u32)
    }

    fn cur_end(&self) -> u32 {
        self.cur_token()
            .map(|t| t.end)
            .unwrap_or(self.src.len() as u32)
    }

    fn at(&self, kind: SyntaxKind) -> bool {
        self.cur() == kind
    }

    fn at_eof(&self) -> bool {
        self.at(Eof)
    }

    /// 能否作为路径的起点：标识符，或内建单例 `state`（它是保留字）。
    fn at_path_start(&self) -> bool {
        matches!(self.cur(), Ident | KwState)
    }

    /// 当前 token 之前是否隔着换行（用于「换行结束语句」规则）。
    fn newline_before(&self) -> bool {
        if self.pos == 0 {
            return false;
        }
        let (Some(prev), Some(cur)) = (
            self.sig.get(self.pos - 1).map(|i| self.tokens[*i]),
            self.cur_token(),
        ) else {
            return false;
        };
        self.src[prev.end as usize..cur.start as usize].contains('\n')
    }

    // ── 消费 ────────────────────────────────────────────────────────────

    /// 消费当前 token，返回它在 `tokens` 中的下标（调用方必须把它放进某个节点）。
    fn bump(&mut self) -> Option<u32> {
        let i = *self.sig.get(self.pos)?;
        self.pos += 1;
        Some(i as u32)
    }

    fn bump_element(&mut self) -> Option<Element> {
        self.bump().map(Element::Token)
    }

    /// 若当前是 `kind` 则消费。
    fn eat(&mut self, kind: SyntaxKind) -> Option<Element> {
        if self.at(kind) {
            self.bump_element()
        } else {
            None
        }
    }

    /// 期待 `kind`：匹配则消费并返回元素，否则报错（不消费）。
    fn expect(&mut self, kind: SyntaxKind) -> Option<Element> {
        if let Some(e) = self.eat(kind) {
            Some(e)
        } else {
            self.error_expected(kind);
            None
        }
    }

    /// 当前记号是不是**保留字**（不是标识符、也不是上下文关键字）。
    ///
    /// 上下文关键字（`in`/`inout`/`hard`/`bind`/`for`/`break`/…）走的是 `Ident`，
    /// 所以这里只认真正的关键字表。
    fn reserved_word_here(&self) -> bool {
        // 用**关键字表**判定：`from_keyword` 认得的才是保留字
        // （上下文关键字走 `Ident`，不在表里，于是不会被误判）。
        SyntaxKind::from_keyword(self.cur_text()).is_some()
    }

    fn error_expected(&mut self, kind: SyntaxKind) {
        if self.panic_mode {
            return; // 已经报过，沉默以保持诊断可读
        }
        self.panic_mode = true;
        let span = Span::new(self.file, self.cur_start(), self.cur_end());
        self.errors
            .push(SyntaxError::new("E1000", span).note(format!(
                "期望 {}，实际是 {}（{:?}）",
                kind.describe(),
                self.cur().describe(),
                self.cur_text()
            )));
    }

    // ── 建树 ────────────────────────────────────────────────────────────

    fn element_span(&self, e: &Element) -> Span {
        match e {
            Element::Node(n) => self.nodes[n.0 as usize].span,
            Element::Token(i) => {
                let t = self.tokens[*i as usize];
                Span::new(self.file, t.start, t.end)
            }
        }
    }

    fn finish(&mut self, kind: SyntaxKind, children: Vec<Element>, fallback_at: u32) -> NodeId {
        let span = match (children.first(), children.last()) {
            (Some(f), Some(l)) => self.element_span(f).join(self.element_span(l)),
            _ => Span::empty(self.file, fallback_at),
        };
        self.nodes.push(NodeData {
            kind,
            children,
            span,
        });
        NodeId((self.nodes.len() - 1) as u32)
    }

    // ── 文件与项 ────────────────────────────────────────────────────────

    fn file(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut children = Vec::new();
        while !self.at_eof() {
            let before = self.pos;
            let item = self.item();
            children.push(Element::Node(item));
            if self.panic_mode {
                // 该项解析失败：跳到下一个项起点，跳过的内容收进一个 ErrorNode
                let skipped = self.skip_to_item();
                if !skipped.is_empty() {
                    let at = self.cur_start();
                    children.push(Element::Node(self.finish(ErrorNode, skipped, at)));
                }
                self.panic_mode = false; // 已重新同步
            }
            if self.pos == before {
                // 进度保证：无法前进时吞掉一个 token
                if let Some(e) = self.bump_element() {
                    children.push(e);
                }
            }
        }
        // 收尾的 Eof token 也进树，保证无损覆盖
        if let Some(e) = self.bump_element() {
            children.push(e);
        }
        self.finish(File, children, start)
    }

    fn item(&mut self) -> NodeId {
        // 只在真正重新同步到项起点时才解除错误抑制，避免同一处错误连报多条
        if is_item_start(self.cur()) {
            self.panic_mode = false;
        }
        if self.at(KwPub) {
            return match self.nth(1) {
                KwType => self.type_decl(),
                KwConst => self.const_decl(),
                KwState => self.state_decl(),
                KwFn => self.fn_decl(),
                KwPeriph => self.periph_decl(),
                KwPin => self.pin_decl(),
                _ => self.error_item(),
            };
        }
        match self.cur() {
            KwImport => self.import_decl(),
            KwType => self.type_decl(),
            KwConst => self.const_decl(),
            KwState => self.state_decl(),
            KwFn => self.fn_decl(),
            KwPeriph => self.periph_decl(),
            KwPin => self.pin_decl(),
            KwEvery => self.every_task(),
            KwAfter => self.after_task(),
            KwInterrupt => self.interrupt_decl(),
            KwOn => self.event_decl(),
            KwTest => self.test_decl(),
            _ => self.error_item(),
        }
    }

    /// 无法识别的顶层内容：报错（受抑制控制）。
    ///
    /// 不在这里吞 token —— 消费由文件级的 [`Self::skip_to_item`] 负责，
    /// 这样"项内失败"与"顶层不认识"共用同一条重新同步路径。
    fn error_item(&mut self) -> NodeId {
        if !self.panic_mode {
            self.panic_mode = true;
            self.errors.push(
                SyntaxError::new(
                    "E1000",
                    Span::new(self.file, self.cur_start(), self.cur_end()),
                )
                .note(format!(
                    "期望一个顶层声明（type/state/const/fn/periph/pin/import/every/after/interrupt/on/test），实际是 {}",
                    self.cur().describe()
                )),
            );
        }
        let at = self.cur_start();
        self.finish(ErrorNode, Vec::new(), at)
    }

    /// 跳到下一个可能的项起点（深度 0），返回被跳过的 token 元素。
    ///
    /// 跳过的内容必须进树，否则破坏无损性。
    fn skip_to_item(&mut self) -> Vec<Element> {
        let mut out = Vec::new();
        let mut depth = 0i32;
        while !self.at_eof() {
            let k = self.cur();
            if depth == 0 && is_item_start(k) {
                break;
            }
            if k == LBrace {
                depth += 1;
            } else if k == RBrace {
                if depth == 0 {
                    if let Some(e) = self.bump_element() {
                        out.push(e);
                    }
                    break;
                }
                depth -= 1;
            }
            if let Some(e) = self.bump_element() {
                out.push(e);
            }
        }
        out
    }

    fn opt_pub(&mut self, children: &mut Vec<Element>) {
        if let Some(e) = self.eat(KwPub) {
            children.push(e);
        }
    }

    fn import_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.eat(KwImport));
        c.extend(self.expect(Str));
        if self.at(KwAs) {
            c.extend(self.eat(KwAs));
            c.extend(self.expect(Ident));
        }
        self.finish(ImportDecl, c, start)
    }

    fn type_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        self.opt_pub(&mut c);
        c.extend(self.expect(KwType));
        c.extend(self.expect(Ident));
        c.extend(self.expect(Eq));
        c.push(Element::Node(self.type_expr()));
        self.finish(TypeDecl, c, start)
    }

    fn const_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        self.opt_pub(&mut c);
        c.extend(self.expect(KwConst));
        c.extend(self.expect(Ident));
        if self.at(Colon) {
            c.extend(self.eat(Colon));
            c.push(Element::Node(self.type_expr()));
        }
        c.extend(self.expect(Eq));
        c.push(Element::Node(self.expr()));
        self.finish(ConstDecl, c, start)
    }

    fn state_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        self.opt_pub(&mut c);
        c.extend(self.expect(KwState));
        c.extend(self.expect(Ident));
        c.extend(self.expect(Eq));
        c.push(Element::Node(self.record_type()));
        if self.at(Ident) && self.cur_text() == "invariant" {
            c.push(Element::Node(self.invariant_clause()));
        }
        self.finish(StateDecl, c, start)
    }

    fn invariant_clause(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.bump_element()); // invariant
        c.push(Element::Node(self.expr()));
        if self.at(Ident) && self.cur_text() == "static" {
            c.extend(self.bump_element());
        }
        self.finish(InvariantClause, c, start)
    }

    fn fn_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        self.opt_pub(&mut c);
        c.extend(self.expect(KwFn));
        c.extend(self.expect(Ident));
        c.push(Element::Node(self.param_list()));
        if self.at(Arrow) {
            c.extend(self.eat(Arrow));
            c.push(Element::Node(self.type_expr()));
        }
        c.push(Element::Node(self.block()));
        self.finish(FnDecl, c, start)
    }

    fn param_list(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        match self.expect(LParen) {
            Some(e) => c.push(e),
            // 开场定界符缺失：立即收尾，绝不吞掉后续内容（否则错误恢复会逃逸）
            None => return self.finish(ParamList, c, start),
        }
        while !self.at(RParen) && !self.at_eof() {
            let before = self.pos;
            c.push(Element::Node(self.param()));
            if let Some(e) = self.eat(Comma) {
                c.push(e);
            } else {
                break;
            }
            if self.pos == before {
                break;
            }
        }
        if let Some(e) = self.expect(RParen) {
            c.push(e);
            self.panic_mode = false; // 正确闭合 → 已重新同步
        }
        self.finish(ParamList, c, start)
    }

    fn param(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        if self.at(Ident) && matches!(self.cur_text(), "in" | "inout") {
            c.extend(self.bump_element());
        }
        // 形参名位置用了**保留字**：给一句直白的诊断，并把那个记号吃掉。
        //
        // 不这么做的话，`expect(Ident)` 只报一句泛泛的"期望标识符"，
        // 而且形参表会提前结束 —— 于是 `fn f(dev: Gpio.Output, on: bool)` 里的 `on`
        // 会在顶层被当成**事件声明**，报出与真因毫不相干的错（实测踩过）。
        if !self.panic_mode && self.reserved_word_here() {
            let span = Span::new(self.file, self.cur_start(), self.cur_end());
            self.errors
                .push(SyntaxError::new("E1000", span).note(format!(
                    "`{}` 是保留字，不能作形参名（换个名字，例如 `{}_`）",
                    self.cur_text(),
                    self.cur_text()
                )));
            self.panic_mode = true;
            c.extend(self.bump_element()); // 吃掉它，恢复时位置才对
        }
        c.extend(self.expect(Ident));
        c.extend(self.expect(Colon));
        c.push(Element::Node(self.type_expr()));
        self.finish(Param, c, start)
    }

    fn periph_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        self.opt_pub(&mut c);
        c.extend(self.expect(KwPeriph));
        c.extend(self.expect(Ident));
        c.extend(self.expect(Colon));
        c.push(Element::Node(self.path()));
        if self.at(LParen) {
            c.push(Element::Node(self.arg_list_paren()));
        }
        // **`on` 子句必须与 periph 声明同一行**（task-136）：
        // 语法里没有分号，`periph` 的可选 `on` 子句若允许跨行，就会把下一条**顶层事件声明**
        // `on <本地periph>.<事件> { … }` 贪婪吞进来（实测：`state` 声明在 `periph` 之前时，
        // `on bus.frame` 会变成 periph 的 `on` 目标 + body ⇒ HIR 报"绑两根引脚"/别名 E2001）。
        // 换行即声明结束（与表达式续行规则同一套 `newline_before`）。
        if self.at(KwOn) && !self.newline_before() {
            c.extend(self.eat(KwOn));
            // `on (a, b)`：双引脚种类的**元组写法**（`PwmPair` 语法糖，task-63）——
            // 与 `on a { pin_b = b }` 等价；语法层不知道 kind 有几根脚，
            // 只负责解析，`pins` 校验留给 HIR（单脚种类写元组由 HIR 点名）。
            if self.at(LParen) {
                c.push(Element::Node(self.pin_tuple()));
            } else {
                c.push(Element::Node(self.path()));
            }
        }
        if self.at(LBrace) {
            c.push(Element::Node(self.periph_body()));
        }
        self.finish(PeriphDecl, c, start)
    }

    /// `on (a, b)`：两根脚的元组（`PinTuple` 节点）。
    ///
    /// 形状：`(` `NameRef` `,` `NameRef` `)`。**必须两根**（否则语法错误 `E1000`）：
    /// 单脚种类写元组是**语义**错误、由 HIR 点名；缺第二根脚在这里就报，
    /// 免得 HIR 拿到半截元组再猜。
    fn pin_tuple(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        match self.expect(LParen) {
            Some(e) => c.push(e),
            None => return self.finish(PinTuple, c, start),
        }
        c.push(Element::Node(self.path()));
        if let Some(e) = self.expect(Comma) {
            c.push(e);
            c.push(Element::Node(self.path()));
        }
        if let Some(e) = self.expect(RParen) {
            c.push(e);
            self.panic_mode = false; // 正确闭合 → 已重新同步
        }
        self.finish(PinTuple, c, start)
    }

    fn periph_body(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        match self.expect(LBrace) {
            Some(e) => c.push(e),
            // 开场定界符缺失：立即收尾，绝不吞掉后续内容（否则错误恢复会逃逸）
            None => return self.finish(PeriphBody, c, start),
        }
        while !self.at(RBrace) && !self.at_eof() {
            let before = self.pos;
            if self.at(Ident) && self.nth(1) == Colon {
                c.push(Element::Node(self.channel_decl()));
            } else {
                c.push(Element::Node(self.setting()));
            }
            if self.pos == before {
                match self.bump_element() {
                    Some(e) => c.push(e),
                    None => break,
                }
            }
        }
        if let Some(e) = self.expect(RBrace) {
            c.push(e);
            self.panic_mode = false; // 正确闭合 → 已重新同步
        }
        self.finish(PeriphBody, c, start)
    }

    fn channel_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(Ident));
        c.extend(self.expect(Colon));
        c.push(Element::Node(self.path()));
        c.push(Element::Node(self.arg_list_paren()));
        self.finish(ChannelDecl, c, start)
    }

    fn setting(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.push(Element::Node(self.path()));
        c.extend(self.expect(Eq));
        c.push(Element::Node(self.expr()));
        self.finish(Setting, c, start)
    }

    fn pin_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        self.opt_pub(&mut c);
        c.extend(self.expect(KwPin));
        c.extend(self.expect(Ident));
        c.extend(self.expect(Eq));
        c.push(Element::Node(self.path()));
        self.finish(PinDecl, c, start)
    }

    fn every_task(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwEvery));
        c.extend(self.expect(Duration));
        // 任务修饰：`hard` / `queue(n)` / `budget D` / **`priority N`**（task-219a）。
        // 注意 `priority` 是**关键字**（`interrupt NAME priority N` 也用它），所以循环
        // 条件里要单独放行 `KwPriority`，不能只认 `Ident`。
        while (self.at(Ident) && matches!(self.cur_text(), "hard" | "queue" | "budget"))
            || self.at(KwPriority)
        {
            c.push(Element::Node(self.task_mod()));
        }
        c.push(Element::Node(self.block()));
        self.finish(EveryTask, c, start)
    }

    fn task_mod(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        let text = self.cur_text();
        c.extend(self.bump_element());
        match text {
            "queue" => {
                c.extend(self.expect(LParen));
                c.push(Element::Node(self.expr()));
                c.extend(self.expect(RParen));
            }
            "budget" => {
                c.extend(self.expect(Duration));
            }
            // task-219a：`every 1ms priority 2 { … }` —— 静态中断优先级 0..=3（8051 的
            // `IP/IPH.B1 = PT0/PT0H`）；其它后端 E8002 点名。
            "priority" => {
                c.push(Element::Node(self.expr()));
            }
            _ => {}
        }
        self.finish(TaskMod, c, start)
    }

    fn after_task(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwAfter));
        c.extend(self.expect(Duration));
        c.push(Element::Node(self.block()));
        self.finish(AfterTask, c, start)
    }

    fn interrupt_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwInterrupt));
        c.extend(self.expect(Ident));
        c.extend(self.expect(KwPriority));
        c.push(Element::Node(self.expr()));
        c.push(Element::Node(self.block()));
        self.finish(InterruptDecl, c, start)
    }

    fn event_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwOn));
        if self.at(Ident) && self.cur_text() == "stall" && self.nth(1) == LParen {
            c.extend(self.bump_element()); // stall
            c.extend(self.expect(LParen));
            c.push(Element::Node(self.expr()));
            c.extend(self.expect(Comma));
            c.extend(self.expect(Duration));
            c.extend(self.expect(RParen));
        } else {
            c.push(Element::Node(self.path()));
            if self.at(LParen) {
                c.push(Element::Node(self.arg_list_paren()));
            }
        }
        c.push(Element::Node(self.block()));
        self.finish(EventDecl, c, start)
    }

    fn test_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwTest));
        c.extend(self.expect(Str));
        c.push(Element::Node(self.block()));
        self.finish(TestDecl, c, start)
    }

    // ── 类型 ────────────────────────────────────────────────────────────

    fn type_expr(&mut self) -> NodeId {
        let start = self.cur_start();
        if self.at(LBrace) {
            let r = self.record_type();
            return self.finish(TypeExpr, vec![Element::Node(r)], start);
        }
        let first = self.primary_type();
        if self.at(Pipe) {
            let mut children = vec![Element::Node(first)];
            while self.at(Pipe) {
                if let Some(e) = self.eat(Pipe) {
                    children.push(e);
                }
                if self.at(Ident) {
                    children.push(Element::Node(self.primary_type()));
                } else {
                    self.error_expected(Ident);
                    break;
                }
            }
            let u = self.finish(UnionType, children, start);
            self.finish(TypeExpr, vec![Element::Node(u)], start)
        } else {
            self.finish(TypeExpr, vec![Element::Node(first)], start)
        }
    }

    fn record_type(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        match self.expect(LBrace) {
            Some(e) => c.push(e),
            // 开场定界符缺失：立即收尾，绝不吞掉后续内容（否则错误恢复会逃逸）
            None => return self.finish(RecordType, c, start),
        }
        while !self.at(RBrace) && !self.at_eof() {
            let before = self.pos;
            if self.at(Ident) {
                c.push(Element::Node(self.field_decl()));
            } else {
                self.error_expected(Ident);
            }
            // 容忍逗号分隔
            if let Some(e) = self.eat(Comma) {
                c.push(e);
            }
            if self.pos == before {
                break;
            }
        }
        if let Some(e) = self.expect(RBrace) {
            c.push(e);
            self.panic_mode = false; // 正确闭合 → 已重新同步
        }
        self.finish(RecordType, c, start)
    }

    fn field_decl(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(Ident));
        c.extend(self.expect(Colon));
        c.push(Element::Node(self.primary_type()));
        if self.at(Eq) {
            c.extend(self.eat(Eq));
            c.push(Element::Node(self.expr()));
        }
        self.finish(FieldDecl, c, start)
    }

    fn primary_type(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(Ident));
        while self.at(Dot) {
            c.extend(self.eat(Dot));
            c.extend(self.expect(Ident));
        }
        if self.at(LParen) {
            c.push(Element::Node(self.type_args()));
        }
        while self.at(LBracket) {
            c.extend(self.eat(LBracket));
            c.push(Element::Node(self.expr()));
            c.extend(self.expect(RBracket));
        }
        self.finish(PrimaryType, c, start)
    }

    /// 联合变体的载荷（如 `Lux(u16)`）—— 内容是**类型**。
    fn type_args(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        match self.expect(LParen) {
            Some(e) => c.push(e),
            // 开场定界符缺失：立即收尾，绝不吞掉后续内容（否则错误恢复会逃逸）
            None => return self.finish(TypeArgs, c, start),
        }
        while !self.at(RParen) && !self.at_eof() {
            let before = self.pos;
            c.push(Element::Node(self.type_expr()));
            if let Some(e) = self.eat(Comma) {
                c.push(e);
            }
            if self.pos == before {
                break;
            }
        }
        if let Some(e) = self.expect(RParen) {
            c.push(e);
            self.panic_mode = false; // 正确闭合 → 已重新同步
        }
        self.finish(TypeArgs, c, start)
    }

    // ── 块与语句 ────────────────────────────────────────────────────────

    fn block(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        match self.expect(LBrace) {
            Some(e) => c.push(e),
            // 开场定界符缺失：立即收尾，绝不吞掉后续内容（否则错误恢复会逃逸）
            None => return self.finish(Block, c, start),
        }
        while !self.at(RBrace) && !self.at_eof() {
            let before = self.pos;
            c.push(Element::Node(self.stmt()));
            if let Some(e) = self.eat(Semi) {
                c.push(e);
            }
            if self.pos == before {
                // 进度保证
                if let Some(e) = self.bump_element() {
                    c.push(e);
                } else {
                    break;
                }
            }
        }
        if let Some(e) = self.expect(RBrace) {
            c.push(e);
            self.panic_mode = false; // 正确闭合 → 已重新同步
        }
        self.finish(Block, c, start)
    }

    fn stmt(&mut self) -> NodeId {
        self.panic_mode = false;
        match self.cur() {
            KwLet => self.let_stmt(),
            KwAssert => self.assert_stmt(),
            KwPanic => self.panic_stmt(),
            KwCritical => self.critical_stmt(),
            Ident if self.at_for_stmt() => self.for_stmt(),
            // `break` / `continue` 是**上下文关键字**：只在语句位置有意义，
            // 别处仍可作标识符 —— 于是保留字总数保持 29（规范要求「新增必须替换」）。
            Ident if self.cur_text() == "break" && self.nth(1) != Eq => self.break_stmt(),
            Ident if self.cur_text() == "continue" && self.nth(1) != Eq => self.continue_stmt(),
            KwWhile => self.while_stmt(),
            KwLoop => self.loop_stmt(),
            Ident if self.cur_text() == "bind" => self.bind_stmt(),
            _ => self.expr_or_assign(),
        }
    }

    fn let_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwLet));
        c.extend(self.expect(Ident));
        if self.at(Colon) {
            c.extend(self.eat(Colon));
            c.push(Element::Node(self.type_expr()));
        }
        c.extend(self.expect(Eq));
        c.push(Element::Node(self.expr()));
        self.finish(LetStmt, c, start)
    }

    fn bind_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.bump_element()); // bind
        // 左值：本包外设名（`bind led = …`），或**跨包外设路径**（`bind board.led1 = …`，
        // task-50：板级/驱动包导出的外设以前没法在宿主上替身化）。
        //
        // 单名时**保持 Ident token 形状**（旧 CST 断言与 HIR/MIR 的既有读法不变）；
        // 只有真的写了 `.` 时才包成 `NameRef` 节点（与普通表达式路径同一形状）。
        if self.at(Ident) && self.nth(1) == Dot {
            c.push(Element::Node(self.path()));
        } else {
            c.extend(self.expect(Ident));
        }
        c.extend(self.expect(Eq));
        c.push(Element::Node(self.expr()));
        self.finish(BindStmt, c, start)
    }

    /// 赋值与表达式语句共用一条路径：先解析表达式，再看是否跟着 `=`。
    fn expr_or_assign(&mut self) -> NodeId {
        let start = self.cur_start();
        let lhs = self.expr();
        if self.at(Eq) {
            let mut c = vec![Element::Node(lhs)];
            c.extend(self.eat(Eq));
            c.push(Element::Node(self.expr()));
            self.finish(AssignStmt, c, start)
        } else {
            self.finish(ExprStmt, vec![Element::Node(lhs)], start)
        }
    }

    fn assert_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwAssert));
        c.push(Element::Node(self.expr()));
        self.finish(AssertStmt, c, start)
    }

    fn panic_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwPanic));
        c.extend(self.expect(Str));
        self.finish(PanicStmt, c, start)
    }

    fn critical_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwCritical));
        c.push(Element::Node(self.block()));
        self.finish(CriticalStmt, c, start)
    }

    /// `for <名> in <起点>..<终点> { … }`
    ///
    /// `for` 是**上下文关键字**（不是保留字）：只有 `for IDENT in` 这个形状才当语句，
    /// 别处仍可作标识符 —— 于是保留字总数保持 29（规范要求「新增必须替换而不是追加」）。
    fn for_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(Ident)); // `for`（上下文关键字）
        c.extend(self.expect(Ident)); // 循环变量
        c.extend(self.expect(Ident)); // `in`
        c.push(Element::Node(self.expr())); // 起点
        c.extend(self.expect(DotDot));
        c.push(Element::Node(self.expr())); // 终点（半开）
        c.push(Element::Node(self.block()));
        self.finish(ForStmt, c, start)
    }

    /// 当前是不是 `for IDENT in`（上下文关键字的前瞻判定）。
    fn at_for_stmt(&self) -> bool {
        if !(self.at(Ident) && self.cur_text() == "for") {
            return false;
        }
        if self.nth(1) != Ident || self.nth(2) != Ident {
            return false;
        }
        self.sig
            .get(self.pos + 2)
            .map(|i| self.tokens[*i].text(self.src))
            .map(|t| t == "in")
            .unwrap_or(false)
    }

    /// `break`（跳出当前循环）。
    fn break_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(Ident));
        self.finish(BreakStmt, c, start)
    }

    /// `continue`（跳到下一次迭代）。
    fn continue_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(Ident));
        self.finish(ContinueStmt, c, start)
    }

    fn while_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwWhile));
        c.push(Element::Node(self.expr()));
        c.push(Element::Node(self.block()));
        self.finish(WhileStmt, c, start)
    }

    fn loop_stmt(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwLoop));
        c.push(Element::Node(self.block()));
        self.finish(LoopStmt, c, start)
    }

    // ── 表达式（优先级由调用层级体现） ──────────────────────────────────

    fn expr(&mut self) -> NodeId {
        self.or_expr()
    }

    fn or_expr(&mut self) -> NodeId {
        self.binary_left(Self::xor_expr, &[KwOr])
    }

    fn xor_expr(&mut self) -> NodeId {
        self.binary_left(Self::and_expr, &[KwXor])
    }

    fn and_expr(&mut self) -> NodeId {
        self.binary_left(Self::not_expr, &[KwAnd])
    }

    fn binary_left(&mut self, next: fn(&mut Self) -> NodeId, ops: &[SyntaxKind]) -> NodeId {
        let start = self.cur_start();
        let mut lhs = next(self);
        while ops.contains(&self.cur()) && !self.newline_before() {
            let mut c = vec![Element::Node(lhs)];
            if let Some(e) = self.bump_element() {
                c.push(e);
            }
            c.push(Element::Node(next(self)));
            lhs = self.finish(BinaryExpr, c, start);
        }
        lhs
    }

    fn not_expr(&mut self) -> NodeId {
        let start = self.cur_start();
        if self.at(KwNot) {
            let mut c = Vec::new();
            c.extend(self.bump_element());
            c.push(Element::Node(self.cmp_expr()));
            return self.finish(UnaryExpr, c, start);
        }
        self.cmp_expr()
    }

    fn cmp_expr(&mut self) -> NodeId {
        let start = self.cur_start();
        let lhs = self.shift_expr();
        if CMP_OPS.contains(&self.cur()) && !self.newline_before() {
            let mut c = vec![Element::Node(lhs)];
            c.extend(self.bump_element());
            c.push(Element::Node(self.shift_expr()));
            return self.finish(BinaryExpr, c, start);
        }
        lhs
    }

    fn shift_expr(&mut self) -> NodeId {
        self.binary_left(Self::add_expr, SHIFT_OPS)
    }

    fn add_expr(&mut self) -> NodeId {
        self.binary_left(Self::mul_expr, ADD_OPS)
    }

    fn mul_expr(&mut self) -> NodeId {
        self.binary_left(Self::unary_expr, MUL_OPS)
    }

    fn unary_expr(&mut self) -> NodeId {
        let start = self.cur_start();
        // `~x`（按位取反）与 `-x` 同一优先级层
        if self.at(Tilde) {
            let mut c = Vec::new();
            c.extend(self.bump_element());
            c.push(Element::Node(self.postfix_expr()));
            return self.finish(UnaryExpr, c, start);
        }
        if self.at(Minus) {
            let mut c = Vec::new();
            c.extend(self.bump_element());
            c.push(Element::Node(self.postfix_expr()));
            return self.finish(UnaryExpr, c, start);
        }
        self.postfix_expr()
    }

    fn postfix_expr(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut e = self.primary_expr();
        loop {
            if self.newline_before() {
                break; // 换行不续接后缀链
            }
            match self.cur() {
                Dot => {
                    let mut c = vec![Element::Node(e)];
                    c.extend(self.eat(Dot));
                    c.extend(self.expect(Ident));
                    e = self.finish(MemberExpr, c, start);
                }
                LBracket => {
                    let mut c = vec![Element::Node(e)];
                    c.extend(self.eat(LBracket));
                    c.push(Element::Node(self.expr()));
                    c.extend(self.expect(RBracket));
                    e = self.finish(IndexExpr, c, start);
                }
                LParen => {
                    let mut c = vec![Element::Node(e)];
                    c.push(Element::Node(self.arg_list_paren()));
                    e = self.finish(CallExpr, c, start);
                }
                KwAs => {
                    let mut c = vec![Element::Node(e)];
                    c.extend(self.eat(KwAs));
                    c.push(Element::Node(self.type_expr()));
                    e = self.finish(CastExpr, c, start);
                }
                _ => break,
            }
        }
        e
    }

    fn primary_expr(&mut self) -> NodeId {
        let start = self.cur_start();
        match self.cur() {
            Int | Float | Duration | Str | KwTrue | KwFalse => {
                let mut c = Vec::new();
                c.extend(self.bump_element());
                self.finish(Literal, c, start)
            }
            Ident | KwState => self.path(),
            LParen => {
                let mut c = Vec::new();
                c.extend(self.eat(LParen));
                c.push(Element::Node(self.expr()));
                c.extend(self.expect(RParen));
                self.finish(ParenExpr, c, start)
            }
            LBracket => self.array_lit(),
            KwIf => self.if_expr(),
            KwMatch => self.match_expr(),
            LBrace => self.block(),
            _ => {
                self.error_expected(Ident);
                let mut c = Vec::new();
                if let Some(e) = self.bump_element() {
                    c.push(e);
                }
                self.finish(ErrorNode, c, start)
            }
        }
    }

    fn array_lit(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        match self.expect(LBracket) {
            Some(e) => c.push(e),
            // 开场定界符缺失：立即收尾，绝不吞掉后续内容（否则错误恢复会逃逸）
            None => return self.finish(ArrayLit, c, start),
        }
        while !self.at(RBracket) && !self.at_eof() {
            let before = self.pos;
            c.push(Element::Node(self.arg()));
            if let Some(e) = self.eat(Comma) {
                c.push(e);
            }
            if self.pos == before {
                break;
            }
        }
        if let Some(e) = self.expect(RBracket) {
            c.push(e);
            self.panic_mode = false; // 正确闭合 → 已重新同步
        }
        self.finish(ArrayLit, c, start)
    }

    fn if_expr(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwIf));
        c.push(Element::Node(self.expr()));
        c.push(Element::Node(self.block()));
        if self.at(KwElse) {
            c.extend(self.eat(KwElse));
            if self.at(KwIf) {
                c.push(Element::Node(self.if_expr()));
            } else {
                c.push(Element::Node(self.block()));
            }
        }
        self.finish(IfExpr, c, start)
    }

    fn match_expr(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        c.extend(self.expect(KwMatch));
        c.push(Element::Node(self.expr()));
        match self.expect(LBrace) {
            Some(e) => c.push(e),
            // 开场定界符缺失：立即收尾，绝不吞掉后续内容（否则错误恢复会逃逸）
            None => return self.finish(MatchExpr, c, start),
        }
        while !self.at(RBrace) && !self.at_eof() {
            let before = self.pos;
            c.push(Element::Node(self.match_arm()));
            if let Some(e) = self.eat(Comma) {
                c.push(e);
            }
            if self.pos == before {
                break;
            }
        }
        if let Some(e) = self.expect(RBrace) {
            c.push(e);
            self.panic_mode = false; // 正确闭合 → 已重新同步
        }
        self.finish(MatchExpr, c, start)
    }

    fn match_arm(&mut self) -> NodeId {
        self.panic_mode = false;
        let start = self.cur_start();
        let mut c = Vec::new();
        c.push(Element::Node(self.pattern()));
        c.extend(self.expect(FatArrow));
        c.push(Element::Node(self.arm_body()));
        self.finish(MatchArm, c, start)
    }

    /// 分支体：块、表达式，或对目标的赋值（赋值不是表达式，需单独允许）。
    fn arm_body(&mut self) -> NodeId {
        if self.at(LBrace) {
            return self.block();
        }
        let start = self.cur_start();
        let e = self.expr();
        if self.at(Eq) {
            let mut c = vec![Element::Node(e)];
            c.extend(self.eat(Eq));
            c.push(Element::Node(self.expr()));
            return self.finish(AssignStmt, c, start);
        }
        e
    }

    fn pattern(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        match self.cur() {
            Ident => {
                c.extend(self.bump_element());
                if self.at(LParen) {
                    c.extend(self.eat(LParen));
                    while !self.at(RParen) && !self.at_eof() {
                        let before = self.pos;
                        c.extend(self.expect(Ident));
                        if let Some(e) = self.eat(Comma) {
                            c.push(e);
                        }
                        if self.pos == before {
                            break;
                        }
                    }
                    c.extend(self.expect(RParen));
                }
            }
            Int | Float | Duration | Str | KwTrue | KwFalse => {
                c.extend(self.bump_element());
            }
            _ => {
                self.error_expected(Ident);
            }
        }
        self.finish(Pattern, c, start)
    }

    /// 标识符路径：`a` 或 `a.b.c`；`state` 是保留字但同样可作为路径根。
    fn path(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        if self.at_path_start() {
            c.extend(self.bump_element());
        } else {
            self.error_expected(Ident);
        }
        while self.at(Dot) && self.nth(1) == Ident {
            c.extend(self.eat(Dot));
            c.extend(self.expect(Ident));
        }
        self.finish(NameRef, c, start)
    }

    fn arg_list_paren(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        match self.expect(LParen) {
            Some(e) => c.push(e),
            // 开场定界符缺失：立即收尾，绝不吞掉后续内容（否则错误恢复会逃逸）
            None => return self.finish(ArgList, c, start),
        }
        while !self.at(RParen) && !self.at_eof() {
            let before = self.pos;
            c.push(Element::Node(self.arg()));
            if let Some(e) = self.eat(Comma) {
                c.push(e);
            }
            if self.pos == before {
                break;
            }
        }
        if let Some(e) = self.expect(RParen) {
            c.push(e);
            self.panic_mode = false; // 正确闭合 → 已重新同步
        }
        self.finish(ArgList, c, start)
    }

    fn arg(&mut self) -> NodeId {
        let start = self.cur_start();
        let mut c = Vec::new();
        // 引用标记：`f(inout buf)` / `f(in x)`
        if self.at(Ident) && matches!(self.cur_text(), "in" | "inout") && self.nth(1) != Eq {
            c.extend(self.bump_element());
        }
        if self.at(Ident) && self.nth(1) == Eq {
            c.extend(self.bump_element());
            c.extend(self.eat(Eq));
        }
        c.push(Element::Node(self.expr()));
        self.finish(Arg, c, start)
    }
}
