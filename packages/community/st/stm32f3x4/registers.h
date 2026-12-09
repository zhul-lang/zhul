/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32F3x4（CPU CM4，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
#define ZL_GPIOF ((zl_gpioa_t *)0x48001400u)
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
  volatile uint32_t DR;
  volatile uint32_t IDR;
  volatile uint32_t CR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t INIT;
  volatile uint32_t POL;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
typedef struct {
  volatile uint32_t ACR;
  volatile uint32_t KEYR;
  volatile uint32_t OPTKEYR;
  volatile uint32_t SR;
  volatile uint32_t CR;
  volatile uint32_t AR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t OBR;
  volatile uint32_t WRPR;
} zl_flash_t;

#define ZL_Flash ((zl_flash_t *)0x40022000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t CIR;
  volatile uint32_t APB2RSTR;
  volatile uint32_t APB1RSTR;
  volatile uint32_t AHBENR;
  volatile uint32_t APB2ENR;
  volatile uint32_t APB1ENR;
  volatile uint32_t BDCR;
  volatile uint32_t CSR;
  volatile uint32_t AHBRSTR;
  volatile uint32_t CFGR2;
  volatile uint32_t CFGR3;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40021000u)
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
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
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
} zl_tim2_t;

#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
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
  volatile uint32_t OR;
} zl_tim16_t;

#define ZL_TIM16 ((zl_tim16_t *)0x40014400u)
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
} zl_tim17_t;

#define ZL_TIM17 ((zl_tim17_t *)0x40014800u)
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
} zl_spi2_t;

#define ZL_SPI2 ((zl_spi2_t *)0x40003800u)
#define ZL_I2S2ext ((zl_spi2_t *)0x40003400u)
#define ZL_I2S3ext ((zl_spi2_t *)0x40004000u)
#define ZL_SPI3 ((zl_spi2_t *)0x40003C00u)
#define ZL_SPI1 ((zl_spi2_t *)0x40013000u)
typedef struct {
  volatile uint32_t IMR1;
  volatile uint32_t EMR1;
  volatile uint32_t RTSR1;
  volatile uint32_t FTSR1;
  volatile uint32_t SWIER1;
  volatile uint32_t PR1;
  volatile uint32_t IMR2;
  volatile uint32_t EMR2;
  volatile uint32_t RTSR2;
  volatile uint32_t FTSR2;
  volatile uint32_t SWIER2;
  volatile uint32_t PR2;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40010400u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CSR;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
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
} zl_dac1_t;

#define ZL_DAC1 ((zl_dac1_t *)0x40007400u)
#define ZL_DAC2 ((zl_dac1_t *)0x40009800u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CR;
  volatile uint32_t APB1FZ;
  volatile uint32_t APB2FZ;
} zl_dbgmcu_t;

#define ZL_DBGMCU ((zl_dbgmcu_t *)0xE0042000u)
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
  volatile uint32_t CCR6;
  volatile uint32_t OR;
} zl_tim1_t;

#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t IER;
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t RESERVED_10;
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

#define ZL_ADC1 ((zl_adc1_t *)0x50000000u)
#define ZL_ADC2 ((zl_adc1_t *)0x50000100u)
typedef struct {
  volatile uint32_t SYSCFG_CFGR1;
  volatile uint32_t SYSCFG_RCR;
  volatile uint32_t SYSCFG_EXTICR1;
  volatile uint32_t SYSCFG_EXTICR2;
  volatile uint32_t SYSCFG_EXTICR3;
  volatile uint32_t SYSCFG_EXTICR4;
  volatile uint32_t SYSCFG_CFGR2;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t COMP2_CSR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t COMP4_CSR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t COMP6_CSR;
  volatile uint32_t RESERVED_34[2];
  volatile uint32_t OPAMP2_CSR;
  volatile uint32_t RESERVED_40[4];
  volatile uint32_t SYSCFG_CFGR3;
} zl_syscfg_comp_opamp_t;

#define ZL_SYSCFG_COMP_OPAMP ((zl_syscfg_comp_opamp_t *)0x40010000u)
#define ZL_TIM3 ((zl_tim2_t *)0x40000400u)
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
} zl_can_t;

#define ZL_CAN ((zl_can_t *)0x40006400u)
typedef struct {
  volatile uint32_t ADC1_CSR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t ADC1_CCR;
  volatile uint32_t ADC1_CDR;
} zl_adc_common_t;

#define ZL_ADC_Common ((zl_adc_common_t *)0x50000300u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t MISR;
  volatile uint32_t MICR;
  volatile uint32_t MDIER4;
  volatile uint32_t MCNTR;
  volatile uint32_t MPER;
  volatile uint32_t MREP;
  volatile uint32_t MCMP1R;
  volatile uint32_t RESERVED_20;
  volatile uint32_t MCMP2R;
  volatile uint32_t MCMP3R;
  volatile uint32_t MCMP4R;
} zl_hrtim_master_t;

