/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MKL43Z4（CPU CM0PLUS，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfa_flashconfig_t;

/* FTFA_FlashConfig：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BACKKEY3@0x0(8 位)、BACKKEY2@0x1(8 位)、BACKKEY1@0x2(8 位)、BACKKEY0@0x3(8 位)、BACKKEY7@0x4(8 位)、BACKKEY6@0x5(8 位)、BACKKEY5@0x6(8 位)、BACKKEY4@0x7(8 位)、FPROT3@0x8(8 位)、FPROT2@0x9(8 位)、FPROT1@0xA(8 位)、FPROT0@0xB(8 位)、FSEC@0xC(8 位)、FOPT@0xD(8 位)
 */
#define ZL_FTFA_FlashConfig ((zl_ftfa_flashconfig_t *)0x00000400u)
typedef struct {
  volatile uint32_t RESERVED_0[64];
  volatile uint32_t SAR0;
  volatile uint32_t DAR0;
  volatile uint32_t DSR_BCR0;
  volatile uint32_t DCR0;
  volatile uint32_t SAR1;
  volatile uint32_t DAR1;
  volatile uint32_t DSR_BCR1;
  volatile uint32_t DCR1;
  volatile uint32_t SAR2;
  volatile uint32_t DAR2;
  volatile uint32_t DSR_BCR2;
  volatile uint32_t DCR2;
  volatile uint32_t SAR3;
  volatile uint32_t DAR3;
  volatile uint32_t DSR_BCR3;
  volatile uint32_t DCR3;
} zl_dma_t;

/* DMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DSR0@0x10B(8 位)、DSR1@0x11B(8 位)、DSR2@0x12B(8 位)、DSR3@0x13B(8 位)
 */
#define ZL_DMA ((zl_dma_t *)0x40008000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfa_t;

/* FTFA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FSTAT@0x0(8 位)、FCNFG@0x1(8 位)、FSEC@0x2(8 位)、FOPT@0x3(8 位)、FCCOB3@0x4(8 位)、FCCOB2@0x5(8 位)、FCCOB1@0x6(8 位)、FCCOB0@0x7(8 位)、FCCOB7@0x8(8 位)、FCCOB6@0x9(8 位)、FCCOB5@0xA(8 位)、FCCOB4@0xB(8 位)、FCCOBB@0xC(8 位)、FCCOBA@0xD(8 位)、FCCOB9@0xE(8 位)、FCCOB8@0xF(8 位)、FPROT3@0x10(8 位)、FPROT2@0x11(8 位)、FPROT1@0x12(8 位)、FPROT0@0x13(8 位)
 */
#define ZL_FTFA ((zl_ftfa_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dmamux0_t;

/* DMAMUX0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CHCFG0@0x0(8 位)、CHCFG1@0x1(8 位)、CHCFG2@0x2(8 位)、CHCFG3@0x3(8 位)
 */
#define ZL_DMAMUX0 ((zl_dmamux0_t *)0x40021000u)
typedef struct {
  volatile uint32_t TCSR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t TCR2;
  volatile uint32_t TCR3;
  volatile uint32_t TCR4;
  volatile uint32_t TCR5;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t TDR;
  volatile uint32_t RESERVED_24[15];
  volatile uint32_t TMR;
  volatile uint32_t RESERVED_64[7];
  volatile uint32_t RCSR;
  volatile uint32_t RESERVED_84;
  volatile uint32_t RCR2;
  volatile uint32_t RCR3;
  volatile uint32_t RCR4;
  volatile uint32_t RCR5;
  volatile uint32_t RESERVED_98[2];
  volatile uint32_t RDR;
  volatile uint32_t RESERVED_A4[15];
  volatile uint32_t RMR;
  volatile uint32_t RESERVED_E4[7];
  volatile uint32_t MCR;
} zl_i2s0_t;

#define ZL_I2S0 ((zl_i2s0_t *)0x4002F000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t RESERVED_4[55];
  volatile uint32_t LTMR64H;
  volatile uint32_t LTMR64L;
  volatile uint32_t RESERVED_E8[6];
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
  volatile uint32_t C2SC;
  volatile uint32_t C2V;
  volatile uint32_t C3SC;
  volatile uint32_t C3V;
  volatile uint32_t C4SC;
  volatile uint32_t C4V;
  volatile uint32_t C5SC;
  volatile uint32_t C5V;
  volatile uint32_t RESERVED_3C[5];
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_54[7];
  volatile uint32_t POL;
  volatile uint32_t RESERVED_74[4];
  volatile uint32_t CONF;
} zl_tpm0_t;

