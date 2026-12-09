/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32U5A5（CPU CM33，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t ADC_ISR;
  volatile uint32_t ADC_IER;
  volatile uint32_t ADC_CR;
  volatile uint32_t ADC_CFGR1;
  volatile uint32_t ADC_CFGR2;
  volatile uint32_t ADC_SMPR1;
  volatile uint32_t ADC_SMPR2;
  volatile uint32_t ADC_PCSEL;
  volatile uint32_t RESERVED_20[4];
  volatile uint32_t ADC_SQR1;
  volatile uint32_t ADC_SQR2;
  volatile uint32_t ADC_SQR3;
  volatile uint32_t ADC_SQR4;
  volatile uint32_t ADC_DR;
  volatile uint32_t RESERVED_44[2];
  volatile uint32_t ADC_JSQR;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t ADC_OFR1;
  volatile uint32_t ADC_OFR2;
  volatile uint32_t ADC_OFR3;
  volatile uint32_t ADC_OFR4;
  volatile uint32_t ADC_GCOMP;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t ADC_JDR1;
  volatile uint32_t ADC_JDR2;
  volatile uint32_t ADC_JDR3;
  volatile uint32_t ADC_JDR4;
  volatile uint32_t RESERVED_90[4];
  volatile uint32_t ADC_AWD2CR;
  volatile uint32_t ADC_AWD3CR;
  volatile uint32_t ADC_LTR1;
  volatile uint32_t ADC_HTR1;
  volatile uint32_t ADC_LTR2;
  volatile uint32_t ADC_HTR2;
  volatile uint32_t ADC_LTR3;
  volatile uint32_t ADC_HTR3;
  volatile uint32_t ADC_DIFSEL;
  volatile uint32_t ADC_CALFACT;
  volatile uint32_t ADC_CALFACT2;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x42028000u)
#define ZL_SEC_ADC1 ((zl_adc1_t *)0x52028000u)
#define ZL_ADC2 ((zl_adc1_t *)0x42028100u)
#define ZL_SEC_ADC2 ((zl_adc1_t *)0x52028100u)
typedef struct {
  volatile uint32_t ADC12_CSR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t ADC12_CCR;
  volatile uint32_t ADC12_CDR;
  volatile uint32_t ADC12_CDR2;
} zl_adc12_common_t;

#define ZL_ADC12_Common ((zl_adc12_common_t *)0x42028300u)
#define ZL_SEC_ADC12_Common ((zl_adc12_common_t *)0x52028300u)
typedef struct {
  volatile uint32_t ADC_ISR;
  volatile uint32_t ADC_IER;
  volatile uint32_t ADC_CR;
  volatile uint32_t ADC_CFGR1;
  volatile uint32_t ADC_CFGR2;
  volatile uint32_t ADC_SMPR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t ADC_AWD1TR;
  volatile uint32_t ADC_AWD2TR;
  union {
    volatile uint32_t ADC_CHSELRMOD0;
    volatile uint32_t ADC_CHSELRMOD1;
  };
  volatile uint32_t ADC_AWD3TR;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t ADC_DR;
  volatile uint32_t ADC_PWR;
  volatile uint32_t RESERVED_48[22];
  volatile uint32_t ADC_AWD2CR;
  volatile uint32_t ADC_AWD3CR;
  volatile uint32_t RESERVED_A8[3];
  volatile uint32_t ADC_CALFACT;
  volatile uint32_t RESERVED_B8[6];
  volatile uint32_t ADC_OR;
  volatile uint32_t RESERVED_D4[141];
  volatile uint32_t ADC_CCR;
} zl_adc4_t;

#define ZL_ADC4 ((zl_adc4_t *)0x46021000u)
#define ZL_SEC_ADC4 ((zl_adc4_t *)0x56021000u)
typedef struct {
  volatile uint32_t ADF_GCR;
  volatile uint32_t ADF_CKGCR;
  volatile uint32_t RESERVED_8[30];
  volatile uint32_t ADF_SITF0CR;
  volatile uint32_t ADF_BSMX0CR;
  volatile uint32_t ADF_DFLT0CR;
  volatile uint32_t ADF_DFLT0CICR;
  volatile uint32_t ADF_DFLT0RSFR;
  volatile uint32_t RESERVED_94[4];
  volatile uint32_t ADF_DLY0CR;
  volatile uint32_t RESERVED_A8;
  volatile uint32_t ADF_DFLT0IER;
  volatile uint32_t ADF_DFLT0ISR;
  volatile uint32_t RESERVED_B4;
  volatile uint32_t ADF_SADCR;
  volatile uint32_t ADF_SADCFGR;
  volatile uint32_t ADF_SADSDLVR;
  volatile uint32_t ADF_SADANLVR;
  volatile uint32_t RESERVED_C8[10];
  volatile uint32_t ADF_DFLT0DR;
} zl_adf1_t;

#define ZL_ADF1 ((zl_adf1_t *)0x46024000u)
#define ZL_SEC_ADF1 ((zl_adf1_t *)0x56024000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DINR;
  volatile uint32_t DOUTR;
  volatile uint32_t KEYR0;
  volatile uint32_t KEYR1;
  volatile uint32_t KEYR2;
  volatile uint32_t KEYR3;
  volatile uint32_t IVR0;
  volatile uint32_t IVR1;
  volatile uint32_t IVR2;
  volatile uint32_t IVR3;
  volatile uint32_t KEYR4;
  volatile uint32_t KEYR5;
  volatile uint32_t KEYR6;
  volatile uint32_t KEYR7;
  volatile uint32_t SUSP0R;
  volatile uint32_t SUSP1R;
  volatile uint32_t SUSP2R;
  volatile uint32_t SUSP3R;
  volatile uint32_t SUSP4R;
  volatile uint32_t SUSP5R;
  volatile uint32_t SUSP6R;
  volatile uint32_t SUSP7R;
  volatile uint32_t RESERVED_60[168];
  volatile uint32_t IER;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
} zl_aes_t;

#define ZL_AES ((zl_aes_t *)0x420C0000u)
#define ZL_SEC_AES ((zl_aes_t *)0x520C0000u)
typedef struct {
  volatile uint32_t COMP1_CSR;
  volatile uint32_t COMP2_CSR;
} zl_comp_t;

#define ZL_COMP ((zl_comp_t *)0x46005400u)
#define ZL_SEC_COMP ((zl_comp_t *)0x56005400u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t WDATA;
  volatile uint32_t RDATA;
} zl_cordic_t;

#define ZL_CORDIC ((zl_cordic_t *)0x40021000u)
#define ZL_SEC_CORDIC ((zl_cordic_t *)0x50021000u)
typedef struct {
  volatile uint32_t DR;
  volatile uint32_t IDR;
  volatile uint32_t CR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t INIT;
  volatile uint32_t POL;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
#define ZL_SEC_CRC ((zl_crc_t *)0x50023000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
} zl_crs_t;

#define ZL_CRS ((zl_crs_t *)0x40006000u)
#define ZL_SEC_CRS ((zl_crs_t *)0x50006000u)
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
  volatile uint32_t RESERVED_50;
  volatile uint32_t DAC_AUTOCR;
} zl_dac1_t;

#define ZL_DAC1 ((zl_dac1_t *)0x46021800u)
#define ZL_SEC_DAC1 ((zl_dac1_t *)0x56021800u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CR;
  volatile uint32_t APB1LFZR;
  volatile uint32_t APB1HFZR;
  volatile uint32_t APB2FZR;
  volatile uint32_t APB3FZR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t AHB1FZR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t AHB3FZR;
  volatile uint32_t RESERVED_2C[52];
  volatile uint32_t SR;
  volatile uint32_t DBGMCU_DBG_AUTH_HOST;
  volatile uint32_t DBG_AUTH_DEVICE;
  volatile uint32_t RESERVED_108[946];
  volatile uint32_t PIDR4;
  volatile uint32_t RESERVED_FD4[3];
  volatile uint32_t PIDR0;
  volatile uint32_t PIDR1;
  volatile uint32_t PIDR2;
  volatile uint32_t PIDR3;
  volatile uint32_t CIDR0;
  volatile uint32_t CIDR1;
  volatile uint32_t CIDR2;
  volatile uint32_t CIDR3;
} zl_dbgmcu_t;

#define ZL_DBGMCU ((zl_dbgmcu_t *)0xE0044000u)
typedef struct {
  volatile uint32_t DCACHE_CR;
  volatile uint32_t DCACHE_SR;
  volatile uint32_t DCACHE_IER;
  volatile uint32_t DCACHE_FCR;
  volatile uint32_t DCACHE_RHMONR;
  volatile uint32_t DCACHE_RMMONR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t DCACHE_WHMONR;
  volatile uint32_t DCACHE_WMMONR;
  volatile uint32_t DCACHE_CMDRSADDRR;
  volatile uint32_t DCACHE_CMDREADDRR;
} zl_dcache1_t;

#define ZL_DCACHE1 ((zl_dcache1_t *)0x40031400u)
#define ZL_SEC_DCACHE1 ((zl_dcache1_t *)0x50031400u)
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

#define ZL_DCMI ((zl_dcmi_t *)0x4202C000u)
#define ZL_SEC_DCMI ((zl_dcmi_t *)0x5202C000u)
typedef struct {
  volatile uint32_t DLYB_CR;
  volatile uint32_t DLYB_CFGR;
} zl_dlybos1_t;

#define ZL_DLYBOS1 ((zl_dlybos1_t *)0x420CF000u)
#define ZL_SEC_DLYBOS1 ((zl_dlybos1_t *)0x520CF000u)
#define ZL_DLYBOS2 ((zl_dlybos1_t *)0x420CF400u)
#define ZL_SEC_DLYBOS2 ((zl_dlybos1_t *)0x520CF400u)
#define ZL_DLYBSD1 ((zl_dlybos1_t *)0x420C8400u)
#define ZL_SEC_DLYBSD1 ((zl_dlybos1_t *)0x520C8400u)
#define ZL_DLYBSD2 ((zl_dlybos1_t *)0x420C8800u)
#define ZL_SEC_DLYBSD2 ((zl_dlybos1_t *)0x520C8800u)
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
  union {
    volatile uint32_t OCOLR_RGB888;
    volatile uint32_t OCOLR_RGB565;
    volatile uint32_t OCOLR_ARGB1555;
    volatile uint32_t OCOLR_ARGB4444;
  };
  volatile uint32_t OMAR;
  volatile uint32_t OOR;
  volatile uint32_t NLR;
  volatile uint32_t LWR;
  volatile uint32_t AMTCR;
  volatile uint32_t RESERVED_50[236];
  volatile uint32_t FGCLUT;
  volatile uint32_t RESERVED_404[255];
  volatile uint32_t BGCLUT;
} zl_dma2d_t;

#define ZL_DMA2D ((zl_dma2d_t *)0x4002B000u)
#define ZL_SEC_DMA2D ((zl_dma2d_t *)0x5002B000u)
typedef struct {
  volatile uint32_t EXTI_RTSR1;
  volatile uint32_t EXTI_FTSR1;
  volatile uint32_t EXTI_SWIER1;
  volatile uint32_t EXTI_RPR1;
  volatile uint32_t EXTI_FPR1;
  volatile uint32_t EXTI_SECCFGR1;
  volatile uint32_t EXTI_PRIVCFGR1;
  volatile uint32_t RESERVED_1C[17];
  volatile uint32_t EXTI_EXTICR1;
  volatile uint32_t EXTI_EXTICR2;
  volatile uint32_t EXTI_EXTICR3;
  volatile uint32_t EXTI_EXTICR4;
  volatile uint32_t EXTI_LOCKR;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t EXTI_IMR1;
  volatile uint32_t EXTI_EMR1;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x46022000u)
#define ZL_SEC_EXTI ((zl_exti_t *)0x56022000u)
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
  volatile uint32_t FDCAN_RXGFC;
  volatile uint32_t FDCAN_XIDAM;
  volatile uint32_t FDCAN_HPMS;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t FDCAN_RXF0S;
  volatile uint32_t FDCAN_RXF0A;
  volatile uint32_t FDCAN_RXF1S;
  volatile uint32_t FDCAN_RXF1A;
  volatile uint32_t RESERVED_A0[8];
  volatile uint32_t FDCAN_TXBC;
  volatile uint32_t FDCAN_TXFQS;
  volatile uint32_t FDCAN_TXBRP;
  volatile uint32_t FDCAN_TXBAR;
  volatile uint32_t FDCAN_TXBCR;
  volatile uint32_t FDCAN_TXBTO;
  volatile uint32_t FDCAN_TXBCF;
  volatile uint32_t FDCAN_TXBTIE;
  volatile uint32_t FDCAN_TXBCIE;
  volatile uint32_t FDCAN_TXEFS;
  volatile uint32_t FDCAN_TXEFA;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t FDCAN_CKDIV;
} zl_fdcan1_ram_t;

#define ZL_FDCAN1_RAM ((zl_fdcan1_ram_t *)0x4000AC00u)
#define ZL_SEC_FDCAN1_RAM ((zl_fdcan1_ram_t *)0x5000AC00u)
#define ZL_FDCAN1 ((zl_fdcan1_ram_t *)0x4000A400u)
#define ZL_SEC_FDCAN1 ((zl_fdcan1_ram_t *)0x5000A400u)
typedef struct {
  volatile uint32_t FLASH_ACR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t FLASH_NSKEYR;
  volatile uint32_t FLASH_SECKEYR;
  volatile uint32_t FLASH_OPTKEYR;
  volatile uint32_t RESERVED_14;
  volatile uint32_t FLASH_PDKEY1R;
  volatile uint32_t FLASH_PDKEY2R;
  volatile uint32_t FLASH_NSSR;
  volatile uint32_t FLASH_SECSR;
  volatile uint32_t FLASH_NSCR;
  volatile uint32_t FLASH_SECCR;
  volatile uint32_t FLASH_ECCR;
  volatile uint32_t FLASH_OPSR;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t FLASH_OPTR;
  volatile uint32_t FLASH_NSBOOTADD0R;
  volatile uint32_t FLASH_NSBOOTADD1R;
  volatile uint32_t FLASH_SECBOOTADD0R;
  volatile uint32_t FLASH_SECWM1R1;
  volatile uint32_t FLASH_SECWM1R2;
  volatile uint32_t FLASH_WRP1AR;
  volatile uint32_t FLASH_WRP1BR;
  volatile uint32_t FLASH_SECWM2R1;
  volatile uint32_t FLASH_SECWM2R2;
  volatile uint32_t FLASH_WRP2AR;
  volatile uint32_t FLASH_WRP2BR;
  volatile uint32_t FLASH_OEM1KEYR1;
  volatile uint32_t FLASH_OEM1KEYR2;
  volatile uint32_t FLASH_OEM2KEYR1;
  volatile uint32_t FLASH_OEM2KEYR2;
  volatile uint32_t FLASH_SEC1BBR1;
  volatile uint32_t FLASH_SEC1BBR2;
  volatile uint32_t FLASH_SEC1BBR3;
  volatile uint32_t FLASH_SEC1BBR4;
  volatile uint32_t FLASH_SEC1BBR5;
  volatile uint32_t FLASH_SEC1BBR6;
  volatile uint32_t FLASH_SEC1BBR7;
  volatile uint32_t FLASH_SEC1BBR8;
  volatile uint32_t FLASH_SEC2BBR1;
  volatile uint32_t FLASH_SEC2BBR2;
  volatile uint32_t FLASH_SEC2BBR3;
  volatile uint32_t FLASH_SEC2BBR4;
  volatile uint32_t FLASH_SEC2BBR5;
  volatile uint32_t FLASH_SEC2BBR6;
  volatile uint32_t FLASH_SEC2BBR7;
  volatile uint32_t FLASH_SEC2BBR8;
  volatile uint32_t FLASH_SECHDPCR;
  volatile uint32_t FLASH_PRIVCFGR;
  volatile uint32_t RESERVED_C8[2];
  volatile uint32_t FLASH_PRIV1BBR1;
  volatile uint32_t FLASH_PRIV1BBR2;
  volatile uint32_t FLASH_PRIV1BBR3;
  volatile uint32_t FLASH_PRIV1BBR4;
  volatile uint32_t FLASH_PRIV1BBR5;
  volatile uint32_t FLASH_PRIV1BBR6;
  volatile uint32_t FLASH_PRIV1BBR7;
  volatile uint32_t FLASH_PRIV1BBR8;
  volatile uint32_t FLASH_PRIV2BBR1;
  volatile uint32_t FLASH_PRIV2BBR2;
  volatile uint32_t FLASH_PRIV2BBR3;
  volatile uint32_t FLASH_PRIV2BBR4;
  volatile uint32_t FLASH_PRIV2BBR5;
  volatile uint32_t FLASH_PRIV2BBR6;
  volatile uint32_t FLASH_PRIV2BBR7;
  volatile uint32_t FLASH_PRIV2BBR8;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40022000u)
#define ZL_SEC_FLASH ((zl_flash_t *)0x50022000u)
typedef struct {
  volatile uint32_t X1BUFCFG;
  volatile uint32_t X2BUFCFG;
  volatile uint32_t YBUFCFG;
  volatile uint32_t PARAM;
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t WDATA;
  volatile uint32_t RDATA;
} zl_fmac_t;

