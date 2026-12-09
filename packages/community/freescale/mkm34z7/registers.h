/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MKM34Z7（CPU CM0PLUS，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfa_flashconfig_t;

/* FTFA_FlashConfig：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BACKKEY3@0x0(8 位)、BACKKEY2@0x1(8 位)、BACKKEY1@0x2(8 位)、BACKKEY0@0x3(8 位)、BACKKEY7@0x4(8 位)、BACKKEY6@0x5(8 位)、BACKKEY5@0x6(8 位)、BACKKEY4@0x7(8 位)、FPROT3@0x8(8 位)、FPROT2@0x9(8 位)、FPROT1@0xA(8 位)、FPROT0@0xB(8 位)、FSEC@0xC(8 位)、FOPT@0xD(8 位)
 */
#define ZL_FTFA_FlashConfig ((zl_ftfa_flashconfig_t *)0x00000400u)
typedef struct {
  volatile uint32_t RESERVED_0[8];
  volatile uint32_t PACRA;
  volatile uint32_t PACRB;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t PACRE;
  volatile uint32_t PACRF;
  volatile uint32_t PACRG;
  volatile uint32_t PACRH;
  volatile uint32_t PACRI;
  volatile uint32_t PACRJ;
  volatile uint32_t PACRK;
  volatile uint32_t PACRL;
  volatile uint32_t PACRM;
  volatile uint32_t PACRN;
  volatile uint32_t PACRO;
  volatile uint32_t PACRP;
} zl_aips_t;

#define ZL_AIPS ((zl_aips_t *)0x40000000u)
typedef struct {
  volatile uint32_t RESERVED_0[64];
  volatile uint32_t SAR0;
  volatile uint32_t DAR0;
  volatile uint32_t DSR_BCR0;
  volatile uint32_t DCR0;
  volatile uint32_t SAR1;
  volatile uint32_t DAR1;
  volatile uint32_t DSR_BCR1;
  volatile uint32_t DCR1;
  volatile uint32_t SAR2;
  volatile uint32_t DAR2;
  volatile uint32_t DSR_BCR2;
  volatile uint32_t DCR2;
  volatile uint32_t SAR3;
  volatile uint32_t DAR3;
  volatile uint32_t DSR_BCR3;
  volatile uint32_t DCR3;
} zl_dma_t;

/* DMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DSR0@0x10B(8 位)、DSR1@0x11B(8 位)、DSR2@0x12B(8 位)、DSR3@0x13B(8 位)
 */
#define ZL_DMA ((zl_dma_t *)0x40008000u)
typedef struct {
  volatile uint32_t CESR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t EAR0;
  volatile uint32_t EDR0;
  volatile uint32_t EAR1;
  volatile uint32_t EDR1;
  volatile uint32_t RESERVED_20[248];
  volatile uint32_t RGD0_WORD0;
  volatile uint32_t RGD0_WORD1;
  volatile uint32_t RGD0_WORD2;
  volatile uint32_t RGD0_WORD3;
  volatile uint32_t RGD1_WORD0;
  volatile uint32_t RGD1_WORD1;
  volatile uint32_t RGD1_WORD2;
  volatile uint32_t RGD1_WORD3;
  volatile uint32_t RGD2_WORD0;
  volatile uint32_t RGD2_WORD1;
  volatile uint32_t RGD2_WORD2;
  volatile uint32_t RGD2_WORD3;
  volatile uint32_t RGD3_WORD0;
  volatile uint32_t RGD3_WORD1;
  volatile uint32_t RGD3_WORD2;
  volatile uint32_t RGD3_WORD3;
  volatile uint32_t RGD4_WORD0;
  volatile uint32_t RGD4_WORD1;
  volatile uint32_t RGD4_WORD2;
  volatile uint32_t RGD4_WORD3;
  volatile uint32_t RGD5_WORD0;
  volatile uint32_t RGD5_WORD1;
  volatile uint32_t RGD5_WORD2;
  volatile uint32_t RGD5_WORD3;
  volatile uint32_t RGD6_WORD0;
  volatile uint32_t RGD6_WORD1;
  volatile uint32_t RGD6_WORD2;
  volatile uint32_t RGD6_WORD3;
  volatile uint32_t RGD7_WORD0;
  volatile uint32_t RGD7_WORD1;
  volatile uint32_t RGD7_WORD2;
  volatile uint32_t RGD7_WORD3;
  volatile uint32_t RESERVED_480[224];
  volatile uint32_t RGDAAC0;
  volatile uint32_t RGDAAC1;
  volatile uint32_t RGDAAC2;
  volatile uint32_t RGDAAC3;
  volatile uint32_t RGDAAC4;
  volatile uint32_t RGDAAC5;
  volatile uint32_t RGDAAC6;
  volatile uint32_t RGDAAC7;
} zl_mpu_t;

#define ZL_MPU ((zl_mpu_t *)0x4000A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfa_t;

