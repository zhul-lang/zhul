/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：XMC1300（29 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_BCCU0_0 31
#define ZL_IRQ_CCU40_0 21
#define ZL_IRQ_CCU40_1 22
#define ZL_IRQ_CCU40_2 23
#define ZL_IRQ_CCU40_3 24
#define ZL_IRQ_CCU80_0 25
#define ZL_IRQ_CCU80_1 26
#define ZL_IRQ_ERU0_0 3
#define ZL_IRQ_ERU0_1 4
#define ZL_IRQ_ERU0_2 5
#define ZL_IRQ_ERU0_3 6
#define ZL_IRQ_MATH0_0 7
#define ZL_IRQ_POSIF0_0 27
#define ZL_IRQ_POSIF0_1 28
#define ZL_IRQ_SCU_0 0
#define ZL_IRQ_SCU_1 1
#define ZL_IRQ_SCU_2 2
#define ZL_IRQ_USIC0_0 9
#define ZL_IRQ_USIC0_1 10
#define ZL_IRQ_USIC0_2 11
#define ZL_IRQ_USIC0_3 12
#define ZL_IRQ_USIC0_4 13
#define ZL_IRQ_USIC0_5 14
#define ZL_IRQ_VADC0_C0_0 15
#define ZL_IRQ_VADC0_C0_1 16
#define ZL_IRQ_VADC0_G0_0 17
#define ZL_IRQ_VADC0_G0_1 18
#define ZL_IRQ_VADC0_G1_0 19
#define ZL_IRQ_VADC0_G1_1 20

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
