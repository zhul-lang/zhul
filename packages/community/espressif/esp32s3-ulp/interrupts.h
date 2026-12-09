/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ESP32-S3-ULP（12 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_RISCV_START_INT 6
#define ZL_IRQ_SARADC1_DONE_INT 3
#define ZL_IRQ_SARADC2_DONE_INT 4
#define ZL_IRQ_SWD_INT 8
#define ZL_IRQ_SW_INT 7
#define ZL_IRQ_TOUCH_ACTIVE_INT 2
#define ZL_IRQ_TOUCH_APPROACH_LOOP_DONE_INT 10
#define ZL_IRQ_TOUCH_DONE_INT 0
#define ZL_IRQ_TOUCH_INACTIVE_INT 1
#define ZL_IRQ_TOUCH_SCAN_DONE_INT 11
#define ZL_IRQ_TOUCH_TIME_OUT_INT 9
#define ZL_IRQ_TSENS_DONE_INT 5

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 11
#define ZL_VECTOR_COUNT 28

#endif /* ZL_CHIP_INTERRUPTS_H */
