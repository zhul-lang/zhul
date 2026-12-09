/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MKV11Z7（CPU CM0PLUS，优先级位宽 2） */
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
} zl_dma_t;

/* DMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CEEI@0x18(8 位)、SEEI@0x19(8 位)、CERQ@0x1A(8 位)、SERQ@0x1B(8 位)、CDNE@0x1C(8 位)、SSRT@0x1D(8 位)、CERR@0x1E(8 位)、CINT@0x1F(8 位)、DCHPRI3@0x100(8 位)、DCHPRI2@0x101(8 位)、DCHPRI1@0x102(8 位)、DCHPRI0@0x103(8 位)、DCHPRI7@0x104(8 位)、DCHPRI6@0x105(8 位)、DCHPRI5@0x106(8 位)、DCHPRI4@0x107(8 位)、TCD0_SOFF@0x1004(16 位)、TCD0_ATTR@0x1006(16 位)、TCD0_DOFF@0x1014(16 位)、TCD0_CITER_ELINKNO@0x1016(16 位)、TCD0_CITER_ELINKYES@0x1016(16 位)、TCD0_CSR@0x101C(16 位)、TCD0_BITER_ELINKNO@0x101E(16 位)、TCD0_BITER_ELINKYES@0x101E(16 位)、TCD1_SOFF@0x1024(16 位)、TCD1_ATTR@0x1026(16 位)、TCD1_DOFF@0x1034(16 位)、TCD1_CITER_ELINKNO@0x1036(16 位)、TCD1_CITER_ELINKYES@0x1036(16 位)、TCD1_CSR@0x103C(16 位)、TCD1_BITER_ELINKNO@0x103E(16 位)、TCD1_BITER_ELINKYES@0x103E(16 位)、TCD2_SOFF@0x1044(16 位)、TCD2_ATTR@0x1046(16 位)、TCD2_DOFF@0x1054(16 位)、TCD2_CITER_ELINKNO@0x1056(16 位)、TCD2_CITER_ELINKYES@0x1056(16 位)、TCD2_CSR@0x105C(16 位)、TCD2_BITER_ELINKNO@0x105E(16 位)、TCD2_BITER_ELINKYES@0x105E(16 位)、TCD3_SOFF@0x1064(16 位)、TCD3_ATTR@0x1066(16 位)、TCD3_DOFF@0x1074(16 位)、TCD3_CITER_ELINKNO@0x1076(16 位)、TCD3_CITER_ELINKYES@0x1076(16 位)、TCD3_CSR@0x107C(16 位)、TCD3_BITER_ELINKNO@0x107E(16 位)、TCD3_BITER_ELINKYES@0x107E(16 位)、TCD4_SOFF@0x1084(16 位)、TCD4_ATTR@0x1086(16 位)、TCD4_DOFF@0x1094(16 位)、TCD4_CITER_ELINKNO@0x1096(16 位)、TCD4_CITER_ELINKYES@0x1096(16 位)、TCD4_CSR@0x109C(16 位)、TCD4_BITER_ELINKNO@0x109E(16 位)、TCD4_BITER_ELINKYES@0x109E(16 位)、TCD5_SOFF@0x10A4(16 位)、TCD5_ATTR@0x10A6(16 位)、TCD5_DOFF@0x10B4(16 位)、TCD5_CITER_ELINKNO@0x10B6(16 位)、TCD5_CITER_ELINKYES@0x10B6(16 位)、TCD5_CSR@0x10BC(16 位)、TCD5_BITER_ELINKNO@0x10BE(16 位)、TCD5_BITER_ELINKYES@0x10BE(16 位)、TCD6_SOFF@0x10C4(16 位)、TCD6_ATTR@0x10C6(16 位)、TCD6_DOFF@0x10D4(16 位)、TCD6_CITER_ELINKNO@0x10D6(16 位)、TCD6_CITER_ELINKYES@0x10D6(16 位)、TCD6_CSR@0x10DC(16 位)、TCD6_BITER_ELINKNO@0x10DE(16 位)、TCD6_BITER_ELINKYES@0x10DE(16 位)、TCD7_SOFF@0x10E4(16 位)、TCD7_ATTR@0x10E6(16 位)、TCD7_DOFF@0x10F4(16 位)、TCD7_CITER_ELINKNO@0x10F6(16 位)、TCD7_CITER_ELINKYES@0x10F6(16 位)、TCD7_CSR@0x10FC(16 位)、TCD7_BITER_ELINKNO@0x10FE(16 位)、TCD7_BITER_ELINKYES@0x10FE(16 位)
 */
