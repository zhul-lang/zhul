//! **后端注册表**：把 `probe.toml` 的 `(backend, protocol)` 解析到一个**实现**。
//!
//! 为什么要有它：`backend` 取值（`probe-rs` / `serial-bootloader` / `uf2` …）与
//! `serial-bootloader` 下的 `protocol`（`an3155` / `esp-rom` / `wch-isp`）是一个**开放集合**，
//! 而实现分散在多个 crate 里。`zl` 不再写死 `match backend { ... }`：它只查这张表，
//! 由表项把"线上是哪套帧"接到具体实现（见 `zl-probe` 的 `backend::builtin`）。
//!
//! 本模块只提供**机制**（trait + 类型 + 查表），不登记任何具体后端 —— 登记在 `zl-probe` 里
//! 完成，每个厂商 crate 只导出自己的 [`Key`]。这样加一个后端 = 加一个 crate + 在 `zl-probe`
//! 的 `builtin()` 里登记一行，`zl` 的命令面、报告、错误码都不用动。
//!
//! 三条硬规矩：
//!
//! * **不猜**：表里没有的 `(backend, protocol)` ⇒ [`Registry::resolve`] 返回 `None`，
//!   调用方**点名报错**，绝不"回退到缺省协议"；
//! * **键唯一**：同一个 `(backend, protocol)` 重复登记是**编程错误**（构建期就该发现）；
//! * **不静默**：实现名（[`Handler::implementation`]）是给人看的出处，报告/诊断可以原样引用。

use std::collections::BTreeMap;

/// 一个后端实现的**键**：`probe.toml` 里 `backend` 与 `protocol` 的取值组合。
///
/// 每个厂商 crate 导出自己的 `KEY`（例如 `zl_uf2::KEY`），`zl-probe` 负责集中登记。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    /// `probe.toml` 的 `backend` 取值（如 `uf2`）。
    pub backend: &'static str,
    /// `probe.toml` 的 `protocol` 取值；不区分协议的后端用缺省值 `an3155`。
    pub protocol: &'static str,
}

impl Key {
    /// 构造一个键。
    pub const fn new(backend: &'static str, protocol: &'static str) -> Key {
        Key { backend, protocol }
    }

    /// 报告/诊断里的写法：`backend`（协议不是缺省值时写成 `backend/protocol`）。
    pub fn label(&self) -> String {
        if self.protocol == DEFAULT_PROTOCOL {
            self.backend.to_string()
        } else {
            format!("{}/{}", self.backend, self.protocol)
        }
    }
}

/// 不区分协议的后端（以及 `serial-bootloader` 的缺省协议）使用的取值。
///
/// 与 `zl-pkg` 的 `Protocol::default()`（`an3155`）同源；取在这里是为了注册表不必依赖 `zl-pkg`。
pub const DEFAULT_PROTOCOL: &str = "an3155";

/// **后端实现的 trait**：注册表里的每一项都必须能回答"实现在哪里"。
///
/// `zl` 用一个小枚举（`Implementation`）实现它，枚举的每个变体对应一个 crate/模块；
/// 注册表因此不用重复存实现名（少一处会漂移的字符串）。
pub trait Handler: Copy {
    /// 实现在哪个 crate/模块里（给人看的出处，例如 `zl-uf2`）。
    fn implementation(self) -> &'static str;
}

/// 注册表里的一项：键 + 调用方自己的处理标签。
///
/// `H` 由调用方实现（见 [`Handler`]），于是注册表本身**不认识任何具体后端**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry<H: Handler> {
    /// 这个实现处理的 `(backend, protocol)`。
    pub key: Key,
    /// 调用方用来分发的标签（`zl` 的 `Implementation`）。
    pub handler: H,
}

impl<H: Handler> Entry<H> {
    /// 登记一项。
    pub fn new(key: Key, handler: H) -> Entry<H> {
        Entry { key, handler }
    }

    /// 实现所在的 crate/模块名（来自 [`Handler::implementation`]）。
    pub fn implementation(&self) -> &'static str {
        self.handler.implementation()
    }
}

/// `(backend, protocol)` → [`Entry`] 的注册表。
///
/// 顺序稳定（`BTreeMap` 按 [`Key`] 排序），因此 `keys()` / 诊断输出可复现。
#[derive(Debug, Clone)]
pub struct Registry<H: Handler> {
    entries: BTreeMap<Key, Entry<H>>,
}

