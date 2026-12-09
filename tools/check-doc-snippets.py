#!/usr/bin/env python3
"""校验文档站里的 ```zl 代码块**真的能编译**。

这是"文档不说谎"的硬门禁：从 docs-site/**.md 抽出所有 ```zl 块，
补上必需的外设/板级声明后，先 `zl check`、再 `zl build` 跑一遍。

**每个片段各自一个独立工程**（`tmp/snippet-<序号>/`），只声明它自己 `import` 的包
（外加它引用到、却没自己 import 的 `board` / `chip` 桩）。这一条是必须的：
把几十个片段塞进**同一个**工程的依赖表时，`examples/` 里不同板子的芯片包会同时出现
⇒ `zl check` 一律报 `E9132`「一次构建至多一个 chip 包与一个 board 包」，
于是「片段其实单独能过」变成假红（真实发生过：bme280 / mpu6050 / ssd1306 / w25q64 四个示例）。

**为什么两步都要**：`check` 只走到语义分析，有些写法能过 check 却会被后端拒绝
（真实例子：状态字段的数组初值 `buf: u8[4] = [..]` 过 check，但 `zl build` 报 `E8002`）。
只构建不运行——文档里的 `loop` / 周期任务会永远跑下去。

约定：
  - ```zl 开头的块若**首行含 `✗`**，视为"故意写错的示例"，跳过校验；
  - 只含片段（没有顶层项）的块跳过校验，并在末尾报告跳过数量；
  - 其余块必须是能独立通过检查的代码。

用法：
  python3 tools/check-doc-snippets.py [--zl <路径>] [--quiet]
"""

from __future__ import annotations

import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "docs-site"
TOP_LEVEL = ("fn ", "state ", "type ", "periph ", "pin ", "every ", "after ",
             "interrupt ", "const ", "import ", "pub ", "test ")

# 板级/芯片包的桩：文档片段经常只写业务代码，这里补上它们引用的名字。
# **按需加**：片段自己 import 了 `board` / `chip` 就不再补（重复别名会报错），
# 片段自己 import 了别的板卡/芯片包时也**不补**（一次构建至多一个 board 与一个 chip）。
STUB_BOARD = 'import "zhul/bluepill" as board'
STUB_CHIP = 'import "st/stm32f103c8t6" as chip'
DOC_DECLS = """type DocPhase = DocRed | DocGreen

periph doc_led: Gpio.Output on board.led1
periph doc_lamp: Pwm(hz = 1000) on board.pwm1
periph doc_sun: AnalogIn(resolution_bits = 12) on board.ldr1
periph doc_btn: Gpio.Input on board.btn1
periph doc_console: Uart(baud = 115_200) on board.usart1
"""


def blocks(md: str):
    """产出 (起始行号, 代码) 的 zl 代码块。"""
    for m in re.finditer(r"```zl\n(.*?)```", md, flags=re.S):
        yield md[: m.start()].count("\n") + 1, m.group(1)


def package_registry() -> dict[str, Path]:
    """仓库里所有包：名字 → 包目录（`packages/` 优先，其次 `examples/`，社区包最后）。"""
    reg: dict[str, tuple[int, Path]] = {}
    for base, rank in ((ROOT / "packages", 0), (ROOT / "examples", 1)):
        if not base.is_dir():
            continue
        for manifest in sorted(base.rglob("zl.toml")):
            text = manifest.read_text(encoding="utf-8")
            m = re.search(r'^\s*name\s*=\s*"([^"]+)"', text, flags=re.M)
            if not m:
                continue
            name = m.group(1)
            r = 2 if "community" in manifest.parts else rank
            if name not in reg or r < reg[name][0]:
                reg[name] = (r, manifest.parent)
    return {n: p for n, (_, p) in reg.items()}


def package_kind(pkg: Path) -> str:
    manifest = pkg / "zl.toml"
    if manifest.is_file():
        m = re.search(
            r'^\s*kind\s*=\s*"([^"]+)"',
            manifest.read_text(encoding="utf-8"),
            flags=re.M,
        )
        if m:
            return m.group(1)
    if (pkg / "chip.toml").is_file():
        return "chip"
    return ""


def is_hardware_package(pkg: Path) -> bool:
    """`chip` / `board`：一个工程里各自至多一个（E9132），所以桩要避开它们。"""
    return package_kind(pkg) in ("chip", "board") or (pkg / "chip.toml").is_file()


def make_project(tmp: Path, idx: int, deps: dict[str, Path]) -> Path:
    """给**一个片段**造独立工程：只声明它需要的依赖（不聚合别的片段的包）。"""
    proj = tmp / f"snippet-{idx:03d}"
    (proj / "src").mkdir(parents=True, exist_ok=True)
    lines = ["[package]", 'name = "doc-snippets"', 'version = "0.0.0"', "", "[dependencies]"]
    for name in sorted(deps):
        lines.append(f'"{name}" = {{ path = "{deps[name]}" }}')
    (proj / "zl.toml").write_text("\n".join(lines) + "\n", encoding="utf-8")
    return proj


