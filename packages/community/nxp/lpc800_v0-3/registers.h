/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：LPC800（CPU CM0，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t MOD;
  volatile uint32_t TC;
  volatile uint32_t FEED;
  volatile uint32_t TV;
  volatile uint32_t RESERVED_10;
  volatile uint32_t WARNINT;
  volatile uint32_t WINDOW;
} zl_wwdt_t;

#define ZL_WWDT ((zl_wwdt_t *)0x40000000u)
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
  volatile uint32_t RESERVED_40[45];
  volatile uint32_t IDLE_CH;
  volatile uint32_t IRQ_FLAG;
} zl_mrt_t;

#define ZL_MRT ((zl_mrt_t *)0x40004000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4[2];
  volatile uint32_t COUNT;
} zl_wkt_t;

#define ZL_WKT ((zl_wkt_t *)0x40008000u)
typedef struct {
  volatile uint32_t PINASSIGN0;
  volatile uint32_t PINASSIGN1;
  volatile uint32_t PINASSIGN2;
  volatile uint32_t PINASSIGN3;
  volatile uint32_t PINASSIGN4;
  volatile uint32_t PINASSIGN5;
  volatile uint32_t PINASSIGN6;
  volatile uint32_t PINASSIGN7;
  volatile uint32_t PINASSIGN8;
  volatile uint32_t RESERVED_24[103];
  volatile uint32_t PINENABLE0;
} zl_swm_t;

#define ZL_SWM ((zl_swm_t *)0x4000C000u)
typedef struct {
  volatile uint32_t PCON;
  volatile uint32_t GPREG0;
  volatile uint32_t GPREG1;
  volatile uint32_t GPREG2;
  volatile uint32_t GPREG3;
  volatile uint32_t DPDCTRL;
} zl_pmu_t;

#define ZL_PMU ((zl_pmu_t *)0x40020000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t LAD;
} zl_cmp_t;

#define ZL_CMP ((zl_cmp_t *)0x40024000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t FLASHCFG;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t FMSSTART;
  volatile uint32_t FMSSTOP;
  volatile uint32_t RESERVED_28;
  volatile uint32_t FMSW0;
} zl_flashctrl_t;

#define ZL_FLASHCTRL ((zl_flashctrl_t *)0x40040000u)
typedef struct {
  volatile uint32_t PIO0_17;
  volatile uint32_t PIO0_13;
  volatile uint32_t PIO0_12;
  volatile uint32_t PIO0_5;
  volatile uint32_t PIO0_4;
  volatile uint32_t PIO0_3;
  volatile uint32_t PIO0_2;
  volatile uint32_t PIO0_11;
  volatile uint32_t PIO0_10;
  volatile uint32_t PIO0_16;
  volatile uint32_t PIO0_15;
  volatile uint32_t PIO0_1;
  volatile uint32_t RESERVED_30;
  volatile uint32_t PIO0_9;
  volatile uint32_t PIO0_8;
  volatile uint32_t PIO0_7;
  volatile uint32_t PIO0_6;
  volatile uint32_t PIO0_0;
  volatile uint32_t PIO0_14;
} zl_iocon_t;

#define ZL_IOCON ((zl_iocon_t *)0x40044000u)
typedef struct {
  volatile uint32_t SYSMEMREMAP;
  volatile uint32_t PRESETCTRL;
  volatile uint32_t SYSPLLCTRL;
  volatile uint32_t SYSPLLSTAT;
  volatile uint32_t RESERVED_10[4];
  volatile uint32_t SYSOSCCTRL;
  volatile uint32_t WDTOSCCTRL;
  volatile uint32_t RESERVED_28[2];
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
  volatile uint32_t UARTCLKDIV;
  volatile uint32_t RESERVED_98[18];
  volatile uint32_t CLKOUTSEL;
  volatile uint32_t CLKOUTUEN;
  volatile uint32_t CLKOUTDIV;
  volatile uint32_t RESERVED_EC;
  volatile uint32_t UARTFRGDIV;
  volatile uint32_t UARTFRGMULT;
  volatile uint32_t RESERVED_F8;
  volatile uint32_t EXTTRACECMD;
  volatile uint32_t PIOPORCAP0;
  volatile uint32_t RESERVED_104[12];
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
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t TIMEOUT;
  volatile uint32_t DIV;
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
} zl_i2c_t;

#define ZL_I2C ((zl_i2c_t *)0x40050000u)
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

#define ZL_SPI0 ((zl_spi0_t *)0x40058000u)
#define ZL_SPI1 ((zl_spi0_t *)0x4005C000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t CTRL;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RXDATA;
  volatile uint32_t RXDATASTAT;
  volatile uint32_t TXDATA;
  volatile uint32_t BRG;
  volatile uint32_t INTSTAT;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40064000u)
#define ZL_USART1 ((zl_usart0_t *)0x40068000u)
#define ZL_USART2 ((zl_usart0_t *)0x4006C000u)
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
  volatile uint32_t RESERVED_5C[37];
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
} zl_sct_t;

#define ZL_SCT ((zl_sct_t *)0x50004000u)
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
  volatile uint32_t RESERVED_1048[1006];
  volatile uint32_t DIR0;
  volatile uint32_t RESERVED_2004[31];
  volatile uint32_t MASK0;
  volatile uint32_t RESERVED_2084[31];
  volatile uint32_t PIN0;
  volatile uint32_t RESERVED_2104[31];
  volatile uint32_t MPIN0;
  volatile uint32_t RESERVED_2184[31];
  volatile uint32_t SET0;
  volatile uint32_t RESERVED_2204[31];
  volatile uint32_t CLR0;
  volatile uint32_t RESERVED_2284[31];
  volatile uint32_t NOT0;
} zl_gpio_port_t;

/* GPIO_PORT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   B0@0x0(8 位)、B1@0x1(8 位)、B2@0x2(8 位)、B3@0x3(8 位)、B4@0x4(8 位)、B5@0x5(8 位)、B6@0x6(8 位)、B7@0x7(8 位)、B8@0x8(8 位)、B9@0x9(8 位)、B10@0xA(8 位)、B11@0xB(8 位)、B12@0xC(8 位)、B13@0xD(8 位)、B14@0xE(8 位)、B15@0xF(8 位)、B16@0x10(8 位)、B17@0x11(8 位)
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
} zl_pin_int_t;

#define ZL_PIN_INT ((zl_pin_int_t *)0xA0004000u)

#endif /* ZL_CHIP_REGISTERS_H */
