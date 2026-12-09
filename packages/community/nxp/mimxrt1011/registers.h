/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MIMXRT1011（CPU CM7，优先级位宽 4） */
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
} zl_adc_etc_t;

#define ZL_ADC_ETC ((zl_adc_etc_t *)0x40088000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_aoi_t;

/* AOI：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BFCRT010@0x0(16 位)、BFCRT230@0x2(16 位)、BFCRT011@0x4(16 位)、BFCRT231@0x6(16 位)、BFCRT012@0x8(16 位)、BFCRT232@0xA(16 位)、BFCRT013@0xC(16 位)、BFCRT233@0xE(16 位)
 */
#define ZL_AOI ((zl_aoi_t *)0x40094000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_xbara_t;

/* XBARA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SEL0@0x0(16 位)、SEL1@0x2(16 位)、SEL2@0x4(16 位)、SEL3@0x6(16 位)、SEL4@0x8(16 位)、SEL5@0xA(16 位)、SEL6@0xC(16 位)、SEL7@0xE(16 位)、SEL8@0x10(16 位)、SEL9@0x12(16 位)、SEL10@0x14(16 位)、SEL11@0x16(16 位)、SEL12@0x18(16 位)、SEL13@0x1A(16 位)、SEL14@0x1C(16 位)、SEL15@0x1E(16 位)、SEL16@0x20(16 位)、SEL17@0x22(16 位)、SEL18@0x24(16 位)、SEL19@0x26(16 位)、SEL20@0x28(16 位)、SEL21@0x2A(16 位)、SEL22@0x2C(16 位)、SEL23@0x2E(16 位)、SEL24@0x30(16 位)、SEL25@0x32(16 位)、SEL26@0x34(16 位)、SEL27@0x36(16 位)、SEL28@0x38(16 位)、SEL29@0x3A(16 位)、SEL30@0x3C(16 位)、SEL31@0x3E(16 位)、SEL32@0x40(16 位)、SEL33@0x42(16 位)、SEL34@0x44(16 位)、SEL35@0x46(16 位)、SEL36@0x48(16 位)、SEL37@0x4A(16 位)、SEL38@0x4C(16 位)、SEL39@0x4E(16 位)、SEL40@0x50(16 位)、SEL41@0x52(16 位)、SEL42@0x54(16 位)、SEL43@0x56(16 位)、SEL44@0x58(16 位)、SEL45@0x5A(16 位)、SEL46@0x5C(16 位)、SEL47@0x5E(16 位)、SEL48@0x60(16 位)、SEL49@0x62(16 位)、SEL50@0x64(16 位)、SEL51@0x66(16 位)、SEL52@0x68(16 位)、SEL53@0x6A(16 位)、SEL54@0x6C(16 位)、SEL55@0x6E(16 位)、SEL56@0x70(16 位)、SEL57@0x72(16 位)、SEL58@0x74(16 位)、SEL59@0x76(16 位)、SEL60@0x78(16 位)、SEL61@0x7A(16 位)、SEL62@0x7C(16 位)、SEL63@0x7E(16 位)、SEL64@0x80(16 位)、SEL65@0x82(16 位)、CTRL0@0x84(16 位)、CTRL1@0x86(16 位)
 */
#define ZL_XBARA ((zl_xbara_t *)0x40098000u)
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

#define ZL_FLEXSPI ((zl_flexspi_t *)0x400A0000u)
typedef struct {
  volatile uint32_t RESERVED_0[768];
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t RESERVED_C08[62];
  volatile uint32_t CTX_0_CTX_KEY0;
  volatile uint32_t CTX_0_CTX_KEY1;
  volatile uint32_t CTX_0_CTX_KEY2;
  volatile uint32_t CTX_0_CTX_KEY3;
  volatile uint32_t CTX_0_CTX_CTR0;
  volatile uint32_t CTX_0_CTX_CTR1;
  volatile uint32_t CTX_0_CTX_RGD_W0;
  volatile uint32_t CTX_0_CTX_RGD_W1;
  volatile uint32_t RESERVED_D20[8];
  volatile uint32_t CTX_1_CTX_KEY0;
  volatile uint32_t CTX_1_CTX_KEY1;
  volatile uint32_t CTX_1_CTX_KEY2;
  volatile uint32_t CTX_1_CTX_KEY3;
  volatile uint32_t CTX_1_CTX_CTR0;
  volatile uint32_t CTX_1_CTX_CTR1;
  volatile uint32_t CTX_1_CTX_RGD_W0;
  volatile uint32_t CTX_1_CTX_RGD_W1;
  volatile uint32_t RESERVED_D60[8];
  volatile uint32_t CTX_2_CTX_KEY0;
  volatile uint32_t CTX_2_CTX_KEY1;
  volatile uint32_t CTX_2_CTX_KEY2;
  volatile uint32_t CTX_2_CTX_KEY3;
  volatile uint32_t CTX_2_CTX_CTR0;
  volatile uint32_t CTX_2_CTX_CTR1;
  volatile uint32_t CTX_2_CTX_RGD_W0;
  volatile uint32_t CTX_2_CTX_RGD_W1;
  volatile uint32_t RESERVED_DA0[8];
  volatile uint32_t CTX_3_CTX_KEY0;
  volatile uint32_t CTX_3_CTX_KEY1;
  volatile uint32_t CTX_3_CTX_KEY2;
  volatile uint32_t CTX_3_CTX_KEY3;
  volatile uint32_t CTX_3_CTX_CTR0;
  volatile uint32_t CTX_3_CTX_CTR1;
  volatile uint32_t CTX_3_CTX_RGD_W0;
  volatile uint32_t CTX_3_CTX_RGD_W1;
} zl_otfad_t;

#define ZL_OTFAD ((zl_otfad_t *)0x400A0000u)
typedef struct {
  volatile uint32_t GPR0;
  volatile uint32_t GPR1;
  volatile uint32_t GPR2;
  volatile uint32_t GPR3;
} zl_iomuxc_snvs_gpr_t;

