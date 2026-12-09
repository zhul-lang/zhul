/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32L4x6（CPU CM4，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
  volatile uint32_t CCR1;
  volatile uint32_t CNDTR1;
  volatile uint32_t CPAR1;
  volatile uint32_t CMAR1;
  volatile uint32_t RESERVED_18;
  volatile uint32_t CCR2;
  volatile uint32_t CNDTR2;
  volatile uint32_t CPAR2;
  volatile uint32_t CMAR2;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t CCR3;
  volatile uint32_t CNDTR3;
  volatile uint32_t CPAR3;
  volatile uint32_t CMAR3;
  volatile uint32_t RESERVED_40;
  volatile uint32_t CCR4;
  volatile uint32_t CNDTR4;
  volatile uint32_t CPAR4;
  volatile uint32_t CMAR4;
  volatile uint32_t RESERVED_54;
  volatile uint32_t CCR5;
  volatile uint32_t CNDTR5;
  volatile uint32_t CPAR5;
  volatile uint32_t CMAR5;
  volatile uint32_t RESERVED_68;
  volatile uint32_t CCR6;
  volatile uint32_t CNDTR6;
  volatile uint32_t CPAR6;
  volatile uint32_t CMAR6;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t CCR7;
  volatile uint32_t CNDTR7;
  volatile uint32_t CPAR7;
  volatile uint32_t CMAR7;
  volatile uint32_t RESERVED_90[6];
  volatile uint32_t CSELR;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
#define ZL_DMA2 ((zl_dma1_t *)0x40020400u)
typedef struct {
  volatile uint32_t DR;
  volatile uint32_t IDR;
  volatile uint32_t CR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t INIT;
  volatile uint32_t POL;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t FCR;
  volatile uint32_t SR;
  volatile uint32_t CLR;
  volatile uint32_t RESERVED_10;
  volatile uint32_t RAM_COM0;
  volatile uint32_t RESERVED_18;
  volatile uint32_t RAM_COM1;
  volatile uint32_t RESERVED_20;
  volatile uint32_t RAM_COM2;
  volatile uint32_t RESERVED_28;
  volatile uint32_t RAM_COM3;
  volatile uint32_t RESERVED_30;
  volatile uint32_t RAM_COM4;
  volatile uint32_t RESERVED_38;
  volatile uint32_t RAM_COM5;
  volatile uint32_t RESERVED_40;
  volatile uint32_t RAM_COM6;
  volatile uint32_t RESERVED_48;
  volatile uint32_t RAM_COM7;
} zl_lcd_t;

#define ZL_LCD ((zl_lcd_t *)0x40002400u)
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
  volatile uint32_t COMP1_CSR;
  volatile uint32_t COMP2_CSR;
} zl_comp_t;

#define ZL_COMP ((zl_comp_t *)0x40010200u)
typedef struct {
  volatile uint32_t CSSA;
  volatile uint32_t CSL;
  volatile uint32_t NVDSSA;
  volatile uint32_t NVDSL;
  volatile uint32_t VDSSA;
  volatile uint32_t VDSL;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t CR;
} zl_firewall_t;

#define ZL_FIREWALL ((zl_firewall_t *)0x40011C00u)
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
#define ZL_I2C4 ((zl_i2c1_t *)0x40008400u)
typedef struct {
  volatile uint32_t ACR;
  volatile uint32_t PDKEYR;
  volatile uint32_t KEYR;
  volatile uint32_t OPTKEYR;
  volatile uint32_t SR;
  volatile uint32_t CR;
  volatile uint32_t ECCR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t OPTR;
  volatile uint32_t PCROP1SR;
  volatile uint32_t PCROP1ER;
  volatile uint32_t WRP1AR;
  volatile uint32_t WRP1BR;
  volatile uint32_t RESERVED_34[4];
  volatile uint32_t PCROP2SR;
  volatile uint32_t PCROP2ER;
  volatile uint32_t WRP2AR;
  volatile uint32_t WRP2BR;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40022000u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CR;
  volatile uint32_t APB1_FZR1;
  volatile uint32_t APB1_FZR2;
  volatile uint32_t APB2_FZR;
} zl_dbgmcu_t;

