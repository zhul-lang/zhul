/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32F765（CPU CM7，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x50060800u)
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

#define ZL_HASH ((zl_hash_t *)0x50060400u)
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

#define ZL_CRYP ((zl_cryp_t *)0x50060000u)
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

#define ZL_DCMI ((zl_dcmi_t *)0x50050000u)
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

#define ZL_FMC ((zl_fmc_t *)0xA0000000u)
typedef struct {
  volatile uint32_t DBGMCU_IDCODE;
  volatile uint32_t DBGMCU_CR;
  volatile uint32_t DBGMCU_APB1_FZ;
  volatile uint32_t DBGMCU_APB2_FZ;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0xE0042000u)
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
} zl_dma2_t;

#define ZL_DMA2 ((zl_dma2_t *)0x40026400u)
#define ZL_DMA1 ((zl_dma2_t *)0x40026000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t PLLCFGR;
  volatile uint32_t CFGR;
  volatile uint32_t CIR;
  volatile uint32_t AHB1RSTR;
  volatile uint32_t AHB2RSTR;
  volatile uint32_t AHB3RSTR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t APB1RSTR;
  volatile uint32_t APB2RSTR;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t AHB1ENR;
  volatile uint32_t AHB2ENR;
  volatile uint32_t AHB3ENR;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t APB1ENR;
  volatile uint32_t APB2ENR;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t AHB1LPENR;
  volatile uint32_t AHB2LPENR;
  volatile uint32_t AHB3LPENR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t APB1LPENR;
  volatile uint32_t APB2LPENR;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t BDCR;
  volatile uint32_t CSR;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t SSCGR;
  volatile uint32_t PLLI2SCFGR;
  volatile uint32_t PLLSAICFGR;
  volatile uint32_t DKCFGR1;
  volatile uint32_t DKCFGR2;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40023800u)
typedef struct {
  volatile uint32_t MODER;
  volatile uint32_t OTYPER;
  volatile uint32_t GPIOB_OSPEEDR;
  volatile uint32_t PUPDR;
  volatile uint32_t IDR;
  volatile uint32_t ODR;
  volatile uint32_t BSRR;
  volatile uint32_t LCKR;
  volatile uint32_t AFRL;
  volatile uint32_t AFRH;
  volatile uint32_t BRR;
} zl_gpiod_t;

#define ZL_GPIOD ((zl_gpiod_t *)0x40020C00u)
#define ZL_GPIOC ((zl_gpiod_t *)0x40020800u)
#define ZL_GPIOK ((zl_gpiod_t *)0x40022800u)
#define ZL_GPIOJ ((zl_gpiod_t *)0x40022400u)
#define ZL_GPIOI ((zl_gpiod_t *)0x40022000u)
#define ZL_GPIOH ((zl_gpiod_t *)0x40021C00u)
#define ZL_GPIOG ((zl_gpiod_t *)0x40021800u)
#define ZL_GPIOF ((zl_gpiod_t *)0x40021400u)
#define ZL_GPIOE ((zl_gpiod_t *)0x40021000u)
#define ZL_GPIOB ((zl_gpiod_t *)0x40020400u)
#define ZL_GPIOA ((zl_gpiod_t *)0x40020000u)
typedef struct {
  volatile uint32_t MEMRM;
  volatile uint32_t PMC;
  volatile uint32_t EXTICR1;
  volatile uint32_t EXTICR2;
  volatile uint32_t EXTICR3;
  volatile uint32_t EXTICR4;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t CMPCR;
} zl_syscfg_t;

#define ZL_SYSCFG ((zl_syscfg_t *)0x40013800u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SR;
  volatile uint32_t DR;
  volatile uint32_t CRCPR;
  volatile uint32_t RXCRCR;
  volatile uint32_t TXCRCR;
  volatile uint32_t I2SCFGR;
  volatile uint32_t I2SPR;
} zl_spi1_t;

#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
#define ZL_SPI2 ((zl_spi1_t *)0x40003800u)
#define ZL_SPI4 ((zl_spi1_t *)0x40013400u)
#define ZL_SPI5 ((zl_spi1_t *)0x40015000u)
#define ZL_SPI3 ((zl_spi1_t *)0x40003C00u)
#define ZL_SPI6 ((zl_spi1_t *)0x40015400u)
typedef struct {
  volatile uint32_t SR;
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SMPR1;
  volatile uint32_t SMPR2;
  volatile uint32_t JOFR1;
  volatile uint32_t JOFR2;
  volatile uint32_t JOFR3;
  volatile uint32_t JOFR4;
  volatile uint32_t HTR;
  volatile uint32_t LTR;
  volatile uint32_t SQR1;
  volatile uint32_t SQR2;
  volatile uint32_t SQR3;
  volatile uint32_t JSQR;
  volatile uint32_t JDR1;
  volatile uint32_t JDR2;
  volatile uint32_t JDR3;
  volatile uint32_t JDR4;
  volatile uint32_t DR;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x40012000u)
#define ZL_ADC2 ((zl_adc1_t *)0x40012100u)
#define ZL_ADC3 ((zl_adc1_t *)0x40012200u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SWTRIGR;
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
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CSR1;
  volatile uint32_t CR2;
  volatile uint32_t CSR2;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
typedef struct {
  volatile uint32_t KR;
  volatile uint32_t PR;
  volatile uint32_t RLR;
  volatile uint32_t SR;
  volatile uint32_t WINR;
} zl_iwdg_t;

#define ZL_IWDG ((zl_iwdg_t *)0x40003000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFR;
  volatile uint32_t SR;
} zl_wwdg_t;

#define ZL_WWDG ((zl_wwdg_t *)0x40002C00u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t CCR;
  volatile uint32_t CDR;
} zl_c_adc_t;

#define ZL_C_ADC ((zl_c_adc_t *)0x40012300u)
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
} zl_tim1_t;

#define ZL_TIM1 ((zl_tim1_t *)0x40010000u)
#define ZL_TIM8 ((zl_tim1_t *)0x40010400u)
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
  volatile uint32_t OR1;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t OR2;
} zl_tim2_t;

#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
#define ZL_TIM3 ((zl_tim2_t *)0x40000400u)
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
} zl_tim4_t;

#define ZL_TIM4 ((zl_tim4_t *)0x40000800u)
#define ZL_TIM5 ((zl_tim4_t *)0x40000C00u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t RESERVED_4;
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
} zl_tim9_t;

#define ZL_TIM9 ((zl_tim9_t *)0x40014000u)
#define ZL_TIM12 ((zl_tim9_t *)0x40001800u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t RESERVED_4;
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
  volatile uint32_t RESERVED_38[6];
  volatile uint32_t OR;
} zl_tim10_t;

#define ZL_TIM10 ((zl_tim10_t *)0x40014400u)
#define ZL_TIM11 ((zl_tim10_t *)0x40014800u)
#define ZL_TIM13 ((zl_tim10_t *)0x40001C00u)
#define ZL_TIM14 ((zl_tim10_t *)0x40002000u)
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
  volatile uint32_t MACCR;
  volatile uint32_t MACFFR;
  volatile uint32_t MACHTHR;
  volatile uint32_t MACHTLR;
  volatile uint32_t MACMIIAR;
  volatile uint32_t MACMIIDR;
  volatile uint32_t MACFCR;
  volatile uint32_t MACVLANTR;
  volatile uint32_t RESERVED_20[3];
  volatile uint32_t MACPMTCSR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t MACDBGR;
  volatile uint32_t MACSR;
  volatile uint32_t MACIMR;
  volatile uint32_t MACA0HR;
  volatile uint32_t MACA0LR;
  volatile uint32_t MACA1HR;
  volatile uint32_t MACA1LR;
  volatile uint32_t MACA2HR;
  volatile uint32_t MACA2LR;
  volatile uint32_t MACA3HR;
  volatile uint32_t MACA3LR;
  volatile uint32_t MACRWUFFER;
} zl_ethernet_mac_t;

#define ZL_Ethernet_MAC ((zl_ethernet_mac_t *)0x40028000u)
typedef struct {
  volatile uint32_t MMCCR;
  volatile uint32_t MMCRIR;
  volatile uint32_t MMCTIR;
  volatile uint32_t MMCRIMR;
  volatile uint32_t MMCTIMR;
  volatile uint32_t RESERVED_14[14];
  volatile uint32_t MMCTGFSCCR;
  volatile uint32_t MMCTGFMSCCR;
  volatile uint32_t RESERVED_54[5];
  volatile uint32_t MMCTGFCR;
  volatile uint32_t RESERVED_6C[10];
  volatile uint32_t MMCRFCECR;
  volatile uint32_t MMCRFAECR;
  volatile uint32_t RESERVED_9C[10];
  volatile uint32_t MMCRGUFCR;
} zl_ethernet_mmc_t;

#define ZL_Ethernet_MMC ((zl_ethernet_mmc_t *)0x40028100u)
typedef struct {
  volatile uint32_t PTPTSCR;
  volatile uint32_t PTPSSIR;
  volatile uint32_t PTPTSHR;
  volatile uint32_t PTPTSLR;
  volatile uint32_t PTPTSHUR;
  volatile uint32_t PTPTSLUR;
  volatile uint32_t PTPTSAR;
  volatile uint32_t PTPTTHR;
  volatile uint32_t PTPTTLR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t PTPTSSR;
  volatile uint32_t PTPPPSCR;
} zl_ethernet_ptp_t;

#define ZL_Ethernet_PTP ((zl_ethernet_ptp_t *)0x40028700u)
typedef struct {
  volatile uint32_t DMABMR;
  volatile uint32_t DMATPDR;
  volatile uint32_t DMARPDR;
  volatile uint32_t DMARDLAR;
  volatile uint32_t DMATDLAR;
  volatile uint32_t DMASR;
  volatile uint32_t DMAOMR;
  volatile uint32_t DMAIER;
  volatile uint32_t DMAMFBOCR;
  volatile uint32_t DMARSWTR;
  volatile uint32_t RESERVED_28[8];
  volatile uint32_t DMACHTDR;
  volatile uint32_t DMACHRDR;
  volatile uint32_t DMACHTBAR;
  volatile uint32_t DMACHRBAR;
} zl_ethernet_dma_t;

