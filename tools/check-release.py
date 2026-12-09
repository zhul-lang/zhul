#!/usr/bin/env python3
"""校验发行面一致性：
1. CHANGELOG.md 最新版本 == Cargo.toml workspace version
2. dist/ 下所有发行包文件名版本 == Cargo.toml version，且不含残留解包目录
3. 若 target/release/zl 或 target/debug/zl 存在，校验 `zl --version` == `zl <version>`
"""
from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
CHANGELOG = ROOT / "CHANGELOG.md"
CARGO_TOML = ROOT / "Cargo.toml"

TARBALL_RE = re.compile(r"^zl-(\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?)-([a-z0-9_]+-[a-z0-9_]+)\.tar\.gz$")
CHANGELOG_VER_RE = re.compile(r"^##\s+\[(\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?)\]")


def read_cargo_version() -> str:
    in_ws_pkg = False
    for line in CARGO_TOML.read_text(encoding="utf-8").splitlines():
        s = line.strip()
        if s.startswith("["):
            in_ws_pkg = s == "[workspace.package]"
            continue
        if in_ws_pkg and s.startswith("version"):
            return s.split("=", 1)[1].strip().strip('"')
    raise SystemExit("找不到 Cargo.toml 的 [workspace.package] version")


def read_changelog_latest() -> str | None:
    if not CHANGELOG.is_file():
        return None
    for line in CHANGELOG.read_text(encoding="utf-8").splitlines():
        m = CHANGELOG_VER_RE.match(line.strip())
        if m:
            return m.group(1)
    return None


def main() -> int:
    problems: list[str] = []
    cargo_ver = read_cargo_version()
    changelog_ver = read_changelog_latest()

    if changelog_ver is None:
        problems.append("缺少 CHANGELOG.md 或未找到 `## [x.y.z]` 版本标题")
    elif changelog_ver != cargo_ver:
        problems.append(
            f"版本不一致：CHANGELOG.md 最新为 {changelog_ver}，Cargo.toml 为 {cargo_ver}"
        )

    if not DIST.is_dir():
        problems.append("缺少 dist/ 目录")
    else:
        tarballs = []
        for entry in sorted(DIST.iterdir()):
            if entry.is_dir():
                problems.append(f"dist/ 不应保留解包目录：{entry.name}/")
            elif entry.name.endswith(".tar.gz"):
                tarballs.append(entry.name)
                m = TARBALL_RE.match(entry.name)
                if not m:
                    problems.append(f"dist/ 归档文件名不合规：{entry.name}")
                elif m.group(1) != cargo_ver:
                    problems.append(
                        f"发行包版本不一致：{entry.name}（{m.group(1)}） != Cargo.toml（{cargo_ver}）"
                    )
        if not tarballs:
            problems.append("dist/ 下未找到任何 `zl-<版本>-<平台>.tar.gz` 发行包")

    for candidate in (ROOT / "target/release/zl", ROOT / "target/debug/zl"):
        if candidate.is_file():
            res = subprocess.run(
                [str(candidate), "--version"],
                capture_output=True,
                text=True,
            )
            got = res.stdout.strip()
            expected = f"zl {cargo_ver}"
            if res.returncode != 0 or got != expected:
                problems.append(
                    f"`{candidate.relative_to(ROOT)} --version` 输出 `{got}`，期望 `{expected}`"
                )
            break

    if problems:
        print("发行面校验失败：")
        for p in problems:
            print(f"  · {p}")
        return 1

    print(
        f"发行面校验通过：Cargo.toml == CHANGELOG.md == dist 发行包版本（{cargo_ver}），"
        "dist/ 无残留解包目录"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
