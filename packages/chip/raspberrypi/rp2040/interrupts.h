/* interrupts.h —— RP 系列的**中断表**：只有一条已登记（系统定时器）。
 *
 * **为什么只有一条**：`zl svd` 生成的芯片包里，这个文件是"中断名 → 向量号"的唯一来源
 *（startup 的向量表按它布局）。RP 系列**没有公开的 CMSIS-SVD**，所以这份表不能生成；
 * 本包**只登记构建链真正用到的那一条**：系统定时器的 IRQ 0（跑 `every`/`after` 的节拍）。
 * 出处（两代都是 IRQ 0）：
 *   RP2040 数据手册 §2.4 Table 80 `Interrupts`：IRQ 0 = TIMER_IRQ_0
 *   RP2350 数据手册 §3.2 Table 42 `Interrupts`：IRQ 0 = TIMER0_IRQ_0
 *
 * **其余中断一条都没有登记**（GPIO/PIO/UART/I2C/SPI/PWM/ADC/USB…）：那些外设的驱动本包
 * 也还没有（见 drivers.h 末尾），登记一个没有实现的向量号只会制造"看起来支持"的假象。
 * 要用它们：按手册补一个中断名 + 号，并实现对应驱动（两者要一起做）。
 */
#ifndef ZL_INTERRUPTS_H
#define ZL_INTERRUPTS_H

#define ZL_IRQ_TIMER0 0u

/* 已登记的最大中断号（startup 按 `16 + ZL_IRQ_MAX + 1` 决定向量表长度） */
#define ZL_IRQ_MAX 0

#endif /* ZL_INTERRUPTS_H */
