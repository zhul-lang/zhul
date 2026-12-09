/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：EFR32MG1P132F256GM48（24 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACMP0 13
#define ZL_IRQ_ADC0 14
#define ZL_IRQ_CMU 23
#define ZL_IRQ_CRYOTIMER 31
#define ZL_IRQ_CRYPTO 25
#define ZL_IRQ_EMU 0
#define ZL_IRQ_FPUEH 33
#define ZL_IRQ_GPIO_EVEN 9
#define ZL_IRQ_GPIO_ODD 17
#define ZL_IRQ_I2C0 16
#define ZL_IRQ_IDAC0 15
#define ZL_IRQ_LDMA 8
#define ZL_IRQ_LETIMER0 26
#define ZL_IRQ_LEUART0 21
#define ZL_IRQ_MSC 24
#define ZL_IRQ_PCNT0 22
#define ZL_IRQ_RTCC 29
#define ZL_IRQ_TIMER0 10
#define ZL_IRQ_TIMER1 18
#define ZL_IRQ_USART0_RX 11
#define ZL_IRQ_USART0_TX 12
#define ZL_IRQ_USART1_RX 19
#define ZL_IRQ_USART1_TX 20
#define ZL_IRQ_WDOG0 2

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 33
#define ZL_VECTOR_COUNT 50

#endif /* ZL_CHIP_INTERRUPTS_H */
