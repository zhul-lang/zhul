/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MKL81Z7（50 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 25
#define ZL_IRQ_CMP0 48
#define ZL_IRQ_DAC0 45
#define ZL_IRQ_DMA0_DMA4 0
#define ZL_IRQ_DMA1_DMA5 1
#define ZL_IRQ_DMA2_DMA6 2
#define ZL_IRQ_DMA3_DMA7 3
#define ZL_IRQ_DMA4 56
#define ZL_IRQ_DMA5 57
#define ZL_IRQ_DMA6 58
#define ZL_IRQ_DMA7 59
#define ZL_IRQ_DMA_Error 4
#define ZL_IRQ_EMVSIM0 11
#define ZL_IRQ_EMVSIM1 38
#define ZL_IRQ_FLEXIO0 5
#define ZL_IRQ_FTFA 42
#define ZL_IRQ_I2C0 14
#define ZL_IRQ_I2C1 39
#define ZL_IRQ_INTMUX0_0 28
#define ZL_IRQ_INTMUX0_1 29
#define ZL_IRQ_INTMUX0_2 30
#define ZL_IRQ_INTMUX0_3 31
#define ZL_IRQ_LLWU 22
#define ZL_IRQ_LPTMR0 26
#define ZL_IRQ_LPTMR1 32
#define ZL_IRQ_LPUART0 12
#define ZL_IRQ_LPUART1 13
#define ZL_IRQ_LPUART2 37
#define ZL_IRQ_LTC0 23
#define ZL_IRQ_MCG 43
#define ZL_IRQ_PIT0 9
#define ZL_IRQ_PMC 41
#define ZL_IRQ_PORTA 17
#define ZL_IRQ_PORTB 18
#define ZL_IRQ_PORTC 19
#define ZL_IRQ_PORTD 20
#define ZL_IRQ_PORTE 21
#define ZL_IRQ_QSPI0 15
#define ZL_IRQ_RTC_Alarm 50
#define ZL_IRQ_RTC_Seconds 27
#define ZL_IRQ_SPI0 10
#define ZL_IRQ_SPI1 36
#define ZL_IRQ_TPM0 6
#define ZL_IRQ_TPM1 7
#define ZL_IRQ_TPM2 8
#define ZL_IRQ_TRNG0 46
#define ZL_IRQ_TSI0 40
#define ZL_IRQ_Tamper 16
#define ZL_IRQ_USB0 24
#define ZL_IRQ_WDOG_EWM 44

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 59
#define ZL_VECTOR_COUNT 76

#endif /* ZL_CHIP_INTERRUPTS_H */
