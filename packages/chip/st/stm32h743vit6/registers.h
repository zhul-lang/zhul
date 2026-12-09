/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32H743V（CPU CM7，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t SR;
  volatile uint32_t ICFR;
  volatile uint32_t OR;
  volatile uint32_t CFGR1;
  volatile uint32_t CFGR2;
} zl_comp1_t;

#define ZL_COMP1 ((zl_comp1_t *)0x58003800u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
} zl_crs_t;

#define ZL_CRS ((zl_crs_t *)0x40008400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SWTRGR;
  volatile uint32_t DHR12R1;
  volatile uint32_t DHR12L1;
  volatile uint32_t DHR8R1;
  volatile uint32_t DHR12R2;
  volatile uint32_t DHR12L2;
  volatile uint32_t DHR8R2;
  volatile uint32_t DHR12RD;
  volatile uint32_t DHR12LD;
  volatile uint32_t DHR8RD;
  volatile uint32_t DOR1;
  volatile uint32_t DOR2;
  volatile uint32_t SR;
  volatile uint32_t CCR;
  volatile uint32_t MCR;
  volatile uint32_t SHSR1;
  volatile uint32_t SHSR2;
  volatile uint32_t SHHR;
  volatile uint32_t SHRR;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t IFCR;
  volatile uint32_t CH0_CR;
  volatile uint32_t CH0_NDTR;
  volatile uint32_t CH0_PAR;
  volatile uint32_t CH0_M0AR;
  volatile uint32_t CH0_M1AR;
  volatile uint32_t CH1_CR;
  volatile uint32_t CH1_NDTR;
  volatile uint32_t CH1_PAR;
  volatile uint32_t CH1_M0AR;
  volatile uint32_t CH1_M1AR;
  volatile uint32_t CH2_CR;
  volatile uint32_t CH2_NDTR;
  volatile uint32_t CH2_PAR;
  volatile uint32_t CH2_M0AR;
  volatile uint32_t CH2_M1AR;
  volatile uint32_t CH3_CR;
  volatile uint32_t CH3_NDTR;
  volatile uint32_t CH3_PAR;
  volatile uint32_t CH3_M0AR;
  volatile uint32_t CH3_M1AR;
  volatile uint32_t CH4_CR;
  volatile uint32_t CH4_NDTR;
  volatile uint32_t CH4_PAR;
  volatile uint32_t CH4_M0AR;
  volatile uint32_t CH4_M1AR;
  volatile uint32_t CH5_CR;
  volatile uint32_t CH5_NDTR;
  volatile uint32_t CH5_PAR;
  volatile uint32_t CH5_M0AR;
  volatile uint32_t CH5_M1AR;
  volatile uint32_t CH6_CR;
  volatile uint32_t CH6_NDTR;
  volatile uint32_t CH6_PAR;
  volatile uint32_t CH6_M0AR;
  volatile uint32_t CH6_M1AR;
  volatile uint32_t CH7_CR;
  volatile uint32_t CH7_NDTR;
  volatile uint32_t CH7_PAR;
  volatile uint32_t CH7_M0AR;
  volatile uint32_t CH7_M1AR;
} zl_bdma_t;

#define ZL_BDMA ((zl_bdma_t *)0x58025400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t ISR;
  volatile uint32_t IFCR;
  volatile uint32_t FGMAR;
  volatile uint32_t FGOR;
  volatile uint32_t BGMAR;
  volatile uint32_t BGOR;
  volatile uint32_t FGPFCCR;
  volatile uint32_t FGCOLR;
  volatile uint32_t BGPFCCR;
  volatile uint32_t BGCOLR;
  volatile uint32_t FGCMAR;
  volatile uint32_t BGCMAR;
  volatile uint32_t OPFCCR;
  volatile uint32_t OCOLR;
  volatile uint32_t OMAR;
  volatile uint32_t OOR;
  volatile uint32_t NLR;
  volatile uint32_t LWR;
  volatile uint32_t AMTCR;
} zl_dma2d_t;

#define ZL_DMA2D ((zl_dma2d_t *)0x52001000u)
typedef struct {
  volatile uint32_t C0CR;
  volatile uint32_t C1CR;
  volatile uint32_t C2CR;
  volatile uint32_t C3CR;
  volatile uint32_t C4CR;
  volatile uint32_t C5CR;
  volatile uint32_t C6CR;
  volatile uint32_t C7CR;
  volatile uint32_t C8CR;
  volatile uint32_t C9CR;
  volatile uint32_t C10CR;
  volatile uint32_t C11CR;
  volatile uint32_t C12CR;
  volatile uint32_t C13CR;
  volatile uint32_t C14CR;
  volatile uint32_t C15CR;
  volatile uint32_t RESERVED_40[16];
  volatile uint32_t CSR;
  volatile uint32_t CFR;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t RG0CR;
  volatile uint32_t RG1CR;
  volatile uint32_t RG2CR;
  volatile uint32_t RG3CR;
  volatile uint32_t RG4CR;
  volatile uint32_t RG5CR;
  volatile uint32_t RG6CR;
  volatile uint32_t RG7CR;
  volatile uint32_t RESERVED_120[8];
  volatile uint32_t RGSR;
  volatile uint32_t RGCFR;
} zl_dmamux1_t;

#define ZL_DMAMUX1 ((zl_dmamux1_t *)0x40020800u)
typedef struct {
  volatile uint32_t C0CR;
  volatile uint32_t C1CR;
  volatile uint32_t C2CR;
  volatile uint32_t C3CR;
  volatile uint32_t C4CR;
  volatile uint32_t C5CR;
  volatile uint32_t C6CR;
  volatile uint32_t C7CR;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t CSR;
  volatile uint32_t CFR;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t RG0CR;
  volatile uint32_t RG1CR;
  volatile uint32_t RG2CR;
  volatile uint32_t RG3CR;
  volatile uint32_t RG4CR;
  volatile uint32_t RG5CR;
  volatile uint32_t RG6CR;
  volatile uint32_t RG7CR;
  volatile uint32_t RESERVED_120[8];
  volatile uint32_t RGSR;
  volatile uint32_t RGCFR;
} zl_dmamux2_t;

#define ZL_DMAMUX2 ((zl_dmamux2_t *)0x58025800u)
typedef struct {
  volatile uint32_t BCR1;
  volatile uint32_t BTR1;
  volatile uint32_t BCR2;
  volatile uint32_t BTR2;
  volatile uint32_t BCR3;
  volatile uint32_t BTR3;
  volatile uint32_t BCR4;
  volatile uint32_t BTR4;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t PCR;
  volatile uint32_t SR;
  volatile uint32_t PMEM;
  volatile uint32_t PATT;
  volatile uint32_t RESERVED_90;
  volatile uint32_t ECCR;
  volatile uint32_t RESERVED_98[27];
  volatile uint32_t BWTR1;
  volatile uint32_t RESERVED_108;
  volatile uint32_t BWTR2;
  volatile uint32_t RESERVED_110;
  volatile uint32_t BWTR3;
  volatile uint32_t RESERVED_118;
  volatile uint32_t BWTR4;
  volatile uint32_t RESERVED_120[8];
  volatile uint32_t SDCR1;
  volatile uint32_t SDCR2;
  volatile uint32_t SDTR1;
  volatile uint32_t SDTR2;
  volatile uint32_t SDCMR;
  volatile uint32_t SDRTR;
  volatile uint32_t SDSR;
} zl_fmc_t;

#define ZL_FMC ((zl_fmc_t *)0x52004000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t TXDR;
  volatile uint32_t RXDR;
  volatile uint32_t ISR;
  volatile uint32_t IER;
} zl_cec_t;

#define ZL_CEC ((zl_cec_t *)0x40006C00u)
typedef struct {
  volatile uint32_t R0;
  volatile uint32_t R1;
  volatile uint32_t R2;
  volatile uint32_t R3;
  volatile uint32_t R4;
  volatile uint32_t R5;
  volatile uint32_t R6;
  volatile uint32_t R7;
  volatile uint32_t R8;
  volatile uint32_t R9;
  volatile uint32_t R10;
  volatile uint32_t R11;
  volatile uint32_t R12;
  volatile uint32_t R13;
  volatile uint32_t R14;
  volatile uint32_t R15;
  volatile uint32_t R16;
  volatile uint32_t R17;
  volatile uint32_t R18;
  volatile uint32_t R19;
  volatile uint32_t R20;
  volatile uint32_t R21;
  volatile uint32_t R22;
  volatile uint32_t R23;
  volatile uint32_t R24;
  volatile uint32_t R25;
  volatile uint32_t R26;
  volatile uint32_t R27;
  volatile uint32_t R28;
  volatile uint32_t R29;
  volatile uint32_t R30;
  volatile uint32_t R31;
  volatile uint32_t RLR0;
  volatile uint32_t RLR1;
  volatile uint32_t RLR2;
  volatile uint32_t RLR3;
  volatile uint32_t RLR4;
  volatile uint32_t RLR5;
  volatile uint32_t RLR6;
  volatile uint32_t RLR7;
  volatile uint32_t RLR8;
  volatile uint32_t RLR9;
  volatile uint32_t RLR10;
  volatile uint32_t RLR11;
  volatile uint32_t RLR12;
  volatile uint32_t RLR13;
  volatile uint32_t RLR14;
  volatile uint32_t RLR15;
  volatile uint32_t RLR16;
  volatile uint32_t RLR17;
  volatile uint32_t RLR18;
  volatile uint32_t RLR19;
  volatile uint32_t RLR20;
  volatile uint32_t RLR21;
  volatile uint32_t RLR22;
  volatile uint32_t RLR23;
  volatile uint32_t RLR24;
  volatile uint32_t RLR25;
  volatile uint32_t RLR26;
  volatile uint32_t RLR27;
  volatile uint32_t RLR28;
  volatile uint32_t RLR29;
  volatile uint32_t RLR30;
  volatile uint32_t RLR31;
  volatile uint32_t IER;
  volatile uint32_t ICR;
  volatile uint32_t ISR;
  volatile uint32_t MISR;
  volatile uint32_t RESERVED_110[12];
  volatile uint32_t CR;
  volatile uint32_t KEYR;
} zl_hsem_t;

#define ZL_HSEM ((zl_hsem_t *)0x58026400u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t OAR1;
  volatile uint32_t OAR2;
  volatile uint32_t TIMINGR;
  volatile uint32_t TIMEOUTR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t PECR;
  volatile uint32_t RXDR;
  volatile uint32_t TXDR;
} zl_i2c1_t;

#define ZL_I2C1 ((zl_i2c1_t *)0x40005400u)
#define ZL_I2C2 ((zl_i2c1_t *)0x40005800u)
#define ZL_I2C3 ((zl_i2c1_t *)0x40005C00u)
#define ZL_I2C4 ((zl_i2c1_t *)0x58001C00u)
typedef struct {
  volatile uint32_t MODER;
  volatile uint32_t OTYPER;
  volatile uint32_t OSPEEDR;
  volatile uint32_t PUPDR;
  volatile uint32_t IDR;
  volatile uint32_t ODR;
  volatile uint32_t BSRR;
  volatile uint32_t LCKR;
  volatile uint32_t AFRL;
  volatile uint32_t AFRH;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x58020000u)
#define ZL_GPIOC ((zl_gpioa_t *)0x58020800u)
#define ZL_GPIOD ((zl_gpioa_t *)0x58020C00u)
#define ZL_GPIOE ((zl_gpioa_t *)0x58021000u)
#define ZL_GPIOF ((zl_gpioa_t *)0x58021400u)
#define ZL_GPIOG ((zl_gpioa_t *)0x58021800u)
#define ZL_GPIOH ((zl_gpioa_t *)0x58021C00u)
#define ZL_GPIOI ((zl_gpioa_t *)0x58022000u)
#define ZL_GPIOJ ((zl_gpioa_t *)0x58022400u)
#define ZL_GPIOK ((zl_gpioa_t *)0x58022800u)
typedef struct {
  volatile uint32_t CONFR0;
  volatile uint32_t CONFR1;
  volatile uint32_t CONFR2;
  volatile uint32_t CONFR3;
  volatile uint32_t CONFRN1;
  volatile uint32_t CONFRN2;
  volatile uint32_t CONFRN3;
  volatile uint32_t CONFRN4;
  volatile uint32_t RESERVED_20[4];
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t CFR;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t DIR;
  volatile uint32_t DOR;
} zl_jpeg_t;

