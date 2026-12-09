/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：AT32F425xx_v2（37 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACC 8
#define ZL_IRQ_ADC1 12
#define ZL_IRQ_CAN1 30
#define ZL_IRQ_CRM 4
#define ZL_IRQ_DMA1_Channel1 9
#define ZL_IRQ_DMA1_Channel3_2 10
#define ZL_IRQ_DMA1_Channel7_4 11
#define ZL_IRQ_ERTC 2
#define ZL_IRQ_EXTINT15_4 7
#define ZL_IRQ_EXTINT1_0 5
#define ZL_IRQ_EXTINT3_2 6
#define ZL_IRQ_FLASH 3
#define ZL_IRQ_I2C1_ERR 32
#define ZL_IRQ_I2C1_EVT 23
#define ZL_IRQ_I2C2_ERR 34
#define ZL_IRQ_I2C2_EVT 24
#define ZL_IRQ_OTGFS 31
#define ZL_IRQ_OTGFS1 67
#define ZL_IRQ_PVM 1
#define ZL_IRQ_SPI1 25
#define ZL_IRQ_SPI2 26
#define ZL_IRQ_SPI3 33
#define ZL_IRQ_TMR13 35
#define ZL_IRQ_TMR14 19
#define ZL_IRQ_TMR15 20
#define ZL_IRQ_TMR16 21
#define ZL_IRQ_TMR17 22
#define ZL_IRQ_TMR1_BRK_OVF_TRG_HALL 13
#define ZL_IRQ_TMR1_CH 14
#define ZL_IRQ_TMR2 15
#define ZL_IRQ_TMR3 16
#define ZL_IRQ_TMR6 17
#define ZL_IRQ_TMR7 18
#define ZL_IRQ_USART1 27
#define ZL_IRQ_USART2 28
#define ZL_IRQ_USART4_3 29
#define ZL_IRQ_WWDT 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 67
#define ZL_VECTOR_COUNT 84

#endif /* ZL_CHIP_INTERRUPTS_H */
