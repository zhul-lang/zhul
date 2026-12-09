/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：LPC5410x（CPU CM4，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[1024];
  volatile uint32_t W0;
  volatile uint32_t W1;
  volatile uint32_t W2;
  volatile uint32_t W3;
  volatile uint32_t W4;
  volatile uint32_t W5;
  volatile uint32_t W6;
  volatile uint32_t W7;
  volatile uint32_t W8;
  volatile uint32_t W9;
  volatile uint32_t W10;
  volatile uint32_t W11;
  volatile uint32_t W12;
  volatile uint32_t W13;
  volatile uint32_t W14;
  volatile uint32_t W15;
  volatile uint32_t W16;
  volatile uint32_t W17;
  volatile uint32_t W18;
  volatile uint32_t W19;
  volatile uint32_t W20;
  volatile uint32_t W21;
  volatile uint32_t W22;
  volatile uint32_t W23;
  volatile uint32_t W24;
  volatile uint32_t W25;
  volatile uint32_t W26;
  volatile uint32_t W27;
  volatile uint32_t W28;
  volatile uint32_t W29;
  volatile uint32_t W30;
  volatile uint32_t W31;
  volatile uint32_t W32;
  volatile uint32_t W33;
  volatile uint32_t W34;
  volatile uint32_t W35;
  volatile uint32_t W36;
  volatile uint32_t W37;
  volatile uint32_t W38;
  volatile uint32_t W39;
  volatile uint32_t W40;
  volatile uint32_t W41;
  volatile uint32_t W42;
  volatile uint32_t W43;
  volatile uint32_t W44;
  volatile uint32_t W45;
  volatile uint32_t W46;
  volatile uint32_t W47;
  volatile uint32_t W48;
  volatile uint32_t W49;
  volatile uint32_t RESERVED_10C8[974];
  volatile uint32_t DIR0;
  volatile uint32_t DIR1;
  volatile uint32_t RESERVED_2008[30];
  volatile uint32_t MASK0;
  volatile uint32_t MASK1;
  volatile uint32_t RESERVED_2088[30];
  volatile uint32_t PIN0;
  volatile uint32_t PIN1;
  volatile uint32_t RESERVED_2108[30];
  volatile uint32_t MPIN0;
  volatile uint32_t MPIN1;
  volatile uint32_t RESERVED_2188[30];
  volatile uint32_t SET0;
  volatile uint32_t SET1;
  volatile uint32_t RESERVED_2208[30];
  volatile uint32_t CLR0;
  volatile uint32_t CLR1;
  volatile uint32_t RESERVED_2288[30];
  volatile uint32_t NOT0;
  volatile uint32_t NOT1;
} zl_gpio_t;

/* GPIO：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   B0@0x0(1 位)、B1@0x1(1 位)、B2@0x2(1 位)、B3@0x3(1 位)、B4@0x4(1 位)、B5@0x5(1 位)、B6@0x6(1 位)、B7@0x7(1 位)、B8@0x8(1 位)、B9@0x9(1 位)、B10@0xA(1 位)、B11@0xB(1 位)、B12@0xC(1 位)、B13@0xD(1 位)、B14@0xE(1 位)、B15@0xF(1 位)、B16@0x10(1 位)、B17@0x11(1 位)、B18@0x12(1 位)、B19@0x13(1 位)、B20@0x14(1 位)、B21@0x15(1 位)、B22@0x16(1 位)、B23@0x17(1 位)、B24@0x18(1 位)、B25@0x19(1 位)、B26@0x1A(1 位)、B27@0x1B(1 位)、B28@0x1C(1 位)、B29@0x1D(1 位)、B30@0x1E(1 位)、B31@0x1F(1 位)、B32@0x20(1 位)、B33@0x21(1 位)、B34@0x22(1 位)、B35@0x23(1 位)、B36@0x24(1 位)、B37@0x25(1 位)、B38@0x26(1 位)、B39@0x27(1 位)、B40@0x28(1 位)、B41@0x29(1 位)、B42@0x2A(1 位)、B43@0x2B(1 位)、B44@0x2C(1 位)、B45@0x2D(1 位)、B46@0x2E(1 位)、B47@0x2F(1 位)、B48@0x30(1 位)、B49@0x31(1 位)
 */
