/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：LPC1102_04（CPU CM0，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
  volatile uint32_t RESERVED_10;
  volatile uint32_t LSR;
  volatile uint32_t RESERVED_18;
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
  volatile uint32_t RESERVED_28[5];
  volatile uint32_t EMR;
  volatile uint32_t RESERVED_40[13];
  volatile uint32_t PWMC;
} zl_ct16b0_t;

#define ZL_CT16B0 ((zl_ct16b0_t *)0x4000C000u)
#define ZL_CT16B1 ((zl_ct16b0_t *)0x40010000u)
#define ZL_CT32B0 ((zl_ct16b0_t *)0x40014000u)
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
  volatile uint32_t RESERVED_30[3];
  volatile uint32_t EMR;
  volatile uint32_t RESERVED_40[12];
  volatile uint32_t CTCR;
  volatile uint32_t PWMC;
} zl_ct32b1_t;

#define ZL_CT32B1 ((zl_ct32b1_t *)0x40018000u)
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
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t STAT;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x4001C000u)
typedef struct {
  volatile uint32_t PCON;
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
  volatile uint32_t RESERVED_0[3];
  volatile uint32_t RESET_PIO0_0;
  volatile uint32_t IOCON_PIO0_1;
  volatile uint32_t RESERVED_14[14];
  volatile uint32_t IOCON_PIO0_6;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t PIO0_8;
  volatile uint32_t PIO0_9;
  volatile uint32_t SWCLK_PIO0_10;
  volatile uint32_t RESERVED_6C[2];
  volatile uint32_t R_PIO0_11;
  volatile uint32_t R_PIO1_0;
  volatile uint32_t R_PIO1_1;
  volatile uint32_t R_PIO1_2;
  volatile uint32_t RESERVED_84[3];
  volatile uint32_t SWDIO_PIO1_3;
  volatile uint32_t RESERVED_94[4];
  volatile uint32_t PIO1_6;
  volatile uint32_t PIO1_7;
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
  volatile uint32_t RESERVED_9C[13];
  volatile uint32_t WDTCLKSEL;
  volatile uint32_t WDTCLKUEN;
  volatile uint32_t WDTCLKDIV;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t CLKOUTCLKSEL;
  volatile uint32_t CLKOUTUEN;
  volatile uint32_t CLKOUTCLKDIV;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t PIOPORCAP0;
  volatile uint32_t RESERVED_104[19];
  volatile uint32_t BODCTRL;
  volatile uint32_t SYSTCKCAL;
  volatile uint32_t RESERVED_158[42];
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
  volatile uint32_t RESERVED_0[4094];
  volatile uint32_t DATA;
  volatile uint32_t RESERVED_3FFC[4097];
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

#endif /* ZL_CHIP_REGISTERS_H */
