/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32U5Gx（CPU CM33，优先级位宽 4） */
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
#define ZL_DCACHE2 ((zl_dcache1_t *)0x40031800u)
#define ZL_SEC_DCACHE2 ((zl_dcache1_t *)0x50031800u)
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
  volatile uint32_t DSI_VR;
  volatile uint32_t DSI_CR;
  volatile uint32_t DSI_CCR;
  volatile uint32_t DSI_LVCIDR;
  volatile uint32_t DSI_LCOLCR;
  volatile uint32_t DSI_LPCR;
  volatile uint32_t DSI_LPMCR;
  volatile uint32_t RESERVED_1C[4];
  volatile uint32_t DSI_PCR;
  volatile uint32_t DSI_GVCIDR;
  volatile uint32_t DSI_MCR;
  volatile uint32_t DSI_VMCR;
  volatile uint32_t DSI_VPCR;
  volatile uint32_t DSI_VCCR;
  volatile uint32_t DSI_VNPCR;
  volatile uint32_t DSI_VHSACR;
  volatile uint32_t DSI_VHBPCR;
  volatile uint32_t DSI_VLCR;
  volatile uint32_t DSI_VVSACR;
  volatile uint32_t DSI_VVBPCR;
  volatile uint32_t DSI_VVFPCR;
  volatile uint32_t DSI_VVACR;
  volatile uint32_t DSI_LCCR;
  volatile uint32_t DSI_CMCR;
  volatile uint32_t DSI_GHCR;
  volatile uint32_t DSI_GPDR;
  volatile uint32_t DSI_GPSR;
  volatile uint32_t DSI_TCCR0;
  volatile uint32_t DSI_TCCR1;
  volatile uint32_t DSI_TCCR2;
  volatile uint32_t DSI_TCCR3;
  volatile uint32_t DSI_TCCR4;
  volatile uint32_t DSI_TCCR5;
  volatile uint32_t RESERVED_90;
  volatile uint32_t DSI_CLCR;
  volatile uint32_t DSI_CLTCR;
  volatile uint32_t DSI_DLTCR;
  volatile uint32_t DSI_PCTLR;
  volatile uint32_t DSI_PCONFR;
  volatile uint32_t DSI_PUCR;
  volatile uint32_t DSI_PTTCR;
  volatile uint32_t DSI_PSR;
  volatile uint32_t RESERVED_B4[2];
  volatile uint32_t DSI_ISR0;
  volatile uint32_t DSI_ISR1;
  volatile uint32_t DSI_IER0;
  volatile uint32_t DSI_IER1;
  volatile uint32_t RESERVED_CC[3];
  volatile uint32_t DSI_FIR0;
  volatile uint32_t DSI_FIR1;
  volatile uint32_t RESERVED_E0[5];
  volatile uint32_t DSI_DLTRCR;
  volatile uint32_t RESERVED_F8[2];
  volatile uint32_t DSI_VSCR;
  volatile uint32_t RESERVED_104[2];
  volatile uint32_t DSI_LCVCIDR;
  volatile uint32_t DSI_LCCCR;
  volatile uint32_t RESERVED_114;
  volatile uint32_t DSI_LPMCCR;
  volatile uint32_t RESERVED_11C[7];
  volatile uint32_t DSI_VMCCR;
  volatile uint32_t DSI_VPCCR;
  volatile uint32_t DSI_VCCCR;
  volatile uint32_t DSI_VNPCCR;
  volatile uint32_t DSI_VHSACCR;
  volatile uint32_t DSI_VHBPCCR;
  volatile uint32_t DSI_VLCCR;
  volatile uint32_t DSI_VVSACCR;
  volatile uint32_t DSI_VVBPCCR;
  volatile uint32_t DSI_VVFPCCR;
  volatile uint32_t DSI_VVACCR;
  volatile uint32_t RESERVED_164;
  volatile uint32_t DSI_FBSR;
  volatile uint32_t RESERVED_16C[165];
  volatile uint32_t DSI_WCFGR;
  volatile uint32_t DSI_WCR;
  volatile uint32_t DSI_WIER;
  volatile uint32_t DSI_WISR;
  volatile uint32_t DSI_WIFCR;
  volatile uint32_t RESERVED_414;
  volatile uint32_t DSI_WPCR0;
  volatile uint32_t RESERVED_41C[5];
  volatile uint32_t DSI_WRPCR;
  volatile uint32_t RESERVED_434[245];
  volatile uint32_t DSI_BCFGR;
  volatile uint32_t RESERVED_80C[254];
  volatile uint32_t DSI_DPCBCR;
  volatile uint32_t RESERVED_C08[11];
  volatile uint32_t DSI_DPCSRCR;
  volatile uint32_t RESERVED_C38[14];
  volatile uint32_t DSI_DPDL0BCR;
  volatile uint32_t RESERVED_C74[11];
  volatile uint32_t DSI_DPDL0SRCR;
  volatile uint32_t RESERVED_CA4[25];
  volatile uint32_t DSI_DPDL1BCR;
  volatile uint32_t RESERVED_D0C[11];
  volatile uint32_t DSI_DPDL1SRCR;
} zl_dsi_t;

