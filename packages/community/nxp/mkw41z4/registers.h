/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MKW41Z4（CPU CM0PLUS，优先级位宽 2） */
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
} zl_dma_t;

/* DMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CEEI@0x18(8 位)、SEEI@0x19(8 位)、CERQ@0x1A(8 位)、SERQ@0x1B(8 位)、CDNE@0x1C(8 位)、SSRT@0x1D(8 位)、CERR@0x1E(8 位)、CINT@0x1F(8 位)、DCHPRI3@0x100(8 位)、DCHPRI2@0x101(8 位)、DCHPRI1@0x102(8 位)、DCHPRI0@0x103(8 位)、TCD0_SOFF@0x1004(16 位)、TCD0_ATTR@0x1006(16 位)、TCD0_DOFF@0x1014(16 位)、TCD0_CITER_ELINKNO@0x1016(16 位)、TCD0_CITER_ELINKYES@0x1016(16 位)、TCD0_CSR@0x101C(16 位)、TCD0_BITER_ELINKNO@0x101E(16 位)、TCD0_BITER_ELINKYES@0x101E(16 位)、TCD1_SOFF@0x1024(16 位)、TCD1_ATTR@0x1026(16 位)、TCD1_DOFF@0x1034(16 位)、TCD1_CITER_ELINKNO@0x1036(16 位)、TCD1_CITER_ELINKYES@0x1036(16 位)、TCD1_CSR@0x103C(16 位)、TCD1_BITER_ELINKNO@0x103E(16 位)、TCD1_BITER_ELINKYES@0x103E(16 位)、TCD2_SOFF@0x1044(16 位)、TCD2_ATTR@0x1046(16 位)、TCD2_DOFF@0x1054(16 位)、TCD2_CITER_ELINKNO@0x1056(16 位)、TCD2_CITER_ELINKYES@0x1056(16 位)、TCD2_CSR@0x105C(16 位)、TCD2_BITER_ELINKNO@0x105E(16 位)、TCD2_BITER_ELINKYES@0x105E(16 位)、TCD3_SOFF@0x1064(16 位)、TCD3_ATTR@0x1066(16 位)、TCD3_DOFF@0x1074(16 位)、TCD3_CITER_ELINKNO@0x1076(16 位)、TCD3_CITER_ELINKYES@0x1076(16 位)、TCD3_CSR@0x107C(16 位)、TCD3_BITER_ELINKNO@0x107E(16 位)、TCD3_BITER_ELINKYES@0x107E(16 位)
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
} zl_dmamux0_t;

/* DMAMUX0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CHCFG0@0x0(8 位)、CHCFG1@0x1(8 位)、CHCFG2@0x2(8 位)、CHCFG3@0x3(8 位)
 */
#define ZL_DMAMUX0 ((zl_dmamux0_t *)0x40021000u)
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
  volatile uint32_t ENT0;
  volatile uint32_t ENT1;
  volatile uint32_t ENT2;
  volatile uint32_t ENT3;
  volatile uint32_t ENT4;
  volatile uint32_t ENT5;
  volatile uint32_t ENT6;
  volatile uint32_t ENT7;
  volatile uint32_t ENT8;
  volatile uint32_t ENT9;
  volatile uint32_t ENT10;
  volatile uint32_t ENT11;
  volatile uint32_t ENT12;
  volatile uint32_t ENT13;
  volatile uint32_t ENT14;
  volatile uint32_t ENT15;
  volatile uint32_t PKRCNT10;
  volatile uint32_t PKRCNT32;
  volatile uint32_t PKRCNT54;
  volatile uint32_t PKRCNT76;
  volatile uint32_t PKRCNT98;
  volatile uint32_t PKRCNTBA;
  volatile uint32_t PKRCNTDC;
  volatile uint32_t PKRCNTFE;
  volatile uint32_t RESERVED_A0[4];
  volatile uint32_t SEC_CFG;
  volatile uint32_t INT_CTRL;
  volatile uint32_t INT_MASK;
  volatile uint32_t INT_STATUS;
  volatile uint32_t RESERVED_C0[12];
  volatile uint32_t VID1;
  volatile uint32_t VID2;
} zl_trng0_t;

#define ZL_TRNG0 ((zl_trng0_t *)0x40029000u)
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
#define ZL_SPI1 ((zl_spi0_t *)0x4002D000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t RESERVED_4[55];
  volatile uint32_t LTMR64H;
  volatile uint32_t LTMR64L;
  volatile uint32_t RESERVED_E8[6];
  volatile uint32_t LDVAL0;
  volatile uint32_t CVAL0;
  volatile uint32_t TCTRL0;
  volatile uint32_t TFLG0;
  volatile uint32_t LDVAL1;
  volatile uint32_t CVAL1;
  volatile uint32_t TCTRL1;
  volatile uint32_t TFLG1;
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
  volatile uint32_t RESERVED_2C[9];
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_54[4];
  volatile uint32_t COMBINE;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t POL;
  volatile uint32_t RESERVED_74;
  volatile uint32_t FILTER;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t QDCTRL;
  volatile uint32_t CONF;
} zl_tpm0_t;

#define ZL_TPM0 ((zl_tpm0_t *)0x40038000u)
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
  volatile uint32_t RESERVED_54[4];
  volatile uint32_t COMBINE;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t POL;
  volatile uint32_t RESERVED_74;
  volatile uint32_t FILTER;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t QDCTRL;
  volatile uint32_t CONF;
} zl_tpm1_t;

#define ZL_TPM1 ((zl_tpm1_t *)0x40039000u)
#define ZL_TPM2 ((zl_tpm1_t *)0x4003A000u)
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
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x4003D000u)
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
  volatile uint32_t REG0;
  volatile uint32_t REG1;
  volatile uint32_t REG2;
  volatile uint32_t REG3;
  volatile uint32_t REG4;
  volatile uint32_t REG5;
  volatile uint32_t REG6;
  volatile uint32_t REG7;
} zl_rfsys_t;

#define ZL_RFSYS ((zl_rfsys_t *)0x40041000u)
typedef struct {
  volatile uint32_t GENCS;
  volatile uint32_t DATA;
  volatile uint32_t TSHD;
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
#define ZL_PORTC ((zl_porta_t *)0x4004B000u)
typedef struct {
  volatile uint32_t BAUD;
  volatile uint32_t STAT;
  volatile uint32_t CTRL;
  volatile uint32_t DATA;
  volatile uint32_t MATCH;
  volatile uint32_t MODIR;
} zl_lpuart0_t;

#define ZL_LPUART0 ((zl_lpuart0_t *)0x40054000u)
typedef struct {
  volatile uint32_t MD;
  volatile uint32_t RESERVED_4;
  volatile uint32_t KS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DS;
  volatile uint32_t RESERVED_14;
  volatile uint32_t ICVS;
  volatile uint32_t RESERVED_1C[5];
  volatile uint32_t COM;
  volatile uint32_t CTL;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t CW;
  volatile uint32_t RESERVED_44;
  volatile uint32_t STA;
  volatile uint32_t ESTA;
  volatile uint32_t RESERVED_50[2];
  volatile uint32_t AADSZ;
  volatile uint32_t RESERVED_5C[41];
  volatile uint32_t CTX_0;
  volatile uint32_t CTX_1;
  volatile uint32_t CTX_2;
  volatile uint32_t CTX_3;
  volatile uint32_t CTX_4;
  volatile uint32_t CTX_5;
  volatile uint32_t CTX_6;
  volatile uint32_t CTX_7;
  volatile uint32_t CTX_8;
  volatile uint32_t CTX_9;
  volatile uint32_t CTX_10;
  volatile uint32_t CTX_11;
  volatile uint32_t CTX_12;
  volatile uint32_t CTX_13;
  volatile uint32_t RESERVED_138[50];
  volatile uint32_t KEY_0;
  volatile uint32_t KEY_1;
  volatile uint32_t KEY_2;
  volatile uint32_t KEY_3;
  volatile uint32_t RESERVED_210[184];
  volatile uint32_t VID1;
  volatile uint32_t VID2;
  volatile uint32_t CHAVID;
  volatile uint32_t RESERVED_4FC[177];
  volatile uint32_t FIFOSTA;
  volatile uint32_t RESERVED_7C4[7];
  volatile uint32_t IFIFO;
  volatile uint32_t RESERVED_7E4[3];
  volatile uint32_t OFIFO;
} zl_ltc0_t;

#define ZL_LTC0 ((zl_ltc0_t *)0x40058000u)
typedef struct {
  volatile uint32_t CONTROL;
  volatile uint32_t ACTIVE_DELAY;
  volatile uint32_t MAC_MSB;
  volatile uint32_t MAC_LSB;
  volatile uint32_t MISC;
  volatile uint32_t RESERVED_14[59];
  volatile uint32_t DSM_TIMER;
  volatile uint32_t DSM_CONTROL;
  volatile uint32_t DSM_OSC_OFFSET;
  volatile uint32_t ANT_SLEEP;
  volatile uint32_t ANT_WAKE;
  volatile uint32_t ZIG_SLEEP;
  volatile uint32_t ZIG_WAKE;
  volatile uint32_t GEN_SLEEP;
  volatile uint32_t GEN_WAKE;
  volatile uint32_t RF_OSC_CTRL;
  volatile uint32_t ANA_TEST;
  volatile uint32_t ANA_TRIM;
} zl_rsim_t;

#define ZL_RSIM ((zl_rsim_t *)0x40059000u)
typedef struct {
  volatile uint32_t REG0;
  volatile uint32_t REG1;
  volatile uint32_t REG2;
  volatile uint32_t REG3;
  volatile uint32_t REG4;
  volatile uint32_t RESERVED_14;
  volatile uint32_t REG6;
  volatile uint32_t REG7;
} zl_dcdc_t;

#define ZL_DCDC ((zl_dcdc_t *)0x4005A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_btle_rf_t;

/* BTLE_RF：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BLE_PART_ID@0x600(16 位)、DSM_STATUS@0x604(16 位)、MISC_CTRL@0x608(16 位)
 */
#define ZL_BTLE_RF ((zl_btle_rf_t *)0x4005B000u)
typedef struct {
  volatile uint32_t RX_DIG_CTRL;
  volatile uint32_t AGC_CTRL_0;
  volatile uint32_t AGC_CTRL_1;
  volatile uint32_t AGC_CTRL_2;
  volatile uint32_t AGC_CTRL_3;
  volatile uint32_t AGC_STAT;
  volatile uint32_t RSSI_CTRL_0;
  volatile uint32_t RSSI_CTRL_1;
  volatile uint32_t RSSI_DFT;
  volatile uint32_t DCOC_CTRL_0;
  volatile uint32_t DCOC_CTRL_1;
  volatile uint32_t DCOC_DAC_INIT;
  volatile uint32_t DCOC_DIG_MAN;
  volatile uint32_t DCOC_CAL_GAIN;
  volatile uint32_t DCOC_STAT;
  volatile uint32_t DCOC_DC_EST;
  volatile uint32_t DCOC_CAL_RCP;
  volatile uint32_t RESERVED_44;
  volatile uint32_t IQMC_CTRL;
  volatile uint32_t IQMC_CAL;
  volatile uint32_t LNA_GAIN_VAL_3_0;
  volatile uint32_t LNA_GAIN_VAL_7_4;
  volatile uint32_t LNA_GAIN_VAL_8;
  volatile uint32_t BBA_RES_TUNE_VAL_7_0;
  volatile uint32_t BBA_RES_TUNE_VAL_10_8;
  volatile uint32_t LNA_GAIN_LIN_VAL_2_0;
  volatile uint32_t LNA_GAIN_LIN_VAL_5_3;
  volatile uint32_t LNA_GAIN_LIN_VAL_8_6;
  volatile uint32_t LNA_GAIN_LIN_VAL_9;
  volatile uint32_t BBA_RES_TUNE_LIN_VAL_3_0;
  volatile uint32_t BBA_RES_TUNE_LIN_VAL_7_4;
  volatile uint32_t BBA_RES_TUNE_LIN_VAL_10_8;
  volatile uint32_t AGC_GAIN_TBL_03_00;
  volatile uint32_t AGC_GAIN_TBL_07_04;
  volatile uint32_t AGC_GAIN_TBL_11_08;
  volatile uint32_t AGC_GAIN_TBL_15_12;
  volatile uint32_t AGC_GAIN_TBL_19_16;
  volatile uint32_t AGC_GAIN_TBL_23_20;
  volatile uint32_t AGC_GAIN_TBL_26_24;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t DCOC_OFFSET_0;
  volatile uint32_t DCOC_OFFSET_1;
  volatile uint32_t DCOC_OFFSET_2;
  volatile uint32_t DCOC_OFFSET_3;
  volatile uint32_t DCOC_OFFSET_4;
  volatile uint32_t DCOC_OFFSET_5;
  volatile uint32_t DCOC_OFFSET_6;
  volatile uint32_t DCOC_OFFSET_7;
  volatile uint32_t DCOC_OFFSET_8;
  volatile uint32_t DCOC_OFFSET_9;
  volatile uint32_t DCOC_OFFSET_10;
  volatile uint32_t DCOC_OFFSET_11;
  volatile uint32_t DCOC_OFFSET_12;
  volatile uint32_t DCOC_OFFSET_13;
  volatile uint32_t DCOC_OFFSET_14;
  volatile uint32_t DCOC_OFFSET_15;
  volatile uint32_t DCOC_OFFSET_16;
  volatile uint32_t DCOC_OFFSET_17;
  volatile uint32_t DCOC_OFFSET_18;
  volatile uint32_t DCOC_OFFSET_19;
  volatile uint32_t DCOC_OFFSET_20;
  volatile uint32_t DCOC_OFFSET_21;
  volatile uint32_t DCOC_OFFSET_22;
  volatile uint32_t DCOC_OFFSET_23;
  volatile uint32_t DCOC_OFFSET_24;
  volatile uint32_t DCOC_OFFSET_25;
  volatile uint32_t DCOC_OFFSET_26;
  volatile uint32_t DCOC_BBA_STEP;
  volatile uint32_t DCOC_TZA_STEP_0;
  volatile uint32_t DCOC_TZA_STEP_1;
  volatile uint32_t DCOC_TZA_STEP_2;
  volatile uint32_t DCOC_TZA_STEP_3;
  volatile uint32_t DCOC_TZA_STEP_4;
  volatile uint32_t DCOC_TZA_STEP_5;
  volatile uint32_t DCOC_TZA_STEP_6;
  volatile uint32_t DCOC_TZA_STEP_7;
  volatile uint32_t DCOC_TZA_STEP_8;
  volatile uint32_t DCOC_TZA_STEP_9;
  volatile uint32_t DCOC_TZA_STEP_10;
  volatile uint32_t RESERVED_13C[11];
  volatile uint32_t DCOC_CAL_ALPHA;
  volatile uint32_t DCOC_CAL_BETA_Q;
  volatile uint32_t DCOC_CAL_BETA_I;
  volatile uint32_t DCOC_CAL_GAMMA;
  volatile uint32_t DCOC_CAL_IIR;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t DCOC_CAL1;
  volatile uint32_t DCOC_CAL2;
  volatile uint32_t DCOC_CAL3;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t CCA_ED_LQI_CTRL_0;
  volatile uint32_t CCA_ED_LQI_CTRL_1;
  volatile uint32_t CCA_ED_LQI_STAT_0;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t RX_CHF_COEF_0;
  volatile uint32_t RX_CHF_COEF_1;
  volatile uint32_t RX_CHF_COEF_2;
  volatile uint32_t RX_CHF_COEF_3;
  volatile uint32_t RX_CHF_COEF_4;
  volatile uint32_t RX_CHF_COEF_5;
  volatile uint32_t RX_CHF_COEF_6;
  volatile uint32_t RX_CHF_COEF_7;
  volatile uint32_t RX_CHF_COEF_8;
  volatile uint32_t RX_CHF_COEF_9;
  volatile uint32_t RX_CHF_COEF_10;
  volatile uint32_t RX_CHF_COEF_11;
  volatile uint32_t AGC_MAN_AGC_IDX;
  volatile uint32_t DC_RESID_CTRL;
  volatile uint32_t DC_RESID_EST;
  volatile uint32_t RX_RCCAL_CTRL0;
  volatile uint32_t RX_RCCAL_CTRL1;
  volatile uint32_t RX_RCCAL_STAT;
  volatile uint32_t AUXPLL_FCAL_CTRL;
  volatile uint32_t AUXPLL_FCAL_CNT6;
  volatile uint32_t AUXPLL_FCAL_CNT5_4;
  volatile uint32_t AUXPLL_FCAL_CNT3_2;
  volatile uint32_t AUXPLL_FCAL_CNT1_0;
  volatile uint32_t RXDIG_DFT;
} zl_xcvr_rx_dig_t;

#define ZL_XCVR_RX_DIG ((zl_xcvr_rx_dig_t *)0x4005C000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t DATA_PADDING;
  volatile uint32_t GFSK_CTRL;
  volatile uint32_t GFSK_COEFF2;
  volatile uint32_t GFSK_COEFF1;
  volatile uint32_t FSK_SCALE;
  volatile uint32_t DFT_PATTERN;
  volatile uint32_t RF_DFT_BIST_1;
  volatile uint32_t RF_DFT_BIST_2;
} zl_xcvr_tx_dig_t;

