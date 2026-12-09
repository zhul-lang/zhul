/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32U083（CPU CM0+，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
    volatile uint32_t ADC_CHSELR;
    volatile uint32_t ADC_CHSELR_ALTERNATE;
  };
  volatile uint32_t ADC_AWD3TR;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t ADC_DR;
  volatile uint32_t RESERVED_44[23];
  volatile uint32_t ADC_AWD2CR;
  volatile uint32_t ADC_AWD3CR;
  volatile uint32_t RESERVED_A8[3];
  volatile uint32_t ADC_CALFACT;
  volatile uint32_t RESERVED_B8[148];
  volatile uint32_t ADC_CCR;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x40012400u)
typedef struct {
  volatile uint32_t AES_CR;
  volatile uint32_t AES_SR;
  volatile uint32_t AES_DINR;
  volatile uint32_t AES_DOUTR;
  volatile uint32_t AES_KEYR0;
  volatile uint32_t AES_KEYR1;
  volatile uint32_t AES_KEYR2;
  volatile uint32_t AES_KEYR3;
  volatile uint32_t AES_IVR0;
  volatile uint32_t AES_IVR1;
  volatile uint32_t AES_IVR2;
  volatile uint32_t AES_IVR3;
  volatile uint32_t AES_KEYR4;
  volatile uint32_t AES_KEYR5;
  volatile uint32_t AES_KEYR6;
  volatile uint32_t AES_KEYR7;
  volatile uint32_t AES_SUSPR0;
  volatile uint32_t AES_SUSPR1;
  volatile uint32_t AES_SUSPR2;
  volatile uint32_t AES_SUSPR3;
  volatile uint32_t AES_SUSPR4;
  volatile uint32_t AES_SUSPR5;
  volatile uint32_t AES_SUSPR6;
  volatile uint32_t AES_SUSPR7;
  volatile uint32_t RESERVED_60[168];
  volatile uint32_t AES_IER;
  volatile uint32_t AES_ISR;
  volatile uint32_t AES_ICR;
} zl_aes_t;

#define ZL_AES ((zl_aes_t *)0x40026000u)
typedef struct {
  volatile uint32_t COMP1_CSR;
  volatile uint32_t COMP2_CSR;
} zl_comp_t;