#define ZL_TPM0 ((zl_tpm0_t *)0x40038000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t RESERVED_1C[13];
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_54[7];
  volatile uint32_t POL;
  volatile uint32_t RESERVED_74[4];
  volatile uint32_t CONF;
} zl_tpm1_t;

#define ZL_TPM1 ((zl_tpm1_t *)0x40039000u)
#define ZL_TPM2 ((zl_tpm1_t *)0x4003A000u)
typedef struct {
  volatile uint32_t SC1A;
  volatile uint32_t SC1B;
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t RA;
  volatile uint32_t RB;
  volatile uint32_t CV1;
  volatile uint32_t CV2;
  volatile uint32_t SC2;
  volatile uint32_t SC3;
  volatile uint32_t OFS;
  volatile uint32_t PG;
  volatile uint32_t MG;
  volatile uint32_t CLPD;
  volatile uint32_t CLPS;
  volatile uint32_t CLP4;
  volatile uint32_t CLP3;
  volatile uint32_t CLP2;
  volatile uint32_t CLP1;
  volatile uint32_t CLP0;
  volatile uint32_t RESERVED_50;
  volatile uint32_t CLMD;
  volatile uint32_t CLMS;
  volatile uint32_t CLM4;
  volatile uint32_t CLM3;
  volatile uint32_t CLM2;
  volatile uint32_t CLM1;
  volatile uint32_t CLM0;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x4003B000u)
typedef struct {
  volatile uint32_t TSR;
  volatile uint32_t TPR;
  volatile uint32_t TAR;
  volatile uint32_t TCR;
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t LR;
  volatile uint32_t IER;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x4003D000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac0_t;

/* DAC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DAT0L@0x0(8 位)、DAT0H@0x1(8 位)、DAT1L@0x2(8 位)、DAT1H@0x3(8 位)、SR@0x20(8 位)、C0@0x21(8 位)、C1@0x22(8 位)、C2@0x23(8 位)
 */
#define ZL_DAC0 ((zl_dac0_t *)0x4003F000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t PSR;
  volatile uint32_t CMR;
  volatile uint32_t CNR;
} zl_lptmr0_t;

#define ZL_LPTMR0 ((zl_lptmr0_t *)0x40040000u)
typedef struct {
  volatile uint32_t REG0;
  volatile uint32_t REG1;
  volatile uint32_t REG2;
  volatile uint32_t REG3;
  volatile uint32_t REG4;
  volatile uint32_t REG5;
  volatile uint32_t REG6;
  volatile uint32_t REG7;
} zl_rfsys_t;

#define ZL_RFSYS ((zl_rfsys_t *)0x40041000u)
typedef struct {
  volatile uint32_t SOPT1;
  volatile uint32_t SOPT1CFG;
  volatile uint32_t RESERVED_8[1023];
  volatile uint32_t SOPT2;
  volatile uint32_t RESERVED_1008;
  volatile uint32_t SOPT4;
  volatile uint32_t SOPT5;
  volatile uint32_t RESERVED_1014;
  volatile uint32_t SOPT7;
  volatile uint32_t RESERVED_101C[2];
  volatile uint32_t SDID;
  volatile uint32_t RESERVED_1028[3];
  volatile uint32_t SCGC4;
  volatile uint32_t SCGC5;
  volatile uint32_t SCGC6;
  volatile uint32_t SCGC7;
  volatile uint32_t CLKDIV1;
  volatile uint32_t RESERVED_1048;
  volatile uint32_t FCFG1;
  volatile uint32_t FCFG2;
  volatile uint32_t RESERVED_1054;
  volatile uint32_t UIDMH;
  volatile uint32_t UIDML;
  volatile uint32_t UIDL;
  volatile uint32_t RESERVED_1064[39];
  volatile uint32_t COPC;
  volatile uint32_t SRVCOP;
} zl_sim_t;