/* FTFA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FSTAT@0x0(8 位)、FCNFG@0x1(8 位)、FSEC@0x2(8 位)、FOPT@0x3(8 位)、FCCOB3@0x4(8 位)、FCCOB2@0x5(8 位)、FCCOB1@0x6(8 位)、FCCOB0@0x7(8 位)、FCCOB7@0x8(8 位)、FCCOB6@0x9(8 位)、FCCOB5@0xA(8 位)、FCCOB4@0xB(8 位)、FCCOBB@0xC(8 位)、FCCOBA@0xD(8 位)、FCCOB9@0xE(8 位)、FCCOB8@0xF(8 位)、FPROT3@0x10(8 位)、FPROT2@0x11(8 位)、FPROT1@0x12(8 位)、FPROT0@0x13(8 位)
 */
#define ZL_FTFA ((zl_ftfa_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dmamux0_t;

/* DMAMUX0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CHCFG0@0x0(8 位)、CHCFG1@0x1(8 位)、CHCFG2@0x2(8 位)、CHCFG3@0x3(8 位)
 */
#define ZL_DMAMUX0 ((zl_dmamux0_t *)0x40021000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t ER;
  volatile uint32_t OR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x40029000u)
typedef struct {
  volatile uint32_t BAUD;
  volatile uint32_t STAT;
  volatile uint32_t CTRL;
  volatile uint32_t DATA;
  volatile uint32_t MATCH;
  volatile uint32_t MODIR;
} zl_lpuart0_t;

#define ZL_LPUART0 ((zl_lpuart0_t *)0x4002A000u)
typedef struct {
  volatile uint32_t SC1A;
  volatile uint32_t SC1B;
  volatile uint32_t SC1C;
  volatile uint32_t SC1D;
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t RA;
  volatile uint32_t RB;
  volatile uint32_t RC;
  volatile uint32_t RD;
  volatile uint32_t CV1;
  volatile uint32_t CV2;
  volatile uint32_t SC2;
  volatile uint32_t SC3;
  volatile uint32_t OFS;
  volatile uint32_t PG;
  volatile uint32_t RESERVED_40;
  volatile uint32_t CLPD;
  volatile uint32_t CLPS;
  volatile uint32_t CLP4;
  volatile uint32_t CLP3;
  volatile uint32_t CLP2;
  volatile uint32_t CLP1;
  volatile uint32_t CLP0;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x4002B000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t RESERVED_4[63];
  volatile uint32_t LDVAL0;
  volatile uint32_t CVAL0;
  volatile uint32_t TCTRL0;
  volatile uint32_t TFLG0;
  volatile uint32_t LDVAL1;
  volatile uint32_t CVAL1;
  volatile uint32_t TCTRL1;
  volatile uint32_t TFLG1;
} zl_pit0_t;

#define ZL_PIT0 ((zl_pit0_t *)0x4002D000u)
#define ZL_PIT1 ((zl_pit0_t *)0x4002E000u)
typedef struct {
  volatile uint32_t CH0_CFR;
  volatile uint32_t CH1_CFR;
  volatile uint32_t CH2_CFR;
  volatile uint32_t CH3_CFR;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t CR;
  volatile uint32_t CKR;
  volatile uint32_t DI;
  volatile uint32_t RESERVED_24[2];
  volatile uint32_t CH0_DR;
  volatile uint32_t CH1_DR;
  volatile uint32_t CH2_DR;
  volatile uint32_t CH3_DR;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t CH0_RR;
  volatile uint32_t CH1_RR;
  volatile uint32_t CH2_RR;
  volatile uint32_t CH3_RR;
  volatile uint32_t RESERVED_54[2];
  volatile uint32_t SR;
} zl_afe_t;

#define ZL_AFE ((zl_afe_t *)0x40030000u)
typedef struct {
  volatile uint32_t DATA;
  volatile uint32_t GPOLY;
  volatile uint32_t CTRL;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DATAL@0x0(16 位)、DATALL@0x0(8 位)、DATALU@0x1(8 位)、DATAH@0x2(16 位)、DATAHL@0x2(8 位)、DATAHU@0x3(8 位)、GPOLYL@0x4(16 位)、GPOLYLL@0x4(8 位)、GPOLYLU@0x5(8 位)、GPOLYH@0x6(16 位)、GPOLYHL@0x6(8 位)、GPOLYHU@0x7(8 位)、CTRLHU@0xB(8 位)
 */
#define ZL_CRC ((zl_crc_t *)0x40034000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t MOD;
  volatile uint32_t CNT;
  volatile uint32_t IDLY;
  volatile uint32_t CHC1;
  volatile uint32_t CHS;
  volatile uint32_t CHDLY0;
  volatile uint32_t CHDLY1;
  volatile uint32_t CHDLY2;
  volatile uint32_t CHDLY3;
  volatile uint32_t RESERVED_28[90];
  volatile uint32_t POEN;
  volatile uint32_t PODLY;
} zl_pdb0_t;

