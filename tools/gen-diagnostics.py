#!/usr/bin/env python3
"""从 spec/diagnostics.json 生成 crates/zl-diag/src/codes.rs。

码表的唯一来源是 spec/diagnostics.json；本脚本把它变成 Rust 静态表，
从而让编译器**不需要** JSON 解析依赖（离线可构建）。

用法：
    python3 tools/gen-diagnostics.py            # 生成
    python3 tools/gen-diagnostics.py --check    # 只校验（CI 用）：文件已过期则退出码 1
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SPEC = os.path.join(ROOT, "spec", "diagnostics.json")
OUT = os.path.join(ROOT, "crates", "zl-diag", "src", "codes", "table.rs")

HEADER = """//! 错误码静态表 —— **由 `tools/gen-diagnostics.py` 从 `spec/diagnostics.json` 生成**。
//!
//! 不要手工编辑本文件：改码表请改 `spec/diagnostics.json`，然后重新生成。
//! CI 用 `python3 tools/gen-diagnostics.py --check` 校验是否最新。
//!
//! 生成来源：`spec/diagnostics.json`（{count} 条，{errors} error / {warnings} warning）。
//! 辅助函数与测试在 `codes.rs`（手写）。

use super::CodeInfo;
use crate::Severity;

/// 全部错误码，按码的字典序排列（`super::get` 依赖这一顺序）。
pub static CODES: &[CodeInfo] = &[
"""

def rust_str(s: str) -> str:
    """把 Python 字符串转成 Rust 字符串字面量。"""
    out = s.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")
    return f'"{out}"'


def render(doc: dict) -> str:
    codes = sorted(doc["codes"], key=lambda c: c["code"])
    errors = sum(1 for c in codes if c["severity"] == "error")
    warnings = len(codes) - errors
    parts = [HEADER.format(count=len(codes), errors=errors, warnings=warnings)]
    for c in codes:
        sev = "Error" if c["severity"] == "error" else "Warning"
        parts.append(
            "    CodeInfo {\n"
            f"        code: {rust_str(c['code'])},\n"
            f"        severity: Severity::{sev},\n"
            f"        category: {rust_str(c['category'])},\n"
            f"        message: {rust_str(c['message'])},\n"
            f"        message_en: {rust_str(c['messageEn'])},\n"
            f"        defined_in: {rust_str(c['definedIn'])},\n"
            f"        fixable: {'true' if c['fixable'] else 'false'},\n"
            "    },\n"
        )
    parts.append("];\n")
    return "".join(parts)
def main() -> int:
    check = "--check" in sys.argv[1:]
    doc = json.load(open(SPEC, encoding="utf-8"))
    text = render(doc)

    if check:
        current = open(OUT, encoding="utf-8").read() if os.path.exists(OUT) else ""
        if current != text:
            print("crates/zl-diag/src/codes/table.rs 已过期，请运行： python3 tools/gen-diagnostics.py")
            return 1
        print(f"codes/table.rs 是最新的（{len(doc['codes'])} 条码）")
        return 0

    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(text)
    print(f"已生成 {os.path.relpath(OUT, ROOT)}：{len(doc['codes'])} 条码")
    return 0


if __name__ == "__main__":
    sys.exit(main())
