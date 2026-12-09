/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32G081（CPU CM0，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t KR;
  volatile uint32_t PR;
  volatile uint32_t RLR;
  volatile uint32_t SR;
  volatile uint32_t WINR;
  volatile uint32_t RESERVED_14[247];
  volatile uint32_t HWCFGR;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_iwdg_t;

#define ZL_IWDG ((zl_iwdg_t *)0x40003000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFR;
  volatile uint32_t SR;
} zl_wwdg_t;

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
  volatile uint32_t PCROP1ASR;
  volatile uint32_t PCROP1AER;
  volatile uint32_t WRP1AR;
  volatile uint32_t WRP1BR;
  volatile uint32_t PCROP1BSR;
  volatile uint32_t PCROP1BER;
  volatile uint32_t RESERVED_3C[17];
  volatile uint32_t SECR;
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
  volatile uint32_t PLLSYSCFGR;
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
  volatile uint32_t RESERVED_40[2];
  volatile uint32_t PUCRF;
  volatile uint32_t PDCRF;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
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
} zl_dma_t;

#define ZL_DMA ((zl_dma_t *)0x40020000u)
typedef struct {
  volatile uint32_t DMAMUX_C0CR;
  volatile uint32_t DMAMUX_C1CR;
  volatile uint32_t DMAMUX_C2CR;
  volatile uint32_t DMAMUX_C3CR;
  volatile uint32_t DMAMUX_C4CR;
  volatile uint32_t DMAMUX_C5CR;
  volatile uint32_t DMAMUX_C6CR;
  volatile uint32_t RESERVED_1C[25];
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
  volatile uint32_t RESERVED_148[169];
  volatile uint32_t DMAMUX_HWCFGR2;
  volatile uint32_t DMAMUX_HWCFGR1;
  volatile uint32_t DMAMUX_VERR;
  volatile uint32_t DMAMUX_IPIDR;
  volatile uint32_t DMAMUX_SIDR;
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
  volatile uint32_t RESERVED_60[228];
  volatile uint32_t HWCFR;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_aes_t;

#define ZL_AES ((zl_aes_t *)0x40026000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x40025000u)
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
  union {
    volatile uint32_t IMR1;
    volatile uint32_t EMR1;
  };
  volatile uint32_t RESERVED_84[3];
  volatile uint32_t IMR2;
  volatile uint32_t EMR2;
  volatile uint32_t RESERVED_98[208];
  volatile uint32_t HWCFGR7;
  volatile uint32_t HWCFGR6;
  volatile uint32_t HWCFGR5;
  volatile uint32_t HWCFGR4;
  volatile uint32_t HWCFGR3;
  volatile uint32_t HWCFGR2;
  volatile uint32_t HWCFGR1;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40021800u)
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
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t AF1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t TISEL;
} zl_tim15_t;

#define ZL_TIM15 ((zl_tim15_t *)0x40014000u)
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
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t SR;
  volatile uint32_t DR;
  volatile uint32_t CRCPR;
  volatile uint32_t RXCRCR;
  volatile uint32_t TXCRCR;
  volatile uint32_t I2SCFGR;
  volatile uint32_t I2SPR;
  volatile uint32_t RESERVED_24[243];
  volatile uint32_t HWCFGR;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_spi1_t;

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

#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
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
  volatile uint32_t COMP1_CSR;
  volatile uint32_t COMP2_CSR;
} zl_comp_t;

#define ZL_COMP ((zl_comp_t *)0x40010200u)
typedef struct {
  volatile uint32_t CFGR1;
  volatile uint32_t RESERVED_4[5];
  volatile uint32_t CFGR2;
  volatile uint32_t RESERVED_1C[5];
  volatile uint32_t VREFBUF_CSR;
  volatile uint32_t VREFBUF_CCR;
  volatile uint32_t RESERVED_38[18];
  volatile uint32_t ITLINE0;
  volatile uint32_t ITLINE1;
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
  volatile uint32_t ITLINE15;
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
  volatile uint32_t ITLINE30;
  volatile uint32_t ITLINE31;
} zl_syscfg_vrefbuf_t;