#define ZL_FMAC ((zl_fmac_t *)0x40021400u)
#define ZL_SEC_FMAC ((zl_fmac_t *)0x50021400u)
typedef struct {
  volatile uint32_t BCR1;
  volatile uint32_t BTR1;
  volatile uint32_t BCR2;
  volatile uint32_t BTR2;
  volatile uint32_t BCR3;
  volatile uint32_t BTR3;
  volatile uint32_t BCR4;
  volatile uint32_t BTR4;
  volatile uint32_t PCSCNTR;
  volatile uint32_t RESERVED_24[23];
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
} zl_fmc_t;

#define ZL_FMC ((zl_fmc_t *)0x420D0400u)
#define ZL_SEC_FMC ((zl_fmc_t *)0x520D0400u)
typedef struct {
  volatile uint32_t GPDMA_SECCFGR;
  volatile uint32_t GPDMA_PRIVCFGR;
  volatile uint32_t RESERVED_8;
  volatile uint32_t MISR;
  volatile uint32_t SMISR;
  volatile uint32_t RESERVED_14[15];
  volatile uint32_t GPDMA_C0LBAR;
  volatile uint32_t RESERVED_54[2];
  volatile uint32_t GPDMA_C0FCR;
  volatile uint32_t GPDMA_C0SR;
  volatile uint32_t GPDMA_C0CR;
  volatile uint32_t RESERVED_68[10];
  volatile uint32_t GPDMA_C0TR1;
  volatile uint32_t GPDMA_C0TR2;
  volatile uint32_t GPDMA_C0BR1;
  volatile uint32_t GPDMA_C0SAR;
  volatile uint32_t GPDMA_C0DAR;
  volatile uint32_t RESERVED_A4[10];
  volatile uint32_t GPDMA_C0LLR;
  volatile uint32_t GPDMA_C1LBAR;
  volatile uint32_t RESERVED_D4[2];
  volatile uint32_t GPDMA_C1FCR;
  volatile uint32_t GPDMA_C1SR;
  volatile uint32_t GPDMA_C1CR;
  volatile uint32_t RESERVED_E8[10];
  volatile uint32_t GPDMA_C1TR1;
  volatile uint32_t GPDMA_C1TR2;
  volatile uint32_t GPDMA_C1BR1;
  volatile uint32_t GPDMA_C1SAR;
  volatile uint32_t GPDMA_C1DAR;
  volatile uint32_t RESERVED_124[10];
  volatile uint32_t GPDMA_C1LLR;
  volatile uint32_t GPDMA_C2LBAR;
  volatile uint32_t RESERVED_154[2];
  volatile uint32_t GPDMA_C2FCR;
  volatile uint32_t GPDMA_C2SR;
  volatile uint32_t GPDMA_C2CR;
  volatile uint32_t RESERVED_168[10];
  volatile uint32_t GPDMA_C2TR1;
  volatile uint32_t GPDMA_C2TR2;
  volatile uint32_t GPDMA_C2BR1;
  volatile uint32_t GPDMA_C2SAR;
  volatile uint32_t GPDMA_C2DAR;
  volatile uint32_t RESERVED_1A4[10];
  volatile uint32_t GPDMA_C2LLR;
  volatile uint32_t GPDMA_C3LBAR;
  volatile uint32_t RESERVED_1D4[2];
  volatile uint32_t GPDMA_C3FCR;
  volatile uint32_t GPDMA_C3SR;
  volatile uint32_t GPDMA_C3CR;
  volatile uint32_t RESERVED_1E8[10];
  volatile uint32_t GPDMA_C3TR1;
  volatile uint32_t GPDMA_C3TR2;
  volatile uint32_t GPDMA_C3BR1;
  volatile uint32_t GPDMA_C3SAR;
  volatile uint32_t GPDMA_C3DAR;
  volatile uint32_t RESERVED_224[10];
  volatile uint32_t GPDMA_C3LLR;
  volatile uint32_t GPDMA_C4LBAR;
  volatile uint32_t RESERVED_254[2];
  volatile uint32_t GPDMA_C4FCR;
  volatile uint32_t GPDMA_C4SR;
  volatile uint32_t GPDMA_C4CR;
  volatile uint32_t RESERVED_268[11];
  volatile uint32_t GPDMA_C4TR2;
  volatile uint32_t GPDMA_C4BR1;
  volatile uint32_t GPDMA_C4SAR;
  volatile uint32_t GPDMA_C4DAR;
  volatile uint32_t RESERVED_2A4[10];
  volatile uint32_t GPDMA_C4LLR;
  volatile uint32_t GPDMA_C5LBAR;
  volatile uint32_t RESERVED_2D4[2];
  volatile uint32_t GPDMA_C5FCR;
  volatile uint32_t GPDMA_C5SR;
  volatile uint32_t GPDMA_C5CR;
  volatile uint32_t RESERVED_2E8[11];
  volatile uint32_t GPDMA_C5TR2;
  volatile uint32_t GPDMA_C5BR1;
  volatile uint32_t GPDMA_C5SAR;
  volatile uint32_t GPDMA_C5DAR;
  volatile uint32_t RESERVED_324[10];
  volatile uint32_t GPDMA_C5LLR;
  volatile uint32_t GPDMA_C6LBAR;
  volatile uint32_t RESERVED_354[2];
  volatile uint32_t GPDMA_C6FCR;
  volatile uint32_t GPDMA_C6SR;
  volatile uint32_t GPDMA_C6CR;
  volatile uint32_t RESERVED_368[11];
  volatile uint32_t GPDMA_C6TR2;
  volatile uint32_t GPDMA_C6BR1;
  volatile uint32_t GPDMA_C6SAR;
  volatile uint32_t GPDMA_C6DAR;
  volatile uint32_t RESERVED_3A4[10];
  volatile uint32_t GPDMA_C6LLR;
  volatile uint32_t GPDMA_C7LBAR;
  volatile uint32_t RESERVED_3D4[2];
  volatile uint32_t GPDMA_C7FCR;
  volatile uint32_t GPDMA_C7SR;
  volatile uint32_t GPDMA_C7CR;
  volatile uint32_t RESERVED_3E8[11];
  volatile uint32_t GPDMA_C7TR2;
  volatile uint32_t GPDMA_C7BR1;
  volatile uint32_t GPDMA_C7SAR;
  volatile uint32_t GPDMA_C7DAR;
  volatile uint32_t RESERVED_424[10];
  volatile uint32_t GPDMA_C7LLR;
  volatile uint32_t GPDMA_C8LBAR;
  volatile uint32_t RESERVED_454[2];
  volatile uint32_t GPDMA_C8FCR;
  volatile uint32_t GPDMA_C8SR;
  volatile uint32_t GPDMA_C8CR;
  volatile uint32_t RESERVED_468[11];
  volatile uint32_t GPDMA_C8TR2;
  volatile uint32_t GPDMA_C8BR1;
  volatile uint32_t GPDMA_C8SAR;
  volatile uint32_t GPDMA_C8DAR;
  volatile uint32_t RESERVED_4A4[10];
  volatile uint32_t GPDMA_C8LLR;
  volatile uint32_t GPDMA_C9LBAR;
  volatile uint32_t RESERVED_4D4[2];
  volatile uint32_t GPDMA_C9FCR;
  volatile uint32_t GPDMA_C9SR;
  volatile uint32_t GPDMA_C9CR;
  volatile uint32_t RESERVED_4E8[11];
  volatile uint32_t GPDMA_C9TR2;
  volatile uint32_t GPDMA_C9BR1;
  volatile uint32_t GPDMA_C9SAR;
  volatile uint32_t GPDMA_C9DAR;
  volatile uint32_t RESERVED_524[10];
  volatile uint32_t GPDMA_C9LLR;
  volatile uint32_t GPDMA_C10LBAR;
  volatile uint32_t RESERVED_554[2];
  volatile uint32_t GPDMA_C10FCR;
  volatile uint32_t GPDMA_C10SR;
  volatile uint32_t GPDMA_C10CR;
  volatile uint32_t RESERVED_568[11];
  volatile uint32_t GPDMA_C10TR2;
  volatile uint32_t GPDMA_C10BR1;
  volatile uint32_t GPDMA_C10SAR;
  volatile uint32_t GPDMA_C10DAR;
  volatile uint32_t RESERVED_5A4[10];
  volatile uint32_t GPDMA_C10LLR;
  volatile uint32_t GPDMA_C11LBAR;
  volatile uint32_t RESERVED_5D4[2];
  volatile uint32_t GPDMA_C11FCR;
  volatile uint32_t GPDMA_C11SR;
  volatile uint32_t GPDMA_C11CR;
  volatile uint32_t RESERVED_5E8[11];
  volatile uint32_t GPDMA_C11TR2;
  volatile uint32_t GPDMA_C11BR1;
  volatile uint32_t GPDMA_C11SAR;
  volatile uint32_t GPDMA_C11DAR;
  volatile uint32_t RESERVED_624[10];
  volatile uint32_t GPDMA_C11LLR;
  volatile uint32_t GPDMA_C12LBAR;
  volatile uint32_t RESERVED_654[2];
  volatile uint32_t GPDMA_C12FCR;
  volatile uint32_t GPDMA_C12SR;
  volatile uint32_t GPDMA_C12CR;
  volatile uint32_t RESERVED_668[11];
  volatile uint32_t GPDMA_C12TR2;
  volatile uint32_t GPDMA_C12BR1;
  volatile uint32_t GPDMA_C12SAR;
  volatile uint32_t GPDMA_C12DAR;
  volatile uint32_t GPDMA_C12TR3;
  volatile uint32_t GPDMA_C12BR2;
  volatile uint32_t RESERVED_6AC[8];
  volatile uint32_t GPDMA_C12LLR;
  volatile uint32_t GPDMA_C13LBAR;
  volatile uint32_t RESERVED_6D4[2];
  volatile uint32_t GPDMA_C13FCR;
  volatile uint32_t GPDMA_C13SR;
  volatile uint32_t GPDMA_C13CR;
  volatile uint32_t RESERVED_6E8[11];
  volatile uint32_t GPDMA_C13TR2;
  volatile uint32_t GPDMA_C13BR1;
  volatile uint32_t GPDMA_C13SAR;
  volatile uint32_t GPDMA_C13DAR;
  volatile uint32_t GPDMA_C13TR3;
  volatile uint32_t GPDMA_C13BR2;
  volatile uint32_t RESERVED_72C[8];
  volatile uint32_t GPDMA_C13LLR;
  volatile uint32_t GPDMA_C14LBAR;
  volatile uint32_t RESERVED_754[2];
  volatile uint32_t GPDMA_C14FCR;
  volatile uint32_t GPDMA_C14SR;
  volatile uint32_t GPDMA_C14CR;
  volatile uint32_t RESERVED_768[11];
  volatile uint32_t GPDMA_C14TR2;
  volatile uint32_t GPDMA_C14BR1;
  volatile uint32_t GPDMA_C14SAR;
  volatile uint32_t GPDMA_C14DAR;
  volatile uint32_t GPDMA_C14TR3;
  volatile uint32_t GPDMA_C14BR2;
  volatile uint32_t RESERVED_7AC[8];
  volatile uint32_t GPDMA_C14LLR;
  volatile uint32_t GPDMA_C15LBAR;
  volatile uint32_t RESERVED_7D4[2];
  volatile uint32_t GPDMA_C15FCR;
  volatile uint32_t GPDMA_C15SR;
  volatile uint32_t GPDMA_C15CR;
  volatile uint32_t RESERVED_7E8[11];
  volatile uint32_t GPDMA_C15TR2;
  volatile uint32_t GPDMA_C15BR1;
  volatile uint32_t GPDMA_C15SAR;
  volatile uint32_t GPDMA_C15DAR;
  volatile uint32_t GPDMA_C15TR3;
  volatile uint32_t GPDMA_C15BR2;
  volatile uint32_t RESERVED_82C[8];
  volatile uint32_t GPDMA_C15LLR;
} zl_gpdma1_t;

#define ZL_GPDMA1 ((zl_gpdma1_t *)0x40020000u)
#define ZL_SEC_GPDMA1 ((zl_gpdma1_t *)0x50020000u)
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
  volatile uint32_t GPIO_BRR;
  volatile uint32_t GPIO_HSLVR;
  volatile uint32_t GPIO_SECCFGR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x42020000u)
#define ZL_SEC_GPIOA ((zl_gpioa_t *)0x52020000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x42020400u)
#define ZL_SEC_GPIOB ((zl_gpioa_t *)0x52020400u)
#define ZL_GPIOC ((zl_gpioa_t *)0x42020800u)
#define ZL_SEC_GPIOC ((zl_gpioa_t *)0x52020800u)
#define ZL_GPIOD ((zl_gpioa_t *)0x42020C00u)
#define ZL_SEC_GPIOD ((zl_gpioa_t *)0x52020C00u)
#define ZL_GPIOE ((zl_gpioa_t *)0x42021000u)
#define ZL_SEC_GPIOE ((zl_gpioa_t *)0x52021000u)
#define ZL_GPIOF ((zl_gpioa_t *)0x42021400u)
#define ZL_SEC_GPIOF ((zl_gpioa_t *)0x52021400u)
#define ZL_GPIOG ((zl_gpioa_t *)0x42021800u)
#define ZL_SEC_GPIOG ((zl_gpioa_t *)0x52021800u)
#define ZL_GPIOH ((zl_gpioa_t *)0x42021C00u)
#define ZL_SEC_GPIOH ((zl_gpioa_t *)0x52021C00u)
#define ZL_GPIOI ((zl_gpioa_t *)0x42022000u)
#define ZL_SEC_GPIOI ((zl_gpioa_t *)0x52022000u)
#define ZL_GPIOJ ((zl_gpioa_t *)0x42022400u)
#define ZL_SEC_GPIOJ ((zl_gpioa_t *)0x52022400u)
typedef struct {
  volatile uint32_t MPCBB1_CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t MPCBB1_CFGLOCK1;
  volatile uint32_t MPCBB1_CFGLOCK2;
  volatile uint32_t RESERVED_18[58];
  volatile uint32_t MPCBB1_SECCFGR0;
  volatile uint32_t MPCBB1_SECCFGR1;
  volatile uint32_t MPCBB1_SECCFGR2;
  volatile uint32_t MPCBB1_SECCFGR3;
  volatile uint32_t MPCBB1_SECCFGR4;
  volatile uint32_t MPCBB1_SECCFGR5;
  volatile uint32_t MPCBB1_SECCFGR6;
  volatile uint32_t MPCBB1_SECCFGR7;
  volatile uint32_t MPCBB1_SECCFGR8;
  volatile uint32_t MPCBB1_SECCFGR9;
  volatile uint32_t MPCBB1_SECCFGR10;
  volatile uint32_t MPCBB1_SECCFGR11;
  volatile uint32_t MPCBB1_SECCFGR12;
  volatile uint32_t MPCBB1_SECCFGR13;
  volatile uint32_t MPCBB1_SECCFGR14;
  volatile uint32_t MPCBB1_SECCFGR15;
  volatile uint32_t MPCBB1_SECCFGR16;
  volatile uint32_t MPCBB1_SECCFGR17;
  volatile uint32_t MPCBB1_SECCFGR18;
  volatile uint32_t MPCBB1_SECCFGR19;
  volatile uint32_t MPCBB1_SECCFGR20;
  volatile uint32_t MPCBB1_SECCFGR21;
  volatile uint32_t MPCBB1_SECCFGR22;
  volatile uint32_t MPCBB1_SECCFGR23;
  volatile uint32_t MPCBB1_SECCFGR24;
  volatile uint32_t MPCBB1_SECCFGR25;
  volatile uint32_t MPCBB1_SECCFGR26;
  volatile uint32_t MPCBB1_SECCFGR27;
  volatile uint32_t MPCBB1_SECCFGR28;
  volatile uint32_t MPCBB1_SECCFGR29;
  volatile uint32_t MPCBB1_SECCFGR30;
  volatile uint32_t MPCBB1_SECCFGR31;
  volatile uint32_t MPCBB1_SECCFGR32;
  volatile uint32_t MPCBB1_SECCFGR33;
  volatile uint32_t MPCBB1_SECCFGR34;
  volatile uint32_t MPCBB1_SECCFGR35;
  volatile uint32_t MPCBB1_SECCFGR36;
  volatile uint32_t MPCBB1_SECCFGR37;
  volatile uint32_t MPCBB1_SECCFGR38;
  volatile uint32_t MPCBB1_SECCFGR39;
  volatile uint32_t MPCBB1_SECCFGR40;
  volatile uint32_t MPCBB1_SECCFGR41;
  volatile uint32_t MPCBB1_SECCFGR42;
  volatile uint32_t MPCBB1_SECCFGR43;
  volatile uint32_t MPCBB1_SECCFGR44;
  volatile uint32_t MPCBB1_SECCFGR45;
  volatile uint32_t MPCBB1_SECCFGR46;
  volatile uint32_t MPCBB1_SECCFGR47;
  volatile uint32_t MPCBB1_SECCFGR48;
  volatile uint32_t MPCBB1_SECCFGR49;
  volatile uint32_t MPCBB1_SECCFGR50;
  volatile uint32_t MPCBB1_SECCFGR51;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t MPCBB1_PRIVCFGR0;
  volatile uint32_t MPCBB1_PRIVCFGR1;
  volatile uint32_t MPCBB1_PRIVCFGR2;
  volatile uint32_t MPCBB1_PRIVCFGR3;
  volatile uint32_t MPCBB1_PRIVCFGR4;
  volatile uint32_t MPCBB1_PRIVCFGR5;
  volatile uint32_t MPCBB1_PRIVCFGR6;
  volatile uint32_t MPCBB1_PRIVCFGR7;
  volatile uint32_t MPCBB1_PRIVCFGR8;
  volatile uint32_t MPCBB1_PRIVCFGR9;
  volatile uint32_t MPCBB1_PRIVCFGR10;
  volatile uint32_t MPCBB1_PRIVCFGR11;
  volatile uint32_t MPCBB1_PRIVCFGR12;
  volatile uint32_t MPCBB1_PRIVCFGR13;
  volatile uint32_t MPCBB1_PRIVCFGR14;
  volatile uint32_t MPCBB1_PRIVCFGR15;
  volatile uint32_t MPCBB1_PRIVCFGR16;
  volatile uint32_t MPCBB1_PRIVCFGR17;
  volatile uint32_t MPCBB1_PRIVCFGR18;
  volatile uint32_t MPCBB1_PRIVCFGR19;
  volatile uint32_t MPCBB1_PRIVCFGR20;
  volatile uint32_t MPCBB1_PRIVCFGR21;
  volatile uint32_t MPCBB1_PRIVCFGR22;
  volatile uint32_t MPCBB1_PRIVCFGR23;
  volatile uint32_t MPCBB1_PRIVCFGR24;
  volatile uint32_t MPCBB1_PRIVCFGR25;
  volatile uint32_t MPCBB1_PRIVCFGR26;
  volatile uint32_t MPCBB1_PRIVCFGR27;
  volatile uint32_t MPCBB1_PRIVCFGR28;
  volatile uint32_t MPCBB1_PRIVCFGR29;
  volatile uint32_t MPCBB1_PRIVCFGR30;
  volatile uint32_t MPCBB1_PRIVCFGR31;
  volatile uint32_t MPCBB1_PRIVCFGR32;
  volatile uint32_t MPCBB1_PRIVCFGR33;
  volatile uint32_t MPCBB1_PRIVCFGR34;
  volatile uint32_t MPCBB1_PRIVCFGR35;
  volatile uint32_t MPCBB1_PRIVCFGR36;
  volatile uint32_t MPCBB1_PRIVCFGR37;
  volatile uint32_t MPCBB1_PRIVCFGR38;
  volatile uint32_t MPCBB1_PRIVCFGR39;
  volatile uint32_t MPCBB1_PRIVCFGR40;
  volatile uint32_t MPCBB1_PRIVCFGR41;
  volatile uint32_t MPCBB1_PRIVCFGR42;
  volatile uint32_t MPCBB1_PRIVCFGR43;
  volatile uint32_t MPCBB1_PRIVCFGR44;
  volatile uint32_t MPCBB1_PRIVCFGR45;
  volatile uint32_t MPCBB1_PRIVCFGR46;
  volatile uint32_t MPCBB1_PRIVCFGR47;
  volatile uint32_t MPCBB1_PRIVCFGR48;
  volatile uint32_t MPCBB1_PRIVCFGR49;
  volatile uint32_t MPCBB1_PRIVCFGR50;
  volatile uint32_t MPCBB1_PRIVCFGR51;
} zl_gtzc1_mpcbb1_t;

