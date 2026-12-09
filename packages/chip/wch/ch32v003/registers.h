/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：CH32V00xxx（CPU ，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CTLR;
  volatile uint32_t CSR;
  volatile uint32_t AWUCSR;
  volatile uint32_t AWUAPR;
  volatile uint32_t AWUPSC;
} zl_pwr_t;

#define ZL_PWR ((zl_pwr_t *)0x40007000u)
typedef struct {
  volatile uint32_t CTLR;
  volatile uint32_t CFGR0;
  volatile uint32_t INTR;
  volatile uint32_t APB2PRSTR;
  volatile uint32_t APB1PRSTR;
  volatile uint32_t AHBPCENR;
  volatile uint32_t APB2PCENR;
  volatile uint32_t APB1PCENR;
  volatile uint32_t RESERVED_20;
  volatile uint32_t RSTSCKR;
} zl_rcc_t;

#define ZL_RCC ((zl_rcc_t *)0x40021000u)
typedef struct {
  volatile uint32_t EXTEND_CTR;
  volatile uint32_t EXTEND_KR;
} zl_extend_t;

#define ZL_EXTEND ((zl_extend_t *)0x40023800u)
typedef struct {
  volatile uint32_t CFGLR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t INDR;
  volatile uint32_t OUTDR;
  volatile uint32_t BSHR;
  volatile uint32_t BCR;
  volatile uint32_t LCKR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40010800u)
#define ZL_GPIOC ((zl_gpioa_t *)0x40011000u)
#define ZL_GPIOD ((zl_gpioa_t *)0x40011400u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t PCFR;
  volatile uint32_t EXTICR;
} zl_afio_t;

#define ZL_AFIO ((zl_afio_t *)0x40010000u)
typedef struct {
  volatile uint32_t INTENR;
  volatile uint32_t EVENR;
  volatile uint32_t RTENR;
  volatile uint32_t FTENR;
  volatile uint32_t SWIEVR;
  volatile uint32_t INTFR;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40010400u)
