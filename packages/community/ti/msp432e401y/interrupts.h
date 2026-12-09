/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MSP432E401Y（96 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0SS0 14
#define ZL_IRQ_ADC0SS1 15
#define ZL_IRQ_ADC0SS2 16
#define ZL_IRQ_ADC0SS3 17
#define ZL_IRQ_ADC1SS0 46
#define ZL_IRQ_ADC1SS1 47
#define ZL_IRQ_ADC1SS2 48
#define ZL_IRQ_ADC1SS3 49
#define ZL_IRQ_CAN0 38
#define ZL_IRQ_CAN1 39
#define ZL_IRQ_COMP0 25
#define ZL_IRQ_COMP1 26
#define ZL_IRQ_COMP2 27
#define ZL_IRQ_EMAC0 40
#define ZL_IRQ_EPI0 50
#define ZL_IRQ_FLASH_CTRL 29
#define ZL_IRQ_GPIOA 0
#define ZL_IRQ_GPIOB 1
#define ZL_IRQ_GPIOC 2
#define ZL_IRQ_GPIOD 3
#define ZL_IRQ_GPIOE 4
#define ZL_IRQ_GPIOF 30
#define ZL_IRQ_GPIOG 31
#define ZL_IRQ_GPIOH 32
#define ZL_IRQ_GPIOJ 51
#define ZL_IRQ_GPIOK 52
#define ZL_IRQ_GPIOL 53
#define ZL_IRQ_GPIOM 72
#define ZL_IRQ_GPION 73
#define ZL_IRQ_GPIOP0 76
#define ZL_IRQ_GPIOP1 77
#define ZL_IRQ_GPIOP2 78
#define ZL_IRQ_GPIOP3 79
#define ZL_IRQ_GPIOP4 80
#define ZL_IRQ_GPIOP5 81
#define ZL_IRQ_GPIOP6 82
#define ZL_IRQ_GPIOP7 83
#define ZL_IRQ_GPIOQ0 84
#define ZL_IRQ_GPIOQ1 85
#define ZL_IRQ_GPIOQ2 86
#define ZL_IRQ_GPIOQ3 87
#define ZL_IRQ_GPIOQ4 88
#define ZL_IRQ_GPIOQ5 89
#define ZL_IRQ_GPIOQ6 90
#define ZL_IRQ_GPIOQ7 91
#define ZL_IRQ_HIB 41
#define ZL_IRQ_I2C0 8
#define ZL_IRQ_I2C1 37
#define ZL_IRQ_I2C2 61
#define ZL_IRQ_I2C3 62
#define ZL_IRQ_I2C4 70
#define ZL_IRQ_I2C5 71
#define ZL_IRQ_I2C6 102
#define ZL_IRQ_I2C7 103
#define ZL_IRQ_I2C8 109
#define ZL_IRQ_I2C9 110
#define ZL_IRQ_PWM0_0 10
#define ZL_IRQ_PWM0_1 11
#define ZL_IRQ_PWM0_2 12
#define ZL_IRQ_PWM0_3 43
#define ZL_IRQ_PWM0_FAULT 9
#define ZL_IRQ_QEI0 13
#define ZL_IRQ_SSI0 7
#define ZL_IRQ_SSI1 34
#define ZL_IRQ_SSI2 54
#define ZL_IRQ_SSI3 55
#define ZL_IRQ_SYSCTL 28
#define ZL_IRQ_SYSEXC 67
#define ZL_IRQ_TIMER0A 19
#define ZL_IRQ_TIMER0B 20
#define ZL_IRQ_TIMER1A 21
#define ZL_IRQ_TIMER1B 22
#define ZL_IRQ_TIMER2A 23
#define ZL_IRQ_TIMER2B 24
#define ZL_IRQ_TIMER3A 35
#define ZL_IRQ_TIMER3B 36
#define ZL_IRQ_TIMER4A 63
#define ZL_IRQ_TIMER4B 64
#define ZL_IRQ_TIMER5A 65
#define ZL_IRQ_TIMER5B 66
#define ZL_IRQ_TIMER6A 98
#define ZL_IRQ_TIMER6B 99
#define ZL_IRQ_TIMER7A 100
#define ZL_IRQ_TIMER7B 101
#define ZL_IRQ_UART0 5
#define ZL_IRQ_UART1 6
#define ZL_IRQ_UART2 33
#define ZL_IRQ_UART3 56
#define ZL_IRQ_UART4 57
#define ZL_IRQ_UART5 58
#define ZL_IRQ_UART6 59
#define ZL_IRQ_UART7 60
#define ZL_IRQ_UDMA 44
#define ZL_IRQ_UDMAERR 45
#define ZL_IRQ_USB0 42
#define ZL_IRQ_WATCHDOG0 18

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 110
#define ZL_VECTOR_COUNT 127

#endif /* ZL_CHIP_INTERRUPTS_H */