#define ZL_XCVR_TX_DIG ((zl_xcvr_tx_dig_t *)0x4005C200u)
typedef struct {
  volatile uint32_t HPM_BUMP;
  volatile uint32_t MOD_CTRL;
  volatile uint32_t CHAN_MAP;
  volatile uint32_t LOCK_DETECT;
  volatile uint32_t HPM_CTRL;
  volatile uint32_t HPMCAL_CTRL;
  volatile uint32_t HPM_CAL1;
  volatile uint32_t HPM_CAL2;
  volatile uint32_t HPM_SDM_RES;
  volatile uint32_t LPM_CTRL;
  volatile uint32_t LPM_SDM_CTRL1;
  volatile uint32_t LPM_SDM_CTRL2;
  volatile uint32_t LPM_SDM_CTRL3;
  volatile uint32_t LPM_SDM_RES1;
  volatile uint32_t LPM_SDM_RES2;
  volatile uint32_t DELAY_MATCH;
  volatile uint32_t CTUNE_CTRL;
  volatile uint32_t CTUNE_CNT6;
  volatile uint32_t CTUNE_CNT5_4;
  volatile uint32_t CTUNE_CNT3_2;
  volatile uint32_t CTUNE_CNT1_0;
  volatile uint32_t CTUNE_RES;
} zl_xcvr_pll_dig_t;

#define ZL_XCVR_PLL_DIG ((zl_xcvr_pll_dig_t *)0x4005C224u)
typedef struct {
  volatile uint32_t XCVR_CTRL;
  volatile uint32_t XCVR_STATUS;
  volatile uint32_t BLE_ARB_CTRL;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OVERWRITE_VER;
  volatile uint32_t DMA_CTRL;
  volatile uint32_t DMA_DATA;
  volatile uint32_t DTEST_CTRL;
  volatile uint32_t PACKET_RAM_CTRL;
  volatile uint32_t FAD_CTRL;
  volatile uint32_t LPPS_CTRL;
  volatile uint32_t RF_NOT_ALLOWED_CTRL;
  volatile uint32_t CRCW_CFG;
  volatile uint32_t CRC_EC_MASK;
  volatile uint32_t CRC_RES_OUT;
} zl_xcvr_misc_t;

#define ZL_XCVR_MISC ((zl_xcvr_misc_t *)0x4005C280u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t END_OF_SEQ;
  volatile uint32_t OVRD0;
  volatile uint32_t OVRD1;
  volatile uint32_t OVRD2;
  volatile uint32_t OVRD3;
  volatile uint32_t PA_POWER;
  volatile uint32_t PA_RAMP_TBL0;
  volatile uint32_t PA_RAMP_TBL1;
  volatile uint32_t RECYCLE_COUNT;
  volatile uint32_t FAST_CTRL1;
  volatile uint32_t FAST_CTRL2;
  volatile uint32_t TIMING00;
  volatile uint32_t TIMING01;
  volatile uint32_t TIMING02;
  volatile uint32_t TIMING03;
  volatile uint32_t TIMING04;
  volatile uint32_t TIMING05;
  volatile uint32_t TIMING06;
  volatile uint32_t TIMING07;
  volatile uint32_t TIMING08;
  volatile uint32_t TIMING09;
  volatile uint32_t TIMING10;
  volatile uint32_t TIMING11;
  volatile uint32_t TIMING12;
  volatile uint32_t TIMING13;
  volatile uint32_t TIMING14;
  volatile uint32_t TIMING15;
  volatile uint32_t TIMING16;
  volatile uint32_t TIMING17;
  volatile uint32_t TIMING18;
  volatile uint32_t TIMING19;
  volatile uint32_t TIMING20;
  volatile uint32_t TIMING21;
  volatile uint32_t TIMING22;
  volatile uint32_t TIMING23;
  volatile uint32_t TIMING24;
  volatile uint32_t TIMING25;
  volatile uint32_t TIMING26;
  volatile uint32_t TIMING27;
  volatile uint32_t TIMING28;
  volatile uint32_t TIMING29;
  volatile uint32_t TIMING30;
  volatile uint32_t TIMING31;
  volatile uint32_t TIMING32;
  volatile uint32_t TIMING33;
  volatile uint32_t TIMING34;
  volatile uint32_t TIMING35;
  volatile uint32_t TIMING36;
  volatile uint32_t TIMING37;
  volatile uint32_t TIMING38;
  volatile uint32_t TIMING39;
  volatile uint32_t TIMING40;
  volatile uint32_t TIMING41;
  volatile uint32_t TIMING42;
  volatile uint32_t TIMING43;
  volatile uint32_t TIMING44;
  volatile uint32_t TIMING45;
  volatile uint32_t TIMING46;
  volatile uint32_t TIMING47;
  volatile uint32_t TIMING48;
  volatile uint32_t TIMING49;
  volatile uint32_t TIMING50;
  volatile uint32_t TIMING51;
  volatile uint32_t TIMING52;
  volatile uint32_t TIMING53;
  volatile uint32_t TIMING54;
  volatile uint32_t TIMING55;
  volatile uint32_t TIMING56;
  volatile uint32_t TIMING57;
  volatile uint32_t TIMING58;
} zl_xcvr_tsm_t;

#define ZL_XCVR_TSM ((zl_xcvr_tsm_t *)0x4005C2C0u)
typedef struct {
  volatile uint32_t PHY_PRE_REF0;
  volatile uint32_t PRE_REF1;
  volatile uint32_t PRE_REF2;
  volatile uint32_t RESERVED_C[5];
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t EL_CFG;
  volatile uint32_t NTW_ADR_BSM;
  volatile uint32_t STATUS;
} zl_xcvr_phy_t;

#define ZL_XCVR_PHY ((zl_xcvr_phy_t *)0x4005C400u)
typedef struct {
  volatile uint32_t CORR_CTRL;
  volatile uint32_t PN_TYPE;
  volatile uint32_t PN_CODE;
  volatile uint32_t SYNC_CTRL;
  volatile uint32_t CCA_LQI_SRC;
  volatile uint32_t FAD_THR;
  volatile uint32_t ZBDEM_AFC;
} zl_xcvr_zbdem_t;

#define ZL_XCVR_ZBDEM ((zl_xcvr_zbdem_t *)0x4005C480u)
typedef struct {
  volatile uint32_t BB_LDO_1;
  volatile uint32_t BB_LDO_2;
  volatile uint32_t RX_ADC;
  volatile uint32_t RX_BBA;
  volatile uint32_t RX_LNA;
  volatile uint32_t RX_TZA;
  volatile uint32_t RX_AUXPLL;
  volatile uint32_t SY_CTRL_1;
  volatile uint32_t SY_CTRL_2;
  volatile uint32_t TX_DAC_PA;
  volatile uint32_t BALUN_TX;
  volatile uint32_t BALUN_RX;
  volatile uint32_t DFT_OBSV_1;
  volatile uint32_t DFT_OBSV_2;
} zl_xcvr_ana_t;

#define ZL_XCVR_ANA ((zl_xcvr_ana_t *)0x4005C500u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_xcvr_pkt_ram_t;

