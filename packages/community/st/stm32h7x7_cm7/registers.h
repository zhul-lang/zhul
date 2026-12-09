/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32H7x7_CM7（CPU CM7，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t COMP1_SR;
  volatile uint32_t COMP1_ICFR;
  volatile uint32_t COMP1_OR;
  volatile uint32_t COMP1_CFGR1;
  volatile uint32_t COMP1_CFGR2;
} zl_comp1_t;

#define ZL_COMP1 ((zl_comp1_t *)0x58003800u)
typedef struct {
  volatile uint32_t CRS_CR;
  volatile uint32_t CRS_CFGR;
  volatile uint32_t CRS_ISR;
  volatile uint32_t CRS_ICR;
} zl_crs_t;

#define ZL_CRS ((zl_crs_t *)0x40008400u)
typedef struct {
  volatile uint32_t DAC_CR;
  volatile uint32_t DAC_SWTRGR;
  volatile uint32_t DAC_DHR12R1;
  volatile uint32_t DAC_DHR12L1;
  volatile uint32_t DAC_DHR8R1;
  volatile uint32_t DAC_DHR12R2;
  volatile uint32_t DAC_DHR12L2;
  volatile uint32_t DAC_DHR8R2;
  volatile uint32_t DAC_DHR12RD;
  volatile uint32_t DAC_DHR12LD;
  volatile uint32_t DAC_DHR8RD;
  volatile uint32_t DAC_DOR1;
  volatile uint32_t DAC_DOR2;
  volatile uint32_t DAC_SR;
  volatile uint32_t DAC_CCR;
  volatile uint32_t DAC_MCR;
  volatile uint32_t DAC_SHSR1;
  volatile uint32_t DAC_SHSR2;
  volatile uint32_t DAC_SHHR;
  volatile uint32_t DAC_SHRR;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t BDMA_ISR;
  volatile uint32_t BDMA_IFCR;
  volatile uint32_t BDMA_CCR0;
  volatile uint32_t BDMA_CNDTR0;
  volatile uint32_t BDMA_CPAR0;
  volatile uint32_t BDMA_CM0AR0;
  volatile uint32_t BDMA_CM1AR0;
  volatile uint32_t BDMA_CCR1;
  volatile uint32_t BDMA_CNDTR1;
  volatile uint32_t BDMA_CPAR1;
  volatile uint32_t BDMA_CM0AR1;
  volatile uint32_t BDMA_CM1AR1;
  volatile uint32_t BDMA_CCR2;
  volatile uint32_t BDMA_CNDTR2;
  volatile uint32_t BDMA_CPAR2;
  volatile uint32_t BDMA_CM0AR2;
  volatile uint32_t BDMA_CM1AR2;
  volatile uint32_t BDMA_CCR3;
  volatile uint32_t BDMA_CNDTR3;
  volatile uint32_t BDMA_CPAR3;
  volatile uint32_t BDMA_CM0AR3;
  volatile uint32_t BDMA_CM1AR3;
  volatile uint32_t BDMA_CCR4;
  volatile uint32_t BDMA_CNDTR4;
  volatile uint32_t BDMA_CPAR4;
  volatile uint32_t BDMA_CM0AR4;
  volatile uint32_t BDMA_CM1AR4;
  volatile uint32_t BDMA_CCR5;
  volatile uint32_t BDMA_CNDTR5;
  volatile uint32_t BDMA_CPAR5;
  volatile uint32_t BDMA_CM0AR5;
  volatile uint32_t BDMA_CM1AR5;
  volatile uint32_t BDMA_CCR6;
  volatile uint32_t BDMA_CNDTR6;
  volatile uint32_t BDMA_CPAR6;
  volatile uint32_t BDMA_CM0AR6;
  volatile uint32_t BDMA_CM1AR6;
  volatile uint32_t BDMA_CCR7;
  volatile uint32_t BDMA_CNDTR7;
  volatile uint32_t BDMA_CPAR7;
  volatile uint32_t BDMA_CM0AR7;
  volatile uint32_t BDMA_CM1AR7;
} zl_bdma_t;

#define ZL_BDMA ((zl_bdma_t *)0x58025400u)
typedef struct {
  volatile uint32_t DMA2D_CR;
  volatile uint32_t DMA2D_ISR;
  volatile uint32_t DMA2D_IFCR;
  volatile uint32_t DMA2D_FGMAR;
  volatile uint32_t DMA2D_FGOR;
  volatile uint32_t DMA2D_BGMAR;
  volatile uint32_t DMA2D_BGOR;
  volatile uint32_t DMA2D_FGPFCCR;
  volatile uint32_t DMA2D_FGCOLR;
  volatile uint32_t DMA2D_BGPFCCR;
  volatile uint32_t DMA2D_BGCOLR;
  volatile uint32_t DMA2D_FGCMAR;
  volatile uint32_t DMA2D_BGCMAR;
  volatile uint32_t DMA2D_OPFCCR;
  volatile uint32_t DMA2D_OCOLR;
  volatile uint32_t DMA2D_OMAR;
  volatile uint32_t DMA2D_OOR;
  volatile uint32_t DMA2D_NLR;
  volatile uint32_t DMA2D_LWR;
  volatile uint32_t DMA2D_AMTCR;
} zl_dma2d_t;

#define ZL_DMA2D ((zl_dma2d_t *)0x52001000u)
typedef struct {
  volatile uint32_t DMAMUX2_C0CR;
  volatile uint32_t DMAMUX2_C1CR;
  volatile uint32_t DMAMUX2_C2CR;
  volatile uint32_t DMAMUX2_C3CR;
  volatile uint32_t DMAMUX2_C4CR;
  volatile uint32_t DMAMUX2_C5CR;
  volatile uint32_t DMAMUX2_C6CR;
  volatile uint32_t DMAMUX2_C7CR;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t DMAMUX2_CSR;
  volatile uint32_t DMAMUX2_CFR;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t DMAMUX2_RG0CR;
  volatile uint32_t DMAMUX2_RG1CR;
  volatile uint32_t DMAMUX2_RG2CR;
  volatile uint32_t DMAMUX2_RG3CR;
  volatile uint32_t DMAMUX2_RG4CR;
  volatile uint32_t DMAMUX2_RG5CR;
  volatile uint32_t DMAMUX2_RG6CR;
  volatile uint32_t DMAMUX2_RG7CR;
  volatile uint32_t RESERVED_120[8];
  volatile uint32_t DMAMUX2_RGSR;
  volatile uint32_t DMAMUX2_RGCFR;
} zl_dmamux2_t;

#define ZL_DMAMUX2 ((zl_dmamux2_t *)0x58025800u)
typedef struct {
  volatile uint32_t FMC_BCR1;
  volatile uint32_t FMC_BTR1;
  volatile uint32_t FMC_BCR2;
  volatile uint32_t FMC_BTR2;
  volatile uint32_t FMC_BCR3;
  volatile uint32_t FMC_BTR3;
  volatile uint32_t FMC_BCR4;
  volatile uint32_t FMC_BTR4;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t FMC_PCR;
  volatile uint32_t FMC_SR;
  volatile uint32_t FMC_PMEM;
  volatile uint32_t FMC_PATT;
  volatile uint32_t RESERVED_90;
  volatile uint32_t FMC_ECCR;
  volatile uint32_t RESERVED_98[27];
  volatile uint32_t FMC_BWTR1;
  volatile uint32_t RESERVED_108;
  volatile uint32_t FMC_BWTR2;
  volatile uint32_t RESERVED_110;
  volatile uint32_t FMC_BWTR3;
  volatile uint32_t RESERVED_118;
  volatile uint32_t FMC_BWTR4;
  volatile uint32_t RESERVED_120[8];
  volatile uint32_t FMC_SDCR1;
  volatile uint32_t FMC_SDCR2;
  volatile uint32_t FMC_SDTR1;
  volatile uint32_t FMC_SDTR2;
  volatile uint32_t FMC_SDCMR;
  volatile uint32_t FMC_SDRTR;
  volatile uint32_t FMC_SDSR;
} zl_fmc_t;

#define ZL_FMC ((zl_fmc_t *)0x52004000u)
typedef struct {
  volatile uint32_t CEC_CR;
  volatile uint32_t CEC_CFGR;
  volatile uint32_t CEC_TXDR;
  volatile uint32_t CEC_RXDR;
  volatile uint32_t CEC_ISR;
  volatile uint32_t CEC_IER;
} zl_cec_t;

#define ZL_CEC ((zl_cec_t *)0x40006C00u)
typedef struct {
  volatile uint32_t HSEM_R0;
  volatile uint32_t HSEM_R1;
  volatile uint32_t HSEM_R2;
  volatile uint32_t HSEM_R3;
  volatile uint32_t HSEM_R4;
  volatile uint32_t HSEM_R5;
  volatile uint32_t HSEM_R6;
  volatile uint32_t HSEM_R7;
  volatile uint32_t HSEM_R8;
  volatile uint32_t HSEM_R9;
  volatile uint32_t HSEM_R10;
  volatile uint32_t HSEM_R11;
  volatile uint32_t HSEM_R12;
  volatile uint32_t HSEM_R13;
  volatile uint32_t HSEM_R14;
  volatile uint32_t HSEM_R15;
  volatile uint32_t HSEM_R16;
  volatile uint32_t HSEM_R17;
  volatile uint32_t HSEM_R18;
  volatile uint32_t HSEM_R19;
  volatile uint32_t HSEM_R20;
  volatile uint32_t HSEM_R21;
  volatile uint32_t HSEM_R22;
  volatile uint32_t HSEM_R23;
  volatile uint32_t HSEM_R24;
  volatile uint32_t HSEM_R25;
  volatile uint32_t HSEM_R26;
  volatile uint32_t HSEM_R27;
  volatile uint32_t HSEM_R28;
  volatile uint32_t HSEM_R29;
  volatile uint32_t HSEM_R30;
  volatile uint32_t HSEM_R31;
  volatile uint32_t HSEM_RLR0;
  volatile uint32_t HSEM_RLR1;
  volatile uint32_t HSEM_RLR2;
  volatile uint32_t HSEM_RLR3;
  volatile uint32_t HSEM_RLR4;
  volatile uint32_t HSEM_RLR5;
  volatile uint32_t HSEM_RLR6;
  volatile uint32_t HSEM_RLR7;
  volatile uint32_t HSEM_RLR8;
  volatile uint32_t HSEM_RLR9;
  volatile uint32_t HSEM_RLR10;
  volatile uint32_t HSEM_RLR11;
  volatile uint32_t HSEM_RLR12;
  volatile uint32_t HSEM_RLR13;
  volatile uint32_t HSEM_RLR14;
  volatile uint32_t HSEM_RLR15;
  volatile uint32_t HSEM_RLR16;
  volatile uint32_t HSEM_RLR17;
  volatile uint32_t HSEM_RLR18;
  volatile uint32_t HSEM_RLR19;
  volatile uint32_t HSEM_RLR20;
  volatile uint32_t HSEM_RLR21;
  volatile uint32_t HSEM_RLR22;
  volatile uint32_t HSEM_RLR23;
  volatile uint32_t HSEM_RLR24;
  volatile uint32_t HSEM_RLR25;
  volatile uint32_t HSEM_RLR26;
  volatile uint32_t HSEM_RLR27;
  volatile uint32_t HSEM_RLR28;
  volatile uint32_t HSEM_RLR29;
  volatile uint32_t HSEM_RLR30;
  volatile uint32_t HSEM_RLR31;
  volatile uint32_t HSEM_IER;
  volatile uint32_t HSEM_ICR;
  volatile uint32_t HSEM_ISR;
  volatile uint32_t HSEM_MISR;
  volatile uint32_t RESERVED_110[12];
  volatile uint32_t HSEM_CR;
  volatile uint32_t HSEM_KEYR;
} zl_hsem_t;

#define ZL_HSEM ((zl_hsem_t *)0x58026400u)
typedef struct {
  volatile uint32_t I2C_CR1;
  volatile uint32_t I2C_CR2;
  volatile uint32_t I2C_OAR1;
  volatile uint32_t I2C_OAR2;
  volatile uint32_t I2C_TIMINGR;
  volatile uint32_t I2C_TIMEOUTR;
  volatile uint32_t I2C_ISR;
  volatile uint32_t I2C_ICR;
  volatile uint32_t I2C_PECR;
  volatile uint32_t I2C_RXDR;
  volatile uint32_t I2C_TXDR;
} zl_i2c1_t;

