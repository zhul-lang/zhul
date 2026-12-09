/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MK10D5（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfl_flashconfig_t;

/* FTFL_FlashConfig：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BACKKEY3@0x0(8 位)、BACKKEY2@0x1(8 位)、BACKKEY1@0x2(8 位)、BACKKEY0@0x3(8 位)、BACKKEY7@0x4(8 位)、BACKKEY6@0x5(8 位)、BACKKEY5@0x6(8 位)、BACKKEY4@0x7(8 位)、FPROT3@0x8(8 位)、FPROT2@0x9(8 位)、FPROT1@0xA(8 位)、FPROT0@0xB(8 位)、FSEC@0xC(8 位)、FOPT@0xD(8 位)、FEPROT@0xE(8 位)、FDPROT@0xF(8 位)
 */
#define ZL_FTFL_FlashConfig ((zl_ftfl_flashconfig_t *)0x00000400u)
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
  volatile uint32_t RESERVED_38[1010];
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
} zl_dma_t;

/* DMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CEEI@0x18(8 位)、SEEI@0x19(8 位)、CERQ@0x1A(8 位)、SERQ@0x1B(8 位)、CDNE@0x1C(8 位)、SSRT@0x1D(8 位)、CERR@0x1E(8 位)、CINT@0x1F(8 位)、DCHPRI3@0x100(8 位)、DCHPRI2@0x101(8 位)、DCHPRI1@0x102(8 位)、DCHPRI0@0x103(8 位)、TCD0_SOFF@0x1004(16 位)、TCD0_ATTR@0x1006(16 位)、TCD0_DOFF@0x1014(16 位)、TCD0_CITER_ELINKNO@0x1016(16 位)、TCD0_CITER_ELINKYES@0x1016(16 位)、TCD0_CSR@0x101C(16 位)、TCD0_BITER_ELINKNO@0x101E(16 位)、TCD0_BITER_ELINKYES@0x101E(16 位)、TCD1_SOFF@0x1024(16 位)、TCD1_ATTR@0x1026(16 位)、TCD1_DOFF@0x1034(16 位)、TCD1_CITER_ELINKNO@0x1036(16 位)、TCD1_CITER_ELINKYES@0x1036(16 位)、TCD1_CSR@0x103C(16 位)、TCD1_BITER_ELINKNO@0x103E(16 位)、TCD1_BITER_ELINKYES@0x103E(16 位)、TCD2_SOFF@0x1044(16 位)、TCD2_ATTR@0x1046(16 位)、TCD2_DOFF@0x1054(16 位)、TCD2_CITER_ELINKNO@0x1056(16 位)、TCD2_CITER_ELINKYES@0x1056(16 位)、TCD2_CSR@0x105C(16 位)、TCD2_BITER_ELINKNO@0x105E(16 位)、TCD2_BITER_ELINKYES@0x105E(16 位)、TCD3_SOFF@0x1064(16 位)、TCD3_ATTR@0x1066(16 位)、TCD3_DOFF@0x1074(16 位)、TCD3_CITER_ELINKNO@0x1076(16 位)、TCD3_CITER_ELINKYES@0x1076(16 位)、TCD3_CSR@0x107C(16 位)、TCD3_BITER_ELINKNO@0x107E(16 位)、TCD3_BITER_ELINKYES@0x107E(16 位)
 */
#define ZL_DMA ((zl_dma_t *)0x40008000u)
typedef struct {
  volatile uint32_t PFAPR;
  volatile uint32_t PFB0CR;
  volatile uint32_t RESERVED_8[62];
  volatile uint32_t TAGVDW0S0;
  volatile uint32_t TAGVDW0S1;
  volatile uint32_t RESERVED_108[6];
  volatile uint32_t TAGVDW1S0;
  volatile uint32_t TAGVDW1S1;
  volatile uint32_t RESERVED_128[6];
  volatile uint32_t TAGVDW2S0;
  volatile uint32_t TAGVDW2S1;
  volatile uint32_t RESERVED_148[6];
  volatile uint32_t TAGVDW3S0;
  volatile uint32_t TAGVDW3S1;
  volatile uint32_t RESERVED_168[39];
  volatile uint32_t DATAW0S0;
  volatile uint32_t RESERVED_208;
  volatile uint32_t DATAW0S1;
  volatile uint32_t RESERVED_210[13];
  volatile uint32_t DATAW1S0;
  volatile uint32_t RESERVED_248;
  volatile uint32_t DATAW1S1;
  volatile uint32_t RESERVED_250[13];
  volatile uint32_t DATAW2S0;
  volatile uint32_t RESERVED_288;
  volatile uint32_t DATAW2S1;
  volatile uint32_t RESERVED_290[13];
  volatile uint32_t DATAW3S0;
  volatile uint32_t RESERVED_2C8;
  volatile uint32_t DATAW3S1;
} zl_fmc_t;

