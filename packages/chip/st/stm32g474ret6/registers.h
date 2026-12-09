/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32G474（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
#define ZL_CRC ((zl_crc_t *)0x40023000u)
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
#define ZL_I2C3 ((zl_i2c1_t *)0x40007800u)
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
  volatile uint32_t RESERVED_54[7];
  volatile uint32_t SEC1R;
  volatile uint32_t SEC2R;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40022000u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CR;
  volatile uint32_t APB1L_FZ;
  volatile uint32_t APB1H_FZ;
  volatile uint32_t APB2_FZ;
} zl_dbgmcu_t;

#define ZL_DBGMCU ((zl_dbgmcu_t *)0xE0042000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t ICSCR;
  volatile uint32_t CFGR;
  volatile uint32_t PLLCFGR;
  volatile uint32_t RESERVED_10[2];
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
  volatile uint32_t CRRCR;
  volatile uint32_t CCIPR2;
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
  volatile uint32_t RESERVED_58[10];
  volatile uint32_t CR5;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x50060800u)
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
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x48000000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x48000400u)
#define ZL_GPIOC ((zl_gpioa_t *)0x48000800u)
#define ZL_GPIOD ((zl_gpioa_t *)0x48000C00u)
#define ZL_GPIOE ((zl_gpioa_t *)0x48001000u)
#define ZL_GPIOF ((zl_gpioa_t *)0x48001400u)
#define ZL_GPIOG ((zl_gpioa_t *)0x48001800u)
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
typedef struct {
  volatile uint32_t RESERVED_0[6];
  union {
    volatile uint32_t CCMR1_Input;
    volatile uint32_t CCMR1_Output;
  };
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t CNT;
  volatile uint32_t RESERVED_28;
  volatile uint32_t ARR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CCR1;
  volatile uint32_t RESERVED_38[3];
  volatile uint32_t BDTR;
  volatile uint32_t RESERVED_48[3];
  volatile uint32_t DTR2;
  volatile uint32_t RESERVED_58;
  volatile uint32_t TISEL;
  volatile uint32_t AF1;
  volatile uint32_t AF2;
  volatile uint32_t OR1;
  volatile uint32_t RESERVED_6C[220];
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
} zl_tim16_t;

/* TIM16：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR1@0x0(16 位)、CR2@0x4(16 位)、DIER@0xC(16 位)、SR@0x10(16 位)、EGR@0x14(16 位)、CCER@0x20(16 位)、PSC@0x28(16 位)、RCR@0x30(16 位)
 */
#define ZL_TIM16 ((zl_tim16_t *)0x40014400u)
#define ZL_TIM17 ((zl_tim16_t *)0x40014800u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CR2;
  volatile uint32_t SMCR;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t RESERVED_14;
  union {
    volatile uint32_t CCMR1_Input;
    volatile uint32_t CCMR1_Output;
  };
  union {
    volatile uint32_t CCMR2_Input;
    volatile uint32_t CCMR2_Output;
  };
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t RESERVED_28;
  volatile uint32_t ARR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CCR1;
  volatile uint32_t CCR2;
  volatile uint32_t CCR3;
  volatile uint32_t CCR4;
  volatile uint32_t BDTR;
  volatile uint32_t CCR5;
  volatile uint32_t CCR6;
  volatile uint32_t CCMR3_Output;
  volatile uint32_t DTR2;
  volatile uint32_t ECR;
  volatile uint32_t TISEL;
  volatile uint32_t AF1;
  volatile uint32_t AF2;
  volatile uint32_t RESERVED_68[221];
  volatile uint32_t DCR;
  volatile uint32_t DMAR;
} zl_tim1_t;

/* TIM1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR1@0x0(16 位)、EGR@0x14(16 位)、PSC@0x28(16 位)、RCR@0x30(16 位)
 */
#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
#define ZL_TIM20 ((zl_tim1_t *)0x40015000u)
#define ZL_TIM8 ((zl_tim1_t *)0x40013400u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CR2;
  volatile uint32_t SMCR;
  volatile uint32_t DIER;
  volatile uint32_t SR;
  volatile uint32_t RESERVED_14;
  union {
    volatile uint32_t CCMR1_Input;
    volatile uint32_t CCMR1_Output;
  };
  union {
    volatile uint32_t CCMR2_Input;
    volatile uint32_t CCMR2_Output;
  };
  volatile uint32_t RESERVED_20;
  volatile uint32_t CNT;
  volatile uint32_t RESERVED_28;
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