#define ZL_I2C1 ((zl_i2c1_t *)0x40005400u)
#define ZL_I2C2 ((zl_i2c1_t *)0x40005800u)
#define ZL_I2C3 ((zl_i2c1_t *)0x40005C00u)
#define ZL_I2C4 ((zl_i2c1_t *)0x58001C00u)
typedef struct {
  volatile uint32_t GPIO_MODER;
  volatile uint32_t GPIO_OTYPER;
  volatile uint32_t GPIO_OSPEEDR;
  volatile uint32_t GPIO_PUPDR;
  volatile uint32_t GPIO_IDR;
  volatile uint32_t GPIO_ODR;
  volatile uint32_t GPIO_BSRR;
  volatile uint32_t GPIO_LCKR;
  volatile uint32_t GPIO_AFRL;
  volatile uint32_t GPIO_AFRH;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x58020000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x58020400u)
#define ZL_GPIOC ((zl_gpioa_t *)0x58020800u)
#define ZL_GPIOD ((zl_gpioa_t *)0x58020C00u)
#define ZL_GPIOE ((zl_gpioa_t *)0x58021000u)
#define ZL_GPIOG ((zl_gpioa_t *)0x58021800u)
#define ZL_GPIOH ((zl_gpioa_t *)0x58021C00u)
#define ZL_GPIOI ((zl_gpioa_t *)0x58022000u)
#define ZL_GPIOJ ((zl_gpioa_t *)0x58022400u)
#define ZL_GPIOK ((zl_gpioa_t *)0x58022800u)
#define ZL_GPIOF ((zl_gpioa_t *)0x58021400u)
typedef struct {
  volatile uint32_t JPEG_CONFRN0;
  volatile uint32_t JPEG_CONFRN1;
  volatile uint32_t JPEG_CONFRN2;
  volatile uint32_t JPEG_CONFRN3;
  volatile uint32_t JPEG_CONFRN4;
  volatile uint32_t JPEG_CONFRN5;
  volatile uint32_t JPEG_CONFRN6;
  volatile uint32_t JPEG_CONFRN7;
  volatile uint32_t RESERVED_20[4];
  volatile uint32_t JPEG_CR;
  volatile uint32_t JPEG_SR;
  volatile uint32_t JPEG_CFR;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t JPEG_DIR;
  volatile uint32_t JPEG_DOR;
} zl_jpeg_t;

#define ZL_JPEG ((zl_jpeg_t *)0x52003000u)
typedef struct {
  volatile uint32_t MDMA_GISR0;
  volatile uint32_t RESERVED_4[15];
  volatile uint32_t MDMA_C0ISR;
  volatile uint32_t MDMA_C0IFCR;
  volatile uint32_t MDMA_C0ESR;
  volatile uint32_t MDMA_C0CR;
  volatile uint32_t MDMA_C0TCR;
  volatile uint32_t MDMA_C0BNDTR;
  volatile uint32_t MDMA_C0SAR;
  volatile uint32_t MDMA_C0DAR;
  volatile uint32_t MDMA_C0BRUR;
  volatile uint32_t MDMA_C0LAR;
  volatile uint32_t MDMA_C0TBR;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t MDMA_C0MAR;
  volatile uint32_t MDMA_C0MDR;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t MDMA_C1ISR;
  volatile uint32_t MDMA_C1IFCR;
  volatile uint32_t MDMA_C1ESR;
  volatile uint32_t MDMA_C1CR;
  volatile uint32_t MDMA_C1TCR;
  volatile uint32_t MDMA_C1BNDTR;
  volatile uint32_t MDMA_C1SAR;
  volatile uint32_t MDMA_C1DAR;
  volatile uint32_t MDMA_C1BRUR;
  volatile uint32_t MDMA_C1LAR;
  volatile uint32_t MDMA_C1TBR;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t MDMA_C1MAR;
  volatile uint32_t MDMA_C1MDR;
  volatile uint32_t RESERVED_B8[2];
  volatile uint32_t MDMA_C2ISR;
  volatile uint32_t MDMA_C2IFCR;
  volatile uint32_t MDMA_C2ESR;
  volatile uint32_t MDMA_C2CR;
  volatile uint32_t MDMA_C2TCR;
  volatile uint32_t MDMA_C2BNDTR;
  volatile uint32_t MDMA_C2SAR;
  volatile uint32_t MDMA_C2DAR;
  volatile uint32_t MDMA_C2BRUR;
  volatile uint32_t MDMA_C2LAR;
  volatile uint32_t MDMA_C2TBR;
  volatile uint32_t RESERVED_EC;
  volatile uint32_t MDMA_C2MAR;
  volatile uint32_t MDMA_C2MDR;
  volatile uint32_t RESERVED_F8[2];
  volatile uint32_t MDMA_C3ISR;
  volatile uint32_t MDMA_C3IFCR;
  volatile uint32_t MDMA_C3ESR;
  volatile uint32_t MDMA_C3CR;
  volatile uint32_t MDMA_C3TCR;
  volatile uint32_t MDMA_C3BNDTR;
  volatile uint32_t MDMA_C3SAR;
  volatile uint32_t MDMA_C3DAR;
  volatile uint32_t MDMA_C3BRUR;
  volatile uint32_t MDMA_C3LAR;
  volatile uint32_t MDMA_C3TBR;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t MDMA_C3MAR;
  volatile uint32_t MDMA_C3MDR;
  volatile uint32_t RESERVED_138[2];
  volatile uint32_t MDMA_C4ISR;
  volatile uint32_t MDMA_C4IFCR;
  volatile uint32_t MDMA_C4ESR;
  volatile uint32_t MDMA_C4CR;
  volatile uint32_t MDMA_C4TCR;
  volatile uint32_t MDMA_C4BNDTR;
  volatile uint32_t MDMA_C4SAR;
  volatile uint32_t MDMA_C4DAR;
  volatile uint32_t MDMA_C4BRUR;
  volatile uint32_t MDMA_C4LAR;
  volatile uint32_t MDMA_C4TBR;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t MDMA_C4MAR;
  volatile uint32_t MDMA_C4MDR;
  volatile uint32_t RESERVED_178[2];
  volatile uint32_t MDMA_C5ISR;
  volatile uint32_t MDMA_C5IFCR;
  volatile uint32_t MDMA_C5ESR;
  volatile uint32_t MDMA_C5CR;
  volatile uint32_t MDMA_C5TCR;
  volatile uint32_t MDMA_C5BNDTR;
  volatile uint32_t MDMA_C5SAR;
  volatile uint32_t MDMA_C5DAR;
  volatile uint32_t MDMA_C5BRUR;
  volatile uint32_t MDMA_C5LAR;
  volatile uint32_t MDMA_C5TBR;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t MDMA_C5MAR;
  volatile uint32_t MDMA_C5MDR;
  volatile uint32_t RESERVED_1B8[2];
  volatile uint32_t MDMA_C6ISR;
  volatile uint32_t MDMA_C6IFCR;
  volatile uint32_t MDMA_C6ESR;
  volatile uint32_t MDMA_C6CR;
  volatile uint32_t MDMA_C6TCR;
  volatile uint32_t MDMA_C6BNDTR;
  volatile uint32_t MDMA_C6SAR;
  volatile uint32_t MDMA_C6DAR;
  volatile uint32_t MDMA_C6BRUR;
  volatile uint32_t MDMA_C6LAR;
  volatile uint32_t MDMA_C6TBR;
  volatile uint32_t RESERVED_1EC;
  volatile uint32_t MDMA_C6MAR;
  volatile uint32_t MDMA_C6MDR;
  volatile uint32_t RESERVED_1F8[2];
  volatile uint32_t MDMA_C7ISR;
  volatile uint32_t MDMA_C7IFCR;
  volatile uint32_t MDMA_C7ESR;
  volatile uint32_t MDMA_C7CR;
  volatile uint32_t MDMA_C7TCR;
  volatile uint32_t MDMA_C7BNDTR;
  volatile uint32_t MDMA_C7SAR;
  volatile uint32_t MDMA_C7DAR;
  volatile uint32_t MDMA_C7BRUR;
  volatile uint32_t MDMA_C7LAR;
  volatile uint32_t MDMA_C7TBR;
  volatile uint32_t RESERVED_22C;
  volatile uint32_t MDMA_C7MAR;
  volatile uint32_t MDMA_C7MDR;
  volatile uint32_t RESERVED_238[2];
  volatile uint32_t MDMA_C8ISR;
  volatile uint32_t MDMA_C8IFCR;
  volatile uint32_t MDMA_C8ESR;
  volatile uint32_t MDMA_C8CR;
  volatile uint32_t MDMA_C8TCR;
  volatile uint32_t MDMA_C8BNDTR;
  volatile uint32_t MDMA_C8SAR;
  volatile uint32_t MDMA_C8DAR;
  volatile uint32_t MDMA_C8BRUR;
  volatile uint32_t MDMA_C8LAR;
  volatile uint32_t MDMA_C8TBR;
  volatile uint32_t RESERVED_26C;
  volatile uint32_t MDMA_C8MAR;
  volatile uint32_t MDMA_C8MDR;
  volatile uint32_t RESERVED_278[2];
  volatile uint32_t MDMA_C9ISR;
  volatile uint32_t MDMA_C9IFCR;
  volatile uint32_t MDMA_C9ESR;
  volatile uint32_t MDMA_C9CR;
  volatile uint32_t MDMA_C9TCR;
  volatile uint32_t MDMA_C9BNDTR;
  volatile uint32_t MDMA_C9SAR;
  volatile uint32_t MDMA_C9DAR;
  volatile uint32_t MDMA_C9BRUR;
  volatile uint32_t MDMA_C9LAR;
  volatile uint32_t MDMA_C9TBR;
  volatile uint32_t RESERVED_2AC;
  volatile uint32_t MDMA_C9MAR;
  volatile uint32_t MDMA_C9MDR;
  volatile uint32_t RESERVED_2B8[2];
  volatile uint32_t MDMA_C10ISR;
  volatile uint32_t MDMA_C10IFCR;
  volatile uint32_t MDMA_C10ESR;
  volatile uint32_t MDMA_C10CR;
  volatile uint32_t MDMA_C10TCR;
  volatile uint32_t MDMA_C10BNDTR;
  volatile uint32_t MDMA_C10SAR;
  volatile uint32_t MDMA_C10DAR;
  volatile uint32_t MDMA_C10BRUR;
  volatile uint32_t MDMA_C10LAR;
  volatile uint32_t MDMA_C10TBR;
  volatile uint32_t RESERVED_2EC;
  volatile uint32_t MDMA_C10MAR;
  volatile uint32_t MDMA_C10MDR;
  volatile uint32_t RESERVED_2F8[2];
  volatile uint32_t MDMA_C11ISR;
  volatile uint32_t MDMA_C11IFCR;
  volatile uint32_t MDMA_C11ESR;
  volatile uint32_t MDMA_C11CR;
  volatile uint32_t MDMA_C11TCR;
  volatile uint32_t MDMA_C11BNDTR;
  volatile uint32_t MDMA_C11SAR;
  volatile uint32_t MDMA_C11DAR;
  volatile uint32_t MDMA_C11BRUR;
  volatile uint32_t MDMA_C11LAR;
  volatile uint32_t MDMA_C11TBR;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t MDMA_C11MAR;
  volatile uint32_t MDMA_C11MDR;
  volatile uint32_t RESERVED_338[2];
  volatile uint32_t MDMA_C12ISR;
  volatile uint32_t MDMA_C12IFCR;
  volatile uint32_t MDMA_C12ESR;
  volatile uint32_t MDMA_C12CR;
  volatile uint32_t MDMA_C12TCR;
  volatile uint32_t MDMA_C12BNDTR;
  volatile uint32_t MDMA_C12SAR;
  volatile uint32_t MDMA_C12DAR;
  volatile uint32_t MDMA_C12BRUR;
  volatile uint32_t MDMA_C12LAR;
  volatile uint32_t MDMA_C12TBR;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t MDMA_C12MAR;
  volatile uint32_t MDMA_C12MDR;
  volatile uint32_t RESERVED_378[2];
  volatile uint32_t MDMA_C13ISR;
  volatile uint32_t MDMA_C13IFCR;
  volatile uint32_t MDMA_C13ESR;
  volatile uint32_t MDMA_C13CR;
  volatile uint32_t MDMA_C13TCR;
  volatile uint32_t MDMA_C13BNDTR;
  volatile uint32_t MDMA_C13SAR;
  volatile uint32_t MDMA_C13DAR;
  volatile uint32_t MDMA_C13BRUR;
  volatile uint32_t MDMA_C13LAR;
  volatile uint32_t MDMA_C13TBR;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t MDMA_C13MAR;
  volatile uint32_t MDMA_C13MDR;
  volatile uint32_t RESERVED_3B8[2];
  volatile uint32_t MDMA_C14ISR;
  volatile uint32_t MDMA_C14IFCR;
  volatile uint32_t MDMA_C14ESR;
  volatile uint32_t MDMA_C14CR;
  volatile uint32_t MDMA_C14TCR;
  volatile uint32_t MDMA_C14BNDTR;
  volatile uint32_t MDMA_C14SAR;
  volatile uint32_t MDMA_C14DAR;
  volatile uint32_t MDMA_C14BRUR;
  volatile uint32_t MDMA_C14LAR;
  volatile uint32_t MDMA_C14TBR;
  volatile uint32_t RESERVED_3EC;
  volatile uint32_t MDMA_C14MAR;
  volatile uint32_t MDMA_C14MDR;
  volatile uint32_t RESERVED_3F8[2];
  volatile uint32_t MDMA_C15ISR;
  volatile uint32_t MDMA_C15IFCR;
  volatile uint32_t MDMA_C15ESR;
  volatile uint32_t MDMA_C15CR;
  volatile uint32_t MDMA_C15TCR;
  volatile uint32_t MDMA_C15BNDTR;
  volatile uint32_t MDMA_C15SAR;
  volatile uint32_t MDMA_C15DAR;
  volatile uint32_t MDMA_C15BRUR;
  volatile uint32_t MDMA_C15LAR;
  volatile uint32_t MDMA_C15TBR;
  volatile uint32_t RESERVED_42C;
  volatile uint32_t MDMA_C15MAR;
  volatile uint32_t MDMA_C15MDR;
} zl_mdma_t;