#define ZL_DBGMCU ((zl_dbgmcu_t *)0xE0042000u)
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
  volatile uint32_t ICSCR;
  volatile uint32_t CFGR;
  volatile uint32_t PLLCFGR;
  volatile uint32_t PLLSAI1CFGR;
  volatile uint32_t PLLSAI2CFGR;
  volatile uint32_t CIER;
  volatile uint32_t CIFR;
  volatile uint32_t CICR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t AHB1RSTR;
  volatile uint32_t AHB2RSTR;
  volatile uint32_t AHB3RSTR;
  volatile uint32_t RESERVED_34;
  volatile uint32_t APB1RSTR1;
  volatile uint32_t APB1RSTR2;
  volatile uint32_t APB2RSTR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t AHB1ENR;
  volatile uint32_t AHB2ENR;
  volatile uint32_t AHB3ENR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t APB1ENR1;
  volatile uint32_t APB1ENR2;
  volatile uint32_t APB2ENR;
  volatile uint32_t RESERVED_64;
  volatile uint32_t AHB1SMENR;
  volatile uint32_t AHB2SMENR;
  volatile uint32_t AHB3SMENR;
  volatile uint32_t RESERVED_74;
  volatile uint32_t APB1SMENR1;
  volatile uint32_t APB1SMENR2;
  volatile uint32_t APB2SMENR;
  volatile uint32_t RESERVED_84;
  volatile uint32_t CCIPR;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t BDCR;
  volatile uint32_t CSR;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40021000u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t CR4;
  volatile uint32_t SR1;
  volatile uint32_t SR2;
  volatile uint32_t SCR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t PUCRA;
  volatile uint32_t PDCRA;
  volatile uint32_t PUCRB;
  volatile uint32_t PDCRB;
  volatile uint32_t PUCRC;
  volatile uint32_t PDCRC;
  volatile uint32_t PUCRD;
  volatile uint32_t PDCRD;
  volatile uint32_t PUCRE;
  volatile uint32_t PDCRE;
  volatile uint32_t PUCRF;
  volatile uint32_t PDCRF;
  volatile uint32_t PUCRG;
  volatile uint32_t PDCRG;
  volatile uint32_t PUCRH;
  volatile uint32_t PDCRH;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
typedef struct {
  volatile uint32_t MEMRMP;
  volatile uint32_t CFGR1;
  volatile uint32_t EXTICR1;
  volatile uint32_t EXTICR2;
  volatile uint32_t EXTICR3;
  volatile uint32_t EXTICR4;
  volatile uint32_t SCSR;
  volatile uint32_t CFGR2;
  volatile uint32_t SWPR;
  volatile uint32_t SKR;
} zl_syscfg_t;

