/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：STM32U083（32 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC_COMP 12
#define ZL_IRQ_AES_RNG 31
#define ZL_IRQ_DMA1_CHannel1 9
#define ZL_IRQ_DMA1_Channel2_3 10
#define ZL_IRQ_DMA1_Channel4_5_6_7 11
#define ZL_IRQ_EXTI0_1 5
#define ZL_IRQ_EXTI2_3 6
#define ZL_IRQ_EXTI4_15 7
#define ZL_IRQ_FLASH 3
#define ZL_IRQ_I2C1 23
#define ZL_IRQ_I2C2_I2C3_I2C4 24
#define ZL_IRQ_LCD 22
#define ZL_IRQ_PVD_PVM 1
#define ZL_IRQ_RCC_CRS 4
#define ZL_IRQ_RTC_TAMP 2
#define ZL_IRQ_SPI1 25
#define ZL_IRQ_SPI2_SPI3 26
#define ZL_IRQ_TIM15_LPTIM3 19
#define ZL_IRQ_TIM16 20
#define ZL_IRQ_TIM1_BRK_UP_TRG_COM 13
#define ZL_IRQ_TIM1_CC 14
#define ZL_IRQ_TIM2 15
#define ZL_IRQ_TIM3 16
#define ZL_IRQ_TIM6_DAC_LPTIM1 17
#define ZL_IRQ_TIM7_LPTIM2 18
#define ZL_IRQ_TSC 21
#define ZL_IRQ_USART1 27
#define ZL_IRQ_USART2_LPUART2 28
#define ZL_IRQ_USART3_LPUART1 29
#define ZL_IRQ_USART4_LPUART3 30
#define ZL_IRQ_USB 8
#define ZL_IRQ_WWDG 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