typedef struct {
  volatile uint32_t INTFR;
  volatile uint32_t INTFCR;
  volatile uint32_t CFGR1;
  volatile uint32_t CNTR1;
  volatile uint32_t PADDR1;
  volatile uint32_t MADDR1;
  volatile uint32_t RESERVED_18;
  volatile uint32_t CFGR2;
  volatile uint32_t CNTR2;
  volatile uint32_t PADDR2;
  volatile uint32_t MADDR2;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t CFGR3;
  volatile uint32_t CNTR3;
  volatile uint32_t PADDR3;
  volatile uint32_t MADDR3;
  volatile uint32_t RESERVED_40;
  volatile uint32_t CFGR4;
  volatile uint32_t CNTR4;
  volatile uint32_t PADDR4;
  volatile uint32_t MADDR4;
  volatile uint32_t RESERVED_54;
  volatile uint32_t CFGR5;
  volatile uint32_t CNTR5;
  volatile uint32_t PADDR5;
  volatile uint32_t MADDR5;
  volatile uint32_t RESERVED_68;
  volatile uint32_t CFGR6;
  volatile uint32_t CNTR6;
  volatile uint32_t PADDR6;
  volatile uint32_t MADDR6;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t CFGR7;
  volatile uint32_t CNTR7;
  volatile uint32_t PADDR7;
  volatile uint32_t MADDR7;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
typedef struct {
  volatile uint32_t CTLR;
  volatile uint32_t PSCR;
  volatile uint32_t RLDR;
  volatile uint32_t STATR;
} zl_iwdg_t;

#define ZL_IWDG ((zl_iwdg_t *)0x40003000u)
typedef struct {
  volatile uint32_t CTLR;
  volatile uint32_t CFGR;
  volatile uint32_t STATR;
} zl_wwdg_t;

#define ZL_WWDG ((zl_wwdg_t *)0x40002C00u)
typedef struct {
  volatile uint32_t CTLR1;
  volatile uint32_t CTLR2;
  volatile uint32_t SMCFGR;
  volatile uint32_t DMAINTENR;
  volatile uint32_t INTFR;
  volatile uint32_t SWEVGR;
  union {
    volatile uint32_t CHCTLR1_Output;
    volatile uint32_t CHCTLR1_Input;
  };
  union {
    volatile uint32_t CHCTLR2_Output;
    volatile uint32_t CHCTLR2_Input;
  };
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ATRLR;
  volatile uint32_t RPTCR;
  volatile uint32_t CH1CVR;
  volatile uint32_t CH2CVR;
  volatile uint32_t CH3CVR;
  volatile uint32_t CH4CVR;
  volatile uint32_t BDTR;
  volatile uint32_t DMACFGR;
  volatile uint32_t DMAADR;
} zl_tim1_t;

#define ZL_TIM1 ((zl_tim1_t *)0x40012C00u)
typedef struct {
  volatile uint32_t CTLR1;
  volatile uint32_t CTLR2;
  volatile uint32_t SMCFGR;
  volatile uint32_t DMAINTENR;
  volatile uint32_t INTFR;
  volatile uint32_t SWEVGR;
  union {
    volatile uint32_t CHCTLR1_Output;
    volatile uint32_t CHCTLR1_Input;
  };
  union {
    volatile uint32_t CHCTLR2_Output;
    volatile uint32_t CHCTLR2_Input;
  };
  volatile uint32_t CCER;
  volatile uint32_t CNT;
  volatile uint32_t PSC;
  volatile uint32_t ATRLR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t CH1CVR;
  volatile uint32_t CH2CVR;
  volatile uint32_t CH3CVR;
  volatile uint32_t CH4CVR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t DMACFGR;
  volatile uint32_t DMAADR;
} zl_tim2_t;

#define ZL_TIM2 ((zl_tim2_t *)0x40000000u)
typedef struct {
  volatile uint32_t CTLR1;
  volatile uint32_t CTLR2;
  volatile uint32_t OADDR1;
  volatile uint32_t OADDR2;
  volatile uint32_t DATAR;
  volatile uint32_t STAR1;
  volatile uint32_t STAR2;
  volatile uint32_t CKCFGR;
} zl_i2c1_t;

#define ZL_I2C1 ((zl_i2c1_t *)0x40005400u)
typedef struct {
  volatile uint32_t CTLR1;
  volatile uint32_t CTLR2;
  volatile uint32_t STATR;
  volatile uint32_t DATAR;
  volatile uint32_t CRCR;
  volatile uint32_t RCRCR;
  volatile uint32_t TCRCR;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t HSCR;
} zl_spi1_t;

#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
typedef struct {
  volatile uint32_t STATR;
  volatile uint32_t DATAR;
  volatile uint32_t BRR;
  volatile uint32_t CTLR1;
  volatile uint32_t CTLR2;
  volatile uint32_t CTLR3;
  volatile uint32_t GPR;
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40013800u)
typedef struct {
  volatile uint32_t STATR;
  volatile uint32_t CTLR1;
  volatile uint32_t CTLR2;
  volatile uint32_t SAMPTR1_CHARGE1;
  volatile uint32_t SAMPTR2_CHARGE2;
  volatile uint32_t IOFR1;
  volatile uint32_t IOFR2;
  volatile uint32_t IOFR3;
  volatile uint32_t IOFR4;
  volatile uint32_t WDHTR;
  volatile uint32_t WDLTR;
  volatile uint32_t RSQR1;
  volatile uint32_t RSQR2;
  volatile uint32_t RSQR3;
  volatile uint32_t ISQR;
  volatile uint32_t IDATAR1;
  volatile uint32_t IDATAR2;
  volatile uint32_t IDATAR3;
  volatile uint32_t IDATAR4;
  volatile uint32_t RDATAR;
  volatile uint32_t DLYR;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x40012400u)
typedef struct {
  volatile uint32_t CFGR1;
  volatile uint32_t CFGR2;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0xE000D000u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t UNIID1;
  volatile uint32_t UNIID2;
  volatile uint32_t UNIID3;
} zl_esig_t;

/* ESIG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FLACAP@0x0(16 位)
 */
#define ZL_ESIG ((zl_esig_t *)0x1FFFF7E0u)
typedef struct {
  volatile uint32_t ACTLR;
  volatile uint32_t KEYR;
  volatile uint32_t OBKEYR;
  volatile uint32_t STATR;
  volatile uint32_t CTLR;
  volatile uint32_t ADDR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t OBR;
  volatile uint32_t WPR;
  volatile uint32_t MODEKEYR;
  volatile uint32_t BOOT_MODEKEYP;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40022000u)
typedef struct {
  volatile uint32_t ISR1;
  volatile uint32_t ISR2;
  volatile uint32_t ISR3;
  volatile uint32_t ISR4;
  volatile uint32_t RESERVED_10[4];
  volatile uint32_t IPR1;
  volatile uint32_t IPR2;
  volatile uint32_t IPR3;
  volatile uint32_t IPR4;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t ITHRESDR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t CFGR;
  volatile uint32_t GISR;
  volatile uint32_t VTFIDR;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t VTFADDRR0;
  volatile uint32_t VTFADDRR1;
  volatile uint32_t VTFADDRR2;
  volatile uint32_t VTFADDRR3;
  volatile uint32_t RESERVED_70[36];
  volatile uint32_t IENR1;
  volatile uint32_t IENR2;
  volatile uint32_t IENR3;
  volatile uint32_t IENR4;
  volatile uint32_t RESERVED_110[28];
  volatile uint32_t IRER1;
  volatile uint32_t IRER2;
  volatile uint32_t IRER3;
  volatile uint32_t IRER4;
  volatile uint32_t RESERVED_190[28];
  volatile uint32_t IPSR1;
  volatile uint32_t IPSR2;
  volatile uint32_t IPSR3;
  volatile uint32_t IPSR4;
  volatile uint32_t RESERVED_210[28];
  volatile uint32_t IPRR1;
  volatile uint32_t IPRR2;
  volatile uint32_t IPRR3;
  volatile uint32_t IPRR4;
  volatile uint32_t RESERVED_290[28];
  volatile uint32_t IACTR1;
  volatile uint32_t IACTR2;
  volatile uint32_t IACTR3;
  volatile uint32_t IACTR4;
  volatile uint32_t RESERVED_310[640];
  volatile uint32_t SCTLR;
  volatile uint32_t RESERVED_D14[187];
  volatile uint32_t STK_CTLR;
  volatile uint32_t STK_SR;
  volatile uint32_t STK_CNTL;
  volatile uint32_t RESERVED_100C;
  volatile uint32_t STK_CMPLR;
} zl_pfic_t;

/* PFIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IPRIOR0@0x400(8 位)、IPRIOR1@0x401(8 位)、IPRIOR2@0x402(8 位)、IPRIOR3@0x403(8 位)、IPRIOR4@0x404(8 位)、IPRIOR5@0x405(8 位)、IPRIOR6@0x406(8 位)、IPRIOR7@0x407(8 位)、IPRIOR8@0x408(8 位)、IPRIOR9@0x409(8 位)、IPRIOR10@0x40A(8 位)、IPRIOR11@0x40B(8 位)、IPRIOR12@0x40C(8 位)、IPRIOR13@0x40D(8 位)、IPRIOR14@0x40E(8 位)、IPRIOR15@0x40F(8 位)、IPRIOR16@0x410(8 位)、IPRIOR17@0x411(8 位)、IPRIOR18@0x412(8 位)、IPRIOR19@0x413(8 位)、IPRIOR20@0x414(8 位)、IPRIOR21@0x415(8 位)、IPRIOR22@0x416(8 位)、IPRIOR23@0x417(8 位)、IPRIOR24@0x418(8 位)、IPRIOR25@0x419(8 位)、IPRIOR26@0x41A(8 位)、IPRIOR27@0x41B(8 位)、IPRIOR28@0x41C(8 位)、IPRIOR29@0x41D(8 位)、IPRIOR30@0x41E(8 位)、IPRIOR31@0x41F(8 位)、IPRIOR32@0x420(8 位)、IPRIOR33@0x421(8 位)、IPRIOR34@0x422(8 位)、IPRIOR35@0x423(8 位)、IPRIOR36@0x424(8 位)、IPRIOR37@0x425(8 位)、IPRIOR38@0x426(8 位)、IPRIOR39@0x427(8 位)、IPRIOR40@0x428(8 位)、IPRIOR41@0x429(8 位)、IPRIOR42@0x42A(8 位)、IPRIOR43@0x42B(8 位)、IPRIOR44@0x42C(8 位)、IPRIOR45@0x42D(8 位)、IPRIOR46@0x42E(8 位)、IPRIOR47@0x42F(8 位)、IPRIOR48@0x430(8 位)、IPRIOR49@0x431(8 位)、IPRIOR50@0x432(8 位)、IPRIOR51@0x433(8 位)、IPRIOR52@0x434(8 位)、IPRIOR53@0x435(8 位)、IPRIOR54@0x436(8 位)、IPRIOR55@0x437(8 位)、IPRIOR56@0x438(8 位)、IPRIOR57@0x439(8 位)、IPRIOR58@0x43A(8 位)、IPRIOR59@0x43B(8 位)、IPRIOR60@0x43C(8 位)、IPRIOR61@0x43D(8 位)、IPRIOR62@0x43E(8 位)、IPRIOR63@0x43F(8 位)
 */
#define ZL_PFIC ((zl_pfic_t *)0xE000E000u)

#define ZL_RCC_AHBPCEN_DMA1 (1u << 0)
#define ZL_RCC_AHBPCEN_SRAM (1u << 2)
#define ZL_RCC_APB2PCEN_AFIO (1u << 0)
#define ZL_RCC_APB2PCEN_IOPA (1u << 2)
#define ZL_RCC_APB2PCEN_IOPC (1u << 4)
#define ZL_RCC_APB2PCEN_IOPD (1u << 5)
#define ZL_RCC_APB2PCEN_ADC1 (1u << 9)
#define ZL_RCC_APB2PCEN_TIM1 (1u << 11)
#define ZL_RCC_APB2PCEN_SPI1 (1u << 12)
#define ZL_RCC_APB2PCEN_USART1 (1u << 14)
#define ZL_RCC_APB1PCEN_TIM2 (1u << 0)
#define ZL_RCC_APB1PCEN_WWDG (1u << 11)
#define ZL_RCC_APB1PCEN_I2C1 (1u << 21)
#define ZL_RCC_APB1PCEN_PWR (1u << 28)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
