/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32F103（CPU CM3，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
} zl_fsmc_t;

#define ZL_FSMC ((zl_fsmc_t *)0xA0000000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CSR;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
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
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40021000u)
typedef struct {
  volatile uint32_t CRL;
  volatile uint32_t CRH;
  volatile uint32_t IDR;
  volatile uint32_t ODR;
  volatile uint32_t BSRR;
  volatile uint32_t BRR;
  volatile uint32_t LCKR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40010800u)
#define ZL_GPIOB ((zl_gpioa_t *)0x40010C00u)
#define ZL_GPIOC ((zl_gpioa_t *)0x40011000u)
#define ZL_GPIOD ((zl_gpioa_t *)0x40011400u)
#define ZL_GPIOE ((zl_gpioa_t *)0x40011800u)
#define ZL_GPIOF ((zl_gpioa_t *)0x40011C00u)
#define ZL_GPIOG ((zl_gpioa_t *)0x40012000u)
typedef struct {
  volatile uint32_t EVCR;
  volatile uint32_t MAPR;
  volatile uint32_t EXTICR1;
  volatile uint32_t EXTICR2;
  volatile uint32_t EXTICR3;
  volatile uint32_t EXTICR4;
  volatile uint32_t RESERVED_18;
  volatile uint32_t MAPR2;
} zl_afio_t;

#define ZL_AFIO ((zl_afio_t *)0x40010000u)
typedef struct {
  volatile uint32_t IMR;
  volatile uint32_t EMR;
  volatile uint32_t RTSR;
  volatile uint32_t FTSR;
  volatile uint32_t SWIER;
  volatile uint32_t PR;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40010400u)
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
#define ZL_DMA2 ((zl_dma1_t *)0x40020400u)
typedef struct {
  volatile uint32_t POWER;
  volatile uint32_t CLKCR;
  volatile uint32_t ARG;
  volatile uint32_t CMD;
  volatile uint32_t RESPCMD;
  volatile uint32_t RESPI1;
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

#define ZL_SDIO ((zl_sdio_t *)0x40018000u)
typedef struct {
  volatile uint32_t CRH;
  volatile uint32_t CRL;
  volatile uint32_t PRLH;
  volatile uint32_t PRLL;
  volatile uint32_t DIVH;
  volatile uint32_t DIVL;
  volatile uint32_t CNTH;
  volatile uint32_t CNTL;
  volatile uint32_t ALRH;
  volatile uint32_t ALRL;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
typedef struct {
  volatile uint32_t DR1;
  volatile uint32_t DR2;
  volatile uint32_t DR3;
  volatile uint32_t DR4;
  volatile uint32_t DR5;
  volatile uint32_t DR6;
  volatile uint32_t DR7;
  volatile uint32_t DR8;
  volatile uint32_t DR9;
  volatile uint32_t DR10;
  volatile uint32_t RTCCR;
  volatile uint32_t CR;
  volatile uint32_t CSR;
  volatile uint32_t RESERVED_34[2];
  volatile uint32_t DR11;
  volatile uint32_t DR12;
  volatile uint32_t DR13;
  volatile uint32_t DR14;
  volatile uint32_t DR15;
  volatile uint32_t DR16;
  volatile uint32_t DR17;
  volatile uint32_t DR18;
  volatile uint32_t DR19;
  volatile uint32_t DR20;
  volatile uint32_t DR21;
  volatile uint32_t DR22;
  volatile uint32_t DR23;
  volatile uint32_t DR24;
  volatile uint32_t DR25;
  volatile uint32_t DR26;
  volatile uint32_t DR27;
  volatile uint32_t DR28;
  volatile uint32_t DR29;
  volatile uint32_t DR30;
  volatile uint32_t DR31;
  volatile uint32_t DR32;
  volatile uint32_t DR33;
  volatile uint32_t DR34;
  volatile uint32_t DR35;
  volatile uint32_t DR36;
  volatile uint32_t DR37;
  volatile uint32_t DR38;
  volatile uint32_t DR39;
  volatile uint32_t DR40;
  volatile uint32_t DR41;
  volatile uint32_t DR42;
} zl_bkp_t;

#define ZL_BKP ((zl_bkp_t *)0x40006C00u)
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

#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
#define ZL_TIM8 ((zl_tim1_t *)0x40013400u)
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
#define ZL_TIM3 ((zl_tim2_t *)0x40000400u)
#define ZL_TIM4 ((zl_tim2_t *)0x40000800u)
#define ZL_TIM5 ((zl_tim2_t *)0x40000C00u)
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

#define ZL_TIM9 ((zl_tim9_t *)0x40014C00u)
#define ZL_TIM12 ((zl_tim9_t *)0x40001800u)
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
  volatile uint32_t RESERVED_30;
  volatile uint32_t CCR1;
} zl_tim10_t;

#define ZL_TIM10 ((zl_tim10_t *)0x40015000u)
#define ZL_TIM11 ((zl_tim10_t *)0x40015400u)
#define ZL_TIM13 ((zl_tim10_t *)0x40001C00u)
#define ZL_TIM14 ((zl_tim10_t *)0x40002000u)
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
  volatile uint32_t OAR1;
  volatile uint32_t OAR2;
  volatile uint32_t DR;
  volatile uint32_t SR1;
  volatile uint32_t SR2;
  volatile uint32_t CCR;
  volatile uint32_t TRISE;
} zl_i2c1_t;

