/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MKW40Z4（CPU CM0PLUS，优先级位宽 2） */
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
  volatile uint32_t TRNG0_MCTL;
  volatile uint32_t TRNG0_SCMISC;
  volatile uint32_t TRNG0_PKRRNG;
  union {
    volatile uint32_t TRNG0_PKRMAX;
    volatile uint32_t TRNG0_PKRSQ;
  };
  volatile uint32_t TRNG0_SDCTL;
  union {
    volatile uint32_t TRNG0_SBLIM;
    volatile uint32_t TRNG0_TOTSAM;
  };
  volatile uint32_t TRNG0_FRQMIN;
  union {
    volatile uint32_t TRNG0_FRQCNT;
    volatile uint32_t TRNG0_FRQMAX;
  };
  union {
    volatile uint32_t TRNG0_SCMC;
    volatile uint32_t TRNG0_SCML;
  };
  union {
    volatile uint32_t TRNG0_SCR1C;
    volatile uint32_t TRNG0_SCR1L;
  };
  union {
    volatile uint32_t TRNG0_SCR2C;
    volatile uint32_t TRNG0_SCR2L;
  };
  union {
    volatile uint32_t TRNG0_SCR3C;
    volatile uint32_t TRNG0_SCR3L;
  };
  union {
    volatile uint32_t TRNG0_SCR4C;
    volatile uint32_t TRNG0_SCR4L;
  };
  union {
    volatile uint32_t TRNG0_SCR5C;
    volatile uint32_t TRNG0_SCR5L;
  };
  union {
    volatile uint32_t TRNG0_SCR6PC;
    volatile uint32_t TRNG0_SCR6PL;
  };
  volatile uint32_t TRNG0_STATUS;
  volatile uint32_t TRNG0_ENT0;
  volatile uint32_t TRNG0_ENT1;
  volatile uint32_t TRNG0_ENT2;
  volatile uint32_t TRNG0_ENT3;
  volatile uint32_t TRNG0_ENT4;
  volatile uint32_t TRNG0_ENT5;
  volatile uint32_t TRNG0_ENT6;
  volatile uint32_t TRNG0_ENT7;
  volatile uint32_t TRNG0_ENT8;
  volatile uint32_t TRNG0_ENT9;
  volatile uint32_t TRNG0_ENT10;
  volatile uint32_t TRNG0_ENT11;
  volatile uint32_t TRNG0_ENT12;
  volatile uint32_t TRNG0_ENT13;
  volatile uint32_t TRNG0_ENT14;
  volatile uint32_t TRNG0_ENT15;
  volatile uint32_t TRNG0_PKRCNT10;
  volatile uint32_t TRNG0_PKRCNT32;
  volatile uint32_t TRNG0_PKRCNT54;
  volatile uint32_t TRNG0_PKRCNT76;
  volatile uint32_t TRNG0_PKRCNT98;
  volatile uint32_t TRNG0_PKRCNTBA;
  volatile uint32_t TRNG0_PKRCNTDC;
  volatile uint32_t TRNG0_PKRCNTFE;
  volatile uint32_t RESERVED_A0[4];
  volatile uint32_t TRNG0_SEC_CFG;
  volatile uint32_t TRNG0_INT_CTRL;
  volatile uint32_t TRNG0_INT_MASK;
  volatile uint32_t TRNG0_INT_STATUS;
  volatile uint32_t RESERVED_C0[12];
  volatile uint32_t TRNG0_VID1;
  volatile uint32_t TRNG0_VID2;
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
  volatile uint32_t LTC_MD;
  volatile uint32_t RESERVED_4;
  volatile uint32_t LTC_KS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t LTC_DS;
  volatile uint32_t RESERVED_14;
  volatile uint32_t LTC_ICVS;
  volatile uint32_t RESERVED_1C[5];
  volatile uint32_t LTC_COM;
  volatile uint32_t LTC_CTL;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t LTC_CW;
  volatile uint32_t RESERVED_44;
  volatile uint32_t LTC_STA;
  volatile uint32_t LTC_ESTA;
  volatile uint32_t RESERVED_50[2];
  volatile uint32_t LTC_AADSZ;
  volatile uint32_t RESERVED_5C[41];
  volatile uint32_t LTC_CTX_0;
  volatile uint32_t LTC_CTX_1;
  volatile uint32_t LTC_CTX_2;
  volatile uint32_t LTC_CTX_3;
  volatile uint32_t LTC_CTX_4;
  volatile uint32_t LTC_CTX_5;
  volatile uint32_t LTC_CTX_6;
  volatile uint32_t LTC_CTX_7;
  volatile uint32_t LTC_CTX_8;
  volatile uint32_t LTC_CTX_9;
  volatile uint32_t LTC_CTX_10;
  volatile uint32_t LTC_CTX_11;
  volatile uint32_t LTC_CTX_12;
  volatile uint32_t LTC_CTX_13;
  volatile uint32_t LTC_CTX_14;
  volatile uint32_t LTC_CTX_15;
  volatile uint32_t RESERVED_140[48];
  volatile uint32_t LTC_KEY_0;
  volatile uint32_t LTC_KEY_1;
  volatile uint32_t LTC_KEY_2;
  volatile uint32_t LTC_KEY_3;
  volatile uint32_t RESERVED_210[185];
  volatile uint32_t LTC_VID2;
  volatile uint32_t RESERVED_4F8[178];
  volatile uint32_t LTC_FIFOSTA;
  volatile uint32_t RESERVED_7C4[7];
  volatile uint32_t LTC_IFIFO;
  volatile uint32_t RESERVED_7E4[3];
  volatile uint32_t LTC_OFIFO;
  volatile uint32_t RESERVED_7F4[63];
  volatile uint32_t LTC_VID1;
  volatile uint32_t RESERVED_8F4;
  volatile uint32_t LTC_CHAVID;
} zl_ltc0_t;