impl<H: Handler> Default for Registry<H> {
    fn default() -> Self {
        Registry {
            entries: BTreeMap::new(),
        }
    }
}

impl<H: Handler> Registry<H> {
    /// 空表。
    pub fn new() -> Registry<H> {
        Registry::default()
    }

    /// 登记一个实现。
    ///
    /// **同一个键只能登记一次**：重复登记直接 `panic` —— 这是构建期的编程错误，
    /// 不是运行期用户输入（用户输入由 `resolve` 返回 `None` 点名）。
    pub fn register(&mut self, entry: Entry<H>) -> &mut Self {
        if let Some(prev) = self.entries.get(&entry.key) {
            panic!(
                "后端注册表里 `{}` 被登记了两次：{} / {}",
                entry.key.label(),
                prev.implementation(),
                entry.implementation()
            );
        }
        self.entries.insert(entry.key, entry);
        self
    }

    /// 按 `probe.toml` 的两个取值查实现；没有就返回 `None`（调用方点名报错）。
    ///
    /// 比较的是**表里已有的 `'static` 键**，不做任何字符串分配或回退。
    pub fn resolve(&self, backend: &str, protocol: &str) -> Option<&Entry<H>> {
        self.entries
            .values()
            .find(|e| e.key.backend == backend && e.key.protocol == protocol)
    }

    /// 表里的全部键（排序稳定）。
    pub fn keys(&self) -> Vec<Key> {
        self.entries.keys().copied().collect()
    }

    /// 表里的全部实现名（排序稳定）。
    pub fn implementations(&self) -> Vec<&'static str> {
        self.entries.values().map(Entry::implementation).collect()
    }

    /// 表里有多少项。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 表是不是空的。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Tag {
        A,
        B,
    }

    impl Handler for Tag {
        fn implementation(self) -> &'static str {
            match self {
                Tag::A => "native",
                Tag::B => "uf2",
            }
        }
    }

    fn registry() -> Registry<Tag> {
        let mut r = Registry::new();
        r.register(Entry::new(Key::new("probe-rs", DEFAULT_PROTOCOL), Tag::A));
        r.register(Entry::new(Key::new("uf2", DEFAULT_PROTOCOL), Tag::B));
        r
    }

    /// 查表按 `(backend, protocol)` **精确匹配**：不认识的组合返回 `None`，不回退缺省。
    #[test]
    fn resolution_is_exact_and_never_falls_back() {
        let r = registry();
        assert_eq!(
            r.resolve("probe-rs", DEFAULT_PROTOCOL).map(|e| e.handler),
            Some(Tag::A)
        );
        assert_eq!(
            r.resolve("uf2", DEFAULT_PROTOCOL).map(|e| e.handler),
            Some(Tag::B)
        );
        assert!(r.resolve("uf2", "esp-rom").is_none(), "协议不匹配不许回退");
        assert!(
            r.resolve("nope", DEFAULT_PROTOCOL).is_none(),
            "未知后端不许回退"
        );
    }

    /// 键排序稳定，实现名可逐项对账（诊断输出可复现）。
    #[test]
    fn keys_and_implementations_are_stable() {
        let r = registry();
        assert_eq!(
            r.keys(),
            vec![
                Key::new("probe-rs", DEFAULT_PROTOCOL),
                Key::new("uf2", DEFAULT_PROTOCOL)
            ]
        );
        assert_eq!(r.implementations(), vec!["native", "uf2"]);
        assert_eq!(r.len(), 2);
        assert!(!r.is_empty());
    }

    /// 同一个键登记两次是**编程错误**：直接断死，避免"静默覆盖"。
    #[test]
    #[should_panic(expected = "被登记了两次")]
    fn duplicate_registration_is_a_bug() {
        let mut r = registry();
        r.register(Entry::new(Key::new("probe-rs", DEFAULT_PROTOCOL), Tag::B));
    }

    /// 标签的写法：协议是缺省值时只写 backend。
    #[test]
    fn labels_hide_the_default_protocol() {
        assert_eq!(Key::new("uf2", DEFAULT_PROTOCOL).label(), "uf2");
        assert_eq!(
            Key::new("serial-bootloader", "esp-rom").label(),
            "serial-bootloader/esp-rom"
        );
    }
}