/* XCVR_PKT_RAM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PACKET_RAM_0_0@0x0(16 位)、PACKET_RAM_0_1@0x2(16 位)、PACKET_RAM_0_2@0x4(16 位)、PACKET_RAM_0_3@0x6(16 位)、PACKET_RAM_0_4@0x8(16 位)、PACKET_RAM_0_5@0xA(16 位)、PACKET_RAM_0_6@0xC(16 位)、PACKET_RAM_0_7@0xE(16 位)、PACKET_RAM_0_8@0x10(16 位)、PACKET_RAM_0_9@0x12(16 位)、PACKET_RAM_0_10@0x14(16 位)、PACKET_RAM_0_11@0x16(16 位)、PACKET_RAM_0_12@0x18(16 位)、PACKET_RAM_0_13@0x1A(16 位)、PACKET_RAM_0_14@0x1C(16 位)、PACKET_RAM_0_15@0x1E(16 位)、PACKET_RAM_0_16@0x20(16 位)、PACKET_RAM_0_17@0x22(16 位)、PACKET_RAM_0_18@0x24(16 位)、PACKET_RAM_0_19@0x26(16 位)、PACKET_RAM_0_20@0x28(16 位)、PACKET_RAM_0_21@0x2A(16 位)、PACKET_RAM_0_22@0x2C(16 位)、PACKET_RAM_0_23@0x2E(16 位)、PACKET_RAM_0_24@0x30(16 位)、PACKET_RAM_0_25@0x32(16 位)、PACKET_RAM_0_26@0x34(16 位)、PACKET_RAM_0_27@0x36(16 位)、PACKET_RAM_0_28@0x38(16 位)、PACKET_RAM_0_29@0x3A(16 位)、PACKET_RAM_0_30@0x3C(16 位)、PACKET_RAM_0_31@0x3E(16 位)、PACKET_RAM_0_32@0x40(16 位)、PACKET_RAM_0_33@0x42(16 位)、PACKET_RAM_0_34@0x44(16 位)、PACKET_RAM_0_35@0x46(16 位)、PACKET_RAM_0_36@0x48(16 位)、PACKET_RAM_0_37@0x4A(16 位)、PACKET_RAM_0_38@0x4C(16 位)、PACKET_RAM_0_39@0x4E(16 位)、PACKET_RAM_0_40@0x50(16 位)、PACKET_RAM_0_41@0x52(16 位)、PACKET_RAM_0_42@0x54(16 位)、PACKET_RAM_0_43@0x56(16 位)、PACKET_RAM_0_44@0x58(16 位)、PACKET_RAM_0_45@0x5A(16 位)、PACKET_RAM_0_46@0x5C(16 位)、PACKET_RAM_0_47@0x5E(16 位)、PACKET_RAM_0_48@0x60(16 位)、PACKET_RAM_0_49@0x62(16 位)、PACKET_RAM_0_50@0x64(16 位)、PACKET_RAM_0_51@0x66(16 位)、PACKET_RAM_0_52@0x68(16 位)、PACKET_RAM_0_53@0x6A(16 位)、PACKET_RAM_0_54@0x6C(16 位)、PACKET_RAM_0_55@0x6E(16 位)、PACKET_RAM_0_56@0x70(16 位)、PACKET_RAM_0_57@0x72(16 位)、PACKET_RAM_0_58@0x74(16 位)、PACKET_RAM_0_59@0x76(16 位)、PACKET_RAM_0_60@0x78(16 位)、PACKET_RAM_0_61@0x7A(16 位)、PACKET_RAM_0_62@0x7C(16 位)、PACKET_RAM_0_63@0x7E(16 位)、PACKET_RAM_0_64@0x80(16 位)、PACKET_RAM_0_65@0x82(16 位)、PACKET_RAM_0_66@0x84(16 位)、PACKET_RAM_0_67@0x86(16 位)、PACKET_RAM_0_68@0x88(16 位)、PACKET_RAM_0_69@0x8A(16 位)、PACKET_RAM_0_70@0x8C(16 位)、PACKET_RAM_0_71@0x8E(16 位)、PACKET_RAM_0_72@0x90(16 位)、PACKET_RAM_0_73@0x92(16 位)、PACKET_RAM_0_74@0x94(16 位)、PACKET_RAM_0_75@0x96(16 位)、PACKET_RAM_0_76@0x98(16 位)、PACKET_RAM_0_77@0x9A(16 位)、PACKET_RAM_0_78@0x9C(16 位)、PACKET_RAM_0_79@0x9E(16 位)、PACKET_RAM_0_80@0xA0(16 位)、PACKET_RAM_0_81@0xA2(16 位)、PACKET_RAM_0_82@0xA4(16 位)、PACKET_RAM_0_83@0xA6(16 位)、PACKET_RAM_0_84@0xA8(16 位)、PACKET_RAM_0_85@0xAA(16 位)、PACKET_RAM_0_86@0xAC(16 位)、PACKET_RAM_0_87@0xAE(16 位)、PACKET_RAM_0_88@0xB0(16 位)、PACKET_RAM_0_89@0xB2(16 位)、PACKET_RAM_0_90@0xB4(16 位)、PACKET_RAM_0_91@0xB6(16 位)、PACKET_RAM_0_92@0xB8(16 位)、PACKET_RAM_0_93@0xBA(16 位)、PACKET_RAM_0_94@0xBC(16 位)、PACKET_RAM_0_95@0xBE(16 位)、PACKET_RAM_0_96@0xC0(16 位)、PACKET_RAM_0_97@0xC2(16 位)、PACKET_RAM_0_98@0xC4(16 位)、PACKET_RAM_0_99@0xC6(16 位)、PACKET_RAM_0_100@0xC8(16 位)、PACKET_RAM_0_101@0xCA(16 位)、PACKET_RAM_0_102@0xCC(16 位)、PACKET_RAM_0_103@0xCE(16 位)、PACKET_RAM_0_104@0xD0(16 位)、PACKET_RAM_0_105@0xD2(16 位)、PACKET_RAM_0_106@0xD4(16 位)、PACKET_RAM_0_107@0xD6(16 位)、PACKET_RAM_0_108@0xD8(16 位)、PACKET_RAM_0_109@0xDA(16 位)、PACKET_RAM_0_110@0xDC(16 位)、PACKET_RAM_0_111@0xDE(16 位)、PACKET_RAM_0_112@0xE0(16 位)、PACKET_RAM_0_113@0xE2(16 位)、PACKET_RAM_0_114@0xE4(16 位)、PACKET_RAM_0_115@0xE6(16 位)、PACKET_RAM_0_116@0xE8(16 位)、PACKET_RAM_0_117@0xEA(16 位)、PACKET_RAM_0_118@0xEC(16 位)、PACKET_RAM_0_119@0xEE(16 位)、PACKET_RAM_0_120@0xF0(16 位)、PACKET_RAM_0_121@0xF2(16 位)、PACKET_RAM_0_122@0xF4(16 位)、PACKET_RAM_0_123@0xF6(16 位)、PACKET_RAM_0_124@0xF8(16 位)、PACKET_RAM_0_125@0xFA(16 位)、PACKET_RAM_0_126@0xFC(16 位)、PACKET_RAM_0_127@0xFE(16 位)、PACKET_RAM_0_128@0x100(16 位)、PACKET_RAM_0_129@0x102(16 位)、PACKET_RAM_0_130@0x104(16 位)、PACKET_RAM_0_131@0x106(16 位)、PACKET_RAM_0_132@0x108(16 位)、PACKET_RAM_0_133@0x10A(16 位)、PACKET_RAM_0_134@0x10C(16 位)、PACKET_RAM_0_135@0x10E(16 位)、PACKET_RAM_0_136@0x110(16 位)、PACKET_RAM_0_137@0x112(16 位)、PACKET_RAM_0_138@0x114(16 位)、PACKET_RAM_0_139@0x116(16 位)、PACKET_RAM_0_140@0x118(16 位)、PACKET_RAM_0_141@0x11A(16 位)、PACKET_RAM_0_142@0x11C(16 位)、PACKET_RAM_0_143@0x11E(16 位)、PACKET_RAM_0_144@0x120(16 位)、PACKET_RAM_0_145@0x122(16 位)、PACKET_RAM_0_146@0x124(16 位)、PACKET_RAM_0_147@0x126(16 位)、PACKET_RAM_0_148@0x128(16 位)、PACKET_RAM_0_149@0x12A(16 位)、PACKET_RAM_0_150@0x12C(16 位)、PACKET_RAM_0_151@0x12E(16 位)、PACKET_RAM_0_152@0x130(16 位)、PACKET_RAM_0_153@0x132(16 位)、PACKET_RAM_0_154@0x134(16 位)、PACKET_RAM_0_155@0x136(16 位)、PACKET_RAM_0_156@0x138(16 位)、PACKET_RAM_0_157@0x13A(16 位)、PACKET_RAM_0_158@0x13C(16 位)、PACKET_RAM_0_159@0x13E(16 位)、PACKET_RAM_0_160@0x140(16 位)、PACKET_RAM_0_161@0x142(16 位)、PACKET_RAM_0_162@0x144(16 位)、PACKET_RAM_0_163@0x146(16 位)、PACKET_RAM_0_164@0x148(16 位)、PACKET_RAM_0_165@0x14A(16 位)、PACKET_RAM_0_166@0x14C(16 位)、PACKET_RAM_0_167@0x14E(16 位)、PACKET_RAM_0_168@0x150(16 位)、PACKET_RAM_0_169@0x152(16 位)、PACKET_RAM_0_170@0x154(16 位)、PACKET_RAM_0_171@0x156(16 位)、PACKET_RAM_0_172@0x158(16 位)、PACKET_RAM_0_173@0x15A(16 位)、PACKET_RAM_0_174@0x15C(16 位)、PACKET_RAM_0_175@0x15E(16 位)、PACKET_RAM_0_176@0x160(16 位)、PACKET_RAM_0_177@0x162(16 位)、PACKET_RAM_0_178@0x164(16 位)、PACKET_RAM_0_179@0x166(16 位)、PACKET_RAM_0_180@0x168(16 位)、PACKET_RAM_0_181@0x16A(16 位)、PACKET_RAM_0_182@0x16C(16 位)、PACKET_RAM_0_183@0x16E(16 位)、PACKET_RAM_0_184@0x170(16 位)、PACKET_RAM_0_185@0x172(16 位)、PACKET_RAM_0_186@0x174(16 位)、PACKET_RAM_0_187@0x176(16 位)、PACKET_RAM_0_188@0x178(16 位)、PACKET_RAM_0_189@0x17A(16 位)、PACKET_RAM_0_190@0x17C(16 位)、PACKET_RAM_0_191@0x17E(16 位)、PACKET_RAM_0_192@0x180(16 位)、PACKET_RAM_0_193@0x182(16 位)、PACKET_RAM_0_194@0x184(16 位)、PACKET_RAM_0_195@0x186(16 位)、PACKET_RAM_0_196@0x188(16 位)、PACKET_RAM_0_197@0x18A(16 位)、PACKET_RAM_0_198@0x18C(16 位)、PACKET_RAM_0_199@0x18E(16 位)、PACKET_RAM_0_200@0x190(16 位)、PACKET_RAM_0_201@0x192(16 位)、PACKET_RAM_0_202@0x194(16 位)、PACKET_RAM_0_203@0x196(16 位)、PACKET_RAM_0_204@0x198(16 位)、PACKET_RAM_0_205@0x19A(16 位)、PACKET_RAM_0_206@0x19C(16 位)、PACKET_RAM_0_207@0x19E(16 位)、PACKET_RAM_0_208@0x1A0(16 位)、PACKET_RAM_0_209@0x1A2(16 位)、PACKET_RAM_0_210@0x1A4(16 位)、PACKET_RAM_0_211@0x1A6(16 位)、PACKET_RAM_0_212@0x1A8(16 位)、PACKET_RAM_0_213@0x1AA(16 位)、PACKET_RAM_0_214@0x1AC(16 位)、PACKET_RAM_0_215@0x1AE(16 位)、PACKET_RAM_0_216@0x1B0(16 位)、PACKET_RAM_0_217@0x1B2(16 位)、PACKET_RAM_0_218@0x1B4(16 位)、PACKET_RAM_0_219@0x1B6(16 位)、PACKET_RAM_0_220@0x1B8(16 位)、PACKET_RAM_0_221@0x1BA(16 位)、PACKET_RAM_0_222@0x1BC(16 位)、PACKET_RAM_0_223@0x1BE(16 位)、PACKET_RAM_0_224@0x1C0(16 位)、PACKET_RAM_0_225@0x1C2(16 位)、PACKET_RAM_0_226@0x1C4(16 位)、PACKET_RAM_0_227@0x1C6(16 位)、PACKET_RAM_0_228@0x1C8(16 位)、PACKET_RAM_0_229@0x1CA(16 位)、PACKET_RAM_0_230@0x1CC(16 位)、PACKET_RAM_0_231@0x1CE(16 位)、PACKET_RAM_0_232@0x1D0(16 位)、PACKET_RAM_0_233@0x1D2(16 位)、PACKET_RAM_0_234@0x1D4(16 位)、PACKET_RAM_0_235@0x1D6(16 位)、PACKET_RAM_0_236@0x1D8(16 位)、PACKET_RAM_0_237@0x1DA(16 位)、PACKET_RAM_0_238@0x1DC(16 位)、PACKET_RAM_0_239@0x1DE(16 位)、PACKET_RAM_0_240@0x1E0(16 位)、PACKET_RAM_0_241@0x1E2(16 位)、PACKET_RAM_0_242@0x1E4(16 位)、PACKET_RAM_0_243@0x1E6(16 位)、PACKET_RAM_0_244@0x1E8(16 位)、PACKET_RAM_0_245@0x1EA(16 位)、PACKET_RAM_0_246@0x1EC(16 位)、PACKET_RAM_0_247@0x1EE(16 位)、PACKET_RAM_0_248@0x1F0(16 位)、PACKET_RAM_0_249@0x1F2(16 位)、PACKET_RAM_0_250@0x1F4(16 位)、PACKET_RAM_0_251@0x1F6(16 位)、PACKET_RAM_0_252@0x1F8(16 位)、PACKET_RAM_0_253@0x1FA(16 位)、PACKET_RAM_0_254@0x1FC(16 位)、PACKET_RAM_0_255@0x1FE(16 位)、PACKET_RAM_0_256@0x200(16 位)、PACKET_RAM_0_257@0x202(16 位)、PACKET_RAM_0_258@0x204(16 位)、PACKET_RAM_0_259@0x206(16 位)、PACKET_RAM_0_260@0x208(16 位)、PACKET_RAM_0_261@0x20A(16 位)、PACKET_RAM_0_262@0x20C(16 位)、PACKET_RAM_0_263@0x20E(16 位)、PACKET_RAM_0_264@0x210(16 位)、PACKET_RAM_0_265@0x212(16 位)、PACKET_RAM_0_266@0x214(16 位)、PACKET_RAM_0_267@0x216(16 位)、PACKET_RAM_0_268@0x218(16 位)、PACKET_RAM_0_269@0x21A(16 位)、PACKET_RAM_0_270@0x21C(16 位)、PACKET_RAM_0_271@0x21E(16 位)、PACKET_RAM_0_272@0x220(16 位)、PACKET_RAM_0_273@0x222(16 位)、PACKET_RAM_0_274@0x224(16 位)、PACKET_RAM_0_275@0x226(16 位)、PACKET_RAM_0_276@0x228(16 位)、PACKET_RAM_0_277@0x22A(16 位)、PACKET_RAM_0_278@0x22C(16 位)、PACKET_RAM_0_279@0x22E(16 位)、PACKET_RAM_0_280@0x230(16 位)、PACKET_RAM_0_281@0x232(16 位)、PACKET_RAM_0_282@0x234(16 位)、PACKET_RAM_0_283@0x236(16 位)、PACKET_RAM_0_284@0x238(16 位)、PACKET_RAM_0_285@0x23A(16 位)、PACKET_RAM_0_286@0x23C(16 位)、PACKET_RAM_0_287@0x23E(16 位)、PACKET_RAM_0_288@0x240(16 位)、PACKET_RAM_0_289@0x242(16 位)、PACKET_RAM_0_290@0x244(16 位)、PACKET_RAM_0_291@0x246(16 位)、PACKET_RAM_0_292@0x248(16 位)、PACKET_RAM_0_293@0x24A(16 位)、PACKET_RAM_0_294@0x24C(16 位)、PACKET_RAM_0_295@0x24E(16 位)、PACKET_RAM_0_296@0x250(16 位)、PACKET_RAM_0_297@0x252(16 位)、PACKET_RAM_0_298@0x254(16 位)、PACKET_RAM_0_299@0x256(16 位)、PACKET_RAM_0_300@0x258(16 位)、PACKET_RAM_0_301@0x25A(16 位)、PACKET_RAM_0_302@0x25C(16 位)、PACKET_RAM_0_303@0x25E(16 位)、PACKET_RAM_0_304@0x260(16 位)、PACKET_RAM_0_305@0x262(16 位)、PACKET_RAM_0_306@0x264(16 位)、PACKET_RAM_0_307@0x266(16 位)、PACKET_RAM_0_308@0x268(16 位)、PACKET_RAM_0_309@0x26A(16 位)、PACKET_RAM_0_310@0x26C(16 位)、PACKET_RAM_0_311@0x26E(16 位)、PACKET_RAM_0_312@0x270(16 位)、PACKET_RAM_0_313@0x272(16 位)、PACKET_RAM_0_314@0x274(16 位)、PACKET_RAM_0_315@0x276(16 位)、PACKET_RAM_0_316@0x278(16 位)、PACKET_RAM_0_317@0x27A(16 位)、PACKET_RAM_0_318@0x27C(16 位)、PACKET_RAM_0_319@0x27E(16 位)、PACKET_RAM_0_320@0x280(16 位)、PACKET_RAM_0_321@0x282(16 位)、PACKET_RAM_0_322@0x284(16 位)、PACKET_RAM_0_323@0x286(16 位)、PACKET_RAM_0_324@0x288(16 位)、PACKET_RAM_0_325@0x28A(16 位)、PACKET_RAM_0_326@0x28C(16 位)、PACKET_RAM_0_327@0x28E(16 位)、PACKET_RAM_0_328@0x290(16 位)、PACKET_RAM_0_329@0x292(16 位)、PACKET_RAM_0_330@0x294(16 位)、PACKET_RAM_0_331@0x296(16 位)、PACKET_RAM_0_332@0x298(16 位)、PACKET_RAM_0_333@0x29A(16 位)、PACKET_RAM_0_334@0x29C(16 位)、PACKET_RAM_0_335@0x29E(16 位)、PACKET_RAM_0_336@0x2A0(16 位)、PACKET_RAM_0_337@0x2A2(16 位)、PACKET_RAM_0_338@0x2A4(16 位)、PACKET_RAM_0_339@0x2A6(16 位)、PACKET_RAM_0_340@0x2A8(16 位)、PACKET_RAM_0_341@0x2AA(16 位)、PACKET_RAM_0_342@0x2AC(16 位)、PACKET_RAM_0_343@0x2AE(16 位)、PACKET_RAM_0_344@0x2B0(16 位)、PACKET_RAM_0_345@0x2B2(16 位)、PACKET_RAM_0_346@0x2B4(16 位)、PACKET_RAM_0_347@0x2B6(16 位)、PACKET_RAM_0_348@0x2B8(16 位)、PACKET_RAM_0_349@0x2BA(16 位)、PACKET_RAM_0_350@0x2BC(16 位)、PACKET_RAM_0_351@0x2BE(16 位)、PACKET_RAM_0_352@0x2C0(16 位)、PACKET_RAM_0_353@0x2C2(16 位)、PACKET_RAM_0_354@0x2C4(16 位)、PACKET_RAM_0_355@0x2C6(16 位)、PACKET_RAM_0_356@0x2C8(16 位)、PACKET_RAM_0_357@0x2CA(16 位)、PACKET_RAM_0_358@0x2CC(16 位)、PACKET_RAM_0_359@0x2CE(16 位)、PACKET_RAM_0_360@0x2D0(16 位)、PACKET_RAM_0_361@0x2D2(16 位)、PACKET_RAM_0_362@0x2D4(16 位)、PACKET_RAM_0_363@0x2D6(16 位)、PACKET_RAM_0_364@0x2D8(16 位)、PACKET_RAM_0_365@0x2DA(16 位)、PACKET_RAM_0_366@0x2DC(16 位)、PACKET_RAM_0_367@0x2DE(16 位)、PACKET_RAM_0_368@0x2E0(16 位)、PACKET_RAM_0_369@0x2E2(16 位)、PACKET_RAM_0_370@0x2E4(16 位)、PACKET_RAM_0_371@0x2E6(16 位)、PACKET_RAM_0_372@0x2E8(16 位)、PACKET_RAM_0_373@0x2EA(16 位)、PACKET_RAM_0_374@0x2EC(16 位)、PACKET_RAM_0_375@0x2EE(16 位)、PACKET_RAM_0_376@0x2F0(16 位)、PACKET_RAM_0_377@0x2F2(16 位)、PACKET_RAM_0_378@0x2F4(16 位)、PACKET_RAM_0_379@0x2F6(16 位)、PACKET_RAM_0_380@0x2F8(16 位)、PACKET_RAM_0_381@0x2FA(16 位)、PACKET_RAM_0_382@0x2FC(16 位)、PACKET_RAM_0_383@0x2FE(16 位)、PACKET_RAM_0_384@0x300(16 位)、PACKET_RAM_0_385@0x302(16 位)、PACKET_RAM_0_386@0x304(16 位)、PACKET_RAM_0_387@0x306(16 位)、PACKET_RAM_0_388@0x308(16 位)、PACKET_RAM_0_389@0x30A(16 位)、PACKET_RAM_0_390@0x30C(16 位)、PACKET_RAM_0_391@0x30E(16 位)、PACKET_RAM_0_392@0x310(16 位)、PACKET_RAM_0_393@0x312(16 位)、PACKET_RAM_0_394@0x314(16 位)、PACKET_RAM_0_395@0x316(16 位)、PACKET_RAM_0_396@0x318(16 位)、PACKET_RAM_0_397@0x31A(16 位)、PACKET_RAM_0_398@0x31C(16 位)、PACKET_RAM_0_399@0x31E(16 位)、PACKET_RAM_0_400@0x320(16 位)、PACKET_RAM_0_401@0x322(16 位)、PACKET_RAM_0_402@0x324(16 位)、PACKET_RAM_0_403@0x326(16 位)、PACKET_RAM_0_404@0x328(16 位)、PACKET_RAM_0_405@0x32A(16 位)、PACKET_RAM_0_406@0x32C(16 位)、PACKET_RAM_0_407@0x32E(16 位)、PACKET_RAM_0_408@0x330(16 位)、PACKET_RAM_0_409@0x332(16 位)、PACKET_RAM_0_410@0x334(16 位)、PACKET_RAM_0_411@0x336(16 位)、PACKET_RAM_0_412@0x338(16 位)、PACKET_RAM_0_413@0x33A(16 位)、PACKET_RAM_0_414@0x33C(16 位)、PACKET_RAM_0_415@0x33E(16 位)、PACKET_RAM_0_416@0x340(16 位)、PACKET_RAM_0_417@0x342(16 位)、PACKET_RAM_0_418@0x344(16 位)、PACKET_RAM_0_419@0x346(16 位)、PACKET_RAM_0_420@0x348(16 位)、PACKET_RAM_0_421@0x34A(16 位)、PACKET_RAM_0_422@0x34C(16 位)、PACKET_RAM_0_423@0x34E(16 位)、PACKET_RAM_0_424@0x350(16 位)、PACKET_RAM_0_425@0x352(16 位)、PACKET_RAM_0_426@0x354(16 位)、PACKET_RAM_0_427@0x356(16 位)、PACKET_RAM_0_428@0x358(16 位)、PACKET_RAM_0_429@0x35A(16 位)、PACKET_RAM_0_430@0x35C(16 位)、PACKET_RAM_0_431@0x35E(16 位)、PACKET_RAM_0_432@0x360(16 位)、PACKET_RAM_0_433@0x362(16 位)、PACKET_RAM_0_434@0x364(16 位)、PACKET_RAM_0_435@0x366(16 位)、PACKET_RAM_0_436@0x368(16 位)、PACKET_RAM_0_437@0x36A(16 位)、PACKET_RAM_0_438@0x36C(16 位)、PACKET_RAM_0_439@0x36E(16 位)、PACKET_RAM_0_440@0x370(16 位)、PACKET_RAM_0_441@0x372(16 位)、PACKET_RAM_0_442@0x374(16 位)、PACKET_RAM_0_443@0x376(16 位)、PACKET_RAM_0_444@0x378(16 位)、PACKET_RAM_0_445@0x37A(16 位)、PACKET_RAM_0_446@0x37C(16 位)、PACKET_RAM_0_447@0x37E(16 位)、PACKET_RAM_0_448@0x380(16 位)、PACKET_RAM_0_449@0x382(16 位)、PACKET_RAM_0_450@0x384(16 位)、PACKET_RAM_0_451@0x386(16 位)、PACKET_RAM_0_452@0x388(16 位)、PACKET_RAM_0_453@0x38A(16 位)、PACKET_RAM_0_454@0x38C(16 位)、PACKET_RAM_0_455@0x38E(16 位)、PACKET_RAM_0_456@0x390(16 位)、PACKET_RAM_0_457@0x392(16 位)、PACKET_RAM_0_458@0x394(16 位)、PACKET_RAM_0_459@0x396(16 位)、PACKET_RAM_0_460@0x398(16 位)、PACKET_RAM_0_461@0x39A(16 位)、PACKET_RAM_0_462@0x39C(16 位)、PACKET_RAM_0_463@0x39E(16 位)、PACKET_RAM_0_464@0x3A0(16 位)、PACKET_RAM_0_465@0x3A2(16 位)、PACKET_RAM_0_466@0x3A4(16 位)、PACKET_RAM_0_467@0x3A6(16 位)、PACKET_RAM_0_468@0x3A8(16 位)、PACKET_RAM_0_469@0x3AA(16 位)、PACKET_RAM_0_470@0x3AC(16 位)、PACKET_RAM_0_471@0x3AE(16 位)、PACKET_RAM_0_472@0x3B0(16 位)、PACKET_RAM_0_473@0x3B2(16 位)、PACKET_RAM_0_474@0x3B4(16 位)、PACKET_RAM_0_475@0x3B6(16 位)、PACKET_RAM_0_476@0x3B8(16 位)、PACKET_RAM_0_477@0x3BA(16 位)、PACKET_RAM_0_478@0x3BC(16 位)、PACKET_RAM_0_479@0x3BE(16 位)、PACKET_RAM_0_480@0x3C0(16 位)、PACKET_RAM_0_481@0x3C2(16 位)、PACKET_RAM_0_482@0x3C4(16 位)、PACKET_RAM_0_483@0x3C6(16 位)、PACKET_RAM_0_484@0x3C8(16 位)、PACKET_RAM_0_485@0x3CA(16 位)、PACKET_RAM_0_486@0x3CC(16 位)、PACKET_RAM_0_487@0x3CE(16 位)、PACKET_RAM_0_488@0x3D0(16 位)、PACKET_RAM_0_489@0x3D2(16 位)、PACKET_RAM_0_490@0x3D4(16 位)、PACKET_RAM_0_491@0x3D6(16 位)、PACKET_RAM_0_492@0x3D8(16 位)、PACKET_RAM_0_493@0x3DA(16 位)、PACKET_RAM_0_494@0x3DC(16 位)、PACKET_RAM_0_495@0x3DE(16 位)、PACKET_RAM_0_496@0x3E0(16 位)、PACKET_RAM_0_497@0x3E2(16 位)、PACKET_RAM_0_498@0x3E4(16 位)、PACKET_RAM_0_499@0x3E6(16 位)、PACKET_RAM_0_500@0x3E8(16 位)、PACKET_RAM_0_501@0x3EA(16 位)、PACKET_RAM_0_502@0x3EC(16 位)、PACKET_RAM_0_503@0x3EE(16 位)、PACKET_RAM_0_504@0x3F0(16 位)、PACKET_RAM_0_505@0x3F2(16 位)、PACKET_RAM_0_506@0x3F4(16 位)、PACKET_RAM_0_507@0x3F6(16 位)、PACKET_RAM_0_508@0x3F8(16 位)、PACKET_RAM_0_509@0x3FA(16 位)、PACKET_RAM_0_510@0x3FC(16 位)、PACKET_RAM_0_511@0x3FE(16 位)、PACKET_RAM_0_512@0x400(16 位)、PACKET_RAM_0_513@0x402(16 位)、PACKET_RAM_0_514@0x404(16 位)、PACKET_RAM_0_515@0x406(16 位)、PACKET_RAM_0_516@0x408(16 位)、PACKET_RAM_0_517@0x40A(16 位)、PACKET_RAM_0_518@0x40C(16 位)、PACKET_RAM_0_519@0x40E(16 位)、PACKET_RAM_0_520@0x410(16 位)、PACKET_RAM_0_521@0x412(16 位)、PACKET_RAM_0_522@0x414(16 位)、PACKET_RAM_0_523@0x416(16 位)、PACKET_RAM_0_524@0x418(16 位)、PACKET_RAM_0_525@0x41A(16 位)、PACKET_RAM_0_526@0x41C(16 位)、PACKET_RAM_0_527@0x41E(16 位)、PACKET_RAM_0_528@0x420(16 位)、PACKET_RAM_0_529@0x422(16 位)、PACKET_RAM_0_530@0x424(16 位)、PACKET_RAM_0_531@0x426(16 位)、PACKET_RAM_0_532@0x428(16 位)、PACKET_RAM_0_533@0x42A(16 位)、PACKET_RAM_0_534@0x42C(16 位)、PACKET_RAM_0_535@0x42E(16 位)、PACKET_RAM_0_536@0x430(16 位)、PACKET_RAM_0_537@0x432(16 位)、PACKET_RAM_0_538@0x434(16 位)、PACKET_RAM_0_539@0x436(16 位)、PACKET_RAM_0_540@0x438(16 位)、PACKET_RAM_0_541@0x43A(16 位)、PACKET_RAM_0_542@0x43C(16 位)、PACKET_RAM_0_543@0x43E(16 位)、PACKET_RAM_1_0@0x440(16 位)、PACKET_RAM_1_1@0x442(16 位)、PACKET_RAM_1_2@0x444(16 位)、PACKET_RAM_1_3@0x446(16 位)、PACKET_RAM_1_4@0x448(16 位)、PACKET_RAM_1_5@0x44A(16 位)、PACKET_RAM_1_6@0x44C(16 位)、PACKET_RAM_1_7@0x44E(16 位)、PACKET_RAM_1_8@0x450(16 位)、PACKET_RAM_1_9@0x452(16 位)、PACKET_RAM_1_10@0x454(16 位)、PACKET_RAM_1_11@0x456(16 位)、PACKET_RAM_1_12@0x458(16 位)、PACKET_RAM_1_13@0x45A(16 位)、PACKET_RAM_1_14@0x45C(16 位)、PACKET_RAM_1_15@0x45E(16 位)、PACKET_RAM_1_16@0x460(16 位)、PACKET_RAM_1_17@0x462(16 位)、PACKET_RAM_1_18@0x464(16 位)、PACKET_RAM_1_19@0x466(16 位)、PACKET_RAM_1_20@0x468(16 位)、PACKET_RAM_1_21@0x46A(16 位)、PACKET_RAM_1_22@0x46C(16 位)、PACKET_RAM_1_23@0x46E(16 位)、PACKET_RAM_1_24@0x470(16 位)、PACKET_RAM_1_25@0x472(16 位)、PACKET_RAM_1_26@0x474(16 位)、PACKET_RAM_1_27@0x476(16 位)、PACKET_RAM_1_28@0x478(16 位)、PACKET_RAM_1_29@0x47A(16 位)、PACKET_RAM_1_30@0x47C(16 位)、PACKET_RAM_1_31@0x47E(16 位)、PACKET_RAM_1_32@0x480(16 位)、PACKET_RAM_1_33@0x482(16 位)、PACKET_RAM_1_34@0x484(16 位)、PACKET_RAM_1_35@0x486(16 位)、PACKET_RAM_1_36@0x488(16 位)、PACKET_RAM_1_37@0x48A(16 位)、PACKET_RAM_1_38@0x48C(16 位)、PACKET_RAM_1_39@0x48E(16 位)、PACKET_RAM_1_40@0x490(16 位)、PACKET_RAM_1_41@0x492(16 位)、PACKET_RAM_1_42@0x494(16 位)、PACKET_RAM_1_43@0x496(16 位)、PACKET_RAM_1_44@0x498(16 位)、PACKET_RAM_1_45@0x49A(16 位)、PACKET_RAM_1_46@0x49C(16 位)、PACKET_RAM_1_47@0x49E(16 位)、PACKET_RAM_1_48@0x4A0(16 位)、PACKET_RAM_1_49@0x4A2(16 位)、PACKET_RAM_1_50@0x4A4(16 位)、PACKET_RAM_1_51@0x4A6(16 位)、PACKET_RAM_1_52@0x4A8(16 位)、PACKET_RAM_1_53@0x4AA(16 位)、PACKET_RAM_1_54@0x4AC(16 位)、PACKET_RAM_1_55@0x4AE(16 位)、PACKET_RAM_1_56@0x4B0(16 位)、PACKET_RAM_1_57@0x4B2(16 位)、PACKET_RAM_1_58@0x4B4(16 位)、PACKET_RAM_1_59@0x4B6(16 位)、PACKET_RAM_1_60@0x4B8(16 位)、PACKET_RAM_1_61@0x4BA(16 位)、PACKET_RAM_1_62@0x4BC(16 位)、PACKET_RAM_1_63@0x4BE(16 位)、PACKET_RAM_1_64@0x4C0(16 位)、PACKET_RAM_1_65@0x4C2(16 位)、PACKET_RAM_1_66@0x4C4(16 位)、PACKET_RAM_1_67@0x4C6(16 位)、PACKET_RAM_1_68@0x4C8(16 位)、PACKET_RAM_1_69@0x4CA(16 位)、PACKET_RAM_1_70@0x4CC(16 位)、PACKET_RAM_1_71@0x4CE(16 位)、PACKET_RAM_1_72@0x4D0(16 位)、PACKET_RAM_1_73@0x4D2(16 位)、PACKET_RAM_1_74@0x4D4(16 位)、PACKET_RAM_1_75@0x4D6(16 位)、PACKET_RAM_1_76@0x4D8(16 位)、PACKET_RAM_1_77@0x4DA(16 位)、PACKET_RAM_1_78@0x4DC(16 位)、PACKET_RAM_1_79@0x4DE(16 位)、PACKET_RAM_1_80@0x4E0(16 位)、PACKET_RAM_1_81@0x4E2(16 位)、PACKET_RAM_1_82@0x4E4(16 位)、PACKET_RAM_1_83@0x4E6(16 位)、PACKET_RAM_1_84@0x4E8(16 位)、PACKET_RAM_1_85@0x4EA(16 位)、PACKET_RAM_1_86@0x4EC(16 位)、PACKET_RAM_1_87@0x4EE(16 位)、PACKET_RAM_1_88@0x4F0(16 位)、PACKET_RAM_1_89@0x4F2(16 位)、PACKET_RAM_1_90@0x4F4(16 位)、PACKET_RAM_1_91@0x4F6(16 位)、PACKET_RAM_1_92@0x4F8(16 位)、PACKET_RAM_1_93@0x4FA(16 位)、PACKET_RAM_1_94@0x4FC(16 位)、PACKET_RAM_1_95@0x4FE(16 位)、PACKET_RAM_1_96@0x500(16 位)、PACKET_RAM_1_97@0x502(16 位)、PACKET_RAM_1_98@0x504(16 位)、PACKET_RAM_1_99@0x506(16 位)、PACKET_RAM_1_100@0x508(16 位)、PACKET_RAM_1_101@0x50A(16 位)、PACKET_RAM_1_102@0x50C(16 位)、PACKET_RAM_1_103@0x50E(16 位)、PACKET_RAM_1_104@0x510(16 位)、PACKET_RAM_1_105@0x512(16 位)、PACKET_RAM_1_106@0x514(16 位)、PACKET_RAM_1_107@0x516(16 位)、PACKET_RAM_1_108@0x518(16 位)、PACKET_RAM_1_109@0x51A(16 位)、PACKET_RAM_1_110@0x51C(16 位)、PACKET_RAM_1_111@0x51E(16 位)、PACKET_RAM_1_112@0x520(16 位)、PACKET_RAM_1_113@0x522(16 位)、PACKET_RAM_1_114@0x524(16 位)、PACKET_RAM_1_115@0x526(16 位)、PACKET_RAM_1_116@0x528(16 位)、PACKET_RAM_1_117@0x52A(16 位)、PACKET_RAM_1_118@0x52C(16 位)、PACKET_RAM_1_119@0x52E(16 位)、PACKET_RAM_1_120@0x530(16 位)、PACKET_RAM_1_121@0x532(16 位)、PACKET_RAM_1_122@0x534(16 位)、PACKET_RAM_1_123@0x536(16 位)、PACKET_RAM_1_124@0x538(16 位)、PACKET_RAM_1_125@0x53A(16 位)、PACKET_RAM_1_126@0x53C(16 位)、PACKET_RAM_1_127@0x53E(16 位)、PACKET_RAM_1_128@0x540(16 位)、PACKET_RAM_1_129@0x542(16 位)、PACKET_RAM_1_130@0x544(16 位)、PACKET_RAM_1_131@0x546(16 位)、PACKET_RAM_1_132@0x548(16 位)、PACKET_RAM_1_133@0x54A(16 位)、PACKET_RAM_1_134@0x54C(16 位)、PACKET_RAM_1_135@0x54E(16 位)、PACKET_RAM_1_136@0x550(16 位)、PACKET_RAM_1_137@0x552(16 位)、PACKET_RAM_1_138@0x554(16 位)、PACKET_RAM_1_139@0x556(16 位)、PACKET_RAM_1_140@0x558(16 位)、PACKET_RAM_1_141@0x55A(16 位)、PACKET_RAM_1_142@0x55C(16 位)、PACKET_RAM_1_143@0x55E(16 位)、PACKET_RAM_1_144@0x560(16 位)、PACKET_RAM_1_145@0x562(16 位)、PACKET_RAM_1_146@0x564(16 位)、PACKET_RAM_1_147@0x566(16 位)、PACKET_RAM_1_148@0x568(16 位)、PACKET_RAM_1_149@0x56A(16 位)、PACKET_RAM_1_150@0x56C(16 位)、PACKET_RAM_1_151@0x56E(16 位)、PACKET_RAM_1_152@0x570(16 位)、PACKET_RAM_1_153@0x572(16 位)、PACKET_RAM_1_154@0x574(16 位)、PACKET_RAM_1_155@0x576(16 位)、PACKET_RAM_1_156@0x578(16 位)、PACKET_RAM_1_157@0x57A(16 位)、PACKET_RAM_1_158@0x57C(16 位)、PACKET_RAM_1_159@0x57E(16 位)、PACKET_RAM_1_160@0x580(16 位)、PACKET_RAM_1_161@0x582(16 位)、PACKET_RAM_1_162@0x584(16 位)、PACKET_RAM_1_163@0x586(16 位)、PACKET_RAM_1_164@0x588(16 位)、PACKET_RAM_1_165@0x58A(16 位)、PACKET_RAM_1_166@0x58C(16 位)、PACKET_RAM_1_167@0x58E(16 位)、PACKET_RAM_1_168@0x590(16 位)、PACKET_RAM_1_169@0x592(16 位)、PACKET_RAM_1_170@0x594(16 位)、PACKET_RAM_1_171@0x596(16 位)、PACKET_RAM_1_172@0x598(16 位)、PACKET_RAM_1_173@0x59A(16 位)、PACKET_RAM_1_174@0x59C(16 位)、PACKET_RAM_1_175@0x59E(16 位)、PACKET_RAM_1_176@0x5A0(16 位)、PACKET_RAM_1_177@0x5A2(16 位)、PACKET_RAM_1_178@0x5A4(16 位)、PACKET_RAM_1_179@0x5A6(16 位)、PACKET_RAM_1_180@0x5A8(16 位)、PACKET_RAM_1_181@0x5AA(16 位)、PACKET_RAM_1_182@0x5AC(16 位)、PACKET_RAM_1_183@0x5AE(16 位)、PACKET_RAM_1_184@0x5B0(16 位)、PACKET_RAM_1_185@0x5B2(16 位)、PACKET_RAM_1_186@0x5B4(16 位)、PACKET_RAM_1_187@0x5B6(16 位)、PACKET_RAM_1_188@0x5B8(16 位)、PACKET_RAM_1_189@0x5BA(16 位)、PACKET_RAM_1_190@0x5BC(16 位)、PACKET_RAM_1_191@0x5BE(16 位)、PACKET_RAM_1_192@0x5C0(16 位)、PACKET_RAM_1_193@0x5C2(16 位)、PACKET_RAM_1_194@0x5C4(16 位)、PACKET_RAM_1_195@0x5C6(16 位)、PACKET_RAM_1_196@0x5C8(16 位)、PACKET_RAM_1_197@0x5CA(16 位)、PACKET_RAM_1_198@0x5CC(16 位)、PACKET_RAM_1_199@0x5CE(16 位)、PACKET_RAM_1_200@0x5D0(16 位)、PACKET_RAM_1_201@0x5D2(16 位)、PACKET_RAM_1_202@0x5D4(16 位)、PACKET_RAM_1_203@0x5D6(16 位)、PACKET_RAM_1_204@0x5D8(16 位)、PACKET_RAM_1_205@0x5DA(16 位)、PACKET_RAM_1_206@0x5DC(16 位)、PACKET_RAM_1_207@0x5DE(16 位)、PACKET_RAM_1_208@0x5E0(16 位)、PACKET_RAM_1_209@0x5E2(16 位)、PACKET_RAM_1_210@0x5E4(16 位)、PACKET_RAM_1_211@0x5E6(16 位)、PACKET_RAM_1_212@0x5E8(16 位)、PACKET_RAM_1_213@0x5EA(16 位)、PACKET_RAM_1_214@0x5EC(16 位)、PACKET_RAM_1_215@0x5EE(16 位)、PACKET_RAM_1_216@0x5F0(16 位)、PACKET_RAM_1_217@0x5F2(16 位)、PACKET_RAM_1_218@0x5F4(16 位)、PACKET_RAM_1_219@0x5F6(16 位)、PACKET_RAM_1_220@0x5F8(16 位)、PACKET_RAM_1_221@0x5FA(16 位)、PACKET_RAM_1_222@0x5FC(16 位)、PACKET_RAM_1_223@0x5FE(16 位)、PACKET_RAM_1_224@0x600(16 位)、PACKET_RAM_1_225@0x602(16 位)、PACKET_RAM_1_226@0x604(16 位)、PACKET_RAM_1_227@0x606(16 位)、PACKET_RAM_1_228@0x608(16 位)、PACKET_RAM_1_229@0x60A(16 位)、PACKET_RAM_1_230@0x60C(16 位)、PACKET_RAM_1_231@0x60E(16 位)、PACKET_RAM_1_232@0x610(16 位)、PACKET_RAM_1_233@0x612(16 位)、PACKET_RAM_1_234@0x614(16 位)、PACKET_RAM_1_235@0x616(16 位)、PACKET_RAM_1_236@0x618(16 位)、PACKET_RAM_1_237@0x61A(16 位)、PACKET_RAM_1_238@0x61C(16 位)、PACKET_RAM_1_239@0x61E(16 位)、PACKET_RAM_1_240@0x620(16 位)、PACKET_RAM_1_241@0x622(16 位)、PACKET_RAM_1_242@0x624(16 位)、PACKET_RAM_1_243@0x626(16 位)、PACKET_RAM_1_244@0x628(16 位)、PACKET_RAM_1_245@0x62A(16 位)、PACKET_RAM_1_246@0x62C(16 位)、PACKET_RAM_1_247@0x62E(16 位)、PACKET_RAM_1_248@0x630(16 位)、PACKET_RAM_1_249@0x632(16 位)、PACKET_RAM_1_250@0x634(16 位)、PACKET_RAM_1_251@0x636(16 位)、PACKET_RAM_1_252@0x638(16 位)、PACKET_RAM_1_253@0x63A(16 位)、PACKET_RAM_1_254@0x63C(16 位)、PACKET_RAM_1_255@0x63E(16 位)、PACKET_RAM_1_256@0x640(16 位)、PACKET_RAM_1_257@0x642(16 位)、PACKET_RAM_1_258@0x644(16 位)、PACKET_RAM_1_259@0x646(16 位)、PACKET_RAM_1_260@0x648(16 位)、PACKET_RAM_1_261@0x64A(16 位)、PACKET_RAM_1_262@0x64C(16 位)、PACKET_RAM_1_263@0x64E(16 位)、PACKET_RAM_1_264@0x650(16 位)、PACKET_RAM_1_265@0x652(16 位)、PACKET_RAM_1_266@0x654(16 位)、PACKET_RAM_1_267@0x656(16 位)、PACKET_RAM_1_268@0x658(16 位)、PACKET_RAM_1_269@0x65A(16 位)、PACKET_RAM_1_270@0x65C(16 位)、PACKET_RAM_1_271@0x65E(16 位)、PACKET_RAM_1_272@0x660(16 位)、PACKET_RAM_1_273@0x662(16 位)、PACKET_RAM_1_274@0x664(16 位)、PACKET_RAM_1_275@0x666(16 位)、PACKET_RAM_1_276@0x668(16 位)、PACKET_RAM_1_277@0x66A(16 位)、PACKET_RAM_1_278@0x66C(16 位)、PACKET_RAM_1_279@0x66E(16 位)、PACKET_RAM_1_280@0x670(16 位)、PACKET_RAM_1_281@0x672(16 位)、PACKET_RAM_1_282@0x674(16 位)、PACKET_RAM_1_283@0x676(16 位)、PACKET_RAM_1_284@0x678(16 位)、PACKET_RAM_1_285@0x67A(16 位)、PACKET_RAM_1_286@0x67C(16 位)、PACKET_RAM_1_287@0x67E(16 位)、PACKET_RAM_1_288@0x680(16 位)、PACKET_RAM_1_289@0x682(16 位)、PACKET_RAM_1_290@0x684(16 位)、PACKET_RAM_1_291@0x686(16 位)、PACKET_RAM_1_292@0x688(16 位)、PACKET_RAM_1_293@0x68A(16 位)、PACKET_RAM_1_294@0x68C(16 位)、PACKET_RAM_1_295@0x68E(16 位)、PACKET_RAM_1_296@0x690(16 位)、PACKET_RAM_1_297@0x692(16 位)、PACKET_RAM_1_298@0x694(16 位)、PACKET_RAM_1_299@0x696(16 位)、PACKET_RAM_1_300@0x698(16 位)、PACKET_RAM_1_301@0x69A(16 位)、PACKET_RAM_1_302@0x69C(16 位)、PACKET_RAM_1_303@0x69E(16 位)、PACKET_RAM_1_304@0x6A0(16 位)、PACKET_RAM_1_305@0x6A2(16 位)、PACKET_RAM_1_306@0x6A4(16 位)、PACKET_RAM_1_307@0x6A6(16 位)、PACKET_RAM_1_308@0x6A8(16 位)、PACKET_RAM_1_309@0x6AA(16 位)、PACKET_RAM_1_310@0x6AC(16 位)、PACKET_RAM_1_311@0x6AE(16 位)、PACKET_RAM_1_312@0x6B0(16 位)、PACKET_RAM_1_313@0x6B2(16 位)、PACKET_RAM_1_314@0x6B4(16 位)、PACKET_RAM_1_315@0x6B6(16 位)、PACKET_RAM_1_316@0x6B8(16 位)、PACKET_RAM_1_317@0x6BA(16 位)、PACKET_RAM_1_318@0x6BC(16 位)、PACKET_RAM_1_319@0x6BE(16 位)、PACKET_RAM_1_320@0x6C0(16 位)、PACKET_RAM_1_321@0x6C2(16 位)、PACKET_RAM_1_322@0x6C4(16 位)、PACKET_RAM_1_323@0x6C6(16 位)、PACKET_RAM_1_324@0x6C8(16 位)、PACKET_RAM_1_325@0x6CA(16 位)、PACKET_RAM_1_326@0x6CC(16 位)、PACKET_RAM_1_327@0x6CE(16 位)、PACKET_RAM_1_328@0x6D0(16 位)、PACKET_RAM_1_329@0x6D2(16 位)、PACKET_RAM_1_330@0x6D4(16 位)、PACKET_RAM_1_331@0x6D6(16 位)、PACKET_RAM_1_332@0x6D8(16 位)、PACKET_RAM_1_333@0x6DA(16 位)、PACKET_RAM_1_334@0x6DC(16 位)、PACKET_RAM_1_335@0x6DE(16 位)、PACKET_RAM_1_336@0x6E0(16 位)、PACKET_RAM_1_337@0x6E2(16 位)、PACKET_RAM_1_338@0x6E4(16 位)、PACKET_RAM_1_339@0x6E6(16 位)、PACKET_RAM_1_340@0x6E8(16 位)、PACKET_RAM_1_341@0x6EA(16 位)、PACKET_RAM_1_342@0x6EC(16 位)、PACKET_RAM_1_343@0x6EE(16 位)、PACKET_RAM_1_344@0x6F0(16 位)、PACKET_RAM_1_345@0x6F2(16 位)、PACKET_RAM_1_346@0x6F4(16 位)、PACKET_RAM_1_347@0x6F6(16 位)、PACKET_RAM_1_348@0x6F8(16 位)、PACKET_RAM_1_349@0x6FA(16 位)、PACKET_RAM_1_350@0x6FC(16 位)、PACKET_RAM_1_351@0x6FE(16 位)、PACKET_RAM_1_352@0x700(16 位)、PACKET_RAM_1_353@0x702(16 位)、PACKET_RAM_1_354@0x704(16 位)、PACKET_RAM_1_355@0x706(16 位)、PACKET_RAM_1_356@0x708(16 位)、PACKET_RAM_1_357@0x70A(16 位)、PACKET_RAM_1_358@0x70C(16 位)、PACKET_RAM_1_359@0x70E(16 位)、PACKET_RAM_1_360@0x710(16 位)、PACKET_RAM_1_361@0x712(16 位)、PACKET_RAM_1_362@0x714(16 位)、PACKET_RAM_1_363@0x716(16 位)、PACKET_RAM_1_364@0x718(16 位)、PACKET_RAM_1_365@0x71A(16 位)、PACKET_RAM_1_366@0x71C(16 位)、PACKET_RAM_1_367@0x71E(16 位)、PACKET_RAM_1_368@0x720(16 位)、PACKET_RAM_1_369@0x722(16 位)、PACKET_RAM_1_370@0x724(16 位)、PACKET_RAM_1_371@0x726(16 位)、PACKET_RAM_1_372@0x728(16 位)、PACKET_RAM_1_373@0x72A(16 位)、PACKET_RAM_1_374@0x72C(16 位)、PACKET_RAM_1_375@0x72E(16 位)、PACKET_RAM_1_376@0x730(16 位)、PACKET_RAM_1_377@0x732(16 位)、PACKET_RAM_1_378@0x734(16 位)、PACKET_RAM_1_379@0x736(16 位)、PACKET_RAM_1_380@0x738(16 位)、PACKET_RAM_1_381@0x73A(16 位)、PACKET_RAM_1_382@0x73C(16 位)、PACKET_RAM_1_383@0x73E(16 位)、PACKET_RAM_1_384@0x740(16 位)、PACKET_RAM_1_385@0x742(16 位)、PACKET_RAM_1_386@0x744(16 位)、PACKET_RAM_1_387@0x746(16 位)、PACKET_RAM_1_388@0x748(16 位)、PACKET_RAM_1_389@0x74A(16 位)、PACKET_RAM_1_390@0x74C(16 位)、PACKET_RAM_1_391@0x74E(16 位)、PACKET_RAM_1_392@0x750(16 位)、PACKET_RAM_1_393@0x752(16 位)、PACKET_RAM_1_394@0x754(16 位)、PACKET_RAM_1_395@0x756(16 位)、PACKET_RAM_1_396@0x758(16 位)、PACKET_RAM_1_397@0x75A(16 位)、PACKET_RAM_1_398@0x75C(16 位)、PACKET_RAM_1_399@0x75E(16 位)、PACKET_RAM_1_400@0x760(16 位)、PACKET_RAM_1_401@0x762(16 位)、PACKET_RAM_1_402@0x764(16 位)、PACKET_RAM_1_403@0x766(16 位)、PACKET_RAM_1_404@0x768(16 位)、PACKET_RAM_1_405@0x76A(16 位)、PACKET_RAM_1_406@0x76C(16 位)、PACKET_RAM_1_407@0x76E(16 位)、PACKET_RAM_1_408@0x770(16 位)、PACKET_RAM_1_409@0x772(16 位)、PACKET_RAM_1_410@0x774(16 位)、PACKET_RAM_1_411@0x776(16 位)、PACKET_RAM_1_412@0x778(16 位)、PACKET_RAM_1_413@0x77A(16 位)、PACKET_RAM_1_414@0x77C(16 位)、PACKET_RAM_1_415@0x77E(16 位)、PACKET_RAM_1_416@0x780(16 位)、PACKET_RAM_1_417@0x782(16 位)、PACKET_RAM_1_418@0x784(16 位)、PACKET_RAM_1_419@0x786(16 位)、PACKET_RAM_1_420@0x788(16 位)、PACKET_RAM_1_421@0x78A(16 位)、PACKET_RAM_1_422@0x78C(16 位)、PACKET_RAM_1_423@0x78E(16 位)、PACKET_RAM_1_424@0x790(16 位)、PACKET_RAM_1_425@0x792(16 位)、PACKET_RAM_1_426@0x794(16 位)、PACKET_RAM_1_427@0x796(16 位)、PACKET_RAM_1_428@0x798(16 位)、PACKET_RAM_1_429@0x79A(16 位)、PACKET_RAM_1_430@0x79C(16 位)、PACKET_RAM_1_431@0x79E(16 位)、PACKET_RAM_1_432@0x7A0(16 位)、PACKET_RAM_1_433@0x7A2(16 位)、PACKET_RAM_1_434@0x7A4(16 位)、PACKET_RAM_1_435@0x7A6(16 位)、PACKET_RAM_1_436@0x7A8(16 位)、PACKET_RAM_1_437@0x7AA(16 位)、PACKET_RAM_1_438@0x7AC(16 位)、PACKET_RAM_1_439@0x7AE(16 位)、PACKET_RAM_1_440@0x7B0(16 位)、PACKET_RAM_1_441@0x7B2(16 位)、PACKET_RAM_1_442@0x7B4(16 位)、PACKET_RAM_1_443@0x7B6(16 位)、PACKET_RAM_1_444@0x7B8(16 位)、PACKET_RAM_1_445@0x7BA(16 位)、PACKET_RAM_1_446@0x7BC(16 位)、PACKET_RAM_1_447@0x7BE(16 位)、PACKET_RAM_1_448@0x7C0(16 位)、PACKET_RAM_1_449@0x7C2(16 位)、PACKET_RAM_1_450@0x7C4(16 位)、PACKET_RAM_1_451@0x7C6(16 位)、PACKET_RAM_1_452@0x7C8(16 位)、PACKET_RAM_1_453@0x7CA(16 位)、PACKET_RAM_1_454@0x7CC(16 位)、PACKET_RAM_1_455@0x7CE(16 位)、PACKET_RAM_1_456@0x7D0(16 位)、PACKET_RAM_1_457@0x7D2(16 位)、PACKET_RAM_1_458@0x7D4(16 位)、PACKET_RAM_1_459@0x7D6(16 位)、PACKET_RAM_1_460@0x7D8(16 位)、PACKET_RAM_1_461@0x7DA(16 位)、PACKET_RAM_1_462@0x7DC(16 位)、PACKET_RAM_1_463@0x7DE(16 位)、PACKET_RAM_1_464@0x7E0(16 位)、PACKET_RAM_1_465@0x7E2(16 位)、PACKET_RAM_1_466@0x7E4(16 位)、PACKET_RAM_1_467@0x7E6(16 位)、PACKET_RAM_1_468@0x7E8(16 位)、PACKET_RAM_1_469@0x7EA(16 位)、PACKET_RAM_1_470@0x7EC(16 位)、PACKET_RAM_1_471@0x7EE(16 位)、PACKET_RAM_1_472@0x7F0(16 位)、PACKET_RAM_1_473@0x7F2(16 位)、PACKET_RAM_1_474@0x7F4(16 位)、PACKET_RAM_1_475@0x7F6(16 位)、PACKET_RAM_1_476@0x7F8(16 位)、PACKET_RAM_1_477@0x7FA(16 位)、PACKET_RAM_1_478@0x7FC(16 位)、PACKET_RAM_1_479@0x7FE(16 位)、PACKET_RAM_1_480@0x800(16 位)、PACKET_RAM_1_481@0x802(16 位)、PACKET_RAM_1_482@0x804(16 位)、PACKET_RAM_1_483@0x806(16 位)、PACKET_RAM_1_484@0x808(16 位)、PACKET_RAM_1_485@0x80A(16 位)、PACKET_RAM_1_486@0x80C(16 位)、PACKET_RAM_1_487@0x80E(16 位)、PACKET_RAM_1_488@0x810(16 位)、PACKET_RAM_1_489@0x812(16 位)、PACKET_RAM_1_490@0x814(16 位)、PACKET_RAM_1_491@0x816(16 位)、PACKET_RAM_1_492@0x818(16 位)、PACKET_RAM_1_493@0x81A(16 位)、PACKET_RAM_1_494@0x81C(16 位)、PACKET_RAM_1_495@0x81E(16 位)、PACKET_RAM_1_496@0x820(16 位)、PACKET_RAM_1_497@0x822(16 位)、PACKET_RAM_1_498@0x824(16 位)、PACKET_RAM_1_499@0x826(16 位)、PACKET_RAM_1_500@0x828(16 位)、PACKET_RAM_1_501@0x82A(16 位)、PACKET_RAM_1_502@0x82C(16 位)、PACKET_RAM_1_503@0x82E(16 位)、PACKET_RAM_1_504@0x830(16 位)、PACKET_RAM_1_505@0x832(16 位)、PACKET_RAM_1_506@0x834(16 位)、PACKET_RAM_1_507@0x836(16 位)、PACKET_RAM_1_508@0x838(16 位)、PACKET_RAM_1_509@0x83A(16 位)、PACKET_RAM_1_510@0x83C(16 位)、PACKET_RAM_1_511@0x83E(16 位)、PACKET_RAM_1_512@0x840(16 位)、PACKET_RAM_1_513@0x842(16 位)、PACKET_RAM_1_514@0x844(16 位)、PACKET_RAM_1_515@0x846(16 位)、PACKET_RAM_1_516@0x848(16 位)、PACKET_RAM_1_517@0x84A(16 位)、PACKET_RAM_1_518@0x84C(16 位)、PACKET_RAM_1_519@0x84E(16 位)、PACKET_RAM_1_520@0x850(16 位)、PACKET_RAM_1_521@0x852(16 位)、PACKET_RAM_1_522@0x854(16 位)、PACKET_RAM_1_523@0x856(16 位)、PACKET_RAM_1_524@0x858(16 位)、PACKET_RAM_1_525@0x85A(16 位)、PACKET_RAM_1_526@0x85C(16 位)、PACKET_RAM_1_527@0x85E(16 位)、PACKET_RAM_1_528@0x860(16 位)、PACKET_RAM_1_529@0x862(16 位)、PACKET_RAM_1_530@0x864(16 位)、PACKET_RAM_1_531@0x866(16 位)、PACKET_RAM_1_532@0x868(16 位)、PACKET_RAM_1_533@0x86A(16 位)、PACKET_RAM_1_534@0x86C(16 位)、PACKET_RAM_1_535@0x86E(16 位)、PACKET_RAM_1_536@0x870(16 位)、PACKET_RAM_1_537@0x872(16 位)、PACKET_RAM_1_538@0x874(16 位)、PACKET_RAM_1_539@0x876(16 位)、PACKET_RAM_1_540@0x878(16 位)、PACKET_RAM_1_541@0x87A(16 位)、PACKET_RAM_1_542@0x87C(16 位)、PACKET_RAM_1_543@0x87E(16 位)
 */
