#!/usr/bin/env python3
"""校验zhul设计文档的一致性。

检查项：
  1. 表格列数一致（含转义管道）
  2. 代码围栏成对
  3. 相对链接的文件与锚点存在
  4. 小节引用（`NN-xx.md)§M`）在目标文档中真实存在
  5. 错误码覆盖：文档中出现的每个 Exxxx/Wxxxx/Hxxxx 都在 08 的全表中，且全表无重复

用法： python3 tools/check-docs.py [docs 目录，默认 docs]
退出码：0 全部通过；1 存在问题
"""
import json
import glob
import os
import re
import sys

INDEX_DOC = "README.md"
CODE_TABLE_DOC = "08-诊断接口与编辑器.md"
SPEC_DIR = "spec"
SYNTAX_DOC = "syntax.md"
GRAMMAR_FILE = "grammar.ebnf"


def cells(line):
    return re.split(r"(?<!\\)\|", line.strip())[1:-1]


def sections(text):
    out = set(re.findall(r"^## (\d+)\.", text, re.M))
    out |= {f"{a}.{b}" for a, b in re.findall(r"^### (\d+)\.(\d+)", text, re.M)}
    return out


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else "docs"
    files = sorted(f for f in os.listdir(root) if f.endswith(".md"))
    if not files:
        print(f"未找到 markdown：{root}")
        return 1

    texts = {f: open(os.path.join(root, f), encoding="utf-8").read() for f in files}
    anchors = {f: set(re.findall(r'<a id="([A-Za-z0-9_-]+)">', t)) for f, t in texts.items()}
    secs = {f: sections(t) for f, t in texts.items()}

    problems = []
    n_tables = n_fences = n_links = n_secrefs = 0

    for f, t in texts.items():
        lines = t.split("\n")

        # 1 + 2
        block, cur = [], []
        for i, line in enumerate(lines, 1):
            if line.strip().startswith("|"):
                cur.append((i, line))
            else:
                if cur:
                    block.append(cur)
                cur = []
        if cur:
            block.append(cur)
        n_tables += len(block)
        for b in block:
            width = len(cells(b[0][1]))
            for i, line in b:
                if len(cells(line)) != width:
                    problems.append(f"{f}:{i} 表格列数 {len(cells(line))} ≠ 表头 {width}")
        fences = len([l for l in lines if l.strip().startswith("```")])
        if fences % 2:
            problems.append(f"{f} 代码围栏未闭合（{fences} 个）")
        n_fences += fences

        # 3
        for m in re.finditer(r"\]\(([0-9A-Za-z\u4e00-\u9fff\-\.]+\.md)(#[A-Za-z0-9_-]+)?\)", t):
            target, anchor = m.group(1), m.group(2)
            n_links += 1
            if not os.path.exists(os.path.join(root, target)):
                problems.append(f"{f} 链接目标不存在：{target}")
            elif anchor and anchor[1:] not in anchors.get(target, set()):
                problems.append(f"{f} 锚点不存在：{target}{anchor}")

        # 4
        for m in re.finditer(r"([0-9]{2}-[^)\s]+\.md)\)§(\d+(?:\.\d+)?)", t):
            target, sec = m.group(1), m.group(2)
            n_secrefs += 1
            if target in secs and sec not in secs[target]:
                problems.append(f"{f} 小节引用失效：{target} §{sec}")

    # 5
    spec_text = ""
    if os.path.isdir(SPEC_DIR):
        for f in sorted(os.listdir(SPEC_DIR)):
            if f.endswith((".md", ".ebnf")):
                spec_text += open(os.path.join(SPEC_DIR, f), encoding="utf-8").read()
    table_doc = texts.get(CODE_TABLE_DOC, "")
    listed = set(re.findall(r"^\| `([EWH]\d{4})` \|", table_doc, re.M))
    used = set()
    for t in texts.values():
        used |= set(re.findall(r"\b[EWH]\d{4}\b", t))
    used |= set(re.findall(r"\b[EWH]\d{4}\b", spec_text))
    for code in sorted(used - listed):
        problems.append(f"错误码未收录于 {CODE_TABLE_DOC} 全表：{code}")
    for code in sorted(listed - used):
        problems.append(f"全表收录但文档未使用：{code}")
    dups = [c for c in listed if len(re.findall(rf"^\| `{c}` \|", table_doc, re.M)) > 1]
    for code in sorted(dups):
        problems.append(f"全表重复行：{code}")

    # 5.5 文档索引完整性：`docs/*.md` 都该在 `docs/README.md` 里被索引到。
    #
    # 为什么加这条：新增了 `16-共享事实与边界.md`，站点接好了、侧边栏也接了，
    # 但**索引页漏了它**，而当时的门禁只检查"链接能不能解析"，不检查"有没有被索引"。
    index_doc = texts.get(INDEX_DOC, "")
    for name in sorted(os.path.basename(f) for f in glob.glob(os.path.join(root, "*.md"))):
        if name in (INDEX_DOC, "README.md") or name.startswith("附录"):
            continue
        if name not in index_doc:
            problems.append(f"设计文档未被 {INDEX_DOC} 索引：{name}")

    # 6 关键字一致性：spec/syntax.md 声明的关键字必须出现在 spec/grammar.ebnf
    grammar_path = os.path.join(SPEC_DIR, GRAMMAR_FILE)
    syntax_path = os.path.join(SPEC_DIR, SYNTAX_DOC)
    if os.path.exists(grammar_path) and os.path.exists(syntax_path):
        grammar = open(grammar_path, encoding="utf-8").read()
        keywords = set()
        for line in open(syntax_path, encoding="utf-8"):
            if re.match(r"^\| (保留字|运算符关键字|上下文关键字) \|", line):
                keywords |= set(re.findall(r"`([a-z_]+)`", line))
        for kw in sorted(keywords):
            if f'"{kw}"' not in grammar:
                problems.append(f"关键字未出现在 {GRAMMAR_FILE}：{kw}")
        print(f"关键字：{len(keywords)} 个（已与 {GRAMMAR_FILE} 对照）")

    # 7 JSON 与码表对账
    diag_path = os.path.join(SPEC_DIR, "diagnostics.json")
    if os.path.exists(diag_path):
        try:
            dj = json.load(open(diag_path, encoding="utf-8"))
        except Exception as exc:  # noqa: BLE001
            problems.append(f"diagnostics.json 无法解析：{exc}")
        else:
            jcodes = {c["code"] for c in dj["codes"]}
            for c in sorted(jcodes - listed):
                problems.append(f"diagnostics.json 有而 08 表无：{c}")
            for c in sorted(listed - jcodes):
                problems.append(f"08 表有而 diagnostics.json 无：{c}")
            for c in dj["codes"]:
                for k in ("severity", "category", "message", "messageEn", "definedIn"):
                    if not c.get(k):
                        problems.append(f"{c['code']} 缺字段 {k}")
            print(f"diagnostics.json：{len(jcodes)} 条，分类 {len(dj['categories'])} 个")

    # 8 所有 JSON 必须可解析
    for dirpath, _, filenames in os.walk(SPEC_DIR):
        for fn in filenames:
            if fn.endswith(".json"):
                fp = os.path.join(dirpath, fn)
                try:
                    json.load(open(fp, encoding="utf-8"))
                except Exception as exc:  # noqa: BLE001
                    problems.append(f"{fp} 无法解析：{exc}")

    print(f"文档 {len(files)} 份 ｜ 表格 {n_tables} ｜ 围栏 {n_fences} ｜ 链接 {n_links} ｜ 小节引用 {n_secrefs}")
    print(f"错误码：全表 {len(listed)} 条，文档使用 {len(used)} 条")
    # 9) 标准库签名表 ↔ spec/stdlib.md 互相校对
    stdlib_json = os.path.join(SPEC_DIR, "stdlib.json")
    stdlib_md = os.path.join(SPEC_DIR, "stdlib.md")
    if os.path.exists(stdlib_json) and os.path.exists(stdlib_md):
        try:
            with open(stdlib_json, encoding="utf-8") as f:
                doc = json.load(f)
        except Exception as exc:  # noqa: BLE001
            problems.append(f"stdlib.json 无法解析：{exc}")
            doc = None
        if doc is not None:
            with open(stdlib_md, encoding="utf-8") as f:
                prose = f.read()
            for kind in doc.get("kinds", []):
                fam = kind["family"]
                # 族名或它的任一声明路径出现即算已声明（如族 AnalogIn 也写作 Adc）
                if not any(name in prose for name in [fam, *kind.get("paths", [])]):
                    problems.append(f"stdlib.md 未提到种类 {fam}")
                names = [m["name"] for m in kind.get("methods", [])] + list(
                    kind.get("pending", [])
                )
                for name in names:
                    if f"`{name}(" not in prose and f"`{name}`" not in prose:
                        problems.append(
                            f"stdlib.md 未声明 {fam}.{name}（stdlib.json 已登记）"
                        )
                # 同一个方法不能既实现又待实现
                both = set(m["name"] for m in kind.get("methods", [])) & set(
                    kind.get("pending", [])
                )
                for name in sorted(both):
                    problems.append(f"{fam}.{name} 同时在 methods 与 pending 中")
            for b in doc.get("builtins", []):
                if f"`{b['name']}" not in prose:
                    problems.append(f"stdlib.md 未声明内建 {b['name']}")
            # 事件名闭集：数据表里的事件必须都在散文的事件表里
            for kind in doc.get("kinds", []):
                for ev in kind.get("events", []):
                    if f"`{ev['name']}`" not in prose:
                        problems.append(
                            f"stdlib.md 未声明事件 {kind['family']}.{ev['name']}"
                        )

    if problems:
        print(f"\n发现 {len(problems)} 个问题：")
        for p in problems:
            print("  -", p)
        return 1
    print("\n全部检查通过。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
