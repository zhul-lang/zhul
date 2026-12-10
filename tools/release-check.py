#!/usr/bin/env python3
"""发布检查：把「能不能发」拆成一条条**可执行**的检查，一次跑完并给表。

覆盖：
  版本一致性    Cargo 工作区版本 ↔ VSCode package.json ↔ JetBrains gradle.properties ↔ 文档站描述
  许可证        仓库根有 LICENSE（或在 Cargo.toml 里声明 license）
  变更记录      docs/规划-文档完善路线.md 含本轮条目
  质量门禁      fmt / clippy / 测试 / 文档一致性 / 生成物 / 语法副本 / 插件交叉引用 / 文档片段 / 站点构建
  能力矩阵      逐条执行断言（spec/capabilities.json）
  断言强度      测试里不出现高置信弱断言（tools/check-assertions.py）
  共享事实      对接文档的来源可达、产物名与实测一致（tools/check-shared-facts.py）
  产物          真机档示例产出 ELF/BIN/HEX/SYM（契约五种格式）；VSCode 扩展可打包（.vsix）
  发布包        dist/zl-<版本>-<平台>.tar.gz 解包后能用（tools/release-package.py）
  单一来源      zl svd --check（芯片包生成物与 SVD 一致）

用法：
  python3 tools/release-check.py                          跑全部（较慢：含构建）
  python3 tools/release-check.py --fast                   跳过构建类检查（CI 分阶段用）
  python3 tools/release-check.py --skip-workspace-test    跳过 `cargo test --workspace`
                                                          （全量测试约 60 分钟，单独跑；门禁只跑其余项）
  python3 tools/release-check.py --timeout <秒>           所有单步检查的上限（默认 900 s）
  python3 tools/release-check.py --workspace-test-timeout <秒>
                                                          只改全量测试的上限（默认 5400 s = 1.5 h）
  python3 tools/release-check.py --help                   打印本帮助

**每一条检查都有有界超时**。超时不再抛裸 `subprocess.TimeoutExpired`：先点名
「哪条检查、上限多少、已跑多久、可能原因」，再以非零退出码红退出（docs/15 S53）。

「能力矩阵执行断言」这一条的默认上限**不是** 900 s：它把 178 条能力逐条真跑一遍
（约 100 次 `cargo test`，其中 e2e 单条 1–2 分钟），本机实测冷 3428 s / 热 2435 s
⇒ 用 `CAPABILITY_MATRIX_TIMEOUT_S`（= `WORKSPACE_TEST_TIMEOUT_S`，5400 s）。
`--timeout` 仍然能覆盖它（docs/15 S57）。
"""

from __future__ import annotations

import json
import math
import os
import re
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PY = sys.executable or "python3"

# ── 超时（秒）：**必须有名字** ───────────────────────────────────────────────
#
# 以前 `sh()` 把 900 写死在函数签名里，而 `cargo test --workspace` 现在要跑约
# 60 分钟（839 条，大量真编真链：真链接、Thumb 解释器、真 clang）⇒ 到点抛裸
# `subprocess.TimeoutExpired: timed out after 900 seconds`，既不点名是哪条检查，
# 也不说上限多少。全量测试单独给一个上限，其余检查用默认上限。
DEFAULT_STEP_TIMEOUT_S = 900.0
WORKSPACE_TEST_TIMEOUT_S = 5400.0
# 能力矩阵**不是一条普通命令**：`check-capability-matrix.py --check` 把
# spec/capabilities.json 的 178 条能力**逐条真的跑一遍**，其中约 100 条是
# `cargo test -p … --test …` —— 等于把测试套再跑一遍（上次发布门禁实测 900 s 到点）。
# 900 s 是「单条命令」的上限，拿它卡一条「跑全量测试两遍」的检查必然红。
# 所以这条**继承全量测试的上限**（同一个常量：改一处、两处一起动），仍然有界、仍然点名。
CAPABILITY_MATRIX_TIMEOUT_S = WORKSPACE_TEST_TIMEOUT_S

