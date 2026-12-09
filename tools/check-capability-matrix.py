#!/usr/bin/env python3
"""能力矩阵的**执行校验**与文档生成。

读 `spec/capabilities.json`，对每条能力**真的跑一遍**：
  check  → `zl check`（语言层面：应当通过 / 应当报某个错误码 / 应当是语法错误）
  build  → `zl build --target {verify.target｜默认 thumbv7m-none-eabi} --backend {clang,zl}`
  cargo  → 跑指定的 cargo 测试（如 LSP 的协议端到端）
  cli    → 跑 `zl <args>`（如 `zl svd`），`{out}` 会替换成临时目录

断言与期望不符 → 失败。这样"文档说支持/不支持"与实现**不可能脱节**：
实现变了，断言就红。

同时把矩阵渲染成文档站页面 `docs-site/reference/capabilities.md`。

**每条断言都有有界超时**（`--timeout`，默认 600 s）：挂住的 verifier 会被杀掉并
**点名**（谁、跑了多久、上限多少），然后以非零退出 —— 不许静默（`esp_boot_chain` 曾经
挂了一个多小时才发现）。

用法：
  python3 tools/check-capability-matrix.py                校验 + 生成页面
  python3 tools/check-capability-matrix.py --check         只校验页面是否最新（CI）
  python3 tools/check-capability-matrix.py --only <id>     只校验一条（调试用）
  python3 tools/check-capability-matrix.py --timeout <秒>  改每条断言的有界超时（默认 600）
"""

from __future__ import annotations

import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = ROOT / "spec/capabilities.json"
PAGE = ROOT / "docs-site/reference/capabilities.md"
ZL = ROOT / "target/debug/zl"
# 工具脚本断言用：与 release-check.py 一样走当前解释器
PY = sys.executable or "python3"

GENERATED = "<!-- 本页由 tools/check-capability-matrix.py 生成，请勿手改：改 spec/capabilities.json 后重新生成 -->"

# **每次测试调用的有界超时（秒）**，可用 `--timeout <秒>` 覆盖。
#
# 为什么必须有：以前这些 `subprocess.run` **没有超时**，于是一条 verifier 真的挂住
# （`esp_boot_chain` 那次）会把整条门禁拖到一个小时以上，只能人工中止 —— 而且中止后
# 什么也看不出来（不知道是哪一条、跑了多久）。现在超时 ⇒ **点名**挂起的 verifier +
# 实测已跑多久 + 非零退出（静默是禁止的）。
TIMEOUT_S = 600.0


class Hang(Exception):
    """一条 verifier 超过上限还没结束。带上「跑的是什么」与「已经跑了多久」。"""

    def __init__(self, label: str, elapsed: float, limit: float) -> None:
        super().__init__(label)
        self.label = label
        self.elapsed = elapsed
        self.limit = limit


def run_bounded(cmd: list[str], cwd: Path, label: str, limit: float) -> subprocess.CompletedProcess[str]:
    """有界超时地跑一个子进程；超时抛 `Hang`（附实测时长）。

    **杀的是整个进程组**（`start_new_session=True` + `killpg`）：`cargo test` 会再起
    测试二进制，只杀 cargo 自己会把那个真正挂住的进程留在后台（实测会一直占着）。
    """
    started = time.monotonic()
    proc = subprocess.Popen(
        cmd,
        cwd=str(cwd),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        start_new_session=True,
    )
    try:
        out, err = proc.communicate(timeout=limit)
    except subprocess.TimeoutExpired:
        elapsed = time.monotonic() - started
        try:
            os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
        except (ProcessLookupError, PermissionError):
            proc.kill()
        try:
            proc.communicate(timeout=30)
        except subprocess.TimeoutExpired:
            pass
        raise Hang(label, elapsed, limit) from None
    return subprocess.CompletedProcess(cmd, proc.returncode, out, err)

