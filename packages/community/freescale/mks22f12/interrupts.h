/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MKS22F12（68 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 39
#define ZL_IRQ_CAN0_Bus_Off 76
#define ZL_IRQ_CAN0_Error 77
#define ZL_IRQ_CAN0_ORed_Message_buffer 75
#define ZL_IRQ_CAN0_Rx_Warning 79
#define ZL_IRQ_CAN0_Tx_Warning 78
#define ZL_IRQ_CAN0_Wake_Up 80
#define ZL_IRQ_CAN1_Bus_Off 95
#define ZL_IRQ_CAN1_Error 96
#define ZL_IRQ_CAN1_ORed_Message_buffer 94
#define ZL_IRQ_CAN1_Rx_Warning 98
#define ZL_IRQ_CAN1_Tx_Warning 97
#define ZL_IRQ_CAN1_Wake_Up 99
#define ZL_IRQ_CMP0 40
#define ZL_IRQ_DAC0 56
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
#define ZL_IRQ_FTF 18
#define ZL_IRQ_I2S0_Rx 29
#define ZL_IRQ_I2S0_Tx 28
#define ZL_IRQ_I2S1_Rx 89
#define ZL_IRQ_I2S1_Tx 88
#define ZL_IRQ_LLWU 21
#define ZL_IRQ_LPI2C0 24
#define ZL_IRQ_LPI2C1 25
#define ZL_IRQ_LPTMR0 58
#define ZL_IRQ_LPUART0 30
#define ZL_IRQ_LVD_LVW 20
#define ZL_IRQ_MCM 17
#define ZL_IRQ_PDB0 52
#define ZL_IRQ_PIT0 48
#define ZL_IRQ_PIT1 49
#define ZL_IRQ_PIT2 50
#define ZL_IRQ_PIT3 51
#define ZL_IRQ_PORTA 59
#define ZL_IRQ_PORTB 60
#define ZL_IRQ_PORTC 61
#define ZL_IRQ_PORTD 62
#define ZL_IRQ_PORTE 63
#define ZL_IRQ_RNG 23
#define ZL_IRQ_RTC 46
#define ZL_IRQ_RTC_Seconds 47
#define ZL_IRQ_Read_Collision 19
#define ZL_IRQ_SPI0 26
#define ZL_IRQ_SPI1 27
#define ZL_IRQ_UART0_ERR 32
#define ZL_IRQ_UART0_RX_TX 31
#define ZL_IRQ_UART1_ERR 34
#define ZL_IRQ_UART1_RX_TX 33
#define ZL_IRQ_UART2_ERR 36
#define ZL_IRQ_UART2_RX_TX 35
#define ZL_IRQ_USB0 53
#define ZL_IRQ_WDOG_EWM 22

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 99
#define ZL_VECTOR_COUNT 116

#endif /* ZL_CHIP_INTERRUPTS_H */
