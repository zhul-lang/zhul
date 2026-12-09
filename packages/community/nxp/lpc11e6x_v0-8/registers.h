/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：LPC11E6x（CPU CM0PLUS，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CONSET;
  volatile uint32_t STAT;
  volatile uint32_t DAT;
  volatile uint32_t ADR0;
  volatile uint32_t SCLH;
  volatile uint32_t SCLL;
  volatile uint32_t CONCLR;
  volatile uint32_t MMCTRL;
  volatile uint32_t ADR1;
  volatile uint32_t ADR2;
  volatile uint32_t ADR3;
  volatile uint32_t DATA_BUFFER;
  volatile uint32_t MASK0;
  volatile uint32_t MASK1;
  volatile uint32_t MASK2;
  volatile uint32_t MASK3;
} zl_i2c0_t;

#define ZL_I2C0 ((zl_i2c0_t *)0x40000000u)
typedef struct {
  volatile uint32_t MOD;
  volatile uint32_t TC;
  volatile uint32_t FEED;
  volatile uint32_t TV;
  volatile uint32_t CLKSEL;
  volatile uint32_t WARNINT;
  volatile uint32_t WINDOW;
} zl_wwdt_t;

#define ZL_WWDT ((zl_wwdt_t *)0x40004000u)
typedef struct {
  union {
    volatile uint32_t RBR;
    volatile uint32_t THR;
    volatile uint32_t DLL;
  };
  union {
    volatile uint32_t DLM;
    volatile uint32_t IER;
  };
  union {
    volatile uint32_t IIR;
    volatile uint32_t FCR;
  };
  volatile uint32_t LCR;
  volatile uint32_t MCR;
  volatile uint32_t LSR;
  volatile uint32_t MSR;
  volatile uint32_t SCR;
  volatile uint32_t ACR;
  volatile uint32_t ICR;
  volatile uint32_t FDR;
  volatile uint32_t OSR;
  volatile uint32_t TER;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t HDEN;
  volatile uint32_t RESERVED_44;
  volatile uint32_t SCICTRL;
  volatile uint32_t RS485CTRL;
  volatile uint32_t RS485ADRMATCH;
  volatile uint32_t RS485DLY;
  volatile uint32_t SYNCCTRL;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40008000u)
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
  volatile uint32_t RESERVED_38;
  volatile uint32_t EMR;
  volatile uint32_t RESERVED_40[12];
  volatile uint32_t CTCR;
  volatile uint32_t PWMC;
} zl_ct16b0_t;

#define ZL_CT16B0 ((zl_ct16b0_t *)0x4000C000u)
#define ZL_CT16B1 ((zl_ct16b0_t *)0x40010000u)
#define ZL_CT32B0 ((zl_ct16b0_t *)0x40014000u)
#define ZL_CT32B1 ((zl_ct16b0_t *)0x40018000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4;
  volatile uint32_t SEQA_CTRL;
  volatile uint32_t SEQB_CTRL;
  volatile uint32_t SEQA_GDAT;
  volatile uint32_t SEQB_GDAT;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t DAT_0_;
  volatile uint32_t DAT_1_;
  volatile uint32_t DAT_2_;
  volatile uint32_t DAT_3_;
  volatile uint32_t DAT_4_;
  volatile uint32_t DAT_5_;
  volatile uint32_t DAT_6_;
  volatile uint32_t DAT_7_;
  volatile uint32_t DAT_8_;
  volatile uint32_t DAT_9_;
  volatile uint32_t DAT_10_;
  volatile uint32_t DAT_11_;
  volatile uint32_t THR0_LOW;
  volatile uint32_t THR1_LOW;
  volatile uint32_t THR0_HIGH;
  volatile uint32_t THR1_HIGH;
  volatile uint32_t CHAN_THRSEL;
  volatile uint32_t INTEN;
  volatile uint32_t FLAGS;
  volatile uint32_t TRM;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x4001C000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40020000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t MATCH;
  volatile uint32_t COUNT;
  volatile uint32_t WAKE;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40024000u)
