//! zl-diag —— 诊断模型、错误码、中英双语渲染（文本 / JSON）。
//!
//! 设计依据：[`docs/08-诊断接口与编辑器.md`](../../docs/08-诊断接口与编辑器.md)（错误码空间、JSON 契约、风格指南）
//! ｜ [`spec/diagnostics.json`](../../spec/diagnostics.json)（码表唯一来源）
//! ｜ [`spec/json-schema/diagnostics.schema.json`](../../spec/json-schema/diagnostics.schema.json)
//!
//! 码表由 `tools/gen-diagnostics.py` 生成到 [`codes`]，因此本 crate **不依赖 JSON 解析库**。

use std::fmt::Write as _;

use zl_text::{SourceMap, Span};

pub mod codes;

/// 诊断严重级。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// 错误：阻断构建（`zl check` 退出码 1）。
    Error,
    /// 警告：默认不阻断（`--strict` 时阻断）。
    Warning,
}

impl Severity {
    /// JSON 中使用的字面量（与 schema 的 `enum` 一致）。
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// 一处机器可应用的文本替换。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// 被替换的区间。
    pub span: Span,
    /// 替换后的文本。
    pub text: String,
}

/// 一条修复建议：可以整体应用（对 agent 尤其重要）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    /// 面向用户的标题，如「改为 every 1ms」。
    pub title: String,
    /// 按顺序应用的编辑。
    pub edits: Vec<Edit>,
}

/// 一条诊断。
///
/// 消息模板来自 [`codes`]，占位符用 [`Diagnostic::arg`] 填充。
#[derive(Debug, Clone)]
pub struct Diagnostic {
    info: &'static codes::CodeInfo,
    message: String,
    message_en: String,
    spans: Vec<Span>,
    notes: Vec<String>,
    fixes: Vec<Fix>,
    /// **模板里没有对应占位符的参数**（模板没地方放它们）。
    ///
    /// 为什么留着：`arg` 只在模板里有 `{key}` 时才替换文本；模板没写占位符时，
    /// 值以前**被静默丢掉** —— 于是 `E4002` 只说「数组下标越界」，
    /// 不说**哪个下标**、**多长**（实测踩到）。现在它们会在文本里作为一行细节出现：
    /// 机器读 JSON、人读文本，两边都不丢。
    unused_args: Vec<(String, String)>,
}

impl Diagnostic {
    /// 用码构造（消息取模板原文，占位符未填充）。
    ///
    /// 未登记的码会落到 [`codes::UNKNOWN`]，便于测试发现实现缺陷。
    pub fn new(code: &str) -> Self {
        let info = codes::lookup(code);
        Self {
            info,
            message: info.message.to_string(),
            message_en: info.message_en.to_string(),
            spans: Vec::new(),
            notes: Vec::new(),
            fixes: Vec::new(),
            unused_args: Vec::new(),
        }
    }

    /// 用码与主区间构造。
    pub fn at(code: &str, span: Span) -> Self {
        Self::new(code).span(span)
    }

    /// 用码 + 主区间 + 占位符实参构造（供语法层等上游把结构化错误变成诊断）。
    pub fn with_args(code: &str, span: Span, args: &[(&str, &str)]) -> Self {
        let mut d = Self::new(code).span(span);
        for (k, v) in args {
            d = d.arg(k, v);
        }
        d
    }

    /// 填充一个占位符（`{key}`），中英模板同时替换。
    pub fn arg(mut self, key: &str, value: impl AsRef<str>) -> Self {
        let pat = format!("{{{key}}}");
        let value = value.as_ref();
        let had = self.message.contains(&pat);
        self.message = self.message.replace(&pat, value);
        self.message_en = self.message_en.replace(&pat, value);
        if !had {
            // 模板没这个占位符 → 文本里没地方放，但**不能丢**（见字段注释）
            self.unused_args.push((key.to_string(), value.to_string()));
        }
        self
    }

    /// 模板里没有位置的参数（渲染时会作为一行细节出现；测试也用它）。
    pub fn unused_args(&self) -> &[(String, String)] {
        &self.unused_args
    }

    /// 追加一个位置。
    pub fn span(mut self, span: Span) -> Self {
        self.spans.push(span);
        self
    }

    /// 追加一条说明。
    pub fn note(mut self, text: impl Into<String>) -> Self {
        self.notes.push(text.into());
        self
    }

