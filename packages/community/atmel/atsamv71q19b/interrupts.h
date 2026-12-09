/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ATSAMV71Q19B（71 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ACC 33
#define ZL_IRQ_AES 56
#define ZL_IRQ_AFEC0 29
#define ZL_IRQ_AFEC1 40
#define ZL_IRQ_CCF 65
#define ZL_IRQ_CCW 64
#define ZL_IRQ_DACC 30
#define ZL_IRQ_EFC 6
#define ZL_IRQ_FPU 61
#define ZL_IRQ_GMAC 39
#define ZL_IRQ_GMAC_Q1 66
#define ZL_IRQ_GMAC_Q2 67
#define ZL_IRQ_GMAC_Q3 71
#define ZL_IRQ_GMAC_Q4 72
#define ZL_IRQ_GMAC_Q5 73
#define ZL_IRQ_HSMCI 18
#define ZL_IRQ_I2SC0 69
#define ZL_IRQ_I2SC1 70
#define ZL_IRQ_ICM 32
#define ZL_IRQ_ISI 59
#define ZL_IRQ_IXC 68
#define ZL_IRQ_MCAN0_INT0 35
#define ZL_IRQ_MCAN0_INT1 36
#define ZL_IRQ_MCAN1_INT0 37
#define ZL_IRQ_MCAN1_INT1 38
#define ZL_IRQ_MLB 53
#define ZL_IRQ_PIOA 10
#define ZL_IRQ_PIOB 11
#define ZL_IRQ_PIOC 12
#define ZL_IRQ_PIOD 16
#define ZL_IRQ_PIOE 17
#define ZL_IRQ_PMC 5
#define ZL_IRQ_PWM0 31
#define ZL_IRQ_PWM1 60
#define ZL_IRQ_QSPI 43
#define ZL_IRQ_RSTC 1
#define ZL_IRQ_RSWDT 63
#define ZL_IRQ_RTC 2
#define ZL_IRQ_RTT 3
#define ZL_IRQ_SDRAMC 62
#define ZL_IRQ_SPI0 21
#define ZL_IRQ_SPI1 42
#define ZL_IRQ_SSC 22
#define ZL_IRQ_SUPC 0
#define ZL_IRQ_TC0 23
#define ZL_IRQ_TC1 24
#define ZL_IRQ_TC10 51
#define ZL_IRQ_TC11 52
#define ZL_IRQ_TC2 25
#define ZL_IRQ_TC3 26
#define ZL_IRQ_TC4 27
#define ZL_IRQ_TC5 28
#define ZL_IRQ_TC6 47
#define ZL_IRQ_TC7 48
#define ZL_IRQ_TC8 49
#define ZL_IRQ_TC9 50
#define ZL_IRQ_TRNG 57
#define ZL_IRQ_TWIHS0 19
#define ZL_IRQ_TWIHS1 20
#define ZL_IRQ_TWIHS2 41
#define ZL_IRQ_UART0 7
#define ZL_IRQ_UART1 8
#define ZL_IRQ_UART2 44
#define ZL_IRQ_UART3 45
#define ZL_IRQ_UART4 46
#define ZL_IRQ_USART0 13
#define ZL_IRQ_USART1 14
#define ZL_IRQ_USART2 15
#define ZL_IRQ_USBHS 34
#define ZL_IRQ_WDT 4
#define ZL_IRQ_XDMAC 58

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 73
#define ZL_VECTOR_COUNT 90

#endif /* ZL_CHIP_INTERRUPTS_H */
