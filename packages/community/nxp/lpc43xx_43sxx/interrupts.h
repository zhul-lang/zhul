/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：LPC43xx（48 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 17
#define ZL_IRQ_ADC1 21
#define ZL_IRQ_ADCHS 45
#define ZL_IRQ_ATIMER 46
#define ZL_IRQ_C_CAN0 51
#define ZL_IRQ_C_CAN1 43
#define ZL_IRQ_DAC 0
#define ZL_IRQ_DMA 2
#define ZL_IRQ_ETHERNET 5
#define ZL_IRQ_EVENTROUTER 42
#define ZL_IRQ_FLASH 4
#define ZL_IRQ_GINT0 40
#define ZL_IRQ_GINT1 41
#define ZL_IRQ_I2C0 18
#define ZL_IRQ_I2C1 19
#define ZL_IRQ_I2S0 28
#define ZL_IRQ_I2S1 29
#define ZL_IRQ_LCD 7
#define ZL_IRQ_MCPWM 16
#define ZL_IRQ_PIN_INT0 32
#define ZL_IRQ_PIN_INT1 33
#define ZL_IRQ_PIN_INT2 34
#define ZL_IRQ_PIN_INT3 35
#define ZL_IRQ_PIN_INT4 36
#define ZL_IRQ_PIN_INT5 37
#define ZL_IRQ_PIN_INT6 38
#define ZL_IRQ_PIN_INT7 39
#define ZL_IRQ_QEI 52
#define ZL_IRQ_RITIMER 11
#define ZL_IRQ_RTC 47
#define ZL_IRQ_SCT 10
#define ZL_IRQ_SDIO 6
#define ZL_IRQ_SGPIO_IINT 31
#define ZL_IRQ_SPIFI 30
#define ZL_IRQ_SPI_INT 20
#define ZL_IRQ_SSP0 22
#define ZL_IRQ_SSP1 23
#define ZL_IRQ_TIMER0 12
#define ZL_IRQ_TIMER1 13
#define ZL_IRQ_TIMER2 14
#define ZL_IRQ_TIMER3 15
#define ZL_IRQ_UART1 25
#define ZL_IRQ_USART0 24
#define ZL_IRQ_USART2 26
#define ZL_IRQ_USART3 27
#define ZL_IRQ_USB0 8
#define ZL_IRQ_USB1 9
#define ZL_IRQ_WWDT 49

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 52
#define ZL_VECTOR_COUNT 69

#endif /* ZL_CHIP_INTERRUPTS_H */
