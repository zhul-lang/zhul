/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：LPC5410x（36 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC_SEQA 26
#define ZL_IRQ_ADC_SEQB 27
#define ZL_IRQ_ADC_THCMP 28
#define ZL_IRQ_BOD 1
#define ZL_IRQ_CT32B0 11
#define ZL_IRQ_CT32B1 12
#define ZL_IRQ_CT32B2 13
#define ZL_IRQ_CT32B3 14
#define ZL_IRQ_CT32B4 15
#define ZL_IRQ_DMA 3
#define ZL_IRQ_GINT0 4
#define ZL_IRQ_GINT1 32
#define ZL_IRQ_I2C0 21
#define ZL_IRQ_I2C1 22
#define ZL_IRQ_I2C2 23
#define ZL_IRQ_MAILBOX 31
#define ZL_IRQ_MRT 10
#define ZL_IRQ_PIN_INT0 5
#define ZL_IRQ_PIN_INT1 6
#define ZL_IRQ_PIN_INT2 7
#define ZL_IRQ_PIN_INT3 8
#define ZL_IRQ_PIN_INT4 33
#define ZL_IRQ_PIN_INT5 34
#define ZL_IRQ_PIN_INT6 35
#define ZL_IRQ_PIN_INT7 36
#define ZL_IRQ_RIT 40
#define ZL_IRQ_RTC 29
#define ZL_IRQ_SCT0 16
#define ZL_IRQ_SPI0 24
#define ZL_IRQ_SPI1 25
#define ZL_IRQ_UART0 17
#define ZL_IRQ_UART1 18
#define ZL_IRQ_UART2 19
#define ZL_IRQ_UART3 20
#define ZL_IRQ_UTICK 9
#define ZL_IRQ_WDT 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 40
#define ZL_VECTOR_COUNT 57

#endif /* ZL_CHIP_INTERRUPTS_H */
