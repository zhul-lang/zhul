/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：LPC15xx（47 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0_OVR 34
#define ZL_IRQ_ADC0_SEQA 31
#define ZL_IRQ_ADC0_SEQB 32
#define ZL_IRQ_ADC0_THCMP 33
#define ZL_IRQ_ADC1_OVR 38
#define ZL_IRQ_ADC1_SEQA 35
#define ZL_IRQ_ADC1_SEQB 36
#define ZL_IRQ_ADC1_THCMP 37
#define ZL_IRQ_BOD_IRQ 1
#define ZL_IRQ_CMP0 40
#define ZL_IRQ_CMP1 41
#define ZL_IRQ_CMP2 42
#define ZL_IRQ_CMP3 43
#define ZL_IRQ_C_CAN0 27
#define ZL_IRQ_DAC 39
#define ZL_IRQ_DMA 4
#define ZL_IRQ_EE 3
#define ZL_IRQ_FLASH 2
#define ZL_IRQ_GINT0 5
#define ZL_IRQ_GINT1 6
#define ZL_IRQ_I2C0 24
#define ZL_IRQ_MRT 20
#define ZL_IRQ_PIN_INT0 7
#define ZL_IRQ_PIN_INT1 8
#define ZL_IRQ_PIN_INT2 9
#define ZL_IRQ_PIN_INT3 10
#define ZL_IRQ_PIN_INT4 11
#define ZL_IRQ_PIN_INT5 12
#define ZL_IRQ_PIN_INT6 13
#define ZL_IRQ_PIN_INT7 14
#define ZL_IRQ_QEI 44
#define ZL_IRQ_RIT 15
#define ZL_IRQ_RTC_ALARM 45
#define ZL_IRQ_RTC_WAKE 46
#define ZL_IRQ_SCT0 16
#define ZL_IRQ_SCT1 17
#define ZL_IRQ_SCT2 18
#define ZL_IRQ_SCT3 19
#define ZL_IRQ_SPI0 25
#define ZL_IRQ_SPI1 26
#define ZL_IRQ_UART0 21
#define ZL_IRQ_UART1 22
#define ZL_IRQ_UART2 23
#define ZL_IRQ_USBWAKEUP 30
#define ZL_IRQ_USB_FIQ 29
#define ZL_IRQ_USB_IRQ 28
#define ZL_IRQ_WDT 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 46
#define ZL_VECTOR_COUNT 63

#endif /* ZL_CHIP_INTERRUPTS_H */