#define ZL_MDMA ((zl_mdma_t *)0x52000000u)
typedef struct {
  volatile uint32_t QUADSPI_CR;
  volatile uint32_t QUADSPI_DCR;
  volatile uint32_t QUADSPI_SR;
  volatile uint32_t QUADSPI_FCR;
  volatile uint32_t QUADSPI_DLR;
  volatile uint32_t QUADSPI_CCR;
  volatile uint32_t QUADSPI_AR;
  volatile uint32_t QUADSPI_ABR;
  volatile uint32_t QUADSPI_DR;
  volatile uint32_t QUADSPI_PSMKR;
  volatile uint32_t QUADSPI_PSMAR;
  volatile uint32_t QUADSPI_PIR;
  volatile uint32_t QUADSPI_LPTR;
} zl_quadspi_t;

#define ZL_QUADSPI ((zl_quadspi_t *)0x52005000u)
typedef struct {
  volatile uint32_t RNG_CR;
  volatile uint32_t RNG_SR;
  volatile uint32_t RNG_DR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x48021800u)
typedef struct {
  volatile uint32_t RTC_TR;
  volatile uint32_t RTC_DR;
  volatile uint32_t RTC_CR;
  volatile uint32_t RTC_ISR;
  volatile uint32_t RTC_PRER;
  volatile uint32_t RTC_WUTR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t RTC_ALRMAR;
  volatile uint32_t RTC_ALRMBR;
  volatile uint32_t RTC_WPR;
  volatile uint32_t RTC_SSR;
  volatile uint32_t RTC_SHIFTR;
  volatile uint32_t RTC_TSTR;
  volatile uint32_t RTC_TSDR;
  volatile uint32_t RTC_TSSSR;
  volatile uint32_t RTC_CALR;
  volatile uint32_t RTC_TAMPCR;
  volatile uint32_t RTC_ALRMASSR;
  volatile uint32_t RTC_ALRMBSSR;
  volatile uint32_t RTC_OR;
  volatile uint32_t RTC_BKP0R;
  volatile uint32_t RTC_BKP1R;
  volatile uint32_t RTC_BKP2R;
  volatile uint32_t RTC_BKP3R;
  volatile uint32_t RTC_BKP4R;
  volatile uint32_t RTC_BKP5R;
  volatile uint32_t RTC_BKP6R;
  volatile uint32_t RTC_BKP7R;
  volatile uint32_t RTC_BKP8R;
  volatile uint32_t RTC_BKP9R;
  volatile uint32_t RTC_BKP10R;
  volatile uint32_t RTC_BKP11R;
  volatile uint32_t RTC_BKP12R;
  volatile uint32_t RTC_BKP13R;
  volatile uint32_t RTC_BKP14R;
  volatile uint32_t RTC_BKP15R;
  volatile uint32_t RTC_BKP16R;
  volatile uint32_t RTC_BKP17R;
  volatile uint32_t RTC_BKP18R;
  volatile uint32_t RTC_BKP19R;
  volatile uint32_t RTC_BKP20R;
  volatile uint32_t RTC_BKP21R;
  volatile uint32_t RTC_BKP22R;
  volatile uint32_t RTC_BKP23R;
  volatile uint32_t RTC_BKP24R;
  volatile uint32_t RTC_BKP25R;
  volatile uint32_t RTC_BKP26R;
  volatile uint32_t RTC_BKP27R;
  volatile uint32_t RTC_BKP28R;
  volatile uint32_t RTC_BKP29R;
  volatile uint32_t RTC_BKP30R;
  volatile uint32_t RTC_BKP31R;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x58004000u)
typedef struct {
  volatile uint32_t SAI_GCR;
  volatile uint32_t SAI_ACR1;
  volatile uint32_t SAI_ACR2;
  volatile uint32_t SAI_AFRCR;
  volatile uint32_t SAI_ASLOTR;
  volatile uint32_t SAI_AIM;
  volatile uint32_t SAI_ASR;
  volatile uint32_t SAI_ACLRFR;
  volatile uint32_t SAI_ADR;
  volatile uint32_t SAI_BCR1;
  volatile uint32_t SAI_BCR2;
  volatile uint32_t SAI_BFRCR;
  volatile uint32_t SAI_BSLOTR;
  volatile uint32_t SAI_BIM;
  volatile uint32_t SAI_BSR;
  volatile uint32_t SAI_BCLRFR;
  volatile uint32_t SAI_BDR;
  volatile uint32_t SAI_PDMCR;
  volatile uint32_t SAI_PDMDLY;
} zl_sai4_t;

#define ZL_SAI4 ((zl_sai4_t *)0x58005400u)
#define ZL_SAI1 ((zl_sai4_t *)0x40015800u)
#define ZL_SAI2 ((zl_sai4_t *)0x40015C00u)
#define ZL_SAI3 ((zl_sai4_t *)0x40016000u)
typedef struct {
  volatile uint32_t SDMMC_POWER;
  volatile uint32_t SDMMC_CLKCR;
  volatile uint32_t SDMMC_ARGR;
  volatile uint32_t SDMMC_CMDR;
  volatile uint32_t RESPCMDR;
  volatile uint32_t SDMMC_RESP1R;
  volatile uint32_t SDMMC_RESP2R;
  volatile uint32_t SDMMC_RESP3R;
  volatile uint32_t SDMMC_RESP4R;
  volatile uint32_t SDMMC_DTIMER;
  volatile uint32_t SDMMC_DLENR;
  volatile uint32_t SDMMC_DCTRL;
  volatile uint32_t SDMMC_DCNTR;
  volatile uint32_t SDMMC_STAR;
  volatile uint32_t SDMMC_ICR;
  volatile uint32_t SDMMC_MASKR;
  volatile uint32_t SDMMC_ACKTIMER;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t SDMMC_IDMACTRLR;
  volatile uint32_t SDMMC_IDMABSIZER;
  volatile uint32_t SDMMC_IDMABASE0R;
  volatile uint32_t SDMMC_IDMABASE1R;
  volatile uint32_t RESERVED_60[8];
  volatile uint32_t SDMMC_FIFOR;
} zl_sdmmc1_t;

#define ZL_SDMMC1 ((zl_sdmmc1_t *)0x52007000u)
typedef struct {
  volatile uint32_t VREFBUF_CSR;
  volatile uint32_t VREFBUF_CCR;
} zl_vrefbuf_t;

#define ZL_VREFBUF ((zl_vrefbuf_t *)0x58003C00u)
typedef struct {
  volatile uint32_t IWDG_KR;
  volatile uint32_t IWDG_PR;
  volatile uint32_t IWDG_RLR;
  volatile uint32_t IWDG_SR;
  volatile uint32_t IWDG_WINR;
} zl_iwdg1_t;

#define ZL_IWDG1 ((zl_iwdg1_t *)0x58004800u)
#define ZL_IWDG2 ((zl_iwdg1_t *)0x58004C00u)
typedef struct {
  volatile uint32_t WWDG_CR;
  volatile uint32_t WWDG_CFR;
  volatile uint32_t WWDG_SR;
} zl_wwdg1_t;

#define ZL_WWDG1 ((zl_wwdg1_t *)0x40002C00u)
#define ZL_WWDG2 ((zl_wwdg1_t *)0x50003000u)
typedef struct {
  volatile uint32_t PWR_CR1;
  volatile uint32_t PWR_CSR1;
  volatile uint32_t PWR_CR2;
  volatile uint32_t PWR_CR3;
  volatile uint32_t PWR_CPUCR;
  volatile uint32_t RESERVED_14;
  volatile uint32_t PWR_D3CR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t PWR_WKUPCR;
  volatile uint32_t PWR_WKUPFR;
  volatile uint32_t PWR_WKUPEPR;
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
  volatile uint32_t L1CR;
  volatile uint32_t L1WHPCR;
  volatile uint32_t L1WVPCR;
  volatile uint32_t L1CKCR;
  volatile uint32_t L1PFCR;
  volatile uint32_t L1CACR;
  volatile uint32_t L1DCCR;
  volatile uint32_t L1BFCR;
  volatile uint32_t RESERVED_A4[2];
  volatile uint32_t L1CFBAR;
  volatile uint32_t L1CFBLR;
  volatile uint32_t L1CFBLNR;
  volatile uint32_t RESERVED_B8[3];
  volatile uint32_t L1CLUTWR;
  volatile uint32_t RESERVED_C8[15];
  volatile uint32_t L2CR;
  volatile uint32_t L2WHPCR;
  volatile uint32_t L2WVPCR;
  volatile uint32_t L2CKCR;
  volatile uint32_t L2PFCR;
  volatile uint32_t L2CACR;
  volatile uint32_t L2DCCR;
  volatile uint32_t L2BFCR;
  volatile uint32_t RESERVED_124[2];
  volatile uint32_t L2CFBAR;
  volatile uint32_t L2CFBLR;
  volatile uint32_t L2CFBLNR;
  volatile uint32_t RESERVED_138[3];
  volatile uint32_t L2CLUTWR;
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
  union {
    volatile uint32_t CR;
    volatile uint32_t CCR;
  };
  volatile uint32_t CFGR;
  volatile uint32_t CFGR2;
  volatile uint32_t SMPR1;
  volatile uint32_t SMPR2;
  volatile uint32_t PCSEL;
  volatile uint32_t LTR1;
  volatile uint32_t LHTR1;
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
#define ZL_ADC1_2 ((zl_adc3_t *)0x40022000u)
typedef struct {
  volatile uint32_t DMAMUX1_C0CR;
  volatile uint32_t DMAMUX1_C1CR;
  volatile uint32_t DMAMUX1_C2CR;
  volatile uint32_t DMAMUX1_C3CR;
  volatile uint32_t DMAMUX1_C4CR;
  volatile uint32_t DMAMUX1_C5CR;
  volatile uint32_t DMAMUX1_C6CR;
  volatile uint32_t DMAMUX1_C7CR;
  volatile uint32_t DMAMUX1_C8CR;
  volatile uint32_t DMAMUX1_C9CR;
  volatile uint32_t DMAMUX1_C10CR;
  volatile uint32_t DMAMUX1_C11CR;
  volatile uint32_t DMAMUX1_C12CR;
  volatile uint32_t DMAMUX1_C13CR;
  volatile uint32_t DMAMUX1_C14CR;
  volatile uint32_t DMAMUX1_C15CR;
  volatile uint32_t RESERVED_40[16];
  volatile uint32_t DMAMUX1_CSR;
  volatile uint32_t DMAMUX1_CFR;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t DMAMUX1_RG0CR;
  volatile uint32_t DMAMUX1_RG1CR;
  volatile uint32_t DMAMUX1_RG2CR;
  volatile uint32_t DMAMUX1_RG3CR;
  volatile uint32_t DMAMUX1_RG4CR;
  volatile uint32_t DMAMUX1_RG5CR;
  volatile uint32_t DMAMUX1_RG6CR;
  volatile uint32_t DMAMUX1_RG7CR;
  volatile uint32_t RESERVED_120[8];
  volatile uint32_t DMAMUX1_RGSR;
  volatile uint32_t DMAMUX1_RGCFR;
} zl_dmamux1_t;

#define ZL_DMAMUX1 ((zl_dmamux1_t *)0x40020800u)
typedef struct {
  volatile uint32_t DR;
  volatile uint32_t IDR;
  volatile uint32_t CR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t INIT;
  volatile uint32_t POL;
} zl_crc_t;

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
  volatile uint32_t LPTIM_CFGR2;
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
  volatile uint32_t RESERVED_10[2];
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
  volatile uint32_t RESERVED_2C[62];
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
  volatile uint32_t C1IMR1;
  volatile uint32_t C1EMR1;
  volatile uint32_t C1PR1;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t C1IMR2;
  volatile uint32_t C1EMR2;
  volatile uint32_t C1PR2;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t C1IMR3;
  volatile uint32_t C1EMR3;
  volatile uint32_t C1PR3;
  volatile uint32_t RESERVED_AC[5];
  volatile uint32_t C2IMR1;
  volatile uint32_t C2EMR1;
  volatile uint32_t C2PR1;
  volatile uint32_t RESERVED_CC;
  volatile uint32_t C2IMR2;
  volatile uint32_t C2EMR2;
  volatile uint32_t C2PR2;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t C2IMR3;
  volatile uint32_t C2EMR3;
  volatile uint32_t C2PR3;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x58000000u)
