#!/usr/bin/env python3
"""发布打包 + **从零解包验证**（"可发布"的最后一公里）。

做两件事，第二件才是关键：

  ① **打包**：`dist/zl-<版本>-<平台>/` 里放 `bin/zl`、`README.md`、`LICENSE`、
     以及跑得起来的最小示例（`examples/blink` + 它依赖的两个包），
     再写 `SHA256SUMS` 并打成 `dist/zl-<版本>-<平台>.tar.gz`。
     —— 内置包（探针 / 指令集）是 `include_str!` 进二进制的，**不需要**随包发目录。

  ② **解包后真的跑一遍**：在临时目录里解开，用**解出来的那个二进制**
     `--version`、然后 `build --release --target thumbv7m-none-eabi examples/blink/main.zl`，
     断言产物五种格式齐全且向量表首字（栈顶）落在 RAM 里。
     —— 只打包不验证等于没验证：缺文件、路径写死、依赖仓库结构，都会在这一步现形。

用法：
    python3 tools/release-package.py            # 打包 + 验证
    python3 tools/release-package.py --quiet
"""
from __future__ import annotations

import hashlib
import os
import platform
import shutil
import struct
import subprocess
import sys
import tarfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
# 示例需要的包（路径相对仓库根）：改示例依赖时这里也要跟着改
EXAMPLE_DEPS = [
    "packages/board/zhul/bluepill",
    "packages/chip/st/stm32f103c8t6",
]
ARTIFACTS = ["app.elf", "app.bin", "app.hex", "app.sym", "app.map"]


def version() -> str:
    text = (ROOT / "crates" / "zl" / "Cargo.toml").read_text(encoding="utf-8")
    for line in text.splitlines():
        if line.startswith("version.workspace"):
            break
    ws = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    for line in ws.splitlines():
        if line.startswith("version"):
            return line.split("=", 1)[1].strip().strip('"')
    raise SystemExit("找不到工作区版本号")


def sh(cmd: list[str], cwd: Path | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=cwd or ROOT, capture_output=True, text=True)


SUPPORTED_PLATFORMS = ("darwin-arm64", "darwin-x86_64", "linux-x86_64", "windows-x86_64")


def detect_platform_label() -> str:
    sys_name = platform.system().lower()
    mach = platform.machine().lower()
    arch_map = {
        "amd64": "x86_64",
        "x86_64": "x86_64",
        "arm64": "arm64",
        "aarch64": "arm64",
    }
    arch = arch_map.get(mach, mach)
    return f"{sys_name}-{arch}"