#define ZL_GPIO ((zl_gpio_t *)0x1C000000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t INTSTAT;
  volatile uint32_t SRAMBASE;
  volatile uint32_t RESERVED_C[5];
  volatile uint32_t ENABLESET0;
  volatile uint32_t RESERVED_24;
  volatile uint32_t ENABLECLR0;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t ACTIVE0;
  volatile uint32_t RESERVED_34;
  volatile uint32_t BUSY0;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t ERRINT0;
  volatile uint32_t RESERVED_44;
  volatile uint32_t INTENSET0;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t INTENCLR0;
  volatile uint32_t RESERVED_54;
  volatile uint32_t INTA0;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t INTB0;
  volatile uint32_t RESERVED_64;
  volatile uint32_t SETVALID0;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t SETTRIG0;
  volatile uint32_t RESERVED_74;
  volatile uint32_t ABORT0;
  volatile uint32_t RESERVED_7C[225];
  volatile uint32_t CFG0;
  volatile uint32_t CTLSTAT0;
  volatile uint32_t XFERCFG0;
  volatile uint32_t RESERVED_40C;
  volatile uint32_t CFG1;
  volatile uint32_t CTLSTAT1;
  volatile uint32_t XFERCFG1;
  volatile uint32_t RESERVED_41C;
  volatile uint32_t CFG2;
  volatile uint32_t CTLSTAT2;
  volatile uint32_t XFERCFG2;
  volatile uint32_t RESERVED_42C;
  volatile uint32_t CFG3;
  volatile uint32_t CTLSTAT3;
  volatile uint32_t XFERCFG3;
  volatile uint32_t RESERVED_43C;
  volatile uint32_t CFG4;
  volatile uint32_t CTLSTAT4;
  volatile uint32_t XFERCFG4;
  volatile uint32_t RESERVED_44C;
  volatile uint32_t CFG5;
  volatile uint32_t CTLSTAT5;
  volatile uint32_t XFERCFG5;
  volatile uint32_t RESERVED_45C;
  volatile uint32_t CFG6;
  volatile uint32_t CTLSTAT6;
  volatile uint32_t XFERCFG6;
  volatile uint32_t RESERVED_46C;
  volatile uint32_t CFG7;
  volatile uint32_t CTLSTAT7;
  volatile uint32_t XFERCFG7;
  volatile uint32_t RESERVED_47C;
  volatile uint32_t CFG8;
  volatile uint32_t CTLSTAT8;
  volatile uint32_t XFERCFG8;
  volatile uint32_t RESERVED_48C;
  volatile uint32_t CFG9;
  volatile uint32_t CTLSTAT9;
  volatile uint32_t XFERCFG9;
  volatile uint32_t RESERVED_49C;
  volatile uint32_t CFG10;
  volatile uint32_t CTLSTAT10;
  volatile uint32_t XFERCFG10;
  volatile uint32_t RESERVED_4AC;
  volatile uint32_t CFG11;
  volatile uint32_t CTLSTAT11;
  volatile uint32_t XFERCFG11;
  volatile uint32_t RESERVED_4BC;
  volatile uint32_t CFG12;
  volatile uint32_t CTLSTAT12;
  volatile uint32_t XFERCFG12;
  volatile uint32_t RESERVED_4CC;
  volatile uint32_t CFG13;
  volatile uint32_t CTLSTAT13;
  volatile uint32_t XFERCFG13;
  volatile uint32_t RESERVED_4DC;
  volatile uint32_t CFG14;
  volatile uint32_t CTLSTAT14;
  volatile uint32_t XFERCFG14;
  volatile uint32_t RESERVED_4EC;
  volatile uint32_t CFG15;
  volatile uint32_t CTLSTAT15;
  volatile uint32_t XFERCFG15;
  volatile uint32_t RESERVED_4FC;
  volatile uint32_t CFG16;
  volatile uint32_t CTLSTAT16;
  volatile uint32_t XFERCFG16;
  volatile uint32_t RESERVED_50C;
  volatile uint32_t CFG17;
  volatile uint32_t CTLSTAT17;
  volatile uint32_t XFERCFG17;
  volatile uint32_t RESERVED_51C;
  volatile uint32_t CFG18;
  volatile uint32_t CTLSTAT18;
  volatile uint32_t XFERCFG18;
  volatile uint32_t RESERVED_52C;
  volatile uint32_t CFG19;
  volatile uint32_t CTLSTAT19;
  volatile uint32_t XFERCFG19;
  volatile uint32_t RESERVED_53C;
  volatile uint32_t CFG20;
  volatile uint32_t CTLSTAT20;
  volatile uint32_t XFERCFG20;
  volatile uint32_t RESERVED_54C;
  volatile uint32_t CFG21;
  volatile uint32_t CTLSTAT21;
  volatile uint32_t XFERCFG21;
} zl_dma_t;