#define ZL_DSI ((zl_dsi_t *)0x40016C00u)
#define ZL_SEC_DSI ((zl_dsi_t *)0x50016C00u)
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
  volatile uint32_t GFXMMU_CR;
  volatile uint32_t GFXMMU_SR;
  volatile uint32_t GFXMMU_FCR;
  volatile uint32_t GFXMMU_CCR;
  volatile uint32_t GFXMMU_DVR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t GFXMMU_B0CR;
  volatile uint32_t GFXMMU_B1CR;
  volatile uint32_t GFXMMU_B2CR;
  volatile uint32_t GFXMMU_B3CR;
  volatile uint32_t RESERVED_30[1012];
  volatile uint32_t GFXMMU_LUT0L;
  volatile uint32_t GFXMMU_LUT0H;
  volatile uint32_t GFXMMU_LUT1L;
  volatile uint32_t GFXMMU_LUT1H;
  volatile uint32_t GFXMMU_LUT2L;
  volatile uint32_t GFXMMU_LUT2H;
  volatile uint32_t GFXMMU_LUT3L;
  volatile uint32_t GFXMMU_LUT3H;
  volatile uint32_t GFXMMU_LUT4L;
  volatile uint32_t GFXMMU_LUT4H;
  volatile uint32_t GFXMMU_LUT5L;
  volatile uint32_t GFXMMU_LUT5H;
  volatile uint32_t GFXMMU_LUT6L;
  volatile uint32_t GFXMMU_LUT6H;
  volatile uint32_t GFXMMU_LUT7L;
  volatile uint32_t GFXMMU_LUT7H;
  volatile uint32_t GFXMMU_LUT8L;
  volatile uint32_t GFXMMU_LUT8H;
  volatile uint32_t GFXMMU_LUT9L;
  volatile uint32_t GFXMMU_LUT9H;
  volatile uint32_t GFXMMU_LUT10L;
  volatile uint32_t GFXMMU_LUT10H;
  volatile uint32_t GFXMMU_LUT11L;
  volatile uint32_t GFXMMU_LUT11H;
  volatile uint32_t GFXMMU_LUT12L;
  volatile uint32_t GFXMMU_LUT12H;
  volatile uint32_t GFXMMU_LUT13L;
  volatile uint32_t GFXMMU_LUT13H;
  volatile uint32_t GFXMMU_LUT14L;
  volatile uint32_t GFXMMU_LUT14H;
  volatile uint32_t GFXMMU_LUT15L;
  volatile uint32_t GFXMMU_LUT15H;
  volatile uint32_t GFXMMU_LUT16L;
  volatile uint32_t GFXMMU_LUT16H;
  volatile uint32_t GFXMMU_LUT17L;
  volatile uint32_t GFXMMU_LUT17H;
  volatile uint32_t GFXMMU_LUT18L;
  volatile uint32_t GFXMMU_LUT18H;
  volatile uint32_t GFXMMU_LUT19L;
  volatile uint32_t GFXMMU_LUT19H;
  volatile uint32_t GFXMMU_LUT20L;
  volatile uint32_t GFXMMU_LUT20H;
  volatile uint32_t GFXMMU_LUT21L;
  volatile uint32_t GFXMMU_LUT21H;
  volatile uint32_t GFXMMU_LUT22L;
  volatile uint32_t GFXMMU_LUT22H;
  volatile uint32_t GFXMMU_LUT23L;
  volatile uint32_t GFXMMU_LUT23H;
  volatile uint32_t GFXMMU_LUT24L;
  volatile uint32_t GFXMMU_LUT24H;
  volatile uint32_t GFXMMU_LUT25L;
  volatile uint32_t GFXMMU_LUT25H;
  volatile uint32_t GFXMMU_LUT26L;
  volatile uint32_t GFXMMU_LUT26H;
  volatile uint32_t GFXMMU_LUT27L;
  volatile uint32_t GFXMMU_LUT27H;
  volatile uint32_t GFXMMU_LUT28L;
  volatile uint32_t GFXMMU_LUT28H;
  volatile uint32_t GFXMMU_LUT29L;
  volatile uint32_t GFXMMU_LUT29H;
  volatile uint32_t GFXMMU_LUT30L;
  volatile uint32_t GFXMMU_LUT30H;
  volatile uint32_t GFXMMU_LUT31L;
  volatile uint32_t GFXMMU_LUT31H;
  volatile uint32_t GFXMMU_LUT32L;
  volatile uint32_t GFXMMU_LUT32H;
  volatile uint32_t GFXMMU_LUT33L;
  volatile uint32_t GFXMMU_LUT33H;
  volatile uint32_t GFXMMU_LUT34L;
  volatile uint32_t GFXMMU_LUT34H;
  volatile uint32_t GFXMMU_LUT35L;
  volatile uint32_t GFXMMU_LUT35H;
  volatile uint32_t GFXMMU_LUT36L;
  volatile uint32_t GFXMMU_LUT36H;
  volatile uint32_t GFXMMU_LUT37L;
  volatile uint32_t GFXMMU_LUT37H;
  volatile uint32_t GFXMMU_LUT38L;
  volatile uint32_t GFXMMU_LUT38H;
  volatile uint32_t GFXMMU_LUT39L;
  volatile uint32_t GFXMMU_LUT39H;
  volatile uint32_t GFXMMU_LUT40L;
  volatile uint32_t GFXMMU_LUT40H;
  volatile uint32_t GFXMMU_LUT41L;
  volatile uint32_t GFXMMU_LUT41H;
  volatile uint32_t GFXMMU_LUT42L;
  volatile uint32_t GFXMMU_LUT42H;
  volatile uint32_t GFXMMU_LUT43L;
  volatile uint32_t GFXMMU_LUT43H;
  volatile uint32_t GFXMMU_LUT44L;
  volatile uint32_t GFXMMU_LUT44H;
  volatile uint32_t GFXMMU_LUT45L;
  volatile uint32_t GFXMMU_LUT45H;
  volatile uint32_t GFXMMU_LUT46L;
  volatile uint32_t GFXMMU_LUT46H;
  volatile uint32_t GFXMMU_LUT47L;
  volatile uint32_t GFXMMU_LUT47H;
  volatile uint32_t GFXMMU_LUT48L;
  volatile uint32_t GFXMMU_LUT48H;
  volatile uint32_t GFXMMU_LUT49L;
  volatile uint32_t GFXMMU_LUT49H;
  volatile uint32_t GFXMMU_LUT50L;
  volatile uint32_t GFXMMU_LUT50H;
  volatile uint32_t GFXMMU_LUT51L;
  volatile uint32_t GFXMMU_LUT51H;
  volatile uint32_t GFXMMU_LUT52L;
  volatile uint32_t GFXMMU_LUT52H;
  volatile uint32_t GFXMMU_LUT53L;
  volatile uint32_t GFXMMU_LUT53H;
  volatile uint32_t GFXMMU_LUT54L;
  volatile uint32_t GFXMMU_LUT54H;
  volatile uint32_t GFXMMU_LUT55L;
  volatile uint32_t GFXMMU_LUT55H;
  volatile uint32_t GFXMMU_LUT56L;
  volatile uint32_t GFXMMU_LUT56H;
  volatile uint32_t GFXMMU_LUT57L;
  volatile uint32_t GFXMMU_LUT57H;
  volatile uint32_t GFXMMU_LUT58L;
  volatile uint32_t GFXMMU_LUT58H;
  volatile uint32_t GFXMMU_LUT59L;
  volatile uint32_t GFXMMU_LUT59H;
  volatile uint32_t GFXMMU_LUT60L;
  volatile uint32_t GFXMMU_LUT60H;
  volatile uint32_t GFXMMU_LUT61L;
  volatile uint32_t GFXMMU_LUT61H;
  volatile uint32_t GFXMMU_LUT62L;
  volatile uint32_t GFXMMU_LUT62H;
  volatile uint32_t GFXMMU_LUT63L;
  volatile uint32_t GFXMMU_LUT63H;
  volatile uint32_t GFXMMU_LUT64L;
  volatile uint32_t GFXMMU_LUT64H;
  volatile uint32_t GFXMMU_LUT65L;
  volatile uint32_t GFXMMU_LUT65H;
  volatile uint32_t GFXMMU_LUT66L;
  volatile uint32_t GFXMMU_LUT66H;
  volatile uint32_t GFXMMU_LUT67L;
  volatile uint32_t GFXMMU_LUT67H;
  volatile uint32_t GFXMMU_LUT68L;
  volatile uint32_t GFXMMU_LUT68H;
  volatile uint32_t GFXMMU_LUT69L;
  volatile uint32_t GFXMMU_LUT69H;
  volatile uint32_t GFXMMU_LUT70L;
  volatile uint32_t GFXMMU_LUT70H;
  volatile uint32_t GFXMMU_LUT71L;
  volatile uint32_t GFXMMU_LUT71H;
  volatile uint32_t GFXMMU_LUT72L;
  volatile uint32_t GFXMMU_LUT72H;
  volatile uint32_t GFXMMU_LUT73L;
  volatile uint32_t GFXMMU_LUT73H;
  volatile uint32_t GFXMMU_LUT74L;
  volatile uint32_t GFXMMU_LUT74H;
  volatile uint32_t GFXMMU_LUT75L;
  volatile uint32_t GFXMMU_LUT75H;
  volatile uint32_t GFXMMU_LUT76L;
  volatile uint32_t GFXMMU_LUT76H;
  volatile uint32_t GFXMMU_LUT77L;
  volatile uint32_t GFXMMU_LUT77H;
  volatile uint32_t GFXMMU_LUT78L;
  volatile uint32_t GFXMMU_LUT78H;
  volatile uint32_t GFXMMU_LUT79L;
  volatile uint32_t GFXMMU_LUT79H;
  volatile uint32_t GFXMMU_LUT80L;
  volatile uint32_t GFXMMU_LUT80H;
  volatile uint32_t GFXMMU_LUT81L;
  volatile uint32_t GFXMMU_LUT81H;
  volatile uint32_t GFXMMU_LUT82L;
  volatile uint32_t GFXMMU_LUT82H;
  volatile uint32_t GFXMMU_LUT83L;
  volatile uint32_t GFXMMU_LUT83H;
  volatile uint32_t GFXMMU_LUT84L;
  volatile uint32_t GFXMMU_LUT84H;
  volatile uint32_t GFXMMU_LUT85L;
  volatile uint32_t GFXMMU_LUT85H;
  volatile uint32_t GFXMMU_LUT86L;
  volatile uint32_t GFXMMU_LUT86H;
  volatile uint32_t GFXMMU_LUT87L;
  volatile uint32_t GFXMMU_LUT87H;
  volatile uint32_t GFXMMU_LUT88L;
  volatile uint32_t GFXMMU_LUT88H;
  volatile uint32_t GFXMMU_LUT89L;
  volatile uint32_t GFXMMU_LUT89H;
  volatile uint32_t GFXMMU_LUT90L;
  volatile uint32_t GFXMMU_LUT90H;
  volatile uint32_t GFXMMU_LUT91L;
  volatile uint32_t GFXMMU_LUT91H;
  volatile uint32_t GFXMMU_LUT92L;
  volatile uint32_t GFXMMU_LUT92H;
  volatile uint32_t GFXMMU_LUT93L;
  volatile uint32_t GFXMMU_LUT93H;
  volatile uint32_t GFXMMU_LUT94L;
  volatile uint32_t GFXMMU_LUT94H;
  volatile uint32_t GFXMMU_LUT95L;
  volatile uint32_t GFXMMU_LUT95H;
  volatile uint32_t GFXMMU_LUT96L;
  volatile uint32_t GFXMMU_LUT96H;
  volatile uint32_t GFXMMU_LUT97L;
  volatile uint32_t GFXMMU_LUT97H;
  volatile uint32_t GFXMMU_LUT98L;
  volatile uint32_t GFXMMU_LUT98H;
  volatile uint32_t GFXMMU_LUT99L;
  volatile uint32_t GFXMMU_LUT99H;
  volatile uint32_t GFXMMU_LUT100L;
  volatile uint32_t GFXMMU_LUT100H;
  volatile uint32_t GFXMMU_LUT101L;
  volatile uint32_t GFXMMU_LUT101H;
  volatile uint32_t GFXMMU_LUT102L;
  volatile uint32_t GFXMMU_LUT102H;
  volatile uint32_t GFXMMU_LUT103L;
  volatile uint32_t GFXMMU_LUT103H;
  volatile uint32_t GFXMMU_LUT104L;
  volatile uint32_t GFXMMU_LUT104H;
  volatile uint32_t GFXMMU_LUT105L;
  volatile uint32_t GFXMMU_LUT105H;
  volatile uint32_t GFXMMU_LUT106L;
  volatile uint32_t GFXMMU_LUT106H;
  volatile uint32_t GFXMMU_LUT107L;
  volatile uint32_t GFXMMU_LUT107H;
  volatile uint32_t GFXMMU_LUT108L;
  volatile uint32_t GFXMMU_LUT108H;
  volatile uint32_t GFXMMU_LUT109L;
  volatile uint32_t GFXMMU_LUT109H;
  volatile uint32_t GFXMMU_LUT110L;
  volatile uint32_t GFXMMU_LUT110H;
  volatile uint32_t GFXMMU_LUT111L;
  volatile uint32_t GFXMMU_LUT111H;
  volatile uint32_t GFXMMU_LUT112L;
  volatile uint32_t GFXMMU_LUT112H;
  volatile uint32_t GFXMMU_LUT113L;
  volatile uint32_t GFXMMU_LUT113H;
  volatile uint32_t GFXMMU_LUT114L;
  volatile uint32_t GFXMMU_LUT114H;
  volatile uint32_t GFXMMU_LUT115L;
  volatile uint32_t GFXMMU_LUT115H;
  volatile uint32_t GFXMMU_LUT116L;
  volatile uint32_t GFXMMU_LUT116H;
  volatile uint32_t GFXMMU_LUT117L;
  volatile uint32_t GFXMMU_LUT117H;
  volatile uint32_t GFXMMU_LUT118L;
  volatile uint32_t GFXMMU_LUT118H;
  volatile uint32_t GFXMMU_LUT119L;
  volatile uint32_t GFXMMU_LUT119H;
  volatile uint32_t GFXMMU_LUT120L;
  volatile uint32_t GFXMMU_LUT120H;
  volatile uint32_t GFXMMU_LUT121L;
  volatile uint32_t GFXMMU_LUT121H;
  volatile uint32_t GFXMMU_LUT122L;
  volatile uint32_t GFXMMU_LUT122H;
  volatile uint32_t GFXMMU_LUT123L;
  volatile uint32_t GFXMMU_LUT123H;
  volatile uint32_t GFXMMU_LUT124L;
  volatile uint32_t GFXMMU_LUT124H;
  volatile uint32_t GFXMMU_LUT125L;
  volatile uint32_t GFXMMU_LUT125H;
  volatile uint32_t GFXMMU_LUT126L;
  volatile uint32_t GFXMMU_LUT126H;
  volatile uint32_t GFXMMU_LUT127L;
  volatile uint32_t GFXMMU_LUT127H;
  volatile uint32_t GFXMMU_LUT128L;
  volatile uint32_t GFXMMU_LUT128H;
  volatile uint32_t GFXMMU_LUT129L;
  volatile uint32_t GFXMMU_LUT129H;
  volatile uint32_t GFXMMU_LUT130L;
  volatile uint32_t GFXMMU_LUT130H;
  volatile uint32_t GFXMMU_LUT131L;
  volatile uint32_t GFXMMU_LUT131H;
  volatile uint32_t GFXMMU_LUT132L;
  volatile uint32_t GFXMMU_LUT132H;
  volatile uint32_t GFXMMU_LUT133L;
  volatile uint32_t GFXMMU_LUT133H;
  volatile uint32_t GFXMMU_LUT134L;
  volatile uint32_t GFXMMU_LUT134H;
  volatile uint32_t GFXMMU_LUT135L;
  volatile uint32_t GFXMMU_LUT135H;
  volatile uint32_t GFXMMU_LUT136L;
  volatile uint32_t GFXMMU_LUT136H;
  volatile uint32_t GFXMMU_LUT137L;
  volatile uint32_t GFXMMU_LUT137H;
  volatile uint32_t GFXMMU_LUT138L;
  volatile uint32_t GFXMMU_LUT138H;
  volatile uint32_t GFXMMU_LUT139L;
  volatile uint32_t GFXMMU_LUT139H;
  volatile uint32_t GFXMMU_LUT140L;
  volatile uint32_t GFXMMU_LUT140H;
  volatile uint32_t GFXMMU_LUT141L;
  volatile uint32_t GFXMMU_LUT141H;
  volatile uint32_t GFXMMU_LUT142L;
  volatile uint32_t GFXMMU_LUT142H;
  volatile uint32_t GFXMMU_LUT143L;
  volatile uint32_t GFXMMU_LUT143H;
  volatile uint32_t GFXMMU_LUT144L;
  volatile uint32_t GFXMMU_LUT144H;
  volatile uint32_t GFXMMU_LUT145L;
  volatile uint32_t GFXMMU_LUT145H;
  volatile uint32_t GFXMMU_LUT146L;
  volatile uint32_t GFXMMU_LUT146H;
  volatile uint32_t GFXMMU_LUT147L;
  volatile uint32_t GFXMMU_LUT147H;
  volatile uint32_t GFXMMU_LUT148L;
  volatile uint32_t GFXMMU_LUT148H;
  volatile uint32_t GFXMMU_LUT149L;
  volatile uint32_t GFXMMU_LUT149H;
  volatile uint32_t GFXMMU_LUT150L;
  volatile uint32_t GFXMMU_LUT150H;
  volatile uint32_t GFXMMU_LUT151L;
  volatile uint32_t GFXMMU_LUT151H;
  volatile uint32_t GFXMMU_LUT152L;
  volatile uint32_t GFXMMU_LUT152H;
  volatile uint32_t GFXMMU_LUT153L;
  volatile uint32_t GFXMMU_LUT153H;
  volatile uint32_t GFXMMU_LUT154L;
  volatile uint32_t GFXMMU_LUT154H;
  volatile uint32_t GFXMMU_LUT155L;
  volatile uint32_t GFXMMU_LUT155H;
  volatile uint32_t GFXMMU_LUT156L;
  volatile uint32_t GFXMMU_LUT156H;
  volatile uint32_t GFXMMU_LUT157L;
  volatile uint32_t GFXMMU_LUT157H;
  volatile uint32_t GFXMMU_LUT158L;
  volatile uint32_t GFXMMU_LUT158H;
  volatile uint32_t GFXMMU_LUT159L;
  volatile uint32_t GFXMMU_LUT159H;
  volatile uint32_t GFXMMU_LUT160L;
  volatile uint32_t GFXMMU_LUT160H;
  volatile uint32_t GFXMMU_LUT161L;
  volatile uint32_t GFXMMU_LUT161H;
  volatile uint32_t GFXMMU_LUT162L;
  volatile uint32_t GFXMMU_LUT162H;
  volatile uint32_t GFXMMU_LUT163L;
  volatile uint32_t GFXMMU_LUT163H;
  volatile uint32_t GFXMMU_LUT164L;
  volatile uint32_t GFXMMU_LUT164H;
  volatile uint32_t GFXMMU_LUT165L;
  volatile uint32_t GFXMMU_LUT165H;
  volatile uint32_t GFXMMU_LUT166L;
  volatile uint32_t GFXMMU_LUT166H;
  volatile uint32_t GFXMMU_LUT167L;
  volatile uint32_t GFXMMU_LUT167H;
  volatile uint32_t GFXMMU_LUT168L;
  volatile uint32_t GFXMMU_LUT168H;
  volatile uint32_t GFXMMU_LUT169L;
  volatile uint32_t GFXMMU_LUT169H;
  volatile uint32_t GFXMMU_LUT170L;
  volatile uint32_t GFXMMU_LUT170H;
  volatile uint32_t GFXMMU_LUT171L;
  volatile uint32_t GFXMMU_LUT171H;
  volatile uint32_t GFXMMU_LUT172L;
  volatile uint32_t GFXMMU_LUT172H;
  volatile uint32_t GFXMMU_LUT173L;
  volatile uint32_t GFXMMU_LUT173H;
  volatile uint32_t GFXMMU_LUT174L;
  volatile uint32_t GFXMMU_LUT174H;
  volatile uint32_t GFXMMU_LUT175L;
  volatile uint32_t GFXMMU_LUT175H;
  volatile uint32_t GFXMMU_LUT176L;
  volatile uint32_t GFXMMU_LUT176H;
  volatile uint32_t GFXMMU_LUT177L;
  volatile uint32_t GFXMMU_LUT177H;
  volatile uint32_t GFXMMU_LUT178L;
  volatile uint32_t GFXMMU_LUT178H;
  volatile uint32_t GFXMMU_LUT179L;
  volatile uint32_t GFXMMU_LUT179H;
  volatile uint32_t GFXMMU_LUT180L;
  volatile uint32_t GFXMMU_LUT180H;
  volatile uint32_t GFXMMU_LUT181L;
  volatile uint32_t GFXMMU_LUT181H;
  volatile uint32_t GFXMMU_LUT182L;
  volatile uint32_t GFXMMU_LUT182H;
  volatile uint32_t GFXMMU_LUT183L;
  volatile uint32_t GFXMMU_LUT183H;
  volatile uint32_t GFXMMU_LUT184L;
  volatile uint32_t GFXMMU_LUT184H;
  volatile uint32_t GFXMMU_LUT185L;
  volatile uint32_t GFXMMU_LUT185H;
  volatile uint32_t GFXMMU_LUT186L;
  volatile uint32_t GFXMMU_LUT186H;
  volatile uint32_t GFXMMU_LUT187L;
  volatile uint32_t GFXMMU_LUT187H;
  volatile uint32_t GFXMMU_LUT188L;
  volatile uint32_t GFXMMU_LUT188H;
  volatile uint32_t GFXMMU_LUT189L;
  volatile uint32_t GFXMMU_LUT189H;
  volatile uint32_t GFXMMU_LUT190L;
  volatile uint32_t GFXMMU_LUT190H;
  volatile uint32_t GFXMMU_LUT191L;
  volatile uint32_t GFXMMU_LUT191H;
  volatile uint32_t GFXMMU_LUT192L;
  volatile uint32_t GFXMMU_LUT192H;
  volatile uint32_t GFXMMU_LUT193L;
  volatile uint32_t GFXMMU_LUT193H;
  volatile uint32_t GFXMMU_LUT194L;
  volatile uint32_t GFXMMU_LUT194H;
  volatile uint32_t GFXMMU_LUT195L;
  volatile uint32_t GFXMMU_LUT195H;
  volatile uint32_t GFXMMU_LUT196L;
  volatile uint32_t GFXMMU_LUT196H;
  volatile uint32_t GFXMMU_LUT197L;
  volatile uint32_t GFXMMU_LUT197H;
  volatile uint32_t GFXMMU_LUT198L;
  volatile uint32_t GFXMMU_LUT198H;
  volatile uint32_t GFXMMU_LUT199L;
  volatile uint32_t GFXMMU_LUT199H;
  volatile uint32_t GFXMMU_LUT200L;
  volatile uint32_t GFXMMU_LUT200H;
  volatile uint32_t GFXMMU_LUT201L;
  volatile uint32_t GFXMMU_LUT201H;
  volatile uint32_t GFXMMU_LUT202L;
  volatile uint32_t GFXMMU_LUT202H;
  volatile uint32_t GFXMMU_LUT203L;
  volatile uint32_t GFXMMU_LUT203H;
  volatile uint32_t GFXMMU_LUT204L;
  volatile uint32_t GFXMMU_LUT204H;
  volatile uint32_t GFXMMU_LUT205L;
  volatile uint32_t GFXMMU_LUT205H;
  volatile uint32_t GFXMMU_LUT206L;
  volatile uint32_t GFXMMU_LUT206H;
  volatile uint32_t GFXMMU_LUT207L;
  volatile uint32_t GFXMMU_LUT207H;
  volatile uint32_t GFXMMU_LUT208L;
  volatile uint32_t GFXMMU_LUT208H;
  volatile uint32_t GFXMMU_LUT209L;
  volatile uint32_t GFXMMU_LUT209H;
  volatile uint32_t GFXMMU_LUT210L;
  volatile uint32_t GFXMMU_LUT210H;
  volatile uint32_t GFXMMU_LUT211L;
  volatile uint32_t GFXMMU_LUT211H;
  volatile uint32_t GFXMMU_LUT212L;
  volatile uint32_t GFXMMU_LUT212H;
  volatile uint32_t GFXMMU_LUT213L;
  volatile uint32_t GFXMMU_LUT213H;
  volatile uint32_t GFXMMU_LUT214L;
  volatile uint32_t GFXMMU_LUT214H;
  volatile uint32_t GFXMMU_LUT215L;
  volatile uint32_t GFXMMU_LUT215H;
  volatile uint32_t GFXMMU_LUT216L;
  volatile uint32_t GFXMMU_LUT216H;
  volatile uint32_t GFXMMU_LUT217L;
  volatile uint32_t GFXMMU_LUT217H;
  volatile uint32_t GFXMMU_LUT218L;
  volatile uint32_t GFXMMU_LUT218H;
  volatile uint32_t GFXMMU_LUT219L;
  volatile uint32_t GFXMMU_LUT219H;
  volatile uint32_t GFXMMU_LUT220L;
  volatile uint32_t GFXMMU_LUT220H;
  volatile uint32_t GFXMMU_LUT221L;
  volatile uint32_t GFXMMU_LUT221H;
  volatile uint32_t GFXMMU_LUT222L;
  volatile uint32_t GFXMMU_LUT222H;
  volatile uint32_t GFXMMU_LUT223L;
  volatile uint32_t GFXMMU_LUT223H;
  volatile uint32_t GFXMMU_LUT224L;
  volatile uint32_t GFXMMU_LUT224H;
  volatile uint32_t GFXMMU_LUT225L;
  volatile uint32_t GFXMMU_LUT225H;
  volatile uint32_t GFXMMU_LUT226L;
  volatile uint32_t GFXMMU_LUT226H;
  volatile uint32_t GFXMMU_LUT227L;
  volatile uint32_t GFXMMU_LUT227H;
  volatile uint32_t GFXMMU_LUT228L;
  volatile uint32_t GFXMMU_LUT228H;
  volatile uint32_t GFXMMU_LUT229L;
  volatile uint32_t GFXMMU_LUT229H;
  volatile uint32_t GFXMMU_LUT230L;
  volatile uint32_t GFXMMU_LUT230H;
  volatile uint32_t GFXMMU_LUT231L;
  volatile uint32_t GFXMMU_LUT231H;
  volatile uint32_t GFXMMU_LUT232L;
  volatile uint32_t GFXMMU_LUT232H;
  volatile uint32_t GFXMMU_LUT233L;
  volatile uint32_t GFXMMU_LUT233H;
  volatile uint32_t GFXMMU_LUT234L;
  volatile uint32_t GFXMMU_LUT234H;
  volatile uint32_t GFXMMU_LUT235L;
  volatile uint32_t GFXMMU_LUT235H;
  volatile uint32_t GFXMMU_LUT236L;
  volatile uint32_t GFXMMU_LUT236H;
  volatile uint32_t GFXMMU_LUT237L;
  volatile uint32_t GFXMMU_LUT237H;
  volatile uint32_t GFXMMU_LUT238L;
  volatile uint32_t GFXMMU_LUT238H;
  volatile uint32_t GFXMMU_LUT239L;
  volatile uint32_t GFXMMU_LUT239H;
  volatile uint32_t GFXMMU_LUT240L;
  volatile uint32_t GFXMMU_LUT240H;
  volatile uint32_t GFXMMU_LUT241L;
  volatile uint32_t GFXMMU_LUT241H;
  volatile uint32_t GFXMMU_LUT242L;
  volatile uint32_t GFXMMU_LUT242H;
  volatile uint32_t GFXMMU_LUT243L;
  volatile uint32_t GFXMMU_LUT243H;
  volatile uint32_t GFXMMU_LUT244L;
  volatile uint32_t GFXMMU_LUT244H;
  volatile uint32_t GFXMMU_LUT245L;
  volatile uint32_t GFXMMU_LUT245H;
  volatile uint32_t GFXMMU_LUT246L;
  volatile uint32_t GFXMMU_LUT246H;
  volatile uint32_t GFXMMU_LUT247L;
  volatile uint32_t GFXMMU_LUT247H;
  volatile uint32_t GFXMMU_LUT248L;
  volatile uint32_t GFXMMU_LUT248H;
  volatile uint32_t GFXMMU_LUT249L;
  volatile uint32_t GFXMMU_LUT249H;
  volatile uint32_t GFXMMU_LUT250L;
  volatile uint32_t GFXMMU_LUT250H;
  volatile uint32_t GFXMMU_LUT251L;
  volatile uint32_t GFXMMU_LUT251H;
  volatile uint32_t GFXMMU_LUT252L;
  volatile uint32_t GFXMMU_LUT252H;
  volatile uint32_t GFXMMU_LUT253L;
  volatile uint32_t GFXMMU_LUT253H;
  volatile uint32_t GFXMMU_LUT254L;
  volatile uint32_t GFXMMU_LUT254H;
  volatile uint32_t GFXMMU_LUT255L;
  volatile uint32_t GFXMMU_LUT255H;
  volatile uint32_t GFXMMU_LUT256L;
  volatile uint32_t GFXMMU_LUT256H;
  volatile uint32_t GFXMMU_LUT257L;
  volatile uint32_t GFXMMU_LUT257H;
  volatile uint32_t GFXMMU_LUT258L;
  volatile uint32_t GFXMMU_LUT258H;
  volatile uint32_t GFXMMU_LUT259L;
  volatile uint32_t GFXMMU_LUT259H;
  volatile uint32_t GFXMMU_LUT260L;
  volatile uint32_t GFXMMU_LUT260H;
  volatile uint32_t GFXMMU_LUT261L;
  volatile uint32_t GFXMMU_LUT261H;
  volatile uint32_t GFXMMU_LUT262L;
  volatile uint32_t GFXMMU_LUT262H;
  volatile uint32_t GFXMMU_LUT263L;
  volatile uint32_t GFXMMU_LUT263H;
  volatile uint32_t GFXMMU_LUT264L;
  volatile uint32_t GFXMMU_LUT264H;
  volatile uint32_t GFXMMU_LUT265L;
  volatile uint32_t GFXMMU_LUT265H;
  volatile uint32_t GFXMMU_LUT266L;
  volatile uint32_t GFXMMU_LUT266H;
  volatile uint32_t GFXMMU_LUT267L;
  volatile uint32_t GFXMMU_LUT267H;
  volatile uint32_t GFXMMU_LUT268L;
  volatile uint32_t GFXMMU_LUT268H;
  volatile uint32_t GFXMMU_LUT269L;
  volatile uint32_t GFXMMU_LUT269H;
  volatile uint32_t GFXMMU_LUT270L;
  volatile uint32_t GFXMMU_LUT270H;
  volatile uint32_t GFXMMU_LUT271L;
  volatile uint32_t GFXMMU_LUT271H;
  volatile uint32_t GFXMMU_LUT272L;
  volatile uint32_t GFXMMU_LUT272H;
  volatile uint32_t GFXMMU_LUT273L;
  volatile uint32_t GFXMMU_LUT273H;
  volatile uint32_t GFXMMU_LUT274L;
  volatile uint32_t GFXMMU_LUT274H;
  volatile uint32_t GFXMMU_LUT275L;
  volatile uint32_t GFXMMU_LUT275H;
  volatile uint32_t GFXMMU_LUT276L;
  volatile uint32_t GFXMMU_LUT276H;
  volatile uint32_t GFXMMU_LUT277L;
  volatile uint32_t GFXMMU_LUT277H;
  volatile uint32_t GFXMMU_LUT278L;
  volatile uint32_t GFXMMU_LUT278H;
  volatile uint32_t GFXMMU_LUT279L;
  volatile uint32_t GFXMMU_LUT279H;
  volatile uint32_t GFXMMU_LUT280L;
  volatile uint32_t GFXMMU_LUT280H;
  volatile uint32_t GFXMMU_LUT281L;
  volatile uint32_t GFXMMU_LUT281H;
  volatile uint32_t GFXMMU_LUT282L;
  volatile uint32_t GFXMMU_LUT282H;
  volatile uint32_t GFXMMU_LUT283L;
  volatile uint32_t GFXMMU_LUT283H;
  volatile uint32_t GFXMMU_LUT284L;
  volatile uint32_t GFXMMU_LUT284H;
  volatile uint32_t GFXMMU_LUT285L;
  volatile uint32_t GFXMMU_LUT285H;
  volatile uint32_t GFXMMU_LUT286L;
  volatile uint32_t GFXMMU_LUT286H;
  volatile uint32_t GFXMMU_LUT287L;
  volatile uint32_t GFXMMU_LUT287H;
  volatile uint32_t GFXMMU_LUT288L;
  volatile uint32_t GFXMMU_LUT288H;
  volatile uint32_t GFXMMU_LUT289L;
  volatile uint32_t GFXMMU_LUT289H;
  volatile uint32_t GFXMMU_LUT290L;
  volatile uint32_t GFXMMU_LUT290H;
  volatile uint32_t GFXMMU_LUT291L;
  volatile uint32_t GFXMMU_LUT291H;
  volatile uint32_t GFXMMU_LUT292L;
  volatile uint32_t GFXMMU_LUT292H;
  volatile uint32_t GFXMMU_LUT293L;
  volatile uint32_t GFXMMU_LUT293H;
  volatile uint32_t GFXMMU_LUT294L;
  volatile uint32_t GFXMMU_LUT294H;
  volatile uint32_t GFXMMU_LUT295L;
  volatile uint32_t GFXMMU_LUT295H;
  volatile uint32_t GFXMMU_LUT296L;
  volatile uint32_t GFXMMU_LUT296H;
  volatile uint32_t GFXMMU_LUT297L;
  volatile uint32_t GFXMMU_LUT297H;
  volatile uint32_t GFXMMU_LUT298L;
  volatile uint32_t GFXMMU_LUT298H;
  volatile uint32_t GFXMMU_LUT299L;
  volatile uint32_t GFXMMU_LUT299H;
  volatile uint32_t GFXMMU_LUT300L;
  volatile uint32_t GFXMMU_LUT300H;
  volatile uint32_t GFXMMU_LUT301L;
  volatile uint32_t GFXMMU_LUT301H;
  volatile uint32_t GFXMMU_LUT302L;
  volatile uint32_t GFXMMU_LUT302H;
  volatile uint32_t GFXMMU_LUT303L;
  volatile uint32_t GFXMMU_LUT303H;
  volatile uint32_t GFXMMU_LUT304L;
  volatile uint32_t GFXMMU_LUT304H;
  volatile uint32_t GFXMMU_LUT305L;
  volatile uint32_t GFXMMU_LUT305H;
  volatile uint32_t GFXMMU_LUT306L;
  volatile uint32_t GFXMMU_LUT306H;
  volatile uint32_t GFXMMU_LUT307L;
  volatile uint32_t GFXMMU_LUT307H;
  volatile uint32_t GFXMMU_LUT308L;
  volatile uint32_t GFXMMU_LUT308H;
  volatile uint32_t GFXMMU_LUT309L;
  volatile uint32_t GFXMMU_LUT309H;
  volatile uint32_t GFXMMU_LUT310L;
  volatile uint32_t GFXMMU_LUT310H;
  volatile uint32_t GFXMMU_LUT311L;
  volatile uint32_t GFXMMU_LUT311H;
  volatile uint32_t GFXMMU_LUT312L;
  volatile uint32_t GFXMMU_LUT312H;
  volatile uint32_t GFXMMU_LUT313L;
  volatile uint32_t GFXMMU_LUT313H;
  volatile uint32_t GFXMMU_LUT314L;
  volatile uint32_t GFXMMU_LUT314H;
  volatile uint32_t GFXMMU_LUT315L;
  volatile uint32_t GFXMMU_LUT315H;
  volatile uint32_t GFXMMU_LUT316L;
  volatile uint32_t GFXMMU_LUT316H;
  volatile uint32_t GFXMMU_LUT317L;
  volatile uint32_t GFXMMU_LUT317H;
  volatile uint32_t GFXMMU_LUT318L;
  volatile uint32_t GFXMMU_LUT318H;
  volatile uint32_t GFXMMU_LUT319L;
  volatile uint32_t GFXMMU_LUT319H;
  volatile uint32_t GFXMMU_LUT320L;
  volatile uint32_t GFXMMU_LUT320H;
  volatile uint32_t GFXMMU_LUT321L;
  volatile uint32_t GFXMMU_LUT321H;
  volatile uint32_t GFXMMU_LUT322L;
  volatile uint32_t GFXMMU_LUT322H;
  volatile uint32_t GFXMMU_LUT323L;
  volatile uint32_t GFXMMU_LUT323H;
  volatile uint32_t GFXMMU_LUT324L;
  volatile uint32_t GFXMMU_LUT324H;
  volatile uint32_t GFXMMU_LUT325L;
  volatile uint32_t GFXMMU_LUT325H;
  volatile uint32_t GFXMMU_LUT326L;
  volatile uint32_t GFXMMU_LUT326H;
  volatile uint32_t GFXMMU_LUT327L;
  volatile uint32_t GFXMMU_LUT327H;
  volatile uint32_t GFXMMU_LUT328L;
  volatile uint32_t GFXMMU_LUT328H;
  volatile uint32_t GFXMMU_LUT329L;
  volatile uint32_t GFXMMU_LUT329H;
  volatile uint32_t GFXMMU_LUT330L;
  volatile uint32_t GFXMMU_LUT330H;
  volatile uint32_t GFXMMU_LUT331L;
  volatile uint32_t GFXMMU_LUT331H;
  volatile uint32_t GFXMMU_LUT332L;
  volatile uint32_t GFXMMU_LUT332H;
  volatile uint32_t GFXMMU_LUT333L;
  volatile uint32_t GFXMMU_LUT333H;
  volatile uint32_t GFXMMU_LUT334L;
  volatile uint32_t GFXMMU_LUT334H;
  volatile uint32_t GFXMMU_LUT335L;
  volatile uint32_t GFXMMU_LUT335H;
  volatile uint32_t GFXMMU_LUT336L;
  volatile uint32_t GFXMMU_LUT336H;
  volatile uint32_t GFXMMU_LUT337L;
  volatile uint32_t GFXMMU_LUT337H;
  volatile uint32_t GFXMMU_LUT338L;
  volatile uint32_t GFXMMU_LUT338H;
  volatile uint32_t GFXMMU_LUT339L;
  volatile uint32_t GFXMMU_LUT339H;
  volatile uint32_t GFXMMU_LUT340L;
  volatile uint32_t GFXMMU_LUT340H;
  volatile uint32_t GFXMMU_LUT341L;
  volatile uint32_t GFXMMU_LUT341H;
  volatile uint32_t GFXMMU_LUT342L;
  volatile uint32_t GFXMMU_LUT342H;
  volatile uint32_t GFXMMU_LUT343L;
  volatile uint32_t GFXMMU_LUT343H;
  volatile uint32_t GFXMMU_LUT344L;
  volatile uint32_t GFXMMU_LUT344H;
  volatile uint32_t GFXMMU_LUT345L;
  volatile uint32_t GFXMMU_LUT345H;
  volatile uint32_t GFXMMU_LUT346L;
  volatile uint32_t GFXMMU_LUT346H;
  volatile uint32_t GFXMMU_LUT347L;
  volatile uint32_t GFXMMU_LUT347H;
  volatile uint32_t GFXMMU_LUT348L;
  volatile uint32_t GFXMMU_LUT348H;
  volatile uint32_t GFXMMU_LUT349L;
  volatile uint32_t GFXMMU_LUT349H;
  volatile uint32_t GFXMMU_LUT350L;
  volatile uint32_t GFXMMU_LUT350H;
  volatile uint32_t GFXMMU_LUT351L;
  volatile uint32_t GFXMMU_LUT351H;
  volatile uint32_t GFXMMU_LUT352L;
  volatile uint32_t GFXMMU_LUT352H;
  volatile uint32_t GFXMMU_LUT353L;
  volatile uint32_t GFXMMU_LUT353H;
  volatile uint32_t GFXMMU_LUT354L;
  volatile uint32_t GFXMMU_LUT354H;
  volatile uint32_t GFXMMU_LUT355L;
  volatile uint32_t GFXMMU_LUT355H;
  volatile uint32_t GFXMMU_LUT356L;
  volatile uint32_t GFXMMU_LUT356H;
  volatile uint32_t GFXMMU_LUT357L;
  volatile uint32_t GFXMMU_LUT357H;
  volatile uint32_t GFXMMU_LUT358L;
  volatile uint32_t GFXMMU_LUT358H;
  volatile uint32_t GFXMMU_LUT359L;
  volatile uint32_t GFXMMU_LUT359H;
  volatile uint32_t GFXMMU_LUT360L;
  volatile uint32_t GFXMMU_LUT360H;
  volatile uint32_t GFXMMU_LUT361L;
  volatile uint32_t GFXMMU_LUT361H;
  volatile uint32_t GFXMMU_LUT362L;
  volatile uint32_t GFXMMU_LUT362H;
  volatile uint32_t GFXMMU_LUT363L;
  volatile uint32_t GFXMMU_LUT363H;
  volatile uint32_t GFXMMU_LUT364L;
  volatile uint32_t GFXMMU_LUT364H;
  volatile uint32_t GFXMMU_LUT365L;
  volatile uint32_t GFXMMU_LUT365H;
  volatile uint32_t GFXMMU_LUT366L;
  volatile uint32_t GFXMMU_LUT366H;
  volatile uint32_t GFXMMU_LUT367L;
  volatile uint32_t GFXMMU_LUT367H;
  volatile uint32_t GFXMMU_LUT368L;
  volatile uint32_t GFXMMU_LUT368H;
  volatile uint32_t GFXMMU_LUT369L;
  volatile uint32_t GFXMMU_LUT369H;
  volatile uint32_t GFXMMU_LUT370L;
  volatile uint32_t GFXMMU_LUT370H;
  volatile uint32_t GFXMMU_LUT371L;
  volatile uint32_t GFXMMU_LUT371H;
  volatile uint32_t GFXMMU_LUT372L;
  volatile uint32_t GFXMMU_LUT372H;
  volatile uint32_t GFXMMU_LUT373L;
  volatile uint32_t GFXMMU_LUT373H;
  volatile uint32_t GFXMMU_LUT374L;
  volatile uint32_t GFXMMU_LUT374H;
  volatile uint32_t GFXMMU_LUT375L;
  volatile uint32_t GFXMMU_LUT375H;
  volatile uint32_t GFXMMU_LUT376L;
  volatile uint32_t GFXMMU_LUT376H;
  volatile uint32_t GFXMMU_LUT377L;
  volatile uint32_t GFXMMU_LUT377H;
  volatile uint32_t GFXMMU_LUT378L;
  volatile uint32_t GFXMMU_LUT378H;
  volatile uint32_t GFXMMU_LUT379L;
  volatile uint32_t GFXMMU_LUT379H;
  volatile uint32_t GFXMMU_LUT380L;
  volatile uint32_t GFXMMU_LUT380H;
  volatile uint32_t GFXMMU_LUT381L;
  volatile uint32_t GFXMMU_LUT381H;
  volatile uint32_t GFXMMU_LUT382L;
  volatile uint32_t GFXMMU_LUT382H;
  volatile uint32_t GFXMMU_LUT383L;
  volatile uint32_t GFXMMU_LUT383H;
  volatile uint32_t GFXMMU_LUT384L;
  volatile uint32_t GFXMMU_LUT384H;
  volatile uint32_t GFXMMU_LUT385L;
  volatile uint32_t GFXMMU_LUT385H;
  volatile uint32_t GFXMMU_LUT386L;
  volatile uint32_t GFXMMU_LUT386H;
  volatile uint32_t GFXMMU_LUT387L;
  volatile uint32_t GFXMMU_LUT387H;
  volatile uint32_t GFXMMU_LUT388L;
  volatile uint32_t GFXMMU_LUT388H;
  volatile uint32_t GFXMMU_LUT389L;
  volatile uint32_t GFXMMU_LUT389H;
  volatile uint32_t GFXMMU_LUT390L;
  volatile uint32_t GFXMMU_LUT390H;
  volatile uint32_t GFXMMU_LUT391L;
  volatile uint32_t GFXMMU_LUT391H;
  volatile uint32_t GFXMMU_LUT392L;
  volatile uint32_t GFXMMU_LUT392H;
  volatile uint32_t GFXMMU_LUT393L;
  volatile uint32_t GFXMMU_LUT393H;
  volatile uint32_t GFXMMU_LUT394L;
  volatile uint32_t GFXMMU_LUT394H;
  volatile uint32_t GFXMMU_LUT395L;
  volatile uint32_t GFXMMU_LUT395H;
  volatile uint32_t GFXMMU_LUT396L;
  volatile uint32_t GFXMMU_LUT396H;
  volatile uint32_t GFXMMU_LUT397L;
  volatile uint32_t GFXMMU_LUT397H;
  volatile uint32_t GFXMMU_LUT398L;
  volatile uint32_t GFXMMU_LUT398H;
  volatile uint32_t GFXMMU_LUT399L;
  volatile uint32_t GFXMMU_LUT399H;
  volatile uint32_t GFXMMU_LUT400L;
  volatile uint32_t GFXMMU_LUT400H;
  volatile uint32_t GFXMMU_LUT401L;
  volatile uint32_t GFXMMU_LUT401H;
  volatile uint32_t GFXMMU_LUT402L;
  volatile uint32_t GFXMMU_LUT402H;
  volatile uint32_t GFXMMU_LUT403L;
  volatile uint32_t GFXMMU_LUT403H;
  volatile uint32_t GFXMMU_LUT404L;
  volatile uint32_t GFXMMU_LUT404H;
  volatile uint32_t GFXMMU_LUT405L;
  volatile uint32_t GFXMMU_LUT405H;
  volatile uint32_t GFXMMU_LUT406L;
  volatile uint32_t GFXMMU_LUT406H;
  volatile uint32_t GFXMMU_LUT407L;
  volatile uint32_t GFXMMU_LUT407H;
  volatile uint32_t GFXMMU_LUT408L;
  volatile uint32_t GFXMMU_LUT408H;
  volatile uint32_t GFXMMU_LUT409L;
  volatile uint32_t GFXMMU_LUT409H;
  volatile uint32_t GFXMMU_LUT410L;
  volatile uint32_t GFXMMU_LUT410H;
  volatile uint32_t GFXMMU_LUT411L;
  volatile uint32_t GFXMMU_LUT411H;
  volatile uint32_t GFXMMU_LUT412L;
  volatile uint32_t GFXMMU_LUT412H;
  volatile uint32_t GFXMMU_LUT413L;
  volatile uint32_t GFXMMU_LUT413H;
  volatile uint32_t GFXMMU_LUT414L;
  volatile uint32_t GFXMMU_LUT414H;
  volatile uint32_t GFXMMU_LUT415L;
  volatile uint32_t GFXMMU_LUT415H;
  volatile uint32_t GFXMMU_LUT416L;
  volatile uint32_t GFXMMU_LUT416H;
  volatile uint32_t GFXMMU_LUT417L;
  volatile uint32_t GFXMMU_LUT417H;
  volatile uint32_t GFXMMU_LUT418L;
  volatile uint32_t GFXMMU_LUT418H;
  volatile uint32_t GFXMMU_LUT419L;
  volatile uint32_t GFXMMU_LUT419H;
  volatile uint32_t GFXMMU_LUT420L;
  volatile uint32_t GFXMMU_LUT420H;
  volatile uint32_t GFXMMU_LUT421L;
  volatile uint32_t GFXMMU_LUT421H;
  volatile uint32_t GFXMMU_LUT422L;
  volatile uint32_t GFXMMU_LUT422H;
  volatile uint32_t GFXMMU_LUT423L;
  volatile uint32_t GFXMMU_LUT423H;
  volatile uint32_t GFXMMU_LUT424L;
  volatile uint32_t GFXMMU_LUT424H;
  volatile uint32_t GFXMMU_LUT425L;
  volatile uint32_t GFXMMU_LUT425H;
  volatile uint32_t GFXMMU_LUT426L;
  volatile uint32_t GFXMMU_LUT426H;
  volatile uint32_t GFXMMU_LUT427L;
  volatile uint32_t GFXMMU_LUT427H;
  volatile uint32_t GFXMMU_LUT428L;
  volatile uint32_t GFXMMU_LUT428H;
  volatile uint32_t GFXMMU_LUT429L;
  volatile uint32_t GFXMMU_LUT429H;
  volatile uint32_t GFXMMU_LUT430L;
  volatile uint32_t GFXMMU_LUT430H;
  volatile uint32_t GFXMMU_LUT431L;
  volatile uint32_t GFXMMU_LUT431H;
  volatile uint32_t GFXMMU_LUT432L;
  volatile uint32_t GFXMMU_LUT432H;
  volatile uint32_t GFXMMU_LUT433L;
  volatile uint32_t GFXMMU_LUT433H;
  volatile uint32_t GFXMMU_LUT434L;
  volatile uint32_t GFXMMU_LUT434H;
  volatile uint32_t GFXMMU_LUT435L;
  volatile uint32_t GFXMMU_LUT435H;
  volatile uint32_t GFXMMU_LUT436L;
  volatile uint32_t GFXMMU_LUT436H;
  volatile uint32_t GFXMMU_LUT437L;
  volatile uint32_t GFXMMU_LUT437H;
  volatile uint32_t GFXMMU_LUT438L;
  volatile uint32_t GFXMMU_LUT438H;
  volatile uint32_t GFXMMU_LUT439L;
  volatile uint32_t GFXMMU_LUT439H;
  volatile uint32_t GFXMMU_LUT440L;
  volatile uint32_t GFXMMU_LUT440H;
  volatile uint32_t GFXMMU_LUT441L;
  volatile uint32_t GFXMMU_LUT441H;
  volatile uint32_t GFXMMU_LUT442L;
  volatile uint32_t GFXMMU_LUT442H;
  volatile uint32_t GFXMMU_LUT443L;
  volatile uint32_t GFXMMU_LUT443H;
  volatile uint32_t GFXMMU_LUT444L;
  volatile uint32_t GFXMMU_LUT444H;
  volatile uint32_t GFXMMU_LUT445L;
  volatile uint32_t GFXMMU_LUT445H;
  volatile uint32_t GFXMMU_LUT446L;
  volatile uint32_t GFXMMU_LUT446H;
  volatile uint32_t GFXMMU_LUT447L;
  volatile uint32_t GFXMMU_LUT447H;
  volatile uint32_t GFXMMU_LUT448L;
  volatile uint32_t GFXMMU_LUT448H;
  volatile uint32_t GFXMMU_LUT449L;
  volatile uint32_t GFXMMU_LUT449H;
  volatile uint32_t GFXMMU_LUT450L;
  volatile uint32_t GFXMMU_LUT450H;
  volatile uint32_t GFXMMU_LUT451L;
  volatile uint32_t GFXMMU_LUT451H;
  volatile uint32_t GFXMMU_LUT452L;
  volatile uint32_t GFXMMU_LUT452H;
  volatile uint32_t GFXMMU_LUT453L;
  volatile uint32_t GFXMMU_LUT453H;
  volatile uint32_t GFXMMU_LUT454L;
  volatile uint32_t GFXMMU_LUT454H;
  volatile uint32_t GFXMMU_LUT455L;
  volatile uint32_t GFXMMU_LUT455H;
  volatile uint32_t GFXMMU_LUT456L;
  volatile uint32_t GFXMMU_LUT456H;
  volatile uint32_t GFXMMU_LUT457L;
  volatile uint32_t GFXMMU_LUT457H;
  volatile uint32_t GFXMMU_LUT458L;
  volatile uint32_t GFXMMU_LUT458H;
  volatile uint32_t GFXMMU_LUT459L;
  volatile uint32_t GFXMMU_LUT459H;
  volatile uint32_t GFXMMU_LUT460L;
  volatile uint32_t GFXMMU_LUT460H;
  volatile uint32_t GFXMMU_LUT461L;
  volatile uint32_t GFXMMU_LUT461H;
  volatile uint32_t GFXMMU_LUT462L;
  volatile uint32_t GFXMMU_LUT462H;
  volatile uint32_t GFXMMU_LUT463L;
  volatile uint32_t GFXMMU_LUT463H;
  volatile uint32_t GFXMMU_LUT464L;
  volatile uint32_t GFXMMU_LUT464H;
  volatile uint32_t GFXMMU_LUT465L;
  volatile uint32_t GFXMMU_LUT465H;
  volatile uint32_t GFXMMU_LUT466L;
  volatile uint32_t GFXMMU_LUT466H;
  volatile uint32_t GFXMMU_LUT467L;
  volatile uint32_t GFXMMU_LUT467H;
  volatile uint32_t GFXMMU_LUT468L;
  volatile uint32_t GFXMMU_LUT468H;
  volatile uint32_t GFXMMU_LUT469L;
  volatile uint32_t GFXMMU_LUT469H;
  volatile uint32_t GFXMMU_LUT470L;
  volatile uint32_t GFXMMU_LUT470H;
  volatile uint32_t GFXMMU_LUT471L;
  volatile uint32_t GFXMMU_LUT471H;
  volatile uint32_t GFXMMU_LUT472L;
  volatile uint32_t GFXMMU_LUT472H;
  volatile uint32_t GFXMMU_LUT473L;
  volatile uint32_t GFXMMU_LUT473H;
  volatile uint32_t GFXMMU_LUT474L;
  volatile uint32_t GFXMMU_LUT474H;
  volatile uint32_t GFXMMU_LUT475L;
  volatile uint32_t GFXMMU_LUT475H;
  volatile uint32_t GFXMMU_LUT476L;
  volatile uint32_t GFXMMU_LUT476H;
  volatile uint32_t GFXMMU_LUT477L;
  volatile uint32_t GFXMMU_LUT477H;
  volatile uint32_t GFXMMU_LUT478L;
  volatile uint32_t GFXMMU_LUT478H;
  volatile uint32_t GFXMMU_LUT479L;
  volatile uint32_t GFXMMU_LUT479H;
  volatile uint32_t GFXMMU_LUT480L;
  volatile uint32_t GFXMMU_LUT480H;
  volatile uint32_t GFXMMU_LUT481L;
  volatile uint32_t GFXMMU_LUT481H;
  volatile uint32_t GFXMMU_LUT482L;
  volatile uint32_t GFXMMU_LUT482H;
  volatile uint32_t GFXMMU_LUT483L;
  volatile uint32_t GFXMMU_LUT483H;
  volatile uint32_t GFXMMU_LUT484L;
  volatile uint32_t GFXMMU_LUT484H;
  volatile uint32_t GFXMMU_LUT485L;
  volatile uint32_t GFXMMU_LUT485H;
  volatile uint32_t GFXMMU_LUT486L;
  volatile uint32_t GFXMMU_LUT486H;
  volatile uint32_t GFXMMU_LUT487L;
  volatile uint32_t GFXMMU_LUT487H;
  volatile uint32_t GFXMMU_LUT488L;
  volatile uint32_t GFXMMU_LUT488H;
  volatile uint32_t GFXMMU_LUT489L;
  volatile uint32_t GFXMMU_LUT489H;
  volatile uint32_t GFXMMU_LUT490L;
  volatile uint32_t GFXMMU_LUT490H;
  volatile uint32_t GFXMMU_LUT491L;
  volatile uint32_t GFXMMU_LUT491H;
  volatile uint32_t GFXMMU_LUT492L;
  volatile uint32_t GFXMMU_LUT492H;
  volatile uint32_t GFXMMU_LUT493L;
  volatile uint32_t GFXMMU_LUT493H;
  volatile uint32_t GFXMMU_LUT494L;
  volatile uint32_t GFXMMU_LUT494H;
  volatile uint32_t GFXMMU_LUT495L;
  volatile uint32_t GFXMMU_LUT495H;
  volatile uint32_t GFXMMU_LUT496L;
  volatile uint32_t GFXMMU_LUT496H;
  volatile uint32_t GFXMMU_LUT497L;
  volatile uint32_t GFXMMU_LUT497H;
  volatile uint32_t GFXMMU_LUT498L;
  volatile uint32_t GFXMMU_LUT498H;
  volatile uint32_t GFXMMU_LUT499L;
  volatile uint32_t GFXMMU_LUT499H;
  volatile uint32_t GFXMMU_LUT500L;
  volatile uint32_t GFXMMU_LUT500H;
  volatile uint32_t GFXMMU_LUT501L;
  volatile uint32_t GFXMMU_LUT501H;
  volatile uint32_t GFXMMU_LUT502L;
  volatile uint32_t GFXMMU_LUT502H;
  volatile uint32_t GFXMMU_LUT503L;
  volatile uint32_t GFXMMU_LUT503H;
  volatile uint32_t GFXMMU_LUT504L;
  volatile uint32_t GFXMMU_LUT504H;
  volatile uint32_t GFXMMU_LUT505L;
  volatile uint32_t GFXMMU_LUT505H;
  volatile uint32_t GFXMMU_LUT506L;
  volatile uint32_t GFXMMU_LUT506H;
  volatile uint32_t GFXMMU_LUT507L;
  volatile uint32_t GFXMMU_LUT507H;
  volatile uint32_t GFXMMU_LUT508L;
  volatile uint32_t GFXMMU_LUT508H;
  volatile uint32_t GFXMMU_LUT509L;
  volatile uint32_t GFXMMU_LUT509H;
  volatile uint32_t GFXMMU_LUT510L;
  volatile uint32_t GFXMMU_LUT510H;
  volatile uint32_t GFXMMU_LUT511L;
  volatile uint32_t GFXMMU_LUT511H;
  volatile uint32_t GFXMMU_LUT512L;
  volatile uint32_t GFXMMU_LUT512H;
  volatile uint32_t GFXMMU_LUT513L;
  volatile uint32_t GFXMMU_LUT513H;
  volatile uint32_t GFXMMU_LUT514L;
  volatile uint32_t GFXMMU_LUT514H;
  volatile uint32_t GFXMMU_LUT515L;
  volatile uint32_t GFXMMU_LUT515H;
  volatile uint32_t GFXMMU_LUT516L;
  volatile uint32_t GFXMMU_LUT516H;
  volatile uint32_t GFXMMU_LUT517L;
  volatile uint32_t GFXMMU_LUT517H;
  volatile uint32_t GFXMMU_LUT518L;
  volatile uint32_t GFXMMU_LUT518H;
  volatile uint32_t GFXMMU_LUT519L;
  volatile uint32_t GFXMMU_LUT519H;
  volatile uint32_t GFXMMU_LUT520L;
  volatile uint32_t GFXMMU_LUT520H;
  volatile uint32_t GFXMMU_LUT521L;
  volatile uint32_t GFXMMU_LUT521H;
  volatile uint32_t GFXMMU_LUT522L;
  volatile uint32_t GFXMMU_LUT522H;
  volatile uint32_t GFXMMU_LUT523L;
  volatile uint32_t GFXMMU_LUT523H;
  volatile uint32_t GFXMMU_LUT524L;
  volatile uint32_t GFXMMU_LUT524H;
  volatile uint32_t GFXMMU_LUT525L;
  volatile uint32_t GFXMMU_LUT525H;
  volatile uint32_t GFXMMU_LUT526L;
  volatile uint32_t GFXMMU_LUT526H;
  volatile uint32_t GFXMMU_LUT527L;
  volatile uint32_t GFXMMU_LUT527H;
  volatile uint32_t GFXMMU_LUT528L;
  volatile uint32_t GFXMMU_LUT528H;
  volatile uint32_t GFXMMU_LUT529L;
  volatile uint32_t GFXMMU_LUT529H;
  volatile uint32_t GFXMMU_LUT530L;
  volatile uint32_t GFXMMU_LUT530H;
  volatile uint32_t GFXMMU_LUT531L;
  volatile uint32_t GFXMMU_LUT531H;
  volatile uint32_t GFXMMU_LUT532L;
  volatile uint32_t GFXMMU_LUT532H;
  volatile uint32_t GFXMMU_LUT533L;
  volatile uint32_t GFXMMU_LUT533H;
  volatile uint32_t GFXMMU_LUT534L;
  volatile uint32_t GFXMMU_LUT534H;
  volatile uint32_t GFXMMU_LUT535L;
  volatile uint32_t GFXMMU_LUT535H;
  volatile uint32_t GFXMMU_LUT536L;
  volatile uint32_t GFXMMU_LUT536H;
  volatile uint32_t GFXMMU_LUT537L;
  volatile uint32_t GFXMMU_LUT537H;
  volatile uint32_t GFXMMU_LUT538L;
  volatile uint32_t GFXMMU_LUT538H;
  volatile uint32_t GFXMMU_LUT539L;
  volatile uint32_t GFXMMU_LUT539H;
  volatile uint32_t GFXMMU_LUT540L;
  volatile uint32_t GFXMMU_LUT540H;
  volatile uint32_t GFXMMU_LUT541L;
  volatile uint32_t GFXMMU_LUT541H;
  volatile uint32_t GFXMMU_LUT542L;
  volatile uint32_t GFXMMU_LUT542H;
  volatile uint32_t GFXMMU_LUT543L;
  volatile uint32_t GFXMMU_LUT543H;
  volatile uint32_t GFXMMU_LUT544L;
  volatile uint32_t GFXMMU_LUT544H;
  volatile uint32_t GFXMMU_LUT545L;
  volatile uint32_t GFXMMU_LUT545H;
  volatile uint32_t GFXMMU_LUT546L;
  volatile uint32_t GFXMMU_LUT546H;
  volatile uint32_t GFXMMU_LUT547L;
  volatile uint32_t GFXMMU_LUT547H;
  volatile uint32_t GFXMMU_LUT548L;
  volatile uint32_t GFXMMU_LUT548H;
  volatile uint32_t GFXMMU_LUT549L;
  volatile uint32_t GFXMMU_LUT549H;
  volatile uint32_t GFXMMU_LUT550L;
  volatile uint32_t GFXMMU_LUT550H;
  volatile uint32_t GFXMMU_LUT551L;
  volatile uint32_t GFXMMU_LUT551H;
  volatile uint32_t GFXMMU_LUT552L;
  volatile uint32_t GFXMMU_LUT552H;
  volatile uint32_t GFXMMU_LUT553L;
  volatile uint32_t GFXMMU_LUT553H;
  volatile uint32_t GFXMMU_LUT554L;
  volatile uint32_t GFXMMU_LUT554H;
  volatile uint32_t GFXMMU_LUT555L;
  volatile uint32_t GFXMMU_LUT555H;
  volatile uint32_t GFXMMU_LUT556L;
  volatile uint32_t GFXMMU_LUT556H;
  volatile uint32_t GFXMMU_LUT557L;
  volatile uint32_t GFXMMU_LUT557H;
  volatile uint32_t GFXMMU_LUT558L;
  volatile uint32_t GFXMMU_LUT558H;
  volatile uint32_t GFXMMU_LUT559L;
  volatile uint32_t GFXMMU_LUT559H;
  volatile uint32_t GFXMMU_LUT560L;
  volatile uint32_t GFXMMU_LUT560H;
  volatile uint32_t GFXMMU_LUT561L;
  volatile uint32_t GFXMMU_LUT561H;
  volatile uint32_t GFXMMU_LUT562L;
  volatile uint32_t GFXMMU_LUT562H;
  volatile uint32_t GFXMMU_LUT563L;
  volatile uint32_t GFXMMU_LUT563H;
  volatile uint32_t GFXMMU_LUT564L;
  volatile uint32_t GFXMMU_LUT564H;
  volatile uint32_t GFXMMU_LUT565L;
  volatile uint32_t GFXMMU_LUT565H;
  volatile uint32_t GFXMMU_LUT566L;
  volatile uint32_t GFXMMU_LUT566H;
  volatile uint32_t GFXMMU_LUT567L;
  volatile uint32_t GFXMMU_LUT567H;
  volatile uint32_t GFXMMU_LUT568L;
  volatile uint32_t GFXMMU_LUT568H;
  volatile uint32_t GFXMMU_LUT569L;
  volatile uint32_t GFXMMU_LUT569H;
  volatile uint32_t GFXMMU_LUT570L;
  volatile uint32_t GFXMMU_LUT570H;
  volatile uint32_t GFXMMU_LUT571L;
  volatile uint32_t GFXMMU_LUT571H;
  volatile uint32_t GFXMMU_LUT572L;
  volatile uint32_t GFXMMU_LUT572H;
  volatile uint32_t GFXMMU_LUT573L;
  volatile uint32_t GFXMMU_LUT573H;
  volatile uint32_t GFXMMU_LUT574L;
  volatile uint32_t GFXMMU_LUT574H;
  volatile uint32_t GFXMMU_LUT575L;
  volatile uint32_t GFXMMU_LUT575H;
  volatile uint32_t GFXMMU_LUT576L;
  volatile uint32_t GFXMMU_LUT576H;
  volatile uint32_t GFXMMU_LUT577L;
  volatile uint32_t GFXMMU_LUT577H;
  volatile uint32_t GFXMMU_LUT578L;
  volatile uint32_t GFXMMU_LUT578H;
  volatile uint32_t GFXMMU_LUT579L;
  volatile uint32_t GFXMMU_LUT579H;
  volatile uint32_t GFXMMU_LUT580L;
  volatile uint32_t GFXMMU_LUT580H;
  volatile uint32_t GFXMMU_LUT581L;
  volatile uint32_t GFXMMU_LUT581H;
  volatile uint32_t GFXMMU_LUT582L;
  volatile uint32_t GFXMMU_LUT582H;
  volatile uint32_t GFXMMU_LUT583L;
  volatile uint32_t GFXMMU_LUT583H;
  volatile uint32_t GFXMMU_LUT584L;
  volatile uint32_t GFXMMU_LUT584H;
  volatile uint32_t GFXMMU_LUT585L;
  volatile uint32_t GFXMMU_LUT585H;
  volatile uint32_t GFXMMU_LUT586L;
  volatile uint32_t GFXMMU_LUT586H;
  volatile uint32_t GFXMMU_LUT587L;
  volatile uint32_t GFXMMU_LUT587H;
  volatile uint32_t GFXMMU_LUT588L;
  volatile uint32_t GFXMMU_LUT588H;
  volatile uint32_t GFXMMU_LUT589L;
  volatile uint32_t GFXMMU_LUT589H;
  volatile uint32_t GFXMMU_LUT590L;
  volatile uint32_t GFXMMU_LUT590H;
  volatile uint32_t GFXMMU_LUT591L;
  volatile uint32_t GFXMMU_LUT591H;
  volatile uint32_t GFXMMU_LUT592L;
  volatile uint32_t GFXMMU_LUT592H;
  volatile uint32_t GFXMMU_LUT593L;
  volatile uint32_t GFXMMU_LUT593H;
  volatile uint32_t GFXMMU_LUT594L;
  volatile uint32_t GFXMMU_LUT594H;
  volatile uint32_t GFXMMU_LUT595L;
  volatile uint32_t GFXMMU_LUT595H;
  volatile uint32_t GFXMMU_LUT596L;
  volatile uint32_t GFXMMU_LUT596H;
  volatile uint32_t GFXMMU_LUT597L;
  volatile uint32_t GFXMMU_LUT597H;
  volatile uint32_t GFXMMU_LUT598L;
  volatile uint32_t GFXMMU_LUT598H;
  volatile uint32_t GFXMMU_LUT599L;
  volatile uint32_t GFXMMU_LUT599H;
  volatile uint32_t GFXMMU_LUT600L;
  volatile uint32_t GFXMMU_LUT600H;
  volatile uint32_t GFXMMU_LUT601L;
  volatile uint32_t GFXMMU_LUT601H;
  volatile uint32_t GFXMMU_LUT602L;
  volatile uint32_t GFXMMU_LUT602H;
  volatile uint32_t GFXMMU_LUT603L;
  volatile uint32_t GFXMMU_LUT603H;
  volatile uint32_t GFXMMU_LUT604L;
  volatile uint32_t GFXMMU_LUT604H;
  volatile uint32_t GFXMMU_LUT605L;
  volatile uint32_t GFXMMU_LUT605H;
  volatile uint32_t GFXMMU_LUT606L;
  volatile uint32_t GFXMMU_LUT606H;
  volatile uint32_t GFXMMU_LUT607L;
  volatile uint32_t GFXMMU_LUT607H;
  volatile uint32_t GFXMMU_LUT608L;
  volatile uint32_t GFXMMU_LUT608H;
  volatile uint32_t GFXMMU_LUT609L;
  volatile uint32_t GFXMMU_LUT609H;
  volatile uint32_t GFXMMU_LUT610L;
  volatile uint32_t GFXMMU_LUT610H;
  volatile uint32_t GFXMMU_LUT611L;
  volatile uint32_t GFXMMU_LUT611H;
  volatile uint32_t GFXMMU_LUT612L;
  volatile uint32_t GFXMMU_LUT612H;
  volatile uint32_t GFXMMU_LUT613L;
  volatile uint32_t GFXMMU_LUT613H;
  volatile uint32_t GFXMMU_LUT614L;
  volatile uint32_t GFXMMU_LUT614H;
  volatile uint32_t GFXMMU_LUT615L;
  volatile uint32_t GFXMMU_LUT615H;
  volatile uint32_t GFXMMU_LUT616L;
  volatile uint32_t GFXMMU_LUT616H;
  volatile uint32_t GFXMMU_LUT617L;
  volatile uint32_t GFXMMU_LUT617H;
  volatile uint32_t GFXMMU_LUT618L;
  volatile uint32_t GFXMMU_LUT618H;
  volatile uint32_t GFXMMU_LUT619L;
  volatile uint32_t GFXMMU_LUT619H;
  volatile uint32_t GFXMMU_LUT620L;
  volatile uint32_t GFXMMU_LUT620H;
  volatile uint32_t GFXMMU_LUT621L;
  volatile uint32_t GFXMMU_LUT621H;
  volatile uint32_t GFXMMU_LUT622L;
  volatile uint32_t GFXMMU_LUT622H;
  volatile uint32_t GFXMMU_LUT623L;
  volatile uint32_t GFXMMU_LUT623H;
  volatile uint32_t GFXMMU_LUT624L;
  volatile uint32_t GFXMMU_LUT624H;
  volatile uint32_t GFXMMU_LUT625L;
  volatile uint32_t GFXMMU_LUT625H;
  volatile uint32_t GFXMMU_LUT626L;
  volatile uint32_t GFXMMU_LUT626H;
  volatile uint32_t GFXMMU_LUT627L;
  volatile uint32_t GFXMMU_LUT627H;
  volatile uint32_t GFXMMU_LUT628L;
  volatile uint32_t GFXMMU_LUT628H;
  volatile uint32_t GFXMMU_LUT629L;
  volatile uint32_t GFXMMU_LUT629H;
  volatile uint32_t GFXMMU_LUT630L;
  volatile uint32_t GFXMMU_LUT630H;
  volatile uint32_t GFXMMU_LUT631L;
  volatile uint32_t GFXMMU_LUT631H;
  volatile uint32_t GFXMMU_LUT632L;
  volatile uint32_t GFXMMU_LUT632H;
  volatile uint32_t GFXMMU_LUT633L;
  volatile uint32_t GFXMMU_LUT633H;
  volatile uint32_t GFXMMU_LUT634L;
  volatile uint32_t GFXMMU_LUT634H;
  volatile uint32_t GFXMMU_LUT635L;
  volatile uint32_t GFXMMU_LUT635H;
  volatile uint32_t GFXMMU_LUT636L;
  volatile uint32_t GFXMMU_LUT636H;
  volatile uint32_t GFXMMU_LUT637L;
  volatile uint32_t GFXMMU_LUT637H;
  volatile uint32_t GFXMMU_LUT638L;
  volatile uint32_t GFXMMU_LUT638H;
  volatile uint32_t GFXMMU_LUT639L;
  volatile uint32_t GFXMMU_LUT639H;
  volatile uint32_t GFXMMU_LUT640L;
  volatile uint32_t GFXMMU_LUT640H;
  volatile uint32_t GFXMMU_LUT641L;
  volatile uint32_t GFXMMU_LUT641H;
  volatile uint32_t GFXMMU_LUT642L;
  volatile uint32_t GFXMMU_LUT642H;
  volatile uint32_t GFXMMU_LUT643L;
  volatile uint32_t GFXMMU_LUT643H;
  volatile uint32_t GFXMMU_LUT644L;
  volatile uint32_t GFXMMU_LUT644H;
  volatile uint32_t GFXMMU_LUT645L;
  volatile uint32_t GFXMMU_LUT645H;
  volatile uint32_t GFXMMU_LUT646L;
  volatile uint32_t GFXMMU_LUT646H;
  volatile uint32_t GFXMMU_LUT647L;
  volatile uint32_t GFXMMU_LUT647H;
  volatile uint32_t GFXMMU_LUT648L;
  volatile uint32_t GFXMMU_LUT648H;
  volatile uint32_t GFXMMU_LUT649L;
  volatile uint32_t GFXMMU_LUT649H;
  volatile uint32_t GFXMMU_LUT650L;
  volatile uint32_t GFXMMU_LUT650H;
  volatile uint32_t GFXMMU_LUT651L;
  volatile uint32_t GFXMMU_LUT651H;
  volatile uint32_t GFXMMU_LUT652L;
  volatile uint32_t GFXMMU_LUT652H;
  volatile uint32_t GFXMMU_LUT653L;
  volatile uint32_t GFXMMU_LUT653H;
  volatile uint32_t GFXMMU_LUT654L;
  volatile uint32_t GFXMMU_LUT654H;
  volatile uint32_t GFXMMU_LUT655L;
  volatile uint32_t GFXMMU_LUT655H;
  volatile uint32_t GFXMMU_LUT656L;
  volatile uint32_t GFXMMU_LUT656H;
  volatile uint32_t GFXMMU_LUT657L;
  volatile uint32_t GFXMMU_LUT657H;
  volatile uint32_t GFXMMU_LUT658L;
  volatile uint32_t GFXMMU_LUT658H;
  volatile uint32_t GFXMMU_LUT659L;
  volatile uint32_t GFXMMU_LUT659H;
  volatile uint32_t GFXMMU_LUT660L;
  volatile uint32_t GFXMMU_LUT660H;
  volatile uint32_t GFXMMU_LUT661L;
  volatile uint32_t GFXMMU_LUT661H;
  volatile uint32_t GFXMMU_LUT662L;
  volatile uint32_t GFXMMU_LUT662H;
  volatile uint32_t GFXMMU_LUT663L;
  volatile uint32_t GFXMMU_LUT663H;
  volatile uint32_t GFXMMU_LUT664L;
  volatile uint32_t GFXMMU_LUT664H;
  volatile uint32_t GFXMMU_LUT665L;
  volatile uint32_t GFXMMU_LUT665H;
  volatile uint32_t GFXMMU_LUT666L;
  volatile uint32_t GFXMMU_LUT666H;
  volatile uint32_t GFXMMU_LUT667L;
  volatile uint32_t GFXMMU_LUT667H;
  volatile uint32_t GFXMMU_LUT668L;
  volatile uint32_t GFXMMU_LUT668H;
  volatile uint32_t GFXMMU_LUT669L;
  volatile uint32_t GFXMMU_LUT669H;
  volatile uint32_t GFXMMU_LUT670L;
  volatile uint32_t GFXMMU_LUT670H;
  volatile uint32_t GFXMMU_LUT671L;
  volatile uint32_t GFXMMU_LUT671H;
  volatile uint32_t GFXMMU_LUT672L;
  volatile uint32_t GFXMMU_LUT672H;
  volatile uint32_t GFXMMU_LUT673L;
  volatile uint32_t GFXMMU_LUT673H;
  volatile uint32_t GFXMMU_LUT674L;
  volatile uint32_t GFXMMU_LUT674H;
  volatile uint32_t GFXMMU_LUT675L;
  volatile uint32_t GFXMMU_LUT675H;
  volatile uint32_t GFXMMU_LUT676L;
  volatile uint32_t GFXMMU_LUT676H;
  volatile uint32_t GFXMMU_LUT677L;
  volatile uint32_t GFXMMU_LUT677H;
  volatile uint32_t GFXMMU_LUT678L;
  volatile uint32_t GFXMMU_LUT678H;
  volatile uint32_t GFXMMU_LUT679L;
  volatile uint32_t GFXMMU_LUT679H;
  volatile uint32_t GFXMMU_LUT680L;
  volatile uint32_t GFXMMU_LUT680H;
  volatile uint32_t GFXMMU_LUT681L;
  volatile uint32_t GFXMMU_LUT681H;
  volatile uint32_t GFXMMU_LUT682L;
  volatile uint32_t GFXMMU_LUT682H;
  volatile uint32_t GFXMMU_LUT683L;
  volatile uint32_t GFXMMU_LUT683H;
  volatile uint32_t GFXMMU_LUT684L;
  volatile uint32_t GFXMMU_LUT684H;
  volatile uint32_t GFXMMU_LUT685L;
  volatile uint32_t GFXMMU_LUT685H;
  volatile uint32_t GFXMMU_LUT686L;
  volatile uint32_t GFXMMU_LUT686H;
  volatile uint32_t GFXMMU_LUT687L;
  volatile uint32_t GFXMMU_LUT687H;
  volatile uint32_t GFXMMU_LUT688L;
  volatile uint32_t GFXMMU_LUT688H;
  volatile uint32_t GFXMMU_LUT689L;
  volatile uint32_t GFXMMU_LUT689H;
  volatile uint32_t GFXMMU_LUT690L;
  volatile uint32_t GFXMMU_LUT690H;
  volatile uint32_t GFXMMU_LUT691L;
  volatile uint32_t GFXMMU_LUT691H;
  volatile uint32_t GFXMMU_LUT692L;
  volatile uint32_t GFXMMU_LUT692H;
  volatile uint32_t GFXMMU_LUT693L;
  volatile uint32_t GFXMMU_LUT693H;
  volatile uint32_t GFXMMU_LUT694L;
  volatile uint32_t GFXMMU_LUT694H;
  volatile uint32_t GFXMMU_LUT695L;
  volatile uint32_t GFXMMU_LUT695H;
  volatile uint32_t GFXMMU_LUT696L;
  volatile uint32_t GFXMMU_LUT696H;
  volatile uint32_t GFXMMU_LUT697L;
  volatile uint32_t GFXMMU_LUT697H;
  volatile uint32_t GFXMMU_LUT698L;
  volatile uint32_t GFXMMU_LUT698H;
  volatile uint32_t GFXMMU_LUT699L;
  volatile uint32_t GFXMMU_LUT699H;
  volatile uint32_t GFXMMU_LUT700L;
  volatile uint32_t GFXMMU_LUT700H;
  volatile uint32_t GFXMMU_LUT701L;
  volatile uint32_t GFXMMU_LUT701H;
  volatile uint32_t GFXMMU_LUT702L;
  volatile uint32_t GFXMMU_LUT702H;
  volatile uint32_t GFXMMU_LUT703L;
  volatile uint32_t GFXMMU_LUT703H;
  volatile uint32_t GFXMMU_LUT704L;
  volatile uint32_t GFXMMU_LUT704H;
  volatile uint32_t GFXMMU_LUT705L;
  volatile uint32_t GFXMMU_LUT705H;
  volatile uint32_t GFXMMU_LUT706L;
  volatile uint32_t GFXMMU_LUT706H;
  volatile uint32_t GFXMMU_LUT707L;
  volatile uint32_t GFXMMU_LUT707H;
  volatile uint32_t GFXMMU_LUT708L;
  volatile uint32_t GFXMMU_LUT708H;
  volatile uint32_t GFXMMU_LUT709L;
  volatile uint32_t GFXMMU_LUT709H;
  volatile uint32_t GFXMMU_LUT710L;
  volatile uint32_t GFXMMU_LUT710H;
  volatile uint32_t GFXMMU_LUT711L;
  volatile uint32_t GFXMMU_LUT711H;
  volatile uint32_t GFXMMU_LUT712L;
  volatile uint32_t GFXMMU_LUT712H;
  volatile uint32_t GFXMMU_LUT713L;
  volatile uint32_t GFXMMU_LUT713H;
  volatile uint32_t GFXMMU_LUT714L;
  volatile uint32_t GFXMMU_LUT714H;
  volatile uint32_t GFXMMU_LUT715L;
  volatile uint32_t GFXMMU_LUT715H;
  volatile uint32_t GFXMMU_LUT716L;
  volatile uint32_t GFXMMU_LUT716H;
  volatile uint32_t GFXMMU_LUT717L;
  volatile uint32_t GFXMMU_LUT717H;
  volatile uint32_t GFXMMU_LUT718L;
  volatile uint32_t GFXMMU_LUT718H;
  volatile uint32_t GFXMMU_LUT719L;
  volatile uint32_t GFXMMU_LUT719H;
  volatile uint32_t GFXMMU_LUT720L;
  volatile uint32_t GFXMMU_LUT720H;
  volatile uint32_t GFXMMU_LUT721L;
  volatile uint32_t GFXMMU_LUT721H;
  volatile uint32_t GFXMMU_LUT722L;
  volatile uint32_t GFXMMU_LUT722H;
  volatile uint32_t GFXMMU_LUT723L;
  volatile uint32_t GFXMMU_LUT723H;
  volatile uint32_t GFXMMU_LUT724L;
  volatile uint32_t GFXMMU_LUT724H;
  volatile uint32_t GFXMMU_LUT725L;
  volatile uint32_t GFXMMU_LUT725H;
  volatile uint32_t GFXMMU_LUT726L;
  volatile uint32_t GFXMMU_LUT726H;
  volatile uint32_t GFXMMU_LUT727L;
  volatile uint32_t GFXMMU_LUT727H;
  volatile uint32_t GFXMMU_LUT728L;
  volatile uint32_t GFXMMU_LUT728H;
  volatile uint32_t GFXMMU_LUT729L;
  volatile uint32_t GFXMMU_LUT729H;
  volatile uint32_t GFXMMU_LUT730L;
  volatile uint32_t GFXMMU_LUT730H;
  volatile uint32_t GFXMMU_LUT731L;
  volatile uint32_t GFXMMU_LUT731H;
  volatile uint32_t GFXMMU_LUT732L;
  volatile uint32_t GFXMMU_LUT732H;
  volatile uint32_t GFXMMU_LUT733L;
  volatile uint32_t GFXMMU_LUT733H;
  volatile uint32_t GFXMMU_LUT734L;
  volatile uint32_t GFXMMU_LUT734H;
  volatile uint32_t GFXMMU_LUT735L;
  volatile uint32_t GFXMMU_LUT735H;
  volatile uint32_t GFXMMU_LUT736L;
  volatile uint32_t GFXMMU_LUT736H;
  volatile uint32_t GFXMMU_LUT737L;
  volatile uint32_t GFXMMU_LUT737H;
  volatile uint32_t GFXMMU_LUT738L;
  volatile uint32_t GFXMMU_LUT738H;
  volatile uint32_t GFXMMU_LUT739L;
  volatile uint32_t GFXMMU_LUT739H;
  volatile uint32_t GFXMMU_LUT740L;
  volatile uint32_t GFXMMU_LUT740H;
  volatile uint32_t GFXMMU_LUT741L;
  volatile uint32_t GFXMMU_LUT741H;
  volatile uint32_t GFXMMU_LUT742L;
  volatile uint32_t GFXMMU_LUT742H;
  volatile uint32_t GFXMMU_LUT743L;
  volatile uint32_t GFXMMU_LUT743H;
  volatile uint32_t GFXMMU_LUT744L;
  volatile uint32_t GFXMMU_LUT744H;
  volatile uint32_t GFXMMU_LUT745L;
  volatile uint32_t GFXMMU_LUT745H;
  volatile uint32_t GFXMMU_LUT746L;
  volatile uint32_t GFXMMU_LUT746H;
  volatile uint32_t GFXMMU_LUT747L;
  volatile uint32_t GFXMMU_LUT747H;
  volatile uint32_t GFXMMU_LUT748L;
  volatile uint32_t GFXMMU_LUT748H;
  volatile uint32_t GFXMMU_LUT749L;
  volatile uint32_t GFXMMU_LUT749H;
  volatile uint32_t GFXMMU_LUT750L;
  volatile uint32_t GFXMMU_LUT750H;
  volatile uint32_t GFXMMU_LUT751L;
  volatile uint32_t GFXMMU_LUT751H;
  volatile uint32_t GFXMMU_LUT752L;
  volatile uint32_t GFXMMU_LUT752H;
  volatile uint32_t GFXMMU_LUT753L;
  volatile uint32_t GFXMMU_LUT753H;
  volatile uint32_t GFXMMU_LUT754L;
  volatile uint32_t GFXMMU_LUT754H;
  volatile uint32_t GFXMMU_LUT755L;
  volatile uint32_t GFXMMU_LUT755H;
  volatile uint32_t GFXMMU_LUT756L;
  volatile uint32_t GFXMMU_LUT756H;
  volatile uint32_t GFXMMU_LUT757L;
  volatile uint32_t GFXMMU_LUT757H;
  volatile uint32_t GFXMMU_LUT758L;
  volatile uint32_t GFXMMU_LUT758H;
  volatile uint32_t GFXMMU_LUT759L;
  volatile uint32_t GFXMMU_LUT759H;
  volatile uint32_t GFXMMU_LUT760L;
  volatile uint32_t GFXMMU_LUT760H;
  volatile uint32_t GFXMMU_LUT761L;
  volatile uint32_t GFXMMU_LUT761H;
  volatile uint32_t GFXMMU_LUT762L;
  volatile uint32_t GFXMMU_LUT762H;
  volatile uint32_t GFXMMU_LUT763L;
  volatile uint32_t GFXMMU_LUT763H;
  volatile uint32_t GFXMMU_LUT764L;
  volatile uint32_t GFXMMU_LUT764H;
  volatile uint32_t GFXMMU_LUT765L;
  volatile uint32_t GFXMMU_LUT765H;
  volatile uint32_t GFXMMU_LUT766L;
  volatile uint32_t GFXMMU_LUT766H;
  volatile uint32_t GFXMMU_LUT767L;
  volatile uint32_t GFXMMU_LUT767H;
  volatile uint32_t GFXMMU_LUT768L;
  volatile uint32_t GFXMMU_LUT768H;
  volatile uint32_t GFXMMU_LUT769L;
  volatile uint32_t GFXMMU_LUT769H;
  volatile uint32_t GFXMMU_LUT770L;
  volatile uint32_t GFXMMU_LUT770H;
  volatile uint32_t GFXMMU_LUT771L;
  volatile uint32_t GFXMMU_LUT771H;
  volatile uint32_t GFXMMU_LUT772L;
  volatile uint32_t GFXMMU_LUT772H;
  volatile uint32_t GFXMMU_LUT773L;
  volatile uint32_t GFXMMU_LUT773H;
  volatile uint32_t GFXMMU_LUT774L;
  volatile uint32_t GFXMMU_LUT774H;
  volatile uint32_t GFXMMU_LUT775L;
  volatile uint32_t GFXMMU_LUT775H;
  volatile uint32_t GFXMMU_LUT776L;
  volatile uint32_t GFXMMU_LUT776H;
  volatile uint32_t GFXMMU_LUT777L;
  volatile uint32_t GFXMMU_LUT777H;
  volatile uint32_t GFXMMU_LUT778L;
  volatile uint32_t GFXMMU_LUT778H;
  volatile uint32_t GFXMMU_LUT779L;
  volatile uint32_t GFXMMU_LUT779H;
  volatile uint32_t GFXMMU_LUT780L;
  volatile uint32_t GFXMMU_LUT780H;
  volatile uint32_t GFXMMU_LUT781L;
  volatile uint32_t GFXMMU_LUT781H;
  volatile uint32_t GFXMMU_LUT782L;
  volatile uint32_t GFXMMU_LUT782H;
  volatile uint32_t GFXMMU_LUT783L;
  volatile uint32_t GFXMMU_LUT783H;
  volatile uint32_t GFXMMU_LUT784L;
  volatile uint32_t GFXMMU_LUT784H;
  volatile uint32_t GFXMMU_LUT785L;
  volatile uint32_t GFXMMU_LUT785H;
  volatile uint32_t GFXMMU_LUT786L;
  volatile uint32_t GFXMMU_LUT786H;
  volatile uint32_t GFXMMU_LUT787L;
  volatile uint32_t GFXMMU_LUT787H;
  volatile uint32_t GFXMMU_LUT788L;
  volatile uint32_t GFXMMU_LUT788H;
  volatile uint32_t GFXMMU_LUT789L;
  volatile uint32_t GFXMMU_LUT789H;
  volatile uint32_t GFXMMU_LUT790L;
  volatile uint32_t GFXMMU_LUT790H;
  volatile uint32_t GFXMMU_LUT791L;
  volatile uint32_t GFXMMU_LUT791H;
  volatile uint32_t GFXMMU_LUT792L;
  volatile uint32_t GFXMMU_LUT792H;
  volatile uint32_t GFXMMU_LUT793L;
  volatile uint32_t GFXMMU_LUT793H;
  volatile uint32_t GFXMMU_LUT794L;
  volatile uint32_t GFXMMU_LUT794H;
  volatile uint32_t GFXMMU_LUT795L;
  volatile uint32_t GFXMMU_LUT795H;
  volatile uint32_t GFXMMU_LUT796L;
  volatile uint32_t GFXMMU_LUT796H;
  volatile uint32_t GFXMMU_LUT797L;
  volatile uint32_t GFXMMU_LUT797H;
  volatile uint32_t GFXMMU_LUT798L;
  volatile uint32_t GFXMMU_LUT798H;
  volatile uint32_t GFXMMU_LUT799L;
  volatile uint32_t GFXMMU_LUT799H;
  volatile uint32_t GFXMMU_LUT800L;
  volatile uint32_t GFXMMU_LUT800H;
  volatile uint32_t GFXMMU_LUT801L;
  volatile uint32_t GFXMMU_LUT801H;
  volatile uint32_t GFXMMU_LUT802L;
  volatile uint32_t GFXMMU_LUT802H;
  volatile uint32_t GFXMMU_LUT803L;
  volatile uint32_t GFXMMU_LUT803H;
  volatile uint32_t GFXMMU_LUT804L;
  volatile uint32_t GFXMMU_LUT804H;
  volatile uint32_t GFXMMU_LUT805L;
  volatile uint32_t GFXMMU_LUT805H;
  volatile uint32_t GFXMMU_LUT806L;
  volatile uint32_t GFXMMU_LUT806H;
  volatile uint32_t GFXMMU_LUT807L;
  volatile uint32_t GFXMMU_LUT807H;
  volatile uint32_t GFXMMU_LUT808L;
  volatile uint32_t GFXMMU_LUT808H;
  volatile uint32_t GFXMMU_LUT809L;
  volatile uint32_t GFXMMU_LUT809H;
  volatile uint32_t GFXMMU_LUT810L;
  volatile uint32_t GFXMMU_LUT810H;
  volatile uint32_t GFXMMU_LUT811L;
  volatile uint32_t GFXMMU_LUT811H;
  volatile uint32_t GFXMMU_LUT812L;
  volatile uint32_t GFXMMU_LUT812H;
  volatile uint32_t GFXMMU_LUT813L;
  volatile uint32_t GFXMMU_LUT813H;
  volatile uint32_t GFXMMU_LUT814L;
  volatile uint32_t GFXMMU_LUT814H;
  volatile uint32_t GFXMMU_LUT815L;
  volatile uint32_t GFXMMU_LUT815H;
  volatile uint32_t GFXMMU_LUT816L;
  volatile uint32_t GFXMMU_LUT816H;
  volatile uint32_t GFXMMU_LUT817L;
  volatile uint32_t GFXMMU_LUT817H;
  volatile uint32_t GFXMMU_LUT818L;
  volatile uint32_t GFXMMU_LUT818H;
  volatile uint32_t GFXMMU_LUT819L;
  volatile uint32_t GFXMMU_LUT819H;
  volatile uint32_t GFXMMU_LUT820L;
  volatile uint32_t GFXMMU_LUT820H;
  volatile uint32_t GFXMMU_LUT821L;
  volatile uint32_t GFXMMU_LUT821H;
  volatile uint32_t GFXMMU_LUT822L;
  volatile uint32_t GFXMMU_LUT822H;
  volatile uint32_t GFXMMU_LUT823L;
  volatile uint32_t GFXMMU_LUT823H;
  volatile uint32_t GFXMMU_LUT824L;
  volatile uint32_t GFXMMU_LUT824H;
  volatile uint32_t GFXMMU_LUT825L;
  volatile uint32_t GFXMMU_LUT825H;
  volatile uint32_t GFXMMU_LUT826L;
  volatile uint32_t GFXMMU_LUT826H;
  volatile uint32_t GFXMMU_LUT827L;
  volatile uint32_t GFXMMU_LUT827H;
  volatile uint32_t GFXMMU_LUT828L;
  volatile uint32_t GFXMMU_LUT828H;
  volatile uint32_t GFXMMU_LUT829L;
  volatile uint32_t GFXMMU_LUT829H;
  volatile uint32_t GFXMMU_LUT830L;
  volatile uint32_t GFXMMU_LUT830H;
  volatile uint32_t GFXMMU_LUT831L;
  volatile uint32_t GFXMMU_LUT831H;
  volatile uint32_t GFXMMU_LUT832L;
  volatile uint32_t GFXMMU_LUT832H;
  volatile uint32_t GFXMMU_LUT833L;
  volatile uint32_t GFXMMU_LUT833H;
  volatile uint32_t GFXMMU_LUT834L;
  volatile uint32_t GFXMMU_LUT834H;
  volatile uint32_t GFXMMU_LUT835L;
  volatile uint32_t GFXMMU_LUT835H;
  volatile uint32_t GFXMMU_LUT836L;
  volatile uint32_t GFXMMU_LUT836H;
  volatile uint32_t GFXMMU_LUT837L;
  volatile uint32_t GFXMMU_LUT837H;
  volatile uint32_t GFXMMU_LUT838L;
  volatile uint32_t GFXMMU_LUT838H;
  volatile uint32_t GFXMMU_LUT839L;
  volatile uint32_t GFXMMU_LUT839H;
  volatile uint32_t GFXMMU_LUT840L;
  volatile uint32_t GFXMMU_LUT840H;
  volatile uint32_t GFXMMU_LUT841L;
  volatile uint32_t GFXMMU_LUT841H;
  volatile uint32_t GFXMMU_LUT842L;
  volatile uint32_t GFXMMU_LUT842H;
  volatile uint32_t GFXMMU_LUT843L;
  volatile uint32_t GFXMMU_LUT843H;
  volatile uint32_t GFXMMU_LUT844L;
  volatile uint32_t GFXMMU_LUT844H;
  volatile uint32_t GFXMMU_LUT845L;
  volatile uint32_t GFXMMU_LUT845H;
  volatile uint32_t GFXMMU_LUT846L;
  volatile uint32_t GFXMMU_LUT846H;
  volatile uint32_t GFXMMU_LUT847L;
  volatile uint32_t GFXMMU_LUT847H;
  volatile uint32_t GFXMMU_LUT848L;
  volatile uint32_t GFXMMU_LUT848H;
  volatile uint32_t GFXMMU_LUT849L;
  volatile uint32_t GFXMMU_LUT849H;
  volatile uint32_t GFXMMU_LUT850L;
  volatile uint32_t GFXMMU_LUT850H;
  volatile uint32_t GFXMMU_LUT851L;
  volatile uint32_t GFXMMU_LUT851H;
  volatile uint32_t GFXMMU_LUT852L;
  volatile uint32_t GFXMMU_LUT852H;
  volatile uint32_t GFXMMU_LUT853L;
  volatile uint32_t GFXMMU_LUT853H;
  volatile uint32_t GFXMMU_LUT854L;
  volatile uint32_t GFXMMU_LUT854H;
  volatile uint32_t GFXMMU_LUT855L;
  volatile uint32_t GFXMMU_LUT855H;
  volatile uint32_t GFXMMU_LUT856L;
  volatile uint32_t GFXMMU_LUT856H;
  volatile uint32_t GFXMMU_LUT857L;
  volatile uint32_t GFXMMU_LUT857H;
  volatile uint32_t GFXMMU_LUT858L;
  volatile uint32_t GFXMMU_LUT858H;
  volatile uint32_t GFXMMU_LUT859L;
  volatile uint32_t GFXMMU_LUT859H;
  volatile uint32_t GFXMMU_LUT860L;
  volatile uint32_t GFXMMU_LUT860H;
  volatile uint32_t GFXMMU_LUT861L;
  volatile uint32_t GFXMMU_LUT861H;
  volatile uint32_t GFXMMU_LUT862L;
  volatile uint32_t GFXMMU_LUT862H;
  volatile uint32_t GFXMMU_LUT863L;
  volatile uint32_t GFXMMU_LUT863H;
  volatile uint32_t GFXMMU_LUT864L;
  volatile uint32_t GFXMMU_LUT864H;
  volatile uint32_t GFXMMU_LUT865L;
  volatile uint32_t GFXMMU_LUT865H;
  volatile uint32_t GFXMMU_LUT866L;
  volatile uint32_t GFXMMU_LUT866H;
  volatile uint32_t GFXMMU_LUT867L;
  volatile uint32_t GFXMMU_LUT867H;
  volatile uint32_t GFXMMU_LUT868L;
  volatile uint32_t GFXMMU_LUT868H;
  volatile uint32_t GFXMMU_LUT869L;
  volatile uint32_t GFXMMU_LUT869H;
  volatile uint32_t GFXMMU_LUT870L;
  volatile uint32_t GFXMMU_LUT870H;
  volatile uint32_t GFXMMU_LUT871L;
  volatile uint32_t GFXMMU_LUT871H;
  volatile uint32_t GFXMMU_LUT872L;
  volatile uint32_t GFXMMU_LUT872H;
  volatile uint32_t GFXMMU_LUT873L;
  volatile uint32_t GFXMMU_LUT873H;
  volatile uint32_t GFXMMU_LUT874L;
  volatile uint32_t GFXMMU_LUT874H;
  volatile uint32_t GFXMMU_LUT875L;
  volatile uint32_t GFXMMU_LUT875H;
  volatile uint32_t GFXMMU_LUT876L;
  volatile uint32_t GFXMMU_LUT876H;
  volatile uint32_t GFXMMU_LUT877L;
  volatile uint32_t GFXMMU_LUT877H;
  volatile uint32_t GFXMMU_LUT878L;
  volatile uint32_t GFXMMU_LUT878H;
  volatile uint32_t GFXMMU_LUT879L;
  volatile uint32_t GFXMMU_LUT879H;
  volatile uint32_t GFXMMU_LUT880L;
  volatile uint32_t GFXMMU_LUT880H;
  volatile uint32_t GFXMMU_LUT881L;
  volatile uint32_t GFXMMU_LUT881H;
  volatile uint32_t GFXMMU_LUT882L;
  volatile uint32_t GFXMMU_LUT882H;
  volatile uint32_t GFXMMU_LUT883L;
  volatile uint32_t GFXMMU_LUT883H;
  volatile uint32_t GFXMMU_LUT884L;
  volatile uint32_t GFXMMU_LUT884H;
  volatile uint32_t GFXMMU_LUT885L;
  volatile uint32_t GFXMMU_LUT885H;
  volatile uint32_t GFXMMU_LUT886L;
  volatile uint32_t GFXMMU_LUT886H;
  volatile uint32_t GFXMMU_LUT887L;
  volatile uint32_t GFXMMU_LUT887H;
  volatile uint32_t GFXMMU_LUT888L;
  volatile uint32_t GFXMMU_LUT888H;
  volatile uint32_t GFXMMU_LUT889L;
  volatile uint32_t GFXMMU_LUT889H;
  volatile uint32_t GFXMMU_LUT890L;
  volatile uint32_t GFXMMU_LUT890H;
  volatile uint32_t GFXMMU_LUT891L;
  volatile uint32_t GFXMMU_LUT891H;
  volatile uint32_t GFXMMU_LUT892L;
  volatile uint32_t GFXMMU_LUT892H;
  volatile uint32_t GFXMMU_LUT893L;
  volatile uint32_t GFXMMU_LUT893H;
  volatile uint32_t GFXMMU_LUT894L;
  volatile uint32_t GFXMMU_LUT894H;
  volatile uint32_t GFXMMU_LUT895L;
  volatile uint32_t GFXMMU_LUT895H;
  volatile uint32_t GFXMMU_LUT896L;
  volatile uint32_t GFXMMU_LUT896H;
  volatile uint32_t GFXMMU_LUT897L;
  volatile uint32_t GFXMMU_LUT897H;
  volatile uint32_t GFXMMU_LUT898L;
  volatile uint32_t GFXMMU_LUT898H;
  volatile uint32_t GFXMMU_LUT899L;
  volatile uint32_t GFXMMU_LUT899H;
  volatile uint32_t GFXMMU_LUT900L;
  volatile uint32_t GFXMMU_LUT900H;
  volatile uint32_t GFXMMU_LUT901L;
  volatile uint32_t GFXMMU_LUT901H;
  volatile uint32_t GFXMMU_LUT902L;
  volatile uint32_t GFXMMU_LUT902H;
  volatile uint32_t GFXMMU_LUT903L;
  volatile uint32_t GFXMMU_LUT903H;
  volatile uint32_t GFXMMU_LUT904L;
  volatile uint32_t GFXMMU_LUT904H;
  volatile uint32_t GFXMMU_LUT905L;
  volatile uint32_t GFXMMU_LUT905H;
  volatile uint32_t GFXMMU_LUT906L;
  volatile uint32_t GFXMMU_LUT906H;
  volatile uint32_t GFXMMU_LUT907L;
  volatile uint32_t GFXMMU_LUT907H;
  volatile uint32_t GFXMMU_LUT908L;
  volatile uint32_t GFXMMU_LUT908H;
  volatile uint32_t GFXMMU_LUT909L;
  volatile uint32_t GFXMMU_LUT909H;
  volatile uint32_t GFXMMU_LUT910L;
  volatile uint32_t GFXMMU_LUT910H;
  volatile uint32_t GFXMMU_LUT911L;
  volatile uint32_t GFXMMU_LUT911H;
  volatile uint32_t GFXMMU_LUT912L;
  volatile uint32_t GFXMMU_LUT912H;
  volatile uint32_t GFXMMU_LUT913L;
  volatile uint32_t GFXMMU_LUT913H;
  volatile uint32_t GFXMMU_LUT914L;
  volatile uint32_t GFXMMU_LUT914H;
  volatile uint32_t GFXMMU_LUT915L;
  volatile uint32_t GFXMMU_LUT915H;
  volatile uint32_t GFXMMU_LUT916L;
  volatile uint32_t GFXMMU_LUT916H;
  volatile uint32_t GFXMMU_LUT917L;
  volatile uint32_t GFXMMU_LUT917H;
  volatile uint32_t GFXMMU_LUT918L;
  volatile uint32_t GFXMMU_LUT918H;
  volatile uint32_t GFXMMU_LUT919L;
  volatile uint32_t GFXMMU_LUT919H;
  volatile uint32_t GFXMMU_LUT920L;
  volatile uint32_t GFXMMU_LUT920H;
  volatile uint32_t GFXMMU_LUT921L;
  volatile uint32_t GFXMMU_LUT921H;
  volatile uint32_t GFXMMU_LUT922L;
  volatile uint32_t GFXMMU_LUT922H;
  volatile uint32_t GFXMMU_LUT923L;
  volatile uint32_t GFXMMU_LUT923H;
  volatile uint32_t GFXMMU_LUT924L;
  volatile uint32_t GFXMMU_LUT924H;
  volatile uint32_t GFXMMU_LUT925L;
  volatile uint32_t GFXMMU_LUT925H;
  volatile uint32_t GFXMMU_LUT926L;
  volatile uint32_t GFXMMU_LUT926H;
  volatile uint32_t GFXMMU_LUT927L;
  volatile uint32_t GFXMMU_LUT927H;
  volatile uint32_t GFXMMU_LUT928L;
  volatile uint32_t GFXMMU_LUT928H;
  volatile uint32_t GFXMMU_LUT929L;
  volatile uint32_t GFXMMU_LUT929H;
  volatile uint32_t GFXMMU_LUT930L;
  volatile uint32_t GFXMMU_LUT930H;
  volatile uint32_t GFXMMU_LUT931L;
  volatile uint32_t GFXMMU_LUT931H;
  volatile uint32_t GFXMMU_LUT932L;
  volatile uint32_t GFXMMU_LUT932H;
  volatile uint32_t GFXMMU_LUT933L;
  volatile uint32_t GFXMMU_LUT933H;
  volatile uint32_t GFXMMU_LUT934L;
  volatile uint32_t GFXMMU_LUT934H;
  volatile uint32_t GFXMMU_LUT935L;
  volatile uint32_t GFXMMU_LUT935H;
  volatile uint32_t GFXMMU_LUT936L;
  volatile uint32_t GFXMMU_LUT936H;
  volatile uint32_t GFXMMU_LUT937L;
  volatile uint32_t GFXMMU_LUT937H;
  volatile uint32_t GFXMMU_LUT938L;
  volatile uint32_t GFXMMU_LUT938H;
  volatile uint32_t GFXMMU_LUT939L;
  volatile uint32_t GFXMMU_LUT939H;
  volatile uint32_t GFXMMU_LUT940L;
  volatile uint32_t GFXMMU_LUT940H;
  volatile uint32_t GFXMMU_LUT941L;
  volatile uint32_t GFXMMU_LUT941H;
  volatile uint32_t GFXMMU_LUT942L;
  volatile uint32_t GFXMMU_LUT942H;
  volatile uint32_t GFXMMU_LUT943L;
  volatile uint32_t GFXMMU_LUT943H;
  volatile uint32_t GFXMMU_LUT944L;
  volatile uint32_t GFXMMU_LUT944H;
  volatile uint32_t GFXMMU_LUT945L;
  volatile uint32_t GFXMMU_LUT945H;
  volatile uint32_t GFXMMU_LUT946L;
  volatile uint32_t GFXMMU_LUT946H;
  volatile uint32_t GFXMMU_LUT947L;
  volatile uint32_t GFXMMU_LUT947H;
  volatile uint32_t GFXMMU_LUT948L;
  volatile uint32_t GFXMMU_LUT948H;
  volatile uint32_t GFXMMU_LUT949L;
  volatile uint32_t GFXMMU_LUT949H;
  volatile uint32_t GFXMMU_LUT950L;
  volatile uint32_t GFXMMU_LUT950H;
  volatile uint32_t GFXMMU_LUT951L;
  volatile uint32_t GFXMMU_LUT951H;
  volatile uint32_t GFXMMU_LUT952L;
  volatile uint32_t GFXMMU_LUT952H;
  volatile uint32_t GFXMMU_LUT953L;
  volatile uint32_t GFXMMU_LUT953H;
  volatile uint32_t GFXMMU_LUT954L;
  volatile uint32_t GFXMMU_LUT954H;
  volatile uint32_t GFXMMU_LUT955L;
  volatile uint32_t GFXMMU_LUT955H;
  volatile uint32_t GFXMMU_LUT956L;
  volatile uint32_t GFXMMU_LUT956H;
  volatile uint32_t GFXMMU_LUT957L;
  volatile uint32_t GFXMMU_LUT957H;
  volatile uint32_t GFXMMU_LUT958L;
  volatile uint32_t GFXMMU_LUT958H;
  volatile uint32_t GFXMMU_LUT959L;
  volatile uint32_t GFXMMU_LUT959H;
  volatile uint32_t GFXMMU_LUT960L;
  volatile uint32_t GFXMMU_LUT960H;
  volatile uint32_t GFXMMU_LUT961L;
  volatile uint32_t GFXMMU_LUT961H;
  volatile uint32_t GFXMMU_LUT962L;
  volatile uint32_t GFXMMU_LUT962H;
  volatile uint32_t GFXMMU_LUT963L;
  volatile uint32_t GFXMMU_LUT963H;
  volatile uint32_t GFXMMU_LUT964L;
  volatile uint32_t GFXMMU_LUT964H;
  volatile uint32_t GFXMMU_LUT965L;
  volatile uint32_t GFXMMU_LUT965H;
  volatile uint32_t GFXMMU_LUT966L;
  volatile uint32_t GFXMMU_LUT966H;
  volatile uint32_t GFXMMU_LUT967L;
  volatile uint32_t GFXMMU_LUT967H;
  volatile uint32_t GFXMMU_LUT968L;
  volatile uint32_t GFXMMU_LUT968H;
  volatile uint32_t GFXMMU_LUT969L;
  volatile uint32_t GFXMMU_LUT969H;
  volatile uint32_t GFXMMU_LUT970L;
  volatile uint32_t GFXMMU_LUT970H;
  volatile uint32_t GFXMMU_LUT971L;
  volatile uint32_t GFXMMU_LUT971H;
  volatile uint32_t GFXMMU_LUT972L;
  volatile uint32_t GFXMMU_LUT972H;
  volatile uint32_t GFXMMU_LUT973L;
  volatile uint32_t GFXMMU_LUT973H;
  volatile uint32_t GFXMMU_LUT974L;
  volatile uint32_t GFXMMU_LUT974H;
  volatile uint32_t GFXMMU_LUT975L;
  volatile uint32_t GFXMMU_LUT975H;
  volatile uint32_t GFXMMU_LUT976L;
  volatile uint32_t GFXMMU_LUT976H;
  volatile uint32_t GFXMMU_LUT977L;
  volatile uint32_t GFXMMU_LUT977H;
  volatile uint32_t GFXMMU_LUT978L;
  volatile uint32_t GFXMMU_LUT978H;
  volatile uint32_t GFXMMU_LUT979L;
  volatile uint32_t GFXMMU_LUT979H;
  volatile uint32_t GFXMMU_LUT980L;
  volatile uint32_t GFXMMU_LUT980H;
  volatile uint32_t GFXMMU_LUT981L;
  volatile uint32_t GFXMMU_LUT981H;
  volatile uint32_t GFXMMU_LUT982L;
  volatile uint32_t GFXMMU_LUT982H;
  volatile uint32_t GFXMMU_LUT983L;
  volatile uint32_t GFXMMU_LUT983H;
  volatile uint32_t GFXMMU_LUT984L;
  volatile uint32_t GFXMMU_LUT984H;
  volatile uint32_t GFXMMU_LUT985L;
  volatile uint32_t GFXMMU_LUT985H;
  volatile uint32_t GFXMMU_LUT986L;
  volatile uint32_t GFXMMU_LUT986H;
  volatile uint32_t GFXMMU_LUT987L;
  volatile uint32_t GFXMMU_LUT987H;
  volatile uint32_t GFXMMU_LUT988L;
  volatile uint32_t GFXMMU_LUT988H;
  volatile uint32_t GFXMMU_LUT989L;
  volatile uint32_t GFXMMU_LUT989H;
  volatile uint32_t GFXMMU_LUT990L;
  volatile uint32_t GFXMMU_LUT990H;
  volatile uint32_t GFXMMU_LUT991L;
  volatile uint32_t GFXMMU_LUT991H;
  volatile uint32_t GFXMMU_LUT992L;
  volatile uint32_t GFXMMU_LUT992H;
  volatile uint32_t GFXMMU_LUT993L;
  volatile uint32_t GFXMMU_LUT993H;
  volatile uint32_t GFXMMU_LUT994L;
  volatile uint32_t GFXMMU_LUT994H;
  volatile uint32_t GFXMMU_LUT995L;
  volatile uint32_t GFXMMU_LUT995H;
  volatile uint32_t GFXMMU_LUT996L;
  volatile uint32_t GFXMMU_LUT996H;
  volatile uint32_t GFXMMU_LUT997L;
  volatile uint32_t GFXMMU_LUT997H;
  volatile uint32_t GFXMMU_LUT998L;
  volatile uint32_t GFXMMU_LUT998H;
  volatile uint32_t GFXMMU_LUT999L;
  volatile uint32_t GFXMMU_LUT999H;
  volatile uint32_t GFXMMU_LUT1000L;
  volatile uint32_t GFXMMU_LUT1000H;
  volatile uint32_t GFXMMU_LUT1001L;
  volatile uint32_t GFXMMU_LUT1001H;
  volatile uint32_t GFXMMU_LUT1002L;
  volatile uint32_t GFXMMU_LUT1002H;
  volatile uint32_t GFXMMU_LUT1003L;
  volatile uint32_t GFXMMU_LUT1003H;
  volatile uint32_t GFXMMU_LUT1004L;
  volatile uint32_t GFXMMU_LUT1004H;
  volatile uint32_t GFXMMU_LUT1005L;
  volatile uint32_t GFXMMU_LUT1005H;
  volatile uint32_t GFXMMU_LUT1006L;
  volatile uint32_t GFXMMU_LUT1006H;
  volatile uint32_t GFXMMU_LUT1007L;
  volatile uint32_t GFXMMU_LUT1007H;
  volatile uint32_t GFXMMU_LUT1008L;
  volatile uint32_t GFXMMU_LUT1008H;
  volatile uint32_t GFXMMU_LUT1009L;
  volatile uint32_t GFXMMU_LUT1009H;
  volatile uint32_t GFXMMU_LUT1010L;
  volatile uint32_t GFXMMU_LUT1010H;
  volatile uint32_t GFXMMU_LUT1011L;
  volatile uint32_t GFXMMU_LUT1011H;
  volatile uint32_t GFXMMU_LUT1012L;
  volatile uint32_t GFXMMU_LUT1012H;
  volatile uint32_t GFXMMU_LUT1013L;
  volatile uint32_t GFXMMU_LUT1013H;
  volatile uint32_t GFXMMU_LUT1014L;
  volatile uint32_t GFXMMU_LUT1014H;
  volatile uint32_t GFXMMU_LUT1015L;
  volatile uint32_t GFXMMU_LUT1015H;
  volatile uint32_t GFXMMU_LUT1016L;
  volatile uint32_t GFXMMU_LUT1016H;
  volatile uint32_t GFXMMU_LUT1017L;
  volatile uint32_t GFXMMU_LUT1017H;
  volatile uint32_t GFXMMU_LUT1018L;
  volatile uint32_t GFXMMU_LUT1018H;
  volatile uint32_t GFXMMU_LUT1019L;
  volatile uint32_t GFXMMU_LUT1019H;
  volatile uint32_t GFXMMU_LUT1020L;
  volatile uint32_t GFXMMU_LUT1020H;
  volatile uint32_t GFXMMU_LUT1021L;
  volatile uint32_t GFXMMU_LUT1021H;
  volatile uint32_t GFXMMU_LUT1022L;
  volatile uint32_t GFXMMU_LUT1022H;
  volatile uint32_t GFXMMU_LUT1023L;
  volatile uint32_t GFXMMU_LUT1023H;
} zl_gfxmmu_t;