#define ZL_COMP ((zl_comp_t *)0x40010200u)
typedef struct {
  volatile uint32_t CRC_DR;
  volatile uint32_t CRC_IDR;
  volatile uint32_t CRC_CR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t CRC_INIT;
  volatile uint32_t CRC_POL;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
typedef struct {
  volatile uint32_t CRS_CR;
  volatile uint32_t CRS_CFGR;
  volatile uint32_t CRS_ISR;
  volatile uint32_t CRS_ICR;
} zl_crs_t;

#define ZL_CRS ((zl_crs_t *)0x40006C00u)
typedef struct {
  volatile uint32_t DAC_CR;
  volatile uint32_t DAC_SWTRGR;
  volatile uint32_t DAC_DHR12R1;
  volatile uint32_t DAC_DHR12L1;
  volatile uint32_t DAC_DHR8R1;
  volatile uint32_t RESERVED_14[6];
  volatile uint32_t DAC_DOR1;
  volatile uint32_t RESERVED_30;
  volatile uint32_t DAC_SR;
  volatile uint32_t DAC_CCR;
  volatile uint32_t DAC_MCR;
  volatile uint32_t DAC_SHSR1;
  volatile uint32_t RESERVED_44;
  volatile uint32_t DAC_SHHR;
  volatile uint32_t DAC_SHRR;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t DBGMCU_IDCODE;
  volatile uint32_t DBGMCU_CR;
  volatile uint32_t DBGMCU_APB1FZR;
  volatile uint32_t DBGMCU_APB2FZR;
  volatile uint32_t RESERVED_10[59];
  volatile uint32_t DBGMCU_SR;
  volatile uint32_t DBGMCU_DBG_AUTH_HOST;
  volatile uint32_t DBGMCU_DBG_AUTH_DEVICE;
  volatile uint32_t RESERVED_108[946];
  volatile uint32_t DBGMCU_PIDR4;
  volatile uint32_t RESERVED_FD4[3];
  volatile uint32_t DBGMCU_PIDR0;
  volatile uint32_t DBGMCU_PIDR1;
  volatile uint32_t DBGMCU_PIDR2;
  volatile uint32_t DBGMCU_PIDR3;
  volatile uint32_t DBGMCU_CIDR0;
  volatile uint32_t DBGMCU_CIDR1;
  volatile uint32_t DBGMCU_CIDR2;
  volatile uint32_t DBGMCU_CIDR3;
} zl_dbgmcu_t;

#define ZL_DBGMCU ((zl_dbgmcu_t *)0x40015800u)
typedef struct {
  volatile uint32_t DMAMUX_C0CR;
  volatile uint32_t DMAMUX_C1CR;
  volatile uint32_t DMAMUX_C2CR;
  volatile uint32_t DMAMUX_C3CR;
  volatile uint32_t DMAMUX_C4CR;
  volatile uint32_t DMAMUX_C5CR;
  volatile uint32_t DMAMUX_C6CR;
  volatile uint32_t DMAMUX_C7CR;
  volatile uint32_t DMAMUX_C8CR;
  volatile uint32_t DMAMUX_C9CR;
  volatile uint32_t DMAMUX_C10CR;
  volatile uint32_t DMAMUX_C11CR;
  volatile uint32_t RESERVED_30[20];
  volatile uint32_t DMAMUX_CSR;
  volatile uint32_t DMAMUX_CFR;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t DMAMUX_RG0CR;
  volatile uint32_t DMAMUX_RG1CR;
  volatile uint32_t DMAMUX_RG2CR;
  volatile uint32_t DMAMUX_RG3CR;
  volatile uint32_t RESERVED_110[12];
  volatile uint32_t DMAMUX_RGSR;
  volatile uint32_t DMAMUX_RGCFR;
} zl_dmamux_t;

#define ZL_DMAMUX ((zl_dmamux_t *)0x40020800u)
typedef struct {
  volatile uint32_t DMA_ISR;
  volatile uint32_t DMA_IFCR;
  volatile uint32_t DMA_CCR1;
  volatile uint32_t DMA_CNDTR1;
  volatile uint32_t DMA_CPAR1;
  volatile uint32_t DMA_CMAR1;
  volatile uint32_t RESERVED_18;
  volatile uint32_t DMA_CCR2;
  volatile uint32_t DMA_CNDTR2;
  volatile uint32_t DMA_CPAR2;
  volatile uint32_t DMA_CMAR2;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t DMA_CCR3;
  volatile uint32_t DMA_CNDTR3;
  volatile uint32_t DMA_CPAR3;
  volatile uint32_t DMA_CMAR3;
  volatile uint32_t RESERVED_40;
  volatile uint32_t DMA_CCR4;
  volatile uint32_t DMA_CNDTR4;
  volatile uint32_t DMA_CPAR4;
  volatile uint32_t DMA_CMAR4;
  volatile uint32_t RESERVED_54;
  volatile uint32_t DMA_CCR5;
  volatile uint32_t DMA_CNDTR5;
  volatile uint32_t DMA_CPAR5;
  volatile uint32_t DMA_CMAR5;
  volatile uint32_t RESERVED_68;
  volatile uint32_t DMA_CCR6;
  volatile uint32_t DMA_CNDTR6;
  volatile uint32_t DMA_CPAR6;
  volatile uint32_t DMA_CMAR6;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t DMA_CCR7;
  volatile uint32_t DMA_CNDTR7;
  volatile uint32_t DMA_CPAR7;
  volatile uint32_t DMA_CMAR7;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
#define ZL_DMA2 ((zl_dma1_t *)0x40020400u)
typedef struct {
  volatile uint32_t EXTI_RTSR1;
  volatile uint32_t EXTI_FTSR1;
  volatile uint32_t EXTI_SWIER1;
  volatile uint32_t EXTI_RPR1;
  volatile uint32_t EXTI_FPR1;
  volatile uint32_t RESERVED_14[19];
  volatile uint32_t EXTI_EXTICR1;
  volatile uint32_t EXTI_EXTICR2;
  volatile uint32_t EXTI_EXTICR3;
  volatile uint32_t EXTI_EXTICR4;
  volatile uint32_t RESERVED_70[4];
  volatile uint32_t EXTI_IMR1;
  volatile uint32_t EXTI_EMR1;
  volatile uint32_t RESERVED_88[2];
  volatile uint32_t EXTI_IMR2;
  volatile uint32_t EXTI_EMR2;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40021800u)
typedef struct {
  volatile uint32_t FLASH_ACR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t FLASH_KEYR;
  volatile uint32_t FLASH_OPTKEYR;
  volatile uint32_t FLASH_SR;
  volatile uint32_t FLASH_CR;
  volatile uint32_t FLASH_ECCR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t FLASH_OPTR;
  volatile uint32_t RESERVED_24[2];
  volatile uint32_t FLASH_WRP1AR;
  volatile uint32_t FLASH_WRP1BR;
  volatile uint32_t RESERVED_34[19];
  volatile uint32_t FLASH_SECR;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40022000u)
typedef struct {
  volatile uint32_t GPIOA_MODER;
  volatile uint32_t GPIOA_OTYPER;
  volatile uint32_t GPIOA_OSPEEDR;
  volatile uint32_t GPIOA_PUPDR;
  volatile uint32_t GPIOA_IDR;
  volatile uint32_t GPIOA_ODR;
  volatile uint32_t GPIOA_BSRR;
  volatile uint32_t GPIOA_LCKR;
  volatile uint32_t GPIOA_AFRL;
  volatile uint32_t GPIOA_AFRH;
  volatile uint32_t GPIOA_BRR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x50000000u)
typedef struct {
  volatile uint32_t GPIOB_MODER;
  volatile uint32_t GPIOB_OTYPER;
  volatile uint32_t GPIOB_OSPEEDR;
  volatile uint32_t GPIOB_PUPDR;
  volatile uint32_t GPIOB_IDR;
  volatile uint32_t GPIOB_ODR;
  volatile uint32_t GPIOB_BSRR;
  volatile uint32_t GPIOB_LCKR;
  volatile uint32_t GPIOB_AFRL;
  volatile uint32_t GPIOB_AFRH;
  volatile uint32_t GPIOB_BRR;
} zl_gpiob_t;

#define ZL_GPIOB ((zl_gpiob_t *)0x50000400u)
typedef struct {
  volatile uint32_t GPIOC_MODER;
  volatile uint32_t GPIOC_OTYPER;
  volatile uint32_t GPIOC_OSPEEDR;
  volatile uint32_t GPIOC_PUPDR;
  volatile uint32_t GPIOC_IDR;
  volatile uint32_t GPIOC_ODR;
  volatile uint32_t GPIOC_BSRR;
  volatile uint32_t GPIOC_LCKR;
  volatile uint32_t GPIOC_AFRL;
  volatile uint32_t GPIOC_AFRH;
  volatile uint32_t GPIOC_BRR;
} zl_gpioc_t;

#define ZL_GPIOC ((zl_gpioc_t *)0x50000800u)
typedef struct {
  volatile uint32_t GPIOD_MODER;
  volatile uint32_t GPIOD_OTYPER;
  volatile uint32_t GPIOD_OSPEEDR;
  volatile uint32_t GPIOD_PUPDR;
  volatile uint32_t GPIOD_IDR;
  volatile uint32_t GPIOD_ODR;
  volatile uint32_t GPIOD_BSRR;
  volatile uint32_t GPIOD_LCKR;
  volatile uint32_t GPIOD_AFRL;
  volatile uint32_t GPIOD_AFRH;
  volatile uint32_t GPIOD_BRR;
} zl_gpiod_t;

#define ZL_GPIOD ((zl_gpiod_t *)0x50000C00u)
typedef struct {
  volatile uint32_t GPIOE_MODER;
  volatile uint32_t GPIOE_OTYPER;
  volatile uint32_t GPIOE_OSPEEDR;
  volatile uint32_t GPIOE_PUPDR;
  volatile uint32_t GPIOE_IDR;
  volatile uint32_t GPIOE_ODR;
  volatile uint32_t GPIOE_BSRR;
  volatile uint32_t GPIOE_LCKR;
  volatile uint32_t GPIOE_AFRL;
  volatile uint32_t GPIOE_AFRH;
  volatile uint32_t GPIOE_BRR;
} zl_gpioe_t;

#define ZL_GPIOE ((zl_gpioe_t *)0x50001000u)
typedef struct {
  volatile uint32_t GPIOF_MODER;
  volatile uint32_t GPIOF_OTYPER;
  volatile uint32_t GPIOF_OSPEEDR;
  volatile uint32_t GPIOF_PUPDR;
  volatile uint32_t GPIOF_IDR;
  volatile uint32_t GPIOF_ODR;
  volatile uint32_t GPIOF_BSRR;
  volatile uint32_t GPIOF_LCKR;
  volatile uint32_t GPIOF_AFRL;
  volatile uint32_t GPIOF_AFRH;
  volatile uint32_t GPIOF_BRR;
} zl_gpiof_t;

#define ZL_GPIOF ((zl_gpiof_t *)0x50001400u)
typedef struct {
  volatile uint32_t IWDG_KR;
  volatile uint32_t IWDG_PR;
  volatile uint32_t IWDG_RLR;
  volatile uint32_t IWDG_SR;
  volatile uint32_t IWDG_WINR;
  volatile uint32_t IWDG_EWCR;
} zl_iwdg_t;

#define ZL_IWDG ((zl_iwdg_t *)0x40003000u)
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
#define ZL_I2C3 ((zl_i2c1_t *)0x40008800u)
typedef struct {
  volatile uint32_t LCD_CR;
  volatile uint32_t LCD_FCR;
  volatile uint32_t LCD_SR;
  volatile uint32_t LCD_CLR;
  volatile uint32_t RESERVED_10;
  volatile uint32_t LCD_RAM0;
  volatile uint32_t LCD_RAM1;
  volatile uint32_t LCD_RAM2;
  volatile uint32_t LCD_RAM3;
  volatile uint32_t LCD_RAM4;
  volatile uint32_t LCD_RAM5;
  volatile uint32_t LCD_RAM6;
  volatile uint32_t LCD_RAM7;
  volatile uint32_t LCD_RAM8;
  volatile uint32_t LCD_RAM9;
  volatile uint32_t LCD_RAM10;
  volatile uint32_t LCD_RAM11;
  volatile uint32_t LCD_RAM12;
  volatile uint32_t LCD_RAM13;
  volatile uint32_t LCD_RAM14;
  volatile uint32_t LCD_RAM15;
} zl_lcd_t;

#define ZL_LCD ((zl_lcd_t *)0x40002400u)
typedef struct {
  union {
    volatile uint32_t LPTIM1_ISR_OUTPUT;
    volatile uint32_t LPTIM1_ISR_INPUT;
  };
  union {
    volatile uint32_t LPTIM1_ICR_OUTPUT;
    volatile uint32_t LPTIM1_ICR_INPUT;
  };
  union {
    volatile uint32_t LPTIM1_DIER_OUTPUT;
    volatile uint32_t LPTIM1_DIER_INPUT;
  };
  volatile uint32_t LPTIM1_CFGR;
  volatile uint32_t LPTIM1_CR;
  volatile uint32_t LPTIM1_CCR1;
  volatile uint32_t LPTIM1_ARR;
  volatile uint32_t LPTIM1_CNT;
  volatile uint32_t RESERVED_20;
  volatile uint32_t LPTIM1_CFGR2;
  volatile uint32_t LPTIM1_RCR;
  volatile uint32_t LPTIM1_CCMR1;
  volatile uint32_t LPTIM1_CCMR2;
  volatile uint32_t LPTIM1_CCR2;
  volatile uint32_t LPTIM1_CCR3;
  volatile uint32_t LPTIM1_CCR4;
} zl_lptim1_t;

#define ZL_LPTIM1 ((zl_lptim1_t *)0x40007C00u)
typedef struct {
  union {
    volatile uint32_t LPTIM2_ISR_OUTPUT;
    volatile uint32_t LPTIM2_ISR_INPUT;
  };
  union {
    volatile uint32_t LPTIM2_ICR_OUTPUT;
    volatile uint32_t LPTIM2_ICR_INPUT;
  };
  union {
    volatile uint32_t LPTIM2_DIER_OUTPUT;
    volatile uint32_t LPTIM2_DIER_INPUT;
  };
  volatile uint32_t LPTIM2_CFGR;
  volatile uint32_t LPTIM2_CR;
  volatile uint32_t LPTIM2_CCR1;
  volatile uint32_t LPTIM2_ARR;
  volatile uint32_t LPTIM2_CNT;
  volatile uint32_t RESERVED_20;
  volatile uint32_t LPTIM2_CFGR2;
  volatile uint32_t LPTIM2_RCR;
  volatile uint32_t LPTIM2_CCMR1;
  volatile uint32_t LPTIM2_CCMR2;
  volatile uint32_t LPTIM2_CCR2;
  volatile uint32_t LPTIM2_CCR3;
  volatile uint32_t LPTIM2_CCR4;
} zl_lptim2_t;

#define ZL_LPTIM2 ((zl_lptim2_t *)0x40009400u)
typedef struct {
  union {
    volatile uint32_t LPTIM3_ISR_OUTPUT;
    volatile uint32_t LPTIM3_ISR_INPUT;
  };
  union {
    volatile uint32_t LPTIM3_ICR_OUTPUT;
    volatile uint32_t LPTIM3_ICR_INPUT;
  };
  union {
    volatile uint32_t LPTIM3_DIER_OUTPUT;
    volatile uint32_t LPTIM3_DIER_INPUT;
  };
  volatile uint32_t LPTIM3_CFGR;
  volatile uint32_t LPTIM3_CR;
  volatile uint32_t LPTIM3_CCR1;
  volatile uint32_t LPTIM3_ARR;
  volatile uint32_t LPTIM3_CNT;
  volatile uint32_t RESERVED_20;
  volatile uint32_t LPTIM3_CFGR2;
  volatile uint32_t LPTIM3_RCR;
  volatile uint32_t LPTIM3_CCMR1;
  volatile uint32_t LPTIM3_CCMR2;
  volatile uint32_t LPTIM3_CCR2;
  volatile uint32_t LPTIM3_CCR3;
  volatile uint32_t LPTIM3_CCR4;
} zl_lptim3_t;

#define ZL_LPTIM3 ((zl_lptim3_t *)0x40009000u)
typedef struct {
  union {
    volatile uint32_t LPUART_CR1;
    volatile uint32_t LPUART_CR1_ALTERNATE;
  };
  volatile uint32_t LPUART_CR2;
  volatile uint32_t LPUART_CR3;
  volatile uint32_t LPUART_BRR;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t LPUART_RQR;
  union {
    volatile uint32_t LPUART_ISR;
    volatile uint32_t LPUART_ISR_ALTERNATE;
  };
  volatile uint32_t LPUART_ICR;
  volatile uint32_t LPUART_RDR;
  volatile uint32_t LPUART_TDR;
  volatile uint32_t LPUART_PRESC;
} zl_lpuart1_t;

#define ZL_LPUART1 ((zl_lpuart1_t *)0x40008000u)
#define ZL_LPUART2 ((zl_lpuart1_t *)0x40008400u)
#define ZL_LPUART3 ((zl_lpuart1_t *)0x40008C00u)
typedef struct {
  volatile uint32_t OPAMP_CSR;
  volatile uint32_t OPAMP_OTR;
  volatile uint32_t OPAMP_LPOTR;
} zl_opamp_t;

#define ZL_OPAMP ((zl_opamp_t *)0x40007800u)
typedef struct {
  volatile uint32_t PWR_CR1;
  volatile uint32_t PWR_CR2;
  volatile uint32_t PWR_CR3;
  volatile uint32_t PWR_CR4;
  volatile uint32_t PWR_SR1;
  volatile uint32_t PWR_SR2;
  volatile uint32_t PWR_SCR;
  volatile uint32_t RESERVED_1C;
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
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
typedef struct {
  volatile uint32_t RCC_CR;
  volatile uint32_t RCC_ICSCR;
  volatile uint32_t RCC_CFGR;
  volatile uint32_t RCC_PLLCFGR;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t RCC_CIER;
  volatile uint32_t RCC_CIFR;
  volatile uint32_t RCC_CICR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t RCC_AHBRSTR;
  volatile uint32_t RCC_IOPRSTR;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t RCC_APBRSTR1;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t RCC_APBRSTR2;
  volatile uint32_t RESERVED_44;
  volatile uint32_t RCC_AHBENR;
  volatile uint32_t RCC_IOPENR;
  volatile uint32_t RCC_DBGCFGR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t RCC_APBENR1;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t RCC_APBENR2;
  volatile uint32_t RESERVED_64;
  volatile uint32_t RCC_AHBSMENR;
  volatile uint32_t RCC_IOPSMENR;
  volatile uint32_t RESERVED_70[2];
  volatile uint32_t RCC_APBSMENR1;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t RCC_APBSMENR2;
  volatile uint32_t RESERVED_84;
  volatile uint32_t RCC_CCIPR;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t RCC_BDCR;
  volatile uint32_t RCC_CSR;
  volatile uint32_t RCC_CRRCR;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40021000u)
typedef struct {
  volatile uint32_t RNG_CR;
  volatile uint32_t RNG_SR;
  volatile uint32_t RNG_DR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t RNG_HTCR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x40025000u)
typedef struct {
  volatile uint32_t RTC_TR;
  volatile uint32_t RTC_DR;
  volatile uint32_t RTC_SSR;
  volatile uint32_t RTC_ICSR;
  volatile uint32_t RTC_PRER;
  volatile uint32_t RTC_WUTR;
  volatile uint32_t RTC_CR;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t RTC_WPR;
  volatile uint32_t RTC_CALR;
  volatile uint32_t RTC_SHIFTR;
  volatile uint32_t RTC_TSTR;
  volatile uint32_t RTC_TSDR;
  volatile uint32_t RTC_TSSSR;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t RTC_ALRMAR;
  volatile uint32_t RTC_ALRMASSR;
  volatile uint32_t RTC_ALRMBR;
  volatile uint32_t RTC_ALRMBSSR;
  volatile uint32_t RTC_SR;
  volatile uint32_t RTC_MISR;
  volatile uint32_t RESERVED_58;
  volatile uint32_t RTC_SCR;
  volatile uint32_t RESERVED_60[4];
  volatile uint32_t RTC_ALRABINR;
  volatile uint32_t RTC_ALRBBINR;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_spi1_t;

/* SPI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPI_CR1@0x0(16 位)、SPI_CR2@0x4(16 位)、SPI_SR@0x8(16 位)、SPI_DR@0xC(16 位)、SPI_CRCPR@0x10(16 位)、SPI_RXCRCR@0x14(16 位)、SPI_TXCRCR@0x18(16 位)
 */
#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
#define ZL_SPI2 ((zl_spi1_t *)0x40003800u)
#define ZL_SPI3 ((zl_spi1_t *)0x40003C00u)
typedef struct {
  volatile uint32_t SYSCFG_CFGR1;
  volatile uint32_t RESERVED_4[5];
  volatile uint32_t SYSCFG_CFGR2;
  volatile uint32_t SYSCFG_SCSR;
  volatile uint32_t SYSCFG_SKR;
  volatile uint32_t SYSCFG_TSCCR;
  volatile uint32_t RESERVED_28[22];
  volatile uint32_t SYSCFG_ITLINE0;
  volatile uint32_t SYSCFG_ITLINE1;
  volatile uint32_t SYSCFG_ITLINE2;
  volatile uint32_t SYSCFG_ITLINE3;
  volatile uint32_t SYSCFG_ITLINE4;
  volatile uint32_t SYSCFG_ITLINE5;
  volatile uint32_t SYSCFG_ITLINE6;
  volatile uint32_t SYSCFG_ITLINE7;
  volatile uint32_t SYSCFG_ITLINE8;
  volatile uint32_t SYSCFG_ITLINE9;
  volatile uint32_t SYSCFG_ITLINE10;
  volatile uint32_t SYSCFG_ITLINE11;
  volatile uint32_t SYSCFG_ITLINE12;
  volatile uint32_t SYSCFG_ITLINE13;
  volatile uint32_t SYSCFG_ITLINE14;
  volatile uint32_t SYSCFG_ITLINE15;
  volatile uint32_t SYSCFG_ITLINE16;
  volatile uint32_t SYSCFG_ITLINE17;
  volatile uint32_t SYSCFG_ITLINE18;
  volatile uint32_t SYSCFG_ITLINE19;
  volatile uint32_t SYSCFG_ITLINE20;
  volatile uint32_t SYSCFG_ITLINE21;
  volatile uint32_t SYSCFG_ITLINE22;
  volatile uint32_t SYSCFG_ITLINE23;
  volatile uint32_t SYSCFG_ITLINE24;
  volatile uint32_t SYSCFG_ITLINE25;
  volatile uint32_t SYSCFG_ITLINE26;
  volatile uint32_t SYSCFG_ITLINE27;
  volatile uint32_t SYSCFG_ITLINE28;
  volatile uint32_t SYSCFG_ITLINE29;
  volatile uint32_t SYSCFG_ITLINE30;
  volatile uint32_t SYSCFG_ITLINE31;
} zl_syscfg_t;

#define ZL_SYSCFG ((zl_syscfg_t *)0x40010000u)
typedef struct {
  volatile uint32_t TAMP_CR1;
  volatile uint32_t TAMP_CR2;
  volatile uint32_t TAMP_CR3;
  volatile uint32_t TAMP_FLTCR;
  volatile uint32_t RESERVED_10[7];
  volatile uint32_t TAMP_IER;
  volatile uint32_t TAMP_SR;
  volatile uint32_t TAMP_MISR;
  volatile uint32_t RESERVED_38;
  volatile uint32_t TAMP_SCR;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t TAMP_BKP0R;
  volatile uint32_t TAMP_BKP1R;
  volatile uint32_t TAMP_BKP2R;
  volatile uint32_t TAMP_BKP3R;
  volatile uint32_t TAMP_BKP4R;
  volatile uint32_t TAMP_BKP5R;
  volatile uint32_t TAMP_BKP6R;
  volatile uint32_t TAMP_BKP7R;
  volatile uint32_t TAMP_BKP8R;
} zl_tamp_t;

#define ZL_TAMP ((zl_tamp_t *)0x4000B000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t TIM1_CR2;
  volatile uint32_t TIM1_SMCR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t TIM1_SR;
  volatile uint32_t RESERVED_14;
  union {
    volatile uint32_t TIM1_CCMR1_INPUT;
    volatile uint32_t TIM1_CCMR1_OUTPUT;
  };
  union {
    volatile uint32_t TIM1_CCMR2_INPUT;
    volatile uint32_t TIM1_CCMR2_OUTPUT;
  };
  volatile uint32_t TIM1_CCER;
  volatile uint32_t TIM1_CNT;
  volatile uint32_t RESERVED_28[7];
  volatile uint32_t TIM1_BDTR;
  volatile uint32_t RESERVED_48;
  volatile uint32_t TIM1_DMAR;
  volatile uint32_t TIM1_OR1;
  volatile uint32_t TIM1_CCMR3;
  volatile uint32_t TIM1_CCR5;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t TIM1_AF1;
  volatile uint32_t TIM1_AF2;
  volatile uint32_t TIM1_TISEL;
} zl_tim1_t;

/* TIM1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TIM1_CR1@0x0(16 位)、TIM1_DIER@0xC(16 位)、TIM1_EGR@0x14(16 位)、TIM1_PSC@0x28(16 位)、TIM1_ARR@0x2C(16 位)、TIM1_RCR@0x30(16 位)、TIM1_CCR1@0x34(16 位)、TIM1_CCR2@0x38(16 位)、TIM1_CCR3@0x3C(16 位)、TIM1_CCR4@0x40(16 位)、TIM1_DCR@0x48(16 位)、TIM1_CCR6@0x5C(16 位)
 */
#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t TIM2_SMCR;
  volatile uint32_t RESERVED_C[3];
  union {
    volatile uint32_t TIM2_CCMR1;
    volatile uint32_t TIM2_CCMR1_ALTERNATE1;
  };
  union {
    volatile uint32_t TIM2_CCMR2;
    volatile uint32_t TIM2_CCMR2_ALTERNATE1;
  };
  volatile uint32_t RESERVED_20;
  union {
    volatile uint32_t TIM2_CNT;
    volatile uint32_t TIM2_CNT_ALTERNATE1;
  };
  volatile uint32_t RESERVED_28;
  volatile uint32_t TIM2_ARR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t TIM2_CCR1;
  volatile uint32_t TIM2_CCR2;
  volatile uint32_t TIM2_CCR3;
  volatile uint32_t TIM2_CCR4;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t TIM2_OR1;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t TIM2_AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TIM2_TISEL;
} zl_tim2_t;

/* TIM2：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TIM2_CR1@0x0(16 位)、TIM2_CR2@0x4(16 位)、TIM2_DIER@0xC(16 位)、TIM2_SR@0x10(16 位)、TIM2_EGR@0x14(16 位)、TIM2_CCER@0x20(16 位)、TIM2_PSC@0x28(16 位)、TIM2_DCR@0x48(16 位)、TIM2_DMAR@0x4C(16 位)
 */
#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t TIM3_SMCR;
  volatile uint32_t RESERVED_C[3];
  union {
    volatile uint32_t TIM3_CCMR1;
    volatile uint32_t TIM3_CCMR1_ALTERNATE1;
  };
  union {
    volatile uint32_t TIM3_CCMR2;
    volatile uint32_t TIM3_CCMR2_ALTERNATE1;
  };
  volatile uint32_t RESERVED_20;
  union {
    volatile uint32_t TIM3_CNT;
    volatile uint32_t TIM3_CNT_ALTERNATE1;
  };
  volatile uint32_t RESERVED_28;
  volatile uint32_t TIM3_ARR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t TIM3_CCR1;
  volatile uint32_t TIM3_CCR2;
  volatile uint32_t TIM3_CCR3;
  volatile uint32_t TIM3_CCR4;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t TIM3_OR1;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t TIM3_AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TIM3_TISEL;
} zl_tim3_t;

/* TIM3：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TIM3_CR1@0x0(16 位)、TIM3_CR2@0x4(16 位)、TIM3_DIER@0xC(16 位)、TIM3_SR@0x10(16 位)、TIM3_EGR@0x14(16 位)、TIM3_CCER@0x20(16 位)、TIM3_PSC@0x28(16 位)、TIM3_DCR@0x48(16 位)、TIM3_DMAR@0x4C(16 位)
 */
#define ZL_TIM3 ((zl_tim3_t *)0x40000400u)
typedef struct {
  volatile uint32_t RESERVED_0[9];
  volatile uint32_t TIM6_CNT;
} zl_tim6_t;

/* TIM6：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TIM6_CR1@0x0(16 位)、TIM6_CR2@0x4(16 位)、TIM6_DIER@0xC(16 位)、TIM6_SR@0x10(16 位)、TIM6_EGR@0x14(16 位)、TIM6_PSC@0x28(16 位)、TIM6_ARR@0x2C(16 位)
 */
#define ZL_TIM6 ((zl_tim6_t *)0x40001000u)
typedef struct {
  volatile uint32_t RESERVED_0[9];
  volatile uint32_t TIM7_CNT;
} zl_tim7_t;

/* TIM7：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TIM7_CR1@0x0(16 位)、TIM7_CR2@0x4(16 位)、TIM7_DIER@0xC(16 位)、TIM7_SR@0x10(16 位)、TIM7_EGR@0x14(16 位)、TIM7_PSC@0x28(16 位)、TIM7_ARR@0x2C(16 位)
 */
#define ZL_TIM7 ((zl_tim7_t *)0x40001400u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t TIM15_SMCR;
  volatile uint32_t RESERVED_C[3];
  union {
    volatile uint32_t TIM15_CCMR1;
    volatile uint32_t TIM15_CCMR1_ALTERNATE1;
  };
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t TIM15_CNT;
  volatile uint32_t RESERVED_28[7];
  volatile uint32_t TIM15_BDTR;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t TIM15_AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TIM15_TISEL;
} zl_tim15_t;

