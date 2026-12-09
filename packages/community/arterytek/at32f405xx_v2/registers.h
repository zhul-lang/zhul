/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：AT32F405xx_v2（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CTRLSTS;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t LDOOV;
} zl_pwc_t;

#define ZL_PWC ((zl_pwc_t *)0x40007000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t PLLCFG;
  volatile uint32_t CFG;
  volatile uint32_t CLKINT;
  volatile uint32_t AHBRST1;
  volatile uint32_t AHBRST2;
  volatile uint32_t AHBRST3;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t APB1RST;
  volatile uint32_t APB2RST;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t AHBEN1;
  volatile uint32_t AHBEN2;
  volatile uint32_t AHBEN3;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t APB1EN;
  volatile uint32_t APB2EN;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t AHBLPEN1;
  volatile uint32_t AHBLPEN2;
  volatile uint32_t AHBLPEN3;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t APB1LPEN;
  volatile uint32_t APB2LPEN;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t BPDC;
  volatile uint32_t CTRLSTS;
  volatile uint32_t OTGHS;
  volatile uint32_t RESERVED_7C[9];
  volatile uint32_t MISC1;
  volatile uint32_t MISC2;
} zl_crm_t;

#define ZL_CRM ((zl_crm_t *)0x40023800u)
typedef struct {
  volatile uint32_t CFGR;
  volatile uint32_t OMODE;
  volatile uint32_t ODRVR;
  volatile uint32_t PULL;
  volatile uint32_t IDT;
  volatile uint32_t ODT;
  volatile uint32_t SCR;
  volatile uint32_t WPR;
  volatile uint32_t MUXL;
  volatile uint32_t MUXH;
  volatile uint32_t CLR;
  volatile uint32_t TOGR;
  volatile uint32_t RESERVED_30[3];
  volatile uint32_t HDRV;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40020000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x40020400u)
#define ZL_GPIOC ((zl_gpioa_t *)0x40020800u)
#define ZL_GPIOD ((zl_gpioa_t *)0x40020C00u)
#define ZL_GPIOF ((zl_gpioa_t *)0x40021400u)
typedef struct {
  volatile uint32_t INTEN;
  volatile uint32_t EVTEN;
  volatile uint32_t POLCFG1;
  volatile uint32_t POLCFG2;
  volatile uint32_t SWTRG;
  volatile uint32_t INTSTS;
} zl_exint_t;

#define ZL_EXINT ((zl_exint_t *)0x40013C00u)
typedef struct {
  volatile uint32_t STS;
  volatile uint32_t CLR;
  volatile uint32_t C1CTRL;
  volatile uint32_t C1DTCNT;
  volatile uint32_t C1PADDR;
  volatile uint32_t C1MADDR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t C2CTRL;
  volatile uint32_t C2DTCNT;
  volatile uint32_t C2PADDR;
  volatile uint32_t C2MADDR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t C3CTRL;
  volatile uint32_t C3DTCNT;
  volatile uint32_t C3PADDR;
  volatile uint32_t C3MADDR;
  volatile uint32_t RESERVED_40;
  volatile uint32_t C4CTRL;
  volatile uint32_t C4DTCNT;
  volatile uint32_t C4PADDR;
  volatile uint32_t C4MADDR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t C5CTRL;
  volatile uint32_t C5DTCNT;
  volatile uint32_t C5PADDR;
  volatile uint32_t C5MADDR;
  volatile uint32_t RESERVED_68;
  volatile uint32_t C6CTRL;
  volatile uint32_t C6DTCNT;
  volatile uint32_t C6PADDR;
  volatile uint32_t C6MADDR;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t C7CTRL;
  volatile uint32_t C7DTCNT;
  volatile uint32_t C7PADDR;
  volatile uint32_t C7MADDR;
  volatile uint32_t RESERVED_90[28];
  volatile uint32_t DMA_MUXSEL;
  volatile uint32_t MUXC1CTRL;
  volatile uint32_t MUXC2CTRL;
  volatile uint32_t MUXC3CTRL;
  volatile uint32_t MUXC4CTRL;
  volatile uint32_t MUXC5CTRL;
  volatile uint32_t MUXC6CTRL;
  volatile uint32_t MUXC7CTRL;
  volatile uint32_t MUXG1CTRL;
  volatile uint32_t MUXG2CTRL;
  volatile uint32_t MUXG3CTRL;
  volatile uint32_t MUXG4CTRL;
  volatile uint32_t MUXSYNCSTS;
  volatile uint32_t MUXSYNCCLR;
  volatile uint32_t MUXGSTS;
  volatile uint32_t MUXGCLR;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40026000u)
#define ZL_DMA2 ((zl_dma1_t *)0x40026400u)
typedef struct {
  volatile uint32_t PWRCTRL;
  volatile uint32_t CLKCTRL;
  volatile uint32_t ARGU;
  volatile uint32_t CMDCTRL;
  volatile uint32_t RSPCMD;
  volatile uint32_t RSP1;
  volatile uint32_t RSP2;
  volatile uint32_t RSP3;
  volatile uint32_t RSP4;
  volatile uint32_t DTTMR;
  volatile uint32_t DTLEN;
  volatile uint32_t DTCTRL;
  volatile uint32_t DTCNT;
  volatile uint32_t STS;
  volatile uint32_t INTCLR;
  volatile uint32_t INTEN;
  volatile uint32_t RESERVED_40[2];
  volatile uint32_t BUFCNT;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t BUF;
} zl_sdio1_t;

