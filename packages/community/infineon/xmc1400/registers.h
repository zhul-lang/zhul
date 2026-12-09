/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：XMC1400（CPU CM0，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t SYST_CSR;
  volatile uint32_t SYST_RVR;
  volatile uint32_t SYST_CVR;
  volatile uint32_t SYST_CALIB;
  volatile uint32_t RESERVED_20[56];
  volatile uint32_t NVIC_ISER;
  volatile uint32_t RESERVED_104[31];
  volatile uint32_t NVIC_ICER;
  volatile uint32_t RESERVED_184[31];
  volatile uint32_t NVIC_ISPR;
  volatile uint32_t RESERVED_204[31];
  volatile uint32_t NVIC_ICPR;
  volatile uint32_t RESERVED_284[95];
  volatile uint32_t NVIC_IPR0;
  volatile uint32_t NVIC_IPR1;
  volatile uint32_t NVIC_IPR2;
  volatile uint32_t NVIC_IPR3;
  volatile uint32_t NVIC_IPR4;
  volatile uint32_t NVIC_IPR5;
  volatile uint32_t NVIC_IPR6;
  volatile uint32_t NVIC_IPR7;
  volatile uint32_t RESERVED_420[568];
  volatile uint32_t CPUID;
  volatile uint32_t ICSR;
  volatile uint32_t RESERVED_D08;
  volatile uint32_t AIRCR;
  volatile uint32_t SCR;
  volatile uint32_t CCR;
  volatile uint32_t RESERVED_D18;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
  volatile uint32_t SHCSR;
} zl_ppb_t;

#define ZL_PPB ((zl_ppb_t *)0xE000E000u)
typedef struct {
  volatile uint32_t EXISEL;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t EXICON_0_;
  volatile uint32_t EXICON_1_;
  volatile uint32_t EXICON_2_;
  volatile uint32_t EXICON_3_;
  volatile uint32_t EXOCON_0_;
  volatile uint32_t EXOCON_1_;
  volatile uint32_t EXOCON_2_;
  volatile uint32_t EXOCON_3_;
} zl_eru0_t;

#define ZL_ERU0 ((zl_eru0_t *)0x40010600u)
#define ZL_ERU1 ((zl_eru0_t *)0x40010630u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t GLBCON;
  volatile uint32_t ID;
  volatile uint32_t EVIER;
  volatile uint32_t EVFR;
  volatile uint32_t EVFSR;
  volatile uint32_t EVFCR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t DVD;
  volatile uint32_t DVS;
  volatile uint32_t QUOT;
  volatile uint32_t RMD;
  volatile uint32_t DIVST;
  volatile uint32_t DIVCON;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t STATC;
  volatile uint32_t CON;
  volatile uint32_t CORDX;
  volatile uint32_t CORDY;
  volatile uint32_t CORDZ;
  volatile uint32_t CORRX;
  volatile uint32_t CORRY;
  volatile uint32_t CORRZ;
} zl_math_t;

#define ZL_MATH ((zl_math_t *)0x40030000u)
typedef struct {
  volatile uint32_t RESERVED_0[16];
  volatile uint32_t AVAIL0;
  volatile uint32_t AVAIL1;
  volatile uint32_t AVAIL2;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t PRIVDIS0;
  volatile uint32_t PRIVDIS1;
  volatile uint32_t PRIVDIS2;
  volatile uint32_t RESERVED_8C[221];
  volatile uint32_t ROMSIZE;
  volatile uint32_t FLSIZE;
  volatile uint32_t RESERVED_408[2];
  volatile uint32_t RAM0SIZE;
} zl_pau_t;

#define ZL_PAU ((zl_pau_t *)0x40000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_nvm_t;

/* NVM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   NVMSTATUS@0x0(16 位)、NVMPROG@0x4(16 位)、NVMCONF@0x8(16 位)
 */
#define ZL_NVM ((zl_nvm_t *)0x40050000u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t CTR;
  volatile uint32_t SRV;
  volatile uint32_t TIM;
  volatile uint32_t WLB;
  volatile uint32_t WUB;
  volatile uint32_t WDTSTS;
  volatile uint32_t WDTCLR;
} zl_wdt_t;

#define ZL_WDT ((zl_wdt_t *)0x40020000u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t CTR;
  volatile uint32_t RAWSTAT;
  volatile uint32_t STSSR;
  volatile uint32_t MSKSR;
  volatile uint32_t CLRSR;
  volatile uint32_t ATIM0;
  volatile uint32_t ATIM1;
  volatile uint32_t TIM0;
  volatile uint32_t TIM1;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40010A00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_prng_t;

/* PRNG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   WORD@0x0(16 位)、CHK@0x4(16 位)、CTRL@0xC(16 位)
 */
#define ZL_PRNG ((zl_prng_t *)0x48020000u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t GLOBCTL;
  volatile uint32_t FNCTL;
  volatile uint32_t EVFR;
  volatile uint32_t TSVAL;
  volatile uint32_t LINE0;
  volatile uint32_t LINE1;
  volatile uint32_t LDCMP0;
  volatile uint32_t LDCMP1;
  volatile uint32_t TSCMP0;
  volatile uint32_t TSCMP1;
} zl_ledts0_t;

#define ZL_LEDTS0 ((zl_ledts0_t *)0x50020000u)
#define ZL_LEDTS1 ((zl_ledts0_t *)0x50020400u)
#define ZL_LEDTS2 ((zl_ledts0_t *)0x50020800u)
typedef struct {
  volatile uint32_t ID;
} zl_usic0_t;