#define ZL_Ethernet_DMA ((zl_ethernet_dma_t *)0x40029000u)
typedef struct {
  volatile uint32_t DR;
  volatile uint32_t IDR;
  volatile uint32_t CR;
  volatile uint32_t INIT;
  volatile uint32_t POL;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t MSR;
  volatile uint32_t TSR;
  volatile uint32_t RF0R;
  volatile uint32_t RF1R;
  volatile uint32_t IER;
  volatile uint32_t ESR;
  volatile uint32_t BTR;
  volatile uint32_t RESERVED_20[88];
  volatile uint32_t TI0R;
  volatile uint32_t TDT0R;
  volatile uint32_t TDL0R;
  volatile uint32_t TDH0R;
  volatile uint32_t TI1R;
  volatile uint32_t TDT1R;
  volatile uint32_t TDL1R;
  volatile uint32_t TDH1R;
  volatile uint32_t TI2R;
  volatile uint32_t TDT2R;
  volatile uint32_t TDL2R;
  volatile uint32_t TDH2R;
  volatile uint32_t RI0R;
  volatile uint32_t RDT0R;
  volatile uint32_t RDL0R;
  volatile uint32_t RDH0R;
  volatile uint32_t RI1R;
  volatile uint32_t RDT1R;
  volatile uint32_t RDL1R;
  volatile uint32_t RDH1R;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t FMR;
  volatile uint32_t FM1R;
  volatile uint32_t RESERVED_208;
  volatile uint32_t FS1R;
  volatile uint32_t RESERVED_210;
  volatile uint32_t FFA1R;
  volatile uint32_t RESERVED_218;
  volatile uint32_t FA1R;
  volatile uint32_t RESERVED_220[8];
  volatile uint32_t F0R1;
  volatile uint32_t F0R2;
  volatile uint32_t F1R1;
  volatile uint32_t F1R2;
  volatile uint32_t F2R1;
  volatile uint32_t F2R2;
  volatile uint32_t F3R1;
  volatile uint32_t F3R2;
  volatile uint32_t F4R1;
  volatile uint32_t F4R2;
  volatile uint32_t F5R1;
  volatile uint32_t F5R2;
  volatile uint32_t F6R1;
  volatile uint32_t F6R2;
  volatile uint32_t F7R1;
  volatile uint32_t F7R2;
  volatile uint32_t F8R1;
  volatile uint32_t F8R2;
  volatile uint32_t F9R1;
  volatile uint32_t F9R2;
  volatile uint32_t F10R1;
  volatile uint32_t F10R2;
  volatile uint32_t F11R1;
  volatile uint32_t F11R2;
  volatile uint32_t F12R1;
  volatile uint32_t F12R2;
  volatile uint32_t F13R1;
  volatile uint32_t F13R2;
  volatile uint32_t F14R1;
  volatile uint32_t F14R2;
  volatile uint32_t F15R1;
  volatile uint32_t F15R2;
  volatile uint32_t F16R1;
  volatile uint32_t F16R2;
  volatile uint32_t F17R1;
  volatile uint32_t F17R2;
  volatile uint32_t F18R1;
  volatile uint32_t F18R2;
  volatile uint32_t F19R1;
  volatile uint32_t F19R2;
  volatile uint32_t F20R1;
  volatile uint32_t F20R2;
  volatile uint32_t F21R1;
  volatile uint32_t F21R2;
  volatile uint32_t F22R1;
  volatile uint32_t F22R2;
  volatile uint32_t F23R1;
  volatile uint32_t F23R2;
  volatile uint32_t F24R1;
  volatile uint32_t F24R2;
  volatile uint32_t F25R1;
  volatile uint32_t F25R2;
  volatile uint32_t F26R1;
  volatile uint32_t F26R2;
  volatile uint32_t F27R1;
  volatile uint32_t F27R2;
} zl_can1_t;

#define ZL_CAN1 ((zl_can1_t *)0x40006400u)
#define ZL_CAN2 ((zl_can1_t *)0x40006800u)
#define ZL_CAN3 ((zl_can1_t *)0x40003400u)
typedef struct {
  volatile uint32_t ACR;
  volatile uint32_t KEYR;
  volatile uint32_t OPTKEYR;
  volatile uint32_t SR;
  volatile uint32_t CR;
  volatile uint32_t OPTCR;
  volatile uint32_t OPTCR1;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40023C00u)
typedef struct {
  volatile uint32_t IMR;
  volatile uint32_t EMR;
  volatile uint32_t RTSR;
  volatile uint32_t FTSR;
  volatile uint32_t SWIER;
  volatile uint32_t PR;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40013C00u)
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

#define ZL_LTDC ((zl_ltdc_t *)0x40016800u)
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
} zl_sai1_t;

#define ZL_SAI1 ((zl_sai1_t *)0x40015800u)
#define ZL_SAI2 ((zl_sai1_t *)0x40015C00u)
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
  volatile uint32_t RESERVED_50[236];
  volatile uint32_t FGCLUT;
  volatile uint32_t RESERVED_404[255];
  volatile uint32_t BGCLUT;
} zl_dma2d_t;

#define ZL_DMA2D ((zl_dma2d_t *)0x4002B000u)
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

#define ZL_QUADSPI ((zl_quadspi_t *)0xA0001000u)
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
  volatile uint32_t CR;
  volatile uint32_t IMR;
  volatile uint32_t SR;
  volatile uint32_t IFCR;
  volatile uint32_t DR;
  volatile uint32_t CSR;
  volatile uint32_t DIR;
} zl_spdif_rx_t;

#define ZL_SPDIF_RX ((zl_spdif_rx_t *)0x40004000u)
typedef struct {
  volatile uint32_t POWER;
  volatile uint32_t CLKCR;
  volatile uint32_t ARG;
  volatile uint32_t CMD;
  volatile uint32_t RESPCMD;
  volatile uint32_t RESP1;
  volatile uint32_t RESP2;
  volatile uint32_t RESP3;
  volatile uint32_t RESP4;
  volatile uint32_t DTIMER;
  volatile uint32_t DLEN;
  volatile uint32_t DCTRL;
  volatile uint32_t DCOUNT;
  volatile uint32_t STA;
  volatile uint32_t ICR;
  volatile uint32_t MASK;
  volatile uint32_t RESERVED_40[2];
  volatile uint32_t FIFOCNT;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t FIFO;
} zl_sdmmc1_t;

#define ZL_SDMMC1 ((zl_sdmmc1_t *)0x40012C00u)
#define ZL_SDMMC2 ((zl_sdmmc1_t *)0x40011C00u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
  volatile uint32_t CFGR;
  volatile uint32_t CR;
  volatile uint32_t CMP;
  volatile uint32_t ARR;
  volatile uint32_t CNT;
} zl_lptim1_t;

#define ZL_LPTIM1 ((zl_lptim1_t *)0x40002400u)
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
#define ZL_I2C4 ((zl_i2c1_t *)0x40006000u)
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

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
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
} zl_usart6_t;

#define ZL_USART6 ((zl_usart6_t *)0x40011400u)
#define ZL_USART1 ((zl_usart6_t *)0x40011000u)
#define ZL_USART3 ((zl_usart6_t *)0x40004800u)
#define ZL_USART2 ((zl_usart6_t *)0x40004400u)
#define ZL_UART5 ((zl_usart6_t *)0x40005000u)
#define ZL_UART4 ((zl_usart6_t *)0x40004C00u)
#define ZL_UART8 ((zl_usart6_t *)0x40007C00u)
#define ZL_UART7 ((zl_usart6_t *)0x40007800u)
typedef struct {
  volatile uint32_t OTG_FS_GOTGCTL;
  volatile uint32_t OTG_FS_GOTGINT;
  volatile uint32_t OTG_FS_GAHBCFG;
  volatile uint32_t OTG_FS_GUSBCFG;
  volatile uint32_t OTG_FS_GRSTCTL;
  volatile uint32_t OTG_FS_GINTSTS;
  volatile uint32_t OTG_FS_GINTMSK;
  union {
    volatile uint32_t OTG_FS_GRXSTSR_Device;
    volatile uint32_t OTG_FS_GRXSTSR_Host;
  };
  union {
    volatile uint32_t OTG_FS_GRXSTSP_Device;
    volatile uint32_t OTG_FS_GRXSTSP_Host;
  };
  volatile uint32_t OTG_FS_GRXFSIZ;
  union {
    volatile uint32_t OTG_FS_DIEPTXF0_Device;
    volatile uint32_t OTG_FS_HNPTXFSIZ_Host;
  };
  volatile uint32_t OTG_FS_HNPTXSTS;
  volatile uint32_t OTG_FS_GI2CCTL;
  volatile uint32_t RESERVED_34;
  volatile uint32_t OTG_FS_GCCFG;
  volatile uint32_t OTG_FS_CID;
  volatile uint32_t RESERVED_40[5];
  volatile uint32_t OTG_FS_GLPMCFG;
  volatile uint32_t OTG_FS_GPWRDN;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t OTG_FS_GADPCTL;
  volatile uint32_t RESERVED_64[39];
  volatile uint32_t OTG_FS_HPTXFSIZ;
  volatile uint32_t OTG_FS_DIEPTXF1;
  volatile uint32_t OTG_FS_DIEPTXF2;
  volatile uint32_t OTG_FS_DIEPTXF3;
  volatile uint32_t OTG_FS_DIEPTXF4;
  volatile uint32_t OTG_FS_DIEPTXF5;
} zl_otg_fs_global_t;

#define ZL_OTG_FS_GLOBAL ((zl_otg_fs_global_t *)0x50000000u)
typedef struct {
  volatile uint32_t OTG_FS_HCFG;
  volatile uint32_t OTG_FS_HFIR;
  volatile uint32_t OTG_FS_HFNUM;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OTG_FS_HPTXSTS;
  volatile uint32_t OTG_FS_HAINT;
  volatile uint32_t OTG_FS_HAINTMSK;
  volatile uint32_t RESERVED_1C[9];
  volatile uint32_t OTG_FS_HPRT;
  volatile uint32_t RESERVED_44[47];
  volatile uint32_t OTG_FS_HCCHAR0;
  volatile uint32_t RESERVED_104;
  volatile uint32_t OTG_FS_HCINT0;
  volatile uint32_t OTG_FS_HCINTMSK0;
  volatile uint32_t OTG_FS_HCTSIZ0;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t OTG_FS_HCCHAR1;
  volatile uint32_t RESERVED_124;
  volatile uint32_t OTG_FS_HCINT1;
  volatile uint32_t OTG_FS_HCINTMSK1;
  volatile uint32_t OTG_FS_HCTSIZ1;
  volatile uint32_t RESERVED_134[3];
  volatile uint32_t OTG_FS_HCCHAR2;
  volatile uint32_t RESERVED_144;
  volatile uint32_t OTG_FS_HCINT2;
  volatile uint32_t OTG_FS_HCINTMSK2;
  volatile uint32_t OTG_FS_HCTSIZ2;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t OTG_FS_HCCHAR3;
  volatile uint32_t RESERVED_164;
  volatile uint32_t OTG_FS_HCINT3;
  volatile uint32_t OTG_FS_HCINTMSK3;
  volatile uint32_t OTG_FS_HCTSIZ3;
  volatile uint32_t RESERVED_174[3];
  volatile uint32_t OTG_FS_HCCHAR4;
  volatile uint32_t RESERVED_184;
  volatile uint32_t OTG_FS_HCINT4;
  volatile uint32_t OTG_FS_HCINTMSK4;
  volatile uint32_t OTG_FS_HCTSIZ4;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t OTG_FS_HCCHAR5;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t OTG_FS_HCINT5;
  volatile uint32_t OTG_FS_HCINTMSK5;
  volatile uint32_t OTG_FS_HCTSIZ5;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t OTG_FS_HCCHAR6;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t OTG_FS_HCINT6;
  volatile uint32_t OTG_FS_HCINTMSK6;
  volatile uint32_t OTG_FS_HCTSIZ6;
  volatile uint32_t RESERVED_1D4[3];
  volatile uint32_t OTG_FS_HCCHAR7;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t OTG_FS_HCINT7;
  volatile uint32_t OTG_FS_HCINTMSK7;
  volatile uint32_t OTG_FS_HCTSIZ7;
  volatile uint32_t OTG_FS_HCCHAR8;
  volatile uint32_t OTG_FS_HCINT8;
  volatile uint32_t OTG_FS_HCINTMSK8;
  volatile uint32_t OTG_FS_HCTSIZ8;
  volatile uint32_t OTG_FS_HCCHAR9;
  volatile uint32_t OTG_FS_HCINT9;
  volatile uint32_t OTG_FS_HCINTMSK9;
  volatile uint32_t OTG_FS_HCTSIZ9;
  volatile uint32_t OTG_FS_HCCHAR10;
  volatile uint32_t OTG_FS_HCINT10;
  volatile uint32_t OTG_FS_HCINTMSK10;
  volatile uint32_t OTG_FS_HCTSIZ10;
  volatile uint32_t OTG_FS_HCCHAR11;
  volatile uint32_t OTG_FS_HCINT11;
  volatile uint32_t OTG_FS_HCINTMSK11;
  volatile uint32_t OTG_FS_HCTSIZ11;
} zl_otg_fs_host_t;