#define ZL_GTZC1_MPCBB1 ((zl_gtzc1_mpcbb1_t *)0x40032C00u)
#define ZL_SEC_GTZC1_MPCBB1 ((zl_gtzc1_mpcbb1_t *)0x50032C00u)
typedef struct {
  volatile uint32_t MPCBB2_CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t MPCBB2_CFGLOCK1;
  volatile uint32_t MPCBB2_CFGLOCK2;
  volatile uint32_t RESERVED_18[58];
  volatile uint32_t MPCBB2_SECCFGR0;
  volatile uint32_t MPCBB2_SECCFGR1;
  volatile uint32_t MPCBB2_SECCFGR2;
  volatile uint32_t MPCBB2_SECCFGR3;
  volatile uint32_t MPCBB2_SECCFGR4;
  volatile uint32_t MPCBB2_SECCFGR5;
  volatile uint32_t MPCBB2_SECCFGR6;
  volatile uint32_t MPCBB2_SECCFGR7;
  volatile uint32_t MPCBB2_SECCFGR8;
  volatile uint32_t MPCBB2_SECCFGR9;
  volatile uint32_t MPCBB2_SECCFGR10;
  volatile uint32_t MPCBB2_SECCFGR11;
  volatile uint32_t MPCBB2_SECCFGR12;
  volatile uint32_t MPCBB2_SECCFGR13;
  volatile uint32_t MPCBB2_SECCFGR14;
  volatile uint32_t MPCBB2_SECCFGR15;
  volatile uint32_t MPCBB2_SECCFGR16;
  volatile uint32_t MPCBB2_SECCFGR17;
  volatile uint32_t MPCBB2_SECCFGR18;
  volatile uint32_t MPCBB2_SECCFGR19;
  volatile uint32_t MPCBB2_SECCFGR20;
  volatile uint32_t MPCBB2_SECCFGR21;
  volatile uint32_t MPCBB2_SECCFGR22;
  volatile uint32_t MPCBB2_SECCFGR23;
  volatile uint32_t MPCBB2_SECCFGR24;
  volatile uint32_t MPCBB2_SECCFGR25;
  volatile uint32_t MPCBB2_SECCFGR26;
  volatile uint32_t MPCBB2_SECCFGR27;
  volatile uint32_t MPCBB2_SECCFGR28;
  volatile uint32_t MPCBB2_SECCFGR29;
  volatile uint32_t MPCBB2_SECCFGR30;
  volatile uint32_t MPCBB2_SECCFGR31;
  volatile uint32_t MPCBB2_SECCFGR32;
  volatile uint32_t MPCBB2_SECCFGR33;
  volatile uint32_t MPCBB2_SECCFGR34;
  volatile uint32_t MPCBB2_SECCFGR35;
  volatile uint32_t MPCBB2_SECCFGR36;
  volatile uint32_t MPCBB2_SECCFGR37;
  volatile uint32_t MPCBB2_SECCFGR38;
  volatile uint32_t MPCBB2_SECCFGR39;
  volatile uint32_t MPCBB2_SECCFGR40;
  volatile uint32_t MPCBB2_SECCFGR41;
  volatile uint32_t MPCBB2_SECCFGR42;
  volatile uint32_t MPCBB2_SECCFGR43;
  volatile uint32_t MPCBB2_SECCFGR44;
  volatile uint32_t MPCBB2_SECCFGR45;
  volatile uint32_t MPCBB2_SECCFGR46;
  volatile uint32_t MPCBB2_SECCFGR47;
  volatile uint32_t MPCBB2_SECCFGR48;
  volatile uint32_t MPCBB2_SECCFGR49;
  volatile uint32_t MPCBB2_SECCFGR50;
  volatile uint32_t MPCBB2_SECCFGR51;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t MPCBB2_PRIVCFGR0;
  volatile uint32_t MPCBB2_PRIVCFGR1;
  volatile uint32_t MPCBB2_PRIVCFGR2;
  volatile uint32_t MPCBB2_PRIVCFGR3;
  volatile uint32_t MPCBB2_PRIVCFGR4;
  volatile uint32_t MPCBB2_PRIVCFGR5;
  volatile uint32_t MPCBB2_PRIVCFGR6;
  volatile uint32_t MPCBB2_PRIVCFGR7;
  volatile uint32_t MPCBB2_PRIVCFGR8;
  volatile uint32_t MPCBB2_PRIVCFGR9;
  volatile uint32_t MPCBB2_PRIVCFGR10;
  volatile uint32_t MPCBB2_PRIVCFGR11;
  volatile uint32_t MPCBB2_PRIVCFGR12;
  volatile uint32_t MPCBB2_PRIVCFGR13;
  volatile uint32_t MPCBB2_PRIVCFGR14;
  volatile uint32_t MPCBB2_PRIVCFGR15;
  volatile uint32_t MPCBB2_PRIVCFGR16;
  volatile uint32_t MPCBB2_PRIVCFGR17;
  volatile uint32_t MPCBB2_PRIVCFGR18;
  volatile uint32_t MPCBB2_PRIVCFGR19;
  volatile uint32_t MPCBB2_PRIVCFGR20;
  volatile uint32_t MPCBB2_PRIVCFGR21;
  volatile uint32_t MPCBB2_PRIVCFGR22;
  volatile uint32_t MPCBB2_PRIVCFGR23;
  volatile uint32_t MPCBB2_PRIVCFGR24;
  volatile uint32_t MPCBB2_PRIVCFGR25;
  volatile uint32_t MPCBB2_PRIVCFGR26;
  volatile uint32_t MPCBB2_PRIVCFGR27;
  volatile uint32_t MPCBB2_PRIVCFGR28;
  volatile uint32_t MPCBB2_PRIVCFGR29;
  volatile uint32_t MPCBB2_PRIVCFGR30;
  volatile uint32_t MPCBB2_PRIVCFGR31;
  volatile uint32_t MPCBB2_PRIVCFGR32;
  volatile uint32_t MPCBB2_PRIVCFGR33;
  volatile uint32_t MPCBB2_PRIVCFGR34;
  volatile uint32_t MPCBB2_PRIVCFGR35;
  volatile uint32_t MPCBB2_PRIVCFGR36;
  volatile uint32_t MPCBB2_PRIVCFGR37;
  volatile uint32_t MPCBB2_PRIVCFGR38;
  volatile uint32_t MPCBB2_PRIVCFGR39;
  volatile uint32_t MPCBB2_PRIVCFGR40;
  volatile uint32_t MPCBB2_PRIVCFGR41;
  volatile uint32_t MPCBB2_PRIVCFGR42;
  volatile uint32_t MPCBB2_PRIVCFGR43;
  volatile uint32_t MPCBB2_PRIVCFGR44;
  volatile uint32_t MPCBB2_PRIVCFGR45;
  volatile uint32_t MPCBB2_PRIVCFGR46;
  volatile uint32_t MPCBB2_PRIVCFGR47;
  volatile uint32_t MPCBB2_PRIVCFGR48;
  volatile uint32_t MPCBB2_PRIVCFGR49;
  volatile uint32_t MPCBB2_PRIVCFGR50;
  volatile uint32_t MPCBB2_PRIVCFGR51;
} zl_gtzc1_mpcbb2_t;

#define ZL_GTZC1_MPCBB2 ((zl_gtzc1_mpcbb2_t *)0x40033000u)
#define ZL_SEC_GTZC1_MPCBB2 ((zl_gtzc1_mpcbb2_t *)0x50033000u)
typedef struct {
  volatile uint32_t MPCBB3_CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t MPCBB3_CFGLOCK1;
  volatile uint32_t MPCBB3_CFGLOCK2;
  volatile uint32_t RESERVED_18[58];
  volatile uint32_t MPCBB3_SECCFGR0;
  volatile uint32_t MPCBB3_SECCFGR1;
  volatile uint32_t MPCBB3_SECCFGR2;
  volatile uint32_t MPCBB3_SECCFGR3;
  volatile uint32_t MPCBB3_SECCFGR4;
  volatile uint32_t MPCBB3_SECCFGR5;
  volatile uint32_t MPCBB3_SECCFGR6;
  volatile uint32_t MPCBB3_SECCFGR7;
  volatile uint32_t MPCBB3_SECCFGR8;
  volatile uint32_t MPCBB3_SECCFGR9;
  volatile uint32_t MPCBB3_SECCFGR10;
  volatile uint32_t MPCBB3_SECCFGR11;
  volatile uint32_t MPCBB3_SECCFGR12;
  volatile uint32_t MPCBB3_SECCFGR13;
  volatile uint32_t MPCBB3_SECCFGR14;
  volatile uint32_t MPCBB3_SECCFGR15;
  volatile uint32_t MPCBB3_SECCFGR16;
  volatile uint32_t MPCBB3_SECCFGR17;
  volatile uint32_t MPCBB3_SECCFGR18;
  volatile uint32_t MPCBB3_SECCFGR19;
  volatile uint32_t MPCBB3_SECCFGR20;
  volatile uint32_t MPCBB3_SECCFGR21;
  volatile uint32_t MPCBB3_SECCFGR22;
  volatile uint32_t MPCBB3_SECCFGR23;
  volatile uint32_t MPCBB3_SECCFGR24;
  volatile uint32_t MPCBB3_SECCFGR25;
  volatile uint32_t MPCBB3_SECCFGR26;
  volatile uint32_t MPCBB3_SECCFGR27;
  volatile uint32_t MPCBB3_SECCFGR28;
  volatile uint32_t MPCBB3_SECCFGR29;
  volatile uint32_t MPCBB3_SECCFGR30;
  volatile uint32_t MPCBB3_SECCFGR31;
  volatile uint32_t MPCBB3_SECCFGR32;
  volatile uint32_t MPCBB3_SECCFGR33;
  volatile uint32_t MPCBB3_SECCFGR34;
  volatile uint32_t MPCBB3_SECCFGR35;
  volatile uint32_t MPCBB3_SECCFGR36;
  volatile uint32_t MPCBB3_SECCFGR37;
  volatile uint32_t MPCBB3_SECCFGR38;
  volatile uint32_t MPCBB3_SECCFGR39;
  volatile uint32_t MPCBB3_SECCFGR40;
  volatile uint32_t MPCBB3_SECCFGR41;
  volatile uint32_t MPCBB3_SECCFGR42;
  volatile uint32_t MPCBB3_SECCFGR43;
  volatile uint32_t MPCBB3_SECCFGR44;
  volatile uint32_t MPCBB3_SECCFGR45;
  volatile uint32_t MPCBB3_SECCFGR46;
  volatile uint32_t MPCBB3_SECCFGR47;
  volatile uint32_t MPCBB3_SECCFGR48;
  volatile uint32_t MPCBB3_SECCFGR49;
  volatile uint32_t MPCBB3_SECCFGR50;
  volatile uint32_t MPCBB3_SECCFGR51;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t MPCBB3_PRIVCFGR0;
  volatile uint32_t MPCBB3_PRIVCFGR1;
  volatile uint32_t MPCBB3_PRIVCFGR2;
  volatile uint32_t MPCBB3_PRIVCFGR3;
  volatile uint32_t MPCBB3_PRIVCFGR4;
  volatile uint32_t MPCBB3_PRIVCFGR5;
  volatile uint32_t MPCBB3_PRIVCFGR6;
  volatile uint32_t MPCBB3_PRIVCFGR7;
  volatile uint32_t MPCBB3_PRIVCFGR8;
  volatile uint32_t MPCBB3_PRIVCFGR9;
  volatile uint32_t MPCBB3_PRIVCFGR10;
  volatile uint32_t MPCBB3_PRIVCFGR11;
  volatile uint32_t MPCBB3_PRIVCFGR12;
  volatile uint32_t MPCBB3_PRIVCFGR13;
  volatile uint32_t MPCBB3_PRIVCFGR14;
  volatile uint32_t MPCBB3_PRIVCFGR15;
  volatile uint32_t MPCBB3_PRIVCFGR16;
  volatile uint32_t MPCBB3_PRIVCFGR17;
  volatile uint32_t MPCBB3_PRIVCFGR18;
  volatile uint32_t MPCBB3_PRIVCFGR19;
  volatile uint32_t MPCBB3_PRIVCFGR20;
  volatile uint32_t MPCBB3_PRIVCFGR21;
  volatile uint32_t MPCBB3_PRIVCFGR22;
  volatile uint32_t MPCBB3_PRIVCFGR23;
  volatile uint32_t MPCBB3_PRIVCFGR24;
  volatile uint32_t MPCBB3_PRIVCFGR25;
  volatile uint32_t MPCBB3_PRIVCFGR26;
  volatile uint32_t MPCBB3_PRIVCFGR27;
  volatile uint32_t MPCBB3_PRIVCFGR28;
  volatile uint32_t MPCBB3_PRIVCFGR29;
  volatile uint32_t MPCBB3_PRIVCFGR30;
  volatile uint32_t MPCBB3_PRIVCFGR31;
  volatile uint32_t MPCBB3_PRIVCFGR32;
  volatile uint32_t MPCBB3_PRIVCFGR33;
  volatile uint32_t MPCBB3_PRIVCFGR34;
  volatile uint32_t MPCBB3_PRIVCFGR35;
  volatile uint32_t MPCBB3_PRIVCFGR36;
  volatile uint32_t MPCBB3_PRIVCFGR37;
  volatile uint32_t MPCBB3_PRIVCFGR38;
  volatile uint32_t MPCBB3_PRIVCFGR39;
  volatile uint32_t MPCBB3_PRIVCFGR40;
  volatile uint32_t MPCBB3_PRIVCFGR41;
  volatile uint32_t MPCBB3_PRIVCFGR42;
  volatile uint32_t MPCBB3_PRIVCFGR43;
  volatile uint32_t MPCBB3_PRIVCFGR44;
  volatile uint32_t MPCBB3_PRIVCFGR45;
  volatile uint32_t MPCBB3_PRIVCFGR46;
  volatile uint32_t MPCBB3_PRIVCFGR47;
  volatile uint32_t MPCBB3_PRIVCFGR48;
  volatile uint32_t MPCBB3_PRIVCFGR49;
  volatile uint32_t MPCBB3_PRIVCFGR50;
  volatile uint32_t MPCBB3_PRIVCFGR51;
} zl_gtzc1_mpcbb3_t;