#define ZL_PDB0 ((zl_pdb0_t *)0x40036000u)
typedef struct {
  volatile uint32_t PCR0;
  volatile uint32_t PCR1;
  volatile uint32_t PCR2;
  volatile uint32_t PCR3;
  volatile uint32_t PCR4;
  volatile uint32_t PCR5;
  volatile uint32_t PCR6;
  volatile uint32_t PCR7;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t GPCLR;
  volatile uint32_t GPCHR;
  volatile uint32_t RESERVED_88[6];
  volatile uint32_t ISFR;
} zl_porta_t;

#define ZL_PORTA ((zl_porta_t *)0x40046000u)
#define ZL_PORTB ((zl_porta_t *)0x40047000u)
#define ZL_PORTC ((zl_porta_t *)0x40048000u)
#define ZL_PORTD ((zl_porta_t *)0x40049000u)
typedef struct {
  volatile uint32_t PCR0;
  volatile uint32_t PCR1;
  volatile uint32_t PCR2;
  volatile uint32_t PCR3;
  volatile uint32_t PCR4;
  volatile uint32_t PCR5;
  volatile uint32_t PCR6;
  volatile uint32_t PCR7;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t GPCLR;
  volatile uint32_t GPCHR;
  volatile uint32_t RESERVED_88[6];
  volatile uint32_t ISFR;
  volatile uint32_t RESERVED_A4[7];
  volatile uint32_t DFER;
  volatile uint32_t DFCR;
  volatile uint32_t DFWR;
} zl_porte_t;

#define ZL_PORTE ((zl_porte_t *)0x4004A000u)
#define ZL_PORTF ((zl_porta_t *)0x4004B000u)
#define ZL_PORTG ((zl_porta_t *)0x4004C000u)
#define ZL_PORTH ((zl_porta_t *)0x4004D000u)
#define ZL_PORTI ((zl_porta_t *)0x4004E000u)
#define ZL_PORTJ ((zl_porta_t *)0x40037000u)
#define ZL_PORTK ((zl_porta_t *)0x40038000u)
#define ZL_PORTL ((zl_porta_t *)0x40039000u)
#define ZL_PORTM ((zl_porta_t *)0x4003A000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t PSR;
  volatile uint32_t CMR;
  volatile uint32_t CNR;
} zl_lptmr0_t;

#define ZL_LPTMR0 ((zl_lptmr0_t *)0x4003C000u)
typedef struct {
  volatile uint32_t SOPT1;
  volatile uint32_t SOPT1_CFG;
  volatile uint32_t RESERVED_8[1023];
  volatile uint32_t CTRL_REG;
  volatile uint32_t RESERVED_1008[7];
  volatile uint32_t SDID;
  volatile uint32_t RESERVED_1028[3];
  volatile uint32_t SCGC4;
  volatile uint32_t SCGC5;
  volatile uint32_t SCGC6;
  volatile uint32_t SCGC7;
  volatile uint32_t CLKDIV1;
  volatile uint32_t RESERVED_1048;
  volatile uint32_t FCFG1;
  volatile uint32_t FCFG2;
  volatile uint32_t UIDH;
  volatile uint32_t UIDMH;
  volatile uint32_t UIDML;
  volatile uint32_t UIDL;
  volatile uint32_t RESERVED_1064[2];
  volatile uint32_t MISC_CTL;
  volatile uint32_t RESERVED_1070[22];
  volatile uint32_t ADC_COMP0;
  volatile uint32_t ADC_COMP1;
} zl_sim_t;

#define ZL_SIM ((zl_sim_t *)0x4003E000u)
typedef struct {
  volatile uint32_t GCR;
  volatile uint32_t AR;
  volatile uint32_t FDCR;
  volatile uint32_t FDSR;
  volatile uint32_t PENL;
  volatile uint32_t PENH;
  volatile uint32_t BPENL;
  volatile uint32_t BPENH;
  volatile uint32_t WF3TO0;
  volatile uint32_t WF7TO4;
  volatile uint32_t WF11TO8;
  volatile uint32_t WF15TO12;
  volatile uint32_t WF19TO16;
  volatile uint32_t WF23TO20;
  volatile uint32_t WF27TO24;
  volatile uint32_t WF31TO28;
  volatile uint32_t WF35TO32;
  volatile uint32_t WF39TO36;
  volatile uint32_t WF43TO40;
  volatile uint32_t WF47TO44;
  volatile uint32_t WF51TO48;
  volatile uint32_t WF55TO52;
  volatile uint32_t WF59TO56;
  volatile uint32_t WF63TO60;
} zl_lcd_t;