    /// 追加一条修复建议。
    pub fn fix(mut self, title: impl Into<String>, edits: Vec<Edit>) -> Self {
        self.fixes.push(Fix {
            title: title.into(),
            edits,
        });
        self
    }

    /// 错误码。
    pub fn code(&self) -> &'static str {
        self.info.code
    }

    /// 严重级。
    pub fn severity(&self) -> Severity {
        self.info.severity
    }

    /// 分类（如 `state`）。
    pub fn category(&self) -> &'static str {
        self.info.category
    }

    /// 定义该规则的位置（设计文档小节）。
    pub fn defined_in(&self) -> &'static str {
        self.info.defined_in
    }

    /// 编译器能否为该码给出机器可应用的修复。
    pub fn fixable(&self) -> bool {
        self.info.fixable
    }

    /// 中文消息（占位符已填充）。
    pub fn message(&self) -> &str {
        &self.message
    }

    /// 英文消息（占位符已填充）。
    pub fn message_en(&self) -> &str {
        &self.message_en
    }

    /// 全部位置。
    pub fn spans(&self) -> &[Span] {
        &self.spans
    }

    /// 全部说明。
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// 全部修复建议。
    pub fn fixes(&self) -> &[Fix] {
        &self.fixes
    }

    /// 是否是错误。
    pub fn is_error(&self) -> bool {
        self.severity() == Severity::Error
    }
}

/// 诊断集合，按加入顺序保存。
#[derive(Debug, Default, Clone)]
pub struct Diagnostics {
    items: Vec<Diagnostic>,
}

impl Diagnostics {
    /// 空集合。
    pub fn new() -> Self {
        Self::default()
    }

    /// 加入一条。
    pub fn push(&mut self, d: Diagnostic) {
        self.items.push(d);
    }

    /// 加入多条。
    pub fn extend(&mut self, ds: impl IntoIterator<Item = Diagnostic>) {
        self.items.extend(ds);
    }

    /// 全部诊断。
    pub fn items(&self) -> &[Diagnostic] {
        &self.items
    }

    /// 是否没有诊断。
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// 条数。
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 错误条数。
    pub fn error_count(&self) -> usize {
        self.items.iter().filter(|d| d.is_error()).count()
    }

    /// 警告条数。
    pub fn warning_count(&self) -> usize {
        self.items.len() - self.error_count()
    }

    /// 是否含错误。
    pub fn has_errors(&self) -> bool {
        self.items.iter().any(Diagnostic::is_error)
    }

    /// 按 `docs/08` 的退出码约定计算：有错误 → 1，否则 0。
    pub fn exit_code(&self) -> i32 {
        if self.has_errors() { 1 } else { 0 }
    }
}

/// 把诊断渲染成人类可读文本（rustc 风格：位置行 + 源码行 + 插入符）。
pub fn render_text(diags: &[Diagnostic], sources: &SourceMap) -> String {
    let mut out = String::new();
    for d in diags {
        let _ = writeln!(
            out,
            "{}[{}]: {}",
            d.severity().as_str(),
            d.code(),
            d.message()
        );
        for span in d.spans() {
            render_span(&mut out, *span, sources);
        }
        for n in d.notes() {
            let _ = writeln!(out, "   = note: {n}");
        }
        // 模板没写的参数：作为一行细节打出来，别让细节凭空消失
        if !d.unused_args().is_empty() {
            let kv: Vec<String> = d
                .unused_args()
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect();
            let _ = writeln!(out, "   = detail: {}", kv.join("、"));
        }
        for f in d.fixes() {
            let _ = writeln!(out, "   = help: {}", f.title);
        }
        out.push('\n');
    }
    out
}

fn render_span(out: &mut String, span: Span, sources: &SourceMap) {
    let Some(file) = sources.get(span.file) else {
        return;
    };
    let (line, col) = file.line_col(span.start);
    let _ = writeln!(out, "  --> {}:{line}:{col}", file.name());
    let Some(text) = file.line_text(line) else {
        return;
    };
    let gutter = line.to_string().len().max(2);
    let pad = " ".repeat(gutter);
    let _ = writeln!(out, "{pad} |");
    let _ = writeln!(out, "{line:>gutter$} | {text}");

    let start_char = col.saturating_sub(1) as usize;
    let (end_line, end_col) = file.line_col(span.end);
    let caret_len = if end_line == line {
        (end_col.saturating_sub(col)).max(1) as usize
    } else {
        text.chars().count().saturating_sub(start_char).max(1)
    };
    let _ = writeln!(
        out,
        "{pad} | {}{}",
        " ".repeat(start_char),
        "^".repeat(caret_len)
    );
}