#define ZL_SDIO1 ((zl_sdio1_t *)0x4002C400u)
#define ZL_SDIO2 ((zl_sdio1_t *)0x50061000u)
typedef struct {
  volatile uint32_t TIME;
  volatile uint32_t DATE;
  volatile uint32_t CTRL;
  volatile uint32_t STS;
  volatile uint32_t DIV;
  volatile uint32_t WAT;
  volatile uint32_t CCAL;
  volatile uint32_t ALA;
  volatile uint32_t ALB;
  volatile uint32_t WP;
  volatile uint32_t SBS;
  volatile uint32_t TADJ;
  volatile uint32_t TSTM;
  volatile uint32_t TSDT;
  volatile uint32_t TSSBS;
  volatile uint32_t SCAL;
  volatile uint32_t TAMP;
  volatile uint32_t ALASBS;
  volatile uint32_t ALBSBS;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t BPR1DT;
  volatile uint32_t BPR2DT;
  volatile uint32_t BPR3DT;
  volatile uint32_t BPR4DT;
  volatile uint32_t BPR5DT;
  volatile uint32_t BPR6DT;
  volatile uint32_t BPR7DT;
  volatile uint32_t BPR8DT;
  volatile uint32_t BPR9DT;
  volatile uint32_t BPR10DT;
  volatile uint32_t BPR11DT;
  volatile uint32_t BPR12DT;
  volatile uint32_t BPR13DT;
  volatile uint32_t BPR14DT;
  volatile uint32_t BPR15DT;
  volatile uint32_t BPR16DT;
  volatile uint32_t BPR17DT;
  volatile uint32_t BPR18DT;
  volatile uint32_t BPR19DT;
  volatile uint32_t BPR20DT;
} zl_ertc_t;

#define ZL_ERTC ((zl_ertc_t *)0x40002800u)
typedef struct {
  volatile uint32_t CMD;
  volatile uint32_t DIV;
  volatile uint32_t RLD;
  volatile uint32_t STS;
  volatile uint32_t WIN;
} zl_wdt_t;

#define ZL_WDT ((zl_wdt_t *)0x40003000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CFG;
  volatile uint32_t STS;
} zl_wwdt_t;

#define ZL_WWDT ((zl_wwdt_t *)0x40002C00u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t STCTRL;
  volatile uint32_t IDEN;
  volatile uint32_t ISTS;
  volatile uint32_t SWEVT;
  union {
    volatile uint32_t CM1_OUTPUT;
    volatile uint32_t CM1_INPUT;
  };
  union {
    volatile uint32_t CM2_OUTPUT;
    volatile uint32_t CM2_INPUT;
  };
  volatile uint32_t CCTRL;
  volatile uint32_t CVAL;
  volatile uint32_t DIV;
  volatile uint32_t PR;
  volatile uint32_t RPR;
  volatile uint32_t C1DT;
  volatile uint32_t C2DT;
  volatile uint32_t C3DT;
  volatile uint32_t C4DT;
  volatile uint32_t BRK;
  volatile uint32_t DMACTRL;
  volatile uint32_t DMADT;
  volatile uint32_t RESERVED_50[8];
  volatile uint32_t CM3_OUTPUT;
  volatile uint32_t C5DT;
} zl_tmr1_t;

#define ZL_TMR1 ((zl_tmr1_t *)0x40010000u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t STCTRL;
  volatile uint32_t IDEN;
  volatile uint32_t ISTS;
  volatile uint32_t SWEVT;
  union {
    volatile uint32_t CM1_OUTPUT;
    volatile uint32_t CM1_INPUT;
  };
  union {
    volatile uint32_t CM2_OUTPUT;
    volatile uint32_t CM2_INPUT;
  };
  volatile uint32_t CCTRL;
  volatile uint32_t CVAL;
  volatile uint32_t DIV;
  volatile uint32_t PR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t C1DT;
  volatile uint32_t C2DT;
  volatile uint32_t C3DT;
  volatile uint32_t C4DT;
  volatile uint32_t RESERVED_44;
  volatile uint32_t DMACTRL;
  volatile uint32_t DMADT;
  volatile uint32_t RMP;
} zl_tmr2_t;

#define ZL_TMR2 ((zl_tmr2_t *)0x40000000u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t STCTRL;
  volatile uint32_t IDEN;
  volatile uint32_t ISTS;
  volatile uint32_t SWEVT;
  union {
    volatile uint32_t CM1_OUTPUT;
    volatile uint32_t CM1_INPUT;
  };
  union {
    volatile uint32_t CM2_OUTPUT;
    volatile uint32_t CM2_INPUT;
  };
  volatile uint32_t CCTRL;
  volatile uint32_t CVAL;
  volatile uint32_t DIV;
  volatile uint32_t PR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t C1DT;
  volatile uint32_t C2DT;
  volatile uint32_t C3DT;
  volatile uint32_t C4DT;
  volatile uint32_t RESERVED_44;
  volatile uint32_t DMACTRL;
  volatile uint32_t DMADT;
} zl_tmr3_t;

