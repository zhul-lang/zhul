/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ATSAMD21J17D（28 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_AC 24
#define ZL_IRQ_ADC 23
#define ZL_IRQ_DAC 25
#define ZL_IRQ_DMAC 6
#define ZL_IRQ_EIC 4
#define ZL_IRQ_EVSYS 8
#define ZL_IRQ_I2S 27
#define ZL_IRQ_NVMCTRL 5
#define ZL_IRQ_PM 0
#define ZL_IRQ_RTC 3
#define ZL_IRQ_SERCOM0 9
#define ZL_IRQ_SERCOM1 10
#define ZL_IRQ_SERCOM2 11
#define ZL_IRQ_SERCOM3 12
#define ZL_IRQ_SERCOM4 13
#define ZL_IRQ_SERCOM5 14
#define ZL_IRQ_SYSCTRL 1
#define ZL_IRQ_TC3 18
#define ZL_IRQ_TC4 19
#define ZL_IRQ_TC5 20
#define ZL_IRQ_TC6 21
#define ZL_IRQ_TC7 22
#define ZL_IRQ_TCC0 15
#define ZL_IRQ_TCC1 16
#define ZL_IRQ_TCC2 17
#define ZL_IRQ_TCC3 29
#define ZL_IRQ_USB 7
#define ZL_IRQ_WDT 2

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 29
#define ZL_VECTOR_COUNT 46

#endif /* ZL_CHIP_INTERRUPTS_H */