/* TIM15：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TIM15_CR1@0x0(16 位)、TIM15_CR2@0x4(16 位)、TIM15_DIER@0xC(16 位)、TIM15_SR@0x10(16 位)、TIM15_EGR@0x14(16 位)、TIM15_CCER@0x20(16 位)、TIM15_PSC@0x28(16 位)、TIM15_ARR@0x2C(16 位)、TIM15_RCR@0x30(16 位)、TIM15_CCR1@0x34(16 位)、TIM15_CCR2@0x38(16 位)、TIM15_DCR@0x48(16 位)、TIM15_DMAR@0x4C(16 位)
 */
#define ZL_TIM15 ((zl_tim15_t *)0x40014000u)
typedef struct {
  volatile uint32_t RESERVED_0[6];
  union {
    volatile uint32_t TIM16_CCMR1;
    volatile uint32_t TIM16_CCMR1_ALTERNATE1;
  };
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t TIM16_CNT;
  volatile uint32_t RESERVED_28[7];
  volatile uint32_t TIM16_BDTR;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t TIM16_AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TIM16_TISEL;
} zl_tim16_t;

/* TIM16：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TIM16_CR1@0x0(16 位)、TIM16_CR2@0x4(16 位)、TIM16_DIER@0xC(16 位)、TIM16_SR@0x10(16 位)、TIM16_EGR@0x14(16 位)、TIM16_CCER@0x20(16 位)、TIM16_PSC@0x28(16 位)、TIM16_ARR@0x2C(16 位)、TIM16_RCR@0x30(16 位)、TIM16_CCR1@0x34(16 位)、TIM16_DCR@0x48(16 位)、TIM16_DMAR@0x4C(16 位)
 */
