/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：nrf52840（43 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_CCM_AAR 15
#define ZL_IRQ_COMP_LPCOMP 19
#define ZL_IRQ_CRYPTOCELL 42
#define ZL_IRQ_ECB 14
#define ZL_IRQ_FPU 38
#define ZL_IRQ_GPIOTE 6
#define ZL_IRQ_I2S 37
#define ZL_IRQ_MWU 32
#define ZL_IRQ_NFCT 5
#define ZL_IRQ_PDM 29
#define ZL_IRQ_POWER_CLOCK 0
#define ZL_IRQ_PWM0 28
#define ZL_IRQ_PWM1 33
#define ZL_IRQ_PWM2 34
#define ZL_IRQ_PWM3 45
#define ZL_IRQ_QDEC 18
#define ZL_IRQ_QSPI 41
#define ZL_IRQ_RADIO 1
#define ZL_IRQ_RNG 13
#define ZL_IRQ_RTC0 11
#define ZL_IRQ_RTC1 17
#define ZL_IRQ_RTC2 36
#define ZL_IRQ_SAADC 7
#define ZL_IRQ_SPIM0_SPIS0_TWIM0_TWIS0_SPI0_TWI0 3
#define ZL_IRQ_SPIM1_SPIS1_TWIM1_TWIS1_SPI1_TWI1 4
#define ZL_IRQ_SPIM2_SPIS2_SPI2 35
#define ZL_IRQ_SPIM3 47
#define ZL_IRQ_SWI0_EGU0 20
#define ZL_IRQ_SWI1_EGU1 21
#define ZL_IRQ_SWI2_EGU2 22
#define ZL_IRQ_SWI3_EGU3 23
#define ZL_IRQ_SWI4_EGU4 24
#define ZL_IRQ_SWI5_EGU5 25
#define ZL_IRQ_TEMP 12
#define ZL_IRQ_TIMER0 8
#define ZL_IRQ_TIMER1 9
#define ZL_IRQ_TIMER2 10
#define ZL_IRQ_TIMER3 26
#define ZL_IRQ_TIMER4 27
#define ZL_IRQ_UARTE0_UART0 2
#define ZL_IRQ_UARTE1 40
#define ZL_IRQ_USBD 39
#define ZL_IRQ_WDT 16

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 47
#define ZL_VECTOR_COUNT 64

#endif /* ZL_CHIP_INTERRUPTS_H */
