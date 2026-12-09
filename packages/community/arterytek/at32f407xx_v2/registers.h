/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：AT32F407xx_v2（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t BK1CTRL1;
  volatile uint32_t BK1TMG1;
  volatile uint32_t RESERVED_8[4];
  volatile uint32_t BK1CTRL4;
  volatile uint32_t BK1TMG4;
  volatile uint32_t RESERVED_20[16];
  volatile uint32_t BK2CTRL;
  volatile uint32_t BK2IS;
  volatile uint32_t BK2TMGMEM;
  volatile uint32_t BK2TMGATT;
  volatile uint32_t RESERVED_70;
  volatile uint32_t BK2ECC;
  volatile uint32_t RESERVED_78[35];
  volatile uint32_t BK1TMGWR1;
  volatile uint32_t RESERVED_108[5];
  volatile uint32_t BK1TMGWR4;
  volatile uint32_t RESERVED_120[64];
  volatile uint32_t EXT1;
  volatile uint32_t RESERVED_224[2];
  volatile uint32_t EXT4;
} zl_xmc_t;

#define ZL_XMC ((zl_xmc_t *)0xA0000000u)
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
  volatile uint32_t RESERVED_2C;
  volatile uint32_t MISC1;
  volatile uint32_t RESERVED_34[7];
  volatile uint32_t MISC2;
  volatile uint32_t MISC3;
  volatile uint32_t RESERVED_58;
  volatile uint32_t INTMAP;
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
  volatile uint32_t RESERVED_1C[8];
  volatile uint32_t HDRV;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40010800u)
#define ZL_GPIOB ((zl_gpioa_t *)0x40010C00u)
#define ZL_GPIOC ((zl_gpioa_t *)0x40011000u)
#define ZL_GPIOD ((zl_gpioa_t *)0x40011400u)
#define ZL_GPIOE ((zl_gpioa_t *)0x40011800u)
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

#define ZL_SDIO1 ((zl_sdio1_t *)0x40018000u)
#define ZL_SDIO2 ((zl_sdio1_t *)0x40023400u)
typedef struct {
  volatile uint32_t CTRLH;
  volatile uint32_t CTRLL;
  volatile uint32_t DIVH;
  volatile uint32_t DIVL;
  volatile uint32_t DIVCNTH;
  volatile uint32_t DIVCNTL;
  volatile uint32_t CNTH;
  volatile uint32_t CNTL;
  volatile uint32_t TAH;
  volatile uint32_t TAL;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
typedef struct {
  volatile uint32_t DT1;
  volatile uint32_t DT2;
  volatile uint32_t DT3;
  volatile uint32_t DT4;
  volatile uint32_t DT5;
  volatile uint32_t DT6;
  volatile uint32_t DT7;
  volatile uint32_t DT8;
  volatile uint32_t DT9;
  volatile uint32_t DT10;
  volatile uint32_t RTCCAL;
  volatile uint32_t CTRL;
  volatile uint32_t CTRLSTS;
  volatile uint32_t RESERVED_34[2];
  volatile uint32_t DT11;
  volatile uint32_t DT12;
  volatile uint32_t DT13;
  volatile uint32_t DT14;
  volatile uint32_t DT15;
  volatile uint32_t DT16;
  volatile uint32_t DT17;
  volatile uint32_t DT18;
  volatile uint32_t DT19;
  volatile uint32_t DT20;
  volatile uint32_t DT21;
  volatile uint32_t DT22;
  volatile uint32_t DT23;
  volatile uint32_t DT24;
  volatile uint32_t DT25;
  volatile uint32_t DT26;
  volatile uint32_t DT27;
  volatile uint32_t DT28;
  volatile uint32_t DT29;
  volatile uint32_t DT30;
  volatile uint32_t DT31;
  volatile uint32_t DT32;
  volatile uint32_t DT33;
  volatile uint32_t DT34;
  volatile uint32_t DT35;
  volatile uint32_t DT36;
  volatile uint32_t DT37;
  volatile uint32_t DT38;
  volatile uint32_t DT39;
  volatile uint32_t DT40;
  volatile uint32_t DT41;
  volatile uint32_t DT42;
} zl_bpr_t;

#define ZL_BPR ((zl_bpr_t *)0x40006C04u)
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
#define ZL_TMR8 ((zl_tmr1_t *)0x40013400u)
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
#define ZL_TMR12 ((zl_tmr9_t *)0x40001800u)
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
  volatile uint32_t STS;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t C1;
  volatile uint32_t C2;
  volatile uint32_t C3;
} zl_acc_t;

#define ZL_ACC ((zl_acc_t *)0x40015800u)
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
#define ZL_I2C3 ((zl_i2c1_t *)0x40015C00u)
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
#define ZL_SPI4 ((zl_spi1_t *)0x40004000u)
#define ZL_I2S2_EXT ((zl_spi1_t *)0x40016C00u)
#define ZL_I2S3_EXT ((zl_spi1_t *)0x40017000u)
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
#define ZL_USART6 ((zl_usart1_t *)0x40016000u)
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
#define ZL_ADC2 ((zl_adc1_t *)0x40012800u)
#define ZL_ADC3 ((zl_adc1_t *)0x40013C00u)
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
#define ZL_CAN2 ((zl_can1_t *)0x40006800u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t SWTRG;
  volatile uint32_t D1DTH12R;
  volatile uint32_t D1DTH12L;
  volatile uint32_t D1DTH8R;
  volatile uint32_t D2DTH12R;
  volatile uint32_t D2DTH12L;
  volatile uint32_t D2DTH8R;
  volatile uint32_t DDTH12R;
  volatile uint32_t DDTH12L;
  volatile uint32_t DDTH8R;
  volatile uint32_t D1ODT;
  volatile uint32_t D2ODT;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CTRL;
} zl_debug_t;