#define ZL_I2C1 ((zl_i2c1_t *)0x40005400u)
#define ZL_I2C2 ((zl_i2c1_t *)0x40005800u)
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
#define ZL_SPI3 ((zl_spi1_t *)0x40003C00u)
typedef struct {
  volatile uint32_t SR;
  volatile uint32_t DR;
  volatile uint32_t BRR;
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t GTPR;
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40013800u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
#define ZL_USART3 ((zl_usart1_t *)0x40004800u)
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

#define ZL_ADC1 ((zl_adc1_t *)0x40012400u)
#define ZL_ADC2 ((zl_adc1_t *)0x40012800u)
#define ZL_ADC3 ((zl_adc1_t *)0x40013C00u)
typedef struct {
  volatile uint32_t CAN_MCR;
  volatile uint32_t CAN_MSR;
  volatile uint32_t CAN_TSR;
  volatile uint32_t CAN_RF0R;
  volatile uint32_t CAN_RF1R;
  volatile uint32_t CAN_IER;
  volatile uint32_t CAN_ESR;
  volatile uint32_t CAN_BTR;
  volatile uint32_t RESERVED_20[88];
  volatile uint32_t CAN_TI0R;
  volatile uint32_t CAN_TDT0R;
  volatile uint32_t CAN_TDL0R;
  volatile uint32_t CAN_TDH0R;
  volatile uint32_t CAN_TI1R;
  volatile uint32_t CAN_TDT1R;
  volatile uint32_t CAN_TDL1R;
  volatile uint32_t CAN_TDH1R;
  volatile uint32_t CAN_TI2R;
  volatile uint32_t CAN_TDT2R;
  volatile uint32_t CAN_TDL2R;
  volatile uint32_t CAN_TDH2R;
  volatile uint32_t CAN_RI0R;
  volatile uint32_t CAN_RDT0R;
  volatile uint32_t CAN_RDL0R;
  volatile uint32_t CAN_RDH0R;
  volatile uint32_t CAN_RI1R;
  volatile uint32_t CAN_RDT1R;
  volatile uint32_t CAN_RDL1R;
  volatile uint32_t CAN_RDH1R;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t CAN_FMR;
  volatile uint32_t CAN_FM1R;
  volatile uint32_t RESERVED_208;
  volatile uint32_t CAN_FS1R;
  volatile uint32_t RESERVED_210;
  volatile uint32_t CAN_FFA1R;
  volatile uint32_t RESERVED_218;
  volatile uint32_t CAN_FA1R;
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
} zl_can1_t;

#define ZL_CAN1 ((zl_can1_t *)0x40006400u)
#define ZL_CAN2 ((zl_can1_t *)0x40006800u)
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
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CR;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0xE0042000u)
typedef struct {
  volatile uint32_t SR;
  volatile uint32_t DR;
  volatile uint32_t BRR;
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
} zl_uart4_t;

#define ZL_UART4 ((zl_uart4_t *)0x40004C00u)
#define ZL_UART5 ((zl_uart4_t *)0x40005000u)
typedef struct {
  volatile uint32_t DR;
  volatile uint32_t IDR;
  volatile uint32_t CR;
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

#define ZL_FLASH ((zl_flash_t *)0x40022000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t ICTR;
  volatile uint32_t RESERVED_8[62];
  volatile uint32_t ISER0;
  volatile uint32_t ISER1;
  volatile uint32_t RESERVED_108[30];
  volatile uint32_t ICER0;
  volatile uint32_t ICER1;
  volatile uint32_t RESERVED_188[30];
  volatile uint32_t ISPR0;
  volatile uint32_t ISPR1;
  volatile uint32_t RESERVED_208[30];
  volatile uint32_t ICPR0;
  volatile uint32_t ICPR1;
  volatile uint32_t RESERVED_288[30];
  volatile uint32_t IABR0;
  volatile uint32_t IABR1;
  volatile uint32_t RESERVED_308[62];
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
  volatile uint32_t RESERVED_43C[689];
  volatile uint32_t STIR;
} zl_nvic_t;

