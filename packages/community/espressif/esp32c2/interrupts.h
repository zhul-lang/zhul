/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：ESP32-C2（42 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_APB_ADC 32
#define ZL_IRQ_APB_CTRL 12
#define ZL_IRQ_ASSIST_DEBUG 40
#define ZL_IRQ_BLE_SEC 10
#define ZL_IRQ_BLE_TIMER 9
#define ZL_IRQ_BT_BB 5
#define ZL_IRQ_BT_BB_NMI 6
#define ZL_IRQ_BT_MAC 4
#define ZL_IRQ_CACHE_IA 25
#define ZL_IRQ_COEX 8
#define ZL_IRQ_DMA_CH0 33
#define ZL_IRQ_ECC 35
#define ZL_IRQ_EFUSE 20
#define ZL_IRQ_ETS_CORE0_PIF_PMS_SIZE 41
#define ZL_IRQ_FROM_CPU_INTR0 36
#define ZL_IRQ_FROM_CPU_INTR1 37
#define ZL_IRQ_FROM_CPU_INTR2 38
#define ZL_IRQ_FROM_CPU_INTR3 39
#define ZL_IRQ_GPIO 13
#define ZL_IRQ_GPIO_NMI 14
#define ZL_IRQ_I2C_EXT0 22
#define ZL_IRQ_I2C_MST 11
#define ZL_IRQ_ICACHE_PRELOAD0 30
#define ZL_IRQ_ICACHE_SYNC0 31
#define ZL_IRQ_LEDC 19
#define ZL_IRQ_LP_TIMER 7
#define ZL_IRQ_RTC_CORE 21
#define ZL_IRQ_SHA 34
#define ZL_IRQ_SPI_INTR_1 15
#define ZL_IRQ_SPI_INTR_2 16
#define ZL_IRQ_SPI_MEM_REJECT_CACHE 29
#define ZL_IRQ_SYSTIMER_TARGET0 26
#define ZL_IRQ_SYSTIMER_TARGET1 27
#define ZL_IRQ_SYSTIMER_TARGET2 28
#define ZL_IRQ_TG0_T0_LEVEL 23
#define ZL_IRQ_TG0_WDT_LEVEL 24
#define ZL_IRQ_UART0 17
#define ZL_IRQ_UART1 18
#define ZL_IRQ_WIFI_BB 3
#define ZL_IRQ_WIFI_MAC 0
#define ZL_IRQ_WIFI_MAC_NMI 1
#define ZL_IRQ_WIFI_PWR 2

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 41
#define ZL_VECTOR_COUNT 58

#endif /* ZL_CHIP_INTERRUPTS_H */