#define ZL_GTZC1_MPCBB3 ((zl_gtzc1_mpcbb3_t *)0x40033400u)
#define ZL_SEC_GTZC1_MPCBB3 ((zl_gtzc1_mpcbb3_t *)0x50033400u)
typedef struct {
  volatile uint32_t MPCBB5_CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t MPCBB5_CFGLOCK1;
  volatile uint32_t MPCBB5_CFGLOCK2;
  volatile uint32_t RESERVED_18[58];
  volatile uint32_t MPCBB5_SECCFGR0;
  volatile uint32_t MPCBB5_SECCFGR1;
  volatile uint32_t MPCBB5_SECCFGR2;
  volatile uint32_t MPCBB5_SECCFGR3;
  volatile uint32_t MPCBB5_SECCFGR4;
  volatile uint32_t MPCBB5_SECCFGR5;
  volatile uint32_t MPCBB5_SECCFGR6;
  volatile uint32_t MPCBB5_SECCFGR7;
  volatile uint32_t MPCBB5_SECCFGR8;
  volatile uint32_t MPCBB5_SECCFGR9;
  volatile uint32_t MPCBB5_SECCFGR10;
  volatile uint32_t MPCBB5_SECCFGR11;
  volatile uint32_t MPCBB5_SECCFGR12;
  volatile uint32_t MPCBB5_SECCFGR13;
  volatile uint32_t MPCBB5_SECCFGR14;
  volatile uint32_t MPCBB5_SECCFGR15;
  volatile uint32_t MPCBB5_SECCFGR16;
  volatile uint32_t MPCBB5_SECCFGR17;
  volatile uint32_t MPCBB5_SECCFGR18;
  volatile uint32_t MPCBB5_SECCFGR19;
  volatile uint32_t MPCBB5_SECCFGR20;
  volatile uint32_t MPCBB5_SECCFGR21;
  volatile uint32_t MPCBB5_SECCFGR22;
  volatile uint32_t MPCBB5_SECCFGR23;
  volatile uint32_t MPCBB5_SECCFGR24;
  volatile uint32_t MPCBB5_SECCFGR25;
  volatile uint32_t MPCBB5_SECCFGR26;
  volatile uint32_t MPCBB5_SECCFGR27;
  volatile uint32_t MPCBB5_SECCFGR28;
  volatile uint32_t MPCBB5_SECCFGR29;
  volatile uint32_t MPCBB5_SECCFGR30;
  volatile uint32_t MPCBB5_SECCFGR31;
  volatile uint32_t MPCBB5_SECCFGR32;
  volatile uint32_t MPCBB5_SECCFGR33;
  volatile uint32_t MPCBB5_SECCFGR34;
  volatile uint32_t MPCBB5_SECCFGR35;
  volatile uint32_t MPCBB5_SECCFGR36;
  volatile uint32_t MPCBB5_SECCFGR37;
  volatile uint32_t MPCBB5_SECCFGR38;
  volatile uint32_t MPCBB5_SECCFGR39;
  volatile uint32_t MPCBB5_SECCFGR40;
  volatile uint32_t MPCBB5_SECCFGR41;
  volatile uint32_t MPCBB5_SECCFGR42;
  volatile uint32_t MPCBB5_SECCFGR43;
  volatile uint32_t MPCBB5_SECCFGR44;
  volatile uint32_t MPCBB5_SECCFGR45;
  volatile uint32_t MPCBB5_SECCFGR46;
  volatile uint32_t MPCBB5_SECCFGR47;
  volatile uint32_t MPCBB5_SECCFGR48;
  volatile uint32_t MPCBB5_SECCFGR49;
  volatile uint32_t MPCBB5_SECCFGR50;
  volatile uint32_t MPCBB5_SECCFGR51;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t MPCBB5_PRIVCFGR0;
  volatile uint32_t MPCBB5_PRIVCFGR1;
  volatile uint32_t MPCBB5_PRIVCFGR2;
  volatile uint32_t MPCBB5_PRIVCFGR3;
  volatile uint32_t MPCBB5_PRIVCFGR4;
  volatile uint32_t MPCBB5_PRIVCFGR5;
  volatile uint32_t MPCBB5_PRIVCFGR6;
  volatile uint32_t MPCBB5_PRIVCFGR7;
  volatile uint32_t MPCBB5_PRIVCFGR8;
  volatile uint32_t MPCBB5_PRIVCFGR9;
  volatile uint32_t MPCBB5_PRIVCFGR10;
  volatile uint32_t MPCBB5_PRIVCFGR11;
  volatile uint32_t MPCBB5_PRIVCFGR12;
  volatile uint32_t MPCBB5_PRIVCFGR13;
  volatile uint32_t MPCBB5_PRIVCFGR14;
  volatile uint32_t MPCBB5_PRIVCFGR15;
  volatile uint32_t MPCBB5_PRIVCFGR16;
  volatile uint32_t MPCBB5_PRIVCFGR17;
  volatile uint32_t MPCBB5_PRIVCFGR18;
  volatile uint32_t MPCBB5_PRIVCFGR19;
  volatile uint32_t MPCBB5_PRIVCFGR20;
  volatile uint32_t MPCBB5_PRIVCFGR21;
  volatile uint32_t MPCBB5_PRIVCFGR22;
  volatile uint32_t MPCBB5_PRIVCFGR23;
  volatile uint32_t MPCBB5_PRIVCFGR24;
  volatile uint32_t MPCBB5_PRIVCFGR25;
  volatile uint32_t MPCBB5_PRIVCFGR26;
  volatile uint32_t MPCBB5_PRIVCFGR27;
  volatile uint32_t MPCBB5_PRIVCFGR28;
  volatile uint32_t MPCBB5_PRIVCFGR29;
  volatile uint32_t MPCBB5_PRIVCFGR30;
  volatile uint32_t MPCBB5_PRIVCFGR31;
  volatile uint32_t MPCBB5_PRIVCFGR32;
  volatile uint32_t MPCBB5_PRIVCFGR33;
  volatile uint32_t MPCBB5_PRIVCFGR34;
  volatile uint32_t MPCBB5_PRIVCFGR35;
  volatile uint32_t MPCBB5_PRIVCFGR36;
  volatile uint32_t MPCBB5_PRIVCFGR37;
  volatile uint32_t MPCBB5_PRIVCFGR38;
  volatile uint32_t MPCBB5_PRIVCFGR39;
  volatile uint32_t MPCBB5_PRIVCFGR40;
  volatile uint32_t MPCBB5_PRIVCFGR41;
  volatile uint32_t MPCBB5_PRIVCFGR42;
  volatile uint32_t MPCBB5_PRIVCFGR43;
  volatile uint32_t MPCBB5_PRIVCFGR44;
  volatile uint32_t MPCBB5_PRIVCFGR45;
  volatile uint32_t MPCBB5_PRIVCFGR46;
  volatile uint32_t MPCBB5_PRIVCFGR47;
  volatile uint32_t MPCBB5_PRIVCFGR48;
  volatile uint32_t MPCBB5_PRIVCFGR49;
  volatile uint32_t MPCBB5_PRIVCFGR50;
  volatile uint32_t MPCBB5_PRIVCFGR51;
} zl_gtzc1_mpcbb5_t;

#define ZL_GTZC1_MPCBB5 ((zl_gtzc1_mpcbb5_t *)0x40033800u)
#define ZL_SEC_GTZC1_MPCBB5 ((zl_gtzc1_mpcbb5_t *)0x50033800u)
typedef struct {
  volatile uint32_t IER1;
  volatile uint32_t IER2;
  volatile uint32_t IER3;
  volatile uint32_t IER4;
  volatile uint32_t SR1;
  volatile uint32_t SR2;
  volatile uint32_t SR3;
  volatile uint32_t SR4;
  volatile uint32_t FCR1;
  volatile uint32_t FCR2;
  volatile uint32_t FCR3;
  volatile uint32_t FCR4;
} zl_gtzc1_tzic_t;

#define ZL_GTZC1_TZIC ((zl_gtzc1_tzic_t *)0x40032800u)
#define ZL_SEC_GTZC1_TZIC ((zl_gtzc1_tzic_t *)0x50032800u)
typedef struct {
  volatile uint32_t TZSC_CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t TZSC_SECCFGR1;
  volatile uint32_t TZSC_SECCFGR2;
  volatile uint32_t TZSC_SECCFGR3;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t TZSC_PRIVCFGR1;
  volatile uint32_t TZSC_PRIVCFGR2;
  volatile uint32_t TZSC_PRIVCFGR3;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t TZSC_MPCWM1ACFGR;
  volatile uint32_t TZSC_MPCWM1AR;
  volatile uint32_t TZSC_MPCWM1BCFGR;
  volatile uint32_t TZSC_MPCWM1BR;
  volatile uint32_t TZSC_MPCWM2ACFGR;
  volatile uint32_t TZSC_MPCWM2AR;
  volatile uint32_t TZSC_MPCWM2BCFGR;
  volatile uint32_t TZSC_MPCWM2BR;
  volatile uint32_t TZSC_MPCWM3ACFGR;
  volatile uint32_t TZSC_MPCWM3AR;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t TZSC_MPCWM4ACFGR;
  volatile uint32_t TZSC_MPCWM4AR;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t TZSC_MPCWM5ACFGR;
  volatile uint32_t TZSC_MPCWM5AR;
  volatile uint32_t TZSC_MPCWM5BCFGR;
  volatile uint32_t TZSC_MPCWM5BR;
  volatile uint32_t TZSC_MPCWM6ACFGR;
  volatile uint32_t TZSC_MPCWM6AR;
  volatile uint32_t TZSC_MPCWM6BCFGR;
  volatile uint32_t TZSC_MPCWM6BR;
} zl_gtzc1_tzsc_t;

#define ZL_GTZC1_TZSC ((zl_gtzc1_tzsc_t *)0x40032400u)
#define ZL_SEC_GTZC1_TZSC ((zl_gtzc1_tzsc_t *)0x50032400u)
typedef struct {
  volatile uint32_t MPCBB4_CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t MPCBB4_CFGLOCK;
  volatile uint32_t RESERVED_14[59];
  volatile uint32_t MPCBB4_SECCFGR0;
  volatile uint32_t RESERVED_104[63];
  volatile uint32_t MPCBB4_PRIVCFGR0;
} zl_gtzc2_mpcbb4_t;

#define ZL_GTZC2_MPCBB4 ((zl_gtzc2_mpcbb4_t *)0x46023800u)
#define ZL_SEC_GTZC2_MPCBB4 ((zl_gtzc2_mpcbb4_t *)0x56023800u)
typedef struct {
  volatile uint32_t IER1;
  volatile uint32_t IER2;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t SR1;
  volatile uint32_t SR2;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t FCR1;
  volatile uint32_t FCR2;
} zl_gtzc2_tzic_t;

#define ZL_GTZC2_TZIC ((zl_gtzc2_tzic_t *)0x46023400u)
#define ZL_SEC_GTZC2_TZIC ((zl_gtzc2_tzic_t *)0x56023400u)
typedef struct {
  volatile uint32_t TZSC_CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t TZSC_SECCFGR1;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t TZSC_PRIVCFGR1;
} zl_gtzc2_tzsc_t;

#define ZL_GTZC2_TZSC ((zl_gtzc2_tzsc_t *)0x46023000u)
#define ZL_SEC_GTZC2_TZSC ((zl_gtzc2_tzsc_t *)0x56023000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t DIN;
  volatile uint32_t STR;
  volatile uint32_t HRA0;
  volatile uint32_t HRA1;
  volatile uint32_t HRA2;
  volatile uint32_t HRA3;
  volatile uint32_t HRA4;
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
  volatile uint32_t HR0;
  volatile uint32_t HR1;
  volatile uint32_t HR2;
  volatile uint32_t HR3;
  volatile uint32_t HR4;
  volatile uint32_t HR5;
  volatile uint32_t HR6;
  volatile uint32_t HR7;
} zl_hash_t;

#define ZL_HASH ((zl_hash_t *)0x420C0400u)
#define ZL_SEC_HASH ((zl_hash_t *)0x520C0400u)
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
  volatile uint32_t I2C_AUTOCR;
} zl_i2c1_t;

#define ZL_I2C1 ((zl_i2c1_t *)0x40005400u)
#define ZL_SEC_I2C1 ((zl_i2c1_t *)0x50005400u)
#define ZL_I2C2 ((zl_i2c1_t *)0x40005800u)
#define ZL_SEC_I2C2 ((zl_i2c1_t *)0x50005800u)
#define ZL_I2C3 ((zl_i2c1_t *)0x46002800u)
#define ZL_SEC_I2C3 ((zl_i2c1_t *)0x56002800u)
#define ZL_I2C4 ((zl_i2c1_t *)0x40008400u)
#define ZL_SEC_I2C4 ((zl_i2c1_t *)0x50008400u)
#define ZL_I2C5 ((zl_i2c1_t *)0x40009800u)
#define ZL_SEC_I2C5 ((zl_i2c1_t *)0x50009800u)
#define ZL_I2C6 ((zl_i2c1_t *)0x40009C00u)
#define ZL_SEC_I2C6 ((zl_i2c1_t *)0x50009C00u)
typedef struct {
  volatile uint32_t ICACHE_CR;
  volatile uint32_t ICACHE_SR;
  volatile uint32_t ICACHE_IER;
  volatile uint32_t ICACHE_FCR;
  volatile uint32_t ICACHE_HMONR;
  volatile uint32_t ICACHE_MMONR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t ICACHE_CRR0;
  volatile uint32_t ICACHE_CRR1;
  volatile uint32_t ICACHE_CRR2;
  volatile uint32_t ICACHE_CRR3;
} zl_icache_t;

#define ZL_ICache ((zl_icache_t *)0x40030400u)
#define ZL_SEC_ICache ((zl_icache_t *)0x50030400u)
typedef struct {
  volatile uint32_t KR;
  volatile uint32_t PR;
  volatile uint32_t RLR;
  volatile uint32_t SR;
  volatile uint32_t WINR;
  volatile uint32_t EWCR;
} zl_iwdg_t;

#define ZL_IWDG ((zl_iwdg_t *)0x40003000u)
#define ZL_SEC_IWDG ((zl_iwdg_t *)0x50003000u)
typedef struct {
  volatile uint32_t LPDMA_SECCFGR;
  volatile uint32_t LPDMA_PRIVCFGR;
  volatile uint32_t RESERVED_8;
  volatile uint32_t MISR;
  volatile uint32_t SMISR;
  volatile uint32_t RESERVED_14[15];
  volatile uint32_t LPDMA_C0LBAR;
  volatile uint32_t RESERVED_54[2];
  volatile uint32_t LPDMA_C0FCR;
  volatile uint32_t LPDMA_C0SR;
  volatile uint32_t LPDMA_C0CR;
  volatile uint32_t RESERVED_68[10];
  volatile uint32_t LPDMA_C0TR1;
  volatile uint32_t LPDMA_C0TR2;
  volatile uint32_t LPDMA_C0BR1;
  volatile uint32_t LPDMA_C0SAR;
  volatile uint32_t LPDMA_C0DAR;
  volatile uint32_t RESERVED_A4[10];
  volatile uint32_t LPDMA_C0LLR;
  volatile uint32_t LPDMA_C1LBAR;
  volatile uint32_t RESERVED_D4[2];
  volatile uint32_t LPDMA_C1FCR;
  volatile uint32_t LPDMA_C1SR;
  volatile uint32_t LPDMA_C1CR;
  volatile uint32_t RESERVED_E8[10];
  volatile uint32_t LPDMA_C1TR1;
  volatile uint32_t LPDMA_C1TR2;
  volatile uint32_t LPDMA_C1BR1;
  volatile uint32_t LPDMA_C1SAR;
  volatile uint32_t LPDMA_C1DAR;
  volatile uint32_t RESERVED_124[10];
  volatile uint32_t LPDMA_C1LLR;
  volatile uint32_t LPDMA_C2LBAR;
  volatile uint32_t RESERVED_154[2];
  volatile uint32_t LPDMA_C2FCR;
  volatile uint32_t LPDMA_C2SR;
  volatile uint32_t LPDMA_C2CR;
  volatile uint32_t RESERVED_168[10];
  volatile uint32_t LPDMA_C2TR1;
  volatile uint32_t LPDMA_C2TR2;
  volatile uint32_t LPDMA_C2BR1;
  volatile uint32_t LPDMA_C2SAR;
  volatile uint32_t LPDMA_C2DAR;
  volatile uint32_t RESERVED_1A4[10];
  volatile uint32_t LPDMA_C2LLR;
  volatile uint32_t LPDMA_C3LBAR;
  volatile uint32_t RESERVED_1D4[2];
  volatile uint32_t LPDMA_C3FCR;
  volatile uint32_t LPDMA_C3SR;
  volatile uint32_t LPDMA_C3CR;
  volatile uint32_t RESERVED_1E8[10];
  volatile uint32_t LPDMA_C3TR1;
  volatile uint32_t LPDMA_C3TR2;
  volatile uint32_t LPDMA_C3BR1;
  volatile uint32_t LPDMA_C3SAR;
  volatile uint32_t LPDMA_C3DAR;
  volatile uint32_t RESERVED_224[10];
  volatile uint32_t LPDMA_C3LLR;
} zl_lpdma1_t;