#define ZL_DMA ((zl_dma_t *)0x40008000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfa_t;

/* FTFA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FSTAT@0x0(8 位)、FCNFG@0x1(8 位)、FSEC@0x2(8 位)、FOPT@0x3(8 位)、FCCOB3@0x4(8 位)、FCCOB2@0x5(8 位)、FCCOB1@0x6(8 位)、FCCOB0@0x7(8 位)、FCCOB7@0x8(8 位)、FCCOB6@0x9(8 位)、FCCOB5@0xA(8 位)、FCCOB4@0xB(8 位)、FCCOBB@0xC(8 位)、FCCOBA@0xD(8 位)、FCCOB9@0xE(8 位)、FCCOB8@0xF(8 位)、FPROT3@0x10(8 位)、FPROT2@0x11(8 位)、FPROT1@0x12(8 位)、FPROT0@0x13(8 位)、XACCH3@0x18(8 位)、XACCH2@0x19(8 位)、XACCH1@0x1A(8 位)、XACCH0@0x1B(8 位)、XACCL3@0x1C(8 位)、XACCL2@0x1D(8 位)、XACCL1@0x1E(8 位)、XACCL0@0x1F(8 位)、SACCH3@0x20(8 位)、SACCH2@0x21(8 位)、SACCH1@0x22(8 位)、SACCH0@0x23(8 位)、SACCL3@0x24(8 位)、SACCL2@0x25(8 位)、SACCL1@0x26(8 位)、SACCL0@0x27(8 位)、FACSS@0x28(8 位)、FACSN@0x2B(8 位)
 */
#define ZL_FTFA ((zl_ftfa_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dmamux_t;

/* DMAMUX：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CHCFG0@0x0(8 位)、CHCFG1@0x1(8 位)、CHCFG2@0x2(8 位)、CHCFG3@0x3(8 位)、CHCFG4@0x4(8 位)、CHCFG5@0x5(8 位)、CHCFG6@0x6(8 位)、CHCFG7@0x7(8 位)
 */
#define ZL_DMAMUX ((zl_dmamux_t *)0x40021000u)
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
  volatile uint32_t RESERVED_24;
  volatile uint32_t IMASK1;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t IFLAG1;
  volatile uint32_t CTRL2;
  volatile uint32_t ESR2;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t CRCR;
  volatile uint32_t RXFGMASK;
  volatile uint32_t RXFIR;
  volatile uint32_t CBT;
  volatile uint32_t RESERVED_54[11];
  volatile uint32_t CS0;
  volatile uint32_t ID0;
  volatile uint32_t WORD00;
  volatile uint32_t WORD10;
  volatile uint32_t CS1;
  volatile uint32_t ID1;
  volatile uint32_t WORD01;
  volatile uint32_t WORD11;
  volatile uint32_t CS2;
  volatile uint32_t ID2;
  volatile uint32_t WORD02;
  volatile uint32_t WORD12;
  volatile uint32_t CS3;
  volatile uint32_t ID3;
  volatile uint32_t WORD03;
  volatile uint32_t WORD13;
  volatile uint32_t CS4;
  volatile uint32_t ID4;
  volatile uint32_t WORD04;
  volatile uint32_t WORD14;
  volatile uint32_t CS5;
  volatile uint32_t ID5;
  volatile uint32_t WORD05;
  volatile uint32_t WORD15;
  volatile uint32_t CS6;
  volatile uint32_t ID6;
  volatile uint32_t WORD06;
  volatile uint32_t WORD16;
  volatile uint32_t CS7;
  volatile uint32_t ID7;
  volatile uint32_t WORD07;
  volatile uint32_t WORD17;
  volatile uint32_t CS8;
  volatile uint32_t ID8;
  volatile uint32_t WORD08;
  volatile uint32_t WORD18;
  volatile uint32_t CS9;
  volatile uint32_t ID9;
  volatile uint32_t WORD09;
  volatile uint32_t WORD19;
  volatile uint32_t CS10;
  volatile uint32_t ID10;
  volatile uint32_t WORD010;
  volatile uint32_t WORD110;
  volatile uint32_t CS11;
  volatile uint32_t ID11;
  volatile uint32_t WORD011;
  volatile uint32_t WORD111;
  volatile uint32_t CS12;
  volatile uint32_t ID12;
  volatile uint32_t WORD012;
  volatile uint32_t WORD112;
  volatile uint32_t CS13;
  volatile uint32_t ID13;
  volatile uint32_t WORD013;
  volatile uint32_t WORD113;
  volatile uint32_t CS14;
  volatile uint32_t ID14;
  volatile uint32_t WORD014;
  volatile uint32_t WORD114;
  volatile uint32_t CS15;
  volatile uint32_t ID15;
  volatile uint32_t WORD015;
  volatile uint32_t WORD115;
  volatile uint32_t RESERVED_180[448];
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
} zl_can0_t;

