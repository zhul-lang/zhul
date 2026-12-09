/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：AT32F415xx_v2（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CTRLSTS;
} zl_pwc_t;

#define ZL_PWC ((zl_pwc_t *)0x40007000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CFG;
  volatile uint32_t CLKINT;
  volatile uint32_t APB2RST;
  volatile uint32_t APB1RST;
  volatile uint32_t AHBEN;
  volatile uint32_t APB2EN;
  volatile uint32_t APB1EN;
  volatile uint32_t BPDC;
  volatile uint32_t CTRLSTS;
  volatile uint32_t AHBRST;
  volatile uint32_t PLL;
  volatile uint32_t MISC1;
  volatile uint32_t RESERVED_34[4];
  volatile uint32_t OTG_EXTCTRL;
  volatile uint32_t RESERVED_48[3];
  volatile uint32_t MISC2;
} zl_crm_t;

#define ZL_CRM ((zl_crm_t *)0x40021000u)
typedef struct {
  volatile uint32_t CFGLR;
  volatile uint32_t CFGHR;
  volatile uint32_t IDT;
  volatile uint32_t ODT;
  volatile uint32_t SCR;
  volatile uint32_t CLR;
  volatile uint32_t WPR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40010800u)
#define ZL_GPIOB ((zl_gpioa_t *)0x40010C00u)
#define ZL_GPIOC ((zl_gpioa_t *)0x40011000u)
#define ZL_GPIOD ((zl_gpioa_t *)0x40011400u)
#define ZL_GPIOF ((zl_gpioa_t *)0x40011C00u)
typedef struct {
  volatile uint32_t EVTOUT;
  volatile uint32_t REMAP;
  volatile uint32_t EXINTC1;
  volatile uint32_t EXINTC2;
  volatile uint32_t EXINTC3;
  volatile uint32_t EXINTC4;
  volatile uint32_t RESERVED_18;
  volatile uint32_t REMAP2;
  volatile uint32_t REMAP3;
  volatile uint32_t REMAP4;
  volatile uint32_t REMAP5;
  volatile uint32_t REMAP6;
  volatile uint32_t REMAP7;
  volatile uint32_t REMAP8;
} zl_iomux_t;

#define ZL_IOMUX ((zl_iomux_t *)0x40010000u)
typedef struct {
  volatile uint32_t INTEN;
  volatile uint32_t EVTEN;
  volatile uint32_t POLCFG1;
  volatile uint32_t POLCFG2;
  volatile uint32_t SWTRG;
  volatile uint32_t INTSTS;
} zl_exint_t;

#define ZL_EXINT ((zl_exint_t *)0x40010400u)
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
  volatile uint32_t RESERVED_90[4];
  volatile uint32_t DMA_SRC_SEL0;
  volatile uint32_t DMA_SRC_SEL1;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
#define ZL_DMA2 ((zl_dma1_t *)0x40020400u)
typedef struct {
  volatile uint32_t POWER;
  volatile uint32_t CLKCTRL;
  volatile uint32_t ARG;
  volatile uint32_t CMD;
  volatile uint32_t RSPCMD;
  volatile uint32_t RSP1;
  volatile uint32_t RSP2;
  volatile uint32_t RSP3;
  volatile uint32_t RSP4;
  volatile uint32_t DTTMR;
  volatile uint32_t DTLEN;
  volatile uint32_t DTCTRL;
  volatile uint32_t DTCNTR;
  volatile uint32_t STS;
  volatile uint32_t INTCLR;
  volatile uint32_t INTEN;
  volatile uint32_t RESERVED_40[2];
  volatile uint32_t BUFCNTR;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t BUF;
} zl_sdio1_t;

#define ZL_SDIO1 ((zl_sdio1_t *)0x40018000u)
typedef struct {
  volatile uint32_t STS;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t C1;
  volatile uint32_t C2;
  volatile uint32_t C3;
} zl_acc_t;

#define ZL_ACC ((zl_acc_t *)0x40015800u)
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
} zl_tmr1_t;

#define ZL_TMR1 ((zl_tmr1_t *)0x40012C00u)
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
} zl_tmr2_t;

#define ZL_TMR2 ((zl_tmr2_t *)0x40000000u)
#define ZL_TMR3 ((zl_tmr2_t *)0x40000400u)
#define ZL_TMR4 ((zl_tmr2_t *)0x40000800u)
#define ZL_TMR5 ((zl_tmr2_t *)0x40000C00u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t RESERVED_4;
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
  volatile uint32_t RESERVED_30;
  volatile uint32_t C1DT;
  volatile uint32_t C2DT;
} zl_tmr9_t;

#define ZL_TMR9 ((zl_tmr9_t *)0x40014C00u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t RESERVED_4[2];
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
  volatile uint32_t RESERVED_30;
  volatile uint32_t C1DT;
} zl_tmr10_t;

#define ZL_TMR10 ((zl_tmr10_t *)0x40015000u)
#define ZL_TMR11 ((zl_tmr10_t *)0x40015400u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t OADDR1;
  volatile uint32_t OADDR2;
  volatile uint32_t DT;
  volatile uint32_t STS1;
  volatile uint32_t STS2;
  volatile uint32_t CLKCTRL;
  volatile uint32_t TMRISE;
} zl_i2c1_t;

#define ZL_I2C1 ((zl_i2c1_t *)0x40005400u)
#define ZL_I2C2 ((zl_i2c1_t *)0x40005800u)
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
typedef struct {
  volatile uint32_t STS;
  volatile uint32_t DT;
  volatile uint32_t BAUDR;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t CTRL3;
  volatile uint32_t GDIV;
} zl_usart1_t;

#define ZL_USART1 ((zl_usart1_t *)0x40013800u)
#define ZL_USART2 ((zl_usart1_t *)0x40004400u)
#define ZL_USART3 ((zl_usart1_t *)0x40004800u)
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
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x40012400u)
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
  volatile uint32_t CTRLSTS1;
  volatile uint32_t CTRLSTS2;
} zl_cmp_t;

#define ZL_CMP ((zl_cmp_t *)0x40002400u)
typedef struct {
  volatile uint32_t DEBUG_IDCODE;
  volatile uint32_t CTRL;
} zl_debug_t;

#define ZL_DEBUG ((zl_debug_t *)0xE0042000u)
#define ZL_UART4 ((zl_usart1_t *)0x40004C00u)
#define ZL_UART5 ((zl_usart1_t *)0x40005000u)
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
} zl_usb_otg_global_t;

#define ZL_USB_OTG_GLOBAL ((zl_usb_otg_global_t *)0x50000000u)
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
} zl_usb_otg_host_t;

#define ZL_USB_OTG_HOST ((zl_usb_otg_host_t *)0x50000400u)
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
} zl_usb_otg_device_t;

#define ZL_USB_OTG_DEVICE ((zl_usb_otg_device_t *)0x50000800u)
typedef struct {
  volatile uint32_t PCGCCTL;
} zl_usb_otg_pwrclk_t;

#define ZL_USB_OTG_PWRCLK ((zl_usb_otg_pwrclk_t *)0x50000E00u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