#define ZL_SIM ((zl_sim_t *)0x40047000u)
typedef struct {
  volatile uint32_t PCR0;
  volatile uint32_t PCR1;
  volatile uint32_t PCR2;
  volatile uint32_t PCR3;
  volatile uint32_t PCR4;
  volatile uint32_t PCR5;
  volatile uint32_t PCR6;
  volatile uint32_t PCR7;
  volatile uint32_t PCR8;
  volatile uint32_t PCR9;
  volatile uint32_t PCR10;
  volatile uint32_t PCR11;
  volatile uint32_t PCR12;
  volatile uint32_t PCR13;
  volatile uint32_t PCR14;
  volatile uint32_t PCR15;
  volatile uint32_t PCR16;
  volatile uint32_t PCR17;
  volatile uint32_t PCR18;
  volatile uint32_t PCR19;
  volatile uint32_t PCR20;
  volatile uint32_t PCR21;
  volatile uint32_t PCR22;
  volatile uint32_t PCR23;
  volatile uint32_t PCR24;
  volatile uint32_t PCR25;
  volatile uint32_t PCR26;
  volatile uint32_t PCR27;
  volatile uint32_t PCR28;
  volatile uint32_t PCR29;
  volatile uint32_t PCR30;
  volatile uint32_t PCR31;
  volatile uint32_t GPCLR;
  volatile uint32_t GPCHR;
  volatile uint32_t RESERVED_88[6];
  volatile uint32_t ISFR;
} zl_porta_t;

#define ZL_PORTA ((zl_porta_t *)0x40049000u)
#define ZL_PORTB ((zl_porta_t *)0x4004A000u)
#define ZL_PORTC ((zl_porta_t *)0x4004B000u)
#define ZL_PORTD ((zl_porta_t *)0x4004C000u)
#define ZL_PORTE ((zl_porta_t *)0x4004D000u)
typedef struct {
  volatile uint32_t GCR;
  volatile uint32_t AR;
  volatile uint32_t FDCR;
  volatile uint32_t FDSR;
  volatile uint32_t PENL;
  volatile uint32_t PENH;
  volatile uint32_t BPENL;
  volatile uint32_t BPENH;
  volatile uint32_t WF3TO0;
  volatile uint32_t WF7TO4;
  volatile uint32_t WF11TO8;
  volatile uint32_t WF15TO12;
  volatile uint32_t WF19TO16;
  volatile uint32_t WF23TO20;
  volatile uint32_t WF27TO24;
  volatile uint32_t WF31TO28;
  volatile uint32_t WF35TO32;
  volatile uint32_t WF39TO36;
  volatile uint32_t WF43TO40;
  volatile uint32_t WF47TO44;
  volatile uint32_t WF51TO48;
  volatile uint32_t WF55TO52;
  volatile uint32_t WF59TO56;
  volatile uint32_t WF63TO60;
} zl_lcd_t;

/* LCD：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   WF0@0x20(8 位)、WF1@0x21(8 位)、WF2@0x22(8 位)、WF3@0x23(8 位)、WF4@0x24(8 位)、WF5@0x25(8 位)、WF6@0x26(8 位)、WF7@0x27(8 位)、WF8@0x28(8 位)、WF9@0x29(8 位)、WF10@0x2A(8 位)、WF11@0x2B(8 位)、WF12@0x2C(8 位)、WF13@0x2D(8 位)、WF14@0x2E(8 位)、WF15@0x2F(8 位)、WF16@0x30(8 位)、WF17@0x31(8 位)、WF18@0x32(8 位)、WF19@0x33(8 位)、WF20@0x34(8 位)、WF21@0x35(8 位)、WF22@0x36(8 位)、WF23@0x37(8 位)、WF24@0x38(8 位)、WF25@0x39(8 位)、WF26@0x3A(8 位)、WF27@0x3B(8 位)、WF28@0x3C(8 位)、WF29@0x3D(8 位)、WF30@0x3E(8 位)、WF31@0x3F(8 位)、WF32@0x40(8 位)、WF33@0x41(8 位)、WF34@0x42(8 位)、WF35@0x43(8 位)、WF36@0x44(8 位)、WF37@0x45(8 位)、WF38@0x46(8 位)、WF39@0x47(8 位)、WF40@0x48(8 位)、WF41@0x49(8 位)、WF42@0x4A(8 位)、WF43@0x4B(8 位)、WF44@0x4C(8 位)、WF45@0x4D(8 位)、WF46@0x4E(8 位)、WF47@0x4F(8 位)、WF48@0x50(8 位)、WF49@0x51(8 位)、WF50@0x52(8 位)、WF51@0x53(8 位)、WF52@0x54(8 位)、WF53@0x55(8 位)、WF54@0x56(8 位)、WF55@0x57(8 位)、WF56@0x58(8 位)、WF57@0x59(8 位)、WF58@0x5A(8 位)、WF59@0x5B(8 位)、WF60@0x5C(8 位)、WF61@0x5D(8 位)、WF62@0x5E(8 位)、WF63@0x5F(8 位)
 */