#define ZL_JPEG ((zl_jpeg_t *)0x52003000u)
typedef struct {
  volatile uint32_t GISR0;
  volatile uint32_t RESERVED_4[15];
  volatile uint32_t CH0_ISR;
  volatile uint32_t CH0_IFCR;
  volatile uint32_t CH0_ESR;
  volatile uint32_t CH0_CR;
  volatile uint32_t CH0_TCR;
  volatile uint32_t CH0_BNDTR;
  volatile uint32_t CH0_SAR;
  volatile uint32_t CH0_DAR;
  volatile uint32_t CH0_BRUR;
  volatile uint32_t CH0_LAR;
  volatile uint32_t CH0_TBR;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t CH0_MAR;
  volatile uint32_t CH0_MDR;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t CH1_ISR;
  volatile uint32_t CH1_IFCR;
  volatile uint32_t CH1_ESR;
  volatile uint32_t CH1_CR;
  volatile uint32_t CH1_TCR;
  volatile uint32_t CH1_BNDTR;
  volatile uint32_t CH1_SAR;
  volatile uint32_t CH1_DAR;
  volatile uint32_t CH1_BRUR;
  volatile uint32_t CH1_LAR;
  volatile uint32_t CH1_TBR;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t CH1_MAR;
  volatile uint32_t CH1_MDR;
  volatile uint32_t RESERVED_B8[2];
  volatile uint32_t CH2_ISR;
  volatile uint32_t CH2_IFCR;
  volatile uint32_t CH2_ESR;
  volatile uint32_t CH2_CR;
  volatile uint32_t CH2_TCR;
  volatile uint32_t CH2_BNDTR;
  volatile uint32_t CH2_SAR;
  volatile uint32_t CH2_DAR;
  volatile uint32_t CH2_BRUR;
  volatile uint32_t CH2_LAR;
  volatile uint32_t CH2_TBR;
  volatile uint32_t RESERVED_EC;
  volatile uint32_t CH2_MAR;
  volatile uint32_t CH2_MDR;
  volatile uint32_t RESERVED_F8[2];
  volatile uint32_t CH3_ISR;
  volatile uint32_t CH3_IFCR;
  volatile uint32_t CH3_ESR;
  volatile uint32_t CH3_CR;
  volatile uint32_t CH3_TCR;
  volatile uint32_t CH3_BNDTR;
  volatile uint32_t CH3_SAR;
  volatile uint32_t CH3_DAR;
  volatile uint32_t CH3_BRUR;
  volatile uint32_t CH3_LAR;
  volatile uint32_t CH3_TBR;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t CH3_MAR;
  volatile uint32_t CH3_MDR;
  volatile uint32_t RESERVED_138[2];
  volatile uint32_t CH4_ISR;
  volatile uint32_t CH4_IFCR;
  volatile uint32_t CH4_ESR;
  volatile uint32_t CH4_CR;
  volatile uint32_t CH4_TCR;
  volatile uint32_t CH4_BNDTR;
  volatile uint32_t CH4_SAR;
  volatile uint32_t CH4_DAR;
  volatile uint32_t CH4_BRUR;
  volatile uint32_t CH4_LAR;
  volatile uint32_t CH4_TBR;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t CH4_MAR;
  volatile uint32_t CH4_MDR;
  volatile uint32_t RESERVED_178[2];
  volatile uint32_t CH5_ISR;
  volatile uint32_t CH5_IFCR;
  volatile uint32_t CH5_ESR;
  volatile uint32_t CH5_CR;
  volatile uint32_t CH5_TCR;
  volatile uint32_t CH5_BNDTR;
  volatile uint32_t CH5_SAR;
  volatile uint32_t CH5_DAR;
  volatile uint32_t CH5_BRUR;
  volatile uint32_t CH5_LAR;
  volatile uint32_t CH5_TBR;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t CH5_MAR;
  volatile uint32_t CH5_MDR;
  volatile uint32_t RESERVED_1B8[2];
  volatile uint32_t CH6_ISR;
  volatile uint32_t CH6_IFCR;
  volatile uint32_t CH6_ESR;
  volatile uint32_t CH6_CR;
  volatile uint32_t CH6_TCR;
  volatile uint32_t CH6_BNDTR;
  volatile uint32_t CH6_SAR;
  volatile uint32_t CH6_DAR;
  volatile uint32_t CH6_BRUR;
  volatile uint32_t CH6_LAR;
  volatile uint32_t CH6_TBR;
  volatile uint32_t RESERVED_1EC;
  volatile uint32_t CH6_MAR;
  volatile uint32_t CH6_MDR;
  volatile uint32_t RESERVED_1F8[2];
  volatile uint32_t CH7_ISR;
  volatile uint32_t CH7_IFCR;
  volatile uint32_t CH7_ESR;
  volatile uint32_t CH7_CR;
  volatile uint32_t CH7_TCR;
  volatile uint32_t CH7_BNDTR;
  volatile uint32_t CH7_SAR;
  volatile uint32_t CH7_DAR;
  volatile uint32_t CH7_BRUR;
  volatile uint32_t CH7_LAR;
  volatile uint32_t CH7_TBR;
  volatile uint32_t RESERVED_22C;
  volatile uint32_t CH7_MAR;
  volatile uint32_t CH7_MDR;
  volatile uint32_t RESERVED_238[2];
  volatile uint32_t CH8_ISR;
  volatile uint32_t CH8_IFCR;
  volatile uint32_t CH8_ESR;
  volatile uint32_t CH8_CR;
  volatile uint32_t CH8_TCR;
  volatile uint32_t CH8_BNDTR;
  volatile uint32_t CH8_SAR;
  volatile uint32_t CH8_DAR;
  volatile uint32_t CH8_BRUR;
  volatile uint32_t CH8_LAR;
  volatile uint32_t CH8_TBR;
  volatile uint32_t RESERVED_26C;
  volatile uint32_t CH8_MAR;
  volatile uint32_t CH8_MDR;
  volatile uint32_t RESERVED_278[2];
  volatile uint32_t CH9_ISR;
  volatile uint32_t CH9_IFCR;
  volatile uint32_t CH9_ESR;
  volatile uint32_t CH9_CR;
  volatile uint32_t CH9_TCR;
  volatile uint32_t CH9_BNDTR;
  volatile uint32_t CH9_SAR;
  volatile uint32_t CH9_DAR;
  volatile uint32_t CH9_BRUR;
  volatile uint32_t CH9_LAR;
  volatile uint32_t CH9_TBR;
  volatile uint32_t RESERVED_2AC;
  volatile uint32_t CH9_MAR;
  volatile uint32_t CH9_MDR;
  volatile uint32_t RESERVED_2B8[2];
  volatile uint32_t CH10_ISR;
  volatile uint32_t CH10_IFCR;
  volatile uint32_t CH10_ESR;
  volatile uint32_t CH10_CR;
  volatile uint32_t CH10_TCR;
  volatile uint32_t CH10_BNDTR;
  volatile uint32_t CH10_SAR;
  volatile uint32_t CH10_DAR;
  volatile uint32_t CH10_BRUR;
  volatile uint32_t CH10_LAR;
  volatile uint32_t CH10_TBR;
  volatile uint32_t RESERVED_2EC;
  volatile uint32_t CH10_MAR;
  volatile uint32_t CH10_MDR;
  volatile uint32_t RESERVED_2F8[2];
  volatile uint32_t CH11_ISR;
  volatile uint32_t CH11_IFCR;
  volatile uint32_t CH11_ESR;
  volatile uint32_t CH11_CR;
  volatile uint32_t CH11_TCR;
  volatile uint32_t CH11_BNDTR;
  volatile uint32_t CH11_SAR;
  volatile uint32_t CH11_DAR;
  volatile uint32_t CH11_BRUR;
  volatile uint32_t CH11_LAR;
  volatile uint32_t CH11_TBR;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t CH11_MAR;
  volatile uint32_t CH11_MDR;
  volatile uint32_t RESERVED_338[2];
  volatile uint32_t CH12_ISR;
  volatile uint32_t CH12_IFCR;
  volatile uint32_t CH12_ESR;
  volatile uint32_t CH12_CR;
  volatile uint32_t CH12_TCR;
  volatile uint32_t CH12_BNDTR;
  volatile uint32_t CH12_SAR;
  volatile uint32_t CH12_DAR;
  volatile uint32_t CH12_BRUR;
  volatile uint32_t CH12_LAR;
  volatile uint32_t CH12_TBR;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t CH12_MAR;
  volatile uint32_t CH12_MDR;
  volatile uint32_t RESERVED_378[2];
  volatile uint32_t CH13_ISR;
  volatile uint32_t CH13_IFCR;
  volatile uint32_t CH13_ESR;
  volatile uint32_t CH13_CR;
  volatile uint32_t CH13_TCR;
  volatile uint32_t CH13_BNDTR;
  volatile uint32_t CH13_SAR;
  volatile uint32_t CH13_DAR;
  volatile uint32_t CH13_BRUR;
  volatile uint32_t CH13_LAR;
  volatile uint32_t CH13_TBR;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t CH13_MAR;
  volatile uint32_t CH13_MDR;
  volatile uint32_t RESERVED_3B8[2];
  volatile uint32_t CH14_ISR;
  volatile uint32_t CH14_IFCR;
  volatile uint32_t CH14_ESR;
  volatile uint32_t CH14_CR;
  volatile uint32_t CH14_TCR;
  volatile uint32_t CH14_BNDTR;
  volatile uint32_t CH14_SAR;
  volatile uint32_t CH14_DAR;
  volatile uint32_t CH14_BRUR;
  volatile uint32_t CH14_LAR;
  volatile uint32_t CH14_TBR;
  volatile uint32_t RESERVED_3EC;
  volatile uint32_t CH14_MAR;
  volatile uint32_t CH14_MDR;
  volatile uint32_t RESERVED_3F8[2];
  volatile uint32_t CH15_ISR;
  volatile uint32_t CH15_IFCR;
  volatile uint32_t CH15_ESR;
  volatile uint32_t CH15_CR;
  volatile uint32_t CH15_TCR;
  volatile uint32_t CH15_BNDTR;
  volatile uint32_t CH15_SAR;
  volatile uint32_t CH15_DAR;
  volatile uint32_t CH15_BRUR;
  volatile uint32_t CH15_LAR;
  volatile uint32_t CH15_TBR;
  volatile uint32_t RESERVED_42C;
  volatile uint32_t CH15_MAR;
  volatile uint32_t CH15_MDR;
} zl_mdma_t;

#define ZL_MDMA ((zl_mdma_t *)0x52000000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t DCR;
  volatile uint32_t SR;
  volatile uint32_t FCR;
  volatile uint32_t DLR;
  volatile uint32_t CCR;
  volatile uint32_t AR;
  volatile uint32_t ABR;
  volatile uint32_t DR;
  volatile uint32_t PSMKR;
  volatile uint32_t PSMAR;
  volatile uint32_t PIR;
  volatile uint32_t LPTR;
} zl_quadspi_t;

/* QUADSPI：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DR16@0x20(16 位)、DR8@0x20(8 位)
 */
#define ZL_QUADSPI ((zl_quadspi_t *)0x52005000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x48021800u)
typedef struct {
  volatile uint32_t TR;
  volatile uint32_t DR;
  volatile uint32_t CR;
  volatile uint32_t ISR;
  volatile uint32_t PRER;
  volatile uint32_t WUTR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t ALRMAR;
  volatile uint32_t ALRMBR;
  volatile uint32_t WPR;
  volatile uint32_t SSR;
  volatile uint32_t SHIFTR;
  volatile uint32_t TSTR;
  volatile uint32_t TSDR;
  volatile uint32_t TSSSR;
  volatile uint32_t CALR;
  volatile uint32_t TAMPCR;
  volatile uint32_t ALRMASSR;
  volatile uint32_t ALRMBSSR;
  volatile uint32_t OR;
  volatile uint32_t BKP0R;
  volatile uint32_t BKP1R;
  volatile uint32_t BKP2R;
  volatile uint32_t BKP3R;
  volatile uint32_t BKP4R;
  volatile uint32_t BKP5R;
  volatile uint32_t BKP6R;
  volatile uint32_t BKP7R;
  volatile uint32_t BKP8R;
  volatile uint32_t BKP9R;
  volatile uint32_t BKP10R;
  volatile uint32_t BKP11R;
  volatile uint32_t BKP12R;
  volatile uint32_t BKP13R;
  volatile uint32_t BKP14R;
  volatile uint32_t BKP15R;
  volatile uint32_t BKP16R;
  volatile uint32_t BKP17R;
  volatile uint32_t BKP18R;
  volatile uint32_t BKP19R;
  volatile uint32_t BKP20R;
  volatile uint32_t BKP21R;
  volatile uint32_t BKP22R;
  volatile uint32_t BKP23R;
  volatile uint32_t BKP24R;
  volatile uint32_t BKP25R;
  volatile uint32_t BKP26R;
  volatile uint32_t BKP27R;
  volatile uint32_t BKP28R;
  volatile uint32_t BKP29R;
  volatile uint32_t BKP30R;
  volatile uint32_t BKP31R;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x58004000u)
typedef struct {
  volatile uint32_t GCR;
  volatile uint32_t CHA_CR1;
  volatile uint32_t CHA_CR2;
  volatile uint32_t CHA_FRCR;
  volatile uint32_t CHA_SLOTR;
  volatile uint32_t CHA_IM;
  volatile uint32_t CHA_SR;
  volatile uint32_t CHA_CLRFR;
  volatile uint32_t CHA_DR;
  volatile uint32_t CHB_CR1;
  volatile uint32_t CHB_CR2;
  volatile uint32_t CHB_FRCR;
  volatile uint32_t CHB_SLOTR;
  volatile uint32_t CHB_IM;
  volatile uint32_t CHB_SR;
  volatile uint32_t CHB_CLRFR;
  volatile uint32_t CHB_DR;
  volatile uint32_t PDMCR;
  volatile uint32_t PDMDLY;
} zl_sai4_t;

#define ZL_SAI4 ((zl_sai4_t *)0x58005400u)
#define ZL_SAI1 ((zl_sai4_t *)0x40015800u)
#define ZL_SAI2 ((zl_sai4_t *)0x40015C00u)
#define ZL_SAI3 ((zl_sai4_t *)0x40016000u)
typedef struct {
  volatile uint32_t POWER;
  volatile uint32_t CLKCR;
  volatile uint32_t ARGR;
  volatile uint32_t CMDR;
  volatile uint32_t RESPCMDR;
  volatile uint32_t RESP1R;
  volatile uint32_t RESP2R;
  volatile uint32_t RESP3R;
  volatile uint32_t RESP4R;
  volatile uint32_t DTIMER;
  volatile uint32_t DLENR;
  volatile uint32_t DCTRL;
  volatile uint32_t DCNTR;
  volatile uint32_t STAR;
  volatile uint32_t ICR;
  volatile uint32_t MASKR;
  volatile uint32_t ACKTIMER;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t IDMACTRLR;
  volatile uint32_t IDMABSIZER;
  volatile uint32_t IDMABASE0R;
  volatile uint32_t IDMABASE1R;
  volatile uint32_t RESERVED_60[8];
  volatile uint32_t FIFOR;
} zl_sdmmc1_t;

#define ZL_SDMMC1 ((zl_sdmmc1_t *)0x52007000u)
#define ZL_SDMMC2 ((zl_sdmmc1_t *)0x48022400u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t CCR;
} zl_vrefbuf_t;

#define ZL_VREFBUF ((zl_vrefbuf_t *)0x58003C00u)
typedef struct {
  volatile uint32_t KR;
  volatile uint32_t PR;
  volatile uint32_t RLR;
  volatile uint32_t SR;
  volatile uint32_t WINR;
} zl_iwdg_t;

#define ZL_IWDG ((zl_iwdg_t *)0x58004800u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFR;
  volatile uint32_t SR;
} zl_wwdg_t;

#define ZL_WWDG ((zl_wwdg_t *)0x50003000u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CSR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t CPUCR;
  volatile uint32_t RESERVED_14;
  volatile uint32_t D3CR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t WKUPCR;
  volatile uint32_t WKUPFR;
  volatile uint32_t WKUPEPR;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x58024800u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t IER;
  volatile uint32_t SR;
  volatile uint32_t IFCR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t TXDR;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t RXDR;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CRCPOLY;
  volatile uint32_t TXCRC;
  volatile uint32_t RXCRC;
  volatile uint32_t UDRDR;
  volatile uint32_t I2SCFGR;
} zl_spi1_t;

/* SPI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TXDR16@0x20(16 位)、TXDR8@0x20(8 位)、RXDR16@0x30(16 位)、RXDR8@0x30(8 位)
 */
#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
#define ZL_SPI2 ((zl_spi1_t *)0x40003800u)
#define ZL_SPI3 ((zl_spi1_t *)0x40003C00u)
#define ZL_SPI4 ((zl_spi1_t *)0x40013400u)
#define ZL_SPI5 ((zl_spi1_t *)0x40015000u)
#define ZL_SPI6 ((zl_spi1_t *)0x58001400u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t SSCR;
  volatile uint32_t BPCR;
  volatile uint32_t AWCR;
  volatile uint32_t TWCR;
  volatile uint32_t GCR;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t SRCR;
  volatile uint32_t RESERVED_28;
  volatile uint32_t BCCR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t IER;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t LIPCR;
  volatile uint32_t CPSR;
  volatile uint32_t CDSR;
  volatile uint32_t RESERVED_4C[14];
  volatile uint32_t LAYER1_CR;
  volatile uint32_t LAYER1_WHPCR;
  volatile uint32_t LAYER1_WVPCR;
  volatile uint32_t LAYER1_CKCR;
  volatile uint32_t LAYER1_PFCR;
  volatile uint32_t LAYER1_CACR;
  volatile uint32_t LAYER1_DCCR;
  volatile uint32_t LAYER1_BFCR;
  volatile uint32_t RESERVED_A4[2];
  volatile uint32_t LAYER1_CFBAR;
  volatile uint32_t LAYER1_CFBLR;
  volatile uint32_t LAYER1_CFBLNR;
  volatile uint32_t RESERVED_B8[3];
  volatile uint32_t LAYER1_CLUTWR;
  volatile uint32_t RESERVED_C8[15];
  volatile uint32_t LAYER2_CR;
  volatile uint32_t LAYER2_WHPCR;
  volatile uint32_t LAYER2_WVPCR;
  volatile uint32_t LAYER2_CKCR;
  volatile uint32_t LAYER2_PFCR;
  volatile uint32_t LAYER2_CACR;
  volatile uint32_t LAYER2_DCCR;
  volatile uint32_t LAYER2_BFCR;
  volatile uint32_t RESERVED_124[2];
  volatile uint32_t LAYER2_CFBAR;
  volatile uint32_t LAYER2_CFBLR;
  volatile uint32_t LAYER2_CFBLNR;
  volatile uint32_t RESERVED_138[3];
  volatile uint32_t LAYER2_CLUTWR;
} zl_ltdc_t;

#define ZL_LTDC ((zl_ltdc_t *)0x50001000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t IMR;
  volatile uint32_t SR;
  volatile uint32_t IFCR;
  union {
    volatile uint32_t DR_00;
    volatile uint32_t DR_01;
    volatile uint32_t DR_10;
  };
  volatile uint32_t CSR;
  volatile uint32_t DIR;
  volatile uint32_t RESERVED_1C[246];
  volatile uint32_t VERR;
  volatile uint32_t IDR;
  volatile uint32_t SIDR;
} zl_spdifrx_t;

