/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：nrf5340_network（20 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_AAR_CCM 14
#define ZL_IRQ_CLOCK_POWER 5
#define ZL_IRQ_ECB 13
#define ZL_IRQ_EGU0 20
#define ZL_IRQ_GPIOTE 10
#define ZL_IRQ_IPC 18
#define ZL_IRQ_RADIO 8
#define ZL_IRQ_RNG 9
#define ZL_IRQ_RTC0 17
#define ZL_IRQ_RTC1 22
#define ZL_IRQ_SERIAL0 19
#define ZL_IRQ_SWI0 26
#define ZL_IRQ_SWI1 27
#define ZL_IRQ_SWI2 28
#define ZL_IRQ_SWI3 29
#define ZL_IRQ_TEMP 16
#define ZL_IRQ_TIMER0 12
#define ZL_IRQ_TIMER1 24
#define ZL_IRQ_TIMER2 25
#define ZL_IRQ_WDT 11

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 29
#define ZL_VECTOR_COUNT 46

#endif /* ZL_CHIP_INTERRUPTS_H */
