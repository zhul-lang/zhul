/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MKV46F16（81 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADCA 39
#define ZL_IRQ_ADCB 73
#define ZL_IRQ_ADC_ERR 38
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
#define ZL_IRQ_CMP1 41
#define ZL_IRQ_CMP2 70
#define ZL_IRQ_CMP3 92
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
#define ZL_IRQ_ENC0_COMPARE 66
#define ZL_IRQ_ENC0_HOME 67
#define ZL_IRQ_ENC0_INDEX 69
#define ZL_IRQ_ENC0_WDOG_SAB 68
#define ZL_IRQ_FTFA 18
#define ZL_IRQ_FTFA_Collision 19
#define ZL_IRQ_FTM0 42
#define ZL_IRQ_FTM1 43
#define ZL_IRQ_FTM3 71
#define ZL_IRQ_I2C0 24
#define ZL_IRQ_LLWU 21
#define ZL_IRQ_LPTMR0 58
#define ZL_IRQ_MCG 57
#define ZL_IRQ_MCM 17
#define ZL_IRQ_PDB0 52
#define ZL_IRQ_PDB1 55
#define ZL_IRQ_PIT0 48
#define ZL_IRQ_PIT1 49
#define ZL_IRQ_PIT2 50
#define ZL_IRQ_PIT3 51
#define ZL_IRQ_PMC 20
#define ZL_IRQ_PORTA 59
#define ZL_IRQ_PORTB 60
#define ZL_IRQ_PORTC 61
#define ZL_IRQ_PORTD 62
#define ZL_IRQ_PORTE 63
#define ZL_IRQ_PWMA_CAP 89
#define ZL_IRQ_PWMA_CMP0 81
#define ZL_IRQ_PWMA_CMP1 83
#define ZL_IRQ_PWMA_CMP2 85
#define ZL_IRQ_PWMA_CMP3 87
#define ZL_IRQ_PWMA_FAULT 91
#define ZL_IRQ_PWMA_RELOAD0 82
#define ZL_IRQ_PWMA_RELOAD1 84
#define ZL_IRQ_PWMA_RELOAD2 86
#define ZL_IRQ_PWMA_RELOAD3 88
#define ZL_IRQ_PWMA_RERR 90
#define ZL_IRQ_SPI0 26
#define ZL_IRQ_UART0_ERR 32
#define ZL_IRQ_UART0_RX_TX 31
#define ZL_IRQ_UART1_ERR 34
#define ZL_IRQ_UART1_RX_TX 33
#define ZL_IRQ_WDOG_EWM 22
#define ZL_IRQ_XBARA 54

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 99
#define ZL_VECTOR_COUNT 116

#endif /* ZL_CHIP_INTERRUPTS_H */
