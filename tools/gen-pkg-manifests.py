#!/usr/bin/env python3
"""从 Release SHA256SUMS 自动生成 Homebrew、Scoop 与 Winget 发行清单。

用法：
    python3 tools/gen-pkg-manifests.py --version 0.3.0 --sums release-artifacts/SHA256SUMS --out release-manifests
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

REPO = "zhul-lang/zhul"
HOMEPAGE = "https://zhul-lang.github.io/zhul/"
DESC = "Modern static-compiled embedded language and fast native Rust toolchain for bare-metal MCUs"


def parse_sums(path: Path) -> dict[str, str]:
    sums: dict[str, str] = {}
    if not path.is_file():
        return sums
    for line in path.read_text(encoding="utf-8").splitlines():
        parts = line.strip().split()
        if len(parts) >= 2:
            sums[parts[1].lstrip("*")] = parts[0]
    return sums


def render_homebrew(ver: str, sums: dict[str, str]) -> str:
    arm_f = f"zl-{ver}-darwin-arm64.tar.gz"
    x64_f = f"zl-{ver}-darwin-x86_64.tar.gz"
    lin_f = f"zl-{ver}-linux-x86_64.tar.gz"
    base = f"https://github.com/{REPO}/releases/download/v{ver}"
    return f'''class Zhul < Formula
  desc "{DESC}"
  homepage "{HOMEPAGE}"
  version "{ver}"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    if Hardware::CPU.arm?
      url "{base}/{arm_f}"
      sha256 "{sums.get(arm_f, "REPLACE_WITH_SHA256")}"
    else
      url "{base}/{x64_f}"
      sha256 "{sums.get(x64_f, "REPLACE_WITH_SHA256")}"
    end
  end

  on_linux do
    if Hardware::CPU.intel?
      url "{base}/{lin_f}"
      sha256 "{sums.get(lin_f, "REPLACE_WITH_SHA256")}"
    end
  end

  def install
    bin.install "bin/zl"
    doc.install "README.md" if File.exist?("README.md")
  end

  test do
    assert_match "zl {ver}", shell_output("#{{bin}}/zl --version")
  end
end
'''


def render_scoop(ver: str, sums: dict[str, str]) -> str:
    win_f = f"zl-{ver}-windows-x86_64.zip"
    base = f"https://github.com/{REPO}/releases/download/v{ver}"
    data = {
        "version": ver,
        "description": DESC,
        "homepage": HOMEPAGE,
        "license": "MIT OR Apache-2.0",
        "architecture": {
            "64bit": {
                "url": f"{base}/{win_f}",
                "hash": sums.get(win_f, "REPLACE_WITH_SHA256"),
                "extract_dir": f"zl-{ver}-windows-x86_64",
            }
        },
        "bin": ["bin/zl.exe"],
        "checkver": {
            "github": f"https://github.com/{REPO}",
        },
        "autoupdate": {
            "architecture": {
                "64bit": {
                    "url": f"https://github.com/{REPO}/releases/download/v$version/zl-$version-windows-x86_64.zip",
                    "extract_dir": "zl-$version-windows-x86_64",
                }
            },
            "hash": {
                "url": "$baseurl/SHA256SUMS",
            },
        },
    }
    return json.dumps(data, indent=2, ensure_ascii=False) + "\n"


def render_winget(ver: str, sums: dict[str, str]) -> dict[str, str]:
    win_f = f"zl-{ver}-windows-x86_64.zip"
    url = f"https://github.com/{REPO}/releases/download/v{ver}/{win_f}"
    sha = sums.get(win_f, "REPLACE_WITH_SHA256").upper()
    pkg_id = "zhul-lang.zhul"
    return {
        f"{pkg_id}.yaml": f"""# yaml-language-server: $schema=https://aka.ms/winget-manifest.version.1.6.0.schema.json
PackageIdentifier: {pkg_id}
PackageVersion: {ver}
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.6.0
""",
        f"{pkg_id}.installer.yaml": f"""# yaml-language-server: $schema=https://aka.ms/winget-manifest.installer.1.6.0.schema.json
PackageIdentifier: {pkg_id}
PackageVersion: {ver}
InstallerType: zip
NestedInstallerType: portable
NestedInstallerFiles:
  - RelativeFilePath: zl-{ver}-windows-x86_64\\bin\\zl.exe
    PortableCommandAlias: zl