#define ZL_GFXMMU ((zl_gfxmmu_t *)0x4002C000u)
#define ZL_SEC_GFXMMU ((zl_gfxmmu_t *)0x5002C000u)
typedef struct {
  volatile uint32_t GFXTIM_CR;
  volatile uint32_t GFXTIM_CGCR;
  volatile uint32_t GFXTIM_TCR;
  volatile uint32_t GFXTIM_TDR;
  volatile uint32_t GFXTIM_EVCR;
  volatile uint32_t GFXTIM_EVSR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t GFXTIM_WDGTCR;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t GFXTIM_ISR;
  volatile uint32_t GFXTIM_ICR;
  volatile uint32_t GFXTIM_IER;
  volatile uint32_t GFXTIM_TSR;
  volatile uint32_t GFXTIM_LCCRR;
  volatile uint32_t GFXTIM_FCCRR;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t GFXTIM_ATR;
  volatile uint32_t GFXTIM_AFCR;
  volatile uint32_t GFXTIM_ALCR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t GFXTIM_AFCC1R;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t GFXTIM_ALCC1R;
  volatile uint32_t GFXTIM_ALCC2R;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t GFXTIM_RFC1R;
  volatile uint32_t GFXTIM_RFC1RR;
  volatile uint32_t GFXTIM_RFC2R;
  volatile uint32_t GFXTIM_RFC2RR;
  volatile uint32_t RESERVED_90[4];
  volatile uint32_t GFXTIM_WDGCR;
  volatile uint32_t GFXTIM_WDGRR;
  volatile uint32_t GFXTIM_WDGPAR;
} zl_gfxtim_t;