#define ZL_SPDIFRX ((zl_spdifrx_t *)0x40004000u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t IER;
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t CFGR2;
  volatile uint32_t SMPR1;
  volatile uint32_t SMPR2;
  volatile uint32_t PCSEL;
  volatile uint32_t LTR1;
  volatile uint32_t HTR1;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t SQR1;
  volatile uint32_t SQR2;
  volatile uint32_t SQR3;
  volatile uint32_t SQR4;
  volatile uint32_t DR;
  volatile uint32_t RESERVED_44[2];
  volatile uint32_t JSQR;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t OFR1;
  volatile uint32_t OFR2;
  volatile uint32_t OFR3;
  volatile uint32_t OFR4;
  volatile uint32_t RESERVED_70[4];
  volatile uint32_t JDR1;
  volatile uint32_t JDR2;
  volatile uint32_t JDR3;
  volatile uint32_t JDR4;
  volatile uint32_t RESERVED_90[4];
  volatile uint32_t AWD2CR;
  volatile uint32_t AWD3CR;
  volatile uint32_t RESERVED_A8[2];
  volatile uint32_t LTR2;
  volatile uint32_t HTR2;
  volatile uint32_t LTR3;
  volatile uint32_t HTR3;
  volatile uint32_t DIFSEL;
  volatile uint32_t CALFACT;
  volatile uint32_t CALFACT2;
} zl_adc3_t;

#define ZL_ADC3 ((zl_adc3_t *)0x58026000u)
#define ZL_ADC1 ((zl_adc3_t *)0x40022000u)
#define ZL_ADC2 ((zl_adc3_t *)0x40022100u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t CCR;
  volatile uint32_t CDR;
  volatile uint32_t CDR2;
} zl_adc3_common_t;

#define ZL_ADC3_Common ((zl_adc3_common_t *)0x58026300u)
#define ZL_ADC12_Common ((zl_adc3_common_t *)0x40022300u)
typedef struct {
  volatile uint32_t DR;
  volatile uint32_t IDR;
  volatile uint32_t CR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t INIT;
  volatile uint32_t POL;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DR8@0x0(8 位)、DR16@0x0(16 位)
 */
#define ZL_CRC ((zl_crc_t *)0x58024C00u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t HSICFGR;
  volatile uint32_t CRRCR;
  volatile uint32_t CSICFGR;
  volatile uint32_t CFGR;
  volatile uint32_t RESERVED_14;
  volatile uint32_t D1CFGR;
  volatile uint32_t D2CFGR;
  volatile uint32_t D3CFGR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t PLLCKSELR;
  volatile uint32_t PLLCFGR;
  volatile uint32_t PLL1DIVR;
  volatile uint32_t PLL1FRACR;
  volatile uint32_t PLL2DIVR;
  volatile uint32_t PLL2FRACR;
  volatile uint32_t PLL3DIVR;
  volatile uint32_t PLL3FRACR;
  volatile uint32_t RESERVED_48;
  volatile uint32_t D1CCIPR;
  volatile uint32_t D2CCIP1R;
  volatile uint32_t D2CCIP2R;
  volatile uint32_t D3CCIPR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t CIER;
  volatile uint32_t CIFR;
  volatile uint32_t CICR;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t BDCR;
  volatile uint32_t CSR;
  volatile uint32_t RESERVED_78;
  volatile uint32_t AHB3RSTR;
  volatile uint32_t AHB1RSTR;
  volatile uint32_t AHB2RSTR;
  volatile uint32_t AHB4RSTR;
  volatile uint32_t APB3RSTR;
  volatile uint32_t APB1LRSTR;
  volatile uint32_t APB1HRSTR;
  volatile uint32_t APB2RSTR;
  volatile uint32_t APB4RSTR;
  volatile uint32_t GCR;
  volatile uint32_t RESERVED_A4;
  volatile uint32_t D3AMR;
  volatile uint32_t RESERVED_AC[9];
  volatile uint32_t RSR;
  volatile uint32_t AHB3ENR;
  volatile uint32_t AHB1ENR;
  volatile uint32_t AHB2ENR;
  volatile uint32_t AHB4ENR;
  volatile uint32_t APB3ENR;
  volatile uint32_t APB1LENR;
  volatile uint32_t APB1HENR;
  volatile uint32_t APB2ENR;
  volatile uint32_t APB4ENR;
  volatile uint32_t RESERVED_F8;
  volatile uint32_t AHB3LPENR;
  volatile uint32_t AHB1LPENR;
  volatile uint32_t AHB2LPENR;
  volatile uint32_t AHB4LPENR;
  volatile uint32_t APB3LPENR;
  volatile uint32_t APB1LLPENR;
  volatile uint32_t APB1HLPENR;
  volatile uint32_t APB2LPENR;
  volatile uint32_t APB4LPENR;
  volatile uint32_t RESERVED_120[4];
  volatile uint32_t C1_RSR;
  volatile uint32_t C1_AHB3ENR;
  volatile uint32_t C1_AHB1ENR;
  volatile uint32_t C1_AHB2ENR;
  volatile uint32_t C1_AHB4ENR;
  volatile uint32_t C1_APB3ENR;
  volatile uint32_t C1_APB1LENR;
  volatile uint32_t C1_APB1HENR;
  volatile uint32_t C1_APB2ENR;
  volatile uint32_t C1_APB4ENR;
  volatile uint32_t RESERVED_158;
  volatile uint32_t C1_AHB3LPENR;
  volatile uint32_t C1_AHB1LPENR;
  volatile uint32_t C1_AHB2LPENR;
  volatile uint32_t C1_AHB4LPENR;
  volatile uint32_t C1_APB3LPENR;
  volatile uint32_t C1_APB1LLPENR;
  volatile uint32_t C1_APB1HLPENR;
  volatile uint32_t C1_APB2LPENR;
  volatile uint32_t C1_APB4LPENR;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x58024400u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
  volatile uint32_t CFGR;
  volatile uint32_t CR;
  volatile uint32_t CMP;
  volatile uint32_t ARR;
  volatile uint32_t CNT;
  volatile uint32_t RESERVED_20;
  volatile uint32_t CFGR2;
} zl_lptim1_t;

#define ZL_LPTIM1 ((zl_lptim1_t *)0x40002400u)
#define ZL_LPTIM2 ((zl_lptim1_t *)0x58002400u)
#define ZL_LPTIM3 ((zl_lptim1_t *)0x58002800u)
#define ZL_LPTIM4 ((zl_lptim1_t *)0x58002C00u)
#define ZL_LPTIM5 ((zl_lptim1_t *)0x58003000u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t BRR;
  volatile uint32_t GTPR;
  volatile uint32_t RTOR;
  volatile uint32_t RQR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t RDR;
  volatile uint32_t TDR;
  volatile uint32_t PRESC;
} zl_lpuart1_t;

#define ZL_LPUART1 ((zl_lpuart1_t *)0x58000C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t PMCR;
  volatile uint32_t EXTICR1;
  volatile uint32_t EXTICR2;
  volatile uint32_t EXTICR3;
  volatile uint32_t EXTICR4;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t CCCSR;
  volatile uint32_t CCVR;
  volatile uint32_t CCCR;
  volatile uint32_t PWRCR;
  volatile uint32_t RESERVED_30[61];
  volatile uint32_t PKGR;
  volatile uint32_t RESERVED_128[118];
  volatile uint32_t UR0;
  volatile uint32_t RESERVED_304;
  volatile uint32_t UR2;
  volatile uint32_t UR3;
  volatile uint32_t UR4;
  volatile uint32_t UR5;
  volatile uint32_t UR6;
  volatile uint32_t UR7;
  volatile uint32_t UR8;
  volatile uint32_t UR9;
  volatile uint32_t UR10;
  volatile uint32_t UR11;
  volatile uint32_t UR12;
  volatile uint32_t UR13;
  volatile uint32_t UR14;
  volatile uint32_t UR15;
  volatile uint32_t UR16;
  volatile uint32_t UR17;
} zl_syscfg_t;

#define ZL_SYSCFG ((zl_syscfg_t *)0x58000400u)
typedef struct {
  volatile uint32_t RTSR1;
  volatile uint32_t FTSR1;
  volatile uint32_t SWIER1;
  volatile uint32_t D3PMR1;
  volatile uint32_t D3PCR1L;
  volatile uint32_t D3PCR1H;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t RTSR2;
  volatile uint32_t FTSR2;
  volatile uint32_t SWIER2;
  volatile uint32_t D3PMR2;
  volatile uint32_t D3PCR2L;
  volatile uint32_t D3PCR2H;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t RTSR3;
  volatile uint32_t FTSR3;
  volatile uint32_t SWIER3;
  volatile uint32_t D3PMR3;
  volatile uint32_t RESERVED_50;
  volatile uint32_t D3PCR3H;
  volatile uint32_t RESERVED_58[10];
  volatile uint32_t CPUIMR1;
  volatile uint32_t CPUEMR1;
  volatile uint32_t CPUPR1;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t CPUIMR2;
  volatile uint32_t CPUEMR2;
  volatile uint32_t CPUPR2;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t CPUIMR3;
  volatile uint32_t CPUEMR3;
  volatile uint32_t CPUPR3;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x58000000u)
typedef struct {
  volatile uint32_t IER;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t M1_CR;
  volatile uint32_t M1_SR;
  volatile uint32_t M1_FAR;
  volatile uint32_t M1_FDRL;
  volatile uint32_t M1_FDRH;
  volatile uint32_t M1_FECR;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t M2_CR;
  volatile uint32_t M2_SR;
  volatile uint32_t M2_FAR;
  volatile uint32_t M2_FDRL;
  volatile uint32_t M2_FDRH;
  volatile uint32_t M2_FECR;
  volatile uint32_t RESERVED_58[2];
  volatile uint32_t M3_CR;
  volatile uint32_t M3_SR;
  volatile uint32_t M3_FAR;
  volatile uint32_t M3_FDRL;
  volatile uint32_t M3_FDRH;
  volatile uint32_t M3_FECR;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t M4_CR;
  volatile uint32_t M4_SR;
  volatile uint32_t M4_FAR;
  volatile uint32_t M4_FDRL;
  volatile uint32_t M4_FDRH;
  volatile uint32_t M4_FECR;
  volatile uint32_t RESERVED_98[2];
  volatile uint32_t M5_CR;
  volatile uint32_t M5_SR;
  volatile uint32_t M5_FAR;
  volatile uint32_t M5_FDRL;
  volatile uint32_t M5_FDRH;
  volatile uint32_t M5_FECR;
} zl_ramecc1_t;

#define ZL_RAMECC1 ((zl_ramecc1_t *)0x52009000u)
#define ZL_RAMECC2 ((zl_ramecc1_t *)0x48023000u)
typedef struct {
  volatile uint32_t IER;
} zl_ramecc3_t;

#define ZL_RAMECC3 ((zl_ramecc3_t *)0x58027000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFGR;
} zl_delay_block_sdmmc1_t;

#define ZL_DELAY_Block_SDMMC1 ((zl_delay_block_sdmmc1_t *)0x52008000u)
#define ZL_DELAY_Block_QUADSPI ((zl_delay_block_sdmmc1_t *)0x52006000u)
#define ZL_DELAY_Block_SDMMC2 ((zl_delay_block_sdmmc1_t *)0x48022800u)
typedef struct {
  volatile uint32_t ACR;
  volatile uint32_t BANK1_KEYR;
  volatile uint32_t OPTKEYR;
  volatile uint32_t BANK1_CR;
  volatile uint32_t BANK1_SR;
  volatile uint32_t BANK1_CCR;
  volatile uint32_t OPTCR;
  volatile uint32_t OPTSR_CUR;
  volatile uint32_t OPTSR_PRG;
  volatile uint32_t OPTCCR;
  volatile uint32_t BANK1_PRAR_CUR;
  volatile uint32_t BANK1_PRAR_PRG;
  volatile uint32_t BANK1_SCAR_CUR;
  volatile uint32_t BANK1_SCAR_PRG;
  volatile uint32_t BANK1_WPSN_CURR;
  volatile uint32_t BANK1_WPSN_PRGR;
  volatile uint32_t BOOT_CURR;
  volatile uint32_t BOOT_PRGR;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t BANK1_CRCCR;
  volatile uint32_t BANK1_CRCSADDR;
  volatile uint32_t BANK1_CRCEADDR;
  volatile uint32_t CRCDATAR;
  volatile uint32_t BANK1_FAR;
  volatile uint32_t RESERVED_64[39];
  volatile uint32_t ACR_;
  volatile uint32_t BANK2_KEYR;
  volatile uint32_t OPTKEYR_;
  volatile uint32_t BANK2_CR;
  volatile uint32_t BANK2_SR;
  volatile uint32_t BANK2_CCR;
  volatile uint32_t OPTCR_;
  volatile uint32_t OPTSR_CUR_;
  volatile uint32_t OPTSR_PRG_;
  volatile uint32_t OPTCCR_;
  volatile uint32_t BANK2_PRAR_CUR;
  volatile uint32_t BANK2_PRAR_PRG;
  volatile uint32_t BANK2_SCAR_CUR;
  volatile uint32_t BANK2_SCAR_PRG;
  volatile uint32_t BANK2_WPSN_CURR;
  volatile uint32_t BANK2_WPSN_PRGR;
  volatile uint32_t BOOT_CURR_;
  volatile uint32_t BOOT_PRGR_;
  volatile uint32_t RESERVED_148[2];
  volatile uint32_t BANK2_CRCCR;
  volatile uint32_t BANK2_CRCSADDR;
  volatile uint32_t BANK2_CRCEADDR;
  volatile uint32_t CRCDATAR_;
  volatile uint32_t BANK2_FAR;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x52002000u)
typedef struct {
  volatile uint32_t RESERVED_0[2036];
  volatile uint32_t PERIPH_ID_4;
  volatile uint32_t RESERVED_1FD4[3];
  volatile uint32_t PERIPH_ID_0;
  volatile uint32_t PERIPH_ID_1;
  volatile uint32_t PERIPH_ID_2;
  volatile uint32_t PERIPH_ID_3;
  volatile uint32_t COMP_ID_0;
  volatile uint32_t COMP_ID_1;
  volatile uint32_t COMP_ID_2;
  volatile uint32_t COMP_ID_3;
  volatile uint32_t RESERVED_2000[2];
  volatile uint32_t TARG1_FN_MOD_ISS_BM;
  volatile uint32_t RESERVED_200C[6];
  volatile uint32_t TARG1_FN_MOD2;
  volatile uint32_t RESERVED_2028;
  volatile uint32_t TARG1_FN_MOD_LB;
  volatile uint32_t RESERVED_2030[54];
  volatile uint32_t TARG1_FN_MOD;
  volatile uint32_t RESERVED_210C[959];
  volatile uint32_t TARG2_FN_MOD_ISS_BM;
  volatile uint32_t RESERVED_300C[6];
  volatile uint32_t TARG2_FN_MOD2;
  volatile uint32_t RESERVED_3028;
  volatile uint32_t TARG2_FN_MOD_LB;
  volatile uint32_t RESERVED_3030[54];
  volatile uint32_t TARG2_FN_MOD;
  volatile uint32_t RESERVED_310C[959];
  volatile uint32_t TARG3_FN_MOD_ISS_BM;
  volatile uint32_t RESERVED_400C[1023];
  volatile uint32_t TARG4_FN_MOD_ISS_BM;
  volatile uint32_t RESERVED_500C[1023];
  volatile uint32_t TARG5_FN_MOD_ISS_BM;
  volatile uint32_t RESERVED_600C[1023];
  volatile uint32_t TARG6_FN_MOD_ISS_BM;
  volatile uint32_t RESERVED_700C[1024];
  volatile uint32_t TARG7_FN_MOD_ISS_BM;
  volatile uint32_t RESERVED_8010[5];
  volatile uint32_t TARG7_FN_MOD2;
  volatile uint32_t RESERVED_8028[56];
  volatile uint32_t TARG7_FN_MOD;
  volatile uint32_t RESERVED_810C[59334];
  volatile uint32_t INI1_FN_MOD2;
  volatile uint32_t INI1_FN_MOD_AHB;
  volatile uint32_t RESERVED_4202C[53];
  volatile uint32_t INI1_READ_QOS;
  volatile uint32_t INI1_WRITE_QOS;
  volatile uint32_t INI1_FN_MOD;
  volatile uint32_t RESERVED_4210C[1021];
  volatile uint32_t INI2_READ_QOS;
  volatile uint32_t INI2_WRITE_QOS;
  volatile uint32_t INI2_FN_MOD;
  volatile uint32_t RESERVED_4310C[966];
  volatile uint32_t INI3_FN_MOD2;
  volatile uint32_t INI3_FN_MOD_AHB;
  volatile uint32_t RESERVED_4402C[53];
  volatile uint32_t INI3_READ_QOS;
  volatile uint32_t INI3_WRITE_QOS;
  volatile uint32_t INI3_FN_MOD;
  volatile uint32_t RESERVED_4410C[1021];
  volatile uint32_t INI4_READ_QOS;
  volatile uint32_t INI4_WRITE_QOS;
  volatile uint32_t INI4_FN_MOD;
  volatile uint32_t RESERVED_4510C[1021];
  volatile uint32_t INI5_READ_QOS;
  volatile uint32_t INI5_WRITE_QOS;
  volatile uint32_t INI5_FN_MOD;
  volatile uint32_t RESERVED_4610C[1021];
  volatile uint32_t INI6_READ_QOS;
  volatile uint32_t INI6_WRITE_QOS;
  volatile uint32_t INI6_FN_MOD;
} zl_axi_t;

