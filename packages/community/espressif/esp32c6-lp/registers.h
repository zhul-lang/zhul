/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：ESP32-C6-LP（CPU RV32IMAC，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t SCL_LOW_PERIOD;
  volatile uint32_t CTR;
  volatile uint32_t SR;
  volatile uint32_t TO;
  volatile uint32_t RESERVED_10;
  volatile uint32_t FIFO_ST;
  volatile uint32_t FIFO_CONF;
  volatile uint32_t DATA;
  volatile uint32_t INT_RAW;
  volatile uint32_t INT_CLR;
  volatile uint32_t INT_ENA;
  volatile uint32_t INT_STATUS;
  volatile uint32_t SDA_HOLD;
  volatile uint32_t SDA_SAMPLE;
  volatile uint32_t SCL_HIGH_PERIOD;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t SCL_START_HOLD;
  volatile uint32_t SCL_RSTART_SETUP;
  volatile uint32_t SCL_STOP_HOLD;
  volatile uint32_t SCL_STOP_SETUP;
  volatile uint32_t FILTER_CFG;
  volatile uint32_t CLK_CONF;
  volatile uint32_t COMD0;
  volatile uint32_t COMD1;
  volatile uint32_t COMD2;
  volatile uint32_t COMD3;
  volatile uint32_t COMD4;
  volatile uint32_t COMD5;
  volatile uint32_t COMD6;
  volatile uint32_t COMD7;
  volatile uint32_t SCL_ST_TIME_OUT;
  volatile uint32_t SCL_MAIN_ST_TIME_OUT;
  volatile uint32_t SCL_SP_CONF;
  volatile uint32_t RESERVED_84[29];
  volatile uint32_t DATE;
  volatile uint32_t RESERVED_FC;
  volatile uint32_t TXFIFO_START_ADDR;
  volatile uint32_t RESERVED_104[31];
  volatile uint32_t RXFIFO_START_ADDR;
} zl_lp_i2c_t;

#define ZL_LP_I2C ((zl_lp_i2c_t *)0x600B1800u)
typedef struct {
  volatile uint32_t CLK_EN;
  volatile uint32_t RESET_EN;
  volatile uint32_t RNG_DATA;
  volatile uint32_t CPU;
  volatile uint32_t BUS_TIMEOUT;
  volatile uint32_t BUS_TIMEOUT_ADDR;
  volatile uint32_t BUS_TIMEOUT_UID;
  volatile uint32_t MEM_CTRL;
  volatile uint32_t INTERRUPT_SOURCE;
  volatile uint32_t RESERVED_24[246];
  volatile uint32_t DATE;
} zl_lp_peri_t;

#define ZL_LP_PERI ((zl_lp_peri_t *)0x600B2800u)
typedef struct {
  volatile uint32_t BOD_MODE0_CNTL;
  volatile uint32_t BOD_MODE1_CNTL;
  volatile uint32_t CK_GLITCH_CNTL;
  volatile uint32_t FIB_ENABLE;
  volatile uint32_t INT_RAW;
  volatile uint32_t INT_ST;
  volatile uint32_t INT_ENA;
  volatile uint32_t INT_CLR;
  volatile uint32_t LP_INT_RAW;
  volatile uint32_t LP_INT_ST;
  volatile uint32_t LP_INT_ENA;
  volatile uint32_t LP_INT_CLR;
  volatile uint32_t RESERVED_30[243];
  volatile uint32_t DATE;
} zl_lp_ana_peri_t;

#define ZL_LP_ANA_PERI ((zl_lp_ana_peri_t *)0x600B2C00u)
typedef struct {
  volatile uint32_t STORE0;
  volatile uint32_t STORE1;
  volatile uint32_t STORE2;
  volatile uint32_t STORE3;
  volatile uint32_t STORE4;
  volatile uint32_t STORE5;
  volatile uint32_t STORE6;
  volatile uint32_t STORE7;
  volatile uint32_t STORE8;
  volatile uint32_t STORE9;
  volatile uint32_t GPIO_MUX;
  volatile uint32_t GPIO_HOLD0;
  volatile uint32_t GPIO_HOLD1;
  volatile uint32_t SYS_CFG;
  volatile uint32_t CPUCORE0_CFG;
  volatile uint32_t IO_MUX;
  volatile uint32_t EXT_WAKEUP_CNTL;
  volatile uint32_t USB;
  volatile uint32_t LPBUS;
  volatile uint32_t SDIO_ACTIVE;
  volatile uint32_t LPCORE;
  volatile uint32_t SAR_CCT;
  volatile uint32_t RESERVED_58[233];
  volatile uint32_t DATE;
} zl_lp_aon_t;

