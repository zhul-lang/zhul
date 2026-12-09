//! 具体语法树（CST）：无损、可遍历、可定位。
//!
//! 设计取舍：为了不引入 `rowan` 之类的外部依赖，这里用一个**简单 arena** 表示树：
//! 节点保存在一个 `Vec` 里，子元素通过索引引用。token 不复制文本，只引用
//! [`Lexed`](crate::Lexed) 的 token 下标。
//!
//! **无损性**：全部 token（含 trivia 与错误 token）都在 `Lexed::tokens` 里，
//! 且每个非 trivia token 在树中恰好出现一次（有测试保证）。trivia 暂不挂到节点上，
//! 格式化器需要时可按位置回填。

use zl_text::Span;

use crate::kinds::SyntaxKind;
use crate::lexer::Token;

/// 节点在 [`Cst`] 内部的编号。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(pub u32);

/// 树中的一个元素：子节点或 token（用 token 下标表示）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    /// 子节点。
    Node(NodeId),
    /// token 在 `Lexed::tokens` 中的下标（含 trivia 的全局下标）。
    Token(u32),
}

/// 一个节点的数据。
#[derive(Debug, Clone)]
pub struct NodeData {
    /// 节点种类。
    pub kind: SyntaxKind,
    /// 子元素（按源码顺序）。
    pub children: Vec<Element>,
    /// 覆盖的字节区间（由首尾 token 计算得出）。
    pub span: Span,
}

/// 具体语法树。
#[derive(Debug, Clone)]
pub struct Cst {
    nodes: Vec<NodeData>,
    /// 全部 token（与 `Lexed::tokens` 同序同长）。
    tokens: Vec<Token>,
    root: NodeId,
}

impl Cst {
    /// 由解析器构造（`nodes` 的最后一个应为根）。
    pub(crate) fn new(nodes: Vec<NodeData>, tokens: Vec<Token>, root: NodeId) -> Self {
        Self {
            nodes,
            tokens,
            root,
        }
    }

    /// 根节点。
    pub fn root(&self) -> NodeId {
        self.root
    }

    /// 取节点数据。
    pub fn node(&self, id: NodeId) -> &NodeData {
        &self.nodes[id.0 as usize]
    }

    /// 节点个数（含根）。
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 节点种类。
    pub fn kind(&self, id: NodeId) -> SyntaxKind {
        self.node(id).kind
    }

    /// 节点区间。
    pub fn span(&self, id: NodeId) -> Span {
        self.node(id).span
    }

    /// 子元素。
    pub fn children(&self, id: NodeId) -> &[Element] {
        &self.node(id).children
    }

    /// 直接子节点。
    /// 在**子树**里按谓词找第一个标识符（深度优先，含直接 token）。
    ///
    /// 为什么需要它：`idents()` 只看直接 token 子节点，而调用表达式里的名字
    /// （`FakeGpio()` 的 `FakeGpio`）是**子节点**。`bind` 的右值解析、以及其他
    /// 需要"在树里找名字"的地方共用这一个实现，避免各写一份深度优先。
    pub fn first_ident_where<F>(&self, id: NodeId, src: &str, pred: F) -> Option<String>
    where
        F: Fn(&str) -> bool + Copy,
    {
        for t in self.token_children(id) {
            if t.kind == SyntaxKind::Ident {
                let text = t.text(src);
                if pred(text) {
                    return Some(text.to_string());
                }
            }
        }
        for c in self.node_children(id) {
            if let Some(found) = self.first_ident_where(c, src, pred) {
                return Some(found);
            }
        }
        None
    }

    /// 直接子节点。
    pub fn node_children(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.children(id).iter().filter_map(|e| match e {
            Element::Node(n) => Some(*n),
            Element::Token(_) => None,
        })
    }

    /// 直接子 token（含 trivia；用 [`Self::significant_tokens`] 取非 trivia）。
    pub fn token_children(&self, id: NodeId) -> impl Iterator<Item = Token> + '_ {
        self.children(id).iter().filter_map(|e| match e {
            Element::Node(_) => None,
            Element::Token(i) => Some(self.tokens[*i as usize]),
        })
    }

    /// 节点下的**全部** token（深度优先，含 trivia）。
    pub fn tokens_of(&self, id: NodeId) -> Vec<Token> {
        let mut out = Vec::new();
        self.collect_tokens(id, &mut out);
        out.sort_by_key(|t| (t.start, t.end));
        out
    }

    fn collect_tokens(&self, id: NodeId, out: &mut Vec<Token>) {
        for e in self.children(id) {
            match e {
                Element::Node(n) => self.collect_tokens(*n, out),
                Element::Token(i) => out.push(self.tokens[*i as usize]),
            }
        }
    }

    /// 节点区间的源文本。
    pub fn text<'a>(&self, id: NodeId, src: &'a str) -> &'a str {
        let s = self.span(id);
        &src[s.start as usize..s.end as usize]
    }

    /// 取第一个匹配种类的**直接**子节点。
    pub fn child_of_kind(&self, id: NodeId, kind: SyntaxKind) -> Option<NodeId> {
        self.node_children(id).find(|n| self.kind(*n) == kind)
    }

    /// 全部匹配种类的直接子节点。
    pub fn children_of_kind(&self, id: NodeId, kind: SyntaxKind) -> Vec<NodeId> {
        self.node_children(id)
            .filter(|n| self.kind(*n) == kind)
            .collect()
    }

    /// 深度优先遍历（含 `id` 自身）。
    pub fn descendants(&self, id: NodeId) -> Vec<NodeId> {
        let mut out = vec![id];
        let mut i = 0;
        while i < out.len() {
            let cur = out[i];
            out.extend(self.node_children(cur));
            i += 1;
        }
        out
    }

    /// 树中出现的全部非 trivia token 下标（用于无损性检查）。
    pub fn significant_token_indices(&self) -> Vec<u32> {
        let mut out = Vec::new();
        for n in self.descendants(self.root) {
            for e in self.children(n) {
                if let Element::Token(i) = e {
                    if !self.tokens[*i as usize].is_trivia() {
                        out.push(*i);
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// 以缩进文本形式导出树（调试与 golden 测试用）。
    pub fn dump(&self, src: &str) -> String {
        let mut out = String::new();
        self.dump_node(self.root, src, 0, &mut out);
        out
    }

    fn dump_node(&self, id: NodeId, src: &str, depth: usize, out: &mut String) {
        let pad = "  ".repeat(depth);
        let n = self.node(id);
        out.push_str(&format!("{pad}{:?}\n", n.kind));
        for e in &n.children {
            match e {
                Element::Node(c) => self.dump_node(*c, src, depth + 1, out),
                Element::Token(i) => {
                    let t = self.tokens[*i as usize];
                    if !t.is_trivia() {
                        out.push_str(&format!("{pad}  {:?} {:?}\n", t.kind, t.text(src)));
                    }
                }
            }
        }
    }
}
