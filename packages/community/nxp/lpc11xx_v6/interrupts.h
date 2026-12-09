/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：LPC111x_LPC11Cxx（30 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 24
#define ZL_IRQ_BOD 26
#define ZL_IRQ_CT16B0 16
#define ZL_IRQ_CT16B1 17
#define ZL_IRQ_CT32B0 18
#define ZL_IRQ_CT32B1 19
#define ZL_IRQ_C_CAN 13
#define ZL_IRQ_FMC 27
#define ZL_IRQ_GPIO0 31
#define ZL_IRQ_GPIO1 30
#define ZL_IRQ_GPIO2 29
#define ZL_IRQ_GPIO3 28
#define ZL_IRQ_I2C 15
#define ZL_IRQ_PIO0_0 0
#define ZL_IRQ_PIO0_1 1
#define ZL_IRQ_PIO0_10 10
#define ZL_IRQ_PIO0_11 11
#define ZL_IRQ_PIO0_2 2
#define ZL_IRQ_PIO0_3 3
#define ZL_IRQ_PIO0_4 4
#define ZL_IRQ_PIO0_5 5
#define ZL_IRQ_PIO0_6 6
#define ZL_IRQ_PIO0_7 7
#define ZL_IRQ_PIO0_8 8
#define ZL_IRQ_PIO0_9 9
#define ZL_IRQ_PIO1_0 12
#define ZL_IRQ_SPI0 20
#define ZL_IRQ_SPI1 14
#define ZL_IRQ_UART 21
#define ZL_IRQ_WDT 25

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