#define ZL_IOMUXC_SNVS_GPR ((zl_iomuxc_snvs_gpr_t *)0x400A4000u)
typedef struct {
  volatile uint32_t SW_MUX_CTL_PAD_PMIC_ON_REQ;
  volatile uint32_t SW_PAD_CTL_PAD_TEST_MODE;
  volatile uint32_t SW_PAD_CTL_PAD_POR_B;
  volatile uint32_t SW_PAD_CTL_PAD_ONOFF;
  volatile uint32_t SW_PAD_CTL_PAD_PMIC_ON_REQ;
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
} zl_iomuxc_gpr_t;

#define ZL_IOMUXC_GPR ((zl_iomuxc_gpr_t *)0x400AC000u)
typedef struct {
  volatile uint32_t TCM_CTRL;
  volatile uint32_t OCRAM_MAGIC_ADDR;
  volatile uint32_t DTCM_MAGIC_ADDR;
  volatile uint32_t ITCM_MAGIC_ADDR;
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
  volatile uint32_t RESERVED_110[698];
  volatile uint32_t HPVIDR1;
  volatile uint32_t HPVIDR2;
} zl_snvs_t;

#define ZL_SNVS ((zl_snvs_t *)0x400D4000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t PLL_USB1;
  volatile uint32_t PLL_USB1_SET;
  volatile uint32_t PLL_USB1_CLR;
  volatile uint32_t PLL_USB1_TOG;
  volatile uint32_t RESERVED_20[4];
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
  volatile uint32_t RESERVED_94[19];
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
  volatile uint32_t RESERVED_200[24];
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
} zl_usbphy_t;

#define ZL_USBPHY ((zl_usbphy_t *)0x400D9000u)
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
} zl_usb_t;

/* USB：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CAPLENGTH@0x100(8 位)、HCIVERSION@0x102(16 位)、DCIVERSION@0x120(16 位)
 */
#define ZL_USB ((zl_usb_t *)0x400E4000u)
typedef struct {
  volatile uint32_t RESERVED_0[512];
  volatile uint32_t USB_OTG1_CTRL;
  volatile uint32_t RESERVED_804[5];
  volatile uint32_t USB_OTG1_PHY_CTRL_0;
} zl_usbnc_t;

#define ZL_USBNC ((zl_usbnc_t *)0x400E4000u)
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
} zl_dma0_t;