#define ZL_TMR3 ((zl_tmr3_t *)0x40000400u)
#define ZL_TMR4 ((zl_tmr3_t *)0x40000800u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t STCTRL;
  volatile uint32_t IDEN;
  volatile uint32_t ISTS;
  volatile uint32_t SWEVT;
  union {
    volatile uint32_t CM1_OUTPUT;
    volatile uint32_t CM1_INPUT;
  };
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CCTRL;
  volatile uint32_t CVAL;
  volatile uint32_t DIV;
  volatile uint32_t PR;
  volatile uint32_t RPR;
  volatile uint32_t C1DT;
  volatile uint32_t C2DT;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t BRK;
  volatile uint32_t DMACTRL;
  volatile uint32_t DMADT;
} zl_tmr9_t;

#define ZL_TMR9 ((zl_tmr9_t *)0x40014000u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t RESERVED_8;
  volatile uint32_t IDEN;
  volatile uint32_t ISTS;
  volatile uint32_t SWEVT;
  union {
    volatile uint32_t CM1_OUTPUT;
    volatile uint32_t CM1_INPUT;
  };
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CCTRL;
  volatile uint32_t CVAL;
  volatile uint32_t DIV;
  volatile uint32_t PR;
  volatile uint32_t RPR;
  volatile uint32_t C1DT;
  volatile uint32_t RESERVED_38[3];
  volatile uint32_t BRK;
  volatile uint32_t DMACTRL;
  volatile uint32_t DMADT;
} zl_tmr10_t;

#define ZL_TMR10 ((zl_tmr10_t *)0x40014400u)
#define ZL_TMR11 ((zl_tmr10_t *)0x40014800u)
#define ZL_TMR13 ((zl_tmr10_t *)0x40001C00u)
#define ZL_TMR14 ((zl_tmr10_t *)0x40002000u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t RESERVED_8;
  volatile uint32_t IDEN;
  volatile uint32_t ISTS;
  volatile uint32_t SWEVT;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t CVAL;
  volatile uint32_t DIV;
  volatile uint32_t PR;
} zl_tmr6_t;

#define ZL_TMR6 ((zl_tmr6_t *)0x40001000u)
#define ZL_TMR7 ((zl_tmr6_t *)0x40001400u)
typedef struct {
  volatile uint32_t STS;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t C1;
  volatile uint32_t C2;
  volatile uint32_t C3;
} zl_acc_t;

#define ZL_ACC ((zl_acc_t *)0x40017400u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t OADDR1;
  volatile uint32_t OADDR2;
  volatile uint32_t CLKCTRL;
  volatile uint32_t TIMEOUT;
  volatile uint32_t STS;
  volatile uint32_t CLR;
  volatile uint32_t PEC;
  volatile uint32_t RXDT;
  volatile uint32_t TXDT;
} zl_i2c1_t;

#define ZL_I2C1 ((zl_i2c1_t *)0x40005400u)
#define ZL_I2C2 ((zl_i2c1_t *)0x40005800u)
#define ZL_I2C3 ((zl_i2c1_t *)0x40005C00u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t STS;
  volatile uint32_t DT;
  volatile uint32_t CPOLY;
  volatile uint32_t RCRC;
  volatile uint32_t TCRC;
  volatile uint32_t I2SCTRL;
  volatile uint32_t I2SCLK;
} zl_spi1_t;

#define ZL_SPI1 ((zl_spi1_t *)0x40013000u)
#define ZL_SPI2 ((zl_spi1_t *)0x40003800u)
#define ZL_SPI3 ((zl_spi1_t *)0x40003C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CTRL2;
  volatile uint32_t STS;
  volatile uint32_t DT;
  volatile uint32_t RESERVED_10[3];
  volatile uint32_t I2SCTRL;
  volatile uint32_t I2SCLK;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t MISC1;
} zl_i2sf5_t;

