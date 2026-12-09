/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ATSAML22N16A（25 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_AC 21
#define ZL_IRQ_ADC 20
#define ZL_IRQ_AES 24
#define ZL_IRQ_DMAC 7
#define ZL_IRQ_EIC 3
#define ZL_IRQ_EVSYS 8
#define ZL_IRQ_FREQM 4
#define ZL_IRQ_NVMCTRL 6
#define ZL_IRQ_RTC 2
#define ZL_IRQ_SERCOM0 9
#define ZL_IRQ_SERCOM1 10
#define ZL_IRQ_SERCOM2 11
#define ZL_IRQ_SERCOM3 12
#define ZL_IRQ_SERCOM4 13
#define ZL_IRQ_SERCOM5 14
#define ZL_IRQ_SLCD 23
#define ZL_IRQ_SYSTEM 0
#define ZL_IRQ_TC0 16
#define ZL_IRQ_TC1 17
#define ZL_IRQ_TC2 18
#define ZL_IRQ_TC3 19
#define ZL_IRQ_TCC0 15
#define ZL_IRQ_TRNG 25
#define ZL_IRQ_USB 5
#define ZL_IRQ_WDT 1

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 25
#define ZL_VECTOR_COUNT 42

#endif /* ZL_CHIP_INTERRUPTS_H */
