/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MIMXRT1062（CPU CM7，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t MPR;
  volatile uint32_t RESERVED_4[15];
  volatile uint32_t OPACR;
  volatile uint32_t OPACR1;
  volatile uint32_t OPACR2;
  volatile uint32_t OPACR3;
  volatile uint32_t OPACR4;
} zl_aipstz1_t;

#define ZL_AIPSTZ1 ((zl_aipstz1_t *)0x4007C000u)
#define ZL_AIPSTZ2 ((zl_aipstz1_t *)0x4017C000u)
#define ZL_AIPSTZ3 ((zl_aipstz1_t *)0x4027C000u)
#define ZL_AIPSTZ4 ((zl_aipstz1_t *)0x4037C000u)
typedef struct {
  volatile uint32_t REG0;
  volatile uint32_t REG1;
  volatile uint32_t REG2;
  volatile uint32_t REG3;
} zl_dcdc_t;

#define ZL_DCDC ((zl_dcdc_t *)0x40080000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t RESERVED_4[55];
  volatile uint32_t LTMR64H;
  volatile uint32_t LTMR64L;
  volatile uint32_t RESERVED_E8[6];
  volatile uint32_t TIMER_0_LDVAL;
  volatile uint32_t TIMER_0_CVAL;
  volatile uint32_t TIMER_0_TCTRL;
  volatile uint32_t TIMER_0_TFLG;
  volatile uint32_t TIMER_1_LDVAL;
  volatile uint32_t TIMER_1_CVAL;
  volatile uint32_t TIMER_1_TCTRL;
  volatile uint32_t TIMER_1_TFLG;
  volatile uint32_t TIMER_2_LDVAL;
  volatile uint32_t TIMER_2_CVAL;
  volatile uint32_t TIMER_2_TCTRL;
  volatile uint32_t TIMER_2_TFLG;
  volatile uint32_t TIMER_3_LDVAL;
  volatile uint32_t TIMER_3_CVAL;
  volatile uint32_t TIMER_3_TCTRL;
  volatile uint32_t TIMER_3_TFLG;
} zl_pit_t;

#define ZL_PIT ((zl_pit_t *)0x40084000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cmp1_t;

/* CMP1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR0@0x0(8 位)、CR1@0x1(8 位)、FPR@0x2(8 位)、SCR@0x3(8 位)、DACCR@0x4(8 位)、MUXCR@0x5(8 位)
 */
#define ZL_CMP1 ((zl_cmp1_t *)0x40094000u)
#define ZL_CMP2 ((zl_cmp1_t *)0x40094008u)
#define ZL_CMP3 ((zl_cmp1_t *)0x40094010u)
#define ZL_CMP4 ((zl_cmp1_t *)0x40094018u)
typedef struct {
  volatile uint32_t GPR0;
  volatile uint32_t GPR1;
  volatile uint32_t GPR2;
  volatile uint32_t GPR3;
} zl_iomuxc_snvs_gpr_t;

#define ZL_IOMUXC_SNVS_GPR ((zl_iomuxc_snvs_gpr_t *)0x400A4000u)
typedef struct {
  volatile uint32_t SW_MUX_CTL_PAD_WAKEUP;
  volatile uint32_t SW_MUX_CTL_PAD_PMIC_ON_REQ;
  volatile uint32_t SW_MUX_CTL_PAD_PMIC_STBY_REQ;
  volatile uint32_t SW_PAD_CTL_PAD_TEST_MODE;
  volatile uint32_t SW_PAD_CTL_PAD_POR_B;
  volatile uint32_t SW_PAD_CTL_PAD_ONOFF;
  volatile uint32_t SW_PAD_CTL_PAD_WAKEUP;
  volatile uint32_t SW_PAD_CTL_PAD_PMIC_ON_REQ;
  volatile uint32_t SW_PAD_CTL_PAD_PMIC_STBY_REQ;
} zl_iomuxc_snvs_t;

#define ZL_IOMUXC_SNVS ((zl_iomuxc_snvs_t *)0x400A8000u)
typedef struct {
  volatile uint32_t GPR0;
  volatile uint32_t GPR1;
  volatile uint32_t GPR2;
  volatile uint32_t GPR3;
  volatile uint32_t GPR4;
  volatile uint32_t GPR5;
  volatile uint32_t GPR6;
  volatile uint32_t GPR7;
  volatile uint32_t GPR8;
  volatile uint32_t GPR9;
  volatile uint32_t GPR10;
  volatile uint32_t GPR11;
  volatile uint32_t GPR12;
  volatile uint32_t GPR13;
  volatile uint32_t GPR14;
  volatile uint32_t GPR15;
  volatile uint32_t GPR16;
  volatile uint32_t GPR17;
  volatile uint32_t GPR18;
  volatile uint32_t GPR19;
  volatile uint32_t GPR20;
  volatile uint32_t GPR21;
  volatile uint32_t GPR22;
  volatile uint32_t GPR23;
  volatile uint32_t GPR24;
  volatile uint32_t GPR25;
  volatile uint32_t GPR26;
  volatile uint32_t GPR27;
  volatile uint32_t GPR28;
  volatile uint32_t GPR29;
  volatile uint32_t GPR30;
  volatile uint32_t GPR31;
  volatile uint32_t GPR32;
  volatile uint32_t GPR33;
  volatile uint32_t GPR34;
} zl_iomuxc_gpr_t;

#define ZL_IOMUXC_GPR ((zl_iomuxc_gpr_t *)0x400AC000u)
typedef struct {
  volatile uint32_t TCM_CTRL;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t INT_STATUS;
  volatile uint32_t INT_STAT_EN;
  volatile uint32_t INT_SIG_EN;
} zl_flexram_t;

#define ZL_FLEXRAM ((zl_flexram_t *)0x400B0000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ewm_t;

/* EWM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SERV@0x1(8 位)、CMPL@0x2(8 位)、CMPH@0x3(8 位)、CLKCTRL@0x4(8 位)、CLKPRESCALER@0x5(8 位)
 */
#define ZL_EWM ((zl_ewm_t *)0x400B4000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wdog1_t;

/* WDOG1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   WCR@0x0(16 位)、WSR@0x2(16 位)、WRSR@0x4(16 位)、WICR@0x6(16 位)、WMCR@0x8(16 位)
 */
#define ZL_WDOG1 ((zl_wdog1_t *)0x400B8000u)
#define ZL_WDOG2 ((zl_wdog1_t *)0x400D0000u)
typedef struct {
  volatile uint32_t CS;
  volatile uint32_t CNT;
  volatile uint32_t TOVAL;
  volatile uint32_t WIN;
} zl_rtwdog_t;

#define ZL_RTWDOG ((zl_rtwdog_t *)0x400BC000u)
typedef struct {
  volatile uint32_t HC0;
  volatile uint32_t HC1;
  volatile uint32_t HC2;
  volatile uint32_t HC3;
  volatile uint32_t HC4;
  volatile uint32_t HC5;
  volatile uint32_t HC6;
  volatile uint32_t HC7;
  volatile uint32_t HS;
  volatile uint32_t R0;
  volatile uint32_t R1;
  volatile uint32_t R2;
  volatile uint32_t R3;
  volatile uint32_t R4;
  volatile uint32_t R5;
  volatile uint32_t R6;
  volatile uint32_t R7;
  volatile uint32_t CFG;
  volatile uint32_t GC;
  volatile uint32_t GS;
  volatile uint32_t CV;
  volatile uint32_t OFS;
  volatile uint32_t CAL;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x400C4000u)
#define ZL_ADC2 ((zl_adc1_t *)0x400C8000u)
typedef struct {
  volatile uint32_t MCTL;
  volatile uint32_t SCMISC;
  volatile uint32_t PKRRNG;
  union {
    volatile uint32_t PKRMAX;
    volatile uint32_t PKRSQ;
  };
  volatile uint32_t SDCTL;
  union {
    volatile uint32_t SBLIM;
    volatile uint32_t TOTSAM;
  };
  volatile uint32_t FRQMIN;
  union {
    volatile uint32_t FRQCNT;
    volatile uint32_t FRQMAX;
  };
  union {
    volatile uint32_t SCMC;
    volatile uint32_t SCML;
  };
  union {
    volatile uint32_t SCR1C;
    volatile uint32_t SCR1L;
  };
  union {
    volatile uint32_t SCR2C;
    volatile uint32_t SCR2L;
  };
  union {
    volatile uint32_t SCR3C;
    volatile uint32_t SCR3L;
  };
  union {
    volatile uint32_t SCR4C;
    volatile uint32_t SCR4L;
  };
  union {
    volatile uint32_t SCR5C;
    volatile uint32_t SCR5L;
  };
  union {
    volatile uint32_t SCR6PC;
    volatile uint32_t SCR6PL;
  };
  volatile uint32_t STATUS;
  volatile uint32_t ENT_0_;
  volatile uint32_t ENT_1_;
  volatile uint32_t ENT_2_;
  volatile uint32_t ENT_3_;
  volatile uint32_t ENT_4_;
  volatile uint32_t ENT_5_;
  volatile uint32_t ENT_6_;
  volatile uint32_t ENT_7_;
  volatile uint32_t ENT_8_;
  volatile uint32_t ENT_9_;
  volatile uint32_t ENT_10_;
  volatile uint32_t ENT_11_;
  volatile uint32_t ENT_12_;
  volatile uint32_t ENT_13_;
  volatile uint32_t ENT_14_;
  volatile uint32_t ENT_15_;
  volatile uint32_t PKRCNT10;
  volatile uint32_t PKRCNT32;
  volatile uint32_t PKRCNT54;
  volatile uint32_t PKRCNT76;
  volatile uint32_t PKRCNT98;
  volatile uint32_t PKRCNTBA;
  volatile uint32_t PKRCNTDC;
  volatile uint32_t PKRCNTFE;
  volatile uint32_t SEC_CFG;
  volatile uint32_t INT_CTRL;
  volatile uint32_t INT_MASK;
  volatile uint32_t INT_STATUS;
  volatile uint32_t RESERVED_B0[16];
  volatile uint32_t VID1;
  volatile uint32_t VID2;
} zl_trng_t;

#define ZL_TRNG ((zl_trng_t *)0x400CC000u)
typedef struct {
  volatile uint32_t HPLR;
  volatile uint32_t HPCOMR;
  volatile uint32_t HPCR;
  volatile uint32_t HPSICR;
  volatile uint32_t HPSVCR;
  volatile uint32_t HPSR;
  volatile uint32_t HPSVSR;
  volatile uint32_t HPHACIVR;
  volatile uint32_t HPHACR;
  volatile uint32_t HPRTCMR;
  volatile uint32_t HPRTCLR;
  volatile uint32_t HPTAMR;
  volatile uint32_t HPTALR;
  volatile uint32_t LPLR;
  volatile uint32_t LPCR;
  volatile uint32_t LPMKCR;
  volatile uint32_t LPSVCR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t LPTDCR;
  volatile uint32_t LPSR;
  volatile uint32_t LPSRTCMR;
  volatile uint32_t LPSRTCLR;
  volatile uint32_t LPTAR;
  volatile uint32_t LPSMCMR;
  volatile uint32_t LPSMCLR;
  volatile uint32_t LPPGDR;
  volatile uint32_t LPGPR0_legacy_alias;
  volatile uint32_t LPZMKR_0_;
  volatile uint32_t LPZMKR_1_;
  volatile uint32_t LPZMKR_2_;
  volatile uint32_t LPZMKR_3_;
  volatile uint32_t LPZMKR_4_;
  volatile uint32_t LPZMKR_5_;
  volatile uint32_t LPZMKR_6_;
  volatile uint32_t LPZMKR_7_;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t LPGPR_alias_0_;
  volatile uint32_t LPGPR_alias_1_;
  volatile uint32_t LPGPR_alias_2_;
  volatile uint32_t LPGPR_alias_3_;
  volatile uint32_t RESERVED_A0[24];
  volatile uint32_t LPGPR_0_;
  volatile uint32_t LPGPR_1_;
  volatile uint32_t LPGPR_2_;
  volatile uint32_t LPGPR_3_;
  volatile uint32_t LPGPR_4_;
  volatile uint32_t LPGPR_5_;
  volatile uint32_t LPGPR_6_;
  volatile uint32_t LPGPR_7_;
  volatile uint32_t RESERVED_120[694];
  volatile uint32_t HPVIDR1;
  volatile uint32_t HPVIDR2;
} zl_snvs_t;

#define ZL_SNVS ((zl_snvs_t *)0x400D4000u)
typedef struct {
  volatile uint32_t PLL_ARM;
  volatile uint32_t PLL_ARM_SET;
  volatile uint32_t PLL_ARM_CLR;
  volatile uint32_t PLL_ARM_TOG;
  volatile uint32_t PLL_USB1;
  volatile uint32_t PLL_USB1_SET;
  volatile uint32_t PLL_USB1_CLR;
  volatile uint32_t PLL_USB1_TOG;
  volatile uint32_t PLL_USB2;
  volatile uint32_t PLL_USB2_SET;
  volatile uint32_t PLL_USB2_CLR;
  volatile uint32_t PLL_USB2_TOG;
  volatile uint32_t PLL_SYS;
  volatile uint32_t PLL_SYS_SET;
  volatile uint32_t PLL_SYS_CLR;
  volatile uint32_t PLL_SYS_TOG;
  volatile uint32_t PLL_SYS_SS;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t PLL_SYS_NUM;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t PLL_SYS_DENOM;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PLL_AUDIO;
  volatile uint32_t PLL_AUDIO_SET;
  volatile uint32_t PLL_AUDIO_CLR;
  volatile uint32_t PLL_AUDIO_TOG;
  volatile uint32_t PLL_AUDIO_NUM;
  volatile uint32_t RESERVED_84[3];
  volatile uint32_t PLL_AUDIO_DENOM;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t PLL_VIDEO;
  volatile uint32_t PLL_VIDEO_SET;
  volatile uint32_t PLL_VIDEO_CLR;
  volatile uint32_t PLL_VIDEO_TOG;
  volatile uint32_t PLL_VIDEO_NUM;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t PLL_VIDEO_DENOM;
  volatile uint32_t RESERVED_C4[7];
  volatile uint32_t PLL_ENET;
  volatile uint32_t PLL_ENET_SET;
  volatile uint32_t PLL_ENET_CLR;
  volatile uint32_t PLL_ENET_TOG;
  volatile uint32_t PFD_480;
  volatile uint32_t PFD_480_SET;
  volatile uint32_t PFD_480_CLR;
  volatile uint32_t PFD_480_TOG;
  volatile uint32_t PFD_528;
  volatile uint32_t PFD_528_SET;
  volatile uint32_t PFD_528_CLR;
  volatile uint32_t PFD_528_TOG;
  volatile uint32_t RESERVED_110[16];
  volatile uint32_t MISC0;
  volatile uint32_t MISC0_SET;
  volatile uint32_t MISC0_CLR;
  volatile uint32_t MISC0_TOG;
  volatile uint32_t MISC1;
  volatile uint32_t MISC1_SET;
  volatile uint32_t MISC1_CLR;
  volatile uint32_t MISC1_TOG;
  volatile uint32_t MISC2;
  volatile uint32_t MISC2_SET;
  volatile uint32_t MISC2_CLR;
  volatile uint32_t MISC2_TOG;
} zl_ccm_analog_t;

#define ZL_CCM_ANALOG ((zl_ccm_analog_t *)0x400D8000u)
typedef struct {
  volatile uint32_t RESERVED_0[68];
  volatile uint32_t REG_1P1;
  volatile uint32_t REG_1P1_SET;
  volatile uint32_t REG_1P1_CLR;
  volatile uint32_t REG_1P1_TOG;
  volatile uint32_t REG_3P0;
  volatile uint32_t REG_3P0_SET;
  volatile uint32_t REG_3P0_CLR;
  volatile uint32_t REG_3P0_TOG;
  volatile uint32_t REG_2P5;
  volatile uint32_t REG_2P5_SET;
  volatile uint32_t REG_2P5_CLR;
  volatile uint32_t REG_2P5_TOG;
  volatile uint32_t REG_CORE;
  volatile uint32_t REG_CORE_SET;
  volatile uint32_t REG_CORE_CLR;
  volatile uint32_t REG_CORE_TOG;
  volatile uint32_t MISC0;
  volatile uint32_t MISC0_SET;
  volatile uint32_t MISC0_CLR;
  volatile uint32_t MISC0_TOG;
  volatile uint32_t MISC1;
  volatile uint32_t MISC1_SET;
  volatile uint32_t MISC1_CLR;
  volatile uint32_t MISC1_TOG;
  volatile uint32_t MISC2;
  volatile uint32_t MISC2_SET;
  volatile uint32_t MISC2_CLR;
  volatile uint32_t MISC2_TOG;
} zl_pmu_t;

#define ZL_PMU ((zl_pmu_t *)0x400D8000u)
typedef struct {
  volatile uint32_t RESERVED_0[96];
  volatile uint32_t TEMPSENSE0;
  volatile uint32_t TEMPSENSE0_SET;
  volatile uint32_t TEMPSENSE0_CLR;
  volatile uint32_t TEMPSENSE0_TOG;
  volatile uint32_t TEMPSENSE1;
  volatile uint32_t TEMPSENSE1_SET;
  volatile uint32_t TEMPSENSE1_CLR;
  volatile uint32_t TEMPSENSE1_TOG;
  volatile uint32_t RESERVED_1A0[60];
  volatile uint32_t TEMPSENSE2;
  volatile uint32_t TEMPSENSE2_SET;
  volatile uint32_t TEMPSENSE2_CLR;
  volatile uint32_t TEMPSENSE2_TOG;
} zl_tempmon_t;

#define ZL_TEMPMON ((zl_tempmon_t *)0x400D8000u)
typedef struct {
  volatile uint32_t RESERVED_0[104];
  volatile uint32_t USB1_VBUS_DETECT;
  volatile uint32_t USB1_VBUS_DETECT_SET;
  volatile uint32_t USB1_VBUS_DETECT_CLR;
  volatile uint32_t USB1_VBUS_DETECT_TOG;
  volatile uint32_t USB1_CHRG_DETECT;
  volatile uint32_t USB1_CHRG_DETECT_SET;
  volatile uint32_t USB1_CHRG_DETECT_CLR;
  volatile uint32_t USB1_CHRG_DETECT_TOG;
  volatile uint32_t USB1_VBUS_DETECT_STAT;
  volatile uint32_t RESERVED_1C4[3];
  volatile uint32_t USB1_CHRG_DETECT_STAT;
  volatile uint32_t RESERVED_1D4[3];
  volatile uint32_t USB1_LOOPBACK;
  volatile uint32_t USB1_LOOPBACK_SET;
  volatile uint32_t USB1_LOOPBACK_CLR;
  volatile uint32_t USB1_LOOPBACK_TOG;
  volatile uint32_t USB1_MISC;
  volatile uint32_t USB1_MISC_SET;
  volatile uint32_t USB1_MISC_CLR;
  volatile uint32_t USB1_MISC_TOG;
  volatile uint32_t USB2_VBUS_DETECT;
  volatile uint32_t USB2_VBUS_DETECT_SET;
  volatile uint32_t USB2_VBUS_DETECT_CLR;
  volatile uint32_t USB2_VBUS_DETECT_TOG;
  volatile uint32_t USB2_CHRG_DETECT;
  volatile uint32_t USB2_CHRG_DETECT_SET;
  volatile uint32_t USB2_CHRG_DETECT_CLR;
  volatile uint32_t USB2_CHRG_DETECT_TOG;
  volatile uint32_t USB2_VBUS_DETECT_STAT;
  volatile uint32_t RESERVED_224[3];
  volatile uint32_t USB2_CHRG_DETECT_STAT;
  volatile uint32_t RESERVED_234[3];
  volatile uint32_t USB2_LOOPBACK;
  volatile uint32_t USB2_LOOPBACK_SET;
  volatile uint32_t USB2_LOOPBACK_CLR;
  volatile uint32_t USB2_LOOPBACK_TOG;
  volatile uint32_t USB2_MISC;
  volatile uint32_t USB2_MISC_SET;
  volatile uint32_t USB2_MISC_CLR;
  volatile uint32_t USB2_MISC_TOG;
  volatile uint32_t DIGPROG;
} zl_usb_analog_t;

#define ZL_USB_ANALOG ((zl_usb_analog_t *)0x400D8000u)
typedef struct {
  volatile uint32_t RESERVED_0[84];
  volatile uint32_t MISC0;
  volatile uint32_t MISC0_SET;
  volatile uint32_t MISC0_CLR;
  volatile uint32_t MISC0_TOG;
  volatile uint32_t RESERVED_160[68];
  volatile uint32_t LOWPWR_CTRL;
  volatile uint32_t LOWPWR_CTRL_SET;
  volatile uint32_t LOWPWR_CTRL_CLR;
  volatile uint32_t LOWPWR_CTRL_TOG;
  volatile uint32_t RESERVED_280[8];
  volatile uint32_t OSC_CONFIG0;
  volatile uint32_t OSC_CONFIG0_SET;
  volatile uint32_t OSC_CONFIG0_CLR;
  volatile uint32_t OSC_CONFIG0_TOG;
  volatile uint32_t OSC_CONFIG1;
  volatile uint32_t OSC_CONFIG1_SET;
  volatile uint32_t OSC_CONFIG1_CLR;
  volatile uint32_t OSC_CONFIG1_TOG;
  volatile uint32_t OSC_CONFIG2;
  volatile uint32_t OSC_CONFIG2_SET;
  volatile uint32_t OSC_CONFIG2_CLR;
  volatile uint32_t OSC_CONFIG2_TOG;
} zl_xtalosc24m_t;

#define ZL_XTALOSC24M ((zl_xtalosc24m_t *)0x400D8000u)
typedef struct {
  volatile uint32_t PWD;
  volatile uint32_t PWD_SET;
  volatile uint32_t PWD_CLR;
  volatile uint32_t PWD_TOG;
  volatile uint32_t TX;
  volatile uint32_t TX_SET;
  volatile uint32_t TX_CLR;
  volatile uint32_t TX_TOG;
  volatile uint32_t RX;
  volatile uint32_t RX_SET;
  volatile uint32_t RX_CLR;
  volatile uint32_t RX_TOG;
  volatile uint32_t CTRL;
  volatile uint32_t CTRL_SET;
  volatile uint32_t CTRL_CLR;
  volatile uint32_t CTRL_TOG;
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t DEBUG;
  volatile uint32_t DEBUG_SET;
  volatile uint32_t DEBUG_CLR;
  volatile uint32_t DEBUG_TOG;
  volatile uint32_t DEBUG0_STATUS;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t DEBUG1;
  volatile uint32_t DEBUG1_SET;
  volatile uint32_t DEBUG1_CLR;
  volatile uint32_t DEBUG1_TOG;
  volatile uint32_t VERSION;
} zl_usbphy1_t;

#define ZL_USBPHY1 ((zl_usbphy1_t *)0x400D9000u)
#define ZL_USBPHY2 ((zl_usbphy1_t *)0x400DA000u)
typedef struct {
  volatile uint32_t CSL0;
  volatile uint32_t CSL1;
  volatile uint32_t CSL2;
  volatile uint32_t CSL3;
  volatile uint32_t CSL4;
  volatile uint32_t CSL5;
  volatile uint32_t CSL6;
  volatile uint32_t CSL7;
  volatile uint32_t CSL8;
  volatile uint32_t CSL9;
  volatile uint32_t CSL10;
  volatile uint32_t CSL11;
  volatile uint32_t CSL12;
  volatile uint32_t CSL13;
  volatile uint32_t CSL14;
  volatile uint32_t CSL15;
  volatile uint32_t CSL16;
  volatile uint32_t CSL17;
  volatile uint32_t CSL18;
  volatile uint32_t CSL19;
  volatile uint32_t CSL20;
  volatile uint32_t CSL21;
  volatile uint32_t CSL22;
  volatile uint32_t CSL23;
  volatile uint32_t CSL24;
  volatile uint32_t CSL25;
  volatile uint32_t CSL26;
  volatile uint32_t CSL27;
  volatile uint32_t CSL28;
  volatile uint32_t CSL29;
  volatile uint32_t CSL30;
  volatile uint32_t CSL31;
  volatile uint32_t RESERVED_80[96];
  volatile uint32_t HP0;
  volatile uint32_t RESERVED_204[5];
  volatile uint32_t SA;
  volatile uint32_t RESERVED_21C[79];
  volatile uint32_t HPCONTROL0;
} zl_csu_t;

#define ZL_CSU ((zl_csu_t *)0x400DC000u)
typedef struct {
  volatile uint32_t BASIC_SETTING;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t PRE_CHARGE_TIME;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t FLOW_CONTROL;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t MEASEURE_VALUE;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t INT_EN;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t INT_SIG_EN;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t INT_STATUS;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t DEBUG_MODE;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t DEBUG_MODE2;
} zl_tsc_t;