#define ZL_LCD ((zl_lcd_t *)0x40053000u)
typedef struct {
  volatile uint32_t BAUD;
  volatile uint32_t STAT;
  volatile uint32_t CTRL;
  volatile uint32_t DATA;
  volatile uint32_t MATCH;
} zl_lpuart0_t;

#define ZL_LPUART0 ((zl_lpuart0_t *)0x40054000u)
#define ZL_LPUART1 ((zl_lpuart0_t *)0x40055000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_C;
  volatile uint32_t SHIFTSTAT;
  volatile uint32_t SHIFTERR;
  volatile uint32_t TIMSTAT;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t SHIFTSIEN;
  volatile uint32_t SHIFTEIEN;
  volatile uint32_t TIMIEN;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SHIFTSDEN;
  volatile uint32_t RESERVED_34[19];
  volatile uint32_t SHIFTCTL0;
  volatile uint32_t SHIFTCTL1;
  volatile uint32_t SHIFTCTL2;
  volatile uint32_t SHIFTCTL3;
  volatile uint32_t RESERVED_90[28];
  volatile uint32_t SHIFTCFG0;
  volatile uint32_t SHIFTCFG1;
  volatile uint32_t SHIFTCFG2;
  volatile uint32_t SHIFTCFG3;
  volatile uint32_t RESERVED_110[60];
  volatile uint32_t SHIFTBUF0;
  volatile uint32_t SHIFTBUF1;
  volatile uint32_t SHIFTBUF2;
  volatile uint32_t SHIFTBUF3;
  volatile uint32_t RESERVED_210[28];
  volatile uint32_t SHIFTBUFBIS0;
  volatile uint32_t SHIFTBUFBIS1;
  volatile uint32_t SHIFTBUFBIS2;
  volatile uint32_t SHIFTBUFBIS3;
  volatile uint32_t RESERVED_290[28];
  volatile uint32_t SHIFTBUFBYS0;
  volatile uint32_t SHIFTBUFBYS1;
  volatile uint32_t SHIFTBUFBYS2;
  volatile uint32_t SHIFTBUFBYS3;
  volatile uint32_t RESERVED_310[28];
  volatile uint32_t SHIFTBUFBBS0;
  volatile uint32_t SHIFTBUFBBS1;
  volatile uint32_t SHIFTBUFBBS2;
  volatile uint32_t SHIFTBUFBBS3;
  volatile uint32_t RESERVED_390[28];
  volatile uint32_t TIMCTL0;
  volatile uint32_t TIMCTL1;
  volatile uint32_t TIMCTL2;
  volatile uint32_t TIMCTL3;
  volatile uint32_t RESERVED_410[28];
  volatile uint32_t TIMCFG0;
  volatile uint32_t TIMCFG1;
  volatile uint32_t TIMCFG2;
  volatile uint32_t TIMCFG3;
  volatile uint32_t RESERVED_490[28];
  volatile uint32_t TIMCMP0;
  volatile uint32_t TIMCMP1;
  volatile uint32_t TIMCMP2;
  volatile uint32_t TIMCMP3;
} zl_flexio_t;

#define ZL_FLEXIO ((zl_flexio_t *)0x4005F000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_mcg_t;

/* MCG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   C1@0x0(8 位)、C2@0x1(8 位)、S@0x6(8 位)、SC@0x8(8 位)、HCTRIM@0x14(8 位)、HTTRIM@0x15(8 位)、HFTRIM@0x16(8 位)、MC@0x18(8 位)、LTRIMRNG@0x19(8 位)、LFTRIM@0x1A(8 位)、LSTRIM@0x1B(8 位)
 */
#define ZL_MCG ((zl_mcg_t *)0x40064000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_osc0_t;

/* OSC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR@0x0(8 位)
 */
#define ZL_OSC0 ((zl_osc0_t *)0x40065000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_i2c0_t;