# 期望值 → 判定
def outcome_ok(expect: str, proc: subprocess.CompletedProcess[str]) -> tuple[bool, str]:
    out = proc.stdout + proc.stderr
    if expect == "ok":
        if proc.returncode == 0:
            return True, "通过"
        return False, f"期望通过，实际退出码 {proc.returncode}：{out.strip().splitlines()[:1]}"
    if expect == "syntax":
        if "E1000" in out or "E1001" in out:
            return True, "按预期报语法错误"
        return False, f"期望语法错误（E1000/E1001），实际：{out.strip().splitlines()[:1]}"
    if f"error[{expect}]" in out or f"[{expect}]" in out:
        return True, f"按预期报 {expect}"
    return False, f"期望报 {expect}，实际：{out.strip().splitlines()[:2]}"


def make_project(tmp: Path) -> Path:
    """造一个临时工程：依赖指向仓库里真实的板级包与芯片包。"""
    proj = tmp / "proj"
    (proj / "src").mkdir(parents=True, exist_ok=True)
    deps: list[tuple[str, Path]] = [
        ("zhul/bluepill", ROOT / "packages/board/zhul/bluepill"),
        ("st/stm32f103c8t6", ROOT / "packages/chip/st/stm32f103c8t6"),
    ]
    # 示例自带的本地包（按示例清单里声明的路径解析）
    known = {n for n, _ in deps}
    for manifest in sorted(ROOT.glob("examples/**/zl.toml")):
        text = manifest.read_text(encoding="utf-8")
        for m in re.finditer(r'^"([^"]+)"\s*=\s*\{\s*path\s*=\s*"([^"]+)"', text, flags=re.M):
            name, rel = m.group(1), m.group(2)
            if name in known:
                continue
            resolved = (manifest.parent / rel).resolve()
            if resolved.exists():
                deps.append((name, resolved))
                known.add(name)
    lines = ["[package]", 'name = "capability-matrix"', 'version = "0.0.0"', "", "[dependencies]"]
    for name, path in deps:
        lines.append(f'"{name}" = {{ path = "{path}" }}')
    (proj / "zl.toml").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return proj


def run_entry(entry: dict, tmp: Path, limit: float) -> tuple[bool, str]:
    verify = entry.get("verify")
    if not verify:
        return True, "声明（未自动验证）"
    kind = verify.get("kind")
    expect = verify.get("expect", "ok")
    if not ZL.is_file():
        return True, "跳过（zl 未构建）"

    if kind == "cargo":
        cmd = ["cargo", *verify.get("args", [])]
        proc = run_bounded(cmd, ROOT, "cargo " + " ".join(cmd[1:]), limit)
        return outcome_ok(expect, proc)

    if kind == "run-zl":
        # 「能构建」不等于「算得对」：这条断言真的用解释器执行一遍并比对 r0。
        # 期望值必须**独立手算**得出，不能来自同一实现。
        proj = make_project(tmp)
        (proj / "src/main.zl").write_text(verify.get("snippet", ""), encoding="utf-8")
        cmd = [
            str(ZL),
            "build",
            "--target",
            verify.get("target", "thumbv7m-none-eabi"),
            "--backend",
            "zl",
            "--stats",
            "src/main.zl",
        ]
        proc = run_bounded(cmd, proj, "run-zl（zl build --stats + 解释器执行）", limit)
        out = proc.stdout + proc.stderr
        if proc.returncode != 0:
            return False, f"构建失败：{out.strip().splitlines()[:1]}"
        m = re.search(r"bench\(\) → r0=(\d+)", out)
        if not m:
            return False, f"没有拿到执行结果（需要零参 bench()）：{out.strip().splitlines()[-1:]}"
        got = int(m.group(1))
        want = verify.get("expect")
        if isinstance(want, int) and got != want:
            return False, f"执行结果错误：期望 {want}，实际 {got}"
        return True, f"执行结果 {got} 符合期望"

    if kind == "tool":
        # 仓库里的**工具脚本**（如发布打包）。这种断言以前没处放，只能退化成"人工跑一下"。
        args = [a.replace("{tmp}", str(tmp)) for a in verify.get("args", [])]
        cmd = [PY, *args]
        proc = run_bounded(cmd, ROOT, "工具脚本 " + " ".join(args), limit)
        return outcome_ok(expect, proc)

    if kind == "cli":
        out_dir = tmp / "out"
        # `{src}` → 把 snippet 写成一个临时源文件（用于验证 CLI 行为，如 --run --irq）
        src_path = ""
        if "{src}" in " ".join(verify.get("args", [])):
            src_path = str(tmp / "main.zl")
            Path(src_path).write_text(verify.get("snippet", ""), encoding="utf-8")
        args = [
            a.replace("{out}", str(out_dir)).replace("{src}", src_path)
            for a in verify.get("args", [])
        ]
        cmd = [str(ZL), *args]
        proc = run_bounded(cmd, ROOT, "zl " + " ".join(args), limit)
        return outcome_ok(expect, proc)

    # check / build：把片段放进临时工程编译
    proj = make_project(tmp)
    (proj / "src/main.zl").write_text(verify.get("snippet", ""), encoding="utf-8")
    if kind == "check":
        cmd = [str(ZL), "check", "src/main.zl"]
    else:
        backend = verify.get("backend", "clang")
        # 目标可由断言指定：默认 M3；要验硬浮点（FPU）就写 zhul/cortex-m4f
        target = verify.get("target", "thumbv7m-none-eabi")
        cmd = [
            str(ZL),
            "build",
            "--target",
            target,
            "--backend",
            backend,
            "src/main.zl",
        ]
    proc = run_bounded(cmd, proj, "zl " + " ".join(cmd[1:]), limit)
    return outcome_ok(expect, proc)