#define ZL_GFXTIM ((zl_gfxtim_t *)0x40016400u)
#define ZL_SEC_GFXTIM ((zl_gfxtim_t *)0x50016400u)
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
  volatile uint32_t MPCBB6_CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t MPCBB6_CFGLOCK1;
  volatile uint32_t MPCBB6_CFGLOCK2;
  volatile uint32_t RESERVED_18[58];
  volatile uint32_t MPCBB6_SECCFGR0;
  volatile uint32_t MPCBB6_SECCFGR1;
  volatile uint32_t MPCBB6_SECCFGR2;
  volatile uint32_t MPCBB6_SECCFGR3;
  volatile uint32_t MPCBB6_SECCFGR4;
  volatile uint32_t MPCBB6_SECCFGR5;
  volatile uint32_t MPCBB6_SECCFGR6;
  volatile uint32_t MPCBB6_SECCFGR7;
  volatile uint32_t MPCBB6_SECCFGR8;
  volatile uint32_t MPCBB6_SECCFGR9;
  volatile uint32_t MPCBB6_SECCFGR10;
  volatile uint32_t MPCBB6_SECCFGR11;
  volatile uint32_t MPCBB6_SECCFGR12;
  volatile uint32_t MPCBB6_SECCFGR13;
  volatile uint32_t MPCBB6_SECCFGR14;
  volatile uint32_t MPCBB6_SECCFGR15;
  volatile uint32_t MPCBB6_SECCFGR16;
  volatile uint32_t MPCBB6_SECCFGR17;
  volatile uint32_t MPCBB6_SECCFGR18;
  volatile uint32_t MPCBB6_SECCFGR19;
  volatile uint32_t MPCBB6_SECCFGR20;
  volatile uint32_t MPCBB6_SECCFGR21;
  volatile uint32_t MPCBB6_SECCFGR22;
  volatile uint32_t MPCBB6_SECCFGR23;
  volatile uint32_t MPCBB6_SECCFGR24;
  volatile uint32_t MPCBB6_SECCFGR25;
  volatile uint32_t MPCBB6_SECCFGR26;
  volatile uint32_t MPCBB6_SECCFGR27;
  volatile uint32_t MPCBB6_SECCFGR28;
  volatile uint32_t MPCBB6_SECCFGR29;
  volatile uint32_t MPCBB6_SECCFGR30;
  volatile uint32_t MPCBB6_SECCFGR31;
  volatile uint32_t MPCBB6_SECCFGR32;
  volatile uint32_t MPCBB6_SECCFGR33;
  volatile uint32_t MPCBB6_SECCFGR34;
  volatile uint32_t MPCBB6_SECCFGR35;
  volatile uint32_t MPCBB6_SECCFGR36;
  volatile uint32_t MPCBB6_SECCFGR37;
  volatile uint32_t MPCBB6_SECCFGR38;
  volatile uint32_t MPCBB6_SECCFGR39;
  volatile uint32_t MPCBB6_SECCFGR40;
  volatile uint32_t MPCBB6_SECCFGR41;
  volatile uint32_t MPCBB6_SECCFGR42;
  volatile uint32_t MPCBB6_SECCFGR43;
  volatile uint32_t MPCBB6_SECCFGR44;
  volatile uint32_t MPCBB6_SECCFGR45;
  volatile uint32_t MPCBB6_SECCFGR46;
  volatile uint32_t MPCBB6_SECCFGR47;
  volatile uint32_t MPCBB6_SECCFGR48;
  volatile uint32_t MPCBB6_SECCFGR49;
  volatile uint32_t MPCBB6_SECCFGR50;
  volatile uint32_t MPCBB6_SECCFGR51;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t MPCBB6_PRIVCFGR0;
  volatile uint32_t MPCBB6_PRIVCFGR1;
  volatile uint32_t MPCBB6_PRIVCFGR2;
  volatile uint32_t MPCBB6_PRIVCFGR3;
  volatile uint32_t MPCBB6_PRIVCFGR4;
  volatile uint32_t MPCBB6_PRIVCFGR5;
  volatile uint32_t MPCBB6_PRIVCFGR6;
  volatile uint32_t MPCBB6_PRIVCFGR7;
  volatile uint32_t MPCBB6_PRIVCFGR8;
  volatile uint32_t MPCBB6_PRIVCFGR9;
  volatile uint32_t MPCBB6_PRIVCFGR10;
  volatile uint32_t MPCBB6_PRIVCFGR11;
  volatile uint32_t MPCBB6_PRIVCFGR12;
  volatile uint32_t MPCBB6_PRIVCFGR13;
  volatile uint32_t MPCBB6_PRIVCFGR14;
  volatile uint32_t MPCBB6_PRIVCFGR15;
  volatile uint32_t MPCBB6_PRIVCFGR16;
  volatile uint32_t MPCBB6_PRIVCFGR17;
  volatile uint32_t MPCBB6_PRIVCFGR18;
  volatile uint32_t MPCBB6_PRIVCFGR19;
  volatile uint32_t MPCBB6_PRIVCFGR20;
  volatile uint32_t MPCBB6_PRIVCFGR21;
  volatile uint32_t MPCBB6_PRIVCFGR22;
  volatile uint32_t MPCBB6_PRIVCFGR23;
  volatile uint32_t MPCBB6_PRIVCFGR24;
  volatile uint32_t MPCBB6_PRIVCFGR25;
  volatile uint32_t MPCBB6_PRIVCFGR26;
  volatile uint32_t MPCBB6_PRIVCFGR27;
  volatile uint32_t MPCBB6_PRIVCFGR28;
  volatile uint32_t MPCBB6_PRIVCFGR29;
  volatile uint32_t MPCBB6_PRIVCFGR30;
  volatile uint32_t MPCBB6_PRIVCFGR31;
  volatile uint32_t MPCBB6_PRIVCFGR32;
  volatile uint32_t MPCBB6_PRIVCFGR33;
  volatile uint32_t MPCBB6_PRIVCFGR34;
  volatile uint32_t MPCBB6_PRIVCFGR35;
  volatile uint32_t MPCBB6_PRIVCFGR36;
  volatile uint32_t MPCBB6_PRIVCFGR37;
  volatile uint32_t MPCBB6_PRIVCFGR38;
  volatile uint32_t MPCBB6_PRIVCFGR39;
  volatile uint32_t MPCBB6_PRIVCFGR40;
  volatile uint32_t MPCBB6_PRIVCFGR41;
  volatile uint32_t MPCBB6_PRIVCFGR42;
  volatile uint32_t MPCBB6_PRIVCFGR43;
  volatile uint32_t MPCBB6_PRIVCFGR44;
  volatile uint32_t MPCBB6_PRIVCFGR45;
  volatile uint32_t MPCBB6_PRIVCFGR46;
  volatile uint32_t MPCBB6_PRIVCFGR47;
  volatile uint32_t MPCBB6_PRIVCFGR48;
  volatile uint32_t MPCBB6_PRIVCFGR49;
  volatile uint32_t MPCBB6_PRIVCFGR50;
  volatile uint32_t MPCBB6_PRIVCFGR51;
} zl_gtzc1_mpcbb6_t;

