/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：CH592SFR（CPU RISC-V，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t R32_CLK_SYS_CFG;
  volatile uint32_t RESERVED_C;
  volatile uint32_t R32_SLEEP_CTRL2;
  volatile uint32_t RESERVED_14[2];
  volatile uint32_t R32_PIN_CONFIG2;
} zl_sys_t;

/* SYS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_SLP_CLK_OFF0@0xC(8 位)、R8_SLP_CLK_OFF1@0xD(8 位)、R8_SLP_WAKE_CTRL@0xE(8 位)、R8_SLP_POWER_CTRL@0xF(8 位)、R16_PIN_ALTERNATE@0x18(16 位)、R16_PIN_ANALOG_IE@0x1A(16 位)、R16_POWER_PLAN@0x20(16 位)、R16_AUX_POWER_ADJ@0x22(16 位)、R8_BAT_DET_CTRL@0x24(8 位)、R8_BAT_DET_CFG@0x25(8 位)、R8_BAT_STATUS@0x26(8 位)、R16_INT32K_TUNE@0x2C(16 位)、R8_XT32K_TUNE@0x2E(8 位)、R8_CK32K_CONFIG@0x2F(8 位)
 */
#define ZL_SYS ((zl_sys_t *)0x40001000u)
typedef struct {
  volatile uint32_t RESERVED_0[13];
  volatile uint32_t R32_RTC_TRIG;
  volatile uint32_t RESERVED_38;
  volatile uint32_t R32_RTC_CNT_DAY;
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_RTC_FLAG_CTRL@0x30(8 位)、R8_RTC_MODE_CTRL@0x31(8 位)、R16_RTC_CNT_32K@0x38(16 位)、R16_RTC_CNT_2S@0x3A(16 位)
 */
#define ZL_RTC ((zl_rtc_t *)0x40001000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_system_control_t;

/* System_control：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_SAFE_ACCESS_SIG@0x40(8 位)、R8_CHIP_ID@0x41(8 位)、R8_SAFE_ACCESS_ID@0x42(8 位)、R8_WDOG_COUNT@0x43(8 位)、R8_RESET_STATUS_R8_GLOB_ROM_CFG@0x44(8 位)、R8_GLOB_CFG_INFO@0x45(8 位)、R8_RST_WDOG_CTRL@0x46(8 位)、R8_GLOB_RESET_KEEP@0x47(8 位)、R8_PLL_CONFIG@0x4B(8 位)、R8_XT32M_TUNE@0x4E(8 位)、R16_OSC_CAL_CNT@0x50(16 位)、R8_OSC_CAL_OV_CNT@0x52(8 位)、R8_OSC_CAL_CTRL@0x53(8 位)
 */
#define ZL_System_control ((zl_system_control_t *)0x40001000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_touchkey_t;

/* TouchKey：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_TKEY_COUNT@0x54(8 位)、R8_TKEY_CONVERT@0x56(8 位)、R8_TKEY_CFG@0x57(8 位)
 */
#define ZL_TouchKey ((zl_touchkey_t *)0x40001000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_adc_t;

/* ADC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_ADC_CHANNEL@0x58(8 位)、R8_ADC_CFG@0x59(8 位)、R8_ADC_CONVERT@0x5A(8 位)、R8_TEM_SENSOR@0x5B(8 位)、R16_ADC_DATA@0x5C(16 位)、R8_ADC_INT_FLAG@0x5E(8 位)、R8_ADC_CTRL_DMA@0x61(8 位)、R8_ADC_DMA_IF@0x62(8 位)、R8_ADC_AUTO_CYCLE@0x63(8 位)、R16_ADC_DMA_NOW@0x64(8 位)、R16_ADC_DMA_BEG@0x68(8 位)、R16_ADC_DMA_END@0x6C(8 位)
 */
#define ZL_ADC ((zl_adc_t *)0x40001000u)
typedef struct {
  volatile uint32_t RESERVED_0[40];
  volatile uint32_t R32_PA_DIR;
  volatile uint32_t R32_PA_PIN;
  volatile uint32_t R32_PA_OUT;
  volatile uint32_t R32_PA_CLR;
  volatile uint32_t R32_PA_PU;
  volatile uint32_t R32_PA_PD_DRV;
  volatile uint32_t RESERVED_B8[2];
  volatile uint32_t R32_PB_DIR;
  volatile uint32_t R32_PB_PIN;
  volatile uint32_t R32_PB_OUT;
  volatile uint32_t R32_PB_CLR;
  volatile uint32_t R32_PB_PU;
  volatile uint32_t R32_PB_PD_DRV;
} zl_gpio_t;

/* GPIO：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R16_PA_INT_EN@0x90(16 位)、R16_PB_INT_EN@0x92(16 位)、R16_PA_INT_MODE@0x94(16 位)、R16_PB_INT_MODE@0x96(16 位)、R16_PA_INT_IF@0x9C(16 位)、R16_PB_INT_IF@0x9E(16 位)
 */
#define ZL_GPIO ((zl_gpio_t *)0x40001000u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t R32_TMR0_COUNT;
  volatile uint32_t R32_TMR0_CNT_END;
  volatile uint32_t R32_TMR0_FIFO;
} zl_tmr0_t;

