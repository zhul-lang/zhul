/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：LPC11Axx（32 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 24
#define ZL_IRQ_BOD 26
#define ZL_IRQ_CMP 10
#define ZL_IRQ_CT16B0 16
#define ZL_IRQ_CT16B1 17
#define ZL_IRQ_CT32B0 18
#define ZL_IRQ_CT32B1 19
#define ZL_IRQ_DAC 11
#define ZL_IRQ_FMC 27
#define ZL_IRQ_GINT0 8
#define ZL_IRQ_GINT1 9
#define ZL_IRQ_I2C 15
#define ZL_IRQ_PIN_INT0 0
#define ZL_IRQ_PIN_INT1 1
#define ZL_IRQ_PIN_INT2 2
#define ZL_IRQ_PIN_INT3 3
#define ZL_IRQ_PIN_INT4 4
#define ZL_IRQ_PIN_INT5 5
#define ZL_IRQ_PIN_INT6 6
#define ZL_IRQ_PIN_INT7 7
#define ZL_IRQ_RESERVED0 12
#define ZL_IRQ_RESERVED1 13
#define ZL_IRQ_RESERVED2 22
#define ZL_IRQ_RESERVED3 23
#define ZL_IRQ_RESERVED4 28
#define ZL_IRQ_RESERVED5 29
#define ZL_IRQ_RESERVED6 30
#define ZL_IRQ_RESERVED7 31
#define ZL_IRQ_SSP0 20
#define ZL_IRQ_SSP1 14
#define ZL_IRQ_USART 21
#define ZL_IRQ_WDT 25

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
