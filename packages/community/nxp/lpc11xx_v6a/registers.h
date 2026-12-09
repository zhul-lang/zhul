/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：LPC111x_LPC11Cxx（CPU CM0，优先级位宽 2） */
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
} zl_i2c_t;

#define ZL_I2C ((zl_i2c_t *)0x40000000u)
typedef struct {
  volatile uint32_t WDMOD;
  volatile uint32_t WDTC;
  volatile uint32_t WDFEED;
  volatile uint32_t WDTV;
  volatile uint32_t RESERVED_10;
  volatile uint32_t WDWARNINT;
  volatile uint32_t WDWINDOW;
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
  volatile uint32_t RESERVED_24;
  volatile uint32_t FDR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t TER;
  volatile uint32_t RESERVED_34[6];
  volatile uint32_t RS485CTRL;
  volatile uint32_t RS485ADRMATCH;
  volatile uint32_t RS485DLY;
} zl_uart_t;

#define ZL_UART ((zl_uart_t *)0x40008000u)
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
  volatile uint32_t RESERVED_34[2];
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
  volatile uint32_t CR;
  volatile uint32_t GDR;
  volatile uint32_t RESERVED_8;
  volatile uint32_t INTEN;
  volatile uint32_t DR0;
  volatile uint32_t DR1;
  volatile uint32_t DR2;
  volatile uint32_t DR3;
  volatile uint32_t DR4;
  volatile uint32_t DR5;
  volatile uint32_t DR6;
  volatile uint32_t DR7;
  volatile uint32_t STAT;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x4001C000u)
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
  volatile uint32_t FMSW1;
  volatile uint32_t FMSW2;
  volatile uint32_t FMSW3;
  volatile uint32_t RESERVED_3C[1001];
  volatile uint32_t FMSTAT;
  volatile uint32_t RESERVED_FE4;
  volatile uint32_t FMSTATCLR;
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
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x40040000u)
typedef struct {
  volatile uint32_t IOCON_PIO2_6;
  volatile uint32_t RESERVED_4;
  volatile uint32_t IOCON_PIO2_0;
  volatile uint32_t IOCON_RESET_PIO0_0;
  volatile uint32_t IOCON_PIO0_1;
  volatile uint32_t IOCON_PIO1_8;
  volatile uint32_t IOCON_SSEL1_LOC;
  volatile uint32_t IOCON_PIO0_2;
  volatile uint32_t IOCON_PIO2_7;
  volatile uint32_t IOCON_PIO2_8;
  volatile uint32_t IOCON_PIO2_1;
  volatile uint32_t IOCON_PIO0_3;
  volatile uint32_t IOCON_PIO0_4;
  volatile uint32_t IOCON_PIO0_5;
  volatile uint32_t IOCON_PIO1_9;
  volatile uint32_t IOCON_PIO3_4;
  volatile uint32_t IOCON_PIO2_4;
  volatile uint32_t IOCON_PIO2_5;
  volatile uint32_t IOCON_PIO3_5;
  volatile uint32_t IOCON_PIO0_6;
  volatile uint32_t IOCON_PIO0_7;
  volatile uint32_t IOCON_PIO2_9;
  volatile uint32_t IOCON_PIO2_10;
  volatile uint32_t IOCON_PIO2_2;
  volatile uint32_t IOCON_PIO0_8;
  volatile uint32_t IOCON_PIO0_9;
  volatile uint32_t IOCON_SWCLK_PIO0_10;
  volatile uint32_t IOCON_PIO1_10;
  volatile uint32_t IOCON_PIO2_11;
  volatile uint32_t IOCON_R_PIO0_11;
  volatile uint32_t IOCON_R_PIO1_0;
  volatile uint32_t IOCON_R_PIO1_1;
  volatile uint32_t IOCON_R_PIO1_2;
  volatile uint32_t IOCON_PIO3_0;
  volatile uint32_t IOCON_PIO3_1;
  volatile uint32_t IOCON_PIO2_3;
  volatile uint32_t IOCON_SWDIO_PIO1_3;
  volatile uint32_t IOCON_PIO1_4;
  volatile uint32_t IOCON_PIO1_11;
  volatile uint32_t IOCON_PIO3_2;
  volatile uint32_t IOCON_PIO1_5;
  volatile uint32_t IOCON_PIO1_6;
  volatile uint32_t IOCON_PIO1_7;
  volatile uint32_t IOCON_PIO3_3;
  volatile uint32_t IOCON_SCK0_LOC;
  volatile uint32_t IOCON_DSR_LOC;
  volatile uint32_t IOCON_DCD_LOC;
  volatile uint32_t IOCON_RI_LOC;
  volatile uint32_t IOCON_CT16B0_CAP0_LOC;
  volatile uint32_t IOCON_SCK1_LOC;
  volatile uint32_t IOCON_MISO1_LOC;
  volatile uint32_t IOCON_MOSI1_LOC;
  volatile uint32_t IOCON_CT32B0_CAP0_LOC;
  volatile uint32_t IOCON_RXD_LOC;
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
  volatile uint32_t UARTCLKDIV;
  volatile uint32_t SSP1CLKDIV;
  volatile uint32_t RESERVED_A0[12];
  volatile uint32_t WDTCLKSEL;
  volatile uint32_t WDTCLKUEN;
  volatile uint32_t WDTCLKDIV;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t CLKOUTCLKSEL;
  volatile uint32_t CLKOUTUEN;
  volatile uint32_t CLKOUTCLKDIV;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t PIOPORCAP0;
  volatile uint32_t PIOPORCAP1;
  volatile uint32_t RESERVED_108[18];
  volatile uint32_t BODCTRL;
  volatile uint32_t SYSTCKCAL;
  volatile uint32_t RESERVED_158[7];
  volatile uint32_t NMISRC;
  volatile uint32_t RESERVED_178[34];
  volatile uint32_t STARTAPRP0;
  volatile uint32_t STARTERP0;
  volatile uint32_t STARTRSRP0CLR;
  volatile uint32_t STARTSRP0;
  volatile uint32_t RESERVED_210[8];
  volatile uint32_t PDSLEEPCFG;
  volatile uint32_t PDAWAKECFG;
  volatile uint32_t PDRUNCFG;
  volatile uint32_t RESERVED_23C[110];
  volatile uint32_t DEVICE_ID;
} zl_syscon_t;