#define ZL_HRTIM_Master ((zl_hrtim_master_t *)0x40017400u)
typedef struct {
  volatile uint32_t TIMACR;
  volatile uint32_t TIMAISR;
  volatile uint32_t TIMAICR;
  volatile uint32_t TIMADIER5;
  volatile uint32_t CNTAR;
  volatile uint32_t PERAR;
  volatile uint32_t REPAR;
  volatile uint32_t CMP1AR;
  volatile uint32_t CMP1CAR;
  volatile uint32_t CMP2AR;
  volatile uint32_t CMP3AR;
  volatile uint32_t CMP4AR;
  volatile uint32_t CPT1AR;
  volatile uint32_t CPT2AR;
  volatile uint32_t DTAR;
  volatile uint32_t SETA1R;
  volatile uint32_t RSTA1R;
  volatile uint32_t SETA2R;
  volatile uint32_t RSTA2R;
  volatile uint32_t EEFAR1;
  volatile uint32_t EEFAR2;
  volatile uint32_t RSTAR;
  volatile uint32_t CHPAR;
  volatile uint32_t CPT1ACR;
  volatile uint32_t CPT2ACR;
  volatile uint32_t OUTAR;
  volatile uint32_t FLTAR;
} zl_hrtim_tima_t;

#define ZL_HRTIM_TIMA ((zl_hrtim_tima_t *)0x40017480u)
typedef struct {
  volatile uint32_t TIMBCR;
  volatile uint32_t TIMBISR;
  volatile uint32_t TIMBICR;
  volatile uint32_t TIMBDIER5;
  volatile uint32_t CNTR;
  volatile uint32_t PERBR;
  volatile uint32_t REPBR;
  volatile uint32_t CMP1BR;
  volatile uint32_t CMP1CBR;
  volatile uint32_t CMP2BR;
  volatile uint32_t CMP3BR;
  volatile uint32_t CMP4BR;
  volatile uint32_t CPT1BR;
  volatile uint32_t CPT2BR;
  volatile uint32_t DTBR;
  volatile uint32_t SETB1R;
  volatile uint32_t RSTB1R;
  volatile uint32_t SETB2R;
  volatile uint32_t RSTB2R;
  volatile uint32_t EEFBR1;
  volatile uint32_t EEFBR2;
  volatile uint32_t RSTBR;
  volatile uint32_t CHPBR;
  volatile uint32_t CPT1BCR;
  volatile uint32_t CPT2BCR;
  volatile uint32_t OUTBR;
  volatile uint32_t FLTBR;
} zl_hrtim_timb_t;

#define ZL_HRTIM_TIMB ((zl_hrtim_timb_t *)0x40017500u)
typedef struct {
  volatile uint32_t TIMCCR;
  volatile uint32_t TIMCISR;
  volatile uint32_t TIMCICR;
  volatile uint32_t TIMCDIER5;
  volatile uint32_t CNTCR;
  volatile uint32_t PERCR;
  volatile uint32_t REPCR;
  volatile uint32_t CMP1CR;
  volatile uint32_t CMP1CCR;
  volatile uint32_t CMP2CR;
  volatile uint32_t CMP3CR;
  volatile uint32_t CMP4CR;
  volatile uint32_t CPT1CR;
  volatile uint32_t CPT2CR;
  volatile uint32_t DTCR;
  volatile uint32_t SETC1R;
  volatile uint32_t RSTC1R;
  volatile uint32_t SETC2R;
  volatile uint32_t RSTC2R;
  volatile uint32_t EEFCR1;
  volatile uint32_t EEFCR2;
  volatile uint32_t RSTCR;
  volatile uint32_t CHPCR;
  volatile uint32_t CPT1CCR;
  volatile uint32_t CPT2CCR;
  volatile uint32_t OUTCR;
  volatile uint32_t FLTCR;
} zl_hrtim_timc_t;

#define ZL_HRTIM_TIMC ((zl_hrtim_timc_t *)0x40017580u)
typedef struct {
  volatile uint32_t TIMDCR;
  volatile uint32_t TIMDISR;
  volatile uint32_t TIMDICR;
  volatile uint32_t TIMDDIER5;
  volatile uint32_t CNTDR;
  volatile uint32_t PERDR;
  volatile uint32_t REPDR;
  volatile uint32_t CMP1DR;
  volatile uint32_t CMP1CDR;
  volatile uint32_t CMP2DR;
  volatile uint32_t CMP3DR;
  volatile uint32_t CMP4DR;
  volatile uint32_t CPT1DR;
  volatile uint32_t CPT2DR;
  volatile uint32_t DTDR;
  volatile uint32_t SETD1R;
  volatile uint32_t RSTD1R;
  volatile uint32_t SETD2R;
  volatile uint32_t RSTD2R;
  volatile uint32_t EEFDR1;
  volatile uint32_t EEFDR2;
  volatile uint32_t RSTDR;
  volatile uint32_t CHPDR;
  volatile uint32_t CPT1DCR;
  volatile uint32_t CPT2DCR;
  volatile uint32_t OUTDR;
  volatile uint32_t FLTDR;
} zl_hrtim_timd_t;