/* I2C0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   A1@0x0(8 位)、F@0x1(8 位)、C1@0x2(8 位)、S@0x3(8 位)、D@0x4(8 位)、C2@0x5(8 位)、FLT@0x6(8 位)、RA@0x7(8 位)、SMB@0x8(8 位)、A2@0x9(8 位)、SLTH@0xA(8 位)、SLTL@0xB(8 位)、S2@0xC(8 位)
 */
#define ZL_I2C0 ((zl_i2c0_t *)0x40066000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40067000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart2_t;

/* UART2：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)、MA1@0x8(8 位)、MA2@0x9(8 位)、C4@0xA(8 位)、C5@0xB(8 位)、C7816@0x18(8 位)、IE7816@0x19(8 位)、IS7816@0x1A(8 位)、WP7816@0x1B(8 位)、WN7816@0x1C(8 位)、WF7816@0x1D(8 位)、ET7816@0x1E(8 位)、TL7816@0x1F(8 位)、AP7816A_T0@0x3A(8 位)、AP7816B_T0@0x3B(8 位)、WP7816A_T0@0x3C(8 位)、WP7816A_T1@0x3C(8 位)、WP7816B_T0@0x3D(8 位)、WP7816B_T1@0x3D(8 位)、WGP7816_T1@0x3E(8 位)、WP7816C_T1@0x3F(8 位)
 */
#define ZL_UART2 ((zl_uart2_t *)0x4006C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_usb0_t;

/* USB0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PERID@0x0(8 位)、IDCOMP@0x4(8 位)、REV@0x8(8 位)、ADDINFO@0xC(8 位)、OTGCTL@0x1C(8 位)、ISTAT@0x80(8 位)、INTEN@0x84(8 位)、ERRSTAT@0x88(8 位)、ERREN@0x8C(8 位)、STAT@0x90(8 位)、CTL@0x94(8 位)、ADDR@0x98(8 位)、BDTPAGE1@0x9C(8 位)、FRMNUML@0xA0(8 位)、FRMNUMH@0xA4(8 位)、BDTPAGE2@0xB0(8 位)、BDTPAGE3@0xB4(8 位)、ENDPT0@0xC0(8 位)、ENDPT1@0xC4(8 位)、ENDPT2@0xC8(8 位)、ENDPT3@0xCC(8 位)、ENDPT4@0xD0(8 位)、ENDPT5@0xD4(8 位)、ENDPT6@0xD8(8 位)、ENDPT7@0xDC(8 位)、ENDPT8@0xE0(8 位)、ENDPT9@0xE4(8 位)、ENDPT10@0xE8(8 位)、ENDPT11@0xEC(8 位)、ENDPT12@0xF0(8 位)、ENDPT13@0xF4(8 位)、ENDPT14@0xF8(8 位)、ENDPT15@0xFC(8 位)、USBCTRL@0x100(8 位)、OBSERVE@0x104(8 位)、CONTROL@0x108(8 位)、USBTRC0@0x10C(8 位)、USBFRMADJUST@0x114(8 位)、CLK_RECOVER_CTRL@0x140(8 位)、CLK_RECOVER_IRC_EN@0x144(8 位)、CLK_RECOVER_INT_EN@0x154(8 位)、CLK_RECOVER_INT_STATUS@0x15C(8 位)
 */
#define ZL_USB0 ((zl_usb0_t *)0x40072000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cmp0_t;

/* CMP0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR0@0x0(8 位)、CR1@0x1(8 位)、FPR@0x2(8 位)、SCR@0x3(8 位)、DACCR@0x4(8 位)、MUXCR@0x5(8 位)
 */
#define ZL_CMP0 ((zl_cmp0_t *)0x40073000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_vref_t;

/* VREF：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TRM@0x0(8 位)、SC@0x1(8 位)
 */
#define ZL_VREF ((zl_vref_t *)0x40074000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   S@0x0(8 位)、BR@0x1(8 位)、C2@0x2(8 位)、C1@0x3(8 位)、ML@0x4(8 位)、MH@0x5(8 位)、DL@0x6(8 位)、DH@0x7(8 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x40076000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_spi1_t;

/* SPI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   S@0x0(8 位)、BR@0x1(8 位)、C2@0x2(8 位)、C1@0x3(8 位)、ML@0x4(8 位)、MH@0x5(8 位)、DL@0x6(8 位)、DH@0x7(8 位)、CI@0xA(8 位)、C3@0xB(8 位)
 */
