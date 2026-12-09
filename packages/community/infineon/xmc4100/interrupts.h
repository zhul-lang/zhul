/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：XMC4100（66 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_CAN0_0 76
#define ZL_IRQ_CAN0_1 77
#define ZL_IRQ_CAN0_2 78
#define ZL_IRQ_CAN0_3 79
#define ZL_IRQ_CAN0_4 80
#define ZL_IRQ_CAN0_5 81
#define ZL_IRQ_CAN0_6 82
#define ZL_IRQ_CAN0_7 83
#define ZL_IRQ_CCU40_0 44
#define ZL_IRQ_CCU40_1 45
#define ZL_IRQ_CCU40_2 46
#define ZL_IRQ_CCU40_3 47
#define ZL_IRQ_CCU41_0 48
#define ZL_IRQ_CCU41_1 49
#define ZL_IRQ_CCU41_2 50
#define ZL_IRQ_CCU41_3 51
#define ZL_IRQ_CCU80_0 60
#define ZL_IRQ_CCU80_1 61
#define ZL_IRQ_CCU80_2 62
#define ZL_IRQ_CCU80_3 63
#define ZL_IRQ_DAC0_0 42
#define ZL_IRQ_DAC0_1 43
#define ZL_IRQ_ERU0_0 1
#define ZL_IRQ_ERU0_1 2
#define ZL_IRQ_ERU0_2 3
#define ZL_IRQ_ERU0_3 4
#define ZL_IRQ_ERU1_0 5
#define ZL_IRQ_ERU1_1 6
#define ZL_IRQ_ERU1_2 7
#define ZL_IRQ_ERU1_3 8
#define ZL_IRQ_FCE0_0 104
#define ZL_IRQ_GPDMA0_0 105
#define ZL_IRQ_HRPWM_0 72
#define ZL_IRQ_HRPWM_1 73
#define ZL_IRQ_HRPWM_2 74
#define ZL_IRQ_HRPWM_3 75
#define ZL_IRQ_LEDTS0_0 102
#define ZL_IRQ_PMU0_0 12
#define ZL_IRQ_POSIF0_0 68
#define ZL_IRQ_POSIF0_1 69
#define ZL_IRQ_SCU_0 0
#define ZL_IRQ_USB0_0 107
#define ZL_IRQ_USIC0_0 84
#define ZL_IRQ_USIC0_1 85
#define ZL_IRQ_USIC0_2 86
#define ZL_IRQ_USIC0_3 87
#define ZL_IRQ_USIC0_4 88
#define ZL_IRQ_USIC0_5 89
#define ZL_IRQ_USIC1_0 90
#define ZL_IRQ_USIC1_1 91
#define ZL_IRQ_USIC1_2 92
#define ZL_IRQ_USIC1_3 93
#define ZL_IRQ_USIC1_4 94
#define ZL_IRQ_USIC1_5 95
#define ZL_IRQ_VADC0_C0_0 14
#define ZL_IRQ_VADC0_C0_1 15
#define ZL_IRQ_VADC0_C0_2 16
#define ZL_IRQ_VADC0_C0_3 17
#define ZL_IRQ_VADC0_G0_0 18
#define ZL_IRQ_VADC0_G0_1 19
#define ZL_IRQ_VADC0_G0_2 20
#define ZL_IRQ_VADC0_G0_3 21
#define ZL_IRQ_VADC0_G1_0 22
#define ZL_IRQ_VADC0_G1_1 23
#define ZL_IRQ_VADC0_G1_2 24
#define ZL_IRQ_VADC0_G1_3 25

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 107
#define ZL_VECTOR_COUNT 124

#endif /* ZL_CHIP_INTERRUPTS_H */