#define ZL_AXI ((zl_axi_t *)0x51000000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t RIS;
  volatile uint32_t IER;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
  volatile uint32_t ESCR;
  volatile uint32_t ESUR;
  volatile uint32_t CWSTRT;
  volatile uint32_t CWSIZE;
  volatile uint32_t DR;
} zl_dcmi_t;

#define ZL_DCMI ((zl_dcmi_t *)0x48020000u)
typedef struct {
  volatile uint32_t GOTGCTL;
  volatile uint32_t GOTGINT;
  volatile uint32_t GAHBCFG;
  volatile uint32_t GUSBCFG;
  volatile uint32_t GRSTCTL;
  volatile uint32_t GINTSTS;
  volatile uint32_t GINTMSK;
  union {
    volatile uint32_t GRXSTSR_Host;
    volatile uint32_t GRXSTSR_Device;
  };
  union {
    volatile uint32_t GRXSTSP_Host;
    volatile uint32_t GRXSTSP_Device;
  };
  volatile uint32_t GRXFSIZ;
  union {
    volatile uint32_t HNPTXFSIZ;
    volatile uint32_t DIEPTXF0;
  };
  volatile uint32_t HNPTXSTS;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t GCCFG;
  volatile uint32_t CID;
  volatile uint32_t RESERVED_40[5];
  volatile uint32_t GLPMCFG;
  volatile uint32_t RESERVED_58[42];
  volatile uint32_t HPTXFSIZ;
  volatile uint32_t DIEPTXF1;
  volatile uint32_t DIEPTXF2;
  volatile uint32_t DIEPTXF3;
  volatile uint32_t DIEPTXF4;
  volatile uint32_t DIEPTXF5;
  volatile uint32_t DIEPTXF6;
  volatile uint32_t DIEPTXF7;
  volatile uint32_t DIEPTXF8;
} zl_otg1_hs_global_t;

#define ZL_OTG1_HS_GLOBAL ((zl_otg1_hs_global_t *)0x40040000u)
#define ZL_OTG2_HS_GLOBAL ((zl_otg1_hs_global_t *)0x40080000u)
typedef struct {
  volatile uint32_t HCFG;
  volatile uint32_t HFIR;
  volatile uint32_t HFNUM;
  volatile uint32_t RESERVED_C;
  volatile uint32_t HPTXSTS;
  volatile uint32_t HAINT;
  volatile uint32_t HAINTMSK;
  volatile uint32_t RESERVED_1C[9];
  volatile uint32_t HPRT;
  volatile uint32_t RESERVED_44[47];
  volatile uint32_t HC0_CHAR;
  volatile uint32_t HC0_SPLT;
  volatile uint32_t HC0_INT;
  volatile uint32_t HC0_INTMSK;
  volatile uint32_t HC0_TSIZ;
  volatile uint32_t HC0_DMA;
  volatile uint32_t RESERVED_118[2];
  volatile uint32_t HC1_CHAR;
  volatile uint32_t HC1_SPLT;
  volatile uint32_t HC1_INT;
  volatile uint32_t HC1_INTMSK;
  volatile uint32_t HC1_TSIZ;
  volatile uint32_t HC1_DMA;
  volatile uint32_t RESERVED_138[2];
  volatile uint32_t HC2_CHAR;
  volatile uint32_t HC2_SPLT;
  volatile uint32_t HC2_INT;
  volatile uint32_t HC2_INTMSK;
  volatile uint32_t HC2_TSIZ;
  volatile uint32_t HC2_DMA;
  volatile uint32_t RESERVED_158[2];
  volatile uint32_t HC3_CHAR;
  volatile uint32_t HC3_SPLT;
  volatile uint32_t HC3_INT;
  volatile uint32_t HC3_INTMSK;
  volatile uint32_t HC3_TSIZ;
  volatile uint32_t HC3_DMA;
  volatile uint32_t RESERVED_178[2];
  volatile uint32_t HC4_CHAR;
  volatile uint32_t HC4_SPLT;
  volatile uint32_t HC4_INT;
  volatile uint32_t HC4_INTMSK;
  volatile uint32_t HC4_TSIZ;
  volatile uint32_t HC4_DMA;
  volatile uint32_t RESERVED_198[2];
  volatile uint32_t HC5_CHAR;
  volatile uint32_t HC5_SPLT;
  volatile uint32_t HC5_INT;
  volatile uint32_t HC5_INTMSK;
  volatile uint32_t HC5_TSIZ;
  volatile uint32_t HC5_DMA;
  volatile uint32_t RESERVED_1B8[2];
  volatile uint32_t HC6_CHAR;
  volatile uint32_t HC6_SPLT;
  volatile uint32_t HC6_INT;
  volatile uint32_t HC6_INTMSK;
  volatile uint32_t HC6_TSIZ;
  volatile uint32_t HC6_DMA;
  volatile uint32_t RESERVED_1D8[2];
  volatile uint32_t HC7_CHAR;
  volatile uint32_t HC7_SPLT;
  volatile uint32_t HC7_INT;
  volatile uint32_t HC7_INTMSK;
  volatile uint32_t HC7_TSIZ;
  volatile uint32_t HC7_DMA;
  volatile uint32_t RESERVED_1F8[2];
  volatile uint32_t HC8_CHAR;
  volatile uint32_t HC8_SPLT;
  volatile uint32_t HC8_INT;
  volatile uint32_t HC8_INTMSK;
  volatile uint32_t HC8_TSIZ;
  volatile uint32_t HC8_DMA;
  volatile uint32_t RESERVED_218[2];
  volatile uint32_t HC9_CHAR;
  volatile uint32_t HC9_SPLT;
  volatile uint32_t HC9_INT;
  volatile uint32_t HC9_INTMSK;
  volatile uint32_t HC9_TSIZ;
  volatile uint32_t HC9_DMA;
  volatile uint32_t RESERVED_238[2];
  volatile uint32_t HC10_CHAR;
  volatile uint32_t HC10_SPLT;
  volatile uint32_t HC10_INT;
  volatile uint32_t HC10_INTMSK;
  volatile uint32_t HC10_TSIZ;
  volatile uint32_t HC10_DMA;
  volatile uint32_t RESERVED_258[2];
  volatile uint32_t HC11_CHAR;
  volatile uint32_t HC11_SPLT;
  volatile uint32_t HC11_INT;
  volatile uint32_t HC11_INTMSK;
  volatile uint32_t HC11_TSIZ;
  volatile uint32_t HC11_DMA;
  volatile uint32_t RESERVED_278[2];
  volatile uint32_t HC12_CHAR;
  volatile uint32_t HC12_SPLT;
  volatile uint32_t HC12_INT;
  volatile uint32_t HC12_INTMSK;
  volatile uint32_t HC12_TSIZ;
  volatile uint32_t HC12_DMA;
  volatile uint32_t RESERVED_298[2];
  volatile uint32_t HC13_CHAR;
  volatile uint32_t HC13_SPLT;
  volatile uint32_t HC13_INT;
  volatile uint32_t HC13_INTMSK;
  volatile uint32_t HC13_TSIZ;
  volatile uint32_t HC13_DMA;
  volatile uint32_t RESERVED_2B8[2];
  volatile uint32_t HC14_CHAR;
  volatile uint32_t HC14_SPLT;
  volatile uint32_t HC14_INT;
  volatile uint32_t HC14_INTMSK;
  volatile uint32_t HC14_TSIZ;
  volatile uint32_t HC14_DMA;
  volatile uint32_t RESERVED_2D8[2];
  volatile uint32_t HC15_CHAR;
  volatile uint32_t HC15_SPLT;
  volatile uint32_t HC15_INT;
  volatile uint32_t HC15_INTMSK;
  volatile uint32_t HC15_TSIZ;
  volatile uint32_t HC15_DMA;
} zl_otg1_hs_host_t;

#define ZL_OTG1_HS_HOST ((zl_otg1_hs_host_t *)0x40040400u)
#define ZL_OTG2_HS_HOST ((zl_otg1_hs_host_t *)0x40080400u)
typedef struct {
  volatile uint32_t DCFG;
  volatile uint32_t DCTL;
  volatile uint32_t DSTS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DIEPMSK;
  volatile uint32_t DOEPMSK;
  volatile uint32_t DAINT;
  volatile uint32_t DAINTMSK;
  volatile uint32_t RESERVED_20[2];
  volatile uint32_t DVBUSDIS;
  volatile uint32_t DVBUSPULSE;
  volatile uint32_t DTHRCTL;
  volatile uint32_t DIEPEMPMSK;
  volatile uint32_t DEACHINT;
  volatile uint32_t DEACHINTMSK;
  volatile uint32_t RESERVED_40;
  volatile uint32_t DIEPEACHMSK1;
  volatile uint32_t RESERVED_48[15];
  volatile uint32_t DOEPEACHMSK1;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t DIEP0_CTL;
  volatile uint32_t RESERVED_104;
  volatile uint32_t DIEP0_INT;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t DIEP0_TSIZ;
  volatile uint32_t DIEP0_DMA;
  volatile uint32_t DIEP0_TXFSTS;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t DIEP1_CTL;
  volatile uint32_t RESERVED_124;
  volatile uint32_t DIEP1_INT;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t DIEP1_TSIZ;
  volatile uint32_t DIEP1_DMA;
  volatile uint32_t DIEP1_TXFSTS;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t DIEP2_CTL;
  volatile uint32_t RESERVED_144;
  volatile uint32_t DIEP2_INT;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t DIEP2_TSIZ;
  volatile uint32_t DIEP2_DMA;
  volatile uint32_t DIEP2_TXFSTS;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t DIEP3_CTL;
  volatile uint32_t RESERVED_164;
  volatile uint32_t DIEP3_INT;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t DIEP3_TSIZ;
  volatile uint32_t DIEP3_DMA;
  volatile uint32_t DIEP3_TXFSTS;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t DIEP4_CTL;
  volatile uint32_t RESERVED_184;
  volatile uint32_t DIEP4_INT;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t DIEP4_TSIZ;
  volatile uint32_t DIEP4_DMA;
  volatile uint32_t DIEP4_TXFSTS;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t DIEP5_CTL;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t DIEP5_INT;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t DIEP5_TSIZ;
  volatile uint32_t DIEP5_DMA;
  volatile uint32_t DIEP5_TXFSTS;
  volatile uint32_t RESERVED_1BC;
  volatile uint32_t DIEP6_CTL;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t DIEP6_INT;
  volatile uint32_t RESERVED_1CC;
  volatile uint32_t DIEP6_TSIZ;
  volatile uint32_t DIEP6_DMA;
  volatile uint32_t DIEP6_TXFSTS;
  volatile uint32_t RESERVED_1DC;
  volatile uint32_t DIEP7_CTL;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t DIEP7_INT;
  volatile uint32_t RESERVED_1EC;
  volatile uint32_t DIEP7_TSIZ;
  volatile uint32_t DIEP7_DMA;
  volatile uint32_t DIEP7_TXFSTS;
  volatile uint32_t RESERVED_1FC;
  volatile uint32_t DIEP8_CTL;
  volatile uint32_t RESERVED_204;
  volatile uint32_t DIEP8_INT;
  volatile uint32_t RESERVED_20C;
  volatile uint32_t DIEP8_TSIZ;
  volatile uint32_t DIEP8_DMA;
  volatile uint32_t DIEP8_TXFSTS;
  volatile uint32_t RESERVED_21C[57];
  volatile uint32_t DOEP0_CTL;
  volatile uint32_t RESERVED_304;
  volatile uint32_t DOEP0_INT;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t DOEP0_TSIZ;
  volatile uint32_t DOEP0_DMA;
  volatile uint32_t RESERVED_318[2];
  volatile uint32_t DOEP1_CTL;
  volatile uint32_t RESERVED_324;
  volatile uint32_t DOEP1_INT;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t DOEP1_TSIZ;
  volatile uint32_t DOEP1_DMA;
  volatile uint32_t RESERVED_338[2];
  volatile uint32_t DOEP2_CTL;
  volatile uint32_t RESERVED_344;
  volatile uint32_t DOEP2_INT;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t DOEP2_TSIZ;
  volatile uint32_t DOEP2_DMA;
  volatile uint32_t RESERVED_358[2];
  volatile uint32_t DOEP3_CTL;
  volatile uint32_t RESERVED_364;
  volatile uint32_t DOEP3_INT;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t DOEP3_TSIZ;
  volatile uint32_t DOEP3_DMA;
  volatile uint32_t RESERVED_378[2];
  volatile uint32_t DOEP4_CTL;
  volatile uint32_t RESERVED_384;
  volatile uint32_t DOEP4_INT;
  volatile uint32_t RESERVED_38C;
  volatile uint32_t DOEP4_TSIZ;
  volatile uint32_t DOEP4_DMA;
  volatile uint32_t RESERVED_398[2];
  volatile uint32_t DOEP5_CTL;
  volatile uint32_t RESERVED_3A4;
  volatile uint32_t DOEP5_INT;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t DOEP5_TSIZ;
  volatile uint32_t DOEP5_DMA;
  volatile uint32_t RESERVED_3B8[2];
  volatile uint32_t DOEP6_CTL;
  volatile uint32_t RESERVED_3C4;
  volatile uint32_t DOEP6_INT;
  volatile uint32_t RESERVED_3CC;
  volatile uint32_t DOEP6_TSIZ;
  volatile uint32_t DOEP6_DMA;
  volatile uint32_t RESERVED_3D8[2];
  volatile uint32_t DOEP7_CTL;
  volatile uint32_t RESERVED_3E4;
  volatile uint32_t DOEP7_INT;
  volatile uint32_t RESERVED_3EC;
  volatile uint32_t DOEP7_TSIZ;
  volatile uint32_t DOEP7_DMA;
  volatile uint32_t RESERVED_3F8[2];
  volatile uint32_t DOEP8_CTL;
  volatile uint32_t RESERVED_404;
  volatile uint32_t DOEP8_INT;
  volatile uint32_t RESERVED_40C;
  volatile uint32_t DOEP8_TSIZ;
  volatile uint32_t DOEP8_DMA;
} zl_otg1_hs_device_t;

