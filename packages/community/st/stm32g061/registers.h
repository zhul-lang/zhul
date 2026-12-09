/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32G061（CPU CM0，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
  volatile uint32_t AES_SUSP0R;
  volatile uint32_t AES_SUSP1R;
  volatile uint32_t AES_SUSP2R;
  volatile uint32_t AES_SUSP3R;
  volatile uint32_t AES_SUSP4R;
  volatile uint32_t AES_SUSP5R;
  volatile uint32_t AES_SUSP6R;
  volatile uint32_t AES_SUSP7R;
} zl_aes_t;

#define ZL_AES ((zl_aes_t *)0x40026000u)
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
  volatile uint32_t CRC_DR;
  volatile uint32_t CRC_IDR;
  volatile uint32_t CRC_CR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t CRC_INIT;
  volatile uint32_t CRC_POL;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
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
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t DBG_CR;
  volatile uint32_t DBG_APB_FZ1;
  volatile uint32_t DBG_APB_FZ2;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0x40015800u)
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
} zl_dmamux_t;

#define ZL_DMAMUX ((zl_dmamux_t *)0x40020800u)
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
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t PCROP2ASR;
  volatile uint32_t PCROP2AER;
  volatile uint32_t WRP2AR;
  volatile uint32_t WRP2BR;
  volatile uint32_t PCROP2BSR;
  volatile uint32_t PCROP2BER;
  volatile uint32_t RESERVED_5C[9];
  volatile uint32_t SECR;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40022000u)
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
#define ZL_GPIOE ((zl_gpioa_t *)0x50001000u)
#define ZL_GPIOF ((zl_gpioa_t *)0x50001400u)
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
typedef struct {
  volatile uint32_t IWDG_KR;
  volatile uint32_t IWDG_PR;
  volatile uint32_t IWDG_RLR;
  volatile uint32_t IWDG_SR;
  volatile uint32_t IWDG_WINR;
} zl_iwdg_t;

#define ZL_IWDG ((zl_iwdg_t *)0x40003000u)
typedef struct {
  volatile uint32_t LPTIM_ISR;
  volatile uint32_t LPTIM_ICR;
  volatile uint32_t LPTIM_IER;
  volatile uint32_t LPTIM_CFGR;
  volatile uint32_t LPTIM_CR;
  volatile uint32_t LPTIM_CMP;
  volatile uint32_t LPTIM_ARR;
  volatile uint32_t LPTIM_CNT;
  volatile uint32_t RESERVED_20;
  volatile uint32_t LPTIM_CFGR2;
} zl_lptim1_t;

#define ZL_LPTIM1 ((zl_lptim1_t *)0x40007C00u)
#define ZL_LPTIM2 ((zl_lptim1_t *)0x40009400u)
typedef struct {
  union {
    volatile uint32_t LPUART_CR1_enabled;
    volatile uint32_t LPUART_CR1_disabled;
  };
  volatile uint32_t LPUART_CR2;
  volatile uint32_t LPUART_CR3;
  volatile uint32_t LPUART_BRR;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t LPUART_RQR;
  union {
    volatile uint32_t LPUART_ISR_enabled;
    volatile uint32_t LPUART_ISR_disabled;
  };
  volatile uint32_t LPUART_ICR;
  volatile uint32_t LPUART_RDR;
  volatile uint32_t LPUART_TDR;
  volatile uint32_t LPUART_PRESC;
} zl_lpuart1_t;

#define ZL_LPUART1 ((zl_lpuart1_t *)0x40008000u)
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
  volatile uint32_t RNG_CR;
  volatile uint32_t RNG_SR;
  volatile uint32_t RNG_DR;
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
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
typedef struct {
  volatile uint32_t TAMP_CR1;
  volatile uint32_t TAMP_CR2;
  volatile uint32_t RESERVED_8;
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
} zl_tamp_t;

#define ZL_TAMP ((zl_tamp_t *)0x4000B000u)
typedef struct {
  volatile uint32_t TIM1_CR1;
  volatile uint32_t TIM1_CR2;
  volatile uint32_t TIM1_SMCR;
  volatile uint32_t TIM1_DIER;
  volatile uint32_t TIM1_SR;
  volatile uint32_t TIM1_EGR;
  union {
    volatile uint32_t CCMR1_Output;
    volatile uint32_t CCMR1_Input;
  };
  union {
    volatile uint32_t CCMR2_Output;
    volatile uint32_t CCMR2_Input;
  };
  volatile uint32_t TIM1_CCER;
  volatile uint32_t TIM1_CNT;
  volatile uint32_t TIM1_PSC;
  volatile uint32_t TIM1_ARR;
  volatile uint32_t TIM1_RCR;
  volatile uint32_t TIM1_CCR1;
  volatile uint32_t TIM1_CCR2;
  volatile uint32_t TIM1_CCR3;
  volatile uint32_t TIM1_CCR4;
  volatile uint32_t TIM1_BDTR;
  volatile uint32_t TIM1_DCR;
  volatile uint32_t TIM1_DMAR;
  volatile uint32_t TIM1_OR1;
  volatile uint32_t CCMR3_Output;
  volatile uint32_t TIM1_CCR5;
  volatile uint32_t TIM1_CCR6;
  volatile uint32_t TIM1_AF1;
  volatile uint32_t TIM1_AF2;
  volatile uint32_t TIM1_TISEL;
} zl_tim1_t;

#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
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
  union {
    volatile uint32_t CNT;
    volatile uint32_t CNT_ALTERNATE5;
  };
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
  union {
    volatile uint32_t CR1_FIFO_ENABLED;
    volatile uint32_t CR1_FIFO_DISABLED;
  };
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t BRR;
  volatile uint32_t GTPR;
  volatile uint32_t RTOR;
  volatile uint32_t RQR;
  union {
    volatile uint32_t ISR_FIFO_ENABLED;
    volatile uint32_t ISR_FIFO_DISABLED;
  };
  volatile uint32_t ICR;
  volatile uint32_t RDR;
  volatile uint32_t TDR;
  volatile uint32_t PRESC;
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40013800u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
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

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
