//! LSP 的语言功能：补全、悬停、跳转、文档符号、格式化。
//!
//! 这些功能的共同基础是 [`crate::project::Project`]（一次项目级分析）与 CST：
//! - **补全**：按光标前的字符判断上下文（成员补全 vs 全局补全）；
//! - **悬停**：用 HIR 记录的节点类型回答"这是什么类型"；
//! - **跳转**：名字 → 定义所在的（文件, 区间）；
//! - **文档符号**：顶层声明 → 大纲；
//! - **格式化**：按括号深度重排缩进，并用"词法 token 序列不变"做安全网。

use crate::json::Json;
use crate::project::{FileAnalysis, Project};
use crate::transport::{LineIndex, Position, Range};
use zl_text::Span;

/// 关键字的一句话说明（悬停与补全的文档）。
///
/// 与 [`zl_syntax::SyntaxKind::KEYWORDS`] 必须一一对应，由测试保证——
/// 新增关键字却忘了写说明，测试会失败。
pub const KEYWORD_DOCS: &[(&str, &str)] = &[
    ("type", "声明类型：记录、联合（枚举）、别名、定长数组"),
    ("state", "声明状态单例（裸机上是静态分配的 RAM）"),
    ("const", "编译期常量，可跨模块 pub 引用"),
    ("let", "局部不可变绑定"),
    ("fn", "函数定义；返回值是函数体最后一个表达式"),
    (
        "periph",
        "声明外设句柄并绑定到引脚：periph led: Gpio.Output on board.led1",
    ),
    ("pin", "导出引脚能力（pub pin name = 能力）"),
    (
        "import",
        "导入依赖包或模块：import \"zhul/bluepill\" as board",
    ),
    (
        "on",
        "在外设声明里指定绑定的引脚；也用于事件声明 on <句柄>.<事件> { }",
    ),
    ("if", "条件表达式（有值）：if c { a } else { b }"),
    ("else", "if 的否则分支"),
    ("match", "对联合做穷尽匹配（漏分支报 E3007）"),
    (
        "every",
        "周期任务：每 N 时间单位调度一次，如 every 100ms { }",
    ),
    ("after", "一次性延时任务：after 1s { }"),
    ("interrupt", "中断服务程序：interrupt EXTI0 priority 2 { }"),
    ("priority", "中断优先级（数值语义由芯片包/运行时映射）"),
    ("critical", "临界区：关中断执行，退出后恢复"),
    ("assert", "断言（调试档生效）：assert state.len < 16"),
    ("panic", "显式故障：panic \"消息\" 后停机"),
    ("pub", "导出给其它模块/包使用（未导出报 E2003）"),
    ("true", "布尔真"),
    ("false", "布尔假"),
    ("loop", "无条件循环（永不退出，放在不返回的函数/任务末尾）"),
    ("while", "条件循环：while i <= n { }"),
    ("and", "逻辑与（bool）/ 逐位与（整数）"),
    ("or", "逻辑或 / 逐位或"),
    ("not", "逻辑非"),
    ("xor", "逻辑异或 / 逐位异或"),
    ("test", "测试块（宿主档 / 仿真下运行）"),
    ("as", "显式类型转换：w as u32（没有隐式提升）"),
];

/// 取关键字说明。
pub fn keyword_doc(kw: &str) -> Option<&'static str> {
    KEYWORD_DOCS.iter().find(|(k, _)| *k == kw).map(|(_, d)| *d)
}

/// 光标处的字节偏移。
fn byte_offset(text: &str, pos: Position) -> u32 {
    LineIndex::new(text).offset(text, pos)
}

/// 找包含该偏移的**最小** CST 节点。
fn node_at(file: &FileAnalysis, text: &str, offset: u32) -> Option<(zl_syntax::NodeId, Span)> {
    let cst = &file.cst;
    let root = cst.root();
    let mut best: Option<(zl_syntax::NodeId, Span)> = None;
    for id in cst.descendants(root) {
        let span = cst.span(id);
        if span.start <= offset && offset <= span.end {
            let better = match &best {
                None => true,
                Some((_, b)) => span.end - span.start <= b.end - b.start,
            };
            if better {
                best = Some((id, span));
            }
        }
    }
    let _ = text;
    best
}