#define ZL_USIC0 ((zl_usic0_t *)0x48000008u)
#define ZL_USIC1 ((zl_usic0_t *)0x48004008u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CCFG;
  volatile uint32_t RESERVED_8;
  volatile uint32_t KSCFG;
  volatile uint32_t FDR;
  volatile uint32_t BRG;
  volatile uint32_t INPR;
  volatile uint32_t DX0CR;
  volatile uint32_t DX1CR;
  volatile uint32_t DX2CR;
  volatile uint32_t DX3CR;
  volatile uint32_t DX4CR;
  volatile uint32_t DX5CR;
  volatile uint32_t SCTR;
  volatile uint32_t TCSR;
  union {
    volatile uint32_t PCR;
    volatile uint32_t PCR_ASCMode;
    volatile uint32_t PCR_SSCMode;
    volatile uint32_t PCR_IICMode;
    volatile uint32_t PCR_IISMode;
  };
  volatile uint32_t CCR;
  volatile uint32_t CMTR;
  union {
    volatile uint32_t PSR;
    volatile uint32_t PSR_ASCMode;
    volatile uint32_t PSR_SSCMode;
    volatile uint32_t PSR_IICMode;
    volatile uint32_t PSR_IISMode;
  };
  volatile uint32_t PSCR;
  volatile uint32_t RBUFSR;
  volatile uint32_t RBUF;
  volatile uint32_t RBUFD;
  volatile uint32_t RBUF0;
  volatile uint32_t RBUF1;
  volatile uint32_t RBUF01SR;
  volatile uint32_t FMR;
  volatile uint32_t RESERVED_6C[5];
  volatile uint32_t TBUF_0_;
  volatile uint32_t TBUF_1_;
  volatile uint32_t TBUF_2_;
  volatile uint32_t TBUF_3_;
  volatile uint32_t TBUF_4_;
  volatile uint32_t TBUF_5_;
  volatile uint32_t TBUF_6_;
  volatile uint32_t TBUF_7_;
  volatile uint32_t TBUF_8_;
  volatile uint32_t TBUF_9_;
  volatile uint32_t TBUF_10_;
  volatile uint32_t TBUF_11_;
  volatile uint32_t TBUF_12_;
  volatile uint32_t TBUF_13_;
  volatile uint32_t TBUF_14_;
  volatile uint32_t TBUF_15_;
  volatile uint32_t TBUF_16_;
  volatile uint32_t TBUF_17_;
  volatile uint32_t TBUF_18_;
  volatile uint32_t TBUF_19_;
  volatile uint32_t TBUF_20_;
  volatile uint32_t TBUF_21_;
  volatile uint32_t TBUF_22_;
  volatile uint32_t TBUF_23_;
  volatile uint32_t TBUF_24_;
  volatile uint32_t TBUF_25_;
  volatile uint32_t TBUF_26_;
  volatile uint32_t TBUF_27_;
  volatile uint32_t TBUF_28_;
  volatile uint32_t TBUF_29_;
  volatile uint32_t TBUF_30_;
  volatile uint32_t TBUF_31_;
  volatile uint32_t BYP;
  volatile uint32_t BYPCR;
  volatile uint32_t TBCTR;
  volatile uint32_t RBCTR;
  volatile uint32_t TRBPTR;
  volatile uint32_t TRBSR;
  volatile uint32_t TRBSCR;
  volatile uint32_t OUTR;
  volatile uint32_t OUTDR;
  volatile uint32_t RESERVED_124[23];
  volatile uint32_t IN_0_;
  volatile uint32_t IN_1_;
  volatile uint32_t IN_2_;
  volatile uint32_t IN_3_;
  volatile uint32_t IN_4_;
  volatile uint32_t IN_5_;
  volatile uint32_t IN_6_;
  volatile uint32_t IN_7_;
  volatile uint32_t IN_8_;
  volatile uint32_t IN_9_;
  volatile uint32_t IN_10_;
  volatile uint32_t IN_11_;
  volatile uint32_t IN_12_;
  volatile uint32_t IN_13_;
  volatile uint32_t IN_14_;
  volatile uint32_t IN_15_;
  volatile uint32_t IN_16_;
  volatile uint32_t IN_17_;
  volatile uint32_t IN_18_;
  volatile uint32_t IN_19_;
  volatile uint32_t IN_20_;
  volatile uint32_t IN_21_;
  volatile uint32_t IN_22_;
  volatile uint32_t IN_23_;
  volatile uint32_t IN_24_;
  volatile uint32_t IN_25_;
  volatile uint32_t IN_26_;
  volatile uint32_t IN_27_;
  volatile uint32_t IN_28_;
  volatile uint32_t IN_29_;
  volatile uint32_t IN_30_;
  volatile uint32_t IN_31_;
} zl_usic0_ch0_t;

#define ZL_USIC0_CH0 ((zl_usic0_ch0_t *)0x48000000u)
#define ZL_USIC0_CH1 ((zl_usic0_ch0_t *)0x48000200u)
#define ZL_USIC1_CH0 ((zl_usic0_ch0_t *)0x48004000u)
#define ZL_USIC1_CH1 ((zl_usic0_ch0_t *)0x48004200u)
typedef struct {
  volatile uint32_t CLC;
  volatile uint32_t RESERVED_4;
  volatile uint32_t ID;
  volatile uint32_t FDR;
  volatile uint32_t RESERVED_10[60];
  volatile uint32_t LIST_0_;
  volatile uint32_t LIST_1_;
  volatile uint32_t LIST_2_;
  volatile uint32_t LIST_3_;
  volatile uint32_t LIST_4_;
  volatile uint32_t LIST_5_;
  volatile uint32_t LIST_6_;
  volatile uint32_t LIST_7_;
  volatile uint32_t LIST_8_;
  volatile uint32_t LIST_9_;
  volatile uint32_t LIST_10_;
  volatile uint32_t LIST_11_;
  volatile uint32_t LIST_12_;
  volatile uint32_t LIST_13_;
  volatile uint32_t LIST_14_;
  volatile uint32_t LIST_15_;
  volatile uint32_t MSPND_0_;
  volatile uint32_t MSPND_1_;
  volatile uint32_t MSPND_2_;
  volatile uint32_t MSPND_3_;
  volatile uint32_t MSPND_4_;
  volatile uint32_t MSPND_5_;
  volatile uint32_t MSPND_6_;
  volatile uint32_t MSPND_7_;
  volatile uint32_t RESERVED_160[8];
  volatile uint32_t MSID_0_;
  volatile uint32_t MSID_1_;
  volatile uint32_t MSID_2_;
  volatile uint32_t MSID_3_;
  volatile uint32_t MSID_4_;
  volatile uint32_t MSID_5_;
  volatile uint32_t MSID_6_;
  volatile uint32_t MSID_7_;
  volatile uint32_t RESERVED_1A0[8];
  volatile uint32_t MSIMASK;
  volatile uint32_t PANCTR;
  volatile uint32_t MCR;
  volatile uint32_t MITR;
} zl_can_t;