#define ZL_I2SF5 ((zl_i2sf5_t *)0x40015000u)
typedef struct {
  volatile uint32_t STS;
  volatile uint32_t DT;
  volatile uint32_t BAUDR;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t CTRL3;
  volatile uint32_t GDIV;
  volatile uint32_t RTOV;
  volatile uint32_t IFC;
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40011000u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
#define ZL_USART3 ((zl_usart1_t *)0x40004800u)
#define ZL_USART4 ((zl_usart1_t *)0x40004C00u)
#define ZL_USART5 ((zl_usart1_t *)0x40005000u)
#define ZL_USART6 ((zl_usart1_t *)0x40011400u)
#define ZL_UART7 ((zl_usart1_t *)0x40007800u)
#define ZL_UART8 ((zl_usart1_t *)0x40007C00u)
typedef struct {
  volatile uint32_t STS;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t SPT1;
  volatile uint32_t SPT2;
  volatile uint32_t PCDTO1;
  volatile uint32_t PCDTO2;
  volatile uint32_t PCDTO3;
  volatile uint32_t PCDTO4;
  volatile uint32_t VMHB;
  volatile uint32_t VMLB;
  volatile uint32_t OSQ1;
  volatile uint32_t OSQ2;
  volatile uint32_t OSQ3;
  volatile uint32_t PSQ;
  volatile uint32_t PDT1;
  volatile uint32_t PDT2;
  volatile uint32_t PDT3;
  volatile uint32_t PDT4;
  volatile uint32_t ODT;
  volatile uint32_t RESERVED_50[12];
  volatile uint32_t OVSP;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x40012000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CCTRL;
} zl_adccom_t;

#define ZL_ADCCOM ((zl_adccom_t *)0x40012300u)
typedef struct {
  volatile uint32_t MCTRL;
  volatile uint32_t MSTS;
  volatile uint32_t TSTS;
  volatile uint32_t RF0;
  volatile uint32_t RF1;
  volatile uint32_t INTEN;
  volatile uint32_t ESTS;
  volatile uint32_t BTMG;
  volatile uint32_t RESERVED_20[88];
  volatile uint32_t TMI0;
  volatile uint32_t TMC0;
  volatile uint32_t TMDTL0;
  volatile uint32_t TMDTH0;
  volatile uint32_t TMI1;
  volatile uint32_t TMC1;
  volatile uint32_t TMDTL1;
  volatile uint32_t TMDTH1;
  volatile uint32_t TMI2;
  volatile uint32_t TMC2;
  volatile uint32_t TMDTL2;
  volatile uint32_t TMDTH2;
  volatile uint32_t RFI0;
  volatile uint32_t RFC0;
  volatile uint32_t RFDTL0;
  volatile uint32_t RFDTH0;
  volatile uint32_t RFI1;
  volatile uint32_t RFC1;
  volatile uint32_t RFDTL1;
  volatile uint32_t RFDTH1;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t FCTRL;
  volatile uint32_t FMCFG;
  volatile uint32_t RESERVED_208;
  volatile uint32_t FBWCFG;
  volatile uint32_t RESERVED_210;
  volatile uint32_t FRF;
  volatile uint32_t RESERVED_218;
  volatile uint32_t FACFG;
  volatile uint32_t RESERVED_220[8];
  volatile uint32_t F0FB1;
  volatile uint32_t F0FB2;
  volatile uint32_t F1FB1;
  volatile uint32_t F1FB2;
  volatile uint32_t F2FB1;
  volatile uint32_t F2FB2;
  volatile uint32_t F3FB1;
  volatile uint32_t F3FB2;
  volatile uint32_t F4FB1;
  volatile uint32_t F4FB2;
  volatile uint32_t F5FB1;
  volatile uint32_t F5FB2;
  volatile uint32_t F6FB1;
  volatile uint32_t F6FB2;
  volatile uint32_t F7FB1;
  volatile uint32_t F7FB2;
  volatile uint32_t F8FB1;
  volatile uint32_t F8FB2;
  volatile uint32_t F9FB1;
  volatile uint32_t F9FB2;
  volatile uint32_t F10FB1;
  volatile uint32_t F10FB2;
  volatile uint32_t F11FB1;
  volatile uint32_t F11FB2;
  volatile uint32_t F12FB1;
  volatile uint32_t F12FB2;
  volatile uint32_t F13FB1;
  volatile uint32_t F13FB2;
} zl_can1_t;

#define ZL_CAN1 ((zl_can1_t *)0x40006400u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CTRL;
  volatile uint32_t APB1_PAUSE;
  volatile uint32_t APB2_PAUSE;
} zl_debug_t;

#define ZL_DEBUG ((zl_debug_t *)0xE0042000u)
typedef struct {
  volatile uint32_t DT;
  volatile uint32_t CDT;
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_C;
  volatile uint32_t IDT;
  volatile uint32_t POLY;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
typedef struct {
  volatile uint32_t PSR;
  volatile uint32_t UNLOCK;
  volatile uint32_t USD_UNLOCK;
  volatile uint32_t STS;
  volatile uint32_t CTRL;
  volatile uint32_t ADDR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t USD;
  volatile uint32_t EPPS;
  volatile uint32_t RESERVED_24[20];
  volatile uint32_t SLIB_STS0;
  volatile uint32_t SLIB_STS1;
  volatile uint32_t SLIB_PWD_CLR;
  volatile uint32_t SLIB_MISC_STS;
  volatile uint32_t CRC_ADDR;
  volatile uint32_t CRC_CTRL;
  volatile uint32_t CRC_CHKR;
  volatile uint32_t RESERVED_90[52];
  volatile uint32_t SLIB_SET_PWD;
  volatile uint32_t SLIB_SET_RANGE;
  volatile uint32_t EM_SLIB_SET;
  volatile uint32_t BTM_MODE_SET;
  volatile uint32_t SLIB_UNLOCK;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40023C00u)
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
  volatile uint32_t CTRL;
  volatile uint32_t STS;
  volatile uint32_t ESTS;
  volatile uint32_t IENA;
  volatile uint32_t ISTS;
  volatile uint32_t ICLR;
  volatile uint32_t SCR;
  volatile uint32_t SUR;
  volatile uint32_t CWST;
  volatile uint32_t CWSZ;
  volatile uint32_t DT;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t ACTRL;
  volatile uint32_t RESERVED_44;
  volatile uint32_t HSCF;
  volatile uint32_t VSCF;
  volatile uint32_t FRF;
  volatile uint32_t BTH;
} zl_dvp_t;

