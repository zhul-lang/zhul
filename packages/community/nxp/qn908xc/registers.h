/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：QN908XC（CPU CM4，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RST_SW_SET;
  volatile uint32_t RST_SW_CLR;
  volatile uint32_t CLK_DIS;
  volatile uint32_t CLK_EN;
  volatile uint32_t CLK_CTRL;
  volatile uint32_t SYS_MODE_CTRL;
  volatile uint32_t RESERVED_18[26];
  volatile uint32_t SYS_STAT;
  volatile uint32_t RESERVED_84[31];
  volatile uint32_t SYS_TICK;
  volatile uint32_t SRAM_CTRL;
  volatile uint32_t CHIP_ID;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t ANA_CTRL0;
  volatile uint32_t RESERVED_114[27];
  volatile uint32_t XTAL_CTRL;
  volatile uint32_t BUCK;
  volatile uint32_t RESERVED_188[30];
  volatile uint32_t FC_FRG;
  volatile uint32_t RESERVED_204[383];
  volatile uint32_t PIO_PULL_CFG0;
  volatile uint32_t PIO_PULL_CFG1;
  volatile uint32_t PIO_PULL_CFG2;
  volatile uint32_t IO_CAP;
  volatile uint32_t PIO_DRV_CFG0;
  volatile uint32_t PIO_DRV_CFG1;
  volatile uint32_t PIO_DRV_CFG2;
  volatile uint32_t PIO_CFG_MISC;
  volatile uint32_t PIO_WAKEUP_LVL0;
  volatile uint32_t PIO_WAKEUP_LVL1;
  volatile uint32_t PIO_IE_CFG0;
  volatile uint32_t PIO_IE_CFG1;
  volatile uint32_t PIO_FUNC_CFG0;
  volatile uint32_t PIO_FUNC_CFG1;
  volatile uint32_t PIO_FUNC_CFG2;
  volatile uint32_t PIO_FUNC_CFG3;
  volatile uint32_t PIO_WAKEUP_EN0;
  volatile uint32_t PIO_WAKEUP_EN1;
  volatile uint32_t PIO_CAP_OE0;
  volatile uint32_t PIO_CAP_OE1;
  volatile uint32_t PIO_CAP_OUT0;
  volatile uint32_t PIO_CAP_OUT1;
  volatile uint32_t RST_CAUSE_SRC;
  volatile uint32_t PMU_CTRL0;
  volatile uint32_t PMU_CTRL1;
  volatile uint32_t ANA_EN;
  volatile uint32_t XTAL32K_CTRL;
  volatile uint32_t USB_CFG;
  volatile uint32_t RESERVED_870[4];
  volatile uint32_t PMU_CTRL2;
  volatile uint32_t ANA_CTRL1;
  volatile uint32_t RESERVED_888[2];
  volatile uint32_t MISC;
} zl_syscon_t;

#define ZL_SYSCON ((zl_syscon_t *)0x40000000u)
typedef struct {
  volatile uint32_t LOAD;
  volatile uint32_t VALUE;
  volatile uint32_t CTRL;
  volatile uint32_t INT_CLR;
  volatile uint32_t INT_RAW;
  volatile uint32_t MIS;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t LOCK;
} zl_wdt_t;

#define ZL_WDT ((zl_wdt_t *)0x40001000u)
typedef struct {
  volatile uint32_t IR;
  volatile uint32_t TCR;
  volatile uint32_t TC;
  volatile uint32_t PR;
  volatile uint32_t PC;
  volatile uint32_t MCR;
  volatile uint32_t MR_0_;
  volatile uint32_t MR_1_;
  volatile uint32_t MR_2_;
  volatile uint32_t MR_3_;
  volatile uint32_t CCR;
  volatile uint32_t CR_0_;
  volatile uint32_t CR_1_;
  volatile uint32_t CR_2_;
  volatile uint32_t RESERVED_38;
  volatile uint32_t EMR;
  volatile uint32_t RESERVED_40[12];
  volatile uint32_t CTCR;
  volatile uint32_t PWMC;
} zl_ctimer0_t;

#define ZL_CTIMER0 ((zl_ctimer0_t *)0x40002000u)
#define ZL_CTIMER1 ((zl_ctimer0_t *)0x40003000u)
#define ZL_CTIMER2 ((zl_ctimer0_t *)0x40004000u)
#define ZL_CTIMER3 ((zl_ctimer0_t *)0x40005000u)
typedef struct {
  volatile uint32_t ISEL;
  volatile uint32_t IENR;
  volatile uint32_t SIENR;
  volatile uint32_t CIENR;
  volatile uint32_t IENF;
  volatile uint32_t SIENF;
  volatile uint32_t CIENF;
  volatile uint32_t RISE;
  volatile uint32_t FALL;
  volatile uint32_t IST;
  volatile uint32_t PMCTRL;
  volatile uint32_t PMSRC;
  volatile uint32_t PMCFG;
} zl_pint_t;