#define ZL_LTC0 ((zl_ltc0_t *)0x40058000u)
typedef struct {
  volatile uint32_t CONTROL;
  volatile uint32_t ACTIVE_DELAY;
  volatile uint32_t MAC_MSB;
  volatile uint32_t MAC_LSB;
  volatile uint32_t ANA_TEST;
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
} zl_ble_rf_regs_t;

/* BLE_RF_REGS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BLE_PART_ID@0xD00(16 位)、DSM_STATUS@0xD04(16 位)、BLE_AFC@0xD08(16 位)、BLE_BSM@0xD0C(16 位)
 */
#define ZL_BLE_RF_REGS ((zl_ble_rf_regs_t *)0x4005B000u)
typedef struct {
  volatile uint32_t RX_DIG_CTRL;
  volatile uint32_t AGC_CTRL_0;
  volatile uint32_t AGC_CTRL_1;
  volatile uint32_t AGC_CTRL_2;
  volatile uint32_t AGC_CTRL_3;
  volatile uint32_t AGC_STAT;
  volatile uint32_t RSSI_CTRL_0;
  volatile uint32_t RSSI_CTRL_1;
  volatile uint32_t DCOC_CTRL_0;
  volatile uint32_t DCOC_CTRL_1;
  volatile uint32_t DCOC_CTRL_2;
  volatile uint32_t DCOC_CTRL_3;
  volatile uint32_t DCOC_CTRL_4;
  volatile uint32_t DCOC_CAL_GAIN;
  volatile uint32_t DCOC_STAT;
  volatile uint32_t DCOC_DC_EST;
  volatile uint32_t DCOC_CAL_RCP;
  volatile uint32_t RESERVED_44[2];
  volatile uint32_t IQMC_CTRL;
  volatile uint32_t IQMC_CAL;
  volatile uint32_t TCA_AGC_VAL_3_0;
  volatile uint32_t TCA_AGC_VAL_7_4;
  volatile uint32_t TCA_AGC_VAL_8;
  volatile uint32_t BBF_RES_TUNE_VAL_7_0;
  volatile uint32_t BBF_RES_TUNE_VAL_10_8;
  volatile uint32_t TCA_AGC_LIN_VAL_2_0;
  volatile uint32_t TCA_AGC_LIN_VAL_5_3;
  volatile uint32_t TCA_AGC_LIN_VAL_8_6;
  volatile uint32_t BBF_RES_TUNE_LIN_VAL_3_0;
  volatile uint32_t BBF_RES_TUNE_LIN_VAL_7_4;
  volatile uint32_t BBF_RES_TUNE_LIN_VAL_10_8;
  volatile uint32_t AGC_GAIN_TBL_03_00;
  volatile uint32_t AGC_GAIN_TBL_07_04;
  volatile uint32_t AGC_GAIN_TBL_11_08;
  volatile uint32_t AGC_GAIN_TBL_15_12;
  volatile uint32_t AGC_GAIN_TBL_19_16;
  volatile uint32_t AGC_GAIN_TBL_23_20;
  volatile uint32_t AGC_GAIN_TBL_26_24;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t DCOC_OFFSET_00;
  volatile uint32_t DCOC_OFFSET_01;
  volatile uint32_t DCOC_OFFSET_02;
  volatile uint32_t DCOC_OFFSET_03;
  volatile uint32_t DCOC_OFFSET_04;
  volatile uint32_t DCOC_OFFSET_05;
  volatile uint32_t DCOC_OFFSET_06;
  volatile uint32_t DCOC_OFFSET_07;
  volatile uint32_t DCOC_OFFSET_08;
  volatile uint32_t DCOC_OFFSET_09;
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
  volatile uint32_t RESERVED_10C;
  volatile uint32_t DCOC_TZA_STEP_00;
  volatile uint32_t DCOC_TZA_STEP_01;
  volatile uint32_t DCOC_TZA_STEP_02;
  volatile uint32_t DCOC_TZA_STEP_03;
  volatile uint32_t DCOC_TZA_STEP_04;
  volatile uint32_t DCOC_TZA_STEP_05;
  volatile uint32_t DCOC_TZA_STEP_06;
  volatile uint32_t DCOC_TZA_STEP_07;
  volatile uint32_t DCOC_TZA_STEP_08;
  volatile uint32_t DCOC_TZA_STEP_09;
  volatile uint32_t DCOC_TZA_STEP_10;
  volatile uint32_t RESERVED_13C[12];
  volatile uint32_t DCOC_CAL_ALPHA;
  volatile uint32_t DCOC_CAL_BETA;
  volatile uint32_t DCOC_CAL_GAMMA;
  volatile uint32_t DCOC_CAL_IIR;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t DCOC_CAL1;
  volatile uint32_t DCOC_CAL2;
  volatile uint32_t DCOC_CAL3;
  volatile uint32_t RESERVED_18C[5];
  volatile uint32_t RX_CHF_COEF0;
  volatile uint32_t RX_CHF_COEF1;
  volatile uint32_t RX_CHF_COEF2;
  volatile uint32_t RX_CHF_COEF3;
  volatile uint32_t RX_CHF_COEF4;
  volatile uint32_t RX_CHF_COEF5;
  volatile uint32_t RX_CHF_COEF6;
  volatile uint32_t RX_CHF_COEF7;
  volatile uint32_t RESERVED_1C0[16];
  volatile uint32_t TX_DIG_CTRL;
  volatile uint32_t TX_DATA_PAD_PAT;
  volatile uint32_t TX_GFSK_MOD_CTRL;
  volatile uint32_t TX_GFSK_COEFF2;
  volatile uint32_t TX_GFSK_COEFF1;
  volatile uint32_t TX_FSK_MOD_SCALE;
  volatile uint32_t TX_DFT_MOD_PAT;
  volatile uint32_t TX_DFT_TONE_0_1;
  volatile uint32_t TX_DFT_TONE_2_3;
  volatile uint32_t RESERVED_224;
  volatile uint32_t PLL_MOD_OVRD;
  volatile uint32_t PLL_CHAN_MAP;
  volatile uint32_t PLL_LOCK_DETECT;
  volatile uint32_t PLL_HP_MOD_CTRL;
  volatile uint32_t PLL_HPM_CAL_CTRL;
  volatile uint32_t PLL_LD_HPM_CAL1;
  volatile uint32_t PLL_LD_HPM_CAL2;
  volatile uint32_t PLL_HPM_SDM_FRACTION;
  volatile uint32_t PLL_LP_MOD_CTRL;
  volatile uint32_t PLL_LP_SDM_CTRL1;
  volatile uint32_t PLL_LP_SDM_CTRL2;
  volatile uint32_t PLL_LP_SDM_CTRL3;
  volatile uint32_t PLL_LP_SDM_NUM;
  volatile uint32_t PLL_LP_SDM_DENOM;
  volatile uint32_t PLL_DELAY_MATCH;
  volatile uint32_t PLL_CTUNE_CTRL;
  volatile uint32_t PLL_CTUNE_CNT6;
  volatile uint32_t PLL_CTUNE_CNT5_4;
  volatile uint32_t PLL_CTUNE_CNT3_2;
  volatile uint32_t PLL_CTUNE_CNT1_0;
  volatile uint32_t PLL_CTUNE_RESULTS;
  volatile uint32_t RESERVED_27C;
  volatile uint32_t CTRL;
  volatile uint32_t STATUS;
  volatile uint32_t SOFT_RESET;
  volatile uint32_t RESERVED_28C;
  volatile uint32_t OVERWRITE_VER;
  volatile uint32_t DMA_CTRL;
  volatile uint32_t DMA_DATA;
  volatile uint32_t DTEST_CTRL;
  volatile uint32_t PB_CTRL;
  volatile uint32_t RESERVED_2A4[7];
  volatile uint32_t TSM_CTRL;
  volatile uint32_t END_OF_SEQ;
  volatile uint32_t TSM_OVRD0;
  volatile uint32_t TSM_OVRD1;
  volatile uint32_t TSM_OVRD2;
  volatile uint32_t TSM_OVRD3;
  volatile uint32_t PA_POWER;
  volatile uint32_t PA_BIAS_TBL0;
  volatile uint32_t PA_BIAS_TBL1;
  volatile uint32_t RECYCLE_COUNT;
  volatile uint32_t TSM_TIMING00;
  volatile uint32_t TSM_TIMING01;
  volatile uint32_t TSM_TIMING02;
  volatile uint32_t TSM_TIMING03;
  volatile uint32_t TSM_TIMING04;
  volatile uint32_t TSM_TIMING05;
  volatile uint32_t TSM_TIMING06;
  volatile uint32_t TSM_TIMING07;
  volatile uint32_t TSM_TIMING08;
  volatile uint32_t TSM_TIMING09;
  volatile uint32_t TSM_TIMING10;
  volatile uint32_t TSM_TIMING11;
  volatile uint32_t TSM_TIMING12;
  volatile uint32_t TSM_TIMING13;
  volatile uint32_t TSM_TIMING14;
  volatile uint32_t TSM_TIMING15;
  volatile uint32_t TSM_TIMING16;
  volatile uint32_t TSM_TIMING17;
  volatile uint32_t TSM_TIMING18;
  volatile uint32_t TSM_TIMING19;
  volatile uint32_t TSM_TIMING20;
  volatile uint32_t TSM_TIMING21;
  volatile uint32_t TSM_TIMING22;
  volatile uint32_t TSM_TIMING23;
  volatile uint32_t TSM_TIMING24;
  volatile uint32_t TSM_TIMING25;
  volatile uint32_t TSM_TIMING26;
  volatile uint32_t TSM_TIMING27;
  volatile uint32_t TSM_TIMING28;
  volatile uint32_t TSM_TIMING29;
  volatile uint32_t TSM_TIMING30;
  volatile uint32_t TSM_TIMING31;
  volatile uint32_t TSM_TIMING32;
  volatile uint32_t TSM_TIMING33;
  volatile uint32_t TSM_TIMING34;
  volatile uint32_t TSM_TIMING35;
  volatile uint32_t TSM_TIMING36;
  volatile uint32_t TSM_TIMING37;
  volatile uint32_t TSM_TIMING38;
  volatile uint32_t TSM_TIMING39;
  volatile uint32_t TSM_TIMING40;
  volatile uint32_t TSM_TIMING41;
  volatile uint32_t TSM_TIMING42;
  volatile uint32_t TSM_TIMING43;
  volatile uint32_t RESERVED_398[10];
  volatile uint32_t CORR_CTRL;
  volatile uint32_t PN_TYPE;
  volatile uint32_t PN_CODE;
  volatile uint32_t SYNC_CTRL;
  volatile uint32_t SNF_THR;
  volatile uint32_t FAD_THR;
  volatile uint32_t ZBDEM_AFC;
  volatile uint32_t LPPS_CTRL;
  volatile uint32_t RESERVED_3E0[8];
  volatile uint32_t ADC_CTRL;
  volatile uint32_t ADC_TUNE;
  volatile uint32_t ADC_ADJ;
  volatile uint32_t ADC_REGS;
  volatile uint32_t ADC_TRIMS;
  volatile uint32_t ADC_TEST_CTRL;
  volatile uint32_t RESERVED_418[2];
  volatile uint32_t BBF_CTRL;
  volatile uint32_t RESERVED_424[2];
  volatile uint32_t RX_ANA_CTRL;
  volatile uint32_t RESERVED_430;
  volatile uint32_t XTAL_CTRL;
  volatile uint32_t XTAL_CTRL2;
  volatile uint32_t BGAP_CTRL;
  volatile uint32_t RESERVED_440;
  volatile uint32_t PLL_CTRL;
  volatile uint32_t PLL_CTRL2;
  volatile uint32_t PLL_TEST_CTRL;
  volatile uint32_t RESERVED_450[2];
  volatile uint32_t QGEN_CTRL;
  volatile uint32_t RESERVED_45C[2];
  volatile uint32_t TCA_CTRL;
  volatile uint32_t TZA_CTRL;
  volatile uint32_t RESERVED_46C[2];
  volatile uint32_t TX_ANA_CTRL;
  volatile uint32_t RESERVED_478;
  volatile uint32_t ANA_SPARE;
} zl_xcvr_t;

