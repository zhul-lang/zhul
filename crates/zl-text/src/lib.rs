//! zl-text —— 源文件、`Span`、行索引、增量编辑。
//!
//! 设计依据：[`docs/02-总体架构与工程结构.md`](../../docs/02-总体架构与工程结构.md)
//! ｜ [`spec/syntax.md`](../../spec/syntax.md)（词法与源位置约定）
//!
//! 本 crate 是前端的底座：只负责「文本 ↔ 位置」的映射，不做任何语法判断。
//! 所有位置都是**字节偏移**（半开区间 `[start, end)`），行列信息按需计算。

use std::fmt;

/// 源文件在本次构建中的编号。
///
/// 一个构建可能涉及多个源文件（应用 + 各包），编号从 0 开始且在一次构建内稳定。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileId(pub u32);

impl fmt::Display for FileId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

/// 源文件中的一段字节区间，半开区间 `[start, end)`。
///
/// 与 [`spec/json-schema/diagnostics.schema.json`](../../spec/json-schema/diagnostics.schema.json)
/// 的 `spans[]` 字段一一对应：`file` / `byteStart` / `byteEnd`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    /// 所属文件。
    pub file: FileId,
    /// 起始字节偏移（含）。
    pub start: u32,
    /// 结束字节偏移（不含）。
    pub end: u32,
}

impl Span {
    /// 构造一个区间（反向输入会被规整）。
    pub fn new(file: FileId, start: u32, end: u32) -> Self {
        Self {
            file,
            start: start.min(end),
            end: end.max(start),
        }
    }

    /// 空区间（长度为 0），用于「文件末尾」这类没有实体文本的报错点。
    pub fn empty(file: FileId, at: u32) -> Self {
        Self::new(file, at, at)
    }

    /// 区间长度（字节）。
    pub fn len(&self) -> u32 {
        self.end - self.start
    }

    /// 是否为空区间。
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// 是否包含某个字节偏移。
    pub fn contains(&self, offset: u32) -> bool {
        self.start <= offset && offset < self.end
    }

    /// 合并两个同文件区间；不同文件时返回自身。
    pub fn join(self, other: Span) -> Span {
        if self.file != other.file {
            return self;
        }
        Span::new(
            self.file,
            self.start.min(other.start),
            self.end.max(other.end),
        )
    }
}

/// 一个源文件：文本 + 行起始索引。
///
/// 行索引在构造时一次算好（O(n)），之后 `line_col` / `line_text` 都是 O(log n)。
#[derive(Debug, Clone)]
pub struct SourceFile {
    id: FileId,
    name: String,
    text: String,
    line_starts: Vec<u32>,
}

impl SourceFile {
    /// 从文本构造；`name` 用于诊断显示（通常是相对路径）。
    pub fn new(id: FileId, name: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        let mut line_starts = vec![0u32];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i as u32 + 1);
            }
        }
        Self {
            id,
            name: name.into(),
            text,
            line_starts,
        }
    }

    /// 文件编号。
    pub fn id(&self) -> FileId {
        self.id
    }

    /// 文件名（用于诊断）。
    pub fn name(&self) -> &str {
        &self.name
    }

    /// 文件全文。
    pub fn text(&self) -> &str {
        &self.text
    }

    /// 文件字节长度。
    pub fn len(&self) -> u32 {
        self.text.len() as u32
    }

    /// 文件是否为空。
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// 行数（至少为 1；末尾换行后仍视为存在一个空行）。
    pub fn line_count(&self) -> u32 {
        self.line_starts.len() as u32
    }

    /// 用字节偏移构造本文件内的区间。
    pub fn span(&self, start: u32, end: u32) -> Span {
        Span::new(self.id, start, end)
    }

    /// 覆盖全文的区间。
    pub fn whole_span(&self) -> Span {
        Span::new(self.id, 0, self.len())
    }

    /// 取区间的文本；越界或落在非字符边界时返回 `None`。
    pub fn slice(&self, span: Span) -> Option<&str> {
        if span.file != self.id {
            return None;
        }
        self.text.get(span.start as usize..span.end as usize)
    }

    /// 字节偏移 → `(行, 列)`，**均为 1 起算**；列按 Unicode 字符计数（不是字节）。
    ///
    /// 偏移越界时夹取到文件末尾。
    pub fn line_col(&self, offset: u32) -> (u32, u32) {
        let offset = offset.min(self.len());
        let line_idx = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let line_start = self.line_starts[line_idx] as usize;
        let col = self.text[line_start..offset as usize].chars().count() as u32 + 1;
        (line_idx as u32 + 1, col)
    }

    /// 取第 `line` 行（1 起算）的文本，不含行尾换行符。
    pub fn line_text(&self, line: u32) -> Option<&str> {
        if line == 0 || line > self.line_count() {
            return None;
        }
        let start = self.line_starts[line as usize - 1] as usize;
        let end = self
            .line_starts
            .get(line as usize)
            .map(|&e| e as usize)
            .unwrap_or(self.text.len());
        Some(self.text[start..end].trim_end_matches(['\n', '\r']))
    }
}