#define ZL_PINT ((zl_pint_t *)0x40006000u)
typedef struct {
  volatile uint32_t PINTSEL_0_;
  volatile uint32_t PINTSEL_1_;
  volatile uint32_t PINTSEL_2_;
  volatile uint32_t PINTSEL_3_;
  volatile uint32_t RESERVED_10[124];
  volatile uint32_t DMA_ITRIG_INMUX_0_;
  volatile uint32_t DMA_ITRIG_INMUX_1_;
  volatile uint32_t DMA_ITRIG_INMUX_2_;
  volatile uint32_t DMA_ITRIG_INMUX_3_;
  volatile uint32_t DMA_ITRIG_INMUX_4_;
  volatile uint32_t DMA_ITRIG_INMUX_5_;
  volatile uint32_t DMA_ITRIG_INMUX_6_;
  volatile uint32_t DMA_ITRIG_INMUX_7_;
  volatile uint32_t DMA_ITRIG_INMUX_8_;
  volatile uint32_t DMA_ITRIG_INMUX_9_;
  volatile uint32_t DMA_ITRIG_INMUX_10_;
  volatile uint32_t DMA_ITRIG_INMUX_11_;
  volatile uint32_t DMA_ITRIG_INMUX_12_;
  volatile uint32_t DMA_ITRIG_INMUX_13_;
  volatile uint32_t DMA_ITRIG_INMUX_14_;
  volatile uint32_t DMA_ITRIG_INMUX_15_;
  volatile uint32_t DMA_ITRIG_INMUX_16_;
  volatile uint32_t DMA_ITRIG_INMUX_17_;
  volatile uint32_t DMA_ITRIG_INMUX_18_;
  volatile uint32_t DMA_ITRIG_INMUX_19_;
  volatile uint32_t RESERVED_250[364];
  volatile uint32_t DMA_OTRIG_INMUX_0_;
  volatile uint32_t DMA_OTRIG_INMUX_1_;
  volatile uint32_t DMA_OTRIG_INMUX_2_;
  volatile uint32_t DMA_OTRIG_INMUX_3_;
} zl_inputmux_t;

#define ZL_INPUTMUX ((zl_inputmux_t *)0x40006200u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CH_SEL;
  volatile uint32_t CH_CFG;
  volatile uint32_t WCMP_THR;
  volatile uint32_t INTEN;
  volatile uint32_t INT;
  volatile uint32_t DATA;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CFG_0_;
  volatile uint32_t CFG_1_;
  volatile uint32_t BG_BF;
  volatile uint32_t ANA_CTRL;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x40007000u)
typedef struct {
  volatile uint32_t ANA_CFG;
  volatile uint32_t CTRL;
  volatile uint32_t SIN_CFG0;
  volatile uint32_t SIN_CFG1;
  volatile uint32_t GAIN_CTRL;
  volatile uint32_t CLR_TRG;
  volatile uint32_t DIN;
  volatile uint32_t INT;
  volatile uint32_t INTEN;
  volatile uint32_t INT_STAT;
  volatile uint32_t STATUS;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t CTRL0;
  volatile uint32_t CTRL1;
  volatile uint32_t INT;
  volatile uint32_t INTEN;
  volatile uint32_t DATA;
  volatile uint32_t LP_CTRL;
  volatile uint32_t LP_INT;
  volatile uint32_t LP_INTEN;
  volatile uint32_t IDLE_PERIOD;
} zl_cs_t;

#define ZL_CS ((zl_cs_t *)0x40007800u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t STAT;
  volatile uint32_t DATA;
  volatile uint32_t INT;
  volatile uint32_t INTEN;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x40007C00u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t SAMP_CTRL;
  volatile uint32_t SAMPLE;
  volatile uint32_t ACC;
  volatile uint32_t ACC_R;
  volatile uint32_t DB;
  volatile uint32_t DB_R;
  volatile uint32_t INT;
  volatile uint32_t INTEN;
  volatile uint32_t STAT;
} zl_qdec0_t;

#define ZL_QDEC0 ((zl_qdec0_t *)0x40009000u)
#define ZL_QDEC1 ((zl_qdec0_t *)0x40009800u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t STATUS;
  volatile uint32_t SEC;
  volatile uint32_t RESERVED_C;
  volatile uint32_t CAL;
  volatile uint32_t CNT_VAL;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t CNT2_CTRL;
  volatile uint32_t THR_INT;
  volatile uint32_t THR_RST;
  volatile uint32_t CNT2;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x4000B000u)