#define ZL_FMC ((zl_fmc_t *)0x4001F000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfl_t;

/* FTFL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FSTAT@0x0(8 位)、FCNFG@0x1(8 位)、FSEC@0x2(8 位)、FOPT@0x3(8 位)、FCCOB3@0x4(8 位)、FCCOB2@0x5(8 位)、FCCOB1@0x6(8 位)、FCCOB0@0x7(8 位)、FCCOB7@0x8(8 位)、FCCOB6@0x9(8 位)、FCCOB5@0xA(8 位)、FCCOB4@0xB(8 位)、FCCOBB@0xC(8 位)、FCCOBA@0xD(8 位)、FCCOB9@0xE(8 位)、FCCOB8@0xF(8 位)、FPROT3@0x10(8 位)、FPROT2@0x11(8 位)、FPROT1@0x12(8 位)、FPROT0@0x13(8 位)、FEPROT@0x16(8 位)、FDPROT@0x17(8 位)
 */
#define ZL_FTFL ((zl_ftfl_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dmamux_t;

/* DMAMUX：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CHCFG0@0x0(8 位)、CHCFG1@0x1(8 位)、CHCFG2@0x2(8 位)、CHCFG3@0x3(8 位)
 */
#define ZL_DMAMUX ((zl_dmamux_t *)0x40021000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t TCR;
  union {
    volatile uint32_t CTAR0;
    volatile uint32_t CTAR_SLAVE;
  };
  volatile uint32_t CTAR1;
  volatile uint32_t RESERVED_14[6];
  volatile uint32_t SR;
  volatile uint32_t RSER;
  union {
    volatile uint32_t PUSHR;
    volatile uint32_t PUSHR_SLAVE;
  };
  volatile uint32_t POPR;
  volatile uint32_t TXFR0;
  volatile uint32_t TXFR1;
  volatile uint32_t TXFR2;
  volatile uint32_t TXFR3;
  volatile uint32_t RESERVED_4C[12];
  volatile uint32_t RXFR0;
  volatile uint32_t RXFR1;
  volatile uint32_t RXFR2;
  volatile uint32_t RXFR3;
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x4002C000u)
typedef struct {
  volatile uint32_t TCSR;
  volatile uint32_t TCR1;
  volatile uint32_t TCR2;
  volatile uint32_t TCR3;
  volatile uint32_t TCR4;
  volatile uint32_t TCR5;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t TDR0;
  volatile uint32_t TDR1;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t TFR0;
  volatile uint32_t TFR1;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t TMR;
  volatile uint32_t RESERVED_64[7];
  volatile uint32_t RCSR;
  volatile uint32_t RCR1;
  volatile uint32_t RCR2;
  volatile uint32_t RCR3;
  volatile uint32_t RCR4;
  volatile uint32_t RCR5;
  volatile uint32_t RESERVED_98[2];
  volatile uint32_t RDR0;
  volatile uint32_t RDR1;
  volatile uint32_t RESERVED_A8[6];
  volatile uint32_t RFR0;
  volatile uint32_t RFR1;
  volatile uint32_t RESERVED_C8[6];
  volatile uint32_t RMR;
  volatile uint32_t RESERVED_E4[7];
  volatile uint32_t MCR;
  volatile uint32_t MDR;
} zl_i2s0_t;

#define ZL_I2S0 ((zl_i2s0_t *)0x4002F000u)
typedef struct {
  volatile uint32_t CRC;
  volatile uint32_t GPOLY;
  volatile uint32_t CTRL;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CRCL@0x0(16 位)、CRCLL@0x0(8 位)、CRCLU@0x1(8 位)、CRCH@0x2(16 位)、CRCHL@0x2(8 位)、CRCHU@0x3(8 位)、GPOLYL@0x4(16 位)、GPOLYLL@0x4(8 位)、GPOLYLU@0x5(8 位)、GPOLYH@0x6(16 位)、GPOLYHL@0x6(8 位)、GPOLYHU@0x7(8 位)、CTRLHU@0xB(8 位)
 */
#define ZL_CRC ((zl_crc_t *)0x40032000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t MOD;
  volatile uint32_t CNT;
  volatile uint32_t IDLY;
  volatile uint32_t CHC1;
  volatile uint32_t CHS;
  volatile uint32_t CHDLY0;
  volatile uint32_t CHDLY1;
  volatile uint32_t RESERVED_20[92];
  volatile uint32_t POEN;
  volatile uint32_t PO0DLY;
  volatile uint32_t PO1DLY;
} zl_pdb0_t;