#define ZL_NVIC ((zl_nvic_t *)0xE000E000u)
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
} zl_usb_t;

#define ZL_USB ((zl_usb_t *)0x40005C00u)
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
  volatile uint32_t FS_PCGCCTL;
} zl_otg_fs_pwrclk_t;

#define ZL_OTG_FS_PWRCLK ((zl_otg_fs_pwrclk_t *)0x50000E00u)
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

#define ZL_ETHERNET_MMC ((zl_ethernet_mmc_t *)0x40028100u)
typedef struct {
  volatile uint32_t MACCR;
  volatile uint32_t MACFFR;
  volatile uint32_t MACHTHR;
  volatile uint32_t MACHTLR;
  volatile uint32_t MACMIIAR;
  volatile uint32_t MACMIIDR;
  volatile uint32_t MACFCR;
  volatile uint32_t MACVLANTR;
  volatile uint32_t RESERVED_20[2];
  volatile uint32_t MACRWUFFR;
  volatile uint32_t MACPMTCSR;
  volatile uint32_t RESERVED_30[2];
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

#define ZL_ETHERNET_MAC ((zl_ethernet_mac_t *)0x40028000u)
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
} zl_ethernet_ptp_t;

#define ZL_ETHERNET_PTP ((zl_ethernet_ptp_t *)0x40028700u)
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
  volatile uint32_t RESERVED_24[9];
  volatile uint32_t DMACHTDR;
  volatile uint32_t DMACHRDR;
  volatile uint32_t DMACHTBAR;
  volatile uint32_t DMACHRBAR;
} zl_ethernet_dma_t;

#define ZL_ETHERNET_DMA ((zl_ethernet_dma_t *)0x40029000u)

#define ZL_RCC_AHBEN_DMA1 (1u << 0)
#define ZL_RCC_AHBEN_DMA2 (1u << 1)
#define ZL_RCC_AHBEN_SRAM (1u << 2)
#define ZL_RCC_AHBEN_FLITF (1u << 4)
#define ZL_RCC_AHBEN_CRC (1u << 6)
#define ZL_RCC_AHBEN_FSMC (1u << 8)
#define ZL_RCC_AHBEN_SDIO (1u << 10)
#define ZL_RCC_APB2EN_AFIO (1u << 0)
#define ZL_RCC_APB2EN_IOPA (1u << 2)
#define ZL_RCC_APB2EN_IOPB (1u << 3)
#define ZL_RCC_APB2EN_IOPC (1u << 4)
#define ZL_RCC_APB2EN_IOPD (1u << 5)
#define ZL_RCC_APB2EN_IOPE (1u << 6)
#define ZL_RCC_APB2EN_IOPF (1u << 7)
#define ZL_RCC_APB2EN_IOPG (1u << 8)
#define ZL_RCC_APB2EN_ADC1 (1u << 9)
#define ZL_RCC_APB2EN_ADC2 (1u << 10)
#define ZL_RCC_APB2EN_TIM1 (1u << 11)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_TIM8 (1u << 13)
#define ZL_RCC_APB2EN_USART1 (1u << 14)
#define ZL_RCC_APB2EN_ADC3 (1u << 15)
#define ZL_RCC_APB2EN_TIM9 (1u << 19)
#define ZL_RCC_APB2EN_TIM10 (1u << 20)
#define ZL_RCC_APB2EN_TIM11 (1u << 21)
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
#define ZL_RCC_APB1EN_UART4 (1u << 19)
#define ZL_RCC_APB1EN_UART5 (1u << 20)
#define ZL_RCC_APB1EN_I2C1 (1u << 21)
#define ZL_RCC_APB1EN_I2C2 (1u << 22)
#define ZL_RCC_APB1EN_USB (1u << 23)
#define ZL_RCC_APB1EN_CAN (1u << 25)
#define ZL_RCC_APB1EN_BKP (1u << 27)
#define ZL_RCC_APB1EN_PWR (1u << 28)
#define ZL_RCC_APB1EN_DAC (1u << 29)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */
#define ZL_PORT_G 6u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