#define ZL_TSC ((zl_tsc_t *)0x400E0000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t ES;
  volatile uint32_t RESERVED_8;
  volatile uint32_t ERQ;
  volatile uint32_t RESERVED_10;
  volatile uint32_t EEI;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t INT;
  volatile uint32_t RESERVED_28;
  volatile uint32_t ERR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t HRS;
  volatile uint32_t RESERVED_38[3];
  volatile uint32_t EARS;
  volatile uint32_t RESERVED_48[1006];
  volatile uint32_t TCD0_SADDR;
  volatile uint32_t RESERVED_1004;
  union {
    volatile uint32_t TCD0_NBYTES_MLNO;
    volatile uint32_t TCD0_NBYTES_MLOFFNO;
    volatile uint32_t TCD0_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD0_SLAST;
  volatile uint32_t TCD0_DADDR;
  volatile uint32_t RESERVED_1014;
  volatile uint32_t TCD0_DLASTSGA;
  volatile uint32_t RESERVED_101C;
  volatile uint32_t TCD1_SADDR;
  volatile uint32_t RESERVED_1024;
  union {
    volatile uint32_t TCD1_NBYTES_MLNO;
    volatile uint32_t TCD1_NBYTES_MLOFFNO;
    volatile uint32_t TCD1_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD1_SLAST;
  volatile uint32_t TCD1_DADDR;
  volatile uint32_t RESERVED_1034;
  volatile uint32_t TCD1_DLASTSGA;
  volatile uint32_t RESERVED_103C;
  volatile uint32_t TCD2_SADDR;
  volatile uint32_t RESERVED_1044;
  union {
    volatile uint32_t TCD2_NBYTES_MLNO;
    volatile uint32_t TCD2_NBYTES_MLOFFNO;
    volatile uint32_t TCD2_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD2_SLAST;
  volatile uint32_t TCD2_DADDR;
  volatile uint32_t RESERVED_1054;
  volatile uint32_t TCD2_DLASTSGA;
  volatile uint32_t RESERVED_105C;
  volatile uint32_t TCD3_SADDR;
  volatile uint32_t RESERVED_1064;
  union {
    volatile uint32_t TCD3_NBYTES_MLNO;
    volatile uint32_t TCD3_NBYTES_MLOFFNO;
    volatile uint32_t TCD3_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD3_SLAST;
  volatile uint32_t TCD3_DADDR;
  volatile uint32_t RESERVED_1074;
  volatile uint32_t TCD3_DLASTSGA;
  volatile uint32_t RESERVED_107C;
  volatile uint32_t TCD4_SADDR;
  volatile uint32_t RESERVED_1084;
  union {
    volatile uint32_t TCD4_NBYTES_MLNO;
    volatile uint32_t TCD4_NBYTES_MLOFFNO;
    volatile uint32_t TCD4_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD4_SLAST;
  volatile uint32_t TCD4_DADDR;
  volatile uint32_t RESERVED_1094;
  volatile uint32_t TCD4_DLASTSGA;
  volatile uint32_t RESERVED_109C;
  volatile uint32_t TCD5_SADDR;
  volatile uint32_t RESERVED_10A4;
  union {
    volatile uint32_t TCD5_NBYTES_MLNO;
    volatile uint32_t TCD5_NBYTES_MLOFFNO;
    volatile uint32_t TCD5_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD5_SLAST;
  volatile uint32_t TCD5_DADDR;
  volatile uint32_t RESERVED_10B4;
  volatile uint32_t TCD5_DLASTSGA;
  volatile uint32_t RESERVED_10BC;
  volatile uint32_t TCD6_SADDR;
  volatile uint32_t RESERVED_10C4;
  union {
    volatile uint32_t TCD6_NBYTES_MLNO;
    volatile uint32_t TCD6_NBYTES_MLOFFNO;
    volatile uint32_t TCD6_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD6_SLAST;
  volatile uint32_t TCD6_DADDR;
  volatile uint32_t RESERVED_10D4;
  volatile uint32_t TCD6_DLASTSGA;
  volatile uint32_t RESERVED_10DC;
  volatile uint32_t TCD7_SADDR;
  volatile uint32_t RESERVED_10E4;
  union {
    volatile uint32_t TCD7_NBYTES_MLNO;
    volatile uint32_t TCD7_NBYTES_MLOFFNO;
    volatile uint32_t TCD7_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD7_SLAST;
  volatile uint32_t TCD7_DADDR;
  volatile uint32_t RESERVED_10F4;
  volatile uint32_t TCD7_DLASTSGA;
  volatile uint32_t RESERVED_10FC;
  volatile uint32_t TCD8_SADDR;
  volatile uint32_t RESERVED_1104;
  union {
    volatile uint32_t TCD8_NBYTES_MLNO;
    volatile uint32_t TCD8_NBYTES_MLOFFNO;
    volatile uint32_t TCD8_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD8_SLAST;
  volatile uint32_t TCD8_DADDR;
  volatile uint32_t RESERVED_1114;
  volatile uint32_t TCD8_DLASTSGA;
  volatile uint32_t RESERVED_111C;
  volatile uint32_t TCD9_SADDR;
  volatile uint32_t RESERVED_1124;
  union {
    volatile uint32_t TCD9_NBYTES_MLNO;
    volatile uint32_t TCD9_NBYTES_MLOFFNO;
    volatile uint32_t TCD9_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD9_SLAST;
  volatile uint32_t TCD9_DADDR;
  volatile uint32_t RESERVED_1134;
  volatile uint32_t TCD9_DLASTSGA;
  volatile uint32_t RESERVED_113C;
  volatile uint32_t TCD10_SADDR;
  volatile uint32_t RESERVED_1144;
  union {
    volatile uint32_t TCD10_NBYTES_MLNO;
    volatile uint32_t TCD10_NBYTES_MLOFFNO;
    volatile uint32_t TCD10_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD10_SLAST;
  volatile uint32_t TCD10_DADDR;
  volatile uint32_t RESERVED_1154;
  volatile uint32_t TCD10_DLASTSGA;
  volatile uint32_t RESERVED_115C;
  volatile uint32_t TCD11_SADDR;
  volatile uint32_t RESERVED_1164;
  union {
    volatile uint32_t TCD11_NBYTES_MLNO;
    volatile uint32_t TCD11_NBYTES_MLOFFNO;
    volatile uint32_t TCD11_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD11_SLAST;
  volatile uint32_t TCD11_DADDR;
  volatile uint32_t RESERVED_1174;
  volatile uint32_t TCD11_DLASTSGA;
  volatile uint32_t RESERVED_117C;
  volatile uint32_t TCD12_SADDR;
  volatile uint32_t RESERVED_1184;
  union {
    volatile uint32_t TCD12_NBYTES_MLNO;
    volatile uint32_t TCD12_NBYTES_MLOFFNO;
    volatile uint32_t TCD12_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD12_SLAST;
  volatile uint32_t TCD12_DADDR;
  volatile uint32_t RESERVED_1194;
  volatile uint32_t TCD12_DLASTSGA;
  volatile uint32_t RESERVED_119C;
  volatile uint32_t TCD13_SADDR;
  volatile uint32_t RESERVED_11A4;
  union {
    volatile uint32_t TCD13_NBYTES_MLNO;
    volatile uint32_t TCD13_NBYTES_MLOFFNO;
    volatile uint32_t TCD13_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD13_SLAST;
  volatile uint32_t TCD13_DADDR;
  volatile uint32_t RESERVED_11B4;
  volatile uint32_t TCD13_DLASTSGA;
  volatile uint32_t RESERVED_11BC;
  volatile uint32_t TCD14_SADDR;
  volatile uint32_t RESERVED_11C4;
  union {
    volatile uint32_t TCD14_NBYTES_MLNO;
    volatile uint32_t TCD14_NBYTES_MLOFFNO;
    volatile uint32_t TCD14_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD14_SLAST;
  volatile uint32_t TCD14_DADDR;
  volatile uint32_t RESERVED_11D4;
  volatile uint32_t TCD14_DLASTSGA;
  volatile uint32_t RESERVED_11DC;
  volatile uint32_t TCD15_SADDR;
  volatile uint32_t RESERVED_11E4;
  union {
    volatile uint32_t TCD15_NBYTES_MLNO;
    volatile uint32_t TCD15_NBYTES_MLOFFNO;
    volatile uint32_t TCD15_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD15_SLAST;
  volatile uint32_t TCD15_DADDR;
  volatile uint32_t RESERVED_11F4;
  volatile uint32_t TCD15_DLASTSGA;
  volatile uint32_t RESERVED_11FC;
  volatile uint32_t TCD16_SADDR;
  volatile uint32_t RESERVED_1204;
  union {
    volatile uint32_t TCD16_NBYTES_MLNO;
    volatile uint32_t TCD16_NBYTES_MLOFFNO;
    volatile uint32_t TCD16_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD16_SLAST;
  volatile uint32_t TCD16_DADDR;
  volatile uint32_t RESERVED_1214;
  volatile uint32_t TCD16_DLASTSGA;
  volatile uint32_t RESERVED_121C;
  volatile uint32_t TCD17_SADDR;
  volatile uint32_t RESERVED_1224;
  union {
    volatile uint32_t TCD17_NBYTES_MLNO;
    volatile uint32_t TCD17_NBYTES_MLOFFNO;
    volatile uint32_t TCD17_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD17_SLAST;
  volatile uint32_t TCD17_DADDR;
  volatile uint32_t RESERVED_1234;
  volatile uint32_t TCD17_DLASTSGA;
  volatile uint32_t RESERVED_123C;
  volatile uint32_t TCD18_SADDR;
  volatile uint32_t RESERVED_1244;
  union {
    volatile uint32_t TCD18_NBYTES_MLNO;
    volatile uint32_t TCD18_NBYTES_MLOFFNO;
    volatile uint32_t TCD18_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD18_SLAST;
  volatile uint32_t TCD18_DADDR;
  volatile uint32_t RESERVED_1254;
  volatile uint32_t TCD18_DLASTSGA;
  volatile uint32_t RESERVED_125C;
  volatile uint32_t TCD19_SADDR;
  volatile uint32_t RESERVED_1264;
  union {
    volatile uint32_t TCD19_NBYTES_MLNO;
    volatile uint32_t TCD19_NBYTES_MLOFFNO;
    volatile uint32_t TCD19_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD19_SLAST;
  volatile uint32_t TCD19_DADDR;
  volatile uint32_t RESERVED_1274;
  volatile uint32_t TCD19_DLASTSGA;
  volatile uint32_t RESERVED_127C;
  volatile uint32_t TCD20_SADDR;
  volatile uint32_t RESERVED_1284;
  union {
    volatile uint32_t TCD20_NBYTES_MLNO;
    volatile uint32_t TCD20_NBYTES_MLOFFNO;
    volatile uint32_t TCD20_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD20_SLAST;
  volatile uint32_t TCD20_DADDR;
  volatile uint32_t RESERVED_1294;
  volatile uint32_t TCD20_DLASTSGA;
  volatile uint32_t RESERVED_129C;
  volatile uint32_t TCD21_SADDR;
  volatile uint32_t RESERVED_12A4;
  union {
    volatile uint32_t TCD21_NBYTES_MLNO;
    volatile uint32_t TCD21_NBYTES_MLOFFNO;
    volatile uint32_t TCD21_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD21_SLAST;
  volatile uint32_t TCD21_DADDR;
  volatile uint32_t RESERVED_12B4;
  volatile uint32_t TCD21_DLASTSGA;
  volatile uint32_t RESERVED_12BC;
  volatile uint32_t TCD22_SADDR;
  volatile uint32_t RESERVED_12C4;
  union {
    volatile uint32_t TCD22_NBYTES_MLNO;
    volatile uint32_t TCD22_NBYTES_MLOFFNO;
    volatile uint32_t TCD22_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD22_SLAST;
  volatile uint32_t TCD22_DADDR;
  volatile uint32_t RESERVED_12D4;
  volatile uint32_t TCD22_DLASTSGA;
  volatile uint32_t RESERVED_12DC;
  volatile uint32_t TCD23_SADDR;
  volatile uint32_t RESERVED_12E4;
  union {
    volatile uint32_t TCD23_NBYTES_MLNO;
    volatile uint32_t TCD23_NBYTES_MLOFFNO;
    volatile uint32_t TCD23_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD23_SLAST;
  volatile uint32_t TCD23_DADDR;
  volatile uint32_t RESERVED_12F4;
  volatile uint32_t TCD23_DLASTSGA;
  volatile uint32_t RESERVED_12FC;
  volatile uint32_t TCD24_SADDR;
  volatile uint32_t RESERVED_1304;
  union {
    volatile uint32_t TCD24_NBYTES_MLNO;
    volatile uint32_t TCD24_NBYTES_MLOFFNO;
    volatile uint32_t TCD24_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD24_SLAST;
  volatile uint32_t TCD24_DADDR;
  volatile uint32_t RESERVED_1314;
  volatile uint32_t TCD24_DLASTSGA;
  volatile uint32_t RESERVED_131C;
  volatile uint32_t TCD25_SADDR;
  volatile uint32_t RESERVED_1324;
  union {
    volatile uint32_t TCD25_NBYTES_MLNO;
    volatile uint32_t TCD25_NBYTES_MLOFFNO;
    volatile uint32_t TCD25_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD25_SLAST;
  volatile uint32_t TCD25_DADDR;
  volatile uint32_t RESERVED_1334;
  volatile uint32_t TCD25_DLASTSGA;
  volatile uint32_t RESERVED_133C;
  volatile uint32_t TCD26_SADDR;
  volatile uint32_t RESERVED_1344;
  union {
    volatile uint32_t TCD26_NBYTES_MLNO;
    volatile uint32_t TCD26_NBYTES_MLOFFNO;
    volatile uint32_t TCD26_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD26_SLAST;
  volatile uint32_t TCD26_DADDR;
  volatile uint32_t RESERVED_1354;
  volatile uint32_t TCD26_DLASTSGA;
  volatile uint32_t RESERVED_135C;
  volatile uint32_t TCD27_SADDR;
  volatile uint32_t RESERVED_1364;
  union {
    volatile uint32_t TCD27_NBYTES_MLNO;
    volatile uint32_t TCD27_NBYTES_MLOFFNO;
    volatile uint32_t TCD27_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD27_SLAST;
  volatile uint32_t TCD27_DADDR;
  volatile uint32_t RESERVED_1374;
  volatile uint32_t TCD27_DLASTSGA;
  volatile uint32_t RESERVED_137C;
  volatile uint32_t TCD28_SADDR;
  volatile uint32_t RESERVED_1384;
  union {
    volatile uint32_t TCD28_NBYTES_MLNO;
    volatile uint32_t TCD28_NBYTES_MLOFFNO;
    volatile uint32_t TCD28_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD28_SLAST;
  volatile uint32_t TCD28_DADDR;
  volatile uint32_t RESERVED_1394;
  volatile uint32_t TCD28_DLASTSGA;
  volatile uint32_t RESERVED_139C;
  volatile uint32_t TCD29_SADDR;
  volatile uint32_t RESERVED_13A4;
  union {
    volatile uint32_t TCD29_NBYTES_MLNO;
    volatile uint32_t TCD29_NBYTES_MLOFFNO;
    volatile uint32_t TCD29_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD29_SLAST;
  volatile uint32_t TCD29_DADDR;
  volatile uint32_t RESERVED_13B4;
  volatile uint32_t TCD29_DLASTSGA;
  volatile uint32_t RESERVED_13BC;
  volatile uint32_t TCD30_SADDR;
  volatile uint32_t RESERVED_13C4;
  union {
    volatile uint32_t TCD30_NBYTES_MLNO;
    volatile uint32_t TCD30_NBYTES_MLOFFNO;
    volatile uint32_t TCD30_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD30_SLAST;
  volatile uint32_t TCD30_DADDR;
  volatile uint32_t RESERVED_13D4;
  volatile uint32_t TCD30_DLASTSGA;
  volatile uint32_t RESERVED_13DC;
  volatile uint32_t TCD31_SADDR;
  volatile uint32_t RESERVED_13E4;
  union {
    volatile uint32_t TCD31_NBYTES_MLNO;
    volatile uint32_t TCD31_NBYTES_MLOFFNO;
    volatile uint32_t TCD31_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD31_SLAST;
  volatile uint32_t TCD31_DADDR;
  volatile uint32_t RESERVED_13F4;
  volatile uint32_t TCD31_DLASTSGA;
} zl_dma0_t;

/* DMA0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CEEI@0x18(8 位)、SEEI@0x19(8 位)、CERQ@0x1A(8 位)、SERQ@0x1B(8 位)、CDNE@0x1C(8 位)、SSRT@0x1D(8 位)、CERR@0x1E(8 位)、CINT@0x1F(8 位)、DCHPRI3@0x100(8 位)、DCHPRI2@0x101(8 位)、DCHPRI1@0x102(8 位)、DCHPRI0@0x103(8 位)、DCHPRI7@0x104(8 位)、DCHPRI6@0x105(8 位)、DCHPRI5@0x106(8 位)、DCHPRI4@0x107(8 位)、DCHPRI11@0x108(8 位)、DCHPRI10@0x109(8 位)、DCHPRI9@0x10A(8 位)、DCHPRI8@0x10B(8 位)、DCHPRI15@0x10C(8 位)、DCHPRI14@0x10D(8 位)、DCHPRI13@0x10E(8 位)、DCHPRI12@0x10F(8 位)、DCHPRI19@0x110(8 位)、DCHPRI18@0x111(8 位)、DCHPRI17@0x112(8 位)、DCHPRI16@0x113(8 位)、DCHPRI23@0x114(8 位)、DCHPRI22@0x115(8 位)、DCHPRI21@0x116(8 位)、DCHPRI20@0x117(8 位)、DCHPRI27@0x118(8 位)、DCHPRI26@0x119(8 位)、DCHPRI25@0x11A(8 位)、DCHPRI24@0x11B(8 位)、DCHPRI31@0x11C(8 位)、DCHPRI30@0x11D(8 位)、DCHPRI29@0x11E(8 位)、DCHPRI28@0x11F(8 位)、TCD0_SOFF@0x1004(16 位)、TCD0_ATTR@0x1006(16 位)、TCD0_DOFF@0x1014(16 位)、TCD0_CITER_ELINKNO@0x1016(16 位)、TCD0_CITER_ELINKYES@0x1016(16 位)、TCD0_CSR@0x101C(16 位)、TCD0_BITER_ELINKNO@0x101E(16 位)、TCD0_BITER_ELINKYES@0x101E(16 位)、TCD1_SOFF@0x1024(16 位)、TCD1_ATTR@0x1026(16 位)、TCD1_DOFF@0x1034(16 位)、TCD1_CITER_ELINKNO@0x1036(16 位)、TCD1_CITER_ELINKYES@0x1036(16 位)、TCD1_CSR@0x103C(16 位)、TCD1_BITER_ELINKNO@0x103E(16 位)、TCD1_BITER_ELINKYES@0x103E(16 位)、TCD2_SOFF@0x1044(16 位)、TCD2_ATTR@0x1046(16 位)、TCD2_DOFF@0x1054(16 位)、TCD2_CITER_ELINKNO@0x1056(16 位)、TCD2_CITER_ELINKYES@0x1056(16 位)、TCD2_CSR@0x105C(16 位)、TCD2_BITER_ELINKNO@0x105E(16 位)、TCD2_BITER_ELINKYES@0x105E(16 位)、TCD3_SOFF@0x1064(16 位)、TCD3_ATTR@0x1066(16 位)、TCD3_DOFF@0x1074(16 位)、TCD3_CITER_ELINKNO@0x1076(16 位)、TCD3_CITER_ELINKYES@0x1076(16 位)、TCD3_CSR@0x107C(16 位)、TCD3_BITER_ELINKNO@0x107E(16 位)、TCD3_BITER_ELINKYES@0x107E(16 位)、TCD4_SOFF@0x1084(16 位)、TCD4_ATTR@0x1086(16 位)、TCD4_DOFF@0x1094(16 位)、TCD4_CITER_ELINKNO@0x1096(16 位)、TCD4_CITER_ELINKYES@0x1096(16 位)、TCD4_CSR@0x109C(16 位)、TCD4_BITER_ELINKNO@0x109E(16 位)、TCD4_BITER_ELINKYES@0x109E(16 位)、TCD5_SOFF@0x10A4(16 位)、TCD5_ATTR@0x10A6(16 位)、TCD5_DOFF@0x10B4(16 位)、TCD5_CITER_ELINKNO@0x10B6(16 位)、TCD5_CITER_ELINKYES@0x10B6(16 位)、TCD5_CSR@0x10BC(16 位)、TCD5_BITER_ELINKNO@0x10BE(16 位)、TCD5_BITER_ELINKYES@0x10BE(16 位)、TCD6_SOFF@0x10C4(16 位)、TCD6_ATTR@0x10C6(16 位)、TCD6_DOFF@0x10D4(16 位)、TCD6_CITER_ELINKNO@0x10D6(16 位)、TCD6_CITER_ELINKYES@0x10D6(16 位)、TCD6_CSR@0x10DC(16 位)、TCD6_BITER_ELINKNO@0x10DE(16 位)、TCD6_BITER_ELINKYES@0x10DE(16 位)、TCD7_SOFF@0x10E4(16 位)、TCD7_ATTR@0x10E6(16 位)、TCD7_DOFF@0x10F4(16 位)、TCD7_CITER_ELINKNO@0x10F6(16 位)、TCD7_CITER_ELINKYES@0x10F6(16 位)、TCD7_CSR@0x10FC(16 位)、TCD7_BITER_ELINKNO@0x10FE(16 位)、TCD7_BITER_ELINKYES@0x10FE(16 位)、TCD8_SOFF@0x1104(16 位)、TCD8_ATTR@0x1106(16 位)、TCD8_DOFF@0x1114(16 位)、TCD8_CITER_ELINKNO@0x1116(16 位)、TCD8_CITER_ELINKYES@0x1116(16 位)、TCD8_CSR@0x111C(16 位)、TCD8_BITER_ELINKNO@0x111E(16 位)、TCD8_BITER_ELINKYES@0x111E(16 位)、TCD9_SOFF@0x1124(16 位)、TCD9_ATTR@0x1126(16 位)、TCD9_DOFF@0x1134(16 位)、TCD9_CITER_ELINKNO@0x1136(16 位)、TCD9_CITER_ELINKYES@0x1136(16 位)、TCD9_CSR@0x113C(16 位)、TCD9_BITER_ELINKNO@0x113E(16 位)、TCD9_BITER_ELINKYES@0x113E(16 位)、TCD10_SOFF@0x1144(16 位)、TCD10_ATTR@0x1146(16 位)、TCD10_DOFF@0x1154(16 位)、TCD10_CITER_ELINKNO@0x1156(16 位)、TCD10_CITER_ELINKYES@0x1156(16 位)、TCD10_CSR@0x115C(16 位)、TCD10_BITER_ELINKNO@0x115E(16 位)、TCD10_BITER_ELINKYES@0x115E(16 位)、TCD11_SOFF@0x1164(16 位)、TCD11_ATTR@0x1166(16 位)、TCD11_DOFF@0x1174(16 位)、TCD11_CITER_ELINKNO@0x1176(16 位)、TCD11_CITER_ELINKYES@0x1176(16 位)、TCD11_CSR@0x117C(16 位)、TCD11_BITER_ELINKNO@0x117E(16 位)、TCD11_BITER_ELINKYES@0x117E(16 位)、TCD12_SOFF@0x1184(16 位)、TCD12_ATTR@0x1186(16 位)、TCD12_DOFF@0x1194(16 位)、TCD12_CITER_ELINKNO@0x1196(16 位)、TCD12_CITER_ELINKYES@0x1196(16 位)、TCD12_CSR@0x119C(16 位)、TCD12_BITER_ELINKNO@0x119E(16 位)、TCD12_BITER_ELINKYES@0x119E(16 位)、TCD13_SOFF@0x11A4(16 位)、TCD13_ATTR@0x11A6(16 位)、TCD13_DOFF@0x11B4(16 位)、TCD13_CITER_ELINKNO@0x11B6(16 位)、TCD13_CITER_ELINKYES@0x11B6(16 位)、TCD13_CSR@0x11BC(16 位)、TCD13_BITER_ELINKNO@0x11BE(16 位)、TCD13_BITER_ELINKYES@0x11BE(16 位)、TCD14_SOFF@0x11C4(16 位)、TCD14_ATTR@0x11C6(16 位)、TCD14_DOFF@0x11D4(16 位)、TCD14_CITER_ELINKNO@0x11D6(16 位)、TCD14_CITER_ELINKYES@0x11D6(16 位)、TCD14_CSR@0x11DC(16 位)、TCD14_BITER_ELINKNO@0x11DE(16 位)、TCD14_BITER_ELINKYES@0x11DE(16 位)、TCD15_SOFF@0x11E4(16 位)、TCD15_ATTR@0x11E6(16 位)、TCD15_DOFF@0x11F4(16 位)、TCD15_CITER_ELINKNO@0x11F6(16 位)、TCD15_CITER_ELINKYES@0x11F6(16 位)、TCD15_CSR@0x11FC(16 位)、TCD15_BITER_ELINKNO@0x11FE(16 位)、TCD15_BITER_ELINKYES@0x11FE(16 位)、TCD16_SOFF@0x1204(16 位)、TCD16_ATTR@0x1206(16 位)、TCD16_DOFF@0x1214(16 位)、TCD16_CITER_ELINKNO@0x1216(16 位)、TCD16_CITER_ELINKYES@0x1216(16 位)、TCD16_CSR@0x121C(16 位)、TCD16_BITER_ELINKNO@0x121E(16 位)、TCD16_BITER_ELINKYES@0x121E(16 位)、TCD17_SOFF@0x1224(16 位)、TCD17_ATTR@0x1226(16 位)、TCD17_DOFF@0x1234(16 位)、TCD17_CITER_ELINKNO@0x1236(16 位)、TCD17_CITER_ELINKYES@0x1236(16 位)、TCD17_CSR@0x123C(16 位)、TCD17_BITER_ELINKNO@0x123E(16 位)、TCD17_BITER_ELINKYES@0x123E(16 位)、TCD18_SOFF@0x1244(16 位)、TCD18_ATTR@0x1246(16 位)、TCD18_DOFF@0x1254(16 位)、TCD18_CITER_ELINKNO@0x1256(16 位)、TCD18_CITER_ELINKYES@0x1256(16 位)、TCD18_CSR@0x125C(16 位)、TCD18_BITER_ELINKNO@0x125E(16 位)、TCD18_BITER_ELINKYES@0x125E(16 位)、TCD19_SOFF@0x1264(16 位)、TCD19_ATTR@0x1266(16 位)、TCD19_DOFF@0x1274(16 位)、TCD19_CITER_ELINKNO@0x1276(16 位)、TCD19_CITER_ELINKYES@0x1276(16 位)、TCD19_CSR@0x127C(16 位)、TCD19_BITER_ELINKNO@0x127E(16 位)、TCD19_BITER_ELINKYES@0x127E(16 位)、TCD20_SOFF@0x1284(16 位)、TCD20_ATTR@0x1286(16 位)、TCD20_DOFF@0x1294(16 位)、TCD20_CITER_ELINKNO@0x1296(16 位)、TCD20_CITER_ELINKYES@0x1296(16 位)、TCD20_CSR@0x129C(16 位)、TCD20_BITER_ELINKNO@0x129E(16 位)、TCD20_BITER_ELINKYES@0x129E(16 位)、TCD21_SOFF@0x12A4(16 位)、TCD21_ATTR@0x12A6(16 位)、TCD21_DOFF@0x12B4(16 位)、TCD21_CITER_ELINKNO@0x12B6(16 位)、TCD21_CITER_ELINKYES@0x12B6(16 位)、TCD21_CSR@0x12BC(16 位)、TCD21_BITER_ELINKNO@0x12BE(16 位)、TCD21_BITER_ELINKYES@0x12BE(16 位)、TCD22_SOFF@0x12C4(16 位)、TCD22_ATTR@0x12C6(16 位)、TCD22_DOFF@0x12D4(16 位)、TCD22_CITER_ELINKNO@0x12D6(16 位)、TCD22_CITER_ELINKYES@0x12D6(16 位)、TCD22_CSR@0x12DC(16 位)、TCD22_BITER_ELINKNO@0x12DE(16 位)、TCD22_BITER_ELINKYES@0x12DE(16 位)、TCD23_SOFF@0x12E4(16 位)、TCD23_ATTR@0x12E6(16 位)、TCD23_DOFF@0x12F4(16 位)、TCD23_CITER_ELINKNO@0x12F6(16 位)、TCD23_CITER_ELINKYES@0x12F6(16 位)、TCD23_CSR@0x12FC(16 位)、TCD23_BITER_ELINKNO@0x12FE(16 位)、TCD23_BITER_ELINKYES@0x12FE(16 位)、TCD24_SOFF@0x1304(16 位)、TCD24_ATTR@0x1306(16 位)、TCD24_DOFF@0x1314(16 位)、TCD24_CITER_ELINKNO@0x1316(16 位)、TCD24_CITER_ELINKYES@0x1316(16 位)、TCD24_CSR@0x131C(16 位)、TCD24_BITER_ELINKNO@0x131E(16 位)、TCD24_BITER_ELINKYES@0x131E(16 位)、TCD25_SOFF@0x1324(16 位)、TCD25_ATTR@0x1326(16 位)、TCD25_DOFF@0x1334(16 位)、TCD25_CITER_ELINKNO@0x1336(16 位)、TCD25_CITER_ELINKYES@0x1336(16 位)、TCD25_CSR@0x133C(16 位)、TCD25_BITER_ELINKNO@0x133E(16 位)、TCD25_BITER_ELINKYES@0x133E(16 位)、TCD26_SOFF@0x1344(16 位)、TCD26_ATTR@0x1346(16 位)、TCD26_DOFF@0x1354(16 位)、TCD26_CITER_ELINKNO@0x1356(16 位)、TCD26_CITER_ELINKYES@0x1356(16 位)、TCD26_CSR@0x135C(16 位)、TCD26_BITER_ELINKNO@0x135E(16 位)、TCD26_BITER_ELINKYES@0x135E(16 位)、TCD27_SOFF@0x1364(16 位)、TCD27_ATTR@0x1366(16 位)、TCD27_DOFF@0x1374(16 位)、TCD27_CITER_ELINKNO@0x1376(16 位)、TCD27_CITER_ELINKYES@0x1376(16 位)、TCD27_CSR@0x137C(16 位)、TCD27_BITER_ELINKNO@0x137E(16 位)、TCD27_BITER_ELINKYES@0x137E(16 位)、TCD28_SOFF@0x1384(16 位)、TCD28_ATTR@0x1386(16 位)、TCD28_DOFF@0x1394(16 位)、TCD28_CITER_ELINKNO@0x1396(16 位)、TCD28_CITER_ELINKYES@0x1396(16 位)、TCD28_CSR@0x139C(16 位)、TCD28_BITER_ELINKNO@0x139E(16 位)、TCD28_BITER_ELINKYES@0x139E(16 位)、TCD29_SOFF@0x13A4(16 位)、TCD29_ATTR@0x13A6(16 位)、TCD29_DOFF@0x13B4(16 位)、TCD29_CITER_ELINKNO@0x13B6(16 位)、TCD29_CITER_ELINKYES@0x13B6(16 位)、TCD29_CSR@0x13BC(16 位)、TCD29_BITER_ELINKNO@0x13BE(16 位)、TCD29_BITER_ELINKYES@0x13BE(16 位)、TCD30_SOFF@0x13C4(16 位)、TCD30_ATTR@0x13C6(16 位)、TCD30_DOFF@0x13D4(16 位)、TCD30_CITER_ELINKNO@0x13D6(16 位)、TCD30_CITER_ELINKYES@0x13D6(16 位)、TCD30_CSR@0x13DC(16 位)、TCD30_BITER_ELINKNO@0x13DE(16 位)、TCD30_BITER_ELINKYES@0x13DE(16 位)、TCD31_SOFF@0x13E4(16 位)、TCD31_ATTR@0x13E6(16 位)、TCD31_DOFF@0x13F4(16 位)、TCD31_CITER_ELINKNO@0x13F6(16 位)、TCD31_CITER_ELINKYES@0x13F6(16 位)、TCD31_CSR@0x13FC(16 位)、TCD31_BITER_ELINKNO@0x13FE(16 位)、TCD31_BITER_ELINKYES@0x13FE(16 位)
 */
#define ZL_DMA0 ((zl_dma0_t *)0x400E8000u)
typedef struct {
  volatile uint32_t CHCFG_0_;
  volatile uint32_t CHCFG_1_;
  volatile uint32_t CHCFG_2_;
  volatile uint32_t CHCFG_3_;
  volatile uint32_t CHCFG_4_;
  volatile uint32_t CHCFG_5_;
  volatile uint32_t CHCFG_6_;
  volatile uint32_t CHCFG_7_;
  volatile uint32_t CHCFG_8_;
  volatile uint32_t CHCFG_9_;
  volatile uint32_t CHCFG_10_;
  volatile uint32_t CHCFG_11_;
  volatile uint32_t CHCFG_12_;
  volatile uint32_t CHCFG_13_;
  volatile uint32_t CHCFG_14_;
  volatile uint32_t CHCFG_15_;
  volatile uint32_t CHCFG_16_;
  volatile uint32_t CHCFG_17_;
  volatile uint32_t CHCFG_18_;
  volatile uint32_t CHCFG_19_;
  volatile uint32_t CHCFG_20_;
  volatile uint32_t CHCFG_21_;
  volatile uint32_t CHCFG_22_;
  volatile uint32_t CHCFG_23_;
  volatile uint32_t CHCFG_24_;
  volatile uint32_t CHCFG_25_;
  volatile uint32_t CHCFG_26_;
  volatile uint32_t CHCFG_27_;
  volatile uint32_t CHCFG_28_;
  volatile uint32_t CHCFG_29_;
  volatile uint32_t CHCFG_30_;
  volatile uint32_t CHCFG_31_;
} zl_dmamux_t;

#define ZL_DMAMUX ((zl_dmamux_t *)0x400EC000u)
typedef struct {
  volatile uint32_t CNTR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t IMR1;
  volatile uint32_t IMR2;
  volatile uint32_t IMR3;
  volatile uint32_t IMR4;
  volatile uint32_t ISR1;
  volatile uint32_t ISR2;
  volatile uint32_t ISR3;
  volatile uint32_t ISR4;
  volatile uint32_t RESERVED_28[3];
  volatile uint32_t IMR5;
  volatile uint32_t ISR5;
} zl_gpc_t;

#define ZL_GPC ((zl_gpc_t *)0x400F4000u)
typedef struct {
  volatile uint32_t RESERVED_0[136];
  volatile uint32_t MEGA_CTRL;
  volatile uint32_t MEGA_PUPSCR;
  volatile uint32_t MEGA_PDNSCR;
  volatile uint32_t MEGA_SR;
  volatile uint32_t RESERVED_230[28];
  volatile uint32_t CPU_CTRL;
  volatile uint32_t CPU_PUPSCR;
  volatile uint32_t CPU_PDNSCR;
  volatile uint32_t CPU_SR;
} zl_pgc_t;

#define ZL_PGC ((zl_pgc_t *)0x400F4000u)
typedef struct {
  volatile uint32_t SCR;
  volatile uint32_t SBMR1;
  volatile uint32_t SRSR;
  volatile uint32_t RESERVED_C[4];
  volatile uint32_t SBMR2;
  volatile uint32_t GPR1;
  volatile uint32_t GPR2;
  volatile uint32_t GPR3;
  volatile uint32_t GPR4;
  volatile uint32_t GPR5;
  volatile uint32_t GPR6;
  volatile uint32_t GPR7;
  volatile uint32_t GPR8;
  volatile uint32_t GPR9;
  volatile uint32_t GPR10;
} zl_src_t;

#define ZL_SRC ((zl_src_t *)0x400F8000u)
typedef struct {
  volatile uint32_t CCR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t CSR;
  volatile uint32_t CCSR;
  volatile uint32_t CACRR;
  volatile uint32_t CBCDR;
  volatile uint32_t CBCMR;
  volatile uint32_t CSCMR1;
  volatile uint32_t CSCMR2;
  volatile uint32_t CSCDR1;
  volatile uint32_t CS1CDR;
  volatile uint32_t CS2CDR;
  volatile uint32_t CDCDR;
  volatile uint32_t RESERVED_34;
  volatile uint32_t CSCDR2;
  volatile uint32_t CSCDR3;
  volatile uint32_t RESERVED_40[2];
  volatile uint32_t CDHIPR;
  volatile uint32_t RESERVED_4C[2];
  volatile uint32_t CLPCR;
  volatile uint32_t CISR;
  volatile uint32_t CIMR;
  volatile uint32_t CCOSR;
  volatile uint32_t CGPR;
  volatile uint32_t CCGR0;
  volatile uint32_t CCGR1;
  volatile uint32_t CCGR2;
  volatile uint32_t CCGR3;
  volatile uint32_t CCGR4;
  volatile uint32_t CCGR5;
  volatile uint32_t CCGR6;
  volatile uint32_t CCGR7;
  volatile uint32_t CMEOR;
} zl_ccm_t;

#define ZL_CCM ((zl_ccm_t *)0x400FC000u)
typedef struct {
  volatile uint32_t RESERVED_0[53];
  volatile uint32_t ROMPATCH7D;
  volatile uint32_t ROMPATCH6D;
  volatile uint32_t ROMPATCH5D;
  volatile uint32_t ROMPATCH4D;
  volatile uint32_t ROMPATCH3D;
  volatile uint32_t ROMPATCH2D;
  volatile uint32_t ROMPATCH1D;
  volatile uint32_t ROMPATCH0D;
  volatile uint32_t ROMPATCHCNTL;
  volatile uint32_t ROMPATCHENH;
  volatile uint32_t ROMPATCHENL;
  volatile uint32_t ROMPATCH0A;
  volatile uint32_t ROMPATCH1A;
  volatile uint32_t ROMPATCH2A;
  volatile uint32_t ROMPATCH3A;
  volatile uint32_t ROMPATCH4A;
  volatile uint32_t ROMPATCH5A;
  volatile uint32_t ROMPATCH6A;
  volatile uint32_t ROMPATCH7A;
  volatile uint32_t ROMPATCH8A;
  volatile uint32_t ROMPATCH9A;
  volatile uint32_t ROMPATCH10A;
  volatile uint32_t ROMPATCH11A;
  volatile uint32_t ROMPATCH12A;
  volatile uint32_t ROMPATCH13A;
  volatile uint32_t ROMPATCH14A;
  volatile uint32_t ROMPATCH15A;
  volatile uint32_t RESERVED_140[50];
  volatile uint32_t ROMPATCHSR;
} zl_romc_t;

#define ZL_ROMC ((zl_romc_t *)0x40180000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t GLOBAL;
  volatile uint32_t PINCFG;
  volatile uint32_t BAUD;
  volatile uint32_t STAT;
  volatile uint32_t CTRL;
  volatile uint32_t DATA;
  volatile uint32_t MATCH;
  volatile uint32_t MODIR;
  volatile uint32_t FIFO;
  volatile uint32_t WATER;
} zl_lpuart1_t;

#define ZL_LPUART1 ((zl_lpuart1_t *)0x40184000u)
#define ZL_LPUART2 ((zl_lpuart1_t *)0x40188000u)
#define ZL_LPUART3 ((zl_lpuart1_t *)0x4018C000u)
#define ZL_LPUART4 ((zl_lpuart1_t *)0x40190000u)
#define ZL_LPUART5 ((zl_lpuart1_t *)0x40194000u)
#define ZL_LPUART6 ((zl_lpuart1_t *)0x40198000u)
#define ZL_LPUART7 ((zl_lpuart1_t *)0x4019C000u)
#define ZL_LPUART8 ((zl_lpuart1_t *)0x401A0000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t CTRL;
  volatile uint32_t PIN;
  volatile uint32_t SHIFTSTAT;
  volatile uint32_t SHIFTERR;
  volatile uint32_t TIMSTAT;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t SHIFTSIEN;
  volatile uint32_t SHIFTEIEN;
  volatile uint32_t TIMIEN;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SHIFTSDEN;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t SHIFTSTATE;
  volatile uint32_t RESERVED_44[15];
  volatile uint32_t SHIFTCTL_0_;
  volatile uint32_t SHIFTCTL_1_;
  volatile uint32_t SHIFTCTL_2_;
  volatile uint32_t SHIFTCTL_3_;
  volatile uint32_t RESERVED_90[28];
  volatile uint32_t SHIFTCFG_0_;
  volatile uint32_t SHIFTCFG_1_;
  volatile uint32_t SHIFTCFG_2_;
  volatile uint32_t SHIFTCFG_3_;
  volatile uint32_t RESERVED_110[60];
  volatile uint32_t SHIFTBUF_0_;
  volatile uint32_t SHIFTBUF_1_;
  volatile uint32_t SHIFTBUF_2_;
  volatile uint32_t SHIFTBUF_3_;
  volatile uint32_t RESERVED_210[28];
  volatile uint32_t SHIFTBUFBIS_0_;
  volatile uint32_t SHIFTBUFBIS_1_;
  volatile uint32_t SHIFTBUFBIS_2_;
  volatile uint32_t SHIFTBUFBIS_3_;
  volatile uint32_t RESERVED_290[28];
  volatile uint32_t SHIFTBUFBYS_0_;
  volatile uint32_t SHIFTBUFBYS_1_;
  volatile uint32_t SHIFTBUFBYS_2_;
  volatile uint32_t SHIFTBUFBYS_3_;
  volatile uint32_t RESERVED_310[28];
  volatile uint32_t SHIFTBUFBBS_0_;
  volatile uint32_t SHIFTBUFBBS_1_;
  volatile uint32_t SHIFTBUFBBS_2_;
  volatile uint32_t SHIFTBUFBBS_3_;
  volatile uint32_t RESERVED_390[28];
  volatile uint32_t TIMCTL_0_;
  volatile uint32_t TIMCTL_1_;
  volatile uint32_t TIMCTL_2_;
  volatile uint32_t TIMCTL_3_;
  volatile uint32_t RESERVED_410[28];
  volatile uint32_t TIMCFG_0_;
  volatile uint32_t TIMCFG_1_;
  volatile uint32_t TIMCFG_2_;
  volatile uint32_t TIMCFG_3_;
  volatile uint32_t RESERVED_490[28];
  volatile uint32_t TIMCMP_0_;
  volatile uint32_t TIMCMP_1_;
  volatile uint32_t TIMCMP_2_;
  volatile uint32_t TIMCMP_3_;
  volatile uint32_t RESERVED_510[92];
  volatile uint32_t SHIFTBUFNBS_0_;
  volatile uint32_t SHIFTBUFNBS_1_;
  volatile uint32_t SHIFTBUFNBS_2_;
  volatile uint32_t SHIFTBUFNBS_3_;
  volatile uint32_t RESERVED_690[28];
  volatile uint32_t SHIFTBUFHWS_0_;
  volatile uint32_t SHIFTBUFHWS_1_;
  volatile uint32_t SHIFTBUFHWS_2_;
  volatile uint32_t SHIFTBUFHWS_3_;
  volatile uint32_t RESERVED_710[28];
  volatile uint32_t SHIFTBUFNIS_0_;
  volatile uint32_t SHIFTBUFNIS_1_;
  volatile uint32_t SHIFTBUFNIS_2_;
  volatile uint32_t SHIFTBUFNIS_3_;
} zl_flexio1_t;

#define ZL_FLEXIO1 ((zl_flexio1_t *)0x401AC000u)
#define ZL_FLEXIO2 ((zl_flexio1_t *)0x401B0000u)
#define ZL_FLEXIO3 ((zl_flexio1_t *)0x42020000u)
typedef struct {
  volatile uint32_t DR;
  volatile uint32_t GDIR;
  volatile uint32_t PSR;
  volatile uint32_t ICR1;
  volatile uint32_t ICR2;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t EDGE_SEL;
  volatile uint32_t RESERVED_20[25];
  volatile uint32_t DR_SET;
  volatile uint32_t DR_CLEAR;
  volatile uint32_t DR_TOGGLE;
} zl_gpio1_t;

#define ZL_GPIO1 ((zl_gpio1_t *)0x401B8000u)
#define ZL_GPIO5 ((zl_gpio1_t *)0x400C0000u)
#define ZL_GPIO2 ((zl_gpio1_t *)0x401BC000u)
#define ZL_GPIO3 ((zl_gpio1_t *)0x401C0000u)
#define ZL_GPIO4 ((zl_gpio1_t *)0x401C4000u)
#define ZL_GPIO6 ((zl_gpio1_t *)0x42000000u)
#define ZL_GPIO7 ((zl_gpio1_t *)0x42004000u)
#define ZL_GPIO8 ((zl_gpio1_t *)0x42008000u)
#define ZL_GPIO9 ((zl_gpio1_t *)0x4200C000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t CTRL1;
  volatile uint32_t TIMER;
  volatile uint32_t RESERVED_C;
  volatile uint32_t RXMGMASK;
  volatile uint32_t RX14MASK;
  volatile uint32_t RX15MASK;
  volatile uint32_t ECR;
  volatile uint32_t ESR1;
  volatile uint32_t IMASK2;
  volatile uint32_t IMASK1;
  volatile uint32_t IFLAG2;
  volatile uint32_t IFLAG1;
  volatile uint32_t CTRL2;
  volatile uint32_t ESR2;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t CRCR;
  volatile uint32_t RXFGMASK;
  volatile uint32_t RXFIR;
  volatile uint32_t RESERVED_50[2];
  volatile uint32_t DBG1;
  volatile uint32_t DBG2;
  volatile uint32_t RESERVED_60[520];
  volatile uint32_t RXIMR0;
  volatile uint32_t RXIMR1;
  volatile uint32_t RXIMR2;
  volatile uint32_t RXIMR3;
  volatile uint32_t RXIMR4;
  volatile uint32_t RXIMR5;
  volatile uint32_t RXIMR6;
  volatile uint32_t RXIMR7;
  volatile uint32_t RXIMR8;
  volatile uint32_t RXIMR9;
  volatile uint32_t RXIMR10;
  volatile uint32_t RXIMR11;
  volatile uint32_t RXIMR12;
  volatile uint32_t RXIMR13;
  volatile uint32_t RXIMR14;
  volatile uint32_t RXIMR15;
  volatile uint32_t RXIMR16;
  volatile uint32_t RXIMR17;
  volatile uint32_t RXIMR18;
  volatile uint32_t RXIMR19;
  volatile uint32_t RXIMR20;
  volatile uint32_t RXIMR21;
  volatile uint32_t RXIMR22;
  volatile uint32_t RXIMR23;
  volatile uint32_t RXIMR24;
  volatile uint32_t RXIMR25;
  volatile uint32_t RXIMR26;
  volatile uint32_t RXIMR27;
  volatile uint32_t RXIMR28;
  volatile uint32_t RXIMR29;
  volatile uint32_t RXIMR30;
  volatile uint32_t RXIMR31;
  volatile uint32_t RXIMR32;
  volatile uint32_t RXIMR33;
  volatile uint32_t RXIMR34;
  volatile uint32_t RXIMR35;
  volatile uint32_t RXIMR36;
  volatile uint32_t RXIMR37;
  volatile uint32_t RXIMR38;
  volatile uint32_t RXIMR39;
  volatile uint32_t RXIMR40;
  volatile uint32_t RXIMR41;
  volatile uint32_t RXIMR42;
  volatile uint32_t RXIMR43;
  volatile uint32_t RXIMR44;
  volatile uint32_t RXIMR45;
  volatile uint32_t RXIMR46;
  volatile uint32_t RXIMR47;
  volatile uint32_t RXIMR48;
  volatile uint32_t RXIMR49;
  volatile uint32_t RXIMR50;
  volatile uint32_t RXIMR51;
  volatile uint32_t RXIMR52;
  volatile uint32_t RXIMR53;
  volatile uint32_t RXIMR54;
  volatile uint32_t RXIMR55;
  volatile uint32_t RXIMR56;
  volatile uint32_t RXIMR57;
  volatile uint32_t RXIMR58;
  volatile uint32_t RXIMR59;
  volatile uint32_t RXIMR60;
  volatile uint32_t RXIMR61;
  volatile uint32_t RXIMR62;
  volatile uint32_t RXIMR63;
  volatile uint32_t RESERVED_980[24];
  volatile uint32_t GFWR;
} zl_can1_t;

#define ZL_CAN1 ((zl_can1_t *)0x401D0000u)
#define ZL_CAN2 ((zl_can1_t *)0x401D4000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t CTRL1;
  volatile uint32_t TIMER;
  volatile uint32_t RESERVED_C;
  volatile uint32_t RXMGMASK;
  volatile uint32_t RX14MASK;
  volatile uint32_t RX15MASK;
  volatile uint32_t ECR;
  volatile uint32_t ESR1;
  volatile uint32_t IMASK2;
  volatile uint32_t IMASK1;
  volatile uint32_t IFLAG2;
  volatile uint32_t IFLAG1;
  volatile uint32_t CTRL2;
  volatile uint32_t ESR2;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t CRCR;
  volatile uint32_t RXFGMASK;
  volatile uint32_t RXFIR;
  volatile uint32_t CBT;
  volatile uint32_t RESERVED_54[11];
  union {
    volatile uint32_t CS0;
    volatile uint32_t MB0_16B_CS;
    volatile uint32_t MB0_32B_CS;
    volatile uint32_t MB0_64B_CS;
    volatile uint32_t MB0_8B_CS;
  };
  union {
    volatile uint32_t ID0;
    volatile uint32_t MB0_16B_ID;
    volatile uint32_t MB0_32B_ID;
    volatile uint32_t MB0_64B_ID;
    volatile uint32_t MB0_8B_ID;
  };
  union {
    volatile uint32_t MB0_16B_WORD0;
    volatile uint32_t MB0_32B_WORD0;
    volatile uint32_t MB0_64B_WORD0;
    volatile uint32_t MB0_8B_WORD0;
    volatile uint32_t WORD00;
  };
  union {
    volatile uint32_t MB0_16B_WORD1;
    volatile uint32_t MB0_32B_WORD1;
    volatile uint32_t MB0_64B_WORD1;
    volatile uint32_t MB0_8B_WORD1;
    volatile uint32_t WORD10;
  };
  union {
    volatile uint32_t CS1;
    volatile uint32_t MB0_16B_WORD2;
    volatile uint32_t MB0_32B_WORD2;
    volatile uint32_t MB0_64B_WORD2;
    volatile uint32_t MB1_8B_CS;
  };
  union {
    volatile uint32_t ID1;
    volatile uint32_t MB0_16B_WORD3;
    volatile uint32_t MB0_32B_WORD3;
    volatile uint32_t MB0_64B_WORD3;
    volatile uint32_t MB1_8B_ID;
  };
  union {
    volatile uint32_t MB0_32B_WORD4;
    volatile uint32_t MB0_64B_WORD4;
    volatile uint32_t MB1_16B_CS;
    volatile uint32_t MB1_8B_WORD0;
    volatile uint32_t WORD01;
  };
  union {
    volatile uint32_t MB0_32B_WORD5;
    volatile uint32_t MB0_64B_WORD5;
    volatile uint32_t MB1_16B_ID;
    volatile uint32_t MB1_8B_WORD1;
    volatile uint32_t WORD11;
  };
  union {
    volatile uint32_t CS2;
    volatile uint32_t MB0_32B_WORD6;
    volatile uint32_t MB0_64B_WORD6;
    volatile uint32_t MB1_16B_WORD0;
    volatile uint32_t MB2_8B_CS;
  };
  union {
    volatile uint32_t ID2;
    volatile uint32_t MB0_32B_WORD7;
    volatile uint32_t MB0_64B_WORD7;
    volatile uint32_t MB1_16B_WORD1;
    volatile uint32_t MB2_8B_ID;
  };
  union {
    volatile uint32_t MB0_64B_WORD8;
    volatile uint32_t MB1_16B_WORD2;
    volatile uint32_t MB1_32B_CS;
    volatile uint32_t MB2_8B_WORD0;
    volatile uint32_t WORD02;
  };
  union {
    volatile uint32_t MB0_64B_WORD9;
    volatile uint32_t MB1_16B_WORD3;
    volatile uint32_t MB1_32B_ID;
    volatile uint32_t MB2_8B_WORD1;
    volatile uint32_t WORD12;
  };
  union {
    volatile uint32_t CS3;
    volatile uint32_t MB0_64B_WORD10;
    volatile uint32_t MB1_32B_WORD0;
    volatile uint32_t MB2_16B_CS;
    volatile uint32_t MB3_8B_CS;
  };
  union {
    volatile uint32_t ID3;
    volatile uint32_t MB0_64B_WORD11;
    volatile uint32_t MB1_32B_WORD1;
    volatile uint32_t MB2_16B_ID;
    volatile uint32_t MB3_8B_ID;
  };
  union {
    volatile uint32_t MB0_64B_WORD12;
    volatile uint32_t MB1_32B_WORD2;
    volatile uint32_t MB2_16B_WORD0;
    volatile uint32_t MB3_8B_WORD0;
    volatile uint32_t WORD03;
  };
  union {
    volatile uint32_t MB0_64B_WORD13;
    volatile uint32_t MB1_32B_WORD3;
    volatile uint32_t MB2_16B_WORD1;
    volatile uint32_t MB3_8B_WORD1;
    volatile uint32_t WORD13;
  };
  union {
    volatile uint32_t CS4;
    volatile uint32_t MB0_64B_WORD14;
    volatile uint32_t MB1_32B_WORD4;
    volatile uint32_t MB2_16B_WORD2;
    volatile uint32_t MB4_8B_CS;
  };
  union {
    volatile uint32_t ID4;
    volatile uint32_t MB0_64B_WORD15;
    volatile uint32_t MB1_32B_WORD5;
    volatile uint32_t MB2_16B_WORD3;
    volatile uint32_t MB4_8B_ID;
  };
  union {
    volatile uint32_t MB1_32B_WORD6;
    volatile uint32_t MB1_64B_CS;
    volatile uint32_t MB3_16B_CS;
    volatile uint32_t MB4_8B_WORD0;
    volatile uint32_t WORD04;
  };
  union {
    volatile uint32_t MB1_32B_WORD7;
    volatile uint32_t MB1_64B_ID;
    volatile uint32_t MB3_16B_ID;
    volatile uint32_t MB4_8B_WORD1;
    volatile uint32_t WORD14;
  };
  union {
    volatile uint32_t CS5;
    volatile uint32_t MB1_64B_WORD0;
    volatile uint32_t MB2_32B_CS;
    volatile uint32_t MB3_16B_WORD0;
    volatile uint32_t MB5_8B_CS;
  };
  union {
    volatile uint32_t ID5;
    volatile uint32_t MB1_64B_WORD1;
    volatile uint32_t MB2_32B_ID;
    volatile uint32_t MB3_16B_WORD1;
    volatile uint32_t MB5_8B_ID;
  };
  union {
    volatile uint32_t MB1_64B_WORD2;
    volatile uint32_t MB2_32B_WORD0;
    volatile uint32_t MB3_16B_WORD2;
    volatile uint32_t MB5_8B_WORD0;
    volatile uint32_t WORD05;
  };
  union {
    volatile uint32_t MB1_64B_WORD3;
    volatile uint32_t MB2_32B_WORD1;
    volatile uint32_t MB3_16B_WORD3;
    volatile uint32_t MB5_8B_WORD1;
    volatile uint32_t WORD15;
  };
  union {
    volatile uint32_t CS6;
    volatile uint32_t MB1_64B_WORD4;
    volatile uint32_t MB2_32B_WORD2;
    volatile uint32_t MB4_16B_CS;
    volatile uint32_t MB6_8B_CS;
  };
  union {
    volatile uint32_t ID6;
    volatile uint32_t MB1_64B_WORD5;
    volatile uint32_t MB2_32B_WORD3;
    volatile uint32_t MB4_16B_ID;
    volatile uint32_t MB6_8B_ID;
  };
  union {
    volatile uint32_t MB1_64B_WORD6;
    volatile uint32_t MB2_32B_WORD4;
    volatile uint32_t MB4_16B_WORD0;
    volatile uint32_t MB6_8B_WORD0;
    volatile uint32_t WORD06;
  };
  union {
    volatile uint32_t MB1_64B_WORD7;
    volatile uint32_t MB2_32B_WORD5;
    volatile uint32_t MB4_16B_WORD1;
    volatile uint32_t MB6_8B_WORD1;
    volatile uint32_t WORD16;
  };
  union {
    volatile uint32_t CS7;
    volatile uint32_t MB1_64B_WORD8;
    volatile uint32_t MB2_32B_WORD6;
    volatile uint32_t MB4_16B_WORD2;
    volatile uint32_t MB7_8B_CS;
  };
  union {
    volatile uint32_t ID7;
    volatile uint32_t MB1_64B_WORD9;
    volatile uint32_t MB2_32B_WORD7;
    volatile uint32_t MB4_16B_WORD3;
    volatile uint32_t MB7_8B_ID;
  };
  union {
    volatile uint32_t MB1_64B_WORD10;
    volatile uint32_t MB3_32B_CS;
    volatile uint32_t MB5_16B_CS;
    volatile uint32_t MB7_8B_WORD0;
    volatile uint32_t WORD07;
  };
  union {
    volatile uint32_t MB1_64B_WORD11;
    volatile uint32_t MB3_32B_ID;
    volatile uint32_t MB5_16B_ID;
    volatile uint32_t MB7_8B_WORD1;
    volatile uint32_t WORD17;
  };
  union {
    volatile uint32_t CS8;
    volatile uint32_t MB1_64B_WORD12;
    volatile uint32_t MB3_32B_WORD0;
    volatile uint32_t MB5_16B_WORD0;
    volatile uint32_t MB8_8B_CS;
  };
  union {
    volatile uint32_t ID8;
    volatile uint32_t MB1_64B_WORD13;
    volatile uint32_t MB3_32B_WORD1;
    volatile uint32_t MB5_16B_WORD1;
    volatile uint32_t MB8_8B_ID;
  };
  union {
    volatile uint32_t MB1_64B_WORD14;
    volatile uint32_t MB3_32B_WORD2;
    volatile uint32_t MB5_16B_WORD2;
    volatile uint32_t MB8_8B_WORD0;
    volatile uint32_t WORD08;
  };
  union {
    volatile uint32_t MB1_64B_WORD15;
    volatile uint32_t MB3_32B_WORD3;
    volatile uint32_t MB5_16B_WORD3;
    volatile uint32_t MB8_8B_WORD1;
    volatile uint32_t WORD18;
  };
  union {
    volatile uint32_t CS9;
    volatile uint32_t MB2_64B_CS;
    volatile uint32_t MB3_32B_WORD4;
    volatile uint32_t MB6_16B_CS;
    volatile uint32_t MB9_8B_CS;
  };
  union {
    volatile uint32_t ID9;
    volatile uint32_t MB2_64B_ID;
    volatile uint32_t MB3_32B_WORD5;
    volatile uint32_t MB6_16B_ID;
    volatile uint32_t MB9_8B_ID;
  };
  union {
    volatile uint32_t MB2_64B_WORD0;
    volatile uint32_t MB3_32B_WORD6;
    volatile uint32_t MB6_16B_WORD0;
    volatile uint32_t MB9_8B_WORD0;
    volatile uint32_t WORD09;
  };
  union {
    volatile uint32_t MB2_64B_WORD1;
    volatile uint32_t MB3_32B_WORD7;
    volatile uint32_t MB6_16B_WORD1;
    volatile uint32_t MB9_8B_WORD1;
    volatile uint32_t WORD19;
  };
  union {
    volatile uint32_t CS10;
    volatile uint32_t MB10_8B_CS;
    volatile uint32_t MB2_64B_WORD2;
    volatile uint32_t MB4_32B_CS;
    volatile uint32_t MB6_16B_WORD2;
  };
  union {
    volatile uint32_t ID10;
    volatile uint32_t MB10_8B_ID;
    volatile uint32_t MB2_64B_WORD3;
    volatile uint32_t MB4_32B_ID;
    volatile uint32_t MB6_16B_WORD3;
  };
  union {
    volatile uint32_t MB10_8B_WORD0;
    volatile uint32_t MB2_64B_WORD4;
    volatile uint32_t MB4_32B_WORD0;
    volatile uint32_t MB7_16B_CS;
    volatile uint32_t WORD010;
  };
  union {
    volatile uint32_t MB10_8B_WORD1;
    volatile uint32_t MB2_64B_WORD5;
    volatile uint32_t MB4_32B_WORD1;
    volatile uint32_t MB7_16B_ID;
    volatile uint32_t WORD110;
  };
  union {
    volatile uint32_t CS11;
    volatile uint32_t MB11_8B_CS;
    volatile uint32_t MB2_64B_WORD6;
    volatile uint32_t MB4_32B_WORD2;
    volatile uint32_t MB7_16B_WORD0;
  };
  union {
    volatile uint32_t ID11;
    volatile uint32_t MB11_8B_ID;
    volatile uint32_t MB2_64B_WORD7;
    volatile uint32_t MB4_32B_WORD3;
    volatile uint32_t MB7_16B_WORD1;
  };
  union {
    volatile uint32_t MB11_8B_WORD0;
    volatile uint32_t MB2_64B_WORD8;
    volatile uint32_t MB4_32B_WORD4;
    volatile uint32_t MB7_16B_WORD2;
    volatile uint32_t WORD011;
  };
  union {
    volatile uint32_t MB11_8B_WORD1;
    volatile uint32_t MB2_64B_WORD9;
    volatile uint32_t MB4_32B_WORD5;
    volatile uint32_t MB7_16B_WORD3;
    volatile uint32_t WORD111;
  };
  union {
    volatile uint32_t CS12;
    volatile uint32_t MB12_8B_CS;
    volatile uint32_t MB2_64B_WORD10;
    volatile uint32_t MB4_32B_WORD6;
    volatile uint32_t MB8_16B_CS;
  };
  union {
    volatile uint32_t ID12;
    volatile uint32_t MB12_8B_ID;
    volatile uint32_t MB2_64B_WORD11;
    volatile uint32_t MB4_32B_WORD7;
    volatile uint32_t MB8_16B_ID;
  };
  union {
    volatile uint32_t MB12_8B_WORD0;
    volatile uint32_t MB2_64B_WORD12;
    volatile uint32_t MB5_32B_CS;
    volatile uint32_t MB8_16B_WORD0;
    volatile uint32_t WORD012;
  };
  union {
    volatile uint32_t MB12_8B_WORD1;
    volatile uint32_t MB2_64B_WORD13;
    volatile uint32_t MB5_32B_ID;
    volatile uint32_t MB8_16B_WORD1;
    volatile uint32_t WORD112;
  };
  union {
    volatile uint32_t CS13;
    volatile uint32_t MB13_8B_CS;
    volatile uint32_t MB2_64B_WORD14;
    volatile uint32_t MB5_32B_WORD0;
    volatile uint32_t MB8_16B_WORD2;
  };
  union {
    volatile uint32_t ID13;
    volatile uint32_t MB13_8B_ID;
    volatile uint32_t MB2_64B_WORD15;
    volatile uint32_t MB5_32B_WORD1;
    volatile uint32_t MB8_16B_WORD3;
  };
  union {
    volatile uint32_t MB13_8B_WORD0;
    volatile uint32_t MB3_64B_CS;
    volatile uint32_t MB5_32B_WORD2;
    volatile uint32_t MB9_16B_CS;
    volatile uint32_t WORD013;
  };
  union {
    volatile uint32_t MB13_8B_WORD1;
    volatile uint32_t MB3_64B_ID;
    volatile uint32_t MB5_32B_WORD3;
    volatile uint32_t MB9_16B_ID;
    volatile uint32_t WORD113;
  };
  union {
    volatile uint32_t CS14;
    volatile uint32_t MB14_8B_CS;
    volatile uint32_t MB3_64B_WORD0;
    volatile uint32_t MB5_32B_WORD4;
    volatile uint32_t MB9_16B_WORD0;
  };
  union {
    volatile uint32_t ID14;
    volatile uint32_t MB14_8B_ID;
    volatile uint32_t MB3_64B_WORD1;
    volatile uint32_t MB5_32B_WORD5;
    volatile uint32_t MB9_16B_WORD1;
  };
  union {
    volatile uint32_t MB14_8B_WORD0;
    volatile uint32_t MB3_64B_WORD2;
    volatile uint32_t MB5_32B_WORD6;
    volatile uint32_t MB9_16B_WORD2;
    volatile uint32_t WORD014;
  };
  union {
    volatile uint32_t MB14_8B_WORD1;
    volatile uint32_t MB3_64B_WORD3;
    volatile uint32_t MB5_32B_WORD7;
    volatile uint32_t MB9_16B_WORD3;
    volatile uint32_t WORD114;
  };
  union {
    volatile uint32_t CS15;
    volatile uint32_t MB10_16B_CS;
    volatile uint32_t MB15_8B_CS;
    volatile uint32_t MB3_64B_WORD4;
    volatile uint32_t MB6_32B_CS;
  };
  union {
    volatile uint32_t ID15;
    volatile uint32_t MB10_16B_ID;
    volatile uint32_t MB15_8B_ID;
    volatile uint32_t MB3_64B_WORD5;
    volatile uint32_t MB6_32B_ID;
  };
  union {
    volatile uint32_t MB10_16B_WORD0;
    volatile uint32_t MB15_8B_WORD0;
    volatile uint32_t MB3_64B_WORD6;
    volatile uint32_t MB6_32B_WORD0;
    volatile uint32_t WORD015;
  };
  union {
    volatile uint32_t MB10_16B_WORD1;
    volatile uint32_t MB15_8B_WORD1;
    volatile uint32_t MB3_64B_WORD7;
    volatile uint32_t MB6_32B_WORD1;
    volatile uint32_t WORD115;
  };
  union {
    volatile uint32_t CS16;
    volatile uint32_t MB10_16B_WORD2;
    volatile uint32_t MB16_8B_CS;
    volatile uint32_t MB3_64B_WORD8;
    volatile uint32_t MB6_32B_WORD2;
  };
  union {
    volatile uint32_t ID16;
    volatile uint32_t MB10_16B_WORD3;
    volatile uint32_t MB16_8B_ID;
    volatile uint32_t MB3_64B_WORD9;
    volatile uint32_t MB6_32B_WORD3;
  };
  union {
    volatile uint32_t MB11_16B_CS;
    volatile uint32_t MB16_8B_WORD0;
    volatile uint32_t MB3_64B_WORD10;
    volatile uint32_t MB6_32B_WORD4;
    volatile uint32_t WORD016;
  };
  union {
    volatile uint32_t MB11_16B_ID;
    volatile uint32_t MB16_8B_WORD1;
    volatile uint32_t MB3_64B_WORD11;
    volatile uint32_t MB6_32B_WORD5;
    volatile uint32_t WORD116;
  };
  union {
    volatile uint32_t CS17;
    volatile uint32_t MB11_16B_WORD0;
    volatile uint32_t MB17_8B_CS;
    volatile uint32_t MB3_64B_WORD12;
    volatile uint32_t MB6_32B_WORD6;
  };
  union {
    volatile uint32_t ID17;
    volatile uint32_t MB11_16B_WORD1;
    volatile uint32_t MB17_8B_ID;
    volatile uint32_t MB3_64B_WORD13;
    volatile uint32_t MB6_32B_WORD7;
  };
  union {
    volatile uint32_t MB11_16B_WORD2;
    volatile uint32_t MB17_8B_WORD0;
    volatile uint32_t MB3_64B_WORD14;
    volatile uint32_t MB7_32B_CS;
    volatile uint32_t WORD017;
  };
  union {
    volatile uint32_t MB11_16B_WORD3;
    volatile uint32_t MB17_8B_WORD1;
    volatile uint32_t MB3_64B_WORD15;
    volatile uint32_t MB7_32B_ID;
    volatile uint32_t WORD117;
  };
  union {
    volatile uint32_t CS18;
    volatile uint32_t MB12_16B_CS;
    volatile uint32_t MB18_8B_CS;
    volatile uint32_t MB4_64B_CS;
    volatile uint32_t MB7_32B_WORD0;
  };
  union {
    volatile uint32_t ID18;
    volatile uint32_t MB12_16B_ID;
    volatile uint32_t MB18_8B_ID;
    volatile uint32_t MB4_64B_ID;
    volatile uint32_t MB7_32B_WORD1;
  };
  union {
    volatile uint32_t MB12_16B_WORD0;
    volatile uint32_t MB18_8B_WORD0;
    volatile uint32_t MB4_64B_WORD0;
    volatile uint32_t MB7_32B_WORD2;
    volatile uint32_t WORD018;
  };
  union {
    volatile uint32_t MB12_16B_WORD1;
    volatile uint32_t MB18_8B_WORD1;
    volatile uint32_t MB4_64B_WORD1;
    volatile uint32_t MB7_32B_WORD3;
    volatile uint32_t WORD118;
  };
  union {
    volatile uint32_t CS19;
    volatile uint32_t MB12_16B_WORD2;
    volatile uint32_t MB19_8B_CS;
    volatile uint32_t MB4_64B_WORD2;
    volatile uint32_t MB7_32B_WORD4;
  };
  union {
    volatile uint32_t ID19;
    volatile uint32_t MB12_16B_WORD3;
    volatile uint32_t MB19_8B_ID;
    volatile uint32_t MB4_64B_WORD3;
    volatile uint32_t MB7_32B_WORD5;
  };
  union {
    volatile uint32_t MB13_16B_CS;
    volatile uint32_t MB19_8B_WORD0;
    volatile uint32_t MB4_64B_WORD4;
    volatile uint32_t MB7_32B_WORD6;
    volatile uint32_t WORD019;
  };
  union {
    volatile uint32_t MB13_16B_ID;
    volatile uint32_t MB19_8B_WORD1;
    volatile uint32_t MB4_64B_WORD5;
    volatile uint32_t MB7_32B_WORD7;
    volatile uint32_t WORD119;
  };
  union {
    volatile uint32_t CS20;
    volatile uint32_t MB13_16B_WORD0;
    volatile uint32_t MB20_8B_CS;
    volatile uint32_t MB4_64B_WORD6;
    volatile uint32_t MB8_32B_CS;
  };
  union {
    volatile uint32_t ID20;
    volatile uint32_t MB13_16B_WORD1;
    volatile uint32_t MB20_8B_ID;
    volatile uint32_t MB4_64B_WORD7;
    volatile uint32_t MB8_32B_ID;
  };
  union {
    volatile uint32_t MB13_16B_WORD2;
    volatile uint32_t MB20_8B_WORD0;
    volatile uint32_t MB4_64B_WORD8;
    volatile uint32_t MB8_32B_WORD0;
    volatile uint32_t WORD020;
  };
  union {
    volatile uint32_t MB13_16B_WORD3;
    volatile uint32_t MB20_8B_WORD1;
    volatile uint32_t MB4_64B_WORD9;
    volatile uint32_t MB8_32B_WORD1;
    volatile uint32_t WORD120;
  };
  union {
    volatile uint32_t CS21;
    volatile uint32_t MB14_16B_CS;
    volatile uint32_t MB21_8B_CS;
    volatile uint32_t MB4_64B_WORD10;
    volatile uint32_t MB8_32B_WORD2;
  };
  union {
    volatile uint32_t ID21;
    volatile uint32_t MB14_16B_ID;
    volatile uint32_t MB21_8B_ID;
    volatile uint32_t MB4_64B_WORD11;
    volatile uint32_t MB8_32B_WORD3;
  };
  union {
    volatile uint32_t MB14_16B_WORD0;
    volatile uint32_t MB21_8B_WORD0;
    volatile uint32_t MB4_64B_WORD12;
    volatile uint32_t MB8_32B_WORD4;
    volatile uint32_t WORD021;
  };
  union {
    volatile uint32_t MB14_16B_WORD1;
    volatile uint32_t MB21_8B_WORD1;
    volatile uint32_t MB4_64B_WORD13;
    volatile uint32_t MB8_32B_WORD5;
    volatile uint32_t WORD121;
  };
  union {
    volatile uint32_t CS22;
    volatile uint32_t MB14_16B_WORD2;
    volatile uint32_t MB22_8B_CS;
    volatile uint32_t MB4_64B_WORD14;
    volatile uint32_t MB8_32B_WORD6;
  };
  union {
    volatile uint32_t ID22;
    volatile uint32_t MB14_16B_WORD3;
    volatile uint32_t MB22_8B_ID;
    volatile uint32_t MB4_64B_WORD15;
    volatile uint32_t MB8_32B_WORD7;
  };
  union {
    volatile uint32_t MB15_16B_CS;
    volatile uint32_t MB22_8B_WORD0;
    volatile uint32_t MB5_64B_CS;
    volatile uint32_t MB9_32B_CS;
    volatile uint32_t WORD022;
  };
  union {
    volatile uint32_t MB15_16B_ID;
    volatile uint32_t MB22_8B_WORD1;
    volatile uint32_t MB5_64B_ID;
    volatile uint32_t MB9_32B_ID;
    volatile uint32_t WORD122;
  };
  union {
    volatile uint32_t CS23;
    volatile uint32_t MB15_16B_WORD0;
    volatile uint32_t MB23_8B_CS;
    volatile uint32_t MB5_64B_WORD0;
    volatile uint32_t MB9_32B_WORD0;
  };
  union {
    volatile uint32_t ID23;
    volatile uint32_t MB15_16B_WORD1;
    volatile uint32_t MB23_8B_ID;
    volatile uint32_t MB5_64B_WORD1;
    volatile uint32_t MB9_32B_WORD1;
  };
  union {
    volatile uint32_t MB15_16B_WORD2;
    volatile uint32_t MB23_8B_WORD0;
    volatile uint32_t MB5_64B_WORD2;
    volatile uint32_t MB9_32B_WORD2;
    volatile uint32_t WORD023;
  };
  union {
    volatile uint32_t MB15_16B_WORD3;
    volatile uint32_t MB23_8B_WORD1;
    volatile uint32_t MB5_64B_WORD3;
    volatile uint32_t MB9_32B_WORD3;
    volatile uint32_t WORD123;
  };
  union {
    volatile uint32_t CS24;
    volatile uint32_t MB16_16B_CS;
    volatile uint32_t MB24_8B_CS;
    volatile uint32_t MB5_64B_WORD4;
    volatile uint32_t MB9_32B_WORD4;
  };
  union {
    volatile uint32_t ID24;
    volatile uint32_t MB16_16B_ID;
    volatile uint32_t MB24_8B_ID;
    volatile uint32_t MB5_64B_WORD5;
    volatile uint32_t MB9_32B_WORD5;
  };
  union {
    volatile uint32_t MB16_16B_WORD0;
    volatile uint32_t MB24_8B_WORD0;
    volatile uint32_t MB5_64B_WORD6;
    volatile uint32_t MB9_32B_WORD6;
    volatile uint32_t WORD024;
  };
  union {
    volatile uint32_t MB16_16B_WORD1;
    volatile uint32_t MB24_8B_WORD1;
    volatile uint32_t MB5_64B_WORD7;
    volatile uint32_t MB9_32B_WORD7;
    volatile uint32_t WORD124;
  };
  union {
    volatile uint32_t CS25;
    volatile uint32_t MB10_32B_CS;
    volatile uint32_t MB16_16B_WORD2;
    volatile uint32_t MB25_8B_CS;
    volatile uint32_t MB5_64B_WORD8;
  };
  union {
    volatile uint32_t ID25;
    volatile uint32_t MB10_32B_ID;
    volatile uint32_t MB16_16B_WORD3;
    volatile uint32_t MB25_8B_ID;
    volatile uint32_t MB5_64B_WORD9;
  };
  union {
    volatile uint32_t MB10_32B_WORD0;
    volatile uint32_t MB17_16B_CS;
    volatile uint32_t MB25_8B_WORD0;
    volatile uint32_t MB5_64B_WORD10;
    volatile uint32_t WORD025;
  };
  union {
    volatile uint32_t MB10_32B_WORD1;
    volatile uint32_t MB17_16B_ID;
    volatile uint32_t MB25_8B_WORD1;
    volatile uint32_t MB5_64B_WORD11;
    volatile uint32_t WORD125;
  };
  union {
    volatile uint32_t CS26;
    volatile uint32_t MB10_32B_WORD2;
    volatile uint32_t MB17_16B_WORD0;
    volatile uint32_t MB26_8B_CS;
    volatile uint32_t MB5_64B_WORD12;
  };
  union {
    volatile uint32_t ID26;
    volatile uint32_t MB10_32B_WORD3;
    volatile uint32_t MB17_16B_WORD1;
    volatile uint32_t MB26_8B_ID;
    volatile uint32_t MB5_64B_WORD13;
  };
  union {
    volatile uint32_t MB10_32B_WORD4;
    volatile uint32_t MB17_16B_WORD2;
    volatile uint32_t MB26_8B_WORD0;
    volatile uint32_t MB5_64B_WORD14;
    volatile uint32_t WORD026;
  };
  union {
    volatile uint32_t MB10_32B_WORD5;
    volatile uint32_t MB17_16B_WORD3;
    volatile uint32_t MB26_8B_WORD1;
    volatile uint32_t MB5_64B_WORD15;
    volatile uint32_t WORD126;
  };
  union {
    volatile uint32_t CS27;
    volatile uint32_t MB10_32B_WORD6;
    volatile uint32_t MB18_16B_CS;
    volatile uint32_t MB27_8B_CS;
    volatile uint32_t MB6_64B_CS;
  };
  union {
    volatile uint32_t ID27;
    volatile uint32_t MB10_32B_WORD7;
    volatile uint32_t MB18_16B_ID;
    volatile uint32_t MB27_8B_ID;
    volatile uint32_t MB6_64B_ID;
  };
  union {
    volatile uint32_t MB11_32B_CS;
    volatile uint32_t MB18_16B_WORD0;
    volatile uint32_t MB27_8B_WORD0;
    volatile uint32_t MB6_64B_WORD0;
    volatile uint32_t WORD027;
  };
  union {
    volatile uint32_t MB11_32B_ID;
    volatile uint32_t MB18_16B_WORD1;
    volatile uint32_t MB27_8B_WORD1;
    volatile uint32_t MB6_64B_WORD1;
    volatile uint32_t WORD127;
  };
  union {
    volatile uint32_t CS28;
    volatile uint32_t MB11_32B_WORD0;
    volatile uint32_t MB18_16B_WORD2;
    volatile uint32_t MB28_8B_CS;
    volatile uint32_t MB6_64B_WORD2;
  };
  union {
    volatile uint32_t ID28;
    volatile uint32_t MB11_32B_WORD1;
    volatile uint32_t MB18_16B_WORD3;
    volatile uint32_t MB28_8B_ID;
    volatile uint32_t MB6_64B_WORD3;
  };
  union {
    volatile uint32_t MB11_32B_WORD2;
    volatile uint32_t MB19_16B_CS;
    volatile uint32_t MB28_8B_WORD0;
    volatile uint32_t MB6_64B_WORD4;
    volatile uint32_t WORD028;
  };
  union {
    volatile uint32_t MB11_32B_WORD3;
    volatile uint32_t MB19_16B_ID;
    volatile uint32_t MB28_8B_WORD1;
    volatile uint32_t MB6_64B_WORD5;
    volatile uint32_t WORD128;
  };
  union {
    volatile uint32_t CS29;
    volatile uint32_t MB11_32B_WORD4;
    volatile uint32_t MB19_16B_WORD0;
    volatile uint32_t MB29_8B_CS;
    volatile uint32_t MB6_64B_WORD6;
  };
  union {
    volatile uint32_t ID29;
    volatile uint32_t MB11_32B_WORD5;
    volatile uint32_t MB19_16B_WORD1;
    volatile uint32_t MB29_8B_ID;
    volatile uint32_t MB6_64B_WORD7;
  };
  union {
    volatile uint32_t MB11_32B_WORD6;
    volatile uint32_t MB19_16B_WORD2;
    volatile uint32_t MB29_8B_WORD0;
    volatile uint32_t MB6_64B_WORD8;
    volatile uint32_t WORD029;
  };
  union {
    volatile uint32_t MB11_32B_WORD7;
    volatile uint32_t MB19_16B_WORD3;
    volatile uint32_t MB29_8B_WORD1;
    volatile uint32_t MB6_64B_WORD9;
    volatile uint32_t WORD129;
  };
  union {
    volatile uint32_t CS30;
    volatile uint32_t MB12_32B_CS;
    volatile uint32_t MB20_16B_CS;
    volatile uint32_t MB30_8B_CS;
    volatile uint32_t MB6_64B_WORD10;
  };
  union {
    volatile uint32_t ID30;
    volatile uint32_t MB12_32B_ID;
    volatile uint32_t MB20_16B_ID;
    volatile uint32_t MB30_8B_ID;
    volatile uint32_t MB6_64B_WORD11;
  };
  union {
    volatile uint32_t MB12_32B_WORD0;
    volatile uint32_t MB20_16B_WORD0;
    volatile uint32_t MB30_8B_WORD0;
    volatile uint32_t MB6_64B_WORD12;
    volatile uint32_t WORD030;
  };
  union {
    volatile uint32_t MB12_32B_WORD1;
    volatile uint32_t MB20_16B_WORD1;
    volatile uint32_t MB30_8B_WORD1;
    volatile uint32_t MB6_64B_WORD13;
    volatile uint32_t WORD130;
  };
  union {
    volatile uint32_t CS31;
    volatile uint32_t MB12_32B_WORD2;
    volatile uint32_t MB20_16B_WORD2;
    volatile uint32_t MB31_8B_CS;
    volatile uint32_t MB6_64B_WORD14;
  };
  union {
    volatile uint32_t ID31;
    volatile uint32_t MB12_32B_WORD3;
    volatile uint32_t MB20_16B_WORD3;
    volatile uint32_t MB31_8B_ID;
    volatile uint32_t MB6_64B_WORD15;
  };
  union {
    volatile uint32_t MB12_32B_WORD4;
    volatile uint32_t MB21_16B_CS;
    volatile uint32_t MB31_8B_WORD0;
    volatile uint32_t MB7_64B_CS;
    volatile uint32_t WORD031;
  };
  union {
    volatile uint32_t MB12_32B_WORD5;
    volatile uint32_t MB21_16B_ID;
    volatile uint32_t MB31_8B_WORD1;
    volatile uint32_t MB7_64B_ID;
    volatile uint32_t WORD131;
  };
  union {
    volatile uint32_t CS32;
    volatile uint32_t MB12_32B_WORD6;
    volatile uint32_t MB21_16B_WORD0;
    volatile uint32_t MB32_8B_CS;
    volatile uint32_t MB7_64B_WORD0;
  };
  union {
    volatile uint32_t ID32;
    volatile uint32_t MB12_32B_WORD7;
    volatile uint32_t MB21_16B_WORD1;
    volatile uint32_t MB32_8B_ID;
    volatile uint32_t MB7_64B_WORD1;
  };
  union {
    volatile uint32_t MB13_32B_CS;
    volatile uint32_t MB21_16B_WORD2;
    volatile uint32_t MB32_8B_WORD0;
    volatile uint32_t MB7_64B_WORD2;
    volatile uint32_t WORD032;
  };
  union {
    volatile uint32_t MB13_32B_ID;
    volatile uint32_t MB21_16B_WORD3;
    volatile uint32_t MB32_8B_WORD1;
    volatile uint32_t MB7_64B_WORD3;
    volatile uint32_t WORD132;
  };
  union {
    volatile uint32_t CS33;
    volatile uint32_t MB13_32B_WORD0;
    volatile uint32_t MB22_16B_CS;
    volatile uint32_t MB33_8B_CS;
    volatile uint32_t MB7_64B_WORD4;
  };
  union {
    volatile uint32_t ID33;
    volatile uint32_t MB13_32B_WORD1;
    volatile uint32_t MB22_16B_ID;
    volatile uint32_t MB33_8B_ID;
    volatile uint32_t MB7_64B_WORD5;
  };
  union {
    volatile uint32_t MB13_32B_WORD2;
    volatile uint32_t MB22_16B_WORD0;
    volatile uint32_t MB33_8B_WORD0;
    volatile uint32_t MB7_64B_WORD6;
    volatile uint32_t WORD033;
  };
  union {
    volatile uint32_t MB13_32B_WORD3;
    volatile uint32_t MB22_16B_WORD1;
    volatile uint32_t MB33_8B_WORD1;
    volatile uint32_t MB7_64B_WORD7;
    volatile uint32_t WORD133;
  };
  union {
    volatile uint32_t CS34;
    volatile uint32_t MB13_32B_WORD4;
    volatile uint32_t MB22_16B_WORD2;
    volatile uint32_t MB34_8B_CS;
    volatile uint32_t MB7_64B_WORD8;
  };
  union {
    volatile uint32_t ID34;
    volatile uint32_t MB13_32B_WORD5;
    volatile uint32_t MB22_16B_WORD3;
    volatile uint32_t MB34_8B_ID;
    volatile uint32_t MB7_64B_WORD9;
  };
  union {
    volatile uint32_t MB13_32B_WORD6;
    volatile uint32_t MB23_16B_CS;
    volatile uint32_t MB34_8B_WORD0;
    volatile uint32_t MB7_64B_WORD10;
    volatile uint32_t WORD034;
  };
  union {
    volatile uint32_t MB13_32B_WORD7;
    volatile uint32_t MB23_16B_ID;
    volatile uint32_t MB34_8B_WORD1;
    volatile uint32_t MB7_64B_WORD11;
    volatile uint32_t WORD134;
  };
  union {
    volatile uint32_t CS35;
    volatile uint32_t MB14_32B_CS;
    volatile uint32_t MB23_16B_WORD0;
    volatile uint32_t MB35_8B_CS;
    volatile uint32_t MB7_64B_WORD12;
  };
  union {
    volatile uint32_t ID35;
    volatile uint32_t MB14_32B_ID;
    volatile uint32_t MB23_16B_WORD1;
    volatile uint32_t MB35_8B_ID;
    volatile uint32_t MB7_64B_WORD13;
  };
  union {
    volatile uint32_t MB14_32B_WORD0;
    volatile uint32_t MB23_16B_WORD2;
    volatile uint32_t MB35_8B_WORD0;
    volatile uint32_t MB7_64B_WORD14;
    volatile uint32_t WORD035;
  };
  union {
    volatile uint32_t MB14_32B_WORD1;
    volatile uint32_t MB23_16B_WORD3;
    volatile uint32_t MB35_8B_WORD1;
    volatile uint32_t MB7_64B_WORD15;
    volatile uint32_t WORD135;
  };
  union {
    volatile uint32_t CS36;
    volatile uint32_t MB14_32B_WORD2;
    volatile uint32_t MB24_16B_CS;
    volatile uint32_t MB36_8B_CS;
    volatile uint32_t MB8_64B_CS;
  };
  union {
    volatile uint32_t ID36;
    volatile uint32_t MB14_32B_WORD3;
    volatile uint32_t MB24_16B_ID;
    volatile uint32_t MB36_8B_ID;
    volatile uint32_t MB8_64B_ID;
  };
  union {
    volatile uint32_t MB14_32B_WORD4;
    volatile uint32_t MB24_16B_WORD0;
    volatile uint32_t MB36_8B_WORD0;
    volatile uint32_t MB8_64B_WORD0;
    volatile uint32_t WORD036;
  };
  union {
    volatile uint32_t MB14_32B_WORD5;
    volatile uint32_t MB24_16B_WORD1;
    volatile uint32_t MB36_8B_WORD1;
    volatile uint32_t MB8_64B_WORD1;
    volatile uint32_t WORD136;
  };
  union {
    volatile uint32_t CS37;
    volatile uint32_t MB14_32B_WORD6;
    volatile uint32_t MB24_16B_WORD2;
    volatile uint32_t MB37_8B_CS;
    volatile uint32_t MB8_64B_WORD2;
  };
  union {
    volatile uint32_t ID37;
    volatile uint32_t MB14_32B_WORD7;
    volatile uint32_t MB24_16B_WORD3;
    volatile uint32_t MB37_8B_ID;
    volatile uint32_t MB8_64B_WORD3;
  };
  union {
    volatile uint32_t MB15_32B_CS;
    volatile uint32_t MB25_16B_CS;
    volatile uint32_t MB37_8B_WORD0;
    volatile uint32_t MB8_64B_WORD4;
    volatile uint32_t WORD037;
  };
  union {
    volatile uint32_t MB15_32B_ID;
    volatile uint32_t MB25_16B_ID;
    volatile uint32_t MB37_8B_WORD1;
    volatile uint32_t MB8_64B_WORD5;
    volatile uint32_t WORD137;
  };
  union {
    volatile uint32_t CS38;
    volatile uint32_t MB15_32B_WORD0;
    volatile uint32_t MB25_16B_WORD0;
    volatile uint32_t MB38_8B_CS;
    volatile uint32_t MB8_64B_WORD6;
  };
  union {
    volatile uint32_t ID38;
    volatile uint32_t MB15_32B_WORD1;
    volatile uint32_t MB25_16B_WORD1;
    volatile uint32_t MB38_8B_ID;
    volatile uint32_t MB8_64B_WORD7;
  };
  union {
    volatile uint32_t MB15_32B_WORD2;
    volatile uint32_t MB25_16B_WORD2;
    volatile uint32_t MB38_8B_WORD0;
    volatile uint32_t MB8_64B_WORD8;
    volatile uint32_t WORD038;
  };
  union {
    volatile uint32_t MB15_32B_WORD3;
    volatile uint32_t MB25_16B_WORD3;
    volatile uint32_t MB38_8B_WORD1;
    volatile uint32_t MB8_64B_WORD9;
    volatile uint32_t WORD138;
  };
  union {
    volatile uint32_t CS39;
    volatile uint32_t MB15_32B_WORD4;
    volatile uint32_t MB26_16B_CS;
    volatile uint32_t MB39_8B_CS;
    volatile uint32_t MB8_64B_WORD10;
  };
  union {
    volatile uint32_t ID39;
    volatile uint32_t MB15_32B_WORD5;
    volatile uint32_t MB26_16B_ID;
    volatile uint32_t MB39_8B_ID;
    volatile uint32_t MB8_64B_WORD11;
  };
  union {
    volatile uint32_t MB15_32B_WORD6;
    volatile uint32_t MB26_16B_WORD0;
    volatile uint32_t MB39_8B_WORD0;
    volatile uint32_t MB8_64B_WORD12;
    volatile uint32_t WORD039;
  };
  union {
    volatile uint32_t MB15_32B_WORD7;
    volatile uint32_t MB26_16B_WORD1;
    volatile uint32_t MB39_8B_WORD1;
    volatile uint32_t MB8_64B_WORD13;
    volatile uint32_t WORD139;
  };
  union {
    volatile uint32_t CS40;
    volatile uint32_t MB16_32B_CS;
    volatile uint32_t MB26_16B_WORD2;
    volatile uint32_t MB40_8B_CS;
    volatile uint32_t MB8_64B_WORD14;
  };
  union {
    volatile uint32_t ID40;
    volatile uint32_t MB16_32B_ID;
    volatile uint32_t MB26_16B_WORD3;
    volatile uint32_t MB40_8B_ID;
    volatile uint32_t MB8_64B_WORD15;
  };
  union {
    volatile uint32_t MB16_32B_WORD0;
    volatile uint32_t MB27_16B_CS;
    volatile uint32_t MB40_8B_WORD0;
    volatile uint32_t MB9_64B_CS;
    volatile uint32_t WORD040;
  };
  union {
    volatile uint32_t MB16_32B_WORD1;
    volatile uint32_t MB27_16B_ID;
    volatile uint32_t MB40_8B_WORD1;
    volatile uint32_t MB9_64B_ID;
    volatile uint32_t WORD140;
  };
  union {
    volatile uint32_t CS41;
    volatile uint32_t MB16_32B_WORD2;
    volatile uint32_t MB27_16B_WORD0;
    volatile uint32_t MB41_8B_CS;
    volatile uint32_t MB9_64B_WORD0;
  };
  union {
    volatile uint32_t ID41;
    volatile uint32_t MB16_32B_WORD3;
    volatile uint32_t MB27_16B_WORD1;
    volatile uint32_t MB41_8B_ID;
    volatile uint32_t MB9_64B_WORD1;
  };
  union {
    volatile uint32_t MB16_32B_WORD4;
    volatile uint32_t MB27_16B_WORD2;
    volatile uint32_t MB41_8B_WORD0;
    volatile uint32_t MB9_64B_WORD2;
    volatile uint32_t WORD041;
  };
  union {
    volatile uint32_t MB16_32B_WORD5;
    volatile uint32_t MB27_16B_WORD3;
    volatile uint32_t MB41_8B_WORD1;
    volatile uint32_t MB9_64B_WORD3;
    volatile uint32_t WORD141;
  };
  union {
    volatile uint32_t CS42;
    volatile uint32_t MB16_32B_WORD6;
    volatile uint32_t MB28_16B_CS;
    volatile uint32_t MB42_8B_CS;
    volatile uint32_t MB9_64B_WORD4;
  };
  union {
    volatile uint32_t ID42;
    volatile uint32_t MB16_32B_WORD7;
    volatile uint32_t MB28_16B_ID;
    volatile uint32_t MB42_8B_ID;
    volatile uint32_t MB9_64B_WORD5;
  };
  union {
    volatile uint32_t MB17_32B_CS;
    volatile uint32_t MB28_16B_WORD0;
    volatile uint32_t MB42_8B_WORD0;
    volatile uint32_t MB9_64B_WORD6;
    volatile uint32_t WORD042;
  };
  union {
    volatile uint32_t MB17_32B_ID;
    volatile uint32_t MB28_16B_WORD1;
    volatile uint32_t MB42_8B_WORD1;
    volatile uint32_t MB9_64B_WORD7;
    volatile uint32_t WORD142;
  };
  union {
    volatile uint32_t CS43;
    volatile uint32_t MB17_32B_WORD0;
    volatile uint32_t MB28_16B_WORD2;
    volatile uint32_t MB43_8B_CS;
    volatile uint32_t MB9_64B_WORD8;
  };
  union {
    volatile uint32_t ID43;
    volatile uint32_t MB17_32B_WORD1;
    volatile uint32_t MB28_16B_WORD3;
    volatile uint32_t MB43_8B_ID;
    volatile uint32_t MB9_64B_WORD9;
  };
  union {
    volatile uint32_t MB17_32B_WORD2;
    volatile uint32_t MB29_16B_CS;
    volatile uint32_t MB43_8B_WORD0;
    volatile uint32_t MB9_64B_WORD10;
    volatile uint32_t WORD043;
  };
  union {
    volatile uint32_t MB17_32B_WORD3;
    volatile uint32_t MB29_16B_ID;
    volatile uint32_t MB43_8B_WORD1;
    volatile uint32_t MB9_64B_WORD11;
    volatile uint32_t WORD143;
  };
  union {
    volatile uint32_t CS44;
    volatile uint32_t MB17_32B_WORD4;
    volatile uint32_t MB29_16B_WORD0;
    volatile uint32_t MB44_8B_CS;
    volatile uint32_t MB9_64B_WORD12;
  };
  union {
    volatile uint32_t ID44;
    volatile uint32_t MB17_32B_WORD5;
    volatile uint32_t MB29_16B_WORD1;
    volatile uint32_t MB44_8B_ID;
    volatile uint32_t MB9_64B_WORD13;
  };
  union {
    volatile uint32_t MB17_32B_WORD6;
    volatile uint32_t MB29_16B_WORD2;
    volatile uint32_t MB44_8B_WORD0;
    volatile uint32_t MB9_64B_WORD14;
    volatile uint32_t WORD044;
  };
  union {
    volatile uint32_t MB17_32B_WORD7;
    volatile uint32_t MB29_16B_WORD3;
    volatile uint32_t MB44_8B_WORD1;
    volatile uint32_t MB9_64B_WORD15;
    volatile uint32_t WORD144;
  };
  union {
    volatile uint32_t CS45;
    volatile uint32_t MB10_64B_CS;
    volatile uint32_t MB18_32B_CS;
    volatile uint32_t MB30_16B_CS;
    volatile uint32_t MB45_8B_CS;
  };
  union {
    volatile uint32_t ID45;
    volatile uint32_t MB10_64B_ID;
    volatile uint32_t MB18_32B_ID;
    volatile uint32_t MB30_16B_ID;
    volatile uint32_t MB45_8B_ID;
  };
  union {
    volatile uint32_t MB10_64B_WORD0;
    volatile uint32_t MB18_32B_WORD0;
    volatile uint32_t MB30_16B_WORD0;
    volatile uint32_t MB45_8B_WORD0;
    volatile uint32_t WORD045;
  };
  union {
    volatile uint32_t MB10_64B_WORD1;
    volatile uint32_t MB18_32B_WORD1;
    volatile uint32_t MB30_16B_WORD1;
    volatile uint32_t MB45_8B_WORD1;
    volatile uint32_t WORD145;
  };
  union {
    volatile uint32_t CS46;
    volatile uint32_t MB10_64B_WORD2;
    volatile uint32_t MB18_32B_WORD2;
    volatile uint32_t MB30_16B_WORD2;
    volatile uint32_t MB46_8B_CS;
  };
  union {
    volatile uint32_t ID46;
    volatile uint32_t MB10_64B_WORD3;
    volatile uint32_t MB18_32B_WORD3;
    volatile uint32_t MB30_16B_WORD3;
    volatile uint32_t MB46_8B_ID;
  };
  union {
    volatile uint32_t MB10_64B_WORD4;
    volatile uint32_t MB18_32B_WORD4;
    volatile uint32_t MB31_16B_CS;
    volatile uint32_t MB46_8B_WORD0;
    volatile uint32_t WORD046;
  };
  union {
    volatile uint32_t MB10_64B_WORD5;
    volatile uint32_t MB18_32B_WORD5;
    volatile uint32_t MB31_16B_ID;
    volatile uint32_t MB46_8B_WORD1;
    volatile uint32_t WORD146;
  };
  union {
    volatile uint32_t CS47;
    volatile uint32_t MB10_64B_WORD6;
    volatile uint32_t MB18_32B_WORD6;
    volatile uint32_t MB31_16B_WORD0;
    volatile uint32_t MB47_8B_CS;
  };
  union {
    volatile uint32_t ID47;
    volatile uint32_t MB10_64B_WORD7;
    volatile uint32_t MB18_32B_WORD7;
    volatile uint32_t MB31_16B_WORD1;
    volatile uint32_t MB47_8B_ID;
  };
  union {
    volatile uint32_t MB10_64B_WORD8;
    volatile uint32_t MB19_32B_CS;
    volatile uint32_t MB31_16B_WORD2;
    volatile uint32_t MB47_8B_WORD0;
    volatile uint32_t WORD047;
  };
  union {
    volatile uint32_t MB10_64B_WORD9;
    volatile uint32_t MB19_32B_ID;
    volatile uint32_t MB31_16B_WORD3;
    volatile uint32_t MB47_8B_WORD1;
    volatile uint32_t WORD147;
  };
  union {
    volatile uint32_t CS48;
    volatile uint32_t MB10_64B_WORD10;
    volatile uint32_t MB19_32B_WORD0;
    volatile uint32_t MB32_16B_CS;
    volatile uint32_t MB48_8B_CS;
  };
  union {
    volatile uint32_t ID48;
    volatile uint32_t MB10_64B_WORD11;
    volatile uint32_t MB19_32B_WORD1;
    volatile uint32_t MB32_16B_ID;
    volatile uint32_t MB48_8B_ID;
  };
  union {
    volatile uint32_t MB10_64B_WORD12;
    volatile uint32_t MB19_32B_WORD2;
    volatile uint32_t MB32_16B_WORD0;
    volatile uint32_t MB48_8B_WORD0;
    volatile uint32_t WORD048;
  };
  union {
    volatile uint32_t MB10_64B_WORD13;
    volatile uint32_t MB19_32B_WORD3;
    volatile uint32_t MB32_16B_WORD1;
    volatile uint32_t MB48_8B_WORD1;
    volatile uint32_t WORD148;
  };
  union {
    volatile uint32_t CS49;
    volatile uint32_t MB10_64B_WORD14;
    volatile uint32_t MB19_32B_WORD4;
    volatile uint32_t MB32_16B_WORD2;
    volatile uint32_t MB49_8B_CS;
  };
  union {
    volatile uint32_t ID49;
    volatile uint32_t MB10_64B_WORD15;
    volatile uint32_t MB19_32B_WORD5;
    volatile uint32_t MB32_16B_WORD3;
    volatile uint32_t MB49_8B_ID;
  };
  union {
    volatile uint32_t MB11_64B_CS;
    volatile uint32_t MB19_32B_WORD6;
    volatile uint32_t MB33_16B_CS;
    volatile uint32_t MB49_8B_WORD0;
    volatile uint32_t WORD049;
  };
  union {
    volatile uint32_t MB11_64B_ID;
    volatile uint32_t MB19_32B_WORD7;
    volatile uint32_t MB33_16B_ID;
    volatile uint32_t MB49_8B_WORD1;
    volatile uint32_t WORD149;
  };
  union {
    volatile uint32_t CS50;
    volatile uint32_t MB11_64B_WORD0;
    volatile uint32_t MB20_32B_CS;
    volatile uint32_t MB33_16B_WORD0;
    volatile uint32_t MB50_8B_CS;
  };
  union {
    volatile uint32_t ID50;
    volatile uint32_t MB11_64B_WORD1;
    volatile uint32_t MB20_32B_ID;
    volatile uint32_t MB33_16B_WORD1;
    volatile uint32_t MB50_8B_ID;
  };
  union {
    volatile uint32_t MB11_64B_WORD2;
    volatile uint32_t MB20_32B_WORD0;
    volatile uint32_t MB33_16B_WORD2;
    volatile uint32_t MB50_8B_WORD0;
    volatile uint32_t WORD050;
  };
  union {
    volatile uint32_t MB11_64B_WORD3;
    volatile uint32_t MB20_32B_WORD1;
    volatile uint32_t MB33_16B_WORD3;
    volatile uint32_t MB50_8B_WORD1;
    volatile uint32_t WORD150;
  };
  union {
    volatile uint32_t CS51;
    volatile uint32_t MB11_64B_WORD4;
    volatile uint32_t MB20_32B_WORD2;
    volatile uint32_t MB34_16B_CS;
    volatile uint32_t MB51_8B_CS;
  };
  union {
    volatile uint32_t ID51;
    volatile uint32_t MB11_64B_WORD5;
    volatile uint32_t MB20_32B_WORD3;
    volatile uint32_t MB34_16B_ID;
    volatile uint32_t MB51_8B_ID;
  };
  union {
    volatile uint32_t MB11_64B_WORD6;
    volatile uint32_t MB20_32B_WORD4;
    volatile uint32_t MB34_16B_WORD0;
    volatile uint32_t MB51_8B_WORD0;
    volatile uint32_t WORD051;
  };
  union {
    volatile uint32_t MB11_64B_WORD7;
    volatile uint32_t MB20_32B_WORD5;
    volatile uint32_t MB34_16B_WORD1;
    volatile uint32_t MB51_8B_WORD1;
    volatile uint32_t WORD151;
  };
  union {
    volatile uint32_t CS52;
    volatile uint32_t MB11_64B_WORD8;
    volatile uint32_t MB20_32B_WORD6;
    volatile uint32_t MB34_16B_WORD2;
    volatile uint32_t MB52_8B_CS;
  };
  union {
    volatile uint32_t ID52;
    volatile uint32_t MB11_64B_WORD9;
    volatile uint32_t MB20_32B_WORD7;
    volatile uint32_t MB34_16B_WORD3;
    volatile uint32_t MB52_8B_ID;
  };
  union {
    volatile uint32_t MB11_64B_WORD10;
    volatile uint32_t MB21_32B_CS;
    volatile uint32_t MB35_16B_CS;
    volatile uint32_t MB52_8B_WORD0;
    volatile uint32_t WORD052;
  };
  union {
    volatile uint32_t MB11_64B_WORD11;
    volatile uint32_t MB21_32B_ID;
    volatile uint32_t MB35_16B_ID;
    volatile uint32_t MB52_8B_WORD1;
    volatile uint32_t WORD152;
  };
  union {
    volatile uint32_t CS53;
    volatile uint32_t MB11_64B_WORD12;
    volatile uint32_t MB21_32B_WORD0;
    volatile uint32_t MB35_16B_WORD0;
    volatile uint32_t MB53_8B_CS;
  };
  union {
    volatile uint32_t ID53;
    volatile uint32_t MB11_64B_WORD13;
    volatile uint32_t MB21_32B_WORD1;
    volatile uint32_t MB35_16B_WORD1;
    volatile uint32_t MB53_8B_ID;
  };
  union {
    volatile uint32_t MB11_64B_WORD14;
    volatile uint32_t MB21_32B_WORD2;
    volatile uint32_t MB35_16B_WORD2;
    volatile uint32_t MB53_8B_WORD0;
    volatile uint32_t WORD053;
  };
  union {
    volatile uint32_t MB11_64B_WORD15;
    volatile uint32_t MB21_32B_WORD3;
    volatile uint32_t MB35_16B_WORD3;
    volatile uint32_t MB53_8B_WORD1;
    volatile uint32_t WORD153;
  };
  union {
    volatile uint32_t CS54;
    volatile uint32_t MB12_64B_CS;
    volatile uint32_t MB21_32B_WORD4;
    volatile uint32_t MB36_16B_CS;
    volatile uint32_t MB54_8B_CS;
  };
  union {
    volatile uint32_t ID54;
    volatile uint32_t MB12_64B_ID;
    volatile uint32_t MB21_32B_WORD5;
    volatile uint32_t MB36_16B_ID;
    volatile uint32_t MB54_8B_ID;
  };
  union {
    volatile uint32_t MB12_64B_WORD0;
    volatile uint32_t MB21_32B_WORD6;
    volatile uint32_t MB36_16B_WORD0;
    volatile uint32_t MB54_8B_WORD0;
    volatile uint32_t WORD054;
  };
  union {
    volatile uint32_t MB12_64B_WORD1;
    volatile uint32_t MB21_32B_WORD7;
    volatile uint32_t MB36_16B_WORD1;
    volatile uint32_t MB54_8B_WORD1;
    volatile uint32_t WORD154;
  };
  union {
    volatile uint32_t CS55;
    volatile uint32_t MB12_64B_WORD2;
    volatile uint32_t MB22_32B_CS;
    volatile uint32_t MB36_16B_WORD2;
    volatile uint32_t MB55_8B_CS;
  };
  union {
    volatile uint32_t ID55;
    volatile uint32_t MB12_64B_WORD3;
    volatile uint32_t MB22_32B_ID;
    volatile uint32_t MB36_16B_WORD3;
    volatile uint32_t MB55_8B_ID;
  };
  union {
    volatile uint32_t MB12_64B_WORD4;
    volatile uint32_t MB22_32B_WORD0;
    volatile uint32_t MB37_16B_CS;
    volatile uint32_t MB55_8B_WORD0;
    volatile uint32_t WORD055;
  };
  union {
    volatile uint32_t MB12_64B_WORD5;
    volatile uint32_t MB22_32B_WORD1;
    volatile uint32_t MB37_16B_ID;
    volatile uint32_t MB55_8B_WORD1;
    volatile uint32_t WORD155;
  };
  union {
    volatile uint32_t CS56;
    volatile uint32_t MB12_64B_WORD6;
    volatile uint32_t MB22_32B_WORD2;
    volatile uint32_t MB37_16B_WORD0;
    volatile uint32_t MB56_8B_CS;
  };
  union {
    volatile uint32_t ID56;
    volatile uint32_t MB12_64B_WORD7;
    volatile uint32_t MB22_32B_WORD3;
    volatile uint32_t MB37_16B_WORD1;
    volatile uint32_t MB56_8B_ID;
  };
  union {
    volatile uint32_t MB12_64B_WORD8;
    volatile uint32_t MB22_32B_WORD4;
    volatile uint32_t MB37_16B_WORD2;
    volatile uint32_t MB56_8B_WORD0;
    volatile uint32_t WORD056;
  };
  union {
    volatile uint32_t MB12_64B_WORD9;
    volatile uint32_t MB22_32B_WORD5;
    volatile uint32_t MB37_16B_WORD3;
    volatile uint32_t MB56_8B_WORD1;
    volatile uint32_t WORD156;
  };
  union {
    volatile uint32_t CS57;
    volatile uint32_t MB12_64B_WORD10;
    volatile uint32_t MB22_32B_WORD6;
    volatile uint32_t MB38_16B_CS;
    volatile uint32_t MB57_8B_CS;
  };
  union {
    volatile uint32_t ID57;
    volatile uint32_t MB12_64B_WORD11;
    volatile uint32_t MB22_32B_WORD7;
    volatile uint32_t MB38_16B_ID;
    volatile uint32_t MB57_8B_ID;
  };
  union {
    volatile uint32_t MB12_64B_WORD12;
    volatile uint32_t MB23_32B_CS;
    volatile uint32_t MB38_16B_WORD0;
    volatile uint32_t MB57_8B_WORD0;
    volatile uint32_t WORD057;
  };
  union {
    volatile uint32_t MB12_64B_WORD13;
    volatile uint32_t MB23_32B_ID;
    volatile uint32_t MB38_16B_WORD1;
    volatile uint32_t MB57_8B_WORD1;
    volatile uint32_t WORD157;
  };
  union {
    volatile uint32_t CS58;
    volatile uint32_t MB12_64B_WORD14;
    volatile uint32_t MB23_32B_WORD0;
    volatile uint32_t MB38_16B_WORD2;
    volatile uint32_t MB58_8B_CS;
  };
  union {
    volatile uint32_t ID58;
    volatile uint32_t MB12_64B_WORD15;
    volatile uint32_t MB23_32B_WORD1;
    volatile uint32_t MB38_16B_WORD3;
    volatile uint32_t MB58_8B_ID;
  };
  union {
    volatile uint32_t MB13_64B_CS;
    volatile uint32_t MB23_32B_WORD2;
    volatile uint32_t MB39_16B_CS;
    volatile uint32_t MB58_8B_WORD0;
    volatile uint32_t WORD058;
  };
  union {
    volatile uint32_t MB13_64B_ID;
    volatile uint32_t MB23_32B_WORD3;
    volatile uint32_t MB39_16B_ID;
    volatile uint32_t MB58_8B_WORD1;
    volatile uint32_t WORD158;
  };
  union {
    volatile uint32_t CS59;
    volatile uint32_t MB13_64B_WORD0;
    volatile uint32_t MB23_32B_WORD4;
    volatile uint32_t MB39_16B_WORD0;
    volatile uint32_t MB59_8B_CS;
  };
  union {
    volatile uint32_t ID59;
    volatile uint32_t MB13_64B_WORD1;
    volatile uint32_t MB23_32B_WORD5;
    volatile uint32_t MB39_16B_WORD1;
    volatile uint32_t MB59_8B_ID;
  };
  union {
    volatile uint32_t MB13_64B_WORD2;
    volatile uint32_t MB23_32B_WORD6;
    volatile uint32_t MB39_16B_WORD2;
    volatile uint32_t MB59_8B_WORD0;
    volatile uint32_t WORD059;
  };
  union {
    volatile uint32_t MB13_64B_WORD3;
    volatile uint32_t MB23_32B_WORD7;
    volatile uint32_t MB39_16B_WORD3;
    volatile uint32_t MB59_8B_WORD1;
    volatile uint32_t WORD159;
  };
  union {
    volatile uint32_t CS60;
    volatile uint32_t MB13_64B_WORD4;
    volatile uint32_t MB40_16B_CS;
    volatile uint32_t MB60_8B_CS;
  };
  union {
    volatile uint32_t ID60;
    volatile uint32_t MB13_64B_WORD5;
    volatile uint32_t MB40_16B_ID;
    volatile uint32_t MB60_8B_ID;
  };
  union {
    volatile uint32_t MB13_64B_WORD6;
    volatile uint32_t MB40_16B_WORD0;
    volatile uint32_t MB60_8B_WORD0;
    volatile uint32_t WORD060;
  };
  union {
    volatile uint32_t MB13_64B_WORD7;
    volatile uint32_t MB40_16B_WORD1;
    volatile uint32_t MB60_8B_WORD1;
    volatile uint32_t WORD160;
  };
  union {
    volatile uint32_t CS61;
    volatile uint32_t MB13_64B_WORD8;
    volatile uint32_t MB40_16B_WORD2;
    volatile uint32_t MB61_8B_CS;
  };
  union {
    volatile uint32_t ID61;
    volatile uint32_t MB13_64B_WORD9;
    volatile uint32_t MB40_16B_WORD3;
    volatile uint32_t MB61_8B_ID;
  };
  union {
    volatile uint32_t MB13_64B_WORD10;
    volatile uint32_t MB41_16B_CS;
    volatile uint32_t MB61_8B_WORD0;
    volatile uint32_t WORD061;
  };
  union {
    volatile uint32_t MB13_64B_WORD11;
    volatile uint32_t MB41_16B_ID;
    volatile uint32_t MB61_8B_WORD1;
    volatile uint32_t WORD161;
  };
  union {
    volatile uint32_t CS62;
    volatile uint32_t MB13_64B_WORD12;
    volatile uint32_t MB41_16B_WORD0;
    volatile uint32_t MB62_8B_CS;
  };
  union {
    volatile uint32_t ID62;
    volatile uint32_t MB13_64B_WORD13;
    volatile uint32_t MB41_16B_WORD1;
    volatile uint32_t MB62_8B_ID;
  };
  union {
    volatile uint32_t MB13_64B_WORD14;
    volatile uint32_t MB41_16B_WORD2;
    volatile uint32_t MB62_8B_WORD0;
    volatile uint32_t WORD062;
  };
  union {
    volatile uint32_t MB13_64B_WORD15;
    volatile uint32_t MB41_16B_WORD3;
    volatile uint32_t MB62_8B_WORD1;
    volatile uint32_t WORD162;
  };
  union {
    volatile uint32_t CS63;
    volatile uint32_t MB63_8B_CS;
  };
  union {
    volatile uint32_t ID63;
    volatile uint32_t MB63_8B_ID;
  };
  union {
    volatile uint32_t MB63_8B_WORD0;
    volatile uint32_t WORD063;
  };
  union {
    volatile uint32_t MB63_8B_WORD1;
    volatile uint32_t WORD163;
  };
  volatile uint32_t RESERVED_480[256];
  volatile uint32_t RXIMR_0_;
  volatile uint32_t RXIMR_1_;
  volatile uint32_t RXIMR_2_;
  volatile uint32_t RXIMR_3_;
  volatile uint32_t RXIMR_4_;
  volatile uint32_t RXIMR_5_;
  volatile uint32_t RXIMR_6_;
  volatile uint32_t RXIMR_7_;
  volatile uint32_t RXIMR_8_;
  volatile uint32_t RXIMR_9_;
  volatile uint32_t RXIMR_10_;
  volatile uint32_t RXIMR_11_;
  volatile uint32_t RXIMR_12_;
  volatile uint32_t RXIMR_13_;
  volatile uint32_t RXIMR_14_;
  volatile uint32_t RXIMR_15_;
  volatile uint32_t RXIMR_16_;
  volatile uint32_t RXIMR_17_;
  volatile uint32_t RXIMR_18_;
  volatile uint32_t RXIMR_19_;
  volatile uint32_t RXIMR_20_;
  volatile uint32_t RXIMR_21_;
  volatile uint32_t RXIMR_22_;
  volatile uint32_t RXIMR_23_;
  volatile uint32_t RXIMR_24_;
  volatile uint32_t RXIMR_25_;
  volatile uint32_t RXIMR_26_;
  volatile uint32_t RXIMR_27_;
  volatile uint32_t RXIMR_28_;
  volatile uint32_t RXIMR_29_;
  volatile uint32_t RXIMR_30_;
  volatile uint32_t RXIMR_31_;
  volatile uint32_t RXIMR_32_;
  volatile uint32_t RXIMR_33_;
  volatile uint32_t RXIMR_34_;
  volatile uint32_t RXIMR_35_;
  volatile uint32_t RXIMR_36_;
  volatile uint32_t RXIMR_37_;
  volatile uint32_t RXIMR_38_;
  volatile uint32_t RXIMR_39_;
  volatile uint32_t RXIMR_40_;
  volatile uint32_t RXIMR_41_;
  volatile uint32_t RXIMR_42_;
  volatile uint32_t RXIMR_43_;
  volatile uint32_t RXIMR_44_;
  volatile uint32_t RXIMR_45_;
  volatile uint32_t RXIMR_46_;
  volatile uint32_t RXIMR_47_;
  volatile uint32_t RXIMR_48_;
  volatile uint32_t RXIMR_49_;
  volatile uint32_t RXIMR_50_;
  volatile uint32_t RXIMR_51_;
  volatile uint32_t RXIMR_52_;
  volatile uint32_t RXIMR_53_;
  volatile uint32_t RXIMR_54_;
  volatile uint32_t RXIMR_55_;
  volatile uint32_t RXIMR_56_;
  volatile uint32_t RXIMR_57_;
  volatile uint32_t RXIMR_58_;
  volatile uint32_t RXIMR_59_;
  volatile uint32_t RXIMR_60_;
  volatile uint32_t RXIMR_61_;
  volatile uint32_t RXIMR_62_;
  volatile uint32_t RXIMR_63_;
  volatile uint32_t RESERVED_980[156];
  volatile uint32_t EPRS;
  volatile uint32_t ENCBT;
  volatile uint32_t EDCBT;
  volatile uint32_t ETDC;
  volatile uint32_t FDCTRL;
  volatile uint32_t FDCBT;
  volatile uint32_t FDCRC;
  volatile uint32_t ERFCR;
  volatile uint32_t ERFIER;
  volatile uint32_t ERFSR;
  volatile uint32_t RESERVED_C18[6];
  volatile uint32_t HR_TIME_STAMP_0_;
  volatile uint32_t HR_TIME_STAMP_1_;
  volatile uint32_t HR_TIME_STAMP_2_;
  volatile uint32_t HR_TIME_STAMP_3_;
  volatile uint32_t HR_TIME_STAMP_4_;
  volatile uint32_t HR_TIME_STAMP_5_;
  volatile uint32_t HR_TIME_STAMP_6_;
  volatile uint32_t HR_TIME_STAMP_7_;
  volatile uint32_t HR_TIME_STAMP_8_;
  volatile uint32_t HR_TIME_STAMP_9_;
  volatile uint32_t HR_TIME_STAMP_10_;
  volatile uint32_t HR_TIME_STAMP_11_;
  volatile uint32_t HR_TIME_STAMP_12_;
  volatile uint32_t HR_TIME_STAMP_13_;
  volatile uint32_t HR_TIME_STAMP_14_;
  volatile uint32_t HR_TIME_STAMP_15_;
  volatile uint32_t HR_TIME_STAMP_16_;
  volatile uint32_t HR_TIME_STAMP_17_;
  volatile uint32_t HR_TIME_STAMP_18_;
  volatile uint32_t HR_TIME_STAMP_19_;
  volatile uint32_t HR_TIME_STAMP_20_;
  volatile uint32_t HR_TIME_STAMP_21_;
  volatile uint32_t HR_TIME_STAMP_22_;
  volatile uint32_t HR_TIME_STAMP_23_;
  volatile uint32_t HR_TIME_STAMP_24_;
  volatile uint32_t HR_TIME_STAMP_25_;
  volatile uint32_t HR_TIME_STAMP_26_;
  volatile uint32_t HR_TIME_STAMP_27_;
  volatile uint32_t HR_TIME_STAMP_28_;
  volatile uint32_t HR_TIME_STAMP_29_;
  volatile uint32_t HR_TIME_STAMP_30_;
  volatile uint32_t HR_TIME_STAMP_31_;
  volatile uint32_t HR_TIME_STAMP_32_;
  volatile uint32_t HR_TIME_STAMP_33_;
  volatile uint32_t HR_TIME_STAMP_34_;
  volatile uint32_t HR_TIME_STAMP_35_;
  volatile uint32_t HR_TIME_STAMP_36_;
  volatile uint32_t HR_TIME_STAMP_37_;
  volatile uint32_t HR_TIME_STAMP_38_;
  volatile uint32_t HR_TIME_STAMP_39_;
  volatile uint32_t HR_TIME_STAMP_40_;
  volatile uint32_t HR_TIME_STAMP_41_;
  volatile uint32_t HR_TIME_STAMP_42_;
  volatile uint32_t HR_TIME_STAMP_43_;
  volatile uint32_t HR_TIME_STAMP_44_;
  volatile uint32_t HR_TIME_STAMP_45_;
  volatile uint32_t HR_TIME_STAMP_46_;
  volatile uint32_t HR_TIME_STAMP_47_;
  volatile uint32_t HR_TIME_STAMP_48_;
  volatile uint32_t HR_TIME_STAMP_49_;
  volatile uint32_t HR_TIME_STAMP_50_;
  volatile uint32_t HR_TIME_STAMP_51_;
  volatile uint32_t HR_TIME_STAMP_52_;
  volatile uint32_t HR_TIME_STAMP_53_;
  volatile uint32_t HR_TIME_STAMP_54_;
  volatile uint32_t HR_TIME_STAMP_55_;
  volatile uint32_t HR_TIME_STAMP_56_;
  volatile uint32_t HR_TIME_STAMP_57_;
  volatile uint32_t HR_TIME_STAMP_58_;
  volatile uint32_t HR_TIME_STAMP_59_;
  volatile uint32_t HR_TIME_STAMP_60_;
  volatile uint32_t HR_TIME_STAMP_61_;
  volatile uint32_t HR_TIME_STAMP_62_;
  volatile uint32_t HR_TIME_STAMP_63_;
  volatile uint32_t RESERVED_D30[2228];
  volatile uint32_t ERFFEL_0_;
  volatile uint32_t ERFFEL_1_;
  volatile uint32_t ERFFEL_2_;
  volatile uint32_t ERFFEL_3_;
  volatile uint32_t ERFFEL_4_;
  volatile uint32_t ERFFEL_5_;
  volatile uint32_t ERFFEL_6_;
  volatile uint32_t ERFFEL_7_;
  volatile uint32_t ERFFEL_8_;
  volatile uint32_t ERFFEL_9_;
  volatile uint32_t ERFFEL_10_;
  volatile uint32_t ERFFEL_11_;
  volatile uint32_t ERFFEL_12_;
  volatile uint32_t ERFFEL_13_;
  volatile uint32_t ERFFEL_14_;
  volatile uint32_t ERFFEL_15_;
  volatile uint32_t ERFFEL_16_;
  volatile uint32_t ERFFEL_17_;
  volatile uint32_t ERFFEL_18_;
  volatile uint32_t ERFFEL_19_;
  volatile uint32_t ERFFEL_20_;
  volatile uint32_t ERFFEL_21_;
  volatile uint32_t ERFFEL_22_;
  volatile uint32_t ERFFEL_23_;
  volatile uint32_t ERFFEL_24_;
  volatile uint32_t ERFFEL_25_;
  volatile uint32_t ERFFEL_26_;
  volatile uint32_t ERFFEL_27_;
  volatile uint32_t ERFFEL_28_;
  volatile uint32_t ERFFEL_29_;
  volatile uint32_t ERFFEL_30_;
  volatile uint32_t ERFFEL_31_;
  volatile uint32_t ERFFEL_32_;
  volatile uint32_t ERFFEL_33_;
  volatile uint32_t ERFFEL_34_;
  volatile uint32_t ERFFEL_35_;
  volatile uint32_t ERFFEL_36_;
  volatile uint32_t ERFFEL_37_;
  volatile uint32_t ERFFEL_38_;
  volatile uint32_t ERFFEL_39_;
  volatile uint32_t ERFFEL_40_;
  volatile uint32_t ERFFEL_41_;
  volatile uint32_t ERFFEL_42_;
  volatile uint32_t ERFFEL_43_;
  volatile uint32_t ERFFEL_44_;
  volatile uint32_t ERFFEL_45_;
  volatile uint32_t ERFFEL_46_;
  volatile uint32_t ERFFEL_47_;
  volatile uint32_t ERFFEL_48_;
  volatile uint32_t ERFFEL_49_;
  volatile uint32_t ERFFEL_50_;
  volatile uint32_t ERFFEL_51_;
  volatile uint32_t ERFFEL_52_;
  volatile uint32_t ERFFEL_53_;
  volatile uint32_t ERFFEL_54_;
  volatile uint32_t ERFFEL_55_;
  volatile uint32_t ERFFEL_56_;
  volatile uint32_t ERFFEL_57_;
  volatile uint32_t ERFFEL_58_;
  volatile uint32_t ERFFEL_59_;
  volatile uint32_t ERFFEL_60_;
  volatile uint32_t ERFFEL_61_;
  volatile uint32_t ERFFEL_62_;
  volatile uint32_t ERFFEL_63_;
  volatile uint32_t ERFFEL_64_;
  volatile uint32_t ERFFEL_65_;
  volatile uint32_t ERFFEL_66_;
  volatile uint32_t ERFFEL_67_;
  volatile uint32_t ERFFEL_68_;
  volatile uint32_t ERFFEL_69_;
  volatile uint32_t ERFFEL_70_;
  volatile uint32_t ERFFEL_71_;
  volatile uint32_t ERFFEL_72_;
  volatile uint32_t ERFFEL_73_;
  volatile uint32_t ERFFEL_74_;
  volatile uint32_t ERFFEL_75_;
  volatile uint32_t ERFFEL_76_;
  volatile uint32_t ERFFEL_77_;
  volatile uint32_t ERFFEL_78_;
  volatile uint32_t ERFFEL_79_;
  volatile uint32_t ERFFEL_80_;
  volatile uint32_t ERFFEL_81_;
  volatile uint32_t ERFFEL_82_;
  volatile uint32_t ERFFEL_83_;
  volatile uint32_t ERFFEL_84_;
  volatile uint32_t ERFFEL_85_;
  volatile uint32_t ERFFEL_86_;
  volatile uint32_t ERFFEL_87_;
  volatile uint32_t ERFFEL_88_;
  volatile uint32_t ERFFEL_89_;
  volatile uint32_t ERFFEL_90_;
  volatile uint32_t ERFFEL_91_;
  volatile uint32_t ERFFEL_92_;
  volatile uint32_t ERFFEL_93_;
  volatile uint32_t ERFFEL_94_;
  volatile uint32_t ERFFEL_95_;
  volatile uint32_t ERFFEL_96_;
  volatile uint32_t ERFFEL_97_;
  volatile uint32_t ERFFEL_98_;
  volatile uint32_t ERFFEL_99_;
  volatile uint32_t ERFFEL_100_;
  volatile uint32_t ERFFEL_101_;
  volatile uint32_t ERFFEL_102_;
  volatile uint32_t ERFFEL_103_;
  volatile uint32_t ERFFEL_104_;
  volatile uint32_t ERFFEL_105_;
  volatile uint32_t ERFFEL_106_;
  volatile uint32_t ERFFEL_107_;
  volatile uint32_t ERFFEL_108_;
  volatile uint32_t ERFFEL_109_;
  volatile uint32_t ERFFEL_110_;
  volatile uint32_t ERFFEL_111_;
  volatile uint32_t ERFFEL_112_;
  volatile uint32_t ERFFEL_113_;
  volatile uint32_t ERFFEL_114_;
  volatile uint32_t ERFFEL_115_;
  volatile uint32_t ERFFEL_116_;
  volatile uint32_t ERFFEL_117_;
  volatile uint32_t ERFFEL_118_;
  volatile uint32_t ERFFEL_119_;
  volatile uint32_t ERFFEL_120_;
  volatile uint32_t ERFFEL_121_;
  volatile uint32_t ERFFEL_122_;
  volatile uint32_t ERFFEL_123_;
  volatile uint32_t ERFFEL_124_;
  volatile uint32_t ERFFEL_125_;
  volatile uint32_t ERFFEL_126_;
  volatile uint32_t ERFFEL_127_;
} zl_can3_t;

#define ZL_CAN3 ((zl_can3_t *)0x401D8000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_tmr1_t;

/* TMR1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   COMP10@0x0(16 位)、COMP20@0x2(16 位)、CAPT0@0x4(16 位)、LOAD0@0x6(16 位)、HOLD0@0x8(16 位)、CNTR0@0xA(16 位)、CTRL0@0xC(16 位)、SCTRL0@0xE(16 位)、CMPLD10@0x10(16 位)、CMPLD20@0x12(16 位)、CSCTRL0@0x14(16 位)、FILT0@0x16(16 位)、DMA0@0x18(16 位)、ENBL@0x1E(16 位)、COMP11@0x20(16 位)、COMP21@0x22(16 位)、CAPT1@0x24(16 位)、LOAD1@0x26(16 位)、HOLD1@0x28(16 位)、CNTR1@0x2A(16 位)、CTRL1@0x2C(16 位)、SCTRL1@0x2E(16 位)、CMPLD11@0x30(16 位)、CMPLD21@0x32(16 位)、CSCTRL1@0x34(16 位)、FILT1@0x36(16 位)、DMA1@0x38(16 位)、COMP12@0x40(16 位)、COMP22@0x42(16 位)、CAPT2@0x44(16 位)、LOAD2@0x46(16 位)、HOLD2@0x48(16 位)、CNTR2@0x4A(16 位)、CTRL2@0x4C(16 位)、SCTRL2@0x4E(16 位)、CMPLD12@0x50(16 位)、CMPLD22@0x52(16 位)、CSCTRL2@0x54(16 位)、FILT2@0x56(16 位)、DMA2@0x58(16 位)、COMP13@0x60(16 位)、COMP23@0x62(16 位)、CAPT3@0x64(16 位)、LOAD3@0x66(16 位)、HOLD3@0x68(16 位)、CNTR3@0x6A(16 位)、CTRL3@0x6C(16 位)、SCTRL3@0x6E(16 位)、CMPLD13@0x70(16 位)、CMPLD23@0x72(16 位)、CSCTRL3@0x74(16 位)、FILT3@0x76(16 位)、DMA3@0x78(16 位)
 */
#define ZL_TMR1 ((zl_tmr1_t *)0x401DC000u)
#define ZL_TMR2 ((zl_tmr1_t *)0x401E0000u)
#define ZL_TMR3 ((zl_tmr1_t *)0x401E4000u)
#define ZL_TMR4 ((zl_tmr1_t *)0x401E8000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t PR;
  volatile uint32_t SR;
  volatile uint32_t IR;
  volatile uint32_t OCR1;
  volatile uint32_t OCR2;
  volatile uint32_t OCR3;
  volatile uint32_t ICR1;
  volatile uint32_t ICR2;
  volatile uint32_t CNT;
} zl_gpt1_t;

#define ZL_GPT1 ((zl_gpt1_t *)0x401EC000u)
#define ZL_GPT2 ((zl_gpt1_t *)0x401F0000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CTRL_SET;
  volatile uint32_t CTRL_CLR;
  volatile uint32_t CTRL_TOG;
  volatile uint32_t TIMING;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t DATA;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t READ_CTRL;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t READ_FUSE_DATA;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t SW_STICKY;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t SCS;
  volatile uint32_t SCS_SET;
  volatile uint32_t SCS_CLR;
  volatile uint32_t SCS_TOG;
  volatile uint32_t CRC_ADDR;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t CRC_VALUE;
  volatile uint32_t RESERVED_84[3];
  volatile uint32_t VERSION;
  volatile uint32_t RESERVED_94[27];
  volatile uint32_t TIMING2;
  volatile uint32_t RESERVED_104[191];
  volatile uint32_t LOCK;
  volatile uint32_t RESERVED_404[3];
  volatile uint32_t CFG0;
  volatile uint32_t RESERVED_414[3];
  volatile uint32_t CFG1;
  volatile uint32_t RESERVED_424[3];
  volatile uint32_t CFG2;
  volatile uint32_t RESERVED_434[3];
  volatile uint32_t CFG3;
  volatile uint32_t RESERVED_444[3];
  volatile uint32_t CFG4;
  volatile uint32_t RESERVED_454[3];
  volatile uint32_t CFG5;
  volatile uint32_t RESERVED_464[3];
  volatile uint32_t CFG6;
  volatile uint32_t RESERVED_474[3];
  volatile uint32_t MEM0;
  volatile uint32_t RESERVED_484[3];
  volatile uint32_t MEM1;
  volatile uint32_t RESERVED_494[3];
  volatile uint32_t MEM2;
  volatile uint32_t RESERVED_4A4[3];
  volatile uint32_t MEM3;
  volatile uint32_t RESERVED_4B4[3];
  volatile uint32_t MEM4;
  volatile uint32_t RESERVED_4C4[3];
  volatile uint32_t ANA0;
  volatile uint32_t RESERVED_4D4[3];
  volatile uint32_t ANA1;
  volatile uint32_t RESERVED_4E4[3];
  volatile uint32_t ANA2;
  volatile uint32_t RESERVED_4F4[3];
  volatile uint32_t OTPMK0;
  volatile uint32_t RESERVED_504[3];
  volatile uint32_t OTPMK1;
  volatile uint32_t RESERVED_514[3];
  volatile uint32_t OTPMK2;
  volatile uint32_t RESERVED_524[3];
  volatile uint32_t OTPMK3;
  volatile uint32_t RESERVED_534[3];
  volatile uint32_t OTPMK4;
  volatile uint32_t RESERVED_544[3];
  volatile uint32_t OTPMK5;
  volatile uint32_t RESERVED_554[3];
  volatile uint32_t OTPMK6;
  volatile uint32_t RESERVED_564[3];
  volatile uint32_t OTPMK7;
  volatile uint32_t RESERVED_574[3];
  volatile uint32_t SRK0;
  volatile uint32_t RESERVED_584[3];
  volatile uint32_t SRK1;
  volatile uint32_t RESERVED_594[3];
  volatile uint32_t SRK2;
  volatile uint32_t RESERVED_5A4[3];
  volatile uint32_t SRK3;
  volatile uint32_t RESERVED_5B4[3];
  volatile uint32_t SRK4;
  volatile uint32_t RESERVED_5C4[3];
  volatile uint32_t SRK5;
  volatile uint32_t RESERVED_5D4[3];
  volatile uint32_t SRK6;
  volatile uint32_t RESERVED_5E4[3];
  volatile uint32_t SRK7;
  volatile uint32_t RESERVED_5F4[3];
  volatile uint32_t SJC_RESP0;
  volatile uint32_t RESERVED_604[3];
  volatile uint32_t SJC_RESP1;
  volatile uint32_t RESERVED_614[3];
  volatile uint32_t MAC0;
  volatile uint32_t RESERVED_624[3];
  volatile uint32_t MAC1;
  volatile uint32_t RESERVED_634[3];
  volatile uint32_t MAC2;
  volatile uint32_t RESERVED_644[3];
  volatile uint32_t OTPMK_CRC32;
  volatile uint32_t RESERVED_654[3];
  volatile uint32_t GP1;
  volatile uint32_t RESERVED_664[3];
  volatile uint32_t GP2;
  volatile uint32_t RESERVED_674[3];
  volatile uint32_t SW_GP1;
  volatile uint32_t RESERVED_684[3];
  volatile uint32_t SW_GP20;
  volatile uint32_t RESERVED_694[3];
  volatile uint32_t SW_GP21;
  volatile uint32_t RESERVED_6A4[3];
  volatile uint32_t SW_GP22;
  volatile uint32_t RESERVED_6B4[3];
  volatile uint32_t SW_GP23;
  volatile uint32_t RESERVED_6C4[3];
  volatile uint32_t MISC_CONF0;
  volatile uint32_t RESERVED_6D4[3];
  volatile uint32_t MISC_CONF1;
  volatile uint32_t RESERVED_6E4[3];
  volatile uint32_t SRK_REVOKE;
  volatile uint32_t RESERVED_6F4[67];
  volatile uint32_t ROM_PATCH0;
  volatile uint32_t RESERVED_804[3];
  volatile uint32_t ROM_PATCH1;
  volatile uint32_t RESERVED_814[3];
  volatile uint32_t ROM_PATCH2;
  volatile uint32_t RESERVED_824[3];
  volatile uint32_t ROM_PATCH3;
  volatile uint32_t RESERVED_834[3];
  volatile uint32_t ROM_PATCH4;
  volatile uint32_t RESERVED_844[3];
  volatile uint32_t ROM_PATCH5;
  volatile uint32_t RESERVED_854[3];
  volatile uint32_t ROM_PATCH6;
  volatile uint32_t RESERVED_864[3];
  volatile uint32_t ROM_PATCH7;
  volatile uint32_t RESERVED_874[3];
  volatile uint32_t GP30;
  volatile uint32_t RESERVED_884[3];
  volatile uint32_t GP31;
  volatile uint32_t RESERVED_894[3];
  volatile uint32_t GP32;
  volatile uint32_t RESERVED_8A4[3];
  volatile uint32_t GP33;
  volatile uint32_t RESERVED_8B4[3];
  volatile uint32_t GP40;
  volatile uint32_t RESERVED_8C4[3];
  volatile uint32_t GP41;
  volatile uint32_t RESERVED_8D4[3];
  volatile uint32_t GP42;
  volatile uint32_t RESERVED_8E4[3];
  volatile uint32_t GP43;
} zl_ocotp_t;

#define ZL_OCOTP ((zl_ocotp_t *)0x401F4000u)
typedef struct {
  volatile uint32_t RESERVED_0[5];
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_11;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_12;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_13;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_14;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_15;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_16;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_17;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_18;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_19;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_20;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_21;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_22;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_23;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_24;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_25;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_26;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_27;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_28;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_29;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_30;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_31;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_32;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_33;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_34;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_35;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_36;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_37;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_38;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_39;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_40;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_EMC_41;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_11;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_12;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_13;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_14;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B0_15;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_11;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_12;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_13;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_14;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_B1_15;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_11;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_12;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_13;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_14;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B0_15;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_11;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_12;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_13;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_14;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_B1_15;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B0_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B0_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B0_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B0_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B0_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B0_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_B1_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_12;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_13;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_14;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_15;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_16;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_17;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_18;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_19;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_20;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_21;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_22;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_23;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_24;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_25;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_26;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_27;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_28;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_29;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_30;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_31;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_32;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_33;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_34;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_35;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_36;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_37;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_38;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_39;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_40;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_EMC_41;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_12;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_13;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_14;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B0_15;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_12;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_13;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_14;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_B1_15;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_12;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_13;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_14;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B0_15;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_12;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_13;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_14;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_B1_15;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B0_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B0_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B0_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B0_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B0_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B0_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_B1_11;
  volatile uint32_t ANATOP_USB_OTG1_ID_SELECT_INPUT;
  volatile uint32_t ANATOP_USB_OTG2_ID_SELECT_INPUT;
  volatile uint32_t CCM_PMIC_READY_SELECT_INPUT;
  volatile uint32_t CSI_DATA02_SELECT_INPUT;
  volatile uint32_t CSI_DATA03_SELECT_INPUT;
  volatile uint32_t CSI_DATA04_SELECT_INPUT;
  volatile uint32_t CSI_DATA05_SELECT_INPUT;
  volatile uint32_t CSI_DATA06_SELECT_INPUT;
  volatile uint32_t CSI_DATA07_SELECT_INPUT;
  volatile uint32_t CSI_DATA08_SELECT_INPUT;
  volatile uint32_t CSI_DATA09_SELECT_INPUT;
  volatile uint32_t CSI_HSYNC_SELECT_INPUT;
  volatile uint32_t CSI_PIXCLK_SELECT_INPUT;
  volatile uint32_t CSI_VSYNC_SELECT_INPUT;
  volatile uint32_t ENET_IPG_CLK_RMII_SELECT_INPUT;
  volatile uint32_t ENET_MDIO_SELECT_INPUT;
  volatile uint32_t ENET0_RXDATA_SELECT_INPUT;
  volatile uint32_t ENET1_RXDATA_SELECT_INPUT;
  volatile uint32_t ENET_RXEN_SELECT_INPUT;
  volatile uint32_t ENET_RXERR_SELECT_INPUT;
  volatile uint32_t ENET0_TIMER_SELECT_INPUT;
  volatile uint32_t ENET_TXCLK_SELECT_INPUT;
  volatile uint32_t FLEXCAN1_RX_SELECT_INPUT;
  volatile uint32_t FLEXCAN2_RX_SELECT_INPUT;
  volatile uint32_t FLEXPWM1_PWMA3_SELECT_INPUT;
  volatile uint32_t FLEXPWM1_PWMA0_SELECT_INPUT;
  volatile uint32_t FLEXPWM1_PWMA1_SELECT_INPUT;
  volatile uint32_t FLEXPWM1_PWMA2_SELECT_INPUT;
  volatile uint32_t FLEXPWM1_PWMB3_SELECT_INPUT;
  volatile uint32_t FLEXPWM1_PWMB0_SELECT_INPUT;
  volatile uint32_t FLEXPWM1_PWMB1_SELECT_INPUT;
  volatile uint32_t FLEXPWM1_PWMB2_SELECT_INPUT;
  volatile uint32_t FLEXPWM2_PWMA3_SELECT_INPUT;
  volatile uint32_t FLEXPWM2_PWMA0_SELECT_INPUT;
  volatile uint32_t FLEXPWM2_PWMA1_SELECT_INPUT;
  volatile uint32_t FLEXPWM2_PWMA2_SELECT_INPUT;
  volatile uint32_t FLEXPWM2_PWMB3_SELECT_INPUT;
  volatile uint32_t FLEXPWM2_PWMB0_SELECT_INPUT;
  volatile uint32_t FLEXPWM2_PWMB1_SELECT_INPUT;
  volatile uint32_t FLEXPWM2_PWMB2_SELECT_INPUT;
  volatile uint32_t FLEXPWM4_PWMA0_SELECT_INPUT;
  volatile uint32_t FLEXPWM4_PWMA1_SELECT_INPUT;
  volatile uint32_t FLEXPWM4_PWMA2_SELECT_INPUT;
  volatile uint32_t FLEXPWM4_PWMA3_SELECT_INPUT;
  volatile uint32_t FLEXSPIA_DQS_SELECT_INPUT;
  volatile uint32_t FLEXSPIA_DATA0_SELECT_INPUT;
  volatile uint32_t FLEXSPIA_DATA1_SELECT_INPUT;
  volatile uint32_t FLEXSPIA_DATA2_SELECT_INPUT;
  volatile uint32_t FLEXSPIA_DATA3_SELECT_INPUT;
  volatile uint32_t FLEXSPIB_DATA0_SELECT_INPUT;
  volatile uint32_t FLEXSPIB_DATA1_SELECT_INPUT;
  volatile uint32_t FLEXSPIB_DATA2_SELECT_INPUT;
  volatile uint32_t FLEXSPIB_DATA3_SELECT_INPUT;
  volatile uint32_t FLEXSPIA_SCK_SELECT_INPUT;
  volatile uint32_t LPI2C1_SCL_SELECT_INPUT;
  volatile uint32_t LPI2C1_SDA_SELECT_INPUT;
  volatile uint32_t LPI2C2_SCL_SELECT_INPUT;
  volatile uint32_t LPI2C2_SDA_SELECT_INPUT;
  volatile uint32_t LPI2C3_SCL_SELECT_INPUT;
  volatile uint32_t LPI2C3_SDA_SELECT_INPUT;
  volatile uint32_t LPI2C4_SCL_SELECT_INPUT;
  volatile uint32_t LPI2C4_SDA_SELECT_INPUT;
  volatile uint32_t LPSPI1_PCS0_SELECT_INPUT;
  volatile uint32_t LPSPI1_SCK_SELECT_INPUT;
  volatile uint32_t LPSPI1_SDI_SELECT_INPUT;
  volatile uint32_t LPSPI1_SDO_SELECT_INPUT;
  volatile uint32_t LPSPI2_PCS0_SELECT_INPUT;
  volatile uint32_t LPSPI2_SCK_SELECT_INPUT;
  volatile uint32_t LPSPI2_SDI_SELECT_INPUT;
  volatile uint32_t LPSPI2_SDO_SELECT_INPUT;
  volatile uint32_t LPSPI3_PCS0_SELECT_INPUT;
  volatile uint32_t LPSPI3_SCK_SELECT_INPUT;
  volatile uint32_t LPSPI3_SDI_SELECT_INPUT;
  volatile uint32_t LPSPI3_SDO_SELECT_INPUT;
  volatile uint32_t LPSPI4_PCS0_SELECT_INPUT;
  volatile uint32_t LPSPI4_SCK_SELECT_INPUT;
  volatile uint32_t LPSPI4_SDI_SELECT_INPUT;
  volatile uint32_t LPSPI4_SDO_SELECT_INPUT;
  volatile uint32_t LPUART2_RX_SELECT_INPUT;
  volatile uint32_t LPUART2_TX_SELECT_INPUT;
  volatile uint32_t LPUART3_CTS_B_SELECT_INPUT;
  volatile uint32_t LPUART3_RX_SELECT_INPUT;
  volatile uint32_t LPUART3_TX_SELECT_INPUT;
  volatile uint32_t LPUART4_RX_SELECT_INPUT;
  volatile uint32_t LPUART4_TX_SELECT_INPUT;
  volatile uint32_t LPUART5_RX_SELECT_INPUT;
  volatile uint32_t LPUART5_TX_SELECT_INPUT;
  volatile uint32_t LPUART6_RX_SELECT_INPUT;
  volatile uint32_t LPUART6_TX_SELECT_INPUT;
  volatile uint32_t LPUART7_RX_SELECT_INPUT;
  volatile uint32_t LPUART7_TX_SELECT_INPUT;
  volatile uint32_t LPUART8_RX_SELECT_INPUT;
  volatile uint32_t LPUART8_TX_SELECT_INPUT;
  volatile uint32_t NMI_SELECT_INPUT;
  volatile uint32_t QTIMER2_TIMER0_SELECT_INPUT;
  volatile uint32_t QTIMER2_TIMER1_SELECT_INPUT;
  volatile uint32_t QTIMER2_TIMER2_SELECT_INPUT;
  volatile uint32_t QTIMER2_TIMER3_SELECT_INPUT;
  volatile uint32_t QTIMER3_TIMER0_SELECT_INPUT;
  volatile uint32_t QTIMER3_TIMER1_SELECT_INPUT;
  volatile uint32_t QTIMER3_TIMER2_SELECT_INPUT;
  volatile uint32_t QTIMER3_TIMER3_SELECT_INPUT;
  volatile uint32_t SAI1_MCLK2_SELECT_INPUT;
  volatile uint32_t SAI1_RX_BCLK_SELECT_INPUT;
  volatile uint32_t SAI1_RX_DATA0_SELECT_INPUT;
  volatile uint32_t SAI1_RX_DATA1_SELECT_INPUT;
  volatile uint32_t SAI1_RX_DATA2_SELECT_INPUT;
  volatile uint32_t SAI1_RX_DATA3_SELECT_INPUT;
  volatile uint32_t SAI1_RX_SYNC_SELECT_INPUT;
  volatile uint32_t SAI1_TX_BCLK_SELECT_INPUT;
  volatile uint32_t SAI1_TX_SYNC_SELECT_INPUT;
  volatile uint32_t SAI2_MCLK2_SELECT_INPUT;
  volatile uint32_t SAI2_RX_BCLK_SELECT_INPUT;
  volatile uint32_t SAI2_RX_DATA0_SELECT_INPUT;
  volatile uint32_t SAI2_RX_SYNC_SELECT_INPUT;
  volatile uint32_t SAI2_TX_BCLK_SELECT_INPUT;
  volatile uint32_t SAI2_TX_SYNC_SELECT_INPUT;
  volatile uint32_t SPDIF_IN_SELECT_INPUT;
  volatile uint32_t USB_OTG2_OC_SELECT_INPUT;
  volatile uint32_t USB_OTG1_OC_SELECT_INPUT;
  volatile uint32_t USDHC1_CD_B_SELECT_INPUT;
  volatile uint32_t USDHC1_WP_SELECT_INPUT;
  volatile uint32_t USDHC2_CLK_SELECT_INPUT;
  volatile uint32_t USDHC2_CD_B_SELECT_INPUT;
  volatile uint32_t USDHC2_CMD_SELECT_INPUT;
  volatile uint32_t USDHC2_DATA0_SELECT_INPUT;
  volatile uint32_t USDHC2_DATA1_SELECT_INPUT;
  volatile uint32_t USDHC2_DATA2_SELECT_INPUT;
  volatile uint32_t USDHC2_DATA3_SELECT_INPUT;
  volatile uint32_t USDHC2_DATA4_SELECT_INPUT;
  volatile uint32_t USDHC2_DATA5_SELECT_INPUT;
  volatile uint32_t USDHC2_DATA6_SELECT_INPUT;
  volatile uint32_t USDHC2_DATA7_SELECT_INPUT;
  volatile uint32_t USDHC2_WP_SELECT_INPUT;
  volatile uint32_t XBAR1_IN02_SELECT_INPUT;
  volatile uint32_t XBAR1_IN03_SELECT_INPUT;
  volatile uint32_t XBAR1_IN04_SELECT_INPUT;
  volatile uint32_t XBAR1_IN05_SELECT_INPUT;
  volatile uint32_t XBAR1_IN06_SELECT_INPUT;
  volatile uint32_t XBAR1_IN07_SELECT_INPUT;
  volatile uint32_t XBAR1_IN08_SELECT_INPUT;
  volatile uint32_t XBAR1_IN09_SELECT_INPUT;
  volatile uint32_t XBAR1_IN17_SELECT_INPUT;
  volatile uint32_t XBAR1_IN18_SELECT_INPUT;
  volatile uint32_t XBAR1_IN20_SELECT_INPUT;
  volatile uint32_t XBAR1_IN22_SELECT_INPUT;
  volatile uint32_t XBAR1_IN23_SELECT_INPUT;
  volatile uint32_t XBAR1_IN24_SELECT_INPUT;
  volatile uint32_t XBAR1_IN14_SELECT_INPUT;
  volatile uint32_t XBAR1_IN15_SELECT_INPUT;
  volatile uint32_t XBAR1_IN16_SELECT_INPUT;
  volatile uint32_t XBAR1_IN25_SELECT_INPUT;
  volatile uint32_t XBAR1_IN19_SELECT_INPUT;
  volatile uint32_t XBAR1_IN21_SELECT_INPUT;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_11;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_12;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B0_13;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B1_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B1_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B1_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B1_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B1_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B1_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B1_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SPI_B1_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_12;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B0_13;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B1_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B1_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B1_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B1_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B1_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B1_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B1_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SPI_B1_07;
  volatile uint32_t ENET2_IPG_CLK_RMII_SELECT_INPUT;
  volatile uint32_t ENET2_IPP_IND_MAC0_MDIO_SELECT_INPUT;
  volatile uint32_t ENET2_IPP_IND_MAC0_RXDATA_SELECT_INPUT_0;
  volatile uint32_t ENET2_IPP_IND_MAC0_RXDATA_SELECT_INPUT_1;
  volatile uint32_t ENET2_IPP_IND_MAC0_RXEN_SELECT_INPUT;
  volatile uint32_t ENET2_IPP_IND_MAC0_RXERR_SELECT_INPUT;
  volatile uint32_t ENET2_IPP_IND_MAC0_TIMER_SELECT_INPUT_0;
  volatile uint32_t ENET2_IPP_IND_MAC0_TXCLK_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_DQS_FA_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_IO_FA_BIT0_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_IO_FA_BIT1_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_IO_FA_BIT2_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_IO_FA_BIT3_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_IO_FB_BIT0_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_IO_FB_BIT1_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_IO_FB_BIT2_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_IO_FB_BIT3_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_SCK_FA_SELECT_INPUT;
  volatile uint32_t FLEXSPI2_IPP_IND_SCK_FB_SELECT_INPUT;
  volatile uint32_t GPT1_IPP_IND_CAPIN1_SELECT_INPUT;
  volatile uint32_t GPT1_IPP_IND_CAPIN2_SELECT_INPUT;
  volatile uint32_t GPT1_IPP_IND_CLKIN_SELECT_INPUT;
  volatile uint32_t GPT2_IPP_IND_CAPIN1_SELECT_INPUT;
  volatile uint32_t GPT2_IPP_IND_CAPIN2_SELECT_INPUT;
  volatile uint32_t GPT2_IPP_IND_CLKIN_SELECT_INPUT;
  volatile uint32_t SAI3_IPG_CLK_SAI_MCLK_SELECT_INPUT_2;
  volatile uint32_t SAI3_IPP_IND_SAI_RXBCLK_SELECT_INPUT;
  volatile uint32_t SAI3_IPP_IND_SAI_RXDATA_SELECT_INPUT_0;
  volatile uint32_t SAI3_IPP_IND_SAI_RXSYNC_SELECT_INPUT;
  volatile uint32_t SAI3_IPP_IND_SAI_TXBCLK_SELECT_INPUT;
  volatile uint32_t SAI3_IPP_IND_SAI_TXSYNC_SELECT_INPUT;
  volatile uint32_t SEMC_I_IPP_IND_DQS4_SELECT_INPUT;
  volatile uint32_t CANFD_IPP_IND_CANRX_SELECT_INPUT;
} zl_iomuxc_t;

#define ZL_IOMUXC ((zl_iomuxc_t *)0x401F8000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_kpp_t;

/* KPP：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   KPCR@0x0(16 位)、KPSR@0x2(16 位)、KDDR@0x4(16 位)、KPDR@0x6(16 位)
 */
#define ZL_KPP ((zl_kpp_t *)0x401FC000u)
typedef struct {
  volatile uint32_t MCR0;
  volatile uint32_t MCR1;
  volatile uint32_t MCR2;
  volatile uint32_t AHBCR;
  volatile uint32_t INTEN;
  volatile uint32_t INTR;
  volatile uint32_t LUTKEY;
  volatile uint32_t LUTCR;
  volatile uint32_t AHBRXBUF0CR0;
  volatile uint32_t AHBRXBUF1CR0;
  volatile uint32_t AHBRXBUF2CR0;
  volatile uint32_t AHBRXBUF3CR0;
  volatile uint32_t RESERVED_30[12];
  volatile uint32_t FLSHA1CR0;
  volatile uint32_t FLSHA2CR0;
  volatile uint32_t FLSHB1CR0;
  volatile uint32_t FLSHB2CR0;
  volatile uint32_t FLSHCR1A1;
  volatile uint32_t FLSHCR1A2;
  volatile uint32_t FLSHCR1B1;
  volatile uint32_t FLSHCR1B2;
  volatile uint32_t FLSHCR2A1;
  volatile uint32_t FLSHCR2A2;
  volatile uint32_t FLSHCR2B1;
  volatile uint32_t FLSHCR2B2;
  volatile uint32_t RESERVED_90;
  volatile uint32_t FLSHCR4;
  volatile uint32_t RESERVED_98[2];
  volatile uint32_t IPCR0;
  volatile uint32_t IPCR1;
  volatile uint32_t RESERVED_A8[2];
  volatile uint32_t IPCMD;
  volatile uint32_t RESERVED_B4;
  volatile uint32_t IPRXFCR;
  volatile uint32_t IPTXFCR;
  volatile uint32_t DLLCRA;
  volatile uint32_t DLLCRB;
  volatile uint32_t RESERVED_C8[6];
  volatile uint32_t STS0;
  volatile uint32_t STS1;
  volatile uint32_t STS2;
  volatile uint32_t AHBSPNDSTS;
  volatile uint32_t IPRXFSTS;
  volatile uint32_t IPTXFSTS;
  volatile uint32_t RESERVED_F8[2];
  volatile uint32_t RFDR_0_;
  volatile uint32_t RFDR_1_;
  volatile uint32_t RFDR_2_;
  volatile uint32_t RFDR_3_;
  volatile uint32_t RFDR_4_;
  volatile uint32_t RFDR_5_;
  volatile uint32_t RFDR_6_;
  volatile uint32_t RFDR_7_;
  volatile uint32_t RFDR_8_;
  volatile uint32_t RFDR_9_;
  volatile uint32_t RFDR_10_;
  volatile uint32_t RFDR_11_;
  volatile uint32_t RFDR_12_;
  volatile uint32_t RFDR_13_;
  volatile uint32_t RFDR_14_;
  volatile uint32_t RFDR_15_;
  volatile uint32_t RFDR_16_;
  volatile uint32_t RFDR_17_;
  volatile uint32_t RFDR_18_;
  volatile uint32_t RFDR_19_;
  volatile uint32_t RFDR_20_;
  volatile uint32_t RFDR_21_;
  volatile uint32_t RFDR_22_;
  volatile uint32_t RFDR_23_;
  volatile uint32_t RFDR_24_;
  volatile uint32_t RFDR_25_;
  volatile uint32_t RFDR_26_;
  volatile uint32_t RFDR_27_;
  volatile uint32_t RFDR_28_;
  volatile uint32_t RFDR_29_;
  volatile uint32_t RFDR_30_;
  volatile uint32_t RFDR_31_;
  volatile uint32_t TFDR_0_;
  volatile uint32_t TFDR_1_;
  volatile uint32_t TFDR_2_;
  volatile uint32_t TFDR_3_;
  volatile uint32_t TFDR_4_;
  volatile uint32_t TFDR_5_;
  volatile uint32_t TFDR_6_;
  volatile uint32_t TFDR_7_;
  volatile uint32_t TFDR_8_;
  volatile uint32_t TFDR_9_;
  volatile uint32_t TFDR_10_;
  volatile uint32_t TFDR_11_;
  volatile uint32_t TFDR_12_;
  volatile uint32_t TFDR_13_;
  volatile uint32_t TFDR_14_;
  volatile uint32_t TFDR_15_;
  volatile uint32_t TFDR_16_;
  volatile uint32_t TFDR_17_;
  volatile uint32_t TFDR_18_;
  volatile uint32_t TFDR_19_;
  volatile uint32_t TFDR_20_;
  volatile uint32_t TFDR_21_;
  volatile uint32_t TFDR_22_;
  volatile uint32_t TFDR_23_;
  volatile uint32_t TFDR_24_;
  volatile uint32_t TFDR_25_;
  volatile uint32_t TFDR_26_;
  volatile uint32_t TFDR_27_;
  volatile uint32_t TFDR_28_;
  volatile uint32_t TFDR_29_;
  volatile uint32_t TFDR_30_;
  volatile uint32_t TFDR_31_;
  volatile uint32_t LUT_0_;
  volatile uint32_t LUT_1_;
  volatile uint32_t LUT_2_;
  volatile uint32_t LUT_3_;
  volatile uint32_t LUT_4_;
  volatile uint32_t LUT_5_;
  volatile uint32_t LUT_6_;
  volatile uint32_t LUT_7_;
  volatile uint32_t LUT_8_;
  volatile uint32_t LUT_9_;
  volatile uint32_t LUT_10_;
  volatile uint32_t LUT_11_;
  volatile uint32_t LUT_12_;
  volatile uint32_t LUT_13_;
  volatile uint32_t LUT_14_;
  volatile uint32_t LUT_15_;
  volatile uint32_t LUT_16_;
  volatile uint32_t LUT_17_;
  volatile uint32_t LUT_18_;
  volatile uint32_t LUT_19_;
  volatile uint32_t LUT_20_;
  volatile uint32_t LUT_21_;
  volatile uint32_t LUT_22_;
  volatile uint32_t LUT_23_;
  volatile uint32_t LUT_24_;
  volatile uint32_t LUT_25_;
  volatile uint32_t LUT_26_;
  volatile uint32_t LUT_27_;
  volatile uint32_t LUT_28_;
  volatile uint32_t LUT_29_;
  volatile uint32_t LUT_30_;
  volatile uint32_t LUT_31_;
  volatile uint32_t LUT_32_;
  volatile uint32_t LUT_33_;
  volatile uint32_t LUT_34_;
  volatile uint32_t LUT_35_;
  volatile uint32_t LUT_36_;
  volatile uint32_t LUT_37_;
  volatile uint32_t LUT_38_;
  volatile uint32_t LUT_39_;
  volatile uint32_t LUT_40_;
  volatile uint32_t LUT_41_;
  volatile uint32_t LUT_42_;
  volatile uint32_t LUT_43_;
  volatile uint32_t LUT_44_;
  volatile uint32_t LUT_45_;
  volatile uint32_t LUT_46_;
  volatile uint32_t LUT_47_;
  volatile uint32_t LUT_48_;
  volatile uint32_t LUT_49_;
  volatile uint32_t LUT_50_;
  volatile uint32_t LUT_51_;
  volatile uint32_t LUT_52_;
  volatile uint32_t LUT_53_;
  volatile uint32_t LUT_54_;
  volatile uint32_t LUT_55_;
  volatile uint32_t LUT_56_;
  volatile uint32_t LUT_57_;
  volatile uint32_t LUT_58_;
  volatile uint32_t LUT_59_;
  volatile uint32_t LUT_60_;
  volatile uint32_t LUT_61_;
  volatile uint32_t LUT_62_;
  volatile uint32_t LUT_63_;
} zl_flexspi_t;

#define ZL_FLEXSPI ((zl_flexspi_t *)0x402A8000u)
#define ZL_FLEXSPI2 ((zl_flexspi_t *)0x402A4000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CTRL_SET;
  volatile uint32_t CTRL_CLR;
  volatile uint32_t CTRL_TOG;
  volatile uint32_t STAT;
  volatile uint32_t STAT_SET;
  volatile uint32_t STAT_CLR;
  volatile uint32_t STAT_TOG;
  volatile uint32_t OUT_CTRL;
  volatile uint32_t OUT_CTRL_SET;
  volatile uint32_t OUT_CTRL_CLR;
  volatile uint32_t OUT_CTRL_TOG;
  volatile uint32_t OUT_BUF;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t OUT_BUF2;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t OUT_PITCH;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t OUT_LRC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t OUT_PS_ULC;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t OUT_PS_LRC;
  volatile uint32_t RESERVED_84[3];
  volatile uint32_t OUT_AS_ULC;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t OUT_AS_LRC;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t PS_CTRL;
  volatile uint32_t PS_CTRL_SET;
  volatile uint32_t PS_CTRL_CLR;
  volatile uint32_t PS_CTRL_TOG;
  volatile uint32_t PS_BUF;
  volatile uint32_t RESERVED_C4[3];
  volatile uint32_t PS_UBUF;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t PS_VBUF;
  volatile uint32_t RESERVED_E4[3];
  volatile uint32_t PS_PITCH;
  volatile uint32_t RESERVED_F4[3];
  volatile uint32_t PS_BACKGROUND;
  volatile uint32_t RESERVED_104[3];
  volatile uint32_t PS_SCALE;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t PS_OFFSET;
  volatile uint32_t RESERVED_124[3];
  volatile uint32_t PS_CLRKEYLOW;
  volatile uint32_t RESERVED_134[3];
  volatile uint32_t PS_CLRKEYHIGH;
  volatile uint32_t RESERVED_144[3];
  volatile uint32_t AS_CTRL;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t AS_BUF;
  volatile uint32_t RESERVED_164[3];
  volatile uint32_t AS_PITCH;
  volatile uint32_t RESERVED_174[3];
  volatile uint32_t AS_CLRKEYLOW;
  volatile uint32_t RESERVED_184[3];
  volatile uint32_t AS_CLRKEYHIGH;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t CSC1_COEF0;
  volatile uint32_t RESERVED_1A4[3];
  volatile uint32_t CSC1_COEF1;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t CSC1_COEF2;
  volatile uint32_t RESERVED_1C4[87];
  volatile uint32_t POWER;
  volatile uint32_t RESERVED_324[55];
  volatile uint32_t NEXT;
  volatile uint32_t RESERVED_404[15];
  volatile uint32_t PORTER_DUFF_CTRL;
} zl_pxp_t;

#define ZL_PXP ((zl_pxp_t *)0x402B4000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CTRL_SET;
  volatile uint32_t CTRL_CLR;
  volatile uint32_t CTRL_TOG;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL1_SET;
  volatile uint32_t CTRL1_CLR;
  volatile uint32_t CTRL1_TOG;
  volatile uint32_t CTRL2;
  volatile uint32_t CTRL2_SET;
  volatile uint32_t CTRL2_CLR;
  volatile uint32_t CTRL2_TOG;
  volatile uint32_t TRANSFER_COUNT;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CUR_BUF;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t NEXT_BUF;
  volatile uint32_t RESERVED_54[7];
  volatile uint32_t VDCTRL0;
  volatile uint32_t VDCTRL0_SET;
  volatile uint32_t VDCTRL0_CLR;
  volatile uint32_t VDCTRL0_TOG;
  volatile uint32_t VDCTRL1;
  volatile uint32_t RESERVED_84[3];
  volatile uint32_t VDCTRL2;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t VDCTRL3;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t VDCTRL4;
  volatile uint32_t RESERVED_B4[55];
  volatile uint32_t BM_ERROR_STAT;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t CRC_STAT;
  volatile uint32_t RESERVED_1A4[3];
  volatile uint32_t STAT;
  volatile uint32_t RESERVED_1B4[115];
  volatile uint32_t PIGEONCTRL0;
  volatile uint32_t PIGEONCTRL0_SET;
  volatile uint32_t PIGEONCTRL0_CLR;
  volatile uint32_t PIGEONCTRL0_TOG;
  volatile uint32_t PIGEONCTRL1;
  volatile uint32_t PIGEONCTRL1_SET;
  volatile uint32_t PIGEONCTRL1_CLR;
  volatile uint32_t PIGEONCTRL1_TOG;
  volatile uint32_t PIGEONCTRL2;
  volatile uint32_t PIGEONCTRL2_SET;
  volatile uint32_t PIGEONCTRL2_CLR;
  volatile uint32_t PIGEONCTRL2_TOG;
  volatile uint32_t RESERVED_3B0[276];
  volatile uint32_t PIGEON_0_0;
  volatile uint32_t RESERVED_804[3];
  volatile uint32_t PIGEON_0_1;
  volatile uint32_t RESERVED_814[3];
  volatile uint32_t PIGEON_0_2;
  volatile uint32_t RESERVED_824[7];
  volatile uint32_t PIGEON_1_0;
  volatile uint32_t RESERVED_844[3];
  volatile uint32_t PIGEON_1_1;
  volatile uint32_t RESERVED_854[3];
  volatile uint32_t PIGEON_1_2;
  volatile uint32_t RESERVED_864[7];
  volatile uint32_t PIGEON_2_0;
  volatile uint32_t RESERVED_884[3];
  volatile uint32_t PIGEON_2_1;
  volatile uint32_t RESERVED_894[3];
  volatile uint32_t PIGEON_2_2;
  volatile uint32_t RESERVED_8A4[7];
  volatile uint32_t PIGEON_3_0;
  volatile uint32_t RESERVED_8C4[3];
  volatile uint32_t PIGEON_3_1;
  volatile uint32_t RESERVED_8D4[3];
  volatile uint32_t PIGEON_3_2;
  volatile uint32_t RESERVED_8E4[7];
  volatile uint32_t PIGEON_4_0;
  volatile uint32_t RESERVED_904[3];
  volatile uint32_t PIGEON_4_1;
  volatile uint32_t RESERVED_914[3];
  volatile uint32_t PIGEON_4_2;
  volatile uint32_t RESERVED_924[7];
  volatile uint32_t PIGEON_5_0;
  volatile uint32_t RESERVED_944[3];
  volatile uint32_t PIGEON_5_1;
  volatile uint32_t RESERVED_954[3];
  volatile uint32_t PIGEON_5_2;
  volatile uint32_t RESERVED_964[7];
  volatile uint32_t PIGEON_6_0;
  volatile uint32_t RESERVED_984[3];
  volatile uint32_t PIGEON_6_1;
  volatile uint32_t RESERVED_994[3];
  volatile uint32_t PIGEON_6_2;
  volatile uint32_t RESERVED_9A4[7];
  volatile uint32_t PIGEON_7_0;
  volatile uint32_t RESERVED_9C4[3];
  volatile uint32_t PIGEON_7_1;
  volatile uint32_t RESERVED_9D4[3];
  volatile uint32_t PIGEON_7_2;
  volatile uint32_t RESERVED_9E4[7];
  volatile uint32_t PIGEON_8_0;
  volatile uint32_t RESERVED_A04[3];
  volatile uint32_t PIGEON_8_1;
  volatile uint32_t RESERVED_A14[3];
  volatile uint32_t PIGEON_8_2;
  volatile uint32_t RESERVED_A24[7];
  volatile uint32_t PIGEON_9_0;
  volatile uint32_t RESERVED_A44[3];
  volatile uint32_t PIGEON_9_1;
  volatile uint32_t RESERVED_A54[3];
  volatile uint32_t PIGEON_9_2;
  volatile uint32_t RESERVED_A64[7];
  volatile uint32_t PIGEON_10_0;
  volatile uint32_t RESERVED_A84[3];
  volatile uint32_t PIGEON_10_1;
  volatile uint32_t RESERVED_A94[3];
  volatile uint32_t PIGEON_10_2;
  volatile uint32_t RESERVED_AA4[7];
  volatile uint32_t PIGEON_11_0;
  volatile uint32_t RESERVED_AC4[3];
  volatile uint32_t PIGEON_11_1;
  volatile uint32_t RESERVED_AD4[3];
  volatile uint32_t PIGEON_11_2;
  volatile uint32_t RESERVED_AE4[7];
  volatile uint32_t LUT_CTRL;
  volatile uint32_t RESERVED_B04[3];
  volatile uint32_t LUT0_ADDR;
  volatile uint32_t RESERVED_B14[3];
  volatile uint32_t LUT0_DATA;
  volatile uint32_t RESERVED_B24[3];
  volatile uint32_t LUT1_ADDR;
  volatile uint32_t RESERVED_B34[3];
  volatile uint32_t LUT1_DATA;
} zl_lcdif_t;

#define ZL_LCDIF ((zl_lcdif_t *)0x402B8000u)
typedef struct {
  volatile uint32_t CSICR1;
  volatile uint32_t CSICR2;
  volatile uint32_t CSICR3;
  volatile uint32_t CSISTATFIFO;
  volatile uint32_t CSIRFIFO;
  volatile uint32_t CSIRXCNT;
  volatile uint32_t CSISR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CSIDMASA_STATFIFO;
  volatile uint32_t CSIDMATS_STATFIFO;
  volatile uint32_t CSIDMASA_FB1;
  volatile uint32_t CSIDMASA_FB2;
  volatile uint32_t CSIFBUF_PARA;
  volatile uint32_t CSIIMAG_PARA;
  volatile uint32_t RESERVED_38[4];
  volatile uint32_t CSICR18;
  volatile uint32_t CSICR19;
} zl_csi_t;

#define ZL_CSI ((zl_csi_t *)0x402BC000u)
typedef struct {
  volatile uint32_t DS_ADDR;
  volatile uint32_t BLK_ATT;
  volatile uint32_t CMD_ARG;
  volatile uint32_t CMD_XFR_TYP;
  volatile uint32_t CMD_RSP0;
  volatile uint32_t CMD_RSP1;
  volatile uint32_t CMD_RSP2;
  volatile uint32_t CMD_RSP3;
  volatile uint32_t DATA_BUFF_ACC_PORT;
  volatile uint32_t PRES_STATE;
  volatile uint32_t PROT_CTRL;
  volatile uint32_t SYS_CTRL;
  volatile uint32_t INT_STATUS;
  volatile uint32_t INT_STATUS_EN;
  volatile uint32_t INT_SIGNAL_EN;
  volatile uint32_t AUTOCMD12_ERR_STATUS;
  volatile uint32_t HOST_CTRL_CAP;
  volatile uint32_t WTMK_LVL;
  volatile uint32_t MIX_CTRL;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t FORCE_EVENT;
  volatile uint32_t ADMA_ERR_STATUS;
  volatile uint32_t ADMA_SYS_ADDR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t DLL_CTRL;
  volatile uint32_t DLL_STATUS;
  volatile uint32_t CLK_TUNE_CTRL_STATUS;
  volatile uint32_t RESERVED_6C[21];
  volatile uint32_t VEND_SPEC;
  volatile uint32_t MMC_BOOT;
  volatile uint32_t VEND_SPEC2;
  volatile uint32_t TUNING_CTRL;
} zl_usdhc1_t;

#define ZL_USDHC1 ((zl_usdhc1_t *)0x402C0000u)
#define ZL_USDHC2 ((zl_usdhc1_t *)0x402C4000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t EIR;
  volatile uint32_t EIMR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t RDAR;
  volatile uint32_t TDAR;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t ECR;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t MMFR;
  volatile uint32_t MSCR;
  volatile uint32_t RESERVED_48[7];
  volatile uint32_t MIBC;
  volatile uint32_t RESERVED_68[7];
  volatile uint32_t RCR;
  volatile uint32_t RESERVED_88[15];
  volatile uint32_t TCR;
  volatile uint32_t RESERVED_C8[7];
  volatile uint32_t PALR;
  volatile uint32_t PAUR;
  volatile uint32_t OPD;
  volatile uint32_t TXIC;
  volatile uint32_t RESERVED_F4[3];
  volatile uint32_t RXIC;
  volatile uint32_t RESERVED_104[5];
  volatile uint32_t IAUR;
  volatile uint32_t IALR;
  volatile uint32_t GAUR;
  volatile uint32_t GALR;
  volatile uint32_t RESERVED_128[7];
  volatile uint32_t TFWR;
  volatile uint32_t RESERVED_148[14];
  volatile uint32_t RDSR;
  volatile uint32_t TDSR;
  volatile uint32_t MRBR;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t RSFL;
  volatile uint32_t RSEM;
  volatile uint32_t RAEM;
  volatile uint32_t RAFL;
  volatile uint32_t TSEM;
  volatile uint32_t TAEM;
  volatile uint32_t TAFL;
  volatile uint32_t TIPG;
  volatile uint32_t FTRL;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t TACC;
  volatile uint32_t RACC;
  volatile uint32_t RESERVED_1C8[14];
  volatile uint32_t RMON_T_DROP;
  volatile uint32_t RMON_T_PACKETS;
  volatile uint32_t RMON_T_BC_PKT;
  volatile uint32_t RMON_T_MC_PKT;
  volatile uint32_t RMON_T_CRC_ALIGN;
  volatile uint32_t RMON_T_UNDERSIZE;
  volatile uint32_t RMON_T_OVERSIZE;
  volatile uint32_t RMON_T_FRAG;
  volatile uint32_t RMON_T_JAB;
  volatile uint32_t RMON_T_COL;
  volatile uint32_t RMON_T_P64;
  volatile uint32_t RMON_T_P65TO127;
  volatile uint32_t RMON_T_P128TO255;
  volatile uint32_t RMON_T_P256TO511;
  volatile uint32_t RMON_T_P512TO1023;
  volatile uint32_t RMON_T_P1024TO2047;
  volatile uint32_t RMON_T_P_GTE2048;
  volatile uint32_t RMON_T_OCTETS;
  volatile uint32_t IEEE_T_DROP;
  volatile uint32_t IEEE_T_FRAME_OK;
  volatile uint32_t IEEE_T_1COL;
  volatile uint32_t IEEE_T_MCOL;
  volatile uint32_t IEEE_T_DEF;
  volatile uint32_t IEEE_T_LCOL;
  volatile uint32_t IEEE_T_EXCOL;
  volatile uint32_t IEEE_T_MACERR;
  volatile uint32_t IEEE_T_CSERR;
  volatile uint32_t IEEE_T_SQE;
  volatile uint32_t IEEE_T_FDXFC;
  volatile uint32_t IEEE_T_OCTETS_OK;
  volatile uint32_t RESERVED_278[3];
  volatile uint32_t RMON_R_PACKETS;
  volatile uint32_t RMON_R_BC_PKT;
  volatile uint32_t RMON_R_MC_PKT;
  volatile uint32_t RMON_R_CRC_ALIGN;
  volatile uint32_t RMON_R_UNDERSIZE;
  volatile uint32_t RMON_R_OVERSIZE;
  volatile uint32_t RMON_R_FRAG;
  volatile uint32_t RMON_R_JAB;
  volatile uint32_t RMON_R_RESVD_0;
  volatile uint32_t RMON_R_P64;
  volatile uint32_t RMON_R_P65TO127;
  volatile uint32_t RMON_R_P128TO255;
  volatile uint32_t RMON_R_P256TO511;
  volatile uint32_t RMON_R_P512TO1023;
  volatile uint32_t RMON_R_P1024TO2047;
  volatile uint32_t RMON_R_P_GTE2048;
  volatile uint32_t RMON_R_OCTETS;
  volatile uint32_t IEEE_R_DROP;
  volatile uint32_t IEEE_R_FRAME_OK;
  volatile uint32_t IEEE_R_CRC;
  volatile uint32_t IEEE_R_ALIGN;
  volatile uint32_t IEEE_R_MACERR;
  volatile uint32_t IEEE_R_FDXFC;
  volatile uint32_t IEEE_R_OCTETS_OK;
  volatile uint32_t RESERVED_2E4[71];
  volatile uint32_t ATCR;
  volatile uint32_t ATVR;
  volatile uint32_t ATOFF;
  volatile uint32_t ATPER;
  volatile uint32_t ATCOR;
  volatile uint32_t ATINC;
  volatile uint32_t ATSTMP;
  volatile uint32_t RESERVED_41C[122];
  volatile uint32_t TGSR;
  volatile uint32_t TCSR0;
  volatile uint32_t TCCR0;
  volatile uint32_t TCSR1;
  volatile uint32_t TCCR1;
  volatile uint32_t TCSR2;
  volatile uint32_t TCCR2;
  volatile uint32_t TCSR3;
  volatile uint32_t TCCR3;
} zl_enet_t;

#define ZL_ENET ((zl_enet_t *)0x402D8000u)
#define ZL_ENET2 ((zl_enet_t *)0x402D4000u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t HWGENERAL;
  volatile uint32_t HWHOST;
  volatile uint32_t HWDEVICE;
  volatile uint32_t HWTXBUF;
  volatile uint32_t HWRXBUF;
  volatile uint32_t RESERVED_18[26];
  volatile uint32_t GPTIMER0LD;
  volatile uint32_t GPTIMER0CTRL;
  volatile uint32_t GPTIMER1LD;
  volatile uint32_t GPTIMER1CTRL;
  volatile uint32_t SBUSCFG;
  volatile uint32_t RESERVED_94[28];
  volatile uint32_t HCSPARAMS;
  volatile uint32_t HCCPARAMS;
  volatile uint32_t RESERVED_10C[6];
  volatile uint32_t DCCPARAMS;
  volatile uint32_t RESERVED_128[6];
  volatile uint32_t USBCMD;
  volatile uint32_t USBSTS;
  volatile uint32_t USBINTR;
  volatile uint32_t FRINDEX;
  volatile uint32_t RESERVED_150;
  union {
    volatile uint32_t DEVICEADDR;
    volatile uint32_t PERIODICLISTBASE;
  };
  union {
    volatile uint32_t ASYNCLISTADDR;
    volatile uint32_t ENDPTLISTADDR;
  };
  volatile uint32_t RESERVED_15C;
  volatile uint32_t BURSTSIZE;
  volatile uint32_t TXFILLTUNING;
  volatile uint32_t RESERVED_168[4];
  volatile uint32_t ENDPTNAK;
  volatile uint32_t ENDPTNAKEN;
  volatile uint32_t CONFIGFLAG;
  volatile uint32_t PORTSC1;
  volatile uint32_t RESERVED_188[7];
  volatile uint32_t OTGSC;
  volatile uint32_t USBMODE;
  volatile uint32_t ENDPTSETUPSTAT;
  volatile uint32_t ENDPTPRIME;
  volatile uint32_t ENDPTFLUSH;
  volatile uint32_t ENDPTSTAT;
  volatile uint32_t ENDPTCOMPLETE;
  volatile uint32_t ENDPTCTRL0;
  volatile uint32_t ENDPTCTRL1;
  volatile uint32_t ENDPTCTRL2;
  volatile uint32_t ENDPTCTRL3;
  volatile uint32_t ENDPTCTRL4;
  volatile uint32_t ENDPTCTRL5;
  volatile uint32_t ENDPTCTRL6;
  volatile uint32_t ENDPTCTRL7;
} zl_usb1_t;

/* USB1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CAPLENGTH@0x100(8 位)、HCIVERSION@0x102(16 位)、DCIVERSION@0x120(16 位)
 */
#define ZL_USB1 ((zl_usb1_t *)0x402E0000u)
#define ZL_USB2 ((zl_usb1_t *)0x402E0200u)
typedef struct {
  volatile uint32_t RESERVED_0[512];
  volatile uint32_t USB_OTG1_CTRL;
  volatile uint32_t RESERVED_804[5];
  volatile uint32_t USB_OTG1_PHY_CTRL_0;
} zl_usbnc1_t;

#define ZL_USBNC1 ((zl_usbnc1_t *)0x402E0000u)
#define ZL_USBNC2 ((zl_usbnc1_t *)0x402E0004u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t IOCR;
  volatile uint32_t BMCR0;
  volatile uint32_t BMCR1;
  volatile uint32_t BR0;
  volatile uint32_t BR1;
  volatile uint32_t BR2;
  volatile uint32_t BR3;
  volatile uint32_t BR4;
  volatile uint32_t BR5;
  volatile uint32_t BR6;
  volatile uint32_t BR7;
  volatile uint32_t BR8;
  volatile uint32_t DLLCR;
  volatile uint32_t INTEN;
  volatile uint32_t INTR;
  volatile uint32_t SDRAMCR0;
  volatile uint32_t SDRAMCR1;
  volatile uint32_t SDRAMCR2;
  volatile uint32_t SDRAMCR3;
  volatile uint32_t NANDCR0;
  volatile uint32_t NANDCR1;
  volatile uint32_t NANDCR2;
  volatile uint32_t NANDCR3;
  volatile uint32_t NORCR0;
  volatile uint32_t NORCR1;
  volatile uint32_t NORCR2;
  volatile uint32_t NORCR3;
  volatile uint32_t SRAMCR0;
  volatile uint32_t SRAMCR1;
  volatile uint32_t SRAMCR2;
  volatile uint32_t SRAMCR3;
  volatile uint32_t DBICR0;
  volatile uint32_t DBICR1;
  volatile uint32_t RESERVED_88[2];
  volatile uint32_t IPCR0;
  volatile uint32_t IPCR1;
  volatile uint32_t IPCR2;
  volatile uint32_t IPCMD;
  volatile uint32_t IPTXDAT;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t IPRXDAT;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t STS0;
  volatile uint32_t STS1;
  volatile uint32_t STS2;
  volatile uint32_t STS3;
  volatile uint32_t STS4;
  volatile uint32_t STS5;
  volatile uint32_t STS6;
  volatile uint32_t STS7;
  volatile uint32_t STS8;
  volatile uint32_t STS9;
  volatile uint32_t STS10;
  volatile uint32_t STS11;
  volatile uint32_t STS12;
  volatile uint32_t STS13;
  volatile uint32_t STS14;
  volatile uint32_t STS15;
} zl_semc_t;

#define ZL_SEMC ((zl_semc_t *)0x402F0000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CTRL_SET;
  volatile uint32_t CTRL_CLR;
  volatile uint32_t CTRL_TOG;
  volatile uint32_t STAT;
  volatile uint32_t STAT_SET;
  volatile uint32_t STAT_CLR;
  volatile uint32_t STAT_TOG;
  volatile uint32_t CHANNELCTRL;
  volatile uint32_t CHANNELCTRL_SET;
  volatile uint32_t CHANNELCTRL_CLR;
  volatile uint32_t CHANNELCTRL_TOG;
  volatile uint32_t CAPABILITY0;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CAPABILITY1;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t CONTEXT;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t KEY;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t KEYDATA;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t PACKET0;
  volatile uint32_t RESERVED_84[3];
  volatile uint32_t PACKET1;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t PACKET2;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t PACKET3;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t PACKET4;
  volatile uint32_t RESERVED_C4[3];
  volatile uint32_t PACKET5;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t PACKET6;
  volatile uint32_t RESERVED_E4[7];
  volatile uint32_t CH0CMDPTR;
  volatile uint32_t RESERVED_104[3];
  volatile uint32_t CH0SEMA;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t CH0STAT;
  volatile uint32_t CH0STAT_SET;
  volatile uint32_t CH0STAT_CLR;
  volatile uint32_t CH0STAT_TOG;
  volatile uint32_t CH0OPTS;
  volatile uint32_t CH0OPTS_SET;
  volatile uint32_t CH0OPTS_CLR;
  volatile uint32_t CH0OPTS_TOG;
  volatile uint32_t CH1CMDPTR;
  volatile uint32_t RESERVED_144[3];
  volatile uint32_t CH1SEMA;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t CH1STAT;
  volatile uint32_t CH1STAT_SET;
  volatile uint32_t CH1STAT_CLR;
  volatile uint32_t CH1STAT_TOG;
  volatile uint32_t CH1OPTS;
  volatile uint32_t CH1OPTS_SET;
  volatile uint32_t CH1OPTS_CLR;
  volatile uint32_t CH1OPTS_TOG;
  volatile uint32_t CH2CMDPTR;
  volatile uint32_t RESERVED_184[3];
  volatile uint32_t CH2SEMA;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t CH2STAT;
  volatile uint32_t CH2STAT_SET;
  volatile uint32_t CH2STAT_CLR;
  volatile uint32_t CH2STAT_TOG;
  volatile uint32_t CH2OPTS;
  volatile uint32_t CH2OPTS_SET;
  volatile uint32_t CH2OPTS_CLR;
  volatile uint32_t CH2OPTS_TOG;
  volatile uint32_t CH3CMDPTR;
  volatile uint32_t RESERVED_1C4[3];
  volatile uint32_t CH3SEMA;
  volatile uint32_t RESERVED_1D4[3];
  volatile uint32_t CH3STAT;
  volatile uint32_t CH3STAT_SET;
  volatile uint32_t CH3STAT_CLR;
  volatile uint32_t CH3STAT_TOG;
  volatile uint32_t CH3OPTS;
  volatile uint32_t CH3OPTS_SET;
  volatile uint32_t CH3OPTS_CLR;
  volatile uint32_t CH3OPTS_TOG;
  volatile uint32_t RESERVED_200[128];
  volatile uint32_t DBGSELECT;
  volatile uint32_t RESERVED_404[3];
  volatile uint32_t DBGDATA;
  volatile uint32_t RESERVED_414[3];
  volatile uint32_t PAGETABLE;
  volatile uint32_t RESERVED_424[3];
  volatile uint32_t VERSION;
} zl_dcp_t;

#define ZL_DCP ((zl_dcp_t *)0x402FC000u)
typedef struct {
  volatile uint32_t SCR;
  volatile uint32_t SRCD;
  volatile uint32_t SRPC;
  volatile uint32_t SIE;
  union {
    volatile uint32_t SIC;
    volatile uint32_t SIS;
  };
  volatile uint32_t SRL;
  volatile uint32_t SRR;
  volatile uint32_t SRCSH;
  volatile uint32_t SRCSL;
  volatile uint32_t SRU;
  volatile uint32_t SRQ;
  volatile uint32_t STL;
  volatile uint32_t STR;
  volatile uint32_t STCSCH;
  volatile uint32_t STCSCL;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t SRFM;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t STC;
} zl_spdif_t;

#define ZL_SPDIF ((zl_spdif_t *)0x40380000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t TCSR;
  volatile uint32_t TCR1;
  volatile uint32_t TCR2;
  volatile uint32_t TCR3;
  volatile uint32_t TCR4;
  volatile uint32_t TCR5;
  volatile uint32_t TDR_0_;
  volatile uint32_t TDR_1_;
  volatile uint32_t TDR_2_;
  volatile uint32_t TDR_3_;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t TFR_0_;
  volatile uint32_t TFR_1_;
  volatile uint32_t TFR_2_;
  volatile uint32_t TFR_3_;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t TMR;
  volatile uint32_t RESERVED_64[9];
  volatile uint32_t RCSR;
  volatile uint32_t RCR1;
  volatile uint32_t RCR2;
  volatile uint32_t RCR3;
  volatile uint32_t RCR4;
  volatile uint32_t RCR5;
  volatile uint32_t RDR_0_;
  volatile uint32_t RDR_1_;
  volatile uint32_t RDR_2_;
  volatile uint32_t RDR_3_;
  volatile uint32_t RESERVED_B0[4];
  volatile uint32_t RFR_0_;
  volatile uint32_t RFR_1_;
  volatile uint32_t RFR_2_;
  volatile uint32_t RFR_3_;
  volatile uint32_t RESERVED_D0[4];
  volatile uint32_t RMR;
} zl_sai1_t;

#define ZL_SAI1 ((zl_sai1_t *)0x40384000u)
#define ZL_SAI2 ((zl_sai1_t *)0x40388000u)
#define ZL_SAI3 ((zl_sai1_t *)0x4038C000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t DER;
  volatile uint32_t CFGR0;
  volatile uint32_t CFGR1;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t DMR0;
  volatile uint32_t DMR1;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t CCR;
  volatile uint32_t RESERVED_44[5];
  volatile uint32_t FCR;
  volatile uint32_t FSR;
  volatile uint32_t TCR;
  volatile uint32_t TDR;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t RSR;
  volatile uint32_t RDR;
} zl_lpspi1_t;

#define ZL_LPSPI1 ((zl_lpspi1_t *)0x40394000u)
#define ZL_LPSPI2 ((zl_lpspi1_t *)0x40398000u)
#define ZL_LPSPI3 ((zl_lpspi1_t *)0x4039C000u)
#define ZL_LPSPI4 ((zl_lpspi1_t *)0x403A0000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t DONE0_1_IRQ;
  volatile uint32_t DONE2_ERR_IRQ;
  volatile uint32_t DMA_CTRL;
  volatile uint32_t TRIG0_CTRL;
  volatile uint32_t TRIG0_COUNTER;
  volatile uint32_t TRIG0_CHAIN_1_0;
  volatile uint32_t TRIG0_CHAIN_3_2;
  volatile uint32_t TRIG0_CHAIN_5_4;
  volatile uint32_t TRIG0_CHAIN_7_6;
  volatile uint32_t TRIG0_RESULT_1_0;
  volatile uint32_t TRIG0_RESULT_3_2;
  volatile uint32_t TRIG0_RESULT_5_4;
  volatile uint32_t TRIG0_RESULT_7_6;
  volatile uint32_t TRIG1_CTRL;
  volatile uint32_t TRIG1_COUNTER;
  volatile uint32_t TRIG1_CHAIN_1_0;
  volatile uint32_t TRIG1_CHAIN_3_2;
  volatile uint32_t TRIG1_CHAIN_5_4;
  volatile uint32_t TRIG1_CHAIN_7_6;
  volatile uint32_t TRIG1_RESULT_1_0;
  volatile uint32_t TRIG1_RESULT_3_2;
  volatile uint32_t TRIG1_RESULT_5_4;
  volatile uint32_t TRIG1_RESULT_7_6;
  volatile uint32_t TRIG2_CTRL;
  volatile uint32_t TRIG2_COUNTER;
  volatile uint32_t TRIG2_CHAIN_1_0;
  volatile uint32_t TRIG2_CHAIN_3_2;
  volatile uint32_t TRIG2_CHAIN_5_4;
  volatile uint32_t TRIG2_CHAIN_7_6;
  volatile uint32_t TRIG2_RESULT_1_0;
  volatile uint32_t TRIG2_RESULT_3_2;
  volatile uint32_t TRIG2_RESULT_5_4;
  volatile uint32_t TRIG2_RESULT_7_6;
  volatile uint32_t TRIG3_CTRL;
  volatile uint32_t TRIG3_COUNTER;
  volatile uint32_t TRIG3_CHAIN_1_0;
  volatile uint32_t TRIG3_CHAIN_3_2;
  volatile uint32_t TRIG3_CHAIN_5_4;
  volatile uint32_t TRIG3_CHAIN_7_6;
  volatile uint32_t TRIG3_RESULT_1_0;
  volatile uint32_t TRIG3_RESULT_3_2;
  volatile uint32_t TRIG3_RESULT_5_4;
  volatile uint32_t TRIG3_RESULT_7_6;
  volatile uint32_t TRIG4_CTRL;
  volatile uint32_t TRIG4_COUNTER;
  volatile uint32_t TRIG4_CHAIN_1_0;
  volatile uint32_t TRIG4_CHAIN_3_2;
  volatile uint32_t TRIG4_CHAIN_5_4;
  volatile uint32_t TRIG4_CHAIN_7_6;
  volatile uint32_t TRIG4_RESULT_1_0;
  volatile uint32_t TRIG4_RESULT_3_2;
  volatile uint32_t TRIG4_RESULT_5_4;
  volatile uint32_t TRIG4_RESULT_7_6;
  volatile uint32_t TRIG5_CTRL;
  volatile uint32_t TRIG5_COUNTER;
  volatile uint32_t TRIG5_CHAIN_1_0;
  volatile uint32_t TRIG5_CHAIN_3_2;
  volatile uint32_t TRIG5_CHAIN_5_4;
  volatile uint32_t TRIG5_CHAIN_7_6;
  volatile uint32_t TRIG5_RESULT_1_0;
  volatile uint32_t TRIG5_RESULT_3_2;
  volatile uint32_t TRIG5_RESULT_5_4;
  volatile uint32_t TRIG5_RESULT_7_6;
  volatile uint32_t TRIG6_CTRL;
  volatile uint32_t TRIG6_COUNTER;
  volatile uint32_t TRIG6_CHAIN_1_0;
  volatile uint32_t TRIG6_CHAIN_3_2;
  volatile uint32_t TRIG6_CHAIN_5_4;
  volatile uint32_t TRIG6_CHAIN_7_6;
  volatile uint32_t TRIG6_RESULT_1_0;
  volatile uint32_t TRIG6_RESULT_3_2;
  volatile uint32_t TRIG6_RESULT_5_4;
  volatile uint32_t TRIG6_RESULT_7_6;
  volatile uint32_t TRIG7_CTRL;
  volatile uint32_t TRIG7_COUNTER;
  volatile uint32_t TRIG7_CHAIN_1_0;
  volatile uint32_t TRIG7_CHAIN_3_2;
  volatile uint32_t TRIG7_CHAIN_5_4;
  volatile uint32_t TRIG7_CHAIN_7_6;
  volatile uint32_t TRIG7_RESULT_1_0;
  volatile uint32_t TRIG7_RESULT_3_2;
  volatile uint32_t TRIG7_RESULT_5_4;
  volatile uint32_t TRIG7_RESULT_7_6;
} zl_adc_etc_t;

#define ZL_ADC_ETC ((zl_adc_etc_t *)0x403B0000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_aoi1_t;

/* AOI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BFCRT010@0x0(16 位)、BFCRT230@0x2(16 位)、BFCRT011@0x4(16 位)、BFCRT231@0x6(16 位)、BFCRT012@0x8(16 位)、BFCRT232@0xA(16 位)、BFCRT013@0xC(16 位)、BFCRT233@0xE(16 位)
 */
#define ZL_AOI1 ((zl_aoi1_t *)0x403B4000u)
#define ZL_AOI2 ((zl_aoi1_t *)0x403B8000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_xbara1_t;

/* XBARA1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SEL0@0x0(16 位)、SEL1@0x2(16 位)、SEL2@0x4(16 位)、SEL3@0x6(16 位)、SEL4@0x8(16 位)、SEL5@0xA(16 位)、SEL6@0xC(16 位)、SEL7@0xE(16 位)、SEL8@0x10(16 位)、SEL9@0x12(16 位)、SEL10@0x14(16 位)、SEL11@0x16(16 位)、SEL12@0x18(16 位)、SEL13@0x1A(16 位)、SEL14@0x1C(16 位)、SEL15@0x1E(16 位)、SEL16@0x20(16 位)、SEL17@0x22(16 位)、SEL18@0x24(16 位)、SEL19@0x26(16 位)、SEL20@0x28(16 位)、SEL21@0x2A(16 位)、SEL22@0x2C(16 位)、SEL23@0x2E(16 位)、SEL24@0x30(16 位)、SEL25@0x32(16 位)、SEL26@0x34(16 位)、SEL27@0x36(16 位)、SEL28@0x38(16 位)、SEL29@0x3A(16 位)、SEL30@0x3C(16 位)、SEL31@0x3E(16 位)、SEL32@0x40(16 位)、SEL33@0x42(16 位)、SEL34@0x44(16 位)、SEL35@0x46(16 位)、SEL36@0x48(16 位)、SEL37@0x4A(16 位)、SEL38@0x4C(16 位)、SEL39@0x4E(16 位)、SEL40@0x50(16 位)、SEL41@0x52(16 位)、SEL42@0x54(16 位)、SEL43@0x56(16 位)、SEL44@0x58(16 位)、SEL45@0x5A(16 位)、SEL46@0x5C(16 位)、SEL47@0x5E(16 位)、SEL48@0x60(16 位)、SEL49@0x62(16 位)、SEL50@0x64(16 位)、SEL51@0x66(16 位)、SEL52@0x68(16 位)、SEL53@0x6A(16 位)、SEL54@0x6C(16 位)、SEL55@0x6E(16 位)、SEL56@0x70(16 位)、SEL57@0x72(16 位)、SEL58@0x74(16 位)、SEL59@0x76(16 位)、SEL60@0x78(16 位)、SEL61@0x7A(16 位)、SEL62@0x7C(16 位)、SEL63@0x7E(16 位)、SEL64@0x80(16 位)、SEL65@0x82(16 位)、CTRL0@0x84(16 位)、CTRL1@0x86(16 位)
 */
#define ZL_XBARA1 ((zl_xbara1_t *)0x403BC000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_xbarb2_t;

/* XBARB2：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SEL0@0x0(16 位)、SEL1@0x2(16 位)、SEL2@0x4(16 位)、SEL3@0x6(16 位)、SEL4@0x8(16 位)、SEL5@0xA(16 位)、SEL6@0xC(16 位)、SEL7@0xE(16 位)
 */
#define ZL_XBARB2 ((zl_xbarb2_t *)0x403C0000u)
#define ZL_XBARB3 ((zl_xbarb2_t *)0x403C4000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_enc1_t;

/* ENC1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(16 位)、FILT@0x2(16 位)、WTR@0x4(16 位)、POSD@0x6(16 位)、POSDH@0x8(16 位)、REV@0xA(16 位)、REVH@0xC(16 位)、UPOS@0xE(16 位)、LPOS@0x10(16 位)、UPOSH@0x12(16 位)、LPOSH@0x14(16 位)、UINIT@0x16(16 位)、LINIT@0x18(16 位)、IMR@0x1A(16 位)、TST@0x1C(16 位)、CTRL2@0x1E(16 位)、UMOD@0x20(16 位)、LMOD@0x22(16 位)、UCOMP@0x24(16 位)、LCOMP@0x26(16 位)
 */
#define ZL_ENC1 ((zl_enc1_t *)0x403C8000u)
#define ZL_ENC2 ((zl_enc1_t *)0x403CC000u)
#define ZL_ENC3 ((zl_enc1_t *)0x403D0000u)
#define ZL_ENC4 ((zl_enc1_t *)0x403D4000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pwm1_t;

/* PWM1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SM0CNT@0x0(16 位)、SM0INIT@0x2(16 位)、SM0CTRL2@0x4(16 位)、SM0CTRL@0x6(16 位)、SM0VAL0@0xA(16 位)、SM0FRACVAL1@0xC(16 位)、SM0VAL1@0xE(16 位)、SM0FRACVAL2@0x10(16 位)、SM0VAL2@0x12(16 位)、SM0FRACVAL3@0x14(16 位)、SM0VAL3@0x16(16 位)、SM0FRACVAL4@0x18(16 位)、SM0VAL4@0x1A(16 位)、SM0FRACVAL5@0x1C(16 位)、SM0VAL5@0x1E(16 位)、SM0FRCTRL@0x20(16 位)、SM0OCTRL@0x22(16 位)、SM0STS@0x24(16 位)、SM0INTEN@0x26(16 位)、SM0DMAEN@0x28(16 位)、SM0TCTRL@0x2A(16 位)、SM0DISMAP0@0x2C(16 位)、SM0DISMAP1@0x2E(16 位)、SM0DTCNT0@0x30(16 位)、SM0DTCNT1@0x32(16 位)、SM0CAPTCTRLA@0x34(16 位)、SM0CAPTCOMPA@0x36(16 位)、SM0CAPTCTRLB@0x38(16 位)、SM0CAPTCOMPB@0x3A(16 位)、SM0CAPTCTRLX@0x3C(16 位)、SM0CAPTCOMPX@0x3E(16 位)、SM0CVAL0@0x40(16 位)、SM0CVAL0CYC@0x42(16 位)、SM0CVAL1@0x44(16 位)、SM0CVAL1CYC@0x46(16 位)、SM0CVAL2@0x48(16 位)、SM0CVAL2CYC@0x4A(16 位)、SM0CVAL3@0x4C(16 位)、SM0CVAL3CYC@0x4E(16 位)、SM0CVAL4@0x50(16 位)、SM0CVAL4CYC@0x52(16 位)、SM0CVAL5@0x54(16 位)、SM0CVAL5CYC@0x56(16 位)、SM1CNT@0x60(16 位)、SM1INIT@0x62(16 位)、SM1CTRL2@0x64(16 位)、SM1CTRL@0x66(16 位)、SM1VAL0@0x6A(16 位)、SM1FRACVAL1@0x6C(16 位)、SM1VAL1@0x6E(16 位)、SM1FRACVAL2@0x70(16 位)、SM1VAL2@0x72(16 位)、SM1FRACVAL3@0x74(16 位)、SM1VAL3@0x76(16 位)、SM1FRACVAL4@0x78(16 位)、SM1VAL4@0x7A(16 位)、SM1FRACVAL5@0x7C(16 位)、SM1VAL5@0x7E(16 位)、SM1FRCTRL@0x80(16 位)、SM1OCTRL@0x82(16 位)、SM1STS@0x84(16 位)、SM1INTEN@0x86(16 位)、SM1DMAEN@0x88(16 位)、SM1TCTRL@0x8A(16 位)、SM1DISMAP0@0x8C(16 位)、SM1DISMAP1@0x8E(16 位)、SM1DTCNT0@0x90(16 位)、SM1DTCNT1@0x92(16 位)、SM1CAPTCTRLA@0x94(16 位)、SM1CAPTCOMPA@0x96(16 位)、SM1CAPTCTRLB@0x98(16 位)、SM1CAPTCOMPB@0x9A(16 位)、SM1CAPTCTRLX@0x9C(16 位)、SM1CAPTCOMPX@0x9E(16 位)、SM1CVAL0@0xA0(16 位)、SM1CVAL0CYC@0xA2(16 位)、SM1CVAL1@0xA4(16 位)、SM1CVAL1CYC@0xA6(16 位)、SM1CVAL2@0xA8(16 位)、SM1CVAL2CYC@0xAA(16 位)、SM1CVAL3@0xAC(16 位)、SM1CVAL3CYC@0xAE(16 位)、SM1CVAL4@0xB0(16 位)、SM1CVAL4CYC@0xB2(16 位)、SM1CVAL5@0xB4(16 位)、SM1CVAL5CYC@0xB6(16 位)、SM2CNT@0xC0(16 位)、SM2INIT@0xC2(16 位)、SM2CTRL2@0xC4(16 位)、SM2CTRL@0xC6(16 位)、SM2VAL0@0xCA(16 位)、SM2FRACVAL1@0xCC(16 位)、SM2VAL1@0xCE(16 位)、SM2FRACVAL2@0xD0(16 位)、SM2VAL2@0xD2(16 位)、SM2FRACVAL3@0xD4(16 位)、SM2VAL3@0xD6(16 位)、SM2FRACVAL4@0xD8(16 位)、SM2VAL4@0xDA(16 位)、SM2FRACVAL5@0xDC(16 位)、SM2VAL5@0xDE(16 位)、SM2FRCTRL@0xE0(16 位)、SM2OCTRL@0xE2(16 位)、SM2STS@0xE4(16 位)、SM2INTEN@0xE6(16 位)、SM2DMAEN@0xE8(16 位)、SM2TCTRL@0xEA(16 位)、SM2DISMAP0@0xEC(16 位)、SM2DISMAP1@0xEE(16 位)、SM2DTCNT0@0xF0(16 位)、SM2DTCNT1@0xF2(16 位)、SM2CAPTCTRLA@0xF4(16 位)、SM2CAPTCOMPA@0xF6(16 位)、SM2CAPTCTRLB@0xF8(16 位)、SM2CAPTCOMPB@0xFA(16 位)、SM2CAPTCTRLX@0xFC(16 位)、SM2CAPTCOMPX@0xFE(16 位)、SM2CVAL0@0x100(16 位)、SM2CVAL0CYC@0x102(16 位)、SM2CVAL1@0x104(16 位)、SM2CVAL1CYC@0x106(16 位)、SM2CVAL2@0x108(16 位)、SM2CVAL2CYC@0x10A(16 位)、SM2CVAL3@0x10C(16 位)、SM2CVAL3CYC@0x10E(16 位)、SM2CVAL4@0x110(16 位)、SM2CVAL4CYC@0x112(16 位)、SM2CVAL5@0x114(16 位)、SM2CVAL5CYC@0x116(16 位)、SM3CNT@0x120(16 位)、SM3INIT@0x122(16 位)、SM3CTRL2@0x124(16 位)、SM3CTRL@0x126(16 位)、SM3VAL0@0x12A(16 位)、SM3FRACVAL1@0x12C(16 位)、SM3VAL1@0x12E(16 位)、SM3FRACVAL2@0x130(16 位)、SM3VAL2@0x132(16 位)、SM3FRACVAL3@0x134(16 位)、SM3VAL3@0x136(16 位)、SM3FRACVAL4@0x138(16 位)、SM3VAL4@0x13A(16 位)、SM3FRACVAL5@0x13C(16 位)、SM3VAL5@0x13E(16 位)、SM3FRCTRL@0x140(16 位)、SM3OCTRL@0x142(16 位)、SM3STS@0x144(16 位)、SM3INTEN@0x146(16 位)、SM3DMAEN@0x148(16 位)、SM3TCTRL@0x14A(16 位)、SM3DISMAP0@0x14C(16 位)、SM3DISMAP1@0x14E(16 位)、SM3DTCNT0@0x150(16 位)、SM3DTCNT1@0x152(16 位)、SM3CAPTCTRLA@0x154(16 位)、SM3CAPTCOMPA@0x156(16 位)、SM3CAPTCTRLB@0x158(16 位)、SM3CAPTCOMPB@0x15A(16 位)、SM3CAPTCTRLX@0x15C(16 位)、SM3CAPTCOMPX@0x15E(16 位)、SM3CVAL0@0x160(16 位)、SM3CVAL0CYC@0x162(16 位)、SM3CVAL1@0x164(16 位)、SM3CVAL1CYC@0x166(16 位)、SM3CVAL2@0x168(16 位)、SM3CVAL2CYC@0x16A(16 位)、SM3CVAL3@0x16C(16 位)、SM3CVAL3CYC@0x16E(16 位)、SM3CVAL4@0x170(16 位)、SM3CVAL4CYC@0x172(16 位)、SM3CVAL5@0x174(16 位)、SM3CVAL5CYC@0x176(16 位)、OUTEN@0x180(16 位)、MASK@0x182(16 位)、SWCOUT@0x184(16 位)、DTSRCSEL@0x186(16 位)、MCTRL@0x188(16 位)、MCTRL2@0x18A(16 位)、FCTRL0@0x18C(16 位)、FSTS0@0x18E(16 位)、FFILT0@0x190(16 位)、FTST0@0x192(16 位)、FCTRL20@0x194(16 位)
 */
#define ZL_PWM1 ((zl_pwm1_t *)0x403DC000u)
#define ZL_PWM2 ((zl_pwm1_t *)0x403E0000u)
#define ZL_PWM3 ((zl_pwm1_t *)0x403E4000u)
#define ZL_PWM4 ((zl_pwm1_t *)0x403E8000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t ADDR_OFFSET0;
  volatile uint32_t ADDR_OFFSET1;
  volatile uint32_t AES_KEY0_W0;
  volatile uint32_t AES_KEY0_W1;
  volatile uint32_t AES_KEY0_W2;
  volatile uint32_t AES_KEY0_W3;
  volatile uint32_t STATUS;
  volatile uint32_t CTR_NONCE0_W0;
  volatile uint32_t CTR_NONCE0_W1;
  volatile uint32_t CTR_NONCE0_W2;
  volatile uint32_t CTR_NONCE0_W3;
  volatile uint32_t CTR_NONCE1_W0;
  volatile uint32_t CTR_NONCE1_W1;
  volatile uint32_t CTR_NONCE1_W2;
  volatile uint32_t CTR_NONCE1_W3;
  volatile uint32_t REGION1_TOP;
  volatile uint32_t REGION1_BOT;
} zl_bee_t;

#define ZL_BEE ((zl_bee_t *)0x403EC000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t MCR;
  volatile uint32_t MSR;
  volatile uint32_t MIER;
  volatile uint32_t MDER;
  volatile uint32_t MCFGR0;
  volatile uint32_t MCFGR1;
  volatile uint32_t MCFGR2;
  volatile uint32_t MCFGR3;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t MDMR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t MCCR0;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t MCCR1;
  volatile uint32_t RESERVED_54;
  volatile uint32_t MFCR;
  volatile uint32_t MFSR;
  volatile uint32_t MTDR;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t MRDR;
  volatile uint32_t RESERVED_74[39];
  volatile uint32_t SCR;
  volatile uint32_t SSR;
  volatile uint32_t SIER;
  volatile uint32_t SDER;
  volatile uint32_t RESERVED_120;
  volatile uint32_t SCFGR1;
  volatile uint32_t SCFGR2;
  volatile uint32_t RESERVED_12C[5];
  volatile uint32_t SAMR;
  volatile uint32_t RESERVED_144[3];
  volatile uint32_t SASR;
  volatile uint32_t STAR;
  volatile uint32_t RESERVED_158[2];
  volatile uint32_t STDR;
  volatile uint32_t RESERVED_164[3];
  volatile uint32_t SRDR;
} zl_lpi2c1_t;

#define ZL_LPI2C1 ((zl_lpi2c1_t *)0x403F0000u)
#define ZL_LPI2C2 ((zl_lpi2c1_t *)0x403F4000u)
#define ZL_LPI2C3 ((zl_lpi2c1_t *)0x403F8000u)
#define ZL_LPI2C4 ((zl_lpi2c1_t *)0x403FC000u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t ACTLR;
  volatile uint32_t RESERVED_C[829];
  volatile uint32_t CPUID;
  volatile uint32_t ICSR;
  volatile uint32_t VTOR;
  volatile uint32_t AIRCR;
  volatile uint32_t SCR;
  volatile uint32_t CCR;
  volatile uint32_t SHPR1;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
  volatile uint32_t SHCSR;
  volatile uint32_t CFSR;
  volatile uint32_t HFSR;
  volatile uint32_t DFSR;
  volatile uint32_t MMFAR;
  volatile uint32_t BFAR;
  volatile uint32_t RESERVED_D3C;
  volatile uint32_t ID_PFR0;
  volatile uint32_t ID_PFR1;
  volatile uint32_t ID_DFR0;
  volatile uint32_t ID_AFR0;
  volatile uint32_t ID_MMFR0;
  volatile uint32_t ID_MMFR1;
  volatile uint32_t ID_MMFR2;
  volatile uint32_t ID_MMFR3;
  volatile uint32_t ID_ISAR0;
  volatile uint32_t ID_ISAR1;
  volatile uint32_t ID_ISAR2;
  volatile uint32_t ID_ISAR3;
  volatile uint32_t ID_ISAR4;
  volatile uint32_t RESERVED_D74;
  volatile uint32_t CLIDR;
  volatile uint32_t CTR;
  volatile uint32_t CCSIDR;
  volatile uint32_t CSSELR;
  volatile uint32_t CPACR;
  volatile uint32_t RESERVED_D8C[93];
  volatile uint32_t STIR;
  volatile uint32_t RESERVED_F04[19];
  volatile uint32_t ICIALLU;
  volatile uint32_t RESERVED_F54;
  volatile uint32_t ICIMVAU;
  volatile uint32_t DCIMVAC;
  volatile uint32_t DCISW;
  volatile uint32_t DCCMVAU;
  volatile uint32_t DCCMVAC;
  volatile uint32_t DCCSW;
  volatile uint32_t DCCIMVAC;
  volatile uint32_t DCCISW;
  volatile uint32_t RESERVED_F78[6];
  volatile uint32_t CM7_ITCMCR;
  volatile uint32_t CM7_DTCMCR;
  volatile uint32_t CM7_AHBPCR;
  volatile uint32_t CM7_CACR;
  volatile uint32_t CM7_AHBSCR;
  volatile uint32_t RESERVED_FA4;
  volatile uint32_t CM7_ABFSR;
} zl_systemcontrol_t;

#define ZL_SystemControl ((zl_systemcontrol_t *)0xE000E000u)
typedef struct {
  volatile uint32_t NVICISER0;
  volatile uint32_t NVICISER1;
  volatile uint32_t NVICISER2;
  volatile uint32_t NVICISER3;
  volatile uint32_t NVICISER4;
  volatile uint32_t RESERVED_14[27];
  volatile uint32_t NVICICER0;
  volatile uint32_t NVICICER1;
  volatile uint32_t NVICICER2;
  volatile uint32_t NVICICER3;
  volatile uint32_t NVICICER4;
  volatile uint32_t RESERVED_94[27];
  volatile uint32_t NVICISPR0;
  volatile uint32_t NVICISPR1;
  volatile uint32_t NVICISPR2;
  volatile uint32_t NVICISPR3;
  volatile uint32_t NVICISPR4;
  volatile uint32_t RESERVED_114[27];
  volatile uint32_t NVICICPR0;
  volatile uint32_t NVICICPR1;
  volatile uint32_t NVICICPR2;
  volatile uint32_t NVICICPR3;
  volatile uint32_t NVICICPR4;
  volatile uint32_t RESERVED_194[27];
  volatile uint32_t NVICIABR0;
  volatile uint32_t NVICIABR1;
  volatile uint32_t NVICIABR2;
  volatile uint32_t NVICIABR3;
  volatile uint32_t NVICIABR4;
  volatile uint32_t RESERVED_214[763];
  volatile uint32_t NVICSTIR;
} zl_nvic_t;

/* NVIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   NVICIP0@0x300(8 位)、NVICIP1@0x301(8 位)、NVICIP2@0x302(8 位)、NVICIP3@0x303(8 位)、NVICIP4@0x304(8 位)、NVICIP5@0x305(8 位)、NVICIP6@0x306(8 位)、NVICIP7@0x307(8 位)、NVICIP8@0x308(8 位)、NVICIP9@0x309(8 位)、NVICIP10@0x30A(8 位)、NVICIP11@0x30B(8 位)、NVICIP12@0x30C(8 位)、NVICIP13@0x30D(8 位)、NVICIP14@0x30E(8 位)、NVICIP15@0x30F(8 位)、NVICIP16@0x310(8 位)、NVICIP17@0x311(8 位)、NVICIP18@0x312(8 位)、NVICIP19@0x313(8 位)、NVICIP20@0x314(8 位)、NVICIP21@0x315(8 位)、NVICIP22@0x316(8 位)、NVICIP23@0x317(8 位)、NVICIP24@0x318(8 位)、NVICIP25@0x319(8 位)、NVICIP26@0x31A(8 位)、NVICIP27@0x31B(8 位)、NVICIP28@0x31C(8 位)、NVICIP29@0x31D(8 位)、NVICIP30@0x31E(8 位)、NVICIP31@0x31F(8 位)、NVICIP32@0x320(8 位)、NVICIP33@0x321(8 位)、NVICIP34@0x322(8 位)、NVICIP35@0x323(8 位)、NVICIP36@0x324(8 位)、NVICIP37@0x325(8 位)、NVICIP38@0x326(8 位)、NVICIP39@0x327(8 位)、NVICIP40@0x328(8 位)、NVICIP41@0x329(8 位)、NVICIP42@0x32A(8 位)、NVICIP43@0x32B(8 位)、NVICIP44@0x32C(8 位)、NVICIP45@0x32D(8 位)、NVICIP46@0x32E(8 位)、NVICIP47@0x32F(8 位)、NVICIP48@0x330(8 位)、NVICIP49@0x331(8 位)、NVICIP50@0x332(8 位)、NVICIP51@0x333(8 位)、NVICIP52@0x334(8 位)、NVICIP53@0x335(8 位)、NVICIP54@0x336(8 位)、NVICIP55@0x337(8 位)、NVICIP56@0x338(8 位)、NVICIP57@0x339(8 位)、NVICIP58@0x33A(8 位)、NVICIP59@0x33B(8 位)、NVICIP60@0x33C(8 位)、NVICIP61@0x33D(8 位)、NVICIP62@0x33E(8 位)、NVICIP63@0x33F(8 位)、NVICIP64@0x340(8 位)、NVICIP65@0x341(8 位)、NVICIP66@0x342(8 位)、NVICIP67@0x343(8 位)、NVICIP68@0x344(8 位)、NVICIP69@0x345(8 位)、NVICIP70@0x346(8 位)、NVICIP71@0x347(8 位)、NVICIP72@0x348(8 位)、NVICIP73@0x349(8 位)、NVICIP74@0x34A(8 位)、NVICIP75@0x34B(8 位)、NVICIP76@0x34C(8 位)、NVICIP77@0x34D(8 位)、NVICIP78@0x34E(8 位)、NVICIP79@0x34F(8 位)、NVICIP80@0x350(8 位)、NVICIP81@0x351(8 位)、NVICIP82@0x352(8 位)、NVICIP83@0x353(8 位)、NVICIP84@0x354(8 位)、NVICIP85@0x355(8 位)、NVICIP86@0x356(8 位)、NVICIP87@0x357(8 位)、NVICIP88@0x358(8 位)、NVICIP89@0x359(8 位)、NVICIP90@0x35A(8 位)、NVICIP91@0x35B(8 位)、NVICIP92@0x35C(8 位)、NVICIP93@0x35D(8 位)、NVICIP94@0x35E(8 位)、NVICIP95@0x35F(8 位)、NVICIP96@0x360(8 位)、NVICIP97@0x361(8 位)、NVICIP98@0x362(8 位)、NVICIP99@0x363(8 位)、NVICIP100@0x364(8 位)、NVICIP101@0x365(8 位)、NVICIP102@0x366(8 位)、NVICIP103@0x367(8 位)、NVICIP104@0x368(8 位)、NVICIP105@0x369(8 位)、NVICIP106@0x36A(8 位)、NVICIP107@0x36B(8 位)、NVICIP108@0x36C(8 位)、NVICIP109@0x36D(8 位)、NVICIP110@0x36E(8 位)、NVICIP111@0x36F(8 位)、NVICIP112@0x370(8 位)、NVICIP113@0x371(8 位)、NVICIP114@0x372(8 位)、NVICIP115@0x373(8 位)、NVICIP116@0x374(8 位)、NVICIP117@0x375(8 位)、NVICIP118@0x376(8 位)、NVICIP119@0x377(8 位)、NVICIP120@0x378(8 位)、NVICIP121@0x379(8 位)、NVICIP122@0x37A(8 位)、NVICIP123@0x37B(8 位)、NVICIP124@0x37C(8 位)、NVICIP125@0x37D(8 位)、NVICIP126@0x37E(8 位)、NVICIP127@0x37F(8 位)、NVICIP128@0x380(8 位)、NVICIP129@0x381(8 位)、NVICIP130@0x382(8 位)、NVICIP131@0x383(8 位)、NVICIP132@0x384(8 位)、NVICIP133@0x385(8 位)、NVICIP134@0x386(8 位)、NVICIP135@0x387(8 位)、NVICIP136@0x388(8 位)、NVICIP137@0x389(8 位)、NVICIP138@0x38A(8 位)、NVICIP139@0x38B(8 位)、NVICIP140@0x38C(8 位)、NVICIP141@0x38D(8 位)、NVICIP142@0x38E(8 位)、NVICIP143@0x38F(8 位)、NVICIP144@0x390(8 位)、NVICIP145@0x391(8 位)、NVICIP146@0x392(8 位)、NVICIP147@0x393(8 位)、NVICIP148@0x394(8 位)、NVICIP149@0x395(8 位)、NVICIP150@0x396(8 位)、NVICIP151@0x397(8 位)、NVICIP152@0x398(8 位)、NVICIP153@0x399(8 位)、NVICIP154@0x39A(8 位)、NVICIP155@0x39B(8 位)、NVICIP156@0x39C(8 位)、NVICIP157@0x39D(8 位)
 */
#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)

#endif /* ZL_CHIP_REGISTERS_H */