#define ZL_DMA ((zl_dma_t *)0x1C004000u)
typedef struct {
  volatile uint32_t MODE;
  volatile uint32_t SEED;
  union {
    volatile uint32_t SUM;
    volatile uint32_t WR_DATA;
  };
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x1C010000u)
typedef struct {
  volatile uint32_t CONFIG;
  volatile uint32_t CTRL;
  volatile uint32_t LIMIT;
  volatile uint32_t HALT;
  volatile uint32_t STOP;
  volatile uint32_t START;
  volatile uint32_t RESERVED_18[10];
  volatile uint32_t COUNT;
  volatile uint32_t STATE;
  volatile uint32_t INPUT;
  volatile uint32_t REGMODE;
  volatile uint32_t OUTPUT;
  volatile uint32_t OUTPUTDIRCTRL;
  volatile uint32_t RES;
  volatile uint32_t DMAREQ0;
  volatile uint32_t DMAREQ1;
  volatile uint32_t RESERVED_64[35];
  volatile uint32_t EVEN;
  volatile uint32_t EVFLAG;
  volatile uint32_t CONEN;
  volatile uint32_t CONFLAG;
  union {
    volatile uint32_t MATCH0;
    volatile uint32_t CAP0;
  };
  union {
    volatile uint32_t MATCH1;
    volatile uint32_t CAP1;
  };
  union {
    volatile uint32_t MATCH2;
    volatile uint32_t CAP2;
  };
  union {
    volatile uint32_t MATCH3;
    volatile uint32_t CAP3;
  };
  union {
    volatile uint32_t MATCH4;
    volatile uint32_t CAP4;
  };
  union {
    volatile uint32_t MATCH5;
    volatile uint32_t CAP5;
  };
  union {
    volatile uint32_t MATCH6;
    volatile uint32_t CAP6;
  };
  union {
    volatile uint32_t MATCH7;
    volatile uint32_t CAP7;
  };
  union {
    volatile uint32_t MATCH8;
    volatile uint32_t CAP8;
  };
  union {
    volatile uint32_t MATCH9;
    volatile uint32_t CAP9;
  };
  union {
    volatile uint32_t MATCH10;
    volatile uint32_t CAP10;
  };
  union {
    volatile uint32_t MATCH11;
    volatile uint32_t CAP11;
  };
  union {
    volatile uint32_t MATCH12;
    volatile uint32_t CAP12;
  };
  volatile uint32_t RESERVED_134[51];
  union {
    volatile uint32_t MATCHREL0;
    volatile uint32_t CAPCTRL0;
  };
  union {
    volatile uint32_t MATCHREL1;
    volatile uint32_t CAPCTRL1;
  };
  union {
    volatile uint32_t MATCHREL2;
    volatile uint32_t CAPCTRL2;
  };
  union {
    volatile uint32_t MATCHREL3;
    volatile uint32_t CAPCTRL3;
  };
  union {
    volatile uint32_t MATCHREL4;
    volatile uint32_t CAPCTRL4;
  };
  union {
    volatile uint32_t MATCHREL5;
    volatile uint32_t CAPCTRL5;
  };
  union {
    volatile uint32_t MATCHREL6;
    volatile uint32_t CAPCTRL6;
  };
  union {
    volatile uint32_t MATCHREL7;
    volatile uint32_t CAPCTRL7;
  };
  union {
    volatile uint32_t MATCHREL8;
    volatile uint32_t CAPCTRL8;
  };
  union {
    volatile uint32_t MATCHREL9;
    volatile uint32_t CAPCTRL9;
  };
  union {
    volatile uint32_t MATCHREL10;
    volatile uint32_t CAPCTRL10;
  };
  union {
    volatile uint32_t MATCHREL11;
    volatile uint32_t CAPCTRL11;
  };
  union {
    volatile uint32_t MATCHREL12;
    volatile uint32_t CAPCTRL12;
  };
  volatile uint32_t RESERVED_234[51];
  volatile uint32_t EV0_STATE;
  volatile uint32_t EV0_CTRL;
  volatile uint32_t EV1_STATE;
  volatile uint32_t EV1_CTRL;
  volatile uint32_t EV2_STATE;
  volatile uint32_t EV2_CTRL;
  volatile uint32_t EV3_STATE;
  volatile uint32_t EV3_CTRL;
  volatile uint32_t EV4_STATE;
  volatile uint32_t EV4_CTRL;
  volatile uint32_t EV5_STATE;
  volatile uint32_t EV5_CTRL;
  volatile uint32_t EV6_STATE;
  volatile uint32_t EV6_CTRL;
  volatile uint32_t EV7_STATE;
  volatile uint32_t EV7_CTRL;
  volatile uint32_t EV8_STATE;
  volatile uint32_t EV8_CTRL;
  volatile uint32_t EV9_STATE;
  volatile uint32_t EV9_CTRL;
  volatile uint32_t EV10_STATE;
  volatile uint32_t EV10_CTRL;
  volatile uint32_t EV11_STATE;
  volatile uint32_t EV11_CTRL;
  volatile uint32_t EV12_STATE;
  volatile uint32_t EV12_CTRL;
  volatile uint32_t RESERVED_368[102];
  volatile uint32_t OUT0_SET;
  volatile uint32_t OUT0_CLR;
  volatile uint32_t OUT1_SET;
  volatile uint32_t OUT1_CLR;
  volatile uint32_t OUT2_SET;
  volatile uint32_t OUT2_CLR;
  volatile uint32_t OUT3_SET;
  volatile uint32_t OUT3_CLR;
  volatile uint32_t OUT4_SET;
  volatile uint32_t OUT4_CLR;
  volatile uint32_t OUT5_SET;
  volatile uint32_t OUT5_CLR;
  volatile uint32_t OUT6_SET;
  volatile uint32_t OUT6_CLR;
  volatile uint32_t OUT7_SET;
  volatile uint32_t OUT7_CLR;
} zl_sct0_t;