#define ZL_LPDMA1 ((zl_lpdma1_t *)0x46025000u)
#define ZL_SEC_LPDMA1 ((zl_lpdma1_t *)0x56025000u)
typedef struct {
  volatile uint32_t LPGPIO_MODER;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t LPGPIO_IDR;
  volatile uint32_t LPGPIO_ODR;
  volatile uint32_t LPGPIO_BSRR;
  volatile uint32_t RESERVED_1C[3];
  volatile uint32_t LPGPIO_BRR;
} zl_lpgpio1_t;

#define ZL_LPGPIO1 ((zl_lpgpio1_t *)0x46020000u)
#define ZL_SEC_LPGPIO1 ((zl_lpgpio1_t *)0x56020000u)
typedef struct {
  union {
    volatile uint32_t ISR_output;
    volatile uint32_t ISR_input;
  };
  union {
    volatile uint32_t ICR_output;
    volatile uint32_t ICR_input;
  };
  union {
    volatile uint32_t DIER_output;
    volatile uint32_t DIER_input;
  };
  volatile uint32_t CFGR;
  volatile uint32_t CR;
  volatile uint32_t CCR1;
  volatile uint32_t ARR;
  volatile uint32_t CNT;
  volatile uint32_t RESERVED_20;
  volatile uint32_t CFGR2;
  volatile uint32_t RCR;
  volatile uint32_t CCMR1;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CCR2;
} zl_lptim1_t;

#define ZL_LPTIM1 ((zl_lptim1_t *)0x46004400u)
#define ZL_SEC_LPTIM1 ((zl_lptim1_t *)0x56004400u)
#define ZL_LPTIM2 ((zl_lptim1_t *)0x40009400u)
#define ZL_SEC_LPTIM2 ((zl_lptim1_t *)0x50009400u)
#define ZL_LPTIM3 ((zl_lptim1_t *)0x46004800u)
#define ZL_SEC_LPTIM3 ((zl_lptim1_t *)0x56004800u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t DIER;
  volatile uint32_t CFGR;
  volatile uint32_t CR;
  volatile uint32_t CCR1;
  volatile uint32_t ARR;
  volatile uint32_t CNT;
  volatile uint32_t RESERVED_20;
  volatile uint32_t CFGR2;
  volatile uint32_t RCR;
  volatile uint32_t CCMR1;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CCR2;
} zl_lptim4_t;

#define ZL_LPTIM4 ((zl_lptim4_t *)0x46004C00u)
#define ZL_SEC_LPTIM4 ((zl_lptim4_t *)0x56004C00u)
typedef struct {
  union {
    volatile uint32_t CR1_enabled;
    volatile uint32_t CR1_disabled;
  };
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t BRR;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t RQR;
  union {
    volatile uint32_t ISR_enabled;
    volatile uint32_t ISR_disabled;
  };
  volatile uint32_t ICR;
  volatile uint32_t RDR;
  volatile uint32_t TDR;
  volatile uint32_t PRESC;
  volatile uint32_t AUTOCR;
} zl_lpuart1_t;

#define ZL_LPUART1 ((zl_lpuart1_t *)0x46002400u)
#define ZL_SEC_LPUART1 ((zl_lpuart1_t *)0x56002400u)
typedef struct {
  volatile uint32_t GCR;
  volatile uint32_t CKGCR;
  volatile uint32_t RESERVED_8[30];
  volatile uint32_t MDF_SITF0CR;
  volatile uint32_t MDF_BSMX0CR;
  volatile uint32_t MDF_DFLT0CR;
  volatile uint32_t MDF_DFLT0CICR;
  volatile uint32_t MDF_DFLT0RSFR;
  volatile uint32_t MDF_DFLT0INTR;
  volatile uint32_t MDF_OLD0CR;
  volatile uint32_t MDF_OLD0THLR;
  volatile uint32_t MDF_OLD0THHR;
  volatile uint32_t MDF_DLY0CR;
  volatile uint32_t MDF_SCD0CR;
  volatile uint32_t MDF_DFLT0IER;
  volatile uint32_t MDF_DFLT0ISR;
  volatile uint32_t MDF_OEC0CR;
  volatile uint32_t RESERVED_B8[13];
  volatile uint32_t MDF_SNPS0DR;
  volatile uint32_t MDF_DFLT0DR;
  volatile uint32_t RESERVED_F4[3];
  volatile uint32_t MDF_SITF1CR;
  volatile uint32_t MDF_BSMX1CR;
  volatile uint32_t MDF_DFLT1CR;
  volatile uint32_t MDF_DFLT1CICR;
  volatile uint32_t MDF_DFLT1RSFR;
  volatile uint32_t MDF_DFLT1INTR;
  volatile uint32_t MDF_OLD1CR;
  volatile uint32_t MDF_OLD1THLR;
  volatile uint32_t MDF_OLD1THHR;
  volatile uint32_t MDF_DLY1CR;
  volatile uint32_t MDF_SCD1CR;
  volatile uint32_t MDF_DFLT1IER;
  volatile uint32_t MDF_DFLT1ISR;
  volatile uint32_t MDF_OEC1CR;
  volatile uint32_t RESERVED_138[13];
  volatile uint32_t MDF_SNPS1DR;
  volatile uint32_t MDF_DFLT1DR;
  volatile uint32_t RESERVED_174[3];
  volatile uint32_t MDF_SITF2CR;
  volatile uint32_t MDF_BSMX2CR;
  volatile uint32_t MDF_DFLT2CR;
  volatile uint32_t MDF_DFLT2CICR;
  volatile uint32_t MDF_DFLT2RSFR;
  volatile uint32_t MDF_DFLT2INTR;
  volatile uint32_t MDF_OLD2CR;
  volatile uint32_t MDF_OLD2THLR;
  volatile uint32_t MDF_OLD2THHR;
  volatile uint32_t MDF_DLY2CR;
  volatile uint32_t MDF_SCD2CR;
  volatile uint32_t MDF_DFLT2IER;
  volatile uint32_t MDF_DFLT2ISR;
  volatile uint32_t MDF_OEC2CR;
  volatile uint32_t RESERVED_1B8[13];
  volatile uint32_t MDF_SNPS2DR;
  volatile uint32_t MDF_DFLT2DR;
  volatile uint32_t RESERVED_1F4[3];
  volatile uint32_t MDF_SITF3CR;
  volatile uint32_t MDF_BSMX3CR;
  volatile uint32_t MDF_DFLT3CR;
  volatile uint32_t MDF_DFLT3CICR;
  volatile uint32_t MDF_DFLT3RSFR;
  volatile uint32_t MDF_DFLT3INTR;
  volatile uint32_t MDF_OLD3CR;
  volatile uint32_t MDF_OLD3THLR;
  volatile uint32_t MDF_OLD3THHR;
  volatile uint32_t MDF_DLY3CR;
  volatile uint32_t MDF_SCD3CR;
  volatile uint32_t MDF_DFLT3IER;
  volatile uint32_t MDF_DFLT3ISR;
  volatile uint32_t MDF_OEC3CR;
  volatile uint32_t RESERVED_238[13];
  volatile uint32_t MDF_SNPS3DR;
  volatile uint32_t MDF_DFLT3DR;
  volatile uint32_t RESERVED_274[3];
  volatile uint32_t MDF_SITF4CR;
  volatile uint32_t MDF_BSMX4CR;
  volatile uint32_t MDF_DFLT4CR;
  volatile uint32_t MDF_DFLT4CICR;
  volatile uint32_t MDF_DFLT4RSFR;
  volatile uint32_t MDF_DFLT4INTR;
  volatile uint32_t MDF_OLD4CR;
  volatile uint32_t MDF_OLD4THLR;
  volatile uint32_t MDF_OLD4THHR;
  volatile uint32_t MDF_DLY4CR;
  volatile uint32_t MDF_SCD4CR;
  volatile uint32_t MDF_DFLT4IER;
  volatile uint32_t MDF_DFLT4ISR;
  volatile uint32_t MDF_OEC4CR;
  volatile uint32_t RESERVED_2B8[13];
  volatile uint32_t MDF_SNPS4DR;
  volatile uint32_t MDF_DFLT4DR;
  volatile uint32_t RESERVED_2F4[3];
  volatile uint32_t MDF_SITF5CR;
  volatile uint32_t MDF_BSMX5CR;
  volatile uint32_t MDF_DFLT5CR;
  volatile uint32_t MDF_DFLT5CICR;
  volatile uint32_t MDF_DFLT5RSFR;
  volatile uint32_t MDF_DFLT5INTR;
  volatile uint32_t MDF_OLD5CR;
  volatile uint32_t MDF_OLD5THLR;
  volatile uint32_t MDF_OLD5THHR;
  volatile uint32_t MDF_DLY5CR;
  volatile uint32_t MDF_SCD5CR;
  volatile uint32_t MDF_DFLT5IER;
  volatile uint32_t MDF_DFLT5ISR;
  volatile uint32_t MDF_OEC5CR;
  volatile uint32_t RESERVED_338[13];
  volatile uint32_t MDF_SNPS5DR;
  volatile uint32_t MDF_DFLT5DR;
} zl_mdf1_t;

#define ZL_MDF1 ((zl_mdf1_t *)0x40025000u)
#define ZL_SEC_MDF1 ((zl_mdf1_t *)0x50025000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t DCR1;
  volatile uint32_t DCR2;
  volatile uint32_t DCR3;
  volatile uint32_t DCR4;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t SR;
  volatile uint32_t FCR;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t DLR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t AR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t DR;
  volatile uint32_t RESERVED_54[11];
  volatile uint32_t PSMKR;
  volatile uint32_t RESERVED_84;
  volatile uint32_t PSMAR;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t PIR;
  volatile uint32_t RESERVED_94[27];
  volatile uint32_t CCR;
  volatile uint32_t RESERVED_104;
  volatile uint32_t TCR;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t IR;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t ABR;
  volatile uint32_t RESERVED_124[3];
  volatile uint32_t LPTR;
  volatile uint32_t RESERVED_134[3];
  volatile uint32_t WPCCR;
  volatile uint32_t RESERVED_144;
  volatile uint32_t WPTCR;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t WPIR;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t WPABR;
  volatile uint32_t RESERVED_164[7];
  volatile uint32_t WCCR;
  volatile uint32_t RESERVED_184;
  volatile uint32_t WTCR;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t WIR;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t WABR;
  volatile uint32_t RESERVED_1A4[23];
  volatile uint32_t HLCR;
} zl_octospi1_t;

#define ZL_OCTOSPI1 ((zl_octospi1_t *)0x420D1400u)
#define ZL_SEC_OCTOSPI1 ((zl_octospi1_t *)0x520D1400u)
#define ZL_OCTOSPI2 ((zl_octospi1_t *)0x420D2400u)
#define ZL_SEC_OCTOSPI2 ((zl_octospi1_t *)0x520D2400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t P1CR;
  volatile uint32_t P2CR;
} zl_octospim_t;

#define ZL_OCTOSPIM ((zl_octospim_t *)0x420C4000u)
#define ZL_SEC_OCTOSPIM ((zl_octospim_t *)0x520C4000u)
typedef struct {
  volatile uint32_t OPAMP1_CSR;
  volatile uint32_t OPAMP1_OTR;
  volatile uint32_t OPAMP1_LPOTR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OPAMP2_CRS;
  volatile uint32_t OPAMP2_OTR;
  volatile uint32_t OPAMP2_LPOTR;
} zl_opamp_t;

#define ZL_OPAMP ((zl_opamp_t *)0x46005000u)
#define ZL_SEC_OPAMP ((zl_opamp_t *)0x56005000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t PRIVCFGR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t R1CFGR;
  volatile uint32_t R1STARTADDR;
  volatile uint32_t R1ENDADDR;
  volatile uint32_t R1NONCER0;
  volatile uint32_t R1NONCER1;
  volatile uint32_t R1KEYR0;
  volatile uint32_t R1KEYR1;
  volatile uint32_t R1KEYR2;
  volatile uint32_t R1KEYR3;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t R2CFGR;
  volatile uint32_t R2STARTADDR;
  volatile uint32_t R2ENDADDR;
  volatile uint32_t R2NONCER0;
  volatile uint32_t R2NONCER1;
  volatile uint32_t R2KEYR0;
  volatile uint32_t R2KEYR1;
  volatile uint32_t R2KEYR2;
  volatile uint32_t R2KEYR3;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t R3CFGR;
  volatile uint32_t R3STARTADDR;
  volatile uint32_t R3ENDADDR;
  volatile uint32_t R3NONCER0;
  volatile uint32_t R3NONCER1;
  volatile uint32_t R3KEYR0;
  volatile uint32_t R3KEYR1;
  volatile uint32_t R3KEYR2;
  volatile uint32_t R3KEYR3;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t R4CFGR;
  volatile uint32_t R4STARTADDR;
  volatile uint32_t R4ENDADDR;
  volatile uint32_t R4NONCER0;
  volatile uint32_t R4NONCER1;
  volatile uint32_t R4KEYR0;
  volatile uint32_t R4KEYR1;
  volatile uint32_t R4KEYR2;
  volatile uint32_t R4KEYR3;
  volatile uint32_t RESERVED_D4[139];
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
} zl_otfdec1_t;