/// token 是否是"词"（标识符**或关键字**）。
///
/// 关键字（`state` / `every` …）在词法里是独立种类而不是 `Ident`，
/// 只认 `Ident` 会让"悬停关键字"永远失效。
fn is_word_token(text: &str, t: &zl_syntax::Token) -> bool {
    let s = &text[t.start as usize..t.end as usize];
    let mut chars = s.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// 光标处的词（标识符或关键字）。
fn ident_at(file: &FileAnalysis, text: &str, offset: u32) -> Option<(String, Span)> {
    let lexed = zl_syntax::lex(file.file, text);
    let word = |t: &zl_syntax::Token| is_word_token(text, t);
    // ① 包含光标的词
    for t in lexed.tokens.iter().filter(|t| word(t)) {
        if t.start <= offset && offset <= t.end {
            return Some((
                text[t.start as usize..t.end as usize].to_string(),
                t.span(file.file),
            ));
        }
    }
    // ② 紧邻光标（点号右侧正在输入）也认
    for t in lexed.tokens.iter().filter(|t| word(t)) {
        if t.start == offset || t.end == offset {
            return Some((
                text[t.start as usize..t.end as usize].to_string(),
                t.span(file.file),
            ));
        }
    }
    None
}

/// 光标前的"成员访问前缀"：`别名.` 或 `state.` 的接收者名字。
fn member_receiver(text: &str, offset: u32) -> Option<String> {
    let before = &text[..offset as usize];
    let before = before.trim_end();
    let without_dot = before.strip_suffix('.')?;
    let name: String = without_dot
        .chars()
        .rev()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if name.is_empty() { None } else { Some(name) }
}

/// 一个补全项。
fn item(label: &str, kind: i64, detail: &str, doc: &str) -> Json {
    let mut o = vec![("label", Json::str(label)), ("kind", Json::int(kind))];
    if !detail.is_empty() {
        o.push(("detail", Json::str(detail)));
    }
    if !doc.is_empty() {
        o.push((
            "documentation",
            Json::obj([("kind", Json::str("markdown")), ("value", Json::str(doc))]),
        ));
    }
    Json::obj(o)
}

// LSP CompletionItemKind
const K_TEXT: i64 = 1;
const K_METHOD: i64 = 2;
const K_FUNCTION: i64 = 3;
const K_FIELD: i64 = 5;
const K_VARIABLE: i64 = 6;
const K_CLASS: i64 = 7;
const K_MODULE: i64 = 9;
const K_KEYWORD: i64 = 14;
const K_CONSTANT: i64 = 21;

/// 补全。
pub fn completion(proj: &Project, file: &FileAnalysis, text: &str, pos: Position) -> Vec<Json> {
    let offset = byte_offset(text, pos);
    let mut out = Vec::new();

    // ① 成员补全：`别名.` / `state.` / `句柄.`
    if let Some(recv) = member_receiver(text, offset) {
        // 依赖包导出
        if let Some(pkg) = file.import_packages.iter().find(|(a, _)| *a == recv) {
            if let Some(target) = crate::project::find_module(proj, &pkg.1) {
                for it in &target.analysis.items {
                    if it.name.is_empty() {
                        continue;
                    }
                    out.push(item(
                        &it.name,
                        item_kind_of_hir(it.kind),
                        &type_detail(it.ty.as_ref()),
                        "",
                    ));
                }
            }
            return out;
        }
        // state 字段
        if recv == "state" {
            for (name, ty) in state_fields(file, text) {
                out.push(item(&name, K_FIELD, &ty, ""));
            }
            return out;
        }
        // 外设句柄 → 方法
        if let Some(it) = file
            .analysis
            .items
            .iter()
            .find(|i| i.name == recv && i.kind == zl_hir::ItemKind::Periph)
        {
            let family = match &it.ty {
                Some(zl_hir::Type::Periph(p)) => p.split('.').next().unwrap_or(p).to_string(),
                _ => String::new(),
            };
            if let Some(kind) = zl_spec::kind(&family) {
                for m in kind.methods {
                    out.push(item(
                        m.name,
                        K_METHOD,
                        &format!("({}) -> {}", render_params(m.params), render_ret(&m.ret)),
                        "外设方法",
                    ));
                }
                for c in kind.config {
                    let extra = if c.values.is_empty() {
                        c.ty.to_string()
                    } else {
                        format!("{}（取值：{}）", c.ty, c.values.join(" / "))
                    };
                    out.push(item(c.name, K_FIELD, &extra, "声明时的配置参数"));
                }
                for e in kind.events {
                    out.push(item(e.name, K_FIELD, "事件", "on <句柄>.<事件>"));
                }
            }
            return out;
        }
        return out;
    }

    // ② 全局补全
    for kw in zl_syntax::SyntaxKind::KEYWORDS {
        out.push(item(kw, K_KEYWORD, "关键字", keyword_doc(kw).unwrap_or("")));
    }
    for b in zl_spec::BUILTINS {
        let params = render_params_ty(b.params);
        out.push(item(
            b.name,
            K_FUNCTION,
            &format!("({params}) -> {}", b.ret.name()),
            "内建函数",
        ));
    }
    for kind in zl_spec::KINDS {
        for path in kind.paths {
            out.push(item(
                path,
                K_CLASS,
                &format!("外设类型（{}）", kind.family),
                &format!("能力：{}", kind.capabilities.join("、")),
            ));
        }
    }
    for it in &file.analysis.items {
        if it.name.is_empty() {
            continue;
        }
        let (kind, detail) = match it.kind {
            zl_hir::ItemKind::Fn => (K_FUNCTION, type_detail(it.ty.as_ref())),
            zl_hir::ItemKind::Type => (K_CLASS, "类型".to_string()),
            zl_hir::ItemKind::Const => (K_CONSTANT, type_detail(it.ty.as_ref())),
            zl_hir::ItemKind::Periph | zl_hir::ItemKind::Pin => {
                (K_VARIABLE, type_detail(it.ty.as_ref()))
            }
            zl_hir::ItemKind::State => (K_VARIABLE, "状态单例".to_string()),
            _ => (K_TEXT, String::new()),
        };
        out.push(item(&it.name, kind, &detail, ""));
    }
    for (name, ty) in state_fields(file, text) {
        out.push(item(&name, K_FIELD, &ty, "（state 字段，写作 state.名字）"));
    }
    for (alias, _) in &file.import_packages {
        out.push(item(alias, K_MODULE, "导入的包/模块", ""));
    }
    out
}

/// 类型说明文本。
fn type_detail(ty: Option<&zl_hir::Type>) -> String {
    match ty {
        Some(t) => format!(": {}", t.name()),
        None => String::new(),
    }
}

/// HIR 项类型 → LSP CompletionItemKind。
fn item_kind_of_hir(kind: zl_hir::ItemKind) -> i64 {
    match kind {
        zl_hir::ItemKind::Fn => K_FUNCTION,
        zl_hir::ItemKind::Type => K_CLASS,
        zl_hir::ItemKind::Const => K_CONSTANT,
        zl_hir::ItemKind::Periph | zl_hir::ItemKind::Pin => K_VARIABLE,
        zl_hir::ItemKind::State => K_VARIABLE,
        _ => K_TEXT,
    }
}

/// 读 `state S = { … }` 的字段（名字, 类型文本）。
pub fn state_fields(file: &FileAnalysis, text: &str) -> Vec<(String, String)> {
    let cst = &file.cst;
    let mut out = Vec::new();
    for item in &file.analysis.items {
        if item.kind != zl_hir::ItemKind::State {
            continue;
        }
        let Some(rec) = cst.child_of_kind(item.node, zl_syntax::SyntaxKind::RecordType) else {
            continue;
        };
        for f in cst.children_of_kind(rec, zl_syntax::SyntaxKind::FieldDecl) {
            // 必须用 `tokens_of`（递归）：字段类型名在 `PrimaryType` 子节点里，
            // 只取直接 token 会拿到字段名却拿不到类型。
            let ids: Vec<String> = cst
                .tokens_of(f)
                .into_iter()
                .filter(|t| t.kind == zl_syntax::SyntaxKind::Ident)
                .map(|t| text[t.start as usize..t.end as usize].to_string())
                .collect();
            if ids.len() >= 2 {
                out.push((ids[0].clone(), ids[1].clone()));
            }
        }
    }
    out
}

/// 悬停。
pub fn hover(proj: &Project, file: &FileAnalysis, text: &str, pos: Position) -> Option<Json> {
    let offset = byte_offset(text, pos);
    let (ident, span) = ident_at(file, text, offset)?;

    // ① 关键字
    if let Some(doc) = keyword_doc(&ident) {
        return Some(hover_text(
            &format!("**`{ident}`**（关键字）\n\n{doc}"),
            span,
            text,
        ));
    }
    // ② 内建函数
    if let Some(b) = zl_spec::builtin(&ident) {
        let body = format!(
            "**`{ident}({}) -> {}`**（内建函数）",
            render_params_ty(b.params),
            b.ret.name()
        );
        return Some(hover_text(&body, span, text));
    }
    // ③ 外设类型
    if let Some(k) = zl_spec::kind_of_path(&ident) {
        let body = format!(
            "**`{ident}`**（外设类型 · {}）\n\n能力：{}",
            k.family,
            k.capabilities.join("、")
        );
        return Some(hover_text(&body, span, text));
    }
    // ④ state 字段
    if let Some((name, ty)) = state_fields(file, text)
        .into_iter()
        .find(|(n, _)| *n == ident)
    {
        return Some(hover_text(
            &format!("**`{name}`**（state 字段）\n\n类型：`{ty}`\n\n访问写作 `state.{name}`"),
            span,
            text,
        ));
    }
    // ⑤ 节点类型（表达式/字段/下标等）
    if let Some((node, nspan)) = node_at(file, text, offset) {
        if let Some(t) = file.analysis.type_of(node) {
            let snippet = file.cst.text(node, text).trim();
            if !snippet.is_empty() && !snippet.contains('\n') {
                return Some(hover_text(
                    &format!("`{snippet}`\n\n类型：`{}`", t.name()),
                    if nspan.start <= span.start && nspan.end >= span.end {
                        nspan
                    } else {
                        span
                    },
                    text,
                ));
            }
        }
    }
    // ⑥ 顶层符号
    if let Some(it) = file.analysis.items.iter().find(|i| i.name == ident) {
        let kind = match it.kind {
            zl_hir::ItemKind::Fn => "函数",
            zl_hir::ItemKind::Type => "类型",
            zl_hir::ItemKind::Const => "常量",
            zl_hir::ItemKind::Periph => "外设句柄",
            zl_hir::ItemKind::Pin => "引脚能力",
            zl_hir::ItemKind::State => "状态单例",
            _ => "顶层符号",
        };
        let detail = match it.ty.as_ref() {
            Some(t) => format!("\n\n类型：`{}`", t.name()),
            None => String::new(),
        };
        return Some(hover_text(
            &format!("**`{ident}`**（{kind}）{detail}"),
            span,
            text,
        ));
    }
    let _ = proj;
    None
}

/// 渲染内建函数的形参类型列表。
fn render_params_ty(params: &[zl_spec::StdTy]) -> String {
    params
        .iter()
        .map(|t| t.name())
        .collect::<Vec<_>>()
        .join(", ")
}

/// 渲染方法形参（含 `in` / `inout` 切片标记）。
fn render_params(params: &[zl_spec::StdParam]) -> String {
    params
        .iter()
        .map(|p| {
            let base = p.ty.name();
            match (p.mode, p.slice) {
                (zl_spec::StdMode::In, true) => format!("in {base}[]"),
                (zl_spec::StdMode::InOut, true) => format!("inout {base}[]"),
                _ => base.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// 渲染返回类型（含内建联合）。
fn render_ret(ret: &zl_spec::StdRet) -> String {
    match ret {
        zl_spec::StdRet::Ty(t) => t.name().to_string(),
        zl_spec::StdRet::Ctx => "ctx".to_string(),
        zl_spec::StdRet::Union(parts) => parts
            .iter()
            .map(|p| match p {
                zl_spec::StdRetPart::Ty(t) => format!("Ok({})", t.name()),
                zl_spec::StdRetPart::Variant(v) => (*v).to_string(),
            })
            .collect::<Vec<_>>()
            .join(" | "),
    }
}

fn hover_text(body: &str, span: Span, text: &str) -> Json {
    Json::obj([
        (
            "contents",
            Json::obj([("kind", Json::str("markdown")), ("value", Json::str(body))]),
        ),
        ("range", range_json_with(span, text)),
    ])
}

/// 跳转到定义。
pub fn definition(proj: &Project, file: &FileAnalysis, text: &str, pos: Position) -> Option<Json> {
    let offset = byte_offset(text, pos);
    let (ident, _span) = ident_at(file, text, offset)?;

    // ① 本文件顶层符号
    if let Some(it) = file.analysis.items.iter().find(|i| i.name == ident) {
        if let Some(loc) = location_of_item(file, text, it) {
            return Some(loc);
        }
    }
    // ② state 字段
    for item in &file.analysis.items {
        if item.kind != zl_hir::ItemKind::State {
            continue;
        }
        if let Some(rec) = file
            .cst
            .child_of_kind(item.node, zl_syntax::SyntaxKind::RecordType)
        {
            for f in file
                .cst
                .children_of_kind(rec, zl_syntax::SyntaxKind::FieldDecl)
            {
                for t in file.cst.token_children(f) {
                    if t.kind != zl_syntax::SyntaxKind::Ident {
                        continue;
                    }
                    let name = &text[t.start as usize..t.end as usize];
                    if name == ident {
                        let span = t.span(file.file);
                        return Some(Json::obj([
                            ("uri", Json::str(file.uri.clone())),
                            ("range", range_json_with(span, text)),
                        ]));
                    }
                }
            }
        }
    }
    // ③ 跨模块：`别名.名字`
    let before = &text[..offset as usize];
    let alias = before
        .trim_end_matches(|c: char| c.is_alphanumeric() || c == '_')
        .trim_end()
        .strip_suffix('.')
        .map(|s| {
            s.chars()
                .rev()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<String>()
        })
        .unwrap_or_default();
    if !alias.is_empty() {
        if let Some((_, pkg)) = file.import_packages.iter().find(|(a, _)| *a == alias) {
            if let Some(target) = crate::project::find_module(proj, pkg) {
                if let Some(it) = target.analysis.items.iter().find(|i| i.name == ident) {
                    let ttext = &target_text(proj, target);
                    if let Some(loc) = location_of_item(target, ttext, it) {
                        return Some(loc);
                    }
                }
            }
        }
    }
    None
}

fn target_text<'a>(proj: &'a Project, file: &FileAnalysis) -> &'a str {
    proj.map
        .get(file.file)
        .map(|f| f.text())
        .unwrap_or_default()
}

/// 顶层符号的名字 token 位置。
fn location_of_item(file: &FileAnalysis, text: &str, it: &zl_hir::ItemInfo) -> Option<Json> {
    for t in file.cst.tokens_of(it.node) {
        if t.kind == zl_syntax::SyntaxKind::Ident
            && text[t.start as usize..t.end as usize] == it.name
        {
            return Some(Json::obj([
                ("uri", Json::str(file.uri.clone())),
                ("range", range_json_with(t.span(file.file), text)),
            ]));
        }
    }
    None
}

/// 文档符号（大纲）。
pub fn document_symbols(file: &FileAnalysis, text: &str) -> Vec<Json> {
    let mut out = Vec::new();
    for it in &file.analysis.items {
        if it.name.is_empty() {
            continue;
        }
        let span = item_span(file, it);
        let mut sym = vec![
            ("name", Json::str(it.name.clone())),
            ("kind", Json::int(symbol_kind(it.kind))),
            ("range", range_json_with(span, text)),
            (
                "selectionRange",
                selection_range(file, text, it).unwrap_or_else(|| range_json_with(span, text)),
            ),
        ];
        // state 的字段作为子符号
        if it.kind == zl_hir::ItemKind::State {
            let mut children = Vec::new();
            for (name, ty) in state_fields(file, text) {
                children.push(Json::obj([
                    ("name", Json::str(name)),
                    ("kind", Json::int(8)), // Field
                    ("detail", Json::str(ty)),
                    ("range", range_json_with(span, text)),
                    ("selectionRange", range_json_with(span, text)),
                ]));
            }
            if !children.is_empty() {
                sym.push(("children", Json::Arr(children)));
            }
        }
        out.push(Json::obj(sym));
    }
    out
}

/// 顶层符号的整体区间。
fn item_span(file: &FileAnalysis, it: &zl_hir::ItemInfo) -> Span {
    file.cst.span(it.node)
}

/// 顶层符号名字的区间。
fn selection_range(file: &FileAnalysis, text: &str, it: &zl_hir::ItemInfo) -> Option<Json> {
    for t in file.cst.tokens_of(it.node) {
        if t.kind == zl_syntax::SyntaxKind::Ident
            && text[t.start as usize..t.end as usize] == it.name
        {
            return Some(range_json_with(t.span(file.file), text));
        }
    }
    None
}

fn symbol_kind(kind: zl_hir::ItemKind) -> i64 {
    match kind {
        zl_hir::ItemKind::Fn => 12,     // Function
        zl_hir::ItemKind::Type => 5,    // Class
        zl_hir::ItemKind::Const => 14,  // Constant
        zl_hir::ItemKind::State => 8,   // Field
        zl_hir::ItemKind::Periph => 13, // Variable
        zl_hir::ItemKind::Pin => 13,
        zl_hir::ItemKind::Task => 12,
        zl_hir::ItemKind::Event => 12,
        zl_hir::ItemKind::Interrupt => 12,
        zl_hir::ItemKind::Test => 12,
    }
}

/// 带文本的 Range 换算。
pub fn range_json_with(span: Span, text: &str) -> Json {
    let idx = LineIndex::new(text);
    let start = idx.position(text, span.start);
    let end = idx.position(text, span.end);
    range_to_json(Range { start, end })
}

fn range_to_json(r: Range) -> Json {
    Json::obj([
        (
            "start",
            Json::obj([
                ("line", Json::int(r.start.line)),
                ("character", Json::int(r.start.character)),
            ]),
        ),
        (
            "end",
            Json::obj([
                ("line", Json::int(r.end.line)),
                ("character", Json::int(r.end.character)),
            ]),
        ),
    ])
}

/// `format_checked` 的结构化结果：区分「无需改动」与「安全网拦截」。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatOutcome {
    /// 已符合格式，无需改动。
    Unchanged,
    /// 格式化完成，且格式化前后非 trivia token 序列完全一致。
    Formatted(String),
    /// 安全网拦截：格式化前后非 trivia token 序列不一致，拒绝修改。
    TokenMismatch,
}

/// 格式化：按括号深度重排缩进（返回结构化结果，供 CLI 区分「无改动」与「安全网拦截」）。
///
/// **安全网**：格式化前后的**非 trivia token 序列必须完全一致**，
/// 否则返回 [`FormatOutcome::TokenMismatch`]（宁可不格式化，也不能改坏代码）。
pub fn format_checked(text: &str) -> FormatOutcome {
    let before: Vec<(zl_syntax::SyntaxKind, String)> = zl_syntax::lex(zl_text::FileId(0), text)
        .tokens
        .iter()
        .filter(|t| !t.is_trivia())
        .map(|t| (t.kind, text[t.start as usize..t.end as usize].to_string()))
        .collect();

    let mut out = String::new();
    let mut depth: i32 = 0;
    let mut blank_run = 0;
    for raw in text.lines() {
        let line = raw.trim_end();
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            blank_run += 1;
            if blank_run <= 1 {
                out.push('\n');
            }
            continue;
        }
        blank_run = 0;
        // 以 `}` 开头的行先减少缩进
        let leading_close = trimmed.starts_with('}');
        if leading_close {
            depth = (depth - 1).max(0);
        }
        for _ in 0..depth {
            out.push_str("  ");
        }
        out.push_str(trimmed);
        out.push('\n');
        // 统计该行的括号净变化（忽略字符串与注释内的括号——用词法结果更准，
        // 这里用简化的启发式：只数行尾/行首的括号，已经足够覆盖本语言的项目风格）
        let opens = trimmed.chars().filter(|c| *c == '{').count() as i32;
        let closes = trimmed.chars().filter(|c| *c == '}').count() as i32;
        depth += opens - closes;
        if leading_close {
            depth += 1; // 上面已经减过一次
        }
        depth = depth.max(0);
    }

    // 去掉重复的结尾换行，保证文件以单个换行结束
    while out.ends_with("\n\n") {
        out.pop();
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }

    // 安全网：token 序列必须一模一样
    let after: Vec<(zl_syntax::SyntaxKind, String)> = zl_syntax::lex(zl_text::FileId(0), &out)
        .tokens
        .iter()
        .filter(|t| !t.is_trivia())
        .map(|t| (t.kind, out[t.start as usize..t.end as usize].to_string()))
        .collect();
    if before != after {
        return FormatOutcome::TokenMismatch;
    }
    if out == text {
        return FormatOutcome::Unchanged;
    }
    FormatOutcome::Formatted(out)
}

/// 格式化：按括号深度重排缩进。
///
/// **安全网**：格式化前后的**非 trivia token 序列必须完全一致**，
/// 否则返回 `None`（宁可不格式化，也不能改坏代码）。
pub fn format(text: &str) -> Option<String> {
    match format_checked(text) {
        FormatOutcome::Formatted(s) => Some(s),
        FormatOutcome::Unchanged | FormatOutcome::TokenMismatch => None,
    }
}

/// 语义高亮 token 类型表（与 `initialize` 的 `semanticTokensProvider.legend.tokenTypes` 严格对应）。
pub const SEMANTIC_TOKEN_TYPES: &[&str] = &[
    "keyword",   // 0
    "type",      // 1
    "function",  // 2
    "variable",  // 3
    "parameter", // 4
    "property",  // 5
    "number",    // 6
    "string",    // 7
    "comment",   // 8
    "operator",  // 9
];

/// 语义高亮 token 修饰符位表（与 `legend.tokenModifiers` 严格对应）。
pub const SEMANTIC_TOKEN_MODIFIERS: &[&str] = &[
    "declaration", // bit 0 (1 << 0)
    "readonly",    // bit 1 (1 << 1)
];

const ST_KEYWORD: u32 = 0;
const ST_TYPE: u32 = 1;
const ST_FUNCTION: u32 = 2;
const ST_VARIABLE: u32 = 3;
const ST_PARAMETER: u32 = 4;
const ST_PROPERTY: u32 = 5;
const ST_NUMBER: u32 = 6;
const ST_STRING: u32 = 7;
const ST_COMMENT: u32 = 8;
const ST_OPERATOR: u32 = 9;

const MOD_DECLARATION: u32 = 1 << 0;
const MOD_READONLY: u32 = 1 << 1;

/// 符号解析目标：走 HIR/CST 符号表，不用正则。
#[derive(Debug, Clone, PartialEq, Eq)]
enum SymbolTarget {
    /// 顶层符号（`fn` / `type` / `const` / `state` / `periph` / `pin`）。
    TopLevel {
        def_file: zl_text::FileId,
        name: String,
    },
    /// `state` 字段。
    StateField {
        def_file: zl_text::FileId,
        name: String,
    },
    /// 函数局部绑定（形参或 `let`）。
    Local {
        def_file: zl_text::FileId,
        fn_node: zl_syntax::NodeId,
        name: String,
    },
}

/// 收集某个 `FnDecl` 节点内声明的所有局部名（形参名与 `let` 绑定名）及其声明 token 区间。
fn fn_local_decls(
    file: &FileAnalysis,
    text: &str,
    fn_node: zl_syntax::NodeId,
) -> Vec<(String, Span)> {
    let mut out = Vec::new();
    for node in file.cst.descendants(fn_node) {
        let kind = file.cst.kind(node);
        if kind == zl_syntax::SyntaxKind::Param || kind == zl_syntax::SyntaxKind::LetStmt {
            if let Some(tok) = file
                .cst
                .token_children(node)
                .find(|t| t.kind == zl_syntax::SyntaxKind::Ident)
            {
                let name = text[tok.start as usize..tok.end as usize].to_string();
                out.push((name, tok.span(file.file)));
            }
        }
    }
    out
}

/// 找包含 `offset` 的 `FnDecl` 节点。
fn enclosing_fn(file: &FileAnalysis, offset: u32) -> Option<zl_syntax::NodeId> {
    let root = file.cst.root();
    for node in file.cst.descendants(root) {
        if file.cst.kind(node) == zl_syntax::SyntaxKind::FnDecl {
            let sp = file.cst.span(node);
            if sp.start <= offset && offset <= sp.end {
                return Some(node);
            }
        }
    }
    None
}

/// 收集文件中 `state` 字段的声明 token（名字 + 区间）。
fn state_field_decls(file: &FileAnalysis, text: &str) -> Vec<(String, Span)> {
    let mut out = Vec::new();
    for item in &file.analysis.items {
        if item.kind != zl_hir::ItemKind::State {
            continue;
        }
        if let Some(rec) = file
            .cst
            .child_of_kind(item.node, zl_syntax::SyntaxKind::RecordType)
        {
            for f in file
                .cst
                .children_of_kind(rec, zl_syntax::SyntaxKind::FieldDecl)
            {
                if let Some(tok) = file
                    .cst
                    .token_children(f)
                    .find(|t| t.kind == zl_syntax::SyntaxKind::Ident)
                {
                    let name = text[tok.start as usize..tok.end as usize].to_string();
                    out.push((name, tok.span(file.file)));
                }
            }
        }
    }
    out
}

/// 在文件的非 trivia token 序列里找包含 `offset` 的 `Ident` token（不含关键字），
/// 并返回它之前紧邻的「接收者.」前缀（若有）。
fn ident_token_with_receiver(
    file: &FileAnalysis,
    text: &str,
    offset: u32,
) -> Option<(String, Span, Option<String>)> {
    let toks: Vec<zl_syntax::Token> = file
        .cst
        .tokens_of(file.cst.root())
        .into_iter()
        .filter(|t| !t.is_trivia() && t.kind != zl_syntax::SyntaxKind::Eof)
        .collect();
    let idx = toks.iter().position(|t| {
        t.kind == zl_syntax::SyntaxKind::Ident && t.start <= offset && offset <= t.end
    })?;
    let tok = toks[idx];
    let name = text[tok.start as usize..tok.end as usize].to_string();
    let recv = if idx >= 2 && toks[idx - 1].kind == zl_syntax::SyntaxKind::Dot {
        let prev = toks[idx - 2];
        if prev.kind == zl_syntax::SyntaxKind::Ident || prev.kind == zl_syntax::SyntaxKind::KwState
        {
            Some(text[prev.start as usize..prev.end as usize].to_string())
        } else {
            None
        }
    } else {
        None
    };
    Some((name, tok.span(file.file), recv))
}

/// 将光标位置解析为语义符号目标（HIR/CST）。
fn resolve_symbol(
    proj: &Project,
    file: &FileAnalysis,
    text: &str,
    pos: Position,
) -> Option<(SymbolTarget, Span)> {
    let offset = byte_offset(text, pos);
    let (ident, span, recv) = ident_token_with_receiver(file, text, offset)?;

    // ① 成员形式：`state.<field>` 或 `<alias>.<item>`
    if let Some(recv) = recv {
        if recv == "state" {
            if state_field_decls(file, text)
                .iter()
                .any(|(n, _)| n == &ident)
            {
                return Some((
                    SymbolTarget::StateField {
                        def_file: file.file,
                        name: ident,
                    },
                    span,
                ));
            }
            return None;
        }
        if let Some((_, pkg)) = file.import_packages.iter().find(|(a, _)| *a == recv) {
            if let Some(target) = crate::project::find_module(proj, pkg) {
                if target.analysis.items.iter().any(|i| i.name == ident) {
                    return Some((
                        SymbolTarget::TopLevel {
                            def_file: target.file,
                            name: ident,
                        },
                        span,
                    ));
                }
            }
        }
        return None;
    }

    // ② `state` 字段声明位置
    if state_field_decls(file, text)
        .iter()
        .any(|(n, sp)| n == &ident && sp.start == span.start && sp.end == span.end)
    {
        return Some((
            SymbolTarget::StateField {
                def_file: file.file,
                name: ident,
            },
            span,
        ));
    }

    // ③ 局部绑定（函数形参 / `let`）
    if let Some(fn_node) = enclosing_fn(file, offset) {
        if fn_local_decls(file, text, fn_node)
            .iter()
            .any(|(n, _)| n == &ident)
        {
            return Some((
                SymbolTarget::Local {
                    def_file: file.file,
                    fn_node,
                    name: ident,
                },
                span,
            ));
        }
    }

    // ④ 本文件顶层符号
    if file.analysis.items.iter().any(|i| i.name == ident) {
        return Some((
            SymbolTarget::TopLevel {
                def_file: file.file,
                name: ident,
            },
            span,
        ));
    }

    None
}

/// 顶层符号声明处名字 token 的区间。
fn item_name_span(file: &FileAnalysis, text: &str, name: &str) -> Option<Span> {
    let it = file.analysis.items.iter().find(|i| i.name == name)?;
    for t in file.cst.tokens_of(it.node) {
        if t.kind == zl_syntax::SyntaxKind::Ident && &text[t.start as usize..t.end as usize] == name
        {
            return Some(t.span(file.file));
        }
    }
    None
}

/// 收集某个符号在全工程内的所有引用位置 `(FileId, Span)`。
fn collect_references(
    proj: &Project,
    target: &SymbolTarget,
    include_declaration: bool,
) -> Vec<(zl_text::FileId, Span)> {
    let mut out: Vec<(zl_text::FileId, Span)> = Vec::new();
    match target {
        SymbolTarget::TopLevel { def_file, name } => {
            // ① 定义所在文件内的声明与直接引用（避开成员访问 `.name` 与被局部遮蔽的函数体）
            if let Some(df) = proj.file_by_id(*def_file) {
                let dtext = target_text(proj, df);
                let decl_span = item_name_span(df, dtext, name);
                let shadowed_fns: Vec<Span> = df
                    .cst
                    .descendants(df.cst.root())
                    .into_iter()
                    .filter(|n| df.cst.kind(*n) == zl_syntax::SyntaxKind::FnDecl)
                    .filter(|n| {
                        fn_local_decls(df, dtext, *n)
                            .iter()
                            .any(|(ln, _)| ln == name)
                    })
                    .map(|n| df.cst.span(n))
                    .collect();
                let toks: Vec<zl_syntax::Token> = df
                    .cst
                    .tokens_of(df.cst.root())
                    .into_iter()
                    .filter(|t| !t.is_trivia() && t.kind != zl_syntax::SyntaxKind::Eof)
                    .collect();
                for (i, t) in toks.iter().enumerate() {
                    if t.kind != zl_syntax::SyntaxKind::Ident {
                        continue;
                    }
                    if &dtext[t.start as usize..t.end as usize] != name {
                        continue;
                    }
                    // 排除 `.name` 成员访问
                    if i > 0 && toks[i - 1].kind == zl_syntax::SyntaxKind::Dot {
                        continue;
                    }
                    let sp = t.span(df.file);
                    let is_decl = decl_span
                        .map(|d| d.start == sp.start && d.end == sp.end)
                        .unwrap_or(false);
                    if is_decl {
                        if include_declaration {
                            out.push((df.file, sp));
                        }
                        continue;
                    }
                    // 若落在声明了同名局部变量的函数体内，则该处指向局部变量而非顶层符号
                    if shadowed_fns
                        .iter()
                        .any(|fsp| fsp.start <= sp.start && sp.end <= fsp.end)
                    {
                        continue;
                    }
                    out.push((df.file, sp));
                }
            }

            // ② 跨文件引用：其它文件里通过 `<alias>.<name>` 访问 `def_file`
            for f in &proj.files {
                let aliases: Vec<&str> = f
                    .import_packages
                    .iter()
                    .filter_map(|(alias, pkg)| {
                        let m = crate::project::find_module(proj, pkg)?;
                        if m.file == *def_file {
                            Some(alias.as_str())
                        } else {
                            None
                        }
                    })
                    .collect();
                if aliases.is_empty() {
                    continue;
                }
                let ftext = target_text(proj, f);
                let toks: Vec<zl_syntax::Token> = f
                    .cst
                    .tokens_of(f.cst.root())
                    .into_iter()
                    .filter(|t| !t.is_trivia() && t.kind != zl_syntax::SyntaxKind::Eof)
                    .collect();
                for i in 2..toks.len() {
                    if toks[i].kind == zl_syntax::SyntaxKind::Ident
                        && toks[i - 1].kind == zl_syntax::SyntaxKind::Dot
                        && toks[i - 2].kind == zl_syntax::SyntaxKind::Ident
                    {
                        let recv = &ftext[toks[i - 2].start as usize..toks[i - 2].end as usize];
                        let mem = &ftext[toks[i].start as usize..toks[i].end as usize];
                        if mem == name && aliases.contains(&recv) {
                            out.push((f.file, toks[i].span(f.file)));
                        }
                    }
                }
            }
        }
        SymbolTarget::StateField { def_file, name } => {
            if let Some(df) = proj.file_by_id(*def_file) {
                let dtext = target_text(proj, df);
                if include_declaration {
                    for (n, sp) in state_field_decls(df, dtext) {
                        if n == *name {
                            out.push((df.file, sp));
                        }
                    }
                }
                let toks: Vec<zl_syntax::Token> = df
                    .cst
                    .tokens_of(df.cst.root())
                    .into_iter()
                    .filter(|t| !t.is_trivia() && t.kind != zl_syntax::SyntaxKind::Eof)
                    .collect();
                for i in 2..toks.len() {
                    if toks[i].kind == zl_syntax::SyntaxKind::Ident
                        && toks[i - 1].kind == zl_syntax::SyntaxKind::Dot
                        && toks[i - 2].kind == zl_syntax::SyntaxKind::KwState
                        && &dtext[toks[i].start as usize..toks[i].end as usize] == name
                    {
                        out.push((df.file, toks[i].span(df.file)));
                    }
                }
            }
        }
        SymbolTarget::Local {
            def_file,
            fn_node,
            name,
        } => {
            if let Some(df) = proj.file_by_id(*def_file) {
                let dtext = target_text(proj, df);
                let decl_spans: Vec<Span> = fn_local_decls(df, dtext, *fn_node)
                    .into_iter()
                    .filter(|(n, _)| n == name)
                    .map(|(_, sp)| sp)
                    .collect();
                let toks: Vec<zl_syntax::Token> = df
                    .cst
                    .tokens_of(*fn_node)
                    .into_iter()
                    .filter(|t| !t.is_trivia() && t.kind != zl_syntax::SyntaxKind::Eof)
                    .collect();
                for (i, t) in toks.iter().enumerate() {
                    if t.kind != zl_syntax::SyntaxKind::Ident {
                        continue;
                    }
                    if &dtext[t.start as usize..t.end as usize] != name {
                        continue;
                    }
                    if i > 0 && toks[i - 1].kind == zl_syntax::SyntaxKind::Dot {
                        continue;
                    }
                    let sp = t.span(df.file);
                    let is_decl = decl_spans
                        .iter()
                        .any(|d| d.start == sp.start && d.end == sp.end);
                    if is_decl && !include_declaration {
                        continue;
                    }
                    out.push((df.file, sp));
                }
            }
        }
    }
    out
}

/// 引用查找（`textDocument/references`）：返回全部引用位置（含跨文件）。
pub fn references(
    proj: &Project,
    file: &FileAnalysis,
    text: &str,
    pos: Position,
    include_declaration: bool,
) -> Vec<Json> {
    let Some((target, _)) = resolve_symbol(proj, file, text, pos) else {
        return Vec::new();
    };
    collect_references(proj, &target, include_declaration)
        .into_iter()
        .filter_map(|(fid, sp)| {
            let f = proj.file_by_id(fid)?;
            let ftext = target_text(proj, f);
            Some(Json::obj([
                ("uri", Json::str(f.uri.clone())),
                ("range", range_json_with(sp, ftext)),
            ]))
        })
        .collect()
}

/// 校验新名字是否合法标识符（且不与语言保留字冲突）。
fn validate_rename_ident(new_name: &str) -> Result<(), String> {
    if new_name.is_empty() {
        return Err("重命名目标不能为空".to_string());
    }
    let mut chars = new_name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => {
            return Err(format!(
                "`{new_name}` 不是合法标识符（必须以字母或下划线开头）"
            ));
        }
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("`{new_name}` 包含非法标识符字符"));
    }
    if zl_syntax::SyntaxKind::KEYWORDS.contains(&new_name) {
        return Err(format!("不能重命名为关键字 `{new_name}`"));
    }
    Ok(())
}