#define ZL_OTG_FS_HOST ((zl_otg_fs_host_t *)0x50000400u)
typedef struct {
  volatile uint32_t OTG_FS_DCFG;
  volatile uint32_t OTG_FS_DCTL;
  volatile uint32_t OTG_FS_DSTS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OTG_FS_DIEPMSK;
  volatile uint32_t OTG_FS_DOEPMSK;
  volatile uint32_t OTG_FS_DAINT;
  volatile uint32_t OTG_FS_DAINTMSK;
  volatile uint32_t RESERVED_20[2];
  volatile uint32_t OTG_FS_DVBUSDIS;
  volatile uint32_t OTG_FS_DVBUSPULSE;
  volatile uint32_t RESERVED_30;
  volatile uint32_t OTG_FS_DIEPEMPMSK;
  volatile uint32_t RESERVED_38[50];
  volatile uint32_t OTG_FS_DIEPCTL0;
  volatile uint32_t RESERVED_104;
  volatile uint32_t OTG_FS_DIEPINT0;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t OTG_FS_DIEPTSIZ0;
  volatile uint32_t RESERVED_114;
  volatile uint32_t OTG_FS_DTXFSTS0;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t OTG_FS_DIEPCTL1;
  volatile uint32_t RESERVED_124;
  volatile uint32_t OTG_FS_DIEPINT1;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t OTG_FS_DIEPTSIZ1;
  volatile uint32_t RESERVED_134;
  volatile uint32_t OTG_FS_DTXFSTS1;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t OTG_FS_DIEPCTL2;
  volatile uint32_t RESERVED_144;
  volatile uint32_t OTG_FS_DIEPINT2;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t OTG_FS_DIEPTSIZ2;
  volatile uint32_t RESERVED_154;
  volatile uint32_t OTG_FS_DTXFSTS2;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t OTG_FS_DIEPCTL3;
  volatile uint32_t RESERVED_164;
  volatile uint32_t OTG_FS_DIEPINT3;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t OTG_FS_DIEPTSIZ3;
  volatile uint32_t RESERVED_174;
  volatile uint32_t OTG_FS_DTXFSTS3;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t OTG_FS_DIEPCTL4;
  volatile uint32_t RESERVED_184;
  volatile uint32_t OTG_FS_DIEPINT4;
  volatile uint32_t RESERVED_18C[2];
  volatile uint32_t OTG_FS_DIEPTSIZ4;
  volatile uint32_t RESERVED_198;
  volatile uint32_t OTG_FS_DTXFSTS4;
  volatile uint32_t OTG_FS_DIEPCTL5;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t OTG_FS_DIEPINT5;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t OTG_FS_DIEPTSIZ55;
  volatile uint32_t RESERVED_1B4;
  volatile uint32_t OTG_FS_DTXFSTS55;
  volatile uint32_t RESERVED_1BC[81];
  volatile uint32_t OTG_FS_DOEPCTL0;
  volatile uint32_t RESERVED_304;
  volatile uint32_t OTG_FS_DOEPINT0;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t OTG_FS_DOEPTSIZ0;
  volatile uint32_t RESERVED_314[3];
  volatile uint32_t OTG_FS_DOEPCTL1;
  volatile uint32_t RESERVED_324;
  volatile uint32_t OTG_FS_DOEPINT1;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t OTG_FS_DOEPTSIZ1;
  volatile uint32_t RESERVED_334[3];
  volatile uint32_t OTG_FS_DOEPCTL2;
  volatile uint32_t RESERVED_344;
  volatile uint32_t OTG_FS_DOEPINT2;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t OTG_FS_DOEPTSIZ2;
  volatile uint32_t RESERVED_354[3];
  volatile uint32_t OTG_FS_DOEPCTL3;
  volatile uint32_t RESERVED_364;
  volatile uint32_t OTG_FS_DOEPINT3;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t OTG_FS_DOEPTSIZ3;
  volatile uint32_t RESERVED_374;
  volatile uint32_t OTG_FS_DOEPCTL4;
  volatile uint32_t RESERVED_37C;
  volatile uint32_t OTG_FS_DOEPINT4;
  volatile uint32_t RESERVED_384;
  volatile uint32_t OTG_FS_DOEPTSIZ4;
  volatile uint32_t RESERVED_38C;
  volatile uint32_t OTG_FS_DOEPCTL5;
  volatile uint32_t RESERVED_394;
  volatile uint32_t OTG_FS_DOEPINT5;
  volatile uint32_t RESERVED_39C;
  volatile uint32_t OTG_FS_DOEPTSIZ5;
} zl_otg_fs_device_t;

#define ZL_OTG_FS_DEVICE ((zl_otg_fs_device_t *)0x50000800u)
typedef struct {
  volatile uint32_t OTG_FS_PCGCCTL;
} zl_otg_fs_pwrclk_t;

#define ZL_OTG_FS_PWRCLK ((zl_otg_fs_pwrclk_t *)0x50000E00u)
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
  volatile uint32_t OTG_HS_GNPTXSTS;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t OTG_HS_GCCFG;
  volatile uint32_t OTG_HS_CID;
  volatile uint32_t RESERVED_40[5];
  volatile uint32_t OTG_HS_GLPMCFG;
  volatile uint32_t RESERVED_58[42];
  volatile uint32_t OTG_HS_HPTXFSIZ;
  volatile uint32_t OTG_HS_DIEPTXF1;
  volatile uint32_t OTG_HS_DIEPTXF2;
  volatile uint32_t RESERVED_10C[4];
  volatile uint32_t OTG_HS_DIEPTXF3;
  volatile uint32_t OTG_HS_DIEPTXF4;
  volatile uint32_t OTG_HS_DIEPTXF5;
  volatile uint32_t OTG_HS_DIEPTXF6;
  volatile uint32_t OTG_HS_DIEPTXF7;
} zl_otg_hs_global_t;

#define ZL_OTG_HS_GLOBAL ((zl_otg_hs_global_t *)0x40040000u)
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
  volatile uint32_t OTG_HS_HCTSIZ0;
  volatile uint32_t OTG_HS_HCDMA0;
  volatile uint32_t RESERVED_118[2];
  volatile uint32_t OTG_HS_HCCHAR1;
  volatile uint32_t OTG_HS_HCSPLT1;
  volatile uint32_t OTG_HS_HCINT1;
  volatile uint32_t OTG_HS_HCINTMSK1;
  volatile uint32_t OTG_HS_HCTSIZ1;
  volatile uint32_t OTG_HS_HCDMA1;
  volatile uint32_t RESERVED_138[2];
  volatile uint32_t OTG_HS_HCCHAR2;
  volatile uint32_t OTG_HS_HCSPLT2;
  volatile uint32_t OTG_HS_HCINT2;
  volatile uint32_t OTG_HS_HCINTMSK2;
  volatile uint32_t OTG_HS_HCTSIZ2;
  volatile uint32_t OTG_HS_HCDMA2;
  volatile uint32_t RESERVED_158[2];
  volatile uint32_t OTG_HS_HCCHAR3;
  volatile uint32_t OTG_HS_HCSPLT3;
  volatile uint32_t OTG_HS_HCINT3;
  volatile uint32_t OTG_HS_HCINTMSK3;
  volatile uint32_t OTG_HS_HCTSIZ3;
  volatile uint32_t OTG_HS_HCDMA3;
  volatile uint32_t RESERVED_178[2];
  volatile uint32_t OTG_HS_HCCHAR4;
  volatile uint32_t OTG_HS_HCSPLT4;
  volatile uint32_t OTG_HS_HCINT4;
  volatile uint32_t OTG_HS_HCINTMSK4;
  volatile uint32_t OTG_HS_HCTSIZ4;
  volatile uint32_t OTG_HS_HCDMA4;
  volatile uint32_t RESERVED_198[2];
  volatile uint32_t OTG_HS_HCCHAR5;
  volatile uint32_t OTG_HS_HCSPLT5;
  volatile uint32_t OTG_HS_HCINT5;
  volatile uint32_t OTG_HS_HCINTMSK5;
  volatile uint32_t OTG_HS_HCTSIZ5;
  volatile uint32_t OTG_HS_HCDMA5;
  volatile uint32_t RESERVED_1B8[2];
  volatile uint32_t OTG_HS_HCCHAR6;
  volatile uint32_t OTG_HS_HCSPLT6;
  volatile uint32_t OTG_HS_HCINT6;
  volatile uint32_t OTG_HS_HCINTMSK6;
  volatile uint32_t OTG_HS_HCTSIZ6;
  volatile uint32_t OTG_HS_HCDMA6;
  volatile uint32_t RESERVED_1D8[2];
  volatile uint32_t OTG_HS_HCCHAR7;
  volatile uint32_t OTG_HS_HCSPLT7;
  volatile uint32_t OTG_HS_HCINT7;
  volatile uint32_t OTG_HS_HCINTMSK7;
  volatile uint32_t OTG_HS_HCTSIZ7;
  volatile uint32_t OTG_HS_HCDMA7;
  volatile uint32_t RESERVED_1F8[2];
  volatile uint32_t OTG_HS_HCCHAR8;
  volatile uint32_t OTG_HS_HCSPLT8;
  volatile uint32_t OTG_HS_HCINT8;
  volatile uint32_t OTG_HS_HCINTMSK8;
  volatile uint32_t OTG_HS_HCTSIZ8;
  volatile uint32_t OTG_HS_HCDMA8;
  volatile uint32_t RESERVED_218[2];
  volatile uint32_t OTG_HS_HCCHAR9;
  volatile uint32_t OTG_HS_HCSPLT9;
  volatile uint32_t OTG_HS_HCINT9;
  volatile uint32_t OTG_HS_HCINTMSK9;
  volatile uint32_t OTG_HS_HCTSIZ9;
  volatile uint32_t OTG_HS_HCDMA9;
  volatile uint32_t RESERVED_238[2];
  volatile uint32_t OTG_HS_HCCHAR10;
  volatile uint32_t OTG_HS_HCSPLT10;
  volatile uint32_t OTG_HS_HCINT10;
  volatile uint32_t OTG_HS_HCINTMSK10;
  volatile uint32_t OTG_HS_HCTSIZ10;
  volatile uint32_t OTG_HS_HCDMA10;
  volatile uint32_t RESERVED_258[2];
  volatile uint32_t OTG_HS_HCCHAR11;
  volatile uint32_t OTG_HS_HCSPLT11;
  volatile uint32_t OTG_HS_HCINT11;
  volatile uint32_t OTG_HS_HCINTMSK11;
  volatile uint32_t OTG_HS_HCTSIZ11;
  volatile uint32_t OTG_HS_HCDMA11;
  volatile uint32_t OTG_HS_HCCHAR12;
  volatile uint32_t OTG_HS_HCSPLT12;
  volatile uint32_t OTG_HS_HCINT12;
  volatile uint32_t OTG_HS_HCINTMSK12;
  volatile uint32_t OTG_HS_HCTSIZ12;
  volatile uint32_t OTG_HS_HCDMA12;
  volatile uint32_t OTG_HS_HCCHAR13;
  volatile uint32_t OTG_HS_HCSPLT13;
  volatile uint32_t OTG_HS_HCINT13;
  volatile uint32_t OTG_HS_HCINTMSK13;
  volatile uint32_t OTG_HS_HCTSIZ13;
  volatile uint32_t OTG_HS_HCDMA13;
  volatile uint32_t OTG_HS_HCCHAR14;
  volatile uint32_t OTG_HS_HCSPLT14;
  volatile uint32_t OTG_HS_HCINT14;
  volatile uint32_t OTG_HS_HCINTMSK14;
  volatile uint32_t OTG_HS_HCTSIZ14;
  volatile uint32_t OTG_HS_HCDMA14;
  volatile uint32_t OTG_HS_HCCHAR15;
  volatile uint32_t OTG_HS_HCSPLT15;
  volatile uint32_t OTG_HS_HCINT15;
  volatile uint32_t OTG_HS_HCINTMSK15;
  volatile uint32_t OTG_HS_HCTSIZ15;
  volatile uint32_t OTG_HS_HCDMA15;
} zl_otg_hs_host_t;

