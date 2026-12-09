/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：EFM32GG11B840F1024GQ100（68 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACMP0 8
#define ZL_IRQ_ACMP2 55
#define ZL_IRQ_ADC0 9
#define ZL_IRQ_ADC1 56
#define ZL_IRQ_CAN0 60
#define ZL_IRQ_CAN1 61
#define ZL_IRQ_CMU 32
#define ZL_IRQ_CRYOTIMER 35
#define ZL_IRQ_CRYPTO0 34
#define ZL_IRQ_CSEN 52
#define ZL_IRQ_EBI 54
#define ZL_IRQ_EMU 0
#define ZL_IRQ_ETH 59
#define ZL_IRQ_FPUEH 36
#define ZL_IRQ_GPIO_EVEN 3
#define ZL_IRQ_GPIO_ODD 13
#define ZL_IRQ_I2C0 11
#define ZL_IRQ_I2C1 12
#define ZL_IRQ_I2C2 45
#define ZL_IRQ_IDAC0 10
#define ZL_IRQ_LCD 57
#define ZL_IRQ_LDMA 2
#define ZL_IRQ_LESENSE 53
#define ZL_IRQ_LETIMER0 27
#define ZL_IRQ_LETIMER1 65
#define ZL_IRQ_LEUART0 25
#define ZL_IRQ_LEUART1 26
#define ZL_IRQ_MSC 33
#define ZL_IRQ_PCNT0 28
#define ZL_IRQ_PCNT1 29
#define ZL_IRQ_PCNT2 30
#define ZL_IRQ_QSPI0 67
#define ZL_IRQ_RTC 63
#define ZL_IRQ_RTCC 31
#define ZL_IRQ_SDIO 58
#define ZL_IRQ_SMU 4
#define ZL_IRQ_TIMER0 5
#define ZL_IRQ_TIMER1 14
#define ZL_IRQ_TIMER2 15
#define ZL_IRQ_TIMER3 16
#define ZL_IRQ_TIMER4 47
#define ZL_IRQ_TIMER5 48
#define ZL_IRQ_TIMER6 49
#define ZL_IRQ_TRNG0 66
#define ZL_IRQ_UART0_RX 21
#define ZL_IRQ_UART0_TX 22
#define ZL_IRQ_UART1_RX 23
#define ZL_IRQ_UART1_TX 24
#define ZL_IRQ_USART0_RX 6
#define ZL_IRQ_USART0_TX 7
#define ZL_IRQ_USART1_RX 17
#define ZL_IRQ_USART1_TX 18
#define ZL_IRQ_USART2_RX 19
#define ZL_IRQ_USART2_TX 20
#define ZL_IRQ_USART3_RX 37
#define ZL_IRQ_USART3_TX 38
#define ZL_IRQ_USART4_RX 39
#define ZL_IRQ_USART4_TX 40
#define ZL_IRQ_USART5_RX 50
#define ZL_IRQ_USART5_TX 51
#define ZL_IRQ_USB 62
#define ZL_IRQ_VDAC0 46
#define ZL_IRQ_WDOG0 1
#define ZL_IRQ_WDOG1 64
#define ZL_IRQ_WTIMER0 41
#define ZL_IRQ_WTIMER1 42
#define ZL_IRQ_WTIMER2 43
#define ZL_IRQ_WTIMER3 44

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 67
#define ZL_VECTOR_COUNT 84

#endif /* ZL_CHIP_INTERRUPTS_H */
