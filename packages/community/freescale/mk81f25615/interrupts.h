/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MK81F25615（73 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 39
#define ZL_IRQ_CMP0 40
#define ZL_IRQ_CMP1 41
#define ZL_IRQ_CMT 45
#define ZL_IRQ_DAC0 56
#define ZL_IRQ_DMA0_DMA16 0
#define ZL_IRQ_DMA10_DMA26 10
#define ZL_IRQ_DMA11_DMA27 11
#define ZL_IRQ_DMA12_DMA28 12
#define ZL_IRQ_DMA13_DMA29 13
#define ZL_IRQ_DMA14_DMA30 14
#define ZL_IRQ_DMA15_DMA31 15
#define ZL_IRQ_DMA1_DMA17 1
#define ZL_IRQ_DMA2_DMA18 2
#define ZL_IRQ_DMA3_DMA19 3
#define ZL_IRQ_DMA4_DMA20 4
#define ZL_IRQ_DMA5_DMA21 5
#define ZL_IRQ_DMA6_DMA22 6
#define ZL_IRQ_DMA7_DMA23 7
#define ZL_IRQ_DMA8_DMA24 8
#define ZL_IRQ_DMA9_DMA25 9
#define ZL_IRQ_DMA_Error 16
#define ZL_IRQ_EMVSIM0 37
#define ZL_IRQ_EMVSIM1 38
#define ZL_IRQ_FLEXIO0 70
#define ZL_IRQ_FTFA 18
#define ZL_IRQ_FTM0 42
#define ZL_IRQ_FTM1 43
#define ZL_IRQ_FTM2 44
#define ZL_IRQ_FTM3 71
#define ZL_IRQ_I2C0 24
#define ZL_IRQ_I2C1 25
#define ZL_IRQ_I2C2 74
#define ZL_IRQ_I2C3 91
#define ZL_IRQ_I2S0_Rx 29
#define ZL_IRQ_I2S0_Tx 28
#define ZL_IRQ_LLWU 21
#define ZL_IRQ_LPTMR0_LPTMR1 58
#define ZL_IRQ_LPUART0 30
#define ZL_IRQ_LPUART1 31
#define ZL_IRQ_LPUART2 32
#define ZL_IRQ_LPUART3 33
#define ZL_IRQ_LPUART4 34
#define ZL_IRQ_LTC0 104
#define ZL_IRQ_LVD_LVW 20
#define ZL_IRQ_MCG 57
#define ZL_IRQ_MCM 17
#define ZL_IRQ_PDB0 52
#define ZL_IRQ_PIT0CH0 48
#define ZL_IRQ_PIT0CH1 49
#define ZL_IRQ_PIT0CH2 50
#define ZL_IRQ_PIT0CH3 51
#define ZL_IRQ_PORTA 59
#define ZL_IRQ_PORTB 60
#define ZL_IRQ_PORTC 61
#define ZL_IRQ_PORTD 62
#define ZL_IRQ_PORTE 63
#define ZL_IRQ_QuadSPI0 100
#define ZL_IRQ_RTC 46
#define ZL_IRQ_RTC_Seconds 47
#define ZL_IRQ_Read_Collision 19
#define ZL_IRQ_SDHC 81
#define ZL_IRQ_SPI0 26
#define ZL_IRQ_SPI1 27
#define ZL_IRQ_SPI2 65
#define ZL_IRQ_TPM1 88
#define ZL_IRQ_TPM2 89
#define ZL_IRQ_TRNG0 23
#define ZL_IRQ_TSI0 87
#define ZL_IRQ_Tamper 55
#define ZL_IRQ_USB0 53
#define ZL_IRQ_USBDCD 54
#define ZL_IRQ_WDOG_EWM 22

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 104
#define ZL_VECTOR_COUNT 121

#endif /* ZL_CHIP_INTERRUPTS_H */
