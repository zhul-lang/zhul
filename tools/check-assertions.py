#!/usr/bin/env python3
"""断言强度审计（S2）：找出**能通过、但通过得没有意义**的断言。

为什么需要它：这个项目已经踩过两次"断言太弱"——
  · `assert!(out.contains("65536"))` 在**默认芯片**的输出里也成立（真正想钉的是"芯片包的内存被用上了"）；
  · `assert!(out.contains("n: 1"))` 猜错了运行时的打印格式，测试红了但代码是对的。
弱断言比没有断言更坏：它给出"有覆盖"的错觉。

三条规则（只查**高置信**的形态，宁可漏报也不制造噪音）：

  A 纯数字子串    `contains("65536")` —— 裸十进制数字很容易在别处匹配到。
                 修法：把上下文带上（`=65536`、`/65536 B`、`n=1`），或改成解析后比较。
  B 只断言失败    `assert!(!ok)` 且整条测试里**没有任何 contains(...)** ——
                 那等于"只要它失败就行"，连"因为什么失败"都不管。
                 修法：断言具体诊断码（如 `E9304`）或别的标识文本。
                 注：一度写成"必须出现 E/W 错误码"，那样会误报大量用其它标识文本的测试。
  C 只断言存在    测试体里只有 `is_file()` / `exists()`，没有读内容 —— 存在 ≠ 正确。
                 修法：读回来核对（本项目已有先例：`app.hex` 读回来与 `app.bin` 逐字节比）。

放行：在断言所在行或上一行写注释 `// 弱断言-可接受：<理由>`。

用法：
    python3 tools/check-assertions.py            # 检查（CI 用）
    python3 tools/check-assertions.py --quiet
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# 搜哪些文件：只查集成测试（单元测试里的断言通常紧跟实现，噪音大）
GLOBS = ["crates/*/tests/*.rs"]

# 纯数字子串：>= 4 位的裸十进制（`0x…`、带点的版本号、带上下文的都不算）
NUMERIC = re.compile(r'\.contains\(\s*"(\d{4,})"\s*\)')
# 只断言失败
FAIL_ONLY = re.compile(r"assert!\(\s*!\s*(ok|success|status\.success\(\))\b")
# 任何"看输出内容"的断言（说明测试关心失败**为什么**发生）
CONTAINS = re.compile(r"\.contains\(")
# 只断言存在
EXISTS = re.compile(r"\.(is_file|exists)\(\)")
READS = re.compile(r"(read_to_string|fs::read\(|read_dir|parse_elf|from_utf8)")

ALLOW = "弱断言-可接受"


def functions(text: str):
    """粗略切出 `fn name(...) { … }` 块（按花括号配平，够用且不依赖解析器）。"""
    for m in re.finditer(r"\bfn\s+(\w+)\s*\(", text):
        i = text.find("{", m.end())
        if i < 0:
            continue
        depth = 0
        for j in range(i, len(text)):
            if text[j] == "{":
                depth += 1
            elif text[j] == "}":
                depth -= 1
                if depth == 0:
                    yield m.group(1), m.start(), text[i : j + 1]
                    break


def allowed(lines: list[str], lineno: int) -> bool:
    """本行或上一行有豁免注释就算放行。"""
    for k in (lineno - 1, lineno - 2):
        if 0 <= k < len(lines) and ALLOW in lines[k]:
            return True
    return False


def main() -> int:
    quiet = "--quiet" in sys.argv
    files: list[Path] = []
    for g in GLOBS:
        files.extend(sorted(ROOT.glob(g)))
    problems: list[str] = []
    checked = 0
    for f in files:
        text = f.read_text(encoding="utf-8")
        lines = text.splitlines()
        rel = f.relative_to(ROOT)
        for name, _start, body in functions(text):
            checked += 1
            base = text[:_start].count("\n") + 1
            # A 纯数字子串
            for m in NUMERIC.finditer(body):
                line = base + body[: m.start()].count("\n")
                if allowed(lines, line + 1):
                    continue
                problems.append(
                    f"{rel}:{line + 1}  [{name}] 纯数字子串断言 contains(\"{m.group(1)}\")"
                    " —— 很容易在别处匹配到；带上上下文或解析后比较"
                )
            # B 只断言失败且没有错误码
            if FAIL_ONLY.search(body) and not CONTAINS.search(body):
                loc = FAIL_ONLY.search(body)
                line = base + body[: loc.start()].count("\n")
                if not allowed(lines, line + 1):
                    problems.append(
                        f"{rel}:{line + 1}  [{name}] 只断言失败、没断言**为什么**失败"
                        "（加具体诊断码，如 E9304）"
                    )
            # C 只断言存在
            if EXISTS.search(body) and not READS.search(body):
                loc = EXISTS.search(body)
                line = base + body[: loc.start()].count("\n")
                if not allowed(lines, line + 1):
                    problems.append(
                        f"{rel}:{line + 1}  [{name}] 只断言存在（is_file/exists），没有读回来核对"
                    )
    if problems and not quiet:
        print("断言强度审计发现：")
        for p in problems:
            print(f"  · {p}")
    if problems:
        print(f"\n断言强度审计**未通过**：{len(problems)} 处（共检查 {len(files)} 个文件、{checked} 条测试函数）")
        print("放行写法：在断言那行（或上一行）写 `// 弱断言-可接受：<理由>`")
        return 1
    print(f"断言强度审计通过：{len(files)} 个文件、{checked} 条测试函数，无高置信弱断言")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