#define ZL_GTZC1_MPCBB6 ((zl_gtzc1_mpcbb6_t *)0x40033C00u)
#define ZL_SEC_GTZC1_MPCBB6 ((zl_gtzc1_mpcbb6_t *)0x50033C00u)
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
  volatile uint32_t HSPI_CR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t HSPI_DCR1;
  volatile uint32_t HSPI_DCR2;
  volatile uint32_t HSPI_DCR3;
  volatile uint32_t HSPI_DCR4;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t HSPI_SR;
  volatile uint32_t HSPI_FCR;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t HSPI_DLR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t HSPI_AR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t HSPI_DR;
  volatile uint32_t RESERVED_54[11];
  volatile uint32_t HSPI_PSMKR;
  volatile uint32_t RESERVED_84;
  volatile uint32_t HSPI_PSMAR;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t HSPI_PIR;
  volatile uint32_t RESERVED_94[27];
  volatile uint32_t HSPI_CCR;
  volatile uint32_t RESERVED_104;
  volatile uint32_t HSPI_TCR;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t HSPI_IR;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t HSPI_ABR;
  volatile uint32_t RESERVED_124[3];
  volatile uint32_t HSPI_LPTR;
  volatile uint32_t RESERVED_134[3];
  volatile uint32_t HSPI_WPCCR;
  volatile uint32_t RESERVED_144;
  volatile uint32_t HSPI_WPTCR;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t HSPI_WPIR;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t HSPI_WPABR;
  volatile uint32_t RESERVED_164[7];
  volatile uint32_t HSPI_WCCR;
  volatile uint32_t RESERVED_184;
  volatile uint32_t HSPI_WTCR;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t HSPI_WIR;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t HSPI_WABR;
  volatile uint32_t RESERVED_1A4[23];
  volatile uint32_t HSPI_HLCR;
  volatile uint32_t RESERVED_204[3];
  volatile uint32_t HSPI_CALFCR;
  volatile uint32_t RESERVED_214;
  volatile uint32_t HSPI_CALMR;
  volatile uint32_t RESERVED_21C;
  volatile uint32_t HSPI_CALSOR;
  volatile uint32_t RESERVED_224;
  volatile uint32_t HSPI_CALSIR;
} zl_hspi1_t;

