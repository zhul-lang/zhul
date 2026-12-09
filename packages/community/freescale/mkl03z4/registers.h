/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MKL03Z4（CPU CM0PLUS，优先级位宽 2） */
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
  volatile uint32_t RESERVED_0;
} zl_ftfa_t;

/* FTFA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FSTAT@0x0(8 位)、FCNFG@0x1(8 位)、FSEC@0x2(8 位)、FOPT@0x3(8 位)、FCCOB3@0x4(8 位)、FCCOB2@0x5(8 位)、FCCOB1@0x6(8 位)、FCCOB0@0x7(8 位)、FCCOB7@0x8(8 位)、FCCOB6@0x9(8 位)、FCCOB5@0xA(8 位)、FCCOB4@0xB(8 位)、FCCOBB@0xC(8 位)、FCCOBA@0xD(8 位)、FCCOB9@0xE(8 位)、FCCOB8@0xF(8 位)、FPROT3@0x10(8 位)、FPROT2@0x11(8 位)、FPROT1@0x12(8 位)、FPROT0@0x13(8 位)
 */
#define ZL_FTFA ((zl_ftfa_t *)0x40020000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t RESERVED_1C[13];
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_54[12];
  volatile uint32_t CONF;
} zl_tpm0_t;

#define ZL_TPM0 ((zl_tpm0_t *)0x40038000u)
#define ZL_TPM1 ((zl_tpm0_t *)0x40039000u)
typedef struct {
  volatile uint32_t SC1A;
  volatile uint32_t SC1B;
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t RA;
  volatile uint32_t RB;
  volatile uint32_t CV1;
  volatile uint32_t CV2;
  volatile uint32_t SC2;
  volatile uint32_t SC3;
  volatile uint32_t OFS;
  volatile uint32_t PG;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CLPD;
  volatile uint32_t CLPS;
  volatile uint32_t CLP4;
  volatile uint32_t CLP3;
  volatile uint32_t CLP2;
  volatile uint32_t CLP1;
  volatile uint32_t CLP0;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x4003B000u)
typedef struct {
  volatile uint32_t TSR;
  volatile uint32_t TPR;
  volatile uint32_t TAR;
  volatile uint32_t TCR;
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t LR;
  volatile uint32_t IER;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x4003D000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t PSR;
  volatile uint32_t CMR;
  volatile uint32_t CNR;
} zl_lptmr0_t;

#define ZL_LPTMR0 ((zl_lptmr0_t *)0x40040000u)
typedef struct {
  volatile uint32_t REG0;
  volatile uint32_t REG1;
  volatile uint32_t REG2;
  volatile uint32_t REG3;
} zl_rfsys_t;

#define ZL_RFSYS ((zl_rfsys_t *)0x40041000u)
typedef struct {
  volatile uint32_t SOPT1;
  volatile uint32_t RESERVED_4[1024];
  volatile uint32_t SOPT2;
  volatile uint32_t RESERVED_1008;
  volatile uint32_t SOPT4;
  volatile uint32_t SOPT5;
  volatile uint32_t RESERVED_1014;
  volatile uint32_t SOPT7;
  volatile uint32_t RESERVED_101C[2];
  volatile uint32_t SDID;
  volatile uint32_t RESERVED_1028[3];
  volatile uint32_t SCGC4;
  volatile uint32_t SCGC5;
  volatile uint32_t SCGC6;
  volatile uint32_t RESERVED_1040;
  volatile uint32_t CLKDIV1;
  volatile uint32_t RESERVED_1048;
  volatile uint32_t FCFG1;
  volatile uint32_t FCFG2;
  volatile uint32_t RESERVED_1054;
  volatile uint32_t UIDMH;
  volatile uint32_t UIDML;
  volatile uint32_t UIDL;
  volatile uint32_t RESERVED_1064[39];
  volatile uint32_t COPC;
  volatile uint32_t SRVCOP;
} zl_sim_t;

