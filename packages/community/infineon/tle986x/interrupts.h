/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：TLE986x（16 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC1_VREF5_Int 3
#define ZL_IRQ_ADC2_Tmr3_Int 2
#define ZL_IRQ_BDRV_CP_Int 14
#define ZL_IRQ_CCU6_SR0_Int 4
#define ZL_IRQ_CCU6_SR1_Int 5
#define ZL_IRQ_CCU6_SR2_Int 6
#define ZL_IRQ_CCU6_SR3_Int 7
#define ZL_IRQ_DMA_Int 15
#define ZL_IRQ_EXINT0_MON_Int 12
#define ZL_IRQ_EXINT1_Int 13
#define ZL_IRQ_GPT1_Int 0
#define ZL_IRQ_GPT2_Int 1
#define ZL_IRQ_SSC1_Int 8
#define ZL_IRQ_SSC2_Int 9
#define ZL_IRQ_UART1_LIN_Tmr2_Int 10
#define ZL_IRQ_UART2_Tmr21_EINT2_Int 11

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 15
#define ZL_VECTOR_COUNT 32

#endif /* ZL_CHIP_INTERRUPTS_H */
