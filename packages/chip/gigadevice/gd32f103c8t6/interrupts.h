/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：GD32F10x_MD（43 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0_1 18
#define ZL_IRQ_CAN0_EWMC 22
#define ZL_IRQ_CAN0_RX1 21
#define ZL_IRQ_DMA0_Channel0 11
#define ZL_IRQ_DMA0_Channel1 12
#define ZL_IRQ_DMA0_Channel2 13
#define ZL_IRQ_DMA0_Channel3 14
#define ZL_IRQ_DMA0_Channel4 15
#define ZL_IRQ_DMA0_Channel5 16
#define ZL_IRQ_DMA0_Channel6 17
#define ZL_IRQ_EXMC 48
#define ZL_IRQ_EXTI_Line0 6
#define ZL_IRQ_EXTI_Line1 7
#define ZL_IRQ_EXTI_Line2 8
#define ZL_IRQ_EXTI_Line3 9
#define ZL_IRQ_EXTI_Line4 10
#define ZL_IRQ_EXTI_line15_10 40
#define ZL_IRQ_EXTI_line9_5 23
#define ZL_IRQ_FMC 4
#define ZL_IRQ_I2C0_ER 32
#define ZL_IRQ_I2C0_EV 31
#define ZL_IRQ_I2C1_ER 34
#define ZL_IRQ_I2C1_EV 33
#define ZL_IRQ_RCU 5
#define ZL_IRQ_RTC 3
#define ZL_IRQ_RTC_Alarm 41
#define ZL_IRQ_SPI0 35
#define ZL_IRQ_SPI1 36
#define ZL_IRQ_TIMER0_BRK 24
#define ZL_IRQ_TIMER0_Channel 27
#define ZL_IRQ_TIMER0_TRG_CMT 26
#define ZL_IRQ_TIMER0_UP 25
#define ZL_IRQ_TIMER1 28
#define ZL_IRQ_TIMER2 29
#define ZL_IRQ_TIMER3 30
#define ZL_IRQ_Tamper 2
#define ZL_IRQ_USART0 37
#define ZL_IRQ_USART1 38
#define ZL_IRQ_USART2 39
#define ZL_IRQ_USBD_HP_CAN0_TX 19
#define ZL_IRQ_USBD_LP_CAN0_RX0 20
#define ZL_IRQ_USBD_WKUP 42
#define ZL_IRQ_WWDGT 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 48
#define ZL_VECTOR_COUNT 65

#endif /* ZL_CHIP_INTERRUPTS_H */