#define ZL_OTG1_HS_DEVICE ((zl_otg1_hs_device_t *)0x40040800u)
#define ZL_OTG2_HS_DEVICE ((zl_otg1_hs_device_t *)0x40080800u)
typedef struct {
  volatile uint32_t PCGCR;
} zl_otg1_hs_pwrclk_t;

#define ZL_OTG1_HS_PWRCLK ((zl_otg1_hs_pwrclk_t *)0x40040E00u)
#define ZL_OTG2_HS_PWRCLK ((zl_otg1_hs_pwrclk_t *)0x40080E00u)
typedef struct {
  volatile uint32_t DMAMR;
  volatile uint32_t DMASBMR;
  volatile uint32_t DMAISR;
  volatile uint32_t DMADSR;
  volatile uint32_t RESERVED_10[60];
  volatile uint32_t DMACCR;
  volatile uint32_t DMACTxCR;
  volatile uint32_t DMACRxCR;
  volatile uint32_t RESERVED_10C[2];
  volatile uint32_t DMACTxDLAR;
  volatile uint32_t RESERVED_118;
  volatile uint32_t DMACRxDLAR;
  volatile uint32_t DMACTxDTPR;
  volatile uint32_t RESERVED_124;
  volatile uint32_t DMACRxDTPR;
  volatile uint32_t DMACTxRLR;
  volatile uint32_t DMACRxRLR;
  volatile uint32_t DMACIER;
  volatile uint32_t DMACRxIWTR;
  volatile uint32_t RESERVED_13C[2];
  volatile uint32_t DMACCATxDR;
  volatile uint32_t RESERVED_148;
  volatile uint32_t DMACCARxDR;
  volatile uint32_t RESERVED_150;
  volatile uint32_t DMACCATxBR;
  volatile uint32_t RESERVED_158;
  volatile uint32_t DMACCARxBR;
  volatile uint32_t DMACSR;
  volatile uint32_t RESERVED_164[2];
  volatile uint32_t DMACMFCR;
} zl_ethernet_dma_t;

#define ZL_Ethernet_DMA ((zl_ethernet_dma_t *)0x40029000u)
typedef struct {
  volatile uint32_t MTLOMR;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t MTLISR;
  volatile uint32_t RESERVED_24[55];
  volatile uint32_t MTLTxQOMR;
  volatile uint32_t MTLTxQUR;
  volatile uint32_t MTLTxQDR;
  volatile uint32_t RESERVED_10C[8];
  volatile uint32_t MTLQICSR;
  volatile uint32_t MTLRxQOMR;
  volatile uint32_t MTLRxQMPOCR;
  volatile uint32_t MTLRxQDR;
} zl_ethernet_mtl_t;

#define ZL_Ethernet_MTL ((zl_ethernet_mtl_t *)0x40028C00u)
typedef struct {
  volatile uint32_t MACCR;
  volatile uint32_t MACECR;
  volatile uint32_t MACPFR;
  volatile uint32_t MACWTR;
  volatile uint32_t MACHT0R;
  volatile uint32_t MACHT1R;
  volatile uint32_t RESERVED_18[14];
  volatile uint32_t MACVTR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t MACVHTR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t MACVIR;
  volatile uint32_t MACIVIR;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t MACQTxFCR;
  volatile uint32_t RESERVED_74[7];
  volatile uint32_t MACRxFCR;
  volatile uint32_t RESERVED_94[7];
  volatile uint32_t MACISR;
  volatile uint32_t MACIER;
  volatile uint32_t MACRxTxSR;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t MACPCSR;
  volatile uint32_t MACRWKPFR;
  volatile uint32_t RESERVED_C8[2];
  volatile uint32_t MACLCSR;
  volatile uint32_t MACLTCR;
  volatile uint32_t MACLETR;
  volatile uint32_t MAC1USTCR;
  volatile uint32_t RESERVED_E0[12];
  volatile uint32_t MACVR;
  volatile uint32_t MACDR;
  volatile uint32_t RESERVED_118[2];
  volatile uint32_t MACHWF1R;
  volatile uint32_t MACHWF2R;
  volatile uint32_t RESERVED_128[54];
  volatile uint32_t MACMDIOAR;
  volatile uint32_t MACMDIODR;
  volatile uint32_t RESERVED_208[62];
  volatile uint32_t MACA0HR;
  volatile uint32_t MACA0LR;
  volatile uint32_t MACA1HR;
  volatile uint32_t MACA1LR;
  volatile uint32_t MACA2HR;
  volatile uint32_t MACA2LR;
  volatile uint32_t MACA3HR;
  volatile uint32_t MACA3LR;
  volatile uint32_t RESERVED_320[248];
  volatile uint32_t MMC_CONTROL;
  volatile uint32_t MMC_RX_INTERRUPT;
  volatile uint32_t MMC_TX_INTERRUPT;
  volatile uint32_t MMC_RX_INTERRUPT_MASK;
  volatile uint32_t MMC_TX_INTERRUPT_MASK;
  volatile uint32_t RESERVED_714[14];
  volatile uint32_t TX_SINGLE_COLLISION_GOOD_PACKETS;
  volatile uint32_t TX_MULTIPLE_COLLISION_GOOD_PACKETS;
  volatile uint32_t RESERVED_754[5];
  volatile uint32_t TX_PACKET_COUNT_GOOD;
  volatile uint32_t RESERVED_76C[10];
  volatile uint32_t RX_CRC_ERROR_PACKETS;
  volatile uint32_t RX_ALIGNMENT_ERROR_PACKETS;
  volatile uint32_t RESERVED_79C[10];
  volatile uint32_t RX_UNICAST_PACKETS_GOOD;
  volatile uint32_t RESERVED_7C8[9];
  volatile uint32_t TX_LPI_USEC_CNTR;
  volatile uint32_t TX_LPI_TRAN_CNTR;
  volatile uint32_t RX_LPI_USEC_CNTR;
  volatile uint32_t RX_LPI_TRAN_CNTR;
  volatile uint32_t RESERVED_7FC[65];
  volatile uint32_t MACL3L4C0R;
  volatile uint32_t MACL4A0R;
  volatile uint32_t RESERVED_908[2];
  volatile uint32_t MACL3A00R;
  volatile uint32_t MACL3A10R;
  volatile uint32_t MACL3A20;
  volatile uint32_t MACL3A30;
  volatile uint32_t RESERVED_920[4];
  volatile uint32_t MACL3L4C1R;
  volatile uint32_t MACL4A1R;
  volatile uint32_t RESERVED_938[2];
  volatile uint32_t MACL3A01R;
  volatile uint32_t MACL3A11R;
  volatile uint32_t MACL3A21R;
  volatile uint32_t MACL3A31R;
  volatile uint32_t RESERVED_950[100];
  volatile uint32_t MACARPAR;
  volatile uint32_t RESERVED_AE4[7];
  volatile uint32_t MACTSCR;
  volatile uint32_t MACSSIR;
  volatile uint32_t MACSTSR;
  volatile uint32_t MACSTNR;
  volatile uint32_t MACSTSUR;
  volatile uint32_t MACSTNUR;
  volatile uint32_t MACTSAR;
  volatile uint32_t RESERVED_B1C;
  volatile uint32_t MACTSSR;
  volatile uint32_t RESERVED_B24[3];
  volatile uint32_t MACTxTSSNR;
  volatile uint32_t MACTxTSSSR;
  volatile uint32_t RESERVED_B38[2];
  volatile uint32_t MACACR;
  volatile uint32_t RESERVED_B44;
  volatile uint32_t MACATSNR;
  volatile uint32_t MACATSSR;
  volatile uint32_t MACTSIACR;
  volatile uint32_t MACTSEACR;
  volatile uint32_t MACTSICNR;
  volatile uint32_t MACTSECNR;
  volatile uint32_t RESERVED_B60[4];
  volatile uint32_t MACPPSCR;
  volatile uint32_t RESERVED_B74[3];
  volatile uint32_t MACPPSTTSR;
  volatile uint32_t MACPPSTTNR;
  volatile uint32_t MACPPSIR;
  volatile uint32_t MACPPSWR;
  volatile uint32_t RESERVED_B90[12];
  volatile uint32_t MACPOCR;
  volatile uint32_t MACSPI0R;
  volatile uint32_t MACSPI1R;
  volatile uint32_t MACSPI2R;
  volatile uint32_t MACLMIR;
} zl_ethernet_mac_t;

#define ZL_Ethernet_MAC ((zl_ethernet_mac_t *)0x40028000u)
typedef struct {
  volatile uint32_t LISR;
  volatile uint32_t HISR;
  volatile uint32_t LIFCR;
  volatile uint32_t HIFCR;
  volatile uint32_t ST0_CR;
  volatile uint32_t ST0_NDTR;
  volatile uint32_t ST0_PAR;
  volatile uint32_t ST0_M0AR;
  volatile uint32_t ST0_M1AR;
  volatile uint32_t ST0_FCR;
  volatile uint32_t ST1_CR;
  volatile uint32_t ST1_NDTR;
  volatile uint32_t ST1_PAR;
  volatile uint32_t ST1_M0AR;
  volatile uint32_t ST1_M1AR;
  volatile uint32_t ST1_FCR;
  volatile uint32_t ST2_CR;
  volatile uint32_t ST2_NDTR;
  volatile uint32_t ST2_PAR;
  volatile uint32_t ST2_M0AR;
  volatile uint32_t ST2_M1AR;
  volatile uint32_t ST2_FCR;
  volatile uint32_t ST3_CR;
  volatile uint32_t ST3_NDTR;
  volatile uint32_t ST3_PAR;
  volatile uint32_t ST3_M0AR;
  volatile uint32_t ST3_M1AR;
  volatile uint32_t ST3_FCR;
  volatile uint32_t ST4_CR;
  volatile uint32_t ST4_NDTR;
  volatile uint32_t ST4_PAR;
  volatile uint32_t ST4_M0AR;
  volatile uint32_t ST4_M1AR;
  volatile uint32_t ST4_FCR;
  volatile uint32_t ST5_CR;
  volatile uint32_t ST5_NDTR;
  volatile uint32_t ST5_PAR;
  volatile uint32_t ST5_M0AR;
  volatile uint32_t ST5_M1AR;
  volatile uint32_t ST5_FCR;
  volatile uint32_t ST6_CR;
  volatile uint32_t ST6_NDTR;
  volatile uint32_t ST6_PAR;
  volatile uint32_t ST6_M0AR;
  volatile uint32_t ST6_M1AR;
  volatile uint32_t ST6_FCR;
  volatile uint32_t ST7_CR;
  volatile uint32_t ST7_NDTR;
  volatile uint32_t ST7_PAR;
  volatile uint32_t ST7_M0AR;
  volatile uint32_t ST7_M1AR;
  volatile uint32_t ST7_FCR;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
#define ZL_DMA2 ((zl_dma1_t *)0x40020400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t DIER;
  volatile uint32_t CNTR;
  volatile uint32_t PERR;
  volatile uint32_t REPR;
  volatile uint32_t CMP1R;
  volatile uint32_t RESERVED_20;
  volatile uint32_t CMP2R;
  volatile uint32_t CMP3R;
  volatile uint32_t CMP4R;
} zl_hrtim_master_t;

#define ZL_HRTIM_Master ((zl_hrtim_master_t *)0x40017400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t DIER;
  volatile uint32_t CNTR;
  volatile uint32_t PERR;
  volatile uint32_t REPR;
  volatile uint32_t CMP1R;
  volatile uint32_t CMP1CR;
  volatile uint32_t CMP2R;
  volatile uint32_t CMP3R;
  volatile uint32_t CMP4R;
  volatile uint32_t CPT1R;
  volatile uint32_t CPT2R;
  volatile uint32_t DTR;
  volatile uint32_t SET1R;
  volatile uint32_t RST1R;
  volatile uint32_t SET2R;
  volatile uint32_t RST2R;
  volatile uint32_t EEFR1;
  volatile uint32_t EEFR2;
  volatile uint32_t RSTR;
  volatile uint32_t CHPR;
  volatile uint32_t CPT1CR;
  volatile uint32_t CPT2CR;
  volatile uint32_t OUTR;
  volatile uint32_t FLTR;
} zl_hrtim_tima_t;

#define ZL_HRTIM_TIMA ((zl_hrtim_tima_t *)0x40017480u)
#define ZL_HRTIM_TIMB ((zl_hrtim_tima_t *)0x40017500u)
#define ZL_HRTIM_TIMC ((zl_hrtim_tima_t *)0x40017580u)
#define ZL_HRTIM_TIMD ((zl_hrtim_tima_t *)0x40017600u)
#define ZL_HRTIM_TIME ((zl_hrtim_tima_t *)0x40017680u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
  volatile uint32_t OENR;
  volatile uint32_t ODISR;
  volatile uint32_t ODSR;
  volatile uint32_t BMCR;
  volatile uint32_t BMTRGR;
  volatile uint32_t BMCMPR;
  volatile uint32_t BMPER;
  volatile uint32_t EECR1;
  volatile uint32_t EECR2;
  volatile uint32_t EECR3;
  volatile uint32_t ADC1R;
  volatile uint32_t ADC2R;
  volatile uint32_t ADC3R;
  volatile uint32_t ADC4R;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t FLTINR1;
  volatile uint32_t FLTINR2;
  volatile uint32_t BDMUPR;
  volatile uint32_t BDTAUPR;
  volatile uint32_t BDTBUPR;
  volatile uint32_t BDTCUPR;
  volatile uint32_t BDTDUPR;
  volatile uint32_t BDTEUPR;
  volatile uint32_t BDMADR;
} zl_hrtim_common_t;

