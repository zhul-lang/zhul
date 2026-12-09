#!/usr/bin/env python3
"""把语法高亮文件同步到各消费方（**单一来源**，避免三份副本漂移）。

来源：
  editors/syntaxes/zl.tmLanguage.json          zhul语法（唯一手写文件）
  editors/syntaxes/language-configuration.json 语言配置（括号/注释/缩进）

同步到：
  docs-site/.vitepress/grammars/zl.tmLanguage.json      （文档站代码高亮）
  editors/vscode/syntaxes/zl.tmLanguage.json            （VSCode 扩展）
  editors/vscode/language-configuration.json            （VSCode 扩展）
  editors/jetbrains/src/main/resources/textmate/zl.tmLanguage.json （JetBrains 插件）

用法：
  python3 tools/sync-editor-grammars.py           同步
  python3 tools/sync-editor-grammars.py --check   只校验（CI 用）
"""

from __future__ import annotations

import hashlib
import json
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC_DIR = ROOT / "editors/syntaxes"

TARGETS = [
    ("zl.tmLanguage.json", ROOT / "docs-site/.vitepress/grammars/zl.tmLanguage.json"),
    ("zl.tmLanguage.json", ROOT / "editors/vscode/syntaxes/zl.tmLanguage.json"),
    ("language-configuration.json", ROOT / "editors/vscode/language-configuration.json"),
    (
        "zl.tmLanguage.json",
        ROOT / "editors/jetbrains/src/main/resources/textmate/zl.tmLanguage.json",
    ),
]


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> int:
    check = "--check" in sys.argv[1:]
    problems: list[str] = []
    for name, target in TARGETS:
        src = SRC_DIR / name
        if not src.is_file():
            print(f"  ✗ 缺少源文件 {src.relative_to(ROOT)}")
            return 1
        if target.is_file() and digest(src) == digest(target):
            continue
        if check:
            problems.append(str(target.relative_to(ROOT)))
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src, target)
        print(f"  ✓ 已同步 {target.relative_to(ROOT)}")

    if check:
        if problems:
            print("以下副本与单一来源不一致（请运行 python3 tools/sync-editor-grammars.py）：")
            for p in problems:
                print(f"    {p}")
            return 1
        print("语法高亮副本与单一来源一致。")
        return 0

    # 顺手校验 JSON 合法（语法文件被三处消费，坏了会静默不高亮）
    for name, _ in TARGETS:
        json.loads((SRC_DIR / name).read_text(encoding="utf-8"))
    print("完成。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