#define ZL_XCVR_PKT_RAM ((zl_xcvr_pkt_ram_t *)0x4005C700u)
typedef struct {
  volatile uint32_t IRQSTS;
  volatile uint32_t PHY_CTRL;
  volatile uint32_t EVENT_TMR;
  volatile uint32_t TIMESTAMP;
  volatile uint32_t T1CMP;
  volatile uint32_t T2CMP;
  volatile uint32_t T2PRIMECMP;
  volatile uint32_t T3CMP;
  volatile uint32_t T4CMP;
  volatile uint32_t PA_PWR;
  volatile uint32_t CHANNEL_NUM0;
  volatile uint32_t LQI_AND_RSSI;
  volatile uint32_t MACSHORTADDRS0;
  volatile uint32_t MACLONGADDRS0_LSB;
  volatile uint32_t MACLONGADDRS0_MSB;
  volatile uint32_t RX_FRAME_FILTER;
  volatile uint32_t CCA_LQI_CTRL;
  volatile uint32_t CCA2_CTRL;
  volatile uint32_t RESERVED_48;
  volatile uint32_t DSM_CTRL;
  volatile uint32_t BSM_CTRL;
  volatile uint32_t MACSHORTADDRS1;
  volatile uint32_t MACLONGADDRS1_LSB;
  volatile uint32_t MACLONGADDRS1_MSB;
  volatile uint32_t DUAL_PAN_CTRL;
  volatile uint32_t CHANNEL_NUM1;
  volatile uint32_t SAM_CTRL;
  volatile uint32_t SAM_TABLE;
  volatile uint32_t SAM_MATCH;
  volatile uint32_t SAM_FREE_IDX;
  volatile uint32_t SEQ_CTRL_STS;
  volatile uint32_t ACKDELAY;
  volatile uint32_t FILTERFAIL_CODE;
  volatile uint32_t RX_WTR_MARK;
  volatile uint32_t RESERVED_88;
  volatile uint32_t SLOT_PRELOAD;
  volatile uint32_t SEQ_STATE;
  volatile uint32_t TMR_PRESCALE;
  volatile uint32_t LENIENCY_LSB;
  volatile uint32_t LENIENCY_MSB;
  volatile uint32_t PART_ID;
} zl_zll_t;