#define ZL_HRTIM_Common ((zl_hrtim_common_t *)0x40017780u)
typedef struct {
  volatile uint32_t CH0_CFGR1;
  volatile uint32_t CH0_CFGR2;
  volatile uint32_t CH0_AWSCDR;
  volatile uint32_t CH0_WDATR;
  volatile uint32_t CH0_DATINR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t CH1_CFGR1;
  volatile uint32_t CH1_CFGR2;
  volatile uint32_t CH1_AWSCDR;
  volatile uint32_t CH1_WDATR;
  volatile uint32_t CH1_DATINR;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CH2_CFGR1;
  volatile uint32_t CH2_CFGR2;
  volatile uint32_t CH2_AWSCDR;
  volatile uint32_t CH2_WDATR;
  volatile uint32_t CH2_DATINR;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t CH3_CFGR1;
  volatile uint32_t CH3_CFGR2;
  volatile uint32_t CH3_AWSCDR;
  volatile uint32_t CH3_WDATR;
  volatile uint32_t CH3_DATINR;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t CH4_CFGR1;
  volatile uint32_t CH4_CFGR2;
  volatile uint32_t CH4_AWSCDR;
  volatile uint32_t CH4_WDATR;
  volatile uint32_t CH4_DATINR;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t CH5_CFGR1;
  volatile uint32_t CH5_CFGR2;
  volatile uint32_t CH5_AWSCDR;
  volatile uint32_t CH5_WDATR;
  volatile uint32_t CH5_DATINR;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t CH6_CFGR1;
  volatile uint32_t CH6_CFGR2;
  volatile uint32_t CH6_AWSCDR;
  volatile uint32_t CH6_WDATR;
  volatile uint32_t CH6_DATINR;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t CH7_CFGR1;
  volatile uint32_t CH7_CFGR2;
  volatile uint32_t CH7_AWSCDR;
  volatile uint32_t CH7_WDATR;
  volatile uint32_t CH7_DATINR;
  volatile uint32_t RESERVED_F4[3];
  volatile uint32_t FLT0_CR1;
  volatile uint32_t FLT0_CR2;
  volatile uint32_t FLT0_ISR;
  volatile uint32_t FLT0_ICR;
  volatile uint32_t FLT0_JCHGR;
  volatile uint32_t FLT0_FCR;
  volatile uint32_t FLT0_JDATAR;
  volatile uint32_t FLT0_RDATAR;
  volatile uint32_t FLT0_AWHTR;
  volatile uint32_t FLT0_AWLTR;
  volatile uint32_t FLT0_AWSR;
  volatile uint32_t FLT0_AWCFR;
  volatile uint32_t FLT0_EXMAX;
  volatile uint32_t FLT0_EXMIN;
  volatile uint32_t FLT0_CNVTIMR;
  volatile uint32_t RESERVED_13C[17];
  volatile uint32_t FLT1_CR1;
  volatile uint32_t FLT1_CR2;
  volatile uint32_t FLT1_ISR;
  volatile uint32_t FLT1_ICR;
  volatile uint32_t FLT1_JCHGR;
  volatile uint32_t FLT1_FCR;
  volatile uint32_t FLT1_JDATAR;
  volatile uint32_t FLT1_RDATAR;
  volatile uint32_t FLT1_AWHTR;
  volatile uint32_t FLT1_AWLTR;
  volatile uint32_t FLT1_AWSR;
  volatile uint32_t FLT1_AWCFR;
  volatile uint32_t FLT1_EXMAX;
  volatile uint32_t FLT1_EXMIN;
  volatile uint32_t FLT1_CNVTIMR;
  volatile uint32_t RESERVED_1BC[17];
  volatile uint32_t FLT2_CR1;
  volatile uint32_t FLT2_CR2;
  volatile uint32_t FLT2_ISR;
  volatile uint32_t FLT2_ICR;
  volatile uint32_t FLT2_JCHGR;
  volatile uint32_t FLT2_FCR;
  volatile uint32_t FLT2_JDATAR;
  volatile uint32_t FLT2_RDATAR;
  volatile uint32_t FLT2_AWHTR;
  volatile uint32_t FLT2_AWLTR;
  volatile uint32_t FLT2_AWSR;
  volatile uint32_t FLT2_AWCFR;
  volatile uint32_t FLT2_EXMAX;
  volatile uint32_t FLT2_EXMIN;
  volatile uint32_t FLT2_CNVTIMR;
  volatile uint32_t RESERVED_23C[17];
  volatile uint32_t FLT3_CR1;
  volatile uint32_t FLT3_CR2;
  volatile uint32_t FLT3_ISR;
  volatile uint32_t FLT3_ICR;
  volatile uint32_t FLT3_JCHGR;
  volatile uint32_t FLT3_FCR;
  volatile uint32_t FLT3_JDATAR;
  volatile uint32_t FLT3_RDATAR;
  volatile uint32_t FLT3_AWHTR;
  volatile uint32_t FLT3_AWLTR;
  volatile uint32_t FLT3_AWSR;
  volatile uint32_t FLT3_AWCFR;
  volatile uint32_t FLT3_EXMAX;
  volatile uint32_t FLT3_EXMIN;
  volatile uint32_t FLT3_CNVTIMR;
} zl_dfsdm_t;

#define ZL_DFSDM ((zl_dfsdm_t *)0x40017000u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t RESERVED_8;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t EGR;
  union {
    volatile uint32_t CCMR1_Output;
    volatile uint32_t CCMR1_Input;
  };
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ARR;
  volatile uint32_t RCR;
  volatile uint32_t CCR1;
  volatile uint32_t RESERVED_38[3];
  volatile uint32_t BDTR;
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t TIM16_AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TIM16_TISEL;
} zl_tim16_t;