#define ZL_OTFDEC1 ((zl_otfdec1_t *)0x420C5000u)
#define ZL_SEC_OTFDEC1 ((zl_otfdec1_t *)0x520C5000u)
#define ZL_OTFDEC2 ((zl_otfdec1_t *)0x420C5400u)
#define ZL_SEC_OTFDEC2 ((zl_otfdec1_t *)0x520C5400u)
typedef struct {
  volatile uint32_t GOTGCTL;
  volatile uint32_t GOTGINT;
  volatile uint32_t GAHBCFG;
  volatile uint32_t GUSBCFG;
  volatile uint32_t GRSTCTL;
  volatile uint32_t GINTSTS;
  volatile uint32_t GINTMSK;
  union {
    volatile uint32_t GRXSTSR_DEVICE;
    volatile uint32_t GRXSTSR_HOST;
  };
  union {
    volatile uint32_t GRXSTSP_DEVICE;
    volatile uint32_t GRXSTSP_HOST;
  };
  volatile uint32_t GRXFSIZ;
  volatile uint32_t HNPTXFSIZ;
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
  volatile uint32_t RESERVED_124[183];
  volatile uint32_t HCFG;
  volatile uint32_t HFIR;
  volatile uint32_t HFNUM;
  volatile uint32_t RESERVED_40C;
  volatile uint32_t HPTXSTS;
  volatile uint32_t HAINT;
  volatile uint32_t HAINTMSK;
  volatile uint32_t RESERVED_41C[9];
  volatile uint32_t HPRT;
  volatile uint32_t RESERVED_444[47];
  volatile uint32_t HCCHAR0;
  volatile uint32_t HCSPLT0;
  volatile uint32_t HCINT0;
  volatile uint32_t HCINTMSK0;
  volatile uint32_t HCTSIZ0;
  volatile uint32_t HCDMA0;
  volatile uint32_t RESERVED_518[2];
  volatile uint32_t HCCHAR1;
  volatile uint32_t HCSPLT1;
  volatile uint32_t HCINT1_DEVICE;
  volatile uint32_t HCINTMSK1;
  volatile uint32_t HCTSIZ1;
  volatile uint32_t HCDMA1;
  volatile uint32_t RESERVED_538[2];
  volatile uint32_t HCCHAR2;
  volatile uint32_t HCSPLT2;
  volatile uint32_t HCINT2;
  volatile uint32_t HCINTMSK2;
  volatile uint32_t HCTSIZ2;
  volatile uint32_t HCDMA2;
  volatile uint32_t RESERVED_558[2];
  volatile uint32_t HCCHAR3;
  volatile uint32_t HCSPLT3;
  volatile uint32_t HCINT3;
  volatile uint32_t HCINTMSK3;
  volatile uint32_t HCTSIZ3;
  volatile uint32_t HCDMA3;
  volatile uint32_t RESERVED_578[2];
  volatile uint32_t HCCHAR4;
  volatile uint32_t HCSPLT4;
  volatile uint32_t HCINT4;
  volatile uint32_t HCINTMSK4;
  volatile uint32_t HCTSIZ4;
  volatile uint32_t HCDMA4;
  volatile uint32_t RESERVED_598[2];
  volatile uint32_t HCCHAR5;
  volatile uint32_t HCSPLT5;
  volatile uint32_t HCINT5;
  volatile uint32_t HCINTMSK5;
  volatile uint32_t HCTSIZ5;
  volatile uint32_t HCDMA5;
  volatile uint32_t RESERVED_5B8[2];
  volatile uint32_t HCCHAR6;
  volatile uint32_t HCSPLT6;
  volatile uint32_t HCINT6;
  volatile uint32_t HCINTMSK6;
  volatile uint32_t HCTSIZ6;
  volatile uint32_t HCDMA6;
  volatile uint32_t RESERVED_5D8[2];
  volatile uint32_t HCCHAR7;
  volatile uint32_t HCSPLT7;
  volatile uint32_t HCINT7;
  volatile uint32_t HCINTMSK7;
  volatile uint32_t HCTSIZ7;
  volatile uint32_t HCDMA7;
  volatile uint32_t RESERVED_5F8[2];
  volatile uint32_t HCCHAR8;
  volatile uint32_t HCSPLT8;
  volatile uint32_t HCINT8;
  volatile uint32_t HCINTMSK8;
  volatile uint32_t HCTSIZ8;
  volatile uint32_t HCDMA8;
  volatile uint32_t RESERVED_618[2];
  volatile uint32_t HCCHAR9;
  volatile uint32_t HCSPLT9;
  volatile uint32_t HCINT9;
  volatile uint32_t HCINTMSK9;
  volatile uint32_t HCTSIZ9;
  volatile uint32_t HCDMA9;
  volatile uint32_t RESERVED_638[2];
  volatile uint32_t HCCHAR10;
  volatile uint32_t HCSPLT10;
  volatile uint32_t HCINT10;
  volatile uint32_t HCINTMSK10;
  volatile uint32_t HCTSIZ10;
  volatile uint32_t HCDMA10;
  volatile uint32_t RESERVED_658[2];
  volatile uint32_t HCCHAR11;
  volatile uint32_t HCSPLT11;
  volatile uint32_t HCINT11;
  volatile uint32_t HCINTMSK11;
  volatile uint32_t HCTSIZ11;
  volatile uint32_t HCDMA11;
  volatile uint32_t RESERVED_678[2];
  volatile uint32_t HCCHAR12;
  volatile uint32_t HCSPLT12;
  volatile uint32_t HCINT12;
  volatile uint32_t HCINTMSK12;
  volatile uint32_t HCTSIZ12;
  volatile uint32_t HCDMA12;
  volatile uint32_t RESERVED_698[2];
  volatile uint32_t HCCHAR13;
  volatile uint32_t HCSPLT13;
  volatile uint32_t HCINT13;
  volatile uint32_t HCINTMSK13;
  volatile uint32_t HCTSIZ13;
  volatile uint32_t HCDMA13;
  volatile uint32_t RESERVED_6B8[2];
  volatile uint32_t HCCHAR14;
  volatile uint32_t HCSPLT14;
  volatile uint32_t HCINT14;
  volatile uint32_t HCINTMSK14;
  volatile uint32_t HCTSIZ14;
  volatile uint32_t HCDMA14;
  volatile uint32_t RESERVED_6D8[2];
  volatile uint32_t HCCHAR15;
  volatile uint32_t HCSPLT15;
  volatile uint32_t HCINT15;
  volatile uint32_t HCINTMSK15;
  volatile uint32_t HCTSIZ15;
  volatile uint32_t HCDMA15;
  volatile uint32_t RESERVED_6F8[66];
  volatile uint32_t DCFG;
  volatile uint32_t DCTL;
  volatile uint32_t DSTS;
  volatile uint32_t RESERVED_80C;
  volatile uint32_t DIEPMSK;
  volatile uint32_t DOEPMSK;
  volatile uint32_t DAINT;
  volatile uint32_t DAINTMSK;
  volatile uint32_t RESERVED_820[2];
  volatile uint32_t DVBUSDIS;
  volatile uint32_t DVBUSPULSE;
  volatile uint32_t DTHRCTL;
  volatile uint32_t DIEPEMPMSK;
  volatile uint32_t RESERVED_838[19];
  volatile uint32_t HS_DOEPEACHMSK1;
  volatile uint32_t RESERVED_888[30];
  volatile uint32_t DIEPCTL0;
  volatile uint32_t RESERVED_904;
  volatile uint32_t DIEPINT0;
  volatile uint32_t RESERVED_90C;
  volatile uint32_t DIEPTSIZ0;
  volatile uint32_t RESERVED_914;
  volatile uint32_t DTXFSTS0;
  volatile uint32_t RESERVED_91C;
  volatile uint32_t DIEPCTL1;
  volatile uint32_t RESERVED_924;
  volatile uint32_t DIEPINT1;
  volatile uint32_t RESERVED_92C;
  volatile uint32_t DIEPTSIZ1;
  volatile uint32_t DIEPDMA1;
  volatile uint32_t DTXFSTS1;
  volatile uint32_t RESERVED_93C;
  volatile uint32_t DIEPCTL2;
  volatile uint32_t RESERVED_944;
  volatile uint32_t DIEPINT2;
  volatile uint32_t RESERVED_94C;
  volatile uint32_t DIEPTSIZ2;
  volatile uint32_t DIEPDMA2;
  volatile uint32_t DTXFSTS2;
  volatile uint32_t RESERVED_95C;
  volatile uint32_t DIEPCTL3;
  volatile uint32_t RESERVED_964;
  volatile uint32_t DIEPINT3;
  volatile uint32_t RESERVED_96C;
  volatile uint32_t DIEPTSIZ3;
  volatile uint32_t DIEPDMA3;
  volatile uint32_t DTXFSTS3;
  volatile uint32_t RESERVED_97C;
  volatile uint32_t DIEPCTL4;
  volatile uint32_t RESERVED_984;
  volatile uint32_t DIEPINT4;
  volatile uint32_t RESERVED_98C;
  volatile uint32_t DIEPTSIZ4;
  volatile uint32_t DIEPDMA4;
  volatile uint32_t DTXFSTS4;
  volatile uint32_t RESERVED_99C;
  volatile uint32_t DIEPCTL5;
  volatile uint32_t RESERVED_9A4;
  volatile uint32_t DIEPINT5;
  volatile uint32_t RESERVED_9AC;
  volatile uint32_t DIEPTSIZ5;
  volatile uint32_t DIEPDMA5;
  volatile uint32_t DTXFSTS5;
  volatile uint32_t RESERVED_9BC[3];
  volatile uint32_t DIEPINT6;
  volatile uint32_t RESERVED_9CC;
  volatile uint32_t DIEPTSIZ6;
  volatile uint32_t DIEPDMA6;
  volatile uint32_t RESERVED_9D8[4];
  volatile uint32_t DIEPINT7;
  volatile uint32_t RESERVED_9EC;
  volatile uint32_t DIEPTSIZ7;
  volatile uint32_t DIEPDMA7;
  volatile uint32_t RESERVED_9F8[4];
  volatile uint32_t DIEPINT8;
  volatile uint32_t RESERVED_A0C;
  volatile uint32_t DIEPTSIZ8;
  volatile uint32_t DIEPDMA8;
  volatile uint32_t RESERVED_A18[58];
  volatile uint32_t DOEPCTL0;
  volatile uint32_t RESERVED_B04;
  volatile uint32_t DOEPINT0;
  volatile uint32_t RESERVED_B0C;
  volatile uint32_t DOEPTSIZ0;
  volatile uint32_t DOEPDMA0;
  volatile uint32_t RESERVED_B18[2];
  volatile uint32_t DOEPCTL1;
  volatile uint32_t RESERVED_B24;
  volatile uint32_t DOEPINT1;
  volatile uint32_t RESERVED_B2C;
  volatile uint32_t DOEPTSIZ1;
  volatile uint32_t DOEPDMA1;
  volatile uint32_t RESERVED_B38[2];
  volatile uint32_t DOEPCTL2;
  volatile uint32_t RESERVED_B44;
  volatile uint32_t DOEPINT2;
  volatile uint32_t RESERVED_B4C;
  volatile uint32_t DOEPTSIZ2;
  volatile uint32_t DOEPDMA2;
  volatile uint32_t RESERVED_B58[2];
  volatile uint32_t DOEPCTL3;
  volatile uint32_t RESERVED_B64;
  volatile uint32_t DOEPINT3;
  volatile uint32_t RESERVED_B6C;
  volatile uint32_t DOEPTSIZ3;
  volatile uint32_t DOEPDMA3;
  volatile uint32_t RESERVED_B78[2];
  volatile uint32_t DOEPCTL4;
  volatile uint32_t RESERVED_B84;
  volatile uint32_t DOEPINT4;
  volatile uint32_t RESERVED_B8C;
  volatile uint32_t DOEPTSIZ4;
  volatile uint32_t DOEPDMA4;
  volatile uint32_t RESERVED_B98[2];
  volatile uint32_t DOEPCTL5;
  volatile uint32_t RESERVED_BA4;
  volatile uint32_t DOEPINT5;
  volatile uint32_t RESERVED_BAC;
  volatile uint32_t DOEPTSIZ5;
  volatile uint32_t DOEPDMA5;
  volatile uint32_t RESERVED_BB8[2];
  volatile uint32_t DOEPCTL6;
  volatile uint32_t RESERVED_BC4;
  volatile uint32_t DOEPINT6;
  volatile uint32_t RESERVED_BCC;
  volatile uint32_t DOEPTSIZ6;
  volatile uint32_t DOEPDMA6;
  volatile uint32_t RESERVED_BD8[2];
  volatile uint32_t DOEPCTL7;
  volatile uint32_t RESERVED_BE4;
  volatile uint32_t DOEPINT7;
  volatile uint32_t RESERVED_BEC;
  volatile uint32_t DOEPTSIZ7;
  volatile uint32_t DOEPDMA7;
  volatile uint32_t RESERVED_BF8[2];
  volatile uint32_t DOEPCTL8;
  volatile uint32_t RESERVED_C04;
  volatile uint32_t DOEPINT8;
  volatile uint32_t RESERVED_C0C;
  volatile uint32_t DOEPTSIZ8;
  volatile uint32_t DOEPDMA8;
  volatile uint32_t RESERVED_C18[122];
  volatile uint32_t PCGCCTL;
} zl_otg_hs_t;

#define ZL_OTG_HS ((zl_otg_hs_t *)0x42040000u)
#define ZL_SEC_OTG_HS ((zl_otg_hs_t *)0x52040000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t CLRFR;
} zl_pka_t;

#define ZL_PKA ((zl_pka_t *)0x420C2000u)
#define ZL_SEC_PKA ((zl_pka_t *)0x520C2000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t RIS;
  volatile uint32_t IER;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
  volatile uint32_t RESERVED_18[4];
  volatile uint32_t DR;
} zl_pssi_t;

#define ZL_PSSI ((zl_pssi_t *)0x4202C400u)
#define ZL_SEC_PSSI ((zl_pssi_t *)0x5202C400u)
typedef struct {
  volatile uint32_t PWR_CR1;
  volatile uint32_t PWR_CR2;
  volatile uint32_t PWR_CR3;
  volatile uint32_t PWR_VOSR;
  volatile uint32_t PWR_SVMCR;
  volatile uint32_t PWR_WUCR1;
  volatile uint32_t PWR_WUCR2;
  volatile uint32_t PWR_WUCR3;
  volatile uint32_t PWR_BDCR1;
  volatile uint32_t PWR_BDCR2;
  volatile uint32_t PWR_DBPR;
  volatile uint32_t PWR_UCPDR;
  volatile uint32_t PWR_SECCFGR;
  volatile uint32_t PWR_PRIVCFGR;
  volatile uint32_t PWR_SR;
  volatile uint32_t PWR_SVMSR;
  volatile uint32_t PWR_BDSR;
  volatile uint32_t PWR_WUSR;
  volatile uint32_t PWR_WUSCR;
  volatile uint32_t PWR_APCR;
  volatile uint32_t PWR_PUCRA;
  volatile uint32_t PWR_PDCRA;
  volatile uint32_t PWR_PUCRB;
  volatile uint32_t PWR_PDCRB;
  volatile uint32_t PWR_PUCRC;
  volatile uint32_t PWR_PDCRC;
  volatile uint32_t PWR_PUCRD;
  volatile uint32_t PWR_PDCRD;
  volatile uint32_t PWR_PUCRE;
  volatile uint32_t PWR_PDCRE;
  volatile uint32_t PWR_PUCRF;
  volatile uint32_t PWR_PDCRF;
  volatile uint32_t PWR_PUCRG;
  volatile uint32_t PWR_PDCRG;
  volatile uint32_t PWR_PUCRH;
  volatile uint32_t PWR_PDCRH;
  volatile uint32_t PWR_PUCRI;
  volatile uint32_t PWR_PDCRI;
  volatile uint32_t PWR_PUCRJ;
  volatile uint32_t PWR_PDCRJ;
  volatile uint32_t RESERVED_A0[2];
  volatile uint32_t PWR_CR4;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x46020800u)
#define ZL_SEC_PWR ((zl_pwr_t *)0x56020800u)
typedef struct {
  volatile uint32_t M1CR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t M1ISR;
  volatile uint32_t RESERVED_C[7];
  volatile uint32_t RAM1ERKEYR;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t M2CR;
  volatile uint32_t M2IER;
  volatile uint32_t M2ISR;
  volatile uint32_t M2SEAR;
  volatile uint32_t M2DEAR;
  volatile uint32_t M2ICR;
  volatile uint32_t M2WPR1;
  volatile uint32_t M2WPR2;
  volatile uint32_t RESERVED_60;
  volatile uint32_t M2ECCKEYR;
  volatile uint32_t M2ERKEYR;
  volatile uint32_t RESERVED_6C[5];
  volatile uint32_t M3CR;
  volatile uint32_t M3IER;
  volatile uint32_t M3ISR;
  volatile uint32_t M3SEAR;
  volatile uint32_t M3DEAR;
  volatile uint32_t M3ICR;
  volatile uint32_t RESERVED_98[3];
  volatile uint32_t M3ECCKEYR;
  volatile uint32_t M3ERKEYR;
  volatile uint32_t RESERVED_AC[5];
  volatile uint32_t M4CR;
  volatile uint32_t RESERVED_C4;
  volatile uint32_t M4ISR;
  volatile uint32_t RESERVED_CC[7];
  volatile uint32_t M4ERKEYR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t M5CR;
  volatile uint32_t M5IER;
  volatile uint32_t M5ISR;
  volatile uint32_t M5SEAR;
  volatile uint32_t M5DEAR;
  volatile uint32_t M5ICR;
  volatile uint32_t RESERVED_118[3];
  volatile uint32_t M5ECCKEYR;
  volatile uint32_t M5ERKEYR;
  volatile uint32_t RESERVED_12C[5];
  volatile uint32_t M6CR;
  volatile uint32_t RESERVED_144;
  volatile uint32_t M6ISR;
  volatile uint32_t RESERVED_14C[7];
  volatile uint32_t M6ERKEYR;
} zl_ramcfg_t;

#define ZL_RAMCFG ((zl_ramcfg_t *)0x40026000u)
#define ZL_SEC_RAMCFG ((zl_ramcfg_t *)0x50026000u)
typedef struct {
  volatile uint32_t RCC_CR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t RCC_ICSCR1;
  volatile uint32_t RCC_ICSCR2;
  volatile uint32_t RCC_ICSCR3;
  volatile uint32_t RCC_CRRCR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t RCC_CFGR1;
  volatile uint32_t RCC_CFGR2;
  volatile uint32_t RCC_CFGR3;
  volatile uint32_t RCC_PLL1CFGR;
  volatile uint32_t RCC_PLL2CFGR;
  volatile uint32_t RCC_PLL3CFGR;
  volatile uint32_t RCC_PLL1DIVR;
  volatile uint32_t RCC_PLL1FRACR;
  volatile uint32_t RCC_PLL2DIVR;
  volatile uint32_t RCC_PLL2FRACR;
  volatile uint32_t RCC_PLL3DIVR;
  volatile uint32_t RCC_PLL3FRACR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t RCC_CIER;
  volatile uint32_t RCC_CIFR;
  volatile uint32_t RCC_CICR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t RCC_AHB1RSTR;
  volatile uint32_t RCC_AHB2RSTR1;
  volatile uint32_t RCC_AHB2RSTR2;
  volatile uint32_t RCC_AHB3RSTR;
  volatile uint32_t RESERVED_70;
  volatile uint32_t RCC_APB1RSTR1;
  volatile uint32_t RCC_APB1RSTR2;
  volatile uint32_t RCC_APB2RSTR;
  volatile uint32_t RCC_APB3RSTR;
  volatile uint32_t RESERVED_84;
  volatile uint32_t RCC_AHB1ENR;
  volatile uint32_t RCC_AHB2ENR1;
  volatile uint32_t RCC_AHB2ENR2;
  volatile uint32_t RCC_AHB3ENR;
  volatile uint32_t RESERVED_98;
  volatile uint32_t RCC_APB1ENR1;
  volatile uint32_t RCC_APB1ENR2;
  volatile uint32_t RCC_APB2ENR;
  volatile uint32_t RCC_APB3ENR;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t RCC_AHB1SMENR;
  volatile uint32_t RCC_AHB2SMENR1;
  volatile uint32_t RCC_AHB2SMENR2;
  volatile uint32_t RCC_AHB3SMENR;
  volatile uint32_t RESERVED_C0;
  volatile uint32_t RCC_APB1SMENR1;
  volatile uint32_t RCC_APB1SMENR2;
  volatile uint32_t RCC_APB2SMENR;
  volatile uint32_t RCC_APB3SMENR;
  volatile uint32_t RESERVED_D4;
  volatile uint32_t RCC_SRDAMR;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t RCC_CCIPR1;
  volatile uint32_t RCC_CCIPR2;
  volatile uint32_t RCC_CCIPR3;
  volatile uint32_t RESERVED_EC;
  volatile uint32_t RCC_BDCR;
  volatile uint32_t RCC_CSR;
  volatile uint32_t RESERVED_F8[6];
  volatile uint32_t RCC_SECCFGR;
  volatile uint32_t RCC_PRIVCFGR;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x46020C00u)