#define ZL_PDB0 ((zl_pdb0_t *)0x40036000u)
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
  volatile uint32_t LDVAL2;
  volatile uint32_t CVAL2;
  volatile uint32_t TCTRL2;
  volatile uint32_t TFLG2;
  volatile uint32_t LDVAL3;
  volatile uint32_t CVAL3;
  volatile uint32_t TCTRL3;
  volatile uint32_t TFLG3;
} zl_pit_t;

#define ZL_PIT ((zl_pit_t *)0x40037000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t C2SC;
  volatile uint32_t C2V;
  volatile uint32_t C3SC;
  volatile uint32_t C3V;
  volatile uint32_t C4SC;
  volatile uint32_t C4V;
  volatile uint32_t C5SC;
  volatile uint32_t C5V;
  volatile uint32_t C6SC;
  volatile uint32_t C6V;
  volatile uint32_t C7SC;
  volatile uint32_t C7V;
  volatile uint32_t CNTIN;
  volatile uint32_t STATUS;
  volatile uint32_t MODE;
  volatile uint32_t SYNC;
  volatile uint32_t OUTINIT;
  volatile uint32_t OUTMASK;
  volatile uint32_t COMBINE;
  volatile uint32_t DEADTIME;
  volatile uint32_t EXTTRIG;
  volatile uint32_t POL;
  volatile uint32_t FMS;
  volatile uint32_t FILTER;
  volatile uint32_t FLTCTRL;
  volatile uint32_t QDCTRL;
  volatile uint32_t CONF;
  volatile uint32_t FLTPOL;
  volatile uint32_t SYNCONF;
  volatile uint32_t INVCTRL;
  volatile uint32_t SWOCTRL;
  volatile uint32_t PWMLOAD;
} zl_ftm0_t;

#define ZL_FTM0 ((zl_ftm0_t *)0x40038000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t RESERVED_1C[12];
  volatile uint32_t CNTIN;
  volatile uint32_t STATUS;
  volatile uint32_t MODE;
  volatile uint32_t SYNC;
  volatile uint32_t OUTINIT;
  volatile uint32_t OUTMASK;
  volatile uint32_t COMBINE;
  volatile uint32_t DEADTIME;
  volatile uint32_t EXTTRIG;
  volatile uint32_t POL;
  volatile uint32_t FMS;
  volatile uint32_t FILTER;
  volatile uint32_t FLTCTRL;
  volatile uint32_t QDCTRL;
  volatile uint32_t CONF;
  volatile uint32_t FLTPOL;
  volatile uint32_t SYNCONF;
  volatile uint32_t INVCTRL;
  volatile uint32_t SWOCTRL;
  volatile uint32_t PWMLOAD;
} zl_ftm1_t;

#define ZL_FTM1 ((zl_ftm1_t *)0x40039000u)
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
  volatile uint32_t MG;
  volatile uint32_t CLPD;
  volatile uint32_t CLPS;
  volatile uint32_t CLP4;
  volatile uint32_t CLP3;
  volatile uint32_t CLP2;
  volatile uint32_t CLP1;
  volatile uint32_t CLP0;
  volatile uint32_t RESERVED_50;
  volatile uint32_t CLMD;
  volatile uint32_t CLMS;
  volatile uint32_t CLM4;
  volatile uint32_t CLM3;
  volatile uint32_t CLM2;
  volatile uint32_t CLM1;
  volatile uint32_t CLM0;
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
  volatile uint32_t RESERVED_20[504];
  volatile uint32_t WAR;
  volatile uint32_t RAR;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x4003D000u)
typedef struct {
  volatile uint32_t REG0;
  volatile uint32_t REG1;
  volatile uint32_t REG2;
  volatile uint32_t REG3;
  volatile uint32_t REG4;
  volatile uint32_t REG5;
  volatile uint32_t REG6;
  volatile uint32_t REG7;
} zl_rfvbat_t;

