/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32F413（CPU CM4，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
} zl_tim7_t;

#define ZL_TIM7 ((zl_tim7_t *)0x40001400u)
#define ZL_TIM6 ((zl_tim7_t *)0x40001000u)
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
#define ZL_CAN3 ((zl_can1_t *)0x40006C00u)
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
  volatile uint32_t FLT1AWHTR;
  volatile uint32_t FLT1AWLTR;
  volatile uint32_t FLT1AWSR;
  volatile uint32_t FLT1AWCFR;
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
} zl_dfsdm2_t;

#define ZL_DFSDM2 ((zl_dfsdm2_t *)0x40016400u)
#define ZL_DFSDM1 ((zl_dfsdm2_t *)0x40016000u)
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

#define ZL_DMA1 ((zl_dma1_t *)0x40026000u)
#define ZL_DMA2 ((zl_dma1_t *)0x40026400u)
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
} zl_fmpi2c_t;

#define ZL_FMPI2C ((zl_fmpi2c_t *)0x40006000u)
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
} zl_tim12_t;

#define ZL_TIM12 ((zl_tim12_t *)0x40001800u)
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
} zl_tim13_t;

#define ZL_TIM13 ((zl_tim13_t *)0x40001C00u)
#define ZL_TIM14 ((zl_tim13_t *)0x40002000u)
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
} zl_tim3_t;

#define ZL_TIM3 ((zl_tim3_t *)0x40000400u)
#define ZL_TIM4 ((zl_tim3_t *)0x40000800u)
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
} zl_gpiof_t;

#define ZL_GPIOF ((zl_gpiof_t *)0x40021400u)
#define ZL_GPIOH ((zl_gpiof_t *)0x40021C00u)
#define ZL_GPIOE ((zl_gpiof_t *)0x40021000u)
#define ZL_GPIOC ((zl_gpiof_t *)0x40020800u)
#define ZL_GPIOG ((zl_gpiof_t *)0x40021800u)
#define ZL_GPIOD ((zl_gpiof_t *)0x40020C00u)
#define ZL_GPIOB ((zl_gpiof_t *)0x40020400u)
#define ZL_GPIOA ((zl_gpiof_t *)0x40020000u)
#define ZL_TIM10 ((zl_tim13_t *)0x40014400u)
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
#define ZL_TIM5 ((zl_tim2_t *)0x40000C00u)
typedef struct {
  volatile uint32_t KR;
  volatile uint32_t PR;
  volatile uint32_t RLR;
  volatile uint32_t SR;
} zl_iwdg_t;

#define ZL_IWDG ((zl_iwdg_t *)0x40003000u)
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
  volatile uint32_t FLTR;
} zl_i2c2_t;

#define ZL_I2C2 ((zl_i2c2_t *)0x40005800u)
#define ZL_I2C1 ((zl_i2c2_t *)0x40005400u)
#define ZL_I2C3 ((zl_i2c2_t *)0x40005C00u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
  volatile uint32_t CFGR;
  volatile uint32_t CR;
  volatile uint32_t CMP;
  volatile uint32_t ARR;
  volatile uint32_t CNT;
} zl_lptim_t;

#define ZL_LPTIM ((zl_lptim_t *)0x40002400u)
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
  volatile uint32_t CR;
  volatile uint32_t CSR;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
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
  volatile uint32_t SR;
  volatile uint32_t DR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x50060800u)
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
  volatile uint32_t RESERVED_88;
  volatile uint32_t DCKCFGR;
  volatile uint32_t CKGATENR;
  volatile uint32_t DCKCFGR2;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40023800u)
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
} zl_sdio_t;

#define ZL_SDIO ((zl_sdio_t *)0x40012C00u)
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
} zl_sai_t;

#define ZL_SAI ((zl_sai_t *)0x40015800u)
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
} zl_spi5_t;

#define ZL_SPI5 ((zl_spi5_t *)0x40015000u)
#define ZL_SPI4 ((zl_spi5_t *)0x40013400u)
#define ZL_SPI1 ((zl_spi5_t *)0x40013000u)
#define ZL_SPI2 ((zl_spi5_t *)0x40003800u)
#define ZL_SPI6 ((zl_spi5_t *)0x40015400u)
#define ZL_SPI3 ((zl_spi5_t *)0x40003C00u)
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
  volatile uint32_t I2C_BUFOUT;
} zl_syscfg_t;

#define ZL_SYSCFG ((zl_syscfg_t *)0x40013800u)
typedef struct {
  volatile uint32_t SR;
  volatile uint32_t DR;
  volatile uint32_t BRR;
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t GTPR;
} zl_usart3_t;

