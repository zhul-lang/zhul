/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32F407（CPU CM4，优先级位宽 4） */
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
  volatile uint32_t RESERVED_20[16];
  volatile uint32_t PCR2;
  volatile uint32_t SR2;
  volatile uint32_t PMEM2;
  volatile uint32_t PATT2;
  volatile uint32_t RESERVED_70;
  volatile uint32_t ECCR2;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t PCR3;
  volatile uint32_t SR3;
  volatile uint32_t PMEM3;
  volatile uint32_t PATT3;
  volatile uint32_t RESERVED_90;
  volatile uint32_t ECCR3;
  volatile uint32_t RESERVED_98[2];
  volatile uint32_t PCR4;
  volatile uint32_t SR4;
  volatile uint32_t PMEM4;
  volatile uint32_t PATT4;
  volatile uint32_t PIO4;
  volatile uint32_t RESERVED_B4[20];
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
} zl_fsmc_t;

#define ZL_FSMC ((zl_fsmc_t *)0xA0000000u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CR;
  volatile uint32_t APB1_FZ;
  volatile uint32_t APB2_FZ;
} zl_dbgmcu_t;

#define ZL_DBGMCU ((zl_dbgmcu_t *)0xE0042000u)
typedef struct {
  volatile uint32_t LISR;
  volatile uint32_t HISR;
  volatile uint32_t LIFCR;
  volatile uint32_t HIFCR;
  volatile uint32_t ST0_CR;
  volatile uint32_t ST0_NDTR;
  volatile uint32_t ST0_PAR;
  volatile uint32_t ST0_M0AR;
  volatile uint32_t ST0_M1AR;
  volatile uint32_t ST0_FCR;
  volatile uint32_t ST1_CR;
  volatile uint32_t ST1_NDTR;
  volatile uint32_t ST1_PAR;
  volatile uint32_t ST1_M0AR;
  volatile uint32_t ST1_M1AR;
  volatile uint32_t ST1_FCR;
  volatile uint32_t ST2_CR;
  volatile uint32_t ST2_NDTR;
  volatile uint32_t ST2_PAR;
  volatile uint32_t ST2_M0AR;
  volatile uint32_t ST2_M1AR;
  volatile uint32_t ST2_FCR;
  volatile uint32_t ST3_CR;
  volatile uint32_t ST3_NDTR;
  volatile uint32_t ST3_PAR;
  volatile uint32_t ST3_M0AR;
  volatile uint32_t ST3_M1AR;
  volatile uint32_t ST3_FCR;
  volatile uint32_t ST4_CR;
  volatile uint32_t ST4_NDTR;
  volatile uint32_t ST4_PAR;
  volatile uint32_t ST4_M0AR;
  volatile uint32_t ST4_M1AR;
  volatile uint32_t ST4_FCR;
  volatile uint32_t ST5_CR;
  volatile uint32_t ST5_NDTR;
  volatile uint32_t ST5_PAR;
  volatile uint32_t ST5_M0AR;
  volatile uint32_t ST5_M1AR;
  volatile uint32_t ST5_FCR;
  volatile uint32_t ST6_CR;
  volatile uint32_t ST6_NDTR;
  volatile uint32_t ST6_PAR;
  volatile uint32_t ST6_M0AR;
  volatile uint32_t ST6_M1AR;
  volatile uint32_t ST6_FCR;
  volatile uint32_t ST7_CR;
  volatile uint32_t ST7_NDTR;
  volatile uint32_t ST7_PAR;
  volatile uint32_t ST7_M0AR;
  volatile uint32_t ST7_M1AR;
  volatile uint32_t ST7_FCR;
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
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40023800u)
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
} zl_gpioi_t;

#define ZL_GPIOI ((zl_gpioi_t *)0x40022000u)
#define ZL_GPIOH ((zl_gpioi_t *)0x40021C00u)
#define ZL_GPIOG ((zl_gpioi_t *)0x40021800u)
#define ZL_GPIOF ((zl_gpioi_t *)0x40021400u)
#define ZL_GPIOE ((zl_gpioi_t *)0x40021000u)
#define ZL_GPIOD ((zl_gpioi_t *)0x40020C00u)
#define ZL_GPIOC ((zl_gpioi_t *)0x40020800u)
#define ZL_GPIOJ ((zl_gpioi_t *)0x40022400u)
#define ZL_GPIOK ((zl_gpioi_t *)0x40022800u)
#define ZL_GPIOB ((zl_gpioi_t *)0x40020400u)
#define ZL_GPIOA ((zl_gpioi_t *)0x40020000u)
typedef struct {
  volatile uint32_t MEMRMP;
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

/* SPI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DR8@0xC(8 位)
 */
#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
#define ZL_SPI2 ((zl_spi1_t *)0x40003800u)
#define ZL_SPI3 ((zl_spi1_t *)0x40003C00u)
#define ZL_I2S2ext ((zl_spi1_t *)0x40003400u)
#define ZL_I2S3ext ((zl_spi1_t *)0x40004000u)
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
  volatile uint32_t SR;
  volatile uint32_t DR;
  volatile uint32_t BRR;
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t GTPR;
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40011000u)
#define ZL_USART6 ((zl_usart1_t *)0x40011400u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
#define ZL_USART3 ((zl_usart1_t *)0x40004800u)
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
  volatile uint32_t CR;
  volatile uint32_t CSR;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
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
} zl_i2c1_t;