#define ZL_DVP ((zl_dvp_t *)0x50050000u)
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
  volatile uint32_t RESERVED_20;
  volatile uint32_t GRXFSIZ;
  union {
    volatile uint32_t DIEPTXF0;
    volatile uint32_t GNPTXFSIZ;
  };
  volatile uint32_t GNPTXSTS;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t GCCFG;
  volatile uint32_t GUID;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t HPTXFSIZ;
  volatile uint32_t DIEPTXF1;
  volatile uint32_t DIEPTXF2;
  volatile uint32_t DIEPTXF3;
  volatile uint32_t DIEPTXF4;
  volatile uint32_t DIEPTXF5;
  volatile uint32_t DIEPTXF6;
  volatile uint32_t DIEPTXF7;
} zl_usb_otgfs_global_t;

#define ZL_USB_OTGFS_GLOBAL ((zl_usb_otgfs_global_t *)0x50000000u)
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
  volatile uint32_t HCCHAR0;
  volatile uint32_t RESERVED_104;
  volatile uint32_t HCINT0;
  volatile uint32_t HCINTMSK0;
  volatile uint32_t HCTSIZ0;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t HCCHAR1;
  volatile uint32_t RESERVED_124;
  volatile uint32_t HCINT1;
  volatile uint32_t HCINTMSK1;
  volatile uint32_t HCTSIZ1;
  volatile uint32_t RESERVED_134[3];
  volatile uint32_t HCCHAR2;
  volatile uint32_t RESERVED_144;
  volatile uint32_t HCINT2;
  volatile uint32_t HCINTMSK2;
  volatile uint32_t HCTSIZ2;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t HCCHAR3;
  volatile uint32_t RESERVED_164;
  volatile uint32_t HCINT3;
  volatile uint32_t HCINTMSK3;
  volatile uint32_t HCTSIZ3;
  volatile uint32_t RESERVED_174[3];
  volatile uint32_t HCCHAR4;
  volatile uint32_t RESERVED_184;
  volatile uint32_t HCINT4;
  volatile uint32_t HCINTMSK4;
  volatile uint32_t HCTSIZ4;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t HCCHAR5;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t HCINT5;
  volatile uint32_t HCINTMSK5;
  volatile uint32_t HCTSIZ5;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t HCCHAR6;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t HCINT6;
  volatile uint32_t HCINTMSK6;
  volatile uint32_t HCTSIZ6;
  volatile uint32_t RESERVED_1D4[3];
  volatile uint32_t HCCHAR7;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t HCINT7;
  volatile uint32_t HCINTMSK7;
  volatile uint32_t HCTSIZ7;
  volatile uint32_t RESERVED_1F4[3];
  volatile uint32_t HCCHAR8;
  volatile uint32_t RESERVED_204;
  volatile uint32_t HCINT8;
  volatile uint32_t HCINTMSK8;
  volatile uint32_t HCTSIZ8;
  volatile uint32_t RESERVED_214[3];
  volatile uint32_t HCCHAR9;
  volatile uint32_t RESERVED_224;
  volatile uint32_t HCINT9;
  volatile uint32_t HCINTMSK9;
  volatile uint32_t HCTSIZ9;
  volatile uint32_t RESERVED_234[3];
  volatile uint32_t HCCHAR10;
  volatile uint32_t RESERVED_244;
  volatile uint32_t HCINT10;
  volatile uint32_t HCINTMSK10;
  volatile uint32_t HCTSIZ10;
  volatile uint32_t RESERVED_254[3];
  volatile uint32_t HCCHAR11;
  volatile uint32_t RESERVED_264;
  volatile uint32_t HCINT11;
  volatile uint32_t HCINTMSK11;
  volatile uint32_t HCTSIZ11;
  volatile uint32_t RESERVED_274[3];
  volatile uint32_t HCCHAR12;
  volatile uint32_t RESERVED_284;
  volatile uint32_t HCINT12;
  volatile uint32_t HCINTMSK12;
  volatile uint32_t HCTSIZ12;
  volatile uint32_t RESERVED_294[3];
  volatile uint32_t HCCHAR13;
  volatile uint32_t RESERVED_2A4;
  volatile uint32_t HCINT13;
  volatile uint32_t HCINTMSK13;
  volatile uint32_t HCTSIZ13;
  volatile uint32_t RESERVED_2B4[3];
  volatile uint32_t HCCHAR14;
  volatile uint32_t RESERVED_2C4;
  volatile uint32_t HCINT14;
  volatile uint32_t HCINTMSK14;
  volatile uint32_t HCTSIZ14;
  volatile uint32_t RESERVED_2D4[3];
  volatile uint32_t HCCHAR15;
  volatile uint32_t RESERVED_2E4;
  volatile uint32_t HCINT15;
  volatile uint32_t HCINTMSK15;
  volatile uint32_t HCTSIZ15;
} zl_usb_otg1_host_t;

