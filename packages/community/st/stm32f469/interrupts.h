/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：STM32F469（92 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 18
#define ZL_IRQ_CAN1_RX0 20
#define ZL_IRQ_CAN1_RX1 21
#define ZL_IRQ_CAN1_SCE 22
#define ZL_IRQ_CAN1_TX 19
#define ZL_IRQ_CAN2_RX0 64
#define ZL_IRQ_CAN2_RX1 65
#define ZL_IRQ_CAN2_SCE 66
#define ZL_IRQ_CAN2_TX 63
#define ZL_IRQ_CRYP 79
#define ZL_IRQ_DCMI 78
#define ZL_IRQ_DMA1_Stream0 11
#define ZL_IRQ_DMA1_Stream1 12
#define ZL_IRQ_DMA1_Stream2 13
#define ZL_IRQ_DMA1_Stream3 14
#define ZL_IRQ_DMA1_Stream4 15
#define ZL_IRQ_DMA1_Stream5 16
#define ZL_IRQ_DMA1_Stream6 17
#define ZL_IRQ_DMA1_Stream7 47
#define ZL_IRQ_DMA2D 90
#define ZL_IRQ_DMA2_Stream0 56
#define ZL_IRQ_DMA2_Stream1 57
#define ZL_IRQ_DMA2_Stream2 58
#define ZL_IRQ_DMA2_Stream3 59
#define ZL_IRQ_DMA2_Stream4 60
#define ZL_IRQ_DMA2_Stream5 68
#define ZL_IRQ_DMA2_Stream6 69
#define ZL_IRQ_DMA2_Stream7 70
#define ZL_IRQ_ETH 61
#define ZL_IRQ_ETH_WKUP 62
#define ZL_IRQ_EXTI0 6
#define ZL_IRQ_EXTI1 7
#define ZL_IRQ_EXTI15_10 40
#define ZL_IRQ_EXTI2 8
#define ZL_IRQ_EXTI3 9
#define ZL_IRQ_EXTI4 10
#define ZL_IRQ_EXTI9_5 23
#define ZL_IRQ_FLASH 4
#define ZL_IRQ_FMC 48
#define ZL_IRQ_FPU 81
#define ZL_IRQ_HASH_RNG 80
#define ZL_IRQ_I2C1_ER 32
#define ZL_IRQ_I2C1_EV 31
#define ZL_IRQ_I2C2_ER 34
#define ZL_IRQ_I2C2_EV 33
#define ZL_IRQ_I2C3_ER 73
#define ZL_IRQ_I2C3_EV 72
#define ZL_IRQ_LCD_TFT 88
#define ZL_IRQ_LCD_TFT_1 89
#define ZL_IRQ_OTG_FS 67
#define ZL_IRQ_OTG_FS_WKUP 42
#define ZL_IRQ_OTG_HS 77
#define ZL_IRQ_OTG_HS_EP1_IN 75
#define ZL_IRQ_OTG_HS_EP1_OUT 74
#define ZL_IRQ_OTG_HS_WKUP 76
#define ZL_IRQ_PVD 1
#define ZL_IRQ_QUADSPI 91
#define ZL_IRQ_RCC 5
#define ZL_IRQ_RTC_Alarm 41
#define ZL_IRQ_RTC_WKUP 3
#define ZL_IRQ_SAI1 87
#define ZL_IRQ_SDIO 49
#define ZL_IRQ_SPI1 35
#define ZL_IRQ_SPI2 36
#define ZL_IRQ_SPI3 51
#define ZL_IRQ_SPI4 84
#define ZL_IRQ_SPI5 85
#define ZL_IRQ_SPI6 86
#define ZL_IRQ_TAMP_STAMP 2
#define ZL_IRQ_TIM1_BRK_TIM9 24
#define ZL_IRQ_TIM1_CC 27
#define ZL_IRQ_TIM1_TRG_COM_TIM11 26
#define ZL_IRQ_TIM1_UP_TIM10 25
#define ZL_IRQ_TIM2 28
#define ZL_IRQ_TIM3 29
#define ZL_IRQ_TIM4 30
#define ZL_IRQ_TIM5 50
#define ZL_IRQ_TIM6_DAC 54
#define ZL_IRQ_TIM7 55
#define ZL_IRQ_TIM8_BRK_TIM12 43
#define ZL_IRQ_TIM8_CC 46
#define ZL_IRQ_TIM8_TRG_COM_TIM14 45
#define ZL_IRQ_TIM8_UP_TIM13 44
#define ZL_IRQ_UART4 52
#define ZL_IRQ_UART5 53
#define ZL_IRQ_UART7 82
#define ZL_IRQ_UART8 83
#define ZL_IRQ_USART1 37
#define ZL_IRQ_USART2 38
#define ZL_IRQ_USART3 39
#define ZL_IRQ_USART6 71
#define ZL_IRQ_WWDG 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 91
#define ZL_VECTOR_COUNT 108

#endif /* ZL_CHIP_INTERRUPTS_H */