#define ZL_LP_AON ((zl_lp_aon_t *)0x600B1000u)
typedef struct {
  volatile uint32_t REGION_FILTER_EN;
  volatile uint32_t REGION0_ADDR_START;
  volatile uint32_t REGION0_ADDR_END;
  volatile uint32_t REGION0_PMS_ATTR;
  volatile uint32_t REGION1_ADDR_START;
  volatile uint32_t REGION1_ADDR_END;
  volatile uint32_t REGION1_PMS_ATTR;
  volatile uint32_t REGION2_ADDR_START;
  volatile uint32_t REGION2_ADDR_END;
  volatile uint32_t REGION2_PMS_ATTR;
  volatile uint32_t REGION3_ADDR_START;
  volatile uint32_t REGION3_ADDR_END;
  volatile uint32_t REGION3_PMS_ATTR;
  volatile uint32_t RESERVED_34[36];
  volatile uint32_t FUNC_CTRL;
  volatile uint32_t M0_STATUS;
  volatile uint32_t M0_STATUS_CLR;
  volatile uint32_t M0_EXCEPTION_INFO0;
  volatile uint32_t M0_EXCEPTION_INFO1;
  volatile uint32_t M1_STATUS;
  volatile uint32_t M1_STATUS_CLR;
  volatile uint32_t M1_EXCEPTION_INFO0;
  volatile uint32_t M1_EXCEPTION_INFO1;
  volatile uint32_t INT_EN;
  volatile uint32_t CLOCK_GATE;
  volatile uint32_t RESERVED_F0[3];
  volatile uint32_t DATE;
} zl_lp_apm_t;

#define ZL_LP_APM ((zl_lp_apm_t *)0x600B3800u)
typedef struct {
  volatile uint32_t LP_CLK_CONF;
  volatile uint32_t LP_CLK_PO_EN;
  volatile uint32_t LP_CLK_EN;
  volatile uint32_t LP_RST_EN;
  volatile uint32_t RESET_CAUSE;
  volatile uint32_t CPU_RESET;
  volatile uint32_t FOSC_CNTL;
  volatile uint32_t RC32K_CNTL;
  volatile uint32_t CLK_TO_HP;
  volatile uint32_t LPMEM_FORCE;
  volatile uint32_t LPPERI;
  volatile uint32_t XTAL32K;
  volatile uint32_t RESERVED_30[243];
  volatile uint32_t DATE;
} zl_lp_clkrst_t;

#define ZL_LP_CLKRST ((zl_lp_clkrst_t *)0x600B0400u)
typedef struct {
  volatile uint32_t I2C0_CTRL;
  volatile uint32_t I2C0_CONF;
  volatile uint32_t I2C0_DATA;
  volatile uint32_t ANA_CONF1;
  volatile uint32_t NOUSE;
  volatile uint32_t DEVICE_EN;
  volatile uint32_t RESERVED_18[249];
  volatile uint32_t DATE;
} zl_lp_i2c_ana_mst_t;

#define ZL_LP_I2C_ANA_MST ((zl_lp_i2c_ana_mst_t *)0x600B2400u)
typedef struct {
  volatile uint32_t OUT_DATA;
  volatile uint32_t OUT_DATA_W1TS;
  volatile uint32_t OUT_DATA_W1TC;
  volatile uint32_t OUT_ENABLE;
  volatile uint32_t OUT_ENABLE_W1TS;
  volatile uint32_t OUT_ENABLE_W1TC;
  volatile uint32_t STATUS;
  volatile uint32_t STATUS_W1TS;
  volatile uint32_t STATUS_W1TC;
  volatile uint32_t IN;
  volatile uint32_t PIN0;
  volatile uint32_t PIN1;
  volatile uint32_t PIN2;
  volatile uint32_t PIN3;
  volatile uint32_t PIN4;
  volatile uint32_t PIN5;
  volatile uint32_t PIN6;
  volatile uint32_t PIN7;
  volatile uint32_t GPIO0;
  volatile uint32_t GPIO1;
  volatile uint32_t GPIO2;
  volatile uint32_t GPIO3;
  volatile uint32_t GPIO4;
  volatile uint32_t GPIO5;
  volatile uint32_t GPIO6;
  volatile uint32_t GPIO7;
  volatile uint32_t STATUS_INTERRUPT;
  volatile uint32_t DEBUG_SEL0;
  volatile uint32_t DEBUG_SEL1;
  volatile uint32_t LPI2C;
  volatile uint32_t RESERVED_78[225];
  volatile uint32_t DATE;
} zl_lp_io_mux_t;