/// 预检重命名（`textDocument/prepareRename`）：返回可重命名符号的区间与占位名。
pub fn prepare_rename(
    proj: &Project,
    file: &FileAnalysis,
    text: &str,
    pos: Position,
) -> Option<Json> {
    let (target, span) = resolve_symbol(proj, file, text, pos)?;
    let placeholder = match target {
        SymbolTarget::TopLevel { name, .. }
        | SymbolTarget::StateField { name, .. }
        | SymbolTarget::Local { name, .. } => name,
    };
    Some(Json::obj([
        ("range", range_json_with(span, text)),
        ("placeholder", Json::str(placeholder)),
    ]))
}

/// 重命名（`textDocument/rename`）：返回 `WorkspaceEdit`；若会破坏语义则返回错误原因。
pub fn rename(
    proj: &Project,
    file: &FileAnalysis,
    text: &str,
    pos: Position,
    new_name: &str,
) -> Result<Json, String> {
    validate_rename_ident(new_name)?;
    let (target, _) = resolve_symbol(proj, file, text, pos)
        .ok_or_else(|| "光标处没有可重命名的符号".to_string())?;

    // 检查是否与同作用域内已有定义冲突
    match &target {
        SymbolTarget::TopLevel { def_file, name } => {
            if new_name != name {
                if let Some(df) = proj.file_by_id(*def_file) {
                    if df.analysis.items.iter().any(|i| i.name == new_name) {
                        return Err(format!(
                            "重命名冲突：当前模块已存在同名顶层符号 `{new_name}`"
                        ));
                    }
                }
            }
        }
        SymbolTarget::StateField { def_file, name } => {
            if new_name != name {
                if let Some(df) = proj.file_by_id(*def_file) {
                    let dtext = target_text(proj, df);
                    if state_field_decls(df, dtext)
                        .iter()
                        .any(|(n, _)| n == new_name)
                    {
                        return Err(format!("重命名冲突：state 已存在同名字段 `{new_name}`"));
                    }
                }
            }
        }
        SymbolTarget::Local {
            def_file,
            fn_node,
            name,
        } => {
            if new_name != name {
                if let Some(df) = proj.file_by_id(*def_file) {
                    let dtext = target_text(proj, df);
                    if fn_local_decls(df, dtext, *fn_node)
                        .iter()
                        .any(|(n, _)| n == new_name)
                    {
                        return Err(format!(
                            "重命名冲突：当前函数内已存在同名局部变量 `{new_name}`"
                        ));
                    }
                }
            }
        }
    }

    let refs = collect_references(proj, &target, true);
    let mut by_uri: std::collections::BTreeMap<String, Vec<(u32, Json)>> =
        std::collections::BTreeMap::new();
    for (fid, sp) in refs {
        let Some(f) = proj.file_by_id(fid) else {
            continue;
        };
        let ftext = target_text(proj, f);
        by_uri.entry(f.uri.clone()).or_default().push((
            sp.start,
            Json::obj([
                ("range", range_json_with(sp, ftext)),
                ("newText", Json::str(new_name)),
            ]),
        ));
    }

    let mut changes = std::collections::BTreeMap::new();
    for (uri, mut edits) in by_uri {
        edits.sort_by_key(|(start, _)| *start);
        changes.insert(uri, Json::Arr(edits.into_iter().map(|(_, e)| e).collect()));
    }
    Ok(Json::obj([("changes", Json::Obj(changes))]))
}