#define ZL_SCT0 ((zl_sct0_t *)0x1C018000u)
typedef struct {
  volatile uint32_t IRQ0;
  volatile uint32_t IRQ0SET;
  volatile uint32_t IRQ0CLR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t IRQ1;
  volatile uint32_t IRQ1SET;
  volatile uint32_t IRQ1CLR;
  volatile uint32_t RESERVED_1C[55];
  volatile uint32_t MUTEX;
} zl_mailbox_t;

#define ZL_MAILBOX ((zl_mailbox_t *)0x1C02C000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4;
  volatile uint32_t SEQA_CTRL;
  volatile uint32_t SEQB_CTRL;
  volatile uint32_t SEQA_GDAT;
  volatile uint32_t SEQB_GDAT;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t DAT0;
  volatile uint32_t DAT1;
  volatile uint32_t DAT2;
  volatile uint32_t DAT3;
  volatile uint32_t DAT4;
  volatile uint32_t DAT5;
  volatile uint32_t DAT6;
  volatile uint32_t DAT7;
  volatile uint32_t DAT8;
  volatile uint32_t DAT9;
  volatile uint32_t DAT10;
  volatile uint32_t DAT11;
  volatile uint32_t THR0_LOW;
  volatile uint32_t THR1_LOW;
  volatile uint32_t THR0_HIGH;
  volatile uint32_t THR1_HIGH;
  volatile uint32_t CHAN_THRSEL;
  volatile uint32_t INTEN;
  volatile uint32_t FLAGS;
  volatile uint32_t STARTUP;
  volatile uint32_t CALIB;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x1C034000u)