#define ZL_OTG_HS_HOST ((zl_otg_hs_host_t *)0x40040400u)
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
  volatile uint32_t OTG_HS_DIEPDMA1;
  volatile uint32_t OTG_HS_DTXFSTS0;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t OTG_HS_DIEPCTL1;
  volatile uint32_t RESERVED_124;
  volatile uint32_t OTG_HS_DIEPINT1;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t OTG_HS_DIEPTSIZ1;
  volatile uint32_t OTG_HS_DIEPDMA2;
  volatile uint32_t OTG_HS_DTXFSTS1;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t OTG_HS_DIEPCTL2;
  volatile uint32_t RESERVED_144;
  volatile uint32_t OTG_HS_DIEPINT2;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t OTG_HS_DIEPTSIZ2;
  volatile uint32_t OTG_HS_DIEPDMA3;
  volatile uint32_t OTG_HS_DTXFSTS2;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t OTG_HS_DIEPCTL3;
  volatile uint32_t RESERVED_164;
  volatile uint32_t OTG_HS_DIEPINT3;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t OTG_HS_DIEPTSIZ3;
  volatile uint32_t OTG_HS_DIEPDMA4;
  volatile uint32_t OTG_HS_DTXFSTS3;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t OTG_HS_DIEPCTL4;
  volatile uint32_t RESERVED_184;
  volatile uint32_t OTG_HS_DIEPINT4;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t OTG_HS_DIEPTSIZ4;
  volatile uint32_t OTG_HS_DIEPDMA5;
  volatile uint32_t OTG_HS_DTXFSTS4;
  volatile uint32_t RESERVED_19C;
  union {
    volatile uint32_t OTG_HS_DIEPCTL5;
    volatile uint32_t OTG_HS_DIEPTSIZ6;
  };
  volatile uint32_t OTG_HS_DTXFSTS6;
  union {
    volatile uint32_t OTG_HS_DIEPINT5;
    volatile uint32_t OTG_HS_DIEPTSIZ7;
  };
  volatile uint32_t OTG_HS_DTXFSTS7;
  volatile uint32_t OTG_HS_DIEPTSIZ5;
  volatile uint32_t RESERVED_1B4;
  volatile uint32_t OTG_HS_DTXFSTS5;
  volatile uint32_t RESERVED_1BC;
  volatile uint32_t OTG_HS_DIEPCTL6;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t OTG_HS_DIEPINT6;
  volatile uint32_t RESERVED_1CC[5];
  volatile uint32_t OTG_HS_DIEPCTL7;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t OTG_HS_DIEPINT7;
  volatile uint32_t RESERVED_1EC[69];
  volatile uint32_t OTG_HS_DOEPCTL0;
  volatile uint32_t RESERVED_304;
  volatile uint32_t OTG_HS_DOEPINT0;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t OTG_HS_DOEPTSIZ0;
  volatile uint32_t RESERVED_314[3];
  volatile uint32_t OTG_HS_DOEPCTL1;
  volatile uint32_t RESERVED_324;
  volatile uint32_t OTG_HS_DOEPINT1;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t OTG_HS_DOEPTSIZ1;
  volatile uint32_t RESERVED_334[3];
  volatile uint32_t OTG_HS_DOEPCTL2;
  volatile uint32_t RESERVED_344;
  volatile uint32_t OTG_HS_DOEPINT2;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t OTG_HS_DOEPTSIZ2;
  volatile uint32_t RESERVED_354[3];
  volatile uint32_t OTG_HS_DOEPCTL3;
  volatile uint32_t RESERVED_364;
  volatile uint32_t OTG_HS_DOEPINT3;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t OTG_HS_DOEPTSIZ3;
  volatile uint32_t RESERVED_374[3];
  volatile uint32_t OTG_HS_DOEPCTL4;
  volatile uint32_t RESERVED_384;
  volatile uint32_t OTG_HS_DOEPINT4;
  volatile uint32_t RESERVED_38C;
  volatile uint32_t OTG_HS_DOEPTSIZ4;
  volatile uint32_t RESERVED_394[3];
  volatile uint32_t OTG_HS_DOEPCTL5;
  volatile uint32_t RESERVED_3A4;
  volatile uint32_t OTG_HS_DOEPINT5;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t OTG_HS_DOEPTSIZ5;
  volatile uint32_t RESERVED_3B4[3];
  volatile uint32_t OTG_HS_DOEPCTL6;
  volatile uint32_t RESERVED_3C4;
  volatile uint32_t OTG_HS_DOEPINT6;
  volatile uint32_t RESERVED_3CC;
  volatile uint32_t OTG_HS_DOEPTSIZ6;
  volatile uint32_t RESERVED_3D4[3];
  volatile uint32_t OTG_HS_DOEPCTL7;
  volatile uint32_t RESERVED_3E4;
  volatile uint32_t OTG_HS_DOEPINT7;
  volatile uint32_t RESERVED_3EC;
  volatile uint32_t OTG_HS_DOEPTSIZ7;
} zl_otg_hs_device_t;

#define ZL_OTG_HS_DEVICE ((zl_otg_hs_device_t *)0x40040800u)
typedef struct {
  volatile uint32_t OTG_HS_PCGCR;
} zl_otg_hs_pwrclk_t;

#define ZL_OTG_HS_PWRCLK ((zl_otg_hs_pwrclk_t *)0x40040E00u)
typedef struct {
  volatile uint32_t ISER0;
  volatile uint32_t ISER1;
  volatile uint32_t ISER2;
  volatile uint32_t RESERVED_C[29];
  volatile uint32_t ICER0;
  volatile uint32_t ICER1;
  volatile uint32_t ICER2;
  volatile uint32_t RESERVED_8C[29];
  volatile uint32_t ISPR0;
  volatile uint32_t ISPR1;
  volatile uint32_t ISPR2;
  volatile uint32_t RESERVED_10C[29];
  volatile uint32_t ICPR0;
  volatile uint32_t ICPR1;
  volatile uint32_t ICPR2;
  volatile uint32_t RESERVED_18C[29];
  volatile uint32_t IABR0;
  volatile uint32_t IABR1;
  volatile uint32_t IABR2;
  volatile uint32_t RESERVED_20C[61];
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
  volatile uint32_t IPR18;
  volatile uint32_t IPR19;
  volatile uint32_t IPR20;
  volatile uint32_t IPR21;
  volatile uint32_t IPR22;
  volatile uint32_t IPR23;
  volatile uint32_t IPR24;
  volatile uint32_t IPR25;
  volatile uint32_t IPR26;
  volatile uint32_t IPR27;
  volatile uint32_t IPR28;
} zl_nvic_t;

#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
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
  volatile uint32_t FPCCR;
  volatile uint32_t FPCAR;
  volatile uint32_t FPSCR;
} zl_fpu_t;

#define ZL_FPU ((zl_fpu_t *)0xE000EF34u)
typedef struct {
  volatile uint32_t CPUID;
  volatile uint32_t ICSR;
  volatile uint32_t VTOR;
  volatile uint32_t AIRCR;
  volatile uint32_t SCR;
  volatile uint32_t CCR;
  volatile uint32_t SHPR1;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
  volatile uint32_t SHCRS;
  volatile uint32_t CFSR_UFSR_BFSR_MMFSR;
  volatile uint32_t HFSR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t MMFAR;
  volatile uint32_t BFAR;
} zl_scb_t;

#define ZL_SCB ((zl_scb_t *)0xE000ED00u)
typedef struct {
  volatile uint32_t CLIDR;
  volatile uint32_t CTR;
  volatile uint32_t CCSIDR;
} zl_pf_t;

#define ZL_PF ((zl_pf_t *)0xE000ED78u)
typedef struct {
  volatile uint32_t ITCMCR;
  volatile uint32_t DTCMCR;
  volatile uint32_t AHBPCR;
  volatile uint32_t CACR;
  volatile uint32_t AHBSCR;
  volatile uint32_t RESERVED_14;
  volatile uint32_t ABFSR;
} zl_ac_t;

#define ZL_AC ((zl_ac_t *)0xE000EF90u)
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

