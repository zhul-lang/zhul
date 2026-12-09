/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：STM32F3x8（73 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC1_IRQ 18
#define ZL_IRQ_ADC3 47
#define ZL_IRQ_ADC_SD1_IRQ 61
#define ZL_IRQ_ADC_SD2_IRQ 62
#define ZL_IRQ_ADC_SD3_IRQ 63
#define ZL_IRQ_CAN_RXD_IRQ 20
#define ZL_IRQ_CAN_RXI_IRQ 21
#define ZL_IRQ_CAN_SCE_IRQ 22
#define ZL_IRQ_CAN_TX_IRQ 19
#define ZL_IRQ_COMP7 66
#define ZL_IRQ_DMA1_CH1_IRQ 11
#define ZL_IRQ_DMA1_CH2_IRQ 12
#define ZL_IRQ_DMA1_CH3_IRQ 13
#define ZL_IRQ_DMA1_CH4_IRQ 14
#define ZL_IRQ_DMA1_CH5_IRQ 15
#define ZL_IRQ_DMA1_CH6_IRQ 16
#define ZL_IRQ_DMA1_CH7_IRQ 17
#define ZL_IRQ_DMA2_Channel1 56
#define ZL_IRQ_DMA2_Channel2 57
#define ZL_IRQ_DMA2_Channel3 58
#define ZL_IRQ_DMA2_Channel4 59
#define ZL_IRQ_DMA2_Channel5 60
#define ZL_IRQ_EXTI0 6
#define ZL_IRQ_EXTI1 7
#define ZL_IRQ_EXTI15_10_IRQ 40
#define ZL_IRQ_EXTI2_TSC 8
#define ZL_IRQ_EXTI3 9
#define ZL_IRQ_EXTI4 10
#define ZL_IRQ_EXTI9_5 23
#define ZL_IRQ_FLASH_IRQ 4
#define ZL_IRQ_FMC 48
#define ZL_IRQ_FPU 81
#define ZL_IRQ_I2C1_ER_IRQ 32
#define ZL_IRQ_I2C1_EV_IRQ 31
#define ZL_IRQ_I2C2_ER_IRQ 34
#define ZL_IRQ_I2C2_EV_IRQ 33
#define ZL_IRQ_I2C3_ER 73
#define ZL_IRQ_I2C3_EV 72
#define ZL_IRQ_PVD_IRQ 1
#define ZL_IRQ_RCC_IRQ 5
#define ZL_IRQ_RTC_ALARM_IT_IRQ 41
#define ZL_IRQ_RTC_WKUP 3
#define ZL_IRQ_SPI1_IRQ 35
#define ZL_IRQ_SPI2_IRQ 36
#define ZL_IRQ_SPI3_IRQ 51
#define ZL_IRQ_TAMP_STAMP 2
#define ZL_IRQ_TIM12_IRQ 43
#define ZL_IRQ_TIM13_IRQ 44
#define ZL_IRQ_TIM14_IRQ 45
#define ZL_IRQ_TIM15_IRQ 24
#define ZL_IRQ_TIM16_IRQ 25
#define ZL_IRQ_TIM17_IRQ 26
#define ZL_IRQ_TIM18_DAC3_IRQ 27
#define ZL_IRQ_TIM19_IRQ 78
#define ZL_IRQ_TIM20_BRK 77
#define ZL_IRQ_TIM20_CC 80
#define ZL_IRQ_TIM20_TRG_COM 79
#define ZL_IRQ_TIM2_IRQ 28
#define ZL_IRQ_TIM3_IRQ 29
#define ZL_IRQ_TIM4_IRQ 30
#define ZL_IRQ_TIM5_IRQ 50
#define ZL_IRQ_TIM6_DAC1 54
#define ZL_IRQ_TIM7_IRQ 55
#define ZL_IRQ_TIM8_CC 46
#define ZL_IRQ_UART4_EXTI34 52
#define ZL_IRQ_UART5_EXTI35 53
#define ZL_IRQ_USART1_IRQ 37
#define ZL_IRQ_USART2_IRQ 38
#define ZL_IRQ_USART3_IRQ 39
#define ZL_IRQ_USB_HP_IRQ 74
#define ZL_IRQ_USB_LP_IRQ 75
#define ZL_IRQ_USB_WAKEUP_IRQ 76
#define ZL_IRQ_WWDG_IRQ 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 81
#define ZL_VECTOR_COUNT 98

#endif /* ZL_CHIP_INTERRUPTS_H */
