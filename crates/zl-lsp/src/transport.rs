//! LSP 的传输层：`Content-Length` 分帧 + 位置换算。
//!
//! 分帧按规范实现（header 以 `\r\n` 分隔，长度是**字节**数）。
//! 位置换算按 LSP 默认的 **UTF-16 码元**语义——源码里有中文与 emoji 时，
//! 列号与字节偏移不是一回事，这里集中处理。

use crate::json::Json;
use std::io::{BufRead, BufReader, Read, Write};

/// 读一条 LSP 消息（不含 header）。流结束返回 `Ok(None)`。
pub fn read_message<R: Read>(reader: &mut BufReader<R>) -> std::io::Result<Option<Json>> {
    let mut len: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None); // EOF
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break; // header 结束
        }
        if let Some(v) = trimmed.strip_prefix("Content-Length:") {
            len = v.trim().parse::<usize>().ok();
        }
    }
    let Some(len) = len else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "缺少 Content-Length",
        ));
    };
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    let text = String::from_utf8_lossy(&buf).to_string();
    crate::json::parse(&text)
        .map(Some)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()))
}

/// 写一条 LSP 消息（自动加 header 并 flush）。
pub fn write_message<W: Write>(w: &mut W, msg: &Json) -> std::io::Result<()> {
    let body = msg.to_text();
    write!(w, "Content-Length: {}\r\n\r\n", body.len())?;
    w.write_all(body.as_bytes())?;
    w.flush()
}

/// 一个位置（LSP 的 `Position`：行号 + UTF-16 列）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    /// 行号（0 起）。
    pub line: u32,
    /// 列（UTF-16 码元，0 起）。
    pub character: u32,
}

impl Position {
    /// 构造。
    pub fn new(line: u32, character: u32) -> Self {
        Self { line, character }
    }
}

/// 一段区间（LSP 的 `Range`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    /// 起点。
    pub start: Position,
    /// 终点。
    pub end: Position,
}

/// 一行文本的起始字节偏移表。
pub struct LineIndex {
    /// 每行起始的字节偏移（含第 0 行）。
    starts: Vec<u32>,
}

impl LineIndex {
    /// 为源码建立行索引。
    pub fn new(text: &str) -> Self {
        let mut starts = vec![0u32];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i as u32 + 1);
            }
        }
        Self { starts }
    }

    /// 行数。
    pub fn line_count(&self) -> usize {
        self.starts.len()
    }

    /// 字节偏移 → 位置（UTF-16 列）。
    pub fn position(&self, text: &str, offset: u32) -> Position {
        let line = match self.starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };
        let start = self.starts[line] as usize;
        let end = (offset as usize).min(text.len());
        let col = if end >= start && text.is_char_boundary(start) && text.is_char_boundary(end) {
            text[start..end].encode_utf16().count() as u32
        } else {
            0
        };
        Position::new(line as u32, col)
    }

    /// 位置（UTF-16 列）→ 字节偏移。行/列越界时夹到最近的合法位置。
    pub fn offset(&self, text: &str, pos: Position) -> u32 {
        let line = (pos.line as usize).min(self.starts.len().saturating_sub(1));
        let start = self.starts[line] as usize;
        // 行内容**不含**行尾换行符：LSP 允许位置停在行尾（换行之前）
        let mut line_end = self
            .starts
            .get(line + 1)
            .map(|s| *s as usize)
            .unwrap_or(text.len());
        while line_end > start && matches!(text.as_bytes()[line_end - 1], b'\n' | b'\r') {
            line_end -= 1;
        }
        let mut units = 0u32;
        let mut off = start;
        for c in text[start..line_end].chars() {
            if units >= pos.character {
                break;
            }
            units += c.len_utf16() as u32;
            off += c.len_utf8();
        }
        off as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_messages_round_trip() {
        let msg = Json::obj([("jsonrpc", Json::str("2.0")), ("id", Json::int(1))]);
        let mut buf: Vec<u8> = Vec::new();
        write_message(&mut buf, &msg).unwrap();
        let text = String::from_utf8(buf.clone()).unwrap();
        assert!(text.starts_with("Content-Length: "), "{text}");
        let mut reader = BufReader::new(std::io::Cursor::new(buf));
        let back = read_message(&mut reader).unwrap().unwrap();
        assert_eq!(back, msg);
        // 流结束
        assert_eq!(read_message(&mut reader).unwrap(), None);
    }

    /// 中文与 emoji 的列号必须按 UTF-16 码元算。
    #[test]
    fn position_uses_utf16_units() {
        let text = "state S = { lux: u16 = 0 }\n// 中文 😀 end\n";
        let idx = LineIndex::new(text);
        assert_eq!(idx.line_count(), 3);

        // 第一行：'s' 之后是列 1
        assert_eq!(idx.position(text, 1), Position::new(0, 1));
        // 第二行行首
        let line2 = text.find("// 中文").unwrap() as u32;
        assert_eq!(idx.position(text, line2), Position::new(1, 0));
        // 「// 中文」= 2 个 ASCII(//) + 1 个空格 + 2 个汉字
        // 汉字在 UTF-8 里占 3 字节，但在 UTF-16 里只占 **1 个码元** → 列号 5
        let after_cn = line2 + "// 中文".len() as u32;
        assert_eq!(idx.position(text, after_cn), Position::new(1, 5));
        // emoji 是代理对，占 **2 个 UTF-16 码元** → 5 + 1(空格) + 2 = 8
        let after_emoji = after_cn + " 😀".len() as u32;
        assert_eq!(idx.position(text, after_emoji), Position::new(1, 8));

        // 反向换算一致
        for off in [0u32, 1, line2, after_cn, after_emoji] {
            let pos = idx.position(text, off);
            assert_eq!(idx.offset(text, pos), off, "往返不一致 off={off}");
        }
        // 列越界 → 夹到行尾
        let eol = idx.offset(text, Position::new(1, 9999));
        assert!(text[eol as usize..].starts_with('\n'), "应夹到行尾");
    }

    #[test]
    fn missing_content_length_is_an_error() {
        let mut reader = BufReader::new(std::io::Cursor::new(b"X-Test: 1\r\n\r\n".to_vec()));
        assert!(read_message(&mut reader).is_err());
    }
}