#define ZL_USART3 ((zl_usart3_t *)0x40004800u)
#define ZL_UART4 ((zl_usart3_t *)0x40004C00u)
#define ZL_USART6 ((zl_usart3_t *)0x40011400u)
#define ZL_USART2 ((zl_usart3_t *)0x40004400u)
#define ZL_UART5 ((zl_usart3_t *)0x40005000u)
#define ZL_UART7 ((zl_usart3_t *)0x40007800u)
#define ZL_UART8 ((zl_usart3_t *)0x40007C00u)
#define ZL_UART10 ((zl_usart3_t *)0x40011C00u)
#define ZL_USART1 ((zl_usart3_t *)0x40011000u)
#define ZL_UART9 ((zl_usart3_t *)0x40011800u)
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
  volatile uint32_t FS_PCGCCTL;
} zl_otg_fs_pwrclk_t;

#define ZL_OTG_FS_PWRCLK ((zl_otg_fs_pwrclk_t *)0x50000E00u)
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
  volatile uint32_t CR;
  volatile uint32_t CFR;
  volatile uint32_t SR;
} zl_wwdg_t;

#define ZL_WWDG ((zl_wwdg_t *)0x40002C00u)
typedef struct {
  volatile uint32_t BCR1;
  volatile uint32_t BTR1;
  volatile uint32_t BCR2;
  volatile uint32_t BTR2;
  volatile uint32_t BCR3;
  volatile uint32_t BTR3;
  volatile uint32_t BCR4;
  volatile uint32_t BTR4;
  volatile uint32_t RESERVED_20[57];
  volatile uint32_t BWTR1;
  volatile uint32_t RESERVED_108;
  volatile uint32_t BWTR2;
  volatile uint32_t RESERVED_110;
  volatile uint32_t BWTR3;
  volatile uint32_t RESERVED_118;
  volatile uint32_t BWTR4;
} zl_fsmc_t;

#define ZL_FSMC ((zl_fsmc_t *)0x60000000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t CCR;
} zl_adc_common_t;