typedef struct {
  volatile uint32_t CTRL0;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t CTRL3;
  volatile uint32_t CTRL4;
  volatile uint32_t CTRL5;
  volatile uint32_t STAT;
} zl_agc_t;

#define ZL_AGC ((zl_agc_t *)0x4000C000u)
typedef struct {
  volatile uint32_t TX_BUF;
  volatile uint32_t RX_BUF;
  volatile uint32_t STAT;
} zl_prop_t;

#define ZL_PROP ((zl_prop_t *)0x4000D000u)
typedef struct {
  volatile uint32_t DP_TOP_SYSTEM_CTRL;
  volatile uint32_t PROP_MODE_CTRL;
  volatile uint32_t ACCESS_ADDRESS;
  volatile uint32_t ANT_PDU_DATA0;
  volatile uint32_t ANT_PDU_DATA1;
  volatile uint32_t ANT_PDU_DATA2;
  volatile uint32_t ANT_PDU_DATA3;
  volatile uint32_t ANT_PDU_DATA4;
  volatile uint32_t ANT_PDU_DATA5;
  volatile uint32_t ANT_PDU_DATA6;
  volatile uint32_t ANT_PDU_DATA7;
  volatile uint32_t CRCSEED;
  volatile uint32_t DP_FUNCTION_CTRL;
  volatile uint32_t DP_TEST_CTRL;
  volatile uint32_t BLE_DP_STATUS1;
  volatile uint32_t BLE_DP_STATUS2;
  volatile uint32_t BLE_DP_STATUS3;
  volatile uint32_t BLE_DP_STATUS4;
  volatile uint32_t RX_FRONT_END_CTRL1;
  volatile uint32_t RX_FRONT_END_CTRL2;
  volatile uint32_t FREQ_DOMAIN_CTRL1;
  volatile uint32_t FREQ_DOMAIN_CTRL2;
  volatile uint32_t FREQ_DOMAIN_CTRL3;
  volatile uint32_t FREQ_DOMAIN_CTRL4;
  volatile uint32_t FREQ_DOMAIN_CTRL5;
  volatile uint32_t FREQ_DOMAIN_CTRL6;
  volatile uint32_t HP_MODE_CTRL1;
  volatile uint32_t HP_MODE_CTRL2;
  volatile uint32_t FREQ_DOMAIN_STATUS1;
  volatile uint32_t FREQ_DOMAIN_STATUS2;
  volatile uint32_t RESERVED_78[3];
  volatile uint32_t DP_AA_ERROR_CTRL;
  volatile uint32_t DP_INT;
  volatile uint32_t DP_AA_ERROR_TH;
  volatile uint32_t DF_ANTENNA_CTRL;
  volatile uint32_t ANTENNA_MAP01;
  volatile uint32_t ANTENNA_MAP23;
  volatile uint32_t ANTENNA_MAP45;
  volatile uint32_t ANTENNA_MAP67;
} zl_bledp_t;

#define ZL_BLEDP ((zl_bledp_t *)0x4000E000u)
typedef struct {
  volatile uint32_t START;
  volatile uint32_t STATUS;
  volatile uint32_t DC_CODE;
  volatile uint32_t DC_CFG;
  volatile uint32_t RCO_RC_REF_OSC_CODE;
  volatile uint32_t RCO_RC_REF_OSC_CFG;
  volatile uint32_t VCOA_KVCO2M_CODE;
  volatile uint32_t VCOA_KVCO2M_CFG;
  volatile uint32_t VCOF_KVCO_PO_CODE;
  volatile uint32_t VCOF_KVCO_CFG;
  volatile uint32_t VCOF_KVCO_CODE;
  volatile uint32_t KVCO_HOP_CODE;
  volatile uint32_t VCOF_CNT_SLOPE;
  volatile uint32_t XTL_CODE;
  volatile uint32_t XTL_CFG;
  volatile uint32_t CAL_DLY;
  volatile uint32_t DONE;
  volatile uint32_t RESERVED_44[239];
  volatile uint32_t RRF1;
  volatile uint32_t PLL48_PPF;
  volatile uint32_t LO0;
  volatile uint32_t LO1;
  volatile uint32_t PA_CTRL;
  volatile uint32_t RESERVED_414[251];
  volatile uint32_t CTRL;
  volatile uint32_t INT_RAW;
  volatile uint32_t INTEN;
  volatile uint32_t INT_STAT;
  volatile uint32_t TIF;
  volatile uint32_t KVCO_MEAN;
  volatile uint32_t KVCO_DLT;
  volatile uint32_t LO_CFG;
  volatile uint32_t LO_TABLE;
  volatile uint32_t LO_RATIO;
  volatile uint32_t VCO_MOD_CFG;
  volatile uint32_t VCO_MOD_STAT;
  volatile uint32_t CH_IDX;
  volatile uint32_t VCOF_CNT_UP;
  volatile uint32_t VCOF_CNT_DN;
} zl_calib_t;

