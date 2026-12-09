/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32G070（CPU CM0，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t IER;
  volatile uint32_t CR;
  volatile uint32_t CFGR1;
  volatile uint32_t CFGR2;
  volatile uint32_t SMPR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t AWD1TR;
  volatile uint32_t AWD2TR;
  union {
    volatile uint32_t CHSELR0;
    volatile uint32_t CHSELR1;
  };
  volatile uint32_t AWD3TR;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t DR;
  volatile uint32_t RESERVED_44[23];
  volatile uint32_t AWD2CR;
  volatile uint32_t AWD3CR;
  volatile uint32_t RESERVED_A8[3];
  volatile uint32_t CALFACT;
  volatile uint32_t RESERVED_B8[148];
  volatile uint32_t CCR;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x40012400u)
typedef struct {
  volatile uint32_t RESERVED_0[252];
  volatile uint32_t HWCFGR;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_iwdg_t;

/* IWDG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   KR@0x0(16 位)、PR@0x4(16 位)、RLR@0x8(16 位)、SR@0xC(16 位)、WINR@0x10(16 位)
 */
#define ZL_IWDG ((zl_iwdg_t *)0x40003000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wwdg_t;

/* WWDG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR@0x0(16 位)、CFR@0x4(16 位)、SR@0x8(16 位)
 */
#define ZL_WWDG ((zl_wwdg_t *)0x40002C00u)
typedef struct {
  volatile uint32_t ACR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t KEYR;
  volatile uint32_t OPTKEYR;
  volatile uint32_t SR;
  volatile uint32_t CR;
  volatile uint32_t ECCR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t OPTR;
  volatile uint32_t RESERVED_24[2];
  volatile uint32_t WRP1AR;
  volatile uint32_t WRP1BR;
  volatile uint32_t RESERVED_34[6];
  volatile uint32_t WRP2AR;
  volatile uint32_t WRP2BR;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40022000u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CR;
  volatile uint32_t APB_FZ1;
  volatile uint32_t APB_FZ2;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0x40015800u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t ICSCR;
  volatile uint32_t CFGR;
  volatile uint32_t PLLCFGR;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t CIER;
  volatile uint32_t CIFR;
  volatile uint32_t CICR;
  volatile uint32_t IOPRSTR;
  volatile uint32_t AHBRSTR;
  volatile uint32_t APBRSTR1;
  volatile uint32_t APBRSTR2;
  volatile uint32_t IOPENR;
  volatile uint32_t AHBENR;
  volatile uint32_t APBENR1;
  volatile uint32_t APBENR2;
  volatile uint32_t IOPSMENR;
  volatile uint32_t AHBSMENR;
  volatile uint32_t APBSMENR1;
  volatile uint32_t APBSMENR2;
  volatile uint32_t CCIPR;
  volatile uint32_t RESERVED_58;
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
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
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
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
typedef struct {
  volatile uint32_t CCR0;
  volatile uint32_t CCR1;
  volatile uint32_t CCR2;
  volatile uint32_t CCR3;
  volatile uint32_t CCR4;
  volatile uint32_t CCR5;
  volatile uint32_t CCR6;
  volatile uint32_t RESERVED_1C[25];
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
  volatile uint32_t RESERVED_148[169];
  volatile uint32_t HWCFGR2;
  volatile uint32_t HWCFGR1;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_dmamux_t;

#define ZL_DMAMUX ((zl_dmamux_t *)0x40020800u)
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

#define ZL_GPIOA ((zl_gpioa_t *)0x50000000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x50000400u)
#define ZL_GPIOC ((zl_gpioa_t *)0x50000800u)
#define ZL_GPIOD ((zl_gpioa_t *)0x50000C00u)
#define ZL_GPIOF ((zl_gpioa_t *)0x50001400u)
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
  volatile uint32_t RTSR1;
  volatile uint32_t FTSR1;
  volatile uint32_t SWIER1;
  volatile uint32_t RPR1;
  volatile uint32_t FPR1;
  volatile uint32_t RESERVED_14[19];
  volatile uint32_t EXTICR1;
  volatile uint32_t EXTICR2;
  volatile uint32_t EXTICR3;
  volatile uint32_t EXTICR4;
  volatile uint32_t RESERVED_70[4];
  volatile uint32_t IMR1;
  volatile uint32_t EMR1;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40021800u)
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
} zl_tim15_t;

/* TIM15：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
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
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TISEL;
} zl_tim16_t;

/* TIM16：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM16 ((zl_tim16_t *)0x40014400u)
#define ZL_TIM17 ((zl_tim16_t *)0x40014800u)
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
#define ZL_USART4 ((zl_usart1_t *)0x40004C00u)
typedef struct {
  volatile uint32_t RESERVED_0[252];
  volatile uint32_t HWCFGR;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_spi1_t;

/* SPI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR1@0x0(16 位)、CR2@0x4(16 位)、SR@0x8(16 位)、DR@0xC(16 位)、DR8@0xC(8 位)、CRCPR@0x10(16 位)、RXCRCR@0x14(16 位)、TXCRCR@0x18(16 位)、I2SCFGR@0x1C(16 位)、I2SPR@0x20(16 位)
 */
#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
#define ZL_SPI2 ((zl_spi1_t *)0x40003800u)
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
  volatile uint32_t AF1;
  volatile uint32_t AF2;
} zl_tim1_t;

