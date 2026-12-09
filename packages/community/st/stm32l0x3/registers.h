/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：STM32L0x3（CPU CM0+，优先级位宽 3） */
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

#define ZL_AES ((zl_aes_t *)0x40026000u)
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
  volatile uint32_t RESERVED_90[6];
  volatile uint32_t CSELR;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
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
#define ZL_GPIOH ((zl_gpioa_t *)0x50001C00u)
#define ZL_GPIOE ((zl_gpioa_t *)0x50001000u)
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

#define ZL_LPTIM ((zl_lptim_t *)0x40007C00u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t DR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x40025000u)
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
  volatile uint32_t TAMPCR;
  volatile uint32_t ALRMASSR;
  volatile uint32_t ALRMBSSR;
  volatile uint32_t OR;
  volatile uint32_t BKP0R;
  volatile uint32_t BKP1R;
  volatile uint32_t BKP2R;
  volatile uint32_t BKP3R;
  volatile uint32_t BKP4R;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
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
#define ZL_USART4 ((zl_usart1_t *)0x40004C00u)
#define ZL_USART5 ((zl_usart1_t *)0x40005000u)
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
  volatile uint32_t LPMCSR;
  volatile uint32_t BCDR;
} zl_usb_fs_t;

#define ZL_USB_FS ((zl_usb_fs_t *)0x40005C00u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CFGR;
  volatile uint32_t ISR;
  volatile uint32_t ICR;
} zl_crs_t;

#define ZL_CRS ((zl_crs_t *)0x40006C00u)
typedef struct {
  volatile uint32_t FIREWALL_CSSA;
  volatile uint32_t FIREWALL_CSL;
  volatile uint32_t FIREWALL_NVDSSA;
  volatile uint32_t FIREWALL_NVDSL;
  volatile uint32_t FIREWALL_VDSSA;
  volatile uint32_t FIREWALL_VDSL;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t FIREWALL_CR;
} zl_firewall_t;

#define ZL_Firewall ((zl_firewall_t *)0x40011C00u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t ICSCR;
  volatile uint32_t CRRCR;
  volatile uint32_t CFGR;
  volatile uint32_t CIER;
  volatile uint32_t CIFR;
  volatile uint32_t CICR;
  volatile uint32_t IOPRSTR;
  volatile uint32_t AHBRSTR;
  volatile uint32_t APB2RSTR;
  volatile uint32_t APB1RSTR;
  volatile uint32_t IOPENR;
  volatile uint32_t AHBENR;
  volatile uint32_t APB2ENR;
  volatile uint32_t APB1ENR;
  volatile uint32_t IOPSMEN;
  volatile uint32_t AHBSMENR;
  volatile uint32_t APB2SMENR;
  volatile uint32_t APB1SMENR;
  volatile uint32_t CCIPR;
  volatile uint32_t CSR;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40021000u)
typedef struct {
  volatile uint32_t CFGR1;
  volatile uint32_t CFGR2;
  volatile uint32_t EXTICR1;
  volatile uint32_t EXTICR2;
  volatile uint32_t EXTICR3;
  volatile uint32_t EXTICR4;
  volatile uint32_t COMP1_CSR;
  volatile uint32_t COMP2_CSR;
  volatile uint32_t CFGR3;
} zl_syscfg_comp_t;

#define ZL_SYSCFG_COMP ((zl_syscfg_comp_t *)0x40010000u)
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
  volatile uint32_t CR;
  volatile uint32_t CSR;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
typedef struct {
  volatile uint32_t ACR;
  volatile uint32_t PECR;
  volatile uint32_t PDKEYR;
  volatile uint32_t PEKEYR;
  volatile uint32_t PRGKEYR;
  volatile uint32_t OPTKEYR;
  volatile uint32_t SR;
  volatile uint32_t OBR;
  volatile uint32_t WRPR;
} zl_flash_t;

#define ZL_Flash ((zl_flash_t *)0x40022000u)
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
  volatile uint32_t IER;
  volatile uint32_t CR;
  volatile uint32_t CFGR1;
  volatile uint32_t CFGR2;
  volatile uint32_t SMPR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t TR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t CHSELR;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t DR;
  volatile uint32_t RESERVED_44[28];
  volatile uint32_t CALFACT;
  volatile uint32_t RESERVED_B8[148];
  volatile uint32_t CCR;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x40012400u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CR;
  volatile uint32_t APB1_FZ;
  volatile uint32_t APB2_FZ;
} zl_dbgmcu_t;