/* ZLL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PKT_BUFFER_TX0@0x100(16 位)、PKT_BUFFER_TX1@0x102(16 位)、PKT_BUFFER_TX2@0x104(16 位)、PKT_BUFFER_TX3@0x106(16 位)、PKT_BUFFER_TX4@0x108(16 位)、PKT_BUFFER_TX5@0x10A(16 位)、PKT_BUFFER_TX6@0x10C(16 位)、PKT_BUFFER_TX7@0x10E(16 位)、PKT_BUFFER_TX8@0x110(16 位)、PKT_BUFFER_TX9@0x112(16 位)、PKT_BUFFER_TX10@0x114(16 位)、PKT_BUFFER_TX11@0x116(16 位)、PKT_BUFFER_TX12@0x118(16 位)、PKT_BUFFER_TX13@0x11A(16 位)、PKT_BUFFER_TX14@0x11C(16 位)、PKT_BUFFER_TX15@0x11E(16 位)、PKT_BUFFER_TX16@0x120(16 位)、PKT_BUFFER_TX17@0x122(16 位)、PKT_BUFFER_TX18@0x124(16 位)、PKT_BUFFER_TX19@0x126(16 位)、PKT_BUFFER_TX20@0x128(16 位)、PKT_BUFFER_TX21@0x12A(16 位)、PKT_BUFFER_TX22@0x12C(16 位)、PKT_BUFFER_TX23@0x12E(16 位)、PKT_BUFFER_TX24@0x130(16 位)、PKT_BUFFER_TX25@0x132(16 位)、PKT_BUFFER_TX26@0x134(16 位)、PKT_BUFFER_TX27@0x136(16 位)、PKT_BUFFER_TX28@0x138(16 位)、PKT_BUFFER_TX29@0x13A(16 位)、PKT_BUFFER_TX30@0x13C(16 位)、PKT_BUFFER_TX31@0x13E(16 位)、PKT_BUFFER_TX32@0x140(16 位)、PKT_BUFFER_TX33@0x142(16 位)、PKT_BUFFER_TX34@0x144(16 位)、PKT_BUFFER_TX35@0x146(16 位)、PKT_BUFFER_TX36@0x148(16 位)、PKT_BUFFER_TX37@0x14A(16 位)、PKT_BUFFER_TX38@0x14C(16 位)、PKT_BUFFER_TX39@0x14E(16 位)、PKT_BUFFER_TX40@0x150(16 位)、PKT_BUFFER_TX41@0x152(16 位)、PKT_BUFFER_TX42@0x154(16 位)、PKT_BUFFER_TX43@0x156(16 位)、PKT_BUFFER_TX44@0x158(16 位)、PKT_BUFFER_TX45@0x15A(16 位)、PKT_BUFFER_TX46@0x15C(16 位)、PKT_BUFFER_TX47@0x15E(16 位)、PKT_BUFFER_TX48@0x160(16 位)、PKT_BUFFER_TX49@0x162(16 位)、PKT_BUFFER_TX50@0x164(16 位)、PKT_BUFFER_TX51@0x166(16 位)、PKT_BUFFER_TX52@0x168(16 位)、PKT_BUFFER_TX53@0x16A(16 位)、PKT_BUFFER_TX54@0x16C(16 位)、PKT_BUFFER_TX55@0x16E(16 位)、PKT_BUFFER_TX56@0x170(16 位)、PKT_BUFFER_TX57@0x172(16 位)、PKT_BUFFER_TX58@0x174(16 位)、PKT_BUFFER_TX59@0x176(16 位)、PKT_BUFFER_TX60@0x178(16 位)、PKT_BUFFER_TX61@0x17A(16 位)、PKT_BUFFER_TX62@0x17C(16 位)、PKT_BUFFER_TX63@0x17E(16 位)、PKT_BUFFER_RX0@0x180(16 位)、PKT_BUFFER_RX1@0x182(16 位)、PKT_BUFFER_RX2@0x184(16 位)、PKT_BUFFER_RX3@0x186(16 位)、PKT_BUFFER_RX4@0x188(16 位)、PKT_BUFFER_RX5@0x18A(16 位)、PKT_BUFFER_RX6@0x18C(16 位)、PKT_BUFFER_RX7@0x18E(16 位)、PKT_BUFFER_RX8@0x190(16 位)、PKT_BUFFER_RX9@0x192(16 位)、PKT_BUFFER_RX10@0x194(16 位)、PKT_BUFFER_RX11@0x196(16 位)、PKT_BUFFER_RX12@0x198(16 位)、PKT_BUFFER_RX13@0x19A(16 位)、PKT_BUFFER_RX14@0x19C(16 位)、PKT_BUFFER_RX15@0x19E(16 位)、PKT_BUFFER_RX16@0x1A0(16 位)、PKT_BUFFER_RX17@0x1A2(16 位)、PKT_BUFFER_RX18@0x1A4(16 位)、PKT_BUFFER_RX19@0x1A6(16 位)、PKT_BUFFER_RX20@0x1A8(16 位)、PKT_BUFFER_RX21@0x1AA(16 位)、PKT_BUFFER_RX22@0x1AC(16 位)、PKT_BUFFER_RX23@0x1AE(16 位)、PKT_BUFFER_RX24@0x1B0(16 位)、PKT_BUFFER_RX25@0x1B2(16 位)、PKT_BUFFER_RX26@0x1B4(16 位)、PKT_BUFFER_RX27@0x1B6(16 位)、PKT_BUFFER_RX28@0x1B8(16 位)、PKT_BUFFER_RX29@0x1BA(16 位)、PKT_BUFFER_RX30@0x1BC(16 位)、PKT_BUFFER_RX31@0x1BE(16 位)、PKT_BUFFER_RX32@0x1C0(16 位)、PKT_BUFFER_RX33@0x1C2(16 位)、PKT_BUFFER_RX34@0x1C4(16 位)、PKT_BUFFER_RX35@0x1C6(16 位)、PKT_BUFFER_RX36@0x1C8(16 位)、PKT_BUFFER_RX37@0x1CA(16 位)、PKT_BUFFER_RX38@0x1CC(16 位)、PKT_BUFFER_RX39@0x1CE(16 位)、PKT_BUFFER_RX40@0x1D0(16 位)、PKT_BUFFER_RX41@0x1D2(16 位)、PKT_BUFFER_RX42@0x1D4(16 位)、PKT_BUFFER_RX43@0x1D6(16 位)、PKT_BUFFER_RX44@0x1D8(16 位)、PKT_BUFFER_RX45@0x1DA(16 位)、PKT_BUFFER_RX46@0x1DC(16 位)、PKT_BUFFER_RX47@0x1DE(16 位)、PKT_BUFFER_RX48@0x1E0(16 位)、PKT_BUFFER_RX49@0x1E2(16 位)、PKT_BUFFER_RX50@0x1E4(16 位)、PKT_BUFFER_RX51@0x1E6(16 位)、PKT_BUFFER_RX52@0x1E8(16 位)、PKT_BUFFER_RX53@0x1EA(16 位)、PKT_BUFFER_RX54@0x1EC(16 位)、PKT_BUFFER_RX55@0x1EE(16 位)、PKT_BUFFER_RX56@0x1F0(16 位)、PKT_BUFFER_RX57@0x1F2(16 位)、PKT_BUFFER_RX58@0x1F4(16 位)、PKT_BUFFER_RX59@0x1F6(16 位)、PKT_BUFFER_RX60@0x1F8(16 位)、PKT_BUFFER_RX61@0x1FA(16 位)、PKT_BUFFER_RX62@0x1FC(16 位)、PKT_BUFFER_RX63@0x1FE(16 位)
 */
