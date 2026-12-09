/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：LPC408x_7x（39 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 22
#define ZL_IRQ_BOD 23
#define ZL_IRQ_CAN 25
#define ZL_IRQ_CMP0 41
#define ZL_IRQ_CMP1 42
#define ZL_IRQ_EEPROM 40
#define ZL_IRQ_EINT0 18
#define ZL_IRQ_EINT1 19
#define ZL_IRQ_EINT2 20
#define ZL_IRQ_EINT3 21
#define ZL_IRQ_ETHERNET 28
#define ZL_IRQ_GPDMA 26
#define ZL_IRQ_GPIOINT 38
#define ZL_IRQ_I2C0 10
#define ZL_IRQ_I2C1 11
#define ZL_IRQ_I2C2 12
#define ZL_IRQ_I2S 27
#define ZL_IRQ_LCD 37
#define ZL_IRQ_MCPWM 30
#define ZL_IRQ_PWM0 39
#define ZL_IRQ_PWM1 9
#define ZL_IRQ_QEI 31
#define ZL_IRQ_RTC 17
#define ZL_IRQ_SDMMC 29
#define ZL_IRQ_SSP0 14
#define ZL_IRQ_SSP1 15
#define ZL_IRQ_SSP2 36
#define ZL_IRQ_TIMER0 1
#define ZL_IRQ_TIMER1 2
#define ZL_IRQ_TIMER2 3
#define ZL_IRQ_TIMER3 4
#define ZL_IRQ_UART0 5
#define ZL_IRQ_UART1 6
#define ZL_IRQ_UART2 7
#define ZL_IRQ_UART3 8
#define ZL_IRQ_UART4 35
#define ZL_IRQ_USB 24
#define ZL_IRQ_USB_NEED_CLK 33
#define ZL_IRQ_WWDT 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 42
#define ZL_VECTOR_COUNT 59

#endif /* ZL_CHIP_INTERRUPTS_H */