#define ZL_SYSCON ((zl_syscon_t *)0x40048000u)
typedef struct {
  volatile uint32_t CANCNTL;
  volatile uint32_t CANSTAT;
  volatile uint32_t CANEC;
  volatile uint32_t CANBT;
  volatile uint32_t CANINT;
  volatile uint32_t CANTEST;
  volatile uint32_t CANBRPE;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CANIF1_CMDREQ;
  union {
    volatile uint32_t CANIF1_CMDMSK_W;
    volatile uint32_t CANIF1_CMDMSK_R;
  };
  volatile uint32_t CANIF1_MSK1;
  volatile uint32_t CANIF1_MSK2;
  volatile uint32_t CANIF1_ARB1;
  volatile uint32_t CANIF1_ARB2;
  volatile uint32_t CANIF1_MCTRL;
  volatile uint32_t CANIF1_DA1;
  volatile uint32_t CANIF1_DA2;
  volatile uint32_t CANIF1_DB1;
  volatile uint32_t CANIF1_DB2;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t CANIF2_CMDREQ;
  union {
    volatile uint32_t CANIF2_CMDMSK_W;
    volatile uint32_t CANIF2_CMDMSK_R;
  };
  volatile uint32_t CANIF2_MSK1;
  volatile uint32_t CANIF2_MSK2;
  volatile uint32_t CANIF2_ARB1;
  volatile uint32_t CANIF2_ARB2;
  volatile uint32_t CANIF2_MCTRL;
  volatile uint32_t CANIF2_DA1;
  volatile uint32_t CANIF2_DA2;
  volatile uint32_t CANIF2_DB1;
  volatile uint32_t CANIF2_DB2;
  volatile uint32_t RESERVED_AC[21];
  volatile uint32_t CANTXREQ1;
  volatile uint32_t CANTXREQ2;
  volatile uint32_t RESERVED_108[6];
  volatile uint32_t CANND1;
  volatile uint32_t CANND2;
  volatile uint32_t RESERVED_128[6];
  volatile uint32_t CANIR1;
  volatile uint32_t CANIR2;
  volatile uint32_t RESERVED_148[6];
  volatile uint32_t CANMSGV1;
  volatile uint32_t CANMSGV2;
  volatile uint32_t RESERVED_168[6];
  volatile uint32_t CANCLKDIV;
} zl_c_can_t;

#define ZL_C_CAN ((zl_c_can_t *)0x40050000u)
#define ZL_SPI1 ((zl_spi0_t *)0x40058000u)
typedef struct {
  volatile uint32_t RESERVED_0[4095];
  volatile uint32_t DATA;
  volatile uint32_t RESERVED_4000[4096];
  volatile uint32_t DIR;
  volatile uint32_t IS;
  volatile uint32_t IBE;
  volatile uint32_t IEV;
  volatile uint32_t IE;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t IC;
} zl_gpio0_t;

#define ZL_GPIO0 ((zl_gpio0_t *)0x50000000u)
#define ZL_GPIO1 ((zl_gpio0_t *)0x50010000u)
#define ZL_GPIO2 ((zl_gpio0_t *)0x50020000u)
#define ZL_GPIO3 ((zl_gpio0_t *)0x50030000u)

#endif /* ZL_CHIP_REGISTERS_H */