#define ZL_I2C1 ((zl_i2c1_t *)0x40005400u)
#define ZL_I2C3 ((zl_i2c1_t *)0x40005C00u)
#define ZL_I2C2 ((zl_i2c1_t *)0x40005800u)
typedef struct {
  volatile uint32_t KR;
  volatile uint32_t PR;
  volatile uint32_t RLR;
  volatile uint32_t SR;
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
#define ZL_UART4 ((zl_usart1_t *)0x40004C00u)
#define ZL_UART5 ((zl_usart1_t *)0x40005000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t CCR;
  volatile uint32_t CDR;
} zl_adc_common_t;

#define ZL_ADC_Common ((zl_adc_common_t *)0x40012300u)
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
#define ZL_TIM5 ((zl_tim2_t *)0x40000C00u)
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
} zl_tim10_t;

#define ZL_TIM10 ((zl_tim10_t *)0x40014400u)
#define ZL_TIM13 ((zl_tim10_t *)0x40001C00u)
#define ZL_TIM14 ((zl_tim10_t *)0x40002000u)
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
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
typedef struct {
  volatile uint32_t GOTGCTL;
  volatile uint32_t GOTGINT;
  volatile uint32_t GAHBCFG;
  volatile uint32_t GUSBCFG;
  volatile uint32_t GRSTCTL;
  volatile uint32_t GINTSTS;
  volatile uint32_t GINTMSK;
  union {
    volatile uint32_t GRXSTSR_Device;
    volatile uint32_t GRXSTSR_Host;
  };
  union {
    volatile uint32_t GRXSTSP_Device;
    volatile uint32_t GRXSTSP_Host;
  };
  volatile uint32_t GRXFSIZ;
  union {
    volatile uint32_t DIEPTXF0;
    volatile uint32_t HNPTXFSIZ;
  };
  volatile uint32_t GNPTXSTS;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t GCCFG;
  volatile uint32_t CID;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t HPTXFSIZ;
  volatile uint32_t DIEPTXF1;
  volatile uint32_t DIEPTXF2;
  volatile uint32_t DIEPTXF3;
  volatile uint32_t DIEPTXF4;
  volatile uint32_t DIEPTXF5;
} zl_otg_fs_global_t;

#define ZL_OTG_FS_GLOBAL ((zl_otg_fs_global_t *)0x50000000u)
typedef struct {
  volatile uint32_t HCFG;
  volatile uint32_t HFIR;
  volatile uint32_t HFNUM;
  volatile uint32_t RESERVED_C;
  volatile uint32_t HPTXSTS;
  volatile uint32_t HAINT;
  volatile uint32_t HAINTMSK;
  volatile uint32_t RESERVED_1C[9];
  volatile uint32_t HPRT;
  volatile uint32_t RESERVED_44[47];
  volatile uint32_t HC0_CHAR;
  volatile uint32_t RESERVED_104;
  volatile uint32_t HC0_INT;
  volatile uint32_t HC0_INTMSK;
  volatile uint32_t HC0_TSIZ;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t HC1_CHAR;
  volatile uint32_t RESERVED_124;
  volatile uint32_t HC1_INT;
  volatile uint32_t HC1_INTMSK;
  volatile uint32_t HC1_TSIZ;
  volatile uint32_t RESERVED_134[3];
  volatile uint32_t HC2_CHAR;
  volatile uint32_t RESERVED_144;
  volatile uint32_t HC2_INT;
  volatile uint32_t HC2_INTMSK;
  volatile uint32_t HC2_TSIZ;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t HC3_CHAR;
  volatile uint32_t RESERVED_164;
  volatile uint32_t HC3_INT;
  volatile uint32_t HC3_INTMSK;
  volatile uint32_t HC3_TSIZ;
  volatile uint32_t RESERVED_174[3];
  volatile uint32_t HC4_CHAR;
  volatile uint32_t RESERVED_184;
  volatile uint32_t HC4_INT;
  volatile uint32_t HC4_INTMSK;
  volatile uint32_t HC4_TSIZ;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t HC5_CHAR;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t HC5_INT;
  volatile uint32_t HC5_INTMSK;
  volatile uint32_t HC5_TSIZ;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t HC6_CHAR;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t HC6_INT;
  volatile uint32_t HC6_INTMSK;
  volatile uint32_t HC6_TSIZ;
  volatile uint32_t RESERVED_1D4[3];
  volatile uint32_t HC7_CHAR;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t HC7_INT;
  volatile uint32_t HC7_INTMSK;
  volatile uint32_t HC7_TSIZ;
  volatile uint32_t RESERVED_1F4[3];
  volatile uint32_t HC8_CHAR;
  volatile uint32_t RESERVED_204;
  volatile uint32_t HC8_INT;
  volatile uint32_t HC8_INTMSK;
  volatile uint32_t HC8_TSIZ;
  volatile uint32_t RESERVED_214[3];
  volatile uint32_t HC9_CHAR;
  volatile uint32_t RESERVED_224;
  volatile uint32_t HC9_INT;
  volatile uint32_t HC9_INTMSK;
  volatile uint32_t HC9_TSIZ;
  volatile uint32_t RESERVED_234[3];
  volatile uint32_t HC10_CHAR;
  volatile uint32_t RESERVED_244;
  volatile uint32_t HC10_INT;
  volatile uint32_t HC10_INTMSK;
  volatile uint32_t HC10_TSIZ;
  volatile uint32_t RESERVED_254[3];
  volatile uint32_t HC11_CHAR;
  volatile uint32_t RESERVED_264;
  volatile uint32_t HC11_INT;
  volatile uint32_t HC11_INTMSK;
  volatile uint32_t HC11_TSIZ;
} zl_otg_fs_host_t;