/* TIM2：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR1@0x0(16 位)、EGR@0x14(16 位)、CCER@0x20(16 位)、PSC@0x28(16 位)
 */
#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
#define ZL_TIM5 ((zl_tim2_t *)0x40000C00u)
#define ZL_TIM3 ((zl_tim2_t *)0x40000400u)
#define ZL_TIM4 ((zl_tim2_t *)0x40000800u)
typedef struct {
  volatile uint32_t RESERVED_0[9];
  volatile uint32_t CNT;
  volatile uint32_t RESERVED_28;
  volatile uint32_t ARR;
} zl_tim6_t;

/* TIM6：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR1@0x0(16 位)、CR2@0x4(16 位)、DIER@0xC(16 位)、SR@0x10(16 位)、EGR@0x14(16 位)、PSC@0x28(16 位)
 */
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
  volatile uint32_t OR;
} zl_lptim1_t;

#define ZL_LPTIM1 ((zl_lptim1_t *)0x40007C00u)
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
  volatile uint32_t PRESC;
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
  volatile uint32_t I2SCFGR;
  volatile uint32_t I2SPR;
} zl_spi1_t;

/* SPI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DR8@0xC(8 位)
 */
#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
#define ZL_SPI4 ((zl_spi1_t *)0x40013C00u)
#define ZL_SPI3 ((zl_spi1_t *)0x40003C00u)
#define ZL_SPI2 ((zl_spi1_t *)0x40003800u)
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
  volatile uint32_t TR;
  volatile uint32_t DR;
  volatile uint32_t SSR;
  volatile uint32_t ICSR;
  volatile uint32_t PRER;
  volatile uint32_t WUTR;
  volatile uint32_t CR;
  volatile uint32_t RESERVED_1C[2];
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
  volatile uint32_t RESERVED_58;
  volatile uint32_t SCR;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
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

#define ZL_FMC ((zl_fmc_t *)0xA0000000u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t IFCR;
  volatile uint32_t CH1_CR;
  volatile uint32_t CH1_NDTR;
  volatile uint32_t CH1_PAR;
  volatile uint32_t CH1_MAR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t CH2_CR;
  volatile uint32_t CH2_NDTR;
  volatile uint32_t CH2_PAR;
  volatile uint32_t CH2_MAR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t CH3_CR;
  volatile uint32_t CH3_NDTR;
  volatile uint32_t CH3_PAR;
  volatile uint32_t CH3_MAR;
  volatile uint32_t RESERVED_40;
  volatile uint32_t CH4_CR;
  volatile uint32_t CH4_NDTR;
  volatile uint32_t CH4_PAR;
  volatile uint32_t CH4_MAR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t CH5_CR;
  volatile uint32_t CH5_NDTR;
  volatile uint32_t CH5_PAR;
  volatile uint32_t CH5_MAR;
  volatile uint32_t RESERVED_68;
  volatile uint32_t CH6_CR;
  volatile uint32_t CH6_NDTR;
  volatile uint32_t CH6_PAR;
  volatile uint32_t CH6_MAR;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t CH7_CR;
  volatile uint32_t CH7_NDTR;
  volatile uint32_t CH7_PAR;
  volatile uint32_t CH7_MAR;
  volatile uint32_t RESERVED_90;
  volatile uint32_t CH8_CR;
  volatile uint32_t CH8_NDTR;
  volatile uint32_t CH8_PAR;
  volatile uint32_t CH8_MAR;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
#define ZL_DMA2 ((zl_dma1_t *)0x40020400u)
typedef struct {
  volatile uint32_t CCR0;
  volatile uint32_t CCR1;
  volatile uint32_t CCR2;
  volatile uint32_t CCR3;
  volatile uint32_t CCR4;
  volatile uint32_t CCR5;
  volatile uint32_t CCR6;
  volatile uint32_t CCR7;
  volatile uint32_t CCR8;
  volatile uint32_t CCR9;
  volatile uint32_t CCR10;
  volatile uint32_t CCR11;
  volatile uint32_t CCR12;
  volatile uint32_t CCR13;
  volatile uint32_t CCR14;
  volatile uint32_t CCR15;
  volatile uint32_t RESERVED_40[16];
  volatile uint32_t CSR;
  volatile uint32_t CFR;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t RGCR0;
  volatile uint32_t RGCR1;
  volatile uint32_t RGCR2;
  volatile uint32_t RGCR3;
  volatile uint32_t RESERVED_110[12];
  volatile uint32_t RGSR;
  volatile uint32_t RGCFR;
} zl_dmamux_t;

