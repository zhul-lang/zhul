/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：R7FA2A1AB（32 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_IEL0 0
#define ZL_IRQ_IEL1 1
#define ZL_IRQ_IEL10 10
#define ZL_IRQ_IEL11 11
#define ZL_IRQ_IEL12 12
#define ZL_IRQ_IEL13 13
#define ZL_IRQ_IEL14 14
#define ZL_IRQ_IEL15 15
#define ZL_IRQ_IEL16 16
#define ZL_IRQ_IEL17 17
#define ZL_IRQ_IEL18 18
#define ZL_IRQ_IEL19 19
#define ZL_IRQ_IEL2 2
#define ZL_IRQ_IEL20 20
#define ZL_IRQ_IEL21 21
#define ZL_IRQ_IEL22 22
#define ZL_IRQ_IEL23 23
#define ZL_IRQ_IEL24 24
#define ZL_IRQ_IEL25 25
#define ZL_IRQ_IEL26 26
#define ZL_IRQ_IEL27 27
#define ZL_IRQ_IEL28 28
#define ZL_IRQ_IEL29 29
#define ZL_IRQ_IEL3 3
#define ZL_IRQ_IEL30 30
#define ZL_IRQ_IEL31 31
#define ZL_IRQ_IEL4 4
#define ZL_IRQ_IEL5 5
#define ZL_IRQ_IEL6 6
#define ZL_IRQ_IEL7 7
#define ZL_IRQ_IEL8 8
#define ZL_IRQ_IEL9 9

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