#define ZL_SPI1 ((zl_spi1_t *)0x40077000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_llwu_t;

/* LLWU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PE1@0x0(8 位)、PE2@0x1(8 位)、PE3@0x2(8 位)、PE4@0x3(8 位)、ME@0x4(8 位)、F1@0x5(8 位)、F2@0x6(8 位)、F3@0x7(8 位)、FILT1@0x8(8 位)、FILT2@0x9(8 位)
 */
#define ZL_LLWU ((zl_llwu_t *)0x4007C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pmc_t;

/* PMC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   LVDSC1@0x0(8 位)、LVDSC2@0x1(8 位)、REGSC@0x2(8 位)
 */
#define ZL_PMC ((zl_pmc_t *)0x4007D000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_smc_t;

/* SMC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PMPROT@0x0(8 位)、PMCTRL@0x1(8 位)、STOPCTRL@0x2(8 位)、PMSTAT@0x3(8 位)
 */
#define ZL_SMC ((zl_smc_t *)0x4007E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rcm_t;

/* RCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SRS0@0x0(8 位)、SRS1@0x1(8 位)、RPFC@0x4(8 位)、RPFW@0x5(8 位)、FM@0x6(8 位)、MR@0x7(8 位)、SSRS0@0x8(8 位)、SSRS1@0x9(8 位)
 */
#define ZL_RCM ((zl_rcm_t *)0x4007F000u)
typedef struct {
  volatile uint32_t PDOR;
  volatile uint32_t PSOR;
  volatile uint32_t PCOR;
  volatile uint32_t PTOR;
  volatile uint32_t PDIR;
  volatile uint32_t PDDR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x400FF000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x400FF040u)
#define ZL_GPIOC ((zl_gpioa_t *)0x400FF080u)
#define ZL_GPIOD ((zl_gpioa_t *)0x400FF0C0u)
#define ZL_GPIOE ((zl_gpioa_t *)0x400FF100u)
typedef struct {
  volatile uint32_t POSITION;
  volatile uint32_t MASTER;
  volatile uint32_t FLOW;
  volatile uint32_t BASE;
  volatile uint32_t RESERVED_10[956];
  volatile uint32_t MODECTRL;
  volatile uint32_t RESERVED_F04[39];
  volatile uint32_t TAGSET;
  volatile uint32_t TAGCLEAR;
  volatile uint32_t RESERVED_FA8[2];
  volatile uint32_t LOCKACCESS;
  volatile uint32_t LOCKSTAT;
  volatile uint32_t AUTHSTAT;
  volatile uint32_t DEVICEARCH;
  volatile uint32_t RESERVED_FC0[2];
  volatile uint32_t DEVICECFG;
  volatile uint32_t DEVICETYPID;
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
} zl_mtb_t;

#define ZL_MTB ((zl_mtb_t *)0xF0000000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t COMP0;
  volatile uint32_t MASK0;
  volatile uint32_t FCT0;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t COMP1;
  volatile uint32_t MASK1;
  volatile uint32_t FCT1;
  volatile uint32_t RESERVED_3C[113];
  volatile uint32_t TBCTRL;
  volatile uint32_t RESERVED_204[881];
  volatile uint32_t DEVICECFG;
  volatile uint32_t DEVICETYPID;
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
} zl_mtbdwt_t;

#define ZL_MTBDWT ((zl_mtbdwt_t *)0xF0001000u)
typedef struct {
  volatile uint32_t ENTRY0;
  volatile uint32_t ENTRY1;
  volatile uint32_t ENTRY2;
  volatile uint32_t TABLEMARK;
  volatile uint32_t RESERVED_10[1007];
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
  volatile uint32_t RESERVED_10[12];
  volatile uint32_t CPO;
} zl_mcm_t;

/* MCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PLASC@0x8(16 位)、PLAMC@0xA(16 位)
 */
#define ZL_MCM ((zl_mcm_t *)0xF0003000u)
#define ZL_FGPIOA ((zl_gpioa_t *)0xF8000000u)
#define ZL_FGPIOB ((zl_gpioa_t *)0xF8000040u)
#define ZL_FGPIOC ((zl_gpioa_t *)0xF8000080u)
#define ZL_FGPIOD ((zl_gpioa_t *)0xF80000C0u)
#define ZL_FGPIOE ((zl_gpioa_t *)0xF8000100u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