/// 多文件容器：按 [`FileId`] 索引源文件。
#[derive(Debug, Default, Clone)]
pub struct SourceMap {
    files: Vec<SourceFile>,
}

impl SourceMap {
    /// 空容器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 加入一个文件，返回其编号。
    pub fn add(&mut self, name: impl Into<String>, text: impl Into<String>) -> FileId {
        let id = FileId(self.files.len() as u32);
        self.files.push(SourceFile::new(id, name, text));
        id
    }

    /// 按编号取文件。
    pub fn get(&self, id: FileId) -> Option<&SourceFile> {
        self.files.get(id.0 as usize)
    }

    /// 全部文件。
    pub fn files(&self) -> &[SourceFile] {
        &self.files
    }

    /// 文件个数。
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// 取区间文本（跨文件或越界返回 `None`）。
    pub fn slice(&self, span: Span) -> Option<&str> {
        self.get(span.file)?.slice(span)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_basics() {
        let s = Span::new(FileId(0), 10, 4); // 反向输入会被规整
        assert_eq!((s.start, s.end), (4, 10));
        assert_eq!(s.len(), 6);
        assert!(s.contains(4) && s.contains(9) && !s.contains(10));
        assert!(Span::empty(FileId(0), 7).is_empty());
        let a = Span::new(FileId(0), 5, 8);
        let b = Span::new(FileId(0), 2, 6);
        assert_eq!(a.join(b), Span::new(FileId(0), 2, 8));
        assert_eq!(a.join(Span::new(FileId(1), 0, 1)), a); // 不同文件不合并
    }

    #[test]
    fn line_index_and_columns() {
        let f = SourceFile::new(FileId(0), "a.zl", "let a = 1\nlet 中文 = 2\n");
        assert_eq!(f.line_count(), 3);
        assert_eq!(f.line_text(1), Some("let a = 1"));
        assert_eq!(f.line_text(2), Some("let 中文 = 2"));
        assert_eq!(f.line_text(3), Some(""));
        assert_eq!(f.line_col(0), (1, 1));
        assert_eq!(f.line_col(10), (2, 1));
        assert_eq!(f.line_col(14), (2, 5)); // "let " 之后
        assert_eq!(f.line_col(17), (2, 6)); // 中文按字符计数
        assert_eq!(f.line_col(9_999), (3, 1)); // 越界夹取
    }

    #[test]
    fn slice_and_source_map() {
        let mut map = SourceMap::new();
        let id = map.add("main.zl", "state S = { }");
        assert_eq!(map.len(), 1);
        assert_eq!(map.get(id).unwrap().name(), "main.zl");
        let sp = map.get(id).unwrap().span(0, 5);
        assert_eq!(map.slice(sp), Some("state"));
        assert_eq!(map.slice(Span::new(id, 0, 99)), None);
        assert_eq!(map.slice(Span::new(FileId(9), 0, 1)), None);
        let zh = SourceFile::new(FileId(0), "zh", "中文");
        assert_eq!(zh.slice(zh.span(1, 2)), None); // 非字符边界不 panic
    }
}
