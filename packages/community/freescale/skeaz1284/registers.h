/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：SKEAZ1284（CPU CM0PLUS，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftmre_flashconfig_t;

/* FTMRE_FlashConfig：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BACKKEY0@0x0(8 位)、BACKKEY1@0x1(8 位)、BACKKEY2@0x2(8 位)、BACKKEY3@0x3(8 位)、BACKKEY4@0x4(8 位)、BACKKEY5@0x5(8 位)、BACKKEY6@0x6(8 位)、BACKKEY7@0x7(8 位)、FPROT@0xD(8 位)、FSEC@0xE(8 位)、FOPT@0xF(8 位)
 */
#define ZL_FTMRE_FlashConfig ((zl_ftmre_flashconfig_t *)0x00000400u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftmre_t;

/* FTMRE：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FCCOBIX@0x1(8 位)、FSEC@0x2(8 位)、FCLKDIV@0x3(8 位)、FSTAT@0x5(8 位)、FCNFG@0x7(8 位)、FCCOBLO@0x8(8 位)、FCCOBHI@0x9(8 位)、FPROT@0xB(8 位)、FOPT@0xF(8 位)
 */
#define ZL_FTMRE ((zl_ftmre_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_mscan_t;

/* MSCAN：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CANCTL0@0x0(8 位)、CANCTL1@0x1(8 位)、CANBTR0@0x2(8 位)、CANBTR1@0x3(8 位)、CANRFLG@0x4(8 位)、CANRIER@0x5(8 位)、CANTFLG@0x6(8 位)、CANTIER@0x7(8 位)、CANTARQ@0x8(8 位)、CANTAAK@0x9(8 位)、CANTBSEL@0xA(8 位)、CANIDAC@0xB(8 位)、CANMISC@0xD(8 位)、CANRXERR@0xE(8 位)、CANTXERR@0xF(8 位)、CANIDAR0@0x10(8 位)、CANIDAR1@0x11(8 位)、CANIDAR2@0x12(8 位)、CANIDAR3@0x13(8 位)、CANIDMR0@0x14(8 位)、CANIDMR1@0x15(8 位)、CANIDMR2@0x16(8 位)、CANIDMR3@0x17(8 位)、CANIDAR4@0x18(8 位)、CANIDAR5@0x19(8 位)、CANIDAR6@0x1A(8 位)、CANIDAR7@0x1B(8 位)、CANIDMR4@0x1C(8 位)、CANIDMR5@0x1D(8 位)、CANIDMR6@0x1E(8 位)、CANIDMR7@0x1F(8 位)、REIDR0@0x20(8 位)、RSIDR0@0x20(8 位)、REIDR1@0x21(8 位)、RSIDR1@0x21(8 位)、REIDR2@0x22(8 位)、REIDR3@0x23(8 位)、REDSR0@0x24(8 位)、REDSR1@0x25(8 位)、REDSR2@0x26(8 位)、REDSR3@0x27(8 位)、REDSR4@0x28(8 位)、REDSR5@0x29(8 位)、REDSR6@0x2A(8 位)、REDSR7@0x2B(8 位)、RDLR@0x2C(8 位)、RTSRH@0x2E(8 位)、RTSRL@0x2F(8 位)、TEIDR0@0x30(8 位)、TSIDR0@0x30(8 位)、TEIDR1@0x31(8 位)、TSIDR1@0x31(8 位)、TEIDR2@0x32(8 位)、TEIDR3@0x33(8 位)、TEDSR0@0x34(8 位)、TEDSR1@0x35(8 位)、TEDSR2@0x36(8 位)、TEDSR3@0x37(8 位)、TEDSR4@0x38(8 位)、TEDSR5@0x39(8 位)、TEDSR6@0x3A(8 位)、TEDSR7@0x3B(8 位)、TDLR@0x3C(8 位)、TBPR@0x3D(8 位)、TTSRH@0x3E(8 位)、TTSRL@0x3F(8 位)
 */
#define ZL_MSCAN ((zl_mscan_t *)0x40024000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_irq_t;

/* IRQ：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SC@0x0(8 位)
 */
#define ZL_IRQ ((zl_irq_t *)0x40031000u)
typedef struct {
  volatile uint32_t DATA;
  volatile uint32_t GPOLY;
  volatile uint32_t CTRL;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DATAL@0x0(16 位)、DATALL@0x0(8 位)、DATALU@0x1(8 位)、DATAH@0x2(16 位)、DATAHL@0x2(8 位)、DATAHU@0x3(8 位)、GPOLYL@0x4(16 位)、GPOLYLL@0x4(8 位)、GPOLYLU@0x5(8 位)、GPOLYH@0x6(16 位)、GPOLYHL@0x6(8 位)、GPOLYHU@0x7(8 位)、CTRLHU@0xB(8 位)
 */
#define ZL_CRC ((zl_crc_t *)0x40032000u)
typedef struct {
  volatile uint32_t R1;
  volatile uint32_t R2;
} zl_pwt_t;

#define ZL_PWT ((zl_pwt_t *)0x40033000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t RESERVED_4[63];
  volatile uint32_t LDVAL0;
  volatile uint32_t CVAL0;
  volatile uint32_t TCTRL0;
  volatile uint32_t TFLG0;
  volatile uint32_t LDVAL1;
  volatile uint32_t CVAL1;
  volatile uint32_t TCTRL1;
  volatile uint32_t TFLG1;
} zl_pit_t;

