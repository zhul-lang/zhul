/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：RP2350（44 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC_IRQ_FIFO 35
#define ZL_IRQ_CLOCKS_IRQ 30
#define ZL_IRQ_DMA_IRQ_0 10
#define ZL_IRQ_DMA_IRQ_1 11
#define ZL_IRQ_DMA_IRQ_2 12
#define ZL_IRQ_DMA_IRQ_3 13
#define ZL_IRQ_I2C0_IRQ 36
#define ZL_IRQ_I2C1_IRQ 37
#define ZL_IRQ_IO_IRQ_BANK0 21
#define ZL_IRQ_IO_IRQ_BANK0_NS 22
#define ZL_IRQ_IO_IRQ_QSPI 23
#define ZL_IRQ_IO_IRQ_QSPI_NS 24
#define ZL_IRQ_OTP_IRQ 38
#define ZL_IRQ_PIO0_IRQ_0 15
#define ZL_IRQ_PIO0_IRQ_1 16
#define ZL_IRQ_PIO1_IRQ_0 17
#define ZL_IRQ_PIO1_IRQ_1 18
#define ZL_IRQ_PIO2_IRQ_0 19
#define ZL_IRQ_PIO2_IRQ_1 20
#define ZL_IRQ_PLL_SYS_IRQ 42
#define ZL_IRQ_PLL_USB_IRQ 43
#define ZL_IRQ_POWMAN_IRQ_POW 44
#define ZL_IRQ_POWMAN_IRQ_TIMER 45
#define ZL_IRQ_PWM_IRQ_WRAP_0 8
#define ZL_IRQ_PWM_IRQ_WRAP_1 9
#define ZL_IRQ_SIO_IRQ_BELL 26
#define ZL_IRQ_SIO_IRQ_BELL_NS 28
#define ZL_IRQ_SIO_IRQ_FIFO 25
#define ZL_IRQ_SIO_IRQ_FIFO_NS 27
#define ZL_IRQ_SIO_IRQ_MTIMECMP 29
#define ZL_IRQ_SPI0_IRQ 31
#define ZL_IRQ_SPI1_IRQ 32
#define ZL_IRQ_TIMER0_IRQ_0 0
#define ZL_IRQ_TIMER0_IRQ_1 1
#define ZL_IRQ_TIMER0_IRQ_2 2
#define ZL_IRQ_TIMER0_IRQ_3 3
#define ZL_IRQ_TIMER1_IRQ_0 4
#define ZL_IRQ_TIMER1_IRQ_1 5
#define ZL_IRQ_TIMER1_IRQ_2 6
#define ZL_IRQ_TIMER1_IRQ_3 7
#define ZL_IRQ_TRNG_IRQ 39
#define ZL_IRQ_UART0_IRQ 33
#define ZL_IRQ_UART1_IRQ 34
#define ZL_IRQ_USBCTRL_IRQ 14

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 45
#define ZL_VECTOR_COUNT 62

#endif /* ZL_CHIP_INTERRUPTS_H */