#define ZL_SEC_RCC ((zl_rcc_t *)0x56020C00u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t HTCR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x420C0800u)
#define ZL_SEC_RNG ((zl_rng_t *)0x520C0800u)
typedef struct {
  volatile uint32_t TR;
  volatile uint32_t DR;
  volatile uint32_t SSR;
  volatile uint32_t ICSR;
  volatile uint32_t PRER;
  volatile uint32_t WUTR;
  volatile uint32_t CR;
  volatile uint32_t PRIVCR;
  volatile uint32_t SECCFGR;
  volatile uint32_t WPR;
  volatile uint32_t CALR;
  volatile uint32_t SHIFTR;
  volatile uint32_t TSTR;
  volatile uint32_t TSDR;
  volatile uint32_t TSSSR;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t ALRMAR;
  volatile uint32_t ALRMASSR;
  volatile uint32_t ALRMBR;
  volatile uint32_t ALRMBSSR;
  volatile uint32_t SR;
  volatile uint32_t MISR;
  volatile uint32_t SMISR;
  volatile uint32_t SCR;
  volatile uint32_t RESERVED_60[4];
  volatile uint32_t ALRABINR;
  volatile uint32_t ALRBBINR;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x46007800u)
#define ZL_SEC_RTC ((zl_rtc_t *)0x56007800u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DINR;
  volatile uint32_t DOUTR;
  volatile uint32_t KEYR0;
  volatile uint32_t KEYR1;
  volatile uint32_t KEYR2;
  volatile uint32_t KEYR3;
  volatile uint32_t IVR0;
  volatile uint32_t IVR1;
  volatile uint32_t IVR2;
  volatile uint32_t IVR3;
  volatile uint32_t KEYR4;
  volatile uint32_t KEYR5;
  volatile uint32_t KEYR6;
  volatile uint32_t KEYR7;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t DPACFGR;
  volatile uint32_t RESERVED_104[127];
  volatile uint32_t IER;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
} zl_saes_t;

#define ZL_SAES ((zl_saes_t *)0x420C0C00u)
#define ZL_SEC_SAES ((zl_saes_t *)0x520C0C00u)
typedef struct {
  volatile uint32_t GCR;
  volatile uint32_t ACR1;
  volatile uint32_t ACR2;
  volatile uint32_t AFRCR;
  volatile uint32_t ASLOTR;
  volatile uint32_t AIM;
  volatile uint32_t ASR;
  volatile uint32_t ACLRFR;
  volatile uint32_t ADR;
  volatile uint32_t BCR1;
  volatile uint32_t BCR2;
  volatile uint32_t BFRCR;
  volatile uint32_t BSLOTR;
  volatile uint32_t BIM;
  volatile uint32_t BSR;
  volatile uint32_t BCLRFR;
  volatile uint32_t BDR;
  volatile uint32_t PDMCR;
  volatile uint32_t PDMDLY;
} zl_sai1_t;

#define ZL_SAI1 ((zl_sai1_t *)0x40015400u)
#define ZL_SEC_SAI1 ((zl_sai1_t *)0x50015400u)
#define ZL_SAI2 ((zl_sai1_t *)0x40015800u)
#define ZL_SEC_SAI2 ((zl_sai1_t *)0x50015800u)
typedef struct {
  volatile uint32_t POWER;
  volatile uint32_t CLKCR;
  volatile uint32_t ARGR;
  volatile uint32_t CMDR;
  volatile uint32_t RESPCMDR;
  volatile uint32_t RESP1;
  volatile uint32_t RESP2;
  volatile uint32_t RESP3;
  volatile uint32_t RESP4;
  volatile uint32_t DTIMER;
  volatile uint32_t DLENR;
  volatile uint32_t DCTRL;
  volatile uint32_t DCNTR;
  volatile uint32_t STAR;
  volatile uint32_t ICR;
  volatile uint32_t MASKR;
  volatile uint32_t ACKTIMER;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t SDMMC_IDMACTRLR;
  volatile uint32_t SDMMC_IDMABSIZER;
  volatile uint32_t SDMMC_IDMABASER;
  volatile uint32_t RESERVED_5C[2];
  volatile uint32_t SDMMC_IDMALAR;
  volatile uint32_t SDMMC_IDMABAR;
  volatile uint32_t RESERVED_6C[5];
  volatile uint32_t FIFOR0;
  volatile uint32_t FIFOR1;
  volatile uint32_t FIFOR2;
  volatile uint32_t FIFOR3;
  volatile uint32_t FIFOR4;
  volatile uint32_t FIFOR5;
  volatile uint32_t FIFOR6;
  volatile uint32_t FIFOR7;
  volatile uint32_t FIFOR8;
  volatile uint32_t FIFOR9;
  volatile uint32_t FIFOR10;
  volatile uint32_t FIFOR11;
  volatile uint32_t FIFOR12;
  volatile uint32_t FIFOR13;
  volatile uint32_t FIFOR14;
  volatile uint32_t FIFOR15;
} zl_sdmmc1_t;

#define ZL_SDMMC1 ((zl_sdmmc1_t *)0x420C8000u)
#define ZL_SEC_SDMMC1 ((zl_sdmmc1_t *)0x520C8000u)
#define ZL_SDMMC2 ((zl_sdmmc1_t *)0x420C8C00u)
#define ZL_SEC_SDMMC2 ((zl_sdmmc1_t *)0x520C8C00u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t IER;
  volatile uint32_t SR;
  volatile uint32_t IFCR;
  volatile uint32_t AUTOCR;
  volatile uint32_t TXDR;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t RXDR;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CRCPOLY;
  volatile uint32_t TXCRC;
  volatile uint32_t RXCRC;
  volatile uint32_t UDRDR;
} zl_spi1_t;

#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
#define ZL_SEC_SPI1 ((zl_spi1_t *)0x50013000u)
#define ZL_SPI2 ((zl_spi1_t *)0x40003800u)
#define ZL_SEC_SPI2 ((zl_spi1_t *)0x50003800u)
#define ZL_SPI3 ((zl_spi1_t *)0x46002000u)
#define ZL_SEC_SPI3 ((zl_spi1_t *)0x56002000u)
typedef struct {
  volatile uint32_t SECCFGR;
  volatile uint32_t CFGR1;
  volatile uint32_t FPUIMR;
  volatile uint32_t CNSLCKR;
  volatile uint32_t CSLOCKR;
  volatile uint32_t CFGR2;
  volatile uint32_t MESR;
  volatile uint32_t CCCSR;
  volatile uint32_t CCVR;
  volatile uint32_t CCCR;
  volatile uint32_t RESERVED_28;
  volatile uint32_t RSSCMDR;
  volatile uint32_t RESERVED_30[17];
  volatile uint32_t OTGHSPHYCR;
} zl_syscfg_t;

#define ZL_SYSCFG ((zl_syscfg_t *)0x46000400u)
#define ZL_SEC_SYSCFG ((zl_syscfg_t *)0x56000400u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t FLTCR;
  volatile uint32_t ATCR1;
  volatile uint32_t ATSEEDR;
  volatile uint32_t ATOR;
  volatile uint32_t ATCR2;
  volatile uint32_t SECCFGR;
  volatile uint32_t PRIVCR;
  volatile uint32_t RESERVED_28;
  volatile uint32_t IER;
  volatile uint32_t SR;
  volatile uint32_t MISR;
  volatile uint32_t SMISR;
  volatile uint32_t SCR;
  volatile uint32_t COUNT1R;
  volatile uint32_t RESERVED_44[4];
  volatile uint32_t ERCFGR;
  volatile uint32_t RESERVED_58[42];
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
} zl_tamp_t;

#define ZL_TAMP ((zl_tamp_t *)0x46007C00u)
#define ZL_SEC_TAMP ((zl_tamp_t *)0x56007C00u)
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
  volatile uint32_t CCR5;
  volatile uint32_t CCR6;
  volatile uint32_t CCMR3;
  volatile uint32_t DTR2;
  volatile uint32_t ECR;
  volatile uint32_t TISEL;
  volatile uint32_t AF1;
  volatile uint32_t AF2;
  volatile uint32_t RESERVED_68[221];
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
} zl_tim1_t;

#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
#define ZL_SEC_TIM1 ((zl_tim1_t *)0x50012C00u)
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
  volatile uint32_t RESERVED_44[5];
  volatile uint32_t ECR;
  volatile uint32_t TISEL;
  volatile uint32_t AF1;
  volatile uint32_t AF2;
  volatile uint32_t RESERVED_68[221];
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
} zl_tim2_t;

#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
#define ZL_SEC_TIM2 ((zl_tim2_t *)0x50000000u)
#define ZL_TIM3 ((zl_tim2_t *)0x40000400u)
#define ZL_SEC_TIM3 ((zl_tim2_t *)0x50000400u)
#define ZL_TIM4 ((zl_tim2_t *)0x40000800u)
#define ZL_SEC_TIM4 ((zl_tim2_t *)0x50000800u)
#define ZL_TIM5 ((zl_tim2_t *)0x40000C00u)
#define ZL_SEC_TIM5 ((zl_tim2_t *)0x50000C00u)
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
#define ZL_SEC_TIM6 ((zl_tim6_t *)0x50001000u)
#define ZL_TIM7 ((zl_tim6_t *)0x40001400u)
#define ZL_SEC_TIM7 ((zl_tim6_t *)0x50001400u)
#define ZL_TIM8 ((zl_tim1_t *)0x40013400u)
#define ZL_SEC_TIM8 ((zl_tim1_t *)0x50013400u)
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
  volatile uint32_t RESERVED_48[3];
  volatile uint32_t DTR2;
  volatile uint32_t RESERVED_58;
  volatile uint32_t TISEL;
  volatile uint32_t AF1;
  volatile uint32_t AF2;
  volatile uint32_t RESERVED_68[221];
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
} zl_tim15_t;

#define ZL_TIM15 ((zl_tim15_t *)0x40014000u)
#define ZL_SEC_TIM15 ((zl_tim15_t *)0x50014000u)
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
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t OR1;
  volatile uint32_t DTR2;
  volatile uint32_t RESERVED_58;
  volatile uint32_t TISEL;
  volatile uint32_t AF1;
  volatile uint32_t AF2;
  volatile uint32_t RESERVED_68[221];
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
} zl_tim16_t;

#define ZL_TIM16 ((zl_tim16_t *)0x40014400u)
#define ZL_SEC_TIM16 ((zl_tim16_t *)0x50014400u)
#define ZL_TIM17 ((zl_tim16_t *)0x40014800u)
#define ZL_SEC_TIM17 ((zl_tim16_t *)0x50014800u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t IER;
  volatile uint32_t ICR;
  volatile uint32_t ISR;
  volatile uint32_t IOHCR;
  volatile uint32_t RESERVED_14;
  volatile uint32_t IOASCR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t IOSCR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t IOCCR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t IOGCSR;
  volatile uint32_t IOG1CR;
  volatile uint32_t IOG2CR;
  volatile uint32_t IOG3CR;
  volatile uint32_t IOG4CR;
  volatile uint32_t IOG5CR;
  volatile uint32_t IOG6CR;
  volatile uint32_t IOG7CR;
  volatile uint32_t IOG8CR;
} zl_tsc_t;

#define ZL_TSC ((zl_tsc_t *)0x40024000u)
#define ZL_SEC_TSC ((zl_tsc_t *)0x50024000u)
typedef struct {
  volatile uint32_t CFGR1;
  volatile uint32_t CFGR2;
  volatile uint32_t CFGR3;
  volatile uint32_t CR;
  volatile uint32_t IMR;
  volatile uint32_t SR;
  volatile uint32_t ICR;
  volatile uint32_t TX_ORDSET;
  volatile uint32_t TX_PAYSZ;
  volatile uint32_t TXDR;
  volatile uint32_t RX_ORDSET;
  volatile uint32_t RX_PAYSZ;
  volatile uint32_t RXDR;
  volatile uint32_t RX_ORDEXT1;
  volatile uint32_t RX_ORDEXT2;
} zl_ucpd1_t;

#define ZL_UCPD1 ((zl_ucpd1_t *)0x4000DC00u)
#define ZL_SEC_UCPD1 ((zl_ucpd1_t *)0x5000DC00u)
typedef struct {
  union {
    volatile uint32_t CR1_enabled;
    volatile uint32_t CR1_disabled;
  };
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t BRR;
  volatile uint32_t GTPR;
  volatile uint32_t RTOR;
  volatile uint32_t RQR;
  union {
    volatile uint32_t ISR_enabled;
    volatile uint32_t ISR_disabled;
  };
  volatile uint32_t ICR;
  volatile uint32_t RDR;
  volatile uint32_t TDR;
  volatile uint32_t PRESC;
  volatile uint32_t AUTOCR;
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40013800u)
#define ZL_SEC_USART1 ((zl_usart1_t *)0x50013800u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
#define ZL_SEC_USART2 ((zl_usart1_t *)0x50004400u)
#define ZL_USART3 ((zl_usart1_t *)0x40004800u)
#define ZL_SEC_USART3 ((zl_usart1_t *)0x50004800u)
#define ZL_UART4 ((zl_usart1_t *)0x40004C00u)
#define ZL_SEC_UART4 ((zl_usart1_t *)0x50004C00u)
#define ZL_UART5 ((zl_usart1_t *)0x40005000u)
#define ZL_SEC_UART5 ((zl_usart1_t *)0x50005000u)
#define ZL_USART6 ((zl_usart1_t *)0x40006400u)
#define ZL_SEC_USART6 ((zl_usart1_t *)0x50006400u)
typedef struct {
  volatile uint32_t VREFBUF_CSR;
  volatile uint32_t VREFBUF_CCR;
} zl_vrefbuf_t;

#define ZL_VREFBUF ((zl_vrefbuf_t *)0x46007400u)
#define ZL_SEC_VREFBUF ((zl_vrefbuf_t *)0x56007400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFR;
  volatile uint32_t SR;
} zl_wwdg_t;

#define ZL_WWDG ((zl_wwdg_t *)0x40002C00u)
#define ZL_SEC_WWDG ((zl_wwdg_t *)0x50002C00u)
typedef struct {
  volatile uint32_t DSCSR;
} zl_dcb_t;

#define ZL_DCB ((zl_dcb_t *)0xE000EE08u)