/* TMR0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_TMR0_CTRL_MOD@0x0(8 位)、R8_TMR0_INTER_EN@0x2(8 位)、R8_TMR0_INT_FLAG@0x6(8 位)、R8_TMR0_FIFO_COUNT@0x7(8 位)
 */
#define ZL_TMR0 ((zl_tmr0_t *)0x40002000u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t R32_TMR1_COUNT;
  volatile uint32_t R32_TMR1_CNT_END;
  volatile uint32_t R32_TMR1_FIFO;
} zl_tmr1_t;

/* TMR1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_TMR1_CTRL_MOD@0x0(8 位)、R8_TMR1_CTRL_DMA@0x1(8 位)、R8_TMR1_INTER_EN@0x2(8 位)、R8_TMR1_INT_FLAG@0x6(8 位)、R8_TMR1_FIFO_COUNT@0x7(8 位)、R16_TMR1_DMA_NOW@0x14(16 位)、R16_TMR1_DMA_BEG@0x18(16 位)、R16_TMR1_DMA_END@0x1C(16 位)
 */
#define ZL_TMR1 ((zl_tmr1_t *)0x40002400u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t R32_TMR2_COUNT;
  volatile uint32_t R32_TMR2_CNT_END;
  volatile uint32_t R32_TMR2_FIFO;
} zl_tmr2_t;

/* TMR2：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_TMR2_CTRL_MOD@0x0(8 位)、R8_TMR2_CTRL_DMA@0x1(8 位)、R8_TMR2_INTER_EN@0x2(8 位)、R8_TMR2_INT_FLAG@0x6(8 位)、R8_TMR2_FIFO_COUNT@0x7(8 位)、R16_TMR2_DMA_NOW@0x14(16 位)、R16_TMR2_DMA_BEG@0x18(16 位)、R16_TMR2_DMA_END@0x1C(16 位)
 */
#define ZL_TMR2 ((zl_tmr2_t *)0x40002800u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t R32_TMR3_COUNT;
  volatile uint32_t R32_TMR3_CNT_END;
  volatile uint32_t R32_TMR3_FIFO;
} zl_tmr3_t;

/* TMR3：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_TMR3_CTRL_MOD@0x0(8 位)、R8_TMR3_INTER_EN@0x2(8 位)、R8_TMR3_INT_FLAG@0x6(8 位)、R8_TMR3_FIFO_COUNT@0x7(8 位)
 */
#define ZL_TMR3 ((zl_tmr3_t *)0x40002C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart0_t;

/* UART0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_UART0_MCR@0x0(8 位)、R8_UART0_IER@0x1(8 位)、R8_UART0_FCR@0x2(8 位)、R8_UART0_LCR@0x3(8 位)、R8_UART0_IIR@0x4(8 位)、R8_UART0_LSR@0x5(8 位)、R8_UART0_MSR@0x6(8 位)、R8_UART0_RBR@0x8(8 位)、R8_UART0_THR@0x8(8 位)、R8_UART0_RFC@0xA(8 位)、R8_UART0_TFC@0xB(8 位)、R16_UART0_DL@0xC(16 位)、R8_UART0_DIV@0xE(8 位)、R8_UART0_ADR@0xF(8 位)
 */
