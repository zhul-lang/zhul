/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：CH592SFR（22 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 29
#define ZL_IRQ_BLEB 20
#define ZL_IRQ_BLEL 21
#define ZL_IRQ_GPIOA 17
#define ZL_IRQ_GPIOB 18
#define ZL_IRQ_GPIO_A 17
#define ZL_IRQ_GPIO_B 18
#define ZL_IRQ_I2C 30
#define ZL_IRQ_PWMX 31
#define ZL_IRQ_PWMx 31
#define ZL_IRQ_RTC 28
#define ZL_IRQ_SPI0 19
#define ZL_IRQ_TMR0 16
#define ZL_IRQ_TMR1 24
#define ZL_IRQ_TMR2 25
#define ZL_IRQ_TMR3 32
#define ZL_IRQ_UART0 26
#define ZL_IRQ_UART1 27
#define ZL_IRQ_UART2 33
#define ZL_IRQ_UART3 34
#define ZL_IRQ_USB 22
#define ZL_IRQ_WDOG_BAT 35

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 35
#define ZL_VECTOR_COUNT 52

#endif /* ZL_CHIP_INTERRUPTS_H */
