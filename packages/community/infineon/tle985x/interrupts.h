/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：TLE985x（23 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_INTISR0 0
#define ZL_IRQ_INTISR1 1
#define ZL_IRQ_INTISR10 10
#define ZL_IRQ_INTISR11 11
#define ZL_IRQ_INTISR12 12
#define ZL_IRQ_INTISR13 13
#define ZL_IRQ_INTISR14 14
#define ZL_IRQ_INTISR15 15
#define ZL_IRQ_INTISR17 17
#define ZL_IRQ_INTISR18 18
#define ZL_IRQ_INTISR19 19
#define ZL_IRQ_INTISR2 2
#define ZL_IRQ_INTISR20 20
#define ZL_IRQ_INTISR21 21
#define ZL_IRQ_INTISR22 22
#define ZL_IRQ_INTISR23 23
#define ZL_IRQ_INTISR3 3
#define ZL_IRQ_INTISR4 4
#define ZL_IRQ_INTISR5 5
#define ZL_IRQ_INTISR6 6
#define ZL_IRQ_INTISR7 7
#define ZL_IRQ_INTISR8 8
#define ZL_IRQ_INTISR9 9

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 23
#define ZL_VECTOR_COUNT 40

#endif /* ZL_CHIP_INTERRUPTS_H */