#define ZL_UART0 ((zl_uart0_t *)0x40003000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart1_t;

/* UART1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_UART1_MCR@0x0(8 位)、R8_UART1_IER@0x1(8 位)、R8_UART1_FCR@0x2(8 位)、R8_UART1_LCR@0x3(8 位)、R8_UART1_IIR@0x4(8 位)、R8_UART1_LSR@0x5(8 位)、R8_UART1_RBR@0x8(8 位)、R8_UART1_THR@0x8(8 位)、R8_UART1_RFC@0xA(8 位)、R8_UART1_TFC@0xB(8 位)、R16_UART1_DL@0xC(16 位)、R8_UART1_DIV@0xE(8 位)
 */
#define ZL_UART1 ((zl_uart1_t *)0x40003400u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart2_t;

/* UART2：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_UART2_MCR@0x0(8 位)、R8_UART2_IER@0x1(8 位)、R8_UART2_FCR@0x2(8 位)、R8_UART2_LCR@0x3(8 位)、R8_UART2_IIR@0x4(8 位)、R8_UART2_LSR@0x5(8 位)、R8_UART2_RBR@0x8(8 位)、R8_UART2_THR@0x8(8 位)、R8_UART2_RFC@0xA(8 位)、R8_UART2_TFC@0xB(8 位)、R16_UART2_DL@0xC(16 位)、R8_UART2_DIV@0xE(8 位)
 */
#define ZL_UART2 ((zl_uart2_t *)0x40003800u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart3_t;

/* UART3：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_UART3_MCR@0x0(8 位)、R8_UART3_IER@0x1(8 位)、R8_UART3_FCR@0x2(8 位)、R8_UART3_LCR@0x3(8 位)、R8_UART3_IIR@0x4(8 位)、R8_UART3_LSR@0x5(8 位)、R8_UART3_RBR@0x8(8 位)、R8_UART3_THR@0x8(8 位)、R8_UART3_RFC@0xA(8 位)、R8_UART3_TFC@0xB(8 位)、R16_UART3_DL@0xC(16 位)、R8_UART3_DIV@0xE(8 位)
 */
#define ZL_UART3 ((zl_uart3_t *)0x40003C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_SPI0_CTRL_MOD@0x0(8 位)、R8_SPI0_CTRL_CFG@0x1(8 位)、R8_SPI0_INTER_EN@0x2(8 位)、R8_SPI0_CLOCK_DIV_R8_SPI0_SLAVE_PRE@0x3(8 位)、R8_SPI0_BUFFER@0x4(8 位)、R8_SPI0_RUN_FLAG@0x5(8 位)、R8_SPI0_INT_FLAG@0x6(8 位)、R8_SPI0_FIFO_COUNT@0x7(8 位)、R16_SPI0_TOTAL_CNT@0xC(16 位)、R8_SPI0_FIFO@0x10(8 位)、R8_SPI0_FIFO_COUNT1@0x13(8 位)、R16_SPI0_DMA_NOW@0x14(16 位)、R16_SPI0_DMA_BEG@0x18(16 位)、R16_SPI0_DMA_END@0x1C(16 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x40004000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_i2c_t;

/* I2C：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R16_I2C_CTRL1@0x0(16 位)、R16_I2C_CTRL2@0x4(16 位)、R16_I2C_OADDR1@0x8(16 位)、R16_I2C_OADDR2@0xC(16 位)、R16_I2C_DATAR@0x10(16 位)、R16_I2C_STAR1@0x14(16 位)、R16_I2C_STAR2@0x18(16 位)、R16_I2C_CKCFGR@0x1C(16 位)、R16_I2C_RTR@0x20(16 位)
 */
#define ZL_I2C ((zl_i2c_t *)0x40004800u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t R32_PWM_REG_DATA8;
  volatile uint32_t R32_PWM_REG_CYCLE;
} zl_pwmx_t;

