/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MKE15Z7（32 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC0 15
#define ZL_IRQ_ADC1 30
#define ZL_IRQ_CMP0 16
#define ZL_IRQ_CMP1 21
#define ZL_IRQ_DMA0_04 0
#define ZL_IRQ_DMA0_15 1
#define ZL_IRQ_DMA0_26 2
#define ZL_IRQ_DMA0_37 3
#define ZL_IRQ_DMA_Error 4
#define ZL_IRQ_FLEXIO 23
#define ZL_IRQ_FTFE 5
#define ZL_IRQ_FTM0 17
#define ZL_IRQ_FTM1 18
#define ZL_IRQ_FTM2 19
#define ZL_IRQ_LPI2C0 8
#define ZL_IRQ_LPI2C1 9
#define ZL_IRQ_LPIT0 22
#define ZL_IRQ_LPSPI0 10
#define ZL_IRQ_LPSPI1 11
#define ZL_IRQ_LPUART0 12
#define ZL_IRQ_LPUART1 13
#define ZL_IRQ_LPUART2 14
#define ZL_IRQ_LVD_LVW 6
#define ZL_IRQ_PDB0 25
#define ZL_IRQ_PORTAE 7
#define ZL_IRQ_PORTBCD 26
#define ZL_IRQ_PWT_LPTMR0 29
#define ZL_IRQ_RCM 31
#define ZL_IRQ_RTC 20
#define ZL_IRQ_SCG 27
#define ZL_IRQ_TSI 24
#define ZL_IRQ_WDOG_EWM 28

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