/* LCD：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   WF0@0x20(8 位)、WF1@0x21(8 位)、WF2@0x22(8 位)、WF3@0x23(8 位)、WF4@0x24(8 位)、WF5@0x25(8 位)、WF6@0x26(8 位)、WF7@0x27(8 位)、WF8@0x28(8 位)、WF9@0x29(8 位)、WF10@0x2A(8 位)、WF11@0x2B(8 位)、WF12@0x2C(8 位)、WF13@0x2D(8 位)、WF14@0x2E(8 位)、WF15@0x2F(8 位)、WF16@0x30(8 位)、WF17@0x31(8 位)、WF18@0x32(8 位)、WF19@0x33(8 位)、WF20@0x34(8 位)、WF21@0x35(8 位)、WF22@0x36(8 位)、WF23@0x37(8 位)、WF24@0x38(8 位)、WF25@0x39(8 位)、WF26@0x3A(8 位)、WF27@0x3B(8 位)、WF28@0x3C(8 位)、WF29@0x3D(8 位)、WF30@0x3E(8 位)、WF31@0x3F(8 位)、WF32@0x40(8 位)、WF33@0x41(8 位)、WF34@0x42(8 位)、WF35@0x43(8 位)、WF36@0x44(8 位)、WF37@0x45(8 位)、WF38@0x46(8 位)、WF39@0x47(8 位)、WF40@0x48(8 位)、WF41@0x49(8 位)、WF42@0x4A(8 位)、WF43@0x4B(8 位)、WF44@0x4C(8 位)、WF45@0x4D(8 位)、WF46@0x4E(8 位)、WF47@0x4F(8 位)、WF48@0x50(8 位)、WF49@0x51(8 位)、WF50@0x52(8 位)、WF51@0x53(8 位)、WF52@0x54(8 位)、WF53@0x55(8 位)、WF54@0x56(8 位)、WF55@0x57(8 位)、WF56@0x58(8 位)、WF57@0x59(8 位)、WF58@0x5A(8 位)、WF59@0x5B(8 位)、WF60@0x5C(8 位)、WF61@0x5D(8 位)、WF62@0x5E(8 位)、WF63@0x5F(8 位)
 */
#define ZL_LCD ((zl_lcd_t *)0x40043000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   YEARMON@0x0(16 位)、DAYS@0x2(16 位)、HOURMIN@0x4(16 位)、SECONDS@0x6(16 位)、ALM_YEARMON@0x8(16 位)、ALM_DAYS@0xA(16 位)、ALM_HOURMIN@0xC(16 位)、ALM_SECONDS@0xE(16 位)、CTRL@0x10(16 位)、STATUS@0x12(16 位)、ISR@0x14(16 位)、IER@0x16(16 位)、GP_DATA_REG@0x20(16 位)、DST_HOUR@0x22(16 位)、DST_MONTH@0x24(16 位)、DST_DAY@0x26(16 位)、COMPEN@0x28(16 位)、TAMPER_SCR@0x32(16 位)、FILTER01_CFG@0x34(16 位)、FILTER2_CFG@0x36(16 位)、CTRL2@0x42(16 位)
 */
#define ZL_RTC ((zl_rtc_t *)0x40050000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wdog_t;

/* WDOG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   STCTRLH@0x0(16 位)、STCTRLL@0x2(16 位)、TOVALH@0x4(16 位)、TOVALL@0x6(16 位)、WINH@0x8(16 位)、WINL@0xA(16 位)、REFRESH@0xC(16 位)、UNLOCK@0xE(16 位)、TMROUTH@0x10(16 位)、TMROUTL@0x12(16 位)、RSTCNT@0x14(16 位)、PRESC@0x16(16 位)
 */
#define ZL_WDOG ((zl_wdog_t *)0x40053000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_xbar_t;

/* XBAR：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SEL0@0x0(16 位)、SEL1@0x2(16 位)、SEL2@0x4(16 位)、SEL3@0x6(16 位)、SEL4@0x8(16 位)、SEL5@0xA(16 位)、SEL6@0xC(16 位)、SEL7@0xE(16 位)、SEL8@0x10(16 位)、SEL9@0x12(16 位)、SEL10@0x14(16 位)、SEL11@0x16(16 位)、SEL12@0x18(16 位)、SEL13@0x1A(16 位)、SEL14@0x1C(16 位)、SEL15@0x1E(16 位)、SEL16@0x20(16 位)、SEL17@0x22(16 位)、SEL18@0x24(16 位)、SEL19@0x26(16 位)、SEL20@0x28(16 位)、SEL21@0x2A(16 位)、CTRL0@0x2C(16 位)、CTRL1@0x2E(16 位)
 */
#define ZL_XBAR ((zl_xbar_t *)0x40055000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_tmr0_t;

/* TMR0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   COMP1@0x0(16 位)、COMP2@0x2(16 位)、CAPT@0x4(16 位)、LOAD@0x6(16 位)、HOLD@0x8(16 位)、CNTR@0xA(16 位)、CTRL@0xC(16 位)、SCTRL@0xE(16 位)、CMPLD1@0x10(16 位)、CMPLD2@0x12(16 位)、CSCTRL@0x14(16 位)、FILT@0x16(16 位)、ENBL@0x1E(16 位)
 */
#define ZL_TMR0 ((zl_tmr0_t *)0x40057000u)
#define ZL_TMR1 ((zl_tmr0_t *)0x40058000u)
#define ZL_TMR2 ((zl_tmr0_t *)0x40059000u)
#define ZL_TMR3 ((zl_tmr0_t *)0x4005A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ewm_t;