#define ZL_SYSCFG ((zl_syscfg_t *)0x40010000u)
typedef struct {
  volatile uint32_t CHCFG0R1;
  volatile uint32_t CHCFG0R2;
  volatile uint32_t AWSCD0R;
  volatile uint32_t CHWDAT0R;
  volatile uint32_t CHDATIN0R;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t CHCFG1R1;
  volatile uint32_t CHCFG1R2;
  volatile uint32_t AWSCD1R;
  volatile uint32_t CHWDAT1R;
  volatile uint32_t CHDATIN1R;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CHCFG2R1;
  volatile uint32_t CHCFG2R2;
  volatile uint32_t AWSCD2R;
  volatile uint32_t CHWDAT2R;
  volatile uint32_t CHDATIN2R;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t CHCFG3R1;
  volatile uint32_t CHCFG3R2;
  volatile uint32_t AWSCD3R;
  volatile uint32_t CHWDAT3R;
  volatile uint32_t CHDATIN3R;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t CHCFG4R1;
  volatile uint32_t CHCFG4R2;
  volatile uint32_t AWSCD4R;
  volatile uint32_t CHWDAT4R;
  volatile uint32_t CHDATIN4R;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t CHCFG5R1;
  volatile uint32_t CHCFG5R2;
  volatile uint32_t AWSCD5R;
  volatile uint32_t CHWDAT5R;
  volatile uint32_t CHDATIN5R;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t CHCFG6R1;
  volatile uint32_t CHCFG6R2;
  volatile uint32_t AWSCD6R;
  volatile uint32_t CHWDAT6R;
  volatile uint32_t CHDATIN6R;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t CHCFG7R1;
  volatile uint32_t CHCFG7R2;
  volatile uint32_t AWSCD7R;
  volatile uint32_t CHWDAT7R;
  volatile uint32_t CHDATIN7R;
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
  volatile uint32_t RESERVED_13C[49];
  volatile uint32_t DFSDM1_CR1;
  volatile uint32_t DFSDM1_CR2;
  volatile uint32_t DFSDM1_ISR;
  volatile uint32_t DFSDM1_ICR;
  volatile uint32_t DFSDM1_JCHGR;
  volatile uint32_t DFSDM1_FCR;
  volatile uint32_t DFSDM1_JDATAR;
  volatile uint32_t DFSDM1_RDATAR;
  volatile uint32_t DFSDM1_AWHTR;
  volatile uint32_t DFSDM1_AWLTR;
  volatile uint32_t DFSDM1_AWSR;
  volatile uint32_t DFSDM1_AWCFR;
  volatile uint32_t DFSDM1_EXMAX;
  volatile uint32_t DFSDM1_EXMIN;
  volatile uint32_t DFSDM1_CNVTIMR;
  volatile uint32_t RESERVED_23C[49];
  volatile uint32_t DFSDM2_CR1;
  volatile uint32_t DFSDM2_CR2;
  volatile uint32_t DFSDM2_ISR;
  volatile uint32_t DFSDM2_ICR;
  volatile uint32_t DFSDM2_JCHGR;
  volatile uint32_t DFSDM2_FCR;
  volatile uint32_t DFSDM2_JDATAR;
  volatile uint32_t DFSDM2_RDATAR;
  volatile uint32_t DFSDM2_AWHTR;
  volatile uint32_t DFSDM2_AWLTR;
  volatile uint32_t DFSDM2_AWSR;
  volatile uint32_t DFSDM2_AWCFR;
  volatile uint32_t DFSDM2_EXMAX;
  volatile uint32_t DFSDM2_EXMIN;
  volatile uint32_t DFSDM2_CNVTIMR;
  volatile uint32_t RESERVED_33C[49];
  volatile uint32_t DFSDM3_CR1;
  volatile uint32_t DFSDM3_CR2;
  volatile uint32_t DFSDM3_ISR;
  volatile uint32_t DFSDM3_ICR;
  volatile uint32_t DFSDM3_JCHGR;
  volatile uint32_t DFSDM3_FCR;
  volatile uint32_t DFSDM3_JDATAR;
  volatile uint32_t DFSDM3_RDATAR;
  volatile uint32_t DFSDM3_AWHTR;
  volatile uint32_t DFSDM3_AWLTR;
  volatile uint32_t DFSDM3_AWSR;
  volatile uint32_t DFSDM3_AWCFR;
  volatile uint32_t DFSDM3_EXMAX;
  volatile uint32_t DFSDM3_EXMIN;
  volatile uint32_t DFSDM3_CNVTIMR;
} zl_dfsdm1_t;

#define ZL_DFSDM1 ((zl_dfsdm1_t *)0x40016000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x50060800u)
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
} zl_aes_t;

#define ZL_AES ((zl_aes_t *)0x50060000u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t IER;
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t CFGR2;
  volatile uint32_t SMPR1;
  volatile uint32_t SMPR2;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t TR1;
  volatile uint32_t TR2;
  volatile uint32_t TR3;
  volatile uint32_t RESERVED_2C;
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
  volatile uint32_t DIFSEL;
  volatile uint32_t CALFACT;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x50040000u)
#define ZL_ADC2 ((zl_adc1_t *)0x50040100u)
#define ZL_ADC3 ((zl_adc1_t *)0x50040200u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t CCR;
  volatile uint32_t CDR;
} zl_adc_common_t;

#define ZL_ADC_Common ((zl_adc_common_t *)0x50040300u)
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
  volatile uint32_t BRR;
  volatile uint32_t ASCR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x48000000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x48000400u)
#define ZL_GPIOC ((zl_gpioa_t *)0x48000800u)
#define ZL_GPIOD ((zl_gpioa_t *)0x48000C00u)
#define ZL_GPIOE ((zl_gpioa_t *)0x48001000u)
#define ZL_GPIOF ((zl_gpioa_t *)0x48001400u)
#define ZL_GPIOG ((zl_gpioa_t *)0x48001800u)
#define ZL_GPIOH ((zl_gpioa_t *)0x48001C00u)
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
  volatile uint32_t BRR;
} zl_gpioi_t;

#define ZL_GPIOI ((zl_gpioi_t *)0x48002000u)
typedef struct {
  volatile uint32_t RESERVED_0;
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

#define ZL_SAI1 ((zl_sai1_t *)0x40015400u)
#define ZL_SAI2 ((zl_sai1_t *)0x40015800u)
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
  volatile uint32_t OR;
} zl_tim2_t;

