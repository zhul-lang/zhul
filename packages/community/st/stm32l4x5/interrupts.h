/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：STM32L4x5（74 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC1_2 18
#define ZL_IRQ_ADC3 47
#define ZL_IRQ_COMP 64
#define ZL_IRQ_DFSDM0 61
#define ZL_IRQ_DFSDM1 62
#define ZL_IRQ_DFSDM2 63
#define ZL_IRQ_DFSDM3 42
#define ZL_IRQ_DMA1_Channel1 11
#define ZL_IRQ_DMA1_Channel2 12
#define ZL_IRQ_DMA1_Channel3 13
#define ZL_IRQ_DMA1_Channel4 14
#define ZL_IRQ_DMA1_Channel5 15
#define ZL_IRQ_DMA1_Channel6 16
#define ZL_IRQ_DMA1_Channel7 17
#define ZL_IRQ_DMA2_Channel1 56
#define ZL_IRQ_DMA2_Channel2 57
#define ZL_IRQ_DMA2_Channel3 58
#define ZL_IRQ_DMA2_Channel4 59
#define ZL_IRQ_DMA2_Channel5 60
#define ZL_IRQ_DMA2_Channel6 68
#define ZL_IRQ_DMA2_Channel7 69
#define ZL_IRQ_EXTI0 6
#define ZL_IRQ_EXTI1 7
#define ZL_IRQ_EXTI15_10 40
#define ZL_IRQ_EXTI2 8
#define ZL_IRQ_EXTI3 9
#define ZL_IRQ_EXTI4 10
#define ZL_IRQ_EXTI9_5 23
#define ZL_IRQ_FMC 48
#define ZL_IRQ_FPU 81
#define ZL_IRQ_I2C1_ER 32
#define ZL_IRQ_I2C1_EV 31
#define ZL_IRQ_I2C2_ER 34
#define ZL_IRQ_I2C2_EV 33
#define ZL_IRQ_I2C3_ER 73
#define ZL_IRQ_I2C3_EV 72
#define ZL_IRQ_LCD 78
#define ZL_IRQ_LPTIM1 65
#define ZL_IRQ_LPTIM2 66
#define ZL_IRQ_PVD 1
#define ZL_IRQ_QUADSPI 71
#define ZL_IRQ_RCC 5
#define ZL_IRQ_RNG 79
#define ZL_IRQ_RTC_ALARM 41
#define ZL_IRQ_RTC_WKUP 3
#define ZL_IRQ_SAI1 74
#define ZL_IRQ_SAI2 75
#define ZL_IRQ_SDMMC 49
#define ZL_IRQ_SPI1 35
#define ZL_IRQ_SPI2 36
#define ZL_IRQ_SPI3 51
#define ZL_IRQ_SWPMI1 76
#define ZL_IRQ_TAMP_STAMP 2
#define ZL_IRQ_TIM15 24
#define ZL_IRQ_TIM16 25
#define ZL_IRQ_TIM1_CC 27
#define ZL_IRQ_TIM1_TRG_COM_TIM17 26
#define ZL_IRQ_TIM2 28
#define ZL_IRQ_TIM3 29
#define ZL_IRQ_TIM4 30
#define ZL_IRQ_TIM5 50
#define ZL_IRQ_TIM6_DAC 54
#define ZL_IRQ_TIM7 55
#define ZL_IRQ_TIM8 44
#define ZL_IRQ_TIM8_BRK 43
#define ZL_IRQ_TIM8_CC 46
#define ZL_IRQ_TIM8_TRG_COM 45
#define ZL_IRQ_TSC 77
#define ZL_IRQ_UART4 52
#define ZL_IRQ_UART5 53
#define ZL_IRQ_USART1 37
#define ZL_IRQ_USART2 38
#define ZL_IRQ_USART3 39
#define ZL_IRQ_WWDG 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 81
#define ZL_VECTOR_COUNT 98

#endif /* ZL_CHIP_INTERRUPTS_H */