#define ZL_RFVBAT ((zl_rfvbat_t *)0x4003E000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t PSR;
  volatile uint32_t CMR;
  volatile uint32_t CNR;
} zl_lptmr0_t;

#define ZL_LPTMR0 ((zl_lptmr0_t *)0x40040000u)
#define ZL_RFSYS ((zl_rfvbat_t *)0x40041000u)
typedef struct {
  volatile uint32_t GENCS;
  volatile uint32_t SCANC;
  volatile uint32_t PEN;
  volatile uint32_t WUCNTR;
  volatile uint32_t RESERVED_10[60];
  volatile uint32_t CNTR1;
  volatile uint32_t CNTR3;
  volatile uint32_t CNTR5;
  volatile uint32_t CNTR7;
  volatile uint32_t CNTR9;
  volatile uint32_t CNTR11;
  volatile uint32_t CNTR13;
  volatile uint32_t CNTR15;
  volatile uint32_t THRESHOLD;
} zl_tsi0_t;

#define ZL_TSI0 ((zl_tsi0_t *)0x40045000u)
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
  volatile uint32_t SCGC7;
  volatile uint32_t CLKDIV1;
  volatile uint32_t CLKDIV2;
  volatile uint32_t FCFG1;
  volatile uint32_t FCFG2;
  volatile uint32_t UIDH;
  volatile uint32_t UIDMH;
  volatile uint32_t UIDML;
  volatile uint32_t UIDL;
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
#define ZL_PORTC ((zl_porta_t *)0x4004B000u)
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
  volatile uint32_t RESERVED_A4[7];
  volatile uint32_t DFER;
  volatile uint32_t DFCR;
  volatile uint32_t DFWR;
} zl_portd_t;

#define ZL_PORTD ((zl_portd_t *)0x4004C000u)
#define ZL_PORTE ((zl_porta_t *)0x4004D000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wdog_t;

/* WDOG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   STCTRLH@0x0(16 位)、STCTRLL@0x2(16 位)、TOVALH@0x4(16 位)、TOVALL@0x6(16 位)、WINH@0x8(16 位)、WINL@0xA(16 位)、REFRESH@0xC(16 位)、UNLOCK@0xE(16 位)、TMROUTH@0x10(16 位)、TMROUTL@0x12(16 位)、RSTCNT@0x14(16 位)、PRESC@0x16(16 位)
 */
#define ZL_WDOG ((zl_wdog_t *)0x40052000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ewm_t;

/* EWM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SERV@0x1(8 位)、CMPL@0x2(8 位)、CMPH@0x3(8 位)
 */
#define ZL_EWM ((zl_ewm_t *)0x40061000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cmt_t;

/* CMT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CGH1@0x0(8 位)、CGL1@0x1(8 位)、CGH2@0x2(8 位)、CGL2@0x3(8 位)、OC@0x4(8 位)、MSC@0x5(8 位)、CMD1@0x6(8 位)、CMD2@0x7(8 位)、CMD3@0x8(8 位)、CMD4@0x9(8 位)、PPS@0xA(8 位)、DMA@0xB(8 位)
 */
#define ZL_CMT ((zl_cmt_t *)0x40062000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_mcg_t;

/* MCG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   C1@0x0(8 位)、C2@0x1(8 位)、C3@0x2(8 位)、C4@0x3(8 位)、C5@0x4(8 位)、C6@0x5(8 位)、S@0x6(8 位)、SC@0x8(8 位)、ATCVH@0xA(8 位)、ATCVL@0xB(8 位)、C7@0xC(8 位)、C8@0xD(8 位)
 */
#define ZL_MCG ((zl_mcg_t *)0x40064000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_osc0_t;

/* OSC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR@0x0(8 位)
 */
#define ZL_OSC0 ((zl_osc0_t *)0x40065000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_i2c0_t;

/* I2C0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   A1@0x0(8 位)、F@0x1(8 位)、C1@0x2(8 位)、S@0x3(8 位)、D@0x4(8 位)、C2@0x5(8 位)、FLT@0x6(8 位)、RA@0x7(8 位)、SMB@0x8(8 位)、A2@0x9(8 位)、SLTH@0xA(8 位)、SLTL@0xB(8 位)
 */
#define ZL_I2C0 ((zl_i2c0_t *)0x40066000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart0_t;