#define ZL_SIM ((zl_sim_t *)0x40047000u)
typedef struct {
  volatile uint32_t PCR0;
  volatile uint32_t PCR1;
  volatile uint32_t PCR2;
  volatile uint32_t PCR3;
  volatile uint32_t PCR4;
  volatile uint32_t PCR5;
  volatile uint32_t PCR6;
  volatile uint32_t PCR7;
  volatile uint32_t PCR8;
  volatile uint32_t PCR9;
  volatile uint32_t PCR10;
  volatile uint32_t PCR11;
  volatile uint32_t PCR12;
  volatile uint32_t PCR13;
  volatile uint32_t PCR14;
  volatile uint32_t PCR15;
  volatile uint32_t PCR16;
  volatile uint32_t PCR17;
  volatile uint32_t PCR18;
  volatile uint32_t PCR19;
  volatile uint32_t PCR20;
  volatile uint32_t PCR21;
  volatile uint32_t PCR22;
  volatile uint32_t PCR23;
  volatile uint32_t PCR24;
  volatile uint32_t PCR25;
  volatile uint32_t PCR26;
  volatile uint32_t PCR27;
  volatile uint32_t PCR28;
  volatile uint32_t PCR29;
  volatile uint32_t PCR30;
  volatile uint32_t PCR31;
  volatile uint32_t GPCLR;
  volatile uint32_t GPCHR;
  volatile uint32_t RESERVED_88[6];
  volatile uint32_t ISFR;
} zl_porta_t;

#define ZL_PORTA ((zl_porta_t *)0x40049000u)
#define ZL_PORTB ((zl_porta_t *)0x4004A000u)
typedef struct {
  volatile uint32_t BAUD;
  volatile uint32_t STAT;
  volatile uint32_t CTRL;
  volatile uint32_t DATA;
  volatile uint32_t MATCH;
} zl_lpuart0_t;

#define ZL_LPUART0 ((zl_lpuart0_t *)0x40054000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_mcg_t;

/* MCG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   C1@0x0(8 位)、C2@0x1(8 位)、S@0x6(8 位)、SC@0x8(8 位)、MC@0x18(8 位)
 */
#define ZL_MCG ((zl_mcg_t *)0x40064000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_osc_t;

/* OSC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR@0x0(8 位)
 */
#define ZL_OSC ((zl_osc_t *)0x40065000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_i2c0_t;

/* I2C0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   A1@0x0(8 位)、F@0x1(8 位)、C1@0x2(8 位)、S@0x3(8 位)、D@0x4(8 位)、C2@0x5(8 位)、FLT@0x6(8 位)、RA@0x7(8 位)、SMB@0x8(8 位)、A2@0x9(8 位)、SLTH@0xA(8 位)、SLTL@0xB(8 位)、S2@0xC(8 位)
 */
#define ZL_I2C0 ((zl_i2c0_t *)0x40066000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cmp0_t;

/* CMP0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR0@0x0(8 位)、CR1@0x1(8 位)、FPR@0x2(8 位)、SCR@0x3(8 位)、DACCR@0x4(8 位)、MUXCR@0x5(8 位)
 */
#define ZL_CMP0 ((zl_cmp0_t *)0x40073000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_vref_t;

/* VREF：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TRM@0x0(8 位)、SC@0x1(8 位)
 */
#define ZL_VREF ((zl_vref_t *)0x40074000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   S@0x0(8 位)、BR@0x1(8 位)、C2@0x2(8 位)、C1@0x3(8 位)、M@0x4(8 位)、D@0x6(8 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x40076000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_llwu_t;

/* LLWU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PE1@0x0(8 位)、PE2@0x1(8 位)、ME@0x2(8 位)、F1@0x3(8 位)、F3@0x4(8 位)、FILT1@0x5(8 位)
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
} zl_rcm_t;

/* RCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SRS0@0x0(8 位)、SRS1@0x1(8 位)、RPFC@0x4(8 位)、RPFW@0x5(8 位)、FM@0x6(8 位)、MR@0x7(8 位)、SSRS0@0x8(8 位)、SSRS1@0x9(8 位)
 */
#define ZL_RCM ((zl_rcm_t *)0x4007F000u)
typedef struct {
  volatile uint32_t PDOR;
  volatile uint32_t PSOR;
  volatile uint32_t PCOR;
  volatile uint32_t PTOR;
  volatile uint32_t PDIR;
  volatile uint32_t PDDR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x400FF000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x400FF040u)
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
  volatile uint32_t RESERVED_10[12];
  volatile uint32_t CPO;
} zl_mcm_t;

/* MCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PLASC@0x8(16 位)、PLAMC@0xA(16 位)
 */
#define ZL_MCM ((zl_mcm_t *)0xF0003000u)
#define ZL_FGPIOA ((zl_gpioa_t *)0xF8000000u)
#define ZL_FGPIOB ((zl_gpioa_t *)0xF8000040u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
