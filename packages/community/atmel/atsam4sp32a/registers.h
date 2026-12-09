/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：ATSAM4SP32A（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t RCMR;
  volatile uint32_t RFMR;
  volatile uint32_t TCMR;
  volatile uint32_t TFMR;
  volatile uint32_t RHR;
  volatile uint32_t THR;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t RSHR;
  volatile uint32_t TSHR;
  volatile uint32_t RC0R;
  volatile uint32_t RC1R;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t RESERVED_50[37];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_ssc_t;

#define ZL_SSC ((zl_ssc_t *)0x40004000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t RDR;
  volatile uint32_t TDR;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t RESERVED_20[4];
  volatile uint32_t CSR;
  volatile uint32_t RESERVED_34[44];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_pplc_t;

#define ZL_PPLC ((zl_pplc_t *)0x40008000u)
typedef struct {
  volatile uint32_t CCR0;
  union {
    volatile uint32_t CMR0;
    volatile uint32_t CMR0_WAVE_EQ_1;
  };
  volatile uint32_t SMMR0;
  volatile uint32_t RESERVED_C;
  volatile uint32_t CV0;
  volatile uint32_t RA0;
  volatile uint32_t RB0;
  volatile uint32_t RC0;
  volatile uint32_t SR0;
  volatile uint32_t IER0;
  volatile uint32_t IDR0;
  volatile uint32_t IMR0;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t CCR1;
  union {
    volatile uint32_t CMR1;
    volatile uint32_t CMR1_WAVE_EQ_1;
  };
  volatile uint32_t SMMR1;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t CV1;
  volatile uint32_t RA1;
  volatile uint32_t RB1;
  volatile uint32_t RC1;
  volatile uint32_t SR1;
  volatile uint32_t IER1;
  volatile uint32_t IDR1;
  volatile uint32_t IMR1;
  volatile uint32_t RESERVED_70[4];
  volatile uint32_t CCR2;
  union {
    volatile uint32_t CMR2;
    volatile uint32_t CMR2_WAVE_EQ_1;
  };
  volatile uint32_t SMMR2;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t CV2;
  volatile uint32_t RA2;
  volatile uint32_t RB2;
  volatile uint32_t RC2;
  volatile uint32_t SR2;
  volatile uint32_t IER2;
  volatile uint32_t IDR2;
  volatile uint32_t IMR2;
  volatile uint32_t RESERVED_B0[4];
  volatile uint32_t BCR;
  volatile uint32_t BMR;
  volatile uint32_t QIER;
  volatile uint32_t QIDR;
  volatile uint32_t QIMR;
  volatile uint32_t QISR;
  volatile uint32_t FMR;
  volatile uint32_t RESERVED_DC[2];
  volatile uint32_t WPMR;
} zl_tc0_t;

#define ZL_TC0 ((zl_tc0_t *)0x40010000u)
#define ZL_TC1 ((zl_tc0_t *)0x40014000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MMR;
  volatile uint32_t SMR;
  volatile uint32_t IADR;
  volatile uint32_t CWGR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t RHR;
  volatile uint32_t THR;
  volatile uint32_t RESERVED_38[50];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_twi0_t;