#define ZL_CALIB ((zl_calib_t *)0x4000F000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t ADDR;
  volatile uint32_t IDATA;
  volatile uint32_t CLIMIT;
  volatile uint32_t DATA;
  volatile uint32_t MCMD;
  volatile uint32_t STAT;
} zl_spifi0_t;

#define ZL_SPIFI0 ((zl_spifi0_t *)0x40080000u)
typedef struct {
  volatile uint32_t INI_RD_EN;
  volatile uint32_t ERASE_CTRL;
  volatile uint32_t ERASE_TIME;
  volatile uint32_t TIME_CTRL;
  volatile uint32_t SMART_CTRL;
  volatile uint32_t INTEN;
  volatile uint32_t INT_STAT;
  volatile uint32_t INTCLR;
  volatile uint32_t LOCK_STAT0;
  volatile uint32_t LOCK_STAT1;
  volatile uint32_t LOCK_STAT2;
  volatile uint32_t LOCK_STAT3;
  volatile uint32_t LOCK_STAT4;
  volatile uint32_t LOCK_STAT5;
  volatile uint32_t LOCK_STAT6;
  volatile uint32_t LOCK_STAT7;
  volatile uint32_t LOCK_STAT8;
  volatile uint32_t RESERVED_44;
  volatile uint32_t STATUS1;
  volatile uint32_t RESERVED_4C[4];
  volatile uint32_t ERR_INFOL1;
  volatile uint32_t ERR_INFOL2;
  volatile uint32_t ERR_INFOL3;
  volatile uint32_t ERR_INFOH1;
  volatile uint32_t ERR_INFOH2;
  volatile uint32_t ERR_INFOH3;
  volatile uint32_t RESERVED_74[13];
  volatile uint32_t DEBUG_PASSWORD;
  volatile uint32_t ERASE_PASSWORD;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40081000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t INTSTAT;
  volatile uint32_t SRAMBASE;
  volatile uint32_t RESERVED_C[5];
  volatile uint32_t ENABLESET0;
  volatile uint32_t RESERVED_24;
  volatile uint32_t ENABLECLR0;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t ACTIVE0;
  volatile uint32_t RESERVED_34;
  volatile uint32_t BUSY0;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t ERRINT0;
  volatile uint32_t RESERVED_44;
  volatile uint32_t INTENSET0;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t INTENCLR0;
  volatile uint32_t RESERVED_54;
  volatile uint32_t INTA0;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t INTB0;
  volatile uint32_t RESERVED_64;
  volatile uint32_t SETVALID0;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t SETTRIG0;
  volatile uint32_t RESERVED_74;
  volatile uint32_t ABORT0;
  volatile uint32_t RESERVED_7C[225];
  volatile uint32_t CHANNEL_0_CFG;
  volatile uint32_t CHANNEL_0_CTLSTAT;
  volatile uint32_t CHANNEL_0_XFERCFG;
  volatile uint32_t RESERVED_40C;
  volatile uint32_t CHANNEL_1_CFG;
  volatile uint32_t CHANNEL_1_CTLSTAT;
  volatile uint32_t CHANNEL_1_XFERCFG;
  volatile uint32_t RESERVED_41C;
  volatile uint32_t CHANNEL_2_CFG;
  volatile uint32_t CHANNEL_2_CTLSTAT;
  volatile uint32_t CHANNEL_2_XFERCFG;
  volatile uint32_t RESERVED_42C;
  volatile uint32_t CHANNEL_3_CFG;
  volatile uint32_t CHANNEL_3_CTLSTAT;
  volatile uint32_t CHANNEL_3_XFERCFG;
  volatile uint32_t RESERVED_43C;
  volatile uint32_t CHANNEL_4_CFG;
  volatile uint32_t CHANNEL_4_CTLSTAT;
  volatile uint32_t CHANNEL_4_XFERCFG;
  volatile uint32_t RESERVED_44C;
  volatile uint32_t CHANNEL_5_CFG;
  volatile uint32_t CHANNEL_5_CTLSTAT;
  volatile uint32_t CHANNEL_5_XFERCFG;
  volatile uint32_t RESERVED_45C;
  volatile uint32_t CHANNEL_6_CFG;
  volatile uint32_t CHANNEL_6_CTLSTAT;
  volatile uint32_t CHANNEL_6_XFERCFG;
  volatile uint32_t RESERVED_46C;
  volatile uint32_t CHANNEL_7_CFG;
  volatile uint32_t CHANNEL_7_CTLSTAT;
  volatile uint32_t CHANNEL_7_XFERCFG;
  volatile uint32_t RESERVED_47C;
  volatile uint32_t CHANNEL_8_CFG;
  volatile uint32_t CHANNEL_8_CTLSTAT;
  volatile uint32_t CHANNEL_8_XFERCFG;
  volatile uint32_t RESERVED_48C;
  volatile uint32_t CHANNEL_9_CFG;
  volatile uint32_t CHANNEL_9_CTLSTAT;
  volatile uint32_t CHANNEL_9_XFERCFG;
  volatile uint32_t RESERVED_49C;
  volatile uint32_t CHANNEL_10_CFG;
  volatile uint32_t CHANNEL_10_CTLSTAT;
  volatile uint32_t CHANNEL_10_XFERCFG;
  volatile uint32_t RESERVED_4AC;
  volatile uint32_t CHANNEL_11_CFG;
  volatile uint32_t CHANNEL_11_CTLSTAT;
  volatile uint32_t CHANNEL_11_XFERCFG;
  volatile uint32_t RESERVED_4BC;
  volatile uint32_t CHANNEL_12_CFG;
  volatile uint32_t CHANNEL_12_CTLSTAT;
  volatile uint32_t CHANNEL_12_XFERCFG;
  volatile uint32_t RESERVED_4CC;
  volatile uint32_t CHANNEL_13_CFG;
  volatile uint32_t CHANNEL_13_CTLSTAT;
  volatile uint32_t CHANNEL_13_XFERCFG;
  volatile uint32_t RESERVED_4DC;
  volatile uint32_t CHANNEL_14_CFG;
  volatile uint32_t CHANNEL_14_CTLSTAT;
  volatile uint32_t CHANNEL_14_XFERCFG;
  volatile uint32_t RESERVED_4EC;
  volatile uint32_t CHANNEL_15_CFG;
  volatile uint32_t CHANNEL_15_CTLSTAT;
  volatile uint32_t CHANNEL_15_XFERCFG;
  volatile uint32_t RESERVED_4FC;
  volatile uint32_t CHANNEL_16_CFG;
  volatile uint32_t CHANNEL_16_CTLSTAT;
  volatile uint32_t CHANNEL_16_XFERCFG;
  volatile uint32_t RESERVED_50C;
  volatile uint32_t CHANNEL_17_CFG;
  volatile uint32_t CHANNEL_17_CTLSTAT;
  volatile uint32_t CHANNEL_17_XFERCFG;
  volatile uint32_t RESERVED_51C;
  volatile uint32_t CHANNEL_18_CFG;
  volatile uint32_t CHANNEL_18_CTLSTAT;
  volatile uint32_t CHANNEL_18_XFERCFG;
  volatile uint32_t RESERVED_52C;
  volatile uint32_t CHANNEL_19_CFG;
  volatile uint32_t CHANNEL_19_CTLSTAT;
  volatile uint32_t CHANNEL_19_XFERCFG;
} zl_dma0_t;

