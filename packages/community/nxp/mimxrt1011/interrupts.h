/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：MIMXRT1011（80 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_ADC1 67
#define ZL_IRQ_ADC_ETC_ERROR_IRQ 79
#define ZL_IRQ_ADC_ETC_IRQ0 75
#define ZL_IRQ_ADC_ETC_IRQ1 76
#define ZL_IRQ_ADC_ETC_IRQ2 77
#define ZL_IRQ_ADC_ETC_IRQ3 78
#define ZL_IRQ_CCM_1 42
#define ZL_IRQ_CCM_2 43
#define ZL_IRQ_CORE 19
#define ZL_IRQ_CSU 49
#define ZL_IRQ_CTI0_ERROR 17
#define ZL_IRQ_CTI1_ERROR 18
#define ZL_IRQ_DCDC 69
#define ZL_IRQ_DCP 50
#define ZL_IRQ_DCP_VMI 51
#define ZL_IRQ_DMA0 0
#define ZL_IRQ_DMA1 1
#define ZL_IRQ_DMA10 10
#define ZL_IRQ_DMA11 11
#define ZL_IRQ_DMA12 12
#define ZL_IRQ_DMA13 13
#define ZL_IRQ_DMA14 14
#define ZL_IRQ_DMA15 15
#define ZL_IRQ_DMA2 2
#define ZL_IRQ_DMA3 3
#define ZL_IRQ_DMA4 4
#define ZL_IRQ_DMA5 5
#define ZL_IRQ_DMA6 6
#define ZL_IRQ_DMA7 7
#define ZL_IRQ_DMA8 8
#define ZL_IRQ_DMA9 9
#define ZL_IRQ_DMA_ERROR 16
#define ZL_IRQ_EWM 44
#define ZL_IRQ_FLEXIO1 68
#define ZL_IRQ_FLEXRAM 27
#define ZL_IRQ_FLEXSPI 26
#define ZL_IRQ_GPC 66
#define ZL_IRQ_GPIO1_Combined_0_15 70
#define ZL_IRQ_GPIO1_Combined_16_31 71
#define ZL_IRQ_GPIO2_Combined_0_15 72
#define ZL_IRQ_GPIO5_Combined_0_15 73
#define ZL_IRQ_GPR_IRQ 41
#define ZL_IRQ_GPT1 30
#define ZL_IRQ_GPT2 31
#define ZL_IRQ_KPP 39
#define ZL_IRQ_LPI2C1 28
#define ZL_IRQ_LPI2C2 29
#define ZL_IRQ_LPSPI1 32
#define ZL_IRQ_LPSPI2 33
#define ZL_IRQ_LPUART1 20
#define ZL_IRQ_LPUART2 21
#define ZL_IRQ_LPUART3 22
#define ZL_IRQ_LPUART4 23
#define ZL_IRQ_PIT 24
#define ZL_IRQ_PMU 61
#define ZL_IRQ_PWM1_0 34
#define ZL_IRQ_PWM1_1 35
#define ZL_IRQ_PWM1_2 36
#define ZL_IRQ_PWM1_3 37
#define ZL_IRQ_PWM1_FAULT 38
#define ZL_IRQ_RTWDOG 57
#define ZL_IRQ_Reserved68 52
#define ZL_IRQ_Reserved70 54
#define ZL_IRQ_Reserved71 55
#define ZL_IRQ_SAI1 56
#define ZL_IRQ_SAI3_RX 58
#define ZL_IRQ_SAI3_TX 59
#define ZL_IRQ_SNVS_HP_WRAPPER 46
#define ZL_IRQ_SNVS_HP_WRAPPER_TZ 47
#define ZL_IRQ_SNVS_LP_WRAPPER 48
#define ZL_IRQ_SPDIF 60
#define ZL_IRQ_SRC 40
#define ZL_IRQ_TEMP_LOW_HIGH 63
#define ZL_IRQ_TEMP_PANIC 64
#define ZL_IRQ_TRNG 53
#define ZL_IRQ_USB_OTG1 25
#define ZL_IRQ_USB_PHY 65
#define ZL_IRQ_WDOG1 74
#define ZL_IRQ_WDOG2 45
#define ZL_IRQ_XBAR1_IRQ_0_1_2_3 62

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 79
#define ZL_VECTOR_COUNT 96

#endif /* ZL_CHIP_INTERRUPTS_H */