# 命令行覆盖（`--timeout` / `--workspace-test-timeout`）；None = 用上面的常量。
TIMEOUT_OVERRIDE: float | None = None
WORKSPACE_TEST_OVERRIDE: float | None = None


class StepTimeout(Exception):
    """一条检查超过上限还没结束。带上「跑的是什么、上限多少、已经跑了多久」。"""

    def __init__(self, name: str, limit: float, elapsed: float) -> None:
        super().__init__(name)
        self.name = name
        self.limit = limit
        self.elapsed = elapsed

    def row(self) -> Row:
        return Row(
            self.name,
            False,
            f"超时：上限 {self.limit:.0f} s、已跑 {self.elapsed:.1f} s（原因见上方点名）",
            self.elapsed * 1000.0,
        )


def timeout_for(default: float) -> float:
    """单步上限：`--timeout` 优先，否则用调用点给的名字化常量。"""
    return TIMEOUT_OVERRIDE if TIMEOUT_OVERRIDE is not None else default


def workspace_test_limit() -> float:
    """全量测试的上限：`--timeout` / `--workspace-test-timeout` / 5400 s。"""
    if TIMEOUT_OVERRIDE is not None:
        return TIMEOUT_OVERRIDE
    if WORKSPACE_TEST_OVERRIDE is not None:
        return WORKSPACE_TEST_OVERRIDE
    return WORKSPACE_TEST_TIMEOUT_S


def report_timeout(name: str, limit: float, elapsed: float) -> None:
    """**点名**一条超时的检查（谁 / 上限 / 已跑 / 可能原因 / 怎么办），不抛裸 traceback。"""
    if name == "cargo test --workspace":
        cause = (
            "全量测试含大量真编真链（真链接、Thumb 解释器、真 clang），正常约 60 分钟；"
            "机器负载高、构建缓存冷，或某条测试挂住"
        )
    elif name == "能力矩阵执行断言":
        cause = (
            "它把 178 条能力逐条真跑一遍，其中约 100 条是 `cargo test -p … --test …`"
            "（= 测试套再跑一遍），正常就要十几分钟到半小时；单条断言另有 600 s 上限"
        )
    else:
        cause = "构建缓存冷、机器负载高，或这条命令自己挂住（可用下面的命令单独复现）"
    print(
        f"\n✗ 超时：{name}\n"
        f"   上限：{limit:.0f} s（{limit / 60.0:.1f} 分钟）｜ 已跑：{elapsed:.1f} s\n"
        f"   可能原因：{cause}\n"
        f"   处理：单独跑这条命令定位；或提高上限（--timeout <秒>"
        + (
            "；全量测试另有 --workspace-test-timeout <秒>）"
            if name == "cargo test --workspace"
            else "）"
        )
        + "\n   全量测试也可以先 --skip-workspace-test 跳过、单独跑完再收尾\n",
        file=sys.stderr,
    )


class Row:
    def __init__(self, name: str, ok: bool, note: str = "", ms: float = 0.0) -> None:
        self.name = name
        self.ok = ok
        self.note = note
        self.ms = ms