typedef struct {
  volatile uint32_t DMA_ITRIG_PINMUX_0_;
  volatile uint32_t DMA_ITRIG_PINMUX_1_;
  volatile uint32_t DMA_ITRIG_PINMUX_2_;
  volatile uint32_t DMA_ITRIG_PINMUX_3_;
  volatile uint32_t DMA_ITRIG_PINMUX_4_;
  volatile uint32_t DMA_ITRIG_PINMUX_5_;
  volatile uint32_t DMA_ITRIG_PINMUX_6_;
  volatile uint32_t DMA_ITRIG_PINMUX_7_;
  volatile uint32_t DMA_ITRIG_PINMUX_8_;
  volatile uint32_t DMA_ITRIG_PINMUX_9_;
  volatile uint32_t DMA_ITRIG_PINMUX_10_;
  volatile uint32_t DMA_ITRIG_PINMUX_11_;
  volatile uint32_t DMA_ITRIG_PINMUX_12_;
  volatile uint32_t DMA_ITRIG_PINMUX_13_;
  volatile uint32_t DMA_ITRIG_PINMUX_14_;
  volatile uint32_t DMA_ITRIG_PINMUX_15_;
} zl_dmatrigmux_t;

#define ZL_DMATRIGMUX ((zl_dmatrigmux_t *)0x40028000u)
typedef struct {
  volatile uint32_t PCON;
  volatile uint32_t GPREG0;
  volatile uint32_t GPREG1;
  volatile uint32_t GPREG2;
  volatile uint32_t GPREG3;
  volatile uint32_t GPREG4;
} zl_pmu_t;

#define ZL_PMU ((zl_pmu_t *)0x40038000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t FLASHCFG;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t FMSSTART;
  volatile uint32_t FMSSTOP;
  volatile uint32_t RESERVED_28;
  volatile uint32_t FMSW0;
} zl_flashctrl_t;

#define ZL_FLASHCTRL ((zl_flashctrl_t *)0x4003C000u)
typedef struct {
  volatile uint32_t CR0;
  volatile uint32_t CR1;
  volatile uint32_t DR;
  volatile uint32_t SR;
  volatile uint32_t CPSR;
  volatile uint32_t IMSC;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
} zl_ssp0_t;

#define ZL_SSP0 ((zl_ssp0_t *)0x40040000u)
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
  volatile uint32_t PIO1_18;
  volatile uint32_t PIO1_19;
  volatile uint32_t PIO1_20;
  volatile uint32_t PIO1_21;
  volatile uint32_t PIO1_22;
  volatile uint32_t PIO1_23;
  volatile uint32_t PIO1_24;
  volatile uint32_t PIO1_25;
  volatile uint32_t PIO1_26;
  volatile uint32_t PIO1_27;
  volatile uint32_t PIO1_28;
  volatile uint32_t PIO1_29;
  volatile uint32_t PIO1_30;
  volatile uint32_t PIO1_31;
  volatile uint32_t RESERVED_E0[4];
  volatile uint32_t PIO2_0;
  volatile uint32_t PIO2_1;
  volatile uint32_t RESERVED_F8;
  volatile uint32_t PIO2_2;
  volatile uint32_t PIO2_3;
  volatile uint32_t PIO2_4;
  volatile uint32_t PIO2_5;
  volatile uint32_t PIO2_6;
  volatile uint32_t PIO2_7;
  volatile uint32_t PIO2_8;
  volatile uint32_t PIO2_9;
  volatile uint32_t PIO2_10;
  volatile uint32_t PIO2_11;
  volatile uint32_t PIO2_12;
  volatile uint32_t PIO2_13;
  volatile uint32_t PIO2_14;
  volatile uint32_t PIO2_15;
  volatile uint32_t PIO2_16;
  volatile uint32_t PIO2_17;
  volatile uint32_t PIO2_18;
  volatile uint32_t PIO2_19;
  volatile uint32_t PIO2_20;
  volatile uint32_t PIO2_21;
  volatile uint32_t PIO2_22;
  volatile uint32_t PIO2_23;
} zl_iocon_t;

