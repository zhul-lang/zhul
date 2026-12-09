/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ESP32-C6-LP（7 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_LP_APM_M0 20
#define ZL_IRQ_LP_APM_M1 21
#define ZL_IRQ_LP_I2C 17
#define ZL_IRQ_LP_PERI_TIMEOUT 19
#define ZL_IRQ_LP_TIMER 7
#define ZL_IRQ_LP_UART 16
#define ZL_IRQ_LP_WDT 18

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 21
#define ZL_VECTOR_COUNT 38

#endif /* ZL_CHIP_INTERRUPTS_H */