typedef struct {
  volatile uint32_t CH0CFGR1;
  volatile uint32_t CH0CFGR2;
  volatile uint32_t CH0AWSCDR;
  volatile uint32_t CH0WDATR;
  volatile uint32_t CH0DATINR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t CH1CFGR1;
  volatile uint32_t CH1CFGR2;
  volatile uint32_t CH1AWSCDR;
  volatile uint32_t CH1WDATR;
  volatile uint32_t CH1DATINR;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CH2CFGR1;
  volatile uint32_t CH2CFGR2;
  volatile uint32_t CH2AWSCDR;
  volatile uint32_t CH2WDATR;
  volatile uint32_t CH2DATINR;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t CH3CFGR1;
  volatile uint32_t CH3CFGR2;
  volatile uint32_t CH3AWSCDR;
  volatile uint32_t CH3WDATR;
  volatile uint32_t CH3DATINR;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t CH4CFGR1;
  volatile uint32_t CH4CFGR2;
  volatile uint32_t CH4AWSCDR;
  volatile uint32_t CH4WDATR;
  volatile uint32_t CH4DATINR;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t CH5CFGR1;
  volatile uint32_t CH5CFGR2;
  volatile uint32_t CH5AWSCDR;
  volatile uint32_t CH5WDATR;
  volatile uint32_t CH5DATINR;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t CH6CFGR1;
  volatile uint32_t CH6CFGR2;
  volatile uint32_t CH6AWSCDR;
  volatile uint32_t CH6WDATR;
  volatile uint32_t CH6DATINR;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t CH7CFGR1;
  volatile uint32_t CH7CFGR2;
  volatile uint32_t CH7AWSCDR;
  volatile uint32_t CH7WDATR;
  volatile uint32_t CH7DATINR;
  volatile uint32_t RESERVED_F4[3];
  volatile uint32_t FLT0CR1;
  volatile uint32_t FLT0CR2;
  volatile uint32_t FLT0ISR;
  volatile uint32_t FLT0ICR;
  volatile uint32_t FLT0JCHGR;
  volatile uint32_t FLT0FCR;
  volatile uint32_t FLT0JDATAR;
  volatile uint32_t FLT0RDATAR;
  volatile uint32_t FLT0AWHTR;
  volatile uint32_t FLT0AWLTR;
  volatile uint32_t FLT0AWSR;
  volatile uint32_t FLT0AWCFR;
  volatile uint32_t FLT0EXMAX;
  volatile uint32_t FLT0EXMIN;
  volatile uint32_t FLT0CNVTIMR;
  volatile uint32_t RESERVED_13C[17];
  volatile uint32_t FLT1CR1;
  volatile uint32_t FLT1CR2;
  volatile uint32_t FLT1ISR;
  volatile uint32_t FLT1ICR;
  volatile uint32_t FLT1JCHGR;
  volatile uint32_t FLT1FCR;
  volatile uint32_t FLT1JDATAR;
  volatile uint32_t FLT1RDATAR;
  volatile uint32_t RESERVED_1A0;
  volatile uint32_t FLT1AWLTR;
  volatile uint32_t FLT1AWSR;
  union {
    volatile uint32_t FLT1AWHTR;
    volatile uint32_t FLT1AWCFR;
  };
  volatile uint32_t FLT1EXMAX;
  volatile uint32_t FLT1EXMIN;
  volatile uint32_t FLT1CNVTIMR;
  volatile uint32_t RESERVED_1BC[17];
  volatile uint32_t FLT2CR1;
  volatile uint32_t FLT2CR2;
  volatile uint32_t FLT2ISR;
  volatile uint32_t FLT2ICR;
  volatile uint32_t FLT2JCHGR;
  volatile uint32_t FLT2FCR;
  volatile uint32_t FLT2JDATAR;
  volatile uint32_t FLT2RDATAR;
  volatile uint32_t FLT2AWHTR;
  volatile uint32_t FLT2AWLTR;
  volatile uint32_t FLT2AWSR;
  volatile uint32_t FLT2AWCFR;
  volatile uint32_t FLT2EXMAX;
  volatile uint32_t FLT2EXMIN;
  volatile uint32_t FLT2CNVTIMR;
  volatile uint32_t RESERVED_23C[17];
  volatile uint32_t FLT3CR1;
  volatile uint32_t FLT3CR2;
  volatile uint32_t FLT3ISR;
  volatile uint32_t FLT3ICR;
  volatile uint32_t FLT3JCHGR;
  volatile uint32_t FLT3FCR;
  volatile uint32_t FLT3JDATAR;
  volatile uint32_t FLT3RDATAR;
  volatile uint32_t FLT3AWHTR;
  volatile uint32_t FLT3AWLTR;
  volatile uint32_t FLT3AWSR;
  volatile uint32_t FLT3AWCFR;
  volatile uint32_t FLT3EXMAX;
  volatile uint32_t FLT3EXMIN;
  volatile uint32_t FLT3CNVTIMR;
} zl_dfsdm_t;

#define ZL_DFSDM ((zl_dfsdm_t *)0x40017000u)
typedef struct {
  volatile uint32_t CTR;
} zl_art_t;

#define ZL_ART ((zl_art_t *)0x40024400u)
typedef struct {
  volatile uint32_t FDCAN_CREL;
  volatile uint32_t FDCAN_ENDN;
  volatile uint32_t RESERVED_8;
  volatile uint32_t FDCAN_DBTP;
  volatile uint32_t FDCAN_TEST;
  volatile uint32_t FDCAN_RWD;
  volatile uint32_t FDCAN_CCCR;
  volatile uint32_t FDCAN_NBTP;
  volatile uint32_t FDCAN_TSCC;
  volatile uint32_t FDCAN_TSCV;
  volatile uint32_t FDCAN_TOCC;
  volatile uint32_t FDCAN_TOCV;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t FDCAN_ECR;
  volatile uint32_t FDCAN_PSR;
  volatile uint32_t FDCAN_TDCR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t FDCAN_IR;
  volatile uint32_t FDCAN_IE;
  volatile uint32_t FDCAN_ILS;
  volatile uint32_t FDCAN_ILE;
  volatile uint32_t RESERVED_60[8];
  volatile uint32_t FDCAN_GFC;
  volatile uint32_t FDCAN_SIDFC;
  volatile uint32_t FDCAN_XIDFC;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t FDCAN_XIDAM;
  volatile uint32_t FDCAN_HPMS;
  volatile uint32_t FDCAN_NDAT1;
  volatile uint32_t FDCAN_NDAT2;
  volatile uint32_t FDCAN_RXF0C;
  volatile uint32_t FDCAN_RXF0S;
  volatile uint32_t FDCAN_RXF0A;
  volatile uint32_t FDCAN_RXBC;
  volatile uint32_t FDCAN_RXF1C;
  volatile uint32_t FDCAN_RXF1S;
  volatile uint32_t FDCAN_RXF1A;
  volatile uint32_t FDCAN_RXESC;
  volatile uint32_t FDCAN_TXBC;
  volatile uint32_t FDCAN_TXFQS;
  volatile uint32_t FDCAN_TXESC;
  volatile uint32_t FDCAN_TXBRP;
  volatile uint32_t FDCAN_TXBAR;
  volatile uint32_t FDCAN_TXBCR;
  volatile uint32_t FDCAN_TXBTO;
  volatile uint32_t FDCAN_TXBCF;
  volatile uint32_t FDCAN_TXBTIE;
  volatile uint32_t FDCAN_TXBCIE;
  volatile uint32_t RESERVED_E8[2];
  volatile uint32_t FDCAN_TXEFC;
  volatile uint32_t FDCAN_TXEFS;
  volatile uint32_t FDCAN_TXEFA;
  volatile uint32_t RESERVED_FC;
  volatile uint32_t FDCAN_TTTMC;
  volatile uint32_t FDCAN_TTRMC;
  volatile uint32_t FDCAN_TTOCF;
  volatile uint32_t FDCAN_TTMLM;
  volatile uint32_t FDCAN_TURCF;
  volatile uint32_t FDCAN_TTOCN;
  volatile uint32_t CAN_TTGTP;
  volatile uint32_t FDCAN_TTTMK;
  volatile uint32_t FDCAN_TTIR;
  volatile uint32_t FDCAN_TTIE;
  volatile uint32_t FDCAN_TTILS;
  volatile uint32_t FDCAN_TTOST;
  volatile uint32_t FDCAN_TURNA;
  volatile uint32_t FDCAN_TTLGT;
  volatile uint32_t FDCAN_TTCTC;
  volatile uint32_t FDCAN_TTCPT;
  volatile uint32_t FDCAN_TTCSM;
  volatile uint32_t RESERVED_144[111];
  volatile uint32_t FDCAN_TTTS;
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

#define ZL_TIM15 ((zl_tim15_t *)0x40014000u)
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
} zl_tim2_t;

#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
#define ZL_TIM3 ((zl_tim2_t *)0x40000400u)
#define ZL_TIM4 ((zl_tim2_t *)0x40000800u)
#define ZL_TIM5 ((zl_tim2_t *)0x40000C00u)
#define ZL_TIM12 ((zl_tim2_t *)0x40001800u)
#define ZL_TIM13 ((zl_tim2_t *)0x40001C00u)
#define ZL_TIM14 ((zl_tim2_t *)0x40002000u)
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

#define ZL_TIM6 ((zl_tim6_t *)0x40001000u)
#define ZL_TIM7 ((zl_tim6_t *)0x40001400u)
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
  volatile uint32_t CRR6;
  volatile uint32_t AF1;
  volatile uint32_t AF2;
  volatile uint32_t TISEL;
} zl_tim1_t;

#define ZL_TIM1 ((zl_tim1_t *)0x40010000u)
#define ZL_TIM8 ((zl_tim1_t *)0x40010400u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t MISR;
  volatile uint32_t MICR;
  volatile uint32_t MDIER4;
  volatile uint32_t MCNTR;
  volatile uint32_t MPER;
  volatile uint32_t MREP;
  volatile uint32_t MCMP1R;
  volatile uint32_t RESERVED_20;
  volatile uint32_t MCMP2R;
  volatile uint32_t MCMP3R;
  volatile uint32_t MCMP4R;
} zl_hrtim_master_t;

#define ZL_HRTIM_Master ((zl_hrtim_master_t *)0x40017400u)
typedef struct {
  volatile uint32_t TIMACR;
  volatile uint32_t TIMAISR;
  volatile uint32_t TIMAICR;
  volatile uint32_t TIMADIER5;
  volatile uint32_t CNTAR;
  volatile uint32_t PERAR;
  volatile uint32_t REPAR;
  volatile uint32_t CMP1AR;
  volatile uint32_t CMP1CAR;
  volatile uint32_t CMP2AR;
  volatile uint32_t CMP3AR;
  volatile uint32_t CMP4AR;
  volatile uint32_t CPT1AR;
  volatile uint32_t CPT2AR;
  volatile uint32_t DTAR;
  volatile uint32_t SETA1R;
  volatile uint32_t RSTA1R;
  volatile uint32_t SETA2R;
  volatile uint32_t RSTA2R;
  volatile uint32_t EEFAR1;
  volatile uint32_t EEFAR2;
  volatile uint32_t RSTAR;
  volatile uint32_t CHPAR;
  volatile uint32_t CPT1ACR;
  volatile uint32_t CPT2ACR;
  volatile uint32_t OUTAR;
  volatile uint32_t FLTAR;
} zl_hrtim_tima_t;