#define ZL_HRTIM_TIMD ((zl_hrtim_timd_t *)0x40017600u)
typedef struct {
  volatile uint32_t TIMECR;
  volatile uint32_t TIMEISR;
  volatile uint32_t TIMEICR;
  volatile uint32_t TIMEDIER5;
  volatile uint32_t CNTER;
  volatile uint32_t PERER;
  volatile uint32_t REPER;
  volatile uint32_t CMP1ER;
  volatile uint32_t CMP1CER;
  volatile uint32_t CMP2ER;
  volatile uint32_t CMP3ER;
  volatile uint32_t CMP4ER;
  volatile uint32_t CPT1ER;
  volatile uint32_t CPT2ER;
  volatile uint32_t DTER;
  volatile uint32_t SETE1R;
  volatile uint32_t RSTE1R;
  volatile uint32_t SETE2R;
  volatile uint32_t RSTE2R;
  volatile uint32_t EEFER1;
  volatile uint32_t EEFER2;
  volatile uint32_t RSTER;
  volatile uint32_t CHPER;
  volatile uint32_t CPT1ECR;
  volatile uint32_t CPT2ECR;
  volatile uint32_t OUTER;
  volatile uint32_t FLTER;
} zl_hrtim_time_t;

#define ZL_HRTIM_TIME ((zl_hrtim_time_t *)0x40017680u)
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
  volatile uint32_t BDMUPDR;
  volatile uint32_t BDTAUPR;
  volatile uint32_t BDTBUPR;
  volatile uint32_t BDTCUPR;
  volatile uint32_t BDTDUPR;
  volatile uint32_t BDTEUPR;
  volatile uint32_t BDMADR;
} zl_hrtim_common_t;

#define ZL_HRTIM_Common ((zl_hrtim_common_t *)0x40017780u)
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

#define ZL_RCC_AHBEN_DMA (1u << 0)
#define ZL_RCC_AHBEN_DMA2 (1u << 1)
#define ZL_RCC_AHBEN_SRAM (1u << 2)
#define ZL_RCC_AHBEN_FLITF (1u << 4)
#define ZL_RCC_AHBEN_CRC (1u << 6)
#define ZL_RCC_AHBEN_IOPA (1u << 17)
#define ZL_RCC_AHBEN_IOPB (1u << 18)
#define ZL_RCC_AHBEN_IOPC (1u << 19)
#define ZL_RCC_AHBEN_IOPD (1u << 20)
#define ZL_RCC_AHBEN_IOPE (1u << 21)
#define ZL_RCC_AHBEN_IOPF (1u << 22)
#define ZL_RCC_AHBEN_TSC (1u << 24)
#define ZL_RCC_AHBEN_ADC12 (1u << 28)
#define ZL_RCC_AHBEN_ADC34 (1u << 29)
#define ZL_RCC_APB2EN_SYSCFG (1u << 0)
#define ZL_RCC_APB2EN_TIM1 (1u << 11)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_TIM8 (1u << 13)
#define ZL_RCC_APB2EN_USART1 (1u << 14)
#define ZL_RCC_APB2EN_TIM15 (1u << 16)
#define ZL_RCC_APB2EN_TIM16 (1u << 17)
#define ZL_RCC_APB2EN_TIM17 (1u << 18)
#define ZL_RCC_APB1EN_TIM2 (1u << 0)
#define ZL_RCC_APB1EN_TIM3 (1u << 1)
#define ZL_RCC_APB1EN_TIM4 (1u << 2)
#define ZL_RCC_APB1EN_TIM6 (1u << 4)
#define ZL_RCC_APB1EN_TIM7 (1u << 5)
#define ZL_RCC_APB1EN_WWDG (1u << 11)
#define ZL_RCC_APB1EN_SPI2 (1u << 14)
#define ZL_RCC_APB1EN_SPI3 (1u << 15)
#define ZL_RCC_APB1EN_USART2 (1u << 17)
#define ZL_RCC_APB1EN_I2C1 (1u << 21)
#define ZL_RCC_APB1EN_I2C2 (1u << 22)
#define ZL_RCC_APB1EN_USB (1u << 23)
#define ZL_RCC_APB1EN_CAN (1u << 25)
#define ZL_RCC_APB1EN_PWR (1u << 28)
#define ZL_RCC_APB1EN_DAC (1u << 29)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
