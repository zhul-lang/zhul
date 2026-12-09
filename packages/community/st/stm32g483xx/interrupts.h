/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：STM32G483xx（94 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC1_2 18
#define ZL_IRQ_ADC3 47
#define ZL_IRQ_ADC4 61
#define ZL_IRQ_ADC5 62
#define ZL_IRQ_AES 85
#define ZL_IRQ_COMP1_2_3 64
#define ZL_IRQ_COMP4_5_6 65
#define ZL_IRQ_COMP7 66
#define ZL_IRQ_CRS 75
#define ZL_IRQ_Cordic 100
#define ZL_IRQ_DMA1_CH1 11
#define ZL_IRQ_DMA1_CH2 12
#define ZL_IRQ_DMA1_CH3 13
#define ZL_IRQ_DMA1_CH4 14
#define ZL_IRQ_DMA1_CH5 15
#define ZL_IRQ_DMA1_CH6 16
#define ZL_IRQ_DMA1_CH7 17
#define ZL_IRQ_DMA1_CH8 96
#define ZL_IRQ_DMA2_CH1 56
#define ZL_IRQ_DMA2_CH2 57
#define ZL_IRQ_DMA2_CH3 58
#define ZL_IRQ_DMA2_CH4 59
#define ZL_IRQ_DMA2_CH5 60
#define ZL_IRQ_DMA2_CH6 97
#define ZL_IRQ_DMA2_CH7 98
#define ZL_IRQ_DMA2_CH8 99
#define ZL_IRQ_DMAMUX_OVR 94
#define ZL_IRQ_EXTI0 6
#define ZL_IRQ_EXTI1 7
#define ZL_IRQ_EXTI15_10 40
#define ZL_IRQ_EXTI2 8
#define ZL_IRQ_EXTI3 9
#define ZL_IRQ_EXTI4 10
#define ZL_IRQ_EXTI9_5 23
#define ZL_IRQ_FDCAN1_IT0 21
#define ZL_IRQ_FDCAN1_IT1 22
#define ZL_IRQ_FDCAN2_IT0 86
#define ZL_IRQ_FDCAN2_IT1 87
#define ZL_IRQ_FDCAN3_IT0 88
#define ZL_IRQ_FDCAN3_IT1 89
#define ZL_IRQ_FLASH 4
#define ZL_IRQ_FMAC 101
#define ZL_IRQ_FMC 48
#define ZL_IRQ_FPU 81
#define ZL_IRQ_I2C1_ER 32
#define ZL_IRQ_I2C1_EV 31
#define ZL_IRQ_I2C2_ER 34
#define ZL_IRQ_I2C2_EV 33
#define ZL_IRQ_I2C3_ER 93
#define ZL_IRQ_I2C3_EV 92
#define ZL_IRQ_I2C4_ER 83
#define ZL_IRQ_I2C4_EV 82
#define ZL_IRQ_LPTIM1 49
#define ZL_IRQ_LPUART 91
#define ZL_IRQ_PVD_PVM 1
#define ZL_IRQ_QUADSPI 95
#define ZL_IRQ_RCC 5
#define ZL_IRQ_RNG 90
#define ZL_IRQ_RTC_ALARM 41
#define ZL_IRQ_RTC_TAMP_CSS_LSE 2
#define ZL_IRQ_RTC_WKUP 3
#define ZL_IRQ_SAI 76
#define ZL_IRQ_SPI1 35
#define ZL_IRQ_SPI2 36
#define ZL_IRQ_SPI3 51
#define ZL_IRQ_SPI4 84
#define ZL_IRQ_TIM1_BRK_TIM15 24
#define ZL_IRQ_TIM1_CC 27
#define ZL_IRQ_TIM1_TRG_COM 26
#define ZL_IRQ_TIM1_UP_TIM16 25
#define ZL_IRQ_TIM2 28
#define ZL_IRQ_TIM20_BRK 77
#define ZL_IRQ_TIM20_CC 80
#define ZL_IRQ_TIM20_TRG_COM 79
#define ZL_IRQ_TIM20_UP 78
#define ZL_IRQ_TIM3 29
#define ZL_IRQ_TIM4 30
#define ZL_IRQ_TIM5 50
#define ZL_IRQ_TIM6_DACUNDER 54
#define ZL_IRQ_TIM7 55
#define ZL_IRQ_TIM8_BRK 43
#define ZL_IRQ_TIM8_CC 46
#define ZL_IRQ_TIM8_TRG_COM 45
#define ZL_IRQ_TIM8_UP 44
#define ZL_IRQ_UART4 52
#define ZL_IRQ_UART5 53
#define ZL_IRQ_UCPD1 63
#define ZL_IRQ_USART1 37
#define ZL_IRQ_USART2 38
#define ZL_IRQ_USART3 39
#define ZL_IRQ_USBWakeUP 42
#define ZL_IRQ_USB_HP 19
#define ZL_IRQ_USB_LP 20
#define ZL_IRQ_WWDG 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 101
#define ZL_VECTOR_COUNT 118

#endif /* ZL_CHIP_INTERRUPTS_H */