#define ZL_CAN ((zl_can_t *)0x50040000u)
typedef struct {
  volatile uint32_t NCR;
  volatile uint32_t NSR;
  volatile uint32_t NIPR;
  volatile uint32_t NPCR;
  volatile uint32_t NBTR;
  volatile uint32_t NECNT;
  volatile uint32_t NFCR;
} zl_can_node0_t;

#define ZL_CAN_NODE0 ((zl_can_node0_t *)0x50040200u)
#define ZL_CAN_NODE1 ((zl_can_node0_t *)0x50040300u)
typedef struct {
  volatile uint32_t MO_0_MOFCR;
  volatile uint32_t MO_0_MOFGPR;
  volatile uint32_t MO_0_MOIPR;
  volatile uint32_t MO_0_MOAMR;
  volatile uint32_t MO_0_MODATAL;
  volatile uint32_t MO_0_MODATAH;
  volatile uint32_t MO_0_MOAR;
  union {
    volatile uint32_t MO_0_MOCTR;
    volatile uint32_t MO_0_MOSTAT;
  };
  volatile uint32_t MO_1_MOFCR;
  volatile uint32_t MO_1_MOFGPR;
  volatile uint32_t MO_1_MOIPR;
  volatile uint32_t MO_1_MOAMR;
  volatile uint32_t MO_1_MODATAL;
  volatile uint32_t MO_1_MODATAH;
  volatile uint32_t MO_1_MOAR;
  union {
    volatile uint32_t MO_1_MOCTR;
    volatile uint32_t MO_1_MOSTAT;
  };
  volatile uint32_t MO_2_MOFCR;
  volatile uint32_t MO_2_MOFGPR;
  volatile uint32_t MO_2_MOIPR;
  volatile uint32_t MO_2_MOAMR;
  volatile uint32_t MO_2_MODATAL;
  volatile uint32_t MO_2_MODATAH;
  volatile uint32_t MO_2_MOAR;
  union {
    volatile uint32_t MO_2_MOCTR;
    volatile uint32_t MO_2_MOSTAT;
  };
  volatile uint32_t MO_3_MOFCR;
  volatile uint32_t MO_3_MOFGPR;
  volatile uint32_t MO_3_MOIPR;
  volatile uint32_t MO_3_MOAMR;
  volatile uint32_t MO_3_MODATAL;
  volatile uint32_t MO_3_MODATAH;
  volatile uint32_t MO_3_MOAR;
  union {
    volatile uint32_t MO_3_MOCTR;
    volatile uint32_t MO_3_MOSTAT;
  };
  volatile uint32_t MO_4_MOFCR;
  volatile uint32_t MO_4_MOFGPR;
  volatile uint32_t MO_4_MOIPR;
  volatile uint32_t MO_4_MOAMR;
  volatile uint32_t MO_4_MODATAL;
  volatile uint32_t MO_4_MODATAH;
  volatile uint32_t MO_4_MOAR;
  union {
    volatile uint32_t MO_4_MOCTR;
    volatile uint32_t MO_4_MOSTAT;
  };
  volatile uint32_t MO_5_MOFCR;
  volatile uint32_t MO_5_MOFGPR;
  volatile uint32_t MO_5_MOIPR;
  volatile uint32_t MO_5_MOAMR;
  volatile uint32_t MO_5_MODATAL;
  volatile uint32_t MO_5_MODATAH;
  volatile uint32_t MO_5_MOAR;
  union {
    volatile uint32_t MO_5_MOCTR;
    volatile uint32_t MO_5_MOSTAT;
  };
  volatile uint32_t MO_6_MOFCR;
  volatile uint32_t MO_6_MOFGPR;
  volatile uint32_t MO_6_MOIPR;
  volatile uint32_t MO_6_MOAMR;
  volatile uint32_t MO_6_MODATAL;
  volatile uint32_t MO_6_MODATAH;
  volatile uint32_t MO_6_MOAR;
  union {
    volatile uint32_t MO_6_MOCTR;
    volatile uint32_t MO_6_MOSTAT;
  };
  volatile uint32_t MO_7_MOFCR;
  volatile uint32_t MO_7_MOFGPR;
  volatile uint32_t MO_7_MOIPR;
  volatile uint32_t MO_7_MOAMR;
  volatile uint32_t MO_7_MODATAL;
  volatile uint32_t MO_7_MODATAH;
  volatile uint32_t MO_7_MOAR;
  union {
    volatile uint32_t MO_7_MOCTR;
    volatile uint32_t MO_7_MOSTAT;
  };
  volatile uint32_t MO_8_MOFCR;
  volatile uint32_t MO_8_MOFGPR;
  volatile uint32_t MO_8_MOIPR;
  volatile uint32_t MO_8_MOAMR;
  volatile uint32_t MO_8_MODATAL;
  volatile uint32_t MO_8_MODATAH;
  volatile uint32_t MO_8_MOAR;
  union {
    volatile uint32_t MO_8_MOCTR;
    volatile uint32_t MO_8_MOSTAT;
  };
  volatile uint32_t MO_9_MOFCR;
  volatile uint32_t MO_9_MOFGPR;
  volatile uint32_t MO_9_MOIPR;
  volatile uint32_t MO_9_MOAMR;
  volatile uint32_t MO_9_MODATAL;
  volatile uint32_t MO_9_MODATAH;
  volatile uint32_t MO_9_MOAR;
  union {
    volatile uint32_t MO_9_MOCTR;
    volatile uint32_t MO_9_MOSTAT;
  };
  volatile uint32_t MO_10_MOFCR;
  volatile uint32_t MO_10_MOFGPR;
  volatile uint32_t MO_10_MOIPR;
  volatile uint32_t MO_10_MOAMR;
  volatile uint32_t MO_10_MODATAL;
  volatile uint32_t MO_10_MODATAH;
  volatile uint32_t MO_10_MOAR;
  union {
    volatile uint32_t MO_10_MOCTR;
    volatile uint32_t MO_10_MOSTAT;
  };
  volatile uint32_t MO_11_MOFCR;
  volatile uint32_t MO_11_MOFGPR;
  volatile uint32_t MO_11_MOIPR;
  volatile uint32_t MO_11_MOAMR;
  volatile uint32_t MO_11_MODATAL;
  volatile uint32_t MO_11_MODATAH;
  volatile uint32_t MO_11_MOAR;
  union {
    volatile uint32_t MO_11_MOCTR;
    volatile uint32_t MO_11_MOSTAT;
  };
  volatile uint32_t MO_12_MOFCR;
  volatile uint32_t MO_12_MOFGPR;
  volatile uint32_t MO_12_MOIPR;
  volatile uint32_t MO_12_MOAMR;
  volatile uint32_t MO_12_MODATAL;
  volatile uint32_t MO_12_MODATAH;
  volatile uint32_t MO_12_MOAR;
  union {
    volatile uint32_t MO_12_MOCTR;
    volatile uint32_t MO_12_MOSTAT;
  };
  volatile uint32_t MO_13_MOFCR;
  volatile uint32_t MO_13_MOFGPR;
  volatile uint32_t MO_13_MOIPR;
  volatile uint32_t MO_13_MOAMR;
  volatile uint32_t MO_13_MODATAL;
  volatile uint32_t MO_13_MODATAH;
  volatile uint32_t MO_13_MOAR;
  union {
    volatile uint32_t MO_13_MOCTR;
    volatile uint32_t MO_13_MOSTAT;
  };
  volatile uint32_t MO_14_MOFCR;
  volatile uint32_t MO_14_MOFGPR;
  volatile uint32_t MO_14_MOIPR;
  volatile uint32_t MO_14_MOAMR;
  volatile uint32_t MO_14_MODATAL;
  volatile uint32_t MO_14_MODATAH;
  volatile uint32_t MO_14_MOAR;
  union {
    volatile uint32_t MO_14_MOCTR;
    volatile uint32_t MO_14_MOSTAT;
  };
  volatile uint32_t MO_15_MOFCR;
  volatile uint32_t MO_15_MOFGPR;
  volatile uint32_t MO_15_MOIPR;
  volatile uint32_t MO_15_MOAMR;
  volatile uint32_t MO_15_MODATAL;
  volatile uint32_t MO_15_MODATAH;
  volatile uint32_t MO_15_MOAR;
  union {
    volatile uint32_t MO_15_MOCTR;
    volatile uint32_t MO_15_MOSTAT;
  };
  volatile uint32_t MO_16_MOFCR;
  volatile uint32_t MO_16_MOFGPR;
  volatile uint32_t MO_16_MOIPR;
  volatile uint32_t MO_16_MOAMR;
  volatile uint32_t MO_16_MODATAL;
  volatile uint32_t MO_16_MODATAH;
  volatile uint32_t MO_16_MOAR;
  union {
    volatile uint32_t MO_16_MOCTR;
    volatile uint32_t MO_16_MOSTAT;
  };
  volatile uint32_t MO_17_MOFCR;
  volatile uint32_t MO_17_MOFGPR;
  volatile uint32_t MO_17_MOIPR;
  volatile uint32_t MO_17_MOAMR;
  volatile uint32_t MO_17_MODATAL;
  volatile uint32_t MO_17_MODATAH;
  volatile uint32_t MO_17_MOAR;
  union {
    volatile uint32_t MO_17_MOCTR;
    volatile uint32_t MO_17_MOSTAT;
  };
  volatile uint32_t MO_18_MOFCR;
  volatile uint32_t MO_18_MOFGPR;
  volatile uint32_t MO_18_MOIPR;
  volatile uint32_t MO_18_MOAMR;
  volatile uint32_t MO_18_MODATAL;
  volatile uint32_t MO_18_MODATAH;
  volatile uint32_t MO_18_MOAR;
  union {
    volatile uint32_t MO_18_MOCTR;
    volatile uint32_t MO_18_MOSTAT;
  };
  volatile uint32_t MO_19_MOFCR;
  volatile uint32_t MO_19_MOFGPR;
  volatile uint32_t MO_19_MOIPR;
  volatile uint32_t MO_19_MOAMR;
  volatile uint32_t MO_19_MODATAL;
  volatile uint32_t MO_19_MODATAH;
  volatile uint32_t MO_19_MOAR;
  union {
    volatile uint32_t MO_19_MOCTR;
    volatile uint32_t MO_19_MOSTAT;
  };
  volatile uint32_t MO_20_MOFCR;
  volatile uint32_t MO_20_MOFGPR;
  volatile uint32_t MO_20_MOIPR;
  volatile uint32_t MO_20_MOAMR;
  volatile uint32_t MO_20_MODATAL;
  volatile uint32_t MO_20_MODATAH;
  volatile uint32_t MO_20_MOAR;
  union {
    volatile uint32_t MO_20_MOCTR;
    volatile uint32_t MO_20_MOSTAT;
  };
  volatile uint32_t MO_21_MOFCR;
  volatile uint32_t MO_21_MOFGPR;
  volatile uint32_t MO_21_MOIPR;
  volatile uint32_t MO_21_MOAMR;
  volatile uint32_t MO_21_MODATAL;
  volatile uint32_t MO_21_MODATAH;
  volatile uint32_t MO_21_MOAR;
  union {
    volatile uint32_t MO_21_MOCTR;
    volatile uint32_t MO_21_MOSTAT;
  };
  volatile uint32_t MO_22_MOFCR;
  volatile uint32_t MO_22_MOFGPR;
  volatile uint32_t MO_22_MOIPR;
  volatile uint32_t MO_22_MOAMR;
  volatile uint32_t MO_22_MODATAL;
  volatile uint32_t MO_22_MODATAH;
  volatile uint32_t MO_22_MOAR;
  union {
    volatile uint32_t MO_22_MOCTR;
    volatile uint32_t MO_22_MOSTAT;
  };
  volatile uint32_t MO_23_MOFCR;
  volatile uint32_t MO_23_MOFGPR;
  volatile uint32_t MO_23_MOIPR;
  volatile uint32_t MO_23_MOAMR;
  volatile uint32_t MO_23_MODATAL;
  volatile uint32_t MO_23_MODATAH;
  volatile uint32_t MO_23_MOAR;
  union {
    volatile uint32_t MO_23_MOCTR;
    volatile uint32_t MO_23_MOSTAT;
  };
  volatile uint32_t MO_24_MOFCR;
  volatile uint32_t MO_24_MOFGPR;
  volatile uint32_t MO_24_MOIPR;
  volatile uint32_t MO_24_MOAMR;
  volatile uint32_t MO_24_MODATAL;
  volatile uint32_t MO_24_MODATAH;
  volatile uint32_t MO_24_MOAR;
  union {
    volatile uint32_t MO_24_MOCTR;
    volatile uint32_t MO_24_MOSTAT;
  };
  volatile uint32_t MO_25_MOFCR;
  volatile uint32_t MO_25_MOFGPR;
  volatile uint32_t MO_25_MOIPR;
  volatile uint32_t MO_25_MOAMR;
  volatile uint32_t MO_25_MODATAL;
  volatile uint32_t MO_25_MODATAH;
  volatile uint32_t MO_25_MOAR;
  union {
    volatile uint32_t MO_25_MOCTR;
    volatile uint32_t MO_25_MOSTAT;
  };
  volatile uint32_t MO_26_MOFCR;
  volatile uint32_t MO_26_MOFGPR;
  volatile uint32_t MO_26_MOIPR;
  volatile uint32_t MO_26_MOAMR;
  volatile uint32_t MO_26_MODATAL;
  volatile uint32_t MO_26_MODATAH;
  volatile uint32_t MO_26_MOAR;
  union {
    volatile uint32_t MO_26_MOCTR;
    volatile uint32_t MO_26_MOSTAT;
  };
  volatile uint32_t MO_27_MOFCR;
  volatile uint32_t MO_27_MOFGPR;
  volatile uint32_t MO_27_MOIPR;
  volatile uint32_t MO_27_MOAMR;
  volatile uint32_t MO_27_MODATAL;
  volatile uint32_t MO_27_MODATAH;
  volatile uint32_t MO_27_MOAR;
  union {
    volatile uint32_t MO_27_MOCTR;
    volatile uint32_t MO_27_MOSTAT;
  };
  volatile uint32_t MO_28_MOFCR;
  volatile uint32_t MO_28_MOFGPR;
  volatile uint32_t MO_28_MOIPR;
  volatile uint32_t MO_28_MOAMR;
  volatile uint32_t MO_28_MODATAL;
  volatile uint32_t MO_28_MODATAH;
  volatile uint32_t MO_28_MOAR;
  union {
    volatile uint32_t MO_28_MOCTR;
    volatile uint32_t MO_28_MOSTAT;
  };
  volatile uint32_t MO_29_MOFCR;
  volatile uint32_t MO_29_MOFGPR;
  volatile uint32_t MO_29_MOIPR;
  volatile uint32_t MO_29_MOAMR;
  volatile uint32_t MO_29_MODATAL;
  volatile uint32_t MO_29_MODATAH;
  volatile uint32_t MO_29_MOAR;
  union {
    volatile uint32_t MO_29_MOCTR;
    volatile uint32_t MO_29_MOSTAT;
  };
  volatile uint32_t MO_30_MOFCR;
  volatile uint32_t MO_30_MOFGPR;
  volatile uint32_t MO_30_MOIPR;
  volatile uint32_t MO_30_MOAMR;
  volatile uint32_t MO_30_MODATAL;
  volatile uint32_t MO_30_MODATAH;
  volatile uint32_t MO_30_MOAR;
  union {
    volatile uint32_t MO_30_MOCTR;
    volatile uint32_t MO_30_MOSTAT;
  };
  volatile uint32_t MO_31_MOFCR;
  volatile uint32_t MO_31_MOFGPR;
  volatile uint32_t MO_31_MOIPR;
  volatile uint32_t MO_31_MOAMR;
  volatile uint32_t MO_31_MODATAL;
  volatile uint32_t MO_31_MODATAH;
  volatile uint32_t MO_31_MOAR;
  union {
    volatile uint32_t MO_31_MOCTR;
    volatile uint32_t MO_31_MOSTAT;
  };
} zl_can_mo_t;

