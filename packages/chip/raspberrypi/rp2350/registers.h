/* registers.h —— RP 系列的寄存器映射（由 tools/gen-rp-registers.py **机械生成**，勿手改）
 *
 * 芯片：RP2350（Raspberry Pi）
 * 为什么不用 `zl svd`：RP 系列**没有公开的 CMSIS-SVD**，所以寄存器表不能从 SVD 生成；
 * 这里改成从**入库的 pico-sdk 原文**按名字取 #define（每个常量后面写明文件与行号）。
 * 取不到的名字会让生成器报错退出 —— 本文件里没有一个手抄的数字。
 *
 * 事实出处（逐份的 URL / ref / SHA-256 见 packages/probe/zhul/uf2/SOURCE 与
 * packages/chip/raspberrypi/rp2350/SOURCE）：
 *   - pico-sdk-addressmap-rp2350.h
 *   - pico-sdk/rp2350/inc/hardware/regs/sio.h
 *   - pico-sdk/rp2350/inc/hardware/regs/io_bank0.h
 *   - pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h
 *   - pico-sdk/rp2350/inc/hardware/regs/resets.h
 *   - pico-sdk/rp2350/inc/hardware/regs/timer.h
 */
#ifndef ZL_RP_REGISTERS_H
#define ZL_RP_REGISTERS_H

#include <stdint.h>

/* 32 位寄存器（volatile，读写语义由 RP 的原子别名给出） */
typedef volatile uint32_t zl_reg32;

/* ── 外设基址 ───────────────────────────────────────────────────── */
#define ZL_RP_XIP_BASE 0x10000000u /* pico-sdk-addressmap-rp2350.h L24 */
#define ZL_RP_SIO_BASE 0xD0000000u /* pico-sdk-addressmap-rp2350.h L105 */
#define ZL_RP_IO_BANK0_BASE 0x40028000u /* pico-sdk-addressmap-rp2350.h L48 */
#define ZL_RP_PADS_BANK0_BASE 0x40038000u /* pico-sdk-addressmap-rp2350.h L50 */
#define ZL_RP_RESETS_BASE 0x40020000u /* pico-sdk-addressmap-rp2350.h L47 */
#define ZL_RP_TIMER0_BASE 0x400B0000u /* pico-sdk-addressmap-rp2350.h L65（TIMER0_BASE）*/

/* ── SIO：GPIO 的输入 / 输出 / 输出使能（含 SET/CLR 原子别名）─────────
 * 引脚电平的**读写最终都落在这里**：RP 的 IO_BANK0/PADS 只负责'把这个引脚接到 SIO'。 */
#define ZL_RP_GPIO_IN 0x00000004u /* pico-sdk/rp2350/inc/hardware/regs/sio.h L35 */
#define ZL_RP_GPIO_OUT 0x00000010u /* pico-sdk/rp2350/inc/hardware/regs/sio.h L113 */
#define ZL_RP_GPIO_OUT_SET 0x00000018u /* pico-sdk/rp2350/inc/hardware/regs/sio.h L188 */
#define ZL_RP_GPIO_OUT_CLR 0x00000020u /* pico-sdk/rp2350/inc/hardware/regs/sio.h L249 */
#define ZL_RP_GPIO_OUT_XOR 0x00000028u /* pico-sdk/rp2350/inc/hardware/regs/sio.h L310 */
#define ZL_RP_GPIO_OE 0x00000030u /* pico-sdk/rp2350/inc/hardware/regs/sio.h L380 */
#define ZL_RP_GPIO_OE_SET 0x00000038u /* pico-sdk/rp2350/inc/hardware/regs/sio.h L456 */
#define ZL_RP_GPIO_OE_CLR 0x00000040u /* pico-sdk/rp2350/inc/hardware/regs/sio.h L517 */
#define ZL_RP_GPIO_OE_XOR 0x00000048u /* pico-sdk/rp2350/inc/hardware/regs/sio.h L578 */

/* ── IO_BANK0：每根 GPIO 一个 8 字节的 status+ctrl（status 在 +0、ctrl 在 +4）
 * status 的布局见 pico-sdk src/<chip>/hardware_structs/include/hardware/structs/io_bank0.h 的
 * `io_bank0_status_ctrl_hw_t`（io_ro_32 status; io_rw_32 ctrl;）—— 8 字节/引脚，
 * 与 `IO_BANK0_GPIO0_CTRL_OFFSET - IO_BANK0_GPIO0_STATUS_OFFSET` 一致。 */
#define ZL_RP_GPIO_STATUS(port, bit) (ZL_RP_IO_BANK0_BASE + 8u * (uint32_t)(bit)) /* pico-sdk/rp2350/inc/hardware/regs/io_bank0.h L17 */
#define ZL_RP_GPIO_CTRL(port, bit) (ZL_RP_IO_BANK0_BASE + 8u * (uint32_t)(bit) + 4u) /* pico-sdk/rp2350/inc/hardware/regs/io_bank0.h L55 */
#define ZL_RP_GPIO_CTRL_FUNCSEL_LSB 0u /* pico-sdk/rp2350/inc/hardware/regs/io_bank0.h L139 */
#define ZL_RP_GPIO_CTRL_FUNCSEL_BITS 0x0000001Fu /* pico-sdk/rp2350/inc/hardware/regs/io_bank0.h L137 */
#define ZL_RP_GPIO_STATUS_INFROMPAD_BITS 0x00020000u /* pico-sdk/rp2350/inc/hardware/regs/io_bank0.h L33 */

