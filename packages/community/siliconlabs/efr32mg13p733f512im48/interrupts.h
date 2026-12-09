/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：EFR32MG13P733F512IM48（36 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACMP0 14
#define ZL_IRQ_ADC0 15
#define ZL_IRQ_CMU 24
#define ZL_IRQ_CRYOTIMER 33
#define ZL_IRQ_CRYPTO0 26
#define ZL_IRQ_CRYPTO1 44
#define ZL_IRQ_CSEN 42
#define ZL_IRQ_EMU 0
#define ZL_IRQ_FPUEH 35
#define ZL_IRQ_GPIO_EVEN 10
#define ZL_IRQ_GPIO_ODD 18
#define ZL_IRQ_I2C0 17
#define ZL_IRQ_I2C1 40
#define ZL_IRQ_IDAC0 16
#define ZL_IRQ_LDMA 9
#define ZL_IRQ_LESENSE 43
#define ZL_IRQ_LETIMER0 27
#define ZL_IRQ_LEUART0 22
#define ZL_IRQ_MSC 25
#define ZL_IRQ_PCNT0 23
#define ZL_IRQ_PRORTC 30
#define ZL_IRQ_RTCC 31
#define ZL_IRQ_SMU 36
#define ZL_IRQ_TIMER0 11
#define ZL_IRQ_TIMER1 19
#define ZL_IRQ_TRNG0 45
#define ZL_IRQ_USART0_RX 12
#define ZL_IRQ_USART0_TX 13
#define ZL_IRQ_USART1_RX 20
#define ZL_IRQ_USART1_TX 21
#define ZL_IRQ_USART2_RX 38
#define ZL_IRQ_USART2_TX 39
#define ZL_IRQ_VDAC0 41
#define ZL_IRQ_WDOG0 2
#define ZL_IRQ_WDOG1 3
#define ZL_IRQ_WTIMER0 37

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 45
#define ZL_VECTOR_COUNT 62

#endif /* ZL_CHIP_INTERRUPTS_H */