#define ZL_TWI0 ((zl_twi0_t *)0x40018000u)
#define ZL_TWI1 ((zl_twi0_t *)0x4001C000u)
typedef struct {
  volatile uint32_t CLK;
  volatile uint32_t ENA;
  volatile uint32_t DIS;
  volatile uint32_t SR;
  volatile uint32_t IER1;
  volatile uint32_t IDR1;
  volatile uint32_t IMR1;
  volatile uint32_t ISR1;
  volatile uint32_t SCM;
  volatile uint32_t RESERVED_24;
  volatile uint32_t SCUC;
  volatile uint32_t SCUP;
  volatile uint32_t SCUPUPD;
  volatile uint32_t IER2;
  volatile uint32_t IDR2;
  volatile uint32_t IMR2;
  volatile uint32_t ISR2;
  volatile uint32_t OOV;
  volatile uint32_t OS;
  volatile uint32_t OSS;
  volatile uint32_t OSC;
  volatile uint32_t OSSUPD;
  volatile uint32_t OSCUPD;
  volatile uint32_t FMR;
  volatile uint32_t FSR;
  volatile uint32_t FCR;
  volatile uint32_t FPV;
  volatile uint32_t FPE;
  volatile uint32_t RESERVED_70[3];
  volatile uint32_t ELMR_0_;
  volatile uint32_t ELMR_1_;
  volatile uint32_t RESERVED_84[11];
  volatile uint32_t SMMR;
  volatile uint32_t RESERVED_B4[12];
  volatile uint32_t WPCR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[7];
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RESERVED_110[2];
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
  volatile uint32_t RESERVED_128[2];
  volatile uint32_t CMPV0;
  volatile uint32_t CMPVUPD0;
  volatile uint32_t CMPM0;
  volatile uint32_t CMPMUPD0;
  volatile uint32_t CMPV1;
  volatile uint32_t CMPVUPD1;
  volatile uint32_t CMPM1;
  volatile uint32_t CMPMUPD1;
  volatile uint32_t CMPV2;
  volatile uint32_t CMPVUPD2;
  volatile uint32_t CMPM2;
  volatile uint32_t CMPMUPD2;
  volatile uint32_t CMPV3;
  volatile uint32_t CMPVUPD3;
  volatile uint32_t CMPM3;
  volatile uint32_t CMPMUPD3;
  volatile uint32_t CMPV4;
  volatile uint32_t CMPVUPD4;
  volatile uint32_t CMPM4;
  volatile uint32_t CMPMUPD4;
  volatile uint32_t CMPV5;
  volatile uint32_t CMPVUPD5;
  volatile uint32_t CMPM5;
  volatile uint32_t CMPMUPD5;
  volatile uint32_t CMPV6;
  volatile uint32_t CMPVUPD6;
  volatile uint32_t CMPM6;
  volatile uint32_t CMPMUPD6;
  volatile uint32_t CMPV7;
  volatile uint32_t CMPVUPD7;
  volatile uint32_t CMPM7;
  volatile uint32_t CMPMUPD7;
  volatile uint32_t RESERVED_1B0[20];
  volatile uint32_t CMR0;
  volatile uint32_t CDTY0;
  volatile uint32_t CDTYUPD0;
  volatile uint32_t CPRD0;
  volatile uint32_t CPRDUPD0;
  volatile uint32_t CCNT0;
  volatile uint32_t DT0;
  volatile uint32_t DTUPD0;
  volatile uint32_t CMR1;
  volatile uint32_t CDTY1;
  volatile uint32_t CDTYUPD1;
  volatile uint32_t CPRD1;
  volatile uint32_t CPRDUPD1;
  volatile uint32_t CCNT1;
  volatile uint32_t DT1;
  volatile uint32_t DTUPD1;
  volatile uint32_t CMR2;
  volatile uint32_t CDTY2;
  volatile uint32_t CDTYUPD2;
  volatile uint32_t CPRD2;
  volatile uint32_t CPRDUPD2;
  volatile uint32_t CCNT2;
  volatile uint32_t DT2;
  volatile uint32_t DTUPD2;
  volatile uint32_t CMR3;
  volatile uint32_t CDTY3;
  volatile uint32_t CDTYUPD3;
  volatile uint32_t CPRD3;
  volatile uint32_t CPRDUPD3;
  volatile uint32_t CCNT3;
  volatile uint32_t DT3;
  volatile uint32_t DTUPD3;
} zl_pwm_t;

