/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：EFM32G800F128（30 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACMP0 5
#define ZL_IRQ_ADC0 6
#define ZL_IRQ_AES 29
#define ZL_IRQ_CMU 25
#define ZL_IRQ_DAC0 7
#define ZL_IRQ_DMA 0
#define ZL_IRQ_GPIO_EVEN 1
#define ZL_IRQ_GPIO_ODD 9
#define ZL_IRQ_I2C0 8
#define ZL_IRQ_LCD 27
#define ZL_IRQ_LETIMER0 20
#define ZL_IRQ_LEUART0 18
#define ZL_IRQ_LEUART1 19
#define ZL_IRQ_MSC 28
#define ZL_IRQ_PCNT0 21
#define ZL_IRQ_PCNT1 22
#define ZL_IRQ_PCNT2 23
#define ZL_IRQ_RTC 24
#define ZL_IRQ_TIMER0 2
#define ZL_IRQ_TIMER1 10
#define ZL_IRQ_TIMER2 11
#define ZL_IRQ_UART0_RX 16
#define ZL_IRQ_UART0_TX 17
#define ZL_IRQ_USART0_RX 3
#define ZL_IRQ_USART0_TX 4
#define ZL_IRQ_USART1_RX 12
#define ZL_IRQ_USART1_TX 13
#define ZL_IRQ_USART2_RX 14
#define ZL_IRQ_USART2_TX 15
#define ZL_IRQ_VCMP 26

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 29
#define ZL_VECTOR_COUNT 46

#endif /* ZL_CHIP_INTERRUPTS_H */