#define ZL_CAN0 ((zl_can0_t *)0x40024000u)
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
  volatile uint32_t RESERVED_3C[4];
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
#define ZL_FTM2 ((zl_ftm1_t *)0x4003A000u)
#define ZL_FTM3 ((zl_ftm0_t *)0x40026000u)
#define ZL_FTM4 ((zl_ftm1_t *)0x40027000u)
#define ZL_FTM5 ((zl_ftm1_t *)0x40028000u)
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
  volatile uint32_t RESERVED_8C[44];
  volatile uint32_t SREX;
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x4002C000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t MOD;
  volatile uint32_t CNT;
  volatile uint32_t IDLY;
  volatile uint32_t CH0C1;
  volatile uint32_t CH0S;
  volatile uint32_t CH0DLY0;
  volatile uint32_t CH0DLY1;
  volatile uint32_t RESERVED_20[6];
  volatile uint32_t CH1C1;
  volatile uint32_t CH1S;
  volatile uint32_t CH1DLY0;
  volatile uint32_t CH1DLY1;
  volatile uint32_t RESERVED_48[66];
  volatile uint32_t DACINTC;
  volatile uint32_t DACINT;
  volatile uint32_t RESERVED_158[14];
  volatile uint32_t POEN;
  volatile uint32_t PO0DLY;
  volatile uint32_t PO1DLY;
} zl_pdb0_t;

#define ZL_PDB0 ((zl_pdb0_t *)0x40036000u)
#define ZL_PDB1 ((zl_pdb0_t *)0x40031000u)
typedef struct {
  volatile uint32_t DATA;
  volatile uint32_t GPOLY;
  volatile uint32_t CTRL;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DATAL@0x0(16 位)、DATALL@0x0(8 位)、DATALU@0x1(8 位)、DATAH@0x2(16 位)、DATAHL@0x2(8 位)、DATAHU@0x3(8 位)、GPOLYL@0x4(16 位)、GPOLYLL@0x4(8 位)、GPOLYLU@0x5(8 位)、GPOLYH@0x6(16 位)、GPOLYHL@0x6(8 位)、GPOLYHU@0x7(8 位)、CTRLHU@0xB(8 位)
 */
#define ZL_CRC ((zl_crc_t *)0x40032000u)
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
#define ZL_ADC1 ((zl_adc0_t *)0x4003C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac0_t;

/* DAC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DAT0L@0x0(8 位)、DAT0H@0x1(8 位)、DAT1L@0x2(8 位)、DAT1H@0x3(8 位)、SR@0x20(8 位)、C0@0x21(8 位)、C1@0x22(8 位)、C2@0x23(8 位)
 */
#define ZL_DAC0 ((zl_dac0_t *)0x4003F000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t PSR;
  volatile uint32_t CMR;
  volatile uint32_t CNR;
} zl_lptmr0_t;

