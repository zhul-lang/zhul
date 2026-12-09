/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：TM4C123GH6PZ（85 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0SS0 14
#define ZL_IRQ_ADC0SS1 15
#define ZL_IRQ_ADC0SS2 16
#define ZL_IRQ_ADC0SS3 17
#define ZL_IRQ_ADC1SS0 48
#define ZL_IRQ_ADC1SS1 49
#define ZL_IRQ_ADC1SS2 50
#define ZL_IRQ_ADC1SS3 51
#define ZL_IRQ_CAN0 39
#define ZL_IRQ_CAN1 40
#define ZL_IRQ_COMP0 25
#define ZL_IRQ_COMP1 26
#define ZL_IRQ_COMP2 27
#define ZL_IRQ_FLASH_CTRL 29
#define ZL_IRQ_GPIOA 0
#define ZL_IRQ_GPIOB 1
#define ZL_IRQ_GPIOC 2
#define ZL_IRQ_GPIOD 3
#define ZL_IRQ_GPIOE 4
#define ZL_IRQ_GPIOF 30
#define ZL_IRQ_GPIOG 31
#define ZL_IRQ_GPIOH 32
#define ZL_IRQ_GPIOJ 54
#define ZL_IRQ_GPIOK 55
#define ZL_IRQ_HIB 43
#define ZL_IRQ_I2C0 8
#define ZL_IRQ_I2C1 37
#define ZL_IRQ_I2C2 68
#define ZL_IRQ_I2C3 69
#define ZL_IRQ_I2C4 109
#define ZL_IRQ_I2C5 110
#define ZL_IRQ_PWM0_0 10
#define ZL_IRQ_PWM0_1 11
#define ZL_IRQ_PWM0_2 12
#define ZL_IRQ_PWM0_3 45
#define ZL_IRQ_PWM0_FAULT 9
#define ZL_IRQ_PWM1_0 134
#define ZL_IRQ_PWM1_1 135
#define ZL_IRQ_PWM1_2 136
#define ZL_IRQ_PWM1_3 137
#define ZL_IRQ_PWM1_FAULT 138
#define ZL_IRQ_QEI0 13
#define ZL_IRQ_QEI1 38
#define ZL_IRQ_SSI0 7
#define ZL_IRQ_SSI1 34
#define ZL_IRQ_SSI2 57
#define ZL_IRQ_SSI3 58
#define ZL_IRQ_SYSCTL 28
#define ZL_IRQ_SYSEXC 106
#define ZL_IRQ_TIMER0A 19
#define ZL_IRQ_TIMER0B 20
#define ZL_IRQ_TIMER1A 21
#define ZL_IRQ_TIMER1B 22
#define ZL_IRQ_TIMER2A 23
#define ZL_IRQ_TIMER2B 24
#define ZL_IRQ_TIMER3A 35
#define ZL_IRQ_TIMER3B 36
#define ZL_IRQ_TIMER4A 70
#define ZL_IRQ_TIMER4B 71
#define ZL_IRQ_TIMER5A 92
#define ZL_IRQ_TIMER5B 93
#define ZL_IRQ_UART0 5
#define ZL_IRQ_UART1 6
#define ZL_IRQ_UART2 33
#define ZL_IRQ_UART3 59
#define ZL_IRQ_UART4 60
#define ZL_IRQ_UART5 61
#define ZL_IRQ_UART6 62
#define ZL_IRQ_UART7 63
#define ZL_IRQ_UDMA 46
#define ZL_IRQ_UDMAERR 47
#define ZL_IRQ_USB0 44
#define ZL_IRQ_WATCHDOG0 18
#define ZL_IRQ_WTIMER0A 94
#define ZL_IRQ_WTIMER0B 95
#define ZL_IRQ_WTIMER1A 96
#define ZL_IRQ_WTIMER1B 97
#define ZL_IRQ_WTIMER2A 98
#define ZL_IRQ_WTIMER2B 99
#define ZL_IRQ_WTIMER3A 100
#define ZL_IRQ_WTIMER3B 101
#define ZL_IRQ_WTIMER4A 102
#define ZL_IRQ_WTIMER4B 103
#define ZL_IRQ_WTIMER5A 104
#define ZL_IRQ_WTIMER5B 105

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 138
#define ZL_VECTOR_COUNT 155

#endif /* ZL_CHIP_INTERRUPTS_H */