#define ZL_OTG_FS_HOST ((zl_otg_fs_host_t *)0x50000400u)
typedef struct {
  volatile uint32_t DCFG;
  volatile uint32_t DCTL;
  volatile uint32_t DSTS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DIEPMSK;
  volatile uint32_t DOEPMSK;
  volatile uint32_t DAINT;
  volatile uint32_t DAINTMSK;
  volatile uint32_t RESERVED_20[2];
  volatile uint32_t DVBUSDIS;
  volatile uint32_t DVBUSPULSE;
  volatile uint32_t RESERVED_30;
  volatile uint32_t DIEPEMPMSK;
  volatile uint32_t RESERVED_38[50];
  volatile uint32_t DIEP0_CTL;
  volatile uint32_t RESERVED_104;
  volatile uint32_t DIEP0_INT;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t DIEP0_TSIZ;
  volatile uint32_t RESERVED_114;
  volatile uint32_t DIEP0_TXFSTS;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t DIEP1_CTL;
  volatile uint32_t RESERVED_124;
  volatile uint32_t DIEP1_INT;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t DIEP1_TSIZ;
  volatile uint32_t RESERVED_134;
  volatile uint32_t DIEP1_TXFSTS;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t DIEP2_CTL;
  volatile uint32_t RESERVED_144;
  volatile uint32_t DIEP2_INT;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t DIEP2_TSIZ;
  volatile uint32_t RESERVED_154;
  volatile uint32_t DIEP2_TXFSTS;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t DIEP3_CTL;
  volatile uint32_t RESERVED_164;
  volatile uint32_t DIEP3_INT;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t DIEP3_TSIZ;
  volatile uint32_t RESERVED_174;
  volatile uint32_t DIEP3_TXFSTS;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t DIEP4_CTL;
  volatile uint32_t RESERVED_184;
  volatile uint32_t DIEP4_INT;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t DIEP4_TSIZ;
  volatile uint32_t RESERVED_194;
  volatile uint32_t DIEP4_TXFSTS;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t DIEP5_CTL;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t DIEP5_INT;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t DIEP5_TSIZ;
  volatile uint32_t RESERVED_1B4;
  volatile uint32_t DIEP5_TXFSTS;
  volatile uint32_t RESERVED_1BC[81];
  volatile uint32_t DOEP0_CTL;
  volatile uint32_t RESERVED_304;
  volatile uint32_t DOEP0_INT;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t DOEP0_TSIZ;
  volatile uint32_t RESERVED_314[3];
  volatile uint32_t DOEP1_CTL;
  volatile uint32_t RESERVED_324;
  volatile uint32_t DOEP1_INT;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t DOEP1_TSIZ;
  volatile uint32_t RESERVED_334[3];
  volatile uint32_t DOEP2_CTL;
  volatile uint32_t RESERVED_344;
  volatile uint32_t DOEP2_INT;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t DOEP2_TSIZ;
  volatile uint32_t RESERVED_354[3];
  volatile uint32_t DOEP3_CTL;
  volatile uint32_t RESERVED_364;
  volatile uint32_t DOEP3_INT;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t DOEP3_TSIZ;
  volatile uint32_t RESERVED_374[3];
  volatile uint32_t DOEP4_CTL;
  volatile uint32_t RESERVED_384;
  volatile uint32_t DOEP4_INT;
  volatile uint32_t RESERVED_38C;
  volatile uint32_t DOEP4_TSIZ;
  volatile uint32_t RESERVED_394[3];
  volatile uint32_t DOEP5_CTL;
  volatile uint32_t RESERVED_3A4;
  volatile uint32_t DOEP5_INT;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t DOEP5_TSIZ;
} zl_otg_fs_device_t;

