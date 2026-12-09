/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MKM33ZA5（31 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 16
#define ZL_IRQ_AFE_CH0 21
#define ZL_IRQ_AFE_CH1 22
#define ZL_IRQ_AFE_CH2 23
#define ZL_IRQ_AFE_CH3 24
#define ZL_IRQ_CMP0_CMP1 14
#define ZL_IRQ_DMA0 0
#define ZL_IRQ_DMA1 1
#define ZL_IRQ_DMA2 2
#define ZL_IRQ_DMA3 3
#define ZL_IRQ_EWM 27
#define ZL_IRQ_FTFA 13
#define ZL_IRQ_I2C0_I2C1 26
#define ZL_IRQ_LCD 15
#define ZL_IRQ_LLWU 12
#define ZL_IRQ_LPTMR 30
#define ZL_IRQ_MCG 28
#define ZL_IRQ_PIT0_PIT1 11
#define ZL_IRQ_PMC 6
#define ZL_IRQ_PTx 17
#define ZL_IRQ_RTC 25
#define ZL_IRQ_SPI0 4
#define ZL_IRQ_SPI1 5
#define ZL_IRQ_TMR0 7
#define ZL_IRQ_TMR1 8
#define ZL_IRQ_TMR2 9
#define ZL_IRQ_TMR3 10
#define ZL_IRQ_UART0_UART1 19
#define ZL_IRQ_UART2_UART3 20
#define ZL_IRQ_Watchdog 29
#define ZL_IRQ_XBAR 31

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