#define ZL_PWM ((zl_pwm_t *)0x40020000u)
typedef struct {
  union {
    volatile uint32_t CR;
    volatile uint32_t CR_SPI_MODE;
  };
  union {
    volatile uint32_t MR;
    volatile uint32_t MR_SPI_MODE;
  };
  union {
    volatile uint32_t IER;
    volatile uint32_t IER_SPI_MODE;
  };
  union {
    volatile uint32_t IDR;
    volatile uint32_t IDR_SPI_MODE;
  };
  union {
    volatile uint32_t IMR;
    volatile uint32_t IMR_SPI_MODE;
  };
  union {
    volatile uint32_t CSR;
    volatile uint32_t CSR_SPI_MODE;
  };
  volatile uint32_t RHR;
  volatile uint32_t THR;
  volatile uint32_t BRGR;
  volatile uint32_t RTOR;
  volatile uint32_t TTGR;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t FIDI;
  volatile uint32_t NER;
  volatile uint32_t RESERVED_48;
  volatile uint32_t IF;
  volatile uint32_t MAN;
  volatile uint32_t RESERVED_54[36];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[4];
  volatile uint32_t VERSION;
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40024000u)
#define ZL_USART1 ((zl_usart0_t *)0x40028000u)
typedef struct {
  volatile uint32_t FRM_NUM;
  volatile uint32_t GLB_STAT;
  volatile uint32_t FADDR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t RST_EP;
  volatile uint32_t RESERVED_2C;
  union {
    volatile uint32_t CSR_0_;
    volatile uint32_t CSR0_ISOENDPT;
  };
  volatile uint32_t CSR_1_;
  volatile uint32_t CSR_2_;
  volatile uint32_t CSR_3_;
  volatile uint32_t CSR_4_;
  volatile uint32_t CSR_5_;
  volatile uint32_t CSR_6_;
  volatile uint32_t CSR_7_;
  volatile uint32_t FDR_0_;
  volatile uint32_t FDR_1_;
  volatile uint32_t FDR_2_;
  volatile uint32_t FDR_3_;
  volatile uint32_t FDR_4_;
  volatile uint32_t FDR_5_;
  volatile uint32_t FDR_6_;
  volatile uint32_t FDR_7_;
  volatile uint32_t RESERVED_70;
  volatile uint32_t TXVC;
} zl_udp_t;

#define ZL_UDP ((zl_udp_t *)0x40034000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t SEQR1;
  volatile uint32_t SEQR2;
  volatile uint32_t CHER;
  volatile uint32_t CHDR;
  volatile uint32_t CHSR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t LCDR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t RESERVED_34[2];
  volatile uint32_t OVER;
  volatile uint32_t EMR;
  volatile uint32_t CWR;
  volatile uint32_t CGR;
  volatile uint32_t COR;
  volatile uint32_t CDR_0_;
  volatile uint32_t CDR_1_;
  volatile uint32_t CDR_2_;
  volatile uint32_t CDR_3_;
  volatile uint32_t CDR_4_;
  volatile uint32_t CDR_5_;
  volatile uint32_t CDR_6_;
  volatile uint32_t CDR_7_;
  volatile uint32_t CDR_8_;
  volatile uint32_t CDR_9_;
  volatile uint32_t RESERVED_78[7];
  volatile uint32_t ACR;
  volatile uint32_t RESERVED_98[19];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t RESERVED_108[2];
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t RESERVED_118[2];
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x40038000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t CHER;
  volatile uint32_t CHDR;
  volatile uint32_t CHSR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CDR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t RESERVED_34[24];
  volatile uint32_t ACR;
  volatile uint32_t RESERVED_98[19];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[7];
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RESERVED_110[2];
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_dacc_t;

#define ZL_DACC ((zl_dacc_t *)0x4003C000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t RESERVED_8[7];
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t RESERVED_34[24];
  volatile uint32_t ACR;
  volatile uint32_t RESERVED_98[19];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_acc_t;

#define ZL_ACC ((zl_acc_t *)0x40040000u)
typedef struct {
  volatile uint32_t DSCR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t DMA_EN;
  volatile uint32_t DMA_DIS;
  volatile uint32_t DMA_SR;
  volatile uint32_t DMA_IER;
  volatile uint32_t DMA_IDR;
  volatile uint32_t DMA_IMR;
  volatile uint32_t DMA_ISR;
  volatile uint32_t RESERVED_24[4];
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
} zl_crccu_t;

#define ZL_CRCCU ((zl_crccu_t *)0x40044000u)
typedef struct {
  volatile uint32_t TYPE;
  volatile uint32_t CFG;
  volatile uint32_t CTRL;
  volatile uint32_t SR;
  volatile uint32_t RESERVED_10[4];
  volatile uint32_t MAINT0;
  volatile uint32_t MAINT1;
  volatile uint32_t MCFG;
  volatile uint32_t MEN;
  volatile uint32_t MCTRL;
  volatile uint32_t MSR;
} zl_cmcc_t;

