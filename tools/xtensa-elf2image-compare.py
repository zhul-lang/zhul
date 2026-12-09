#!/usr/bin/env python3
"""**Xtensa 应用镜像 ↔ esptool `elf2image` 逐字节对拍**（`docs/23 §7.4` 的验收口径）。

用法：
    tools/xtensa-elf2image-compare.py --flat app.bin --origin 0x42000000 \
        --ours app.espimage.bin [--esptool-python /tmp/esp_venv/bin/python]

做三件事：

1. 把 `zl build` 的**扁平镜像**（`app.bin` = 启动跳转 ＋ 字面池 ＋ 代码，本来就是 PT_LOAD 的
   字节）包成一个**最小 Xtensa ELF**（ELF32 小端、`e_machine = EM_XTENSA(94)`、`e_entry =
   origin`、一个 `PT_LOAD`、一个 `SHT_NULL` 节）；
2. 用 **esptool** 的 `elf2image --use_segments` 编出参考镜像（`--use_segments` 是必须的：
   esptool 缺省走 ELF **节**，我们这份 ELF 只有段；没有它 esptool 会产出一张 64 字节、
   0 段的空镜像 —— 不是它坏了，是两种输入口径不同）；
3. 与 `zl-esp-image` 打的镜像**逐字节比**。

退出码：`0` = 逐字节相同；`1` = 有差异/出错；`77` = 本机没有可用的 esptool（跳过）。
`77` 是为了让 `crates/zl/tests/xtensa_build.rs` 在没有 esptool 的环境里**跳过而不是失败**。

事实出处（esptool 4.7.0，本机实测）：
* `esptool/cmds.py:979 elf2image`、`:1012 image.segments = e.segments if args.use_segments`；
* `esptool/bin_image.py:1135 ELFFile`（`e_machine` 必须是 `0x5E` Xtensa / `0xF3` RISC-V；
  `SHT_PROGBITS/SHT_STRTAB/SHT_NOBITS` 的节头长度 0x28；PT_LOAD 的 lma != 0）；
* `esptool/bin_image.py:600 ESP32FirmwareImage.save()`（头/段表/对齐/校验和/SHA-256；
  本仓库 `crates/zl-esp-image/src/image.rs` 的模块头逐行记了对应行号）。
"""

import argparse
import struct
import subprocess
import sys

SKIP = 77


def make_elf(flat: bytes, origin: int, path: str) -> None:
    """一个只含"一个 PT_LOAD ＋ 一个 SHT_NULL"的最小 ELF32 LE。"""
    ehdr_len, phdr_len, shdr_len = 52, 32, 40
    e_ident = b"\x7fELF" + bytes([1, 1, 1, 0]) + b"\x00" * 8
    shoff = ehdr_len + phdr_len + len(flat)
    # (e_type, e_machine, e_version, e_entry, e_phoff, e_shoff, e_flags,
    #  e_ehsize, e_phentsize, e_phnum, e_shentsize, e_shnum, e_shstrndx)
    ehdr = e_ident + struct.pack(
        "<HHIIIIIHHHHHH",
        2,  # ET_EXEC
        94,  # EM_XTENSA
        1,  # EV_CURRENT
        origin,
        ehdr_len,
        shoff,
        0,  # e_flags：CALL0 ABI，不置窗口 ABI 位
        ehdr_len,
        phdr_len,
        1,
        shdr_len,
        1,
        0,
    )
    assert len(ehdr) == ehdr_len, len(ehdr)
    # PT_LOAD：p_offset/p_vaddr/p_paddr，p_filesz = p_memsz = len(flat)，PF_R|PF_X，4 对齐
    phdr = struct.pack("<IIIIIIII", 1, ehdr_len + phdr_len, origin, origin, len(flat), len(flat), 5, 4)
    shdr = b"\x00" * shdr_len  # 一个 SHT_NULL 节（esptool 要求 shnum > 0）
    with open(path, "wb") as f:
        f.write(ehdr + phdr + flat + shdr)


def esptool_ok(py: str) -> bool:
    try:
        out = subprocess.run(
            [py, "-m", "esptool", "version"],
            capture_output=True,
            text=True,
            timeout=60,
        )
    except (OSError, subprocess.SubprocessError):
        return False
    return out.returncode == 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--flat", required=True, help="zl build 的扁平镜像（app.bin）")
    ap.add_argument("--origin", default="0x42000000", help="镜像装载地址（= 芯片 flash_origin）")
    ap.add_argument("--ours", required=True, help="zl-esp-image 打的应用镜像（app.espimage.bin）")
    ap.add_argument(
        "--esptool-python",
        default=sys.executable,
        help="跑 esptool 的 python（默认当前解释器；本机实测用装 esptool 4.7.0 的 venv）",
    )
    ap.add_argument("--work", default="/tmp/zl-elf2image", help="临时目录")
    args = ap.parse_args()

    if not esptool_ok(args.esptool_python):
        print("跳过：本机没有可用的 esptool（`python -m esptool version` 失败）")
        return SKIP

    import os

    os.makedirs(args.work, exist_ok=True)
    elf = os.path.join(args.work, "app.elf")
    ref = os.path.join(args.work, "app.esptool.bin")
    flat = open(args.flat, "rb").read()
    make_elf(flat, int(args.origin, 0), elf)

    cmd = [
        args.esptool_python,
        "-m",
        "esptool",
        "--chip",
        "esp32s3",
        "elf2image",
        "--use_segments",
        "--flash_mode",
        "qio",
        "--flash_size",
        "1MB",
        "--flash_freq",
        "40m",
        "-o",
        ref,
        elf,
    ]
    out = subprocess.run(cmd, capture_output=True, text=True)
    if out.returncode != 0:
        print(out.stdout)
        print(out.stderr, file=sys.stderr)
        print("错误：esptool elf2image 失败", file=sys.stderr)
        return 1

    ours = open(args.ours, "rb").read()
    theirs = open(ref, "rb").read()
    if ours == theirs:
        print(
            f"✅ 逐字节相同：esptool elf2image（{len(theirs)} B）== zl-esp-image（{len(ours)} B）；"
            f"扁平镜像 {len(flat)} B @ {args.origin}"
        )
        return 0
    print(f"❌ 不一致：esptool {len(theirs)} B，ours {len(ours)} B", file=sys.stderr)
    for i in range(min(len(ours), len(theirs))):
        if ours[i] != theirs[i]:
            print(
                f"第一个差异 @ {i:#x}：esptool={theirs[i]:#04x} ours={ours[i]:#04x}",
                file=sys.stderr,
            )
            lo = max(0, i - 8)
            print("esptool:", theirs[lo : i + 16].hex(" "), file=sys.stderr)
            print("ours   :", ours[lo : i + 16].hex(" "), file=sys.stderr)
            break
    return 1


if __name__ == "__main__":
    sys.exit(main())
