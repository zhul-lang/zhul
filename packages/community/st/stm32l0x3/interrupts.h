/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：STM32L0x3（30 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC_COMP 12
#define ZL_IRQ_AES_RNG_LPUART1 29
#define ZL_IRQ_DMA1_Channel1 9
#define ZL_IRQ_DMA1_Channel2_3 10
#define ZL_IRQ_DMA1_Channel4_7 11
#define ZL_IRQ_EXTI0_1 5
#define ZL_IRQ_EXTI2_3 6
#define ZL_IRQ_EXTI4_15 7
#define ZL_IRQ_I2C1 23
#define ZL_IRQ_I2C2 24
#define ZL_IRQ_I2C3 21
#define ZL_IRQ_LCD 30
#define ZL_IRQ_LPTIM1 13
#define ZL_IRQ_PVD 1
#define ZL_IRQ_RCC 4
#define ZL_IRQ_RTC 2
#define ZL_IRQ_SPI1 25
#define ZL_IRQ_SPI2 26
#define ZL_IRQ_TIM2 15
#define ZL_IRQ_TIM21 20
#define ZL_IRQ_TIM22 22
#define ZL_IRQ_TIM3 16
#define ZL_IRQ_TIM6_DAC 17
#define ZL_IRQ_TIM7 18
#define ZL_IRQ_TSC 8
#define ZL_IRQ_USART1 27
#define ZL_IRQ_USART2 28
#define ZL_IRQ_USART4_USART5 14
#define ZL_IRQ_USB 31
#define ZL_IRQ_WWDG 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
