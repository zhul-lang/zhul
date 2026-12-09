/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32F410（CPU CM4，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t CCR;
} zl_adc_common_t;

#define ZL_ADC_Common ((zl_adc_common_t *)0x40012300u)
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
typedef struct {
  volatile uint32_t DR;
  volatile uint32_t IDR;
  volatile uint32_t CR;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
typedef struct {
  volatile uint32_t DBGMCU_IDCODE;
  volatile uint32_t DBGMCU_CR;
  volatile uint32_t DBGMCU_APB1_FZ;
  volatile uint32_t DBGMCU_APB2_FZ;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0xE0042000u)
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
  volatile uint32_t ACR;
  volatile uint32_t KEYR;
  volatile uint32_t OPTKEYR;
  volatile uint32_t SR;
  volatile uint32_t CR;
  volatile uint32_t OPTCR;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40023C00u)
typedef struct {
  volatile uint32_t KR;
  volatile uint32_t PR;
  volatile uint32_t RLR;
  volatile uint32_t SR;
} zl_iwdg_t;

#define ZL_IWDG ((zl_iwdg_t *)0x40003000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CSR;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t PLLCFGR;
  volatile uint32_t CFGR;
  volatile uint32_t CIR;
  volatile uint32_t AHB1RSTR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t APB1RSTR;
  volatile uint32_t APB2RSTR;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t AHB1ENR;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t APB1ENR;
  volatile uint32_t APB2ENR;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t AHB1LPENR;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t APB1LPENR;
  volatile uint32_t APB2LPENR;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t BDCR;
  volatile uint32_t CSR;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t SSCGR;
  volatile uint32_t RESERVED_84[2];
  volatile uint32_t DCKCFGR;
  volatile uint32_t RESERVED_90;
  volatile uint32_t DCKCFGR2;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40023800u)
typedef struct {
  volatile uint32_t TR;
  volatile uint32_t DR;
  volatile uint32_t CR;
  volatile uint32_t ISR;
  volatile uint32_t PRER;
  volatile uint32_t WUTR;
  volatile uint32_t CALIBR;
  volatile uint32_t ALRMAR;
  volatile uint32_t ALRMBR;
  volatile uint32_t WPR;
  volatile uint32_t SSR;
  volatile uint32_t SHIFTR;
  volatile uint32_t TSTR;
  volatile uint32_t TSDR;
  volatile uint32_t TSSSR;
  volatile uint32_t CALR;
  volatile uint32_t TAFCR;
  volatile uint32_t ALRMASSR;
  volatile uint32_t ALRMBSSR;
  volatile uint32_t RESERVED_4C;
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
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
typedef struct {
  volatile uint32_t MEMRM;
  volatile uint32_t PMC;
  volatile uint32_t EXTICR1;
  volatile uint32_t EXTICR2;
  volatile uint32_t EXTICR3;
  volatile uint32_t EXTICR4;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t CMPCR;
  volatile uint32_t RESERVED_24[2];
  volatile uint32_t CFGR;
} zl_syscfg_t;

#define ZL_SYSCFG ((zl_syscfg_t *)0x40013800u)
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
} zl_tim1_t;

#define ZL_TIM1 ((zl_tim1_t *)0x40010000u)
#define ZL_TIM8 ((zl_tim1_t *)0x40010400u)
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
  volatile uint32_t RESERVED_38[6];
  volatile uint32_t OR;
} zl_tim11_t;

#define ZL_TIM11 ((zl_tim11_t *)0x40014800u)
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
} zl_tim5_t;

#define ZL_TIM5 ((zl_tim5_t *)0x40000C00u)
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
} zl_tim9_t;

#define ZL_TIM9 ((zl_tim9_t *)0x40014000u)
typedef struct {
  volatile uint32_t SR;
  volatile uint32_t DR;
  volatile uint32_t BRR;
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t GTPR;
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40011000u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
#define ZL_USART6 ((zl_usart1_t *)0x40011400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFR;
  volatile uint32_t SR;
} zl_wwdg_t;

#define ZL_WWDG ((zl_wwdg_t *)0x40002C00u)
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
} zl_gpioh_t;

#define ZL_GPIOH ((zl_gpioh_t *)0x40021C00u)
#define ZL_GPIOC ((zl_gpioh_t *)0x40020800u)
#define ZL_GPIOB ((zl_gpioh_t *)0x40020400u)
#define ZL_GPIOA ((zl_gpioh_t *)0x40020000u)
typedef struct {
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t OAR1;
  volatile uint32_t OAR2;
  volatile uint32_t DR;
  volatile uint32_t SR1;
  volatile uint32_t SR2;
  volatile uint32_t CCR;
  volatile uint32_t TRISE;
} zl_i2c2_t;

#define ZL_I2C2 ((zl_i2c2_t *)0x40005800u)
#define ZL_I2C1 ((zl_i2c2_t *)0x40005400u)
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
#define ZL_SPI5 ((zl_spi1_t *)0x40015000u)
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
} zl_nvic_t;

