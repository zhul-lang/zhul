/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：EFM32HG322F64（21 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACMP0 3
#define ZL_IRQ_ADC0 4
#define ZL_IRQ_AES 16
#define ZL_IRQ_CMU 13
#define ZL_IRQ_DMA 0
#define ZL_IRQ_GPIO_EVEN 1
#define ZL_IRQ_GPIO_ODD 6
#define ZL_IRQ_I2C0 5
#define ZL_IRQ_LEUART0 10
#define ZL_IRQ_MSC 15
#define ZL_IRQ_PCNT0 11
#define ZL_IRQ_RTC 12
#define ZL_IRQ_TIMER0 2
#define ZL_IRQ_TIMER1 7
#define ZL_IRQ_TIMER2 20
#define ZL_IRQ_USART0_RX 17
#define ZL_IRQ_USART0_TX 18
#define ZL_IRQ_USART1_RX 8
#define ZL_IRQ_USART1_TX 9
#define ZL_IRQ_USB 19
#define ZL_IRQ_VCMP 14

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 20
#define ZL_VECTOR_COUNT 37

#endif /* ZL_CHIP_INTERRUPTS_H */