def main() -> int:
    quiet = "--quiet" in sys.argv
    plat = detect_platform_label()
    for i, a in enumerate(sys.argv[1:], start=1):
        if a == "--platform" and i + 1 < len(sys.argv):
            plat = sys.argv[i + 1]
    if plat not in SUPPORTED_PLATFORMS:
        print(f"警告：非标准发布平台 `{plat}`（标准列表：{', '.join(SUPPORTED_PLATFORMS)}）")

    ver = version()
    is_windows = plat.startswith("windows-")
    exe_name = "zl.exe" if is_windows else "zl"
    tag = f"zl-{ver}-{plat}"
    stage = DIST / tag
    unpack = DIST / f"{tag}-verify"
    problems: list[str] = []

    # ① 构建发布版二进制
    build = sh(["cargo", "build", "--release", "-p", "zl"])
    if build.returncode != 0:
        print((build.stdout + build.stderr)[-500:])
        return 1
    binary = ROOT / "target" / "release" / exe_name
    if not binary.is_file():
        print(f"找不到发布版二进制：{binary}")
        return 1

    try:
        # ② 打包
        if stage.exists():
            shutil.rmtree(stage)
        (stage / "bin").mkdir(parents=True)
        shutil.copy2(binary, stage / "bin" / exe_name)
        for f in ["README.md", "LICENSE"]:
            src = ROOT / f
            if src.is_file():
                shutil.copy2(src, stage / f)
            else:
                problems.append(f"缺少 {f}")
        # 发行包**保持与仓库相同的相对位置**：`examples/` 与 `packages/` 同级，
        # 于是示例共用清单（`examples/zl.toml`，依赖写成 `../packages/…`）的路径原样可用。
        # 第一次跑验证时正是因为漏了 `examples/zl.toml`，示例才报"找不到板级包" ——
        # 「只打包不验证」漏的就是这类东西。
        (stage / "examples").mkdir(parents=True)
        shutil.copy2(ROOT / "examples" / "zl.toml", stage / "examples" / "zl.toml")
        shutil.copytree(ROOT / "examples" / "blink", stage / "examples" / "blink")
        for dep in EXAMPLE_DEPS:
            dest = stage / dep
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copytree(ROOT / dep, dest)

        # SHA256SUMS（相对 stage 的 POSIX 路径，便于跨平台解包后直接校验）
        sums = []
        for p in sorted(stage.rglob("*")):
            if p.is_file() and p.name != "SHA256SUMS":
                h = hashlib.sha256(p.read_bytes()).hexdigest()
                sums.append(f"{h}  {p.relative_to(stage).as_posix()}")
        (stage / "SHA256SUMS").write_text("\n".join(sums) + "\n", encoding="utf-8")

        tarball = DIST / f"{tag}.tar.gz"
        with tarfile.open(tarball, "w:gz") as tf:
            tf.add(stage, arcname=tag)
        if is_windows:
            zip_path = DIST / f"{tag}.zip"
            with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
                for p in sorted(stage.rglob("*")):
                    if p.is_file():
                        zf.write(p, arcname=f"{tag}/{p.relative_to(stage).as_posix()}")

        # ③ **解包后真的跑一遍**（这才是验证）
        if unpack.exists():
            shutil.rmtree(unpack)
        unpack.mkdir(parents=True)
        with tarfile.open(tarball) as tf:
            # `filter="data"` 是 Python 3.12 才有的安全过滤；本仓库的门禁也要能在
            # 更老的解释器（例如 macOS 自带的 3.9）上跑完 —— 那里退回旧行为，
            # 反正解的是**我们自己刚打的包**。
            try:
                tf.extractall(unpack, filter="data")
            except TypeError:
                tf.extractall(unpack)
        root = unpack / tag
        zl = root / "bin" / exe_name
        if not is_windows:
            os.chmod(zl, 0o755)

        v = sh([str(zl), "--version"])
        expected_ver = f"zl {ver}"
        if v.returncode != 0 or v.stdout.strip() != expected_ver:
            problems.append(
                f"解包后的 `zl --version` 不一致：期望 `{expected_ver}`，实际 `{v.stdout.strip()}` {v.stderr}"
            )

        b = sh(
            [str(zl), "build", "--release", "--target", "thumbv7m-none-eabi",
             "examples/blink/main.zl"],
            cwd=root,
        )
        if b.returncode != 0:
            problems.append(f"解包后构建示例失败：{(b.stdout + b.stderr).strip()[-300:]}")
        else:
            out = root / "target" / "zl-build" / "thumbv7m-release-blink-main"
            got = sorted(p.name for p in out.glob("app.*"))
            if set(got) != set(ARTIFACTS):
                problems.append(f"解包后产物不全：{got}")
            binp = out / "app.bin"
            if binp.is_file():
                data = binp.read_bytes()
                if len(data) < 8:
                    problems.append("app.bin 太短，装不下向量表")
                else:
                    sp = struct.unpack("<I", data[:4])[0]
                    reset = struct.unpack("<I", data[4:8])[0]
                    if not (0x2000_0000 <= sp <= 0x2001_0000):
                        problems.append(f"栈顶不在 RAM 里：0x{sp:08X}")
                    if reset & 1 != 1:
                        problems.append(f"复位入口缺 Thumb 位：0x{reset:08X}")
            # 内置包随二进制自带：不依赖发行包里有没有 packages/ 目录。
            # `ZL_HOME` 指到解包目录里 —— 验证**不该写用户的 home**（也便于在沙箱/CI 里跑）。
            env = dict(os.environ, ZL_HOME=str(root / ".zl-home"))
            blt = subprocess.run(
                [str(zl), "pkg", "install", "--builtin"],
                cwd=root,
                capture_output=True,
                text=True,
                env=env,
            )
            if blt.returncode != 0 or "zhul/stlink" not in blt.stdout:
                problems.append(f"内置包（自带）在发行包里不可用：{blt.stdout}{blt.stderr}")
    finally:
        # 清理临时解包/暂存目录，避免 dist/ 残留与 SHA256SUMS 漂移的脏副本
        if stage.exists():
            shutil.rmtree(stage)
        if unpack.exists():
            shutil.rmtree(unpack)

    if problems and not quiet:
        print("发布打包校验发现：")
        for p in problems:
            print(f"  · {p}")
    if problems:
        print(f"\n发布打包**未通过**：{len(problems)} 处")
        return 1
    size = tarball.stat().st_size / 1024
    print(
        f"发布打包通过：{tarball.relative_to(ROOT)}（{size:.0f} KiB）；"
        f"解包后 `zl --version`、真机档示例构建、五种产物、内置包均可用"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