#define ZL_PIT ((zl_pit_t *)0x40037000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t RESERVED_1C[20];
  volatile uint32_t EXTTRIG;
} zl_ftm0_t;

#define ZL_FTM0 ((zl_ftm0_t *)0x40038000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
} zl_ftm1_t;

#define ZL_FTM1 ((zl_ftm1_t *)0x40039000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t C2SC;
  volatile uint32_t C2V;
  volatile uint32_t C3SC;
  volatile uint32_t C3V;
  volatile uint32_t C4SC;
  volatile uint32_t C4V;
  volatile uint32_t C5SC;
  volatile uint32_t C5V;
  volatile uint32_t RESERVED_3C[4];
  volatile uint32_t CNTIN;
  volatile uint32_t STATUS;
  volatile uint32_t MODE;
  volatile uint32_t SYNC;
  volatile uint32_t OUTINIT;
  volatile uint32_t OUTMASK;
  volatile uint32_t COMBINE;
  volatile uint32_t DEADTIME;
  volatile uint32_t EXTTRIG;
  volatile uint32_t POL;
  volatile uint32_t FMS;
  volatile uint32_t FILTER;
  volatile uint32_t FLTCTRL;
  volatile uint32_t RESERVED_80;
  volatile uint32_t CONF;
  volatile uint32_t FLTPOL;
  volatile uint32_t SYNCONF;
  volatile uint32_t INVCTRL;
  volatile uint32_t SWOCTRL;
  volatile uint32_t PWMLOAD;
} zl_ftm2_t;

#define ZL_FTM2 ((zl_ftm2_t *)0x4003A000u)
typedef struct {
  volatile uint32_t SC1;
  volatile uint32_t SC2;
  volatile uint32_t SC3;
  volatile uint32_t SC4;
  volatile uint32_t R;
  volatile uint32_t CV;
  volatile uint32_t APCTL1;
  volatile uint32_t SC5;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x4003B000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t MOD;
  volatile uint32_t CNT;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x4003D000u)
typedef struct {
  volatile uint32_t SRSID;
  volatile uint32_t SOPT0;
  volatile uint32_t SOPT1;
  volatile uint32_t PINSEL0;
  volatile uint32_t PINSEL1;
  volatile uint32_t SCGC;
  volatile uint32_t UUIDL;
  volatile uint32_t UUIDML;
  volatile uint32_t UUIDMH;
  volatile uint32_t CLKDIV;
} zl_sim_t;

#define ZL_SIM ((zl_sim_t *)0x40048000u)
typedef struct {
  volatile uint32_t IOFLT0;
  volatile uint32_t IOFLT1;
  volatile uint32_t PUE0;
  volatile uint32_t PUE1;
  volatile uint32_t PUE2;
  volatile uint32_t HDRVE;
} zl_port_t;

#define ZL_PORT ((zl_port_t *)0x40049000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wdog_t;

/* WDOG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CS1@0x0(8 位)、CS2@0x1(8 位)、CNT@0x2(16 位)、CNTH@0x2(8 位)、CNTL@0x3(8 位)、TOVAL@0x4(16 位)、TOVALH@0x4(8 位)、TOVALL@0x5(8 位)、WIN@0x6(16 位)、WINH@0x6(8 位)、WINL@0x7(8 位)
 */
#define ZL_WDOG ((zl_wdog_t *)0x40052000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ics_t;

/* ICS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   C1@0x0(8 位)、C2@0x1(8 位)、C3@0x2(8 位)、C4@0x3(8 位)、S@0x4(8 位)
 */
#define ZL_ICS ((zl_ics_t *)0x40064000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_osc_t;

/* OSC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR@0x0(8 位)
 */
#define ZL_OSC ((zl_osc_t *)0x40065000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_i2c0_t;

/* I2C0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   A1@0x0(8 位)、F@0x1(8 位)、C1@0x2(8 位)、S1@0x3(8 位)、D@0x4(8 位)、C2@0x5(8 位)、FLT@0x6(8 位)、RA@0x7(8 位)、SMB@0x8(8 位)、A2@0x9(8 位)、SLTH@0xA(8 位)、SLTL@0xB(8 位)
 */
