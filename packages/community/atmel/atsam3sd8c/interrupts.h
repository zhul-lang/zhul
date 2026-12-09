/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ATSAM3SD8C（27 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACC 33
#define ZL_IRQ_ADC 29
#define ZL_IRQ_CRCCU 32
#define ZL_IRQ_DACC 30
#define ZL_IRQ_EFC 6
#define ZL_IRQ_HSMCI 18
#define ZL_IRQ_PIOA 11
#define ZL_IRQ_PIOB 12
#define ZL_IRQ_PIOC 13
#define ZL_IRQ_PMC 5
#define ZL_IRQ_PWM 31
#define ZL_IRQ_SPI 21
#define ZL_IRQ_SSC 22
#define ZL_IRQ_TC0 23
#define ZL_IRQ_TC1 24
#define ZL_IRQ_TC2 25
#define ZL_IRQ_TC3 26
#define ZL_IRQ_TC4 27
#define ZL_IRQ_TC5 28
#define ZL_IRQ_TWI0 19
#define ZL_IRQ_TWI1 20
#define ZL_IRQ_UART0 8
#define ZL_IRQ_UART1 9
#define ZL_IRQ_UDP 34
#define ZL_IRQ_USART0 14
#define ZL_IRQ_USART1 15
#define ZL_IRQ_USART2 16

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 34
#define ZL_VECTOR_COUNT 51

#endif /* ZL_CHIP_INTERRUPTS_H */
