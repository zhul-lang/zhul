#!/usr/bin/env python3
"""共享事实校验（T3）：这份文档是给zhul-simulation/zhul-hardware对接用的，它**必须与实现一致**。

校验两件事，都是"文档一漂移就会误导对面"的地方：

  ① **来源可达**：`docs/16-共享事实与边界.md` 第 1 节表里引用的每个路径都得存在
     —— 免得文档指向一个已经改名/挪走的文件（对面按图索骥却找不到）。
  ② **产物名与实测一致**：文档（与 `spec/abi-and-targets.md` §1.1）里列的产物名，
     必须与**真的构建一次** `examples/blink` 得到的文件一致。
     这条不是形式主义：T1 之前文档写着三种格式、实际只产出两种，正是这么漂的。

用法：
    python3 tools/check-shared-facts.py            # 校验（CI 用）
    python3 tools/check-shared-facts.py --quiet
"""
from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOC = ROOT / "docs" / "16-共享事实与边界.md"
ABI = ROOT / "spec" / "abi-and-targets.md"
ZL = ROOT / "target" / "debug" / "zl"
OUT = ROOT / "target" / "zl-build" / "thumbv7m-debug-blink-main"

# 规范里承诺的产物名（唯一来源：abi §1.1 的表）
ARTIFACTS = ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"]


def main() -> int:
    quiet = "--quiet" in sys.argv
    problems: list[str] = []
    if not DOC.is_file():
        print(f"缺少 {DOC.relative_to(ROOT)}")
        return 1
    text = DOC.read_text(encoding="utf-8")

    # ① 表里引用的路径都要存在（取 markdown 链接里的相对路径）
    refs = re.findall(r"\]\(([^)#]+?)\)", text)
    checked = 0
    for ref in refs:
        if ref.startswith("http"):
            continue
        target = (DOC.parent / ref).resolve()
        checked += 1
        if not target.exists():
            problems.append(f"文档引用的路径不存在：{ref}（解析为 {target}）")

    # ② 产物名与实测一致
    if not ZL.is_file():
        problems.append("找不到 target/debug/zl（先构建 CLI）")
    else:
        proc = subprocess.run(
            [str(ZL), "build", "--target", "thumbv7m-none-eabi", "examples/blink/main.zl"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        if proc.returncode != 0:
            problems.append(f"构建 blink 失败：{(proc.stdout + proc.stderr).strip()[:200]}")
        else:
            actual = sorted(p.name for p in OUT.glob("app.*"))
            # 按**集合**比：文件名的字母序与文档里的叙述顺序本来就不必一致
            if set(actual) != set(ARTIFACTS):
                problems.append(
                    f"产物名与承诺不一致：实际 {actual}，规范写的是 {sorted(ARTIFACTS)}"
                )
            # 文档与规范都得把每个产物名写出来（漏一个就是对面装载器会踩的坑）
            for a in ARTIFACTS:
                if a not in text:
                    problems.append(f"{DOC.name} 没提到产物 `{a}`")
                if a not in ABI.read_text(encoding="utf-8"):
                    problems.append(f"{ABI.name} §1.1 没提到产物 `{a}`")

    if problems and not quiet:
        print("共享事实校验发现：")
        for p in problems:
            print(f"  · {p}")
    if problems:
        print(f"\n共享事实校验**未通过**：{len(problems)} 处")
        return 1
    print(f"共享事实校验通过：{checked} 条来源可达、产物名与实测一致（{' '.join(ARTIFACTS)}）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
