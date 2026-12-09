/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：CH32V00xxx（23 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 29
#define ZL_IRQ_AWU 21
#define ZL_IRQ_DMA1_Channel1 22
#define ZL_IRQ_DMA1_Channel2 23
#define ZL_IRQ_DMA1_Channel3 24
#define ZL_IRQ_DMA1_Channel4 25
#define ZL_IRQ_DMA1_Channel5 26
#define ZL_IRQ_DMA1_Channel6 27
#define ZL_IRQ_DMA1_Channel7 28
#define ZL_IRQ_EXTI7_0 20
#define ZL_IRQ_FLASH 18
#define ZL_IRQ_I2C1_ER 31
#define ZL_IRQ_I2C1_EV 30
#define ZL_IRQ_PVD 17
#define ZL_IRQ_RCC 19
#define ZL_IRQ_SPI1 33
#define ZL_IRQ_TIM1_BRK 34
#define ZL_IRQ_TIM1_CC 37
#define ZL_IRQ_TIM1_TRG_COM 36
#define ZL_IRQ_TIM1_UP 35
#define ZL_IRQ_TIM2 38
#define ZL_IRQ_USART1 32
#define ZL_IRQ_WWDG 16

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 38
#define ZL_VECTOR_COUNT 55

#endif /* ZL_CHIP_INTERRUPTS_H */
