#!/usr/bin/env python3
"""将 `crates/zl/tests/` 下的集成测试 target 均匀切分为 N 个分片并串行运行指定分片。

用途：在 CI matrix 里把 130+ 个 e2e target 分摊到多个 runner 并行跑，压缩墙钟时间。
用法：
    python3 tools/run-e2e-shard.py --shard 1 --total 4
    python3 tools/run-e2e-shard.py --list --shard 1 --total 4
"""
from __future__ import annotations

import argparse
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TESTS_DIR = ROOT / "crates" / "zl" / "tests"


def discover_targets() -> list[str]:
    return sorted(p.stem for p in TESTS_DIR.glob("*.rs") if p.is_file())


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--shard", type=int, required=True, help="当前分片号（1-based）")
    ap.add_argument("--total", type=int, required=True, help="总分片数（>= 1）")
    ap.add_argument("--list", action="store_true", help="仅打印本分片包含的 target，不执行")
    args = ap.parse_args()

    if args.total < 1 or not (1 <= args.shard <= args.total):
        print(f"非法分片参数：shard={args.shard}, total={args.total}", file=sys.stderr)
        return 2

    all_targets = discover_targets()
    mine = [t for i, t in enumerate(all_targets) if (i % args.total) + 1 == args.shard]
    if args.list:
        for t in mine:
            print(t)
        return 0

    cmd = ["cargo", "test", "-p", "zl", "--no-fail-fast"]
    for t in mine:
        cmd.extend(["--test", t])

    print(
        f"[shard {args.shard}/{args.total}] 运行 {len(mine)}/{len(all_targets)} 个 e2e target...",
        flush=True,
    )
    t0 = time.monotonic()
    rc = subprocess.run(cmd, cwd=ROOT).returncode
    dt = time.monotonic() - t0
    print(f"[shard {args.shard}/{args.total}] 完成，退出码={rc}，耗时={dt:.1f}s", flush=True)
    return rc


if __name__ == "__main__":
    raise SystemExit(main())
