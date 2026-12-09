#!/usr/bin/env python3
"""从**入库的 pico-sdk 原文**重新生成 RP2040 / RP2350 的二级引导 blob，并核对 SHA-256。

**为什么要有这个脚本**：二级引导是**引导 ROM 的硬性形状**（RP2040：Flash 偏移 0 的
256 字节；RP2350：同样 256 字节、可选的 XIP 设置函数），它必须与厂商原文逐字节一致。
手工塞一个二进制进仓库没法复核；这里的做法是：**入库汇编原文 → clang 汇编 → 抽 `.text`
→ 按 pico-sdk 自己的 `pad_checksum` 补校验和/补齐到 256 字节**，并把结果的 SHA-256 核对一遍。

输入（`packages/probe/zhul/uf2/vendor/pico-sdk/`，逐份 URL/ref/SHA-256 见
`packages/probe/zhul/uf2/SOURCE`）：

  rp2040/boot2/boot2_w25q080.S     W25Q080 的 Quad-I/O 连续读初始化（Pico / Pico 2 板载那颗）
  rp2040/inc/**                    pico-sdk 头（汇编用得到的那一小撮，原文副本）
  rp2350/boot2/boot2_w25q080.S     RP2350 版（用 QMI 而不是 SSI，且**返回**而不是跳转）
  rp2350/inc/**

输出：

  packages/chip/raspberrypi/rp2040/vendor/boot2/boot2_w25q080.bin   256 字节（末 4 字节 = 校验和）
  packages/chip/raspberrypi/rp2350/vendor/boot2/boot2_w25q080.bin   256 字节（零填充）

用法：

  python3 tools/gen-rp-boot2.py            # 生成 + 打印 SHA-256
  python3 tools/gen-rp-boot2.py --check    # 只核对（与包里的现有 blob 比 SHA-256）

**注意**：RP2350 的引导 ROM **不需要**二级引导（数据手册 §5.9.5：`there is no requirement
for flash binaries to have a checksummed "boot2" ... at flash address 0`）。这一份是
**可选的** XIP 提速设置函数，`[chip.boot] layout = "rp2350-image-def"` 并不会用到它；
生成它是为了留下可复核的原文与数值（也便于将来做 `PICO_EMBED_XIP_SETUP` 那样的档位）。
"""

from __future__ import annotations

import argparse
import binascii
import hashlib
import re
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VENDOR = ROOT / "packages/probe/zhul/uf2/vendor/pico-sdk"

TARGETS = {
    "rp2040": {
        "src": "rp2040/boot2/boot2_w25q080.S",
        "inc": "rp2040/inc",
        "triple": "thumbv6m-none-eabi",
        "cpu": "cortex-m0plus",
        "out": ROOT / "packages/chip/raspberrypi/rp2040/vendor/boot2/boot2_w25q080.bin",
        "checksum": True,
    },
    "rp2350": {
        "src": "rp2350/boot2/boot2_w25q080.S",
        "inc": "rp2350/inc",
        "triple": "thumbv8m.main-none-eabi",
        "cpu": "cortex-m33",
        "out": ROOT / "packages/chip/raspberrypi/rp2350/vendor/boot2/boot2_w25q080.bin",
        "checksum": False,
    },
}


def text_of(elf: bytes, want: str) -> bytes:
    """从 ELF32 小端目标文件里取某个段的字节（不依赖 llvm-objcopy）。"""
    assert elf[:4] == b"\x7fELF", "不是 ELF"
    assert elf[4] == 1, "只处理 ELF32"
    shoff, = struct.unpack_from("<I", elf, 0x20)
    shentsize, shnum, shstrndx = struct.unpack_from("<HHH", elf, 0x2E)
    shs = [
        struct.unpack_from("<IIIIIIIIII", elf, shoff + i * shentsize) for i in range(shnum)
    ]
    strtab_off = shs[shstrndx][4]
    for (name, _typ, _flags, _addr, off, size, *_rest) in shs:
        end = elf.index(b"\0", strtab_off + name)
        if elf[strtab_off + name : end].decode() == want:
            return elf[off : off + size]
    raise SystemExit(f"目标文件里没有 {want} 段")


def bitrev(x: int, width: int) -> int:
    return int(f"{x:0{width}b}"[::-1], 2)


def pad_checksum(body: bytes, pad: int = 256) -> bytes:
    """pico-sdk `boot_stage2/pad_checksum` 的算法（逐字照它实现，见该脚本原文）。"""
    if len(body) > pad - 4:
        raise SystemExit(f"二级引导代码 {len(body)} 字节，超过 {pad - 4}")
    padded = body + bytes(pad - 4 - len(body))
    checksum = bitrev(
        (binascii.crc32(bytes(bitrev(b, 8) for b in padded), 0xFFFFFFFF) ^ 0xFFFFFFFF)
        & 0xFFFFFFFF,
        32,
    )
    return padded + struct.pack("<L", checksum)


def build(chip: str, tgt: dict, cc: str) -> bytes:
    src = VENDOR / tgt["src"]
    inc = VENDOR / tgt["inc"]
    if not src.is_file():
        raise SystemExit(f"缺入库原文：{src}")
    with tempfile.TemporaryDirectory() as td:
        obj = Path(td) / "boot2.o"
        cmd = [
            cc,
            f"--target={tgt['triple']}",
            f"-mcpu={tgt['cpu']}",
            "-I",
            str(inc),
            "-c",
            str(src),
            "-o",
            str(obj),
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True)
        if proc.returncode != 0:
            print(" ".join(cmd), file=sys.stderr)
            print(proc.stderr, file=sys.stderr)
            raise SystemExit(f"{chip}：汇编二级引导失败")
        body = text_of(obj.read_bytes(), ".text")
    limit = 252 if tgt["checksum"] else 256
    if len(body) > limit:
        raise SystemExit(f"{chip}：二级引导代码 {len(body)} 字节，超过 {limit}")
    return pad_checksum(body) if tgt["checksum"] else body + bytes(256 - len(body))


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--cc", default="clang")
    args = ap.parse_args()
    if not shutil.which(args.cc):
        print(f"跳过：找不到 C 编译器 `{args.cc}`（二级引导要汇编原文）", file=sys.stderr)
        return 0
    bad = 0
    for chip, tgt in TARGETS.items():
        blob = build(chip, tgt, args.cc)
        assert len(blob) == 256, len(blob)
        got = hashlib.sha256(blob).hexdigest()
        out: Path = tgt["out"]
        if args.check:
            if not out.is_file():
                print(f"✗ 缺 {out}", file=sys.stderr)
                bad += 1
                continue
            want = hashlib.sha256(out.read_bytes()).hexdigest()
            if want != got:
                print(f"✗ {out} 的 SHA-256 与原文重算的不一致：包里 {want}，重算 {got}", file=sys.stderr)
                bad += 1
            else:
                print(f"✓ {chip}: {got}  {out.relative_to(ROOT)}")
            continue
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(blob)
        print(f"已生成 {out.relative_to(ROOT)}（256 字节，SHA-256 {got}）")
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