typedef struct {
  volatile uint32_t RESERVED_0[64];
  volatile uint32_t FIFOCTLUSART;
  volatile uint32_t FIFOUPDATEUSART;
  volatile uint32_t RESERVED_108[2];
  volatile uint32_t FIFOCFGUSART0;
  volatile uint32_t FIFOCFGUSART1;
  volatile uint32_t FIFOCFGUSART2;
  volatile uint32_t FIFOCFGUSART3;
  volatile uint32_t RESERVED_120[56];
  volatile uint32_t FIFOCTLSPI;
  volatile uint32_t FIFOUPDATESPI;
  volatile uint32_t RESERVED_208[2];
  volatile uint32_t FIFOCFGSPI0;
  volatile uint32_t FIFOCFGSPI1;
  volatile uint32_t RESERVED_218[890];
  volatile uint32_t CFGUSART0;
  volatile uint32_t STATUSART0;
  volatile uint32_t INTSTATUSART0;
  volatile uint32_t CTLSETUSART0;
  volatile uint32_t CTLCLRUSART0;
  volatile uint32_t RXDATUSART0;
  volatile uint32_t RXDATSTATUSART0;
  volatile uint32_t TXDATUSART0;
  volatile uint32_t RESERVED_1020[56];
  volatile uint32_t CFGUSART1;
  volatile uint32_t STATUSART1;
  volatile uint32_t INTSTATUSART1;
  volatile uint32_t CTLSETUSART1;
  volatile uint32_t CTLCLRUSART1;
  volatile uint32_t RXDATUSART1;
  volatile uint32_t RXDATSTATUSART1;
  volatile uint32_t TXDATUSART1;
  volatile uint32_t RESERVED_1120[56];
  volatile uint32_t CFGUSART2;
  volatile uint32_t STATUSART2;
  volatile uint32_t INTSTATUSART2;
  volatile uint32_t CTLSETUSART2;
  volatile uint32_t CTLCLRUSART2;
  volatile uint32_t RXDATUSART2;
  volatile uint32_t RXDATSTATUSART2;
  volatile uint32_t TXDATUSART2;
  volatile uint32_t RESERVED_1220[56];
  volatile uint32_t CFGUSART3;
  volatile uint32_t STATUSART3;
  volatile uint32_t INTSTATUSART3;
  volatile uint32_t CTLSETUSART3;
  volatile uint32_t CTLCLRUSART3;
  volatile uint32_t RXDATUSART3;
  volatile uint32_t RXDATSTATUSART3;
  volatile uint32_t TXDATUSART3;
  volatile uint32_t RESERVED_1320[824];
  volatile uint32_t CFGSPI0;
  volatile uint32_t STATSPI0;
  volatile uint32_t INTSTATSPI0;
  volatile uint32_t CTLSETSPI0;
  volatile uint32_t CTLCLRSPI0;
  volatile uint32_t RXDATSPI0;
  volatile uint32_t TXDATSPI0;
  volatile uint32_t RESERVED_201C[57];
  volatile uint32_t CFGSPI1;
  volatile uint32_t STATSPI1;
  volatile uint32_t INTSTATSPI1;
  volatile uint32_t CTLSETSPI1;
  volatile uint32_t CTLCLRSPI1;
  volatile uint32_t RXDATSPI1;
  volatile uint32_t TXDATSPI1;
} zl_vfifo_t;

#define ZL_VFIFO ((zl_vfifo_t *)0x1C038000u)
typedef struct {
  volatile uint32_t SYSMEMREMAP;
  volatile uint32_t AHBMATPRIO;
  volatile uint32_t RESERVED_8[3];
  volatile uint32_t SYSTCKCAL;
  volatile uint32_t RESERVED_18;
  volatile uint32_t NMISRC;
  volatile uint32_t ASYNCAPBCTRL;
  volatile uint32_t RESERVED_24[7];
  volatile uint32_t SYSRSTSTAT;
  volatile uint32_t PRESETCTRL0;
  volatile uint32_t PRESETCTRL1;
  volatile uint32_t PRESETCTRLSET0;
  volatile uint32_t PRESETCTRLSET1;
  volatile uint32_t PRESETCTRLCLR0;
  volatile uint32_t PRESETCTRLCLR1;
  volatile uint32_t PIOPORCAP0;
  volatile uint32_t PIOPORCAP1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t PIORESCAP0;
  volatile uint32_t PIORESCAP1;
  volatile uint32_t RESERVED_70[4];
  volatile uint32_t MAINCLKSELA;
  volatile uint32_t MAINCLKSELB;
  volatile uint32_t RESERVED_88;
  volatile uint32_t ADCCLKSEL;
  volatile uint32_t RESERVED_90;
  volatile uint32_t CLKOUTSELA;
  volatile uint32_t CLKOUTSELB;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t SYSPLLCLKSEL;
  volatile uint32_t RESERVED_A4[7];
  volatile uint32_t AHBCLKCTRL0;
  volatile uint32_t AHBCLKCTRL1;
  volatile uint32_t AHBCLKCTRLSET0;
  volatile uint32_t AHBCLKCTRLSET1;
  volatile uint32_t AHBCLKCTRLCLR0;
  volatile uint32_t AHBCLKCTRLCLR1;
  volatile uint32_t RESERVED_D8[2];
  volatile uint32_t SYSTICKCLKDIV;
  volatile uint32_t RESERVED_E4[7];
  volatile uint32_t AHBCLKDIV;
  volatile uint32_t RESERVED_104;
  volatile uint32_t ADCCLKDIV;
  volatile uint32_t CLKOUTDIV;
  volatile uint32_t RESERVED_110[4];
  volatile uint32_t FREQMECTRL;
  volatile uint32_t FLASHCFG;
  volatile uint32_t RESERVED_128[8];
  volatile uint32_t FIFOCTRL;
  volatile uint32_t RESERVED_14C[14];
  volatile uint32_t IRCCTRL;
  volatile uint32_t RESERVED_188[2];
  volatile uint32_t RTCOSCCTRL;
  volatile uint32_t RESERVED_194[7];
  volatile uint32_t SYSPLLCTRL;
  volatile uint32_t SYSPLLSTAT;
  volatile uint32_t SYSPLLNDEC;
  volatile uint32_t SYSPLLPDEC;
  volatile uint32_t SYSPLLSSCTRL0;
  volatile uint32_t SYSPLLSSCTRL1;
  volatile uint32_t RESERVED_1C8[18];
  volatile uint32_t PDRUNCFG;
  volatile uint32_t PDRUNCFGSET;
  volatile uint32_t PDRUNCFGCLR;
  volatile uint32_t RESERVED_21C[9];
  volatile uint32_t STARTERP0;
  volatile uint32_t STARTERP1;
  volatile uint32_t STARTERPSET0;
  volatile uint32_t STARTERPSET1;
  volatile uint32_t STARTERPCLR0;
  volatile uint32_t STARTERPCLR1;
  volatile uint32_t RESERVED_258[42];
  volatile uint32_t CPUCTRL;
  volatile uint32_t CPBOOT;
  volatile uint32_t CPSTACK;
  volatile uint32_t RESERVED_30C[58];
  volatile uint32_t JTAGIDCODE;
  volatile uint32_t DEVICE_ID0;
  volatile uint32_t DEVICE_ID1;
} zl_syscon_t;