#define ZL_DMAMUX ((zl_dmamux_t *)0x40020800u)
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
  volatile uint32_t CSR;
  volatile uint32_t CCR;
} zl_vrefbuf_t;

#define ZL_VREFBUF ((zl_vrefbuf_t *)0x40010030u)
typedef struct {
  volatile uint32_t C1CSR;
  volatile uint32_t C2CSR;
  volatile uint32_t C3CSR;
  volatile uint32_t C4CSR;
  volatile uint32_t C5CSR;
  volatile uint32_t C6CSR;
  volatile uint32_t C7CSR;
} zl_comp_t;

#define ZL_COMP ((zl_comp_t *)0x40010200u)
typedef struct {
  volatile uint32_t OPAMP1_CSR;
  volatile uint32_t OPAMP2_CSR;
  volatile uint32_t OPAMP3_CSR;
  volatile uint32_t OPAMP4_CSR;
  volatile uint32_t OPAMP5_CSR;
  volatile uint32_t OPAMP6_CSR;
  volatile uint32_t OPAMP1_TCMR;
  volatile uint32_t OPAMP2_TCMR;
  volatile uint32_t OPAMP3_TCMR;
  volatile uint32_t OPAMP4_TCMR;
  volatile uint32_t OPAMP5_TCMR;
  volatile uint32_t OPAMP6_TCMR;
} zl_opamp_t;

#define ZL_OPAMP ((zl_opamp_t *)0x40010300u)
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

#define ZL_HRTIM_Master ((zl_hrtim_master_t *)0x40016800u)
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
  volatile uint32_t CR2;
  volatile uint32_t EEFR3;
} zl_hrtim_tima_t;

#define ZL_HRTIM_TIMA ((zl_hrtim_tima_t *)0x40016880u)
#define ZL_HRTIM_TIMB ((zl_hrtim_tima_t *)0x40016900u)
#define ZL_HRTIM_TIMC ((zl_hrtim_tima_t *)0x40016980u)
#define ZL_HRTIM_TIMD ((zl_hrtim_tima_t *)0x40016A00u)
#define ZL_HRTIM_TIME ((zl_hrtim_tima_t *)0x40016A80u)
#define ZL_HRTIM_TIMF ((zl_hrtim_tima_t *)0x40016B00u)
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
  volatile uint32_t DLLCR;
  volatile uint32_t FLTINR1;
  volatile uint32_t FLTINR2;
  volatile uint32_t BDMUPR;
  volatile uint32_t BDTAUPR;
  volatile uint32_t BDTBUPR;
  volatile uint32_t BDTCUPR;
  volatile uint32_t BDTDUPR;
  volatile uint32_t BDTEUPR;
  volatile uint32_t BDMADR;
  volatile uint32_t BDTFUPR;
  volatile uint32_t ADCER;
  volatile uint32_t ADCUR;
  volatile uint32_t ADCPS1;
  volatile uint32_t ADCPS2;
  volatile uint32_t FLTINR3;
  volatile uint32_t FLTINR4;
} zl_hrtim_common_t;

#define ZL_HRTIM_Common ((zl_hrtim_common_t *)0x40016B80u)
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
#define ZL_QUADSPI ((zl_quadspi_t *)0xA0001000u)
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
  volatile uint32_t RESERVED_50[2];
  volatile uint32_t STR1;
  volatile uint32_t STR2;
  volatile uint32_t STMODR;
} zl_dac1_t;

#define ZL_DAC1 ((zl_dac1_t *)0x50000800u)
#define ZL_DAC2 ((zl_dac1_t *)0x50000C00u)
#define ZL_DAC3 ((zl_dac1_t *)0x50001000u)
#define ZL_DAC4 ((zl_dac1_t *)0x50001400u)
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
  volatile uint32_t RESERVED_B8[2];
  volatile uint32_t GCOMP;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x50000000u)
#define ZL_ADC2 ((zl_adc1_t *)0x50000100u)
#define ZL_ADC3 ((zl_adc1_t *)0x50000400u)
#define ZL_ADC4 ((zl_adc1_t *)0x50000500u)
#define ZL_ADC5 ((zl_adc1_t *)0x50000600u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t CCR;
  volatile uint32_t CDR;
} zl_adc12_common_t;

