/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：GD32VF103（58 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 生成器警告（非致命；SVD 自己写错、按厂商文档更正 —— 出处见注释）：
   - WWDGT：SVD 的 <value>=0 与厂商头冲突，按 厂商 gd32vf103.h 的 IRQn_Type（WWDGT_IRQn = 19，riscv-mcu/GD32VF103_Firmware_Library） 更正为 19
*/
/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0_1 37
#define ZL_IRQ_CAN0_EWMC 41
#define ZL_IRQ_CAN0_RX0 39
#define ZL_IRQ_CAN0_RX1 40
#define ZL_IRQ_CAN0_TX 38
#define ZL_IRQ_CAN1_EWMC 85
#define ZL_IRQ_CAN1_RX0 83
#define ZL_IRQ_CAN1_RX1 84
#define ZL_IRQ_CAN1_TX 82
#define ZL_IRQ_DMA0_Channel0 30
#define ZL_IRQ_DMA0_Channel1 31
#define ZL_IRQ_DMA0_Channel2 32
#define ZL_IRQ_DMA0_Channel3 33
#define ZL_IRQ_DMA0_Channel4 34
#define ZL_IRQ_DMA0_Channel5 35
#define ZL_IRQ_DMA0_Channel6 36
#define ZL_IRQ_DMA1_Channel0 75
#define ZL_IRQ_DMA1_Channel1 76
#define ZL_IRQ_DMA1_Channel2 77
#define ZL_IRQ_DMA1_Channel3 78
#define ZL_IRQ_DMA1_Channel4 79
#define ZL_IRQ_EXTI_Line0 25
#define ZL_IRQ_EXTI_Line1 26
#define ZL_IRQ_EXTI_Line2 27
#define ZL_IRQ_EXTI_Line3 28
#define ZL_IRQ_EXTI_Line4 29
#define ZL_IRQ_EXTI_line15_10 59
#define ZL_IRQ_EXTI_line9_5 42
#define ZL_IRQ_FMC 23
#define ZL_IRQ_I2C0_ER 51
#define ZL_IRQ_I2C0_EV 50
#define ZL_IRQ_I2C1_ER 53
#define ZL_IRQ_I2C1_EV 52
#define ZL_IRQ_RCU 24
#define ZL_IRQ_RTC 22
#define ZL_IRQ_RTC_Alarm 60
#define ZL_IRQ_SPI0 54
#define ZL_IRQ_SPI1 55
#define ZL_IRQ_SPI2 70
#define ZL_IRQ_TIMER0_BRK 43
#define ZL_IRQ_TIMER0_Channel 46
#define ZL_IRQ_TIMER0_TRG_CMT 45
#define ZL_IRQ_TIMER0_UP 44
#define ZL_IRQ_TIMER1 47
#define ZL_IRQ_TIMER2 48
#define ZL_IRQ_TIMER3 49
#define ZL_IRQ_TIMER4 69
#define ZL_IRQ_TIMER5 73
#define ZL_IRQ_TIMER6 74
#define ZL_IRQ_Tamper 21
#define ZL_IRQ_UART3 71
#define ZL_IRQ_UART4 72
#define ZL_IRQ_USART0 56
#define ZL_IRQ_USART1 57
#define ZL_IRQ_USART2 58
#define ZL_IRQ_USBFS 86
#define ZL_IRQ_USBFS_WKUP 61
/* WWDGT：SVD 的 <value>=0 与厂商头冲突，按 厂商 gd32vf103.h 的 IRQn_Type（WWDGT_IRQn = 19，riscv-mcu/GD32VF103_Firmware_Library） 更正为 19 */
#define ZL_IRQ_WWDGT 19

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 86
#define ZL_VECTOR_COUNT 103

#endif /* ZL_CHIP_INTERRUPTS_H */