/// 将绝对 `(line, start_char, length, token_type, token_modifiers)` 编码为 LSP 增量格式。
///
/// LSP 3.17 规范：
/// - `deltaLine = line - prev_line`
/// - 若 `deltaLine == 0`：`deltaStartChar = start_char - prev_start_char`
/// - 若 `deltaLine > 0`：`deltaStartChar = start_char`（新行从列 0 起算）
pub fn encode_semantic_tokens(tokens: &[(u32, u32, u32, u32, u32)]) -> Vec<u32> {
    let mut data = Vec::with_capacity(tokens.len() * 5);
    let mut prev_line = 0u32;
    let mut prev_char = 0u32;
    for &(line, start_char, length, token_type, modifiers) in tokens {
        if length == 0 {
            continue;
        }
        let delta_line = line.saturating_sub(prev_line);
        let delta_start = if delta_line == 0 {
            start_char.saturating_sub(prev_char)
        } else {
            start_char
        };
        data.push(delta_line);
        data.push(delta_start);
        data.push(length);
        data.push(token_type);
        data.push(modifiers);
        prev_line = line;
        prev_char = start_char;
    }
    data
}

fn is_primitive_type(name: &str) -> bool {
    matches!(
        name,
        "u8" | "u16"
            | "u32"
            | "u64"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "f32"
            | "bool"
            | "void"
            | "str"
    )
}