#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
#define ZL_TIM3 ((zl_tim2_t *)0x40000400u)
#define ZL_TIM4 ((zl_tim2_t *)0x40000800u)
#define ZL_TIM5 ((zl_tim2_t *)0x40000C00u)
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
} zl_tim15_t;

#define ZL_TIM15 ((zl_tim15_t *)0x40014000u)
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
  volatile uint32_t OR1;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t OR2;
} zl_tim16_t;

#define ZL_TIM16 ((zl_tim16_t *)0x40014400u)
#define ZL_TIM17 ((zl_tim16_t *)0x40014800u)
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
  volatile uint32_t OR1;
  volatile uint32_t CCMR3_Output;
  volatile uint32_t CCR5;
  volatile uint32_t CCR6;
  volatile uint32_t OR2;
  volatile uint32_t OR3;
} zl_tim1_t;

#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
#define ZL_TIM8 ((zl_tim1_t *)0x40013400u)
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
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
  volatile uint32_t CFGR;
  volatile uint32_t CR;
  volatile uint32_t CMP;
  volatile uint32_t ARR;
  volatile uint32_t CNT;
} zl_lptim1_t;

#define ZL_LPTIM1 ((zl_lptim1_t *)0x40007C00u)
#define ZL_LPTIM2 ((zl_lptim1_t *)0x40009400u)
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
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40013800u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
#define ZL_USART3 ((zl_usart1_t *)0x40004800u)
#define ZL_UART4 ((zl_usart1_t *)0x40004C00u)
#define ZL_UART5 ((zl_usart1_t *)0x40005000u)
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
} zl_lpuart1_t;

#define ZL_LPUART1 ((zl_lpuart1_t *)0x40008000u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SR;
  volatile uint32_t DR;
  volatile uint32_t CRCPR;
  volatile uint32_t RXCRCR;
  volatile uint32_t TXCRCR;
} zl_spi1_t;

#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
#define ZL_SPI2 ((zl_spi1_t *)0x40003800u)
#define ZL_SPI3 ((zl_spi1_t *)0x40003C00u)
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

#define ZL_SDMMC1 ((zl_sdmmc1_t *)0x40012800u)
typedef struct {
  volatile uint32_t IMR1;
  volatile uint32_t EMR1;
  volatile uint32_t RTSR1;
  volatile uint32_t FTSR1;
  volatile uint32_t SWIER1;
  volatile uint32_t PR1;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t IMR2;
  volatile uint32_t EMR2;
  volatile uint32_t RTSR2;
  volatile uint32_t FTSR2;
  volatile uint32_t SWIER2;
  volatile uint32_t PR2;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40010400u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t CCR;
} zl_vrefbuf_t;

#define ZL_VREFBUF ((zl_vrefbuf_t *)0x40010030u)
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
  volatile uint32_t FS_GOTGCTL;
  volatile uint32_t FS_GOTGINT;
  volatile uint32_t FS_GAHBCFG;
  volatile uint32_t FS_GUSBCFG;
  volatile uint32_t FS_GRSTCTL;
  volatile uint32_t FS_GINTSTS;
  volatile uint32_t FS_GINTMSK;
  union {
    volatile uint32_t FS_GRXSTSR_Device;
    volatile uint32_t FS_GRXSTSR_Host;
  };
  volatile uint32_t RESERVED_20;
  volatile uint32_t FS_GRXFSIZ;
  union {
    volatile uint32_t FS_GNPTXFSIZ_Device;
    volatile uint32_t FS_GNPTXFSIZ_Host;
  };
  volatile uint32_t FS_GNPTXSTS;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t FS_GCCFG;
  volatile uint32_t FS_CID;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t FS_HPTXFSIZ;
  volatile uint32_t FS_DIEPTXF1;
  volatile uint32_t FS_DIEPTXF2;
  volatile uint32_t FS_DIEPTXF3;
} zl_otg_fs_global_t;

