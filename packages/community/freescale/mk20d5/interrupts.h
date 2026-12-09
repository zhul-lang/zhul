/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MK20D5（43 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 22
#define ZL_IRQ_CMP0 23
#define ZL_IRQ_CMP1 24
#define ZL_IRQ_CMT 27
#define ZL_IRQ_DMA0 0
#define ZL_IRQ_DMA1 1
#define ZL_IRQ_DMA2 2
#define ZL_IRQ_DMA3 3
#define ZL_IRQ_DMA_Error 4
#define ZL_IRQ_FTFL 6
#define ZL_IRQ_FTM0 25
#define ZL_IRQ_FTM1 26
#define ZL_IRQ_I2C0 11
#define ZL_IRQ_I2S0_Rx 14
#define ZL_IRQ_I2S0_Tx 13
#define ZL_IRQ_LLW 9
#define ZL_IRQ_LPTimer 39
#define ZL_IRQ_LVD_LVW 8
#define ZL_IRQ_PDB0 34
#define ZL_IRQ_PIT0 30
#define ZL_IRQ_PIT1 31
#define ZL_IRQ_PIT2 32
#define ZL_IRQ_PIT3 33
#define ZL_IRQ_PORTA 40
#define ZL_IRQ_PORTB 41
#define ZL_IRQ_PORTC 42
#define ZL_IRQ_PORTD 43
#define ZL_IRQ_PORTE 44
#define ZL_IRQ_RTC 28
#define ZL_IRQ_RTC_Seconds 29
#define ZL_IRQ_Read_Collision 7
#define ZL_IRQ_SPI0 12
#define ZL_IRQ_TSI0 37
#define ZL_IRQ_UART0_ERR 17
#define ZL_IRQ_UART0_LON 15
#define ZL_IRQ_UART0_RX_TX 16
#define ZL_IRQ_UART1_ERR 19
#define ZL_IRQ_UART1_RX_TX 18
#define ZL_IRQ_UART2_ERR 21
#define ZL_IRQ_UART2_RX_TX 20
#define ZL_IRQ_USB0 35
#define ZL_IRQ_USBDCD 36
#define ZL_IRQ_Watchdog 10

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 44
#define ZL_VECTOR_COUNT 61

#endif /* ZL_CHIP_INTERRUPTS_H */