#define ZL_RCC_RCC_AHB1EN_GPDMA1 (1u << 0)
#define ZL_RCC_RCC_AHB1EN_CORDIC (1u << 1)
#define ZL_RCC_RCC_AHB1EN_FMAC (1u << 2)
#define ZL_RCC_RCC_AHB1EN_MDF1 (1u << 3)
#define ZL_RCC_RCC_AHB1EN_FLASH (1u << 8)
#define ZL_RCC_RCC_AHB1EN_CRC (1u << 12)
#define ZL_RCC_RCC_AHB1EN_JPEG (1u << 15)
#define ZL_RCC_RCC_AHB1EN_TSC (1u << 16)
#define ZL_RCC_RCC_AHB1EN_RAMCFG (1u << 17)
#define ZL_RCC_RCC_AHB1EN_DMA2D (1u << 18)
#define ZL_RCC_RCC_AHB1EN_GFXMMU (1u << 19)
#define ZL_RCC_RCC_AHB1EN_GPU2D (1u << 20)
#define ZL_RCC_RCC_AHB1EN_DCACHE2 (1u << 21)
#define ZL_RCC_RCC_AHB1EN_GTZC1 (1u << 24)
#define ZL_RCC_RCC_AHB1EN_BKPSRAM (1u << 28)
#define ZL_RCC_RCC_AHB1EN_DCACHE1 (1u << 30)
#define ZL_RCC_RCC_AHB1EN_SRAM1 (1u << 31)
#define ZL_RCC_RCC_AHB2ENR1_GPIOA (1u << 0)
#define ZL_RCC_RCC_AHB2ENR1_GPIOB (1u << 1)
#define ZL_RCC_RCC_AHB2ENR1_GPIOC (1u << 2)
#define ZL_RCC_RCC_AHB2ENR1_GPIOD (1u << 3)
#define ZL_RCC_RCC_AHB2ENR1_GPIOE (1u << 4)
#define ZL_RCC_RCC_AHB2ENR1_GPIOF (1u << 5)
#define ZL_RCC_RCC_AHB2ENR1_GPIOG (1u << 6)
#define ZL_RCC_RCC_AHB2ENR1_GPIOH (1u << 7)
#define ZL_RCC_RCC_AHB2ENR1_GPIOI (1u << 8)
#define ZL_RCC_RCC_AHB2ENR1_GPIOJ (1u << 9)
#define ZL_RCC_RCC_AHB2ENR1_ADC12 (1u << 10)
#define ZL_RCC_RCC_AHB2ENR1_DCMI_PSSI (1u << 12)
#define ZL_RCC_RCC_AHB2ENR1_OTG (1u << 14)
#define ZL_RCC_RCC_AHB2ENR1_OTGHSPHY (1u << 15)
#define ZL_RCC_RCC_AHB2ENR1_AES (1u << 16)
#define ZL_RCC_RCC_AHB2ENR1_HASH (1u << 17)
#define ZL_RCC_RCC_AHB2ENR1_RNG (1u << 18)
#define ZL_RCC_RCC_AHB2ENR1_PKA (1u << 19)
#define ZL_RCC_RCC_AHB2ENR1_SAES (1u << 20)
#define ZL_RCC_RCC_AHB2ENR1_OCTOSPIM (1u << 21)
#define ZL_RCC_RCC_AHB2ENR1_OTFDEC1 (1u << 23)
#define ZL_RCC_RCC_AHB2ENR1_OTFDEC2 (1u << 24)
#define ZL_RCC_RCC_AHB2ENR1_SDMMC1 (1u << 27)
#define ZL_RCC_RCC_AHB2ENR1_SDMMC2 (1u << 28)
#define ZL_RCC_RCC_AHB2ENR1_SRAM2 (1u << 30)
#define ZL_RCC_RCC_AHB2ENR1_SRAM3 (1u << 31)
#define ZL_RCC_RCC_AHB2ENR2_FSMC (1u << 0)
#define ZL_RCC_RCC_AHB2ENR2_OCTOSPI1 (1u << 4)
#define ZL_RCC_RCC_AHB2ENR2_OCTOSPI2 (1u << 8)
#define ZL_RCC_RCC_AHB2ENR2_HSPI1 (1u << 12)
#define ZL_RCC_RCC_AHB2ENR2_SRAM6 (1u << 30)
#define ZL_RCC_RCC_AHB2ENR2_SRAM5 (1u << 31)
#define ZL_RCC_RCC_AHB3EN_LPGPIO1 (1u << 0)
#define ZL_RCC_RCC_AHB3EN_PWR (1u << 2)
#define ZL_RCC_RCC_AHB3EN_ADC4 (1u << 5)
#define ZL_RCC_RCC_AHB3EN_DAC1 (1u << 6)
#define ZL_RCC_RCC_AHB3EN_LPDMA1 (1u << 9)
#define ZL_RCC_RCC_AHB3EN_ADF1 (1u << 10)
#define ZL_RCC_RCC_AHB3EN_GTZC2 (1u << 12)
#define ZL_RCC_RCC_AHB3EN_SRAM4 (1u << 31)
#define ZL_RCC_RCC_APB1ENR1_TIM2 (1u << 0)
#define ZL_RCC_RCC_APB1ENR1_TIM3 (1u << 1)
#define ZL_RCC_RCC_APB1ENR1_TIM4 (1u << 2)
#define ZL_RCC_RCC_APB1ENR1_TIM5 (1u << 3)
#define ZL_RCC_RCC_APB1ENR1_TIM6 (1u << 4)
#define ZL_RCC_RCC_APB1ENR1_TIM7 (1u << 5)
#define ZL_RCC_RCC_APB1ENR1_WWDG (1u << 11)
#define ZL_RCC_RCC_APB1ENR1_SPI2 (1u << 14)
#define ZL_RCC_RCC_APB1ENR1_USART2 (1u << 17)
#define ZL_RCC_RCC_APB1ENR1_USART3 (1u << 18)
#define ZL_RCC_RCC_APB1ENR1_UART4 (1u << 19)
#define ZL_RCC_RCC_APB1ENR1_UART5 (1u << 20)
#define ZL_RCC_RCC_APB1ENR1_I2C1 (1u << 21)
#define ZL_RCC_RCC_APB1ENR1_I2C2 (1u << 22)
#define ZL_RCC_RCC_APB1ENR1_CRS (1u << 24)
#define ZL_RCC_RCC_APB1ENR1_USART6 (1u << 25)
#define ZL_RCC_RCC_APB1ENR2_I2C4 (1u << 1)
#define ZL_RCC_RCC_APB1ENR2_LPTIM2 (1u << 5)
#define ZL_RCC_RCC_APB1ENR2_I2C5 (1u << 6)
#define ZL_RCC_RCC_APB1ENR2_I2C6 (1u << 7)
#define ZL_RCC_RCC_APB1ENR2_FDCAN1 (1u << 9)
#define ZL_RCC_RCC_APB1ENR2_UCPD1 (1u << 23)
#define ZL_RCC_RCC_APB2EN_TIM1 (1u << 11)
#define ZL_RCC_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_RCC_APB2EN_TIM8 (1u << 13)
#define ZL_RCC_RCC_APB2EN_USART1 (1u << 14)
#define ZL_RCC_RCC_APB2EN_TIM15 (1u << 16)
#define ZL_RCC_RCC_APB2EN_TIM16 (1u << 17)
#define ZL_RCC_RCC_APB2EN_TIM17 (1u << 18)
#define ZL_RCC_RCC_APB2EN_SAI1 (1u << 21)
#define ZL_RCC_RCC_APB2EN_SAI2 (1u << 22)
#define ZL_RCC_RCC_APB2EN_USB (1u << 24)
#define ZL_RCC_RCC_APB2EN_GFXTIM (1u << 25)
#define ZL_RCC_RCC_APB2EN_LTDC (1u << 26)
#define ZL_RCC_RCC_APB2EN_DSI (1u << 27)
#define ZL_RCC_RCC_APB3EN_SYSCFG (1u << 1)
#define ZL_RCC_RCC_APB3EN_SPI3 (1u << 5)
#define ZL_RCC_RCC_APB3EN_LPUART1 (1u << 6)
#define ZL_RCC_RCC_APB3EN_I2C3 (1u << 7)
#define ZL_RCC_RCC_APB3EN_LPTIM1 (1u << 11)
#define ZL_RCC_RCC_APB3EN_LPTIM3 (1u << 12)
#define ZL_RCC_RCC_APB3EN_LPTIM4 (1u << 13)
#define ZL_RCC_RCC_APB3EN_OPAMP (1u << 14)
#define ZL_RCC_RCC_APB3EN_COMP (1u << 15)
#define ZL_RCC_RCC_APB3EN_VREF (1u << 20)
#define ZL_RCC_RCC_APB3EN_RTCAPB (1u << 21)
#define ZL_RCC_RCC_AHB1SMEN_GPDMA1SM (1u << 0)
#define ZL_RCC_RCC_AHB1SMEN_CORDICSM (1u << 1)
#define ZL_RCC_RCC_AHB1SMEN_FMACSM (1u << 2)
#define ZL_RCC_RCC_AHB1SMEN_MDF1SM (1u << 3)
#define ZL_RCC_RCC_AHB1SMEN_FLASHSM (1u << 8)
#define ZL_RCC_RCC_AHB1SMEN_CRCSM (1u << 12)
#define ZL_RCC_RCC_AHB1SMEN_JPEGSM (1u << 15)
#define ZL_RCC_RCC_AHB1SMEN_TSCSM (1u << 16)
#define ZL_RCC_RCC_AHB1SMEN_RAMCFGSM (1u << 17)
#define ZL_RCC_RCC_AHB1SMEN_DMA2DSM (1u << 18)
#define ZL_RCC_RCC_AHB1SMEN_GFXMMUSM (1u << 19)
#define ZL_RCC_RCC_AHB1SMEN_GPU2DSM (1u << 20)
#define ZL_RCC_RCC_AHB1SMEN_DCACHE2SM (1u << 21)
#define ZL_RCC_RCC_AHB1SMEN_GTZC1SM (1u << 24)
#define ZL_RCC_RCC_AHB1SMEN_BKPSRAMSM (1u << 28)
#define ZL_RCC_RCC_AHB1SMEN_ICACHESM (1u << 29)
#define ZL_RCC_RCC_AHB1SMEN_DCACHE1SM (1u << 30)
#define ZL_RCC_RCC_AHB1SMEN_SRAM1SM (1u << 31)
#define ZL_RCC_RCC_AHB2SMENR1_GPIOASM (1u << 0)
#define ZL_RCC_RCC_AHB2SMENR1_GPIOBSM (1u << 1)
#define ZL_RCC_RCC_AHB2SMENR1_GPIOCSM (1u << 2)
#define ZL_RCC_RCC_AHB2SMENR1_GPIODSM (1u << 3)
#define ZL_RCC_RCC_AHB2SMENR1_GPIOESM (1u << 4)
#define ZL_RCC_RCC_AHB2SMENR1_GPIOFSM (1u << 5)
#define ZL_RCC_RCC_AHB2SMENR1_GPIOGSM (1u << 6)
#define ZL_RCC_RCC_AHB2SMENR1_GPIOHSM (1u << 7)
#define ZL_RCC_RCC_AHB2SMENR1_GPIOISM (1u << 8)
#define ZL_RCC_RCC_AHB2SMENR1_GPIOJSM (1u << 9)
#define ZL_RCC_RCC_AHB2SMENR1_ADC12SM (1u << 10)
#define ZL_RCC_RCC_AHB2SMENR1_DCMI_PSSISM (1u << 12)
#define ZL_RCC_RCC_AHB2SMENR1_OTGSM (1u << 14)
#define ZL_RCC_RCC_AHB2SMENR1_OTGHSPHYSM (1u << 15)
#define ZL_RCC_RCC_AHB2SMENR1_AESSM (1u << 16)
#define ZL_RCC_RCC_AHB2SMENR1_HASHSM (1u << 17)
#define ZL_RCC_RCC_AHB2SMENR1_RNGSM (1u << 18)
#define ZL_RCC_RCC_AHB2SMENR1_PKASM (1u << 19)
#define ZL_RCC_RCC_AHB2SMENR1_SAESSM (1u << 20)
#define ZL_RCC_RCC_AHB2SMENR1_OCTOSPIMSM (1u << 21)
#define ZL_RCC_RCC_AHB2SMENR1_OTFDEC1SM (1u << 23)
#define ZL_RCC_RCC_AHB2SMENR1_OTFDEC2SM (1u << 24)
#define ZL_RCC_RCC_AHB2SMENR1_SDMMC1SM (1u << 27)
#define ZL_RCC_RCC_AHB2SMENR1_SDMMC2SM (1u << 28)
#define ZL_RCC_RCC_AHB2SMENR1_SRAM2SM (1u << 30)
#define ZL_RCC_RCC_AHB2SMENR1_SRAM3SM (1u << 31)
#define ZL_RCC_RCC_AHB2SMENR2_FSMCSM (1u << 0)
#define ZL_RCC_RCC_AHB2SMENR2_OCTOSPI1SM (1u << 4)
#define ZL_RCC_RCC_AHB2SMENR2_OCTOSPI2SM (1u << 8)
#define ZL_RCC_RCC_AHB2SMENR2_HSPI1SM (1u << 12)
#define ZL_RCC_RCC_AHB2SMENR2_SRAM6SM (1u << 30)
#define ZL_RCC_RCC_AHB2SMENR2_SRAM5SM (1u << 31)
#define ZL_RCC_RCC_AHB3SMEN_LPGPIO1SM (1u << 0)
#define ZL_RCC_RCC_AHB3SMEN_PWRSM (1u << 2)
#define ZL_RCC_RCC_AHB3SMEN_ADC4SM (1u << 5)
#define ZL_RCC_RCC_AHB3SMEN_DAC1SM (1u << 6)
#define ZL_RCC_RCC_AHB3SMEN_LPDMA1SM (1u << 9)
#define ZL_RCC_RCC_AHB3SMEN_ADF1SM (1u << 10)
#define ZL_RCC_RCC_AHB3SMEN_GTZC2SM (1u << 12)
#define ZL_RCC_RCC_AHB3SMEN_SRAM4SM (1u << 31)
#define ZL_RCC_RCC_APB1SMENR1_TIM2SM (1u << 0)
#define ZL_RCC_RCC_APB1SMENR1_TIM3SM (1u << 1)
#define ZL_RCC_RCC_APB1SMENR1_TIM4SM (1u << 2)
#define ZL_RCC_RCC_APB1SMENR1_TIM5SM (1u << 3)
#define ZL_RCC_RCC_APB1SMENR1_TIM6SM (1u << 4)
#define ZL_RCC_RCC_APB1SMENR1_TIM7SM (1u << 5)
#define ZL_RCC_RCC_APB1SMENR1_WWDGSM (1u << 11)
#define ZL_RCC_RCC_APB1SMENR1_SPI2SM (1u << 14)
#define ZL_RCC_RCC_APB1SMENR1_USART2SM (1u << 17)
#define ZL_RCC_RCC_APB1SMENR1_USART3SM (1u << 18)
#define ZL_RCC_RCC_APB1SMENR1_UART4SM (1u << 19)
#define ZL_RCC_RCC_APB1SMENR1_UART5SM (1u << 20)
#define ZL_RCC_RCC_APB1SMENR1_I2C1SM (1u << 21)
#define ZL_RCC_RCC_APB1SMENR1_I2C2SM (1u << 22)
#define ZL_RCC_RCC_APB1SMENR1_CRSSM (1u << 24)
#define ZL_RCC_RCC_APB1SMENR1_USART6SM (1u << 25)
#define ZL_RCC_RCC_APB1SMENR2_I2C4SM (1u << 1)
#define ZL_RCC_RCC_APB1SMENR2_LPTIM2SM (1u << 5)
#define ZL_RCC_RCC_APB1SMENR2_I2C5SM (1u << 6)
#define ZL_RCC_RCC_APB1SMENR2_I2C6SM (1u << 7)
#define ZL_RCC_RCC_APB1SMENR2_FDCAN1SM (1u << 9)
#define ZL_RCC_RCC_APB1SMENR2_UCPD1SM (1u << 23)
#define ZL_RCC_RCC_APB2SMEN_TIM1SM (1u << 11)
#define ZL_RCC_RCC_APB2SMEN_SPI1SM (1u << 12)
#define ZL_RCC_RCC_APB2SMEN_TIM8SM (1u << 13)
#define ZL_RCC_RCC_APB2SMEN_USART1SM (1u << 14)
#define ZL_RCC_RCC_APB2SMEN_TIM15SM (1u << 16)
#define ZL_RCC_RCC_APB2SMEN_TIM16SM (1u << 17)
#define ZL_RCC_RCC_APB2SMEN_TIM17SM (1u << 18)
#define ZL_RCC_RCC_APB2SMEN_SAI1SM (1u << 21)
#define ZL_RCC_RCC_APB2SMEN_SAI2SM (1u << 22)
#define ZL_RCC_RCC_APB2SMEN_USBSM (1u << 24)
#define ZL_RCC_RCC_APB2SMEN_GFXTIMSM (1u << 25)
#define ZL_RCC_RCC_APB2SMEN_LTDCSM (1u << 26)
#define ZL_RCC_RCC_APB2SMEN_DSISM (1u << 27)
#define ZL_RCC_RCC_APB3SMEN_SYSCFGSM (1u << 1)
#define ZL_RCC_RCC_APB3SMEN_SPI3SM (1u << 5)
#define ZL_RCC_RCC_APB3SMEN_LPUART1SM (1u << 6)
#define ZL_RCC_RCC_APB3SMEN_I2C3SM (1u << 7)
#define ZL_RCC_RCC_APB3SMEN_LPTIM1SM (1u << 11)
#define ZL_RCC_RCC_APB3SMEN_LPTIM3SM (1u << 12)
#define ZL_RCC_RCC_APB3SMEN_LPTIM4SM (1u << 13)
#define ZL_RCC_RCC_APB3SMEN_OPAMPSM (1u << 14)
#define ZL_RCC_RCC_APB3SMEN_COMPSM (1u << 15)
#define ZL_RCC_RCC_APB3SMEN_VREFSM (1u << 20)
#define ZL_RCC_RCC_APB3SMEN_RTCAPBSM (1u << 21)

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

#endif /* ZL_CHIP_REGISTERS_H */