#define ZL_SYSCON ((zl_syscon_t *)0x40000000u)
typedef struct {
  volatile uint32_t IR;
  volatile uint32_t TCR;
  volatile uint32_t TC;
  volatile uint32_t PR;
  volatile uint32_t PC;
  volatile uint32_t MCR;
  volatile uint32_t MR0;
  volatile uint32_t MR1;
  volatile uint32_t MR2;
  volatile uint32_t MR3;
  volatile uint32_t CCR;
  volatile uint32_t CR0;
  volatile uint32_t CR1;
  volatile uint32_t CR2;
  volatile uint32_t CR3;
  volatile uint32_t EMR;
  volatile uint32_t RESERVED_40[12];
  volatile uint32_t CTCR;
  volatile uint32_t PWMC;
} zl_ct32b2_t;

#define ZL_CT32B2 ((zl_ct32b2_t *)0x40004000u)
#define ZL_CT32B3 ((zl_ct32b2_t *)0x40008000u)
#define ZL_CT32B4 ((zl_ct32b2_t *)0x4000C000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t PORT_POL0;
  volatile uint32_t PORT_POL1;
  volatile uint32_t PORT_POL2;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t PORT_ENA0;
  volatile uint32_t PORT_ENA1;
  volatile uint32_t PORT_ENA2;
} zl_gint0_t;

#define ZL_GINT0 ((zl_gint0_t *)0x40010000u)
#define ZL_GINT1 ((zl_gint0_t *)0x40014000u)
typedef struct {
  volatile uint32_t ISEL;
  volatile uint32_t IENR;
  volatile uint32_t SIENR;
  volatile uint32_t CIENR;
  volatile uint32_t IENF;
  volatile uint32_t SIENF;
  volatile uint32_t CIENF;
  volatile uint32_t RISE;
  volatile uint32_t FALL;
  volatile uint32_t IST;
  volatile uint32_t PMCTRL;
  volatile uint32_t PMSRC;
  volatile uint32_t PMCFG;
} zl_pint_t;