/* DMA0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CEEI@0x18(8 位)、SEEI@0x19(8 位)、CERQ@0x1A(8 位)、SERQ@0x1B(8 位)、CDNE@0x1C(8 位)、SSRT@0x1D(8 位)、CERR@0x1E(8 位)、CINT@0x1F(8 位)、DCHPRI3@0x100(8 位)、DCHPRI2@0x101(8 位)、DCHPRI1@0x102(8 位)、DCHPRI0@0x103(8 位)、DCHPRI7@0x104(8 位)、DCHPRI6@0x105(8 位)、DCHPRI5@0x106(8 位)、DCHPRI4@0x107(8 位)、DCHPRI11@0x108(8 位)、DCHPRI10@0x109(8 位)、DCHPRI9@0x10A(8 位)、DCHPRI8@0x10B(8 位)、DCHPRI15@0x10C(8 位)、DCHPRI14@0x10D(8 位)、DCHPRI13@0x10E(8 位)、DCHPRI12@0x10F(8 位)、TCD0_SOFF@0x1004(16 位)、TCD0_ATTR@0x1006(16 位)、TCD0_DOFF@0x1014(16 位)、TCD0_CITER_ELINKNO@0x1016(16 位)、TCD0_CITER_ELINKYES@0x1016(16 位)、TCD0_CSR@0x101C(16 位)、TCD0_BITER_ELINKNO@0x101E(16 位)、TCD0_BITER_ELINKYES@0x101E(16 位)、TCD1_SOFF@0x1024(16 位)、TCD1_ATTR@0x1026(16 位)、TCD1_DOFF@0x1034(16 位)、TCD1_CITER_ELINKNO@0x1036(16 位)、TCD1_CITER_ELINKYES@0x1036(16 位)、TCD1_CSR@0x103C(16 位)、TCD1_BITER_ELINKNO@0x103E(16 位)、TCD1_BITER_ELINKYES@0x103E(16 位)、TCD2_SOFF@0x1044(16 位)、TCD2_ATTR@0x1046(16 位)、TCD2_DOFF@0x1054(16 位)、TCD2_CITER_ELINKNO@0x1056(16 位)、TCD2_CITER_ELINKYES@0x1056(16 位)、TCD2_CSR@0x105C(16 位)、TCD2_BITER_ELINKNO@0x105E(16 位)、TCD2_BITER_ELINKYES@0x105E(16 位)、TCD3_SOFF@0x1064(16 位)、TCD3_ATTR@0x1066(16 位)、TCD3_DOFF@0x1074(16 位)、TCD3_CITER_ELINKNO@0x1076(16 位)、TCD3_CITER_ELINKYES@0x1076(16 位)、TCD3_CSR@0x107C(16 位)、TCD3_BITER_ELINKNO@0x107E(16 位)、TCD3_BITER_ELINKYES@0x107E(16 位)、TCD4_SOFF@0x1084(16 位)、TCD4_ATTR@0x1086(16 位)、TCD4_DOFF@0x1094(16 位)、TCD4_CITER_ELINKNO@0x1096(16 位)、TCD4_CITER_ELINKYES@0x1096(16 位)、TCD4_CSR@0x109C(16 位)、TCD4_BITER_ELINKNO@0x109E(16 位)、TCD4_BITER_ELINKYES@0x109E(16 位)、TCD5_SOFF@0x10A4(16 位)、TCD5_ATTR@0x10A6(16 位)、TCD5_DOFF@0x10B4(16 位)、TCD5_CITER_ELINKNO@0x10B6(16 位)、TCD5_CITER_ELINKYES@0x10B6(16 位)、TCD5_CSR@0x10BC(16 位)、TCD5_BITER_ELINKNO@0x10BE(16 位)、TCD5_BITER_ELINKYES@0x10BE(16 位)、TCD6_SOFF@0x10C4(16 位)、TCD6_ATTR@0x10C6(16 位)、TCD6_DOFF@0x10D4(16 位)、TCD6_CITER_ELINKNO@0x10D6(16 位)、TCD6_CITER_ELINKYES@0x10D6(16 位)、TCD6_CSR@0x10DC(16 位)、TCD6_BITER_ELINKNO@0x10DE(16 位)、TCD6_BITER_ELINKYES@0x10DE(16 位)、TCD7_SOFF@0x10E4(16 位)、TCD7_ATTR@0x10E6(16 位)、TCD7_DOFF@0x10F4(16 位)、TCD7_CITER_ELINKNO@0x10F6(16 位)、TCD7_CITER_ELINKYES@0x10F6(16 位)、TCD7_CSR@0x10FC(16 位)、TCD7_BITER_ELINKNO@0x10FE(16 位)、TCD7_BITER_ELINKYES@0x10FE(16 位)、TCD8_SOFF@0x1104(16 位)、TCD8_ATTR@0x1106(16 位)、TCD8_DOFF@0x1114(16 位)、TCD8_CITER_ELINKNO@0x1116(16 位)、TCD8_CITER_ELINKYES@0x1116(16 位)、TCD8_CSR@0x111C(16 位)、TCD8_BITER_ELINKNO@0x111E(16 位)、TCD8_BITER_ELINKYES@0x111E(16 位)、TCD9_SOFF@0x1124(16 位)、TCD9_ATTR@0x1126(16 位)、TCD9_DOFF@0x1134(16 位)、TCD9_CITER_ELINKNO@0x1136(16 位)、TCD9_CITER_ELINKYES@0x1136(16 位)、TCD9_CSR@0x113C(16 位)、TCD9_BITER_ELINKNO@0x113E(16 位)、TCD9_BITER_ELINKYES@0x113E(16 位)、TCD10_SOFF@0x1144(16 位)、TCD10_ATTR@0x1146(16 位)、TCD10_DOFF@0x1154(16 位)、TCD10_CITER_ELINKNO@0x1156(16 位)、TCD10_CITER_ELINKYES@0x1156(16 位)、TCD10_CSR@0x115C(16 位)、TCD10_BITER_ELINKNO@0x115E(16 位)、TCD10_BITER_ELINKYES@0x115E(16 位)、TCD11_SOFF@0x1164(16 位)、TCD11_ATTR@0x1166(16 位)、TCD11_DOFF@0x1174(16 位)、TCD11_CITER_ELINKNO@0x1176(16 位)、TCD11_CITER_ELINKYES@0x1176(16 位)、TCD11_CSR@0x117C(16 位)、TCD11_BITER_ELINKNO@0x117E(16 位)、TCD11_BITER_ELINKYES@0x117E(16 位)、TCD12_SOFF@0x1184(16 位)、TCD12_ATTR@0x1186(16 位)、TCD12_DOFF@0x1194(16 位)、TCD12_CITER_ELINKNO@0x1196(16 位)、TCD12_CITER_ELINKYES@0x1196(16 位)、TCD12_CSR@0x119C(16 位)、TCD12_BITER_ELINKNO@0x119E(16 位)、TCD12_BITER_ELINKYES@0x119E(16 位)、TCD13_SOFF@0x11A4(16 位)、TCD13_ATTR@0x11A6(16 位)、TCD13_DOFF@0x11B4(16 位)、TCD13_CITER_ELINKNO@0x11B6(16 位)、TCD13_CITER_ELINKYES@0x11B6(16 位)、TCD13_CSR@0x11BC(16 位)、TCD13_BITER_ELINKNO@0x11BE(16 位)、TCD13_BITER_ELINKYES@0x11BE(16 位)、TCD14_SOFF@0x11C4(16 位)、TCD14_ATTR@0x11C6(16 位)、TCD14_DOFF@0x11D4(16 位)、TCD14_CITER_ELINKNO@0x11D6(16 位)、TCD14_CITER_ELINKYES@0x11D6(16 位)、TCD14_CSR@0x11DC(16 位)、TCD14_BITER_ELINKNO@0x11DE(16 位)、TCD14_BITER_ELINKYES@0x11DE(16 位)、TCD15_SOFF@0x11E4(16 位)、TCD15_ATTR@0x11E6(16 位)、TCD15_DOFF@0x11F4(16 位)、TCD15_CITER_ELINKNO@0x11F6(16 位)、TCD15_CITER_ELINKYES@0x11F6(16 位)、TCD15_CSR@0x11FC(16 位)、TCD15_BITER_ELINKNO@0x11FE(16 位)、TCD15_BITER_ELINKYES@0x11FE(16 位)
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
} zl_dmamux_t;

#define ZL_DMAMUX ((zl_dmamux_t *)0x400EC000u)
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

#define ZL_DCP ((zl_dcp_t *)0x400F0000u)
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
  volatile uint32_t RESERVED_10;
  volatile uint32_t CBCDR;
  volatile uint32_t CBCMR;
  volatile uint32_t CSCMR1;
  volatile uint32_t CSCMR2;
  volatile uint32_t CSCDR1;
  volatile uint32_t CS1CDR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t CDCDR;
  volatile uint32_t RESERVED_34;
  volatile uint32_t CSCDR2;
  volatile uint32_t RESERVED_3C[3];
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
  volatile uint32_t RESERVED_84;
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

#define ZL_LPSPI1 ((zl_lpspi1_t *)0x40194000u)
#define ZL_LPSPI2 ((zl_lpspi1_t *)0x40198000u)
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

#define ZL_LPI2C1 ((zl_lpi2c1_t *)0x401A4000u)
#define ZL_LPI2C2 ((zl_lpi2c1_t *)0x401A8000u)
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
  volatile uint32_t SHIFTCTL_4_;
  volatile uint32_t SHIFTCTL_5_;
  volatile uint32_t SHIFTCTL_6_;
  volatile uint32_t SHIFTCTL_7_;
  volatile uint32_t RESERVED_A0[24];
  volatile uint32_t SHIFTCFG_0_;
  volatile uint32_t SHIFTCFG_1_;
  volatile uint32_t SHIFTCFG_2_;
  volatile uint32_t SHIFTCFG_3_;
  volatile uint32_t SHIFTCFG_4_;
  volatile uint32_t SHIFTCFG_5_;
  volatile uint32_t SHIFTCFG_6_;
  volatile uint32_t SHIFTCFG_7_;
  volatile uint32_t RESERVED_120[56];
  volatile uint32_t SHIFTBUF_0_;
  volatile uint32_t SHIFTBUF_1_;
  volatile uint32_t SHIFTBUF_2_;
  volatile uint32_t SHIFTBUF_3_;
  volatile uint32_t SHIFTBUF_4_;
  volatile uint32_t SHIFTBUF_5_;
  volatile uint32_t SHIFTBUF_6_;
  volatile uint32_t SHIFTBUF_7_;
  volatile uint32_t RESERVED_220[24];
  volatile uint32_t SHIFTBUFBIS_0_;
  volatile uint32_t SHIFTBUFBIS_1_;
  volatile uint32_t SHIFTBUFBIS_2_;
  volatile uint32_t SHIFTBUFBIS_3_;
  volatile uint32_t SHIFTBUFBIS_4_;
  volatile uint32_t SHIFTBUFBIS_5_;
  volatile uint32_t SHIFTBUFBIS_6_;
  volatile uint32_t SHIFTBUFBIS_7_;
  volatile uint32_t RESERVED_2A0[24];
  volatile uint32_t SHIFTBUFBYS_0_;
  volatile uint32_t SHIFTBUFBYS_1_;
  volatile uint32_t SHIFTBUFBYS_2_;
  volatile uint32_t SHIFTBUFBYS_3_;
  volatile uint32_t SHIFTBUFBYS_4_;
  volatile uint32_t SHIFTBUFBYS_5_;
  volatile uint32_t SHIFTBUFBYS_6_;
  volatile uint32_t SHIFTBUFBYS_7_;
  volatile uint32_t RESERVED_320[24];
  volatile uint32_t SHIFTBUFBBS_0_;
  volatile uint32_t SHIFTBUFBBS_1_;
  volatile uint32_t SHIFTBUFBBS_2_;
  volatile uint32_t SHIFTBUFBBS_3_;
  volatile uint32_t SHIFTBUFBBS_4_;
  volatile uint32_t SHIFTBUFBBS_5_;
  volatile uint32_t SHIFTBUFBBS_6_;
  volatile uint32_t SHIFTBUFBBS_7_;
  volatile uint32_t RESERVED_3A0[24];
  volatile uint32_t TIMCTL_0_;
  volatile uint32_t TIMCTL_1_;
  volatile uint32_t TIMCTL_2_;
  volatile uint32_t TIMCTL_3_;
  volatile uint32_t TIMCTL_4_;
  volatile uint32_t TIMCTL_5_;
  volatile uint32_t TIMCTL_6_;
  volatile uint32_t TIMCTL_7_;
  volatile uint32_t RESERVED_420[24];
  volatile uint32_t TIMCFG_0_;
  volatile uint32_t TIMCFG_1_;
  volatile uint32_t TIMCFG_2_;
  volatile uint32_t TIMCFG_3_;
  volatile uint32_t TIMCFG_4_;
  volatile uint32_t TIMCFG_5_;
  volatile uint32_t TIMCFG_6_;
  volatile uint32_t TIMCFG_7_;
  volatile uint32_t RESERVED_4A0[24];
  volatile uint32_t TIMCMP_0_;
  volatile uint32_t TIMCMP_1_;
  volatile uint32_t TIMCMP_2_;
  volatile uint32_t TIMCMP_3_;
  volatile uint32_t TIMCMP_4_;
  volatile uint32_t TIMCMP_5_;
  volatile uint32_t TIMCMP_6_;
  volatile uint32_t TIMCMP_7_;
  volatile uint32_t RESERVED_520[88];
  volatile uint32_t SHIFTBUFNBS_0_;
  volatile uint32_t SHIFTBUFNBS_1_;
  volatile uint32_t SHIFTBUFNBS_2_;
  volatile uint32_t SHIFTBUFNBS_3_;
  volatile uint32_t SHIFTBUFNBS_4_;
  volatile uint32_t SHIFTBUFNBS_5_;
  volatile uint32_t SHIFTBUFNBS_6_;
  volatile uint32_t SHIFTBUFNBS_7_;
  volatile uint32_t RESERVED_6A0[24];
  volatile uint32_t SHIFTBUFHWS_0_;
  volatile uint32_t SHIFTBUFHWS_1_;
  volatile uint32_t SHIFTBUFHWS_2_;
  volatile uint32_t SHIFTBUFHWS_3_;
  volatile uint32_t SHIFTBUFHWS_4_;
  volatile uint32_t SHIFTBUFHWS_5_;
  volatile uint32_t SHIFTBUFHWS_6_;
  volatile uint32_t SHIFTBUFHWS_7_;
  volatile uint32_t RESERVED_720[24];
  volatile uint32_t SHIFTBUFNIS_0_;
  volatile uint32_t SHIFTBUFNIS_1_;
  volatile uint32_t SHIFTBUFNIS_2_;
  volatile uint32_t SHIFTBUFNIS_3_;
  volatile uint32_t SHIFTBUFNIS_4_;
  volatile uint32_t SHIFTBUFNIS_5_;
  volatile uint32_t SHIFTBUFNIS_6_;
  volatile uint32_t SHIFTBUFNIS_7_;
} zl_flexio1_t;

#define ZL_FLEXIO1 ((zl_flexio1_t *)0x401AC000u)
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
#define ZL_GPIO2 ((zl_gpio1_t *)0x42000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pwm1_t;

/* PWM1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SM0CNT@0x0(16 位)、SM0INIT@0x2(16 位)、SM0CTRL2@0x4(16 位)、SM0CTRL@0x6(16 位)、SM0VAL0@0xA(16 位)、SM0FRACVAL1@0xC(16 位)、SM0VAL1@0xE(16 位)、SM0FRACVAL2@0x10(16 位)、SM0VAL2@0x12(16 位)、SM0FRACVAL3@0x14(16 位)、SM0VAL3@0x16(16 位)、SM0FRACVAL4@0x18(16 位)、SM0VAL4@0x1A(16 位)、SM0FRACVAL5@0x1C(16 位)、SM0VAL5@0x1E(16 位)、SM0FRCTRL@0x20(16 位)、SM0OCTRL@0x22(16 位)、SM0STS@0x24(16 位)、SM0INTEN@0x26(16 位)、SM0DMAEN@0x28(16 位)、SM0TCTRL@0x2A(16 位)、SM0DISMAP0@0x2C(16 位)、SM0DISMAP1@0x2E(16 位)、SM0DTCNT0@0x30(16 位)、SM0DTCNT1@0x32(16 位)、SM0CAPTCTRLA@0x34(16 位)、SM0CAPTCOMPA@0x36(16 位)、SM0CAPTCTRLB@0x38(16 位)、SM0CAPTCOMPB@0x3A(16 位)、SM0CAPTCTRLX@0x3C(16 位)、SM0CAPTCOMPX@0x3E(16 位)、SM0CVAL0@0x40(16 位)、SM0CVAL0CYC@0x42(16 位)、SM0CVAL1@0x44(16 位)、SM0CVAL1CYC@0x46(16 位)、SM0CVAL2@0x48(16 位)、SM0CVAL2CYC@0x4A(16 位)、SM0CVAL3@0x4C(16 位)、SM0CVAL3CYC@0x4E(16 位)、SM0CVAL4@0x50(16 位)、SM0CVAL4CYC@0x52(16 位)、SM0CVAL5@0x54(16 位)、SM0CVAL5CYC@0x56(16 位)、SM0PHASEDLY@0x58(16 位)、SM1CNT@0x60(16 位)、SM1INIT@0x62(16 位)、SM1CTRL2@0x64(16 位)、SM1CTRL@0x66(16 位)、SM1VAL0@0x6A(16 位)、SM1FRACVAL1@0x6C(16 位)、SM1VAL1@0x6E(16 位)、SM1FRACVAL2@0x70(16 位)、SM1VAL2@0x72(16 位)、SM1FRACVAL3@0x74(16 位)、SM1VAL3@0x76(16 位)、SM1FRACVAL4@0x78(16 位)、SM1VAL4@0x7A(16 位)、SM1FRACVAL5@0x7C(16 位)、SM1VAL5@0x7E(16 位)、SM1FRCTRL@0x80(16 位)、SM1OCTRL@0x82(16 位)、SM1STS@0x84(16 位)、SM1INTEN@0x86(16 位)、SM1DMAEN@0x88(16 位)、SM1TCTRL@0x8A(16 位)、SM1DISMAP0@0x8C(16 位)、SM1DISMAP1@0x8E(16 位)、SM1DTCNT0@0x90(16 位)、SM1DTCNT1@0x92(16 位)、SM1CAPTCTRLA@0x94(16 位)、SM1CAPTCOMPA@0x96(16 位)、SM1CAPTCTRLB@0x98(16 位)、SM1CAPTCOMPB@0x9A(16 位)、SM1CAPTCTRLX@0x9C(16 位)、SM1CAPTCOMPX@0x9E(16 位)、SM1CVAL0@0xA0(16 位)、SM1CVAL0CYC@0xA2(16 位)、SM1CVAL1@0xA4(16 位)、SM1CVAL1CYC@0xA6(16 位)、SM1CVAL2@0xA8(16 位)、SM1CVAL2CYC@0xAA(16 位)、SM1CVAL3@0xAC(16 位)、SM1CVAL3CYC@0xAE(16 位)、SM1CVAL4@0xB0(16 位)、SM1CVAL4CYC@0xB2(16 位)、SM1CVAL5@0xB4(16 位)、SM1CVAL5CYC@0xB6(16 位)、SM1PHASEDLY@0xB8(16 位)、SM2CNT@0xC0(16 位)、SM2INIT@0xC2(16 位)、SM2CTRL2@0xC4(16 位)、SM2CTRL@0xC6(16 位)、SM2VAL0@0xCA(16 位)、SM2FRACVAL1@0xCC(16 位)、SM2VAL1@0xCE(16 位)、SM2FRACVAL2@0xD0(16 位)、SM2VAL2@0xD2(16 位)、SM2FRACVAL3@0xD4(16 位)、SM2VAL3@0xD6(16 位)、SM2FRACVAL4@0xD8(16 位)、SM2VAL4@0xDA(16 位)、SM2FRACVAL5@0xDC(16 位)、SM2VAL5@0xDE(16 位)、SM2FRCTRL@0xE0(16 位)、SM2OCTRL@0xE2(16 位)、SM2STS@0xE4(16 位)、SM2INTEN@0xE6(16 位)、SM2DMAEN@0xE8(16 位)、SM2TCTRL@0xEA(16 位)、SM2DISMAP0@0xEC(16 位)、SM2DISMAP1@0xEE(16 位)、SM2DTCNT0@0xF0(16 位)、SM2DTCNT1@0xF2(16 位)、SM2CAPTCTRLA@0xF4(16 位)、SM2CAPTCOMPA@0xF6(16 位)、SM2CAPTCTRLB@0xF8(16 位)、SM2CAPTCOMPB@0xFA(16 位)、SM2CAPTCTRLX@0xFC(16 位)、SM2CAPTCOMPX@0xFE(16 位)、SM2CVAL0@0x100(16 位)、SM2CVAL0CYC@0x102(16 位)、SM2CVAL1@0x104(16 位)、SM2CVAL1CYC@0x106(16 位)、SM2CVAL2@0x108(16 位)、SM2CVAL2CYC@0x10A(16 位)、SM2CVAL3@0x10C(16 位)、SM2CVAL3CYC@0x10E(16 位)、SM2CVAL4@0x110(16 位)、SM2CVAL4CYC@0x112(16 位)、SM2CVAL5@0x114(16 位)、SM2CVAL5CYC@0x116(16 位)、SM2PHASEDLY@0x118(16 位)、SM3CNT@0x120(16 位)、SM3INIT@0x122(16 位)、SM3CTRL2@0x124(16 位)、SM3CTRL@0x126(16 位)、SM3VAL0@0x12A(16 位)、SM3FRACVAL1@0x12C(16 位)、SM3VAL1@0x12E(16 位)、SM3FRACVAL2@0x130(16 位)、SM3VAL2@0x132(16 位)、SM3FRACVAL3@0x134(16 位)、SM3VAL3@0x136(16 位)、SM3FRACVAL4@0x138(16 位)、SM3VAL4@0x13A(16 位)、SM3FRACVAL5@0x13C(16 位)、SM3VAL5@0x13E(16 位)、SM3FRCTRL@0x140(16 位)、SM3OCTRL@0x142(16 位)、SM3STS@0x144(16 位)、SM3INTEN@0x146(16 位)、SM3DMAEN@0x148(16 位)、SM3TCTRL@0x14A(16 位)、SM3DISMAP0@0x14C(16 位)、SM3DISMAP1@0x14E(16 位)、SM3DTCNT0@0x150(16 位)、SM3DTCNT1@0x152(16 位)、SM3CAPTCTRLA@0x154(16 位)、SM3CAPTCOMPA@0x156(16 位)、SM3CAPTCTRLB@0x158(16 位)、SM3CAPTCOMPB@0x15A(16 位)、SM3CAPTCTRLX@0x15C(16 位)、SM3CAPTCOMPX@0x15E(16 位)、SM3CVAL0@0x160(16 位)、SM3CVAL0CYC@0x162(16 位)、SM3CVAL1@0x164(16 位)、SM3CVAL1CYC@0x166(16 位)、SM3CVAL2@0x168(16 位)、SM3CVAL2CYC@0x16A(16 位)、SM3CVAL3@0x16C(16 位)、SM3CVAL3CYC@0x16E(16 位)、SM3CVAL4@0x170(16 位)、SM3CVAL4CYC@0x172(16 位)、SM3CVAL5@0x174(16 位)、SM3CVAL5CYC@0x176(16 位)、SM3PHASEDLY@0x178(16 位)、OUTEN@0x180(16 位)、MASK@0x182(16 位)、SWCOUT@0x184(16 位)、DTSRCSEL@0x186(16 位)、MCTRL@0x188(16 位)、MCTRL2@0x18A(16 位)、FCTRL0@0x18C(16 位)、FSTS0@0x18E(16 位)、FFILT0@0x190(16 位)、FTST0@0x192(16 位)、FCTRL20@0x194(16 位)
 */
