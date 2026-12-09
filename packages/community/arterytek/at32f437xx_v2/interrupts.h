/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：AT32F437xx_v2（86 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 18
#define ZL_IRQ_CAN1_RX0 20
#define ZL_IRQ_CAN1_TX 19
#define ZL_IRQ_CAN2_RX0 64
#define ZL_IRQ_CAN2_RX1 65
#define ZL_IRQ_CAN2_SE 66
#define ZL_IRQ_CAN2_TX 63
#define ZL_IRQ_CAN_RX1 21
#define ZL_IRQ_CAN_SE 22
#define ZL_IRQ_CRM 5
#define ZL_IRQ_DMA1_Channel1 56
#define ZL_IRQ_DMA1_Channel2 57
#define ZL_IRQ_DMA1_Channel3 58
#define ZL_IRQ_DMA1_Channel4 59
#define ZL_IRQ_DMA1_Channel5 60
#define ZL_IRQ_DMA1_Channel6 68
#define ZL_IRQ_DMA1_Channel7 69
#define ZL_IRQ_DVP 78
#define ZL_IRQ_EDMA_Stream1 11
#define ZL_IRQ_EDMA_Stream2 12
#define ZL_IRQ_EDMA_Stream3 13
#define ZL_IRQ_EDMA_Stream4 14
#define ZL_IRQ_EDMA_Stream5 15
#define ZL_IRQ_EDMA_Stream6 16
#define ZL_IRQ_EDMA_Stream7 17
#define ZL_IRQ_EDMA_Stream8 47
#define ZL_IRQ_EMAC 61
#define ZL_IRQ_EMAC_WKUP 62
#define ZL_IRQ_ERTCALARM 41
#define ZL_IRQ_ERTC_WKUP 3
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
#define ZL_IRQ_I2C3_ERR 73
#define ZL_IRQ_I2C3_EVT 72
#define ZL_IRQ_OTGFS1 67
#define ZL_IRQ_OTGFS1_WKUP 42
#define ZL_IRQ_OTGFS2 77
#define ZL_IRQ_OTGFS2_WKUP 76
#define ZL_IRQ_PVM 1
#define ZL_IRQ_QSPI1 92
#define ZL_IRQ_QSPI2 91
#define ZL_IRQ_SDIO1 49
#define ZL_IRQ_SDIO2 102
#define ZL_IRQ_SPI1 35
#define ZL_IRQ_SPI2 36
#define ZL_IRQ_SPI3 51
#define ZL_IRQ_SPI4 84
#define ZL_IRQ_TAMPER 2
#define ZL_IRQ_TMR1_BRK_TMR9 24
#define ZL_IRQ_TMR1_CH 27
#define ZL_IRQ_TMR1_OVF_TMR10 25
#define ZL_IRQ_TMR1_TRG_HALL_TMR11 26
#define ZL_IRQ_TMR2 28
#define ZL_IRQ_TMR20_BRK 104
#define ZL_IRQ_TMR20_CH 107
#define ZL_IRQ_TMR20_OVF 105
#define ZL_IRQ_TMR20_TRG_HALL 106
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
#define ZL_IRQ_UART7 82
#define ZL_IRQ_UART8 83
#define ZL_IRQ_USART1 37
#define ZL_IRQ_USART2 38
#define ZL_IRQ_USART3 39
#define ZL_IRQ_USART6 71
#define ZL_IRQ_WWDT 0
#define ZL_IRQ_XMC 48

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 107
#define ZL_VECTOR_COUNT 124

#endif /* ZL_CHIP_INTERRUPTS_H */