#define ZL_CAN_MO ((zl_can_mo_t *)0x50041000u)
typedef struct {
  volatile uint32_t DBGROMID;
  volatile uint32_t IDCHIP;
  volatile uint32_t ID;
  volatile uint32_t RESERVED_C[2];
  volatile uint32_t SSW0;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t PASSWD;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t CCUCON;
  volatile uint32_t RESERVED_34[5];
  volatile uint32_t MIRRSTS;
  volatile uint32_t RESERVED_4C[2];
  volatile uint32_t PMTSR;
  volatile uint32_t RESERVED_58[4];
  volatile uint32_t PFUCR;
  volatile uint32_t INTCR0;
  volatile uint32_t INTCR1;
  volatile uint32_t STSTAT;
} zl_scu_general_t;

#define ZL_SCU_GENERAL ((zl_scu_general_t *)0x40010000u)
typedef struct {
  volatile uint32_t SRRAW;
  volatile uint32_t SRMSK;
  volatile uint32_t SRCLR;
  volatile uint32_t SRSET;
  volatile uint32_t RESERVED_10[4];
  volatile uint32_t SRRAW1;
  volatile uint32_t SRMSK1;
  volatile uint32_t SRCLR1;
  volatile uint32_t SRSET1;
} zl_scu_interrupt_t;