#define ZL_CMCC ((zl_cmcc_t *)0x4007C000u)
typedef struct {
  volatile uint32_t MATRIX_MCFG_0_;
  volatile uint32_t MATRIX_MCFG_1_;
  volatile uint32_t MATRIX_MCFG_2_;
  volatile uint32_t MATRIX_MCFG_3_;
  volatile uint32_t RESERVED_10[12];
  volatile uint32_t MATRIX_SCFG_0_;
  volatile uint32_t MATRIX_SCFG_1_;
  volatile uint32_t MATRIX_SCFG_2_;
  volatile uint32_t MATRIX_SCFG_3_;
  volatile uint32_t MATRIX_SCFG_4_;
  volatile uint32_t RESERVED_54[11];
  volatile uint32_t MATRIX_PRAS0;
  volatile uint32_t RESERVED_84;
  volatile uint32_t MATRIX_PRAS1;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t MATRIX_PRAS2;
  volatile uint32_t RESERVED_94;
  volatile uint32_t MATRIX_PRAS3;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t MATRIX_PRAS4;
  volatile uint32_t RESERVED_A4[28];
  volatile uint32_t CCFG_SYSIO;
  volatile uint32_t RESERVED_118;
  volatile uint32_t CCFG_SMCNFCS;
  volatile uint32_t RESERVED_120[49];
  volatile uint32_t MATRIX_WPMR;
  volatile uint32_t MATRIX_WPSR;
} zl_matrix_t;

#define ZL_MATRIX ((zl_matrix_t *)0x400E0200u)
typedef struct {
  volatile uint32_t PMC_SCER;
  volatile uint32_t PMC_SCDR;
  volatile uint32_t PMC_SCSR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t PMC_PCER0;
  volatile uint32_t PMC_PCDR0;
  volatile uint32_t PMC_PCSR0;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CKGR_MOR;
  volatile uint32_t CKGR_MCFR;
  volatile uint32_t CKGR_PLLAR;
  volatile uint32_t CKGR_PLLBR;
  volatile uint32_t PMC_MCKR;
  volatile uint32_t RESERVED_34;
  volatile uint32_t PMC_USB;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t PMC_PCK_0_;
  volatile uint32_t PMC_PCK_1_;
  volatile uint32_t PMC_PCK_2_;
  volatile uint32_t RESERVED_4C[5];
  volatile uint32_t PMC_IER;
  volatile uint32_t PMC_IDR;
  volatile uint32_t PMC_SR;
  volatile uint32_t PMC_IMR;
  volatile uint32_t PMC_FSMR;
  volatile uint32_t PMC_FSPR;
  volatile uint32_t PMC_FOCR;
  volatile uint32_t RESERVED_7C[26];
  volatile uint32_t PMC_WPMR;
  volatile uint32_t PMC_WPSR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t PMC_PCER1;
  volatile uint32_t PMC_PCDR1;
  volatile uint32_t PMC_PCSR1;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t PMC_OCR;
} zl_pmc_t;

#define ZL_PMC ((zl_pmc_t *)0x400E0400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t SR;
  volatile uint32_t RHR;
  volatile uint32_t THR;
  volatile uint32_t BRGR;
  volatile uint32_t RESERVED_24[55];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_uart0_t;

#define ZL_UART0 ((zl_uart0_t *)0x400E0600u)
typedef struct {
  volatile uint32_t CIDR;
  volatile uint32_t EXID;
} zl_chipid_t;

#define ZL_CHIPID ((zl_chipid_t *)0x400E0740u)
#define ZL_UART1 ((zl_uart0_t *)0x400E0800u)
typedef struct {
  volatile uint32_t FMR;
  volatile uint32_t FCR;
  volatile uint32_t FSR;
  volatile uint32_t FRR;
} zl_efc0_t;

