/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：LPC13Uxx（26 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC 24
#define ZL_IRQ_BOD_IRQ 26
#define ZL_IRQ_CT16B0 16
#define ZL_IRQ_CT16B1 17
#define ZL_IRQ_CT32B0 18
#define ZL_IRQ_CT32B1 19
#define ZL_IRQ_FLASH_IRQ 27
#define ZL_IRQ_GINT0 8
#define ZL_IRQ_GINT1 9
#define ZL_IRQ_I2C 15
#define ZL_IRQ_PIN_INT0 0
#define ZL_IRQ_PIN_INT1 1
#define ZL_IRQ_PIN_INT2 2
#define ZL_IRQ_PIN_INT3 3
#define ZL_IRQ_PIN_INT4 4
#define ZL_IRQ_PIN_INT5 5
#define ZL_IRQ_PIN_INT6 6
#define ZL_IRQ_PIN_INT7 7
#define ZL_IRQ_RIT_IRQ 12
#define ZL_IRQ_SSP0 20
#define ZL_IRQ_SSP1 14
#define ZL_IRQ_USART 21
#define ZL_IRQ_USBWAKEUP 30
#define ZL_IRQ_USB_FIQ 23
#define ZL_IRQ_USB_IRQ 22
#define ZL_IRQ_WWDT 25

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 30
#define ZL_VECTOR_COUNT 47

#endif /* ZL_CHIP_INTERRUPTS_H */