#define ZL_OTG_FS_GLOBAL ((zl_otg_fs_global_t *)0x50000000u)
typedef struct {
  volatile uint32_t FS_HCFG;
  volatile uint32_t HFIR;
  volatile uint32_t FS_HFNUM;
  volatile uint32_t RESERVED_C;
  volatile uint32_t FS_HPTXSTS;
  volatile uint32_t HAINT;
  volatile uint32_t HAINTMSK;
  volatile uint32_t RESERVED_1C[9];
  volatile uint32_t FS_HPRT;
  volatile uint32_t RESERVED_44[47];
  volatile uint32_t FS_HCCHAR0;
  volatile uint32_t RESERVED_104;
  volatile uint32_t FS_HCINT0;
  volatile uint32_t FS_HCINTMSK0;
  volatile uint32_t FS_HCTSIZ0;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t FS_HCCHAR1;
  volatile uint32_t RESERVED_124;
  volatile uint32_t FS_HCINT1;
  volatile uint32_t FS_HCINTMSK1;
  volatile uint32_t FS_HCTSIZ1;
  volatile uint32_t RESERVED_134[3];
  volatile uint32_t FS_HCCHAR2;
  volatile uint32_t RESERVED_144;
  volatile uint32_t FS_HCINT2;
  volatile uint32_t FS_HCINTMSK2;
  volatile uint32_t FS_HCTSIZ2;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t FS_HCCHAR3;
  volatile uint32_t RESERVED_164;
  volatile uint32_t FS_HCINT3;
  volatile uint32_t FS_HCINTMSK3;
  volatile uint32_t FS_HCTSIZ3;
  volatile uint32_t RESERVED_174[3];
  volatile uint32_t FS_HCCHAR4;
  volatile uint32_t RESERVED_184;
  volatile uint32_t FS_HCINT4;
  volatile uint32_t FS_HCINTMSK4;
  volatile uint32_t FS_HCTSIZ4;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t FS_HCCHAR5;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t FS_HCINT5;
  volatile uint32_t FS_HCINTMSK5;
  volatile uint32_t FS_HCTSIZ5;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t FS_HCCHAR6;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t FS_HCINT6;
  volatile uint32_t FS_HCINTMSK6;
  volatile uint32_t FS_HCTSIZ6;
  volatile uint32_t RESERVED_1D4[3];
  volatile uint32_t FS_HCCHAR7;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t FS_HCINT7;
  volatile uint32_t FS_HCINTMSK7;
  volatile uint32_t FS_HCTSIZ7;
} zl_otg_fs_host_t;

#define ZL_OTG_FS_HOST ((zl_otg_fs_host_t *)0x50000400u)
typedef struct {
  volatile uint32_t FS_DCFG;
  volatile uint32_t FS_DCTL;
  volatile uint32_t FS_DSTS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t FS_DIEPMSK;
  volatile uint32_t FS_DOEPMSK;
  volatile uint32_t FS_DAINT;
  volatile uint32_t FS_DAINTMSK;
  volatile uint32_t RESERVED_20[2];
  volatile uint32_t DVBUSDIS;
  volatile uint32_t DVBUSPULSE;
  volatile uint32_t RESERVED_30;
  volatile uint32_t DIEPEMPMSK;
  volatile uint32_t RESERVED_38[50];
  volatile uint32_t FS_DIEPCTL0;
  volatile uint32_t RESERVED_104;
  volatile uint32_t DIEPINT0;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t DIEPTSIZ0;
  volatile uint32_t RESERVED_114;
  volatile uint32_t DTXFSTS0;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t DIEPCTL1;
  volatile uint32_t RESERVED_124;
  volatile uint32_t DIEPINT1;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t DIEPTSIZ1;
  volatile uint32_t RESERVED_134;
  volatile uint32_t DTXFSTS1;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t DIEPCTL2;
  volatile uint32_t RESERVED_144;
  volatile uint32_t DIEPINT2;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t DIEPTSIZ2;
  volatile uint32_t RESERVED_154;
  volatile uint32_t DTXFSTS2;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t DIEPCTL3;
  volatile uint32_t RESERVED_164;
  volatile uint32_t DIEPINT3;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t DIEPTSIZ3;
  volatile uint32_t RESERVED_174;
  volatile uint32_t DTXFSTS3;
  volatile uint32_t RESERVED_17C[97];
  volatile uint32_t DOEPCTL0;
  volatile uint32_t RESERVED_304;
  volatile uint32_t DOEPINT0;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t DOEPTSIZ0;
  volatile uint32_t RESERVED_314[3];
  volatile uint32_t DOEPCTL1;
  volatile uint32_t RESERVED_324;
  volatile uint32_t DOEPINT1;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t DOEPTSIZ1;
  volatile uint32_t RESERVED_334[3];
  volatile uint32_t DOEPCTL2;
  volatile uint32_t RESERVED_344;
  volatile uint32_t DOEPINT2;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t DOEPTSIZ2;
  volatile uint32_t RESERVED_354[3];
  volatile uint32_t DOEPCTL3;
  volatile uint32_t RESERVED_364;
  volatile uint32_t DOEPINT3;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t DOEPTSIZ3;
} zl_otg_fs_device_t;