#define ZL_SYSCFG_VREFBUF ((zl_syscfg_vrefbuf_t *)0x40010000u)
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
  volatile uint32_t RESERVED_114[182];
  volatile uint32_t HWCFGR2;
  volatile uint32_t HWCFGR1;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_tamp_t;

#define ZL_TAMP ((zl_tamp_t *)0x4000B000u)
typedef struct {
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t CFG3;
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
  volatile uint32_t RESERVED_3C[238];
  volatile uint32_t IPVER;
  volatile uint32_t IPID;
  volatile uint32_t MID;
} zl_ucpd1_t;

#define ZL_UCPD1 ((zl_ucpd1_t *)0x4000A000u)
#define ZL_UCPD2 ((zl_ucpd1_t *)0x4000A400u)
typedef struct {
  volatile uint32_t ISR;
  volatile uint32_t ICR;
  volatile uint32_t IER;
  volatile uint32_t CFGR;
  volatile uint32_t CR;
  volatile uint32_t CMP;
  volatile uint32_t ARR;
  volatile uint32_t CNT;
  volatile uint32_t RESERVED_20;
  volatile uint32_t CFGR2;
} zl_lptim1_t;

#define ZL_LPTIM1 ((zl_lptim1_t *)0x40007C00u)
#define ZL_LPTIM2 ((zl_lptim1_t *)0x40009400u)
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
  volatile uint32_t RESERVED_30[239];
  volatile uint32_t HWCFGR2;
  volatile uint32_t HWCFGR1;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_lpuart_t;

#define ZL_LPUART ((zl_lpuart_t *)0x40008000u)
typedef struct {
  volatile uint32_t CEC_CR;
  volatile uint32_t CEC_CFGR;
  volatile uint32_t CEC_TXDR;
  volatile uint32_t CEC_RXDR;
  volatile uint32_t CEC_ISR;
  volatile uint32_t CEC_IER;
} zl_hdmi_cec_t;

#define ZL_HDMI_CEC ((zl_hdmi_cec_t *)0x40007800u)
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
  volatile uint32_t RESERVED_50[232];
  volatile uint32_t IP_HWCFGR0;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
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
  volatile uint32_t RESERVED_60[228];
  volatile uint32_t HWCFGR;
  volatile uint32_t VERR;
  volatile uint32_t IPIDR;
  volatile uint32_t SIDR;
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
} zl_tim2_t;

#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
#define ZL_TIM3 ((zl_tim2_t *)0x40000400u)

