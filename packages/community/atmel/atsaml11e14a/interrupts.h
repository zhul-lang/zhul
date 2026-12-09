/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ATSAML11E14A（44 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_AC 39
#define ZL_IRQ_ADC_OTHER 37
#define ZL_IRQ_ADC_RESRDY 38
#define ZL_IRQ_DAC_EMPTY 41
#define ZL_IRQ_DAC_UNDERRUN_A 40
#define ZL_IRQ_DMAC_0 11
#define ZL_IRQ_DMAC_1 12
#define ZL_IRQ_DMAC_2 13
#define ZL_IRQ_DMAC_3 14
#define ZL_IRQ_DMAC_OTHER 15
#define ZL_IRQ_EIC_0 3
#define ZL_IRQ_EIC_1 4
#define ZL_IRQ_EIC_2 5
#define ZL_IRQ_EIC_3 6
#define ZL_IRQ_EIC_OTHER 7
#define ZL_IRQ_EVSYS_0 16
#define ZL_IRQ_EVSYS_1 17
#define ZL_IRQ_EVSYS_2 18
#define ZL_IRQ_EVSYS_3 19
#define ZL_IRQ_EVSYS_NSCHK 20
#define ZL_IRQ_FREQM 8
#define ZL_IRQ_NVMCTRL 9
#define ZL_IRQ_PAC 21
#define ZL_IRQ_PORT 10
#define ZL_IRQ_PTC 42
#define ZL_IRQ_RTC 2
#define ZL_IRQ_SERCOM0_0 22
#define ZL_IRQ_SERCOM0_1 23
#define ZL_IRQ_SERCOM0_2 24
#define ZL_IRQ_SERCOM0_OTHER 25
#define ZL_IRQ_SERCOM1_0 26
#define ZL_IRQ_SERCOM1_1 27
#define ZL_IRQ_SERCOM1_2 28
#define ZL_IRQ_SERCOM1_OTHER 29
#define ZL_IRQ_SERCOM2_0 30
#define ZL_IRQ_SERCOM2_1 31
#define ZL_IRQ_SERCOM2_2 32
#define ZL_IRQ_SERCOM2_OTHER 33
#define ZL_IRQ_TC0 34
#define ZL_IRQ_TC1 35
#define ZL_IRQ_TC2 36
#define ZL_IRQ_TRAM 44
#define ZL_IRQ_TRNG 43
#define ZL_IRQ_WDT 1

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 44
#define ZL_VECTOR_COUNT 61

#endif /* ZL_CHIP_INTERRUPTS_H */
