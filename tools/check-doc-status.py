#!/usr/bin/env python3
"""文档状态标记门禁：能力状态**不许手写**。

为什么要有它：手写的粗粒度状态会撒谎。真实教训——语言总览里一行
「类型：标量/数组/记录/联合 ✅」盖住了三个未实现的能力（记录字段默认值、
记录数组、嵌套记录初值），读者按文档写代码就会撞墙。

规则：
  A 状态标记（✅ / ❌ / ⛔ / ◐）只能出现在
      1) **生成区**：文件头带「生成 / 同步复制」标记的页面，或
         `<!-- capabilities:*:start --> … <!-- capabilities:*:end -->` 之间；
      2) **设计文档**（`design/**`）：那里讲的是"设计上要不要做"，不是"现在能不能用"；
      3) **允许清单**里的页面（下表，需写明理由）。
    其余位置出现状态标记 → 失败，并提示改成从 spec/capabilities.json 生成。
  B 语言参考页必须带 `<!-- capabilities:page-status -->` 标记（生成"本页能力状态"栏），
    否则页面上讲到的能力就可能一行状态都没有。

用法：
  python3 tools/check-doc-status.py [--quiet]
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "docs-site"
MARKERS = ("✅", "❌", "⛔", "◐")

# 允许清单：这些页面可以手写状态标记，理由写在注释里（审阅时要能说服人）
ALLOW: dict[str, str] = {
    # 变更记录按日期记录"当时交付了什么"，是历史快照，不是能力声明
    "design/规划-文档完善路线.md": "历史变更记录",
}

# 生成区的起止标记
REGION = re.compile(
    r"<!--\s*capabilities:[^>]*?-->.*?(?:<!--\s*capabilities:[^>]*?:end\s*-->|\Z)",
    flags=re.S,
)

# 需要"本页能力状态"栏的语言参考页
PAGE_STATUS_PAGES = [
    "language/types.md",
    "language/state.md",
    "language/peripherals.md",
    "language/concurrency.md",
    "language/statements.md",
    "language/expressions.md",
    "language/functions-modules.md",
    "language/lexical.md",
]


def is_generated_file(text: str) -> bool:
    head = text[:400]
    return "本页由 tools/" in head or "同步复制" in head


def strip_regions(text: str) -> str:
    """把生成区替换成等量空行，保持行号。"""
    def repl(m: re.Match[str]) -> str:
        return "\n" * m.group(0).count("\n")

    return REGION.sub(repl, text)


def main() -> int:
    quiet = "--quiet" in sys.argv[1:]
    problems: list[str] = []
    checked = 0

    for path in sorted(SITE.rglob("*.md")):
        rel = path.relative_to(SITE).as_posix()
        # 只检查我们自己写的文档：跳过构建目录与依赖目录（它们的 README 不归我们管）
        skip_dirs = {".vitepress", "node_modules", ".bun-cache", ".tmp", "dist"}
        if skip_dirs & set(path.relative_to(SITE).parts):
            continue
        text = path.read_text(encoding="utf-8")
        checked += 1
        if is_generated_file(text) or rel in ALLOW or rel.startswith("design/"):
            continue
        body = strip_regions(text)
        for i, line in enumerate(body.split("\n"), start=1):
            if any(m in line for m in MARKERS):
                problems.append(
                    f"{rel}:{i} 手写了能力状态：{line.strip()[:70]}\n"
                    f"      → 把这段状态改成从 spec/capabilities.json 生成"
                    f"（用 <!-- capabilities:page-status --> 或 overview 标记块），"
                    f"或把该页加入 tools/check-doc-status.py 的允许清单并写明理由"
                )

    # B 语言参考页必须带页级状态栏
    for rel in PAGE_STATUS_PAGES:
        path = SITE / rel
        if not path.is_file():
            problems.append(f"{rel} 不存在（PAGE_STATUS_PAGES 过期）")
            continue
        if "<!-- capabilities:page-status -->" not in path.read_text(encoding="utf-8"):
            problems.append(f"{rel} 缺少 <!-- capabilities:page-status --> 标记（生成「本页能力状态」栏用）")

    if problems:
        print("文档状态标记门禁**失败**：\n")
        for p in problems:
            print(f"  ✗ {p}")
        return 1
    if not quiet:
        print(
            f"文档状态标记门禁通过：{checked} 个页面检查完毕——"
            "能力状态全部来自生成区（或设计文档/允许清单），语言参考页都带页级状态栏。"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