/// 渲染成 `zl check --json` 的单条诊断对象（不含最外层文档）。
pub fn render_json_one(d: &Diagnostic, sources: &SourceMap, out: &mut String) {
    out.push('{');
    let _ = write!(out, "\"code\":{}", json_string(d.code()));
    let _ = write!(out, ",\"severity\":{}", json_string(d.severity().as_str()));
    let _ = write!(out, ",\"message\":{}", json_string(d.message()));
    let _ = write!(out, ",\"messageEn\":{}", json_string(d.message_en()));
    out.push_str(",\"spans\":[");
    for (i, span) in d.spans().iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let (line, col) = sources
            .get(span.file)
            .map(|f| f.line_col(span.start))
            .unwrap_or((1, 1));
        let name = sources
            .get(span.file)
            .map(|f| f.name())
            .unwrap_or("<unknown>");
        let _ = write!(
            out,
            "{{\"file\":{},\"byteStart\":{},\"byteEnd\":{},\"line\":{line},\"col\":{col}}}",
            json_string(name),
            span.start,
            span.end
        );
    }
    out.push(']');
    // 模板里没位置的参数也进 JSON：编辑器与脚本能拿到结构化细节（以前只在内存里丢掉了）
    out.push_str(",\"args\":{");
    for (i, (k, v)) in d.unused_args().iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_string(k));
        out.push(':');
        out.push_str(&json_string(v));
    }
    out.push('}');
    out.push_str(",\"notes\":[");
    for (i, n) in d.notes().iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&json_string(n));
    }
    out.push(']');
    out.push_str(",\"fixes\":[");
    for (i, f) in d.fixes().iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{{\"title\":{},\"edits\":[", json_string(&f.title));
        for (j, e) in f.edits.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            let _ = write!(
                out,
                "{{\"byteStart\":{},\"byteEnd\":{},\"text\":{}}}",
                e.span.start,
                e.span.end,
                json_string(&e.text)
            );
        }
        out.push_str("]}");
    }
    out.push(']');
    out.push('}');
}

/// 渲染成完整的 `zl check --json` 文档（字段与 schema 一致）。
pub fn render_json(
    diags: &[Diagnostic],
    sources: &SourceMap,
    target: Option<&str>,
    board: Option<&str>,
) -> String {
    let mut out = String::from("{\"schemaVersion\":\"1.0\"");
    let _ = write!(
        out,
        ",\"tool\":{}",
        json_string(concat!("zl ", env!("CARGO_PKG_VERSION")))
    );
    if let Some(t) = target {
        let _ = write!(out, ",\"target\":{}", json_string(t));
    }
    if let Some(b) = board {
        let _ = write!(out, ",\"board\":{}", json_string(b));
    }
    out.push_str(",\"diagnostics\":[");
    for (i, d) in diags.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        render_json_one(d, sources, &mut out);
    }
    out.push(']');
    let errors = diags.iter().filter(|d| d.is_error()).count();
    let warnings = diags.len() - errors;
    let _ = write!(
        out,
        ",\"summary\":{{\"errors\":{errors},\"warnings\":{warnings}}}"
    );
    let exit = if errors > 0 { 1 } else { 0 };
    let _ = write!(out, ",\"exitCode\":{exit}}}");
    out
}