#define ZL_MDIOS ((zl_mdios_t *)0x40017800u)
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
  volatile uint32_t QMEM0_0;
  volatile uint32_t QMEM0_1;
  volatile uint32_t QMEM0_2;
  volatile uint32_t QMEM0_3;
  volatile uint32_t QMEM0_4;
  volatile uint32_t QMEM0_5;
  volatile uint32_t QMEM0_6;
  volatile uint32_t QMEM0_7;
  volatile uint32_t QMEM0_8;
  volatile uint32_t QMEM0_9;
  volatile uint32_t QMEM0_10;
  volatile uint32_t QMEM0_11;
  volatile uint32_t QMEM0_12;
  volatile uint32_t QMEM0_13;
  volatile uint32_t QMEM0_14;
  volatile uint32_t QMEM0_15;
  volatile uint32_t QMEM1_0;
  volatile uint32_t QMEM1_1;
  volatile uint32_t QMEM1_2;
  volatile uint32_t QMEM1_3;
  volatile uint32_t QMEM1_4;
  volatile uint32_t QMEM1_5;
  volatile uint32_t QMEM1_6;
  volatile uint32_t QMEM1_7;
  volatile uint32_t QMEM1_8;
  volatile uint32_t QMEM1_9;
  volatile uint32_t QMEM1_10;
  volatile uint32_t QMEM1_11;
  volatile uint32_t QMEM1_12;
  volatile uint32_t QMEM1_13;
  volatile uint32_t QMEM1_14;
  volatile uint32_t QMEM1_15;
  volatile uint32_t QMEM2_0;
  volatile uint32_t QMEM2_1;
  volatile uint32_t QMEM2_2;
  volatile uint32_t QMEM2_3;
  volatile uint32_t QMEM2_4;
  volatile uint32_t QMEM2_5;
  volatile uint32_t QMEM2_6;
  volatile uint32_t QMEM2_7;
  volatile uint32_t QMEM2_8;
  volatile uint32_t QMEM2_9;
  volatile uint32_t QMEM2_10;
  volatile uint32_t QMEM2_11;
  volatile uint32_t QMEM2_12;
  volatile uint32_t QMEM2_13;
  volatile uint32_t QMEM2_14;
  volatile uint32_t QMEM2_15;
  volatile uint32_t QMEM3_0;
  volatile uint32_t QMEM3_1;
  volatile uint32_t QMEM3_2;
  volatile uint32_t QMEM3_3;
  volatile uint32_t QMEM3_4;
  volatile uint32_t QMEM3_5;
  volatile uint32_t QMEM3_6;
  volatile uint32_t QMEM3_7;
  volatile uint32_t QMEM3_8;
  volatile uint32_t QMEM3_9;
  volatile uint32_t QMEM3_10;
  volatile uint32_t QMEM3_11;
  volatile uint32_t QMEM3_12;
  volatile uint32_t QMEM3_13;
  volatile uint32_t QMEM3_14;
  volatile uint32_t QMEM3_15;
  volatile uint32_t HUFFMIN_0;
  volatile uint32_t HUFFMIN_1;
  volatile uint32_t HUFFMIN_2;
  volatile uint32_t HUFFMIN_3;
  volatile uint32_t HUFFMIN_4;
  volatile uint32_t HUFFMIN_5;
  volatile uint32_t HUFFMIN_6;
  volatile uint32_t HUFFMIN_7;
  volatile uint32_t HUFFMIN_8;
  volatile uint32_t HUFFMIN_9;
  volatile uint32_t HUFFMIN_10;
  volatile uint32_t HUFFMIN_11;
  volatile uint32_t HUFFMIN_12;
  volatile uint32_t HUFFMIN_13;
  volatile uint32_t HUFFMIN_14;
  volatile uint32_t HUFFMIN_15;
  volatile uint32_t HUFFBASE0;
  volatile uint32_t HUFFBASE1;
  volatile uint32_t HUFFBASE2;
  volatile uint32_t HUFFBASE3;
  volatile uint32_t HUFFBASE4;
  volatile uint32_t HUFFBASE5;
  volatile uint32_t HUFFBASE6;
  volatile uint32_t HUFFBASE7;
  volatile uint32_t HUFFBASE8;
  volatile uint32_t HUFFBASE9;
  volatile uint32_t HUFFBASE10;
  volatile uint32_t HUFFBASE11;
  volatile uint32_t HUFFBASE12;
  volatile uint32_t HUFFBASE13;
  volatile uint32_t HUFFBASE14;
  volatile uint32_t HUFFBASE15;
  volatile uint32_t HUFFBASE16;
  volatile uint32_t HUFFBASE17;
  volatile uint32_t HUFFBASE18;
  volatile uint32_t HUFFBASE19;
  volatile uint32_t HUFFBASE20;
  volatile uint32_t HUFFBASE21;
  volatile uint32_t HUFFBASE22;
  volatile uint32_t HUFFBASE23;
  volatile uint32_t HUFFBASE24;
  volatile uint32_t HUFFBASE25;
  volatile uint32_t HUFFBASE26;
  volatile uint32_t HUFFBASE27;
  volatile uint32_t HUFFBASE28;
  volatile uint32_t HUFFBASE29;
  volatile uint32_t HUFFBASE30;
  volatile uint32_t HUFFBASE31;
  volatile uint32_t HUFFSYMB0;
  volatile uint32_t HUFFSYMB1;
  volatile uint32_t HUFFSYMB2;
  volatile uint32_t HUFFSYMB3;
  volatile uint32_t HUFFSYMB4;
  volatile uint32_t HUFFSYMB5;
  volatile uint32_t HUFFSYMB6;
  volatile uint32_t HUFFSYMB7;
  volatile uint32_t HUFFSYMB8;
  volatile uint32_t HUFFSYMB9;
  volatile uint32_t HUFFSYMB10;
  volatile uint32_t HUFFSYMB11;
  volatile uint32_t HUFFSYMB12;
  volatile uint32_t HUFFSYMB13;
  volatile uint32_t HUFFSYMB14;
  volatile uint32_t HUFFSYMB15;
  volatile uint32_t HUFFSYMB16;
  volatile uint32_t HUFFSYMB17;
  volatile uint32_t HUFFSYMB18;
  volatile uint32_t HUFFSYMB19;
  volatile uint32_t HUFFSYMB20;
  volatile uint32_t HUFFSYMB21;
  volatile uint32_t HUFFSYMB22;
  volatile uint32_t HUFFSYMB23;
  volatile uint32_t HUFFSYMB24;
  volatile uint32_t HUFFSYMB25;
  volatile uint32_t HUFFSYMB26;
  volatile uint32_t HUFFSYMB27;
  volatile uint32_t HUFFSYMB28;
  volatile uint32_t HUFFSYMB29;
  volatile uint32_t HUFFSYMB30;
  volatile uint32_t HUFFSYMB31;
  volatile uint32_t HUFFSYMB32;
  volatile uint32_t HUFFSYMB33;
  volatile uint32_t HUFFSYMB34;
  volatile uint32_t HUFFSYMB35;
  volatile uint32_t HUFFSYMB36;
  volatile uint32_t HUFFSYMB37;
  volatile uint32_t HUFFSYMB38;
  volatile uint32_t HUFFSYMB39;
  volatile uint32_t HUFFSYMB40;
  volatile uint32_t HUFFSYMB41;
  volatile uint32_t HUFFSYMB42;
  volatile uint32_t HUFFSYMB43;
  volatile uint32_t HUFFSYMB44;
  volatile uint32_t HUFFSYMB45;
  volatile uint32_t HUFFSYMB46;
  volatile uint32_t HUFFSYMB47;
  volatile uint32_t HUFFSYMB48;
  volatile uint32_t HUFFSYMB49;
  volatile uint32_t HUFFSYMB50;
  volatile uint32_t HUFFSYMB51;
  volatile uint32_t HUFFSYMB52;
  volatile uint32_t HUFFSYMB53;
  volatile uint32_t HUFFSYMB54;
  volatile uint32_t HUFFSYMB55;
  volatile uint32_t HUFFSYMB56;
  volatile uint32_t HUFFSYMB57;
  volatile uint32_t HUFFSYMB58;
  volatile uint32_t HUFFSYMB59;
  volatile uint32_t HUFFSYMB60;
  volatile uint32_t HUFFSYMB61;
  volatile uint32_t HUFFSYMB62;
  volatile uint32_t HUFFSYMB63;
  volatile uint32_t HUFFSYMB64;
  volatile uint32_t HUFFSYMB65;
  volatile uint32_t HUFFSYMB66;
  volatile uint32_t HUFFSYMB67;
  volatile uint32_t HUFFSYMB68;
  volatile uint32_t HUFFSYMB69;
  volatile uint32_t HUFFSYMB70;
  volatile uint32_t HUFFSYMB71;
  volatile uint32_t HUFFSYMB72;
  volatile uint32_t HUFFSYMB73;
  volatile uint32_t HUFFSYMB74;
  volatile uint32_t HUFFSYMB75;
  volatile uint32_t HUFFSYMB76;
  volatile uint32_t HUFFSYMB77;
  volatile uint32_t HUFFSYMB78;
  volatile uint32_t HUFFSYMB79;
  volatile uint32_t HUFFSYMB80;
  volatile uint32_t HUFFSYMB81;
  volatile uint32_t HUFFSYMB82;
  volatile uint32_t HUFFSYMB83;
  volatile uint32_t DHTMEM0;
  volatile uint32_t DHTMEM2;
  volatile uint32_t DHTMEM3;
  volatile uint32_t DHTMEM4;
  volatile uint32_t DHTMEM5;
  volatile uint32_t DHTMEM6;
  volatile uint32_t DHTMEM7;
  volatile uint32_t DHTMEM8;
  volatile uint32_t DHTMEM9;
  volatile uint32_t DHTMEM10;
  volatile uint32_t DHTMEM11;
  volatile uint32_t DHTMEM12;
  volatile uint32_t DHTMEM13;
  volatile uint32_t DHTMEM14;
  volatile uint32_t DHTMEM15;
  volatile uint32_t DHTMEM16;
  volatile uint32_t DHTMEM17;
  volatile uint32_t DHTMEM18;
  volatile uint32_t DHTMEM19;
  volatile uint32_t DHTMEM20;
  volatile uint32_t DHTMEM21;
  volatile uint32_t DHTMEM22;
  volatile uint32_t DHTMEM23;
  volatile uint32_t DHTMEM24;
  volatile uint32_t DHTMEM25;
  volatile uint32_t DHTMEM26;
  volatile uint32_t DHTMEM27;
  volatile uint32_t DHTMEM28;
  volatile uint32_t DHTMEM29;
  volatile uint32_t DHTMEM30;
  volatile uint32_t DHTMEM31;
  volatile uint32_t DHTMEM32;
  volatile uint32_t DHTMEM33;
  volatile uint32_t DHTMEM34;
  volatile uint32_t DHTMEM35;
  volatile uint32_t DHTMEM36;
  volatile uint32_t DHTMEM37;
  volatile uint32_t DHTMEM38;
  volatile uint32_t DHTMEM39;
  volatile uint32_t DHTMEM40;
  volatile uint32_t DHTMEM41;
  volatile uint32_t DHTMEM42;
  volatile uint32_t DHTMEM43;
  volatile uint32_t DHTMEM44;
  volatile uint32_t DHTMEM45;
  volatile uint32_t DHTMEM46;
  volatile uint32_t DHTMEM47;
  volatile uint32_t DHTMEM48;
  volatile uint32_t DHTMEM49;
  volatile uint32_t DHTMEM50;
  volatile uint32_t DHTMEM51;
  volatile uint32_t DHTMEM52;
  volatile uint32_t DHTMEM53;
  volatile uint32_t DHTMEM54;
  volatile uint32_t DHTMEM55;
  volatile uint32_t DHTMEM56;
  volatile uint32_t DHTMEM57;
  volatile uint32_t DHTMEM58;
  volatile uint32_t DHTMEM59;
  volatile uint32_t DHTMEM60;
  volatile uint32_t DHTMEM61;
  volatile uint32_t DHTMEM62;
  volatile uint32_t DHTMEM63;
  volatile uint32_t DHTMEM64;
  volatile uint32_t DHTMEM65;
  volatile uint32_t DHTMEM66;
  volatile uint32_t DHTMEM67;
  volatile uint32_t DHTMEM68;
  volatile uint32_t DHTMEM69;
  volatile uint32_t DHTMEM70;
  volatile uint32_t DHTMEM71;
  volatile uint32_t DHTMEM72;
  volatile uint32_t DHTMEM73;
  volatile uint32_t DHTMEM74;
  volatile uint32_t DHTMEM75;
  volatile uint32_t DHTMEM76;
  volatile uint32_t DHTMEM77;
  volatile uint32_t DHTMEM78;
  volatile uint32_t DHTMEM79;
  volatile uint32_t DHTMEM80;
  volatile uint32_t DHTMEM81;
  volatile uint32_t DHTMEM82;
  volatile uint32_t DHTMEM83;
  volatile uint32_t DHTMEM84;
  volatile uint32_t DHTMEM85;
  volatile uint32_t DHTMEM86;
  volatile uint32_t DHTMEM87;
  volatile uint32_t DHTMEM88;
  volatile uint32_t DHTMEM89;
  volatile uint32_t DHTMEM90;
  volatile uint32_t DHTMEM91;
  volatile uint32_t DHTMEM92;
  volatile uint32_t DHTMEM93;
  volatile uint32_t DHTMEM94;
  volatile uint32_t DHTMEM95;
  volatile uint32_t DHTMEM96;
  volatile uint32_t DHTMEM97;
  volatile uint32_t DHTMEM98;
  volatile uint32_t DHTMEM99;
  volatile uint32_t DHTMEM100;
  volatile uint32_t DHTMEM101;
  volatile uint32_t DHTMEM102;
  volatile uint32_t DHTMEM103;
  volatile uint32_t RESERVED_4FC;
  volatile uint32_t HUFFENC_AC0_0;
  volatile uint32_t HUFFENC_AC0_1;
  volatile uint32_t HUFFENC_AC0_2;
  volatile uint32_t HUFFENC_AC0_3;
  volatile uint32_t HUFFENC_AC0_4;
  volatile uint32_t HUFFENC_AC0_5;
  volatile uint32_t HUFFENC_AC0_6;
  volatile uint32_t HUFFENC_AC0_7;
  volatile uint32_t HUFFENC_AC0_8;
  volatile uint32_t HUFFENC_AC0_9;
  volatile uint32_t HUFFENC_AC0_10;
  volatile uint32_t HUFFENC_AC0_11;
  volatile uint32_t HUFFENC_AC0_12;
  volatile uint32_t HUFFENC_AC0_13;
  volatile uint32_t HUFFENC_AC0_14;
  volatile uint32_t HUFFENC_AC0_15;
  volatile uint32_t HUFFENC_AC0_16;
  volatile uint32_t HUFFENC_AC0_17;
  volatile uint32_t HUFFENC_AC0_18;
  volatile uint32_t HUFFENC_AC0_19;
  volatile uint32_t HUFFENC_AC0_20;
  volatile uint32_t HUFFENC_AC0_21;
  volatile uint32_t HUFFENC_AC0_22;
  volatile uint32_t HUFFENC_AC0_23;
  volatile uint32_t HUFFENC_AC0_24;
  volatile uint32_t HUFFENC_AC0_25;
  volatile uint32_t HUFFENC_AC0_26;
  volatile uint32_t HUFFENC_AC0_27;
  volatile uint32_t HUFFENC_AC0_28;
  volatile uint32_t HUFFENC_AC0_29;
  volatile uint32_t HUFFENC_AC0_30;
  volatile uint32_t HUFFENC_AC0_31;
  volatile uint32_t HUFFENC_AC0_32;
  volatile uint32_t HUFFENC_AC0_33;
  volatile uint32_t HUFFENC_AC0_34;
  volatile uint32_t HUFFENC_AC0_35;
  volatile uint32_t HUFFENC_AC0_36;
  volatile uint32_t HUFFENC_AC0_37;
  volatile uint32_t HUFFENC_AC0_38;
  volatile uint32_t HUFFENC_AC0_39;
  volatile uint32_t HUFFENC_AC0_40;
  volatile uint32_t HUFFENC_AC0_41;
  volatile uint32_t HUFFENC_AC0_42;
  volatile uint32_t HUFFENC_AC0_43;
  volatile uint32_t HUFFENC_AC0_44;
  volatile uint32_t HUFFENC_AC0_45;
  volatile uint32_t HUFFENC_AC0_46;
  volatile uint32_t HUFFENC_AC0_47;
  volatile uint32_t HUFFENC_AC0_48;
  volatile uint32_t HUFFENC_AC0_49;
  volatile uint32_t HUFFENC_AC0_50;
  volatile uint32_t HUFFENC_AC0_51;
  volatile uint32_t HUFFENC_AC0_52;
  volatile uint32_t HUFFENC_AC0_53;
  volatile uint32_t HUFFENC_AC0_54;
  volatile uint32_t HUFFENC_AC0_55;
  volatile uint32_t HUFFENC_AC0_56;
  volatile uint32_t HUFFENC_AC0_57;
  volatile uint32_t HUFFENC_AC0_58;
  volatile uint32_t HUFFENC_AC0_59;
  volatile uint32_t HUFFENC_AC0_60;
  volatile uint32_t HUFFENC_AC0_61;
  volatile uint32_t HUFFENC_AC0_62;
  volatile uint32_t HUFFENC_AC0_63;
  volatile uint32_t HUFFENC_AC0_64;
  volatile uint32_t HUFFENC_AC0_65;
  volatile uint32_t HUFFENC_AC0_66;
  volatile uint32_t HUFFENC_AC0_67;
  volatile uint32_t HUFFENC_AC0_68;
  volatile uint32_t HUFFENC_AC0_69;
  volatile uint32_t HUFFENC_AC0_70;
  volatile uint32_t HUFFENC_AC0_71;
  volatile uint32_t HUFFENC_AC0_72;
  volatile uint32_t HUFFENC_AC0_73;
  volatile uint32_t HUFFENC_AC0_74;
  volatile uint32_t HUFFENC_AC0_75;
  volatile uint32_t HUFFENC_AC0_76;
  volatile uint32_t HUFFENC_AC0_77;
  volatile uint32_t HUFFENC_AC0_78;
  volatile uint32_t HUFFENC_AC0_79;
  volatile uint32_t HUFFENC_AC0_80;
  volatile uint32_t HUFFENC_AC0_81;
  volatile uint32_t HUFFENC_AC0_82;
  volatile uint32_t HUFFENC_AC0_83;
  volatile uint32_t HUFFENC_AC0_84;
  volatile uint32_t HUFFENC_AC0_85;
  volatile uint32_t HUFFENC_AC0_86;
  volatile uint32_t HUFFENC_AC0_87;
  volatile uint32_t HUFFENC_AC1_0;
  volatile uint32_t HUFFENC_AC1_1;
  volatile uint32_t HUFFENC_AC1_2;
  volatile uint32_t HUFFENC_AC1_3;
  volatile uint32_t HUFFENC_AC1_4;
  volatile uint32_t HUFFENC_AC1_5;
  volatile uint32_t HUFFENC_AC1_6;
  volatile uint32_t HUFFENC_AC1_7;
  volatile uint32_t HUFFENC_AC1_8;
  volatile uint32_t HUFFENC_AC1_9;
  volatile uint32_t HUFFENC_AC1_10;
  volatile uint32_t HUFFENC_AC1_11;
  volatile uint32_t HUFFENC_AC1_12;
  volatile uint32_t HUFFENC_AC1_13;
  volatile uint32_t HUFFENC_AC1_14;
  volatile uint32_t HUFFENC_AC1_15;
  volatile uint32_t HUFFENC_AC1_16;
  volatile uint32_t HUFFENC_AC1_17;
  volatile uint32_t HUFFENC_AC1_18;
  volatile uint32_t HUFFENC_AC1_19;
  volatile uint32_t HUFFENC_AC1_20;
  volatile uint32_t HUFFENC_AC1_21;
  volatile uint32_t HUFFENC_AC1_22;
  volatile uint32_t HUFFENC_AC1_23;
  volatile uint32_t HUFFENC_AC1_24;
  volatile uint32_t HUFFENC_AC1_25;
  volatile uint32_t HUFFENC_AC1_26;
  volatile uint32_t HUFFENC_AC1_27;
  volatile uint32_t HUFFENC_AC1_28;
  volatile uint32_t HUFFENC_AC1_29;
  volatile uint32_t HUFFENC_AC1_30;
  volatile uint32_t HUFFENC_AC1_31;
  volatile uint32_t HUFFENC_AC1_32;
  volatile uint32_t HUFFENC_AC1_33;
  volatile uint32_t HUFFENC_AC1_34;
  volatile uint32_t HUFFENC_AC1_35;
  volatile uint32_t HUFFENC_AC1_36;
  volatile uint32_t HUFFENC_AC1_37;
  volatile uint32_t HUFFENC_AC1_38;
  volatile uint32_t HUFFENC_AC1_39;
  volatile uint32_t HUFFENC_AC1_40;
  volatile uint32_t HUFFENC_AC1_41;
  volatile uint32_t HUFFENC_AC1_42;
  volatile uint32_t HUFFENC_AC1_43;
  volatile uint32_t HUFFENC_AC1_44;
  volatile uint32_t HUFFENC_AC1_45;
  volatile uint32_t HUFFENC_AC1_46;
  volatile uint32_t HUFFENC_AC1_47;
  volatile uint32_t HUFFENC_AC1_48;
  volatile uint32_t HUFFENC_AC1_49;
  volatile uint32_t HUFFENC_AC1_50;
  volatile uint32_t HUFFENC_AC1_51;
  volatile uint32_t HUFFENC_AC1_52;
  volatile uint32_t HUFFENC_AC1_53;
  volatile uint32_t HUFFENC_AC1_54;
  volatile uint32_t HUFFENC_AC1_55;
  volatile uint32_t HUFFENC_AC1_56;
  volatile uint32_t HUFFENC_AC1_57;
  volatile uint32_t HUFFENC_AC1_58;
  volatile uint32_t HUFFENC_AC1_59;
  volatile uint32_t HUFFENC_AC1_60;
  volatile uint32_t HUFFENC_AC1_61;
  volatile uint32_t HUFFENC_AC1_62;
  volatile uint32_t HUFFENC_AC1_63;
  volatile uint32_t HUFFENC_AC1_64;
  volatile uint32_t HUFFENC_AC1_65;
  volatile uint32_t HUFFENC_AC1_66;
  volatile uint32_t HUFFENC_AC1_67;
  volatile uint32_t HUFFENC_AC1_68;
  volatile uint32_t HUFFENC_AC1_69;
  volatile uint32_t HUFFENC_AC1_70;
  volatile uint32_t HUFFENC_AC1_71;
  volatile uint32_t HUFFENC_AC1_72;
  volatile uint32_t HUFFENC_AC1_73;
  volatile uint32_t HUFFENC_AC1_74;
  volatile uint32_t HUFFENC_AC1_75;
  volatile uint32_t HUFFENC_AC1_76;
  volatile uint32_t HUFFENC_AC1_77;
  volatile uint32_t HUFFENC_AC1_78;
  volatile uint32_t HUFFENC_AC1_79;
  volatile uint32_t HUFFENC_AC1_80;
  volatile uint32_t HUFFENC_AC1_81;
  volatile uint32_t HUFFENC_AC1_82;
  volatile uint32_t HUFFENC_AC1_83;
  volatile uint32_t HUFFENC_AC1_84;
  volatile uint32_t HUFFENC_AC1_85;
  volatile uint32_t HUFFENC_AC1_86;
  volatile uint32_t HUFFENC_AC1_87;
  volatile uint32_t HUFFENC_DC0_0;
  volatile uint32_t HUFFENC_DC0_1;
  volatile uint32_t HUFFENC_DC0_2;
  volatile uint32_t HUFFENC_DC0_3;
  volatile uint32_t HUFFENC_DC0_4;
  volatile uint32_t HUFFENC_DC0_5;
  volatile uint32_t HUFFENC_DC0_6;
  volatile uint32_t HUFFENC_DC0_7;
  volatile uint32_t HUFFENC_DC1_0;
  volatile uint32_t HUFFENC_DC1_1;
  volatile uint32_t HUFFENC_DC1_2;
  volatile uint32_t HUFFENC_DC1_3;
  volatile uint32_t HUFFENC_DC1_4;
  volatile uint32_t HUFFENC_DC1_5;
  volatile uint32_t HUFFENC_DC1_6;
  volatile uint32_t HUFFENC_DC1_7;
} zl_jpeg_t;