#define ZL_USB_OTG1_HOST ((zl_usb_otg1_host_t *)0x50000400u)
typedef struct {
  volatile uint32_t DCFG;
  volatile uint32_t DCTL;
  volatile uint32_t DSTS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DIEPMSK;
  volatile uint32_t DOEPMSK;
  volatile uint32_t DAINT;
  volatile uint32_t DAINTMSK;
  volatile uint32_t RESERVED_20[5];
  volatile uint32_t DIEPEMPMSK;
  volatile uint32_t RESERVED_38[50];
  volatile uint32_t DIEPCTL0;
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
  volatile uint32_t RESERVED_17C;
  volatile uint32_t DIEPCTL4;
  volatile uint32_t RESERVED_184;
  volatile uint32_t DIEPINT4;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t DIEPTSIZ4;
  volatile uint32_t RESERVED_194;
  volatile uint32_t DTXFSTS4;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t DIEPCTL5;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t DIEPINT5;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t DIEPTSIZ5;
  volatile uint32_t RESERVED_1B4;
  volatile uint32_t DTXFSTS5;
  volatile uint32_t RESERVED_1BC;
  volatile uint32_t DIEPCTL6;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t DIEPINT6;
  volatile uint32_t RESERVED_1CC;
  volatile uint32_t DIEPTSIZ6;
  volatile uint32_t RESERVED_1D4;
  volatile uint32_t DTXFSTS6;
  volatile uint32_t RESERVED_1DC;
  volatile uint32_t DIEPCTL7;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t DIEPINT7;
  volatile uint32_t RESERVED_1EC;
  volatile uint32_t DIEPTSIZ7;
  volatile uint32_t RESERVED_1F4;
  volatile uint32_t DTXFSTS7;
  volatile uint32_t RESERVED_1FC[65];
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
  volatile uint32_t RESERVED_374[3];
  volatile uint32_t DOEPCTL4;
  volatile uint32_t RESERVED_384;
  volatile uint32_t DOEPINT4;
  volatile uint32_t RESERVED_38C;
  volatile uint32_t DOEPTSIZ4;
  volatile uint32_t RESERVED_394[3];
  volatile uint32_t DOEPCTL5;
  volatile uint32_t RESERVED_3A4;
  volatile uint32_t DOEPINT5;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t DOEPTSIZ5;
  volatile uint32_t RESERVED_3B4[3];
  volatile uint32_t DOEPCTL6;
  volatile uint32_t RESERVED_3C4;
  volatile uint32_t DOEPINT6;
  volatile uint32_t RESERVED_3CC;
  volatile uint32_t DOEPTSIZ6;
  volatile uint32_t RESERVED_3D4[3];
  volatile uint32_t DOEPCTL7;
  volatile uint32_t RESERVED_3E4;
  volatile uint32_t DOEPINT7;
  volatile uint32_t RESERVED_3EC;
  volatile uint32_t DOEPTSIZ7;
} zl_usb_otg1_device_t;

#define ZL_USB_OTG1_DEVICE ((zl_usb_otg1_device_t *)0x50000800u)
typedef struct {
  volatile uint32_t PCGCCTL;
} zl_usb_otg1_pwrclk_t;