#define ZL_PINT ((zl_pint_t *)0x40018000u)
typedef struct {
  volatile uint32_t PIO0_0;
  volatile uint32_t PIO0_1;
  volatile uint32_t PIO0_2;
  volatile uint32_t PIO0_3;
  volatile uint32_t PIO0_4;
  volatile uint32_t PIO0_5;
  volatile uint32_t PIO0_6;
  volatile uint32_t PIO0_7;
  volatile uint32_t PIO0_8;
  volatile uint32_t PIO0_9;
  volatile uint32_t PIO0_10;
  volatile uint32_t PIO0_11;
  volatile uint32_t PIO0_12;
  volatile uint32_t PIO0_13;
  volatile uint32_t PIO0_14;
  volatile uint32_t PIO0_15;
  volatile uint32_t PIO0_16;
  volatile uint32_t PIO0_17;
  volatile uint32_t PIO0_18;
  volatile uint32_t PIO0_19;
  volatile uint32_t PIO0_20;
  volatile uint32_t PIO0_21;
  volatile uint32_t PIO0_22;
  volatile uint32_t PIO0_23;
  volatile uint32_t PIO0_24;
  volatile uint32_t PIO0_25;
  volatile uint32_t PIO0_26;
  volatile uint32_t PIO0_27;
  volatile uint32_t PIO0_28;
  volatile uint32_t PIO0_29;
  volatile uint32_t PIO0_30;
  volatile uint32_t PIO0_31;
  volatile uint32_t PIO1_0;
  volatile uint32_t PIO1_1;
  volatile uint32_t PIO1_2;
  volatile uint32_t PIO1_3;
  volatile uint32_t PIO1_4;
  volatile uint32_t PIO1_5;
  volatile uint32_t PIO1_6;
  volatile uint32_t PIO1_7;
  volatile uint32_t PIO1_8;
  volatile uint32_t PIO1_9;
  volatile uint32_t PIO1_10;
  volatile uint32_t PIO1_11;
  volatile uint32_t PIO1_12;
  volatile uint32_t PIO1_13;
  volatile uint32_t PIO1_14;
  volatile uint32_t PIO1_15;
  volatile uint32_t PIO1_16;
  volatile uint32_t PIO1_17;
} zl_iocon_t;

#define ZL_IOCON ((zl_iocon_t *)0x4001C000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t STAT;
} zl_utick_t;

#define ZL_UTICK ((zl_utick_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0[17];
  volatile uint32_t BODCTRL;
} zl_advsyscon_t;

#define ZL_ADVSYSCON ((zl_advsyscon_t *)0x4002C000u)
typedef struct {
  volatile uint32_t MOD;
  volatile uint32_t TC;
  volatile uint32_t FEED;
  volatile uint32_t TV;
  volatile uint32_t RESERVED_10;
  volatile uint32_t WARNINT;
  volatile uint32_t WINDOW;
} zl_wwdt_t;

#define ZL_WWDT ((zl_wwdt_t *)0x40038000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t MATCH;
  volatile uint32_t COUNT;
  volatile uint32_t WAKE;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x4003C000u)
typedef struct {
  volatile uint32_t RESERVED_0[48];
  volatile uint32_t PINTSEL0;
  volatile uint32_t PINTSEL1;
  volatile uint32_t PINTSEL2;
  volatile uint32_t PINTSEL3;
  volatile uint32_t PINTSEL4;
  volatile uint32_t PINTSEL5;
  volatile uint32_t PINTSEL6;
  volatile uint32_t PINTSEL7;
  volatile uint32_t DMA_ITRIG_INMUX0;
  volatile uint32_t DMA_ITRIG_INMUX1;
  volatile uint32_t DMA_ITRIG_INMUX2;
  volatile uint32_t DMA_ITRIG_INMUX3;
  volatile uint32_t DMA_ITRIG_INMUX4;
  volatile uint32_t DMA_ITRIG_INMUX5;
  volatile uint32_t DMA_ITRIG_INMUX6;
  volatile uint32_t DMA_ITRIG_INMUX7;
  volatile uint32_t DMA_ITRIG_INMUX8;
  volatile uint32_t DMA_ITRIG_INMUX9;
  volatile uint32_t DMA_ITRIG_INMUX10;
  volatile uint32_t DMA_ITRIG_INMUX11;
  volatile uint32_t DMA_ITRIG_INMUX12;
  volatile uint32_t DMA_ITRIG_INMUX13;
  volatile uint32_t DMA_ITRIG_INMUX14;
  volatile uint32_t DMA_ITRIG_INMUX15;
  volatile uint32_t DMA_ITRIG_INMUX16;
  volatile uint32_t DMA_ITRIG_INMUX17;
  volatile uint32_t DMA_ITRIG_INMUX18;
  volatile uint32_t DMA_ITRIG_INMUX19;
  volatile uint32_t DMA_ITRIG_INMUX20;
  volatile uint32_t DMA_ITRIG_INMUX21;
  volatile uint32_t RESERVED_138[2];
  volatile uint32_t DMA_OTRIG_INMUX0;
  volatile uint32_t DMA_OTRIG_INMUX1;
  volatile uint32_t DMA_OTRIG_INMUX2;
  volatile uint32_t DMA_OTRIG_INMUX3;
  volatile uint32_t RESERVED_150[4];
  volatile uint32_t FREQMEAS_REF;
  volatile uint32_t FREQMEAS_TARGET;
} zl_inputmux_t;