/* EWM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SERV@0x1(8 位)、CMPL@0x2(8 位)、CMPH@0x3(8 位)、CLKCTRL@0x4(8 位)、CLKPRESCALER@0x5(8 位)
 */
#define ZL_EWM ((zl_ewm_t *)0x40061000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_mcg_t;

/* MCG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   C1@0x0(8 位)、C2@0x1(8 位)、C3@0x2(8 位)、C4@0x3(8 位)、C5@0x4(8 位)、C6@0x5(8 位)、S@0x6(8 位)、SC@0x8(8 位)、ATCVH@0xA(8 位)、ATCVL@0xB(8 位)、C7@0xC(8 位)、C8@0xD(8 位)、C9@0xE(8 位)
 */
#define ZL_MCG ((zl_mcg_t *)0x40064000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_osc_t;

/* OSC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR@0x0(8 位)
 */
#define ZL_OSC ((zl_osc_t *)0x40066000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_i2c0_t;

/* I2C0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   A1@0x0(8 位)、F@0x1(8 位)、C1@0x2(8 位)、S@0x3(8 位)、D@0x4(8 位)、C2@0x5(8 位)、FLT@0x6(8 位)、RA@0x7(8 位)、SMB@0x8(8 位)、A2@0x9(8 位)、SLTH@0xA(8 位)、SLTL@0xB(8 位)、S2@0xC(8 位)
 */
#define ZL_I2C0 ((zl_i2c0_t *)0x40067000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40068000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart0_t;

/* UART0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)、MA1@0x8(8 位)、MA2@0x9(8 位)、C4@0xA(8 位)、C5@0xB(8 位)、ED@0xC(8 位)、MODEM@0xD(8 位)、PFIFO@0x10(8 位)、CFIFO@0x11(8 位)、SFIFO@0x12(8 位)、TWFIFO@0x13(8 位)、TCFIFO@0x14(8 位)、RWFIFO@0x15(8 位)、RCFIFO@0x16(8 位)
 */
#define ZL_UART0 ((zl_uart0_t *)0x4006A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart1_t;

/* UART1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)、MA1@0x8(8 位)、MA2@0x9(8 位)、C4@0xA(8 位)、C5@0xB(8 位)、ED@0xC(8 位)、MODEM@0xD(8 位)、PFIFO@0x10(8 位)、CFIFO@0x11(8 位)、SFIFO@0x12(8 位)、TWFIFO@0x13(8 位)、TCFIFO@0x14(8 位)、RWFIFO@0x15(8 位)、RCFIFO@0x16(8 位)、C7816@0x18(8 位)、IE7816@0x19(8 位)、IS7816@0x1A(8 位)、WP7816@0x1B(8 位)、WN7816@0x1C(8 位)、WF7816@0x1D(8 位)、ET7816@0x1E(8 位)、TL7816@0x1F(8 位)、AP7816A_T0@0x3A(8 位)、AP7816B_T0@0x3B(8 位)、WP7816A_T0@0x3C(8 位)、WP7816A_T1@0x3C(8 位)、WP7816B_T0@0x3D(8 位)、WP7816B_T1@0x3D(8 位)、WGP7816_T1@0x3E(8 位)、WP7816C_T1@0x3F(8 位)
 */
#define ZL_UART1 ((zl_uart1_t *)0x4006B000u)
#define ZL_UART2 ((zl_uart0_t *)0x4006C000u)
#define ZL_UART3 ((zl_uart1_t *)0x4006D000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_vref_t;

/* VREF：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   VREFH_TRM@0x0(8 位)、VREFH_SC@0x1(8 位)、VREFL_TRM@0x5(8 位)
 */
#define ZL_VREF ((zl_vref_t *)0x4006F000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cmp0_t;

/* CMP0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR0@0x0(8 位)、CR1@0x1(8 位)、FPR@0x2(8 位)、SCR@0x3(8 位)、DACCR@0x4(8 位)、MUXCR@0x5(8 位)
 */
#define ZL_CMP0 ((zl_cmp0_t *)0x40072000u)
#define ZL_CMP1 ((zl_cmp0_t *)0x40072008u)
#define ZL_CMP2 ((zl_cmp0_t *)0x40072010u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   S@0x0(8 位)、BR@0x1(8 位)、C2@0x2(8 位)、C1@0x3(8 位)、ML@0x4(8 位)、MH@0x5(8 位)、DL@0x6(8 位)、DH@0x7(8 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x40075000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_spi1_t;

/* SPI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   S@0x0(8 位)、BR@0x1(8 位)、C2@0x2(8 位)、C1@0x3(8 位)、ML@0x4(8 位)、MH@0x5(8 位)、DL@0x6(8 位)、DH@0x7(8 位)、CI@0xA(8 位)、C3@0xB(8 位)
 */
#define ZL_SPI1 ((zl_spi1_t *)0x40076000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rcm_t;

/* RCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SRS0@0x0(8 位)、SRS1@0x1(8 位)、RPFC@0x4(8 位)、RPFW@0x5(8 位)、SSRS0@0x8(8 位)、SSRS1@0x9(8 位)
 */
#define ZL_RCM ((zl_rcm_t *)0x4007B000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_llwu_t;

/* LLWU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PE1@0x0(8 位)、PE2@0x1(8 位)、PE3@0x2(8 位)、PE4@0x3(8 位)、PE5@0x4(8 位)、PE6@0x5(8 位)、ME@0x8(8 位)、PF1@0x9(8 位)、PF2@0xA(8 位)、PF3@0xB(8 位)、MF5@0xD(8 位)、FILT1@0xE(8 位)、FILT2@0xF(8 位)
 */
#define ZL_LLWU ((zl_llwu_t *)0x4007C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pmc_t;

/* PMC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   LVDSC1@0x0(8 位)、LVDSC2@0x1(8 位)、REGSC@0x2(8 位)
 */
#define ZL_PMC ((zl_pmc_t *)0x4007D000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_smc_t;

/* SMC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PMPROT@0x0(8 位)、PMCTRL@0x1(8 位)、STOPCTRL@0x2(8 位)、PMSTAT@0x3(8 位)
 */
#define ZL_SMC ((zl_smc_t *)0x4007E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_gpioa_t;

/* GPIOA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PDOR@0x0(8 位)、PSOR@0x4(8 位)、PCOR@0x8(8 位)、PTOR@0xC(8 位)、PDIR@0x10(8 位)、PDDR@0x14(8 位)、GACR@0x1C(8 位)
 */
#define ZL_GPIOA ((zl_gpioa_t *)0x400FF000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x400FF001u)
#define ZL_GPIOC ((zl_gpioa_t *)0x400FF002u)
#define ZL_GPIOD ((zl_gpioa_t *)0x400FF003u)
#define ZL_GPIOE ((zl_gpioa_t *)0x400FF040u)
#define ZL_GPIOF ((zl_gpioa_t *)0x400FF041u)
#define ZL_GPIOG ((zl_gpioa_t *)0x400FF042u)
#define ZL_GPIOH ((zl_gpioa_t *)0x400FF043u)
#define ZL_GPIOI ((zl_gpioa_t *)0x400FF080u)
#define ZL_GPIOJ ((zl_gpioa_t *)0x400FF081u)
#define ZL_GPIOK ((zl_gpioa_t *)0x400FF082u)
#define ZL_GPIOL ((zl_gpioa_t *)0x400FF083u)
#define ZL_GPIOM ((zl_gpioa_t *)0x400FF0C0u)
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
  volatile uint32_t RESERVED_D18;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
  volatile uint32_t SHCSR;
  volatile uint32_t RESERVED_D28[2];
  volatile uint32_t DFSR;
} zl_systemcontrol_t;

#define ZL_SystemControl ((zl_systemcontrol_t *)0xE000E000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RVR;
  volatile uint32_t CVR;
  volatile uint32_t CALIB;
} zl_systick_t;

#define ZL_SysTick ((zl_systick_t *)0xE000E010u)
typedef struct {
  volatile uint32_t NVIC_ISER;
  volatile uint32_t RESERVED_4[31];
  volatile uint32_t NVIC_ICER;
  volatile uint32_t RESERVED_84[31];
  volatile uint32_t NVIC_ISPR;
  volatile uint32_t RESERVED_104[31];
  volatile uint32_t NVIC_ICPR;
  volatile uint32_t RESERVED_184[95];
  volatile uint32_t NVIC_IPR0;
  volatile uint32_t NVIC_IPR1;
  volatile uint32_t NVIC_IPR2;
  volatile uint32_t NVIC_IPR3;
  volatile uint32_t NVIC_IPR4;
  volatile uint32_t NVIC_IPR5;
  volatile uint32_t NVIC_IPR6;
  volatile uint32_t NVIC_IPR7;
} zl_nvic_t;

#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
typedef struct {
  volatile uint32_t POSITION;
  volatile uint32_t MASTER;
  volatile uint32_t FLOW;
  volatile uint32_t BASE;
  volatile uint32_t RESERVED_10[956];
  volatile uint32_t MODECTRL;
  volatile uint32_t RESERVED_F04[39];
  volatile uint32_t TAGSET;
  volatile uint32_t TAGCLEAR;
  volatile uint32_t RESERVED_FA8[2];
  volatile uint32_t LOCKACCESS;
  volatile uint32_t LOCKSTAT;
  volatile uint32_t AUTHSTAT;
  volatile uint32_t DEVICEARCH;
  volatile uint32_t RESERVED_FC0[2];
  volatile uint32_t DEVICECFG;
  volatile uint32_t DEVICETYPID;
  volatile uint32_t PERIPHID4;
  volatile uint32_t PERIPHID5;
  volatile uint32_t PERIPHID6;
  volatile uint32_t PERIPHID7;
  volatile uint32_t PERIPHID0;
  volatile uint32_t PERIPHID1;
  volatile uint32_t PERIPHID2;
  volatile uint32_t PERIPHID3;
  volatile uint32_t COMPID0;
  volatile uint32_t COMPID1;
  volatile uint32_t COMPID2;
  volatile uint32_t COMPID3;
} zl_mtb_t;