#define ZL_DMA0 ((zl_dma0_t *)0x40082000u)
typedef struct {
  volatile uint32_t RESERVED_0[960];
  volatile uint32_t IOMODE;
  volatile uint32_t RESERVED_F04[61];
  volatile uint32_t PSELID;
  volatile uint32_t PID;
} zl_flexcomm0_t;

#define ZL_FLEXCOMM0 ((zl_flexcomm0_t *)0x40083000u)
#define ZL_FLEXCOMM1 ((zl_flexcomm0_t *)0x40086000u)
#define ZL_FLEXCOMM2 ((zl_flexcomm0_t *)0x40087000u)
#define ZL_FLEXCOMM3 ((zl_flexcomm0_t *)0x4008F000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t CTL;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t BRG;
  volatile uint32_t INTSTAT;
  volatile uint32_t OSR;
  volatile uint32_t ADDR;
  volatile uint32_t RESERVED_30[884];
  volatile uint32_t FIFOCFG;
  volatile uint32_t FIFOSTAT;
  volatile uint32_t FIFOTRIG;
  volatile uint32_t RESERVED_E0C;
  volatile uint32_t FIFOINTENSET;
  volatile uint32_t FIFOINTENCLR;
  volatile uint32_t FIFOINTSTAT;
  volatile uint32_t RESERVED_E1C;
  volatile uint32_t FIFOWR;
  volatile uint32_t RESERVED_E24[3];
  volatile uint32_t FIFORD;
  volatile uint32_t RESERVED_E34[3];
  volatile uint32_t FIFORDNOPOP;
  volatile uint32_t RESERVED_E44[110];
  volatile uint32_t ID;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40083000u)
