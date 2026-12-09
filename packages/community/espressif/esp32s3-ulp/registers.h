/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：ESP32-S3-ULP（CPU RV32IMC，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[63];
  volatile uint32_t RTC_ULP_CP_TIMER;
  volatile uint32_t RTC_ULP_CP_CTRL;
  volatile uint32_t RTC_COCPU_CTRL;
  volatile uint32_t RESERVED_108[11];
  volatile uint32_t RTC_ULP_CP_TIMER_1;
} zl_rtc_cntl_t;

#define ZL_RTC_CNTL ((zl_rtc_cntl_t *)0x00008000u)
typedef struct {
  volatile uint32_t SCL_LOW;
  volatile uint32_t CTRL;
  volatile uint32_t STATUS;
  volatile uint32_t TO;
  volatile uint32_t SLAVE_ADDR;
  volatile uint32_t SCL_HIGH;
  volatile uint32_t SDA_DUTY;
  volatile uint32_t SCL_START_PERIOD;
  volatile uint32_t SCL_STOP_PERIOD;
  volatile uint32_t INT_CLR;
  volatile uint32_t INT_RAW;
  volatile uint32_t INT_ST;
  volatile uint32_t INT_ENA;
  volatile uint32_t DATA;
  volatile uint32_t CMD0;
  volatile uint32_t CMD1;
  volatile uint32_t CMD2;
  volatile uint32_t CMD3;
  volatile uint32_t CMD4;
  volatile uint32_t CMD5;
  volatile uint32_t CMD6;
  volatile uint32_t CMD7;
  volatile uint32_t CMD8;
  volatile uint32_t CMD9;
  volatile uint32_t CMD10;
  volatile uint32_t CMD11;
  volatile uint32_t CMD12;
  volatile uint32_t CMD13;
  volatile uint32_t CMD14;
  volatile uint32_t CMD15;
  volatile uint32_t RESERVED_78[33];
  volatile uint32_t DATE;
} zl_rtc_i2c_t;

#define ZL_RTC_I2C ((zl_rtc_i2c_t *)0x0000EC00u)
typedef struct {
  volatile uint32_t RTC_GPIO_OUT;
  volatile uint32_t RTC_GPIO_OUT_W1TS;
  volatile uint32_t RTC_GPIO_OUT_W1TC;
  volatile uint32_t RTC_GPIO_ENABLE;
  volatile uint32_t RTC_GPIO_ENABLE_W1TS;
  volatile uint32_t RTC_GPIO_ENABLE_W1TC;
  volatile uint32_t RTC_GPIO_STATUS;
  volatile uint32_t RTC_GPIO_STATUS_W1TS;
  volatile uint32_t RTC_GPIO_STATUS_W1TC;
  volatile uint32_t RTC_GPIO_IN;
  volatile uint32_t RTC_GPIO_PIN0;
  volatile uint32_t RTC_GPIO_PIN1;
  volatile uint32_t RTC_GPIO_PIN2;
  volatile uint32_t RTC_GPIO_PIN3;
  volatile uint32_t RTC_GPIO_PIN4;
  volatile uint32_t RTC_GPIO_PIN5;
  volatile uint32_t RTC_GPIO_PIN6;
  volatile uint32_t RTC_GPIO_PIN7;
  volatile uint32_t RTC_GPIO_PIN8;
  volatile uint32_t RTC_GPIO_PIN9;
  volatile uint32_t RTC_GPIO_PIN10;
  volatile uint32_t RTC_GPIO_PIN11;
  volatile uint32_t RTC_GPIO_PIN12;
  volatile uint32_t RTC_GPIO_PIN13;
  volatile uint32_t RTC_GPIO_PIN14;
  volatile uint32_t RTC_GPIO_PIN15;
  volatile uint32_t RTC_GPIO_PIN16;
  volatile uint32_t RTC_GPIO_PIN17;
  volatile uint32_t RTC_GPIO_PIN18;
  volatile uint32_t RTC_GPIO_PIN19;
  volatile uint32_t RTC_GPIO_PIN20;
  volatile uint32_t RTC_GPIO_PIN21;
  volatile uint32_t RTC_DEBUG_SEL;
  volatile uint32_t TOUCH_PAD0;
  volatile uint32_t TOUCH_PAD1;
  volatile uint32_t TOUCH_PAD2;
  volatile uint32_t TOUCH_PAD3;
  volatile uint32_t TOUCH_PAD4;
  volatile uint32_t TOUCH_PAD5;
  volatile uint32_t TOUCH_PAD6;
  volatile uint32_t TOUCH_PAD7;
  volatile uint32_t TOUCH_PAD8;
  volatile uint32_t TOUCH_PAD9;
  volatile uint32_t TOUCH_PAD10;
  volatile uint32_t TOUCH_PAD11;
  volatile uint32_t TOUCH_PAD12;
  volatile uint32_t TOUCH_PAD13;
  volatile uint32_t TOUCH_PAD14;
  volatile uint32_t XTAL_32P_PAD;
  volatile uint32_t XTAL_32N_PAD;
  volatile uint32_t PAD_DAC1;
  volatile uint32_t PAD_DAC2;
  volatile uint32_t RTC_PAD19;
  volatile uint32_t RTC_PAD20;
  volatile uint32_t RTC_PAD21;
  volatile uint32_t EXT_WAKEUP0;
  volatile uint32_t XTL_EXT_CTR;
  volatile uint32_t SAR_I2C_IO;
  volatile uint32_t TOUCH_CTRL;
  volatile uint32_t RESERVED_EC[68];
  volatile uint32_t DATE;
} zl_rtc_io_t;

#define ZL_RTC_IO ((zl_rtc_io_t *)0x0000A400u)
typedef struct {
  volatile uint32_t RESERVED_0[16];
  volatile uint32_t SAR_SLAVE_ADDR1;
  volatile uint32_t SAR_SLAVE_ADDR2;
  volatile uint32_t SAR_SLAVE_ADDR3;
  volatile uint32_t SAR_SLAVE_ADDR4;
  volatile uint32_t RESERVED_50[2];
  volatile uint32_t SAR_I2C_CTRL;
  volatile uint32_t RESERVED_5C[35];
  volatile uint32_t SAR_COCPU_INT_RAW;
  volatile uint32_t SAR_COCPU_INT_ENA;
  volatile uint32_t SAR_COCPU_INT_ST;
  volatile uint32_t SAR_COCPU_INT_CLR;
} zl_sens_t;

#define ZL_SENS ((zl_sens_t *)0x0000C800u)

#endif /* ZL_CHIP_REGISTERS_H */