#define ZL_ZLL ((zl_zll_t *)0x4005D000u)
typedef struct {
  volatile uint32_t IRQ_CTRL;
  volatile uint32_t EVENT_TMR;
  volatile uint32_t T1_CMP;
  volatile uint32_t T2_CMP;
  volatile uint32_t TIMESTAMP;
  volatile uint32_t XCVR_CTRL;
  volatile uint32_t XCVR_STS;
  volatile uint32_t XCVR_CFG;
  volatile uint32_t CHANNEL_NUM;
  volatile uint32_t TX_POWER;
  volatile uint32_t NTW_ADR_CTRL;
  volatile uint32_t NTW_ADR_0;
  volatile uint32_t NTW_ADR_1;
  volatile uint32_t NTW_ADR_2;
  volatile uint32_t NTW_ADR_3;
  volatile uint32_t RX_WATERMARK;
  volatile uint32_t DSM_CTRL;
  volatile uint32_t PART_ID;
} zl_ant_t;

/* ANT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PACKET_BUFFER_0@0x100(16 位)、PACKET_BUFFER_1@0x102(16 位)、PACKET_BUFFER_2@0x104(16 位)、PACKET_BUFFER_3@0x106(16 位)、PACKET_BUFFER_4@0x108(16 位)、PACKET_BUFFER_5@0x10A(16 位)、PACKET_BUFFER_6@0x10C(16 位)、PACKET_BUFFER_7@0x10E(16 位)、PACKET_BUFFER_8@0x110(16 位)、PACKET_BUFFER_9@0x112(16 位)、PACKET_BUFFER_10@0x114(16 位)、PACKET_BUFFER_11@0x116(16 位)、PACKET_BUFFER_12@0x118(16 位)、PACKET_BUFFER_13@0x11A(16 位)、PACKET_BUFFER_14@0x11C(16 位)、PACKET_BUFFER_15@0x11E(16 位)、PACKET_BUFFER_16@0x120(16 位)、PACKET_BUFFER_17@0x122(16 位)、PACKET_BUFFER_18@0x124(16 位)、PACKET_BUFFER_19@0x126(16 位)、PACKET_BUFFER_20@0x128(16 位)、PACKET_BUFFER_21@0x12A(16 位)、PACKET_BUFFER_22@0x12C(16 位)、PACKET_BUFFER_23@0x12E(16 位)、PACKET_BUFFER_24@0x130(16 位)、PACKET_BUFFER_25@0x132(16 位)、PACKET_BUFFER_26@0x134(16 位)、PACKET_BUFFER_27@0x136(16 位)、PACKET_BUFFER_28@0x138(16 位)、PACKET_BUFFER_29@0x13A(16 位)、PACKET_BUFFER_30@0x13C(16 位)、PACKET_BUFFER_31@0x13E(16 位)、PACKET_BUFFER_32@0x140(16 位)、PACKET_BUFFER_33@0x142(16 位)、PACKET_BUFFER_34@0x144(16 位)、PACKET_BUFFER_35@0x146(16 位)、PACKET_BUFFER_36@0x148(16 位)、PACKET_BUFFER_37@0x14A(16 位)、PACKET_BUFFER_38@0x14C(16 位)、PACKET_BUFFER_39@0x14E(16 位)、PACKET_BUFFER_40@0x150(16 位)、PACKET_BUFFER_41@0x152(16 位)、PACKET_BUFFER_42@0x154(16 位)、PACKET_BUFFER_43@0x156(16 位)、PACKET_BUFFER_44@0x158(16 位)、PACKET_BUFFER_45@0x15A(16 位)、PACKET_BUFFER_46@0x15C(16 位)、PACKET_BUFFER_47@0x15E(16 位)、PACKET_BUFFER_48@0x160(16 位)、PACKET_BUFFER_49@0x162(16 位)、PACKET_BUFFER_50@0x164(16 位)、PACKET_BUFFER_51@0x166(16 位)、PACKET_BUFFER_52@0x168(16 位)、PACKET_BUFFER_53@0x16A(16 位)、PACKET_BUFFER_54@0x16C(16 位)、PACKET_BUFFER_55@0x16E(16 位)、PACKET_BUFFER_56@0x170(16 位)、PACKET_BUFFER_57@0x172(16 位)、PACKET_BUFFER_58@0x174(16 位)、PACKET_BUFFER_59@0x176(16 位)、PACKET_BUFFER_60@0x178(16 位)、PACKET_BUFFER_61@0x17A(16 位)、PACKET_BUFFER_62@0x17C(16 位)、PACKET_BUFFER_63@0x17E(16 位)
 */