#define ZL_HRTIM_TIMA ((zl_hrtim_tima_t *)0x40017480u)
typedef struct {
  volatile uint32_t TIMBCR;
  volatile uint32_t TIMBISR;
  volatile uint32_t TIMBICR;
  volatile uint32_t TIMBDIER5;
  volatile uint32_t CNTR;
  volatile uint32_t PERBR;
  volatile uint32_t REPBR;
  volatile uint32_t CMP1BR;
  volatile uint32_t CMP1CBR;
  volatile uint32_t CMP2BR;
  volatile uint32_t CMP3BR;
  volatile uint32_t CMP4BR;
  volatile uint32_t CPT1BR;
  volatile uint32_t CPT2BR;
  volatile uint32_t DTBR;
  volatile uint32_t SETB1R;
  volatile uint32_t RSTB1R;
  volatile uint32_t SETB2R;
  volatile uint32_t RSTB2R;
  volatile uint32_t EEFBR1;
  volatile uint32_t EEFBR2;
  volatile uint32_t RSTBR;
  volatile uint32_t CHPBR;
  volatile uint32_t CPT1BCR;
  volatile uint32_t CPT2BCR;
  volatile uint32_t OUTBR;
  volatile uint32_t FLTBR;
} zl_hrtim_timb_t;

#define ZL_HRTIM_TIMB ((zl_hrtim_timb_t *)0x40017500u)
typedef struct {
  volatile uint32_t TIMCCR;
  volatile uint32_t TIMCISR;
  volatile uint32_t TIMCICR;
  volatile uint32_t TIMCDIER5;
  volatile uint32_t CNTCR;
  volatile uint32_t PERCR;
  volatile uint32_t REPCR;
  volatile uint32_t CMP1CR;
  volatile uint32_t CMP1CCR;
  volatile uint32_t CMP2CR;
  volatile uint32_t CMP3CR;
  volatile uint32_t CMP4CR;
  volatile uint32_t CPT1CR;
  volatile uint32_t CPT2CR;
  volatile uint32_t DTCR;
  volatile uint32_t SETC1R;
  volatile uint32_t RSTC1R;
  volatile uint32_t SETC2R;
  volatile uint32_t RSTC2R;
  volatile uint32_t EEFCR1;
  volatile uint32_t EEFCR2;
  volatile uint32_t RSTCR;
  volatile uint32_t CHPCR;
  volatile uint32_t CPT1CCR;
  volatile uint32_t CPT2CCR;
  volatile uint32_t OUTCR;
  volatile uint32_t FLTCR;
} zl_hrtim_timc_t;

#define ZL_HRTIM_TIMC ((zl_hrtim_timc_t *)0x40017580u)
typedef struct {
  volatile uint32_t TIMDCR;
  volatile uint32_t TIMDISR;
  volatile uint32_t TIMDICR;
  volatile uint32_t TIMDDIER5;
  volatile uint32_t CNTDR;
  volatile uint32_t PERDR;
  volatile uint32_t REPDR;
  volatile uint32_t CMP1DR;
  volatile uint32_t CMP1CDR;
  volatile uint32_t CMP2DR;
  volatile uint32_t CMP3DR;
  volatile uint32_t CMP4DR;
  volatile uint32_t CPT1DR;
  volatile uint32_t CPT2DR;
  volatile uint32_t DTDR;
  volatile uint32_t SETD1R;
  volatile uint32_t RSTD1R;
  volatile uint32_t SETD2R;
  volatile uint32_t RSTD2R;
  volatile uint32_t EEFDR1;
  volatile uint32_t EEFDR2;
  volatile uint32_t RSTDR;
  volatile uint32_t CHPDR;
  volatile uint32_t CPT1DCR;
  volatile uint32_t CPT2DCR;
  volatile uint32_t OUTDR;
  volatile uint32_t FLTDR;
} zl_hrtim_timd_t;

#define ZL_HRTIM_TIMD ((zl_hrtim_timd_t *)0x40017600u)
typedef struct {
  volatile uint32_t TIMECR;
  volatile uint32_t TIMEISR;
  volatile uint32_t TIMEICR;
  volatile uint32_t TIMEDIER5;
  volatile uint32_t CNTER;
  volatile uint32_t PERER;
  volatile uint32_t REPER;
  volatile uint32_t CMP1ER;
  volatile uint32_t CMP1CER;
  volatile uint32_t CMP2ER;
  volatile uint32_t CMP3ER;
  volatile uint32_t CMP4ER;
  volatile uint32_t CPT1ER;
  volatile uint32_t CPT2ER;
  volatile uint32_t DTER;
  volatile uint32_t SETE1R;
  volatile uint32_t RSTE1R;
  volatile uint32_t SETE2R;
  volatile uint32_t RSTE2R;
  volatile uint32_t EEFER1;
  volatile uint32_t EEFER2;
  volatile uint32_t RSTER;
  volatile uint32_t CHPER;
  volatile uint32_t CPT1ECR;
  volatile uint32_t CPT2ECR;
  volatile uint32_t OUTER;
  volatile uint32_t FLTER;
} zl_hrtim_time_t;

#define ZL_HRTIM_TIME ((zl_hrtim_time_t *)0x40017680u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t DIN;
  volatile uint32_t STR;
  volatile uint32_t HR0;
  volatile uint32_t HR1;
  volatile uint32_t HR2;
  volatile uint32_t HR3;
  volatile uint32_t HR4;
  volatile uint32_t IMR;
  volatile uint32_t SR;
  volatile uint32_t RESERVED_28[52];
  volatile uint32_t CSR0;
  volatile uint32_t CSR1;
  volatile uint32_t CSR2;
  volatile uint32_t CSR3;
  volatile uint32_t CSR4;
  volatile uint32_t CSR5;
  volatile uint32_t CSR6;
  volatile uint32_t CSR7;
  volatile uint32_t CSR8;
  volatile uint32_t CSR9;
  volatile uint32_t CSR10;
  volatile uint32_t CSR11;
  volatile uint32_t CSR12;
  volatile uint32_t CSR13;
  volatile uint32_t CSR14;
  volatile uint32_t CSR15;
  volatile uint32_t CSR16;
  volatile uint32_t CSR17;
  volatile uint32_t CSR18;
  volatile uint32_t CSR19;
  volatile uint32_t CSR20;
  volatile uint32_t CSR21;
  volatile uint32_t CSR22;
  volatile uint32_t CSR23;
  volatile uint32_t CSR24;
  volatile uint32_t CSR25;
  volatile uint32_t CSR26;
  volatile uint32_t CSR27;
  volatile uint32_t CSR28;
  volatile uint32_t CSR29;
  volatile uint32_t CSR30;
  volatile uint32_t CSR31;
  volatile uint32_t CSR32;
  volatile uint32_t CSR33;
  volatile uint32_t CSR34;
  volatile uint32_t CSR35;
  volatile uint32_t CSR36;
  volatile uint32_t CSR37;
  volatile uint32_t CSR38;
  volatile uint32_t CSR39;
  volatile uint32_t CSR40;
  volatile uint32_t CSR41;
  volatile uint32_t CSR42;
  volatile uint32_t CSR43;
  volatile uint32_t CSR44;
  volatile uint32_t CSR45;
  volatile uint32_t CSR46;
  volatile uint32_t CSR47;
  volatile uint32_t CSR48;
  volatile uint32_t CSR49;
  volatile uint32_t CSR50;
  volatile uint32_t CSR51;
  volatile uint32_t CSR52;
  volatile uint32_t CSR53;
  volatile uint32_t RESERVED_1D0[80];
  volatile uint32_t HASH_HR0;
  volatile uint32_t HASH_HR1;
  volatile uint32_t HASH_HR2;
  volatile uint32_t HASH_HR3;
  volatile uint32_t HASH_HR4;
  volatile uint32_t HASH_HR5;
  volatile uint32_t HASH_HR6;
  volatile uint32_t HASH_HR7;
} zl_hash_t;

#define ZL_HASH ((zl_hash_t *)0x48021400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DIN;
  volatile uint32_t DOUT;
  volatile uint32_t DMACR;
  volatile uint32_t IMSCR;
  volatile uint32_t RISR;
  volatile uint32_t MISR;
  volatile uint32_t K0LR;
  volatile uint32_t K0RR;
  volatile uint32_t K1LR;
  volatile uint32_t K1RR;
  volatile uint32_t K2LR;
  volatile uint32_t K2RR;
  volatile uint32_t K3LR;
  volatile uint32_t K3RR;
  volatile uint32_t IV0LR;
  volatile uint32_t IV0RR;
  volatile uint32_t IV1LR;
  volatile uint32_t IV1RR;
  volatile uint32_t CSGCMCCM0R;
  volatile uint32_t CSGCMCCM1R;
  volatile uint32_t CSGCMCCM2R;
  volatile uint32_t CSGCMCCM3R;
  volatile uint32_t CSGCMCCM4R;
  volatile uint32_t CSGCMCCM5R;
  volatile uint32_t CSGCMCCM6R;
  volatile uint32_t CSGCMCCM7R;
  volatile uint32_t CSGCM0R;
  volatile uint32_t CSGCM1R;
  volatile uint32_t CSGCM2R;
  volatile uint32_t CSGCM3R;
  volatile uint32_t CSGCM4R;
  volatile uint32_t CSGCM5R;
  volatile uint32_t CSGCM6R;
  volatile uint32_t CSGCM7R;
} zl_cryp_t;

#define ZL_CRYP ((zl_cryp_t *)0x48021000u)
typedef struct {
  volatile uint32_t LISR;
  volatile uint32_t HISR;
  volatile uint32_t LIFCR;
  volatile uint32_t HIFCR;
  volatile uint32_t S0CR;
  volatile uint32_t S0NDTR;
  volatile uint32_t S0PAR;
  volatile uint32_t S0M0AR;
  volatile uint32_t S0M1AR;
  volatile uint32_t S0FCR;
  volatile uint32_t S1CR;
  volatile uint32_t S1NDTR;
  volatile uint32_t S1PAR;
  volatile uint32_t S1M0AR;
  volatile uint32_t S1M1AR;
  volatile uint32_t S1FCR;
  volatile uint32_t S2CR;
  volatile uint32_t S2NDTR;
  volatile uint32_t S2PAR;
  volatile uint32_t S2M0AR;
  volatile uint32_t S2M1AR;
  volatile uint32_t S2FCR;
  volatile uint32_t S3CR;
  volatile uint32_t S3NDTR;
  volatile uint32_t S3PAR;
  volatile uint32_t S3M0AR;
  volatile uint32_t S3M1AR;
  volatile uint32_t S3FCR;
  volatile uint32_t S4CR;
  volatile uint32_t S4NDTR;
  volatile uint32_t S4PAR;
  volatile uint32_t S4M0AR;
  volatile uint32_t S4M1AR;
  volatile uint32_t S4FCR;
  volatile uint32_t S5CR;
  volatile uint32_t S5NDTR;
  volatile uint32_t S5PAR;
  volatile uint32_t S5M0AR;
  volatile uint32_t S5M1AR;
  volatile uint32_t S5FCR;
  volatile uint32_t S6CR;
  volatile uint32_t S6NDTR;
  volatile uint32_t S6PAR;
  volatile uint32_t S6M0AR;
  volatile uint32_t S6M1AR;
  volatile uint32_t S6FCR;
  volatile uint32_t S7CR;
  volatile uint32_t S7NDTR;
  volatile uint32_t S7PAR;
  volatile uint32_t S7M0AR;
  volatile uint32_t S7M1AR;
  volatile uint32_t S7FCR;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
#define ZL_DMA2 ((zl_dma1_t *)0x40020400u)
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
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40011000u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
#define ZL_UART5 ((zl_usart1_t *)0x40005000u)
#define ZL_USART6 ((zl_usart1_t *)0x40011400u)
#define ZL_UART7 ((zl_usart1_t *)0x40007800u)
#define ZL_UART8 ((zl_usart1_t *)0x40007C00u)
#define ZL_USART3 ((zl_usart1_t *)0x40004800u)
#define ZL_UART4 ((zl_usart1_t *)0x40004C00u)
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
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
  volatile uint32_t OENR;
  volatile uint32_t DISR;
  volatile uint32_t ODSR;
  volatile uint32_t BMCR;
  volatile uint32_t BMTRG;
  volatile uint32_t BMCMPR6;
  volatile uint32_t BMPER;
  volatile uint32_t EECR1;
  volatile uint32_t EECR2;
  volatile uint32_t EECR3;
  volatile uint32_t ADC1R;
  volatile uint32_t ADC2R;
  volatile uint32_t ADC3R;
  volatile uint32_t ADC4R;
  volatile uint32_t DLLCR;
  volatile uint32_t FLTINR1;
  volatile uint32_t FLTINR2;
  volatile uint32_t BDMUPDR;
  volatile uint32_t BDTxUPR;
  volatile uint32_t RESERVED_60[4];
  volatile uint32_t BDMADR;
} zl_hrtim_common_t;

