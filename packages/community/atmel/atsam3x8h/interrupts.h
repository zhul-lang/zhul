/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ATSAM3X8H（39 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 37
#define ZL_IRQ_CAN0 43
#define ZL_IRQ_CAN1 44
#define ZL_IRQ_DACC 38
#define ZL_IRQ_DMAC 39
#define ZL_IRQ_EFC0 6
#define ZL_IRQ_EFC1 7
#define ZL_IRQ_EMAC 42
#define ZL_IRQ_HSMCI 21
#define ZL_IRQ_PIOA 11
#define ZL_IRQ_PIOB 12
#define ZL_IRQ_PIOC 13
#define ZL_IRQ_PIOD 14
#define ZL_IRQ_PIOE 15
#define ZL_IRQ_PIOF 16
#define ZL_IRQ_PMC 5
#define ZL_IRQ_PWM 36
#define ZL_IRQ_SDRAMC 10
#define ZL_IRQ_SPI0 24
#define ZL_IRQ_SPI1 25
#define ZL_IRQ_SSC 26
#define ZL_IRQ_TC0 27
#define ZL_IRQ_TC1 28
#define ZL_IRQ_TC2 29
#define ZL_IRQ_TC3 30
#define ZL_IRQ_TC4 31
#define ZL_IRQ_TC5 32
#define ZL_IRQ_TC6 33
#define ZL_IRQ_TC7 34
#define ZL_IRQ_TC8 35
#define ZL_IRQ_TRNG 41
#define ZL_IRQ_TWI0 22
#define ZL_IRQ_TWI1 23
#define ZL_IRQ_UART 8
#define ZL_IRQ_UOTGHS 40
#define ZL_IRQ_USART0 17
#define ZL_IRQ_USART1 18
#define ZL_IRQ_USART2 19
#define ZL_IRQ_USART3 20

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 44
#define ZL_VECTOR_COUNT 61

#endif /* ZL_CHIP_INTERRUPTS_H */