#define ZL_LP_IO_MUX ((zl_lp_io_mux_t *)0x600B2000u)
typedef struct {
  volatile uint32_t M0_MODE_CTRL;
  volatile uint32_t CLOCK_GATE;
  volatile uint32_t RESERVED_8[34];
  volatile uint32_t FORCE_ACC_HP;
  volatile uint32_t RESERVED_94[26];
  volatile uint32_t DATE;
} zl_lp_tee_t;

#define ZL_LP_TEE ((zl_lp_tee_t *)0x600B3400u)
typedef struct {
  volatile uint32_t TAR0_LOW;
  volatile uint32_t TAR0_HIGH;
  volatile uint32_t TAR1_LOW;
  volatile uint32_t TAR1_HIGH;
  volatile uint32_t UPDATE;
  volatile uint32_t MAIN_BUF0_LOW;
  volatile uint32_t MAIN_BUF0_HIGH;
  volatile uint32_t MAIN_BUF1_LOW;
  volatile uint32_t MAIN_BUF1_HIGH;
  volatile uint32_t MAIN_OVERFLOW;
  volatile uint32_t INT_RAW;
  volatile uint32_t INT_ST;
  volatile uint32_t INT_ENA;
  volatile uint32_t INT_CLR;
  volatile uint32_t LP_INT_RAW;
  volatile uint32_t LP_INT_ST;
  volatile uint32_t LP_INT_ENA;
  volatile uint32_t LP_INT_CLR;
  volatile uint32_t RESERVED_48[237];
  volatile uint32_t DATE;
} zl_lp_timer_t;

#define ZL_LP_TIMER ((zl_lp_timer_t *)0x600B0C00u)
typedef struct {
  volatile uint32_t FIFO;
  volatile uint32_t INT_RAW;
  volatile uint32_t INT_ST;
  volatile uint32_t INT_ENA;
  volatile uint32_t INT_CLR;
  volatile uint32_t CLKDIV_SYNC;
  volatile uint32_t RX_FILT;
  volatile uint32_t STATUS;
  volatile uint32_t CONF0_SYNC;
  volatile uint32_t CONF1;
  volatile uint32_t RESERVED_28;
  volatile uint32_t HWFC_CONF_SYNC;
  volatile uint32_t SLEEP_CONF0;
  volatile uint32_t SLEEP_CONF1;
  volatile uint32_t SLEEP_CONF2;
  volatile uint32_t SWFC_CONF0_SYNC;
  volatile uint32_t SWFC_CONF1;
  volatile uint32_t TXBRK_CONF_SYNC;
  volatile uint32_t IDLE_CONF_SYNC;
  volatile uint32_t RS485_CONF_SYNC;
  volatile uint32_t AT_CMD_PRECNT_SYNC;
  volatile uint32_t AT_CMD_POSTCNT_SYNC;
  volatile uint32_t AT_CMD_GAPTOUT_SYNC;
  volatile uint32_t AT_CMD_CHAR_SYNC;
  volatile uint32_t MEM_CONF;
  volatile uint32_t TOUT_CONF_SYNC;
  volatile uint32_t MEM_TX_STATUS;
  volatile uint32_t MEM_RX_STATUS;
  volatile uint32_t FSM_STATUS;
  volatile uint32_t RESERVED_74[5];
  volatile uint32_t CLK_CONF;
  volatile uint32_t DATE;
  volatile uint32_t AFIFO_STATUS;
  volatile uint32_t RESERVED_94;
  volatile uint32_t REG_UPDATE;
  volatile uint32_t ID;
} zl_lp_uart_t;

#define ZL_LP_UART ((zl_lp_uart_t *)0x600B1400u)
typedef struct {
  volatile uint32_t CONFIG0;
  volatile uint32_t CONFIG1;
  volatile uint32_t CONFIG2;
  volatile uint32_t CONFIG3;
  volatile uint32_t CONFIG4;
  volatile uint32_t FEED;
  volatile uint32_t WPROTECT;
  volatile uint32_t SWD_CONFIG;
  volatile uint32_t SWD_WPROTECT;
  volatile uint32_t INT_RAW;
  volatile uint32_t INT_ST;
  volatile uint32_t INT_ENA;
  volatile uint32_t INT_CLR;
  volatile uint32_t RESERVED_34[242];
  volatile uint32_t DATE;
} zl_lp_wdt_t;

#define ZL_LP_WDT ((zl_lp_wdt_t *)0x600B1C00u)

#endif /* ZL_CHIP_REGISTERS_H */