#define ZL_OTG_FS_DEVICE ((zl_otg_fs_device_t *)0x50000800u)
typedef struct {
  volatile uint32_t FS_PCGCCTL;
} zl_otg_fs_pwrclk_t;

#define ZL_OTG_FS_PWRCLK ((zl_otg_fs_pwrclk_t *)0x50000E00u)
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
} zl_swpmi1_t;

#define ZL_SWPMI1 ((zl_swpmi1_t *)0x40008800u)
typedef struct {
  volatile uint32_t OPAMP1_CSR;
  volatile uint32_t OPAMP1_OTR;
  volatile uint32_t OPAMP1_LPOTR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OPAMP2_CSR;
  volatile uint32_t OPAMP2_OTR;
  volatile uint32_t OPAMP2_LPOTR;
} zl_opamp_t;

#define ZL_OPAMP ((zl_opamp_t *)0x40007800u)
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
} zl_fmc_t;

#define ZL_FMC ((zl_fmc_t *)0xA0000000u)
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
} zl_nvic_t;

#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
} zl_crs_t;

#define ZL_CRS ((zl_crs_t *)0x40006000u)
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
  volatile uint32_t CR;
  volatile uint32_t DIN;
  volatile uint32_t STR;
  volatile uint32_t HR0;
  volatile uint32_t RESERVED_10[4];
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
  volatile uint32_t FPCCR;
  volatile uint32_t FPCAR;
  volatile uint32_t FPSCR;
} zl_fpu_t;

#define ZL_FPU ((zl_fpu_t *)0xE000EF34u)
typedef struct {
  volatile uint32_t MPU_TYPER;
  volatile uint32_t MPU_CTRL;
  volatile uint32_t MPU_RNR;
  volatile uint32_t MPU_RBAR;
  volatile uint32_t MPU_RASR;
} zl_mpu_t;

#define ZL_MPU ((zl_mpu_t *)0xE000ED90u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t LOAD;
  volatile uint32_t VAL;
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
  volatile uint32_t SHPR1;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
  volatile uint32_t SHCRS;
  volatile uint32_t CFSR_UFSR_BFSR_MMFSR;
  volatile uint32_t HFSR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t MMFAR;
  volatile uint32_t BFAR;
  volatile uint32_t AFSR;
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

