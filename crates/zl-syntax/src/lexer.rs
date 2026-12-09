//! 词法分析：源文本 → token 流（含 trivia）。
//!
//! 规则来源：[`spec/syntax.md`](../../spec/syntax.md)§1。
//! 词法层**只做词法判断**：类型后缀与时间单位在此识别，类型检查留给 `zl-hir`。

use zl_text::{FileId, Span};

use crate::SyntaxError;
use crate::kinds::SyntaxKind;

/// 一个 token。文本不复制，用区间引用源文本。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    /// 种类。
    pub kind: SyntaxKind,
    /// 起始字节偏移。
    pub start: u32,
    /// 结束字节偏移（不含）。
    pub end: u32,
}

impl Token {
    /// 在本文件内构造区间。
    pub fn span(&self, file: FileId) -> Span {
        Span::new(file, self.start, self.end)
    }

    /// 取 token 文本。
    pub fn text<'a>(&self, src: &'a str) -> &'a str {
        &src[self.start as usize..self.end as usize]
    }

    /// 是否 trivia。
    pub fn is_trivia(&self) -> bool {
        self.kind.is_trivia()
    }
}

/// 词法结果。
#[derive(Debug, Clone)]
pub struct Lexed {
    /// 全部 token（含 trivia，按位置递增）。
    pub tokens: Vec<Token>,
    /// 词法错误（尚未变成诊断）。
    pub errors: Vec<SyntaxError>,
}

impl Lexed {
    /// 只要非 trivia 的 token。
    pub fn non_trivia(&self) -> impl Iterator<Item = Token> + '_ {
        self.tokens.iter().copied().filter(|t| !t.is_trivia())
    }

    /// `(种类, 文本)` 列表，跳过 trivia —— 测试与后续语法层都常用。
    pub fn pairs<'a>(&'a self, src: &'a str) -> Vec<(SyntaxKind, &'a str)> {
        self.non_trivia().map(|t| (t.kind, t.text(src))).collect()
    }

    /// 两个 token 之间是否隔着换行（语法层判断语句结束用）。
    pub fn has_newline_between(&self, src: &str, left_end: u32, right_start: u32) -> bool {
        src[left_end as usize..right_start as usize].contains('\n')
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn is_type_suffix(s: &str) -> bool {
    matches!(
        s,
        "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64"
    )
}

fn is_time_unit(s: &str) -> bool {
    matches!(s, "ns" | "us" | "ms" | "s")
}

/// 对一个源文件做词法分析。
pub fn lex(file: FileId, src: &str) -> Lexed {
    Lexer {
        file,
        src,
        bytes: src.as_bytes(),
        pos: 0,
        tokens: Vec::new(),
        errors: Vec::new(),
    }
    .run()
}

struct Lexer<'a> {
    file: FileId,
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    tokens: Vec<Token>,
    errors: Vec<SyntaxError>,
}