#define ZL_ADC12_Common ((zl_adc12_common_t *)0x50000300u)
#define ZL_ADC345_Common ((zl_adc12_common_t *)0x50000700u)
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
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t WDATA;
  volatile uint32_t RDATA;
} zl_cordic_t;

#define ZL_CORDIC ((zl_cordic_t *)0x40020C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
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
} zl_sai_t;

#define ZL_SAI ((zl_sai_t *)0x40015400u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t RESERVED_8;
  volatile uint32_t FLTCR;
  volatile uint32_t RESERVED_10[7];
  volatile uint32_t IER;
  volatile uint32_t SR;
  volatile uint32_t MISR;
  volatile uint32_t RESERVED_38;
  volatile uint32_t SCR;
  volatile uint32_t RESERVED_40[48];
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

#define ZL_TAMP ((zl_tamp_t *)0x40002400u)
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
  volatile uint32_t RXGFC;
  volatile uint32_t XIDAM;
  volatile uint32_t HPMS;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t RXF0S;
  volatile uint32_t RXF0A;
  volatile uint32_t RXF1S;
  volatile uint32_t RXF1A;
  volatile uint32_t RESERVED_A0[8];
  volatile uint32_t TXBC;
  volatile uint32_t TXFQS;
  volatile uint32_t TXBRP;
  volatile uint32_t TXBAR;
  volatile uint32_t TXBCR;
  volatile uint32_t TXBTO;
  volatile uint32_t TXBCF;
  volatile uint32_t TXBTIE;
  volatile uint32_t TXBCIE;
  volatile uint32_t TXEFS;
  volatile uint32_t TXEFA;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t CKDIV;
} zl_fdcan_t;

#define ZL_FDCAN ((zl_fdcan_t *)0x4000A400u)
#define ZL_FDCAN1 ((zl_fdcan_t *)0x40006400u)
#define ZL_FDCAN2 ((zl_fdcan_t *)0x40006800u)
#define ZL_FDCAN3 ((zl_fdcan_t *)0x40006C00u)
typedef struct {
  volatile uint32_t CFGR1;
  volatile uint32_t CFGR2;
  volatile uint32_t RESERVED_8;
  volatile uint32_t CR;
  volatile uint32_t IMR;
  volatile uint32_t SR;
  volatile uint32_t ICR;
  volatile uint32_t TX_ORDSETR;
  volatile uint32_t TX_PAYSZR;
  volatile uint32_t TXDR;
  volatile uint32_t RX_ORDSETR;
  volatile uint32_t RX_PAYSZR;
  volatile uint32_t RXDR;
  volatile uint32_t RX_ORDEXTR1;
  volatile uint32_t RX_ORDEXTR2;
} zl_ucpd1_t;

#define ZL_UCPD1 ((zl_ucpd1_t *)0x4000A000u)
typedef struct {
  volatile uint32_t EP0R;
  volatile uint32_t EP1R;
  volatile uint32_t EP2R;
  volatile uint32_t EP3R;
  volatile uint32_t EP4R;
  volatile uint32_t EP5R;
  volatile uint32_t EP6R;
  volatile uint32_t EP7R;
  volatile uint32_t RESERVED_20[8];
  volatile uint32_t CNTR;
  volatile uint32_t ISTR;
  volatile uint32_t FNR;
  volatile uint32_t DADDR;
  volatile uint32_t BTABLE;
  volatile uint32_t RESERVED_54;
  volatile uint32_t BCDR;
} zl_usb_t;

#define ZL_USB ((zl_usb_t *)0x40005C00u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
} zl_crs_t;

#define ZL_CRS ((zl_crs_t *)0x40002000u)

