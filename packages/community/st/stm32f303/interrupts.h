/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：STM32F303（74 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC1_2 18
#define ZL_IRQ_ADC3 47
#define ZL_IRQ_ADC4 61
#define ZL_IRQ_CAN_RX1 21
#define ZL_IRQ_CAN_SCE 22
#define ZL_IRQ_COMP123 64
#define ZL_IRQ_COMP456 65
#define ZL_IRQ_COMP7 66
#define ZL_IRQ_DMA1_CH1 11
#define ZL_IRQ_DMA1_CH2 12
#define ZL_IRQ_DMA1_CH3 13
#define ZL_IRQ_DMA1_CH4 14
#define ZL_IRQ_DMA1_CH5 15
#define ZL_IRQ_DMA1_CH6 16
#define ZL_IRQ_DMA1_CH7 17
#define ZL_IRQ_DMA2_CH1 56
#define ZL_IRQ_DMA2_CH2 57
#define ZL_IRQ_DMA2_CH3 58
#define ZL_IRQ_DMA2_CH4 59
#define ZL_IRQ_DMA2_CH5 60
#define ZL_IRQ_EXTI0 6
#define ZL_IRQ_EXTI1 7
#define ZL_IRQ_EXTI15_10 40
#define ZL_IRQ_EXTI2_TSC 8
#define ZL_IRQ_EXTI3 9
#define ZL_IRQ_EXTI4 10
#define ZL_IRQ_EXTI9_5 23
#define ZL_IRQ_FLASH 4
#define ZL_IRQ_FMC 48
#define ZL_IRQ_FPU 81
#define ZL_IRQ_I2C1_ER 32
#define ZL_IRQ_I2C1_EV_EXTI23 31
#define ZL_IRQ_I2C2_ER 34
#define ZL_IRQ_I2C2_EV_EXTI24 33
#define ZL_IRQ_I2C3_ER 73
#define ZL_IRQ_I2C3_EV 72
#define ZL_IRQ_PVD 1
#define ZL_IRQ_RCC 5
#define ZL_IRQ_RTCAlarm 41
#define ZL_IRQ_RTC_WKUP 3
#define ZL_IRQ_SPI1 35
#define ZL_IRQ_SPI2 36
#define ZL_IRQ_SPI3 51
#define ZL_IRQ_SPI4 84
#define ZL_IRQ_TAMP_STAMP 2
#define ZL_IRQ_TIM1_BRK_TIM15 24
#define ZL_IRQ_TIM1_CC 27
#define ZL_IRQ_TIM1_TRG_COM_TIM17 26
#define ZL_IRQ_TIM1_UP_TIM16 25
#define ZL_IRQ_TIM2 28
#define ZL_IRQ_TIM20_BRK 77
#define ZL_IRQ_TIM20_CC 80
#define ZL_IRQ_TIM20_TRG_COM 79
#define ZL_IRQ_TIM20_UP 78
#define ZL_IRQ_TIM3 29
#define ZL_IRQ_TIM4 30
#define ZL_IRQ_TIM6_DACUNDER 54
#define ZL_IRQ_TIM7 55
#define ZL_IRQ_TIM8_BRK 43
#define ZL_IRQ_TIM8_CC 46
#define ZL_IRQ_TIM8_TRG_COM 45
#define ZL_IRQ_TIM8_UP 44
#define ZL_IRQ_UART4_EXTI34 52
#define ZL_IRQ_UART5_EXTI35 53
#define ZL_IRQ_USART1_EXTI25 37
#define ZL_IRQ_USART2_EXTI26 38
#define ZL_IRQ_USART3_EXTI28 39
#define ZL_IRQ_USB_HP 74
#define ZL_IRQ_USB_HP_CAN_TX 19
#define ZL_IRQ_USB_LP 75
#define ZL_IRQ_USB_LP_CAN_RX0 20
#define ZL_IRQ_USB_WKUP 42
#define ZL_IRQ_USB_WKUP_EXTI 76
#define ZL_IRQ_WWDG 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 84
#define ZL_VECTOR_COUNT 101

#endif /* ZL_CHIP_INTERRUPTS_H */