#define ZL_OTG_FS_DEVICE ((zl_otg_fs_device_t *)0x50000800u)
typedef struct {
  volatile uint32_t PCGCCTL;
} zl_otg_fs_pwrclk_t;

#define ZL_OTG_FS_PWRCLK ((zl_otg_fs_pwrclk_t *)0x50000E00u)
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
  volatile uint32_t TX0_TIR;
  volatile uint32_t TX0_TDTR;
  volatile uint32_t TX0_TDLR;
  volatile uint32_t TX0_TDHR;
  volatile uint32_t TX1_TIR;
  volatile uint32_t TX1_TDTR;
  volatile uint32_t TX1_TDLR;
  volatile uint32_t TX1_TDHR;
  volatile uint32_t TX2_TIR;
  volatile uint32_t TX2_TDTR;
  volatile uint32_t TX2_TDLR;
  volatile uint32_t TX2_TDHR;
  volatile uint32_t RX0_RIR;
  volatile uint32_t RX0_RDTR;
  volatile uint32_t RX0_RDLR;
  volatile uint32_t RX0_RDHR;
  volatile uint32_t RX1_RIR;
  volatile uint32_t RX1_RDTR;
  volatile uint32_t RX1_RDLR;
  volatile uint32_t RX1_RDHR;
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
  volatile uint32_t FB0_FR1;
  volatile uint32_t FB0_FR2;
  volatile uint32_t FB1_FR1;
  volatile uint32_t FB1_FR2;
  volatile uint32_t FB2_FR1;
  volatile uint32_t FB2_FR2;
  volatile uint32_t FB3_FR1;
  volatile uint32_t FB3_FR2;
  volatile uint32_t FB4_FR1;
  volatile uint32_t FB4_FR2;
  volatile uint32_t FB5_FR1;
  volatile uint32_t FB5_FR2;
  volatile uint32_t FB6_FR1;
  volatile uint32_t FB6_FR2;
  volatile uint32_t FB7_FR1;
  volatile uint32_t FB7_FR2;
  volatile uint32_t FB8_FR1;
  volatile uint32_t FB8_FR2;
  volatile uint32_t FB9_FR1;
  volatile uint32_t FB9_FR2;
  volatile uint32_t FB10_FR1;
  volatile uint32_t FB10_FR2;
  volatile uint32_t FB11_FR1;
  volatile uint32_t FB11_FR2;
  volatile uint32_t FB12_FR1;
  volatile uint32_t FB12_FR2;
  volatile uint32_t FB13_FR1;
  volatile uint32_t FB13_FR2;
  volatile uint32_t FB14_FR1;
  volatile uint32_t FB14_FR2;
  volatile uint32_t FB15_FR1;
  volatile uint32_t FB15_FR2;
  volatile uint32_t FB16_FR1;
  volatile uint32_t FB16_FR2;
  volatile uint32_t FB17_FR1;
  volatile uint32_t FB17_FR2;
  volatile uint32_t FB18_FR1;
  volatile uint32_t FB18_FR2;
  volatile uint32_t FB19_FR1;
  volatile uint32_t FB19_FR2;
  volatile uint32_t FB20_FR1;
  volatile uint32_t FB20_FR2;
  volatile uint32_t FB21_FR1;
  volatile uint32_t FB21_FR2;
  volatile uint32_t FB22_FR1;
  volatile uint32_t FB22_FR2;
  volatile uint32_t FB23_FR1;
  volatile uint32_t FB23_FR2;
  volatile uint32_t FB24_FR1;
  volatile uint32_t FB24_FR2;
  volatile uint32_t FB25_FR1;
  volatile uint32_t FB25_FR2;
  volatile uint32_t FB26_FR1;
  volatile uint32_t FB26_FR2;
  volatile uint32_t FB27_FR1;
  volatile uint32_t FB27_FR2;
} zl_can1_t;

#define ZL_CAN1 ((zl_can1_t *)0x40006400u)
#define ZL_CAN2 ((zl_can1_t *)0x40006800u)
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
  volatile uint32_t IMR;
  volatile uint32_t EMR;
  volatile uint32_t RTSR;
  volatile uint32_t FTSR;
  volatile uint32_t SWIER;
  volatile uint32_t PR;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40013C00u)