#define ZL_RCC_AHB1EN_DMA1 (1u << 0)
#define ZL_RCC_AHB1EN_DMA2 (1u << 1)
#define ZL_RCC_AHB1EN_DMAMUX1 (1u << 2)
#define ZL_RCC_AHB1EN_CORDIC (1u << 3)
#define ZL_RCC_AHB1EN_FMAC (1u << 4)
#define ZL_RCC_AHB1EN_FLASH (1u << 8)
#define ZL_RCC_AHB1EN_CRC (1u << 12)
#define ZL_RCC_AHB2EN_GPIOA (1u << 0)
#define ZL_RCC_AHB2EN_GPIOB (1u << 1)
#define ZL_RCC_AHB2EN_GPIOC (1u << 2)
#define ZL_RCC_AHB2EN_GPIOD (1u << 3)
#define ZL_RCC_AHB2EN_GPIOE (1u << 4)
#define ZL_RCC_AHB2EN_GPIOF (1u << 5)
#define ZL_RCC_AHB2EN_GPIOG (1u << 6)
#define ZL_RCC_AHB2EN_ADC12 (1u << 13)
#define ZL_RCC_AHB2EN_ADC345 (1u << 14)
#define ZL_RCC_AHB2EN_DAC1 (1u << 16)
#define ZL_RCC_AHB2EN_DAC2 (1u << 17)
#define ZL_RCC_AHB2EN_DAC3 (1u << 18)
#define ZL_RCC_AHB2EN_DAC4 (1u << 19)
#define ZL_RCC_AHB2EN_AES (1u << 24)
#define ZL_RCC_AHB2EN_RNG (1u << 26)
#define ZL_RCC_AHB3EN_FMC (1u << 0)
#define ZL_RCC_AHB3EN_QSPI (1u << 8)
#define ZL_RCC_APB1ENR1_TIM2 (1u << 0)
#define ZL_RCC_APB1ENR1_TIM3 (1u << 1)
#define ZL_RCC_APB1ENR1_TIM4 (1u << 2)
#define ZL_RCC_APB1ENR1_TIM5 (1u << 3)
#define ZL_RCC_APB1ENR1_TIM6 (1u << 4)
#define ZL_RCC_APB1ENR1_TIM7 (1u << 5)
#define ZL_RCC_APB1ENR1_CRS (1u << 8)
#define ZL_RCC_APB1ENR1_RTCAPB (1u << 10)
#define ZL_RCC_APB1ENR1_WWDG (1u << 11)
#define ZL_RCC_APB1ENR1_SPI2 (1u << 14)
#define ZL_RCC_APB1ENR1_SPI3 (1u << 15)
#define ZL_RCC_APB1ENR1_USART2 (1u << 17)
#define ZL_RCC_APB1ENR1_USART3 (1u << 18)
#define ZL_RCC_APB1ENR1_UART4 (1u << 19)
#define ZL_RCC_APB1ENR1_UART5 (1u << 20)
#define ZL_RCC_APB1ENR1_I2C1 (1u << 21)
#define ZL_RCC_APB1ENR1_I2C2 (1u << 22)
#define ZL_RCC_APB1ENR1_USB (1u << 23)
#define ZL_RCC_APB1ENR1_FDCAN (1u << 25)
#define ZL_RCC_APB1ENR1_PWR (1u << 28)
#define ZL_RCC_APB1ENR1_I2C3 (1u << 30)
#define ZL_RCC_APB1ENR1_LPTIM1 (1u << 31)
#define ZL_RCC_APB1ENR2_LPUART1 (1u << 0)
#define ZL_RCC_APB1ENR2_I2C4 (1u << 1)
#define ZL_RCC_APB1ENR2_UCPD1 (1u << 8)
#define ZL_RCC_APB2EN_SYSCFG (1u << 0)
#define ZL_RCC_APB2EN_TIM1 (1u << 11)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_TIM8 (1u << 13)
#define ZL_RCC_APB2EN_USART1 (1u << 14)
#define ZL_RCC_APB2EN_SPI4 (1u << 15)
#define ZL_RCC_APB2EN_TIM15 (1u << 16)
#define ZL_RCC_APB2EN_TIM16 (1u << 17)
#define ZL_RCC_APB2EN_TIM17 (1u << 18)
#define ZL_RCC_APB2EN_TIM20 (1u << 20)
#define ZL_RCC_APB2EN_SAI1 (1u << 21)
#define ZL_RCC_APB2EN_HRTIM1 (1u << 26)
#define ZL_RCC_AHB1SMEN_DMA1SM (1u << 0)
#define ZL_RCC_AHB1SMEN_DMA2SM (1u << 1)
#define ZL_RCC_AHB1SMEN_DMAMUX1SM (1u << 2)
#define ZL_RCC_AHB1SMEN_CORDICSM (1u << 3)
#define ZL_RCC_AHB1SMEN_FMACSM (1u << 4)
#define ZL_RCC_AHB1SMEN_FLASHSM (1u << 8)
#define ZL_RCC_AHB1SMEN_SRAM1SM (1u << 9)
#define ZL_RCC_AHB1SMEN_CRCSM (1u << 12)
#define ZL_RCC_AHB2SMEN_GPIOASM (1u << 0)
#define ZL_RCC_AHB2SMEN_GPIOBSM (1u << 1)
#define ZL_RCC_AHB2SMEN_GPIOCSM (1u << 2)
#define ZL_RCC_AHB2SMEN_GPIODSM (1u << 3)
#define ZL_RCC_AHB2SMEN_GPIOESM (1u << 4)
#define ZL_RCC_AHB2SMEN_GPIOFSM (1u << 5)
#define ZL_RCC_AHB2SMEN_GPIOGSM (1u << 6)
#define ZL_RCC_AHB2SMEN_CCMSRAMSM (1u << 9)
#define ZL_RCC_AHB2SMEN_SRAM2SM (1u << 10)
#define ZL_RCC_AHB2SMEN_ADC12SM (1u << 13)
#define ZL_RCC_AHB2SMEN_ADC345SM (1u << 14)
#define ZL_RCC_AHB2SMEN_DAC1SM (1u << 16)
#define ZL_RCC_AHB2SMEN_DAC2SM (1u << 17)
#define ZL_RCC_AHB2SMEN_DAC3SM (1u << 18)
#define ZL_RCC_AHB2SMEN_DAC4SM (1u << 19)
#define ZL_RCC_AHB2SMEN_AESSM (1u << 24)
#define ZL_RCC_AHB2SMEN_RNG (1u << 26)
#define ZL_RCC_AHB3SMEN_FMCSM (1u << 0)
#define ZL_RCC_AHB3SMEN_QSPISM (1u << 8)
#define ZL_RCC_APB1SMENR1_TIM2SM (1u << 0)
#define ZL_RCC_APB1SMENR1_TIM3SM (1u << 1)
#define ZL_RCC_APB1SMENR1_TIM4SM (1u << 2)
#define ZL_RCC_APB1SMENR1_TIM5SM (1u << 3)
#define ZL_RCC_APB1SMENR1_TIM6SM (1u << 4)
#define ZL_RCC_APB1SMENR1_TIM7SM (1u << 5)
#define ZL_RCC_APB1SMENR1_CRSSM (1u << 8)
#define ZL_RCC_APB1SMENR1_RTCAPBSM (1u << 10)
#define ZL_RCC_APB1SMENR1_WWDGSM (1u << 11)
#define ZL_RCC_APB1SMENR1_SPI2SM (1u << 14)
#define ZL_RCC_APB1SMENR1_SPI3SM (1u << 15)
#define ZL_RCC_APB1SMENR1_USART2SM (1u << 17)
#define ZL_RCC_APB1SMENR1_USART3SM (1u << 18)
#define ZL_RCC_APB1SMENR1_UART4SM (1u << 19)
#define ZL_RCC_APB1SMENR1_UART5SM (1u << 20)
#define ZL_RCC_APB1SMENR1_I2C1SM (1u << 21)
#define ZL_RCC_APB1SMENR1_I2C2SM (1u << 22)
#define ZL_RCC_APB1SMENR1_USBSM (1u << 23)
#define ZL_RCC_APB1SMENR1_FDCANSM (1u << 25)
#define ZL_RCC_APB1SMENR1_PWRSM (1u << 28)
#define ZL_RCC_APB1SMENR1_I2C3SM (1u << 30)
#define ZL_RCC_APB1SMENR1_LPTIM1SM (1u << 31)
#define ZL_RCC_APB1SMENR2_LPUART1SM (1u << 0)
#define ZL_RCC_APB1SMENR2_I2C4SM (1u << 1)
#define ZL_RCC_APB1SMENR2_UCPD1SM (1u << 8)
#define ZL_RCC_APB2SMEN_SYSCFGSM (1u << 0)
#define ZL_RCC_APB2SMEN_TIM1SM (1u << 11)
#define ZL_RCC_APB2SMEN_SPI1SM (1u << 12)
#define ZL_RCC_APB2SMEN_TIM8SM (1u << 13)
#define ZL_RCC_APB2SMEN_USART1SM (1u << 14)
#define ZL_RCC_APB2SMEN_SPI4SM (1u << 15)
#define ZL_RCC_APB2SMEN_TIM15SM (1u << 16)
#define ZL_RCC_APB2SMEN_TIM16SM (1u << 17)
#define ZL_RCC_APB2SMEN_TIM17SM (1u << 18)
#define ZL_RCC_APB2SMEN_TIM20SM (1u << 20)
#define ZL_RCC_APB2SMEN_SAI1SM (1u << 21)
#define ZL_RCC_APB2SMEN_HRTIM1SM (1u << 26)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */
#define ZL_PORT_G 6u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
