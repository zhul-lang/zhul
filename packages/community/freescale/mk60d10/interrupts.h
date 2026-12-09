/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MK60D10（89 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 57
#define ZL_IRQ_ADC1 58
#define ZL_IRQ_CAN0_Bus_Off 30
#define ZL_IRQ_CAN0_Error 31
#define ZL_IRQ_CAN0_ORed_Message_buffer 29
#define ZL_IRQ_CAN0_Rx_Warning 33
#define ZL_IRQ_CAN0_Tx_Warning 32
#define ZL_IRQ_CAN0_Wake_Up 34
#define ZL_IRQ_CAN1_Bus_Off 38
#define ZL_IRQ_CAN1_Error 39
#define ZL_IRQ_CAN1_ORed_Message_buffer 37
#define ZL_IRQ_CAN1_Rx_Warning 41
#define ZL_IRQ_CAN1_Tx_Warning 40
#define ZL_IRQ_CAN1_Wake_Up 42
#define ZL_IRQ_CMP0 59
#define ZL_IRQ_CMP1 60
#define ZL_IRQ_CMP2 61
#define ZL_IRQ_CMT 65
#define ZL_IRQ_DAC0 81
#define ZL_IRQ_DAC1 82
#define ZL_IRQ_DMA0 0
#define ZL_IRQ_DMA1 1
#define ZL_IRQ_DMA10 10
#define ZL_IRQ_DMA11 11
#define ZL_IRQ_DMA12 12
#define ZL_IRQ_DMA13 13
#define ZL_IRQ_DMA14 14
#define ZL_IRQ_DMA15 15
#define ZL_IRQ_DMA2 2
#define ZL_IRQ_DMA3 3
#define ZL_IRQ_DMA4 4
#define ZL_IRQ_DMA5 5
#define ZL_IRQ_DMA6 6
#define ZL_IRQ_DMA7 7
#define ZL_IRQ_DMA8 8
#define ZL_IRQ_DMA9 9
#define ZL_IRQ_DMA_Error 16
#define ZL_IRQ_ENET_1588_Timer 75
#define ZL_IRQ_ENET_Error 78
#define ZL_IRQ_ENET_Receive 77
#define ZL_IRQ_ENET_Transmit 76
#define ZL_IRQ_FTFL 18
#define ZL_IRQ_FTM0 62
#define ZL_IRQ_FTM1 63
#define ZL_IRQ_FTM2 64
#define ZL_IRQ_I2C0 24
#define ZL_IRQ_I2C1 25
#define ZL_IRQ_I2S0_Rx 36
#define ZL_IRQ_I2S0_Tx 35
#define ZL_IRQ_LLWU 21
#define ZL_IRQ_LPTMR0 85
#define ZL_IRQ_LVD_LVW 20
#define ZL_IRQ_MCG 84
#define ZL_IRQ_MCM 17
#define ZL_IRQ_PDB0 72
#define ZL_IRQ_PIT0 68
#define ZL_IRQ_PIT1 69
#define ZL_IRQ_PIT2 70
#define ZL_IRQ_PIT3 71
#define ZL_IRQ_PORTA 87
#define ZL_IRQ_PORTB 88
#define ZL_IRQ_PORTC 89
#define ZL_IRQ_PORTD 90
#define ZL_IRQ_PORTE 91
#define ZL_IRQ_RNG 23
#define ZL_IRQ_RTC 66
#define ZL_IRQ_RTC_Seconds 67
#define ZL_IRQ_Read_Collision 19
#define ZL_IRQ_SDHC 80
#define ZL_IRQ_SPI0 26
#define ZL_IRQ_SPI1 27
#define ZL_IRQ_SPI2 28
#define ZL_IRQ_TSI0 83
#define ZL_IRQ_UART0_ERR 46
#define ZL_IRQ_UART0_LON 44
#define ZL_IRQ_UART0_RX_TX 45
#define ZL_IRQ_UART1_ERR 48
#define ZL_IRQ_UART1_RX_TX 47
#define ZL_IRQ_UART2_ERR 50
#define ZL_IRQ_UART2_RX_TX 49
#define ZL_IRQ_UART3_ERR 52
#define ZL_IRQ_UART3_RX_TX 51
#define ZL_IRQ_UART4_ERR 54
#define ZL_IRQ_UART4_RX_TX 53
#define ZL_IRQ_UART5_ERR 56
#define ZL_IRQ_UART5_RX_TX 55
#define ZL_IRQ_USB0 73
#define ZL_IRQ_USBDCD 74
#define ZL_IRQ_WDOG_EWM 22

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 91
#define ZL_VECTOR_COUNT 108

#endif /* ZL_CHIP_INTERRUPTS_H */
