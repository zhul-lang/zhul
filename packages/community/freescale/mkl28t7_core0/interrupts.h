/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MKL28T7_CORE0（55 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 25
#define ZL_IRQ_CMP0 48
#define ZL_IRQ_CMP1 49
#define ZL_IRQ_CTI0_DMA0_Error 4
#define ZL_IRQ_DAC0 45
#define ZL_IRQ_DMA0_04 0
#define ZL_IRQ_DMA0_15 1
#define ZL_IRQ_DMA0_26 2
#define ZL_IRQ_DMA0_37 3
#define ZL_IRQ_DMA1_04 56
#define ZL_IRQ_DMA1_15 57
#define ZL_IRQ_DMA1_26 58
#define ZL_IRQ_DMA1_37 59
#define ZL_IRQ_DMA1_Error 60
#define ZL_IRQ_EMVSIM0 38
#define ZL_IRQ_FLEXIO0 5
#define ZL_IRQ_FTFA 42
#define ZL_IRQ_I2S0 23
#define ZL_IRQ_INTMUX0_0 28
#define ZL_IRQ_INTMUX0_1 29
#define ZL_IRQ_INTMUX0_2 30
#define ZL_IRQ_INTMUX0_3 31
#define ZL_IRQ_LLWU0 22
#define ZL_IRQ_LPI2C0 14
#define ZL_IRQ_LPI2C1 15
#define ZL_IRQ_LPI2C2 39
#define ZL_IRQ_LPIT0 9
#define ZL_IRQ_LPIT1 33
#define ZL_IRQ_LPSPI0 10
#define ZL_IRQ_LPSPI1 11
#define ZL_IRQ_LPSPI2 36
#define ZL_IRQ_LPTMR0 26
#define ZL_IRQ_LPTMR1 32
#define ZL_IRQ_LPUART0 12
#define ZL_IRQ_LPUART1 13
#define ZL_IRQ_LPUART2 37
#define ZL_IRQ_MU0_A 16
#define ZL_IRQ_PMC 41
#define ZL_IRQ_PORTA 17
#define ZL_IRQ_PORTB 18
#define ZL_IRQ_PORTC 19
#define ZL_IRQ_PORTD 20
#define ZL_IRQ_PORTE 21
#define ZL_IRQ_PORTM 51
#define ZL_IRQ_RCM 47
#define ZL_IRQ_RTC 50
#define ZL_IRQ_RTC_Seconds 27
#define ZL_IRQ_SCG 43
#define ZL_IRQ_TPM0 6
#define ZL_IRQ_TPM1 7
#define ZL_IRQ_TPM2 8
#define ZL_IRQ_TRNG 46
#define ZL_IRQ_TSI0 40
#define ZL_IRQ_USB0 24
#define ZL_IRQ_WDOG0 44

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 60
#define ZL_VECTOR_COUNT 77

#endif /* ZL_CHIP_INTERRUPTS_H */