#define ZL_ANT ((zl_ant_t *)0x4005E000u)
typedef struct {
  volatile uint32_t IRQ_CTRL;
  volatile uint32_t EVENT_TMR;
  volatile uint32_t T1_CMP;
  volatile uint32_t T2_CMP;
  volatile uint32_t TIMESTAMP;
  volatile uint32_t XCVR_CTRL;
  volatile uint32_t XCVR_STS;
  volatile uint32_t XCVR_CFG;
  volatile uint32_t CHANNEL_NUM;
  volatile uint32_t TX_POWER;
  volatile uint32_t NTW_ADR_CTRL;
  volatile uint32_t NTW_ADR_0;
  volatile uint32_t NTW_ADR_1;
  volatile uint32_t NTW_ADR_2;
  volatile uint32_t NTW_ADR_3;
  volatile uint32_t RX_WATERMARK;
  volatile uint32_t DSM_CTRL;
  volatile uint32_t PART_ID;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t PACKET_CFG;
  volatile uint32_t H0_CFG;
  volatile uint32_t H1_CFG;
  volatile uint32_t CRC_CFG;
  volatile uint32_t CRC_INIT;
  volatile uint32_t CRC_POLY;
  volatile uint32_t CRC_XOR_OUT;
  volatile uint32_t WHITEN_CFG;
  volatile uint32_t WHITEN_POLY;
  volatile uint32_t WHITEN_SZ_THR;
  volatile uint32_t BITRATE;
  volatile uint32_t PB_PARTITION;
} zl_genfsk_t;