impl<'a> Lexer<'a> {
    fn span(&self, start: usize, end: usize) -> Span {
        Span::new(self.file, start as u32, end as u32)
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.pos + ahead).copied()
    }

    fn push(&mut self, kind: SyntaxKind, start: usize, end: usize) {
        self.tokens.push(Token {
            kind,
            start: start as u32,
            end: end as u32,
        });
    }

    fn error(&mut self, code: &'static str, start: usize, end: usize) {
        self.errors
            .push(SyntaxError::new(code, self.span(start, end)));
    }

    fn run(mut self) -> Lexed {
        while self.pos < self.bytes.len() {
            let start = self.pos;
            let b = self.bytes[self.pos];
            match b {
                b' ' | b'\t' | b'\r' | b'\n' => self.whitespace(),
                b'/' if self.peek(1) == Some(b'/') => self.line_comment(),
                b'/' if self.peek(1) == Some(b'*') => self.block_comment(),
                b'"' => self.string(),
                _ if is_ident_start(b) => self.ident_or_keyword(),
                _ if b.is_ascii_digit() => self.number(),
                _ => self.punct(),
            }
            if self.pos == start {
                // 兜底：绝不空转（保证进度，避免死循环）
                self.pos += 1;
                self.push(SyntaxKind::Error, start, self.pos);
                self.error("E1000", start, self.pos);
            }
        }
        self.tokens.push(Token {
            kind: SyntaxKind::Eof,
            start: self.bytes.len() as u32,
            end: self.bytes.len() as u32,
        });
        Lexed {
            tokens: self.tokens,
            errors: self.errors,
        }
    }

    fn whitespace(&mut self) {
        let start = self.pos;
        while matches!(
            self.peek(0),
            Some(b' ') | Some(b'\t') | Some(b'\r') | Some(b'\n')
        ) {
            self.pos += 1;
        }
        self.push(SyntaxKind::Whitespace, start, self.pos);
    }

    fn line_comment(&mut self) {
        let start = self.pos;
        while let Some(b) = self.peek(0) {
            if b == b'\n' {
                break;
            }
            self.pos += 1;
        }
        self.push(SyntaxKind::LineComment, start, self.pos);
    }

    /// 块注释可嵌套（`spec/syntax.md` §1.3）；未闭合 → `E1001`。
    fn block_comment(&mut self) {
        let start = self.pos;
        let mut depth = 0usize;
        while self.pos < self.bytes.len() {
            if self.peek(0) == Some(b'/') && self.peek(1) == Some(b'*') {
                depth += 1;
                self.pos += 2;
            } else if self.peek(0) == Some(b'*') && self.peek(1) == Some(b'/') {
                depth -= 1;
                self.pos += 2;
                if depth == 0 {
                    self.push(SyntaxKind::BlockComment, start, self.pos);
                    return;
                }
            } else {
                self.pos += 1;
            }
        }
        self.push(SyntaxKind::BlockComment, start, self.pos);
        self.error("E1001", start, self.pos);
    }

    fn string(&mut self) {
        let start = self.pos;
        self.pos += 1; // 开引号
        loop {
            match self.peek(0) {
                None | Some(b'\n') => {
                    self.push(SyntaxKind::Str, start, self.pos);
                    self.error("E1000", start, self.pos);
                    return;
                }
                Some(b'"') => {
                    self.pos += 1;
                    self.push(SyntaxKind::Str, start, self.pos);
                    return;
                }
                Some(b'\\') => {
                    let esc_start = self.pos;
                    self.pos += 1;
                    match self.peek(0) {
                        Some(b'n') | Some(b'r') | Some(b't') | Some(b'\\') | Some(b'"')
                        | Some(b'0') => self.pos += 1,
                        Some(b'x') => {
                            self.pos += 1;
                            let mut n = 0;
                            while n < 2 && self.peek(0).is_some_and(|b| b.is_ascii_hexdigit()) {
                                self.pos += 1;
                                n += 1;
                            }
                            if n < 2 {
                                self.error("E1005", esc_start, self.pos);
                                // 继续扫描：只报一次，避免级联出「字符串未闭合」
                            }
                        }
                        Some(b'u') => {
                            self.pos += 1;
                            let ok = if self.peek(0) == Some(b'{') {
                                self.pos += 1;
                                let mut n = 0;
                                while self.peek(0).is_some_and(|b| b.is_ascii_hexdigit()) {
                                    self.pos += 1;
                                    n += 1;
                                }
                                if n > 0 && self.peek(0) == Some(b'}') {
                                    self.pos += 1;
                                    true
                                } else {
                                    false
                                }
                            } else {
                                false
                            };
                            if !ok {
                                self.error("E1005", esc_start, self.pos);
                            }
                        }
                        // 未识别的转义：报错后跳过一个字符继续（保证进度）
                        _ => {
                            self.error("E1005", esc_start, self.pos.min(esc_start + 2));
                            if self.pos < self.bytes.len() {
                                self.pos += char_len(self.bytes, self.pos);
                            }
                        }
                    }
                }
                Some(_) => self.pos += char_len(self.bytes, self.pos),
            }
        }
    }

    fn ident_or_keyword(&mut self) {
        let start = self.pos;
        while self.peek(0).is_some_and(is_ident_continue) {
            self.pos += 1;
        }
        let text = &self.src[start..self.pos];
        let kind = SyntaxKind::from_keyword(text).unwrap_or(SyntaxKind::Ident);
        self.push(kind, start, self.pos);
    }

    /// 数字：整数 / 浮点 / 时间字面量（含 `_` 与后缀规则）。
    fn number(&mut self) {
        let start = self.pos;
        let mut is_float = false;
        let mut reported_sep = false;

        let radix_prefix = matches!(self.peek(1), Some(b'x') | Some(b'X'))
            || matches!(self.peek(1), Some(b'b') | Some(b'B'));
        // `0x` / `0b` 之后必须至少有一位数字
        let mut digits_start = self.pos;
        if radix_prefix {
            self.pos += 2;
            digits_start = self.pos;
            let is_hex = matches!(self.bytes[start + 1], b'x' | b'X');
            while let Some(b) = self.peek(0) {
                let digit = if is_hex {
                    b.is_ascii_hexdigit()
                } else {
                    matches!(b, b'0' | b'1')
                };
                if digit {
                    self.pos += 1;
                } else if b == b'_' {
                    let prev_digit = self.pos > start + 2;
                    let next_digit = self.peek(1).is_some_and(|n| {
                        if is_hex {
                            n.is_ascii_hexdigit()
                        } else {
                            matches!(n, b'0' | b'1')
                        }
                    });
                    if !(prev_digit && next_digit) && !reported_sep {
                        self.error("E1002", self.pos, self.pos + 1);
                        reported_sep = true;
                    }
                    self.pos += 1;
                } else {
                    break;
                }
            }
        } else {
            while let Some(b) = self.peek(0) {
                if b.is_ascii_digit() {
                    self.pos += 1;
                } else if b == b'_' {
                    let prev_digit = self.pos > start;
                    let next_digit = self.peek(1).is_some_and(|n| n.is_ascii_digit());
                    if !(prev_digit && next_digit) && !reported_sep {
                        self.error("E1002", self.pos, self.pos + 1);
                        reported_sep = true;
                    }
                    self.pos += 1;
                } else {
                    break;
                }
            }
            // 浮点：小数点两侧都必须有数字
            if self.peek(0) == Some(b'.') && self.peek(1).is_some_and(|b| b.is_ascii_digit()) {
                is_float = true;
                self.pos += 1;
                while self
                    .peek(0)
                    .is_some_and(|b| b.is_ascii_digit() || b == b'_')
                {
                    self.pos += 1;
                }
                if matches!(self.peek(0), Some(b'e') | Some(b'E')) {
                    let save = self.pos;
                    self.pos += 1;
                    if matches!(self.peek(0), Some(b'+') | Some(b'-')) {
                        self.pos += 1;
                    }
                    if self.peek(0).is_some_and(|b| b.is_ascii_digit()) {
                        while self.peek(0).is_some_and(|b| b.is_ascii_digit()) {
                            self.pos += 1;
                        }
                    } else {
                        self.pos = save;
                    }
                }
            }
        }

        if radix_prefix && self.pos == digits_start {
            // `0x` / `0b` 后面没有数字
            self.error("E1000", start, self.pos);
            self.push(SyntaxKind::Error, start, self.pos);
            return;
        }

        // 后缀：紧跟的字母数字串
        let suffix_start = self.pos;
        while self.peek(0).is_some_and(is_ident_continue) {
            self.pos += 1;
        }
        let suffix = &self.src[suffix_start..self.pos];

        if suffix.is_empty() {
            let kind = if is_float {
                SyntaxKind::Float
            } else {
                SyntaxKind::Int
            };
            self.push(kind, start, self.pos);
        } else if is_time_unit(suffix) {
            if is_float {
                self.error("E1000", start, self.pos); // 时间字面量必须是整数
                self.push(SyntaxKind::Error, start, self.pos);
            } else {
                self.push(SyntaxKind::Duration, start, self.pos);
            }
        } else if is_type_suffix(suffix) || (is_float && suffix == "f32") {
            let kind = if is_float {
                SyntaxKind::Float
            } else {
                SyntaxKind::Int
            };
            self.push(kind, start, self.pos);
        } else {
            // 未知后缀：`1apple` → E1003（不是标识符，也不是单位）
            self.error("E1003", suffix_start, self.pos);
            self.push(SyntaxKind::Error, start, self.pos);
        }
    }

    fn punct(&mut self) {
        let start = self.pos;
        let b = self.bytes[self.pos];
        let p1 = self.peek(1);
        let kind = match (b, p1) {
            (b'-', Some(b'>')) => two(SyntaxKind::Arrow, &mut self.pos),
            (b'~', _) => one(SyntaxKind::Tilde, &mut self.pos),
            (b'-', Some(b'%')) => two(SyntaxKind::MinusWrap, &mut self.pos),
            (b'-', Some(b'|')) => two(SyntaxKind::MinusSat, &mut self.pos),
            (b'-', Some(b'?')) => two(SyntaxKind::MinusChk, &mut self.pos),
            (b'+', Some(b'+')) => two(SyntaxKind::PlusPlus, &mut self.pos),
            (b'+', Some(b'%')) => two(SyntaxKind::PlusWrap, &mut self.pos),
            (b'+', Some(b'|')) => two(SyntaxKind::PlusSat, &mut self.pos),
            (b'+', Some(b'?')) => two(SyntaxKind::PlusChk, &mut self.pos),
            (b'*', Some(b'%')) => two(SyntaxKind::StarWrap, &mut self.pos),
            (b'*', Some(b'|')) => two(SyntaxKind::StarSat, &mut self.pos),
            (b'*', Some(b'?')) => two(SyntaxKind::StarChk, &mut self.pos),
            (b'=', Some(b'=')) => two(SyntaxKind::EqEq, &mut self.pos),
            (b'=', Some(b'>')) => two(SyntaxKind::FatArrow, &mut self.pos),
            (b'!', Some(b'=')) => two(SyntaxKind::NotEq, &mut self.pos),
            (b'<', Some(b'=')) => two(SyntaxKind::LtEq, &mut self.pos),
            (b'<', Some(b'<')) => two(SyntaxKind::Shl, &mut self.pos),
            (b'>', Some(b'=')) => two(SyntaxKind::GtEq, &mut self.pos),
            (b'>', Some(b'>')) => two(SyntaxKind::Shr, &mut self.pos),
            (b'(', _) => one(SyntaxKind::LParen, &mut self.pos),
            (b')', _) => one(SyntaxKind::RParen, &mut self.pos),
            (b'{', _) => one(SyntaxKind::LBrace, &mut self.pos),
            (b'}', _) => one(SyntaxKind::RBrace, &mut self.pos),
            (b'[', _) => one(SyntaxKind::LBracket, &mut self.pos),
            (b']', _) => one(SyntaxKind::RBracket, &mut self.pos),
            (b',', _) => one(SyntaxKind::Comma, &mut self.pos),
            (b':', _) => one(SyntaxKind::Colon, &mut self.pos),
            (b';', _) => one(SyntaxKind::Semi, &mut self.pos),
            (b'.', Some(b'.')) => {
                // `..`：区间记号（for 的范围）
                self.pos += 2;
                SyntaxKind::DotDot
            }
            (b'.', _) => one(SyntaxKind::Dot, &mut self.pos),
            (b'|', _) => one(SyntaxKind::Pipe, &mut self.pos),
            (b'=', _) => one(SyntaxKind::Eq, &mut self.pos),
            (b'<', _) => one(SyntaxKind::Lt, &mut self.pos),
            (b'>', _) => one(SyntaxKind::Gt, &mut self.pos),
            (b'+', _) => one(SyntaxKind::Plus, &mut self.pos),
            (b'-', _) => one(SyntaxKind::Minus, &mut self.pos),
            (b'*', _) => one(SyntaxKind::Star, &mut self.pos),
            (b'/', _) => one(SyntaxKind::Slash, &mut self.pos),
            (b'%', _) => one(SyntaxKind::Percent, &mut self.pos),
            _ => {
                // 无法识别的字符：按整字符长度前进，保证不切断 UTF-8
                self.pos += char_len(self.bytes, self.pos);
                self.push(SyntaxKind::Error, start, self.pos);
                let ch = &self.src[start..self.pos];
                self.errors.push(
                    SyntaxError::new("E1000", self.span(start, self.pos))
                        .note(format!("无法识别的字符 {ch:?}")),
                );
                return;
            }
        };
        self.push(kind, start, self.pos);
    }
}

fn one(kind: SyntaxKind, pos: &mut usize) -> SyntaxKind {
    *pos += 1;
    kind
}

fn two(kind: SyntaxKind, pos: &mut usize) -> SyntaxKind {
    *pos += 2;
    kind
}

fn char_len(bytes: &[u8], at: usize) -> usize {
    let b = bytes[at];
    let len = if b < 0x80 {
        1
    } else if b >> 5 == 0b110 {
        2
    } else if b >> 4 == 0b1110 {
        3
    } else if b >> 3 == 0b11110 {
        4
    } else {
        1
    };
    len.min(bytes.len() - at)
}