/* UART0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)、MA1@0x8(8 位)、MA2@0x9(8 位)、C4@0xA(8 位)、C5@0xB(8 位)、ED@0xC(8 位)、MODEM@0xD(8 位)、IR@0xE(8 位)、PFIFO@0x10(8 位)、CFIFO@0x11(8 位)、SFIFO@0x12(8 位)、TWFIFO@0x13(8 位)、TCFIFO@0x14(8 位)、RWFIFO@0x15(8 位)、RCFIFO@0x16(8 位)、C7816@0x18(8 位)、IE7816@0x19(8 位)、IS7816@0x1A(8 位)、WP7816T0@0x1B(8 位)、WP7816T1@0x1B(8 位)、WN7816@0x1C(8 位)、WF7816@0x1D(8 位)、ET7816@0x1E(8 位)、TL7816@0x1F(8 位)、C6@0x21(8 位)、PCTH@0x22(8 位)、PCTL@0x23(8 位)、B1T@0x24(8 位)、SDTH@0x25(8 位)、SDTL@0x26(8 位)、PRE@0x27(8 位)、TPL@0x28(8 位)、IE@0x29(8 位)、WB@0x2A(8 位)、S3@0x2B(8 位)、S4@0x2C(8 位)、RPL@0x2D(8 位)、RPREL@0x2E(8 位)、CPW@0x2F(8 位)、RIDT@0x30(8 位)、TIDT@0x31(8 位)
 */
#define ZL_UART0 ((zl_uart0_t *)0x4006A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart1_t;

/* UART1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)、MA1@0x8(8 位)、MA2@0x9(8 位)、C4@0xA(8 位)、C5@0xB(8 位)、ED@0xC(8 位)、MODEM@0xD(8 位)、IR@0xE(8 位)、PFIFO@0x10(8 位)、CFIFO@0x11(8 位)、SFIFO@0x12(8 位)、TWFIFO@0x13(8 位)、TCFIFO@0x14(8 位)、RWFIFO@0x15(8 位)、RCFIFO@0x16(8 位)
 */
#define ZL_UART1 ((zl_uart1_t *)0x4006B000u)
#define ZL_UART2 ((zl_uart1_t *)0x4006C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cmp0_t;

/* CMP0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR0@0x0(8 位)、CR1@0x1(8 位)、FPR@0x2(8 位)、SCR@0x3(8 位)、DACCR@0x4(8 位)、MUXCR@0x5(8 位)
 */
#define ZL_CMP0 ((zl_cmp0_t *)0x40073000u)
#define ZL_CMP1 ((zl_cmp0_t *)0x40073008u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_vref_t;

/* VREF：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TRM@0x0(8 位)、SC@0x1(8 位)
 */
#define ZL_VREF ((zl_vref_t *)0x40074000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_llwu_t;

/* LLWU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PE1@0x0(8 位)、PE2@0x1(8 位)、PE3@0x2(8 位)、PE4@0x3(8 位)、ME@0x4(8 位)、F1@0x5(8 位)、F2@0x6(8 位)、F3@0x7(8 位)、FILT1@0x8(8 位)、FILT2@0x9(8 位)、RST@0xA(8 位)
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
   PMPROT@0x0(8 位)、PMCTRL@0x1(8 位)、VLLSCTRL@0x2(8 位)、PMSTAT@0x3(8 位)
 */
#define ZL_SMC ((zl_smc_t *)0x4007E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rcm_t;

/* RCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SRS0@0x0(8 位)、SRS1@0x1(8 位)、RPFC@0x4(8 位)、RPFW@0x5(8 位)、MR@0x7(8 位)
 */
#define ZL_RCM ((zl_rcm_t *)0x4007F000u)
typedef struct {
  volatile uint32_t PDOR;
  volatile uint32_t PSOR;
  volatile uint32_t PCOR;
  volatile uint32_t PTOR;
  volatile uint32_t PDIR;
  volatile uint32_t PDDR;
} zl_pta_t;