#define ZL_INPUTMUX ((zl_inputmux_t *)0x40050000u)
typedef struct {
  volatile uint32_t COMPVAL;
  volatile uint32_t MASK;
  volatile uint32_t CTRL;
  volatile uint32_t COUNTER;
  volatile uint32_t COMPVAL_H;
  volatile uint32_t MASK_H;
  volatile uint32_t RESERVED_18;
  volatile uint32_t COUNTER_H;
} zl_rit_t;

#define ZL_RIT ((zl_rit_t *)0x40070000u)
typedef struct {
  volatile uint32_t INTVAL0;
  volatile uint32_t TIMER0;
  volatile uint32_t CTRL0;
  volatile uint32_t STAT0;
  volatile uint32_t INTVAL1;
  volatile uint32_t TIMER1;
  volatile uint32_t CTRL1;
  volatile uint32_t STAT1;
  volatile uint32_t INTVAL2;
  volatile uint32_t TIMER2;
  volatile uint32_t CTRL2;
  volatile uint32_t STAT2;
  volatile uint32_t INTVAL3;
  volatile uint32_t TIMER3;
  volatile uint32_t CTRL3;
  volatile uint32_t STAT3;
  volatile uint32_t RESERVED_40[44];
  volatile uint32_t MODCFG;
  volatile uint32_t IDLE_CH;
  volatile uint32_t IRQ_FLAG;
} zl_mrt_t;

#define ZL_MRT ((zl_mrt_t *)0x40074000u)
typedef struct {
  volatile uint32_t AYSNCPRESETCTRL;
  volatile uint32_t AYSNCPRESETCTRLSET;
  volatile uint32_t AYSNCPRESETCTRLCLR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t ASYNCAPBCLKCTRL;
  volatile uint32_t ASYNCAPBCLKCTRLSET;
  volatile uint32_t ASYNCAPBCLKCTRLCLR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t ASYNCAPBCLKSELA;
  volatile uint32_t ASYNCAPBCLKSELB;
  volatile uint32_t ASYNCCLKDIV;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t FRGCTRL;
  volatile uint32_t RESERVED_34[4];
  volatile uint32_t BODCTRL;
} zl_asyncsyscon_t;

#define ZL_ASYNCSYSCON ((zl_asyncsyscon_t *)0x40080000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t CTL;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RXDAT;
  volatile uint32_t RXDATSTAT;
  volatile uint32_t TXDAT;
  volatile uint32_t BRG;
  volatile uint32_t INTSTAT;
  volatile uint32_t OSR;
  volatile uint32_t ADDR;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40084000u)
#define ZL_USART1 ((zl_usart0_t *)0x40088000u)
#define ZL_USART2 ((zl_usart0_t *)0x4008C000u)
#define ZL_USART3 ((zl_usart0_t *)0x40090000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t TIMEOUT;
  volatile uint32_t CLKDIV;
  volatile uint32_t INTSTAT;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t MSTCTL;
  volatile uint32_t MSTTIME;
  volatile uint32_t MSTDAT;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t SLVCTL;
  volatile uint32_t SLVDAT;
  volatile uint32_t SLVADR0;
  volatile uint32_t SLVADR1;
  volatile uint32_t SLVADR2;
  volatile uint32_t SLVADR3;
  volatile uint32_t SLVQUAL0;
  volatile uint32_t RESERVED_5C[9];
  volatile uint32_t MONRXDAT;
} zl_i2c0_t;

#define ZL_I2C0 ((zl_i2c0_t *)0x40094000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40098000u)
#define ZL_I2C2 ((zl_i2c0_t *)0x4009C000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t DLY;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RXDAT;
  volatile uint32_t TXDATCTL;
  volatile uint32_t TXDAT;
  volatile uint32_t TXCTL;
  volatile uint32_t DIV;
  volatile uint32_t INTSTAT;
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x400A4000u)
#define ZL_SPI1 ((zl_spi0_t *)0x400A8000u)
#define ZL_CT32B0 ((zl_ct32b2_t *)0x400B4000u)
#define ZL_CT32B1 ((zl_ct32b2_t *)0x400B8000u)

#endif /* ZL_CHIP_REGISTERS_H */