/* PWMx：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_PWM_OUT_EN@0x0(8 位)、R8_PWM_POLAR@0x1(8 位)、R8_PWM_CONFIG@0x2(8 位)、R8_PWM_CLOCK_DIV@0x3(8 位)、R8_PWM4_DATA@0x4(8 位)、R8_PWM5_DATA@0x5(8 位)、R8_PWM6_DATA@0x6(8 位)、R8_PWM7_DATA@0x7(8 位)、R8_PWM8_DATA@0x8(8 位)、R8_PWM9_DATA@0x9(8 位)、R8_PWM10_DATA@0xA(8 位)、R8_PWM11_DATA@0xB(8 位)、R8_PWM_INT_CTRL@0xC(8 位)
 */
#define ZL_PWMx ((zl_pwmx_t *)0x40005000u)
typedef struct {
  volatile uint32_t R32_LCD_CMD;
  volatile uint32_t R32_LCD_RAM0;
  volatile uint32_t R32_LCD_RAM1;
  volatile uint32_t R32_LCD_RAM2;
} zl_lcd_t;

#define ZL_LCD ((zl_lcd_t *)0x40006000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_usb_t;

/* USB：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R8_USB_CTRL@0x0(8 位)、R8_UDEV_CTRL@0x1(8 位)、R8_USB_INT_EN@0x2(8 位)、R8_USB_DEV_AD@0x3(8 位)、R8_USB_MIS_ST@0x5(8 位)、R8_USB_INT_FG@0x6(8 位)、R8_USB_INT_ST@0x7(8 位)、R8_USB_RX_LEN@0x8(8 位)、R8_UEP4_1_MOD@0xC(8 位)、R8_UEP2_3_MOD@0xD(8 位)、R8_UEP567_MOD@0xE(8 位)、R16_UEP0_DMA@0x10(16 位)、R16_UEP1_DMA@0x14(16 位)、R16_UEP2_DMA@0x18(16 位)、R16_UEP3_DMA@0x1C(16 位)、R8_UEP0_T_LEN@0x20(8 位)、R8_UEP0_CTRL@0x22(8 位)、R8_UEP1_T_LEN@0x24(8 位)、R8_UEP1_CTRL@0x26(8 位)、R8_UEP2_T_LEN@0x28(8 位)、R8_UEP2_CTRL@0x2A(8 位)、R8_UEP3_T_LEN@0x2C(8 位)、R8_UEP3_CTRL@0x2E(8 位)、R8_UEP4_T_LEN@0x30(8 位)、R8_UEP4_CTRL@0x32(8 位)、R16_UEP5_DMA@0x54(16 位)、R16_UEP6_DMA@0x58(16 位)、R16_UEP7_DMA@0x5C(16 位)、R8_UEP5_T_LEN@0x64(8 位)、R8_UEP5_CTRL@0x66(8 位)、R8_UEP6_T_LEN@0x68(8 位)、R8_UEP6_CTRL@0x6A(8 位)、R8_UEP7_T_LEN@0x6C(8 位)、R8_UEP7_CTRL@0x6E(8 位)
 */
