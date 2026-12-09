/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ESP32-C6（77 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_AES 73
#define ZL_IRQ_APB_SARADC 60
#define ZL_IRQ_ASSIST_DEBUG 26
#define ZL_IRQ_BLE_SEC 10
#define ZL_IRQ_BLE_TIMER 9
#define ZL_IRQ_BT_BB 5
#define ZL_IRQ_BT_BB_NMI 6
#define ZL_IRQ_BT_MAC 4
#define ZL_IRQ_CACHE 28
#define ZL_IRQ_COEX 8
#define ZL_IRQ_CPU_PERI_TIMEOUT 29
#define ZL_IRQ_DMA_IN_CH0 66
#define ZL_IRQ_DMA_IN_CH1 67
#define ZL_IRQ_DMA_IN_CH2 68
#define ZL_IRQ_DMA_OUT_CH0 69
#define ZL_IRQ_DMA_OUT_CH1 70
#define ZL_IRQ_DMA_OUT_CH2 71
#define ZL_IRQ_ECC 76
#define ZL_IRQ_EFUSE 14
#define ZL_IRQ_FROM_CPU_INTR0 22
#define ZL_IRQ_FROM_CPU_INTR1 23
#define ZL_IRQ_FROM_CPU_INTR2 24
#define ZL_IRQ_FROM_CPU_INTR3 25
#define ZL_IRQ_GPIO 30
#define ZL_IRQ_GPIO_NMI 31
#define ZL_IRQ_HP_APM_M0 35
#define ZL_IRQ_HP_APM_M1 36
#define ZL_IRQ_HP_APM_M2 37
#define ZL_IRQ_HP_APM_M3 38
#define ZL_IRQ_HP_PERI_TIMEOUT 33
#define ZL_IRQ_I2C_EXT0 50
#define ZL_IRQ_I2C_MASTER 11
#define ZL_IRQ_I2S1 41
#define ZL_IRQ_LEDC 45
#define ZL_IRQ_LP_APM0 39
#define ZL_IRQ_LP_APM_M0 20
#define ZL_IRQ_LP_APM_M1 21
#define ZL_IRQ_LP_I2C 17
#define ZL_IRQ_LP_PERI_TIMEOUT 19
#define ZL_IRQ_LP_RTC_TIMER 15
#define ZL_IRQ_LP_TIMER 7
#define ZL_IRQ_LP_UART 16
#define ZL_IRQ_LP_WDT 18
#define ZL_IRQ_MCPWM0 61
#define ZL_IRQ_MODEM_PERI_TIMEOUT 34
#define ZL_IRQ_MSPI 40
#define ZL_IRQ_PARL_IO 63
#define ZL_IRQ_PAU 32
#define ZL_IRQ_PCNT 62
#define ZL_IRQ_PMU 13
#define ZL_IRQ_RMT 49
#define ZL_IRQ_RSA 75
#define ZL_IRQ_SHA 74
#define ZL_IRQ_SLC0 64
#define ZL_IRQ_SLC1 65
#define ZL_IRQ_SPI2 72
#define ZL_IRQ_SYSTIMER_TARGET0 57
#define ZL_IRQ_SYSTIMER_TARGET1 58
#define ZL_IRQ_SYSTIMER_TARGET2 59
#define ZL_IRQ_TG0_T0_LEVEL 51
#define ZL_IRQ_TG0_T1_LEVEL 52
#define ZL_IRQ_TG0_WDT_LEVEL 53
#define ZL_IRQ_TG1_T0_LEVEL 54
#define ZL_IRQ_TG1_T1_LEVEL 55
#define ZL_IRQ_TG1_WDT_LEVEL 56
#define ZL_IRQ_TRACE 27
#define ZL_IRQ_TWAI0 46
#define ZL_IRQ_TWAI1 47
#define ZL_IRQ_UART0 43
#define ZL_IRQ_UART1 44
#define ZL_IRQ_UHCI0 42
#define ZL_IRQ_USB_DEVICE 48
#define ZL_IRQ_WIFI_BB 3
#define ZL_IRQ_WIFI_MAC 0
#define ZL_IRQ_WIFI_MAC_NMI 1
#define ZL_IRQ_WIFI_PWR 2
#define ZL_IRQ_ZB_MAC 12

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 76
#define ZL_VECTOR_COUNT 93

#endif /* ZL_CHIP_INTERRUPTS_H */