#define ZL_DBGMCU ((zl_dbgmcu_t *)0x40015800u)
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
  volatile uint32_t RESERVED_3C[5];
  volatile uint32_t OR;
} zl_tim21_t;

#define ZL_TIM21 ((zl_tim21_t *)0x40010800u)
#define ZL_TIM22 ((zl_tim21_t *)0x40011400u)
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
} zl_lpusart1_t;

#define ZL_LPUSART1 ((zl_lpusart1_t *)0x40004800u)
typedef struct {
  volatile uint32_t ISER;
  volatile uint32_t RESERVED_4[31];
  volatile uint32_t ICER;
  volatile uint32_t RESERVED_84[31];
  volatile uint32_t ISPR;
  volatile uint32_t RESERVED_104[31];
  volatile uint32_t ICPR;
  volatile uint32_t RESERVED_184[95];
  volatile uint32_t IPR0;
  volatile uint32_t IPR1;
  volatile uint32_t IPR2;
  volatile uint32_t IPR3;
  volatile uint32_t IPR4;
  volatile uint32_t IPR5;
  volatile uint32_t IPR6;
  volatile uint32_t IPR7;
} zl_nvic_t;

#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
#define ZL_USB_SRAM ((zl_usb_fs_t *)0x40006000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t FCR;
  volatile uint32_t SR;
  volatile uint32_t CLR;
  volatile uint32_t RESERVED_10;
  volatile uint32_t RAM_COM0;
  volatile uint32_t RESERVED_18;
  volatile uint32_t RAM_COM1;
  volatile uint32_t RESERVED_20;
  volatile uint32_t RAM_COM2;
  volatile uint32_t RESERVED_28;
  volatile uint32_t RAM_COM3;
  volatile uint32_t RESERVED_30;
  volatile uint32_t RAM_COM4;
  volatile uint32_t RESERVED_38;
  volatile uint32_t RAM_COM5;
  volatile uint32_t RESERVED_40;
  volatile uint32_t RAM_COM6;
  volatile uint32_t RESERVED_48;
  volatile uint32_t RAM_COM7;
} zl_lcd_t;

#define ZL_LCD ((zl_lcd_t *)0x40002400u)
typedef struct {
  volatile uint32_t MPU_TYPER;
  volatile uint32_t MPU_CTRL;
  volatile uint32_t MPU_RNR;
  volatile uint32_t MPU_RBAR;
  volatile uint32_t MPU_RASR;
} zl_mpu_t;

#define ZL_MPU ((zl_mpu_t *)0xE000ED90u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RVR;
  volatile uint32_t CVR;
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
  volatile uint32_t RESERVED_18;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
} zl_scb_t;

#define ZL_SCB ((zl_scb_t *)0xE000ED00u)