#define ZL_SCU_INTERRUPT ((zl_scu_interrupt_t *)0x40010038u)
typedef struct {
  volatile uint32_t VDESR;
} zl_scu_power_t;

#define ZL_SCU_POWER ((zl_scu_power_t *)0x40010200u)
typedef struct {
  volatile uint32_t CLKCR;
  volatile uint32_t PWRSVCR;
  volatile uint32_t CGATSTAT0;
  volatile uint32_t CGATSET0;
  volatile uint32_t CGATCLR0;
  volatile uint32_t OSCCSR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t CLKCR1;
} zl_scu_clk_t;

#define ZL_SCU_CLK ((zl_scu_clk_t *)0x40010300u)
typedef struct {
  volatile uint32_t RSTSTAT;
  volatile uint32_t RSTSET;
  volatile uint32_t RSTCLR;
  volatile uint32_t RSTCON;
} zl_scu_reset_t;

#define ZL_SCU_RESET ((zl_scu_reset_t *)0x40010400u)
typedef struct {
  volatile uint32_t ORCCTRL;
} zl_comparator_t;

/* COMPARATOR：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ANACMP0@0xB5C(16 位)、ANACMP1@0xB60(16 位)、ANACMP2@0xB64(16 位)、ANACMP3@0xB68(16 位)
 */
