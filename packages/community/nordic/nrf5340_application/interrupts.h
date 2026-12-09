/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：nrf5340_application（41 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_CACHE 1
#define ZL_IRQ_CLOCK_POWER 5
#define ZL_IRQ_COMP_LPCOMP 26
#define ZL_IRQ_CRYPTOCELL 68
#define ZL_IRQ_EGU0 27
#define ZL_IRQ_EGU1 28
#define ZL_IRQ_EGU2 29
#define ZL_IRQ_EGU3 30
#define ZL_IRQ_EGU4 31
#define ZL_IRQ_EGU5 32
#define ZL_IRQ_FPU 0
#define ZL_IRQ_GPIOTE0 13
#define ZL_IRQ_GPIOTE1 47
#define ZL_IRQ_I2S0 40
#define ZL_IRQ_IPC 42
#define ZL_IRQ_KMU 57
#define ZL_IRQ_NFCT 45
#define ZL_IRQ_PDM0 38
#define ZL_IRQ_PWM0 33
#define ZL_IRQ_PWM1 34
#define ZL_IRQ_PWM2 35
#define ZL_IRQ_PWM3 36
#define ZL_IRQ_QDEC0 51
#define ZL_IRQ_QDEC1 52
#define ZL_IRQ_QSPI 43
#define ZL_IRQ_RTC0 20
#define ZL_IRQ_RTC1 21
#define ZL_IRQ_SAADC 14
#define ZL_IRQ_SERIAL0 8
#define ZL_IRQ_SERIAL1 9
#define ZL_IRQ_SERIAL2 11
#define ZL_IRQ_SERIAL3 12
#define ZL_IRQ_SPIM4 10
#define ZL_IRQ_SPU 3
#define ZL_IRQ_TIMER0 15
#define ZL_IRQ_TIMER1 16
#define ZL_IRQ_TIMER2 17
#define ZL_IRQ_USBD 54
#define ZL_IRQ_USBREGULATOR 55
#define ZL_IRQ_WDT0 24
#define ZL_IRQ_WDT1 25

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 68
#define ZL_VECTOR_COUNT 85

#endif /* ZL_CHIP_INTERRUPTS_H */