fn is_operator_kind(k: zl_syntax::SyntaxKind) -> bool {
    use zl_syntax::SyntaxKind::*;
    matches!(
        k,
        Eq | EqEq
            | NotEq
            | Lt
            | LtEq
            | Gt
            | GtEq
            | Plus
            | PlusPlus
            | Minus
            | Tilde
            | Star
            | Slash
            | Percent
            | Shl
            | Shr
            | PlusWrap
            | MinusWrap
            | StarWrap
            | PlusSat
            | MinusSat
            | StarSat
            | PlusChk
            | MinusChk
            | StarChk
            | Arrow
            | FatArrow
            | Pipe
            | DotDot
    )
}

/// 语义高亮（`textDocument/semanticTokens/full`）：基于词法 + CST/HIR 符号表产出增量编码。
pub fn semantic_tokens_full(file: &FileAnalysis, text: &str) -> Json {
    let idx = LineIndex::new(text);

    // 收集本文件符号分类与声明位置（来自 HIR + CST）
    let mut fn_names = std::collections::BTreeSet::new();
    let mut type_names = std::collections::BTreeSet::new();
    let mut const_names = std::collections::BTreeSet::new();
    let mut decl_starts = std::collections::BTreeSet::new();

    for it in &file.analysis.items {
        if it.name.is_empty() {
            continue;
        }
        match it.kind {
            zl_hir::ItemKind::Fn => {
                fn_names.insert(it.name.as_str());
            }
            zl_hir::ItemKind::Type | zl_hir::ItemKind::State => {
                type_names.insert(it.name.as_str());
            }
            zl_hir::ItemKind::Const => {
                const_names.insert(it.name.as_str());
            }
            _ => {}
        }
        if let Some(sp) = item_name_span(file, text, &it.name) {
            decl_starts.insert(sp.start);
        }
    }

    let mut param_names = std::collections::BTreeSet::new();
    let mut state_field_starts = std::collections::BTreeSet::new();
    for (_, sp) in state_field_decls(file, text) {
        state_field_starts.insert(sp.start);
        decl_starts.insert(sp.start);
    }
    for node in file.cst.descendants(file.cst.root()) {
        if file.cst.kind(node) == zl_syntax::SyntaxKind::Param {
            if let Some(tok) = file
                .cst
                .token_children(node)
                .find(|t| t.kind == zl_syntax::SyntaxKind::Ident)
            {
                param_names.insert(&text[tok.start as usize..tok.end as usize]);
                decl_starts.insert(tok.start);
            }
        } else if file.cst.kind(node) == zl_syntax::SyntaxKind::LetStmt {
            if let Some(tok) = file
                .cst
                .token_children(node)
                .find(|t| t.kind == zl_syntax::SyntaxKind::Ident)
            {
                decl_starts.insert(tok.start);
            }
        }
    }

    let lexed = zl_syntax::lex(file.file, text);
    let mut raw: Vec<(u32, u32, u32, u32, u32)> = Vec::new();
    let mut prev_non_trivia: Option<zl_syntax::SyntaxKind> = None;

    for tok in &lexed.tokens {
        if tok.kind == zl_syntax::SyntaxKind::Whitespace || tok.kind == zl_syntax::SyntaxKind::Eof {
            continue;
        }
        let slice = &text[tok.start as usize..tok.end as usize];
        let (tt, mut mods) = match tok.kind {
            zl_syntax::SyntaxKind::LineComment | zl_syntax::SyntaxKind::BlockComment => {
                // LSP 语义 token 不允许跨行：多行块注释按行拆成独立片段
                let mut cur_byte = tok.start as usize;
                for seg in slice.split('\n') {
                    let seg_clean = seg.trim_end_matches('\r');
                    if !seg_clean.is_empty() {
                        let p = idx.position(text, cur_byte as u32);
                        let len_utf16 = seg_clean.encode_utf16().count() as u32;
                        raw.push((p.line, p.character, len_utf16, ST_COMMENT, 0));
                    }
                    cur_byte += seg.len() + 1;
                }
                continue;
            }
            zl_syntax::SyntaxKind::Str => (ST_STRING, 0),
            zl_syntax::SyntaxKind::Int
            | zl_syntax::SyntaxKind::Float
            | zl_syntax::SyntaxKind::Duration => (ST_NUMBER, 0),
            k if k.is_keyword() => (ST_KEYWORD, 0),
            k if is_operator_kind(k) => (ST_OPERATOR, 0),
            zl_syntax::SyntaxKind::Ident => {
                let is_decl = decl_starts.contains(&tok.start);
                let after_dot = prev_non_trivia == Some(zl_syntax::SyntaxKind::Dot);
                let (t, mut m) = if state_field_starts.contains(&tok.start) || after_dot {
                    (ST_PROPERTY, 0)
                } else if is_primitive_type(slice) || type_names.contains(slice) {
                    (ST_TYPE, 0)
                } else if fn_names.contains(slice) || zl_spec::builtin(slice).is_some() {
                    (ST_FUNCTION, 0)
                } else if const_names.contains(slice) {
                    (ST_VARIABLE, MOD_READONLY)
                } else if param_names.contains(slice) {
                    (ST_PARAMETER, 0)
                } else {
                    (ST_VARIABLE, 0)
                };
                if is_decl {
                    m |= MOD_DECLARATION;
                }
                (t, m)
            }
            _ => {
                prev_non_trivia = Some(tok.kind);
                continue;
            }
        };

        let p = idx.position(text, tok.start);
        let len_utf16 = slice.encode_utf16().count() as u32;
        if len_utf16 > 0 {
            if tt == ST_KEYWORD {
                mods = 0;
            }
            raw.push((p.line, p.character, len_utf16, tt, mods));
        }
        prev_non_trivia = Some(tok.kind);
    }

    let encoded = encode_semantic_tokens(&raw);
    Json::obj([(
        "data",
        Json::Arr(encoded.into_iter().map(|v| Json::int(v as i64)).collect()),
    )])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_keyword_has_hover_doc() {
        for kw in zl_syntax::SyntaxKind::KEYWORDS {
            assert!(
                keyword_doc(kw).is_some(),
                "关键字 `{kw}` 没有悬停说明（KEYWORD_DOCS 要跟上）"
            );
        }
        assert_eq!(
            KEYWORD_DOCS.len(),
            zl_syntax::SyntaxKind::KEYWORDS.len(),
            "说明条数与关键字数量不一致"
        );
    }

    /// `state S = { … }` 的字段必须能被读出来（补全依赖它）。
    #[test]
    fn reads_state_fields() {
        let src = "state S = {\n  lux: u16 = 0\n  lit: bool = false\n}\n\nfn f() -> u16 {\n  state.lux\n}\n";
        let dir = std::env::temp_dir().join(format!("zl-lsp-fields-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("main.zl"), src).unwrap();
        let proj =
            crate::project::analyze(&dir.join("main.zl"), &std::collections::BTreeMap::new());
        let file = proj.files.last().unwrap();
        let fields = state_fields(file, src);
        assert_eq!(
            fields,
            vec![
                ("lux".to_string(), "u16".to_string()),
                ("lit".to_string(), "bool".to_string())
            ],
            "state 字段解析失败"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn formats_indentation_and_is_idempotent() {
        let src = "state S = {\n      lux: u16 = 0\n            }\n\n\n\nfn f() -> u16 {\n  state.lux\n}\n";
        let out = format(src).expect("应能格式化");
        assert_eq!(
            out,
            "state S = {\n  lux: u16 = 0\n}\n\nfn f() -> u16 {\n  state.lux\n}\n"
        );
        // 幂等：再格式化不应变化
        assert_eq!(format(&out), None);
    }

    #[test]
    fn format_never_changes_tokens() {
        // 这段有嵌套与注释；无论如何，token 序列必须保持一致
        let src = "import \"zhul/bluepill\" as board\n\nperiph led: Gpio.Output on board.led1\n\nstate S = {\n        lit: bool = false\n}\n\nevery 100ms {\n        state.lit = not state.lit\n        led.set(state.lit)\n}\n";
        if let Some(out) = format(src) {
            let a: Vec<String> = zl_syntax::lex(zl_text::FileId(0), src)
                .tokens
                .iter()
                .filter(|t| !t.is_trivia())
                .map(|t| src[t.start as usize..t.end as usize].to_string())
                .collect();
            let b: Vec<String> = zl_syntax::lex(zl_text::FileId(0), &out)
                .tokens
                .iter()
                .filter(|t| !t.is_trivia())
                .map(|t| out[t.start as usize..t.end as usize].to_string())
                .collect();
            assert_eq!(a, b, "格式化不能改变 token 序列");
        }
    }

    #[test]
    fn semantic_tokens_delta_encoding_is_spec_compliant() {
        // 覆盖：同行增量、跨行绝对列、跳空行、修饰符位掩码
        let raw = vec![
            (0, 0, 2, ST_KEYWORD, 0),
            (0, 3, 4, ST_FUNCTION, MOD_DECLARATION),
            (0, 10, 3, ST_PARAMETER, MOD_DECLARATION),
            (2, 4, 5, ST_PROPERTY, 0),
            (2, 12, 1, ST_OPERATOR, 0),
            (5, 0, 1, ST_NUMBER, 0),
        ];
        let encoded = encode_semantic_tokens(&raw);
        assert_eq!(
            encoded,
            vec![
                // line 0, col 0 (delta 0, 0), len 2, keyword
                0,
                0,
                2,
                ST_KEYWORD,
                0,
                // line 0, col 3 (delta 0, 3-0=3), len 4, function+decl
                0,
                3,
                4,
                ST_FUNCTION,
                MOD_DECLARATION,
                // line 0, col 10 (delta 0, 10-3=7), len 3, parameter+decl
                0,
                7,
                3,
                ST_PARAMETER,
                MOD_DECLARATION,
                // line 2, col 4 (delta 2, abs col 4), len 5, property
                2,
                4,
                5,
                ST_PROPERTY,
                0,
                // line 2, col 12 (delta 0, 12-4=8), len 1, operator
                0,
                8,
                1,
                ST_OPERATOR,
                0,
                // line 5, col 0 (delta 3, abs col 0), len 1, number
                3,
                0,
                1,
                ST_NUMBER,
                0,
            ]
        );
    }

    #[test]
    fn rename_rejects_keyword_invalid_and_duplicate_names() {
        let src = "\
state S = {
  lux: u16 = 0
  lit: bool = false
}

fn foo(a: u16) -> u16 {
  let b = a + 1u16
  b
}

fn bar() -> u16 {
  foo(state.lux)
}
";
        let dir = std::env::temp_dir().join(format!("zl-lsp-rename-rej-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("main.zl");
        std::fs::write(&path, src).unwrap();
        let proj = crate::project::analyze(&path, &std::collections::BTreeMap::new());
        let file = proj.files.last().unwrap();

        // 1. 重命名为关键字 → 必须拒绝
        let err_kw = rename(&proj, file, src, Position::new(5, 3), "while");
        assert!(err_kw.is_err(), "不能重命名为关键字");
        assert!(err_kw.unwrap_err().contains("关键字"));

        // 2. 重命名为非法标识符 → 必须拒绝
        let err_bad = rename(&proj, file, src, Position::new(5, 3), "123bad");
        assert!(err_bad.is_err(), "不能重命名为非法标识符");

        // 3. 顶层符号重名冲突（foo → bar）→ 必须拒绝
        let err_dup_fn = rename(&proj, file, src, Position::new(5, 3), "bar");
        assert!(err_dup_fn.is_err(), "顶层重名必须拒绝");
        assert!(err_dup_fn.unwrap_err().contains("冲突"));

        // 4. state 字段重名冲突（lux → lit）→ 必须拒绝
        let err_dup_field = rename(&proj, file, src, Position::new(1, 3), "lit");
        assert!(err_dup_field.is_err(), "state 字段重名必须拒绝");

        // 5. 局部变量重名冲突（a → b）→ 必须拒绝
        let err_dup_local = rename(&proj, file, src, Position::new(5, 7), "b");
        assert!(err_dup_local.is_err(), "局部变量重名必须拒绝");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