#define ZL_HRTIM_Common ((zl_hrtim_common_t *)0x40017780u)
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
  volatile uint32_t RESERVED_BD4[11];
  volatile uint32_t MTLOMR;
  volatile uint32_t RESERVED_C04[7];
  volatile uint32_t MTLISR;
  volatile uint32_t RESERVED_C24[55];
  volatile uint32_t MTLTxQOMR;
  volatile uint32_t MTLTxQUR;
  volatile uint32_t MTLTxQDR;
  volatile uint32_t RESERVED_D0C[8];
  volatile uint32_t MTLQICSR;
  volatile uint32_t MTLRxQOMR;
  volatile uint32_t MTLRxQMPOCR;
  volatile uint32_t MTLRxQDR;
  volatile uint32_t RESERVED_D3C[177];
  volatile uint32_t DMAMR;
  volatile uint32_t DMASBMR;
  volatile uint32_t DMAISR;
  volatile uint32_t DMADSR;
  volatile uint32_t RESERVED_1010[60];
  volatile uint32_t DMACCR;
  volatile uint32_t DMACTxCR;
  volatile uint32_t DMACRxCR;
  volatile uint32_t RESERVED_110C[2];
  volatile uint32_t DMACTxDLAR;
  volatile uint32_t RESERVED_1118;
  volatile uint32_t DMACRxDLAR;
  volatile uint32_t DMACTxDTPR;
  volatile uint32_t RESERVED_1124;
  volatile uint32_t DMACRxDTPR;
  volatile uint32_t DMACTxRLR;
  volatile uint32_t DMACRxRLR;
  volatile uint32_t DMACIER;
  volatile uint32_t DMACRxIWTR;
  volatile uint32_t RESERVED_113C[2];
  volatile uint32_t DMACCATxDR;
  volatile uint32_t RESERVED_1148;
  volatile uint32_t DMACCARxDR;
  volatile uint32_t RESERVED_1150;
  volatile uint32_t DMACCATxBR;
  volatile uint32_t RESERVED_1158;
  volatile uint32_t DMACCARxBR;
  volatile uint32_t DMACSR;
  volatile uint32_t RESERVED_1164[2];
  volatile uint32_t DMACMFCR;
} zl_ethernet_mac_t;

#define ZL_Ethernet_MAC ((zl_ethernet_mac_t *)0x40028000u)
typedef struct {
  volatile uint32_t OTG_HS_HCFG;
  volatile uint32_t OTG_HS_HFIR;
  volatile uint32_t OTG_HS_HFNUM;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OTG_HS_HPTXSTS;
  volatile uint32_t OTG_HS_HAINT;
  volatile uint32_t OTG_HS_HAINTMSK;
  volatile uint32_t RESERVED_1C[9];
  volatile uint32_t OTG_HS_HPRT;
  volatile uint32_t RESERVED_44[47];
  volatile uint32_t OTG_HS_HCCHAR0;
  volatile uint32_t OTG_HS_HCSPLT0;
  volatile uint32_t OTG_HS_HCINT0;
  volatile uint32_t OTG_HS_HCINTMSK0;
  union {
    volatile uint32_t OTG_HS_HCTSIZ0;
    volatile uint32_t OTG_HS_HCTSIZSG0;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA0;
    volatile uint32_t OTG_HS_HCDMASG0;
  };
  volatile uint32_t RESERVED_118[2];
  volatile uint32_t OTG_HS_HCCHAR1;
  volatile uint32_t OTG_HS_HCSPLT1;
  volatile uint32_t OTG_HS_HCINT1;
  volatile uint32_t OTG_HS_HCINTMSK1;
  union {
    volatile uint32_t OTG_HS_HCTSIZ1;
    volatile uint32_t OTG_HS_HCTSIZSG1;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA1;
    volatile uint32_t OTG_HS_HCDMASG1;
  };
  volatile uint32_t RESERVED_138[2];
  volatile uint32_t OTG_HS_HCCHAR2;
  volatile uint32_t OTG_HS_HCSPLT2;
  volatile uint32_t OTG_HS_HCINT2;
  volatile uint32_t OTG_HS_HCINTMSK2;
  union {
    volatile uint32_t OTG_HS_HCTSIZ2;
    volatile uint32_t OTG_HS_HCTSIZSG2;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA2;
    volatile uint32_t OTG_HS_HCDMASG2;
  };
  volatile uint32_t RESERVED_158[2];
  volatile uint32_t OTG_HS_HCCHAR3;
  volatile uint32_t OTG_HS_HCSPLT3;
  volatile uint32_t OTG_HS_HCINT3;
  volatile uint32_t OTG_HS_HCINTMSK3;
  union {
    volatile uint32_t OTG_HS_HCTSIZ3;
    volatile uint32_t OTG_HS_HCTSIZSG3;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA3;
    volatile uint32_t OTG_HS_HCDMASG3;
  };
  volatile uint32_t RESERVED_178[2];
  volatile uint32_t OTG_HS_HCCHAR4;
  volatile uint32_t OTG_HS_HCSPLT4;
  volatile uint32_t OTG_HS_HCINT4;
  volatile uint32_t OTG_HS_HCINTMSK4;
  union {
    volatile uint32_t OTG_HS_HCTSIZ4;
    volatile uint32_t OTG_HS_HCTSIZSG4;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA4;
    volatile uint32_t OTG_HS_HCDMASG4;
  };
  volatile uint32_t RESERVED_198[2];
  volatile uint32_t OTG_HS_HCCHAR5;
  volatile uint32_t OTG_HS_HCSPLT5;
  volatile uint32_t OTG_HS_HCINT5;
  volatile uint32_t OTG_HS_HCINTMSK5;
  union {
    volatile uint32_t OTG_HS_HCTSIZ5;
    volatile uint32_t OTG_HS_HCTSIZSG5;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA5;
    volatile uint32_t OTG_HS_HCDMASG5;
  };
  volatile uint32_t RESERVED_1B8[2];
  volatile uint32_t OTG_HS_HCCHAR6;
  volatile uint32_t OTG_HS_HCSPLT6;
  volatile uint32_t OTG_HS_HCINT6;
  volatile uint32_t OTG_HS_HCINTMSK6;
  union {
    volatile uint32_t OTG_HS_HCTSIZ6;
    volatile uint32_t OTG_HS_HCTSIZSG6;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA6;
    volatile uint32_t OTG_HS_HCDMASG6;
  };
  volatile uint32_t RESERVED_1D8[2];
  volatile uint32_t OTG_HS_HCCHAR7;
  volatile uint32_t OTG_HS_HCSPLT7;
  volatile uint32_t OTG_HS_HCINT7;
  volatile uint32_t OTG_HS_HCINTMSK7;
  union {
    volatile uint32_t OTG_HS_HCTSIZ7;
    volatile uint32_t OTG_HS_HCTSIZSG7;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA7;
    volatile uint32_t OTG_HS_HCDMASG7;
  };
  volatile uint32_t RESERVED_1F8[2];
  volatile uint32_t OTG_HS_HCCHAR8;
  volatile uint32_t OTG_HS_HCSPLT8;
  volatile uint32_t OTG_HS_HCINT8;
  volatile uint32_t OTG_HS_HCINTMSK8;
  union {
    volatile uint32_t OTG_HS_HCTSIZ8;
    volatile uint32_t OTG_HS_HCTSIZSG8;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA8;
    volatile uint32_t OTG_HS_HCDMASG8;
  };
  volatile uint32_t RESERVED_218[2];
  volatile uint32_t OTG_HS_HCCHAR9;
  volatile uint32_t OTG_HS_HCSPLT9;
  volatile uint32_t OTG_HS_HCINT9;
  volatile uint32_t OTG_HS_HCINTMSK9;
  union {
    volatile uint32_t OTG_HS_HCTSIZ9;
    volatile uint32_t OTG_HS_HCTSIZSG9;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA9;
    volatile uint32_t OTG_HS_HCDMASG9;
  };
  volatile uint32_t RESERVED_238[50];
  volatile uint32_t OTG_HS_HCCHAR10;
  volatile uint32_t OTG_HS_HCSPLT10;
  volatile uint32_t OTG_HS_HCINT10;
  volatile uint32_t OTG_HS_HCINTMSK10;
  union {
    volatile uint32_t OTG_HS_HCTSIZ10;
    volatile uint32_t OTG_HS_HCTSIZSG10;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA10;
    volatile uint32_t OTG_HS_HCDMASG10;
  };
  volatile uint32_t RESERVED_318[2];
  volatile uint32_t OTG_HS_HCCHAR11;
  volatile uint32_t OTG_HS_HCSPLT11;
  volatile uint32_t OTG_HS_HCINT11;
  volatile uint32_t OTG_HS_HCINTMSK11;
  union {
    volatile uint32_t OTG_HS_HCTSIZ11;
    volatile uint32_t OTG_HS_HCTSIZSG11;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA11;
    volatile uint32_t OTG_HS_HCDMASG11;
  };
  volatile uint32_t RESERVED_338[2];
  volatile uint32_t OTG_HS_HCCHAR12;
  volatile uint32_t OTG_HS_HCSPLT12;
  volatile uint32_t OTG_HS_HCINT12;
  volatile uint32_t OTG_HS_HCINTMSK12;
  union {
    volatile uint32_t OTG_HS_HCTSIZ12;
    volatile uint32_t OTG_HS_HCTSIZSG12;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA12;
    volatile uint32_t OTG_HS_HCDMASG12;
  };
  volatile uint32_t RESERVED_358[2];
  volatile uint32_t OTG_HS_HCCHAR13;
  volatile uint32_t OTG_HS_HCSPLT13;
  volatile uint32_t OTG_HS_HCINT13;
  volatile uint32_t OTG_HS_HCINTMSK13;
  union {
    volatile uint32_t OTG_HS_HCTSIZSG13;
    volatile uint32_t OTG_HS_HCTSIZ13;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA13;
    volatile uint32_t OTG_HS_HCDMASG13;
  };
  volatile uint32_t RESERVED_378[2];
  volatile uint32_t OTG_HS_HCCHAR14;
  volatile uint32_t RESERVED_384;
  volatile uint32_t OTG_HS_HCINT14;
  union {
    volatile uint32_t OTG_HS_HCSPLT14;
    volatile uint32_t OTG_HS_HCINTMSK14;
  };
  union {
    volatile uint32_t OTG_HS_HCTSIZSG14;
    volatile uint32_t OTG_HS_HCTSIZ14;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA14;
    volatile uint32_t OTG_HS_HCDMASG14;
  };
  volatile uint32_t RESERVED_398[2];
  volatile uint32_t OTG_HS_HCCHAR15;
  volatile uint32_t OTG_HS_HCSPLT15;
  volatile uint32_t OTG_HS_HCINT15;
  volatile uint32_t OTG_HS_HCINTMSK15;
  union {
    volatile uint32_t OTG_HS_HCTSIZSG15;
    volatile uint32_t OTG_HS_HCTSIZ15;
  };
  union {
    volatile uint32_t OTG_HS_HCDMA15;
    volatile uint32_t OTG_HS_HCDMASG15;
  };
} zl_otg_hs_host_t;

#define ZL_OTG_HS_HOST ((zl_otg_hs_host_t *)0x40040400u)
#define ZL_OTG_FS_HOST ((zl_otg_hs_host_t *)0x40080400u)
typedef struct {
  volatile uint32_t OTG_HS_GOTGCTL;
  volatile uint32_t OTG_HS_GOTGINT;
  volatile uint32_t OTG_HS_GAHBCFG;
  volatile uint32_t OTG_HS_GUSBCFG;
  volatile uint32_t OTG_HS_GRSTCTL;
  volatile uint32_t OTG_HS_GINTSTS;
  volatile uint32_t OTG_HS_GINTMSK;
  union {
    volatile uint32_t OTG_HS_GRXSTSR_Host;
    volatile uint32_t OTG_HS_GRXSTSR_Device;
  };
  union {
    volatile uint32_t OTG_HS_GRXSTSP_Host;
    volatile uint32_t OTG_HS_GRXSTSP_Device;
  };
  volatile uint32_t OTG_HS_GRXFSIZ;
  union {
    volatile uint32_t OTG_HS_HNPTXFSIZ_Host;
    volatile uint32_t OTG_HS_DIEPTXF0_Device;
  };
  volatile uint32_t OTG_HS_HNPTXSTS;
  volatile uint32_t OTG_HS_GI2CCTL;
  volatile uint32_t RESERVED_34;
  volatile uint32_t OTG_HS_GCCFG;
  volatile uint32_t OTG_HS_CID;
  volatile uint32_t RESERVED_40[5];
  volatile uint32_t OTG_HS_GLPMCFG;
  volatile uint32_t RESERVED_58[42];
  volatile uint32_t OTG_HS_HPTXFSIZ;
  volatile uint32_t OTG_HS_DIEPTXF1;
  volatile uint32_t OTG_HS_DIEPTXF2;
  volatile uint32_t OTG_HS_DIEPTXF3;
  volatile uint32_t OTG_HS_DIEPTXF4;
  volatile uint32_t OTG_HS_DIEPTXF5;
  volatile uint32_t OTG_HS_DIEPTXF6;
  volatile uint32_t OTG_HS_DIEPTXF7;
  volatile uint32_t OTG_HS_DIEPTXF8;
} zl_otg_hs_global_t;