#define ZL_COMPARATOR ((zl_comparator_t *)0x40010500u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_scu_analog_t;

/* SCU_ANALOG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ANATSECTRL@0x24(16 位)、ANATSEIH@0x30(16 位)、ANATSEIL@0x34(16 位)、ANATSEMON@0x40(16 位)、ANAVDEL@0x50(16 位)、ANAOFFSET@0x6C(16 位)、ANASYNC1@0x78(16 位)、ANASYNC2@0x7C(16 位)、ANAOSCLPCTRL@0x8C(16 位)、ANAOSCHPCTRL@0x90(16 位)
 */
#define ZL_SCU_ANALOG ((zl_scu_analog_t *)0x40011000u)
typedef struct {
  volatile uint32_t GCTRL;
  volatile uint32_t GSTAT;
  volatile uint32_t GIDLS;
  volatile uint32_t GIDLC;
  volatile uint32_t GCSS;
  volatile uint32_t GCSC;
  volatile uint32_t GCST;
  volatile uint32_t RESERVED_1C[25];
  volatile uint32_t MIDR;
} zl_ccu40_t;

#define ZL_CCU40 ((zl_ccu40_t *)0x48040000u)
#define ZL_CCU41 ((zl_ccu40_t *)0x48044000u)
typedef struct {
  volatile uint32_t INS2;
  volatile uint32_t CMC;
  volatile uint32_t TCST;
  volatile uint32_t TCSET;
  volatile uint32_t TCCLR;
  volatile uint32_t TC;
  volatile uint32_t PSL;
  volatile uint32_t DIT;
  volatile uint32_t DITS;
  volatile uint32_t PSC;
  volatile uint32_t FPC;
  volatile uint32_t FPCS;
  volatile uint32_t PR;
  volatile uint32_t PRS;
  volatile uint32_t CR;
  volatile uint32_t CRS;
  volatile uint32_t RESERVED_40[12];
  volatile uint32_t TIMER;
  volatile uint32_t C0V;
  volatile uint32_t C1V;
  volatile uint32_t C2V;
  volatile uint32_t C3V;
  volatile uint32_t RESERVED_84[7];
  volatile uint32_t INTS;
  volatile uint32_t INTE;
  volatile uint32_t SRS;
  volatile uint32_t SWS;
  volatile uint32_t SWR;
  volatile uint32_t STC;
  volatile uint32_t ECRD0;
  volatile uint32_t ECRD1;
  volatile uint32_t RESERVED_C0[6];
  volatile uint32_t INS1;
} zl_ccu40_cc40_t;

#define ZL_CCU40_CC40 ((zl_ccu40_cc40_t *)0x48040100u)
#define ZL_CCU40_CC41 ((zl_ccu40_cc40_t *)0x48040200u)
#define ZL_CCU40_CC42 ((zl_ccu40_cc40_t *)0x48040300u)
#define ZL_CCU40_CC43 ((zl_ccu40_cc40_t *)0x48040400u)
#define ZL_CCU41_CC40 ((zl_ccu40_cc40_t *)0x48044100u)
#define ZL_CCU41_CC41 ((zl_ccu40_cc40_t *)0x48044200u)
#define ZL_CCU41_CC42 ((zl_ccu40_cc40_t *)0x48044300u)
#define ZL_CCU41_CC43 ((zl_ccu40_cc40_t *)0x48044400u)
typedef struct {
  volatile uint32_t GCTRL;
  volatile uint32_t GSTAT;
  volatile uint32_t GIDLS;
  volatile uint32_t GIDLC;
  volatile uint32_t GCSS;
  volatile uint32_t GCSC;
  volatile uint32_t GCST;
  volatile uint32_t GPCHK;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t MIDR;
} zl_ccu80_t;

#define ZL_CCU80 ((zl_ccu80_t *)0x50000000u)
#define ZL_CCU81 ((zl_ccu80_t *)0x50004000u)
typedef struct {
  volatile uint32_t INS2;
  volatile uint32_t CMC;
  volatile uint32_t TCST;
  volatile uint32_t TCSET;
  volatile uint32_t TCCLR;
  volatile uint32_t TC;
  volatile uint32_t PSL;
  volatile uint32_t DIT;
  volatile uint32_t DITS;
  volatile uint32_t PSC;
  volatile uint32_t FPC;
  volatile uint32_t FPCS;
  volatile uint32_t PR;
  volatile uint32_t PRS;
  volatile uint32_t CR1;
  volatile uint32_t CR1S;
  volatile uint32_t CR2;
  volatile uint32_t CR2S;
  volatile uint32_t CHC;
  volatile uint32_t DTC;
  volatile uint32_t DC1R;
  volatile uint32_t DC2R;
  volatile uint32_t RESERVED_58[6];
  volatile uint32_t TIMER;
  volatile uint32_t C0V;
  volatile uint32_t C1V;
  volatile uint32_t C2V;
  volatile uint32_t C3V;
  volatile uint32_t RESERVED_84[7];
  volatile uint32_t INTS;
  volatile uint32_t INTE;
  volatile uint32_t SRS;
  volatile uint32_t SWS;
  volatile uint32_t SWR;
  volatile uint32_t STC;
  volatile uint32_t ECRD0;
  volatile uint32_t ECRD1;
  volatile uint32_t RESERVED_C0[6];
  volatile uint32_t INS1;
} zl_ccu80_cc80_t;