/* TIM1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
typedef struct {
  volatile uint32_t CFGR1;
  volatile uint32_t RESERVED_4[5];
  volatile uint32_t CFGR2;
  volatile uint32_t RESERVED_1C[25];
  volatile uint32_t ITLINE0;
  volatile uint32_t RESERVED_84;
  volatile uint32_t ITLINE2;
  volatile uint32_t ITLINE3;
  volatile uint32_t ITLINE4;
  volatile uint32_t ITLINE5;
  volatile uint32_t ITLINE6;
  volatile uint32_t ITLINE7;
  volatile uint32_t ITLINE8;
  volatile uint32_t ITLINE9;
  volatile uint32_t ITLINE10;
  volatile uint32_t ITLINE11;
  volatile uint32_t ITLINE12;
  volatile uint32_t ITLINE13;
  volatile uint32_t ITLINE14;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t ITLINE16;
  volatile uint32_t ITLINE17;
  volatile uint32_t ITLINE18;
  volatile uint32_t ITLINE19;
  volatile uint32_t ITLINE20;
  volatile uint32_t ITLINE21;
  volatile uint32_t ITLINE22;
  volatile uint32_t ITLINE23;
  volatile uint32_t ITLINE24;
  volatile uint32_t ITLINE25;
  volatile uint32_t ITLINE26;
  volatile uint32_t ITLINE27;
  volatile uint32_t ITLINE28;
  volatile uint32_t ITLINE29;
} zl_syscfg_t;

#define ZL_SYSCFG ((zl_syscfg_t *)0x40010000u)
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
} zl_tamp_t;

#define ZL_TAMP ((zl_tamp_t *)0x4000B000u)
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
} zl_tim14_t;

/* TIM14：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM14 ((zl_tim14_t *)0x40002000u)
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
  volatile uint32_t AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TISEL;
} zl_tim3_t;

/* TIM3：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CNT16@0x24(16 位)
 */
#define ZL_TIM3 ((zl_tim3_t *)0x40000400u)