#define ZL_OTG_HS_GLOBAL ((zl_otg_hs_global_t *)0x40040000u)
#define ZL_OTG_FS_GLOBAL ((zl_otg_hs_global_t *)0x40080000u)
typedef struct {
  volatile uint32_t OTG_HS_PCGCR;
} zl_otg_hs_pwrclk_t;

#define ZL_OTG_HS_PWRCLK ((zl_otg_hs_pwrclk_t *)0x40040E00u)
#define ZL_OTG_FS_PWRCLK ((zl_otg_hs_pwrclk_t *)0x40080E00u)
typedef struct {
  volatile uint32_t OTG_HS_DCFG;
  volatile uint32_t OTG_HS_DCTL;
  volatile uint32_t OTG_HS_DSTS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OTG_HS_DIEPMSK;
  volatile uint32_t OTG_HS_DOEPMSK;
  volatile uint32_t OTG_HS_DAINT;
  volatile uint32_t OTG_HS_DAINTMSK;
  volatile uint32_t RESERVED_20[2];
  volatile uint32_t OTG_HS_DVBUSDIS;
  volatile uint32_t OTG_HS_DVBUSPULSE;
  volatile uint32_t OTG_HS_DTHRCTL;
  volatile uint32_t OTG_HS_DIEPEMPMSK;
  volatile uint32_t OTG_HS_DEACHINT;
  volatile uint32_t OTG_HS_DEACHINTMSK;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t OTG_HS_DIEPCTL0;
  volatile uint32_t RESERVED_104;
  volatile uint32_t OTG_HS_DIEPINT0;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t OTG_HS_DIEPTSIZ0;
  volatile uint32_t OTG_HS_DIEPDMA0;
  volatile uint32_t OTG_HS_DTXFSTS0;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t OTG_HS_DIEPCTL1;
  volatile uint32_t RESERVED_124;
  volatile uint32_t OTG_HS_DIEPINT1;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t OTG_HS_DIEPTSIZ1;
  volatile uint32_t OTG_HS_DIEPDMA1;
  volatile uint32_t OTG_HS_DTXFSTS1;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t OTG_HS_DIEPCTL2;
  volatile uint32_t RESERVED_144;
  volatile uint32_t OTG_HS_DIEPINT2;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t OTG_HS_DIEPTSIZ2;
  volatile uint32_t OTG_HS_DIEPDMA2;
  volatile uint32_t OTG_HS_DTXFSTS2;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t OTG_HS_DIEPCTL3;
  volatile uint32_t RESERVED_164;
  volatile uint32_t OTG_HS_DIEPINT3;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t OTG_HS_DIEPTSIZ3;
  volatile uint32_t OTG_HS_DIEPDMA3;
  volatile uint32_t OTG_HS_DTXFSTS3;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t OTG_HS_DIEPCTL4;
  volatile uint32_t RESERVED_184;
  volatile uint32_t OTG_HS_DIEPINT4;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t OTG_HS_DIEPTSIZ4;
  volatile uint32_t OTG_HS_DIEPDMA4;
  volatile uint32_t OTG_HS_DTXFSTS4;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t OTG_HS_DIEPCTL5;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t OTG_HS_DIEPINT5;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t OTG_HS_DIEPTSIZ5;
  volatile uint32_t OTG_HS_DIEPDMA5;
  volatile uint32_t OTG_HS_DTXFSTS5;
  volatile uint32_t RESERVED_1BC;
  volatile uint32_t OTG_HS_DIEPCTL6;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t OTG_HS_DIEPINT6;
  volatile uint32_t RESERVED_1CC;
  volatile uint32_t OTG_HS_DIEPTSIZ6;
  volatile uint32_t OTG_HS_DIEPDMA6;
  volatile uint32_t OTG_HS_DTXFSTS6;
  volatile uint32_t RESERVED_1DC;
  volatile uint32_t OTG_HS_DIEPCTL7;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t OTG_HS_DIEPINT7;
  volatile uint32_t RESERVED_1EC;
  volatile uint32_t OTG_HS_DIEPTSIZ7;
  volatile uint32_t OTG_HS_DIEPDMA7;
  volatile uint32_t OTG_HS_DTXFSTS7;
  volatile uint32_t RESERVED_1FC[6];
  volatile uint32_t OTG_HS_DIEPDMA8;
  volatile uint32_t RESERVED_218[7];
  volatile uint32_t OTG_HS_DIEPDMA9;
  volatile uint32_t RESERVED_238[7];
  volatile uint32_t OTG_HS_DIEPDMA10;
  volatile uint32_t RESERVED_258[7];
  volatile uint32_t OTG_HS_DIEPDMA11;
  volatile uint32_t RESERVED_278[7];
  volatile uint32_t OTG_HS_DIEPDMA12;
  volatile uint32_t RESERVED_298[7];
  volatile uint32_t OTG_HS_DIEPDMA13;
  volatile uint32_t RESERVED_2B8[7];
  volatile uint32_t OTG_HS_DIEPDMA14;
  volatile uint32_t RESERVED_2D8[7];
  volatile uint32_t OTG_HS_DIEPDMA15;
  volatile uint32_t RESERVED_2F8[2];
  volatile uint32_t OTG_HS_DOEPCTL0;
  volatile uint32_t RESERVED_304;
  volatile uint32_t OTG_HS_DOEPINT0;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t OTG_HS_DOEPTSIZ0;
  volatile uint32_t OTG_HS_DOEPDMA0;
  volatile uint32_t RESERVED_318[2];
  volatile uint32_t OTG_HS_DOEPCTL1;
  volatile uint32_t RESERVED_324;
  volatile uint32_t OTG_HS_DOEPINT1;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t OTG_HS_DOEPTSIZ1;
  volatile uint32_t OTG_HS_DOEPDMA1;
  volatile uint32_t RESERVED_338[2];
  volatile uint32_t OTG_HS_DOEPCTL2;
  volatile uint32_t RESERVED_344;
  volatile uint32_t OTG_HS_DOEPINT2;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t OTG_HS_DOEPTSIZ2;
  volatile uint32_t OTG_HS_DOEPDMA2;
  volatile uint32_t RESERVED_358[2];
  volatile uint32_t OTG_HS_DOEPCTL3;
  volatile uint32_t RESERVED_364;
  volatile uint32_t OTG_HS_DOEPINT3;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t OTG_HS_DOEPTSIZ3;
  volatile uint32_t OTG_HS_DOEPDMA3;
  volatile uint32_t RESERVED_378[2];
  volatile uint32_t OTG_HS_DOEPCTL4;
  volatile uint32_t RESERVED_384;
  volatile uint32_t OTG_HS_DOEPINT4;
  volatile uint32_t RESERVED_38C;
  volatile uint32_t OTG_HS_DOEPTSIZ4;
  volatile uint32_t OTG_HS_DOEPDMA4;
  volatile uint32_t RESERVED_398[2];
  volatile uint32_t OTG_HS_DOEPCTL5;
  volatile uint32_t RESERVED_3A4;
  volatile uint32_t OTG_HS_DOEPINT5;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t OTG_HS_DOEPTSIZ5;
  volatile uint32_t OTG_HS_DOEPDMA5;
  volatile uint32_t RESERVED_3B8[2];
  volatile uint32_t OTG_HS_DOEPCTL6;
  volatile uint32_t RESERVED_3C4;
  volatile uint32_t OTG_HS_DOEPINT6;
  volatile uint32_t RESERVED_3CC;
  volatile uint32_t OTG_HS_DOEPTSIZ6;
  volatile uint32_t OTG_HS_DOEPDMA6;
  volatile uint32_t RESERVED_3D8[2];
  volatile uint32_t OTG_HS_DOEPCTL7;
  volatile uint32_t RESERVED_3E4;
  volatile uint32_t OTG_HS_DOEPINT7;
  volatile uint32_t RESERVED_3EC;
  volatile uint32_t OTG_HS_DOEPTSIZ7;
  volatile uint32_t OTG_HS_DOEPDMA7;
  volatile uint32_t RESERVED_3F8[7];
  volatile uint32_t OTG_HS_DOEPDMA8;
} zl_otg_hs_device_t;

#define ZL_OTG_HS_DEVICE ((zl_otg_hs_device_t *)0x40040800u)
#define ZL_OTG_FS_DEVICE ((zl_otg_hs_device_t *)0x40080800u)
typedef struct {
  volatile uint32_t IER;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t M1CR;
  volatile uint32_t M1SR;
  volatile uint32_t M1FAR;
  volatile uint32_t M1FDRL;
  volatile uint32_t M1FDRH;
  volatile uint32_t M1FECR;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t M2CR;
  volatile uint32_t M2SR;
  volatile uint32_t M2FAR;
  volatile uint32_t M2FDRL;
  volatile uint32_t M2FDRH;
  volatile uint32_t RESERVED_54;
  volatile uint32_t M2FECR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t M3CR;
  volatile uint32_t M3SR;
  volatile uint32_t M3FAR;
  volatile uint32_t M3FDRL;
  volatile uint32_t M3FDRH;
  volatile uint32_t RESERVED_74[2];
  volatile uint32_t M3FECR;
  volatile uint32_t M4CR;
  volatile uint32_t M4SR;
  volatile uint32_t M4FAR;
  volatile uint32_t M4FDRL;
  union {
    volatile uint32_t M4FDRH;
    volatile uint32_t M4FECR;
  };
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t M5CR;
  volatile uint32_t M5SR;
  volatile uint32_t M5FAR;
  volatile uint32_t M5FDRL;
  volatile uint32_t M5FDRH;
  volatile uint32_t M5FECR;
} zl_ramecc2_t;

#define ZL_RAMECC2 ((zl_ramecc2_t *)0x48023000u)
#define ZL_RAMECC1 ((zl_ramecc2_t *)0x52009000u)
typedef struct {
  volatile uint32_t IER;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t M1CR;
  volatile uint32_t M1SR;
  volatile uint32_t M1FAR;
  volatile uint32_t M1FDRL;
  volatile uint32_t M1FDRH;
  volatile uint32_t M1FECR;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t M2CR;
  volatile uint32_t M2SR;
  volatile uint32_t M2FAR;
  volatile uint32_t M2FDRL;
  volatile uint32_t M2FDRH;
  volatile uint32_t RESERVED_54;
  volatile uint32_t M2FECR;
} zl_ramecc3_t;