typedef struct {
  volatile uint32_t GOTGCTL;
  volatile uint32_t GOTGINT;
  volatile uint32_t GAHBCFG;
  volatile uint32_t GUSBCFG;
  volatile uint32_t GRSTCTL;
  volatile uint32_t GINTSTS;
  volatile uint32_t GINTMSK;
  union {
    volatile uint32_t GRXSTSR_Host;
    volatile uint32_t GRXSTSR_Device;
  };
  union {
    volatile uint32_t GRXSTSP_Host;
    volatile uint32_t GRXSTSP_Device;
  };
  volatile uint32_t GRXFSIZ;
  union {
    volatile uint32_t HNPTXFSIZ;
    volatile uint32_t DIEPTXF0;
  };
  volatile uint32_t HNPTXSTS;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t GCCFG;
  volatile uint32_t CID;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t HPTXFSIZ;
  volatile uint32_t DIEPTXF1;
  volatile uint32_t DIEPTXF2;
  volatile uint32_t DIEPTXF3;
  volatile uint32_t DIEPTXF4;
  volatile uint32_t DIEPTXF5;
} zl_otg_hs_global_t;

#define ZL_OTG_HS_GLOBAL ((zl_otg_hs_global_t *)0x40040000u)
typedef struct {
  volatile uint32_t HCFG;
  volatile uint32_t HFIR;
  volatile uint32_t HFNUM;
  volatile uint32_t RESERVED_C;
  volatile uint32_t HPTXSTS;
  volatile uint32_t HAINT;
  volatile uint32_t HAINTMSK;
  volatile uint32_t RESERVED_1C[9];
  volatile uint32_t HPRT;
  volatile uint32_t RESERVED_44[47];
  volatile uint32_t HC0_CHAR;
  volatile uint32_t HC0_SPLT;
  volatile uint32_t HC0_INT;
  volatile uint32_t HC0_INTMSK;
  volatile uint32_t HC0_TSIZ;
  volatile uint32_t HC0_DMA;
  volatile uint32_t RESERVED_118[2];
  volatile uint32_t HC1_CHAR;
  volatile uint32_t HC1_SPLT;
  volatile uint32_t HC1_INT;
  volatile uint32_t HC1_INTMSK;
  volatile uint32_t HC1_TSIZ;
  volatile uint32_t HC1_DMA;
  volatile uint32_t RESERVED_138[2];
  volatile uint32_t HC2_CHAR;
  volatile uint32_t HC2_SPLT;
  volatile uint32_t HC2_INT;
  volatile uint32_t HC2_INTMSK;
  volatile uint32_t HC2_TSIZ;
  volatile uint32_t HC2_DMA;
  volatile uint32_t RESERVED_158[2];
  volatile uint32_t HC3_CHAR;
  volatile uint32_t HC3_SPLT;
  volatile uint32_t HC3_INT;
  volatile uint32_t HC3_INTMSK;
  volatile uint32_t HC3_TSIZ;
  volatile uint32_t HC3_DMA;
  volatile uint32_t RESERVED_178[2];
  volatile uint32_t HC4_CHAR;
  volatile uint32_t HC4_SPLT;
  volatile uint32_t HC4_INT;
  volatile uint32_t HC4_INTMSK;
  volatile uint32_t HC4_TSIZ;
  volatile uint32_t HC4_DMA;
  volatile uint32_t RESERVED_198[2];
  volatile uint32_t HC5_CHAR;
  volatile uint32_t HC5_SPLT;
  volatile uint32_t HC5_INT;
  volatile uint32_t HC5_INTMSK;
  volatile uint32_t HC5_TSIZ;
  volatile uint32_t HC5_DMA;
  volatile uint32_t RESERVED_1B8[2];
  volatile uint32_t HC6_CHAR;
  volatile uint32_t HC6_SPLT;
  volatile uint32_t HC6_INT;
  volatile uint32_t HC6_INTMSK;
  volatile uint32_t HC6_TSIZ;
  volatile uint32_t HC6_DMA;
  volatile uint32_t RESERVED_1D8[2];
  volatile uint32_t HC7_CHAR;
  volatile uint32_t HC7_SPLT;
  volatile uint32_t HC7_INT;
  volatile uint32_t HC7_INTMSK;
  volatile uint32_t HC7_TSIZ;
  volatile uint32_t HC7_DMA;
  volatile uint32_t RESERVED_1F8[2];
  volatile uint32_t HC8_CHAR;
  volatile uint32_t HC8_SPLT;
  volatile uint32_t HC8_INT;
  volatile uint32_t HC8_INTMSK;
  volatile uint32_t HC8_TSIZ;
  volatile uint32_t HC8_DMA;
  volatile uint32_t RESERVED_218[2];
  volatile uint32_t HC9_CHAR;
  volatile uint32_t HC9_SPLT;
  volatile uint32_t HC9_INT;
  volatile uint32_t HC9_INTMSK;
  volatile uint32_t HC9_TSIZ;
  volatile uint32_t HC9_DMA;
  volatile uint32_t RESERVED_238[2];
  volatile uint32_t HC10_CHAR;
  volatile uint32_t HC10_SPLT;
  volatile uint32_t HC10_INT;
  volatile uint32_t HC10_INTMSK;
  volatile uint32_t HC10_TSIZ;
  volatile uint32_t HC10_DMA;
  volatile uint32_t RESERVED_258[2];
  volatile uint32_t HC11_CHAR;
  volatile uint32_t HC11_SPLT;
  volatile uint32_t HC11_INT;
  volatile uint32_t HC11_INTMSK;
  volatile uint32_t HC11_TSIZ;
  volatile uint32_t HC11_DMA;
} zl_otg_hs_host_t;

