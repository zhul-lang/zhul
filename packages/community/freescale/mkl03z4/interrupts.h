/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MKL03Z4（15 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 15
#define ZL_IRQ_CMP0 16
#define ZL_IRQ_FTFA 5
#define ZL_IRQ_I2C0 8
#define ZL_IRQ_LLWU 7
#define ZL_IRQ_LPTMR0 28
#define ZL_IRQ_LPUART0 12
#define ZL_IRQ_PMC 6
#define ZL_IRQ_PORTA 30
#define ZL_IRQ_PORTB 31
#define ZL_IRQ_RTC 20
#define ZL_IRQ_RTC_Seconds 21
#define ZL_IRQ_SPI0 10
#define ZL_IRQ_TPM0 17
#define ZL_IRQ_TPM1 18

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
