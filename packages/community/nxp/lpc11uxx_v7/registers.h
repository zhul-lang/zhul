/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：LPC11Uxx（CPU CM0，优先级位宽 2） */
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
} zl_usart_t;

#define ZL_USART ((zl_usart_t *)0x40008000u)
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
  volatile uint32_t RESERVED_30;
  volatile uint32_t CR1;
  volatile uint32_t RESERVED_38;
  volatile uint32_t EMR;
  volatile uint32_t RESERVED_40[12];
  volatile uint32_t CTCR;
  volatile uint32_t PWMC;
} zl_ct16b0_t;

#define ZL_CT16B0 ((zl_ct16b0_t *)0x4000C000u)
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
} zl_ct16b1_t;

#define ZL_CT16B1 ((zl_ct16b1_t *)0x40010000u)
#define ZL_CT32B0 ((zl_ct16b0_t *)0x40014000u)
#define ZL_CT32B1 ((zl_ct16b1_t *)0x40018000u)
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
  volatile uint32_t RESERVED_3C[24];
  volatile uint32_t EEMSSTART;
  volatile uint32_t EEMSSTOP;
  volatile uint32_t EEMSSIG;
  volatile uint32_t RESERVED_A8[974];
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
} zl_ssp0_t;

#define ZL_SSP0 ((zl_ssp0_t *)0x40040000u)
typedef struct {
  volatile uint32_t RESET_PIO0_0;
  volatile uint32_t PIO0_1;
  volatile uint32_t PIO0_2;
  volatile uint32_t PIO0_3;
  volatile uint32_t PIO0_4;
  volatile uint32_t PIO0_5;
  volatile uint32_t PIO0_6;
  volatile uint32_t PIO0_7;
  volatile uint32_t PIO0_8;
  volatile uint32_t PIO0_9;
  volatile uint32_t SWCLK_PIO0_10;
  volatile uint32_t TDI_PIO0_11;
  volatile uint32_t TMS_PIO0_12;
  volatile uint32_t TDO_PIO0_13;
  volatile uint32_t TRST_PIO0_14;
  volatile uint32_t SWDIO_PIO0_15;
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
  volatile uint32_t RESERVED_D8;
  volatile uint32_t PIO1_31;
} zl_iocon_t;

#define ZL_IOCON ((zl_iocon_t *)0x40044000u)
typedef struct {
  volatile uint32_t SYSMEMREMAP;
  volatile uint32_t PRESETCTRL;
  volatile uint32_t SYSPLLCTRL;
  volatile uint32_t SYSPLLSTAT;
  volatile uint32_t USBPLLCTRL;
  volatile uint32_t USBPLLSTAT;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t SYSOSCCTRL;
  volatile uint32_t WDTOSCCTRL;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t SYSRSTSTAT;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t SYSPLLCLKSEL;
  volatile uint32_t SYSPLLCLKUEN;
  volatile uint32_t USBPLLCLKSEL;
  volatile uint32_t USBPLLCLKUEN;
  volatile uint32_t RESERVED_50[8];
  volatile uint32_t MAINCLKSEL;
  volatile uint32_t MAINCLKUEN;
  volatile uint32_t SYSAHBCLKDIV;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t SYSAHBCLKCTRL;
  volatile uint32_t RESERVED_84[4];
  volatile uint32_t SSP0CLKDIV;
  volatile uint32_t UARTCLKDIV;
  volatile uint32_t SSP1CLKDIV;
  volatile uint32_t RESERVED_A0[8];
  volatile uint32_t USBCLKSEL;
  volatile uint32_t USBCLKUEN;
  volatile uint32_t USBCLKDIV;
  volatile uint32_t RESERVED_CC[5];
  volatile uint32_t CLKOUTSEL;
  volatile uint32_t CLKOUTUEN;
  volatile uint32_t CLKOUTDIV;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t PIOPORCAP0;
  volatile uint32_t PIOPORCAP1;
  volatile uint32_t RESERVED_108[18];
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
  volatile uint32_t USBCLKCTRL;
  volatile uint32_t USBCLKST;
  volatile uint32_t RESERVED_1A0[25];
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
} zl_gpio_pin_int_t;

