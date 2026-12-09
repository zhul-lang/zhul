/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ESP32-H2（65 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_AES 60
#define ZL_IRQ_APB_ADC 48
#define ZL_IRQ_ASSIST_DEBUG 11
#define ZL_IRQ_BLE_SEC 20
#define ZL_IRQ_BLE_TIMER 19
#define ZL_IRQ_BT_BB 16
#define ZL_IRQ_BT_BB_NMI 17
#define ZL_IRQ_BT_MAC 15
#define ZL_IRQ_CACHE 13
#define ZL_IRQ_COEX 18
#define ZL_IRQ_CPU_PERI_TIMEOUT 14
#define ZL_IRQ_DMA_IN_CH0 53
#define ZL_IRQ_DMA_IN_CH1 54
#define ZL_IRQ_DMA_IN_CH2 55
#define ZL_IRQ_DMA_OUT_CH0 56
#define ZL_IRQ_DMA_OUT_CH1 57
#define ZL_IRQ_DMA_OUT_CH2 58
#define ZL_IRQ_ECC 63
#define ZL_IRQ_ECDSA 64
#define ZL_IRQ_EFUSE 1
#define ZL_IRQ_FROM_CPU_INTR0 7
#define ZL_IRQ_FROM_CPU_INTR1 8
#define ZL_IRQ_FROM_CPU_INTR2 9
#define ZL_IRQ_FROM_CPU_INTR3 10
#define ZL_IRQ_GPIO 22
#define ZL_IRQ_GPIO_NMI 23
#define ZL_IRQ_GPSPI2 59
#define ZL_IRQ_HP_APM_M0 26
#define ZL_IRQ_HP_APM_M1 27
#define ZL_IRQ_HP_APM_M2 28
#define ZL_IRQ_HP_APM_M3 29
#define ZL_IRQ_HP_PERI_TIMEOUT 25
#define ZL_IRQ_I2C_EXT0 39
#define ZL_IRQ_I2C_EXT1 40
#define ZL_IRQ_I2S1 31
#define ZL_IRQ_LEDC 35
#define ZL_IRQ_LP_APM_M0 6
#define ZL_IRQ_LP_BLE_TIMER 3
#define ZL_IRQ_LP_PERI_TIMEOUT 5
#define ZL_IRQ_LP_RTC_TIMER 2
#define ZL_IRQ_LP_WDT 4
#define ZL_IRQ_MCPWM0 49
#define ZL_IRQ_MSPI 30
#define ZL_IRQ_PARL_IO_RX 52
#define ZL_IRQ_PARL_IO_TX 51
#define ZL_IRQ_PAU 24
#define ZL_IRQ_PCNT 50
#define ZL_IRQ_PMU 0
#define ZL_IRQ_RMT 38
#define ZL_IRQ_RSA 62
#define ZL_IRQ_SHA 61
#define ZL_IRQ_SYSTIMER_TARGET0 45
#define ZL_IRQ_SYSTIMER_TARGET1 46
#define ZL_IRQ_SYSTIMER_TARGET2 47
#define ZL_IRQ_TG0_T0_LEVEL 41
#define ZL_IRQ_TG0_WDT_LEVEL 42
#define ZL_IRQ_TG1_T0_LEVEL 43
#define ZL_IRQ_TG1_WDT_LEVEL 44
#define ZL_IRQ_TRACE 12
#define ZL_IRQ_TWAI0 36
#define ZL_IRQ_UART0 33
#define ZL_IRQ_UART1 34
#define ZL_IRQ_UHCI0 32
#define ZL_IRQ_USB_DEVICE 37
#define ZL_IRQ_ZB_MAC 21

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 64
#define ZL_VECTOR_COUNT 81

#endif /* ZL_CHIP_INTERRUPTS_H */