#define ZL_CCU80_CC80 ((zl_ccu80_cc80_t *)0x50000100u)
#define ZL_CCU80_CC81 ((zl_ccu80_cc80_t *)0x50000200u)
#define ZL_CCU80_CC82 ((zl_ccu80_cc80_t *)0x50000300u)
#define ZL_CCU80_CC83 ((zl_ccu80_cc80_t *)0x50000400u)
#define ZL_CCU81_CC80 ((zl_ccu80_cc80_t *)0x50004100u)
#define ZL_CCU81_CC81 ((zl_ccu80_cc80_t *)0x50004200u)
#define ZL_CCU81_CC82 ((zl_ccu80_cc80_t *)0x50004300u)
#define ZL_CCU81_CC83 ((zl_ccu80_cc80_t *)0x50004400u)
typedef struct {
  volatile uint32_t PCONF;
  volatile uint32_t PSUS;
  volatile uint32_t PRUNS;
  volatile uint32_t PRUNC;
  volatile uint32_t PRUN;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t MIDR;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t HALP;
  volatile uint32_t HALPS;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t MCM;
  volatile uint32_t MCSM;
  volatile uint32_t MCMS;
  volatile uint32_t MCMC;
  volatile uint32_t MCMF;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t QDC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PFLG;
  volatile uint32_t PFLGE;
  volatile uint32_t SPFLG;
  volatile uint32_t RPFLG;
  volatile uint32_t RESERVED_80[32];
  volatile uint32_t PDBG;
} zl_posif0_t;

#define ZL_POSIF0 ((zl_posif0_t *)0x50010000u)
#define ZL_POSIF1 ((zl_posif0_t *)0x50014000u)
typedef struct {
  volatile uint32_t CLC;
  volatile uint32_t RESERVED_4;
  volatile uint32_t ID;
  volatile uint32_t RESERVED_C[7];
  volatile uint32_t OCS;
  volatile uint32_t RESERVED_2C[21];
  volatile uint32_t GLOBCFG;
  volatile uint32_t RESERVED_84;
  volatile uint32_t ACCPROT0;
  volatile uint32_t ACCPROT1;
  volatile uint32_t RESERVED_90[4];
  volatile uint32_t GLOBICLASS_0_;
  volatile uint32_t GLOBICLASS_1_;
  volatile uint32_t RESERVED_A8[4];
  volatile uint32_t GLOBBOUND;
  volatile uint32_t RESERVED_BC[9];
  volatile uint32_t GLOBEFLAG;
  volatile uint32_t RESERVED_E4[23];
  volatile uint32_t GLOBEVNP;
  volatile uint32_t RESERVED_144[15];
  volatile uint32_t BRSSEL_0_;
  volatile uint32_t BRSSEL_1_;
  volatile uint32_t RESERVED_188[14];
  volatile uint32_t BRSPND_0_;
  volatile uint32_t BRSPND_1_;
  volatile uint32_t RESERVED_1C8[14];
  volatile uint32_t BRSCTRL;
  volatile uint32_t BRSMR;
  volatile uint32_t RESERVED_208[30];
  volatile uint32_t GLOBRCR;
  volatile uint32_t RESERVED_284[31];
  volatile uint32_t GLOBRES;
  volatile uint32_t RESERVED_304[31];
  volatile uint32_t GLOBRESD;
  volatile uint32_t RESERVED_384[27];
  volatile uint32_t EMUXSEL;
} zl_vadc_t;

#define ZL_VADC ((zl_vadc_t *)0x48030000u)
typedef struct {
  volatile uint32_t RESERVED_0[32];
  volatile uint32_t ARBCFG;
  volatile uint32_t ARBPR;
  volatile uint32_t CHASS;
  volatile uint32_t RRASS;
  volatile uint32_t RESERVED_90[4];
  volatile uint32_t ICLASS_0_;
  volatile uint32_t ICLASS_1_;
  volatile uint32_t RESERVED_A8[2];
  volatile uint32_t ALIAS;
  volatile uint32_t RESERVED_B4;
  volatile uint32_t BOUND;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t SYNCTR;
  volatile uint32_t RESERVED_C4;
  volatile uint32_t BFL;
  volatile uint32_t BFLS;
  volatile uint32_t BFLC;
  volatile uint32_t BFLNP;
  volatile uint32_t RESERVED_D8[10];
  volatile uint32_t QCTRL0;
  volatile uint32_t QMR0;
  volatile uint32_t QSR0;
  volatile uint32_t Q0R0;
  union {
    volatile uint32_t QINR0;
    volatile uint32_t QBUR0;
  };
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t ASCTRL;
  volatile uint32_t ASMR;
  volatile uint32_t ASSEL;
  volatile uint32_t ASPND;
  volatile uint32_t RESERVED_130[20];
  volatile uint32_t CEFLAG;
  volatile uint32_t REFLAG;
  volatile uint32_t SEFLAG;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t CEFCLR;
  volatile uint32_t REFCLR;
  volatile uint32_t SEFCLR;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t CEVNP0;
  volatile uint32_t RESERVED_1A4[3];
  volatile uint32_t REVNP0;
  volatile uint32_t REVNP1;
  volatile uint32_t RESERVED_1B8[2];
  volatile uint32_t SEVNP;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t SRACT;
  volatile uint32_t RESERVED_1CC[9];
  volatile uint32_t EMUXCTR;
  volatile uint32_t RESERVED_1F4;
  volatile uint32_t VFR;
  volatile uint32_t RESERVED_1FC;
  volatile uint32_t CHCTR_0_;
  volatile uint32_t CHCTR_1_;
  volatile uint32_t CHCTR_2_;
  volatile uint32_t CHCTR_3_;
  volatile uint32_t CHCTR_4_;
  volatile uint32_t CHCTR_5_;
  volatile uint32_t CHCTR_6_;
  volatile uint32_t CHCTR_7_;
  volatile uint32_t RESERVED_220[24];
  volatile uint32_t RCR_0_;
  volatile uint32_t RCR_1_;
  volatile uint32_t RCR_2_;
  volatile uint32_t RCR_3_;
  volatile uint32_t RCR_4_;
  volatile uint32_t RCR_5_;
  volatile uint32_t RCR_6_;
  volatile uint32_t RCR_7_;
  volatile uint32_t RCR_8_;
  volatile uint32_t RCR_9_;
  volatile uint32_t RCR_10_;
  volatile uint32_t RCR_11_;
  volatile uint32_t RCR_12_;
  volatile uint32_t RCR_13_;
  volatile uint32_t RCR_14_;
  volatile uint32_t RCR_15_;
  volatile uint32_t RESERVED_2C0[16];
  volatile uint32_t RES_0_;
  volatile uint32_t RES_1_;
  volatile uint32_t RES_2_;
  volatile uint32_t RES_3_;
  volatile uint32_t RES_4_;
  volatile uint32_t RES_5_;
  volatile uint32_t RES_6_;
  volatile uint32_t RES_7_;
  volatile uint32_t RES_8_;
  volatile uint32_t RES_9_;
  volatile uint32_t RES_10_;
  volatile uint32_t RES_11_;
  volatile uint32_t RES_12_;
  volatile uint32_t RES_13_;
  volatile uint32_t RES_14_;
  volatile uint32_t RES_15_;
  volatile uint32_t RESERVED_340[16];
  volatile uint32_t RESD_0_;
  volatile uint32_t RESD_1_;
  volatile uint32_t RESD_2_;
  volatile uint32_t RESD_3_;
  volatile uint32_t RESD_4_;
  volatile uint32_t RESD_5_;
  volatile uint32_t RESD_6_;
  volatile uint32_t RESD_7_;
  volatile uint32_t RESD_8_;
  volatile uint32_t RESD_9_;
  volatile uint32_t RESD_10_;
  volatile uint32_t RESD_11_;
  volatile uint32_t RESD_12_;
  volatile uint32_t RESD_13_;
  volatile uint32_t RESD_14_;
  volatile uint32_t RESD_15_;
} zl_vadc_g0_t;