#define ZL_RCC_AHB1EN_TSC (1u << 16)
#define ZL_RCC_AHB1EN_CRC (1u << 12)
#define ZL_RCC_AHB1EN_FLASH (1u << 8)
#define ZL_RCC_AHB1EN_DMA2 (1u << 1)
#define ZL_RCC_AHB1EN_DMA1 (1u << 0)
#define ZL_RCC_AHB1EN_DMA2D (1u << 17)
#define ZL_RCC_AHB2EN_RNG (1u << 18)
#define ZL_RCC_AHB2EN_AES (1u << 16)
#define ZL_RCC_AHB2EN_ADC (1u << 13)
#define ZL_RCC_AHB2EN_OTGFS (1u << 12)
#define ZL_RCC_AHB2EN_GPIOH (1u << 7)
#define ZL_RCC_AHB2EN_GPIOG (1u << 6)
#define ZL_RCC_AHB2EN_GPIOF (1u << 5)
#define ZL_RCC_AHB2EN_GPIOE (1u << 4)
#define ZL_RCC_AHB2EN_GPIOD (1u << 3)
#define ZL_RCC_AHB2EN_GPIOC (1u << 2)
#define ZL_RCC_AHB2EN_GPIOB (1u << 1)
#define ZL_RCC_AHB2EN_GPIOA (1u << 0)
#define ZL_RCC_AHB2EN_GPIOI (1u << 8)
#define ZL_RCC_AHB2EN_DCMI (1u << 14)
#define ZL_RCC_AHB2EN_HASH1 (1u << 17)
#define ZL_RCC_AHB3EN_QSPI (1u << 8)
#define ZL_RCC_AHB3EN_FMC (1u << 0)
#define ZL_RCC_APB1ENR1_LPTIM1 (1u << 31)
#define ZL_RCC_APB1ENR1_OPAMP (1u << 30)
#define ZL_RCC_APB1ENR1_DAC1 (1u << 29)
#define ZL_RCC_APB1ENR1_PWR (1u << 28)
#define ZL_RCC_APB1ENR1_CAN1 (1u << 25)
#define ZL_RCC_APB1ENR1_I2C3 (1u << 23)
#define ZL_RCC_APB1ENR1_I2C2 (1u << 22)
#define ZL_RCC_APB1ENR1_I2C1 (1u << 21)
#define ZL_RCC_APB1ENR1_UART5 (1u << 20)
#define ZL_RCC_APB1ENR1_UART4 (1u << 19)
#define ZL_RCC_APB1ENR1_USART3 (1u << 18)
#define ZL_RCC_APB1ENR1_USART2 (1u << 17)
#define ZL_RCC_APB1ENR1_SP3 (1u << 15)
#define ZL_RCC_APB1ENR1_SPI2 (1u << 14)
#define ZL_RCC_APB1ENR1_WWDG (1u << 11)
#define ZL_RCC_APB1ENR1_LCD (1u << 9)
#define ZL_RCC_APB1ENR1_TIM7 (1u << 5)
#define ZL_RCC_APB1ENR1_TIM6 (1u << 4)
#define ZL_RCC_APB1ENR1_TIM5 (1u << 3)
#define ZL_RCC_APB1ENR1_TIM4 (1u << 2)
#define ZL_RCC_APB1ENR1_TIM3 (1u << 1)
#define ZL_RCC_APB1ENR1_TIM2 (1u << 0)
#define ZL_RCC_APB1ENR1_RTCAPB (1u << 10)
#define ZL_RCC_APB1ENR1_CRS (1u << 24)
#define ZL_RCC_APB1ENR1_CAN2 (1u << 26)
#define ZL_RCC_APB1ENR2_LPTIM2 (1u << 5)
#define ZL_RCC_APB1ENR2_SWPMI1 (1u << 2)
#define ZL_RCC_APB1ENR2_LPUART1 (1u << 0)
#define ZL_RCC_APB1ENR2_I2C4 (1u << 1)
#define ZL_RCC_APB2EN_DFSDM (1u << 24)
#define ZL_RCC_APB2EN_SAI2 (1u << 22)
#define ZL_RCC_APB2EN_SAI1 (1u << 21)
#define ZL_RCC_APB2EN_TIM17 (1u << 18)
#define ZL_RCC_APB2EN_TIM16 (1u << 17)
#define ZL_RCC_APB2EN_TIM15 (1u << 16)
#define ZL_RCC_APB2EN_USART1 (1u << 14)
#define ZL_RCC_APB2EN_TIM8 (1u << 13)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_TIM1 (1u << 11)
#define ZL_RCC_APB2EN_SDMMC (1u << 10)
#define ZL_RCC_APB2EN_FIREWALL (1u << 7)
#define ZL_RCC_APB2EN_SYSCFG (1u << 0)
#define ZL_RCC_AHB1SMEN_TSCSM (1u << 16)
#define ZL_RCC_AHB1SMEN_CRCSM (1u << 12)
#define ZL_RCC_AHB1SMEN_SRAM1SM (1u << 9)
#define ZL_RCC_AHB1SMEN_FLASHSM (1u << 8)
#define ZL_RCC_AHB1SMEN_DMA2SM (1u << 1)
#define ZL_RCC_AHB1SMEN_DMA1SM (1u << 0)
#define ZL_RCC_AHB1SMEN_DMA2DSM (1u << 17)
#define ZL_RCC_AHB2SMEN_RNGSM (1u << 18)
#define ZL_RCC_AHB2SMEN_AESSM (1u << 16)
#define ZL_RCC_AHB2SMEN_ADCFSSM (1u << 13)
#define ZL_RCC_AHB2SMEN_OTGFSSM (1u << 12)
#define ZL_RCC_AHB2SMEN_SRAM2SM (1u << 9)
#define ZL_RCC_AHB2SMEN_GPIOHSM (1u << 7)
#define ZL_RCC_AHB2SMEN_GPIOGSM (1u << 6)
#define ZL_RCC_AHB2SMEN_GPIOFSM (1u << 5)
#define ZL_RCC_AHB2SMEN_GPIOESM (1u << 4)
#define ZL_RCC_AHB2SMEN_GPIODSM (1u << 3)
#define ZL_RCC_AHB2SMEN_GPIOCSM (1u << 2)
#define ZL_RCC_AHB2SMEN_GPIOBSM (1u << 1)
#define ZL_RCC_AHB2SMEN_GPIOASM (1u << 0)
#define ZL_RCC_AHB2SMEN_GPIOISM (1u << 8)
#define ZL_RCC_AHB2SMEN_DCMISM (1u << 14)
#define ZL_RCC_AHB2SMEN_HASH1SM (1u << 17)
#define ZL_RCC_AHB3SMEN_QSPISM (1u << 8)
#define ZL_RCC_AHB3SMEN_FMCSM (1u << 0)
#define ZL_RCC_APB1SMENR1_LPTIM1SM (1u << 31)
#define ZL_RCC_APB1SMENR1_OPAMPSM (1u << 30)
#define ZL_RCC_APB1SMENR1_DAC1SM (1u << 29)
#define ZL_RCC_APB1SMENR1_PWRSM (1u << 28)
#define ZL_RCC_APB1SMENR1_CAN1SM (1u << 25)
#define ZL_RCC_APB1SMENR1_I2C3SM (1u << 23)
#define ZL_RCC_APB1SMENR1_I2C2SM (1u << 22)
#define ZL_RCC_APB1SMENR1_I2C1SM (1u << 21)
#define ZL_RCC_APB1SMENR1_UART5SM (1u << 20)
#define ZL_RCC_APB1SMENR1_UART4SM (1u << 19)
#define ZL_RCC_APB1SMENR1_USART3SM (1u << 18)
#define ZL_RCC_APB1SMENR1_USART2SM (1u << 17)
#define ZL_RCC_APB1SMENR1_SP3SM (1u << 15)
#define ZL_RCC_APB1SMENR1_SPI2SM (1u << 14)
#define ZL_RCC_APB1SMENR1_WWDGSM (1u << 11)
#define ZL_RCC_APB1SMENR1_LCDSM (1u << 9)
#define ZL_RCC_APB1SMENR1_TIM7SM (1u << 5)
#define ZL_RCC_APB1SMENR1_TIM6SM (1u << 4)
#define ZL_RCC_APB1SMENR1_TIM5SM (1u << 3)
#define ZL_RCC_APB1SMENR1_TIM4SM (1u << 2)
#define ZL_RCC_APB1SMENR1_TIM3SM (1u << 1)
#define ZL_RCC_APB1SMENR1_TIM2SM (1u << 0)
#define ZL_RCC_APB1SMENR1_RTCAPBSM (1u << 10)
#define ZL_RCC_APB1SMENR1_CAN2SM (1u << 26)
#define ZL_RCC_APB1SMENR2_LPTIM2SM (1u << 5)
#define ZL_RCC_APB1SMENR2_SWPMI1SM (1u << 2)
#define ZL_RCC_APB1SMENR2_LPUART1SM (1u << 0)
#define ZL_RCC_APB1SMENR2_I2C4SM (1u << 1)
#define ZL_RCC_APB2SMEN_DFSDMSM (1u << 24)
#define ZL_RCC_APB2SMEN_SAI2SM (1u << 22)
#define ZL_RCC_APB2SMEN_SAI1SM (1u << 21)
#define ZL_RCC_APB2SMEN_TIM17SM (1u << 18)
#define ZL_RCC_APB2SMEN_TIM16SM (1u << 17)
#define ZL_RCC_APB2SMEN_TIM15SM (1u << 16)
#define ZL_RCC_APB2SMEN_USART1SM (1u << 14)
#define ZL_RCC_APB2SMEN_TIM8SM (1u << 13)
#define ZL_RCC_APB2SMEN_SPI1SM (1u << 12)
#define ZL_RCC_APB2SMEN_TIM1SM (1u << 11)
#define ZL_RCC_APB2SMEN_SDMMCSM (1u << 10)
#define ZL_RCC_APB2SMEN_SYSCFGSM (1u << 0)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */
#define ZL_PORT_G 6u /* 与编译器的字母序编号一致 */
#define ZL_PORT_H 7u /* 与编译器的字母序编号一致 */
#define ZL_PORT_I 8u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
