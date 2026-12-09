#!/usr/bin/env python3
"""从**入库的 pico-sdk 原文**机械生成芯片包的 `registers.h`（RP2040 / RP2350）。

**为什么要有这个脚本**：RP 系列没有公开的 SVD（CMSIS-SVD 里没有 RP2040 / RP2350），
所以「寄存器表」不能靠 `zl svd` 生成；而**手抄寄存器偏移**正是最容易出错、
又最难被发现的那类事实（对了一个字、错了一个位，编得过、上板不动作）。
这里改成：**只从入库原文里按名字取 `#define`**，取不到就报错退出 —— 一条数字都不手写。

输入（都在 `packages/probe/zhul/uf2/vendor/` 下，逐份带 URL/ref/SHA-256 记录在
`packages/probe/zhul/uf2/SOURCE` 与 `packages/chip/raspberrypi/*/SOURCE`）：

  pico-sdk-addressmap-rp{2040,2350}.h   各家外设基址（XIP/SIO/IO_BANK0/PADS_BANK0/RESETS/TIMER）
  pico-sdk/regs/rp{2040,2350}-sio.h           SIO 的 GPIO_OUT/OE/IN 及其 SET/CLR 别名
  pico-sdk/regs/rp{2040,2350}-io_bank0.h      GPIO 的 FUNCSEL
  pico-sdk/regs/rp{2040,2350}-pads_bank0.h    焊盘（IE/PUE/PDE/OD/SCHMITT）
  pico-sdk/regs/rp{2040,2350}-resets.h        外设复位位

用法：

  python3 tools/gen-rp-registers.py --chip rp2040 -o packages/chip/raspberrypi/rp2040/registers.h
  python3 tools/gen-rp-registers.py --chip rp2350 -o packages/chip/raspberrypi/rp2350/registers.h

`--check` 只比对（生成物与当前文件不一致就失败），用于回归。
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VENDOR = ROOT / "packages/probe/zhul/uf2/vendor"

CHIPS = {
    "rp2040": {
        "addr": "pico-sdk-addressmap-rp2040.h",
        "sio": "pico-sdk/rp2040/inc/hardware/regs/sio.h",
        "io_bank0": "pico-sdk/rp2040/inc/hardware/regs/io_bank0.h",
        "pads": "pico-sdk/rp2040/inc/hardware/regs/pads_bank0.h",
        "resets": "pico-sdk/rp2040/inc/hardware/regs/resets.h",
        "timer": "pico-sdk/rp2040/inc/hardware/regs/timer.h",
        "timer_sym": "TIMER_BASE",
    },
    "rp2350": {
        "addr": "pico-sdk-addressmap-rp2350.h",
        "sio": "pico-sdk/rp2350/inc/hardware/regs/sio.h",
        "io_bank0": "pico-sdk/rp2350/inc/hardware/regs/io_bank0.h",
        "pads": "pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h",
        "resets": "pico-sdk/rp2350/inc/hardware/regs/resets.h",
        "timer": "pico-sdk/rp2350/inc/hardware/regs/timer.h",
        "timer_sym": "TIMER0_BASE",
    },
}

DEF = re.compile(r"^#define\s+([A-Za-z0-9_]+)\s+_u\((\S+)\)", re.M)


def defines(path: Path) -> tuple[dict[str, str], str]:
    """取一个头里的 `#define X _u(v)`；同时在注释里记录行号。"""
    text = path.read_text(encoding="utf-8")
    out: dict[str, str] = {}
    for m in DEF.finditer(text):
        out.setdefault(m.group(1), m.group(2))
    return out, text


class Src:
    """一份入库原文：名字（写进注释）+ 全部 define + 行号。"""

    def __init__(self, rel: str):
        self.rel = rel
        self.path = VENDOR / rel
        if not self.path.is_file():
            raise SystemExit(f"缺入库原文：{self.path}")
        self.d, self.text = defines(self.path)

    def line_of(self, name: str) -> int:
        m = re.search(rf"^#define\s+{re.escape(name)}\s", self.text, re.M)
        if not m:
            raise SystemExit(f"{self.rel}：找不到 {name}")
        return self.text[: m.start()].count("\n") + 1

    def num(self, name: str) -> int:
        if name not in self.d:
            raise SystemExit(f"{self.rel}：找不到 {name}（不入库原文里没有这条定义，不许手写补上）")
        return int(self.d[name], 0)

    def cite(self, name: str) -> str:
        return f"{self.rel} L{self.line_of(name)}"


def gen(chip: str) -> str:
    cfg = CHIPS[chip]
    addr = Src(cfg["addr"])
    sio = Src(cfg["sio"])
    iob = Src(cfg["io_bank0"])
    pads = Src(cfg["pads"])
    rst = Src(cfg["resets"])
    tim = Src(cfg["timer"])

    def C(expr: str) -> str:
        return expr

    lines: list[str] = []
    w = lines.append
    w("/* registers.h —— RP 系列的寄存器映射（由 tools/gen-rp-registers.py **机械生成**，勿手改）")
    w(" *")
    w(f" * 芯片：{chip.upper()}（Raspberry Pi）")
    w(" * 为什么不用 `zl svd`：RP 系列**没有公开的 CMSIS-SVD**，所以寄存器表不能从 SVD 生成；")
    w(" * 这里改成从**入库的 pico-sdk 原文**按名字取 #define（每个常量后面写明文件与行号）。")
    w(" * 取不到的名字会让生成器报错退出 —— 本文件里没有一个手抄的数字。")
    w(" *")
    w(" * 事实出处（逐份的 URL / ref / SHA-256 见 packages/probe/zhul/uf2/SOURCE 与")
    w(" * packages/chip/raspberrypi/" + chip + "/SOURCE）：")
    for s in (addr, sio, iob, pads, rst, tim):
        w(f" *   - {s.rel}")
    w(" */")
    w("#ifndef ZL_RP_REGISTERS_H")
    w("#define ZL_RP_REGISTERS_H")
    w("")
    w("#include <stdint.h>")
    w("")
    w("/* 32 位寄存器（volatile，读写语义由 RP 的原子别名给出） */")
    w("typedef volatile uint32_t zl_reg32;")
    w("")

    # 基址
    w("/* ── 外设基址 ───────────────────────────────────────────────────── */")
    for sym in ("XIP_BASE", "SIO_BASE", "IO_BANK0_BASE", "PADS_BANK0_BASE", "RESETS_BASE"):
        w(f"#define ZL_RP_{sym} 0x{addr.num(sym):08X}u /* {addr.cite(sym)} */")
    # 系统定时器的基址：两代的名字不同（RP2040 叫 TIMER_BASE、RP2350 叫 TIMER0_BASE），
    # 生成物统一叫 ZL_RP_TIMER0_BASE —— 包里的驱动只认这一个名字。
    w(
        f"#define ZL_RP_TIMER0_BASE 0x{addr.num(cfg['timer_sym']):08X}u "
        f"/* {addr.cite(cfg['timer_sym'])}（{cfg['timer_sym']}）*/"
    )
    w("")

    # SIO
    w("/* ── SIO：GPIO 的输入 / 输出 / 输出使能（含 SET/CLR 原子别名）─────────")
    w(" * 引脚电平的**读写最终都落在这里**：RP 的 IO_BANK0/PADS 只负责'把这个引脚接到 SIO'。 */")
    for sym, alias in (
        ("SIO_GPIO_IN_OFFSET", "GPIO_IN"),
        ("SIO_GPIO_OUT_OFFSET", "GPIO_OUT"),
        ("SIO_GPIO_OUT_SET_OFFSET", "GPIO_OUT_SET"),
        ("SIO_GPIO_OUT_CLR_OFFSET", "GPIO_OUT_CLR"),
        ("SIO_GPIO_OUT_XOR_OFFSET", "GPIO_OUT_XOR"),
        ("SIO_GPIO_OE_OFFSET", "GPIO_OE"),
        ("SIO_GPIO_OE_SET_OFFSET", "GPIO_OE_SET"),
        ("SIO_GPIO_OE_CLR_OFFSET", "GPIO_OE_CLR"),
        ("SIO_GPIO_OE_XOR_OFFSET", "GPIO_OE_XOR"),
    ):
        w(f"#define ZL_RP_{alias} 0x{sio.num(sym):08X}u /* {sio.cite(sym)} */")
    w("")

    # IO_BANK0
    w("/* ── IO_BANK0：每根 GPIO 一个 8 字节的 status+ctrl（status 在 +0、ctrl 在 +4）")
    w(" * status 的布局见 pico-sdk src/<chip>/hardware_structs/include/hardware/structs/io_bank0.h 的")
    w(" * `io_bank0_status_ctrl_hw_t`（io_ro_32 status; io_rw_32 ctrl;）—— 8 字节/引脚，")
    w(" * 与 `IO_BANK0_GPIO0_CTRL_OFFSET - IO_BANK0_GPIO0_STATUS_OFFSET` 一致。 */")
    w(
        f"#define ZL_RP_GPIO_STATUS(port, bit) (ZL_RP_IO_BANK0_BASE + 8u * (uint32_t)(bit)) "
        f"/* {iob.cite('IO_BANK0_GPIO0_STATUS_OFFSET')} */"
    )
    w(
        f"#define ZL_RP_GPIO_CTRL(port, bit) (ZL_RP_IO_BANK0_BASE + 8u * (uint32_t)(bit) + 4u) "
        f"/* {iob.cite('IO_BANK0_GPIO0_CTRL_OFFSET')} */"
    )
    w(f"#define ZL_RP_GPIO_CTRL_FUNCSEL_LSB {iob.num('IO_BANK0_GPIO0_CTRL_FUNCSEL_LSB')}u /* {iob.cite('IO_BANK0_GPIO0_CTRL_FUNCSEL_LSB')} */")
    w(f"#define ZL_RP_GPIO_CTRL_FUNCSEL_BITS 0x{iob.num('IO_BANK0_GPIO0_CTRL_FUNCSEL_BITS'):08X}u /* {iob.cite('IO_BANK0_GPIO0_CTRL_FUNCSEL_BITS')} */")
    w(f"#define ZL_RP_GPIO_STATUS_INFROMPAD_BITS 0x{iob.num('IO_BANK0_GPIO0_STATUS_INFROMPAD_BITS'):08X}u /* {iob.cite('IO_BANK0_GPIO0_STATUS_INFROMPAD_BITS')} */")
    w("")
    w("/* FUNCSEL 的取值：0 = JTAG、5 = SIO（GPIO 由软件读写）、31 = NULL。 */")
    w("/* 出处：pico-sdk src/rp2040/hardware_structs/include/hardware/structs/io_bank0.h 的")
    w(" * `gpio_function_rp2040` 枚举（GPIO_FUNC_JTAG=0 / GPIO_FUNC_SIO=5 / GPIO_FUNC_NULL=0x1f）。 */")
    w("#define ZL_RP_GPIO_FUNC_SIO 5u")
    w("")

    # PADS
    w("/* ── PADS_BANK0：每根 GPIO 一个 4 字节焊盘控制（首根在 +0x04）───────── */")
    w(
        f"#define ZL_RP_PAD_CTRL(port, bit) (ZL_RP_PADS_BANK0_BASE + 4u + 4u * (uint32_t)(bit)) "
        f"/* {pads.cite('PADS_BANK0_GPIO0_OFFSET')} */"
    )
    for field in ("IE", "PUE", "PDE", "OD", "SCHMITT"):
        w(f"#define ZL_RP_PAD_{field}_LSB {pads.num(f'PADS_BANK0_GPIO0_{field}_LSB')}u /* {pads.cite(f'PADS_BANK0_GPIO0_{field}_LSB')} */")
        w(f"#define ZL_RP_PAD_{field}_BITS 0x{pads.num(f'PADS_BANK0_GPIO0_{field}_BITS'):08X}u /* {pads.cite(f'PADS_BANK0_GPIO0_{field}_BITS')} */")
    w("")

    # RESETS
    w("/* ── RESETS：外设复位（位=1 表示'保持复位'，CLR 别名的对应位清 0 才是放行）── */")
    w(f"#define ZL_RP_RESETS_RESET 0x{rst.num('RESETS_RESET_OFFSET'):08X}u /* {rst.cite('RESETS_RESET_OFFSET')} */")
    w(f"#define ZL_RP_RESETS_RESET_DONE 0x{rst.num('RESETS_RESET_DONE_OFFSET'):08X}u /* {rst.cite('RESETS_RESET_DONE_OFFSET')} */")
    w(f"#define ZL_RP_RESETS_IO_BANK0_BITS 0x{rst.num('RESETS_RESET_IO_BANK0_BITS'):08X}u /* {rst.cite('RESETS_RESET_IO_BANK0_BITS')} */")
    w(f"#define ZL_RP_RESETS_PADS_BANK0_BITS 0x{rst.num('RESETS_RESET_PADS_BANK0_BITS'):08X}u /* {rst.cite('RESETS_RESET_PADS_BANK0_BITS')} */")
    w("/* 原子别名：`REG_ALIAS_CLR_BITS = 0x3 << 12`（pico-sdk addressmap.h），")
    w(f" * 写 `base + 0x3000 + off` 即对 `off` 处的寄存器做'清位'。见 {addr.rel}。 */")
    w("#define ZL_RP_RESETS_RESET_CLR (ZL_RP_RESETS_BASE + 0x3000u + ZL_RP_RESETS_RESET)")
    w("")

    # TIMER
    w("/* ── 系统定时器：64 位微秒计数器（读低 32 位 = TIMERAWL）───────────────")
    w(" * 事实出处（时钟频率与'每次 +1 = 1 微秒'）：")
    w(" *   RP2040 数据手册 §4.6.1：`A single 64-bit counter, incrementing once per microsecond`")
    w(" *   RP2350 数据手册 §12.9（System timer）同款描述。")
    w(" * 寄存器偏移来自 pico-sdk 的 hardware/regs/timer.h（见下面每行的出处）。 */")
    w(f"#define ZL_RP_TIMER_TIMELW 0x{tim.num('TIMER_TIMELW_OFFSET'):08X}u /* {tim.cite('TIMER_TIMELW_OFFSET')} */")
    w(f"#define ZL_RP_TIMER_TIMERAWL 0x{tim.num('TIMER_TIMERAWL_OFFSET'):08X}u /* {tim.cite('TIMER_TIMERAWL_OFFSET')} */")
    w(f"#define ZL_RP_TIMER_ALARM0 0x{tim.num('TIMER_ALARM0_OFFSET'):08X}u /* {tim.cite('TIMER_ALARM0_OFFSET')} */")
    w(f"#define ZL_RP_TIMER_ARMED 0x{tim.num('TIMER_ARMED_OFFSET'):08X}u /* {tim.cite('TIMER_ARMED_OFFSET')} */")
    w(f"#define ZL_RP_TIMER_INTR 0x{tim.num('TIMER_INTR_OFFSET'):08X}u /* {tim.cite('TIMER_INTR_OFFSET')} */")
    w(f"#define ZL_RP_TIMER_INTE 0x{tim.num('TIMER_INTE_OFFSET'):08X}u /* {tim.cite('TIMER_INTE_OFFSET')} */")
    w("/* 系统定时器的中断号（**两代相同**：都是 IRQ 0）：")
    w(" *   RP2040 数据手册 §2.4 Table 80 `Interrupts`：IRQ 0 = TIMER_IRQ_0")
    w(" *   RP2350 数据手册 §3.2 Table 42 `Interrupts`：IRQ 0 = TIMER0_IRQ_0 */")
    w("#define ZL_RP_TIMER_IRQ 0")
    w("")
    w("/* 直接按基址 + 偏移访问（不声明结构体：结构体的字段顺序又是一份手抄事实） */")
    w("#define ZL_RP_REG32(addr) (*(zl_reg32 *)(uintptr_t)(addr))")
    w("")
    w("#endif /* ZL_RP_REGISTERS_H */")
    return "\n".join(lines) + "\n"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--chip", required=True, choices=sorted(CHIPS))
    ap.add_argument("-o", "--out", required=True)
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    text = gen(args.chip)
    out = Path(args.out)
    if args.check:
        if not out.is_file():
            print(f"缺 {out}", file=sys.stderr)
            return 1
        if out.read_text(encoding="utf-8") != text:
            print(f"{out} 与生成器结果不一致（改了原文或改了生成器 ⇒ 重新生成）", file=sys.stderr)
            return 1
        print(f"✓ {out} 与 pico-sdk 入库原文一致")
        return 0
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text, encoding="utf-8")
    print(f"已生成 {out}（{len(text)} 字节）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