#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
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
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x40080000u)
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
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
  volatile uint32_t CFGR;
  volatile uint32_t CR;
  volatile uint32_t CMP;
  volatile uint32_t ARR;
  volatile uint32_t CNT;
  volatile uint32_t OPTR;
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
} zl_i2c4_t;

#define ZL_I2C4 ((zl_i2c4_t *)0x40006000u)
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

#define ZL_RCC_AHB1EN_GPIOA (1u << 0)
#define ZL_RCC_AHB1EN_GPIOB (1u << 1)
#define ZL_RCC_AHB1EN_GPIOC (1u << 2)
#define ZL_RCC_AHB1EN_GPIOH (1u << 7)
#define ZL_RCC_AHB1EN_CRC (1u << 12)
#define ZL_RCC_AHB1EN_DMA1 (1u << 21)
#define ZL_RCC_AHB1EN_DMA2 (1u << 22)
#define ZL_RCC_AHB1EN_RNG (1u << 31)
#define ZL_RCC_APB1EN_TIM5 (1u << 3)
#define ZL_RCC_APB1EN_TIM6 (1u << 4)
#define ZL_RCC_APB1EN_LPTIM1 (1u << 9)
#define ZL_RCC_APB1EN_RTCAPB (1u << 10)
#define ZL_RCC_APB1EN_WWDG (1u << 11)
#define ZL_RCC_APB1EN_SPI2 (1u << 14)
#define ZL_RCC_APB1EN_USART2 (1u << 17)
#define ZL_RCC_APB1EN_I2C1 (1u << 21)
#define ZL_RCC_APB1EN_I2C2 (1u << 22)
#define ZL_RCC_APB1EN_I2C4 (1u << 24)
#define ZL_RCC_APB1EN_PWR (1u << 28)
#define ZL_RCC_APB1EN_DAC (1u << 29)
#define ZL_RCC_APB2EN_TIM1 (1u << 0)
#define ZL_RCC_APB2EN_USART1 (1u << 4)
#define ZL_RCC_APB2EN_USART6 (1u << 5)
#define ZL_RCC_APB2EN_ADC1 (1u << 8)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_SYSCFG (1u << 14)
#define ZL_RCC_APB2EN_EXTIT (1u << 15)
#define ZL_RCC_APB2EN_TIM9 (1u << 16)
#define ZL_RCC_APB2EN_TIM11 (1u << 18)
#define ZL_RCC_APB2EN_SPI5 (1u << 20)
#define ZL_RCC_AHB1LPEN_GPIOALP (1u << 0)
#define ZL_RCC_AHB1LPEN_GPIOBLP (1u << 1)
#define ZL_RCC_AHB1LPEN_GPIOCLP (1u << 2)
#define ZL_RCC_AHB1LPEN_GPIOHLP (1u << 7)
#define ZL_RCC_AHB1LPEN_CRCLP (1u << 12)
#define ZL_RCC_AHB1LPEN_FLITFLP (1u << 15)
#define ZL_RCC_AHB1LPEN_SRAM1LP (1u << 16)
#define ZL_RCC_AHB1LPEN_DMA1LP (1u << 21)
#define ZL_RCC_AHB1LPEN_DMA2LP (1u << 22)
#define ZL_RCC_AHB1LPEN_RNGLP (1u << 31)
#define ZL_RCC_APB1LPEN_TIM5LP (1u << 3)
#define ZL_RCC_APB1LPEN_TIM6LP (1u << 4)
#define ZL_RCC_APB1LPEN_LPTIM1LP (1u << 9)
#define ZL_RCC_APB1LPEN_RTCAPBLP (1u << 10)
#define ZL_RCC_APB1LPEN_WWDGLP (1u << 11)
#define ZL_RCC_APB1LPEN_SPI2LP (1u << 14)
#define ZL_RCC_APB1LPEN_USART2LP (1u << 17)
#define ZL_RCC_APB1LPEN_I2C1LP (1u << 21)
#define ZL_RCC_APB1LPEN_I2C2LP (1u << 22)
#define ZL_RCC_APB1LPEN_I2C4LP (1u << 24)
#define ZL_RCC_APB1LPEN_PWRLP (1u << 28)
#define ZL_RCC_APB1LPEN_DACLP (1u << 29)
#define ZL_RCC_APB2LPEN_TIM1LP (1u << 0)
#define ZL_RCC_APB2LPEN_USART1LP (1u << 4)
#define ZL_RCC_APB2LPEN_USART6LP (1u << 5)
#define ZL_RCC_APB2LPEN_ADC1LP (1u << 8)
#define ZL_RCC_APB2LPEN_SDIOLP (1u << 11)
#define ZL_RCC_APB2LPEN_SPI1LP (1u << 12)
#define ZL_RCC_APB2LPEN_SYSCFGLP (1u << 14)
#define ZL_RCC_APB2LPEN_EXTITLP (1u << 15)
#define ZL_RCC_APB2LPEN_TIM9LP (1u << 16)
#define ZL_RCC_APB2LPEN_TIM11LP (1u << 18)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_H 7u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