#define ZL_PWM1 ((zl_pwm1_t *)0x401CC000u)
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

#define ZL_SPDIF ((zl_spdif_t *)0x401DC000u)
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
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t TFR_0_;
  volatile uint32_t TFR_1_;
  volatile uint32_t RESERVED_48[6];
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
  volatile uint32_t RESERVED_A8[6];
  volatile uint32_t RFR_0_;
  volatile uint32_t RFR_1_;
  volatile uint32_t RESERVED_C8[6];
  volatile uint32_t RMR;
} zl_sai1_t;

#define ZL_SAI1 ((zl_sai1_t *)0x401E0000u)
#define ZL_SAI3 ((zl_sai1_t *)0x401E8000u)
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
  volatile uint32_t HW_OCOTP_CTRL;
  volatile uint32_t HW_OCOTP_CTRL_SET;
  volatile uint32_t HW_OCOTP_CTRL_CLR;
  volatile uint32_t HW_OCOTP_CTRL_TOG;
  volatile uint32_t HW_OCOTP_TIMING;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t HW_OCOTP_DATA;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t HW_OCOTP_READ_CTRL;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t HW_OCOTP_READ_FUSE_DATA;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t HW_OCOTP_SW_STICKY;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t HW_OCOTP_SCS;
  volatile uint32_t HW_OCOTP_SCS_SET;
  volatile uint32_t HW_OCOTP_SCS_CLR;
  volatile uint32_t HW_OCOTP_SCS_TOG;
  volatile uint32_t RESERVED_70[8];
  volatile uint32_t HW_OCOTP_VERSION;
  volatile uint32_t RESERVED_94[27];
  volatile uint32_t HW_OCOTP_TIMING2;
  volatile uint32_t RESERVED_104[191];
  volatile uint32_t HW_OCOTP_LOCK;
  volatile uint32_t RESERVED_404[3];
  volatile uint32_t HW_OCOTP_CFG0;
  volatile uint32_t RESERVED_414[3];
  volatile uint32_t HW_OCOTP_CFG1;
  volatile uint32_t RESERVED_424[3];
  volatile uint32_t HW_OCOTP_CFG2;
  volatile uint32_t RESERVED_434[3];
  volatile uint32_t HW_OCOTP_CFG3;
  volatile uint32_t RESERVED_444[3];
  volatile uint32_t HW_OCOTP_CFG4;
  volatile uint32_t RESERVED_454[3];
  volatile uint32_t HW_OCOTP_CFG5;
  volatile uint32_t RESERVED_464[3];
  volatile uint32_t HW_OCOTP_CFG6;
  volatile uint32_t RESERVED_474[3];
  volatile uint32_t HW_OCOTP_MEM0;
  volatile uint32_t RESERVED_484[3];
  volatile uint32_t HW_OCOTP_MEM1;
  volatile uint32_t RESERVED_494[3];
  volatile uint32_t HW_OCOTP_MEM2;
  volatile uint32_t RESERVED_4A4[3];
  volatile uint32_t HW_OCOTP_MEM3;
  volatile uint32_t RESERVED_4B4[3];
  volatile uint32_t HW_OCOTP_MEM4;
  volatile uint32_t RESERVED_4C4[3];
  volatile uint32_t HW_OCOTP_ANA0;
  volatile uint32_t RESERVED_4D4[3];
  volatile uint32_t HW_OCOTP_ANA1;
  volatile uint32_t RESERVED_4E4[3];
  volatile uint32_t HW_OCOTP_ANA2;
  volatile uint32_t RESERVED_4F4[35];
  volatile uint32_t HW_OCOTP_SRK0;
  volatile uint32_t RESERVED_584[3];
  volatile uint32_t HW_OCOTP_SRK1;
  volatile uint32_t RESERVED_594[3];
  volatile uint32_t HW_OCOTP_SRK2;
  volatile uint32_t RESERVED_5A4[3];
  volatile uint32_t HW_OCOTP_SRK3;
  volatile uint32_t RESERVED_5B4[3];
  volatile uint32_t HW_OCOTP_SRK4;
  volatile uint32_t RESERVED_5C4[3];
  volatile uint32_t HW_OCOTP_SRK5;
  volatile uint32_t RESERVED_5D4[3];
  volatile uint32_t HW_OCOTP_SRK6;
  volatile uint32_t RESERVED_5E4[3];
  volatile uint32_t HW_OCOTP_SRK7;
  volatile uint32_t RESERVED_5F4[3];
  volatile uint32_t HW_OCOTP_SJC_RESP0;
  volatile uint32_t RESERVED_604[3];
  volatile uint32_t HW_OCOTP_SJC_RESP1;
  volatile uint32_t RESERVED_614[3];
  volatile uint32_t HW_OCOTP_MAC0;
  volatile uint32_t RESERVED_624[3];
  volatile uint32_t HW_OCOTP_MAC1;
  volatile uint32_t RESERVED_634[3];
  volatile uint32_t HW_OCOTP_GP3;
  volatile uint32_t RESERVED_644[7];
  volatile uint32_t HW_OCOTP_GP1;
  volatile uint32_t RESERVED_664[3];
  volatile uint32_t HW_OCOTP_GP2;
  volatile uint32_t RESERVED_674[3];
  volatile uint32_t HW_OCOTP_SW_GP1;
  volatile uint32_t RESERVED_684[3];
  volatile uint32_t HW_OCOTP_SW_GP20;
  volatile uint32_t RESERVED_694[3];
  volatile uint32_t HW_OCOTP_SW_GP21;
  volatile uint32_t RESERVED_6A4[3];
  volatile uint32_t HW_OCOTP_SW_GP22;
  volatile uint32_t RESERVED_6B4[3];
  volatile uint32_t HW_OCOTP_SW_GP23;
  volatile uint32_t RESERVED_6C4[3];
  volatile uint32_t HW_OCOTP_MISC_CONF0;
  volatile uint32_t RESERVED_6D4[3];
  volatile uint32_t HW_OCOTP_MISC_CONF1;
  volatile uint32_t RESERVED_6E4[3];
  volatile uint32_t HW_OCOTP_SRK_REVOKE;
} zl_ocotp_t;