#define ZL_USB_OTG1_PWRCLK ((zl_usb_otg1_pwrclk_t *)0x50000E00u)
#define ZL_USB_OTGHS_GLOBAL ((zl_usb_otgfs_global_t *)0x40040000u)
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
  volatile uint32_t HCCHAR0;
  volatile uint32_t HCSPLT0;
  volatile uint32_t HCINT0;
  volatile uint32_t HCINTMSK0;
  volatile uint32_t HCTSIZ0;
  volatile uint32_t HCDMA0;
  volatile uint32_t RESERVED_118[2];
  volatile uint32_t HCCHAR1;
  volatile uint32_t HCSPLT1;
  volatile uint32_t HCINT1;
  volatile uint32_t HCINTMSK1;
  volatile uint32_t HCTSIZ1;
  volatile uint32_t HCDMA1;
  volatile uint32_t RESERVED_138[2];
  volatile uint32_t HCCHAR2;
  volatile uint32_t HCSPLT2;
  volatile uint32_t HCINT2;
  volatile uint32_t HCINTMSK2;
  volatile uint32_t HCTSIZ2;
  volatile uint32_t HCDMA2;
  volatile uint32_t RESERVED_158[2];
  volatile uint32_t HCCHAR3;
  volatile uint32_t HCSPLT3;
  volatile uint32_t HCINT3;
  volatile uint32_t HCINTMSK3;
  volatile uint32_t HCTSIZ3;
  volatile uint32_t HCDMA3;
  volatile uint32_t RESERVED_178[2];
  volatile uint32_t HCCHAR4;
  volatile uint32_t HCSPLT4;
  volatile uint32_t HCINT4;
  volatile uint32_t HCINTMSK4;
  volatile uint32_t HCTSIZ4;
  volatile uint32_t HCDMA4;
  volatile uint32_t RESERVED_198[2];
  volatile uint32_t HCCHAR5;
  volatile uint32_t HCSPLT5;
  volatile uint32_t HCINT5;
  volatile uint32_t HCINTMSK5;
  volatile uint32_t HCTSIZ5;
  volatile uint32_t HCDMA5;
  volatile uint32_t RESERVED_1B8[2];
  volatile uint32_t HCCHAR6;
  volatile uint32_t HCSPLT6;
  volatile uint32_t HCINT6;
  volatile uint32_t HCINTMSK6;
  volatile uint32_t HCTSIZ6;
  volatile uint32_t HCDMA6;
  volatile uint32_t RESERVED_1D8[2];
  volatile uint32_t HCCHAR7;
  volatile uint32_t HCSPLT7;
  volatile uint32_t HCINT7;
  volatile uint32_t HCINTMSK7;
  volatile uint32_t HCTSIZ7;
  volatile uint32_t HCDMA7;
  volatile uint32_t RESERVED_1F8[2];
  volatile uint32_t HCCHAR8;
  volatile uint32_t HCSPLT8;
  volatile uint32_t HCINT8;
  volatile uint32_t HCINTMSK8;
  volatile uint32_t HCTSIZ8;
  volatile uint32_t HCDMA8;
  volatile uint32_t RESERVED_218[2];
  volatile uint32_t HCCHAR9;
  volatile uint32_t HCSPLT9;
  volatile uint32_t HCINT9;
  volatile uint32_t HCINTMSK9;
  volatile uint32_t HCTSIZ9;
  volatile uint32_t HCDMA9;
  volatile uint32_t RESERVED_238[2];
  volatile uint32_t HCCHAR10;
  volatile uint32_t HCSPLT10;
  volatile uint32_t HCINT10;
  volatile uint32_t HCINTMSK10;
  volatile uint32_t HCTSIZ10;
  volatile uint32_t HCDMA10;
  volatile uint32_t RESERVED_258[2];
  volatile uint32_t HCCHAR11;
  volatile uint32_t HCSPLT11;
  volatile uint32_t HCINT11;
  volatile uint32_t HCINTMSK11;
  volatile uint32_t HCTSIZ11;
  volatile uint32_t HCDMA11;
  volatile uint32_t RESERVED_278[2];
  volatile uint32_t HCCHAR12;
  volatile uint32_t HCSPLT12;
  volatile uint32_t HCINT12;
  volatile uint32_t HCINTMSK12;
  volatile uint32_t HCTSIZ12;
  volatile uint32_t HCDMA12;
  volatile uint32_t RESERVED_298[2];
  volatile uint32_t HCCHAR13;
  volatile uint32_t HCSPLT13;
  volatile uint32_t HCINT13;
  volatile uint32_t HCINTMSK13;
  volatile uint32_t HCTSIZ13;
  volatile uint32_t HCDMA13;
  volatile uint32_t RESERVED_2B8[2];
  volatile uint32_t HCCHAR14;
  volatile uint32_t HCSPLT14;
  volatile uint32_t HCINT14;
  volatile uint32_t HCINTMSK14;
  volatile uint32_t HCTSIZ14;
  volatile uint32_t HCDMA14;
  volatile uint32_t RESERVED_2D8[2];
  volatile uint32_t HCCHAR15;
  volatile uint32_t HCSPLT15;
  volatile uint32_t HCINT15;
  volatile uint32_t HCINTMSK15;
  volatile uint32_t HCTSIZ15;
  volatile uint32_t HCDMA15;
} zl_usb_otghs_host_t;