#define ZL_EFC0 ((zl_efc0_t *)0x400E0A00u)
#define ZL_EFC1 ((zl_efc0_t *)0x400E0C00u)
typedef struct {
  volatile uint32_t PER;
  volatile uint32_t PDR;
  volatile uint32_t PSR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OER;
  volatile uint32_t ODR;
  volatile uint32_t OSR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t IFER;
  volatile uint32_t IFDR;
  volatile uint32_t IFSR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SODR;
  volatile uint32_t CODR;
  volatile uint32_t ODSR;
  volatile uint32_t PDSR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t MDER;
  volatile uint32_t MDDR;
  volatile uint32_t MDSR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t PUDR;
  volatile uint32_t PUER;
  volatile uint32_t PUSR;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t ABCDSR_0_;
  volatile uint32_t ABCDSR_1_;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t IFSCDR;
  volatile uint32_t IFSCER;
  volatile uint32_t IFSCSR;
  volatile uint32_t SCDR;
  volatile uint32_t PPDDR;
  volatile uint32_t PPDER;
  volatile uint32_t PPDSR;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t OWER;
  volatile uint32_t OWDR;
  volatile uint32_t OWSR;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t AIMER;
  volatile uint32_t AIMDR;
  volatile uint32_t AIMMR;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t ESR;
  volatile uint32_t LSR;
  volatile uint32_t ELSR;
  volatile uint32_t RESERVED_CC;
  volatile uint32_t FELLSR;
  volatile uint32_t REHLSR;
  volatile uint32_t FRLHSR;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t LOCKSR;
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t SCHMITT;
  volatile uint32_t RESERVED_104[19];
  volatile uint32_t PCMR;
  volatile uint32_t PCIER;
  volatile uint32_t PCIDR;
  volatile uint32_t PCIMR;
  volatile uint32_t PCISR;
  volatile uint32_t PCRHR;
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t RESERVED_170[2];
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t RESERVED_180[2];
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_pioa_t;

#define ZL_PIOA ((zl_pioa_t *)0x400E0E00u)
typedef struct {
  volatile uint32_t PER;
  volatile uint32_t PDR;
  volatile uint32_t PSR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OER;
  volatile uint32_t ODR;
  volatile uint32_t OSR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t IFER;
  volatile uint32_t IFDR;
  volatile uint32_t IFSR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SODR;
  volatile uint32_t CODR;
  volatile uint32_t ODSR;
  volatile uint32_t PDSR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t MDER;
  volatile uint32_t MDDR;
  volatile uint32_t MDSR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t PUDR;
  volatile uint32_t PUER;
  volatile uint32_t PUSR;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t ABCDSR_0_;
  volatile uint32_t ABCDSR_1_;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t IFSCDR;
  volatile uint32_t IFSCER;
  volatile uint32_t IFSCSR;
  volatile uint32_t SCDR;
  volatile uint32_t PPDDR;
  volatile uint32_t PPDER;
  volatile uint32_t PPDSR;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t OWER;
  volatile uint32_t OWDR;
  volatile uint32_t OWSR;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t AIMER;
  volatile uint32_t AIMDR;
  volatile uint32_t AIMMR;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t ESR;
  volatile uint32_t LSR;
  volatile uint32_t ELSR;
  volatile uint32_t RESERVED_CC;
  volatile uint32_t FELLSR;
  volatile uint32_t REHLSR;
  volatile uint32_t FRLHSR;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t LOCKSR;
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t SCHMITT;
  volatile uint32_t RESERVED_104[19];
  volatile uint32_t PCMR;
  volatile uint32_t PCIER;
  volatile uint32_t PCIDR;
  volatile uint32_t PCIMR;
  volatile uint32_t PCISR;
  volatile uint32_t PCRHR;
} zl_piob_t;

#define ZL_PIOB ((zl_piob_t *)0x400E1000u)
#define ZL_PIOC ((zl_piob_t *)0x400E1200u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t MR;
} zl_rstc_t;

#define ZL_RSTC ((zl_rstc_t *)0x400E1400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SMMR;
  volatile uint32_t MR;
  volatile uint32_t WUMR;
  volatile uint32_t WUIR;
  volatile uint32_t SR;
} zl_supc_t;

#define ZL_SUPC ((zl_supc_t *)0x400E1410u)
typedef struct {
  volatile uint32_t MR;
  volatile uint32_t AR;
  volatile uint32_t VR;
  volatile uint32_t SR;
} zl_rtt_t;

#define ZL_RTT ((zl_rtt_t *)0x400E1430u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t SR;
} zl_wdt_t;

#define ZL_WDT ((zl_wdt_t *)0x400E1450u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t TIMR;
  volatile uint32_t CALR;
  volatile uint32_t TIMALR;
  volatile uint32_t CALALR;
  volatile uint32_t SR;
  volatile uint32_t SCCR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t VER;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x400E1460u)
typedef struct {
  volatile uint32_t GPBR_0_;
  volatile uint32_t GPBR_1_;
  volatile uint32_t GPBR_2_;
  volatile uint32_t GPBR_3_;
  volatile uint32_t GPBR_4_;
  volatile uint32_t GPBR_5_;
  volatile uint32_t GPBR_6_;
  volatile uint32_t GPBR_7_;
} zl_gpbr_t;

#define ZL_GPBR ((zl_gpbr_t *)0x400E1490u)

#endif /* ZL_CHIP_REGISTERS_H */