#define ZL_RCC_IOPEN_IOPA (1u << 0)
#define ZL_RCC_IOPEN_IOPB (1u << 1)
#define ZL_RCC_IOPEN_IOPC (1u << 2)
#define ZL_RCC_IOPEN_IOPD (1u << 3)
#define ZL_RCC_IOPEN_IOPF (1u << 5)
#define ZL_RCC_AHBEN_DMA (1u << 0)
#define ZL_RCC_AHBEN_FLASH (1u << 8)
#define ZL_RCC_AHBEN_CRC (1u << 12)
#define ZL_RCC_AHBEN_AES (1u << 16)
#define ZL_RCC_AHBEN_RNG (1u << 18)
#define ZL_RCC_APBENR1_TIM2 (1u << 0)
#define ZL_RCC_APBENR1_TIM3 (1u << 1)
#define ZL_RCC_APBENR1_TIM6 (1u << 4)
#define ZL_RCC_APBENR1_TIM7 (1u << 5)
#define ZL_RCC_APBENR1_RTCAPB (1u << 10)
#define ZL_RCC_APBENR1_WWDG (1u << 11)
#define ZL_RCC_APBENR1_SPI2 (1u << 14)
#define ZL_RCC_APBENR1_USART2 (1u << 17)
#define ZL_RCC_APBENR1_USART3 (1u << 18)
#define ZL_RCC_APBENR1_USART4 (1u << 19)
#define ZL_RCC_APBENR1_LPUART1 (1u << 20)
#define ZL_RCC_APBENR1_I2C1 (1u << 21)
#define ZL_RCC_APBENR1_I2C2 (1u << 22)
#define ZL_RCC_APBENR1_CEC (1u << 24)
#define ZL_RCC_APBENR1_UCPD1 (1u << 25)
#define ZL_RCC_APBENR1_UCPD2 (1u << 26)
#define ZL_RCC_APBENR1_DBG (1u << 27)
#define ZL_RCC_APBENR1_PWR (1u << 28)
#define ZL_RCC_APBENR1_DAC1 (1u << 29)
#define ZL_RCC_APBENR1_LPTIM2 (1u << 30)
#define ZL_RCC_APBENR1_LPTIM1 (1u << 31)
#define ZL_RCC_APBENR2_SYSCFG (1u << 0)
#define ZL_RCC_APBENR2_TIM1 (1u << 11)
#define ZL_RCC_APBENR2_SPI1 (1u << 12)
#define ZL_RCC_APBENR2_USART1 (1u << 14)
#define ZL_RCC_APBENR2_TIM14 (1u << 15)
#define ZL_RCC_APBENR2_TIM15 (1u << 16)
#define ZL_RCC_APBENR2_TIM16 (1u << 17)
#define ZL_RCC_APBENR2_TIM17 (1u << 18)
#define ZL_RCC_APBENR2_ADC (1u << 20)
#define ZL_RCC_IOPSMEN_IOPASM (1u << 0)
#define ZL_RCC_IOPSMEN_IOPBSM (1u << 1)
#define ZL_RCC_IOPSMEN_IOPCSM (1u << 2)
#define ZL_RCC_IOPSMEN_IOPDSM (1u << 3)
#define ZL_RCC_IOPSMEN_IOPFSM (1u << 5)
#define ZL_RCC_AHBSMEN_DMASM (1u << 0)
#define ZL_RCC_AHBSMEN_FLASHSM (1u << 8)
#define ZL_RCC_AHBSMEN_SRAMSM (1u << 9)
#define ZL_RCC_AHBSMEN_CRCSM (1u << 12)
#define ZL_RCC_AHBSMEN_AESSM (1u << 16)
#define ZL_RCC_AHBSMEN_RNGSM (1u << 18)
#define ZL_RCC_APBSMENR1_TIM2SM (1u << 0)
#define ZL_RCC_APBSMENR1_TIM3SM (1u << 1)
#define ZL_RCC_APBSMENR1_TIM6SM (1u << 4)
#define ZL_RCC_APBSMENR1_TIM7SM (1u << 5)
#define ZL_RCC_APBSMENR1_RTCAPBSM (1u << 10)
#define ZL_RCC_APBSMENR1_WWDGSM (1u << 11)
#define ZL_RCC_APBSMENR1_SPI2SM (1u << 14)
#define ZL_RCC_APBSMENR1_USART2SM (1u << 17)
#define ZL_RCC_APBSMENR1_USART3SM (1u << 18)
#define ZL_RCC_APBSMENR1_USART4SM (1u << 19)
#define ZL_RCC_APBSMENR1_LPUART1SM (1u << 20)
#define ZL_RCC_APBSMENR1_I2C1SM (1u << 21)
#define ZL_RCC_APBSMENR1_I2C2SM (1u << 22)
#define ZL_RCC_APBSMENR1_CECSM (1u << 24)
#define ZL_RCC_APBSMENR1_UCPD1SM (1u << 25)
#define ZL_RCC_APBSMENR1_UCPD2SM (1u << 26)
#define ZL_RCC_APBSMENR1_DBGSM (1u << 27)
#define ZL_RCC_APBSMENR1_PWRSM (1u << 28)
#define ZL_RCC_APBSMENR1_DAC1SM (1u << 29)
#define ZL_RCC_APBSMENR1_LPTIM2SM (1u << 30)
#define ZL_RCC_APBSMENR1_LPTIM1SM (1u << 31)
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
