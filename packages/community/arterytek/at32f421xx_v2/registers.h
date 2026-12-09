/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：AT32F421xx_v2（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CTRLSTS;
  volatile uint32_t RESERVED_8[6];
  volatile uint32_t CTRL2;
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
  volatile uint32_t RESERVED_34[8];
  volatile uint32_t MISC2;
} zl_crm_t;

#define ZL_CRM ((zl_crm_t *)0x40021000u)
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
  volatile uint32_t RESERVED_2C[4];
  volatile uint32_t HDRV;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x48000000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x48000400u)
#define ZL_GPIOC ((zl_gpioa_t *)0x48000800u)
#define ZL_GPIOF ((zl_gpioa_t *)0x48001400u)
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
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
typedef struct {
  volatile uint32_t TIME;
  volatile uint32_t DATE;
  volatile uint32_t CTRL;
  volatile uint32_t STS;
  volatile uint32_t DIV;
  volatile uint32_t RESERVED_14[2];
  volatile uint32_t ALA;
  volatile uint32_t RESERVED_20;
  volatile uint32_t WP;
  volatile uint32_t SBS;
  volatile uint32_t TADJ;
  volatile uint32_t TSTM;
  volatile uint32_t TSDT;
  volatile uint32_t TSSBS;
  volatile uint32_t SCAL;
  volatile uint32_t TAMP;
  volatile uint32_t ALASBS;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t BPR1DT;
  volatile uint32_t BPR2DT;
  volatile uint32_t BPR3DT;
  volatile uint32_t BPR4DT;
  volatile uint32_t BPR5DT;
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
} zl_tmr3_t;

#define ZL_TMR3 ((zl_tmr3_t *)0x40000400u)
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
} zl_tmr14_t;

#define ZL_TMR14 ((zl_tmr14_t *)0x40002000u)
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
} zl_tmr15_t;

#define ZL_TMR15 ((zl_tmr15_t *)0x40014000u)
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
} zl_tmr16_t;

#define ZL_TMR16 ((zl_tmr16_t *)0x40014400u)
#define ZL_TMR17 ((zl_tmr16_t *)0x40014800u)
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
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x40012400u)
typedef struct {
  volatile uint32_t CTRLSTS;
  volatile uint32_t RESERVED_4;
  volatile uint32_t G_FILTER_EN;
  volatile uint32_t HIGH_PULSE;
  volatile uint32_t LOW_PULSE;
} zl_cmp_t;

#define ZL_CMP ((zl_cmp_t *)0x4001001Cu)
typedef struct {
  volatile uint32_t IDCODE;
  volatile uint32_t CTRL;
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
  volatile uint32_t CFG1;
  volatile uint32_t RESERVED_4;
  volatile uint32_t EXINTC1;
  volatile uint32_t EXINTC2;
  volatile uint32_t EXINTC3;
  volatile uint32_t EXINTC4;
} zl_scfg_t;

#define ZL_SCFG ((zl_scfg_t *)0x40010000u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