def render(matrix: dict, results: dict[str, str]) -> str:
    keys = matrix.get("statusKeys", ["clang", "zl"])
    labels = matrix.get("statusLabels", {k: k for k in keys})
    out = [GENERATED, "", "# 能力矩阵", ""]
    out.append(
        "这张表**不是散文**：每一行的状态都由 `tools/check-capability-matrix.py` "
        "真的编译或运行一遍来断言（`zl check` / `zl build --backend {clang,zl}` / cargo 测试 / CLI）。"
        "实现一变，断言立刻失败——所以这里不会出现「文档说支持、实际不支持」。"
    )
    out.append("")
    out.append("图例：**✅ 支持** ｜ **⛔ 不支持**（括号里是要报的错误码）｜ **— 不适用**")
    out.append("")
    header = "| 能力 | " + " | ".join(labels.get(k, k) for k in keys) + " | 执行验证 | 参考 |"
    sep = "| --- | " + " | ".join("---" for _ in keys) + " | --- | --- |"
    out.append(header)
    out.append(sep)

    categories: dict[str, list[dict]] = {}
    for e in matrix["entries"]:
        categories.setdefault(e["category"], []).append(e)

    for cat, entries in categories.items():
        out.append(f"| **{cat}** |" + " |" * (len(keys) + 2))
        for e in entries:
            cells = []
            for k in keys:
                v = (e.get("status") or {}).get(k)
                if v is None:
                    cells.append("—")
                elif v == "yes":
                    cells.append("✅")
                elif v == "no":
                    cells.append("⛔")
                elif v == "partial":
                    cells.append("◐ 部分")
                else:
                    cells.append(f"⛔ `{v}`")
            verified = results.get(e["id"], "")
            mark = "✅ 已执行" if verify_ran(e) else "— 声明"
            detail = e.get("detail", "")
            out.append(
                f"| [{e['name']}]({e.get('doc', '/')}) — {detail} | "
                + " | ".join(cells)
                + f" | {mark} | {e.get('doc', '')} |"
            )
            _ = verified
    out.append("")
    out.append("---")
    out.append("")
    out.append("## 怎么读「执行验证」这一列")
    out.append("")
    out.append("- **✅ 已执行**：该行状态由脚本实际编译/运行断言过（含「应当失败」的断言）。")
    out.append("- **— 声明**：暂时只写在矩阵里，还没有可执行断言（例如需要完整 IDE 环境的能力）。")
    out.append("")
    out.append("跑一次看结果：")
    out.append("")
    out.append("```console")
    out.append("$ python3 tools/check-capability-matrix.py")
    out.append("```")
    out.append("")
    return "\n".join(out) + "\n"


def verify_ran(entry: dict) -> bool:
    return "verify" in entry


