#!/usr/bin/env python3
"""两个后端的横向对比：构建耗时、产物体积、支持度。

性能对比里**只有可比的才并列**：外设/任务/中断只有 clang 支持，比不了；
所以用一个两者都能编的内核（examples/bench-kernel）比体积与构建耗时，
执行侧只对自研后端给出解释器步数（C 后端没有解释器）。

支持度对比取自 spec/capabilities.json（每条都有执行断言），所以不会手抄错。

**数据是本机生成的、机器相关**：`tools/backend-compare.json` 里的构建耗时与产物体积
带着本机的数值（CPU、C 编译器版本、链接器都会影响），只用于"同一台机器上两个后端横向比"，
不能当跨机性能基线（基线见 `tools/perf-baseline.json`）；支持度与模型核对则与机器无关。
`--check` 因此只校验支持度统计，不逐字节比对耗时/体积。

用法：
  python3 tools/backend-compare.py            打印
  python3 tools/backend-compare.py --write     写 tools/backend-compare.json（供首页生成用）
  python3 tools/backend-compare.py --check     校验上面的 JSON 是否最新
"""

from __future__ import annotations

import json
import re
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ZL = ROOT / "target/debug/zl"
KERNEL = "examples/bench-kernel/main.zl"
OUT = ROOT / "tools/backend-compare.json"

# 写进 JSON 的第一行：这份数据是**本机生成**的，耗时/体积随机器变，别当跨机基线
NOTE = (
    "本文件由 `python3 tools/backend-compare.py --write` 在**本机生成**；"
    "build_seconds_median / size_bytes / interp_steps 含本机数值（随 CPU、C 编译器与"
    "链接器版本变化），只能在同一台机器上横向比较，不是跨机性能基线（基线见 "
    "tools/perf-baseline.json）；support 与 model 取自仓库内的能力矩阵与独立模型，与机器无关。"
)


def run(cmd: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, capture_output=True, text=True, cwd=ROOT, timeout=600)


def model_expected() -> dict:
    """用**独立模型**算出内核的期望值（u16 赋值截断语义，与 C 一致）。

    为什么不直接在宿主跑同一内核：语言禁止事件处理器里出现无界循环
    （`E9207`），而内核的函数都是不定长循环 —— 这是有意设计，不是缺陷。
    所以"两边算得一样"用独立模型核对：模型不依赖任何后端实现。
    """
    M = 1 << 16

    def u16(v: int) -> int:
        return v & 0xFFFF

    buf = [0] * 16
    for i in range(64):
        buf[i & 15] = u16(i)
    s1 = u16(0)
    for j in range(16):
        s1 = u16(s1 + buf[j])
    x, y, acc = u16(1), u16(2), u16(0)
    for _ in range(32):
        x = u16(x + 3)
        y = u16(y + 6)
        acc = u16(acc + x + y)
    v, k = u16(1), u16(0)
    for _ in range(64):
        v = u16((v << 1) ^ (v >> 2) ^ k)
        k = u16(k + 3)
    # `sum_for(64)`：`examples/bench-kernel/main.zl` 里 `bench()` 的第 4 项
    # （`for i in 0..64 { acc +%= i *% 3 }`）。这一项是**后来加进内核的**，模型最初漏了它，
    # 于是 `expected` 比 `zl_result` 少 **6048**（= 3 × 63×64/2），`model.agree=false`。
    # 2026-10-23 补上：41526 + 6048 = 47574，与 `zl_result` 一致 ⇒ 是**模型**错、后端对。
    s_for = u16(0)
    for i in range(64):
        s_for = u16(s_for + u16(u16(i) * u16(3)))
    return {"expected": u16(u16(u16(s1 + acc) + v) + s_for)}


