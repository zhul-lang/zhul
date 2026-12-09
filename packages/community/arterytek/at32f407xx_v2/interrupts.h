/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：AT32F407xx_v2（74 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC1_2 18
#define ZL_IRQ_ADC3 47
#define ZL_IRQ_CAN2_RX0 69
#define ZL_IRQ_CAN2_RX1 70
#define ZL_IRQ_CAN2_SE 71
#define ZL_IRQ_CAN2_TX 68
#define ZL_IRQ_CAN_RX1 21
#define ZL_IRQ_CAN_SE 22
#define ZL_IRQ_CRM 5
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
#define ZL_IRQ_DMA2_Channel4_5 59
#define ZL_IRQ_DMA2_Channel6_7 75
#define ZL_IRQ_EMAC 79
#define ZL_IRQ_EMAC_WKUP 80
#define ZL_IRQ_EXINT0 6
#define ZL_IRQ_EXINT1 7
#define ZL_IRQ_EXINT15_10 40
#define ZL_IRQ_EXINT2 8
#define ZL_IRQ_EXINT3 9
#define ZL_IRQ_EXINT4 10
#define ZL_IRQ_EXINT9_5 23
#define ZL_IRQ_FLASH 4
#define ZL_IRQ_I2C1_ERR 32
#define ZL_IRQ_I2C1_EVT 31
#define ZL_IRQ_I2C2_ERR 34
#define ZL_IRQ_I2C2_EVT 33
#define ZL_IRQ_I2C3_ERR 62
#define ZL_IRQ_I2C3_EVT 61
#define ZL_IRQ_PVM 1
#define ZL_IRQ_RTC 3
#define ZL_IRQ_RTCALARM 41
#define ZL_IRQ_SDIO1 49
#define ZL_IRQ_SDIO2 60
#define ZL_IRQ_SPI1 35
#define ZL_IRQ_SPI2 36
#define ZL_IRQ_SPI3 51
#define ZL_IRQ_SPI4 63
#define ZL_IRQ_TAMPER 2
#define ZL_IRQ_TMR1_BRK_TMR9 24
#define ZL_IRQ_TMR1_CH 27
#define ZL_IRQ_TMR1_OVF_TMR10 25
#define ZL_IRQ_TMR1_TRG_HALL_TMR11 26
#define ZL_IRQ_TMR2 28
#define ZL_IRQ_TMR3 29
#define ZL_IRQ_TMR4 30
#define ZL_IRQ_TMR5 50
#define ZL_IRQ_TMR6 54
#define ZL_IRQ_TMR7 55
#define ZL_IRQ_TMR8_BRK_TMR12 43
#define ZL_IRQ_TMR8_CH 46
#define ZL_IRQ_TMR8_OVF_TMR13 44
#define ZL_IRQ_TMR8_TRG_HALL_TMR14 45
#define ZL_IRQ_UART4 52
#define ZL_IRQ_UART5 53
#define ZL_IRQ_UART7 77
#define ZL_IRQ_UART8 78
#define ZL_IRQ_USART1 37
#define ZL_IRQ_USART2 38
#define ZL_IRQ_USART3 39
#define ZL_IRQ_USART6 76
#define ZL_IRQ_USBFSWakeUp 42
#define ZL_IRQ_USBFS_H_CAN1_TX 19
#define ZL_IRQ_USBFS_L_CAN1_RX0 20
#define ZL_IRQ_WWDT 0
#define ZL_IRQ_XMC 48

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 80
#define ZL_VECTOR_COUNT 97

#endif /* ZL_CHIP_INTERRUPTS_H */
