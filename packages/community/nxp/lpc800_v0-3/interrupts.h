/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：LPC800（21 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_BOD 13
#define ZL_IRQ_CMP 11
#define ZL_IRQ_FLASH_IRQ 14
#define ZL_IRQ_I2C 8
#define ZL_IRQ_MRT 10
#define ZL_IRQ_PININT0 24
#define ZL_IRQ_PININT1 25
#define ZL_IRQ_PININT2 26
#define ZL_IRQ_PININT3 27
#define ZL_IRQ_PININT4 28
#define ZL_IRQ_PININT5 29
#define ZL_IRQ_PININT6 30
#define ZL_IRQ_PININT7 31
#define ZL_IRQ_SCT 9
#define ZL_IRQ_SPI0 0
#define ZL_IRQ_SPI1 1
#define ZL_IRQ_UART0 3
#define ZL_IRQ_UART1 4
#define ZL_IRQ_UART2 5
#define ZL_IRQ_WDT 12
#define ZL_IRQ_WKT 15

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 31
#define ZL_VECTOR_COUNT 48

#endif /* ZL_CHIP_INTERRUPTS_H */
