/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：CMSDK_CM3（12 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_DUALTIMER 10
#define ZL_IRQ_GPIO0 6
#define ZL_IRQ_GPIO1 7
#define ZL_IRQ_SPI 11
#define ZL_IRQ_TIMER0 8
#define ZL_IRQ_TIMER1 9
#define ZL_IRQ_UART0_RX 0
#define ZL_IRQ_UART1_RX 2
#define ZL_IRQ_UART2_RX 4
#define ZL_IRQ_UART3_RX 18
#define ZL_IRQ_UART4_RX 20
#define ZL_IRQ_WDT 0

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 20
#define ZL_VECTOR_COUNT 37

#endif /* ZL_CHIP_INTERRUPTS_H */