#define ZL_JPEG ((zl_jpeg_t *)0x50051000u)
typedef struct {
  volatile uint32_t DFSDM_CHCFG0R1;
  volatile uint32_t DFSDM_CHCFG0R2;
  volatile uint32_t DFSDM_AWSCD0R;
  volatile uint32_t DFSDM_CHWDAT0R;
  volatile uint32_t DFSDM_CHDATIN0R;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t DFSDM_CHCFG1R1;
  volatile uint32_t DFSDM_CHCFG1R2;
  volatile uint32_t DFSDM_AWSCD1R;
  volatile uint32_t DFSDM_CHWDAT1R;
  volatile uint32_t DFSDM_CHDATIN1R;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t DFSDM_CHCFG2R1;
  volatile uint32_t DFSDM_CHCFG2R2;
  volatile uint32_t DFSDM_AWSCD2R;
  volatile uint32_t DFSDM_CHWDAT2R;
  volatile uint32_t DFSDM_CHDATIN2R;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t DFSDM_CHCFG3R1;
  volatile uint32_t DFSDM_CHCFG3R2;
  volatile uint32_t DFSDM_AWSCD3R;
  volatile uint32_t DFSDM_CHWDAT3R;
  volatile uint32_t DFSDM_CHDATIN3R;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t DFSDM_CHCFG4R1;
  volatile uint32_t DFSDM_CHCFG4R2;
  volatile uint32_t DFSDM_AWSCD4R;
  volatile uint32_t DFSDM_CHWDAT4R;
  volatile uint32_t DFSDM_CHDATIN4R;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t DFSDM_CHCFG5R1;
  volatile uint32_t DFSDM_CHCFG5R2;
  volatile uint32_t DFSDM_AWSCD5R;
  volatile uint32_t DFSDM_CHWDAT5R;
  volatile uint32_t DFSDM_CHDATIN5R;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t DFSDM_CHCFG6R1;
  volatile uint32_t DFSDM_CHCFG6R2;
  volatile uint32_t DFSDM_AWSCD6R;
  volatile uint32_t DFSDM_CHWDAT6R;
  volatile uint32_t DFSDM_CHDATIN6R;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t DFSDM_CHCFG7R1;
  volatile uint32_t DFSDM_CHCFG7R2;
  volatile uint32_t DFSDM_AWSCD7R;
  volatile uint32_t DFSDM_CHWDAT7R;
  volatile uint32_t DFSDM_CHDATIN7R;
  volatile uint32_t RESERVED_F4[3];
  volatile uint32_t DFSDM0_CR1;
  volatile uint32_t DFSDM0_CR2;
  volatile uint32_t DFSDM0_ISR;
  volatile uint32_t DFSDM0_ICR;
  volatile uint32_t DFSDM0_JCHGR;
  volatile uint32_t DFSDM0_FCR;
  volatile uint32_t DFSDM0_JDATAR;
  volatile uint32_t DFSDM0_RDATAR;
  volatile uint32_t DFSDM0_AWHTR;
  volatile uint32_t DFSDM0_AWLTR;
  volatile uint32_t DFSDM0_AWSR;
  volatile uint32_t DFSDM0_AWCFR;
  volatile uint32_t DFSDM0_EXMAX;
  volatile uint32_t DFSDM0_EXMIN;
  volatile uint32_t DFSDM0_CNVTIMR;
  volatile uint32_t RESERVED_13C[17];
  volatile uint32_t DFSDM1_CR1;
  volatile uint32_t DFSDM1_CR2;
  volatile uint32_t DFSDM1_ISR;
  volatile uint32_t DFSDM1_ICR;
  volatile uint32_t DFSDM1_JCHGR;
  volatile uint32_t DFSDM1_FCR;
  union {
    volatile uint32_t DFSDM1_JDATAR;
    volatile uint32_t DFSDM1_RDATAR;
  };
  volatile uint32_t RESERVED_19C;
  volatile uint32_t DFSDM1_AWHTR;
  volatile uint32_t DFSDM1_AWLTR;
  volatile uint32_t DFSDM1_AWSR;
  volatile uint32_t DFSDM1_AWCFR;
  volatile uint32_t DFSDM1_EXMAX;
  volatile uint32_t DFSDM1_EXMIN;
  volatile uint32_t DFSDM1_CNVTIMR;
  volatile uint32_t RESERVED_1BC[17];
  volatile uint32_t DFSDM2_CR1;
  volatile uint32_t DFSDM2_CR2;
  volatile uint32_t DFSDM2_ISR;
  volatile uint32_t DFSDM2_ICR;
  volatile uint32_t DFSDM2_JCHGR;
  volatile uint32_t DFSDM2_FCR;
  union {
    volatile uint32_t DFSDM2_JDATAR;
    volatile uint32_t DFSDM2_RDATAR;
  };
  volatile uint32_t RESERVED_21C;
  volatile uint32_t DFSDM2_AWHTR;
  volatile uint32_t DFSDM2_AWLTR;
  volatile uint32_t DFSDM2_AWSR;
  volatile uint32_t DFSDM2_AWCFR;
  volatile uint32_t DFSDM2_EXMAX;
  volatile uint32_t DFSDM2_EXMIN;
  volatile uint32_t DFSDM2_CNVTIMR;
  volatile uint32_t RESERVED_23C[25];
  volatile uint32_t DFSDM3_AWHTR;
  volatile uint32_t DFSDM3_AWLTR;
  volatile uint32_t DFSDM3_AWSR;
  volatile uint32_t DFSDM3_AWCFR;
  volatile uint32_t DFSDM3_EXMAX;
  volatile uint32_t DFSDM3_EXMIN;
  volatile uint32_t DFSDM3_CNVTIMR;
  volatile uint32_t RESERVED_2BC[21];
  volatile uint32_t DFSDM3_JCHGR;
  volatile uint32_t DFSDM3_FCR;
  union {
    volatile uint32_t DFSDM3_JDATAR;
    volatile uint32_t DFSDM3_RDATAR;
  };
  volatile uint32_t RESERVED_31C[25];
  volatile uint32_t DFSDM3_CR1;
  volatile uint32_t DFSDM3_CR2;
  volatile uint32_t DFSDM3_ISR;
  volatile uint32_t DFSDM3_ICR;
} zl_dfsdm1_t;