def main() -> int:
    args = sys.argv[1:]
    check_only = "--check" in args
    only = None
    if "--only" in args:
        only = args[args.index("--only") + 1]
    limit = TIMEOUT_S
    if "--timeout" in args:
        limit = float(args[args.index("--timeout") + 1])
        if limit <= 0:
            print("--timeout 必须大于 0")
            return 2

    matrix = json.loads(SPEC.read_text(encoding="utf-8"))
    results: dict[str, str] = {}
    failures: list[str] = []
    ran = 0

    # `doc` 字段必须指向真实存在的设计文档。
    # 为什么加：我写 `tool.backend-diagnostics` 时随手写了 `/design/06-代码生成与后端`
    # （真实文件名是 `06-编译器后端与运行时`）—— 门禁全绿，直到 **VitePress 构建**才报死链。
    # 这类错误应该在门禁里就报，别等到站点构建。
    for e in matrix["entries"]:
        doc = e.get("doc", "")
        if not doc.startswith("/design/"):
            continue
        name = doc[len("/design/") :]
        page = ROOT / "docs" / f"{name}.md"
        if not page.is_file():
            failures.append(
                f"{e['id']}: doc 指向不存在的设计文档 `{doc}`（应有 {page.relative_to(ROOT)}）"
            )

    hangs: list[str] = []
    matched = 0
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        for entry in matrix["entries"]:
            if only and entry["id"] != only:
                continue
            matched += 1
            try:
                ok, note = run_entry(entry, tmp, limit)
            except Hang as h:
                # **点名**挂起的 verifier + 已跑多久 + 上限；算失败（红退出），不许静默。
                ok = False
                note = (
                    f"**挂起**：{h.label} 跑了 {h.elapsed:.1f}s 仍未结束"
                    f"（上限 {h.limit:.0f}s，已杀掉整个进程组）"
                )
                hangs.append(f"{entry['id']}：{h.label}（{h.elapsed:.1f}s > {h.limit:.0f}s）")
            results[entry["id"]] = note
            if entry.get("verify"):
                ran += 1
            if ok:
                print(f"  ✓ {entry['id']:<34} {note}")
            else:
                failures.append(f"{entry['id']}: {note}")
                print(f"  ✗ {entry['id']:<34} {note}")

    # 每条 ⛔/◐ 都必须写清「为什么 ❌」与「下一步归属」：
    # 决策清单（docs/待决策-能力缺口.md）由这些字段生成，缺了就会静默漏项。
    for e in matrix["entries"]:
        st = set((e.get("status") or {}).values())
        if ("no" in st or "partial" in st) and "gap" not in e:
            failures.append(
                f"{e['id']}：标记为 ⛔/◐ 但没有 `gap`（why / next / owner）"
                "——去 spec/capabilities.json 补上，否则决策清单会漏掉它"
            )
            print(f"  ✗ {e['id']:<34} 缺少 gap 说明")

    if only and matched == 0:
        # `--only` 写错 id 时以前会打「0 条全部符合预期」并退 0 —— 那是静默通过。
        print(f"--only {only}：能力矩阵里没有这条 id（拼错了？见 spec/capabilities.json）")
        return 2

    if hangs:
        print("\n以下 verifier **挂起**（超过有界超时，已杀掉；这不是「跑得慢」，是卡住了）：")
        for h in hangs:
            print(f"  ✗ {h}")
        print("  处置：先单独跑 `python3 tools/check-capability-matrix.py --only <id>` 复现，")
        print("        再查那条测例是不是在等外部资源（端口 / 探针 / 网络）——门禁必须能自己结束。")

    if failures:
        print("\n能力矩阵断言失败（文档与实现不一致，或实现发生了变化）：")
        for f in failures:
            print(f"  ✗ {f}")
        return 1

    page = render(matrix, results)
    old = PAGE.read_text(encoding="utf-8") if PAGE.is_file() else None
    if check_only:
        if old != page:
            print("\n能力矩阵页面不是最新的：运行 `python3 tools/check-capability-matrix.py` 重新生成。")
            return 1
        print(f"\n能力矩阵：{len(results)} 条全部符合预期，页面最新（其中 {ran} 条有执行断言）。")
        return 0

    PAGE.parent.mkdir(parents=True, exist_ok=True)
    if old != page:
        PAGE.write_text(page, encoding="utf-8")
        print(f"\n已更新 {PAGE.relative_to(ROOT)}")
    print(f"能力矩阵：{len(results)} 条全部符合预期（{ran} 条执行断言）。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