#define ZL_USART1 ((zl_usart0_t *)0x40086000u)
typedef struct {
  volatile uint32_t DEVCMDSTAT;
  volatile uint32_t INFO;
  volatile uint32_t EPLISTSTART;
  volatile uint32_t DATABUFSTART;
  volatile uint32_t LPM;
  volatile uint32_t EPSKIP;
  volatile uint32_t EPINUSE;
  volatile uint32_t EPBUFCFG;
  volatile uint32_t INTSTAT;
  volatile uint32_t INTEN;
  volatile uint32_t INTSETSTAT;
  volatile uint32_t RESERVED_2C[2];
  volatile uint32_t EPTOGGLE;
} zl_usb0_t;

#define ZL_USB0 ((zl_usb0_t *)0x40084000u)
typedef struct {
  volatile uint32_t CONFIG;
  volatile uint32_t CTRL;
  volatile uint32_t LIMIT;
  volatile uint32_t HALT;
  volatile uint32_t STOP;
  volatile uint32_t START;
  volatile uint32_t RESERVED_18[10];
  volatile uint32_t COUNT;
  volatile uint32_t STATE;
  volatile uint32_t INPUT;
  volatile uint32_t REGMODE;
  volatile uint32_t OUTPUT;
  volatile uint32_t OUTPUTDIRCTRL;
  volatile uint32_t RES;
  volatile uint32_t DMA0REQUEST;
  volatile uint32_t DMA1REQUEST;
  volatile uint32_t RESERVED_64[35];
  volatile uint32_t EVEN;
  volatile uint32_t EVFLAG;
  volatile uint32_t CONEN;
  volatile uint32_t CONFLAG;
  union {
    volatile uint32_t SCTCAP_0_;
    volatile uint32_t SCTMATCH_0_;
  };
  union {
    volatile uint32_t SCTCAP_1_;
    volatile uint32_t SCTMATCH_1_;
  };
  union {
    volatile uint32_t SCTCAP_2_;
    volatile uint32_t SCTMATCH_2_;
  };
  union {
    volatile uint32_t SCTCAP_3_;
    volatile uint32_t SCTMATCH_3_;
  };
  union {
    volatile uint32_t SCTCAP_4_;
    volatile uint32_t SCTMATCH_4_;
  };
  union {
    volatile uint32_t SCTCAP_5_;
    volatile uint32_t SCTMATCH_5_;
  };
  union {
    volatile uint32_t SCTCAP_6_;
    volatile uint32_t SCTMATCH_6_;
  };
  union {
    volatile uint32_t SCTCAP_7_;
    volatile uint32_t SCTMATCH_7_;
  };
  union {
    volatile uint32_t SCTCAP_8_;
    volatile uint32_t SCTMATCH_8_;
  };
  union {
    volatile uint32_t SCTCAP_9_;
    volatile uint32_t SCTMATCH_9_;
  };
  volatile uint32_t RESERVED_128[54];
  union {
    volatile uint32_t SCTCAPCTRL_0_;
    volatile uint32_t SCTMATCHREL_0_;
  };
  union {
    volatile uint32_t SCTCAPCTRL_1_;
    volatile uint32_t SCTMATCHREL_1_;
  };
  union {
    volatile uint32_t SCTCAPCTRL_2_;
    volatile uint32_t SCTMATCHREL_2_;
  };
  union {
    volatile uint32_t SCTCAPCTRL_3_;
    volatile uint32_t SCTMATCHREL_3_;
  };
  union {
    volatile uint32_t SCTCAPCTRL_4_;
    volatile uint32_t SCTMATCHREL_4_;
  };
  union {
    volatile uint32_t SCTCAPCTRL_5_;
    volatile uint32_t SCTMATCHREL_5_;
  };
  union {
    volatile uint32_t SCTCAPCTRL_6_;
    volatile uint32_t SCTMATCHREL_6_;
  };
  union {
    volatile uint32_t SCTCAPCTRL_7_;
    volatile uint32_t SCTMATCHREL_7_;
  };
  union {
    volatile uint32_t SCTCAPCTRL_8_;
    volatile uint32_t SCTMATCHREL_8_;
  };
  union {
    volatile uint32_t SCTCAPCTRL_9_;
    volatile uint32_t SCTMATCHREL_9_;
  };
  volatile uint32_t RESERVED_228[54];
  volatile uint32_t EVENT_0_STATE;
  volatile uint32_t EVENT_0_CTRL;
  volatile uint32_t EVENT_1_STATE;
  volatile uint32_t EVENT_1_CTRL;
  volatile uint32_t EVENT_2_STATE;
  volatile uint32_t EVENT_2_CTRL;
  volatile uint32_t EVENT_3_STATE;
  volatile uint32_t EVENT_3_CTRL;
  volatile uint32_t EVENT_4_STATE;
  volatile uint32_t EVENT_4_CTRL;
  volatile uint32_t EVENT_5_STATE;
  volatile uint32_t EVENT_5_CTRL;
  volatile uint32_t EVENT_6_STATE;
  volatile uint32_t EVENT_6_CTRL;
  volatile uint32_t EVENT_7_STATE;
  volatile uint32_t EVENT_7_CTRL;
  volatile uint32_t EVENT_8_STATE;
  volatile uint32_t EVENT_8_CTRL;
  volatile uint32_t EVENT_9_STATE;
  volatile uint32_t EVENT_9_CTRL;
  volatile uint32_t RESERVED_350[108];
  volatile uint32_t OUT_0_SET;
  volatile uint32_t OUT_0_CLR;
  volatile uint32_t OUT_1_SET;
  volatile uint32_t OUT_1_CLR;
  volatile uint32_t OUT_2_SET;
  volatile uint32_t OUT_2_CLR;
  volatile uint32_t OUT_3_SET;
  volatile uint32_t OUT_3_CLR;
  volatile uint32_t OUT_4_SET;
  volatile uint32_t OUT_4_CLR;
  volatile uint32_t OUT_5_SET;
  volatile uint32_t OUT_5_CLR;
  volatile uint32_t OUT_6_SET;
  volatile uint32_t OUT_6_CLR;
  volatile uint32_t OUT_7_SET;
  volatile uint32_t OUT_7_CLR;
  volatile uint32_t RESERVED_540[175];
  volatile uint32_t MODULECONTENT;
} zl_sct0_t;

