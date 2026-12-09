/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：RP2040（26 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC_IRQ_FIFO 22
#define ZL_IRQ_CLOCKS_IRQ 17
#define ZL_IRQ_DMA_IRQ_0 11
#define ZL_IRQ_DMA_IRQ_1 12
#define ZL_IRQ_I2C0_IRQ 23
#define ZL_IRQ_I2C1_IRQ 24
#define ZL_IRQ_IO_IRQ_BANK0 13
#define ZL_IRQ_IO_IRQ_QSPI 14
#define ZL_IRQ_PIO0_IRQ_0 7
#define ZL_IRQ_PIO0_IRQ_1 8
#define ZL_IRQ_PIO1_IRQ_0 9
#define ZL_IRQ_PIO1_IRQ_1 10
#define ZL_IRQ_PWM_IRQ_WRAP 4
#define ZL_IRQ_RTC_IRQ 25
#define ZL_IRQ_SIO_IRQ_PROC0 15
#define ZL_IRQ_SIO_IRQ_PROC1 16
#define ZL_IRQ_SPI0_IRQ 18
#define ZL_IRQ_SPI1_IRQ 19
#define ZL_IRQ_TIMER_IRQ_0 0
#define ZL_IRQ_TIMER_IRQ_1 1
#define ZL_IRQ_TIMER_IRQ_2 2
#define ZL_IRQ_TIMER_IRQ_3 3
#define ZL_IRQ_UART0_IRQ 20
#define ZL_IRQ_UART1_IRQ 21
#define ZL_IRQ_USBCTRL_IRQ 5
#define ZL_IRQ_XIP_IRQ 6

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 25
#define ZL_VECTOR_COUNT 42

#endif /* ZL_CHIP_INTERRUPTS_H */