#define ZL_USB ((zl_usb_t *)0x40008000u)
typedef struct {
  volatile uint32_t R32_PFIC_ISR1;
  volatile uint32_t R32_PFIC_ISR2;
  volatile uint32_t RESERVED_8[6];
  volatile uint32_t R32_PFIC_IPR1;
  volatile uint32_t R32_PFIC_IPR2;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t R32_PFIC_ITHRESDR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t R32_PFIC_CFGR;
  volatile uint32_t R32_PFIC_GISR;
  volatile uint32_t R32_PFIC_IDCFGR;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t R32_PFIC_FIADDRR0;
  volatile uint32_t R32_PFIC_FIADDRR1;
  volatile uint32_t R32_PFIC_FIADDRR2;
  volatile uint32_t R32_PFIC_FIADDRR3;
  volatile uint32_t RESERVED_70[36];
  volatile uint32_t R32_PFIC_IENR1;
  volatile uint32_t R32_PFIC_IENR2;
  volatile uint32_t RESERVED_108[30];
  volatile uint32_t R32_PFIC_IRER1;
  volatile uint32_t R32_PFIC_IRER2;
  volatile uint32_t RESERVED_188[30];
  volatile uint32_t R32_PFIC_IPSR1;
  volatile uint32_t R32_PFIC_IPSR2;
  volatile uint32_t RESERVED_208[30];
  volatile uint32_t R32_PFIC_IPRR1;
  volatile uint32_t R32_PFIC_IPRR2;
  volatile uint32_t RESERVED_288[30];
  volatile uint32_t R32_PFIC_IACTR1;
  volatile uint32_t R32_PFIC_IACTR2;
  volatile uint32_t RESERVED_308[62];
  volatile uint32_t R32_PFIC_IPRIOR0;
  volatile uint32_t RESERVED_404[7];
  volatile uint32_t R32_PFIC_IPRIOR1;
  volatile uint32_t RESERVED_424[7];
  volatile uint32_t R32_PFIC_IPRIOR2;
  volatile uint32_t RESERVED_444[7];
  volatile uint32_t R32_PFIC_IPRIOR3;
  volatile uint32_t RESERVED_464[7];
  volatile uint32_t R32_PFIC_IPRIOR4;
  volatile uint32_t RESERVED_484[7];
  volatile uint32_t R32_PFIC_IPRIOR5;
  volatile uint32_t RESERVED_4A4[7];
  volatile uint32_t R32_PFIC_IPRIOR6;
  volatile uint32_t RESERVED_4C4[7];
  volatile uint32_t R32_PFIC_IPRIOR7;
  volatile uint32_t RESERVED_4E4[7];
  volatile uint32_t R32_PFIC_IPRIOR8;
  volatile uint32_t RESERVED_504[7];
  volatile uint32_t R32_PFIC_IPRIOR9;
  volatile uint32_t RESERVED_524[7];
  volatile uint32_t R32_PFIC_IPRIOR10;
  volatile uint32_t RESERVED_544[7];
  volatile uint32_t R32_PFIC_IPRIOR11;
  volatile uint32_t RESERVED_564[7];
  volatile uint32_t R32_PFIC_IPRIOR12;
  volatile uint32_t RESERVED_584[7];
  volatile uint32_t R32_PFIC_IPRIOR13;
  volatile uint32_t RESERVED_5A4[7];
  volatile uint32_t R32_PFIC_IPRIOR14;
  volatile uint32_t RESERVED_5C4[7];
  volatile uint32_t R32_PFIC_IPRIOR15;
  volatile uint32_t RESERVED_5E4[7];
  volatile uint32_t R32_PFIC_IPRIOR16;
  volatile uint32_t RESERVED_604[7];
  volatile uint32_t R32_PFIC_IPRIOR17;
  volatile uint32_t RESERVED_624[7];
  volatile uint32_t R32_PFIC_IPRIOR18;
  volatile uint32_t RESERVED_644[7];
  volatile uint32_t R32_PFIC_IPRIOR19;
  volatile uint32_t RESERVED_664[7];
  volatile uint32_t R32_PFIC_IPRIOR20;
  volatile uint32_t RESERVED_684[7];
  volatile uint32_t R32_PFIC_IPRIOR21;
  volatile uint32_t RESERVED_6A4[7];
  volatile uint32_t R32_PFIC_IPRIOR22;
  volatile uint32_t RESERVED_6C4[7];
  volatile uint32_t R32_PFIC_IPRIOR23;
  volatile uint32_t RESERVED_6E4[7];
  volatile uint32_t R32_PFIC_IPRIOR24;
  volatile uint32_t RESERVED_704[7];
  volatile uint32_t R32_PFIC_IPRIOR25;
  volatile uint32_t RESERVED_724[7];
  volatile uint32_t R32_PFIC_IPRIOR26;
  volatile uint32_t RESERVED_744[7];
  volatile uint32_t R32_PFIC_IPRIOR27;
  volatile uint32_t RESERVED_764[7];
  volatile uint32_t R32_PFIC_IPRIOR28;
  volatile uint32_t RESERVED_784[7];
  volatile uint32_t R32_PFIC_IPRIOR29;
  volatile uint32_t RESERVED_7A4[7];
  volatile uint32_t R32_PFIC_IPRIOR30;
  volatile uint32_t RESERVED_7C4[7];
  volatile uint32_t R32_PFIC_IPRIOR31;
  volatile uint32_t RESERVED_7E4[7];
  volatile uint32_t R32_PFIC_IPRIOR32;
  volatile uint32_t RESERVED_804[7];
  volatile uint32_t R32_PFIC_IPRIOR33;
  volatile uint32_t RESERVED_824[7];
  volatile uint32_t R32_PFIC_IPRIOR34;
  volatile uint32_t RESERVED_844[7];
  volatile uint32_t R32_PFIC_IPRIOR35;
  volatile uint32_t RESERVED_864[7];
  volatile uint32_t R32_PFIC_IPRIOR36;
  volatile uint32_t RESERVED_884[7];
  volatile uint32_t R32_PFIC_IPRIOR37;
  volatile uint32_t RESERVED_8A4[7];
  volatile uint32_t R32_PFIC_IPRIOR38;
  volatile uint32_t RESERVED_8C4[7];
  volatile uint32_t R32_PFIC_IPRIOR39;
  volatile uint32_t RESERVED_8E4[7];
  volatile uint32_t R32_PFIC_IPRIOR40;
  volatile uint32_t RESERVED_904[7];
  volatile uint32_t R32_PFIC_IPRIOR41;
  volatile uint32_t RESERVED_924[7];
  volatile uint32_t R32_PFIC_IPRIOR42;
  volatile uint32_t RESERVED_944[7];
  volatile uint32_t R32_PFIC_IPRIOR43;
  volatile uint32_t RESERVED_964[7];
  volatile uint32_t R32_PFIC_IPRIOR44;
  volatile uint32_t RESERVED_984[7];
  volatile uint32_t R32_PFIC_IPRIOR45;
  volatile uint32_t RESERVED_9A4[7];
  volatile uint32_t R32_PFIC_IPRIOR46;
  volatile uint32_t RESERVED_9C4[7];
  volatile uint32_t R32_PFIC_IPRIOR47;
  volatile uint32_t RESERVED_9E4[7];
  volatile uint32_t R32_PFIC_IPRIOR48;
  volatile uint32_t RESERVED_A04[7];
  volatile uint32_t R32_PFIC_IPRIOR49;
  volatile uint32_t RESERVED_A24[7];
  volatile uint32_t R32_PFIC_IPRIOR50;
  volatile uint32_t RESERVED_A44[7];
  volatile uint32_t R32_PFIC_IPRIOR51;
  volatile uint32_t RESERVED_A64[7];
  volatile uint32_t R32_PFIC_IPRIOR52;
  volatile uint32_t RESERVED_A84[7];
  volatile uint32_t R32_PFIC_IPRIOR53;
  volatile uint32_t RESERVED_AA4[11];
  volatile uint32_t R32_PFIC_IPRIOR54;
  volatile uint32_t RESERVED_AD4[3];
  volatile uint32_t R32_PFIC_IPRIOR55;
  volatile uint32_t RESERVED_AE4[7];
  volatile uint32_t R32_PFIC_IPRIOR56;
  volatile uint32_t RESERVED_B04[7];
  volatile uint32_t R32_PFIC_IPRIOR57;
  volatile uint32_t RESERVED_B24[7];
  volatile uint32_t R32_PFIC_IPRIOR58;
  volatile uint32_t RESERVED_B44[7];
  volatile uint32_t R32_PFIC_IPRIOR59;
  volatile uint32_t RESERVED_B64[7];
  volatile uint32_t R32_PFIC_IPRIOR60;
  volatile uint32_t RESERVED_B84[7];
  volatile uint32_t R32_PFIC_IPRIOR61;
  volatile uint32_t RESERVED_BA4[15];
  volatile uint32_t R32_PFIC_IPRIOR62;
  volatile uint32_t RESERVED_BE4[7];
  volatile uint32_t R32_PFIC_IPRIOR63;
  volatile uint32_t RESERVED_C04[67];
  volatile uint32_t R32_PFIC_SCTLR;
} zl_pfic_t;

#define ZL_PFIC ((zl_pfic_t *)0xE000E000u)
typedef struct {
  volatile uint32_t R32_STK_CTLR;
  volatile uint32_t R32_STK_SR;
  volatile uint32_t R32_STK_CNTL;
  volatile uint32_t R32_STK_CNTH;
  volatile uint32_t R32_STK_CMPLR;
  volatile uint32_t R32_STK_CMPHR;
} zl_systick_t;

#define ZL_Systick ((zl_systick_t *)0xE000F000u)

#endif /* ZL_CHIP_REGISTERS_H */