#define ZL_SCT0 ((zl_sct0_t *)0x40085000u)
typedef struct {
  volatile uint32_t RESERVED_0[512];
  volatile uint32_t CFG;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t TIMEOUT;
  volatile uint32_t CLKDIV;
  volatile uint32_t INTSTAT;
  volatile uint32_t RESERVED_81C;
  volatile uint32_t MSTCTL;
  volatile uint32_t MSTTIME;
  volatile uint32_t MSTDAT;
  volatile uint32_t RESERVED_82C[5];
  volatile uint32_t SLVCTL;
  volatile uint32_t SLVDAT;
  volatile uint32_t SLVADR_0_;
  volatile uint32_t SLVADR_1_;
  volatile uint32_t SLVADR_2_;
  volatile uint32_t SLVADR_3_;
  volatile uint32_t SLVQUAL0;
  volatile uint32_t RESERVED_85C[9];
  volatile uint32_t MONRXDAT;
  volatile uint32_t RESERVED_884[478];
  volatile uint32_t ID;
} zl_i2c0_t;

#define ZL_I2C0 ((zl_i2c0_t *)0x40086000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40087000u)
typedef struct {
  volatile uint32_t RESERVED_0[256];
  volatile uint32_t CFG;
  volatile uint32_t DLY;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RESERVED_414[4];
  volatile uint32_t DIV;
  volatile uint32_t INTSTAT;
  volatile uint32_t RESERVED_42C[629];
  volatile uint32_t FIFOCFG;
  volatile uint32_t FIFOSTAT;
  volatile uint32_t FIFOTRIG;
  volatile uint32_t RESERVED_E0C;
  volatile uint32_t FIFOINTENSET;
  volatile uint32_t FIFOINTENCLR;
  volatile uint32_t FIFOINTSTAT;
  volatile uint32_t RESERVED_E1C;
  volatile uint32_t FIFOWR;
  volatile uint32_t RESERVED_E24[3];
  volatile uint32_t FIFORD;
  volatile uint32_t RESERVED_E34[3];
  volatile uint32_t FIFORDNOPOP;
  volatile uint32_t RESERVED_E44[110];
  volatile uint32_t ID;
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x40087000u)
#define ZL_SPI1 ((zl_spi0_t *)0x4008F000u)
typedef struct {
  volatile uint32_t SYS_CTRL;
  volatile uint32_t STATUS;
  volatile uint32_t INT;
  volatile uint32_t INTEN;
  volatile uint32_t RESERVED_10[4];
  volatile uint32_t TE_CTRL;
  volatile uint32_t TE_SRC_BASE;
  volatile uint32_t TE_DST_BASE;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t MOU_CTRL;
  volatile uint32_t MA_SRC_BASE;
  volatile uint32_t MB_SRC_BASE;
  volatile uint32_t MO_DST_BASE;
  volatile uint32_t MOU_SCALEA;
  volatile uint32_t MOU_SCALEB;
  volatile uint32_t RESERVED_58[2];
  volatile uint32_t SE_CTRL;
  volatile uint32_t SE_SRC_BASE;
  volatile uint32_t SE_IDX;
  volatile uint32_t SE_SUM;
  volatile uint32_t SE_PWR;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t COR_CTRL;
  volatile uint32_t CX_SRC_BASE;
  volatile uint32_t CY_SRC_BASE;
  volatile uint32_t CO_DST_BASE;
  volatile uint32_t COR_OFFSET;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t FIR_CFG_CH0;
  volatile uint32_t FIR_CFG_CH1;
  volatile uint32_t FIR_CFG_CH2;
  volatile uint32_t FIR_CFG_CH3;
  volatile uint32_t FIR_CFG_CH4;
  volatile uint32_t FIR_CFG_CH5;
  volatile uint32_t FIR_CFG_CH6;
  volatile uint32_t FIR_CFG_CH7;
  volatile uint32_t FIR_CFG_CH8;
  volatile uint32_t RESERVED_C4[3];
  volatile uint32_t FIR_DAT0_FX;
  volatile uint32_t FIR_DAT1_FX;
  volatile uint32_t FIR_DAT2_FX;
  volatile uint32_t FIR_DAT3_FX;
  volatile uint32_t FIR_DAT4_FX;
  volatile uint32_t FIR_DAT5_FX;
  volatile uint32_t FIR_DAT6_FX;
  volatile uint32_t FIR_DAT7_FX;
  volatile uint32_t FIR_DAT8_FX;
  volatile uint32_t RESERVED_F4[3];
  volatile uint32_t FIR_DAT0_FL;
  volatile uint32_t FIR_DAT1_FL;
  volatile uint32_t FIR_DAT2_FL;
  volatile uint32_t FIR_DAT3_FL;
  volatile uint32_t FIR_DAT4_FL;
  volatile uint32_t FIR_DAT5_FL;
  volatile uint32_t FIR_DAT6_FL;
  volatile uint32_t FIR_DAT7_FL;
  volatile uint32_t FIR_DAT8_FL;
  volatile uint32_t RESERVED_124[7];
  volatile uint32_t SIN_COS_IXOX;
  volatile uint32_t SIN_COS_IXOL;
  volatile uint32_t SIN_COS_ILOX;
  volatile uint32_t SIN_COS_ILOL;
  volatile uint32_t LN_SQRT_IXOX;
  volatile uint32_t LN_SQRT_IXOL;
  volatile uint32_t LN_SQRT_ILOX;
  volatile uint32_t LN_SQRT_ILOL;
  volatile uint32_t CORDIC_T0UP_IXOX;
  volatile uint32_t CORDIC_T0UP_IXOL;
  volatile uint32_t CORDIC_T0UP_ILOX;
  volatile uint32_t CORDIC_T0UP_ILOL;
  volatile uint32_t CORDIC_T0UN_IXOX;
  volatile uint32_t CORDIC_T0UN_IXOL;
  volatile uint32_t CORDIC_T0UN_ILOX;
  volatile uint32_t CORDIC_T0UN_ILOL;
  volatile uint32_t CORDIC_T1UP_IXOX;
  volatile uint32_t CORDIC_T1UP_IXOL;
  volatile uint32_t CORDIC_T1UP_ILOX;
  volatile uint32_t CORDIC_T1UP_ILOL;
  volatile uint32_t CORDIC_T1UN_IXOX;
  volatile uint32_t CORDIC_T1UN_IXOL;
  volatile uint32_t CORDIC_T1UN_ILOX;
  volatile uint32_t CORDIC_T1UN_ILOL;
} zl_fsp_t;

#define ZL_FSP ((zl_fsp_t *)0x40088000u)
typedef struct {
  volatile uint32_t DATA;
  volatile uint32_t DATAOUT;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t OUTENSET;
  volatile uint32_t OUTENCLR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTTYPESET;
  volatile uint32_t INTTYPECLR;
  volatile uint32_t INTPOLSET;
  volatile uint32_t INTPOLCLR;
  volatile uint32_t INTSTATUS;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x4008C000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x4008D000u)
typedef struct {
  volatile uint32_t MODE;
  volatile uint32_t SEED;
  union {
    volatile uint32_t SUM;
    volatile uint32_t WR_DATA;
  };
} zl_crc_engine_t;

#define ZL_CRC_ENGINE ((zl_crc_engine_t *)0x4008E000u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