#define ZL_IOCON ((zl_iocon_t *)0x40044000u)
typedef struct {
  volatile uint32_t SYSMEMREMAP;
  volatile uint32_t PRESETCTRL;
  volatile uint32_t SYSPLLCTRL;
  volatile uint32_t SYSPLLSTAT;
  volatile uint32_t RESERVED_10[3];
  volatile uint32_t RTCOSCCTRL;
  volatile uint32_t SYSOSCCTRL;
  volatile uint32_t WDTOSCCTRL;
  volatile uint32_t IRCCTRL;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SYSRSTSTAT;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t SYSPLLCLKSEL;
  volatile uint32_t SYSPLLCLKUEN;
  volatile uint32_t RESERVED_48[10];
  volatile uint32_t MAINCLKSEL;
  volatile uint32_t MAINCLKUEN;
  volatile uint32_t SYSAHBCLKDIV;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t SYSAHBCLKCTRL;
  volatile uint32_t RESERVED_84[4];
  volatile uint32_t SSP0CLKDIV;
  volatile uint32_t USART0CLKDIV;
  volatile uint32_t SSP1CLKDIV;
  volatile uint32_t FRGCLKDIV;
  volatile uint32_t RESERVED_A4[15];
  volatile uint32_t CLKOUTSEL;
  volatile uint32_t CLKOUTUEN;
  volatile uint32_t CLKOUTDIV;
  volatile uint32_t RESERVED_EC;
  volatile uint32_t UARTFRGDIV;
  volatile uint32_t UARTFRGMULT;
  volatile uint32_t RESERVED_F8;
  volatile uint32_t EXTTRACECMD;
  volatile uint32_t PIOPORCAP0;
  volatile uint32_t PIOPORCAP1;
  volatile uint32_t PIOPORCAP2;
  volatile uint32_t RESERVED_10C[10];
  volatile uint32_t IOCONCLKDIV6;
  volatile uint32_t IOCONCLKDIV5;
  volatile uint32_t IOCONCLKDIV4;
  volatile uint32_t IOCONCLKDIV3;
  volatile uint32_t IOCONCLKDIV2;
  volatile uint32_t IOCONCLKDIV1;
  volatile uint32_t IOCONCLKDIV0;
  volatile uint32_t BODCTRL;
  volatile uint32_t SYSTCKCAL;
  volatile uint32_t RESERVED_158[6];
  volatile uint32_t IRQLATENCY;
  volatile uint32_t NMISRC;
  volatile uint32_t PINTSEL0;
  volatile uint32_t PINTSEL1;
  volatile uint32_t PINTSEL2;
  volatile uint32_t PINTSEL3;
  volatile uint32_t PINTSEL4;
  volatile uint32_t PINTSEL5;
  volatile uint32_t PINTSEL6;
  volatile uint32_t PINTSEL7;
  volatile uint32_t RESERVED_198[27];
  volatile uint32_t STARTERP0;
  volatile uint32_t RESERVED_208[3];
  volatile uint32_t STARTERP1;
  volatile uint32_t RESERVED_218[6];
  volatile uint32_t PDSLEEPCFG;
  volatile uint32_t PDAWAKECFG;
  volatile uint32_t PDRUNCFG;
  volatile uint32_t RESERVED_23C[110];
  volatile uint32_t DEVICE_ID;
} zl_syscon_t;

#define ZL_SYSCON ((zl_syscon_t *)0x40048000u)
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
} zl_usart4_t;

#define ZL_USART4 ((zl_usart4_t *)0x4004C000u)
#define ZL_SSP1 ((zl_ssp0_t *)0x40058000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t PORT_POL_0_;
  volatile uint32_t PORT_POL_1_;
  volatile uint32_t PORT_POL_2_;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t PORT_ENA_0_;
  volatile uint32_t PORT_ENA_1_;
  volatile uint32_t PORT_ENA_2_;
} zl_gint0_t;

#define ZL_GINT0 ((zl_gint0_t *)0x4005C000u)
#define ZL_GINT1 ((zl_gint0_t *)0x40060000u)
#define ZL_USART1 ((zl_usart4_t *)0x4006C000u)
#define ZL_USART2 ((zl_usart4_t *)0x40070000u)
#define ZL_USART3 ((zl_usart4_t *)0x40074000u)
typedef struct {
  volatile uint32_t MODE;
  volatile uint32_t SEED;
  union {
    volatile uint32_t SUM;
    volatile uint32_t WR_DATA;
  };
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x50000000u)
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
} zl_dma_t;

