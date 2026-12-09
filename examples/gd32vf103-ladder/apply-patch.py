# -*- coding: utf-8 -*-
"""把 `ladder-diag.c.inc` 插进芯片包 `registers.c` 的 8 个位置（**临时诊断，用完必须 revert**）。

用法（在**本目录**跑）：
  python3 apply-patch.py patch     # 插入（先把原文件备份到 /tmp/bkBQ_gd32_registers.c）
  python3 apply-patch.py revert    # 撤回（从备份恢复）

为什么要写在 C 里：ZL 语言**没有**裸寄存器写（`spec/grammar.ebnf` 里没有指针/地址运算），
"在 `fn main` 里直接写 USART0 寄存器"在语言层表达不出来；而这块板上唯一能被本机采到的
输出是 **PA9**。于是把探针写进芯片包的 C：它用字面量地址，不依赖本文件任何 helper。

**为什么用完必须 revert**：它给 gd32 的每个产物都加上约 3 秒的脉冲 + 2 KB 代码
（2488 → 4664 字节），会让 `crates/zl/tests/hal_gd32vf103.rs` 的端到端尺寸/字节断言失败。
"""
import shutil
import sys

REG = "../../packages/chip/gigadevice/gd32vf103cbt6/registers.c"
BAK = "/tmp/bkBQ_gd32_registers.c"
DIAG = "ladder-diag.c.inc"

if (sys.argv[1] if len(sys.argv) > 1 else "patch") == "revert":
    shutil.copyfile(BAK, REG)
    print("reverted", REG, "from", BAK)
    sys.exit(0)

shutil.copyfile(REG, BAK)
s = open(REG, encoding="utf-8").read()
diag = open(DIAG, encoding="utf-8").read()

ANCHOR = "/* ── ECLIC 的寄存器"
assert s.count(ANCHOR) == 1
s = s.replace(ANCHOR, diag + "\n" + ANCHOR, 1)

# 里程碑 1：zl_chip_clock_init 第一行
old = "void zl_chip_clock_init(void) {\n"
assert s.count(old) == 1
s = s.replace(old, old + "  zl_bp_pulses(1u); /* 里程碑 1：进了 zl_chip_clock_init（= zl_main 第一句） */\n", 1)

# 里程碑 2 + 实验 2（直接寄存器版 USART0）：HXTAL 路径
old = "    zl_gd32_clock_source = ZL_CHIP_CLOCK_HXTAL;\n    return;"
assert s.count(old) == 1
s = s.replace(old,
              "    zl_gd32_clock_source = ZL_CHIP_CLOCK_HXTAL;\n"
              "    zl_bp_pulses(2u); /* 里程碑 2：时钟源 = HXTAL */\n"
              "    zl_bp_usart0_direct(); /* 实验 2：字面量寄存器直写 USART0 */\n"
              "    return;", 1)

# 里程碑 2 + 实验 2：IRC8M 回退路径
old = "  zl_gd32_clock_source = ZL_CHIP_CLOCK_IRC8M;\n#endif"
assert s.count(old) == 1
s = s.replace(old,
              "  zl_bp_pulses(2u); /* 里程碑 2：时钟源 = IRC8M（HXTAL 未起振） */\n"
              "  zl_bp_usart0_direct(); /* 实验 2：字面量寄存器直写 USART0 */\n"
              "  zl_gd32_clock_source = ZL_CHIP_CLOCK_IRC8M;\n#endif", 1)

# 里程碑 3：zl_chip_tick_init 第一行
old = "void zl_chip_tick_init(uint32_t hz) {\n"
assert s.count(old) == 1
s = s.replace(old, old + "  zl_bp_pulses(3u); /* 里程碑 3：进了 zl_chip_tick_init */\n", 1)

# 里程碑 4：SysTimer 自检通过
old = """      if (guard == 0u) {
        zl_panic("GD32VF103：SysTimer 没有在计数（检查 0xD1000000 与板级 [clock]）");
      }
    }
"""
assert s.count(old) == 1
s = s.replace(old, old + "    zl_bp_pulses(4u); /* 里程碑 4：SysTimer 的 mtime 真的在走 */\n", 1)

# 里程碑 5：tick 配置完成
old = "    zl_gd32_systimer_cmp(zl_gd32_systimer_now() + (uint64_t)ticks);\n"
assert s.count(old) == 1
s = s.replace(old, old + "    zl_bp_pulses(5u); /* 里程碑 5：mtimecmp 与 ECLIC 都配好了 */\n", 1)

# 里程碑 6/7：驱动版 USART0 进入 / 写完
old = "void zl_uart_init_pin(uint8_t port, uint8_t bit, uint32_t baud) {\n"
assert s.count(old) == 1
s = s.replace(old, old + "  zl_bp_pulses(6u); /* 里程碑 6：进了驱动版 zl_uart_init_pin */\n", 1)
old = """  u->CTL0 = ZL_GD32_USART_CTL0_UEN | ZL_GD32_USART_CTL0_TEN | ZL_GD32_USART_CTL0_REN;
}
"""
assert s.count(old) == 1
s = s.replace(old,
              "  u->CTL0 = ZL_GD32_USART_CTL0_UEN | ZL_GD32_USART_CTL0_TEN | ZL_GD32_USART_CTL0_REN;\n"
              "  zl_bp_pulses(7u); /* 里程碑 7：驱动版把 USART0 寄存器写完了 */\n}\n", 1)

open(REG, "w", encoding="utf-8").write(s)
print("patched", REG)