def measure(backend: str, rounds: int = 5) -> dict:
    sizes, times, steps, r0 = [], [], None, None
    for _ in range(rounds):
        t0 = time.perf_counter()
        out = run(
            [str(ZL), "build", "--target", "thumbv7m-none-eabi", "--backend", backend, KERNEL]
        )
        dt = time.perf_counter() - t0
        if out.returncode != 0:
            return {"backend": backend, "ok": False, "error": (out.stdout + out.stderr)[:200]}
        times.append(dt)
        text = out.stdout + out.stderr
        if backend == "clang":
            m = re.search(r"Flash\s+(\d+)/", text)
            sizes.append(int(m.group(1)) if m else None)
        else:
            m = re.search(r"app\.bin（(\d+) 字节）", text)
            sizes.append(int(m.group(1)) if m else None)
    # 自研后端：统计一次（放开护栏，且只在自己跑得完时报告）
    if backend == "zl":
        out = run(
            [
                str(ZL), "build", "--target", "thumbv7m-none-eabi",
                "--backend", "zl", "--stats", KERNEL,
            ]
        )
        text = out.stdout + out.stderr
        m = re.search(r"解释器步数:\s*(\d+)", text)
        steps = int(m.group(1)) if m else None
        m2 = re.search(r"bench\(\) → r0=(\d+)", text)
        r0 = int(m2.group(1)) if m2 else None
    sizes = [s for s in sizes if s is not None]
    return {
        "backend": backend,
        "ok": True,
        "build_seconds_median": statistics.median(times),
        "size_bytes": min(sizes) if sizes else None,
        "interp_steps": steps,
        "result_r0": r0,
    }


def support_summary() -> dict:
    m = json.loads((ROOT / "spec/capabilities.json").read_text(encoding="utf-8"))
    only_clang, only_zl, both, neither = [], [], [], []
    for e in m["entries"]:
        st = e.get("status") or {}
        c, z = st.get("clang"), st.get("zl")
        # 只比"两个后端都有表态"的条目：只写了一列的是后端专属行（如 zl 后端覆盖范围），
        # 把它们算成「只有某个后端支持」是统计口径错误。
        if c is None or z is None:
            continue
        yes = lambda v: v == "yes"  # noqa: E731
        if yes(c) and yes(z):
            both.append(e["name"])
        elif yes(c):
            only_clang.append(e["name"])
        elif yes(z):
            only_zl.append(e["name"])
        else:
            neither.append(e["name"])
    return {
        "both": len(both),
        "only_clang": len(only_clang),
        "only_zl": len(only_zl),
        "neither": len(neither),
        "only_clang_examples": only_clang[:8],
    }


def main() -> int:
    args = sys.argv[1:]
    data = {
        "note": NOTE,
        "kernel": KERNEL,
        "backends": [measure("clang"), measure("zl")],
        "support": support_summary(),
        "model": model_expected(),
    }
    # 模型核对在任何写盘/打印之前算好（否则 --write 会写出没有核对结果的 JSON）
    zl_side = next((b for b in data["backends"] if b["backend"] == "zl"), {})
    got, want = zl_side.get("result_r0"), data["model"].get("expected")
    data["model"]["zl_result"] = got
    data["model"]["agree"] = got is not None and got == want
    text = json.dumps(data, ensure_ascii=False, indent=2) + "\n"
    if "--write" in args:
        OUT.write_text(text, encoding="utf-8")
        print(f"已写 {OUT.relative_to(ROOT)}")
        return 0
    if "--check" in args:
        old = OUT.read_text(encoding="utf-8") if OUT.is_file() else ""
        # 只校验结构可解析与支持度数字（体积/耗时随环境变化，不做逐字节比对）
        if not old:
            print("缺少 tools/backend-compare.json：先跑 `python3 tools/backend-compare.py --write`")
            return 1
        prev = json.loads(old)
        if prev.get("support") != data["support"]:
            print("支持度统计变了：跑 `python3 tools/backend-compare.py --write` 更新")
            return 1
        print("后端对比数据可用（支持度一致）")
        return 0
    print(json.dumps(data, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