#define ZL_DFSDM1 ((zl_dfsdm1_t *)0x40017400u)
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
  volatile uint32_t RESERVED_E0[8];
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
  volatile uint32_t RESERVED_164[167];
  volatile uint32_t DSI_WCFGR;
  volatile uint32_t DSI_WCR;
  volatile uint32_t DSI_WIER;
  volatile uint32_t DSI_WISR;
  volatile uint32_t DSI_WIFCR;
  volatile uint32_t RESERVED_414;
  volatile uint32_t DSI_WPCR1;
  volatile uint32_t DSI_WPCR2;
  volatile uint32_t DSI_WPCR3;
  volatile uint32_t DSI_WPCR4;
  volatile uint32_t DSI_WPCR5;
  volatile uint32_t RESERVED_42C;
  volatile uint32_t DSI_WRPCR;
} zl_dsi_t;

#define ZL_DSI ((zl_dsi_t *)0x40016C00u)

#define ZL_RCC_AHB1EN_OTGHSULPI (1u << 30)
#define ZL_RCC_AHB1EN_OTGHS (1u << 29)
#define ZL_RCC_AHB1EN_ETHMACPTP (1u << 28)
#define ZL_RCC_AHB1EN_ETHMACRX (1u << 27)
#define ZL_RCC_AHB1EN_ETHMACTX (1u << 26)
#define ZL_RCC_AHB1EN_ETHMAC (1u << 25)
#define ZL_RCC_AHB1EN_DMA2D (1u << 23)
#define ZL_RCC_AHB1EN_DMA2 (1u << 22)
#define ZL_RCC_AHB1EN_DMA1 (1u << 21)
#define ZL_RCC_AHB1EN_CCMDATARAM (1u << 20)
#define ZL_RCC_AHB1EN_BKPSRAM (1u << 18)
#define ZL_RCC_AHB1EN_CRC (1u << 12)
#define ZL_RCC_AHB1EN_GPIOK (1u << 10)
#define ZL_RCC_AHB1EN_GPIOJ (1u << 9)
#define ZL_RCC_AHB1EN_GPIOI (1u << 8)
#define ZL_RCC_AHB1EN_GPIOH (1u << 7)
#define ZL_RCC_AHB1EN_GPIOG (1u << 6)
#define ZL_RCC_AHB1EN_GPIOF (1u << 5)
#define ZL_RCC_AHB1EN_GPIOE (1u << 4)
#define ZL_RCC_AHB1EN_GPIOD (1u << 3)
#define ZL_RCC_AHB1EN_GPIOC (1u << 2)
#define ZL_RCC_AHB1EN_GPIOB (1u << 1)
#define ZL_RCC_AHB1EN_GPIOA (1u << 0)
#define ZL_RCC_AHB2EN_OTGFS (1u << 7)
#define ZL_RCC_AHB2EN_RNG (1u << 6)
#define ZL_RCC_AHB2EN_HASH (1u << 5)
#define ZL_RCC_AHB2EN_CRYP (1u << 4)
#define ZL_RCC_AHB2EN_DCMI (1u << 0)
#define ZL_RCC_AHB3EN_FMC (1u << 0)
#define ZL_RCC_AHB3EN_QSPI (1u << 1)
#define ZL_RCC_APB1EN_TIM2 (1u << 0)
#define ZL_RCC_APB1EN_TIM3 (1u << 1)
#define ZL_RCC_APB1EN_TIM4 (1u << 2)
#define ZL_RCC_APB1EN_TIM5 (1u << 3)
#define ZL_RCC_APB1EN_TIM6 (1u << 4)
#define ZL_RCC_APB1EN_TIM7 (1u << 5)
#define ZL_RCC_APB1EN_TIM12 (1u << 6)
#define ZL_RCC_APB1EN_TIM13 (1u << 7)
#define ZL_RCC_APB1EN_TIM14 (1u << 8)
#define ZL_RCC_APB1EN_WWDG (1u << 11)
#define ZL_RCC_APB1EN_SPI2 (1u << 14)
#define ZL_RCC_APB1EN_SPI3 (1u << 15)
#define ZL_RCC_APB1EN_USART2 (1u << 17)
#define ZL_RCC_APB1EN_USART3 (1u << 18)
#define ZL_RCC_APB1EN_UART4 (1u << 19)
#define ZL_RCC_APB1EN_UART5 (1u << 20)
#define ZL_RCC_APB1EN_I2C1 (1u << 21)
#define ZL_RCC_APB1EN_I2C2 (1u << 22)
#define ZL_RCC_APB1EN_I2C3 (1u << 23)
#define ZL_RCC_APB1EN_CAN1 (1u << 25)
#define ZL_RCC_APB1EN_CAN2 (1u << 26)
#define ZL_RCC_APB1EN_PWR (1u << 28)
#define ZL_RCC_APB1EN_DAC (1u << 29)
#define ZL_RCC_APB1EN_UART7ENR (1u << 30)
#define ZL_RCC_APB1EN_UART8ENR (1u << 31)
#define ZL_RCC_APB1EN_SPDIFRX (1u << 16)
#define ZL_RCC_APB1EN_CEC (1u << 27)
#define ZL_RCC_APB1EN_LPTMI1 (1u << 9)
#define ZL_RCC_APB1EN_I2C4 (1u << 24)
#define ZL_RCC_APB2EN_TIM1 (1u << 0)
#define ZL_RCC_APB2EN_TIM8 (1u << 1)
#define ZL_RCC_APB2EN_USART1 (1u << 4)
#define ZL_RCC_APB2EN_USART6 (1u << 5)
#define ZL_RCC_APB2EN_ADC1 (1u << 8)
#define ZL_RCC_APB2EN_ADC2 (1u << 9)
#define ZL_RCC_APB2EN_ADC3 (1u << 10)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_SPI4ENR (1u << 13)
#define ZL_RCC_APB2EN_SYSCFG (1u << 14)
#define ZL_RCC_APB2EN_TIM9 (1u << 16)
#define ZL_RCC_APB2EN_TIM10 (1u << 17)
#define ZL_RCC_APB2EN_TIM11 (1u << 18)
#define ZL_RCC_APB2EN_SPI5ENR (1u << 20)
#define ZL_RCC_APB2EN_SPI6ENR (1u << 21)
#define ZL_RCC_APB2EN_SAI1 (1u << 22)
#define ZL_RCC_APB2EN_LTDC (1u << 26)
#define ZL_RCC_APB2EN_SAI2 (1u << 23)
#define ZL_RCC_APB2EN_SDMMC1 (1u << 11)
#define ZL_RCC_AHB1LPEN_GPIOALP (1u << 0)
#define ZL_RCC_AHB1LPEN_GPIOBLP (1u << 1)
#define ZL_RCC_AHB1LPEN_GPIOCLP (1u << 2)
#define ZL_RCC_AHB1LPEN_GPIODLP (1u << 3)
#define ZL_RCC_AHB1LPEN_GPIOELP (1u << 4)
#define ZL_RCC_AHB1LPEN_GPIOFLP (1u << 5)
#define ZL_RCC_AHB1LPEN_GPIOGLP (1u << 6)
#define ZL_RCC_AHB1LPEN_GPIOHLP (1u << 7)
#define ZL_RCC_AHB1LPEN_GPIOILP (1u << 8)
#define ZL_RCC_AHB1LPEN_GPIOJLP (1u << 9)
#define ZL_RCC_AHB1LPEN_GPIOKLP (1u << 10)
#define ZL_RCC_AHB1LPEN_CRCLP (1u << 12)
#define ZL_RCC_AHB1LPEN_FLITFLP (1u << 15)
#define ZL_RCC_AHB1LPEN_SRAM1LP (1u << 16)
#define ZL_RCC_AHB1LPEN_SRAM2LP (1u << 17)
#define ZL_RCC_AHB1LPEN_BKPSRAMLP (1u << 18)
#define ZL_RCC_AHB1LPEN_SRAM3LP (1u << 19)
#define ZL_RCC_AHB1LPEN_DMA1LP (1u << 21)
#define ZL_RCC_AHB1LPEN_DMA2LP (1u << 22)
#define ZL_RCC_AHB1LPEN_DMA2DLP (1u << 23)
#define ZL_RCC_AHB1LPEN_ETHMACLP (1u << 25)
#define ZL_RCC_AHB1LPEN_ETHMACTXLP (1u << 26)
#define ZL_RCC_AHB1LPEN_ETHMACRXLP (1u << 27)
#define ZL_RCC_AHB1LPEN_ETHMACPTPLP (1u << 28)
#define ZL_RCC_AHB1LPEN_OTGHSLP (1u << 29)
#define ZL_RCC_AHB1LPEN_OTGHSULPILP (1u << 30)
#define ZL_RCC_AHB2LPEN_OTGFSLP (1u << 7)
#define ZL_RCC_AHB2LPEN_RNGLP (1u << 6)
#define ZL_RCC_AHB2LPEN_HASHLP (1u << 5)
#define ZL_RCC_AHB2LPEN_CRYPLP (1u << 4)
#define ZL_RCC_AHB2LPEN_DCMILP (1u << 0)
#define ZL_RCC_AHB3LPEN_FMCLP (1u << 0)
#define ZL_RCC_AHB3LPEN_QSPILP (1u << 1)
#define ZL_RCC_APB1LPEN_TIM2LP (1u << 0)
#define ZL_RCC_APB1LPEN_TIM3LP (1u << 1)
#define ZL_RCC_APB1LPEN_TIM4LP (1u << 2)
#define ZL_RCC_APB1LPEN_TIM5LP (1u << 3)
#define ZL_RCC_APB1LPEN_TIM6LP (1u << 4)
#define ZL_RCC_APB1LPEN_TIM7LP (1u << 5)
#define ZL_RCC_APB1LPEN_TIM12LP (1u << 6)
#define ZL_RCC_APB1LPEN_TIM13LP (1u << 7)
#define ZL_RCC_APB1LPEN_TIM14LP (1u << 8)
#define ZL_RCC_APB1LPEN_WWDGLP (1u << 11)
#define ZL_RCC_APB1LPEN_SPI2LP (1u << 14)
#define ZL_RCC_APB1LPEN_SPI3LP (1u << 15)
#define ZL_RCC_APB1LPEN_USART2LP (1u << 17)
#define ZL_RCC_APB1LPEN_USART3LP (1u << 18)
#define ZL_RCC_APB1LPEN_UART4LP (1u << 19)
#define ZL_RCC_APB1LPEN_UART5LP (1u << 20)
#define ZL_RCC_APB1LPEN_I2C1LP (1u << 21)
#define ZL_RCC_APB1LPEN_I2C2LP (1u << 22)
#define ZL_RCC_APB1LPEN_I2C3LP (1u << 23)
#define ZL_RCC_APB1LPEN_CAN1LP (1u << 25)
#define ZL_RCC_APB1LPEN_CAN2LP (1u << 26)
#define ZL_RCC_APB1LPEN_PWRLP (1u << 28)
#define ZL_RCC_APB1LPEN_DACLP (1u << 29)
#define ZL_RCC_APB1LPEN_UART7LP (1u << 30)
#define ZL_RCC_APB1LPEN_UART8LP (1u << 31)
#define ZL_RCC_APB1LPEN_SPDIFRXLP (1u << 16)
#define ZL_RCC_APB1LPEN_CECLP (1u << 27)
#define ZL_RCC_APB1LPEN_LPTIM1LP (1u << 9)
#define ZL_RCC_APB1LPEN_I2C4LP (1u << 24)
#define ZL_RCC_APB2LPEN_TIM1LP (1u << 0)
#define ZL_RCC_APB2LPEN_TIM8LP (1u << 1)
#define ZL_RCC_APB2LPEN_USART1LP (1u << 4)
#define ZL_RCC_APB2LPEN_USART6LP (1u << 5)
#define ZL_RCC_APB2LPEN_ADC1LP (1u << 8)
#define ZL_RCC_APB2LPEN_ADC2LP (1u << 9)
#define ZL_RCC_APB2LPEN_ADC3LP (1u << 10)
#define ZL_RCC_APB2LPEN_SPI1LP (1u << 12)
#define ZL_RCC_APB2LPEN_SPI4LP (1u << 13)
#define ZL_RCC_APB2LPEN_SYSCFGLP (1u << 14)
#define ZL_RCC_APB2LPEN_TIM9LP (1u << 16)
#define ZL_RCC_APB2LPEN_TIM10LP (1u << 17)
#define ZL_RCC_APB2LPEN_TIM11LP (1u << 18)
#define ZL_RCC_APB2LPEN_SPI5LP (1u << 20)
#define ZL_RCC_APB2LPEN_SPI6LP (1u << 21)
#define ZL_RCC_APB2LPEN_SAI1LP (1u << 22)
#define ZL_RCC_APB2LPEN_LTDCLP (1u << 26)
#define ZL_RCC_APB2LPEN_SAI2LP (1u << 23)
#define ZL_RCC_APB2LPEN_SDMMC1LP (1u << 11)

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
