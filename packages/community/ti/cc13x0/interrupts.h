/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：CC13x0（33 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_AON_GPIO_EDGE 0
#define ZL_IRQ_AON_PROG0 116
#define ZL_IRQ_AON_RTC_COMB 16
#define ZL_IRQ_AUX_ADC_IRQ 128
#define ZL_IRQ_AUX_COMB 112
#define ZL_IRQ_AUX_COMPA 124
#define ZL_IRQ_AUX_SWEV0 24
#define ZL_IRQ_AUX_SWEV1 52
#define ZL_IRQ_CRYPTO_RESULT_AVAIL_IRQ 92
#define ZL_IRQ_DMA_DONE_COMB 96
#define ZL_IRQ_DMA_ERR 100
#define ZL_IRQ_FLASH 104
#define ZL_IRQ_GPT0A 60
#define ZL_IRQ_GPT0B 64
#define ZL_IRQ_GPT1A 68
#define ZL_IRQ_GPT1B 72
#define ZL_IRQ_GPT2A 76
#define ZL_IRQ_GPT2B 80
#define ZL_IRQ_GPT3A 84
#define ZL_IRQ_GPT3B 88
#define ZL_IRQ_I2C_IRQ 4
#define ZL_IRQ_I2S_IRQ 48
#define ZL_IRQ_PROG0 120
#define ZL_IRQ_RFC_CMD_ACK 44
#define ZL_IRQ_RFC_CPE_0 36
#define ZL_IRQ_RFC_CPE_1 8
#define ZL_IRQ_RFC_HW_COMB 40
#define ZL_IRQ_SSI0_COMB 28
#define ZL_IRQ_SSI1_COMB 32
#define ZL_IRQ_SWEV0 108
#define ZL_IRQ_TRNG_IRQ 132
#define ZL_IRQ_UART0_COMB 20
#define ZL_IRQ_WDT_IRQ 56

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 132
#define ZL_VECTOR_COUNT 149

#endif /* ZL_CHIP_INTERRUPTS_H */
