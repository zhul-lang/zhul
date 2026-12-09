/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：EFM32TG11B320F128GQ64（32 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACMP0 7
#define ZL_IRQ_ADC0 8
#define ZL_IRQ_CAN0 31
#define ZL_IRQ_CMU 20
#define ZL_IRQ_CRYOTIMER 23
#define ZL_IRQ_CRYPTO0 22
#define ZL_IRQ_CSEN 28
#define ZL_IRQ_EMU 0
#define ZL_IRQ_GPIO_EVEN 3
#define ZL_IRQ_GPIO_ODD 11
#define ZL_IRQ_I2C0 9
#define ZL_IRQ_I2C1 10
#define ZL_IRQ_LCD 30
#define ZL_IRQ_LDMA 2
#define ZL_IRQ_LESENSE 29
#define ZL_IRQ_LETIMER0 17
#define ZL_IRQ_LEUART0 16
#define ZL_IRQ_MSC 21
#define ZL_IRQ_PCNT0 18
#define ZL_IRQ_RTCC 19
#define ZL_IRQ_SMU 4
#define ZL_IRQ_TIMER0 5
#define ZL_IRQ_TIMER1 12
#define ZL_IRQ_UART0 15
#define ZL_IRQ_USART0 6
#define ZL_IRQ_USART1 13
#define ZL_IRQ_USART2 14
#define ZL_IRQ_USART3 24
#define ZL_IRQ_VDAC0 27
#define ZL_IRQ_WDOG0 1
#define ZL_IRQ_WTIMER0 25
#define ZL_IRQ_WTIMER1 26

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