#define ZL_VADC_G0 ((zl_vadc_g0_t *)0x48030400u)
#define ZL_VADC_G1 ((zl_vadc_g0_t *)0x48030800u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t ID;
  volatile uint32_t RESERVED_C[13];
  volatile uint32_t SHSCFG;
  volatile uint32_t STEPCFG;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t LOOP;
  volatile uint32_t RESERVED_54[11];
  volatile uint32_t TIMCFG0;
  volatile uint32_t TIMCFG1;
  volatile uint32_t RESERVED_88[13];
  volatile uint32_t CALCTR;
  volatile uint32_t CALGC0;
  volatile uint32_t CALGC1;
  volatile uint32_t RESERVED_C8[6];
  volatile uint32_t CALOC0;
  volatile uint32_t CALOC1;
  volatile uint32_t RESERVED_E8[38];
  volatile uint32_t GNCTR00;
  volatile uint32_t RESERVED_184[3];
  volatile uint32_t GNCTR10;
} zl_shs0_t;

#define ZL_SHS0 ((zl_shs0_t *)0x48034000u)
typedef struct {
  volatile uint32_t GLOBCON;
  volatile uint32_t GLOBCLK;
  volatile uint32_t ID;
  volatile uint32_t CHEN;
  volatile uint32_t CHOCON;
  volatile uint32_t CHTRIG;
  volatile uint32_t CHSTRCON;
  volatile uint32_t LTCHOL;
  volatile uint32_t DEEN;
  volatile uint32_t DESTRCON;
  volatile uint32_t GLOBDIM;
  volatile uint32_t EVIER;
  volatile uint32_t EVFR;
  volatile uint32_t EVFSR;
  volatile uint32_t EVFCR;
} zl_bccu0_t;

#define ZL_BCCU0 ((zl_bccu0_t *)0x50030000u)
typedef struct {
  volatile uint32_t INTS;
  volatile uint32_t INT;
  volatile uint32_t CHCONFIG;
  volatile uint32_t PKCMP;
  volatile uint32_t PKCNTR;
} zl_bccu0_ch0_t;

#define ZL_BCCU0_CH0 ((zl_bccu0_ch0_t *)0x5003003Cu)
#define ZL_BCCU0_CH1 ((zl_bccu0_ch0_t *)0x50030050u)
#define ZL_BCCU0_CH2 ((zl_bccu0_ch0_t *)0x50030064u)
#define ZL_BCCU0_CH3 ((zl_bccu0_ch0_t *)0x50030078u)
#define ZL_BCCU0_CH4 ((zl_bccu0_ch0_t *)0x5003008Cu)
#define ZL_BCCU0_CH5 ((zl_bccu0_ch0_t *)0x500300A0u)
#define ZL_BCCU0_CH6 ((zl_bccu0_ch0_t *)0x500300B4u)
#define ZL_BCCU0_CH7 ((zl_bccu0_ch0_t *)0x500300C8u)
#define ZL_BCCU0_CH8 ((zl_bccu0_ch0_t *)0x500300DCu)
typedef struct {
  volatile uint32_t DLS;
  volatile uint32_t DL;
  volatile uint32_t DTT;
} zl_bccu0_de0_t;

#define ZL_BCCU0_DE0 ((zl_bccu0_de0_t *)0x5003017Cu)
#define ZL_BCCU0_DE1 ((zl_bccu0_de0_t *)0x50030188u)
#define ZL_BCCU0_DE2 ((zl_bccu0_de0_t *)0x50030194u)
typedef struct {
  volatile uint32_t OUT;
  volatile uint32_t OMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IOCR0;
  volatile uint32_t IOCR4;
  volatile uint32_t IOCR8;
  volatile uint32_t IOCR12;
  volatile uint32_t RESERVED_20;
  volatile uint32_t IN;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t PHCR0;
  volatile uint32_t PHCR1;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t PDISC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PPS;
  volatile uint32_t HWSEL;
} zl_port0_t;

#define ZL_PORT0 ((zl_port0_t *)0x40040000u)
typedef struct {
  volatile uint32_t OUT;
  volatile uint32_t OMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IOCR0;
  volatile uint32_t IOCR4;
  volatile uint32_t IOCR8;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t IN;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t PHCR0;
  volatile uint32_t PHCR1;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t PDISC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PPS;
  volatile uint32_t HWSEL;
} zl_port1_t;

#define ZL_PORT1 ((zl_port1_t *)0x40040100u)
#define ZL_PORT2 ((zl_port0_t *)0x40040200u)
typedef struct {
  volatile uint32_t OUT;
  volatile uint32_t OMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IOCR0;
  volatile uint32_t IOCR4;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t IN;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t PHCR0;
  volatile uint32_t RESERVED_44[7];
  volatile uint32_t PDISC;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t PPS;
  volatile uint32_t HWSEL;
} zl_port3_t;

#define ZL_PORT3 ((zl_port3_t *)0x40040300u)
#define ZL_PORT4 ((zl_port1_t *)0x40040400u)

#endif /* ZL_CHIP_REGISTERS_H */