#define ZL_MTB ((zl_mtb_t *)0xF0000000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t COMP0;
  volatile uint32_t MASK0;
  volatile uint32_t FCT0;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t COMP1;
  volatile uint32_t MASK1;
  volatile uint32_t FCT1;
  volatile uint32_t RESERVED_3C[113];
  volatile uint32_t TBCTRL;
  volatile uint32_t RESERVED_204[881];
  volatile uint32_t DEVICECFG;
  volatile uint32_t DEVICETYPID;
  volatile uint32_t PERIPHID4;
  volatile uint32_t PERIPHID5;
  volatile uint32_t PERIPHID6;
  volatile uint32_t PERIPHID7;
  volatile uint32_t PERIPHID0;
  volatile uint32_t PERIPHID1;
  volatile uint32_t PERIPHID2;
  volatile uint32_t PERIPHID3;
  volatile uint32_t COMPID0;
  volatile uint32_t COMPID1;
  volatile uint32_t COMPID2;
  volatile uint32_t COMPID3;
} zl_mtbdwt_t;

#define ZL_MTBDWT ((zl_mtbdwt_t *)0xF0001000u)
typedef struct {
  volatile uint32_t ENTRY0;
  volatile uint32_t ENTRY1;
  volatile uint32_t ENTRY2;
  volatile uint32_t TABLEMARK;
  volatile uint32_t RESERVED_10[1007];
  volatile uint32_t SYSACCESS;
  volatile uint32_t PERIPHID4;
  volatile uint32_t PERIPHID5;
  volatile uint32_t PERIPHID6;
  volatile uint32_t PERIPHID7;
  volatile uint32_t PERIPHID0;
  volatile uint32_t PERIPHID1;
  volatile uint32_t PERIPHID2;
  volatile uint32_t PERIPHID3;
  volatile uint32_t COMPID0;
  volatile uint32_t COMPID1;
  volatile uint32_t COMPID2;
  volatile uint32_t COMPID3;
} zl_rom_t;

#define ZL_ROM ((zl_rom_t *)0xF0002000u)
typedef struct {
  volatile uint32_t RESERVED_0[3];
  volatile uint32_t PLACR;
  volatile uint32_t RESERVED_10[8];
  volatile uint32_t PID;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CPO;
  volatile uint32_t RESERVED_44[15];
  volatile uint32_t MATCR;
} zl_mcm_t;

/* MCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PLASC@0x8(16 位)、PLAMC@0xA(16 位)
 */
#define ZL_MCM ((zl_mcm_t *)0xF0003000u)
typedef struct {
  volatile uint32_t X0;
  volatile uint32_t X1;
  volatile uint32_t X2;
  volatile uint32_t X3;
  volatile uint32_t A0;
  volatile uint32_t A1;
  volatile uint32_t CSR;
  volatile uint32_t CSR_IF_CLR;
} zl_mmau_t;