#define ZL_HSPI1 ((zl_hspi1_t *)0x420D3400u)
#define ZL_SEC_HSPI1 ((zl_hspi1_t *)0x520D3400u)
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
  volatile uint32_t JPEG_CONFR0;
  volatile uint32_t JPEG_CONFR1;
  volatile uint32_t JPEG_CONFR2;
  volatile uint32_t JPEG_CONFR3;
  volatile uint32_t JPEG_CONFR4;
  volatile uint32_t JPEG_CONFR5;
  volatile uint32_t JPEG_CONFR6;
  volatile uint32_t JPEG_CONFR7;
  volatile uint32_t RESERVED_20[4];
  volatile uint32_t JPEG_CR;
  volatile uint32_t JPEG_SR;
  volatile uint32_t JPEG_CFR;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t JPEG_DIR;
  volatile uint32_t JPEG_DOR;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t JPEG_QMEM0_0;
  volatile uint32_t JPEG_QMEM0_1;
  volatile uint32_t JPEG_QMEM0_2;
  volatile uint32_t JPEG_QMEM0_3;
  volatile uint32_t JPEG_QMEM0_4;
  volatile uint32_t JPEG_QMEM0_5;
  volatile uint32_t JPEG_QMEM0_6;
  volatile uint32_t JPEG_QMEM0_7;
  volatile uint32_t JPEG_QMEM0_8;
  volatile uint32_t JPEG_QMEM0_9;
  volatile uint32_t JPEG_QMEM0_10;
  volatile uint32_t JPEG_QMEM0_11;
  volatile uint32_t JPEG_QMEM0_12;
  volatile uint32_t JPEG_QMEM0_13;
  volatile uint32_t JPEG_QMEM0_14;
  volatile uint32_t JPEG_QMEM0_15;
  volatile uint32_t JPEG_QMEM1_0;
  volatile uint32_t JPEG_QMEM1_1;
  volatile uint32_t JPEG_QMEM1_2;
  volatile uint32_t JPEG_QMEM1_3;
  volatile uint32_t JPEG_QMEM1_4;
  volatile uint32_t JPEG_QMEM1_5;
  volatile uint32_t JPEG_QMEM1_6;
  volatile uint32_t JPEG_QMEM1_7;
  volatile uint32_t JPEG_QMEM1_8;
  volatile uint32_t JPEG_QMEM1_9;
  volatile uint32_t JPEG_QMEM1_10;
  volatile uint32_t JPEG_QMEM1_11;
  volatile uint32_t JPEG_QMEM1_12;
  volatile uint32_t JPEG_QMEM1_13;
  volatile uint32_t JPEG_QMEM1_14;
  volatile uint32_t JPEG_QMEM1_15;
  volatile uint32_t JPEG_QMEM2_0;
  volatile uint32_t JPEG_QMEM2_1;
  volatile uint32_t JPEG_QMEM2_2;
  volatile uint32_t JPEG_QMEM2_3;
  volatile uint32_t JPEG_QMEM2_4;
  volatile uint32_t JPEG_QMEM2_5;
  volatile uint32_t JPEG_QMEM2_6;
  volatile uint32_t JPEG_QMEM2_7;
  volatile uint32_t JPEG_QMEM2_8;
  volatile uint32_t JPEG_QMEM2_9;
  volatile uint32_t JPEG_QMEM2_10;
  volatile uint32_t JPEG_QMEM2_11;
  volatile uint32_t JPEG_QMEM2_12;
  volatile uint32_t JPEG_QMEM2_13;
  volatile uint32_t JPEG_QMEM2_14;
  volatile uint32_t JPEG_QMEM2_15;
  volatile uint32_t JPEG_QMEM3_0;
  volatile uint32_t JPEG_QMEM3_1;
  volatile uint32_t JPEG_QMEM3_2;
  volatile uint32_t JPEG_QMEM3_3;
  volatile uint32_t JPEG_QMEM3_4;
  volatile uint32_t JPEG_QMEM3_5;
  volatile uint32_t JPEG_QMEM3_6;
  volatile uint32_t JPEG_QMEM3_7;
  volatile uint32_t JPEG_QMEM3_8;
  volatile uint32_t JPEG_QMEM3_9;
  volatile uint32_t JPEG_QMEM3_10;
  volatile uint32_t JPEG_QMEM3_11;
  volatile uint32_t JPEG_QMEM3_12;
  volatile uint32_t JPEG_QMEM3_13;
  volatile uint32_t JPEG_QMEM3_14;
  volatile uint32_t JPEG_QMEM3_15;
  volatile uint32_t JPEG_HUFFMIN0_0;
  volatile uint32_t JPEG_HUFFMIN0_1;
  volatile uint32_t JPEG_HUFFMIN0_2;
  volatile uint32_t JPEG_HUFFMIN0_3;
  volatile uint32_t JPEG_HUFFMIN1_0;
  volatile uint32_t JPEG_HUFFMIN1_1;
  volatile uint32_t JPEG_HUFFMIN1_2;
  volatile uint32_t JPEG_HUFFMIN1_3;
  volatile uint32_t JPEG_HUFFMIN2_0;
  volatile uint32_t JPEG_HUFFMIN2_1;
  volatile uint32_t JPEG_HUFFMIN2_2;
  volatile uint32_t JPEG_HUFFMIN2_3;
  volatile uint32_t JPEG_HUFFMIN3_0;
  volatile uint32_t JPEG_HUFFMIN3_1;
  volatile uint32_t JPEG_HUFFMIN3_2;
  volatile uint32_t JPEG_HUFFMIN3_3;
  volatile uint32_t JPEG_HUFFBASE0;
  volatile uint32_t JPEG_HUFFBASE1;
  volatile uint32_t JPEG_HUFFBASE2;
  volatile uint32_t JPEG_HUFFBASE3;
  volatile uint32_t JPEG_HUFFBASE4;
  volatile uint32_t JPEG_HUFFBASE5;
  volatile uint32_t JPEG_HUFFBASE6;
  volatile uint32_t JPEG_HUFFBASE7;
  volatile uint32_t JPEG_HUFFBASE8;
  volatile uint32_t JPEG_HUFFBASE9;
  volatile uint32_t JPEG_HUFFBASE10;
  volatile uint32_t JPEG_HUFFBASE11;
  volatile uint32_t JPEG_HUFFBASE12;
  volatile uint32_t JPEG_HUFFBASE13;
  volatile uint32_t JPEG_HUFFBASE14;
  volatile uint32_t JPEG_HUFFBASE15;
  volatile uint32_t JPEG_HUFFBASE16;
  volatile uint32_t JPEG_HUFFBASE17;
  volatile uint32_t JPEG_HUFFBASE18;
  volatile uint32_t JPEG_HUFFBASE19;
  volatile uint32_t JPEG_HUFFBASE20;
  volatile uint32_t JPEG_HUFFBASE21;
  volatile uint32_t JPEG_HUFFBASE22;
  volatile uint32_t JPEG_HUFFBASE23;
  volatile uint32_t JPEG_HUFFBASE24;
  volatile uint32_t JPEG_HUFFBASE25;
  volatile uint32_t JPEG_HUFFBASE26;
  volatile uint32_t JPEG_HUFFBASE27;
  volatile uint32_t JPEG_HUFFBASE28;
  volatile uint32_t JPEG_HUFFBASE29;
  volatile uint32_t JPEG_HUFFBASE30;
  volatile uint32_t JPEG_HUFFBASE31;
  volatile uint32_t JPEG_HUFFSYMB0;
  volatile uint32_t JPEG_HUFFSYMB1;
  volatile uint32_t JPEG_HUFFSYMB2;
  volatile uint32_t JPEG_HUFFSYMB3;
  volatile uint32_t JPEG_HUFFSYMB4;
  volatile uint32_t JPEG_HUFFSYMB5;
  volatile uint32_t JPEG_HUFFSYMB6;
  volatile uint32_t JPEG_HUFFSYMB7;
  volatile uint32_t JPEG_HUFFSYMB8;
  volatile uint32_t JPEG_HUFFSYMB9;
  volatile uint32_t JPEG_HUFFSYMB10;
  volatile uint32_t JPEG_HUFFSYMB11;
  volatile uint32_t JPEG_HUFFSYMB12;
  volatile uint32_t JPEG_HUFFSYMB13;
  volatile uint32_t JPEG_HUFFSYMB14;
  volatile uint32_t JPEG_HUFFSYMB15;
  volatile uint32_t JPEG_HUFFSYMB16;
  volatile uint32_t JPEG_HUFFSYMB17;
  volatile uint32_t JPEG_HUFFSYMB18;
  volatile uint32_t JPEG_HUFFSYMB19;
  volatile uint32_t JPEG_HUFFSYMB20;
  volatile uint32_t JPEG_HUFFSYMB21;
  volatile uint32_t JPEG_HUFFSYMB22;
  volatile uint32_t JPEG_HUFFSYMB23;
  volatile uint32_t JPEG_HUFFSYMB24;
  volatile uint32_t JPEG_HUFFSYMB25;
  volatile uint32_t JPEG_HUFFSYMB26;
  volatile uint32_t JPEG_HUFFSYMB27;
  volatile uint32_t JPEG_HUFFSYMB28;
  volatile uint32_t JPEG_HUFFSYMB29;
  volatile uint32_t JPEG_HUFFSYMB30;
  volatile uint32_t JPEG_HUFFSYMB31;
  volatile uint32_t JPEG_HUFFSYMB32;
  volatile uint32_t JPEG_HUFFSYMB33;
  volatile uint32_t JPEG_HUFFSYMB34;
  volatile uint32_t JPEG_HUFFSYMB35;
  volatile uint32_t JPEG_HUFFSYMB36;
  volatile uint32_t JPEG_HUFFSYMB37;
  volatile uint32_t JPEG_HUFFSYMB38;
  volatile uint32_t JPEG_HUFFSYMB39;
  volatile uint32_t JPEG_HUFFSYMB40;
  volatile uint32_t JPEG_HUFFSYMB41;
  volatile uint32_t JPEG_HUFFSYMB42;
  volatile uint32_t JPEG_HUFFSYMB43;
  volatile uint32_t JPEG_HUFFSYMB44;
  volatile uint32_t JPEG_HUFFSYMB45;
  volatile uint32_t JPEG_HUFFSYMB46;
  volatile uint32_t JPEG_HUFFSYMB47;
  volatile uint32_t JPEG_HUFFSYMB48;
  volatile uint32_t JPEG_HUFFSYMB49;
  volatile uint32_t JPEG_HUFFSYMB50;
  volatile uint32_t JPEG_HUFFSYMB51;
  volatile uint32_t JPEG_HUFFSYMB52;
  volatile uint32_t JPEG_HUFFSYMB53;
  volatile uint32_t JPEG_HUFFSYMB54;
  volatile uint32_t JPEG_HUFFSYMB55;
  volatile uint32_t JPEG_HUFFSYMB56;
  volatile uint32_t JPEG_HUFFSYMB57;
  volatile uint32_t JPEG_HUFFSYMB58;
  volatile uint32_t JPEG_HUFFSYMB59;
  volatile uint32_t JPEG_HUFFSYMB60;
  volatile uint32_t JPEG_HUFFSYMB61;
  volatile uint32_t JPEG_HUFFSYMB62;
  volatile uint32_t JPEG_HUFFSYMB63;
  volatile uint32_t JPEG_HUFFSYMB64;
  volatile uint32_t JPEG_HUFFSYMB65;
  volatile uint32_t JPEG_HUFFSYMB66;
  volatile uint32_t JPEG_HUFFSYMB67;
  volatile uint32_t JPEG_HUFFSYMB68;
  volatile uint32_t JPEG_HUFFSYMB69;
  volatile uint32_t JPEG_HUFFSYMB70;
  volatile uint32_t JPEG_HUFFSYMB71;
  volatile uint32_t JPEG_HUFFSYMB72;
  volatile uint32_t JPEG_HUFFSYMB73;
  volatile uint32_t JPEG_HUFFSYMB74;
  volatile uint32_t JPEG_HUFFSYMB75;
  volatile uint32_t JPEG_HUFFSYMB76;
  volatile uint32_t JPEG_HUFFSYMB77;
  volatile uint32_t JPEG_HUFFSYMB78;
  volatile uint32_t JPEG_HUFFSYMB79;
  volatile uint32_t JPEG_HUFFSYMB80;
  volatile uint32_t JPEG_HUFFSYMB81;
  volatile uint32_t JPEG_HUFFSYMB82;
  volatile uint32_t JPEG_HUFFSYMB83;
  volatile uint32_t JPEG_DHTMEM0;
  volatile uint32_t JPEG_DHTMEM1;
  volatile uint32_t JPEG_DHTMEM2;
  volatile uint32_t JPEG_DHTMEM3;
  volatile uint32_t JPEG_DHTMEM4;
  volatile uint32_t JPEG_DHTMEM5;
  volatile uint32_t JPEG_DHTMEM6;
  volatile uint32_t JPEG_DHTMEM7;
  volatile uint32_t JPEG_DHTMEM8;
  volatile uint32_t JPEG_DHTMEM9;
  volatile uint32_t JPEG_DHTMEM10;
  volatile uint32_t JPEG_DHTMEM11;
  volatile uint32_t JPEG_DHTMEM12;
  volatile uint32_t JPEG_DHTMEM13;
  volatile uint32_t JPEG_DHTMEM14;
  volatile uint32_t JPEG_DHTMEM15;
  volatile uint32_t JPEG_DHTMEM16;
  volatile uint32_t JPEG_DHTMEM17;
  volatile uint32_t JPEG_DHTMEM18;
  volatile uint32_t JPEG_DHTMEM19;
  volatile uint32_t JPEG_DHTMEM20;
  volatile uint32_t JPEG_DHTMEM21;
  volatile uint32_t JPEG_DHTMEM22;
  volatile uint32_t JPEG_DHTMEM23;
  volatile uint32_t JPEG_DHTMEM24;
  volatile uint32_t JPEG_DHTMEM25;
  volatile uint32_t JPEG_DHTMEM26;
  volatile uint32_t JPEG_DHTMEM27;
  volatile uint32_t JPEG_DHTMEM28;
  volatile uint32_t JPEG_DHTMEM29;
  volatile uint32_t JPEG_DHTMEM30;
  volatile uint32_t JPEG_DHTMEM31;
  volatile uint32_t JPEG_DHTMEM32;
  volatile uint32_t JPEG_DHTMEM33;
  volatile uint32_t JPEG_DHTMEM34;
  volatile uint32_t JPEG_DHTMEM35;
  volatile uint32_t JPEG_DHTMEM36;
  volatile uint32_t JPEG_DHTMEM37;
  volatile uint32_t JPEG_DHTMEM38;
  volatile uint32_t JPEG_DHTMEM39;
  volatile uint32_t JPEG_DHTMEM40;
  volatile uint32_t JPEG_DHTMEM41;
  volatile uint32_t JPEG_DHTMEM42;
  volatile uint32_t JPEG_DHTMEM43;
  volatile uint32_t JPEG_DHTMEM44;
  volatile uint32_t JPEG_DHTMEM45;
  volatile uint32_t JPEG_DHTMEM46;
  volatile uint32_t JPEG_DHTMEM47;
  volatile uint32_t JPEG_DHTMEM48;
  volatile uint32_t JPEG_DHTMEM49;
  volatile uint32_t JPEG_DHTMEM50;
  volatile uint32_t JPEG_DHTMEM51;
  volatile uint32_t JPEG_DHTMEM52;
  volatile uint32_t JPEG_DHTMEM53;
  volatile uint32_t JPEG_DHTMEM54;
  volatile uint32_t JPEG_DHTMEM55;
  volatile uint32_t JPEG_DHTMEM56;
  volatile uint32_t JPEG_DHTMEM57;
  volatile uint32_t JPEG_DHTMEM58;
  volatile uint32_t JPEG_DHTMEM59;
  volatile uint32_t JPEG_DHTMEM60;
  volatile uint32_t JPEG_DHTMEM61;
  volatile uint32_t JPEG_DHTMEM62;
  volatile uint32_t JPEG_DHTMEM63;
  volatile uint32_t JPEG_DHTMEM64;
  volatile uint32_t JPEG_DHTMEM65;
  volatile uint32_t JPEG_DHTMEM66;
  volatile uint32_t JPEG_DHTMEM67;
  volatile uint32_t JPEG_DHTMEM68;
  volatile uint32_t JPEG_DHTMEM69;
  volatile uint32_t JPEG_DHTMEM70;
  volatile uint32_t JPEG_DHTMEM71;
  volatile uint32_t JPEG_DHTMEM72;
  volatile uint32_t JPEG_DHTMEM73;
  volatile uint32_t JPEG_DHTMEM74;
  volatile uint32_t JPEG_DHTMEM75;
  volatile uint32_t JPEG_DHTMEM76;
  volatile uint32_t JPEG_DHTMEM77;
  volatile uint32_t JPEG_DHTMEM78;
  volatile uint32_t JPEG_DHTMEM79;
  volatile uint32_t JPEG_DHTMEM80;
  volatile uint32_t JPEG_DHTMEM81;
  volatile uint32_t JPEG_DHTMEM82;
  volatile uint32_t JPEG_DHTMEM83;
  volatile uint32_t JPEG_DHTMEM84;
  volatile uint32_t JPEG_DHTMEM85;
  volatile uint32_t JPEG_DHTMEM86;
  volatile uint32_t JPEG_DHTMEM87;
  volatile uint32_t JPEG_DHTMEM88;
  volatile uint32_t JPEG_DHTMEM89;
  volatile uint32_t JPEG_DHTMEM90;
  volatile uint32_t JPEG_DHTMEM91;
  volatile uint32_t JPEG_DHTMEM92;
  volatile uint32_t JPEG_DHTMEM93;
  volatile uint32_t JPEG_DHTMEM94;
  volatile uint32_t JPEG_DHTMEM95;
  volatile uint32_t JPEG_DHTMEM96;
  volatile uint32_t JPEG_DHTMEM97;
  volatile uint32_t JPEG_DHTMEM98;
  volatile uint32_t JPEG_DHTMEM99;
  volatile uint32_t JPEG_DHTMEM100;
  volatile uint32_t JPEG_DHTMEM101;
  volatile uint32_t JPEG_DHTMEM102;
  volatile uint32_t RESERVED_4FC;
  volatile uint32_t JPEG_HUFFENC_AC0_0;
  volatile uint32_t JPEG_HUFFENC_AC0_1;
  volatile uint32_t JPEG_HUFFENC_AC0_2;
  volatile uint32_t JPEG_HUFFENC_AC0_3;
  volatile uint32_t JPEG_HUFFENC_AC0_4;
  volatile uint32_t JPEG_HUFFENC_AC0_5;
  volatile uint32_t JPEG_HUFFENC_AC0_6;
  volatile uint32_t JPEG_HUFFENC_AC0_7;
  volatile uint32_t JPEG_HUFFENC_AC0_8;
  volatile uint32_t JPEG_HUFFENC_AC0_9;
  volatile uint32_t JPEG_HUFFENC_AC0_10;
  volatile uint32_t JPEG_HUFFENC_AC0_11;
  volatile uint32_t JPEG_HUFFENC_AC0_12;
  volatile uint32_t JPEG_HUFFENC_AC0_13;
  volatile uint32_t JPEG_HUFFENC_AC0_14;
  volatile uint32_t JPEG_HUFFENC_AC0_15;
  volatile uint32_t JPEG_HUFFENC_AC0_16;
  volatile uint32_t JPEG_HUFFENC_AC0_17;
  volatile uint32_t JPEG_HUFFENC_AC0_18;
  volatile uint32_t JPEG_HUFFENC_AC0_19;
  volatile uint32_t JPEG_HUFFENC_AC0_20;
  volatile uint32_t JPEG_HUFFENC_AC0_21;
  volatile uint32_t JPEG_HUFFENC_AC0_22;
  volatile uint32_t JPEG_HUFFENC_AC0_23;
  volatile uint32_t JPEG_HUFFENC_AC0_24;
  volatile uint32_t JPEG_HUFFENC_AC0_25;
  volatile uint32_t JPEG_HUFFENC_AC0_26;
  volatile uint32_t JPEG_HUFFENC_AC0_27;
  volatile uint32_t JPEG_HUFFENC_AC0_28;
  volatile uint32_t JPEG_HUFFENC_AC0_29;
  volatile uint32_t JPEG_HUFFENC_AC0_30;
  volatile uint32_t JPEG_HUFFENC_AC0_31;
  volatile uint32_t JPEG_HUFFENC_AC0_32;
  volatile uint32_t JPEG_HUFFENC_AC0_33;
  volatile uint32_t JPEG_HUFFENC_AC0_34;
  volatile uint32_t JPEG_HUFFENC_AC0_35;
  volatile uint32_t JPEG_HUFFENC_AC0_36;
  volatile uint32_t JPEG_HUFFENC_AC0_37;
  volatile uint32_t JPEG_HUFFENC_AC0_38;
  volatile uint32_t JPEG_HUFFENC_AC0_39;
  volatile uint32_t JPEG_HUFFENC_AC0_40;
  volatile uint32_t JPEG_HUFFENC_AC0_41;
  volatile uint32_t JPEG_HUFFENC_AC0_42;
  volatile uint32_t JPEG_HUFFENC_AC0_43;
  volatile uint32_t JPEG_HUFFENC_AC0_44;
  volatile uint32_t JPEG_HUFFENC_AC0_45;
  volatile uint32_t JPEG_HUFFENC_AC0_46;
  volatile uint32_t JPEG_HUFFENC_AC0_47;
  volatile uint32_t JPEG_HUFFENC_AC0_48;
  volatile uint32_t JPEG_HUFFENC_AC0_49;
  volatile uint32_t JPEG_HUFFENC_AC0_50;
  volatile uint32_t JPEG_HUFFENC_AC0_51;
  volatile uint32_t JPEG_HUFFENC_AC0_52;
  volatile uint32_t JPEG_HUFFENC_AC0_53;
  volatile uint32_t JPEG_HUFFENC_AC0_54;
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_55;
    volatile uint32_t JPEG_HUFFENC_AC1_0;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_56;
    volatile uint32_t JPEG_HUFFENC_AC1_1;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_57;
    volatile uint32_t JPEG_HUFFENC_AC1_2;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_58;
    volatile uint32_t JPEG_HUFFENC_AC1_3;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_59;
    volatile uint32_t JPEG_HUFFENC_AC1_4;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_60;
    volatile uint32_t JPEG_HUFFENC_AC1_5;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_61;
    volatile uint32_t JPEG_HUFFENC_AC1_6;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_62;
    volatile uint32_t JPEG_HUFFENC_AC1_7;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_63;
    volatile uint32_t JPEG_HUFFENC_AC1_8;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_64;
    volatile uint32_t JPEG_HUFFENC_AC1_9;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_65;
    volatile uint32_t JPEG_HUFFENC_AC1_10;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_66;
    volatile uint32_t JPEG_HUFFENC_AC1_11;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_67;
    volatile uint32_t JPEG_HUFFENC_AC1_12;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_68;
    volatile uint32_t JPEG_HUFFENC_AC1_13;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_69;
    volatile uint32_t JPEG_HUFFENC_AC1_14;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_70;
    volatile uint32_t JPEG_HUFFENC_AC1_15;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_71;
    volatile uint32_t JPEG_HUFFENC_AC1_16;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_72;
    volatile uint32_t JPEG_HUFFENC_AC1_17;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_73;
    volatile uint32_t JPEG_HUFFENC_AC1_18;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_74;
    volatile uint32_t JPEG_HUFFENC_AC1_19;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_75;
    volatile uint32_t JPEG_HUFFENC_AC1_20;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_76;
    volatile uint32_t JPEG_HUFFENC_AC1_21;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_77;
    volatile uint32_t JPEG_HUFFENC_AC1_22;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_78;
    volatile uint32_t JPEG_HUFFENC_AC1_23;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_79;
    volatile uint32_t JPEG_HUFFENC_AC1_24;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_80;
    volatile uint32_t JPEG_HUFFENC_AC1_25;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_81;
    volatile uint32_t JPEG_HUFFENC_AC1_26;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_82;
    volatile uint32_t JPEG_HUFFENC_AC1_27;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_83;
    volatile uint32_t JPEG_HUFFENC_AC1_28;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_84;
    volatile uint32_t JPEG_HUFFENC_AC1_29;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_85;
    volatile uint32_t JPEG_HUFFENC_AC1_30;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_86;
    volatile uint32_t JPEG_HUFFENC_AC1_31;
  };
  union {
    volatile uint32_t JPEG_HUFFENC_AC0_87;
    volatile uint32_t JPEG_HUFFENC_AC1_32;
  };
  volatile uint32_t JPEG_HUFFENC_AC1_33;
  volatile uint32_t JPEG_HUFFENC_AC1_34;
  volatile uint32_t JPEG_HUFFENC_AC1_35;
  volatile uint32_t JPEG_HUFFENC_AC1_36;
  volatile uint32_t JPEG_HUFFENC_AC1_37;
  volatile uint32_t JPEG_HUFFENC_AC1_38;
  volatile uint32_t JPEG_HUFFENC_AC1_39;
  volatile uint32_t JPEG_HUFFENC_AC1_40;
  volatile uint32_t JPEG_HUFFENC_AC1_41;
  volatile uint32_t JPEG_HUFFENC_AC1_42;
  volatile uint32_t JPEG_HUFFENC_AC1_43;
  volatile uint32_t JPEG_HUFFENC_AC1_44;
  volatile uint32_t JPEG_HUFFENC_AC1_45;
  volatile uint32_t JPEG_HUFFENC_AC1_46;
  volatile uint32_t JPEG_HUFFENC_AC1_47;
  volatile uint32_t JPEG_HUFFENC_AC1_48;
  volatile uint32_t JPEG_HUFFENC_AC1_49;
  volatile uint32_t JPEG_HUFFENC_AC1_50;
  volatile uint32_t JPEG_HUFFENC_AC1_51;
  volatile uint32_t JPEG_HUFFENC_AC1_52;
  volatile uint32_t JPEG_HUFFENC_AC1_53;
  volatile uint32_t JPEG_HUFFENC_AC1_54;
  volatile uint32_t JPEG_HUFFENC_AC1_55;
  volatile uint32_t JPEG_HUFFENC_AC1_56;
  volatile uint32_t JPEG_HUFFENC_AC1_57;
  volatile uint32_t JPEG_HUFFENC_AC1_58;
  volatile uint32_t JPEG_HUFFENC_AC1_59;
  volatile uint32_t JPEG_HUFFENC_AC1_60;
  volatile uint32_t JPEG_HUFFENC_AC1_61;
  volatile uint32_t JPEG_HUFFENC_AC1_62;
  volatile uint32_t JPEG_HUFFENC_AC1_63;
  volatile uint32_t JPEG_HUFFENC_AC1_64;
  volatile uint32_t JPEG_HUFFENC_AC1_65;
  volatile uint32_t JPEG_HUFFENC_AC1_66;
  volatile uint32_t JPEG_HUFFENC_AC1_67;
  volatile uint32_t JPEG_HUFFENC_AC1_68;
  volatile uint32_t JPEG_HUFFENC_AC1_69;
  volatile uint32_t JPEG_HUFFENC_AC1_70;
  volatile uint32_t JPEG_HUFFENC_AC1_71;
  volatile uint32_t JPEG_HUFFENC_AC1_72;
  volatile uint32_t JPEG_HUFFENC_AC1_73;
  volatile uint32_t JPEG_HUFFENC_AC1_74;
  volatile uint32_t JPEG_HUFFENC_AC1_75;
  volatile uint32_t JPEG_HUFFENC_AC1_76;
  volatile uint32_t JPEG_HUFFENC_AC1_77;
  volatile uint32_t JPEG_HUFFENC_AC1_78;
  volatile uint32_t JPEG_HUFFENC_AC1_79;
  volatile uint32_t JPEG_HUFFENC_AC1_80;
  volatile uint32_t JPEG_HUFFENC_AC1_81;
  volatile uint32_t JPEG_HUFFENC_AC1_82;
  volatile uint32_t JPEG_HUFFENC_AC1_83;
  volatile uint32_t JPEG_HUFFENC_AC1_84;
  volatile uint32_t JPEG_HUFFENC_AC1_85;
  volatile uint32_t JPEG_HUFFENC_AC1_86;
  volatile uint32_t JPEG_HUFFENC_AC1_87;
  volatile uint32_t RESERVED_73C[33];
  volatile uint32_t JPEG_HUFFENC_DC0_0;
  volatile uint32_t JPEG_HUFFENC_DC0_1;
  volatile uint32_t JPEG_HUFFENC_DC0_2;
  volatile uint32_t JPEG_HUFFENC_DC0_3;
  volatile uint32_t JPEG_HUFFENC_DC0_4;
  volatile uint32_t JPEG_HUFFENC_DC0_5;
  volatile uint32_t JPEG_HUFFENC_DC0_6;
  volatile uint32_t JPEG_HUFFENC_DC0_7;
  volatile uint32_t RESERVED_7E0[47];
  volatile uint32_t JPEG_HUFFENC_DC1_0;
  volatile uint32_t JPEG_HUFFENC_DC1_1;
  volatile uint32_t JPEG_HUFFENC_DC1_2;
  volatile uint32_t JPEG_HUFFENC_DC1_3;
  volatile uint32_t JPEG_HUFFENC_DC1_4;
  volatile uint32_t JPEG_HUFFENC_DC1_5;
  volatile uint32_t JPEG_HUFFENC_DC1_6;
  volatile uint32_t JPEG_HUFFENC_DC1_7;
} zl_jpeg_t;

