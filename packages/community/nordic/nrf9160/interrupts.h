/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：nrf9160（31 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_CLOCK_POWER 5
#define ZL_IRQ_CRYPTOCELL 64
#define ZL_IRQ_EGU0 27
#define ZL_IRQ_EGU1 28
#define ZL_IRQ_EGU2 29
#define ZL_IRQ_EGU3 30
#define ZL_IRQ_EGU4 31
#define ZL_IRQ_EGU5 32
#define ZL_IRQ_FPU 44
#define ZL_IRQ_GPIOTE0 13
#define ZL_IRQ_GPIOTE1 49
#define ZL_IRQ_I2S 40
#define ZL_IRQ_IPC 42
#define ZL_IRQ_KMU 57
#define ZL_IRQ_PDM 38
#define ZL_IRQ_PWM0 33
#define ZL_IRQ_PWM1 34
#define ZL_IRQ_PWM2 35
#define ZL_IRQ_PWM3 36
#define ZL_IRQ_RTC0 20
#define ZL_IRQ_RTC1 21
#define ZL_IRQ_SAADC 14
#define ZL_IRQ_SPU 3
#define ZL_IRQ_TIMER0 15
#define ZL_IRQ_TIMER1 16
#define ZL_IRQ_TIMER2 17
#define ZL_IRQ_UARTE0_SPIM0_SPIS0_TWIM0_TWIS0 8
#define ZL_IRQ_UARTE1_SPIM1_SPIS1_TWIM1_TWIS1 9
#define ZL_IRQ_UARTE2_SPIM2_SPIS2_TWIM2_TWIS2 10
#define ZL_IRQ_UARTE3_SPIM3_SPIS3_TWIM3_TWIS3 11
#define ZL_IRQ_WDT 24

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 64
#define ZL_VECTOR_COUNT 81

#endif /* ZL_CHIP_INTERRUPTS_H */