/// 把字符串渲染成 JSON 字符串字面量（含转义）。
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use zl_text::FileId;

    fn sources() -> SourceMap {
        let mut map = SourceMap::new();
        map.add("main.zl", "state S = {\n  phase: Phase = Red\n}\n");
        map
    }

    #[test]
    fn arg_fills_both_languages() {
        let d = Diagnostic::new("E3007").arg("missing", "Yellow");
        assert!(d.message().contains("Yellow"), "{}", d.message());
        assert!(d.message_en().contains("Yellow"), "{}", d.message_en());
        assert_eq!(d.severity(), Severity::Error);
        assert_eq!(d.category(), "type");
        assert!(d.fixable());
        assert_eq!(d.defined_in(), "04 §8");
    }

    #[test]
    fn unknown_code_falls_back() {
        let d = Diagnostic::new("E9999");
        assert_eq!(d.code(), "E0000");
    }

    #[test]
    fn collection_counts_and_exit_code() {
        let mut ds = Diagnostics::new();
        assert!(ds.is_empty());
        assert_eq!(ds.exit_code(), 0);
        ds.push(Diagnostic::new("W3010"));
        assert_eq!((ds.error_count(), ds.warning_count()), (0, 1));
        assert_eq!(ds.exit_code(), 0);
        ds.push(Diagnostic::new("E3007"));
        assert_eq!((ds.error_count(), ds.warning_count()), (1, 1));
        assert_eq!(ds.exit_code(), 1);
        assert!(ds.has_errors());
        assert_eq!(ds.len(), 2);
    }

    #[test]
    fn text_rendering_has_location_and_caret() {
        let map = sources();
        // 第 2 行是 "  phase: Phase = Red"，行首在字节 12；"Phase" 位于字节 21..26
        let span = map.get(FileId(0)).unwrap().span(21, 26);
        let d = Diagnostic::at("E3010", span);
        let out = render_text(std::slice::from_ref(&d), &map);
        assert!(out.contains("error[E3010]"), "{out}");
        assert!(out.contains("--> main.zl:2:10"), "{out}");
        assert!(out.contains("phase: Phase = Red"), "{out}");
        assert!(out.contains("^^^^^"), "{out}");
    }

    #[test]
    fn json_rendering_matches_schema_shape() {
        let map = sources();
        let f = map.get(FileId(0)).unwrap();
        let d = Diagnostic::at("E1000", f.span(0, 7))
            .note("说明带\"引号\"与\n换行")
            .fix(
                "改写",
                vec![Edit {
                    span: f.span(0, 5),
                    text: "state".into(),
                }],
            );
        let json = render_json(
            std::slice::from_ref(&d),
            &map,
            Some("thumbv7m-none-eabi"),
            None,
        );
        assert!(json.contains("\"schemaVersion\":\"1.0\""));
        assert!(json.contains("\"code\":\"E1000\""));
        assert!(json.contains("\"severity\":\"error\""));
        assert!(json.contains("\"line\":1"));
        assert!(json.contains("\"fixes\":[{\"title\":\"改写\""));
        assert!(json.contains("\\\"引号\\\""));
        assert!(json.contains("\\n换行"));
        assert!(json.contains("\"summary\":{\"errors\":1,\"warnings\":0}"));
        assert!(json.contains("\"exitCode\":1"));
        assert!(!json.contains("\"board\""));
        assert_eq!(json.matches('{').count(), json.matches('}').count());
        assert_eq!(json.matches('[').count(), json.matches(']').count());
    }

    #[test]
    fn json_string_escapes() {
        assert_eq!(json_string("a\"b"), "\"a\\\"b\"");
        assert_eq!(json_string("a\\b"), "\"a\\\\b\"");
        assert_eq!(json_string("\u{1}"), "\"\\u0001\"");
    }
}

#[cfg(test)]
mod detail_tests {
    use super::*;

    /// S11：模板里没有对应占位符的 `arg`，**不能**被静默丢掉 —— 保存下来并在文本里作为细节行出现。
    ///
    /// 实测踩到：`E4002` 只说「数组下标越界」，不说**哪个下标**、**多长**，
    /// 因为它的模板没有占位符、而 `arg` 只在有占位符时才替换文本。
    #[test]
    fn args_without_a_placeholder_are_kept_and_rendered() {
        // E3002 的模板（「未知类型」）没有占位符
        let d = Diagnostic::new("E3002").arg("name", "Nope");
        assert_eq!(d.unused_args().len(), 1, "应把没处放的参数记下来");
        assert_eq!(d.unused_args()[0].0, "name");
        let text = render_text(&[d], &SourceMap::new());
        assert!(
            text.contains("= detail: name=Nope"),
            "文本里应出现细节行：{text}"
        );

        // 模板**有**占位符时走替换路径，不该进 unused
        let d2 = Diagnostic::new("E9312").arg("what", "没有 FPU");
        assert!(d2.unused_args().is_empty(), "有占位符时不该记 unused");
        assert!(d2.message().contains("没有 FPU"), "{}", d2.message());
    }
}