#define ZL_TIM16 ((zl_tim16_t *)0x40014400u)
typedef struct {
  volatile uint32_t TSC_CR;
  volatile uint32_t TSC_IER;
  volatile uint32_t TSC_ICR;
  volatile uint32_t TSC_ISR;
  volatile uint32_t TSC_IOHCR;
  volatile uint32_t RESERVED_14;
  volatile uint32_t TSC_IOASCR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t TSC_IOSCR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t TSC_IOCCR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t TSC_IOGCSR;
  volatile uint32_t TSC_IOG1CR;
  volatile uint32_t TSC_IOG2CR;
  volatile uint32_t TSC_IOG3CR;
  volatile uint32_t TSC_IOG4CR;
  volatile uint32_t TSC_IOG5CR;
  volatile uint32_t TSC_IOG6CR;
  volatile uint32_t TSC_IOG7CR;
} zl_tsc_t;

#define ZL_TSC ((zl_tsc_t *)0x40024000u)
typedef struct {
  union {
    volatile uint32_t USART_CR1;
    volatile uint32_t USART_CR1_ALTERNATE;
  };
  volatile uint32_t USART_CR2;
  volatile uint32_t USART_CR3;
  volatile uint32_t USART_BRR;
  volatile uint32_t USART_GTPR;
  volatile uint32_t USART_RTOR;
  volatile uint32_t USART_RQR;
  union {
    volatile uint32_t USART_ISR;
    volatile uint32_t USART_ISR_ALTERNATE;
  };
  volatile uint32_t USART_ICR;
  volatile uint32_t USART_RDR;
  volatile uint32_t USART_TDR;
  volatile uint32_t USART_PRESC;
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40013800u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
#define ZL_USART3 ((zl_usart1_t *)0x40004800u)
#define ZL_USART4 ((zl_usart1_t *)0x40004C00u)
typedef struct {
  volatile uint32_t USB_CHEP0R;
  volatile uint32_t USB_CHEP1R;
  volatile uint32_t USB_CHEP2R;
  volatile uint32_t USB_CHEP3R;
  volatile uint32_t USB_CHEP4R;
  volatile uint32_t USB_CHEP5R;
  volatile uint32_t USB_CHEP6R;
  volatile uint32_t USB_CHEP7R;
  volatile uint32_t RESERVED_20[8];
  volatile uint32_t USB_CNTR;
  volatile uint32_t USB_ISTR;
  volatile uint32_t USB_FNR;
  volatile uint32_t USB_DADDR;
  volatile uint32_t RESERVED_50;
  volatile uint32_t USB_LPMCSR;
  volatile uint32_t USB_BCDR;
} zl_usb_t;

#define ZL_USB ((zl_usb_t *)0x40005C00u)
typedef struct {
  volatile uint32_t VREFBUF_CSR;
  volatile uint32_t VREFBUF_CCR;
} zl_vrefbuf_t;

#define ZL_VREFBUF ((zl_vrefbuf_t *)0x40010030u)
typedef struct {
  volatile uint32_t WWDG_CR;
  volatile uint32_t WWDG_CFR;
  volatile uint32_t WWDG_SR;
} zl_wwdg_t;

#define ZL_WWDG ((zl_wwdg_t *)0x40002C00u)

#define ZL_RCC_RCC_AHBEN_DMA1 (1u << 0)
#define ZL_RCC_RCC_AHBEN_DMA2 (1u << 1)
#define ZL_RCC_RCC_AHBEN_FLASH (1u << 8)
#define ZL_RCC_RCC_AHBEN_CRC (1u << 12)
#define ZL_RCC_RCC_AHBEN_AES (1u << 16)
#define ZL_RCC_RCC_AHBEN_RNG (1u << 18)
#define ZL_RCC_RCC_AHBEN_TSC (1u << 24)
#define ZL_RCC_RCC_IOPEN_GPIOA (1u << 0)
#define ZL_RCC_RCC_IOPEN_GPIOB (1u << 1)
#define ZL_RCC_RCC_IOPEN_GPIOC (1u << 2)
#define ZL_RCC_RCC_IOPEN_GPIOD (1u << 3)
#define ZL_RCC_RCC_IOPEN_GPIOE (1u << 4)
#define ZL_RCC_RCC_IOPEN_GPIOF (1u << 5)
#define ZL_RCC_RCC_APBENR1_TIM2 (1u << 0)
#define ZL_RCC_RCC_APBENR1_TIM3 (1u << 1)
#define ZL_RCC_RCC_APBENR1_TIM6 (1u << 4)
#define ZL_RCC_RCC_APBENR1_TIM7 (1u << 5)
#define ZL_RCC_RCC_APBENR1_LPUART2 (1u << 7)
#define ZL_RCC_RCC_APBENR1_LCD (1u << 9)
#define ZL_RCC_RCC_APBENR1_RTCAPB (1u << 10)
#define ZL_RCC_RCC_APBENR1_WWDG (1u << 11)
#define ZL_RCC_RCC_APBENR1_LPUART3 (1u << 12)
#define ZL_RCC_RCC_APBENR1_USB (1u << 13)
#define ZL_RCC_RCC_APBENR1_SPI2 (1u << 14)
#define ZL_RCC_RCC_APBENR1_SPI3 (1u << 15)
#define ZL_RCC_RCC_APBENR1_CRS (1u << 16)
#define ZL_RCC_RCC_APBENR1_USART2 (1u << 17)
#define ZL_RCC_RCC_APBENR1_USART3 (1u << 18)
#define ZL_RCC_RCC_APBENR1_USART4 (1u << 19)
#define ZL_RCC_RCC_APBENR1_LPUART1 (1u << 20)
#define ZL_RCC_RCC_APBENR1_I2C1 (1u << 21)
#define ZL_RCC_RCC_APBENR1_I2C2 (1u << 22)
#define ZL_RCC_RCC_APBENR1_I2C3 (1u << 23)
#define ZL_RCC_RCC_APBENR1_OPAMP (1u << 24)
#define ZL_RCC_RCC_APBENR1_I2C4 (1u << 25)
#define ZL_RCC_RCC_APBENR1_LPTIM3 (1u << 26)
#define ZL_RCC_RCC_APBENR1_PWR (1u << 28)
#define ZL_RCC_RCC_APBENR1_DAC1 (1u << 29)
#define ZL_RCC_RCC_APBENR1_LPTIM2 (1u << 30)
#define ZL_RCC_RCC_APBENR1_LPTIM1 (1u << 31)
#define ZL_RCC_RCC_APBENR2_SYSCFG (1u << 0)
#define ZL_RCC_RCC_APBENR2_TIM1 (1u << 11)
#define ZL_RCC_RCC_APBENR2_SPI1 (1u << 12)
#define ZL_RCC_RCC_APBENR2_USART1 (1u << 14)
#define ZL_RCC_RCC_APBENR2_TIM15 (1u << 16)
#define ZL_RCC_RCC_APBENR2_TIM16 (1u << 17)
#define ZL_RCC_RCC_APBENR2_ADC (1u << 20)
#define ZL_RCC_RCC_AHBSMEN_DMA1SM (1u << 0)
#define ZL_RCC_RCC_AHBSMEN_DMA2SM (1u << 1)
#define ZL_RCC_RCC_AHBSMEN_FLASHSM (1u << 8)
#define ZL_RCC_RCC_AHBSMEN_SRAMSM (1u << 9)
#define ZL_RCC_RCC_AHBSMEN_CRCSM (1u << 12)
#define ZL_RCC_RCC_AHBSMEN_AESSM (1u << 16)
#define ZL_RCC_RCC_AHBSMEN_RNGSM (1u << 18)
#define ZL_RCC_RCC_AHBSMEN_TSCSM (1u << 24)
#define ZL_RCC_RCC_IOPSMEN_GPIOASM (1u << 0)
#define ZL_RCC_RCC_IOPSMEN_GPIOBSM (1u << 1)
#define ZL_RCC_RCC_IOPSMEN_GPIOCSM (1u << 2)
#define ZL_RCC_RCC_IOPSMEN_GPIODSM (1u << 3)
#define ZL_RCC_RCC_IOPSMEN_GPIOESM (1u << 4)
#define ZL_RCC_RCC_IOPSMEN_GPIOFSM (1u << 5)
#define ZL_RCC_RCC_APBSMENR1_TIM2SM (1u << 0)
#define ZL_RCC_RCC_APBSMENR1_TIM3SM (1u << 1)
#define ZL_RCC_RCC_APBSMENR1_TIM6SM (1u << 4)
#define ZL_RCC_RCC_APBSMENR1_TIM7SM (1u << 5)
#define ZL_RCC_RCC_APBSMENR1_LPUART2SM (1u << 7)
#define ZL_RCC_RCC_APBSMENR1_LCDSM (1u << 9)
#define ZL_RCC_RCC_APBSMENR1_RTCAPBSM (1u << 10)
#define ZL_RCC_RCC_APBSMENR1_WWDGSM (1u << 11)
#define ZL_RCC_RCC_APBSMENR1_LPUART3SM (1u << 12)
#define ZL_RCC_RCC_APBSMENR1_USBSM (1u << 13)
#define ZL_RCC_RCC_APBSMENR1_SPI2SM (1u << 14)
#define ZL_RCC_RCC_APBSMENR1_SPI3SM (1u << 15)
#define ZL_RCC_RCC_APBSMENR1_CRSSM (1u << 16)
#define ZL_RCC_RCC_APBSMENR1_USART2SM (1u << 17)
#define ZL_RCC_RCC_APBSMENR1_USART3SM (1u << 18)
#define ZL_RCC_RCC_APBSMENR1_USART4SM (1u << 19)
#define ZL_RCC_RCC_APBSMENR1_LPUART1SM (1u << 20)
#define ZL_RCC_RCC_APBSMENR1_I2C1SM (1u << 21)
#define ZL_RCC_RCC_APBSMENR1_I2C2SM (1u << 22)
#define ZL_RCC_RCC_APBSMENR1_I2C3SM (1u << 23)
#define ZL_RCC_RCC_APBSMENR1_OPAMPSM (1u << 24)
#define ZL_RCC_RCC_APBSMENR1_I2C4SM (1u << 25)
#define ZL_RCC_RCC_APBSMENR1_LPTIM3SM (1u << 26)
#define ZL_RCC_RCC_APBSMENR1_PWRSM (1u << 28)
#define ZL_RCC_RCC_APBSMENR1_DAC1SM (1u << 29)
#define ZL_RCC_RCC_APBSMENR1_LPTIM2SM (1u << 30)
#define ZL_RCC_RCC_APBSMENR1_LPTIM1SM (1u << 31)
#define ZL_RCC_RCC_APBSMENR2_SYSCFGSM (1u << 0)
#define ZL_RCC_RCC_APBSMENR2_TIM1SM (1u << 11)
#define ZL_RCC_RCC_APBSMENR2_SPI1SM (1u << 12)
#define ZL_RCC_RCC_APBSMENR2_USART1SM (1u << 14)
#define ZL_RCC_RCC_APBSMENR2_TIM15SM (1u << 16)
#define ZL_RCC_RCC_APBSMENR2_TIM16SM (1u << 17)
#define ZL_RCC_RCC_APBSMENR2_ADCSM (1u << 20)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
