#!/usr/bin/env python3
"""从《STC8H 系列技术手册》全本抽出本仓库引用的页，写成带印刷页码的 Markdown。

为什么不把 72 MB 的 PDF 入库：仓库只保留**可复核的摘录**（每页带 `===== 印刷页 N =====`），
全本的 URL / 字节数 / SHA-256 记在 `../SOURCE`，任何人都能下载同一份原件核对。

用法（本机已实测，见 `../SOURCE` 的哈希）：
    python3 extract_stc8h.py /path/to/STC8H.pdf > stc8h-isp-8.md

页码口径：**印刷页码 = PDF 页序 − 37**（手册封面/目录共 37 页）；脚本按这个偏移标注。
"""
from __future__ import annotations

import hashlib
import sys

from pypdf import PdfReader

EXPECTED_SHA256 = "c7ac6c422f044436f9ef3444fdbec6c3e475e5b1bff95be943eb59134bc444cd"

# 抽哪些 PDF 页（闭区间）以及为什么抽
RANGES = [
    (830, 842, "第 8 章 ISP 下载：§8.1 p.795、§8.2 流程图 p.797-798、§8.3 参考代码 p.799-805"),
    (454, 455, "§4.5 STC8H8K64U 选型表与存储器：64K Flash / 128 B DATA / 128 B IDATA / 8192 B XDATA p.417-418"),
    (870, 873, "第 10 章 存储器：§10.1 p.833、§10.2 容量表 p.834、§10.2.1 p.834-835、AUXR p.836"),
    (1183, 1186, "第 16 章 定时器：模式 0 = 16 位自动重装、AUXR 的 T0x12 / 重装数公式 p.1146-1149"),
    (1303, 1305, "第 18 章 串口：S2CON 位图、串口 1 功能脚 P3.0/P3.1 p.1266-1268"),
    (2060, 2076, "附录 DD STC8H 系列头文件定义（SFR 地址表）p.2023-2039"),
]


def main() -> int:
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    path = sys.argv[1]
    raw = open(path, "rb").read()
    sha = hashlib.sha256(raw).hexdigest()
    print(f"<!-- STC8H.pdf：{len(raw)} 字节；SHA-256 {sha}；期望 {EXPECTED_SHA256} -->")
    if sha != EXPECTED_SHA256:
        print("SHA-256 与 SOURCE 记录的不一致 —— 拒绝摘录（换了一份文件就会这样）", file=sys.stderr)
        return 1
    reader = PdfReader(path)
    for start, end, why in RANGES:
        print(f"\n<!-- 摘录 PDF {start}..{end}（印刷页 {start - 37}..{end - 37}）：{why} -->")
        for i in range(start - 1, end):
            text = reader.pages[i].extract_text() or ""
            print(f"\n===== 印刷页 {i + 1 - 37}（PDF 页 {i + 1}）=====")
            print(text.rstrip())
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