#define ZL_OTG_HS_HOST ((zl_otg_hs_host_t *)0x40040400u)
typedef struct {
  volatile uint32_t DCFG;
  volatile uint32_t DCTL;
  volatile uint32_t DSTS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DIEPMSK;
  volatile uint32_t DOEPMSK;
  volatile uint32_t DAINT;
  volatile uint32_t DAINTMSK;
  volatile uint32_t RESERVED_20[2];
  volatile uint32_t DVBUSDIS;
  volatile uint32_t DVBUSPULSE;
  volatile uint32_t DTHRCTL;
  volatile uint32_t DIEPEMPMSK;
  volatile uint32_t DEACHINT;
  volatile uint32_t DEACHINTMSK;
  volatile uint32_t RESERVED_40;
  volatile uint32_t DIEPEACHMSK1;
  volatile uint32_t RESERVED_48[15];
  volatile uint32_t DOEPEACHMSK1;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t DIEP0_CTL;
  volatile uint32_t RESERVED_104;
  volatile uint32_t DIEP0_INT;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t DIEP0_TSIZ;
  volatile uint32_t DIEP0_DMA;
  volatile uint32_t DIEP0_TXFSTS;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t DIEP1_CTL;
  volatile uint32_t RESERVED_124;
  volatile uint32_t DIEP1_INT;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t DIEP1_TSIZ;
  volatile uint32_t DIEP1_DMA;
  volatile uint32_t DIEP1_TXFSTS;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t DIEP2_CTL;
  volatile uint32_t RESERVED_144;
  volatile uint32_t DIEP2_INT;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t DIEP2_TSIZ;
  volatile uint32_t DIEP2_DMA;
  volatile uint32_t DIEP2_TXFSTS;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t DIEP3_CTL;
  volatile uint32_t RESERVED_164;
  volatile uint32_t DIEP3_INT;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t DIEP3_TSIZ;
  volatile uint32_t DIEP3_DMA;
  volatile uint32_t DIEP3_TXFSTS;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t DIEP4_CTL;
  volatile uint32_t RESERVED_184;
  volatile uint32_t DIEP4_INT;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t DIEP4_TSIZ;
  volatile uint32_t DIEP4_DMA;
  volatile uint32_t DIEP4_TXFSTS;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t DIEP5_CTL;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t DIEP5_INT;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t DIEP5_TSIZ;
  volatile uint32_t DIEP5_DMA;
  volatile uint32_t DIEP5_TXFSTS;
  volatile uint32_t RESERVED_1BC[81];
  volatile uint32_t DOEP0_CTL;
  volatile uint32_t RESERVED_304;
  volatile uint32_t DOEP0_INT;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t DOEP0_TSIZ;
  volatile uint32_t DOEP0_DMA;
  volatile uint32_t RESERVED_318[2];
  volatile uint32_t DOEP1_CTL;
  volatile uint32_t RESERVED_324;
  volatile uint32_t DOEP1_INT;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t DOEP1_TSIZ;
  volatile uint32_t DOEP1_DMA;
  volatile uint32_t RESERVED_338[2];
  volatile uint32_t DOEP2_CTL;
  volatile uint32_t RESERVED_344;
  volatile uint32_t DOEP2_INT;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t DOEP2_TSIZ;
  volatile uint32_t DOEP2_DMA;
  volatile uint32_t RESERVED_358[2];
  volatile uint32_t DOEP3_CTL;
  volatile uint32_t RESERVED_364;
  volatile uint32_t DOEP3_INT;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t DOEP3_TSIZ;
  volatile uint32_t DOEP3_DMA;
  volatile uint32_t RESERVED_378[2];
  volatile uint32_t DOEP4_CTL;
  volatile uint32_t RESERVED_384;
  volatile uint32_t DOEP4_INT;
  volatile uint32_t RESERVED_38C;
  volatile uint32_t DOEP4_TSIZ;
  volatile uint32_t DOEP4_DMA;
  volatile uint32_t RESERVED_398[2];
  volatile uint32_t DOEP5_CTL;
  volatile uint32_t RESERVED_3A4;
  volatile uint32_t DOEP5_INT;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t DOEP5_TSIZ;
  volatile uint32_t DOEP5_DMA;
} zl_otg_hs_device_t;

#define ZL_OTG_HS_DEVICE ((zl_otg_hs_device_t *)0x40040800u)
#define ZL_OTG_HS_PWRCLK ((zl_otg_fs_pwrclk_t *)0x40040E00u)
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
  volatile uint32_t KEY0_KLR;
  volatile uint32_t KEY0_KRR;
  volatile uint32_t KEY1_KLR;
  volatile uint32_t KEY1_KRR;
  volatile uint32_t KEY2_KLR;
  volatile uint32_t KEY2_KRR;
  volatile uint32_t KEY3_KLR;
  volatile uint32_t KEY3_KRR;
  volatile uint32_t INIT0_IVLR;
  volatile uint32_t INIT0_IVRR;
  volatile uint32_t INIT1_IVLR;
  volatile uint32_t INIT1_IVRR;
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