#define ZL_MMAU ((zl_mmau_t *)0xF0004000u)
typedef struct {
  volatile uint32_t CAU_DIRECT0;
  volatile uint32_t CAU_DIRECT1;
  volatile uint32_t CAU_DIRECT2;
  volatile uint32_t CAU_DIRECT3;
  volatile uint32_t CAU_DIRECT4;
  volatile uint32_t CAU_DIRECT5;
  volatile uint32_t CAU_DIRECT6;
  volatile uint32_t CAU_DIRECT7;
  volatile uint32_t CAU_DIRECT8;
  volatile uint32_t CAU_DIRECT9;
  volatile uint32_t CAU_DIRECT10;
  volatile uint32_t CAU_DIRECT11;
  volatile uint32_t CAU_DIRECT12;
  volatile uint32_t CAU_DIRECT13;
  volatile uint32_t CAU_DIRECT14;
  volatile uint32_t CAU_DIRECT15;
  volatile uint32_t RESERVED_40[512];
  volatile uint32_t CAU_LDR_CASR;
  volatile uint32_t CAU_LDR_CAA;
  volatile uint32_t CAU_LDR_CA0;
  volatile uint32_t CAU_LDR_CA1;
  volatile uint32_t CAU_LDR_CA2;
  volatile uint32_t CAU_LDR_CA3;
  volatile uint32_t CAU_LDR_CA4;
  volatile uint32_t CAU_LDR_CA5;
  volatile uint32_t CAU_LDR_CA6;
  volatile uint32_t CAU_LDR_CA7;
  volatile uint32_t CAU_LDR_CA8;
  volatile uint32_t RESERVED_86C[5];
  volatile uint32_t CAU_STR_CASR;
  volatile uint32_t CAU_STR_CAA;
  volatile uint32_t CAU_STR_CA0;
  volatile uint32_t CAU_STR_CA1;
  volatile uint32_t CAU_STR_CA2;
  volatile uint32_t CAU_STR_CA3;
  volatile uint32_t CAU_STR_CA4;
  volatile uint32_t CAU_STR_CA5;
  volatile uint32_t CAU_STR_CA6;
  volatile uint32_t CAU_STR_CA7;
  volatile uint32_t CAU_STR_CA8;
  volatile uint32_t RESERVED_8AC[5];
  volatile uint32_t CAU_ADR_CASR;
  volatile uint32_t CAU_ADR_CAA;
  volatile uint32_t CAU_ADR_CA0;
  volatile uint32_t CAU_ADR_CA1;
  volatile uint32_t CAU_ADR_CA2;
  volatile uint32_t CAU_ADR_CA3;
  volatile uint32_t CAU_ADR_CA4;
  volatile uint32_t CAU_ADR_CA5;
  volatile uint32_t CAU_ADR_CA6;
  volatile uint32_t CAU_ADR_CA7;
  volatile uint32_t CAU_ADR_CA8;
  volatile uint32_t RESERVED_8EC[5];
  volatile uint32_t CAU_RADR_CASR;
  volatile uint32_t CAU_RADR_CAA;
  volatile uint32_t CAU_RADR_CA0;
  volatile uint32_t CAU_RADR_CA1;
  volatile uint32_t CAU_RADR_CA2;
  volatile uint32_t CAU_RADR_CA3;
  volatile uint32_t CAU_RADR_CA4;
  volatile uint32_t CAU_RADR_CA5;
  volatile uint32_t CAU_RADR_CA6;
  volatile uint32_t CAU_RADR_CA7;
  volatile uint32_t CAU_RADR_CA8;
  volatile uint32_t RESERVED_92C[21];
  volatile uint32_t CAU_XOR_CASR;
  volatile uint32_t CAU_XOR_CAA;
  volatile uint32_t CAU_XOR_CA0;
  volatile uint32_t CAU_XOR_CA1;
  volatile uint32_t CAU_XOR_CA2;
  volatile uint32_t CAU_XOR_CA3;
  volatile uint32_t CAU_XOR_CA4;
  volatile uint32_t CAU_XOR_CA5;
  volatile uint32_t CAU_XOR_CA6;
  volatile uint32_t CAU_XOR_CA7;
  volatile uint32_t CAU_XOR_CA8;
  volatile uint32_t RESERVED_9AC[5];
  volatile uint32_t CAU_ROTL_CASR;
  volatile uint32_t CAU_ROTL_CAA;
  volatile uint32_t CAU_ROTL_CA0;
  volatile uint32_t CAU_ROTL_CA1;
  volatile uint32_t CAU_ROTL_CA2;
  volatile uint32_t CAU_ROTL_CA3;
  volatile uint32_t CAU_ROTL_CA4;
  volatile uint32_t CAU_ROTL_CA5;
  volatile uint32_t CAU_ROTL_CA6;
  volatile uint32_t CAU_ROTL_CA7;
  volatile uint32_t CAU_ROTL_CA8;
  volatile uint32_t RESERVED_9EC[69];
  volatile uint32_t CAU_AESC_CASR;
  volatile uint32_t CAU_AESC_CAA;
  volatile uint32_t CAU_AESC_CA0;
  volatile uint32_t CAU_AESC_CA1;
  volatile uint32_t CAU_AESC_CA2;
  volatile uint32_t CAU_AESC_CA3;
  volatile uint32_t CAU_AESC_CA4;
  volatile uint32_t CAU_AESC_CA5;
  volatile uint32_t CAU_AESC_CA6;
  volatile uint32_t CAU_AESC_CA7;
  volatile uint32_t CAU_AESC_CA8;
  volatile uint32_t RESERVED_B2C[5];
  volatile uint32_t CAU_AESIC_CASR;
  volatile uint32_t CAU_AESIC_CAA;
  volatile uint32_t CAU_AESIC_CA0;
  volatile uint32_t CAU_AESIC_CA1;
  volatile uint32_t CAU_AESIC_CA2;
  volatile uint32_t CAU_AESIC_CA3;
  volatile uint32_t CAU_AESIC_CA4;
  volatile uint32_t CAU_AESIC_CA5;
  volatile uint32_t CAU_AESIC_CA6;
  volatile uint32_t CAU_AESIC_CA7;
  volatile uint32_t CAU_AESIC_CA8;
} zl_cau_t;

#define ZL_CAU ((zl_cau_t *)0xF0005000u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */
#define ZL_PORT_G 6u /* 与编译器的字母序编号一致 */
#define ZL_PORT_H 7u /* 与编译器的字母序编号一致 */
#define ZL_PORT_I 8u /* 与编译器的字母序编号一致 */
#define ZL_PORT_J 9u /* 与编译器的字母序编号一致 */
#define ZL_PORT_K 10u /* 与编译器的字母序编号一致 */
#define ZL_PORT_L 11u /* 与编译器的字母序编号一致 */
#define ZL_PORT_M 12u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