#define ZL_I2C0 ((zl_i2c0_t *)0x40066000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40067000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart0_t;

/* UART0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)
 */
#define ZL_UART0 ((zl_uart0_t *)0x4006A000u)
#define ZL_UART1 ((zl_uart0_t *)0x4006B000u)
#define ZL_UART2 ((zl_uart0_t *)0x4006C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_acmp0_t;

/* ACMP0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CS@0x0(8 位)、C0@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)
 */
#define ZL_ACMP0 ((zl_acmp0_t *)0x40073000u)
#define ZL_ACMP1 ((zl_acmp0_t *)0x40074000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   C1@0x0(8 位)、C2@0x1(8 位)、BR@0x2(8 位)、S@0x3(8 位)、D@0x5(8 位)、M@0x7(8 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x40076000u)
#define ZL_SPI1 ((zl_spi0_t *)0x40077000u)
typedef struct {
  volatile uint32_t PE;
  volatile uint32_t ES;
  volatile uint32_t SC;
  volatile uint32_t SP;
} zl_kbi0_t;

#define ZL_KBI0 ((zl_kbi0_t *)0x40079000u)
#define ZL_KBI1 ((zl_kbi0_t *)0x4007A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pmc_t;

/* PMC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPMSC1@0x0(8 位)、SPMSC2@0x1(8 位)
 */
#define ZL_PMC ((zl_pmc_t *)0x4007D000u)
typedef struct {
  volatile uint32_t PDOR;
  volatile uint32_t PSOR;
  volatile uint32_t PCOR;
  volatile uint32_t PTOR;
  volatile uint32_t PDIR;
  volatile uint32_t PDDR;
  volatile uint32_t PIDR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x400FF000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x400FF040u)
#define ZL_GPIOC ((zl_gpioa_t *)0x400FF080u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t ACTLR;
  volatile uint32_t RESERVED_C[829];
  volatile uint32_t CPUID;
  volatile uint32_t ICSR;
  volatile uint32_t VTOR;
  volatile uint32_t AIRCR;
  volatile uint32_t SCR;
  volatile uint32_t CCR;
  volatile uint32_t RESERVED_D18;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
  volatile uint32_t SHCSR;
  volatile uint32_t RESERVED_D28[2];
  volatile uint32_t DFSR;
} zl_systemcontrol_t;

#define ZL_SystemControl ((zl_systemcontrol_t *)0xE000E000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RVR;
  volatile uint32_t CVR;
  volatile uint32_t CALIB;
} zl_systick_t;

#define ZL_SysTick ((zl_systick_t *)0xE000E010u)
typedef struct {
  volatile uint32_t NVIC_ISER;
  volatile uint32_t RESERVED_4[31];
  volatile uint32_t NVIC_ICER;
  volatile uint32_t RESERVED_84[31];
  volatile uint32_t NVIC_ISPR;
  volatile uint32_t RESERVED_104[31];
  volatile uint32_t NVIC_ICPR;
  volatile uint32_t RESERVED_184[95];
  volatile uint32_t NVIC_IPR0;
  volatile uint32_t NVIC_IPR1;
  volatile uint32_t NVIC_IPR2;
  volatile uint32_t NVIC_IPR3;
  volatile uint32_t NVIC_IPR4;
  volatile uint32_t NVIC_IPR5;
  volatile uint32_t NVIC_IPR6;
  volatile uint32_t NVIC_IPR7;
} zl_nvic_t;

#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
typedef struct {
  volatile uint32_t ENTRY;
  volatile uint32_t TABLEMARK;
  volatile uint32_t RESERVED_8[1009];
  volatile uint32_t SYSACCESS;
  volatile uint32_t PERIPHID4;
  volatile uint32_t PERIPHID5;
  volatile uint32_t PERIPHID6;
  volatile uint32_t PERIPHID7;
  volatile uint32_t PERIPHID0;
  volatile uint32_t PERIPHID1;
  volatile uint32_t PERIPHID2;
  volatile uint32_t PERIPHID3;
  volatile uint32_t COMPID0;
  volatile uint32_t COMPID1;
  volatile uint32_t COMPID2;
  volatile uint32_t COMPID3;
} zl_rom_t;

#define ZL_ROM ((zl_rom_t *)0xF0002000u)
typedef struct {
  volatile uint32_t RESERVED_0[3];
  volatile uint32_t PLACR;
} zl_mcm_t;

/* MCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PLASC@0x8(16 位)、PLAMC@0xA(16 位)
 */
#define ZL_MCM ((zl_mcm_t *)0xF0003000u)
#define ZL_FGPIOA ((zl_gpioa_t *)0xF8000000u)
#define ZL_FGPIOB ((zl_gpioa_t *)0xF8000040u)
#define ZL_FGPIOC ((zl_gpioa_t *)0xF8000080u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
