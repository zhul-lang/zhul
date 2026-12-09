/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：EFR32FG12P232F1024GL125（40 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACMP0 14
#define ZL_IRQ_ADC0 15
#define ZL_IRQ_CMU 24
#define ZL_IRQ_CRYOTIMER 32
#define ZL_IRQ_CRYPTO0 26
#define ZL_IRQ_CRYPTO1 48
#define ZL_IRQ_CSEN 46
#define ZL_IRQ_EMU 0
#define ZL_IRQ_FPUEH 34
#define ZL_IRQ_GPIO_EVEN 10
#define ZL_IRQ_GPIO_ODD 18
#define ZL_IRQ_I2C0 17
#define ZL_IRQ_I2C1 42
#define ZL_IRQ_IDAC0 16
#define ZL_IRQ_LDMA 9
#define ZL_IRQ_LESENSE 47
#define ZL_IRQ_LETIMER0 27
#define ZL_IRQ_LEUART0 22
#define ZL_IRQ_MSC 25
#define ZL_IRQ_PCNT0 23
#define ZL_IRQ_PCNT1 38
#define ZL_IRQ_PCNT2 39
#define ZL_IRQ_RTCC 30
#define ZL_IRQ_SMU 35
#define ZL_IRQ_TIMER0 11
#define ZL_IRQ_TIMER1 19
#define ZL_IRQ_TRNG0 49
#define ZL_IRQ_USART0_RX 12
#define ZL_IRQ_USART0_TX 13
#define ZL_IRQ_USART1_RX 20
#define ZL_IRQ_USART1_TX 21
#define ZL_IRQ_USART2_RX 40
#define ZL_IRQ_USART2_TX 41
#define ZL_IRQ_USART3_RX 43
#define ZL_IRQ_USART3_TX 44
#define ZL_IRQ_VDAC0 45
#define ZL_IRQ_WDOG0 2
#define ZL_IRQ_WDOG1 3
#define ZL_IRQ_WTIMER0 36
#define ZL_IRQ_WTIMER1 37

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 49
#define ZL_VECTOR_COUNT 66

#endif /* ZL_CHIP_INTERRUPTS_H */