/* FUNCSEL 的取值：0 = JTAG、5 = SIO（GPIO 由软件读写）、31 = NULL。 */
/* 出处：pico-sdk src/rp2040/hardware_structs/include/hardware/structs/io_bank0.h 的
 * `gpio_function_rp2040` 枚举（GPIO_FUNC_JTAG=0 / GPIO_FUNC_SIO=5 / GPIO_FUNC_NULL=0x1f）。 */
#define ZL_RP_GPIO_FUNC_SIO 5u

/* ── PADS_BANK0：每根 GPIO 一个 4 字节焊盘控制（首根在 +0x04）───────── */
#define ZL_RP_PAD_CTRL(port, bit) (ZL_RP_PADS_BANK0_BASE + 4u + 4u * (uint32_t)(bit)) /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L30 */
#define ZL_RP_PAD_IE_LSB 6u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L57 */
#define ZL_RP_PAD_IE_BITS 0x00000040u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L55 */
#define ZL_RP_PAD_PUE_LSB 3u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L81 */
#define ZL_RP_PAD_PUE_BITS 0x00000008u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L79 */
#define ZL_RP_PAD_PDE_LSB 2u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L89 */
#define ZL_RP_PAD_PDE_BITS 0x00000004u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L87 */
#define ZL_RP_PAD_OD_LSB 7u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L49 */
#define ZL_RP_PAD_OD_BITS 0x00000080u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L47 */
#define ZL_RP_PAD_SCHMITT_LSB 1u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L97 */
#define ZL_RP_PAD_SCHMITT_BITS 0x00000002u /* pico-sdk/rp2350/inc/hardware/regs/pads_bank0.h L95 */

/* ── RESETS：外设复位（位=1 表示'保持复位'，CLR 别名的对应位清 0 才是放行）── */
#define ZL_RP_RESETS_RESET 0x00000000u /* pico-sdk/rp2350/inc/hardware/regs/resets.h L17 */
#define ZL_RP_RESETS_RESET_DONE 0x00000008u /* pico-sdk/rp2350/inc/hardware/regs/resets.h L433 */
#define ZL_RP_RESETS_IO_BANK0_BITS 0x00000040u /* pico-sdk/rp2350/inc/hardware/regs/resets.h L177 */
#define ZL_RP_RESETS_PADS_BANK0_BITS 0x00000200u /* pico-sdk/rp2350/inc/hardware/regs/resets.h L156 */
/* 原子别名：`REG_ALIAS_CLR_BITS = 0x3 << 12`（pico-sdk addressmap.h），
 * 写 `base + 0x3000 + off` 即对 `off` 处的寄存器做'清位'。见 pico-sdk-addressmap-rp2350.h。 */
#define ZL_RP_RESETS_RESET_CLR (ZL_RP_RESETS_BASE + 0x3000u + ZL_RP_RESETS_RESET)

/* ── 系统定时器：64 位微秒计数器（读低 32 位 = TIMERAWL）───────────────
 * 事实出处（时钟频率与'每次 +1 = 1 微秒'）：
 *   RP2040 数据手册 §4.6.1：`A single 64-bit counter, incrementing once per microsecond`
 *   RP2350 数据手册 §12.9（System timer）同款描述。
 * 寄存器偏移来自 pico-sdk 的 hardware/regs/timer.h（见下面每行的出处）。 */
#define ZL_RP_TIMER_TIMELW 0x00000004u /* pico-sdk/rp2350/inc/hardware/regs/timer.h L46 */
#define ZL_RP_TIMER_TIMERAWL 0x00000028u /* pico-sdk/rp2350/inc/hardware/regs/timer.h L143 */
#define ZL_RP_TIMER_ALARM0 0x00000010u /* pico-sdk/rp2350/inc/hardware/regs/timer.h L77 */
#define ZL_RP_TIMER_ARMED 0x00000020u /* pico-sdk/rp2350/inc/hardware/regs/timer.h L125 */
#define ZL_RP_TIMER_INTR 0x0000003Cu /* pico-sdk/rp2350/inc/hardware/regs/timer.h L214 */
#define ZL_RP_TIMER_INTE 0x00000040u /* pico-sdk/rp2350/inc/hardware/regs/timer.h L248 */
/* 系统定时器的中断号（**两代相同**：都是 IRQ 0）：
 *   RP2040 数据手册 §2.4 Table 80 `Interrupts`：IRQ 0 = TIMER_IRQ_0
 *   RP2350 数据手册 §3.2 Table 42 `Interrupts`：IRQ 0 = TIMER0_IRQ_0 */
#define ZL_RP_TIMER_IRQ 0

/* 直接按基址 + 偏移访问（不声明结构体：结构体的字段顺序又是一份手抄事实） */
#define ZL_RP_REG32(addr) (*(zl_reg32 *)(uintptr_t)(addr))

#endif /* ZL_RP_REGISTERS_H */
