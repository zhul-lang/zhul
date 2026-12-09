//! zl-lsp —— LSP 服务器（补全 / 跳转 / 引用 / 诊断 / 格式化 / 代码动作）
//!
//! 设计依据：[`docs/02-总体架构与工程结构.md`](../../docs/02-总体架构与工程结构.md)
//! ｜ [`docs/03-语法与类型系统.md`](../../docs/03-语法与类型系统.md)
//! ｜ [`docs/04-语义规范.md`](../../docs/04-语义规范.md)
//!
//! 依赖：
//! - `zl-hir`
//! - `zl-diag`
//!
//! 状态：**骨架**（P0 起逐步实现；接口以 docs 与 spec/ 为准）。

pub mod features;
/// JSON 读写已提取到共享 crate `zl-json`（LSP 协议与 `zl.lock` 共用一份实现）。
pub use zl_json as json;
pub mod project;
pub mod server;
pub mod transport;

// TODO(P0): 按 docs 与 spec/ 实现本 crate。