#define ZL_DMA ((zl_dma_t *)0x50004000u)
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
  volatile uint32_t RESERVED_114[59];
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
  volatile uint32_t RESERVED_214[59];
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
  volatile uint32_t RESERVED_330[116];
  volatile uint32_t OUT0_SET;
  volatile uint32_t OUT0_CLR;
  volatile uint32_t OUT1_SET;
  volatile uint32_t OUT1_CLR;
  volatile uint32_t OUT2_SET;
  volatile uint32_t OUT2_CLR;
  volatile uint32_t OUT3_SET;
  volatile uint32_t OUT3_CLR;
} zl_sct0_t;

#define ZL_SCT0 ((zl_sct0_t *)0x5000C000u)
#define ZL_SCT1 ((zl_sct0_t *)0x5000E000u)
typedef struct {
  volatile uint32_t RESERVED_0[1024];
  volatile uint32_t W_0_;
  volatile uint32_t W_1_;
  volatile uint32_t W_2_;
  volatile uint32_t W_3_;
  volatile uint32_t W_4_;
  volatile uint32_t W_5_;
  volatile uint32_t W_6_;
  volatile uint32_t W_7_;
  volatile uint32_t W_8_;
  volatile uint32_t W_9_;
  volatile uint32_t W_10_;
  volatile uint32_t W_11_;
  volatile uint32_t W_12_;
  volatile uint32_t W_13_;
  volatile uint32_t W_14_;
  volatile uint32_t W_15_;
  volatile uint32_t W_16_;
  volatile uint32_t W_17_;
  volatile uint32_t W_18_;
  volatile uint32_t W_19_;
  volatile uint32_t W_20_;
  volatile uint32_t W_21_;
  volatile uint32_t W_22_;
  volatile uint32_t W_23_;
  volatile uint32_t W_24_;
  volatile uint32_t W_25_;
  volatile uint32_t W_26_;
  volatile uint32_t W_27_;
  volatile uint32_t W_28_;
  volatile uint32_t W_29_;
  volatile uint32_t W_30_;
  volatile uint32_t W_31_;
  volatile uint32_t W_32_;
  volatile uint32_t W_33_;
  volatile uint32_t W_34_;
  volatile uint32_t W_35_;
  volatile uint32_t W_36_;
  volatile uint32_t W_37_;
  volatile uint32_t W_38_;
  volatile uint32_t W_39_;
  volatile uint32_t W_40_;
  volatile uint32_t W_41_;
  volatile uint32_t W_42_;
  volatile uint32_t W_43_;
  volatile uint32_t W_44_;
  volatile uint32_t W_45_;
  volatile uint32_t W_46_;
  volatile uint32_t W_47_;
  volatile uint32_t W_48_;
  volatile uint32_t W_49_;
  volatile uint32_t W_50_;
  volatile uint32_t W_51_;
  volatile uint32_t W_52_;
  volatile uint32_t W_53_;
  volatile uint32_t W_54_;
  volatile uint32_t W_55_;
  volatile uint32_t W_56_;
  volatile uint32_t W_57_;
  volatile uint32_t W_58_;
  volatile uint32_t W_59_;
  volatile uint32_t W_60_;
  volatile uint32_t W_61_;
  volatile uint32_t W_62_;
  volatile uint32_t W_63_;
  volatile uint32_t W_64_;
  volatile uint32_t W_65_;
  volatile uint32_t W_66_;
  volatile uint32_t W_67_;
  volatile uint32_t W_68_;
  volatile uint32_t W_69_;
  volatile uint32_t W_70_;
  volatile uint32_t W_71_;
  volatile uint32_t W_72_;
  volatile uint32_t W_73_;
  volatile uint32_t W_74_;
  volatile uint32_t W_75_;
  volatile uint32_t W_76_;
  volatile uint32_t W_77_;
  volatile uint32_t W_78_;
  volatile uint32_t W_79_;
  volatile uint32_t W_80_;
  volatile uint32_t W_81_;
  volatile uint32_t W_82_;
  volatile uint32_t W_83_;
  volatile uint32_t W_84_;
  volatile uint32_t W_85_;
  volatile uint32_t W_86_;
  volatile uint32_t W_87_;
  volatile uint32_t RESERVED_1160[936];
  volatile uint32_t DIR_0_;
  volatile uint32_t DIR_1_;
  volatile uint32_t DIR_2_;
  volatile uint32_t RESERVED_200C[29];
  volatile uint32_t MASK_0_;
  volatile uint32_t MASK_1_;
  volatile uint32_t MASK_2_;
  volatile uint32_t RESERVED_208C[29];
  volatile uint32_t PIN_0_;
  volatile uint32_t PIN_1_;
  volatile uint32_t PIN_2_;
  volatile uint32_t RESERVED_210C[29];
  volatile uint32_t MPIN_0_;
  volatile uint32_t MPIN_1_;
  volatile uint32_t MPIN_2_;
  volatile uint32_t RESERVED_218C[29];
  volatile uint32_t SET_0_;
  volatile uint32_t SET_1_;
  volatile uint32_t SET_2_;
  volatile uint32_t RESERVED_220C[29];
  volatile uint32_t CLR_0_;
  volatile uint32_t CLR_1_;
  volatile uint32_t CLR_2_;
  volatile uint32_t RESERVED_228C[29];
  volatile uint32_t NOT_0_;
  volatile uint32_t NOT_1_;
  volatile uint32_t NOT_2_;
} zl_gpio_port_t;