#define ZL_GPIO_PIN_INT ((zl_gpio_pin_int_t *)0x4004C000u)
#define ZL_SSP1 ((zl_ssp0_t *)0x40058000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t PORT_POL0;
  volatile uint32_t PORT_POL1;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t PORT_ENA0;
  volatile uint32_t PORT_ENA1;
} zl_gpio_group_int0_t;

#define ZL_GPIO_GROUP_INT0 ((zl_gpio_group_int0_t *)0x4005C000u)
#define ZL_GPIO_GROUP_INT1 ((zl_gpio_group_int0_t *)0x40060000u)
typedef struct {
  volatile uint32_t DEVCMDSTAT;
  volatile uint32_t INFO;
  volatile uint32_t EPLISTSTART;
  volatile uint32_t DATABUFSTART;
  volatile uint32_t LPM;
  volatile uint32_t EPSKIP;
  volatile uint32_t EPINUSE;
  volatile uint32_t EPBUFCFG;
  volatile uint32_t INTSTAT;
  volatile uint32_t INTEN;
  volatile uint32_t INTSETSTAT;
  volatile uint32_t INTROUTING;
  volatile uint32_t RESERVED_30;
  volatile uint32_t EPTOGGLE;
} zl_usb_t;

#define ZL_USB ((zl_usb_t *)0x40080000u)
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
  volatile uint32_t W50;
  volatile uint32_t W51;
  volatile uint32_t W52;
  volatile uint32_t W53;
  volatile uint32_t W54;
  volatile uint32_t W55;
  volatile uint32_t W56;
  volatile uint32_t W57;
  volatile uint32_t W58;
  volatile uint32_t W59;
  volatile uint32_t W60;
  volatile uint32_t W61;
  volatile uint32_t W62;
  volatile uint32_t W63;
  volatile uint32_t RESERVED_1100[960];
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
} zl_gpio_port_t;

/* GPIO_PORT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   B00@0x0(8 位)、B01@0x1(8 位)、B02@0x2(8 位)、B03@0x3(8 位)、B04@0x4(8 位)、B05@0x5(8 位)、B06@0x6(8 位)、B07@0x7(8 位)、B08@0x8(8 位)、B09@0x9(8 位)、B010@0xA(8 位)、B011@0xB(8 位)、B012@0xC(8 位)、B013@0xD(8 位)、B014@0xE(8 位)、B015@0xF(8 位)、B016@0x10(8 位)、B017@0x11(8 位)、B018@0x12(8 位)、B019@0x13(8 位)、B020@0x14(8 位)、B021@0x15(8 位)、B022@0x16(8 位)、B023@0x17(8 位)、B024@0x18(8 位)、B025@0x19(8 位)、B026@0x1A(8 位)、B027@0x1B(8 位)、B028@0x1C(8 位)、B029@0x1D(8 位)、B030@0x1E(8 位)、B031@0x1F(8 位)、B132@0x20(8 位)、B133@0x21(8 位)、B134@0x22(8 位)、B135@0x23(8 位)、B136@0x24(8 位)、B137@0x25(8 位)、B138@0x26(8 位)、B139@0x27(8 位)、B140@0x28(8 位)、B141@0x29(8 位)、B142@0x2A(8 位)、B143@0x2B(8 位)、B144@0x2C(8 位)、B145@0x2D(8 位)、B146@0x2E(8 位)、B147@0x2F(8 位)、B148@0x30(8 位)、B149@0x31(8 位)、B150@0x32(8 位)、B151@0x33(8 位)、B152@0x34(8 位)、B153@0x35(8 位)、B154@0x36(8 位)、B155@0x37(8 位)、B156@0x38(8 位)、B157@0x39(8 位)、B158@0x3A(8 位)、B159@0x3B(8 位)、B160@0x3C(8 位)、B161@0x3D(8 位)、B162@0x3E(8 位)、B163@0x3F(8 位)
 */
#define ZL_GPIO_PORT ((zl_gpio_port_t *)0x50000000u)

#endif /* ZL_CHIP_REGISTERS_H */
