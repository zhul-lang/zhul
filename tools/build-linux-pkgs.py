#!/usr/bin/env python3
"""在 Linux CI 上构建标准 Debian (.deb) 与 RPM (.rpm) 发行包。

用法：
    python3 tools/build-linux-pkgs.py --version 0.3.0 --bin target/release/zl --out dist
"""
from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DESC = "Modern static-compiled embedded language and fast native Rust toolchain for bare-metal MCUs"
HOMEPAGE = "https://zhul-lang.github.io/zhul/"


def build_deb(ver: str, bin_path: Path, out_dir: Path) -> Path:
    with tempfile.TemporaryDirectory() as tmp:
        pkg = Path(tmp) / f"zl_{ver}_amd64"
        (pkg / "DEBIAN").mkdir(parents=True)
        (pkg / "usr" / "bin").mkdir(parents=True)
        (pkg / "usr" / "share" / "doc" / "zhul").mkdir(parents=True)

        dst_bin = pkg / "usr" / "bin" / "zl"
        shutil.copy2(bin_path, dst_bin)
        os.chmod(dst_bin, 0o755)

        for doc in ("README.md", "LICENSE-MIT", "LICENSE-APACHE"):
            src = ROOT / doc
            if src.is_file():
                shutil.copy2(src, pkg / "usr" / "share" / "doc" / "zhul" / doc)

        installed_kb = max(1, (dst_bin.stat().st_size // 1024) + 1)
        control = f"""Package: zhul
Version: {ver}
Section: devel
Priority: optional
Architecture: amd64
Installed-Size: {installed_kb}
Maintainer: zhul-lang <maintainers@zhul-lang.org>
Homepage: {HOMEPAGE}
Description: {DESC}
 Single-process Rust compiler targeting ARM Cortex-M, RISC-V, Xtensa, AVR, and 8051 MCUs.
"""
        (pkg / "DEBIAN" / "control").write_text(control, encoding="utf-8")

        out_deb = out_dir / f"zl_{ver}_amd64.deb"
        subprocess.run(["dpkg-deb", "--build", "--root-owner-group", str(pkg), str(out_deb)], check=True)
        return out_deb


def build_rpm(ver: str, bin_path: Path, out_dir: Path) -> Path:
    with tempfile.TemporaryDirectory() as tmp:
        top = Path(tmp) / "rpmbuild"
        for sub in ("BUILD", "RPMS", "SOURCES", "SPECS", "SRPMS"):
            (top / sub).mkdir(parents=True)

        shutil.copy2(bin_path, top / "SOURCES" / "zl")
        for doc in ("README.md", "LICENSE-MIT"):
            src = ROOT / doc
            if src.is_file():
                shutil.copy2(src, top / "SOURCES" / doc)

        spec = f"""Name:           zhul
Version:        {ver}
Release:        1%{{?dist}}
Summary:        {DESC}
License:        MIT OR Apache-2.0
URL:            {HOMEPAGE}
BuildArch:      x86_64

%description
Single-process Rust compiler and toolchain targeting ARM Cortex-M, RISC-V, Xtensa, AVR, and 8051 MCUs.

%install
mkdir -p %{{buildroot}}/usr/bin
install -m 0755 %{{_sourcedir}}/zl %{{buildroot}}/usr/bin/zl

%files
/usr/bin/zl
"""
        spec_path = top / "SPECS" / "zhul.spec"
        spec_path.write_text(spec, encoding="utf-8")

        subprocess.run(
            ["rpmbuild", "--define", f"_topdir {top}", "-bb", str(spec_path)],
            check=True,
        )
        rpms = list((top / "RPMS").rglob("*.rpm"))
        if not rpms:
            raise SystemExit("rpmbuild did not produce an .rpm file")
        out_rpm = out_dir / f"zl-{ver}-1.x86_64.rpm"
        shutil.copy2(rpms[0], out_rpm)
        return out_rpm


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--version", required=True)
    ap.add_argument("--bin", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    args = ap.parse_args()

    args.out.mkdir(parents=True, exist_ok=True)
    deb = build_deb(args.version, args.bin, args.out)
    print(f"Built Debian package: {deb}")
    if shutil.which("rpmbuild"):
        rpm = build_rpm(args.version, args.bin, args.out)
        print(f"Built RPM package: {rpm}")
    else:
        print("Skipping .rpm (rpmbuild not found)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
