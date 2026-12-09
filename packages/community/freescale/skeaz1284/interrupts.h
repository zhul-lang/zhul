/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：SKEAZ1284（26 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACMP0 16
#define ZL_IRQ_ACMP1 21
#define ZL_IRQ_ADC0 15
#define ZL_IRQ_FTM0 17
#define ZL_IRQ_FTM1 18
#define ZL_IRQ_FTM2 19
#define ZL_IRQ_FTMRE 5
#define ZL_IRQ_I2C0 8
#define ZL_IRQ_I2C1 9
#define ZL_IRQ_ICS 27
#define ZL_IRQ_IRQ 7
#define ZL_IRQ_KBI0 24
#define ZL_IRQ_KBI1 25
#define ZL_IRQ_LVD_LLW 6
#define ZL_IRQ_MSCAN_RX 30
#define ZL_IRQ_MSCAN_TX 31
#define ZL_IRQ_PIT_CH0 22
#define ZL_IRQ_PIT_CH1 23
#define ZL_IRQ_PWT 29
#define ZL_IRQ_RTC 20
#define ZL_IRQ_SPI0 10
#define ZL_IRQ_SPI1 11
#define ZL_IRQ_UART0 12
#define ZL_IRQ_UART1 13
#define ZL_IRQ_UART2 14
#define ZL_IRQ_WDOG_EWM 28

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