#define ZL_RAMECC3 ((zl_ramecc3_t *)0x58027000u)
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
  volatile uint32_t MDIOS_CR;
  volatile uint32_t MDIOS_WRFR;
  volatile uint32_t MDIOS_CWRFR;
  volatile uint32_t MDIOS_RDFR;
  volatile uint32_t MDIOS_CRDFR;
  volatile uint32_t MDIOS_SR;
  volatile uint32_t MDIOS_CLRFR;
  volatile uint32_t MDIOS_DINR0;
  volatile uint32_t MDIOS_DINR1;
  volatile uint32_t MDIOS_DINR2;
  volatile uint32_t MDIOS_DINR3;
  volatile uint32_t MDIOS_DINR4;
  volatile uint32_t MDIOS_DINR5;
  volatile uint32_t MDIOS_DINR6;
  volatile uint32_t MDIOS_DINR7;
  volatile uint32_t MDIOS_DINR8;
  volatile uint32_t MDIOS_DINR9;
  volatile uint32_t MDIOS_DINR10;
  volatile uint32_t MDIOS_DINR11;
  volatile uint32_t MDIOS_DINR12;
  volatile uint32_t MDIOS_DINR13;
  volatile uint32_t MDIOS_DINR14;
  volatile uint32_t MDIOS_DINR15;
  volatile uint32_t MDIOS_DINR16;
  volatile uint32_t MDIOS_DINR17;
  volatile uint32_t MDIOS_DINR18;
  volatile uint32_t MDIOS_DINR19;
  volatile uint32_t MDIOS_DINR20;
  volatile uint32_t MDIOS_DINR21;
  volatile uint32_t MDIOS_DINR22;
  volatile uint32_t MDIOS_DINR23;
  volatile uint32_t MDIOS_DINR24;
  volatile uint32_t MDIOS_DINR25;
  volatile uint32_t MDIOS_DINR26;
  volatile uint32_t MDIOS_DINR27;
  volatile uint32_t MDIOS_DINR28;
  volatile uint32_t MDIOS_DINR29;
  volatile uint32_t MDIOS_DINR30;
  volatile uint32_t MDIOS_DINR31;
  volatile uint32_t MDIOS_DOUTR0;
  volatile uint32_t MDIOS_DOUTR1;
  volatile uint32_t MDIOS_DOUTR2;
  volatile uint32_t MDIOS_DOUTR3;
  volatile uint32_t MDIOS_DOUTR4;
  volatile uint32_t MDIOS_DOUTR5;
  volatile uint32_t MDIOS_DOUTR6;
  volatile uint32_t MDIOS_DOUTR7;
  volatile uint32_t MDIOS_DOUTR8;
  volatile uint32_t MDIOS_DOUTR9;
  volatile uint32_t MDIOS_DOUTR10;
  volatile uint32_t MDIOS_DOUTR11;
  volatile uint32_t MDIOS_DOUTR12;
  volatile uint32_t MDIOS_DOUTR13;
  volatile uint32_t MDIOS_DOUTR14;
  volatile uint32_t MDIOS_DOUTR15;
  volatile uint32_t MDIOS_DOUTR16;
  volatile uint32_t MDIOS_DOUTR17;
  volatile uint32_t MDIOS_DOUTR18;
  volatile uint32_t MDIOS_DOUTR19;
  volatile uint32_t MDIOS_DOUTR20;
  volatile uint32_t MDIOS_DOUTR21;
  volatile uint32_t MDIOS_DOUTR22;
  volatile uint32_t MDIOS_DOUTR23;
  volatile uint32_t MDIOS_DOUTR24;
  volatile uint32_t MDIOS_DOUTR25;
  volatile uint32_t MDIOS_DOUTR26;
  volatile uint32_t MDIOS_DOUTR27;
  volatile uint32_t MDIOS_DOUTR28;
  volatile uint32_t MDIOS_DOUTR29;
  volatile uint32_t MDIOS_DOUTR30;
  volatile uint32_t MDIOS_DOUTR31;
} zl_mdios_t;

#define ZL_MDIOS ((zl_mdios_t *)0x40009400u)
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
  volatile uint32_t SDMMC_POWER;
  volatile uint32_t SDMMC_CLKCR;
  volatile uint32_t SDMMC_ARGR;
  volatile uint32_t SDMMC_CMDR;
  volatile uint32_t RESERVED_10;
  volatile uint32_t SDMMC_RESP1R;
  volatile uint32_t SDMMC_RESP2R;
  volatile uint32_t SDMMC_RESP3R;
  volatile uint32_t SDMMC_RESP4R;
  volatile uint32_t SDMMC_DTIMER;
  volatile uint32_t SDMMC_DLENR;
  volatile uint32_t SDMMC_DCTRL;
  volatile uint32_t SDMMC_DCNTR;
  volatile uint32_t SDMMC_STAR;
  volatile uint32_t SDMMC_ICR;
  volatile uint32_t SDMMC_MASKR;
  volatile uint32_t SDMMC_ACKTIMER;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t SDMMC_IDMACTRLR;
  volatile uint32_t SDMMC_IDMABSIZER;
  volatile uint32_t SDMMC_IDMABASE0R;
  volatile uint32_t SDMMC_IDMABASE1R;
  volatile uint32_t RESERVED_60[8];
  volatile uint32_t SDMMC_FIFOR;
} zl_sdmmc2_t;

#define ZL_SDMMC2 ((zl_sdmmc2_t *)0x48022400u)
typedef struct {
  volatile uint32_t MPU_TYPER;
  volatile uint32_t MPU_CTRL;
  volatile uint32_t MPU_RNR;
  volatile uint32_t MPU_RBAR;
  volatile uint32_t MPU_RASR;
} zl_mpu_t;

#define ZL_MPU ((zl_mpu_t *)0xE000ED90u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RVR;
  volatile uint32_t CVR;
  volatile uint32_t CALIB;
} zl_stk_t;

#define ZL_STK ((zl_stk_t *)0xE000E010u)
typedef struct {
  volatile uint32_t CPUID;
  volatile uint32_t ICSR;
  volatile uint32_t VTOR;
  volatile uint32_t AIRCR;
  volatile uint32_t SCR;
  volatile uint32_t CCR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
} zl_scb_t;

#define ZL_SCB ((zl_scb_t *)0xE000ED00u)
typedef struct {
  volatile uint32_t STIR;
} zl_nvic_stir_t;

#define ZL_NVIC_STIR ((zl_nvic_stir_t *)0xE000EF00u)
typedef struct {
  volatile uint32_t CPACR;
} zl_fpu_cpacr_t;

#define ZL_FPU_CPACR ((zl_fpu_cpacr_t *)0xE000ED88u)
typedef struct {
  volatile uint32_t ACTRL;
} zl_scb_actrl_t;

#define ZL_SCB_ACTRL ((zl_scb_actrl_t *)0xE000E008u)
typedef struct {
  volatile uint32_t ISER0;
  volatile uint32_t ISER1;
  volatile uint32_t RESERVED_8[30];
  volatile uint32_t ICER0;
  volatile uint32_t ICER1;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t ISPR0;
  volatile uint32_t ISPR1;
  volatile uint32_t RESERVED_108[30];
  volatile uint32_t ICPR0;
  volatile uint32_t ICPR1;
  volatile uint32_t RESERVED_188[30];
  volatile uint32_t IABR0;
  volatile uint32_t IABR1;
  volatile uint32_t RESERVED_208[62];
  volatile uint32_t IPR0;
  volatile uint32_t IPR1;
  volatile uint32_t IPR2;
  volatile uint32_t IPR3;
  volatile uint32_t IPR4;
  volatile uint32_t IPR5;
  volatile uint32_t IPR6;
  volatile uint32_t IPR7;
  volatile uint32_t IPR8;
  volatile uint32_t IPR9;
  volatile uint32_t IPR10;
  volatile uint32_t IPR11;
  volatile uint32_t IPR12;
  volatile uint32_t IPR13;
  volatile uint32_t IPR14;
  volatile uint32_t IPR15;
  volatile uint32_t IPR16;
  volatile uint32_t IPR17;
} zl_nvic_t;

#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)

#define ZL_RCC_AHB3EN_MDMA (1u << 0)
#define ZL_RCC_AHB3EN_DMA2D (1u << 4)
#define ZL_RCC_AHB3EN_JPGDEC (1u << 5)
#define ZL_RCC_AHB3EN_FMC (1u << 12)
#define ZL_RCC_AHB3EN_QSPI (1u << 14)
#define ZL_RCC_AHB3EN_SDMMC1 (1u << 16)
#define ZL_RCC_AHB3EN_DTCM1 (1u << 28)
#define ZL_RCC_AHB3EN_DTCM2 (1u << 29)
#define ZL_RCC_AHB3EN_ITCM1 (1u << 30)
#define ZL_RCC_AHB3EN_AXISRAM (1u << 31)
#define ZL_RCC_AHB1EN_DMA1 (1u << 0)
#define ZL_RCC_AHB1EN_DMA2 (1u << 1)
#define ZL_RCC_AHB1EN_ADC12 (1u << 5)
#define ZL_RCC_AHB1EN_ETH1MAC (1u << 15)
#define ZL_RCC_AHB1EN_ETH1TX (1u << 16)
#define ZL_RCC_AHB1EN_ETH1RX (1u << 17)
#define ZL_RCC_AHB1EN_USB1OTGH (1u << 25)
#define ZL_RCC_AHB1EN_USB1OTGHSULPI (1u << 26)
#define ZL_RCC_AHB1EN_USB2OTGHS (1u << 27)
#define ZL_RCC_AHB1EN_ART (1u << 14)
#define ZL_RCC_AHB2EN_CAMITF (1u << 0)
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
#define ZL_RCC_APB3EN_DSI (1u << 4)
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
#define ZL_RCC_APB1LEN_HDMICEC (1u << 27)
#define ZL_RCC_APB1LEN_DAC12 (1u << 29)
#define ZL_RCC_APB1LEN_USART7 (1u << 30)
#define ZL_RCC_APB1LEN_USART8 (1u << 31)
#define ZL_RCC_APB1LEN_WWDG2 (1u << 11)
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
#define ZL_RCC_AHB3LPEN_FLITFLP (1u << 8)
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
#define ZL_RCC_AHB1LPEN_USB1OTGHSLP (1u << 25)
#define ZL_RCC_AHB1LPEN_USB1OTGHSULPILP (1u << 26)
#define ZL_RCC_AHB1LPEN_USB2OTGHSLP (1u << 27)
#define ZL_RCC_AHB1LPEN_ARTLP (1u << 14)
#define ZL_RCC_AHB2LPEN_CAMITFLP (1u << 0)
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
#define ZL_RCC_APB3LPEN_DSILP (1u << 4)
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
#define ZL_RCC_APB1LLPEN_HDMICECLP (1u << 27)
#define ZL_RCC_APB1LLPEN_DAC12LP (1u << 29)
#define ZL_RCC_APB1LLPEN_USART7LP (1u << 30)
#define ZL_RCC_APB1LLPEN_USART8LP (1u << 31)
#define ZL_RCC_APB1LLPEN_WWDG2LP (1u << 11)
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
#define ZL_RCC_C1_AHB3EN_DTCM1 (1u << 28)
#define ZL_RCC_C1_AHB3EN_DTCM2 (1u << 29)
#define ZL_RCC_C1_AHB3EN_ITCM1 (1u << 30)
#define ZL_RCC_C1_AHB3EN_AXISRAM (1u << 31)
#define ZL_RCC_C1_AHB1EN_DMA1 (1u << 0)
#define ZL_RCC_C1_AHB1EN_DMA2 (1u << 1)
#define ZL_RCC_C1_AHB1EN_ADC12 (1u << 5)
#define ZL_RCC_C1_AHB1EN_ETH1MAC (1u << 15)
#define ZL_RCC_C1_AHB1EN_ETH1TX (1u << 16)
#define ZL_RCC_C1_AHB1EN_ETH1RX (1u << 17)
#define ZL_RCC_C1_AHB1EN_USB1OTGHS (1u << 25)
#define ZL_RCC_C1_AHB1EN_USB1OTGHSULPI (1u << 26)
#define ZL_RCC_C1_AHB1EN_USB2OTGHS (1u << 27)
#define ZL_RCC_C1_AHB1EN_ART (1u << 14)
#define ZL_RCC_C1_AHB2EN_CAMITF (1u << 0)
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
#define ZL_RCC_C1_APB3EN_DSI (1u << 4)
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
#define ZL_RCC_C1_APB1LEN_HDMICEC (1u << 27)
#define ZL_RCC_C1_APB1LEN_DAC12 (1u << 29)
#define ZL_RCC_C1_APB1LEN_USART7 (1u << 30)
#define ZL_RCC_C1_APB1LEN_USART8 (1u << 31)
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
#define ZL_RCC_C1_AHB3LPEN_FLITFLP (1u << 8)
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
#define ZL_RCC_C1_AHB1LPEN_USB1OTGHSLP (1u << 25)
#define ZL_RCC_C1_AHB1LPEN_USB1OTGHSULPILP (1u << 26)
#define ZL_RCC_C1_AHB1LPEN_USB2OTGHSLP (1u << 27)
#define ZL_RCC_C1_AHB1LPEN_ARTLP (1u << 14)
#define ZL_RCC_C1_AHB2LPEN_CAMITFLP (1u << 0)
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
#define ZL_RCC_C1_APB3LPEN_DSILP (1u << 4)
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
#define ZL_RCC_C1_APB1LLPEN_HDMICECLP (1u << 27)
#define ZL_RCC_C1_APB1LLPEN_DAC12LP (1u << 29)
#define ZL_RCC_C1_APB1LLPEN_USART7LP (1u << 30)
#define ZL_RCC_C1_APB1LLPEN_USART8LP (1u << 31)
#define ZL_RCC_C1_APB1LLPEN_WWDG2LP (1u << 11)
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
