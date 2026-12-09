/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：EFM32WG995F128（40 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACMP0 6
#define ZL_IRQ_ADC0 7
#define ZL_IRQ_AES 36
#define ZL_IRQ_BURTC 31
#define ZL_IRQ_CMU 32
#define ZL_IRQ_DAC0 8
#define ZL_IRQ_DMA 0
#define ZL_IRQ_EBI 37
#define ZL_IRQ_EMU 38
#define ZL_IRQ_FPUEH 39
#define ZL_IRQ_GPIO_EVEN 1
#define ZL_IRQ_GPIO_ODD 11
#define ZL_IRQ_I2C0 9
#define ZL_IRQ_I2C1 10
#define ZL_IRQ_LCD 34
#define ZL_IRQ_LESENSE 17
#define ZL_IRQ_LETIMER0 26
#define ZL_IRQ_LEUART0 24
#define ZL_IRQ_LEUART1 25
#define ZL_IRQ_MSC 35
#define ZL_IRQ_PCNT0 27
#define ZL_IRQ_PCNT1 28
#define ZL_IRQ_PCNT2 29
#define ZL_IRQ_RTC 30
#define ZL_IRQ_TIMER0 2
#define ZL_IRQ_TIMER1 12
#define ZL_IRQ_TIMER2 13
#define ZL_IRQ_TIMER3 14
#define ZL_IRQ_UART0_RX 20
#define ZL_IRQ_UART0_TX 21
#define ZL_IRQ_UART1_RX 22
#define ZL_IRQ_UART1_TX 23
#define ZL_IRQ_USART0_RX 3
#define ZL_IRQ_USART0_TX 4
#define ZL_IRQ_USART1_RX 15
#define ZL_IRQ_USART1_TX 16
#define ZL_IRQ_USART2_RX 18
#define ZL_IRQ_USART2_TX 19
#define ZL_IRQ_USB 5
#define ZL_IRQ_VCMP 33

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 39
#define ZL_VECTOR_COUNT 56

#endif /* ZL_CHIP_INTERRUPTS_H */