#define ZL_RCC_IOPEN_GPIOA (1u << 0)
#define ZL_RCC_IOPEN_GPIOB (1u << 1)
#define ZL_RCC_IOPEN_GPIOC (1u << 2)
#define ZL_RCC_IOPEN_GPIOD (1u << 3)
#define ZL_RCC_IOPEN_GPIOE (1u << 4)
#define ZL_RCC_IOPEN_GPIOF (1u << 5)
#define ZL_RCC_AHBEN_DMA1 (1u << 0)
#define ZL_RCC_AHBEN_FLASH (1u << 8)
#define ZL_RCC_AHBEN_CRC (1u << 12)
#define ZL_RCC_APBENR1_TIM3 (1u << 1)
#define ZL_RCC_APBENR1_TIM6 (1u << 4)
#define ZL_RCC_APBENR1_TIM7 (1u << 5)
#define ZL_RCC_APBENR1_RTCAPB (1u << 10)
#define ZL_RCC_APBENR1_WWDG (1u << 11)
#define ZL_RCC_APBENR1_SPI2 (1u << 14)
#define ZL_RCC_APBENR1_USART2 (1u << 17)
#define ZL_RCC_APBENR1_USART3 (1u << 18)
#define ZL_RCC_APBENR1_USART4 (1u << 19)
#define ZL_RCC_APBENR1_I2C1 (1u << 21)
#define ZL_RCC_APBENR1_I2C2 (1u << 22)
#define ZL_RCC_APBENR1_DBG (1u << 27)
#define ZL_RCC_APBENR1_PWR (1u << 28)
#define ZL_RCC_APBENR2_SYSCFG (1u << 0)
#define ZL_RCC_APBENR2_TIM1 (1u << 11)
#define ZL_RCC_APBENR2_SPI1 (1u << 12)
#define ZL_RCC_APBENR2_USART1 (1u << 14)
#define ZL_RCC_APBENR2_TIM14 (1u << 15)
#define ZL_RCC_APBENR2_TIM15 (1u << 16)
#define ZL_RCC_APBENR2_TIM16 (1u << 17)
#define ZL_RCC_APBENR2_TIM17 (1u << 18)
#define ZL_RCC_APBENR2_ADC (1u << 20)
#define ZL_RCC_IOPSMEN_GPIOASM (1u << 0)
#define ZL_RCC_IOPSMEN_GPIOBSM (1u << 1)
#define ZL_RCC_IOPSMEN_GPIOCSM (1u << 2)
#define ZL_RCC_IOPSMEN_GPIODSM (1u << 3)
#define ZL_RCC_IOPSMEN_GPIOESM (1u << 4)
#define ZL_RCC_IOPSMEN_GPIOFSM (1u << 5)
#define ZL_RCC_AHBSMEN_DMA1SM (1u << 0)
#define ZL_RCC_AHBSMEN_FLASHSM (1u << 8)
#define ZL_RCC_AHBSMEN_SRAMSM (1u << 9)
#define ZL_RCC_AHBSMEN_CRCSM (1u << 12)
#define ZL_RCC_APBSMENR1_TIM3SM (1u << 1)
#define ZL_RCC_APBSMENR1_TIM6SM (1u << 4)
#define ZL_RCC_APBSMENR1_TIM7SM (1u << 5)
#define ZL_RCC_APBSMENR1_RTCAPBSM (1u << 10)
#define ZL_RCC_APBSMENR1_WWDGSM (1u << 11)
#define ZL_RCC_APBSMENR1_SPI2SM (1u << 14)
#define ZL_RCC_APBSMENR1_USART2SM (1u << 17)
#define ZL_RCC_APBSMENR1_USART3SM (1u << 18)
#define ZL_RCC_APBSMENR1_USART4SM (1u << 19)
#define ZL_RCC_APBSMENR1_I2C1SM (1u << 21)
#define ZL_RCC_APBSMENR1_I2C2SM (1u << 22)
#define ZL_RCC_APBSMENR1_DBGSM (1u << 27)
#define ZL_RCC_APBSMENR1_PWRSM (1u << 28)
#define ZL_RCC_APBSMENR2_SYSCFGSM (1u << 0)
#define ZL_RCC_APBSMENR2_TIM1SM (1u << 11)
#define ZL_RCC_APBSMENR2_SPI1SM (1u << 12)
#define ZL_RCC_APBSMENR2_USART1SM (1u << 14)
#define ZL_RCC_APBSMENR2_TIM14SM (1u << 15)
#define ZL_RCC_APBSMENR2_TIM15SM (1u << 16)
#define ZL_RCC_APBSMENR2_TIM16SM (1u << 17)
#define ZL_RCC_APBSMENR2_TIM17SM (1u << 18)
#define ZL_RCC_APBSMENR2_ADCSM (1u << 20)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
