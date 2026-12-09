/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ATSAM3U4E（24 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 27
#define ZL_IRQ_ADC12B 26
#define ZL_IRQ_DMAC 28
#define ZL_IRQ_EFC0 6
#define ZL_IRQ_EFC1 7
#define ZL_IRQ_HSMCI 17
#define ZL_IRQ_PIOA 10
#define ZL_IRQ_PIOB 11
#define ZL_IRQ_PIOC 12
#define ZL_IRQ_PMC 5
#define ZL_IRQ_PWM 25
#define ZL_IRQ_SPI 20
#define ZL_IRQ_SSC 21
#define ZL_IRQ_TC0 22
#define ZL_IRQ_TC1 23
#define ZL_IRQ_TC2 24
#define ZL_IRQ_TWI0 18
#define ZL_IRQ_TWI1 19
#define ZL_IRQ_UART 8
#define ZL_IRQ_UDPHS 29
#define ZL_IRQ_USART0 13
#define ZL_IRQ_USART1 14
#define ZL_IRQ_USART2 15
#define ZL_IRQ_USART3 16

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 29
#define ZL_VECTOR_COUNT 46

#endif /* ZL_CHIP_INTERRUPTS_H */
