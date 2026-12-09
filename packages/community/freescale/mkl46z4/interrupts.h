/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MKL46Z4（31 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 15
#define ZL_IRQ_CMP0 16
#define ZL_IRQ_DAC0 25
#define ZL_IRQ_DMA0 0
#define ZL_IRQ_DMA1 1
#define ZL_IRQ_DMA2 2
#define ZL_IRQ_DMA3 3
#define ZL_IRQ_FTFA 5
#define ZL_IRQ_I2C0 8
#define ZL_IRQ_I2C1 9
#define ZL_IRQ_I2S0 23
#define ZL_IRQ_LCD 29
#define ZL_IRQ_LLWU 7
#define ZL_IRQ_LPTMR0 28
#define ZL_IRQ_LVD_LVW 6
#define ZL_IRQ_MCG 27
#define ZL_IRQ_PIT 22
#define ZL_IRQ_PORTA 30
#define ZL_IRQ_PORTC_PORTD 31
#define ZL_IRQ_RTC 20
#define ZL_IRQ_RTC_Seconds 21
#define ZL_IRQ_SPI0 10
#define ZL_IRQ_SPI1 11
#define ZL_IRQ_TPM0 17
#define ZL_IRQ_TPM1 18
#define ZL_IRQ_TPM2 19
#define ZL_IRQ_TSI0 26
#define ZL_IRQ_UART0 12
#define ZL_IRQ_UART1 13
#define ZL_IRQ_UART2 14
#define ZL_IRQ_USB0 24

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
