/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：XMC1400（32 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_IRQ0 0
#define ZL_IRQ_IRQ1 1
#define ZL_IRQ_IRQ10 10
#define ZL_IRQ_IRQ11 11
#define ZL_IRQ_IRQ12 12
#define ZL_IRQ_IRQ13 13
#define ZL_IRQ_IRQ14 14
#define ZL_IRQ_IRQ15 15
#define ZL_IRQ_IRQ16 16
#define ZL_IRQ_IRQ17 17
#define ZL_IRQ_IRQ18 18
#define ZL_IRQ_IRQ19 19
#define ZL_IRQ_IRQ2 2
#define ZL_IRQ_IRQ20 20
#define ZL_IRQ_IRQ21 21
#define ZL_IRQ_IRQ22 22
#define ZL_IRQ_IRQ23 23
#define ZL_IRQ_IRQ24 24
#define ZL_IRQ_IRQ25 25
#define ZL_IRQ_IRQ26 26
#define ZL_IRQ_IRQ27 27
#define ZL_IRQ_IRQ28 28
#define ZL_IRQ_IRQ29 29
#define ZL_IRQ_IRQ3 3
#define ZL_IRQ_IRQ30 30
#define ZL_IRQ_IRQ31 31
#define ZL_IRQ_IRQ4 4
#define ZL_IRQ_IRQ5 5
#define ZL_IRQ_IRQ6 6
#define ZL_IRQ_IRQ7 7
#define ZL_IRQ_IRQ8 8
#define ZL_IRQ_IRQ9 9

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
