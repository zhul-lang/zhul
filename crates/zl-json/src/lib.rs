//! 极简 JSON —— LSP 需要**解析**协议消息（工作区其它部分只需要生成 JSON）。
//!
//! 只实现 LSP 用得到的部分：object / array / string / number / bool / null，
//! 以及足够的序列化（生成响应与通知）。不追求性能，追求"看得懂、可测"。

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// JSON 值。
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    /// `null`
    Null,
    /// `true` / `false`
    Bool(bool),
    /// 数字（LSP 里基本都是整数，这里用 f64 统一表示）
    Num(f64),
    /// 字符串
    Str(String),
    /// 数组
    Arr(Vec<Json>),
    /// 对象（用 `BTreeMap` 保证序列化顺序稳定，便于测试）
    Obj(BTreeMap<String, Json>),
}

impl Json {
    /// 构造对象。
    pub fn obj(pairs: impl IntoIterator<Item = (impl Into<String>, Json)>) -> Json {
        Json::Obj(pairs.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }

    /// 构造字符串值。
    pub fn str(s: impl Into<String>) -> Json {
        Json::Str(s.into())
    }

    /// 构造整数值。
    pub fn int(n: impl Into<i64>) -> Json {
        Json::Num(n.into() as f64)
    }

    /// 取对象字段。
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(m) => m.get(key),
            _ => None,
        }
    }

    /// 自己就是字符串时取出内容（不是字符串返回 `None`）。
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    /// 取字符串字段。
    pub fn str_at(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Json::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// 取整数字段。
    pub fn int_at(&self, key: &str) -> Option<i64> {
        match self.get(key)? {
            Json::Num(n) => Some(*n as i64),
            _ => None,
        }
    }

    /// 取布尔字段。
    pub fn bool_at(&self, key: &str) -> Option<bool> {
        match self.get(key)? {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// 取数组元素。
    pub fn arr_at(&self, key: &str) -> Option<&Vec<Json>> {
        match self.get(key)? {
            Json::Arr(a) => Some(a),
            _ => None,
        }
    }

    /// 序列化成 JSON 文本。
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(true) => out.push_str("true"),
            Json::Bool(false) => out.push_str("false"),
            Json::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 9e15 {
                    let _ = write!(out, "{}", *n as i64);
                } else {
                    let _ = write!(out, "{n}");
                }
            }
            Json::Str(s) => escape(s, out),
            Json::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Obj(map) => {
                out.push('{');
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    escape(k, out);
                    out.push(':');
                    v.write(out);
                }
                out.push('}');
            }
        }
    }
}

/// 写入转义后的 JSON 字符串。
fn escape(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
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
}

/// 解析错误。
#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    /// 字节偏移。
    pub at: usize,
    /// 说明。
    pub what: String,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "JSON 解析失败（偏移 {}）：{}", self.at, self.what)
    }
}