/* GPIO_PORT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   B_0_@0x0(8 位)、B_1_@0x1(8 位)、B_2_@0x2(8 位)、B_3_@0x3(8 位)、B_4_@0x4(8 位)、B_5_@0x5(8 位)、B_6_@0x6(8 位)、B_7_@0x7(8 位)、B_8_@0x8(8 位)、B_9_@0x9(8 位)、B_10_@0xA(8 位)、B_11_@0xB(8 位)、B_12_@0xC(8 位)、B_13_@0xD(8 位)、B_14_@0xE(8 位)、B_15_@0xF(8 位)、B_16_@0x10(8 位)、B_17_@0x11(8 位)、B_18_@0x12(8 位)、B_19_@0x13(8 位)、B_20_@0x14(8 位)、B_21_@0x15(8 位)、B_22_@0x16(8 位)、B_23_@0x17(8 位)、B_24_@0x18(8 位)、B_25_@0x19(8 位)、B_26_@0x1A(8 位)、B_27_@0x1B(8 位)、B_28_@0x1C(8 位)、B_29_@0x1D(8 位)、B_30_@0x1E(8 位)、B_31_@0x1F(8 位)、B_32_@0x20(8 位)、B_33_@0x21(8 位)、B_34_@0x22(8 位)、B_35_@0x23(8 位)、B_36_@0x24(8 位)、B_37_@0x25(8 位)、B_38_@0x26(8 位)、B_39_@0x27(8 位)、B_40_@0x28(8 位)、B_41_@0x29(8 位)、B_42_@0x2A(8 位)、B_43_@0x2B(8 位)、B_44_@0x2C(8 位)、B_45_@0x2D(8 位)、B_46_@0x2E(8 位)、B_47_@0x2F(8 位)、B_48_@0x30(8 位)、B_49_@0x31(8 位)、B_50_@0x32(8 位)、B_51_@0x33(8 位)、B_52_@0x34(8 位)、B_53_@0x35(8 位)、B_54_@0x36(8 位)、B_55_@0x37(8 位)、B_56_@0x38(8 位)、B_57_@0x39(8 位)、B_58_@0x3A(8 位)、B_59_@0x3B(8 位)、B_60_@0x3C(8 位)、B_61_@0x3D(8 位)、B_62_@0x3E(8 位)、B_63_@0x3F(8 位)、B_64_@0x40(8 位)、B_65_@0x41(8 位)、B_66_@0x42(8 位)、B_67_@0x43(8 位)、B_68_@0x44(8 位)、B_69_@0x45(8 位)、B_70_@0x46(8 位)、B_71_@0x47(8 位)、B_72_@0x48(8 位)、B_73_@0x49(8 位)、B_74_@0x4A(8 位)、B_75_@0x4B(8 位)、B_76_@0x4C(8 位)、B_77_@0x4D(8 位)、B_78_@0x4E(8 位)、B_79_@0x4F(8 位)、B_80_@0x50(8 位)、B_81_@0x51(8 位)、B_82_@0x52(8 位)、B_83_@0x53(8 位)、B_84_@0x54(8 位)、B_85_@0x55(8 位)、B_86_@0x56(8 位)、B_87_@0x57(8 位)
 */
#define ZL_GPIO_PORT ((zl_gpio_port_t *)0xA0000000u)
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

#define ZL_PINT ((zl_pint_t *)0xA0004000u)

#endif /* ZL_CHIP_REGISTERS_H */
