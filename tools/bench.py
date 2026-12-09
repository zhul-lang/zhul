#!/usr/bin/env python3
"""zhul性能基线：运行时 / 代码体积 / 编译耗时。

为什么要有它：说"性能优先"就得先有数字。这个脚本把可复现的测量固定下来，
改编译器参数或加优化后，同一命令就能给出前后对比。

测什么：
  1 真机档代码体积  `zl build --target thumbv7m-none-eabi` → 解析资源报告里的 Flash 字节
                    （两个后端都测：clang 与自研 zl）
  2 宿主档运行耗时  固定 tick 数跑同一负载，取多轮中位数（宿主档是真机逻辑的功能等价物）
  3 编译耗时        同一条 `zl build` 的墙上时间
  4 zl 后端执行步数 `zl build --backend zl --stats` 打印内置 Thumb 解释器的执行步数
                    （这是"机器码到底执行了多少条"的硬指标）

用法：
  python3 tools/bench.py                 跑默认负载，打印表格
  python3 tools/bench.py --json          机器可读（做门禁/趋势用）
  python3 tools/bench.py --save base.json  存基线，便于前后对比
  python3 tools/bench.py --compare base.json  与基线比对（回归门禁）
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

# 负载：挑能覆盖"状态 + 数组 + 记录 + 循环 + 函数调用"的，且 tick 数足够大
# tick 数要足够大，否则测的是进程启动而不是负载（踩过：2 万 tick 只有 ~12ms，
# 噪声盖过信号；加到 200 万 tick 后负载才占主导）
WORKLOADS = [
    ("blink", "examples/blink/main.zl", 2_000_000),
    ("street-light", "examples/street-light/main.zl", 2_000_000),
    ("running-light", "examples/running-light/main.zl", 2_000_000),
    ("record-point", "examples/record-point/main.zl", 2_000_000),
]

# 自研后端能编的负载（纯计算 + 状态）
NATIVE_WORKLOADS = [
    ("native-backend", "examples/native-backend/main.zl"),
    # 内核也纳入：它的步数/周期能看住「局部变量驻留寄存器」这类优化
    ("bench-kernel", "examples/bench-kernel/main.zl"),
]


def run(cmd: list[str], timeout: int = 600) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, capture_output=True, text=True, cwd=ROOT, timeout=timeout)


def flash_bytes(workload: str, release: bool = False) -> int | None:
    # 尺寸必须来自**真实构建**：构建缓存命中时不会重印完整资源报告
    # （只给一句「复用产物」），所以这里加 --rebuild。
    rel = ROOT / workload
    args = [str(ZL), "build", "--rebuild", "--target", "thumbv7m-none-eabi"]
    if release:
        args.append("--release")
    args.append(str(rel))
    out = run(args)
    m = re.search(r"Flash\s+(\d+)/\d+\s*B", out.stdout + out.stderr)
    return int(m.group(1)) if m else None


def host_seconds(workload: str, ticks: int, rounds: int = 5, release: bool = False) -> float | None:
    """**只测运行时间**：先用 `--out` 构建到确定路径，再直接计时运行 N 次。

    两个踩过的坑：
    1. 一开始用 `zl build --run` 计时，把 C 编译时间也算进去了，于是得出
       「优化档位提高反而更慢」的假结论；
    2. 后来靠解析输出里的「已生成 <路径>」找产物，而**构建缓存命中时没有这行**，
       回退逻辑抓错了产物（把 release 当 debug 计时）。现在用 `--out` 指定路径。
    """
    rel = ROOT / workload
    profile = "release" if release else "debug"
    exe = ROOT / f"target/bench-run-{profile}"
    args = [str(ZL), "build", "--ticks", str(ticks), "--out", str(exe)]
    if release:
        args.append("--release")
    args.append(str(rel))
    out = run(args)
    if out.returncode != 0 or not exe.is_file():
        return None
    samples = []
    for _ in range(rounds):
        t0 = time.perf_counter()
        subprocess.run([str(exe)], capture_output=True, text=True, timeout=600)
        samples.append(time.perf_counter() - t0)
    return statistics.median(samples)


def compile_seconds(workload: str, rounds: int = 5, rebuild: bool = False) -> float | None:
    """构建耗时。

    `rebuild=True` → 冷（`--rebuild`，走完 C 编译与链接）；
    否则 → 热（第二次开始命中构建缓存，只剩前端解析/降级）。
    两者之差就是构建缓存省下的时间。
    """
    rel = ROOT / workload
    args = [str(ZL), "build", "--target", "thumbv7m-none-eabi"]
    if rebuild:
        args.append("--rebuild")
    args.append(str(rel))
    samples = []
    for _ in range(rounds):
        t0 = time.perf_counter()
        out = run(args)
        dt = time.perf_counter() - t0
        if out.returncode != 0:
            return None
        samples.append(dt)
    return statistics.median(samples)


def native_steps(workload: str) -> int | None:
    rel = ROOT / workload
    out = run(
        [str(ZL), "build", "--target", "thumbv7m-none-eabi", "--backend", "zl", "--stats", str(rel)]
    )
    m = re.search(r"解释器步数[:：]\s*(\d+)", out.stdout + out.stderr)
    return int(m.group(1)) if m else None


def native_cycles(workload: str) -> int | None:
    """自研后端的**估算周期数**（一阶近似，见 zl-arm `cycle_cost`）。

    为什么除了步数还要看周期：真机时间不等于指令条数 —— `LDR/STR` 约 2 周期、
    `ADDS` 约 1 周期。只看指令数会把"访存换 ALU"这类**真机更快**的优化误判成没收益。
    """
    rel = ROOT / workload
    out = run([str(ZL), "build", "--target", "thumbv7m-none-eabi", "--backend", "zl", "--stats", str(rel)])
    m = re.search(r"估算周期[:：]\s*(\d+)", out.stdout + out.stderr)
    return int(m.group(1)) if m else None


def collect() -> dict:
    data: dict = {"workloads": {}}
    for name, rel, ticks in WORKLOADS:
        entry = {
            "flash_bytes": flash_bytes(rel),
            "flash_bytes_release": flash_bytes(rel, release=True),
            "host_seconds": host_seconds(rel, ticks),
            "host_seconds_release": host_seconds(rel, ticks, release=True),
            "compile_seconds": compile_seconds(rel, rebuild=True),
            "compile_seconds_warm": compile_seconds(rel),
        }
        data["workloads"][name] = entry
    data["native"] = {}
    for name, rel in NATIVE_WORKLOADS:
        data["native"][name] = {"steps": native_steps(rel), "cycles": native_cycles(rel)}
    return data


def print_table(data: dict) -> None:
    print("\nzhul性能基线")
    print("=" * 78)
    print(
        f"{'负载':<14}{'Flash debug':>12}{'Flash rel':>10}"
        f"{'debug ms':>10}{'release ms':>12}{'编译冷 ms':>11}{'编译热 ms':>11}"
    )
    print("-" * 78)
    for name, e in data["workloads"].items():
        flash = e["flash_bytes"]
        host = e["host_seconds"]
        comp = e["compile_seconds"]
        rel_ms = e.get("host_seconds_release")
        warm = e.get("compile_seconds_warm")
        flash_rel = e.get("flash_bytes_release")
        print(
            f"{name:<14}"
            f"{(flash if flash is not None else '-'):>12}"
            f"{(flash_rel if flash_rel is not None else '-'):>10}"
            f"{(f'{host*1000:.0f}' if host is not None else '-'):>10}"
            f"{(f'{rel_ms*1000:.0f}' if rel_ms is not None else '-'):>12}"
            f"{(f'{comp*1000:.0f}' if comp is not None else '-'):>11}"
            f"{(f'{warm*1000:.0f}' if warm is not None else '-'):>11}"
        )
    print("-" * 78)
    for name, e in data.get("native", {}).items():
        steps, cycles = e.get("steps"), e.get("cycles")
        print(
            f"zl 后端 {name:<12}解释器步数：{steps if steps is not None else '-'}"
            f"　估算周期：{cycles if cycles is not None else '-'}"
        )
    print("=" * 78)


def compare(base: dict, cur: dict, tol: float = 0.10, times: bool = False) -> int:
    """回归门禁：**默认只看体积与步数**（稳定、可跨机器比）；加 --times 才比时间。"""
    bad = []
    for name, e in cur["workloads"].items():
        b = (base.get("workloads") or {}).get(name) or {}
        keys = [
            ("flash_bytes", "代码体积(debug)"),
            ("flash_bytes_release", "代码体积(release)"),
        ]
        # 时间只在与 --times 一起用时才门禁：不同机器/负载波动大，默认不做硬门禁
        if times:
            keys += [
                ("host_seconds", "宿主档耗时(debug)"),
                ("host_seconds_release", "宿主档耗时(release)"),
                ("compile_seconds", "编译耗时(冷)"),
            ("compile_seconds_warm", "编译耗时(热)"),
            ]
        for key, label in keys:
            bv, cv = b.get(key), e.get(key)
            if bv and cv and cv > bv * (1 + tol):
                bad.append(f"{name} {label}：{bv} → {cv}（+{(cv/bv-1)*100:.0f}%）")
    for name, e in cur.get("native", {}).items():
        b = (base.get("native") or {}).get(name) or {}
        bv, cv = b.get("steps"), e.get("steps")
        if bv and cv and cv > bv * (1 + tol):
            bad.append(f"zl 后端 {name} 步数：{bv} → {cv}（+{(cv/bv-1)*100:.0f}%）")
    if bad:
        print("\n性能回归（超过 10% 阈值）：")
        for b in bad:
            print(f"  ✗ {b}")
        return 1
    print("\n性能对比：没有超过 10% 的回归 ✓")
    # 顺带报出改善
    for name, e in cur["workloads"].items():
        b = (base.get("workloads") or {}).get(name) or {}
        for key, label in (
            ("flash_bytes", "体积(debug)"),
            ("flash_bytes_release", "体积(release)"),
            ("host_seconds", "耗时(debug)"),
            ("host_seconds_release", "耗时(release)"),
            ("compile_seconds", "编译(冷)"),
            ("compile_seconds_warm", "编译(热)"),
        ):
            bv, cv = b.get(key), e.get(key)
            if bv and cv and cv < bv * 0.95:
                print(f"  ↑ {name} {label}：{bv} → {cv}（{(cv/bv-1)*100:+.0f}%）")
    return 0


def main() -> int:
    args = sys.argv[1:]
    if not ZL.is_file():
        print(f"跳过：找不到 {ZL}（先 cargo build -p zl）")
        return 0
    data = collect()
    if "--json" in args:
        print(json.dumps(data, ensure_ascii=False, indent=2))
        return 0
    print_table(data)
    if "--save" in args:
        path = Path(args[args.index("--save") + 1])
        path.write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")
        print(f"已存基线：{path}")
    if "--compare" in args:
        path = Path(args[args.index("--compare") + 1])
        base = json.loads(path.read_text(encoding="utf-8"))
        return compare(base, data, times="--times" in args)
    return 0


if __name__ == "__main__":
    sys.exit(main())
