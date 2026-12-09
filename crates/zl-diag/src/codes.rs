//! 错误码：元数据类型、查表与不变量测试。
//!
//! 数据表在 [`table`]（由 `tools/gen-diagnostics.py` 从 `spec/diagnostics.json` 生成）；
//! 本文件是手写的辅助层，负责查表语义与自检。

use crate::Severity;

mod table;

pub use table::CODES;

/// 一个错误码的元数据。
#[derive(Debug, Clone, Copy)]
pub struct CodeInfo {
    /// 码，如 `E3007`。
    pub code: &'static str,
    /// 严重级。
    pub severity: Severity,
    /// 分类，如 `state`。
    pub category: &'static str,
    /// 中文消息模板（占位符形如 `{missing}`）。
    pub message: &'static str,
    /// 英文消息模板。
    pub message_en: &'static str,
    /// 定义该规则的设计文档位置。
    pub defined_in: &'static str,
    /// 编译器能否给出机器可应用的修复。
    pub fixable: bool,
}

/// 未在码表中登记时使用的兜底条目。
///
/// 出现它说明代码里写了一个不存在的码 —— 这是实现缺陷，测试会拦住。
pub static UNKNOWN: CodeInfo = CodeInfo {
    code: "E0000",
    severity: Severity::Error,
    category: "unknown",
    message: "未登记的错误码",
    message_en: "Unregistered diagnostic code",
    defined_in: "spec/diagnostics.json",
    fixable: false,
};

/// 按码查找；未登记时返回 `None`。
///
/// 复杂度 O(log n)：[`CODES`] 按码的字典序排列。
pub fn get(code: &str) -> Option<&'static CodeInfo> {
    CODES
        .binary_search_by(|c| c.code.cmp(code))
        .ok()
        .map(|i| &CODES[i])
}

/// 按码查找；未登记时返回 [`UNKNOWN`]。
pub fn lookup(code: &str) -> &'static CodeInfo {
    get(code).unwrap_or(&UNKNOWN)
}

/// 全部码。
pub fn all() -> &'static [CodeInfo] {
    CODES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted_and_unique() {
        for pair in CODES.windows(2) {
            assert!(
                pair[0].code < pair[1].code,
                "码表未按字典序排列：{} / {}",
                pair[0].code,
                pair[1].code
            );
        }
    }

    #[test]
    fn lookup_hits_and_falls_back() {
        let info = lookup("E3007");
        assert_eq!(info.code, "E3007");
        assert_eq!(info.severity, Severity::Error);
        assert!(info.fixable);
        assert!(get("E3007").is_some());
        assert!(get("E9999").is_none());
        assert_eq!(lookup("E9999").code, "E0000");
        assert!(!all().is_empty());
    }

    #[test]
    fn every_code_has_messages_and_origin() {
        for c in CODES {
            assert_eq!(c.code.len(), 5, "码长度应为 5：{}", c.code);
            assert!("EWH".contains(&c.code[..1]));
            assert!(
                c.code[1..].chars().all(|ch| ch.is_ascii_digit()),
                "码格式错误：{}",
                c.code
            );
            assert!(!c.message.is_empty(), "{} 缺中文消息", c.code);
            assert!(!c.message_en.is_empty(), "{} 缺英文消息", c.code);
            assert!(!c.defined_in.is_empty(), "{} 缺 defined_in", c.code);
        }
    }
}
