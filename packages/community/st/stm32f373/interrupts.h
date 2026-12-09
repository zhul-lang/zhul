/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：STM32F373（64 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC1 18
#define ZL_IRQ_CAN_RXD 20
#define ZL_IRQ_CAN_RXI 21
#define ZL_IRQ_CAN_SCE 22
#define ZL_IRQ_CAN_TX 19
#define ZL_IRQ_CEC 42
#define ZL_IRQ_COMP1_2 64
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
#define ZL_IRQ_EXTI2_TS 8
#define ZL_IRQ_EXTI3 9
#define ZL_IRQ_EXTI4 10
#define ZL_IRQ_EXTI5_9 23
#define ZL_IRQ_FLASH 4
#define ZL_IRQ_FPU 81
#define ZL_IRQ_I2C1_ER 32
#define ZL_IRQ_I2C1_EV 31
#define ZL_IRQ_I2C2_ER 34
#define ZL_IRQ_I2C2_EV 33
#define ZL_IRQ_PVD 1
#define ZL_IRQ_RCC 5
#define ZL_IRQ_RTC_ALARM 41
#define ZL_IRQ_RTC_WKUP 3
#define ZL_IRQ_SDADC1 61
#define ZL_IRQ_SDADC2 62
#define ZL_IRQ_SDADC3 63
#define ZL_IRQ_SPI1 35
#define ZL_IRQ_SPI2 36
#define ZL_IRQ_SPI3 51
#define ZL_IRQ_TAMP 2
#define ZL_IRQ_TIM12 43
#define ZL_IRQ_TIM13 44
#define ZL_IRQ_TIM14 45
#define ZL_IRQ_TIM15 24
#define ZL_IRQ_TIM16 25
#define ZL_IRQ_TIM17 26
#define ZL_IRQ_TIM18_DAC 27
#define ZL_IRQ_TIM19 78
#define ZL_IRQ_TIM2 28
#define ZL_IRQ_TIM3 29
#define ZL_IRQ_TIM4 30
#define ZL_IRQ_TIM5 50
#define ZL_IRQ_TIM6_DAC1 54
#define ZL_IRQ_TIM7 55
#define ZL_IRQ_USART1 37
#define ZL_IRQ_USART2 38
#define ZL_IRQ_USART3 39
#define ZL_IRQ_USB_HP 74
#define ZL_IRQ_USB_LP 75
#define ZL_IRQ_USB_WAKEUP 76
#define ZL_IRQ_WWDG 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 81
#define ZL_VECTOR_COUNT 98

#endif /* ZL_CHIP_INTERRUPTS_H */
