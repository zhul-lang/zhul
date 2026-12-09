/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：STM32F3x4（48 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC1_2 18
#define ZL_IRQ_CAN_RX1 21
#define ZL_IRQ_CAN_SCE 22
#define ZL_IRQ_DMA1_CH1 11
#define ZL_IRQ_DMA1_CH2 12
#define ZL_IRQ_DMA1_CH3 13
#define ZL_IRQ_DMA1_CH4 14
#define ZL_IRQ_DMA1_CH5 15
#define ZL_IRQ_DMA1_CH6 16
#define ZL_IRQ_DMA1_CH7 17
#define ZL_IRQ_EXTI0 6
#define ZL_IRQ_EXTI1 7
#define ZL_IRQ_EXTI15_10 40
#define ZL_IRQ_EXTI2_TSC 8
#define ZL_IRQ_EXTI3 9
#define ZL_IRQ_EXTI4 10
#define ZL_IRQ_EXTI9_5 23
#define ZL_IRQ_FLASH 4
#define ZL_IRQ_FPU 81
#define ZL_IRQ_HRTIM1_FLT 109
#define ZL_IRQ_HRTIM1_MST 103
#define ZL_IRQ_HRTIM1_TIMA 104
#define ZL_IRQ_HRTIM1_TIMC 106
#define ZL_IRQ_HRTIM1_TIMD 107
#define ZL_IRQ_HRTIM_TIMB 105
#define ZL_IRQ_HRTIM_TIME 108
#define ZL_IRQ_I2C1_ER 32
#define ZL_IRQ_I2C1_EV_EXTI23 31
#define ZL_IRQ_PVD 1
#define ZL_IRQ_RCC 5
#define ZL_IRQ_RTCAlarm 41
#define ZL_IRQ_RTC_WKUP 3
#define ZL_IRQ_SPI1 35
#define ZL_IRQ_TAMP_STAMP 2
#define ZL_IRQ_TIM1_BRK_TIM15 24
#define ZL_IRQ_TIM1_CC 27
#define ZL_IRQ_TIM1_TRG_COM_TIM17 26
#define ZL_IRQ_TIM1_UP_TIM16 25
#define ZL_IRQ_TIM2 28
#define ZL_IRQ_TIM3_IRQ 29
#define ZL_IRQ_TIM6_DAC1 54
#define ZL_IRQ_TIM7_DAC2 55
#define ZL_IRQ_USART1_EXTI25 37
#define ZL_IRQ_USART2_EXTI26 38
#define ZL_IRQ_USART3_EXTI28 39
#define ZL_IRQ_USB_HP_CAN_TX 19
#define ZL_IRQ_USB_LP_CAN_RX0 20
#define ZL_IRQ_WWDG 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 109
#define ZL_VECTOR_COUNT 126

#endif /* ZL_CHIP_INTERRUPTS_H */