#define ZL_RCC_IOPEN_IOPH (1u << 7)
#define ZL_RCC_IOPEN_IOPD (1u << 3)
#define ZL_RCC_IOPEN_IOPC (1u << 2)
#define ZL_RCC_IOPEN_IOPB (1u << 1)
#define ZL_RCC_IOPEN_IOPA (1u << 0)
#define ZL_RCC_IOPEN_IOPE (1u << 4)
#define ZL_RCC_AHBEN_CRYP (1u << 24)
#define ZL_RCC_AHBEN_RNG (1u << 20)
#define ZL_RCC_AHBEN_TOUCH (1u << 16)
#define ZL_RCC_AHBEN_CRC (1u << 12)
#define ZL_RCC_AHBEN_MIF (1u << 8)
#define ZL_RCC_AHBEN_DMA (1u << 0)
#define ZL_RCC_APB2EN_DBG (1u << 22)
#define ZL_RCC_APB2EN_USART1 (1u << 14)
#define ZL_RCC_APB2EN_SPI1 (1u << 12)
#define ZL_RCC_APB2EN_ADC (1u << 9)
#define ZL_RCC_APB2EN_MIFI (1u << 7)
#define ZL_RCC_APB2EN_TIM22 (1u << 5)
#define ZL_RCC_APB2EN_TIM21 (1u << 2)
#define ZL_RCC_APB2EN_SYSCFG (1u << 0)
#define ZL_RCC_APB1EN_LPTIM1 (1u << 31)
#define ZL_RCC_APB1EN_DAC (1u << 29)
#define ZL_RCC_APB1EN_PWR (1u << 28)
#define ZL_RCC_APB1EN_CRS (1u << 27)
#define ZL_RCC_APB1EN_USB (1u << 23)
#define ZL_RCC_APB1EN_I2C2 (1u << 22)
#define ZL_RCC_APB1EN_I2C1 (1u << 21)
#define ZL_RCC_APB1EN_LPUART1 (1u << 18)
#define ZL_RCC_APB1EN_USART2 (1u << 17)
#define ZL_RCC_APB1EN_SPI2 (1u << 14)
#define ZL_RCC_APB1EN_WWDG (1u << 11)
#define ZL_RCC_APB1EN_TIM6 (1u << 4)
#define ZL_RCC_APB1EN_TIM2 (1u << 0)
#define ZL_RCC_APB1EN_TIM3 (1u << 1)
#define ZL_RCC_APB1EN_TIM7 (1u << 5)
#define ZL_RCC_APB1EN_USART4 (1u << 19)
#define ZL_RCC_APB1EN_USART5 (1u << 20)
#define ZL_RCC_APB1EN_I2C3 (1u << 30)
#define ZL_RCC_IOPSMEN_IOPHSM (1u << 7)
#define ZL_RCC_IOPSMEN_IOPDSM (1u << 3)
#define ZL_RCC_IOPSMEN_IOPCSM (1u << 2)
#define ZL_RCC_IOPSMEN_IOPBSM (1u << 1)
#define ZL_RCC_IOPSMEN_IOPASM (1u << 0)
#define ZL_RCC_IOPSMEN_IOPESM (1u << 4)
#define ZL_RCC_AHBSMEN_CRYPSM (1u << 24)
#define ZL_RCC_AHBSMEN_RNGSM (1u << 20)
#define ZL_RCC_AHBSMEN_TOUCHSM (1u << 16)
#define ZL_RCC_AHBSMEN_CRCSM (1u << 12)
#define ZL_RCC_AHBSMEN_SRAMSM (1u << 9)
#define ZL_RCC_AHBSMEN_MIFSM (1u << 8)
#define ZL_RCC_AHBSMEN_DMASM (1u << 0)
#define ZL_RCC_APB2SMEN_DBGSM (1u << 22)
#define ZL_RCC_APB2SMEN_USART1SM (1u << 14)
#define ZL_RCC_APB2SMEN_SPI1SM (1u << 12)
#define ZL_RCC_APB2SMEN_ADCSM (1u << 9)
#define ZL_RCC_APB2SMEN_TIM22SM (1u << 5)
#define ZL_RCC_APB2SMEN_TIM21SM (1u << 2)
#define ZL_RCC_APB2SMEN_SYSCFGSM (1u << 0)
#define ZL_RCC_APB1SMEN_LPTIM1SM (1u << 31)
#define ZL_RCC_APB1SMEN_DACSM (1u << 29)
#define ZL_RCC_APB1SMEN_PWRSM (1u << 28)
#define ZL_RCC_APB1SMEN_CRSSM (1u << 27)
#define ZL_RCC_APB1SMEN_USBSM (1u << 23)
#define ZL_RCC_APB1SMEN_I2C2SM (1u << 22)
#define ZL_RCC_APB1SMEN_I2C1SM (1u << 21)
#define ZL_RCC_APB1SMEN_LPUART1SM (1u << 18)
#define ZL_RCC_APB1SMEN_USART2SM (1u << 17)
#define ZL_RCC_APB1SMEN_SPI2SM (1u << 14)
#define ZL_RCC_APB1SMEN_WWDGSM (1u << 11)
#define ZL_RCC_APB1SMEN_TIM6SM (1u << 4)
#define ZL_RCC_APB1SMEN_TIM2SM (1u << 0)
#define ZL_RCC_APB1SMEN_TIM3SM (1u << 1)
#define ZL_RCC_APB1SMEN_TIM7SM (1u << 5)
#define ZL_RCC_APB1SMEN_USART4SM (1u << 19)
#define ZL_RCC_APB1SMEN_USART5SM (1u << 20)
#define ZL_RCC_APB1SMEN_I2C3SM (1u << 30)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_H 7u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