#define ZL_USB_OTGHS_HOST ((zl_usb_otghs_host_t *)0x40040400u)
typedef struct {
  volatile uint32_t DCFG;
  volatile uint32_t DCTL;
  volatile uint32_t DSTS;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DIEPMSK;
  volatile uint32_t DOEPMSK;
  volatile uint32_t DAINT;
  volatile uint32_t DAINTMSK;
  volatile uint32_t RESERVED_20[5];
  volatile uint32_t DIEPEMPMSK;
  volatile uint32_t DEACHINT;
  volatile uint32_t DEACHINTMSK;
  volatile uint32_t RESERVED_40;
  volatile uint32_t DIEPEACHMSK1;
  volatile uint32_t RESERVED_48[15];
  volatile uint32_t DOEPEACHMSK1;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t DIEPCTL0;
  volatile uint32_t RESERVED_104;
  volatile uint32_t DIEPINT0;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t DIEPTSIZ0;
  volatile uint32_t DIEPDMA0;
  volatile uint32_t DTXFSTS0;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t DIEPCTL1;
  volatile uint32_t RESERVED_124;
  volatile uint32_t DIEPINT1;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t DIEPTSIZ1;
  volatile uint32_t DIEPDMA1;
  volatile uint32_t DTXFSTS1;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t DIEPCTL2;
  volatile uint32_t RESERVED_144;
  volatile uint32_t DIEPINT2;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t DIEPTSIZ2;
  volatile uint32_t DIEPDMA2;
  volatile uint32_t DTXFSTS2;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t DIEPCTL3;
  volatile uint32_t RESERVED_164;
  volatile uint32_t DIEPINT3;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t DIEPTSIZ3;
  volatile uint32_t DIEPDMA3;
  volatile uint32_t DTXFSTS3;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t DIEPCTL4;
  volatile uint32_t RESERVED_184;
  volatile uint32_t DIEPINT4;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t DIEPTSIZ4;
  volatile uint32_t DIEPDMA4;
  volatile uint32_t DTXFSTS4;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t DIEPCTL5;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t DIEPINT5;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t DIEPTSIZ5;
  volatile uint32_t DIEPDMA5;
  volatile uint32_t DTXFSTS5;
  volatile uint32_t RESERVED_1BC;
  volatile uint32_t DIEPCTL6;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t DIEPINT6;
  volatile uint32_t RESERVED_1CC;
  volatile uint32_t DIEPTSIZ6;
  volatile uint32_t DIEPDMA6;
  volatile uint32_t DTXFSTS6;
  volatile uint32_t RESERVED_1DC;
  volatile uint32_t DIEPCTL7;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t DIEPINT7;
  volatile uint32_t RESERVED_1EC;
  volatile uint32_t DIEPTSIZ7;
  volatile uint32_t DIEPDMA7;
  volatile uint32_t DTXFSTS7;
  volatile uint32_t RESERVED_1FC[65];
  volatile uint32_t DOEPCTL0;
  volatile uint32_t RESERVED_304;
  volatile uint32_t DOEPINT0;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t DOEPTSIZ0;
  volatile uint32_t DOEPDMA0;
  volatile uint32_t RESERVED_318[2];
  volatile uint32_t DOEPCTL1;
  volatile uint32_t RESERVED_324;
  volatile uint32_t DOEPINT1;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t DOEPTSIZ1;
  volatile uint32_t DOEPDMA1;
  volatile uint32_t RESERVED_338[2];
  volatile uint32_t DOEPCTL2;
  volatile uint32_t RESERVED_344;
  volatile uint32_t DOEPINT2;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t DOEPTSIZ2;
  volatile uint32_t DOEPDMA2;
  volatile uint32_t RESERVED_358[2];
  volatile uint32_t DOEPCTL3;
  volatile uint32_t RESERVED_364;
  volatile uint32_t DOEPINT3;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t DOEPTSIZ3;
  volatile uint32_t DOEPDMA3;
  volatile uint32_t RESERVED_378[2];
  volatile uint32_t DOEPCTL4;
  volatile uint32_t RESERVED_384;
  volatile uint32_t DOEPINT4;
  volatile uint32_t RESERVED_38C;
  volatile uint32_t DOEPTSIZ4;
  volatile uint32_t DOEPDMA4;
  volatile uint32_t RESERVED_398[2];
  volatile uint32_t DOEPCTL5;
  volatile uint32_t RESERVED_3A4;
  volatile uint32_t DOEPINT5;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t DOEPTSIZ5;
  volatile uint32_t DOEPDMA5;
  volatile uint32_t RESERVED_3B8[2];
  volatile uint32_t DOEPCTL6;
  volatile uint32_t RESERVED_3C4;
  volatile uint32_t DOEPINT6;
  volatile uint32_t RESERVED_3CC;
  volatile uint32_t DOEPTSIZ6;
  volatile uint32_t DOEPDMA6;
  volatile uint32_t RESERVED_3D8[2];
  volatile uint32_t DOEPCTL7;
  volatile uint32_t RESERVED_3E4;
  volatile uint32_t DOEPINT7;
  volatile uint32_t RESERVED_3EC;
  volatile uint32_t DOEPTSIZ7;
  volatile uint32_t DOEPDMA7;
} zl_usb_otghs_device_t;

#define ZL_USB_OTGHS_DEVICE ((zl_usb_otghs_device_t *)0x40040800u)
#define ZL_USB_OTGHS_PWRCLK ((zl_usb_otg1_pwrclk_t *)0x40040E00u)
typedef struct {
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t EXINTC1;
  volatile uint32_t EXINTC2;
  volatile uint32_t EXINTC3;
  volatile uint32_t EXINTC4;
  volatile uint32_t RESERVED_18[5];
  volatile uint32_t UHDRV;
} zl_scfg_t;

#define ZL_SCFG ((zl_scfg_t *)0x40013800u)
typedef struct {
  volatile uint32_t CMD_W0;
  volatile uint32_t CMD_W1;
  volatile uint32_t CMD_W2;
  volatile uint32_t CMD_W3;
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_14;
  volatile uint32_t FIFOSTS;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CTRL2;
  volatile uint32_t CMDSTS;
  volatile uint32_t RSTS;
  volatile uint32_t FSIZE;
  volatile uint32_t XIP_CMD_W0;
  volatile uint32_t XIP_CMD_W1;
  volatile uint32_t XIP_CMD_W2;
  volatile uint32_t XIP_CMD_W3;
  volatile uint32_t RESERVED_40[4];
  volatile uint32_t REV;
  volatile uint32_t RESERVED_54[43];
  volatile uint32_t DT;
} zl_qspi1_t;

#define ZL_QSPI1 ((zl_qspi1_t *)0xA0001000u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