#define ZL_JPEG ((zl_jpeg_t *)0x4002A000u)
#define ZL_SEC_JPEG ((zl_jpeg_t *)0x5002A000u)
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
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t LTDC_SSCR;
  volatile uint32_t LTDC_BPCR;
  volatile uint32_t LTDC_AWCR;
  volatile uint32_t LTDC_TWCR;
  volatile uint32_t LTDC_GCR;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t LTDC_SRCR;
  volatile uint32_t RESERVED_28;
  volatile uint32_t LTDC_BCCR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t LTDC_IER;
  volatile uint32_t LTDC_ISR;
  volatile uint32_t LTDC_ICR;
  volatile uint32_t LTDC_LIPCR;
  volatile uint32_t LTDC_CPSR;
  volatile uint32_t LTDC_CDSR;
  volatile uint32_t RESERVED_4C[14];
  volatile uint32_t LTDC_L1CR;
  volatile uint32_t LTDC_L1WHPCR;
  volatile uint32_t LTDC_L1WVPCR;
  volatile uint32_t LTDC_L1CKCR;
  volatile uint32_t LTDC_L1PFCR;
  volatile uint32_t LTDC_L1CACR;
  volatile uint32_t LTDC_L1DCCR;
  volatile uint32_t LTDC_L1BFCR;
  volatile uint32_t RESERVED_A4[2];
  volatile uint32_t LTDC_L1CFBAR;
  volatile uint32_t LTDC_L1CFBLR;
  volatile uint32_t LTDC_L1CFBLNR;
  volatile uint32_t RESERVED_B8[3];
  volatile uint32_t LTDC_L1CLUTWR;
  volatile uint32_t RESERVED_C8[15];
  volatile uint32_t LTDC_L2CR;
  volatile uint32_t LTDC_L2WHPCR;
  volatile uint32_t LTDC_L2WVPCR;
  volatile uint32_t LTDC_L2CKCR;
  volatile uint32_t LTDC_L2PFCR;
  volatile uint32_t LTDC_L2CACR;
  volatile uint32_t LTDC_L2DCCR;
  volatile uint32_t LTDC_L2BFCR;
  volatile uint32_t RESERVED_124[2];
  volatile uint32_t LTDC_L2CFBAR;
  volatile uint32_t LTDC_L2CFBLR;
  volatile uint32_t LTDC_L2CFBLNR;
  volatile uint32_t RESERVED_138[3];
  volatile uint32_t LTDC_L2CLUTWR;
} zl_ltdc_t;

#define ZL_LTDC ((zl_ltdc_t *)0x40016800u)
#define ZL_SEC_LTDC ((zl_ltdc_t *)0x50016800u)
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