/* TIM16：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM16 ((zl_tim16_t *)0x40014400u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t RESERVED_8;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t EGR;
  union {
    volatile uint32_t CCMR1_Output;
    volatile uint32_t CCMR1_Input;
  };
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ARR;
  volatile uint32_t RCR;
  volatile uint32_t CCR1;
  volatile uint32_t RESERVED_38[3];
  volatile uint32_t BDTR;
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t TIM17_AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TIM17_TISEL;
} zl_tim17_t;

/* TIM17：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM17 ((zl_tim17_t *)0x40014800u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SMCR;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t EGR;
  union {
    volatile uint32_t CCMR1_Output;
    volatile uint32_t CCMR1_Input;
  };
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ARR;
  volatile uint32_t RCR;
  volatile uint32_t CCR1;
  volatile uint32_t CCR2;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t BDTR;
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TISEL;
} zl_tim15_t;

/* TIM15：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM15 ((zl_tim15_t *)0x40014000u)
#define ZL_USART1 ((zl_lpuart1_t *)0x40011000u)
#define ZL_USART2 ((zl_lpuart1_t *)0x40004400u)
#define ZL_USART3 ((zl_lpuart1_t *)0x40004800u)
#define ZL_UART4 ((zl_lpuart1_t *)0x40004C00u)
#define ZL_UART5 ((zl_lpuart1_t *)0x40005000u)
#define ZL_USART6 ((zl_lpuart1_t *)0x40011400u)
#define ZL_UART7 ((zl_lpuart1_t *)0x40007800u)
#define ZL_UART8 ((zl_lpuart1_t *)0x40007C00u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SMCR;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t EGR;
  union {
    volatile uint32_t CCMR1_Output;
    volatile uint32_t CCMR1_Input;
  };
  union {
    volatile uint32_t CCMR2_Output;
    volatile uint32_t CCMR2_Input;
  };
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ARR;
  volatile uint32_t RCR;
  volatile uint32_t CCR1;
  volatile uint32_t CCR2;
  volatile uint32_t CCR3;
  volatile uint32_t CCR4;
  volatile uint32_t BDTR;
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
  volatile uint32_t RESERVED_50;
  volatile uint32_t CCMR3_Output;
  volatile uint32_t CCR5;
  volatile uint32_t CCR6;
  volatile uint32_t AF1;
  volatile uint32_t AF2;
  volatile uint32_t TISEL;
} zl_tim1_t;

/* TIM1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM1 ((zl_tim1_t *)0x40010000u)
#define ZL_TIM8 ((zl_tim1_t *)0x40010400u)
typedef struct {
  volatile uint32_t CREL;
  volatile uint32_t ENDN;
  volatile uint32_t RESERVED_8;
  volatile uint32_t DBTP;
  volatile uint32_t TEST;
  volatile uint32_t RWD;
  volatile uint32_t CCCR;
  volatile uint32_t NBTP;
  volatile uint32_t TSCC;
  volatile uint32_t TSCV;
  volatile uint32_t TOCC;
  volatile uint32_t TOCV;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t ECR;
  volatile uint32_t PSR;
  volatile uint32_t TDCR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t IR;
  volatile uint32_t IE;
  volatile uint32_t ILS;
  volatile uint32_t ILE;
  volatile uint32_t RESERVED_60[8];
  volatile uint32_t GFC;
  volatile uint32_t SIDFC;
  volatile uint32_t XIDFC;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t XIDAM;
  volatile uint32_t HPMS;
  volatile uint32_t NDAT1;
  volatile uint32_t NDAT2;
  volatile uint32_t RXF0C;
  volatile uint32_t RXF0S;
  volatile uint32_t RXF0A;
  volatile uint32_t RXBC;
  volatile uint32_t RXF1C;
  volatile uint32_t RXF1S;
  volatile uint32_t RXF1A;
  volatile uint32_t RXESC;
  volatile uint32_t TXBC;
  volatile uint32_t TXFQS;
  volatile uint32_t TXESC;
  volatile uint32_t TXBRP;
  volatile uint32_t TXBAR;
  volatile uint32_t TXBCR;
  volatile uint32_t TXBTO;
  volatile uint32_t TXBCF;
  volatile uint32_t TXBTIE;
  volatile uint32_t TXBCIE;
  volatile uint32_t RESERVED_E8[2];
  volatile uint32_t TXEFC;
  volatile uint32_t TXEFS;
  volatile uint32_t TXEFA;
  volatile uint32_t RESERVED_FC;
  volatile uint32_t TTTMC;
  volatile uint32_t TTRMC;
  volatile uint32_t TTOCF;
  volatile uint32_t TTMLM;
  volatile uint32_t TURCF;
  volatile uint32_t TTOCN;
  volatile uint32_t TTGTP;
  volatile uint32_t TTTMK;
  volatile uint32_t TTIR;
  volatile uint32_t TTIE;
  volatile uint32_t TTILS;
  volatile uint32_t TTOST;
  volatile uint32_t TURNA;
  volatile uint32_t TTLGT;
  volatile uint32_t TTCTC;
  volatile uint32_t TTCPT;
  volatile uint32_t TTCSM;
  volatile uint32_t RESERVED_144[111];
  volatile uint32_t TTTS;
} zl_fdcan1_t;

#define ZL_FDCAN1 ((zl_fdcan1_t *)0x4000A000u)
#define ZL_FDCAN2 ((zl_fdcan1_t *)0x4000A400u)
typedef struct {
  volatile uint32_t CREL;
  volatile uint32_t CCFG;
  volatile uint32_t CSTAT;
  volatile uint32_t CWD;
  volatile uint32_t IR;
  volatile uint32_t IE;
} zl_can_ccu_t;

#define ZL_CAN_CCU ((zl_can_ccu_t *)0x4000A800u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t WRFR;
  volatile uint32_t CWRFR;
  volatile uint32_t RDFR;
  volatile uint32_t CRDFR;
  volatile uint32_t SR;
  volatile uint32_t CLRFR;
  volatile uint32_t DINR0;
  volatile uint32_t DINR1;
  volatile uint32_t DINR2;
  volatile uint32_t DINR3;
  volatile uint32_t DINR4;
  volatile uint32_t DINR5;
  volatile uint32_t DINR6;
  volatile uint32_t DINR7;
  volatile uint32_t DINR8;
  volatile uint32_t DINR9;
  volatile uint32_t DINR10;
  volatile uint32_t DINR11;
  volatile uint32_t DINR12;
  volatile uint32_t DINR13;
  volatile uint32_t DINR14;
  volatile uint32_t DINR15;
  volatile uint32_t DINR16;
  volatile uint32_t DINR17;
  volatile uint32_t DINR18;
  volatile uint32_t DINR19;
  volatile uint32_t DINR20;
  volatile uint32_t DINR21;
  volatile uint32_t DINR22;
  volatile uint32_t DINR23;
  volatile uint32_t DINR24;
  volatile uint32_t DINR25;
  volatile uint32_t DINR26;
  volatile uint32_t DINR27;
  volatile uint32_t DINR28;
  volatile uint32_t DINR29;
  volatile uint32_t DINR30;
  volatile uint32_t DINR31;
  volatile uint32_t DOUTR0;
  volatile uint32_t DOUTR1;
  volatile uint32_t DOUTR2;
  volatile uint32_t DOUTR3;
  volatile uint32_t DOUTR4;
  volatile uint32_t DOUTR5;
  volatile uint32_t DOUTR6;
  volatile uint32_t DOUTR7;
  volatile uint32_t DOUTR8;
  volatile uint32_t DOUTR9;
  volatile uint32_t DOUTR10;
  volatile uint32_t DOUTR11;
  volatile uint32_t DOUTR12;
  volatile uint32_t DOUTR13;
  volatile uint32_t DOUTR14;
  volatile uint32_t DOUTR15;
  volatile uint32_t DOUTR16;
  volatile uint32_t DOUTR17;
  volatile uint32_t DOUTR18;
  volatile uint32_t DOUTR19;
  volatile uint32_t DOUTR20;
  volatile uint32_t DOUTR21;
  volatile uint32_t DOUTR22;
  volatile uint32_t DOUTR23;
  volatile uint32_t DOUTR24;
  volatile uint32_t DOUTR25;
  volatile uint32_t DOUTR26;
  volatile uint32_t DOUTR27;
  volatile uint32_t DOUTR28;
  volatile uint32_t DOUTR29;
  volatile uint32_t DOUTR30;
  volatile uint32_t DOUTR31;
} zl_mdios_t;

#define ZL_MDIOS ((zl_mdios_t *)0x40009400u)
typedef struct {
  volatile uint32_t OPAMP1_CSR;
  volatile uint32_t OPAMP1_OTR;
  volatile uint32_t OPAMP1_HSOTR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OPAMP2_CSR;
  volatile uint32_t OPAMP2_OTR;
  volatile uint32_t OPAMP2_HSOTR;
} zl_opamp_t;

#define ZL_OPAMP ((zl_opamp_t *)0x40009000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t BRR;
  volatile uint32_t RESERVED_8;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
  volatile uint32_t RFL;
  volatile uint32_t TDR;
  volatile uint32_t RDR;
  volatile uint32_t OR;
} zl_swpmi_t;

#define ZL_SWPMI ((zl_swpmi_t *)0x40008800u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SMCR;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t EGR;
  union {
    volatile uint32_t CCMR1_Output;
    volatile uint32_t CCMR1_Input;
  };
  union {
    volatile uint32_t CCMR2_Output;
    volatile uint32_t CCMR2_Input;
  };
  volatile uint32_t CCER;
  union {
    volatile uint32_t CNT;
    volatile uint32_t CNT32;
  };
  volatile uint32_t PSC;
  volatile uint32_t ARR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CCR1;
  volatile uint32_t CCR2;
  volatile uint32_t CCR3;
  volatile uint32_t CCR4;
  volatile uint32_t RESERVED_44;
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TISEL;
} zl_tim2_t;

#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SMCR;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t EGR;
  union {
    volatile uint32_t CCMR1_Output;
    volatile uint32_t CCMR1_Input;
  };
  union {
    volatile uint32_t CCMR2_Output;
    volatile uint32_t CCMR2_Input;
  };
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ARR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CCR1;
  volatile uint32_t CCR2;
  volatile uint32_t CCR3;
  volatile uint32_t CCR4;
  volatile uint32_t RESERVED_44;
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TISEL;
} zl_tim3_t;

/* TIM3：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM3 ((zl_tim3_t *)0x40000400u)
#define ZL_TIM4 ((zl_tim3_t *)0x40000800u)
#define ZL_TIM5 ((zl_tim2_t *)0x40000C00u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SMCR;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t EGR;
  union {
    volatile uint32_t CCMR1_Output;
    volatile uint32_t CCMR1_Input;
  };
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ARR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CCR1;
  volatile uint32_t CCR2;
  volatile uint32_t RESERVED_3C[11];
  volatile uint32_t TISEL;
} zl_tim12_t;

/* TIM12：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM12 ((zl_tim12_t *)0x40001800u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t RESERVED_4[2];
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t EGR;
  union {
    volatile uint32_t CCMR1_Output;
    volatile uint32_t CCMR1_Input;
  };
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ARR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CCR1;
  volatile uint32_t RESERVED_38[12];
  volatile uint32_t TISEL;
} zl_tim13_t;

/* TIM13：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM13 ((zl_tim13_t *)0x40001C00u)
#define ZL_TIM14 ((zl_tim13_t *)0x40002000u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t RESERVED_8;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t EGR;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ARR;
} zl_tim6_t;

/* TIM6：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM6 ((zl_tim6_t *)0x40001000u)
#define ZL_TIM7 ((zl_tim6_t *)0x40001400u)
typedef struct {
  volatile uint32_t IDC;
  volatile uint32_t CR;
  volatile uint32_t RESERVED_8[11];
  volatile uint32_t APB3FZ1;
  volatile uint32_t RESERVED_38;
  volatile uint32_t APB1LFZ1;
  volatile uint32_t RESERVED_40[3];
  volatile uint32_t APB2FZ1;
  volatile uint32_t RESERVED_50;
  volatile uint32_t APB4FZ1;
} zl_dbgmcu_t;

#define ZL_DBGMCU ((zl_dbgmcu_t *)0x5C001000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x58020400u)

#define ZL_RCC_AHB3EN_MDMA (1u << 0)
#define ZL_RCC_AHB3EN_DMA2D (1u << 4)
#define ZL_RCC_AHB3EN_JPGDEC (1u << 5)
#define ZL_RCC_AHB3EN_FMC (1u << 12)
#define ZL_RCC_AHB3EN_QSPI (1u << 14)
#define ZL_RCC_AHB3EN_SDMMC1 (1u << 16)
#define ZL_RCC_AHB1EN_DMA1 (1u << 0)
#define ZL_RCC_AHB1EN_DMA2 (1u << 1)
#define ZL_RCC_AHB1EN_ADC12 (1u << 5)
#define ZL_RCC_AHB1EN_ETH1MAC (1u << 15)
#define ZL_RCC_AHB1EN_ETH1TX (1u << 16)
#define ZL_RCC_AHB1EN_ETH1RX (1u << 17)
#define ZL_RCC_AHB1EN_USB1OTGHS (1u << 25)
#define ZL_RCC_AHB1EN_USB1OTGULPI (1u << 26)
#define ZL_RCC_AHB1EN_USB2OTGHS (1u << 27)
#define ZL_RCC_AHB1EN_USB2OTGHSULPI (1u << 28)
#define ZL_RCC_AHB2EN_DCMI (1u << 0)
#define ZL_RCC_AHB2EN_CRYPT (1u << 4)
#define ZL_RCC_AHB2EN_HASH (1u << 5)
#define ZL_RCC_AHB2EN_RNG (1u << 6)
#define ZL_RCC_AHB2EN_SDMMC2 (1u << 9)
#define ZL_RCC_AHB2EN_SRAM1 (1u << 29)
#define ZL_RCC_AHB2EN_SRAM2 (1u << 30)
#define ZL_RCC_AHB2EN_SRAM3 (1u << 31)
#define ZL_RCC_AHB4EN_GPIOA (1u << 0)
#define ZL_RCC_AHB4EN_GPIOB (1u << 1)
#define ZL_RCC_AHB4EN_GPIOC (1u << 2)
#define ZL_RCC_AHB4EN_GPIOD (1u << 3)
#define ZL_RCC_AHB4EN_GPIOE (1u << 4)
#define ZL_RCC_AHB4EN_GPIOF (1u << 5)
#define ZL_RCC_AHB4EN_GPIOG (1u << 6)
#define ZL_RCC_AHB4EN_GPIOH (1u << 7)
#define ZL_RCC_AHB4EN_GPIOI (1u << 8)
#define ZL_RCC_AHB4EN_GPIOJ (1u << 9)
#define ZL_RCC_AHB4EN_GPIOK (1u << 10)
#define ZL_RCC_AHB4EN_CRC (1u << 19)
#define ZL_RCC_AHB4EN_BDMA (1u << 21)
#define ZL_RCC_AHB4EN_ADC3 (1u << 24)
#define ZL_RCC_AHB4EN_HSEM (1u << 25)
#define ZL_RCC_AHB4EN_BKPRAM (1u << 28)
#define ZL_RCC_APB3EN_LTDC (1u << 3)
#define ZL_RCC_APB3EN_WWDG1 (1u << 6)
#define ZL_RCC_APB1LEN_TIM2 (1u << 0)
#define ZL_RCC_APB1LEN_TIM3 (1u << 1)
#define ZL_RCC_APB1LEN_TIM4 (1u << 2)
#define ZL_RCC_APB1LEN_TIM5 (1u << 3)
#define ZL_RCC_APB1LEN_TIM6 (1u << 4)
#define ZL_RCC_APB1LEN_TIM7 (1u << 5)
#define ZL_RCC_APB1LEN_TIM12 (1u << 6)
#define ZL_RCC_APB1LEN_TIM13 (1u << 7)
#define ZL_RCC_APB1LEN_TIM14 (1u << 8)
#define ZL_RCC_APB1LEN_LPTIM1 (1u << 9)
#define ZL_RCC_APB1LEN_SPI2 (1u << 14)
#define ZL_RCC_APB1LEN_SPI3 (1u << 15)
#define ZL_RCC_APB1LEN_SPDIFRX (1u << 16)
#define ZL_RCC_APB1LEN_USART2 (1u << 17)
#define ZL_RCC_APB1LEN_USART3 (1u << 18)
#define ZL_RCC_APB1LEN_UART4 (1u << 19)
#define ZL_RCC_APB1LEN_UART5 (1u << 20)
#define ZL_RCC_APB1LEN_I2C1 (1u << 21)
#define ZL_RCC_APB1LEN_I2C2 (1u << 22)
#define ZL_RCC_APB1LEN_I2C3 (1u << 23)
#define ZL_RCC_APB1LEN_CEC (1u << 27)
#define ZL_RCC_APB1LEN_DAC12 (1u << 29)
#define ZL_RCC_APB1LEN_UART7 (1u << 30)
#define ZL_RCC_APB1LEN_UART8 (1u << 31)
#define ZL_RCC_APB1HEN_CRS (1u << 1)
#define ZL_RCC_APB1HEN_SWP (1u << 2)
#define ZL_RCC_APB1HEN_OPAMP (1u << 4)
#define ZL_RCC_APB1HEN_MDIOS (1u << 5)
#define ZL_RCC_APB1HEN_FDCAN (1u << 8)
#define ZL_RCC_APB2EN_TIM1 (1u << 0)
#define ZL_RCC_APB2EN_TIM8 (1u << 1)
#define ZL_RCC_APB2EN_USART1 (1u << 4)
#define ZL_RCC_APB2EN_USART6 (1u << 5)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_SPI4 (1u << 13)
#define ZL_RCC_APB2EN_TIM16 (1u << 17)
#define ZL_RCC_APB2EN_TIM15 (1u << 16)
#define ZL_RCC_APB2EN_TIM17 (1u << 18)
#define ZL_RCC_APB2EN_SPI5 (1u << 20)
#define ZL_RCC_APB2EN_SAI1 (1u << 22)
#define ZL_RCC_APB2EN_SAI2 (1u << 23)
#define ZL_RCC_APB2EN_SAI3 (1u << 24)
#define ZL_RCC_APB2EN_DFSDM1 (1u << 28)
#define ZL_RCC_APB2EN_HRTIM (1u << 29)
#define ZL_RCC_APB4EN_SYSCFG (1u << 1)
#define ZL_RCC_APB4EN_LPUART1 (1u << 3)
#define ZL_RCC_APB4EN_SPI6 (1u << 5)
#define ZL_RCC_APB4EN_I2C4 (1u << 7)
#define ZL_RCC_APB4EN_LPTIM2 (1u << 9)
#define ZL_RCC_APB4EN_LPTIM3 (1u << 10)
#define ZL_RCC_APB4EN_LPTIM4 (1u << 11)
#define ZL_RCC_APB4EN_LPTIM5 (1u << 12)
#define ZL_RCC_APB4EN_COMP12 (1u << 14)
#define ZL_RCC_APB4EN_VREF (1u << 15)
#define ZL_RCC_APB4EN_RTCAPB (1u << 16)
#define ZL_RCC_APB4EN_SAI4 (1u << 21)
#define ZL_RCC_AHB3LPEN_MDMALP (1u << 0)
#define ZL_RCC_AHB3LPEN_DMA2DLP (1u << 4)
#define ZL_RCC_AHB3LPEN_JPGDECLP (1u << 5)
#define ZL_RCC_AHB3LPEN_FLASHLP (1u << 8)
#define ZL_RCC_AHB3LPEN_FMCLP (1u << 12)
#define ZL_RCC_AHB3LPEN_QSPILP (1u << 14)
#define ZL_RCC_AHB3LPEN_SDMMC1LP (1u << 16)
#define ZL_RCC_AHB3LPEN_D1DTCM1LP (1u << 28)
#define ZL_RCC_AHB3LPEN_DTCM2LP (1u << 29)
#define ZL_RCC_AHB3LPEN_ITCMLP (1u << 30)
#define ZL_RCC_AHB3LPEN_AXISRAMLP (1u << 31)
#define ZL_RCC_AHB1LPEN_DMA1LP (1u << 0)
#define ZL_RCC_AHB1LPEN_DMA2LP (1u << 1)
#define ZL_RCC_AHB1LPEN_ADC12LP (1u << 5)
#define ZL_RCC_AHB1LPEN_ETH1MACLP (1u << 15)
#define ZL_RCC_AHB1LPEN_ETH1TXLP (1u << 16)
#define ZL_RCC_AHB1LPEN_ETH1RXLP (1u << 17)
#define ZL_RCC_AHB1LPEN_USB1OTGLP (1u << 25)
#define ZL_RCC_AHB1LPEN_USB1OTGULPILP (1u << 26)
#define ZL_RCC_AHB1LPEN_USB2OTGLP (1u << 27)
#define ZL_RCC_AHB1LPEN_USB2OTGULPILP (1u << 28)
#define ZL_RCC_AHB2LPEN_DCMILP (1u << 0)
#define ZL_RCC_AHB2LPEN_CRYPTLP (1u << 4)
#define ZL_RCC_AHB2LPEN_HASHLP (1u << 5)
#define ZL_RCC_AHB2LPEN_SDMMC2LP (1u << 9)
#define ZL_RCC_AHB2LPEN_RNGLP (1u << 6)
#define ZL_RCC_AHB2LPEN_SRAM1LP (1u << 29)
#define ZL_RCC_AHB2LPEN_SRAM2LP (1u << 30)
#define ZL_RCC_AHB2LPEN_SRAM3LP (1u << 31)
#define ZL_RCC_AHB4LPEN_GPIOALP (1u << 0)
#define ZL_RCC_AHB4LPEN_GPIOBLP (1u << 1)
#define ZL_RCC_AHB4LPEN_GPIOCLP (1u << 2)
#define ZL_RCC_AHB4LPEN_GPIODLP (1u << 3)
#define ZL_RCC_AHB4LPEN_GPIOELP (1u << 4)
#define ZL_RCC_AHB4LPEN_GPIOFLP (1u << 5)
#define ZL_RCC_AHB4LPEN_GPIOGLP (1u << 6)
#define ZL_RCC_AHB4LPEN_GPIOHLP (1u << 7)
#define ZL_RCC_AHB4LPEN_GPIOILP (1u << 8)
#define ZL_RCC_AHB4LPEN_GPIOJLP (1u << 9)
#define ZL_RCC_AHB4LPEN_GPIOKLP (1u << 10)
#define ZL_RCC_AHB4LPEN_CRCLP (1u << 19)
#define ZL_RCC_AHB4LPEN_BDMALP (1u << 21)
#define ZL_RCC_AHB4LPEN_ADC3LP (1u << 24)
#define ZL_RCC_AHB4LPEN_BKPRAMLP (1u << 28)
#define ZL_RCC_AHB4LPEN_SRAM4LP (1u << 29)
#define ZL_RCC_APB3LPEN_LTDCLP (1u << 3)
#define ZL_RCC_APB3LPEN_WWDG1LP (1u << 6)
#define ZL_RCC_APB1LLPEN_TIM2LP (1u << 0)
#define ZL_RCC_APB1LLPEN_TIM3LP (1u << 1)
#define ZL_RCC_APB1LLPEN_TIM4LP (1u << 2)
#define ZL_RCC_APB1LLPEN_TIM5LP (1u << 3)
#define ZL_RCC_APB1LLPEN_TIM6LP (1u << 4)
#define ZL_RCC_APB1LLPEN_TIM7LP (1u << 5)
#define ZL_RCC_APB1LLPEN_TIM12LP (1u << 6)
#define ZL_RCC_APB1LLPEN_TIM13LP (1u << 7)
#define ZL_RCC_APB1LLPEN_TIM14LP (1u << 8)
#define ZL_RCC_APB1LLPEN_LPTIM1LP (1u << 9)
#define ZL_RCC_APB1LLPEN_SPI2LP (1u << 14)
#define ZL_RCC_APB1LLPEN_SPI3LP (1u << 15)
#define ZL_RCC_APB1LLPEN_SPDIFRXLP (1u << 16)
#define ZL_RCC_APB1LLPEN_USART2LP (1u << 17)
#define ZL_RCC_APB1LLPEN_USART3LP (1u << 18)
#define ZL_RCC_APB1LLPEN_UART4LP (1u << 19)
#define ZL_RCC_APB1LLPEN_UART5LP (1u << 20)
#define ZL_RCC_APB1LLPEN_I2C1LP (1u << 21)
#define ZL_RCC_APB1LLPEN_I2C2LP (1u << 22)
#define ZL_RCC_APB1LLPEN_I2C3LP (1u << 23)
#define ZL_RCC_APB1LLPEN_CECLP (1u << 27)
#define ZL_RCC_APB1LLPEN_DAC12LP (1u << 29)
#define ZL_RCC_APB1LLPEN_UART7LP (1u << 30)
#define ZL_RCC_APB1LLPEN_UART8LP (1u << 31)
#define ZL_RCC_APB1HLPEN_CRSLP (1u << 1)
#define ZL_RCC_APB1HLPEN_SWPLP (1u << 2)
#define ZL_RCC_APB1HLPEN_OPAMPLP (1u << 4)
#define ZL_RCC_APB1HLPEN_MDIOSLP (1u << 5)
#define ZL_RCC_APB1HLPEN_FDCANLP (1u << 8)
#define ZL_RCC_APB2LPEN_TIM1LP (1u << 0)
#define ZL_RCC_APB2LPEN_TIM8LP (1u << 1)
#define ZL_RCC_APB2LPEN_USART1LP (1u << 4)
#define ZL_RCC_APB2LPEN_USART6LP (1u << 5)
#define ZL_RCC_APB2LPEN_SPI1LP (1u << 12)
#define ZL_RCC_APB2LPEN_SPI4LP (1u << 13)
#define ZL_RCC_APB2LPEN_TIM15LP (1u << 16)
#define ZL_RCC_APB2LPEN_TIM16LP (1u << 17)
#define ZL_RCC_APB2LPEN_TIM17LP (1u << 18)
#define ZL_RCC_APB2LPEN_SPI5LP (1u << 20)
#define ZL_RCC_APB2LPEN_SAI1LP (1u << 22)
#define ZL_RCC_APB2LPEN_SAI2LP (1u << 23)
#define ZL_RCC_APB2LPEN_SAI3LP (1u << 24)
#define ZL_RCC_APB2LPEN_DFSDM1LP (1u << 28)
#define ZL_RCC_APB2LPEN_HRTIMLP (1u << 29)
#define ZL_RCC_APB4LPEN_SYSCFGLP (1u << 1)
#define ZL_RCC_APB4LPEN_LPUART1LP (1u << 3)
#define ZL_RCC_APB4LPEN_SPI6LP (1u << 5)
#define ZL_RCC_APB4LPEN_I2C4LP (1u << 7)
#define ZL_RCC_APB4LPEN_LPTIM2LP (1u << 9)
#define ZL_RCC_APB4LPEN_LPTIM3LP (1u << 10)
#define ZL_RCC_APB4LPEN_LPTIM4LP (1u << 11)
#define ZL_RCC_APB4LPEN_LPTIM5LP (1u << 12)
#define ZL_RCC_APB4LPEN_COMP12LP (1u << 14)
#define ZL_RCC_APB4LPEN_VREFLP (1u << 15)
#define ZL_RCC_APB4LPEN_RTCAPBLP (1u << 16)
#define ZL_RCC_APB4LPEN_SAI4LP (1u << 21)
#define ZL_RCC_C1_AHB3EN_MDMA (1u << 0)
#define ZL_RCC_C1_AHB3EN_DMA2D (1u << 4)
#define ZL_RCC_C1_AHB3EN_JPGDEC (1u << 5)
#define ZL_RCC_C1_AHB3EN_FMC (1u << 12)
#define ZL_RCC_C1_AHB3EN_QSPI (1u << 14)
#define ZL_RCC_C1_AHB3EN_SDMMC1 (1u << 16)
#define ZL_RCC_C1_AHB1EN_DMA1 (1u << 0)
#define ZL_RCC_C1_AHB1EN_DMA2 (1u << 1)
#define ZL_RCC_C1_AHB1EN_ADC12 (1u << 5)
#define ZL_RCC_C1_AHB1EN_ETH1MAC (1u << 15)
#define ZL_RCC_C1_AHB1EN_ETH1TX (1u << 16)
#define ZL_RCC_C1_AHB1EN_ETH1RX (1u << 17)
#define ZL_RCC_C1_AHB1EN_USB1OTGHS (1u << 25)
#define ZL_RCC_C1_AHB1EN_USB1OTGULPI (1u << 26)
#define ZL_RCC_C1_AHB1EN_USB2OTGHS (1u << 27)
#define ZL_RCC_C1_AHB1EN_USB2OTGHSULPI (1u << 28)
#define ZL_RCC_C1_AHB2EN_DCMI (1u << 0)
#define ZL_RCC_C1_AHB2EN_CRYPT (1u << 4)
#define ZL_RCC_C1_AHB2EN_HASH (1u << 5)
#define ZL_RCC_C1_AHB2EN_RNG (1u << 6)
#define ZL_RCC_C1_AHB2EN_SDMMC2 (1u << 9)
#define ZL_RCC_C1_AHB2EN_SRAM1 (1u << 29)
#define ZL_RCC_C1_AHB2EN_SRAM2 (1u << 30)
#define ZL_RCC_C1_AHB2EN_SRAM3 (1u << 31)
#define ZL_RCC_C1_AHB4EN_GPIOA (1u << 0)
#define ZL_RCC_C1_AHB4EN_GPIOB (1u << 1)
#define ZL_RCC_C1_AHB4EN_GPIOC (1u << 2)
#define ZL_RCC_C1_AHB4EN_GPIOD (1u << 3)
#define ZL_RCC_C1_AHB4EN_GPIOE (1u << 4)
#define ZL_RCC_C1_AHB4EN_GPIOF (1u << 5)
#define ZL_RCC_C1_AHB4EN_GPIOG (1u << 6)
#define ZL_RCC_C1_AHB4EN_GPIOH (1u << 7)
#define ZL_RCC_C1_AHB4EN_GPIOI (1u << 8)
#define ZL_RCC_C1_AHB4EN_GPIOJ (1u << 9)
#define ZL_RCC_C1_AHB4EN_GPIOK (1u << 10)
#define ZL_RCC_C1_AHB4EN_CRC (1u << 19)
#define ZL_RCC_C1_AHB4EN_BDMA (1u << 21)
#define ZL_RCC_C1_AHB4EN_ADC3 (1u << 24)
#define ZL_RCC_C1_AHB4EN_HSEM (1u << 25)
#define ZL_RCC_C1_AHB4EN_BKPRAM (1u << 28)
#define ZL_RCC_C1_APB3EN_LTDC (1u << 3)
#define ZL_RCC_C1_APB3EN_WWDG1 (1u << 6)
#define ZL_RCC_C1_APB1LEN_TIM2 (1u << 0)
#define ZL_RCC_C1_APB1LEN_TIM3 (1u << 1)
#define ZL_RCC_C1_APB1LEN_TIM4 (1u << 2)
#define ZL_RCC_C1_APB1LEN_TIM5 (1u << 3)
#define ZL_RCC_C1_APB1LEN_TIM6 (1u << 4)
#define ZL_RCC_C1_APB1LEN_TIM7 (1u << 5)
#define ZL_RCC_C1_APB1LEN_TIM12 (1u << 6)
#define ZL_RCC_C1_APB1LEN_TIM13 (1u << 7)
#define ZL_RCC_C1_APB1LEN_TIM14 (1u << 8)
#define ZL_RCC_C1_APB1LEN_LPTIM1 (1u << 9)
#define ZL_RCC_C1_APB1LEN_SPI2 (1u << 14)
#define ZL_RCC_C1_APB1LEN_SPI3 (1u << 15)
#define ZL_RCC_C1_APB1LEN_SPDIFRX (1u << 16)
#define ZL_RCC_C1_APB1LEN_USART2 (1u << 17)
#define ZL_RCC_C1_APB1LEN_USART3 (1u << 18)
#define ZL_RCC_C1_APB1LEN_UART4 (1u << 19)
#define ZL_RCC_C1_APB1LEN_UART5 (1u << 20)
#define ZL_RCC_C1_APB1LEN_I2C1 (1u << 21)
#define ZL_RCC_C1_APB1LEN_I2C2 (1u << 22)
#define ZL_RCC_C1_APB1LEN_I2C3 (1u << 23)
#define ZL_RCC_C1_APB1LEN_CEC (1u << 27)
#define ZL_RCC_C1_APB1LEN_DAC12 (1u << 29)
#define ZL_RCC_C1_APB1LEN_UART7 (1u << 30)
#define ZL_RCC_C1_APB1LEN_UART8 (1u << 31)
#define ZL_RCC_C1_APB1HEN_CRS (1u << 1)
#define ZL_RCC_C1_APB1HEN_SWP (1u << 2)
#define ZL_RCC_C1_APB1HEN_OPAMP (1u << 4)
#define ZL_RCC_C1_APB1HEN_MDIOS (1u << 5)
#define ZL_RCC_C1_APB1HEN_FDCAN (1u << 8)
#define ZL_RCC_C1_APB2EN_TIM1 (1u << 0)
#define ZL_RCC_C1_APB2EN_TIM8 (1u << 1)
#define ZL_RCC_C1_APB2EN_USART1 (1u << 4)
#define ZL_RCC_C1_APB2EN_USART6 (1u << 5)
#define ZL_RCC_C1_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_C1_APB2EN_SPI4 (1u << 13)
#define ZL_RCC_C1_APB2EN_TIM16 (1u << 17)
#define ZL_RCC_C1_APB2EN_TIM15 (1u << 16)
#define ZL_RCC_C1_APB2EN_TIM17 (1u << 18)
#define ZL_RCC_C1_APB2EN_SPI5 (1u << 20)
#define ZL_RCC_C1_APB2EN_SAI1 (1u << 22)
#define ZL_RCC_C1_APB2EN_SAI2 (1u << 23)
#define ZL_RCC_C1_APB2EN_SAI3 (1u << 24)
#define ZL_RCC_C1_APB2EN_DFSDM1 (1u << 28)
#define ZL_RCC_C1_APB2EN_HRTIM (1u << 29)
#define ZL_RCC_C1_APB4EN_SYSCFG (1u << 1)
#define ZL_RCC_C1_APB4EN_LPUART1 (1u << 3)
#define ZL_RCC_C1_APB4EN_SPI6 (1u << 5)
#define ZL_RCC_C1_APB4EN_I2C4 (1u << 7)
#define ZL_RCC_C1_APB4EN_LPTIM2 (1u << 9)
#define ZL_RCC_C1_APB4EN_LPTIM3 (1u << 10)
#define ZL_RCC_C1_APB4EN_LPTIM4 (1u << 11)
#define ZL_RCC_C1_APB4EN_LPTIM5 (1u << 12)
#define ZL_RCC_C1_APB4EN_COMP12 (1u << 14)
#define ZL_RCC_C1_APB4EN_VREF (1u << 15)
#define ZL_RCC_C1_APB4EN_RTCAPB (1u << 16)
#define ZL_RCC_C1_APB4EN_SAI4 (1u << 21)
#define ZL_RCC_C1_AHB3LPEN_MDMALP (1u << 0)
#define ZL_RCC_C1_AHB3LPEN_DMA2DLP (1u << 4)
#define ZL_RCC_C1_AHB3LPEN_JPGDECLP (1u << 5)
#define ZL_RCC_C1_AHB3LPEN_FLASHPR (1u << 8)
#define ZL_RCC_C1_AHB3LPEN_FMCLP (1u << 12)
#define ZL_RCC_C1_AHB3LPEN_QSPILP (1u << 14)
#define ZL_RCC_C1_AHB3LPEN_SDMMC1LP (1u << 16)
#define ZL_RCC_C1_AHB3LPEN_D1DTCM1LP (1u << 28)
#define ZL_RCC_C1_AHB3LPEN_DTCM2LP (1u << 29)
#define ZL_RCC_C1_AHB3LPEN_ITCMLP (1u << 30)
#define ZL_RCC_C1_AHB3LPEN_AXISRAMLP (1u << 31)
#define ZL_RCC_C1_AHB1LPEN_DMA1LP (1u << 0)
#define ZL_RCC_C1_AHB1LPEN_DMA2LP (1u << 1)
#define ZL_RCC_C1_AHB1LPEN_ADC12LP (1u << 5)
#define ZL_RCC_C1_AHB1LPEN_ETH1MACLP (1u << 15)
#define ZL_RCC_C1_AHB1LPEN_ETH1TXLP (1u << 16)
#define ZL_RCC_C1_AHB1LPEN_ETH1RXLP (1u << 17)
#define ZL_RCC_C1_AHB1LPEN_USB1OTGLP (1u << 25)
#define ZL_RCC_C1_AHB1LPEN_USB1OTGULPILP (1u << 26)
#define ZL_RCC_C1_AHB1LPEN_USB2OTGLP (1u << 27)
#define ZL_RCC_C1_AHB1LPEN_USB2OTGULPILP (1u << 28)
#define ZL_RCC_C1_AHB2LPEN_DCMILP (1u << 0)
#define ZL_RCC_C1_AHB2LPEN_CRYPTLP (1u << 4)
#define ZL_RCC_C1_AHB2LPEN_HASHLP (1u << 5)
#define ZL_RCC_C1_AHB2LPEN_SDMMC2LP (1u << 9)
#define ZL_RCC_C1_AHB2LPEN_RNGLP (1u << 6)
#define ZL_RCC_C1_AHB2LPEN_SRAM1LP (1u << 29)
#define ZL_RCC_C1_AHB2LPEN_SRAM2LP (1u << 30)
#define ZL_RCC_C1_AHB2LPEN_SRAM3LP (1u << 31)
#define ZL_RCC_C1_AHB4LPEN_GPIOALP (1u << 0)
#define ZL_RCC_C1_AHB4LPEN_GPIOBLP (1u << 1)
#define ZL_RCC_C1_AHB4LPEN_GPIOCLP (1u << 2)
#define ZL_RCC_C1_AHB4LPEN_GPIODLP (1u << 3)
#define ZL_RCC_C1_AHB4LPEN_GPIOELP (1u << 4)
#define ZL_RCC_C1_AHB4LPEN_GPIOFLP (1u << 5)
#define ZL_RCC_C1_AHB4LPEN_GPIOGLP (1u << 6)
#define ZL_RCC_C1_AHB4LPEN_GPIOHLP (1u << 7)
#define ZL_RCC_C1_AHB4LPEN_GPIOILP (1u << 8)
#define ZL_RCC_C1_AHB4LPEN_GPIOJLP (1u << 9)
#define ZL_RCC_C1_AHB4LPEN_GPIOKLP (1u << 10)
#define ZL_RCC_C1_AHB4LPEN_CRCLP (1u << 19)
#define ZL_RCC_C1_AHB4LPEN_BDMALP (1u << 21)
#define ZL_RCC_C1_AHB4LPEN_ADC3LP (1u << 24)
#define ZL_RCC_C1_AHB4LPEN_BKPRAMLP (1u << 28)
#define ZL_RCC_C1_AHB4LPEN_SRAM4LP (1u << 29)
#define ZL_RCC_C1_APB3LPEN_LTDCLP (1u << 3)
#define ZL_RCC_C1_APB3LPEN_WWDG1LP (1u << 6)
#define ZL_RCC_C1_APB1LLPEN_TIM2LP (1u << 0)
#define ZL_RCC_C1_APB1LLPEN_TIM3LP (1u << 1)
#define ZL_RCC_C1_APB1LLPEN_TIM4LP (1u << 2)
#define ZL_RCC_C1_APB1LLPEN_TIM5LP (1u << 3)
#define ZL_RCC_C1_APB1LLPEN_TIM6LP (1u << 4)
#define ZL_RCC_C1_APB1LLPEN_TIM7LP (1u << 5)
#define ZL_RCC_C1_APB1LLPEN_TIM12LP (1u << 6)
#define ZL_RCC_C1_APB1LLPEN_TIM13LP (1u << 7)
#define ZL_RCC_C1_APB1LLPEN_TIM14LP (1u << 8)
#define ZL_RCC_C1_APB1LLPEN_LPTIM1LP (1u << 9)
#define ZL_RCC_C1_APB1LLPEN_SPI2LP (1u << 14)
#define ZL_RCC_C1_APB1LLPEN_SPI3LP (1u << 15)
#define ZL_RCC_C1_APB1LLPEN_SPDIFRXLP (1u << 16)
#define ZL_RCC_C1_APB1LLPEN_USART2LP (1u << 17)
#define ZL_RCC_C1_APB1LLPEN_USART3LP (1u << 18)
#define ZL_RCC_C1_APB1LLPEN_UART4LP (1u << 19)
#define ZL_RCC_C1_APB1LLPEN_UART5LP (1u << 20)
#define ZL_RCC_C1_APB1LLPEN_I2C1LP (1u << 21)
#define ZL_RCC_C1_APB1LLPEN_I2C2LP (1u << 22)
#define ZL_RCC_C1_APB1LLPEN_I2C3LP (1u << 23)
#define ZL_RCC_C1_APB1LLPEN_CECLP (1u << 27)
#define ZL_RCC_C1_APB1LLPEN_DAC12LP (1u << 29)
#define ZL_RCC_C1_APB1LLPEN_UART7LP (1u << 30)
#define ZL_RCC_C1_APB1LLPEN_UART8LP (1u << 31)
#define ZL_RCC_C1_APB1HLPEN_CRSLP (1u << 1)
#define ZL_RCC_C1_APB1HLPEN_SWPLP (1u << 2)
#define ZL_RCC_C1_APB1HLPEN_OPAMPLP (1u << 4)
#define ZL_RCC_C1_APB1HLPEN_MDIOSLP (1u << 5)
#define ZL_RCC_C1_APB1HLPEN_FDCANLP (1u << 8)
#define ZL_RCC_C1_APB2LPEN_TIM1LP (1u << 0)
#define ZL_RCC_C1_APB2LPEN_TIM8LP (1u << 1)
#define ZL_RCC_C1_APB2LPEN_USART1LP (1u << 4)
#define ZL_RCC_C1_APB2LPEN_USART6LP (1u << 5)
#define ZL_RCC_C1_APB2LPEN_SPI1LP (1u << 12)
#define ZL_RCC_C1_APB2LPEN_SPI4LP (1u << 13)
#define ZL_RCC_C1_APB2LPEN_TIM15LP (1u << 16)
#define ZL_RCC_C1_APB2LPEN_TIM16LP (1u << 17)
#define ZL_RCC_C1_APB2LPEN_TIM17LP (1u << 18)
#define ZL_RCC_C1_APB2LPEN_SPI5LP (1u << 20)
#define ZL_RCC_C1_APB2LPEN_SAI1LP (1u << 22)
#define ZL_RCC_C1_APB2LPEN_SAI2LP (1u << 23)
#define ZL_RCC_C1_APB2LPEN_SAI3LP (1u << 24)
#define ZL_RCC_C1_APB2LPEN_DFSDM1LP (1u << 28)
#define ZL_RCC_C1_APB2LPEN_HRTIMLP (1u << 29)
#define ZL_RCC_C1_APB4LPEN_SYSCFGLP (1u << 1)
#define ZL_RCC_C1_APB4LPEN_LPUART1LP (1u << 3)
#define ZL_RCC_C1_APB4LPEN_SPI6LP (1u << 5)
#define ZL_RCC_C1_APB4LPEN_I2C4LP (1u << 7)
#define ZL_RCC_C1_APB4LPEN_LPTIM2LP (1u << 9)
#define ZL_RCC_C1_APB4LPEN_LPTIM3LP (1u << 10)
#define ZL_RCC_C1_APB4LPEN_LPTIM4LP (1u << 11)
#define ZL_RCC_C1_APB4LPEN_LPTIM5LP (1u << 12)
#define ZL_RCC_C1_APB4LPEN_COMP12LP (1u << 14)
#define ZL_RCC_C1_APB4LPEN_VREFLP (1u << 15)
#define ZL_RCC_C1_APB4LPEN_RTCAPBLP (1u << 16)
#define ZL_RCC_C1_APB4LPEN_SAI4LP (1u << 21)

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

#endif /* ZL_CHIP_REGISTERS_H */