#define ZL_RCC_AHB1EN_GPIOA (1u << 0)
#define ZL_RCC_AHB1EN_OTGHSULPI (1u << 30)
#define ZL_RCC_AHB1EN_OTGHS (1u << 29)
#define ZL_RCC_AHB1EN_ETHMACPTP (1u << 28)
#define ZL_RCC_AHB1EN_ETHMACRX (1u << 27)
#define ZL_RCC_AHB1EN_ETHMACTX (1u << 26)
#define ZL_RCC_AHB1EN_ETHMAC (1u << 25)
#define ZL_RCC_AHB1EN_DMA2 (1u << 22)
#define ZL_RCC_AHB1EN_DMA1 (1u << 21)
#define ZL_RCC_AHB1EN_CCMDATARAM (1u << 20)
#define ZL_RCC_AHB1EN_BKPSRAM (1u << 18)
#define ZL_RCC_AHB1EN_CRC (1u << 12)
#define ZL_RCC_AHB1EN_GPIOI (1u << 8)
#define ZL_RCC_AHB1EN_GPIOH (1u << 7)
#define ZL_RCC_AHB1EN_GPIOG (1u << 6)
#define ZL_RCC_AHB1EN_GPIOF (1u << 5)
#define ZL_RCC_AHB1EN_GPIOE (1u << 4)
#define ZL_RCC_AHB1EN_GPIOD (1u << 3)
#define ZL_RCC_AHB1EN_GPIOC (1u << 2)
#define ZL_RCC_AHB1EN_GPIOB (1u << 1)
#define ZL_RCC_AHB2EN_DCMI (1u << 0)
#define ZL_RCC_AHB2EN_OTGFS (1u << 7)
#define ZL_RCC_AHB2EN_RNG (1u << 6)
#define ZL_RCC_AHB3EN_FSMC (1u << 0)
#define ZL_RCC_APB1EN_TIM2 (1u << 0)
#define ZL_RCC_APB1EN_DAC (1u << 29)
#define ZL_RCC_APB1EN_PWR (1u << 28)
#define ZL_RCC_APB1EN_CAN2 (1u << 26)
#define ZL_RCC_APB1EN_CAN1 (1u << 25)
#define ZL_RCC_APB1EN_I2C3 (1u << 23)
#define ZL_RCC_APB1EN_I2C2 (1u << 22)
#define ZL_RCC_APB1EN_I2C1 (1u << 21)
#define ZL_RCC_APB1EN_UART5 (1u << 20)
#define ZL_RCC_APB1EN_UART4 (1u << 19)
#define ZL_RCC_APB1EN_USART3 (1u << 18)
#define ZL_RCC_APB1EN_USART2 (1u << 17)
#define ZL_RCC_APB1EN_SPI3 (1u << 15)
#define ZL_RCC_APB1EN_SPI2 (1u << 14)
#define ZL_RCC_APB1EN_WWDG (1u << 11)
#define ZL_RCC_APB1EN_TIM14 (1u << 8)
#define ZL_RCC_APB1EN_TIM13 (1u << 7)
#define ZL_RCC_APB1EN_TIM12 (1u << 6)
#define ZL_RCC_APB1EN_TIM7 (1u << 5)
#define ZL_RCC_APB1EN_TIM6 (1u << 4)
#define ZL_RCC_APB1EN_TIM5 (1u << 3)
#define ZL_RCC_APB1EN_TIM4 (1u << 2)
#define ZL_RCC_APB1EN_TIM3 (1u << 1)
#define ZL_RCC_APB2EN_TIM1 (1u << 0)
#define ZL_RCC_APB2EN_TIM11 (1u << 18)
#define ZL_RCC_APB2EN_TIM10 (1u << 17)
#define ZL_RCC_APB2EN_TIM9 (1u << 16)
#define ZL_RCC_APB2EN_SYSCFG (1u << 14)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_SDIO (1u << 11)
#define ZL_RCC_APB2EN_ADC3 (1u << 10)
#define ZL_RCC_APB2EN_ADC2 (1u << 9)
#define ZL_RCC_APB2EN_ADC1 (1u << 8)
#define ZL_RCC_APB2EN_USART6 (1u << 5)
#define ZL_RCC_APB2EN_USART1 (1u << 4)
#define ZL_RCC_APB2EN_TIM8 (1u << 1)
#define ZL_RCC_AHB1LPEN_GPIOALP (1u << 0)
#define ZL_RCC_AHB1LPEN_OTGHSULPILP (1u << 30)
#define ZL_RCC_AHB1LPEN_OTGHSLP (1u << 29)
#define ZL_RCC_AHB1LPEN_ETHMACPTPLP (1u << 28)
#define ZL_RCC_AHB1LPEN_ETHMACRXLP (1u << 27)
#define ZL_RCC_AHB1LPEN_ETHMACTXLP (1u << 26)
#define ZL_RCC_AHB1LPEN_ETHMACLP (1u << 25)
#define ZL_RCC_AHB1LPEN_DMA2LP (1u << 22)
#define ZL_RCC_AHB1LPEN_DMA1LP (1u << 21)
#define ZL_RCC_AHB1LPEN_BKPSRAMLP (1u << 18)
#define ZL_RCC_AHB1LPEN_SRAM2LP (1u << 17)
#define ZL_RCC_AHB1LPEN_SRAM1LP (1u << 16)
#define ZL_RCC_AHB1LPEN_FLITFLP (1u << 15)
#define ZL_RCC_AHB1LPEN_CRCLP (1u << 12)
#define ZL_RCC_AHB1LPEN_GPIOILP (1u << 8)
#define ZL_RCC_AHB1LPEN_GPIOHLP (1u << 7)
#define ZL_RCC_AHB1LPEN_GPIOGLP (1u << 6)
#define ZL_RCC_AHB1LPEN_GPIOFLP (1u << 5)
#define ZL_RCC_AHB1LPEN_GPIOELP (1u << 4)
#define ZL_RCC_AHB1LPEN_GPIODLP (1u << 3)
#define ZL_RCC_AHB1LPEN_GPIOCLP (1u << 2)
#define ZL_RCC_AHB1LPEN_GPIOBLP (1u << 1)
#define ZL_RCC_AHB2LPEN_DCMILP (1u << 0)
#define ZL_RCC_AHB2LPEN_OTGFSLP (1u << 7)
#define ZL_RCC_AHB2LPEN_RNGLP (1u << 6)
#define ZL_RCC_AHB3LPEN_FSMCLP (1u << 0)
#define ZL_RCC_APB1LPEN_TIM2LP (1u << 0)
#define ZL_RCC_APB1LPEN_DACLP (1u << 29)
#define ZL_RCC_APB1LPEN_PWRLP (1u << 28)
#define ZL_RCC_APB1LPEN_CAN2LP (1u << 26)
#define ZL_RCC_APB1LPEN_CAN1LP (1u << 25)
#define ZL_RCC_APB1LPEN_I2C3LP (1u << 23)
#define ZL_RCC_APB1LPEN_I2C2LP (1u << 22)
#define ZL_RCC_APB1LPEN_I2C1LP (1u << 21)
#define ZL_RCC_APB1LPEN_UART5LP (1u << 20)
#define ZL_RCC_APB1LPEN_UART4LP (1u << 19)
#define ZL_RCC_APB1LPEN_USART3LP (1u << 18)
#define ZL_RCC_APB1LPEN_USART2LP (1u << 17)
#define ZL_RCC_APB1LPEN_SPI3LP (1u << 15)
#define ZL_RCC_APB1LPEN_SPI2LP (1u << 14)
#define ZL_RCC_APB1LPEN_WWDGLP (1u << 11)
#define ZL_RCC_APB1LPEN_TIM14LP (1u << 8)
#define ZL_RCC_APB1LPEN_TIM13LP (1u << 7)
#define ZL_RCC_APB1LPEN_TIM12LP (1u << 6)
#define ZL_RCC_APB1LPEN_TIM7LP (1u << 5)
#define ZL_RCC_APB1LPEN_TIM6LP (1u << 4)
#define ZL_RCC_APB1LPEN_TIM5LP (1u << 3)
#define ZL_RCC_APB1LPEN_TIM4LP (1u << 2)
#define ZL_RCC_APB1LPEN_TIM3LP (1u << 1)
#define ZL_RCC_APB2LPEN_TIM1LP (1u << 0)
#define ZL_RCC_APB2LPEN_TIM11LP (1u << 18)
#define ZL_RCC_APB2LPEN_TIM10LP (1u << 17)
#define ZL_RCC_APB2LPEN_TIM9LP (1u << 16)
#define ZL_RCC_APB2LPEN_SYSCFGLP (1u << 14)
#define ZL_RCC_APB2LPEN_SPI1LP (1u << 12)
#define ZL_RCC_APB2LPEN_SDIOLP (1u << 11)
#define ZL_RCC_APB2LPEN_ADC3LP (1u << 10)
#define ZL_RCC_APB2LPEN_ADC2LP (1u << 9)
#define ZL_RCC_APB2LPEN_ADC1LP (1u << 8)
#define ZL_RCC_APB2LPEN_USART6LP (1u << 5)
#define ZL_RCC_APB2LPEN_USART1LP (1u << 4)
#define ZL_RCC_APB2LPEN_TIM8LP (1u << 1)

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