/// 解析一段 JSON 文本。
/// 把一个字符串转义成 JSON 字面量（带引号）。
///
/// `zl_diag::json_string` 有一份同样语义的实现（诊断报告用），这里给 `zl.lock`
/// 与 LSP 用；两处都是"转义 + 双引号"，语义一致由测试盯住。
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// 解析一段 JSON 文本。
pub fn parse(text: &str) -> Result<Json, ParseError> {
    let bytes = text.as_bytes();
    let mut p = Parser { b: bytes, i: 0 };
    p.skip_ws();
    let v = p.value()?;
    p.skip_ws();
    if p.i != bytes.len() {
        return Err(ParseError {
            at: p.i,
            what: "结尾有多余内容".to_string(),
        });
    }
    Ok(v)
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn expect(&mut self, c: u8) -> Result<(), ParseError> {
        if self.peek() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(ParseError {
                at: self.i,
                what: format!("期望 `{}`", c as char),
            })
        }
    }

    fn value(&mut self) -> Result<Json, ParseError> {
        match self.peek() {
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'n') => self.literal("null", Json::Null),
            Some(_) => self.number(),
            None => Err(ParseError {
                at: self.i,
                what: "内容意外结束".to_string(),
            }),
        }
    }

    fn literal(&mut self, word: &str, v: Json) -> Result<Json, ParseError> {
        if self.b[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            Ok(v)
        } else {
            Err(ParseError {
                at: self.i,
                what: format!("期望 `{word}`"),
            })
        }
    }

    fn object(&mut self) -> Result<Json, ParseError> {
        self.expect(b'{')?;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(Json::Obj(map));
        }
        loop {
            self.skip_ws();
            let key = self.string()?;
            self.skip_ws();
            self.expect(b':')?;
            self.skip_ws();
            let val = self.value()?;
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b'}') => {
                    self.i += 1;
                    return Ok(Json::Obj(map));
                }
                _ => {
                    return Err(ParseError {
                        at: self.i,
                        what: "对象里期望 `,` 或 `}`".to_string(),
                    });
                }
            }
        }
    }

    fn array(&mut self) -> Result<Json, ParseError> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            self.skip_ws();
            items.push(self.value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b']') => {
                    self.i += 1;
                    return Ok(Json::Arr(items));
                }
                _ => {
                    return Err(ParseError {
                        at: self.i,
                        what: "数组里期望 `,` 或 `]`".to_string(),
                    });
                }
            }
        }
    }

    fn string(&mut self) -> Result<String, ParseError> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            match self.peek() {
                None => {
                    return Err(ParseError {
                        at: self.i,
                        what: "字符串没有结束".to_string(),
                    });
                }
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.i += 1;
                    let esc = self.peek().ok_or_else(|| ParseError {
                        at: self.i,
                        what: "转义字符不完整".to_string(),
                    })?;
                    self.i += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let cp = self.hex4()?;
                            // 处理 UTF-16 代理对
                            if (0xD800..0xDC00).contains(&cp) {
                                if self.peek() == Some(b'\\') {
                                    self.i += 1;
                                    self.expect(b'u')?;
                                    let lo = self.hex4()?;
                                    let c = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                    out.push(char::from_u32(c).unwrap_or('\u{fffd}'));
                                } else {
                                    out.push('\u{fffd}');
                                }
                            } else {
                                out.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                            }
                        }
                        other => {
                            return Err(ParseError {
                                at: self.i,
                                what: format!("不支持的转义 `\\{}`", other as char),
                            });
                        }
                    }
                }
                Some(_) => {
                    // 按 UTF-8 取一个字符
                    let rest = std::str::from_utf8(&self.b[self.i..]).map_err(|_| ParseError {
                        at: self.i,
                        what: "非 UTF-8 字节".to_string(),
                    })?;
                    let c = rest.chars().next().ok_or_else(|| ParseError {
                        at: self.i,
                        what: "字符串意外结束".to_string(),
                    })?;
                    out.push(c);
                    self.i += c.len_utf8();
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, ParseError> {
        let s = std::str::from_utf8(&self.b[self.i..])
            .ok()
            .and_then(|r| r.get(..4))
            .ok_or_else(|| ParseError {
                at: self.i,
                what: "\\u 后面需要 4 位十六进制".to_string(),
            })?;
        let v = u32::from_str_radix(s, 16).map_err(|_| ParseError {
            at: self.i,
            what: "\\u 后面的十六进制非法".to_string(),
        })?;
        self.i += 4;
        Ok(v)
    }

    fn number(&mut self) -> Result<Json, ParseError> {
        let start = self.i;
        while matches!(
            self.peek(),
            Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        ) {
            self.i += 1;
        }
        let s = std::str::from_utf8(&self.b[start..self.i]).unwrap_or("");
        s.parse::<f64>().map(Json::Num).map_err(|_| ParseError {
            at: start,
            what: format!("非法数字 `{s}`"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_objects_arrays_and_scalars() {
        let v = parse(r#"{"a":[1,2,3],"b":{"c":"x"},"d":true,"e":null,"f":-1.5}"#).unwrap();
        assert!(v.int_at("a").is_none(), "a 是数组，不是数字");
        assert_eq!(v.arr_at("a").unwrap().len(), 3);
        assert_eq!(v.get("b").unwrap().str_at("c"), Some("x"));
        assert_eq!(v.bool_at("d"), Some(true));
        assert_eq!(v.get("e"), Some(&Json::Null));
        assert_eq!(v.get("f"), Some(&Json::Num(-1.5)));
    }

    #[test]
    fn handles_unicode_and_escapes() {
        let v = parse(r#"{"s":"zhul\n\u4e2d\u6587 \"引号\""}"#).unwrap();
        assert_eq!(v.str_at("s"), Some("zhul\n中文 \"引号\""));
        // 代理对（U+1F600）
        let v2 = parse(r#""\ud83d\ude00""#).unwrap();
        assert_eq!(v2, Json::Str("😀".to_string()));
    }

    #[test]
    fn serializes_deterministically() {
        let v = Json::obj([
            ("z", Json::int(1)),
            ("a", Json::Arr(vec![Json::Bool(true), Json::Null])),
            ("s", Json::str("引号\"与\\反斜杠")),
        ]);
        let text = v.to_text();
        assert_eq!(text, r#"{"a":[true,null],"s":"引号\"与\\反斜杠","z":1}"#);
        // 往返一致
        assert_eq!(parse(&text).unwrap(), v);
    }

    #[test]
    fn reports_errors_with_offsets() {
        assert!(parse("{\"a\":}").is_err());
        assert!(parse("[1,2").is_err());
        assert!(parse("{}x").is_err());
    }
}

#[cfg(test)]
mod json_string_tests {
    use super::*;

    #[test]
    fn escapes_and_round_trips() {
        let cases = [
            "",
            "plain",
            "带 中文",
            "quote\"here",
            "back\\slash",
            "tab\there",
            "nl\nhere",
        ];
        for c in cases {
            let text = json_string(c);
            let back = parse(&text).expect("应能解析回来");
            assert_eq!(back.as_str(), Some(c), "往返失败：{text}");
        }
    }
}