#define ZL_DEBUG ((zl_debug_t *)0xE0042000u)
#define ZL_UART4 ((zl_usart1_t *)0x40004C00u)
#define ZL_UART5 ((zl_usart1_t *)0x40005000u)
#define ZL_UART7 ((zl_usart1_t *)0x40016400u)
#define ZL_UART8 ((zl_usart1_t *)0x40016800u)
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
  volatile uint32_t RESERVED_24[8];
  volatile uint32_t UNLOCK2;
  volatile uint32_t RESERVED_48;
  volatile uint32_t STS2;
  volatile uint32_t CTRL2;
  volatile uint32_t ADDR2;
  volatile uint32_t RESERVED_58[11];
  volatile uint32_t UNLOCK3;
  volatile uint32_t SELECT;
  volatile uint32_t STS3;
  volatile uint32_t CTRL3;
  volatile uint32_t ADDR3;
  volatile uint32_t DA;
  volatile uint32_t RESERVED_9C[12];
  volatile uint32_t SLIB_STS0;
  volatile uint32_t SLIB_STS1;
  volatile uint32_t SLIB_PWD_CLR;
  volatile uint32_t SLIB_MISC_STS;
  volatile uint32_t SLIB_SET_PWD;
  volatile uint32_t SLIB_SET_RANGE;
  volatile uint32_t RESERVED_E4[3];
  volatile uint32_t SLIB_UNLOCK;
  volatile uint32_t CRC_CTRL;
  volatile uint32_t CRC_CHKR;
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
  volatile uint32_t EPT0;
  volatile uint32_t EPT1;
  volatile uint32_t EPT2;
  volatile uint32_t EPT3;
  volatile uint32_t EPT4;
  volatile uint32_t EPT5;
  volatile uint32_t EPT6;
  volatile uint32_t EPT7;
  volatile uint32_t RESERVED_20[8];
  volatile uint32_t CTRL;
  volatile uint32_t INTSTS;
  volatile uint32_t SOFRNUM;
  volatile uint32_t DEVADDR;
  volatile uint32_t BUFTBL;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t CFG;
} zl_usbfs_t;

#define ZL_USBFS ((zl_usbfs_t *)0x40005C00u)
typedef struct {
  volatile uint32_t MACCTRL;
  volatile uint32_t MACFRMF;
  volatile uint32_t MACHTH;
  volatile uint32_t MACHTL;
  volatile uint32_t MACMIIADDR;
  volatile uint32_t MACMIIDT;
  volatile uint32_t MACFCTRL;
  volatile uint32_t MACVLT;
  volatile uint32_t RESERVED_20[2];
  volatile uint32_t MACRWFF;
  volatile uint32_t MACPMTCTRLSTS;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t MACISTS;
  volatile uint32_t MACIMR;
  volatile uint32_t MACA0H;
  volatile uint32_t MACA0L;
  volatile uint32_t MACA1H;
  volatile uint32_t MACA1L;
  volatile uint32_t MACA2H;
  volatile uint32_t MACA2L;
  volatile uint32_t MACA3H;
  volatile uint32_t MACA3L;
} zl_ethernet_mac_t;

#define ZL_ETHERNET_MAC ((zl_ethernet_mac_t *)0x40028000u)
typedef struct {
  volatile uint32_t MMCCTRL;
  volatile uint32_t MMCRI;
  volatile uint32_t MMCTI;
  volatile uint32_t MMCRIM;
  volatile uint32_t MMCTIM;
  volatile uint32_t RESERVED_14[14];
  volatile uint32_t MMCTFSCC;
  volatile uint32_t MMCTFMSCC;
  volatile uint32_t RESERVED_54[5];
  volatile uint32_t MMCTFCNT;
  volatile uint32_t RESERVED_6C[10];
  volatile uint32_t MMCRFCECNT;
  volatile uint32_t MMCRFAECNT;
  volatile uint32_t RESERVED_9C[10];
  volatile uint32_t MMCRGUFCNT;
} zl_ethernet_mmc_t;

#define ZL_ETHERNET_MMC ((zl_ethernet_mmc_t *)0x40028100u)
typedef struct {
  volatile uint32_t PTPTSCTRL;
  volatile uint32_t PTPSSINC;
  volatile uint32_t PTPTSH;
  volatile uint32_t PTPTSL;
  volatile uint32_t PTPTSHUD;
  volatile uint32_t PTPTSLUD;
  volatile uint32_t PTPTSAD;
  volatile uint32_t PTPTTH;
  volatile uint32_t PTPTTL;
  volatile uint32_t RESERVED_24;
  volatile uint32_t PTPTSSR;
  volatile uint32_t PTPPPSCR;
} zl_ethernet_ptp_t;

#define ZL_ETHERNET_PTP ((zl_ethernet_ptp_t *)0x40028700u)
typedef struct {
  volatile uint32_t DMABM;
  volatile uint32_t DMATPD;
  volatile uint32_t DMARPD;
  volatile uint32_t DMARDLADDR;
  volatile uint32_t DMATDLADDR;
  volatile uint32_t DMASTS;
  volatile uint32_t DMAOPM;
  volatile uint32_t DMAIE;
  volatile uint32_t DMAMFBOCNT;
  volatile uint32_t RESERVED_24[9];
  volatile uint32_t DMACTD;
  volatile uint32_t DMACRD;
  volatile uint32_t DMACTBADDR;
  volatile uint32_t DMACRBADDR;
} zl_ethernet_dma_t;

#define ZL_ETHERNET_DMA ((zl_ethernet_dma_t *)0x40029000u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
