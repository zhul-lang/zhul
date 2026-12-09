#!/usr/bin/env python3
"""把 README 里的**数字**从"手写"改成"脚本核对/生成" —— 根治数字漂移。

用法：
    python3 tools/gen-readme-numbers.py            # 打印实测数字 + 与 README 的差异
    python3 tools/gen-readme-numbers.py --check    # 有漂移 ⇒ 退出码 1（进 CI）
    python3 tools/gen-readme-numbers.py --write    # 把实测数字写回 README

只统计**能从文件系统数出来**的东西；数不出来的（如"测试函数数"要跑 cargo）一律不写死 ✓。
"""
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def count_dirs(rel):
    d = os.path.join(ROOT, rel)
    if not os.path.isdir(d):
        return 0
    return sum(1 for n in os.listdir(d) if os.path.isdir(os.path.join(d, n)))


def count_files(rel, suffix):
    d = os.path.join(ROOT, rel)
    if not os.path.isdir(d):
        return 0
    if rel == "docs":
        return sum(1 for n in os.listdir(d) if n.endswith(suffix) and not n.startswith("README"))
    return sum(1 for n in os.listdir(d) if n.endswith(suffix))


def count_packages(kind):
    """packages/<kind>/<vendor>/<pkg>/ 的个数。"""
    base = os.path.join(ROOT, "packages", kind)
    if not os.path.isdir(base):
        return 0
    n = 0
    for vendor in os.listdir(base):
        vd = os.path.join(base, vendor)
        if not os.path.isdir(vd):
            continue
        n += sum(1 for p in os.listdir(vd) if os.path.isdir(os.path.join(vd, p)))
    return n


def real_numbers():
    return {
        "crates": count_dirs("crates"),
        "examples": count_dirs("examples"),
        "docs": count_files("docs", ".md"),
        "python_tools": count_files("tools", ".py"),
        "chip": count_packages("chip"),
        "board": count_packages("board"),
        "driver": count_packages("driver"),
        "probe": count_packages("probe"),
        "target": count_packages("target"),
    }


# README 里要核对的锚点：正则 → 用哪个数字
ANCHORS = [
    (r"crates/\s+(\d+)\s+个 crate", "crates"),
    (r"设计文档（(\d+) 份", "docs"),
    (r"examples/\s+(\d+) 个可运行示例", "examples"),
    (r"\| 示例 \| \*\*(\d+) 个\*\*", "examples"),
    (r"\| `docs/` 设计文档 \| \*\*(\d+) 份\*\*", "docs"),
]


def main():
    nums = real_numbers()
    readme = os.path.join(ROOT, "README.md")
    text = open(readme, encoding="utf-8").read()

    print("实测数字：")
    for k, v in nums.items():
        print(f"  {k:14s} = {v}")

    drift = []
    for pat, key in ANCHORS:
        m = re.search(pat, text)
        if not m:
            print(f"  ⚠️ README 里找不到锚点：{pat}")
            continue
        got = int(m.group(1))
        want = nums[key]
        if got != want:
            drift.append((pat, key, got, want))

    if not drift:
        print("\n✓ README 的数字与实测一致")
        return 0

    print("\n✗ 漂移：")
    for pat, key, got, want in drift:
        print(f"  {key}: README 写 {got}，实测 {want}")

    if "--write" in sys.argv:
        for pat, key, got, want in drift:
            text = re.sub(pat, lambda m, w=want: m.group(0).replace(str(m.group(1)), str(w), 1), text, count=1)
        open(readme, "w", encoding="utf-8").write(text)
        print("\n已写回 README ✓（再跑一次 --check 确认）")
        return 0

    if "--check" in sys.argv:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