def _run_bounded(cmd: list[str], cwd: Path, limit: float) -> subprocess.CompletedProcess[str]:
    """跑一条命令，最多 `limit` 秒；超时**杀掉整个进程组**后再返回异常。

    为什么不用 `subprocess.run(..., timeout=)`：它只杀**直接子进程**。`cargo test` 会再起
    rustc / 测试二进制，它们继承 stdout/stderr 管道 ⇒ cargo 被杀之后 `communicate()` 仍在等
    管道 EOF，超时形同虚设（本机实测：`--workspace-test-timeout 1` 挂了几分钟）。所以这里
    自己 `Popen`（POSIX 下 `start_new_session=True` 建独立进程组），超时 `killpg` 整组。
    """
    popen_kwargs: dict[str, object] = {}
    if os.name == "posix":
        popen_kwargs["start_new_session"] = True
    p = subprocess.Popen(
        cmd,
        cwd=cwd,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        **popen_kwargs,
    )
    try:
        out, err = p.communicate(timeout=limit)
    except subprocess.TimeoutExpired:
        if os.name == "posix":
            try:
                os.killpg(os.getpgid(p.pid), signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                p.kill()
        else:
            p.kill()
        # 进程组已经死了；这里再等一小会儿收尸（管道可能仍被非本组的后代握着，
        # 所以**不能**无限等 —— 等不到就放弃，照样点名/红退出）。
        try:
            out, err = p.communicate(timeout=5)
        except subprocess.TimeoutExpired:
            out, err = "", ""
        raise subprocess.TimeoutExpired(cmd, limit, output=out, stderr=err) from None
    return subprocess.CompletedProcess(cmd, p.returncode, out, err)


def sh(
    name: str,
    cmd: list[str],
    cwd: Path = ROOT,
    timeout: float | None = None,
) -> subprocess.CompletedProcess[str]:
    """跑一条命令；超时 ⇒ **点名**并抛 [`StepTimeout`]（绝不抛裸 `TimeoutExpired`）。"""
    limit = timeout_for(DEFAULT_STEP_TIMEOUT_S if timeout is None else timeout)
    t0 = time.time()
    try:
        return _run_bounded(cmd, cwd, limit)
    except subprocess.TimeoutExpired:
        elapsed = time.time() - t0
        report_timeout(name, limit, elapsed)
        raise StepTimeout(name, limit, elapsed) from None


def run(
    name: str,
    cmd: list[str],
    cwd: Path = ROOT,
    expect_zero: bool = True,
    timeout: float | None = None,
) -> Row:
    t0 = time.time()
    try:
        p = sh(name, cmd, cwd=cwd, timeout=timeout)
    except StepTimeout as e:
        return e.row()
    ok = (p.returncode == 0) if expect_zero else True
    note = "" if ok else (p.stdout + p.stderr).strip().splitlines()[-1] if (p.stdout + p.stderr).strip() else ""
    return Row(name, ok, note, (time.time() - t0) * 1000)


def elf_undefined_symbols(path: Path) -> list[str]:
    """ELF32 里**未定义符号**（`st_shndx == SHN_UNDEF`）的名字，升序去重。

    为什么要自己解、不跑 `nm`：门禁不该依赖本机装没装一个能读 ELF 的 `nm`
    （macOS 自带的那份是 Mach-O 出身，行为随版本变）。这段只认 32 位小端 ELF
    —— 本仓库的真机档就是它；不是就抛异常，**不给「解不出来 ⇒ 当作没问题」留后门**。

    它的用途是 S19b 那条的防退化：M0/M0+ 的产物以前会在链接期留
    `undefined symbol: __aeabi_uidiv`，而**弱**符号有些链接器不报错 ——
    所以"能链接"证明不了"符号齐了"，得看符号表。
    """
    b = path.read_bytes()
    if b[:4] != b"\x7fELF" or b[4] != 1 or b[5] != 1:
        raise ValueError(f"{path.name} 不是 32 位小端 ELF")
    shoff = int.from_bytes(b[32:36], "little")
    shentsize = int.from_bytes(b[46:48], "little")
    shnum = int.from_bytes(b[48:50], "little")
    sections = []
    for i in range(shnum):
        off = shoff + i * shentsize
        sections.append(
            (
                int.from_bytes(b[off + 4 : off + 8], "little"),   # sh_type
                int.from_bytes(b[off + 16 : off + 20], "little"),  # sh_offset
                int.from_bytes(b[off + 20 : off + 24], "little"),  # sh_size
                int.from_bytes(b[off + 24 : off + 28], "little"),  # sh_link
                int.from_bytes(b[off + 36 : off + 40], "little"),  # sh_entsize
            )
        )
    names: list[str] = []
    for sh_type, sh_offset, sh_size, sh_link, sh_entsize in sections:
        if sh_type != 2 or sh_entsize == 0:  # SHT_SYMTAB
            continue
        _, str_off, str_size, _, _ = sections[sh_link]
        strs = b[str_off : str_off + str_size]
        for k in range(sh_size // sh_entsize):
            s = sh_offset + k * sh_entsize
            st_name = int.from_bytes(b[s : s + 4], "little")
            st_shndx = int.from_bytes(b[s + 14 : s + 16], "little")
            if st_shndx != 0 or st_name == 0:
                continue
            end = strs.find(b"\x00", st_name)
            name = strs[st_name:end].decode("utf-8", "replace")
            if name:
                names.append(name)
    return sorted(set(names))


SEMVER = re.compile(r"^\d+\.\d+\.\d+(?:[-+].+)?$")


def read_versions() -> dict[str, str]:
    """三处版本号：Cargo 工作区 / VSCode 扩展 / JetBrains 插件。

    工具链与插件是**独立交付物**，版本不必相同；这里要求三者都是合法语义化版本
    并把数值列出来，发版时一眼能看出该不该对齐。
    """
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'\[workspace\.package\][\s\S]*?version\s*=\s*"([^"]+)"', cargo)
    out = {"Cargo": m.group(1) if m else "?"}
    out["VSCode"] = json.loads(
        (ROOT / "editors/vscode/package.json").read_text(encoding="utf-8")
    )["version"]
    jb_version = "?"
    for line in (ROOT / "editors/jetbrains/gradle.properties").read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line.startswith("#") or "=" not in line:
            continue
        key, _, value = line.partition("=")
        if key.strip() == "pluginVersion":
            jb_version = value.strip()
    out["JetBrains"] = jb_version
    return out


def check_versions() -> Row:
    versions = read_versions()
    bad = [k for k, v in versions.items() if not SEMVER.match(v)]
    note = " ｜ ".join(f"{k}={v}" for k, v in versions.items())
    if bad:
        return Row("版本号合法（Cargo / VSCode / JetBrains）", False, f"{note}（非法：{bad}）")
    return Row("版本号合法（Cargo / VSCode / JetBrains）", True, note)


def check_license() -> Row:
    """双许可：LICENSE（说明）+ LICENSE-MIT + LICENSE-APACHE，且 Cargo.toml 有 license 字段。"""
    files = [n for n in ("LICENSE", "LICENSE-MIT", "LICENSE-APACHE") if (ROOT / n).is_file()]
    declared = re.search(r'^license\s*=\s*"([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M)
    if len(files) >= 2 and declared:
        return Row("许可证（文件 + Cargo 声明）", True, f"{declared.group(1)}；{', '.join(files)}")
    if declared:
        return Row("许可证（文件 + Cargo 声明）", True, f"{declared.group(1)}；只有 {files or '无文件'}")
    return Row("许可证（文件 + Cargo 声明）", False, f"文件 {files or '无'}，Cargo 未声明 license")


def check_changelog() -> Row:
    text = (ROOT / "docs/规划-文档完善路线.md").read_text(encoding="utf-8")
    if "P2" in text and text.count("| 2026-") > 10:
        return Row("变更记录存在", True, "docs/规划-文档完善路线.md")
    return Row("变更记录存在", False, "变更记录看起来不完整")


def parse_seconds(flag: str) -> float | None:
    """从 argv 读一个**秒数**参数；没给返回 None，给错（缺值/非数/非正）点名报错。"""
    args = sys.argv[1:]
    if flag not in args:
        return None
    i = args.index(flag)
    if i + 1 >= len(args):
        raise SystemExit(f"{flag} 需要一个秒数（例如 {flag} 60）")
    raw = args[i + 1]
    try:
        v = float(raw)
    except ValueError:
        raise SystemExit(f"{flag} 的取值必须是秒数，实际：{raw}") from None
    if not math.isfinite(v) or v <= 0:
        raise SystemExit(f"{flag} 的取值必须是正的有限秒数，实际：{raw}")
    return v


def main() -> int:
    global TIMEOUT_OVERRIDE, WORKSPACE_TEST_OVERRIDE

    args = sys.argv[1:]
    if "--help" in args or "-h" in args:
        print((__doc__ or "").strip())
        return 0
    fast = "--fast" in args
    skip_workspace_test = "--skip-workspace-test" in args
    TIMEOUT_OVERRIDE = parse_seconds("--timeout")
    WORKSPACE_TEST_OVERRIDE = parse_seconds("--workspace-test-timeout")
    rows: list[Row] = []

    rows.append(check_versions())
    rows.append(check_license())
    rows.append(check_changelog())

    # 质量门禁
    rows.append(run("cargo fmt --check", ["cargo", "fmt", "--all", "--check"]))
    rows.append(
        run(
            "cargo clippy -D warnings",
            ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"],
        )
    )
    if skip_workspace_test:
        rows.append(
            Row(
                "cargo test --workspace",
                True,
                f"**已跳过**（--skip-workspace-test）：全量测试请单独跑（上限 "
                f"{workspace_test_limit():.0f} s）",
            )
        )
    else:
        t0 = time.time()
        try:
            p = sh(
                "cargo test --workspace",
                ["cargo", "test", "--workspace"],
                timeout=workspace_test_limit(),
            )
        except StepTimeout as e:
            rows.append(e.row())
        else:
            ok = p.returncode == 0
            passed = sum(int(x) for x in re.findall(r"^test result: ok\. (\d+)", p.stdout, flags=re.M))
            rows.append(
                Row("cargo test --workspace", ok, f"{passed} 个测试通过", (time.time() - t0) * 1000)
            )

    rows.append(run("文档一致性 check-docs.py", [PY, "tools/check-docs.py", "docs"]))
    rows.append(run("诊断码表已生成", [PY, "tools/gen-diagnostics.py", "--check"]))
    rows.append(run("标准库表已生成", [PY, "tools/gen-stdlib.py", "--check"]))
    rows.append(run("语法副本单一来源", [PY, "tools/sync-editor-grammars.py", "--check"]))
    rows.append(run("编辑器插件交叉引用", [PY, "tools/check-editor-plugins.py", "--quiet"]))
    # 这条要**跑全量测试那么多事**（178 条能力逐条执行，其中约 100 次 cargo test）⇒
    # 上限用 CAPABILITY_MATRIX_TIMEOUT_S（= 全量测试的上限），仍受 `--timeout` 覆盖。
    rows.append(
        run(
            "能力矩阵执行断言",
            [PY, "tools/check-capability-matrix.py", "--check"],
            timeout=timeout_for(CAPABILITY_MATRIX_TIMEOUT_S),
        )
    )
    rows.append(run("标准库参考穷尽校验", [PY, "tools/check-stdlib-methods.py", "--quiet"]))
    # 断言强度审计（S2）：找"能通过但通过得没有意义"的断言（弱断言比没断言更坏）
    rows.append(run("断言强度审计", [PY, "tools/check-assertions.py", "--quiet"]))
    # 共享事实（T3）：给zhul-simulation/zhul-hardware对接用的文档必须与实现一致（来源可达 + 产物名实测一致）
    rows.append(run("共享事实校验", [PY, "tools/check-shared-facts.py", "--quiet"]))
    # 诊断参数名（防「名字写错 / 模板有洞」→ 用户看到没被替换的占位符）
    rows.append(run("诊断参数名校验", [PY, "tools/check-diagnostic-args.py", "--quiet"]))
    rows.append(run("文档片段可编译", [PY, "tools/check-doc-snippets.py"]))
    # 先确保 zl 二进制是新的：LSP 冒烟与真机档构建都用它
    rows.append(run("构建 zl（供后续冒烟/构建使用）", ["cargo", "build", "-p", "zl"]))
    rows.append(run("真进程 LSP 冒烟", [PY, "tools/lsp-smoke.py"]))
    rows.append(run("社区包门禁（结构 + 能编译）", [PY, "tools/check-packages.py", "--quiet"]))
    rows.append(run("文档状态标记（不许手写能力状态）", [PY, "tools/check-doc-status.py", "--quiet"]))
    rows.append(run("性能回归（体积/步数）", [PY, "tools/bench.py", "--compare", "tools/perf-baseline.json"]))
    rows.append(run("后端对比数据（支持度一致）", [PY, "tools/backend-compare.py", "--check"]))
    rows.append(run("芯片包与 SVD 一致（st/stm32f103c8t6）", [str(ROOT / "target/debug/zl"), "svd",
                    "packages/chip/st/stm32f103c8t6/vendor/STM32F103.svd", "--name",
                    "st/stm32f103c8t6", "-o", "packages/chip", "--check"]))
    # 两颗 RISC-V 芯片包也纳入「生成物与厂商 SVD 一致」：它们的 chips 是 P57 落包的，
    # 但**当时没有门禁**（只做过一次生成）—— 生成器此后修过三处（空隙补齐、非 32 位寄存器、
    # 端口编号），没有这条门禁就没人保证包里的 registers.h 还与 SVD 对得上。
    rows.append(run("芯片包与 SVD 一致（wch/ch32v003）", [str(ROOT / "target/debug/zl"), "svd",
                    "packages/chip/wch/ch32v003/vendor/ch32v003.svd", "--name",
                    "wch/ch32v003", "-o", "packages/chip", "--target", "zhul/rv32ec", "--check"]))
    rows.append(run("芯片包与 SVD 一致（espressif/esp32c3）", [str(ROOT / "target/debug/zl"), "svd",
                    "packages/chip/espressif/esp32c3/vendor/esp32c3.svd", "--name",
                    "espressif/esp32c3", "-o", "packages/chip", "--target", "zhul/rv32imc",
                    "--check"]))

    if not fast:
        # 发布打包 + **从零解包验证**（"可发布"的最后一公里；含 release 构建，较慢）
        rows.append(run("发布打包与解包验证", [PY, "tools/release-package.py", "--quiet"]))
        rows.append(run("文档站构建", ["bun", "run", "build"], cwd=ROOT / "docs-site"))
        rows.append(run("VSCode 扩展构建", ["bun", "run", "build"], cwd=ROOT / "editors/vscode"))
        # 真机档产物
        t0 = time.time()
        p = sh(
            "真机档示例构建（blink，debug）",
            [str(ROOT / "target/debug/zl"), "build", "--target", "thumbv7m-none-eabi",
             "examples/blink/main.zl"],
        )
        out = ROOT / "target/zl-build/thumbv7m-debug-blink-main"
        elf = out / "app.elf"
        bin_ = out / "app.bin"
        # 产物契约是**五种格式**（spec/abi-and-targets.md §1.1）：少了 hex/sym 就是契约只兑现一半
        hex = out / "app.hex"
        sym = out / "app.sym"
        missing = [f.name for f in (elf, bin_, hex, sym) if not f.is_file()]
        ok = p.returncode == 0 and not missing
        rows.append(
            Row(
                "真机档示例产出 ELF/BIN/HEX/SYM",
                ok,
                f"blink: {bin_.stat().st_size if bin_.exists() else 0} B"
                + (f"；缺 {', '.join(missing)}" if missing else ""),
                (time.time() - t0) * 1000,
            )
        )
        # Arm 的 **M0 / M0+**（`hw_divide = false`）也要产出固件（S19b 的收口门禁）。
        # S19b 之前它们的真机档在链接期报 `rust-lld: error: undefined symbol: __aeabi_uidiv`
        # ——根因不是"用户用了 `/`"，而是**运行时的 C 自己有一处除法**（节拍重装值
        # `ZL_CLOCK_SYSCLK_HZ / hz`，除数是函数参数、折不掉）。现在运行时自带的
        # `crates/zl-rt/runtime/zl_rt_softdiv.c` 提供 AEABI 的六个入口。
        # 这条**逐目标**跑，断言不止"文件在"：五种产物 + `e_machine = ARM(40)` +
        # **未定义符号 0 个**（弱符号有些链接器不报，所以必须看符号表）。
        for tgt, short in (
            ("zhul/cortex-m0", "cortex-m0"),
            ("zhul/cortex-m0plus", "cortex-m0plus"),
        ):
            t0 = time.time()
            p = sh(
                f"Arm 真机档构建（{short}，release）",
                [str(ROOT / "target/debug/zl"), "build", "--rebuild", "--release",
                 "--target", tgt, "examples/blink/main.zl"],
            )
            out = ROOT / "target/zl-build" / f"{short}-release-blink-main"
            files = [out / n for n in ("app.elf", "app.bin", "app.hex", "app.sym", "app.map")]
            missing = [f.name for f in files if not f.is_file()]
            machine = -1
            undef: list[str] = []
            if (out / "app.elf").is_file():
                head = (out / "app.elf").read_bytes()[:20]
                machine = int.from_bytes(head[18:20], "little") if len(head) >= 20 else -1
                undef = elf_undefined_symbols(out / "app.elf")
            ok = p.returncode == 0 and not missing and machine == 40 and not undef
            note = (
                f"blink（{tgt}）: "
                f"{(out / 'app.bin').stat().st_size if (out / 'app.bin').exists() else 0} B"
            )
            if missing:
                note += f"；缺 {', '.join(missing)}"
            elif machine != 40:
                note += f"；ELF 不是 Arm（e_machine = {machine}，应为 40）"
            elif undef:
                note += f"；未定义符号 {len(undef)} 个：{', '.join(undef[:4])}"
            else:
                note += "；5 种产物齐 ｜ e_machine = ARM(40) ｜ 未定义符号 0 个"
            rows.append(
                Row(
                    f"Arm 真机档（{short}）产出 ELF/BIN/HEX/SYM/MAP",
                    ok,
                    note,
                    (time.time() - t0) * 1000,
                )
            )
        # 扩展安装包（若已打过）
        vsix = sorted((ROOT / "editors/vscode").glob("*.vsix"))
        rows.append(
            Row(
                "VSCode 安装包（.vsix）",
                bool(vsix),
                f"{vsix[0].name}（{vsix[0].stat().st_size} 字节）" if vsix else "还没打包：cd editors/vscode && bun run package",
            )
        )
        # RISC-V 真机档产物（S18 的收口一条）：非 Arm 的**启动文件 / trap 入口 / 链接脚本**
        # 都移植到位了才可能产出这五种格式 —— 它是"非 Arm 的缺口不是编译器、而是运行时"那句话的
        # 可执行证据。工具链：带 riscv32 后端的 clang（LLVM 官方版，Homebrew 里是 keg-only，
        # 不在 PATH 上），所以这一条**明确要求**本机装了它：只要带该后端的 clang 在，
        # 构建不产出五种产物就是红；一个都找不到也是红（并写清怎么装）。
        t0 = time.time()
        rv_cc = None
        for cand in ("/opt/homebrew/opt/llvm/bin/clang", "clang", "cc", "/usr/bin/clang"):
            probe = sh(f"探测 clang（{cand}）", [cand, "--print-targets"], timeout=120)
            if probe.returncode == 0 and "riscv32" in probe.stdout:
                rv_cc = cand
                break
        if rv_cc is None:
            rows.append(
                Row(
                    "RISC-V 真机档产出 ELF/BIN/HEX/SYM/MAP",
                    False,
                    "本机没有带 riscv32 后端的 clang：brew install llvm（keg-only，"
                    "路径 /opt/homebrew/opt/llvm/bin/clang）或用 --cc 指定",
                    (time.time() - t0) * 1000,
                )
            )
        else:
            p = sh(
                "RISC-V 真机档构建（blink-c3，release）",
                [str(ROOT / "target/debug/zl"), "build", "--release",
                 "--target", "zhul/rv32imc", "--cc", rv_cc,
                 "examples/blink-c3/main.zl"],
            )
            out = ROOT / "target/zl-build/rv32imc-release-blink-c3-main"
            files = [out / n for n in ("app.elf", "app.bin", "app.hex", "app.sym", "app.map")]
            missing = [f.name for f in files if not f.is_file()]
            # ELF 的 e_machine 必须是 RISC-V(243)：产出"能构建但其实是 Arm 产物"是最坏的一种假绿
            machine = -1
            if (out / "app.elf").is_file():
                head = (out / "app.elf").read_bytes()[:20]
                machine = int.from_bytes(head[18:20], "little") if len(head) >= 20 else -1
            ok = p.returncode == 0 and not missing and machine == 243
            note = (
                f"blink-c3（clang = {rv_cc}，e_machine = {machine}）: "
                f"{(out / 'app.bin').stat().st_size if (out / 'app.bin').exists() else 0} B"
            )
            if missing:
                note += f"；缺 {', '.join(missing)}"
            elif machine != 243:
                note += "；ELF 不是 RISC-V（e_machine 应为 243）"
            else:
                note += f"；{len(files)} 种产物齐（含 .map）"
            rows.append(Row("RISC-V 真机档产出 ELF/BIN/HEX/SYM/MAP", ok, note, (time.time() - t0) * 1000))

    def dwidth(text: str) -> int:
        """按**显示宽度**算列宽：中日韩字符占两列，直接用 len() 会错位。"""
        return sum(2 if ord(c) > 0x2E7F else 1 for c in text)

    width = max(dwidth(r.name) for r in rows)
    show_timing = "--timing" in sys.argv or "--save-timing" in sys.argv or "--timing-compare" in sys.argv

    def save_timing() -> None:
        if "--save-timing" not in sys.argv:
            return
        path = Path(sys.argv[sys.argv.index("--save-timing") + 1])
        data = {r.name: round(r.ms, 1) for r in rows}
        data["__total__"] = round(sum(r.ms for r in rows), 1)
        path.write_text(
            json.dumps(data, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
            encoding="utf-8",
        )
        print(f"\n已写耗时基线：{path}")

    print("\nzhul发布检查\n" + "=" * (width + 46))
    bad = 0
    for r in rows:
        mark = "✓" if r.ok else "✗"
        if not r.ok:
            bad += 1
        timing = f"  {r.ms:>7.0f} ms" if show_timing else ""
        pad = " " * (width - dwidth(r.name))
        print(f" {mark} {r.name}{pad}  {r.note}{timing}")
    print("=" * (width + 46))
    total = sum(r.ms for r in rows)
    print(f"{'全部通过' if bad == 0 else f'{bad} 项未通过'}（{len(rows)} 项检查）")
    print(f"门禁总耗时：{total / 1000:.1f} s（逐项求和；墙钟含串行开销）")

    # 宽松回归：只对**显著**退化报警（门禁耗时受机器与磁盘缓存影响，卡死数字会变成噪声）
    if "--timing-compare" in sys.argv:
        base_path = Path(sys.argv[sys.argv.index("--timing-compare") + 1])
        if base_path.is_file():
            base = json.loads(base_path.read_text(encoding="utf-8"))
            slow = [
                (r.name, base[r.name], r.ms)
                for r in rows
                if r.name in base and r.ms > max(base[r.name] * 2.0, base[r.name] + 5000)
            ]
            b_total = base.get("__total__", 0.0)
            if slow:
                print("\n显著变慢的检查（超过基线 2 倍且多出 5 s 以上）：")
                for name, b, now in slow:
                    print(f"  {name}：{b / 1000:.1f} s → {now / 1000:.1f} s")
            else:
                print(f"门禁耗时与基线同量级（基线总 {b_total / 1000:.1f} s）")

    save_timing()
    return 1 if bad else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except StepTimeout:
        # `report_timeout()` 已经在超时那一刻点名过（谁 / 上限 / 已跑 / 原因）。
        # 这里只负责**红退出**：以前是裸 `subprocess.TimeoutExpired` traceback。
        sys.exit(1)
