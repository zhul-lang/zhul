#!/usr/bin/env python3
"""诊断参数名校验：参数名必须与该错误码模板里的占位符对得上。

为什么需要它：我写 `match` 判别式检查时随手传了 `arg("detail", …)`，
而 `E3001` 的模板是「类型不匹配：期望 {expected}，实际 {actual}」——
于是用户看到的是**没被替换的占位符**：「期望 {expected}，实际 {actual}」。
渲染不会因此报错，测试也只断言"报了 E3001"，就这么漏过去了。

两个方向：
  1. 源码里给的参数名必须是该码模板里的占位符（最有价值：防"名字写错"）；
  2. 模板里的每个占位符都必须有人提供（否则那条消息永远带洞）。

认两种写法：`Diagnostic::new("E..").arg("k", v)` 与 `self.diag("E..", span, &[("k", v)])`。
按括号配平取实参，避免把不相干的元组算进来。

用法：python3 tools/check-diagnostic-args.py [--quiet]
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = ROOT / "spec" / "diagnostics.json"
SRC_GLOBS = ["crates/*/src/**/*.rs"]


def balanced(text: str, open_idx: int) -> str:
    """从 `text[open_idx]`（应为左括号）起取到配平的右括号，返回括号内内容。"""
    depth = 0
    for i in range(open_idx, len(text)):
        c = text[i]
        if c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                return text[open_idx + 1 : i]
    return text[open_idx + 1 :]


def skip_call(text: str, open_idx: int) -> int:
    """返回 `text[open_idx]` 处括号配平之后的下一字符位置。"""
    depth = 0
    for i in range(open_idx, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i + 1
    return len(text)


def code_calls(text: str):
    """产出 (code, kind, 实参文本)。kind ∈ {"chain", "diag"} —— 两者取键方式不同。"""
    for m in re.finditer(r'Diagnostic::new\(\s*"([EWH]\d{4})"\s*\)', text):
        code = m.group(1)
        args = ""
        pos = m.end()
        while True:
            a = re.compile(r"\s*\.arg\(").match(text, pos)
            if not a:
                break
            open_idx = a.end() - 1
            args += balanced(text, open_idx) + ","
            pos = skip_call(text, open_idx)
        yield code, "chain", args
    for m in re.finditer(r'(?:self\.)?diag\(\s*"([EWH]\d{4})"', text):
        open_idx = text.rindex("(", m.start(), m.end())
        yield m.group(1), "diag", balanced(text, open_idx)


def top_level_parts(args: str) -> list[str]:
    """按顶层逗号切分实参（跳过括号与字符串内部）。"""
    out, depth, cur, in_str = [], 0, "", False
    i = 0
    while i < len(args):
        c = args[i]
        if in_str:
            cur += c
            if c == "\\" and i + 1 < len(args):
                cur += args[i + 1]
                i += 2
                continue
            if c == '"':
                in_str = False
        else:
            if c == '"':
                in_str = True
                cur += c
            elif c in "([{":
                depth += 1
                cur += c
            elif c in ")]}":
                depth -= 1
                cur += c
            elif c == "," and depth == 0:
                out.append(cur)
                cur = ""
            else:
                cur += c
        i += 1
    if cur.strip():
        out.append(cur)
    return out


def keys_chain(args: str) -> set[str]:
    """链式 `.arg(...)`：**只有第一个**顶层部分是参数名（其余是值）。

    一次 `.arg("missing", "Yellow")` 的实参文本是 `"missing", "Yellow"` ——
    逗号后面是**值**。早先版本把两段都当名字，于是单元测试里的 `"Yellow"` 被误报。
    """
    parts = top_level_parts(args)
    if not parts:
        return set()
    m = re.match(r'\s*"([A-Za-z_][A-Za-z0-9_]*)"', parts[0])
    return {m.group(1)} if m else set()


def keys_diag(args: str) -> set[str]:
    """`diag(code, span, &[("k", v), …])`：取数组里每个元组的键。

    这里放宽成"所有形如 `("k",` 的字面量"是对的：值通常是表达式或
    `"…".to_string()`，不会以 `("x",` 的形态出现，所以不会误收（实测过）。
    """
    return set(re.findall(r'\(\s*"([A-Za-z_][A-Za-z0-9_]*)"\s*,', args))


def report_mode() -> int:
    """`--report`：列出「模板没有占位符、却用 arg 传细节」的码。

    这些码的**文本输出**里细节会被静默丢掉（JSON 消费者仍拿得到 `arg`）。
    是否需要补 `note` 要靠人判断（有些细节只对机器有意义），所以这里是**报告**而非门禁。
    """
    spec = json.loads(SPEC.read_text(encoding="utf-8"))
    templates = {c["code"]: c["message"] for c in spec["codes"]}
    used: dict[str, set[str]] = {}
    files: list[Path] = []
    for g in SRC_GLOBS:
        files.extend(sorted(ROOT.glob(g)))
    for f in files:
        text = f.read_text(encoding="utf-8")
        for code, kind, args in code_calls(text):
            if code not in templates:
                continue
            names = keys_chain(args) if kind == "chain" else keys_diag(args)
            if names:
                used.setdefault(code, set()).update(names)
    print("模板没有占位符、却用 arg 传细节的码（文本输出会丢这些细节）：")
    n = 0
    for code, tmpl in sorted(templates.items()):
        if "{" in tmpl:
            continue
        names = used.get(code)
        if names:
            n += 1
            print(f"  · {code}  {tmpl}\n      arg: {sorted(names)}")
    print(f"\n共 {n} 条。判断规则：细节**人读也需要** → 在该站点补 note；只对机器有意义 → 保持现状。")
    return 0


def main() -> int:
    if "--report" in sys.argv:
        return report_mode()
    quiet = "--quiet" in sys.argv
    spec = json.loads(SPEC.read_text(encoding="utf-8"))
    templates = {c["code"]: c["message"] for c in spec["codes"]}
    provided: dict[str, set[str]] = {c: set() for c in templates}
    problems: list[str] = []

    files: list[Path] = []
    for g in SRC_GLOBS:
        files.extend(sorted(ROOT.glob(g)))

    for f in files:
        text = f.read_text(encoding="utf-8")
        for code, kind, args in code_calls(text):
            tmpl = templates.get(code)
            if tmpl is None:
                continue
            names = keys_chain(args) if kind == "chain" else keys_diag(args)
            holes = set(re.findall(r"\{(\w+)\}", tmpl))
            for name in sorted(names):
                provided.setdefault(code, set()).add(name)
                # 模板本来就没有占位符时，多传几个参数是**无害**的（消息里用不到），不报；
                # 只在模板**有**占位符、而这个名字不在其中时才报 —— 那才是"名字写错"。
                if holes and "{" + name + "}" not in tmpl:
                    problems.append(
                        f"{f.relative_to(ROOT)}: `{code}` 传了参数 `{name}`，"
                        f"但模板里没有这个占位符（模板：{tmpl}）"
                    )

    for code, tmpl in sorted(templates.items()):
        holes = set(re.findall(r"\{(\w+)\}", tmpl))
        missing = holes - provided.get(code, set())
        if missing:
            problems.append(
                f"{code} 的模板里有占位符没人提供：{sorted(missing)}（模板：{tmpl}）"
            )

    if problems and not quiet:
        print("诊断参数校验发现：")
        for p in problems:
            print(f"  · {p}")
    if problems:
        print(f"\n诊断参数校验**未通过**：{len(problems)} 处")
        return 1
    print(f"诊断参数校验通过：{len(templates)} 条码的占位符与源码里的参数名对得上")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