#define ZL_OCOTP ((zl_ocotp_t *)0x401F4000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_14;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_13;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_12;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_11;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_AD_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_14;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_13;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_12;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_11;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_SD_00;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_13;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_12;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_11;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_10;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_09;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_08;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_07;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_06;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_05;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_04;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_03;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_02;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_01;
  volatile uint32_t SW_MUX_CTL_PAD_GPIO_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_14;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_13;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_12;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_AD_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_14;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_13;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_12;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_SD_00;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_13;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_12;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_11;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_10;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_09;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_08;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_07;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_06;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_05;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_04;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_03;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_02;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_01;
  volatile uint32_t SW_PAD_CTL_PAD_GPIO_00;
  volatile uint32_t USB_OTG_ID_SELECT_INPUT;
  volatile uint32_t FLEXPWM1_PWMA_SELECT_INPUT_0;
  volatile uint32_t FLEXPWM1_PWMA_SELECT_INPUT_1;
  volatile uint32_t FLEXPWM1_PWMA_SELECT_INPUT_2;
  volatile uint32_t FLEXPWM1_PWMA_SELECT_INPUT_3;
  volatile uint32_t FLEXPWM1_PWMB_SELECT_INPUT_0;
  volatile uint32_t FLEXPWM1_PWMB_SELECT_INPUT_1;
  volatile uint32_t FLEXPWM1_PWMB_SELECT_INPUT_2;
  volatile uint32_t FLEXPWM1_PWMB_SELECT_INPUT_3;
  volatile uint32_t FLEXSPI_DQS_FA_SELECT_INPUT;
  volatile uint32_t FLEXSPI_DQS_FB_SELECT_INPUT;
  volatile uint32_t KPP_COL_SELECT_INPUT_0;
  volatile uint32_t KPP_COL_SELECT_INPUT_1;
  volatile uint32_t KPP_COL_SELECT_INPUT_2;
  volatile uint32_t KPP_COL_SELECT_INPUT_3;
  volatile uint32_t KPP_ROW_SELECT_INPUT_0;
  volatile uint32_t KPP_ROW_SELECT_INPUT_1;
  volatile uint32_t KPP_ROW_SELECT_INPUT_2;
  volatile uint32_t KPP_ROW_SELECT_INPUT_3;
  volatile uint32_t LPI2C1_HREQ_SELECT_INPUT;
  volatile uint32_t LPI2C1_SCL_SELECT_INPUT;
  volatile uint32_t LPI2C1_SDA_SELECT_INPUT;
  volatile uint32_t LPI2C2_SCL_SELECT_INPUT;
  volatile uint32_t LPI2C2_SDA_SELECT_INPUT;
  volatile uint32_t LPSPI1_PCS_SELECT_INPUT_0;
  volatile uint32_t LPSPI1_SCK_SELECT_INPUT;
  volatile uint32_t LPSPI1_SDI_SELECT_INPUT;
  volatile uint32_t LPSPI1_SDO_SELECT_INPUT;
  volatile uint32_t LPSPI2_PCS_SELECT_INPUT_0;
  volatile uint32_t LPSPI2_SCK_SELECT_INPUT;
  volatile uint32_t LPSPI2_SDI_SELECT_INPUT;
  volatile uint32_t LPSPI2_SDO_SELECT_INPUT;
  volatile uint32_t LPUART1_RXD_SELECT_INPUT;
  volatile uint32_t LPUART1_TXD_SELECT_INPUT;
  volatile uint32_t LPUART2_RXD_SELECT_INPUT;
  volatile uint32_t LPUART2_TXD_SELECT_INPUT;
  volatile uint32_t LPUART3_RXD_SELECT_INPUT;
  volatile uint32_t LPUART3_TXD_SELECT_INPUT;
  volatile uint32_t LPUART4_RXD_SELECT_INPUT;
  volatile uint32_t LPUART4_TXD_SELECT_INPUT;
  volatile uint32_t NMI_GLUE_NMI_SELECT_INPUT;
  volatile uint32_t SPDIF_IN1_SELECT_INPUT;
  volatile uint32_t SPDIF_TX_CLK2_SELECT_INPUT;
  volatile uint32_t USB_OTG_OC_SELECT_INPUT;
  volatile uint32_t XEV_GLUE_RXEV_SELECT_INPUT;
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
  volatile uint32_t RESERVED_10[28];
  volatile uint32_t NVICICER0;
  volatile uint32_t NVICICER1;
  volatile uint32_t NVICICER2;
  volatile uint32_t NVICICER3;
  volatile uint32_t RESERVED_90[28];
  volatile uint32_t NVICISPR0;
  volatile uint32_t NVICISPR1;
  volatile uint32_t NVICISPR2;
  volatile uint32_t NVICISPR3;
  volatile uint32_t RESERVED_110[28];
  volatile uint32_t NVICICPR0;
  volatile uint32_t NVICICPR1;
  volatile uint32_t NVICICPR2;
  volatile uint32_t NVICICPR3;
  volatile uint32_t RESERVED_190[28];
  volatile uint32_t NVICIABR0;
  volatile uint32_t NVICIABR1;
  volatile uint32_t NVICIABR2;
  volatile uint32_t NVICIABR3;
  volatile uint32_t RESERVED_210[764];
  volatile uint32_t NVICSTIR;
} zl_nvic_t;

/* NVIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   NVICIP0@0x300(8 位)、NVICIP1@0x301(8 位)、NVICIP2@0x302(8 位)、NVICIP3@0x303(8 位)、NVICIP4@0x304(8 位)、NVICIP5@0x305(8 位)、NVICIP6@0x306(8 位)、NVICIP7@0x307(8 位)、NVICIP8@0x308(8 位)、NVICIP9@0x309(8 位)、NVICIP10@0x30A(8 位)、NVICIP11@0x30B(8 位)、NVICIP12@0x30C(8 位)、NVICIP13@0x30D(8 位)、NVICIP14@0x30E(8 位)、NVICIP15@0x30F(8 位)、NVICIP16@0x310(8 位)、NVICIP17@0x311(8 位)、NVICIP18@0x312(8 位)、NVICIP19@0x313(8 位)、NVICIP20@0x314(8 位)、NVICIP21@0x315(8 位)、NVICIP22@0x316(8 位)、NVICIP23@0x317(8 位)、NVICIP24@0x318(8 位)、NVICIP25@0x319(8 位)、NVICIP26@0x31A(8 位)、NVICIP27@0x31B(8 位)、NVICIP28@0x31C(8 位)、NVICIP29@0x31D(8 位)、NVICIP30@0x31E(8 位)、NVICIP31@0x31F(8 位)、NVICIP32@0x320(8 位)、NVICIP33@0x321(8 位)、NVICIP34@0x322(8 位)、NVICIP35@0x323(8 位)、NVICIP36@0x324(8 位)、NVICIP37@0x325(8 位)、NVICIP38@0x326(8 位)、NVICIP39@0x327(8 位)、NVICIP40@0x328(8 位)、NVICIP41@0x329(8 位)、NVICIP42@0x32A(8 位)、NVICIP43@0x32B(8 位)、NVICIP44@0x32C(8 位)、NVICIP45@0x32D(8 位)、NVICIP46@0x32E(8 位)、NVICIP47@0x32F(8 位)、NVICIP48@0x330(8 位)、NVICIP49@0x331(8 位)、NVICIP50@0x332(8 位)、NVICIP51@0x333(8 位)、NVICIP52@0x334(8 位)、NVICIP53@0x335(8 位)、NVICIP54@0x336(8 位)、NVICIP55@0x337(8 位)、NVICIP56@0x338(8 位)、NVICIP57@0x339(8 位)、NVICIP58@0x33A(8 位)、NVICIP59@0x33B(8 位)、NVICIP60@0x33C(8 位)、NVICIP61@0x33D(8 位)、NVICIP62@0x33E(8 位)、NVICIP63@0x33F(8 位)、NVICIP64@0x340(8 位)、NVICIP65@0x341(8 位)、NVICIP66@0x342(8 位)、NVICIP67@0x343(8 位)、NVICIP68@0x344(8 位)、NVICIP69@0x345(8 位)、NVICIP70@0x346(8 位)、NVICIP71@0x347(8 位)、NVICIP72@0x348(8 位)、NVICIP73@0x349(8 位)、NVICIP74@0x34A(8 位)、NVICIP75@0x34B(8 位)、NVICIP76@0x34C(8 位)、NVICIP77@0x34D(8 位)、NVICIP78@0x34E(8 位)、NVICIP79@0x34F(8 位)
 */
#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)

#endif /* ZL_CHIP_REGISTERS_H */