def build_source(body: str, registry: dict[str, Path]) -> tuple[str, dict[str, Path]]:
    """给片段配好 import 桩与依赖表。返回（源码、依赖）。"""
    alias_names = set(
        re.findall(
            r'^\s*import\s+"[^"]+"\s+as\s+([A-Za-z_][A-Za-z0-9_]*)', body, flags=re.M
        )
    )
    imports = re.findall(r'^\s*import\s+"([^"]+)"', body, flags=re.M)
    deps: dict[str, Path] = {n: registry[n] for n in imports if n in registry}
    hw = [n for n in deps if is_hardware_package(deps[n])]
    stub: list[str] = []
    if not hw:
        if "board." in body and "board" not in alias_names:
            stub.append(STUB_BOARD)
            deps["zhul/bluepill"] = registry["zhul/bluepill"]
        if "chip." in body and "chip" not in alias_names:
            stub.append(STUB_CHIP)
            deps["st/stm32f103c8t6"] = registry["st/stm32f103c8t6"]
    wants_doc_decls = "doc_" in body or "DocPhase" in body
    if wants_doc_decls and "zhul/bluepill" not in deps and "board" not in alias_names:
        stub.append(STUB_BOARD)
        deps["zhul/bluepill"] = registry["zhul/bluepill"]
    decls = DOC_DECLS if wants_doc_decls else ""
    src = "\n".join(stub) + ("\n\n" + decls if decls else "") + "\n\n" + body + "\n"
    return src, deps


def main() -> int:
    args = sys.argv[1:]
    quiet = "--quiet" in args
    zl = ROOT / "target/debug/zl"
    if "--zl" in args:
        zl = Path(args[args.index("--zl") + 1])
    if not zl.exists():
        print(f"跳过：找不到 {zl}（先 cargo build -p zl）")
        return 0

    registry = package_registry()
    for required in ("zhul/bluepill", "st/stm32f103c8t6"):
        if required not in registry:
            print(f"跳过：包注册表里找不到 {required}（桩没法补）")
            return 0

    checked = built = skipped_fragment = skipped_invalid = skipped_multifile = 0
    skipped_state_fragment = 0
    failures: list[str] = []
    files = sorted(SITE.rglob("*.md"))
    idx = 0
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        for f in files:
            text = f.read_text(encoding="utf-8")
            # 设计文档与规范原文是**同步复制**的（带此标记），其中的代码是示意性的，
            # 不作为"必须能编译"的片段校验。
            if "同步复制" in text[:400]:
                continue
            for lineno, code in blocks(text):
                body = code.strip("\n")
                if not body.strip():
                    continue
                first = body.splitlines()[0]
                if "✗" in first:
                    skipped_invalid += 1
                    continue
                if not any(line.startswith(TOP_LEVEL) for line in body.splitlines()):
                    skipped_fragment += 1
                    continue
                # 用了 `state.<字段>` 却没给出 `state` 声明的，是**示意性摘录**
                # （讲函数形状、表达式写法时常这样写），不当成"必须能编译"的片段。
                # 注意：真正的用户代码里漏声明 state 现在会报 E2001（见 zl-hir）。
                uses_state = "state." in body or "state " in body
                declares_state = any(line.startswith("state ") for line in body.splitlines())
                if uses_state and not declares_state:
                    skipped_state_fragment += 1
                    continue
                # 多文件插图（引用兄弟模块/相对路径）不在这里单独编译：
                # 仓库里有对应的完整可运行工程（examples/multi-file、examples/two-packages），
                # 由 E2E 测试保证它们能构建。
                if 'import "./' in body or 'import "../' in body or 'import "' in body and ".zl" in body:
                    skipped_multifile += 1
                    continue
                idx += 1
                src, deps = build_source(body, registry)
                proj = make_project(tmp, idx, deps)
                prog = proj / "src" / "main.zl"
                prog.write_text(src, encoding="utf-8")
                proc = subprocess.run(
                    [str(zl), "check", "src/main.zl"],
                    cwd=proj,
                    capture_output=True,
                    text=True,
                )
                checked += 1
                if proc.returncode != 0:
                    rel = f.relative_to(ROOT)
                    failures.append(
                        f"{rel}:{lineno}\n{proc.stdout.strip() or proc.stderr.strip()}"
                    )
                    continue
                # 光过 `check` 不够：**构建**才能发现"语义检查放行、后端拒绝"的写法
                # （例如状态字段的数组初值 `= [..]` 过 check 但报 E8002）。
                # 只构建不运行：文档里的循环/任务会永远跑下去。
                proc = subprocess.run(
                    [str(zl), "build", "src/main.zl"],
                    cwd=proj,
                    capture_output=True,
                    text=True,
                )
                built += 1
                if proc.returncode != 0:
                    rel = f.relative_to(ROOT)
                    failures.append(
                        f"{rel}:{lineno}（`zl check` 通过但**构建**失败）\n"
                        f"{proc.stdout.strip() or proc.stderr.strip()}"
                    )

    if failures:
        print("以下文档片段**编译不过**（文档与实现不一致）：\n")
        for fail in failures:
            print(fail)
            print("-" * 60)
        print(f"\n共 {len(failures)} 处失败；已校验 {checked} 块（其中 {built} 块过了构建）。")
        return 1

    if not quiet:
        print(
            f"文档片段校验通过：{checked} 块**检查 + 构建**都通过（每块一个独立工程）"
            f"（跳过 {skipped_fragment} 个片段、{skipped_state_fragment} 个省略 state 声明的摘录、"
            f"{skipped_invalid} 个故意写错的示例、{skipped_multifile} 个多文件插图）"
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