#define ZL_PTA ((zl_pta_t *)0x400FF000u)
#define ZL_PTB ((zl_pta_t *)0x400FF040u)
#define ZL_PTC ((zl_pta_t *)0x400FF080u)
#define ZL_PTD ((zl_pta_t *)0x400FF0C0u)
#define ZL_PTE ((zl_pta_t *)0x400FF100u)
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
  volatile uint32_t AFSR;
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
   NVICIP0@0x300(8 位)、NVICIP1@0x301(8 位)、NVICIP2@0x302(8 位)、NVICIP3@0x303(8 位)、NVICIP4@0x304(8 位)、NVICIP5@0x305(8 位)、NVICIP6@0x306(8 位)、NVICIP7@0x307(8 位)、NVICIP8@0x308(8 位)、NVICIP9@0x309(8 位)、NVICIP10@0x30A(8 位)、NVICIP11@0x30B(8 位)、NVICIP12@0x30C(8 位)、NVICIP13@0x30D(8 位)、NVICIP14@0x30E(8 位)、NVICIP15@0x30F(8 位)、NVICIP16@0x310(8 位)、NVICIP17@0x311(8 位)、NVICIP18@0x312(8 位)、NVICIP19@0x313(8 位)、NVICIP20@0x314(8 位)、NVICIP21@0x315(8 位)、NVICIP22@0x316(8 位)、NVICIP23@0x317(8 位)、NVICIP24@0x318(8 位)、NVICIP25@0x319(8 位)、NVICIP26@0x31A(8 位)、NVICIP27@0x31B(8 位)、NVICIP28@0x31C(8 位)、NVICIP29@0x31D(8 位)、NVICIP30@0x31E(8 位)、NVICIP31@0x31F(8 位)、NVICIP32@0x320(8 位)、NVICIP33@0x321(8 位)、NVICIP34@0x322(8 位)、NVICIP35@0x323(8 位)、NVICIP36@0x324(8 位)、NVICIP37@0x325(8 位)、NVICIP38@0x326(8 位)、NVICIP39@0x327(8 位)、NVICIP40@0x328(8 位)、NVICIP41@0x329(8 位)、NVICIP42@0x32A(8 位)、NVICIP43@0x32B(8 位)、NVICIP44@0x32C(8 位)、NVICIP45@0x32D(8 位)、NVICIP46@0x32E(8 位)、NVICIP47@0x32F(8 位)、NVICIP48@0x330(8 位)、NVICIP49@0x331(8 位)、NVICIP50@0x332(8 位)、NVICIP51@0x333(8 位)、NVICIP52@0x334(8 位)、NVICIP53@0x335(8 位)、NVICIP54@0x336(8 位)、NVICIP55@0x337(8 位)、NVICIP56@0x338(8 位)、NVICIP57@0x339(8 位)、NVICIP58@0x33A(8 位)、NVICIP59@0x33B(8 位)、NVICIP60@0x33C(8 位)、NVICIP61@0x33D(8 位)、NVICIP62@0x33E(8 位)、NVICIP63@0x33F(8 位)、NVICIP64@0x340(8 位)、NVICIP65@0x341(8 位)、NVICIP66@0x342(8 位)、NVICIP67@0x343(8 位)、NVICIP68@0x344(8 位)、NVICIP69@0x345(8 位)、NVICIP70@0x346(8 位)、NVICIP71@0x347(8 位)、NVICIP72@0x348(8 位)、NVICIP73@0x349(8 位)、NVICIP74@0x34A(8 位)、NVICIP75@0x34B(8 位)、NVICIP76@0x34C(8 位)、NVICIP77@0x34D(8 位)、NVICIP78@0x34E(8 位)、NVICIP79@0x34F(8 位)、NVICIP80@0x350(8 位)、NVICIP81@0x351(8 位)、NVICIP82@0x352(8 位)、NVICIP83@0x353(8 位)、NVICIP84@0x354(8 位)、NVICIP85@0x355(8 位)、NVICIP86@0x356(8 位)、NVICIP87@0x357(8 位)、NVICIP88@0x358(8 位)、NVICIP89@0x359(8 位)、NVICIP90@0x35A(8 位)、NVICIP91@0x35B(8 位)、NVICIP92@0x35C(8 位)、NVICIP93@0x35D(8 位)、NVICIP94@0x35E(8 位)、NVICIP95@0x35F(8 位)、NVICIP96@0x360(8 位)、NVICIP97@0x361(8 位)、NVICIP98@0x362(8 位)、NVICIP99@0x363(8 位)、NVICIP100@0x364(8 位)、NVICIP101@0x365(8 位)、NVICIP102@0x366(8 位)、NVICIP103@0x367(8 位)、NVICIP104@0x368(8 位)、NVICIP105@0x369(8 位)
 */
#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)

#endif /* ZL_CHIP_REGISTERS_H */