#define ZL_XCVR ((zl_xcvr_t *)0x4005C000u)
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
  volatile uint32_t FAD_CTRL;
  volatile uint32_t SNF_CTRL;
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
  volatile uint32_t RESERVED_A4[23];
  volatile uint32_t PKT_BUFFER0;
  volatile uint32_t PKT_BUFFER1;
  volatile uint32_t PKT_BUFFER2;
  volatile uint32_t PKT_BUFFER3;
  volatile uint32_t PKT_BUFFER4;
  volatile uint32_t PKT_BUFFER5;
  volatile uint32_t PKT_BUFFER6;
  volatile uint32_t PKT_BUFFER7;
  volatile uint32_t PKT_BUFFER8;
  volatile uint32_t PKT_BUFFER9;
  volatile uint32_t PKT_BUFFER10;
  volatile uint32_t PKT_BUFFER11;
  volatile uint32_t PKT_BUFFER12;
  volatile uint32_t PKT_BUFFER13;
  volatile uint32_t PKT_BUFFER14;
  volatile uint32_t PKT_BUFFER15;
  volatile uint32_t PKT_BUFFER16;
  volatile uint32_t PKT_BUFFER17;
  volatile uint32_t PKT_BUFFER18;
  volatile uint32_t PKT_BUFFER19;
  volatile uint32_t PKT_BUFFER20;
  volatile uint32_t PKT_BUFFER21;
  volatile uint32_t PKT_BUFFER22;
  volatile uint32_t PKT_BUFFER23;
  volatile uint32_t PKT_BUFFER24;
  volatile uint32_t PKT_BUFFER25;
  volatile uint32_t PKT_BUFFER26;
  volatile uint32_t PKT_BUFFER27;
  volatile uint32_t PKT_BUFFER28;
  volatile uint32_t PKT_BUFFER29;
  volatile uint32_t PKT_BUFFER30;
  volatile uint32_t PKT_BUFFER31;
} zl_zll_t;

#define ZL_ZLL ((zl_zll_t *)0x4005D000u)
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