#define ZL_ADC_Common ((zl_adc_common_t *)0x40012300u)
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
#define ZL_RCC_AHB1EN_GPIOD (1u << 3)
#define ZL_RCC_AHB1EN_GPIOE (1u << 4)
#define ZL_RCC_AHB1EN_GPIOF (1u << 5)
#define ZL_RCC_AHB1EN_GPIOG (1u << 6)
#define ZL_RCC_AHB1EN_GPIOH (1u << 7)
#define ZL_RCC_AHB1EN_CRC (1u << 12)
#define ZL_RCC_AHB1EN_DMA1 (1u << 21)
#define ZL_RCC_AHB1EN_DMA2 (1u << 22)
#define ZL_RCC_AHB2EN_OTGFS (1u << 7)
#define ZL_RCC_AHB2EN_RNG (1u << 6)
#define ZL_RCC_AHB2EN_CRYP (1u << 4)
#define ZL_RCC_AHB3EN_FSMC (1u << 0)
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
#define ZL_RCC_APB1EN_I2C1 (1u << 21)
#define ZL_RCC_APB1EN_I2C2 (1u << 22)
#define ZL_RCC_APB1EN_I2C3 (1u << 23)
#define ZL_RCC_APB1EN_I2C4 (1u << 24)
#define ZL_RCC_APB1EN_CAN1 (1u << 25)
#define ZL_RCC_APB1EN_CAN2 (1u << 26)
#define ZL_RCC_APB1EN_PWR (1u << 28)
#define ZL_RCC_APB1EN_LPTIMER1 (1u << 9)
#define ZL_RCC_APB1EN_RTCAPB (1u << 10)
#define ZL_RCC_APB1EN_UART4 (1u << 19)
#define ZL_RCC_APB1EN_UART5 (1u << 20)
#define ZL_RCC_APB1EN_CAN3 (1u << 27)
#define ZL_RCC_APB1EN_DAC (1u << 29)
#define ZL_RCC_APB1EN_UART7 (1u << 30)
#define ZL_RCC_APB1EN_UART8 (1u << 31)
#define ZL_RCC_APB2EN_TIM1 (1u << 0)
#define ZL_RCC_APB2EN_TIM8 (1u << 1)
#define ZL_RCC_APB2EN_USART1 (1u << 4)
#define ZL_RCC_APB2EN_USART6 (1u << 5)
#define ZL_RCC_APB2EN_ADC1 (1u << 8)
#define ZL_RCC_APB2EN_SDIO (1u << 11)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_SPI4 (1u << 13)
#define ZL_RCC_APB2EN_SYSCFG (1u << 14)
#define ZL_RCC_APB2EN_TIM9 (1u << 16)
#define ZL_RCC_APB2EN_TIM10 (1u << 17)
#define ZL_RCC_APB2EN_TIM11 (1u << 18)
#define ZL_RCC_APB2EN_DFSDM (1u << 24)
#define ZL_RCC_APB2EN_SPI5 (1u << 20)
#define ZL_RCC_APB2EN_SAI1 (1u << 22)
#define ZL_RCC_APB2EN_DFSDM2 (1u << 25)
#define ZL_RCC_AHB1LPEN_GPIOALP (1u << 0)
#define ZL_RCC_AHB1LPEN_GPIOBLP (1u << 1)
#define ZL_RCC_AHB1LPEN_GPIOCLP (1u << 2)
#define ZL_RCC_AHB1LPEN_GPIODLP (1u << 3)
#define ZL_RCC_AHB1LPEN_GPIOELP (1u << 4)
#define ZL_RCC_AHB1LPEN_GPIOFLP (1u << 5)
#define ZL_RCC_AHB1LPEN_GPIOGLP (1u << 6)
#define ZL_RCC_AHB1LPEN_GPIOHLP (1u << 7)
#define ZL_RCC_AHB1LPEN_CRCLP (1u << 12)
#define ZL_RCC_AHB1LPEN_FLITFLP (1u << 15)
#define ZL_RCC_AHB1LPEN_SRAM1LP (1u << 16)
#define ZL_RCC_AHB1LPEN_DMA1LP (1u << 21)
#define ZL_RCC_AHB1LPEN_DMA2LP (1u << 22)
#define ZL_RCC_AHB1LPEN_SRAM2LP (1u << 17)
#define ZL_RCC_AHB2LPEN_OTGFSLP (1u << 7)
#define ZL_RCC_AHB2LPEN_RNGLP (1u << 6)
#define ZL_RCC_AHB2LPEN_FSMCLP (1u << 0)
#define ZL_RCC_AHB2LPEN_QSPILP (1u << 1)
#define ZL_RCC_AHB3LPEN_FSMCLP (1u << 0)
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
#define ZL_RCC_APB1LPEN_I2C1LP (1u << 21)
#define ZL_RCC_APB1LPEN_I2C2LP (1u << 22)
#define ZL_RCC_APB1LPEN_I2C3LP (1u << 23)
#define ZL_RCC_APB1LPEN_I2C4LP (1u << 24)
#define ZL_RCC_APB1LPEN_CAN1LP (1u << 25)
#define ZL_RCC_APB1LPEN_CAN2LP (1u << 26)
#define ZL_RCC_APB1LPEN_PWRLP (1u << 28)
#define ZL_RCC_APB1LPEN_LPTIMER1LP (1u << 9)
#define ZL_RCC_APB1LPEN_RTCAPB (1u << 10)
#define ZL_RCC_APB1LPEN_USART4LP (1u << 19)
#define ZL_RCC_APB1LPEN_USART5LP (1u << 20)
#define ZL_RCC_APB1LPEN_CAN3LP (1u << 27)
#define ZL_RCC_APB1LPEN_DACLP (1u << 29)
#define ZL_RCC_APB1LPEN_UART7LP (1u << 30)
#define ZL_RCC_APB1LPEN_UART8LP (1u << 31)
#define ZL_RCC_APB2LPEN_TIM1LP (1u << 0)
#define ZL_RCC_APB2LPEN_TIM8LP (1u << 1)
#define ZL_RCC_APB2LPEN_USART1LP (1u << 4)
#define ZL_RCC_APB2LPEN_USART6LP (1u << 5)
#define ZL_RCC_APB2LPEN_ADC1LP (1u << 8)
#define ZL_RCC_APB2LPEN_SDIOLP (1u << 11)
#define ZL_RCC_APB2LPEN_SPI1LP (1u << 12)
#define ZL_RCC_APB2LPEN_SPI4LP (1u << 13)
#define ZL_RCC_APB2LPEN_SYSCFGLP (1u << 14)
#define ZL_RCC_APB2LPEN_TIM9LP (1u << 16)
#define ZL_RCC_APB2LPEN_TIM10LP (1u << 17)
#define ZL_RCC_APB2LPEN_TIM11LP (1u << 18)
#define ZL_RCC_APB2LPEN_DFSDMLP (1u << 24)
#define ZL_RCC_APB2LPEN_USART9LP (1u << 6)
#define ZL_RCC_APB2LPEN_USART10LP (1u << 7)
#define ZL_RCC_APB2LPEN_EXTIT (1u << 15)
#define ZL_RCC_APB2LPEN_SPI5LP (1u << 20)
#define ZL_RCC_APB2LPEN_SAI1LP (1u << 22)
#define ZL_RCC_APB2LPEN_DFSDM2LP (1u << 25)
#define ZL_RCC_CKGATEN_AHB2APB1_CK (1u << 0)
#define ZL_RCC_CKGATEN_AHB2APB2_CK (1u << 1)
#define ZL_RCC_CKGATEN_CM4DBG_CK (1u << 2)
#define ZL_RCC_CKGATEN_SPARE_CK (1u << 3)
#define ZL_RCC_CKGATEN_SRAM_CK (1u << 4)
#define ZL_RCC_CKGATEN_FLITF_CK (1u << 5)
#define ZL_RCC_CKGATEN_RCC_CK (1u << 6)
#define ZL_RCC_CKGATEN_EVTCL_CK (1u << 7)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */
#define ZL_PORT_G 6u /* 与编译器的字母序编号一致 */
#define ZL_PORT_H 7u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