#define ZL_GENFSK ((zl_genfsk_t *)0x4005F000u)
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
} zl_i2c0_t;

/* I2C0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   A1@0x0(8 位)、F@0x1(8 位)、C1@0x2(8 位)、S@0x3(8 位)、D@0x4(8 位)、C2@0x5(8 位)、FLT@0x6(8 位)、RA@0x7(8 位)、SMB@0x8(8 位)、A2@0x9(8 位)、SLTH@0xA(8 位)、SLTL@0xB(8 位)、S2@0xC(8 位)
 */
#define ZL_I2C0 ((zl_i2c0_t *)0x40066000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40067000u)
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
} zl_llwu_t;

/* LLWU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PE1@0x0(8 位)、PE2@0x1(8 位)、PE3@0x2(8 位)、PE4@0x3(8 位)、ME@0x4(8 位)、F1@0x5(8 位)、F2@0x6(8 位)、F3@0x7(8 位)、FILT1@0x8(8 位)、FILT2@0x9(8 位)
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
  volatile uint32_t RESERVED_10[12];
  volatile uint32_t CPO;
} zl_mcm_t;

/* MCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PLASC@0x8(16 位)、PLAMC@0xA(16 位)
 */
#define ZL_MCM ((zl_mcm_t *)0xF0003000u)
#define ZL_FGPIOA ((zl_gpioa_t *)0xF8000000u)
#define ZL_FGPIOB ((zl_gpioa_t *)0xF8000040u)
#define ZL_FGPIOC ((zl_gpioa_t *)0xF8000080u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