Installers:
  - Architecture: x64
    InstallerUrl: {url}
    InstallerSha256: {sha}
ManifestType: installer
ManifestVersion: 1.6.0
""",
        f"{pkg_id}.locale.en-US.yaml": f"""# yaml-language-server: $schema=https://aka.ms/winget-manifest.defaultLocale.1.6.0.schema.json
PackageIdentifier: {pkg_id}
PackageVersion: {ver}
PackageLocale: en-US
Publisher: zhul-lang
PublisherUrl: https://github.com/zhul-lang
PublisherSupportUrl: https://github.com/{REPO}/issues
PackageName: zhul
PackageUrl: {HOMEPAGE}
License: MIT OR Apache-2.0
LicenseUrl: https://github.com/{REPO}/blob/main/LICENSE-MIT
ShortDescription: {DESC}
Tags:
  - embedded
  - mcu
  - compiler
  - arm
  - riscv
  - rust
ManifestType: defaultLocale
ManifestVersion: 1.6.0
""",
        f"{pkg_id}.locale.zh-CN.yaml": f"""# yaml-language-server: $schema=https://aka.ms/winget-manifest.locale.1.6.0.schema.json
PackageIdentifier: {pkg_id}
PackageVersion: {ver}
PackageLocale: zh-CN
Publisher: zhul-lang
PackageName: zhul
ShortDescription: 面向裸机 MCU 的现代嵌入式编程语言与高速原生 Rust 工具链
ManifestType: locale
ManifestVersion: 1.6.0
""",
    }


def render_aur(ver: str, sums: dict[str, str]) -> dict[str, str]:
    lin_f = f"zl-{ver}-linux-x86_64.tar.gz"
    url = f"https://github.com/{REPO}/releases/download/v{ver}/{lin_f}"
    sha = sums.get(lin_f, "SKIP")
    pkgbuild = f"""# Maintainer: zhul-lang <maintainers@zhul-lang.org>
pkgname=zhul-bin
pkgver={ver}
pkgrel=1
pkgdesc="{DESC}"
arch=('x86_64')
url="{HOMEPAGE}"
license=('MIT' 'Apache-2.0')
provides=('zhul')
conflicts=('zhul')
source=("{lin_f}::{url}")
sha256sums=('{sha}')

package() {{
  cd "$srcdir/zl-$pkgver-linux-x86_64"
  install -Dm755 "bin/zl" "$pkgdir/usr/bin/zl"
  if [ -f "LICENSE" ]; then
    install -Dm644 "LICENSE" "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
  fi
}}
"""
    srcinfo = f"""pkgbase = zhul-bin
\tpkgdesc = {DESC}
\tpkgver = {ver}
\tpkgrel = 1
\turl = {HOMEPAGE}
\tarch = x86_64
\tlicense = MIT
\tlicense = Apache-2.0
\tprovides = zhul
\tconflicts = zhul
\tsource = {lin_f}::{url}
\tsha256sums = {sha}

pkgname = zhul-bin
"""
    return {"PKGBUILD": pkgbuild, ".SRCINFO": srcinfo}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--version", required=True)
    ap.add_argument("--sums", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()

    sums = parse_sums(args.sums)
    out: Path = args.out

    hb = out / "homebrew" / "Formula" / "zhul.rb"
    hb.parent.mkdir(parents=True, exist_ok=True)
    hb.write_text(render_homebrew(args.version, sums), encoding="utf-8")

    sc = out / "scoop" / "bucket" / "zhul.json"
    sc.parent.mkdir(parents=True, exist_ok=True)
    sc.write_text(render_scoop(args.version, sums), encoding="utf-8")

    wg_dir = out / "winget" / "manifests" / "z" / "zhul-lang" / "zhul" / args.version
    wg_dir.mkdir(parents=True, exist_ok=True)
    for name, content in render_winget(args.version, sums).items():
        (wg_dir / name).write_text(content, encoding="utf-8")

    aur_dir = out / "aur" / "zhul-bin"
    aur_dir.mkdir(parents=True, exist_ok=True)
    for name, content in render_aur(args.version, sums).items():
        (aur_dir / name).write_text(content, encoding="utf-8")

    print(f"Generated Homebrew, Scoop, Winget, and Arch AUR manifests in {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
