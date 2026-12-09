/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MKE18F16（73 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 39
#define ZL_IRQ_ADC1 73
#define ZL_IRQ_ADC2 74
#define ZL_IRQ_CAN0_Error 79
#define ZL_IRQ_CAN0_ORed 78
#define ZL_IRQ_CAN0_ORed_Message_buffer 81
#define ZL_IRQ_CAN0_Reserved1 82
#define ZL_IRQ_CAN0_Reserved2 83
#define ZL_IRQ_CAN0_Reserved3 84
#define ZL_IRQ_CAN0_Wake_Up 80
#define ZL_IRQ_CAN1_Error 86
#define ZL_IRQ_CAN1_ORed 85
#define ZL_IRQ_CAN1_ORed_Message_buffer 88
#define ZL_IRQ_CAN1_Reserved1 89
#define ZL_IRQ_CAN1_Reserved2 90
#define ZL_IRQ_CAN1_Reserved3 91
#define ZL_IRQ_CAN1_Wake_Up 87
#define ZL_IRQ_CMP0 40
#define ZL_IRQ_CMP1 41
#define ZL_IRQ_CMP2 70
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
#define ZL_IRQ_Doublebit_Fault 21
#define ZL_IRQ_FLEXIO 69
#define ZL_IRQ_FTFE 18
#define ZL_IRQ_FTM0 42
#define ZL_IRQ_FTM1 43
#define ZL_IRQ_FTM2 44
#define ZL_IRQ_FTM3 71
#define ZL_IRQ_LPI2C0 24
#define ZL_IRQ_LPI2C1 25
#define ZL_IRQ_LPIT0 48
#define ZL_IRQ_LPSPI0 26
#define ZL_IRQ_LPSPI1 27
#define ZL_IRQ_LPTMR0 58
#define ZL_IRQ_LPUART0_RX 32
#define ZL_IRQ_LPUART0_TX 31
#define ZL_IRQ_LPUART1_RX 34
#define ZL_IRQ_LPUART1_TX 33
#define ZL_IRQ_LPUART2_RX 36
#define ZL_IRQ_LPUART2_TX 35
#define ZL_IRQ_LVD_LVW 20
#define ZL_IRQ_MCM 17
#define ZL_IRQ_PDB0 52
#define ZL_IRQ_PDB1 68
#define ZL_IRQ_PDB2 77
#define ZL_IRQ_PORTA 59
#define ZL_IRQ_PORTB 60
#define ZL_IRQ_PORTC 61
#define ZL_IRQ_PORTD 62
#define ZL_IRQ_PORTE 63
#define ZL_IRQ_PWT 29
#define ZL_IRQ_RTC 46
#define ZL_IRQ_RTC_Seconds 47
#define ZL_IRQ_Read_Collision 19
#define ZL_IRQ_SCG_RCM 57
#define ZL_IRQ_WDOG_EWM 22

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 91
#define ZL_VECTOR_COUNT 108

#endif /* ZL_CHIP_INTERRUPTS_H */