#define ZL_LPTMR0 ((zl_lptmr0_t *)0x40040000u)
typedef struct {
  volatile uint32_t SOPT1;
  volatile uint32_t RESERVED_4[1024];
  volatile uint32_t SOPT2;
  volatile uint32_t RESERVED_1008;
  volatile uint32_t SOPT4;
  volatile uint32_t SOPT5;
  volatile uint32_t SOPT6;
  volatile uint32_t SOPT7;
  volatile uint32_t SOPT8;
  volatile uint32_t SOPT9;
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
  volatile uint32_t RESERVED_1054;
  volatile uint32_t UIDMH;
  volatile uint32_t UIDML;
  volatile uint32_t UIDL;
  volatile uint32_t RESERVED_1064[39];
  volatile uint32_t WDOGC;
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
#define ZL_PORTD ((zl_porta_t *)0x4004C000u)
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
   CTRL@0x0(8 位)、SERV@0x1(8 位)、CMPL@0x2(8 位)、CMPH@0x3(8 位)、CLKCTRL@0x4(8 位)、CLKPRESCALER@0x5(8 位)
 */
#define ZL_EWM ((zl_ewm_t *)0x40061000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_mcg_t;

/* MCG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   C1@0x0(8 位)、C2@0x1(8 位)、C3@0x2(8 位)、C4@0x3(8 位)、C6@0x5(8 位)、S@0x6(8 位)、SC@0x8(8 位)、ATCVH@0xA(8 位)、ATCVL@0xB(8 位)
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
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)、MA1@0x8(8 位)、MA2@0x9(8 位)、C4@0xA(8 位)、C5@0xB(8 位)、ED@0xC(8 位)、MODEM@0xD(8 位)、PFIFO@0x10(8 位)、CFIFO@0x11(8 位)、SFIFO@0x12(8 位)、TWFIFO@0x13(8 位)、TCFIFO@0x14(8 位)、RWFIFO@0x15(8 位)、RCFIFO@0x16(8 位)
 */
#define ZL_UART0 ((zl_uart0_t *)0x4006A000u)
#define ZL_UART1 ((zl_uart0_t *)0x4006B000u)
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
} zl_llwu_t;

/* LLWU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PE1@0x0(8 位)、PE2@0x1(8 位)、PE3@0x2(8 位)、PE4@0x3(8 位)、PE5@0x4(8 位)、PE6@0x5(8 位)、PE7@0x6(8 位)、PE8@0x7(8 位)、ME@0x8(8 位)、PF1@0x9(8 位)、PF2@0xA(8 位)、PF3@0xB(8 位)、PF4@0xC(8 位)、MF5@0xD(8 位)、FILT1@0xE(8 位)、FILT2@0xF(8 位)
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
   SRS0@0x0(8 位)、SRS1@0x1(8 位)、RPFC@0x4(8 位)、RPFW@0x5(8 位)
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
#define ZL_GPIOC ((zl_gpioa_t *)0x400FF080u)
#define ZL_GPIOD ((zl_gpioa_t *)0x400FF0C0u)
#define ZL_GPIOE ((zl_gpioa_t *)0x400FF100u)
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
typedef struct {
  volatile uint32_t DEND;
  volatile uint32_t DSOR;
  volatile uint32_t CSR;
  volatile uint32_t RES;
  volatile uint32_t RCND;
} zl_mmdvsq_t;

#define ZL_MMDVSQ ((zl_mmdvsq_t *)0xF0004000u)
#define ZL_FGPIOA ((zl_gpioa_t *)0xF8000000u)
#define ZL_FGPIOB ((zl_gpioa_t *)0xF8000040u)
#define ZL_FGPIOC ((zl_gpioa_t *)0xF8000080u)
#define ZL_FGPIOD ((zl_gpioa_t *)0xF80000C0u)
#define ZL_FGPIOE ((zl_gpioa_t *)0xF8000100u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
