/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：EFM32HG322F64（CPU CM0PLUS，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t STATUS;
  volatile uint32_t IEN;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t DATA;
  volatile uint32_t XORDATA;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t KEYLA;
  volatile uint32_t KEYLB;
  volatile uint32_t KEYLC;
  volatile uint32_t KEYLD;
} zl_aes_t;

#define ZL_AES ((zl_aes_t *)0x400E0000u)
typedef struct {
  volatile uint32_t STATUS;
  volatile uint32_t CONFIG;
  volatile uint32_t CTRLBASE;
  volatile uint32_t ALTCTRLBASE;
  volatile uint32_t CHWAITSTATUS;
  volatile uint32_t CHSWREQ;
  volatile uint32_t CHUSEBURSTS;
  volatile uint32_t CHUSEBURSTC;
  volatile uint32_t CHREQMASKS;
  volatile uint32_t CHREQMASKC;
  volatile uint32_t CHENS;
  volatile uint32_t CHENC;
  volatile uint32_t CHALTS;
  volatile uint32_t CHALTC;
  volatile uint32_t CHPRIS;
  volatile uint32_t CHPRIC;
  volatile uint32_t RESERVED_40[3];
  volatile uint32_t ERRORC;
  volatile uint32_t RESERVED_50[880];
  volatile uint32_t CHREQSTATUS;
  volatile uint32_t RESERVED_E14;
  volatile uint32_t CHSREQSTATUS;
  volatile uint32_t RESERVED_E1C[121];
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t RESERVED_1010[60];
  volatile uint32_t CH0_CTRL;
  volatile uint32_t CH1_CTRL;
  volatile uint32_t CH2_CTRL;
  volatile uint32_t CH3_CTRL;
  volatile uint32_t CH4_CTRL;
  volatile uint32_t CH5_CTRL;
} zl_dma_t;

#define ZL_DMA ((zl_dma_t *)0x400C2000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t STATUS;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t ROUTE;
  volatile uint32_t RESERVED_1C[61435];
  volatile uint32_t GAHBCFG;
  volatile uint32_t GUSBCFG;
  volatile uint32_t GRSTCTL;
  volatile uint32_t GINTSTS;
  volatile uint32_t GINTMSK;
  volatile uint32_t GRXSTSR;
  volatile uint32_t GRXSTSP;
  volatile uint32_t GRXFSIZ;
  volatile uint32_t GNPTXFSIZ;
  volatile uint32_t RESERVED_3C02C[12];
  volatile uint32_t GDFIFOCFG;
  volatile uint32_t RESERVED_3C060[41];
  volatile uint32_t DIEPTXF1;
  volatile uint32_t DIEPTXF2;
  volatile uint32_t DIEPTXF3;
  volatile uint32_t RESERVED_3C110[444];
  volatile uint32_t DCFG;
  volatile uint32_t DCTL;
  volatile uint32_t DSTS;
  volatile uint32_t RESERVED_3C80C;
  volatile uint32_t DIEPMSK;
  volatile uint32_t DOEPMSK;
  volatile uint32_t DAINT;
  volatile uint32_t DAINTMSK;
  volatile uint32_t RESERVED_3C820[5];
  volatile uint32_t DIEPEMPMSK;
  volatile uint32_t RESERVED_3C838[50];
  volatile uint32_t DIEP0CTL;
  volatile uint32_t RESERVED_3C904;
  volatile uint32_t DIEP0INT;
  volatile uint32_t RESERVED_3C90C;
  volatile uint32_t DIEP0TSIZ;
  volatile uint32_t DIEP0DMAADDR;
  volatile uint32_t DIEP0TXFSTS;
  volatile uint32_t RESERVED_3C91C;
  volatile uint32_t DIEP0_CTL;
  volatile uint32_t RESERVED_3C924;
  volatile uint32_t DIEP0_INT;
  volatile uint32_t RESERVED_3C92C;
  volatile uint32_t DIEP0_TSIZ;
  volatile uint32_t DIEP0_DMAADDR;
  volatile uint32_t DIEP0_TXFSTS;
  volatile uint32_t RESERVED_3C93C;
  volatile uint32_t DIEP1_CTL;
  volatile uint32_t RESERVED_3C944;
  volatile uint32_t DIEP1_INT;
  volatile uint32_t RESERVED_3C94C;
  volatile uint32_t DIEP1_TSIZ;
  volatile uint32_t DIEP1_DMAADDR;
  volatile uint32_t DIEP1_TXFSTS;
  volatile uint32_t RESERVED_3C95C;
  volatile uint32_t DIEP2_CTL;
  volatile uint32_t RESERVED_3C964;
  volatile uint32_t DIEP2_INT;
  volatile uint32_t RESERVED_3C96C;
  volatile uint32_t DIEP2_TSIZ;
  volatile uint32_t DIEP2_DMAADDR;
  volatile uint32_t DIEP2_TXFSTS;
  volatile uint32_t RESERVED_3C97C[97];
  volatile uint32_t DOEP0CTL;
  volatile uint32_t RESERVED_3CB04;
  volatile uint32_t DOEP0INT;
  volatile uint32_t RESERVED_3CB0C;
  volatile uint32_t DOEP0TSIZ;
  volatile uint32_t DOEP0DMAADDR;
  volatile uint32_t RESERVED_3CB18[2];
  volatile uint32_t DOEP0_CTL;
  volatile uint32_t RESERVED_3CB24;
  volatile uint32_t DOEP0_INT;
  volatile uint32_t RESERVED_3CB2C;
  volatile uint32_t DOEP0_TSIZ;
  volatile uint32_t DOEP0_DMAADDR;
  volatile uint32_t RESERVED_3CB38[2];
  volatile uint32_t DOEP1_CTL;
  volatile uint32_t RESERVED_3CB44;
  volatile uint32_t DOEP1_INT;
  volatile uint32_t RESERVED_3CB4C;
  volatile uint32_t DOEP1_TSIZ;
  volatile uint32_t DOEP1_DMAADDR;
  volatile uint32_t RESERVED_3CB58[2];
  volatile uint32_t DOEP2_CTL;
  volatile uint32_t RESERVED_3CB64;
  volatile uint32_t DOEP2_INT;
  volatile uint32_t RESERVED_3CB6C;
  volatile uint32_t DOEP2_TSIZ;
  volatile uint32_t DOEP2_DMAADDR;
  volatile uint32_t RESERVED_3CB78[162];
  volatile uint32_t PCGCCTL;
} zl_usb_t;

#define ZL_USB ((zl_usb_t *)0x400C4000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t READCTRL;
  volatile uint32_t WRITECTRL;
  volatile uint32_t WRITECMD;
  volatile uint32_t ADDRB;
  volatile uint32_t RESERVED_14;
  volatile uint32_t WDATA;
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_20[3];
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t LOCK;
  volatile uint32_t CMD;
  volatile uint32_t CACHEHITS;
  volatile uint32_t CACHEMISSES;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t TIMEBASE;
  volatile uint32_t MASSLOCK;
  volatile uint32_t IRQLATENCY;
} zl_msc_t;

#define ZL_MSC ((zl_msc_t *)0x400C0000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4;
  volatile uint32_t LOCK;
  volatile uint32_t RESERVED_C[6];
  volatile uint32_t AUXCTRL;
} zl_emu_t;

#define ZL_EMU ((zl_emu_t *)0x400C6000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RSTCAUSE;
  volatile uint32_t CMD;
} zl_rmu_t;

#define ZL_RMU ((zl_rmu_t *)0x400CA000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t HFCORECLKDIV;
  volatile uint32_t HFPERCLKDIV;
  volatile uint32_t HFRCOCTRL;
  volatile uint32_t LFRCOCTRL;
  volatile uint32_t AUXHFRCOCTRL;
  volatile uint32_t CALCTRL;
  volatile uint32_t CALCNT;
  volatile uint32_t OSCENCMD;
  volatile uint32_t CMD;
  volatile uint32_t LFCLKSEL;
  volatile uint32_t STATUS;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t HFCORECLKEN0;
  volatile uint32_t HFPERCLKEN0;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t SYNCBUSY;
  volatile uint32_t FREEZE;
  volatile uint32_t LFACLKEN0;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t LFBCLKEN0;
  volatile uint32_t LFCCLKEN0;
  volatile uint32_t LFAPRESC0;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t LFBPRESC0;
  volatile uint32_t RESERVED_74;
  volatile uint32_t PCNTCTRL;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t ROUTE;
  volatile uint32_t LOCK;
  volatile uint32_t RESERVED_88[18];
  volatile uint32_t USBCRCTRL;
  volatile uint32_t USHFRCOCTRL;
  volatile uint32_t USHFRCOTUNE;
  volatile uint32_t USHFRCOCONF;
} zl_cmu_t;

#define ZL_CMU ((zl_cmu_t *)0x400C8000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t STATUS;
  volatile uint32_t IEN;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t TOP;
  volatile uint32_t TOPB;
  volatile uint32_t CNT;
  volatile uint32_t ROUTE;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t CC0_CTRL;
  volatile uint32_t CC0_CCV;
  volatile uint32_t CC0_CCVP;
  volatile uint32_t CC0_CCVB;
  volatile uint32_t CC1_CTRL;
  volatile uint32_t CC1_CCV;
  volatile uint32_t CC1_CCVP;
  volatile uint32_t CC1_CCVB;
  volatile uint32_t CC2_CTRL;
  volatile uint32_t CC2_CCV;
  volatile uint32_t CC2_CCVP;
  volatile uint32_t CC2_CCVB;
  volatile uint32_t RESERVED_60[4];
  volatile uint32_t DTCTRL;
  volatile uint32_t DTTIME;
  volatile uint32_t DTFC;
  volatile uint32_t DTOGEN;
  volatile uint32_t DTFAULT;
  volatile uint32_t DTFAULTC;
  volatile uint32_t DTLOCK;
} zl_timer0_t;

#define ZL_TIMER0 ((zl_timer0_t *)0x40010000u)
#define ZL_TIMER1 ((zl_timer0_t *)0x40010400u)
#define ZL_TIMER2 ((zl_timer0_t *)0x40010800u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t INPUTSEL;
  volatile uint32_t STATUS;
  volatile uint32_t IEN;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t ROUTE;
} zl_acmp0_t;

#define ZL_ACMP0 ((zl_acmp0_t *)0x40001000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t FRAME;
  volatile uint32_t TRIGCTRL;
  volatile uint32_t CMD;
  volatile uint32_t STATUS;
  volatile uint32_t CLKDIV;
  volatile uint32_t RXDATAX;
  volatile uint32_t RXDATA;
  volatile uint32_t RXDOUBLEX;
  volatile uint32_t RXDOUBLE;
  volatile uint32_t RXDATAXP;
  volatile uint32_t RXDOUBLEXP;
  volatile uint32_t TXDATAX;
  volatile uint32_t TXDATA;
  volatile uint32_t TXDOUBLEX;
  volatile uint32_t TXDOUBLE;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t IRCTRL;
  volatile uint32_t ROUTE;
  volatile uint32_t INPUT;
  volatile uint32_t I2SCTRL;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x4000C000u)
#define ZL_USART1 ((zl_usart0_t *)0x4000C400u)
typedef struct {
  volatile uint32_t SWPULSE;
  volatile uint32_t SWLEVEL;
  volatile uint32_t ROUTE;
  volatile uint32_t RESERVED_C;
  volatile uint32_t CH0_CTRL;
  volatile uint32_t CH1_CTRL;
  volatile uint32_t CH2_CTRL;
  volatile uint32_t CH3_CTRL;
  volatile uint32_t CH4_CTRL;
  volatile uint32_t CH5_CTRL;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t TRACECTRL;
} zl_prs_t;

#define ZL_PRS ((zl_prs_t *)0x400CC000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CURPROG;
  volatile uint32_t CAL;
  volatile uint32_t DUTYCONFIG;
} zl_idac0_t;

#define ZL_IDAC0 ((zl_idac0_t *)0x40004000u)
typedef struct {
  volatile uint32_t PA_CTRL;
  volatile uint32_t PA_MODEL;
  volatile uint32_t PA_MODEH;
  volatile uint32_t PA_DOUT;
  volatile uint32_t PA_DOUTSET;
  volatile uint32_t PA_DOUTCLR;
  volatile uint32_t PA_DOUTTGL;
  volatile uint32_t PA_DIN;
  volatile uint32_t PA_PINLOCKN;
  volatile uint32_t PB_CTRL;
  volatile uint32_t PB_MODEL;
  volatile uint32_t PB_MODEH;
  volatile uint32_t PB_DOUT;
  volatile uint32_t PB_DOUTSET;
  volatile uint32_t PB_DOUTCLR;
  volatile uint32_t PB_DOUTTGL;
  volatile uint32_t PB_DIN;
  volatile uint32_t PB_PINLOCKN;
  volatile uint32_t PC_CTRL;
  volatile uint32_t PC_MODEL;
  volatile uint32_t PC_MODEH;
  volatile uint32_t PC_DOUT;
  volatile uint32_t PC_DOUTSET;
  volatile uint32_t PC_DOUTCLR;
  volatile uint32_t PC_DOUTTGL;
  volatile uint32_t PC_DIN;
  volatile uint32_t PC_PINLOCKN;
  volatile uint32_t PD_CTRL;
  volatile uint32_t PD_MODEL;
  volatile uint32_t PD_MODEH;
  volatile uint32_t PD_DOUT;
  volatile uint32_t PD_DOUTSET;
  volatile uint32_t PD_DOUTCLR;
  volatile uint32_t PD_DOUTTGL;
  volatile uint32_t PD_DIN;
  volatile uint32_t PD_PINLOCKN;
  volatile uint32_t PE_CTRL;
  volatile uint32_t PE_MODEL;
  volatile uint32_t PE_MODEH;
  volatile uint32_t PE_DOUT;
  volatile uint32_t PE_DOUTSET;
  volatile uint32_t PE_DOUTCLR;
  volatile uint32_t PE_DOUTTGL;
  volatile uint32_t PE_DIN;
  volatile uint32_t PE_PINLOCKN;
  volatile uint32_t PF_CTRL;
  volatile uint32_t PF_MODEL;
  volatile uint32_t PF_MODEH;
  volatile uint32_t PF_DOUT;
  volatile uint32_t PF_DOUTSET;
  volatile uint32_t PF_DOUTCLR;
  volatile uint32_t PF_DOUTTGL;
  volatile uint32_t PF_DIN;
  volatile uint32_t PF_PINLOCKN;
  volatile uint32_t RESERVED_D8[10];
  volatile uint32_t EXTIPSELL;
  volatile uint32_t EXTIPSELH;
  volatile uint32_t EXTIRISE;
  volatile uint32_t EXTIFALL;
  volatile uint32_t IEN;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t ROUTE;
  volatile uint32_t INSENSE;
  volatile uint32_t LOCK;
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t EM4WUEN;
  volatile uint32_t EM4WUPOL;
  volatile uint32_t EM4WUCAUSE;
} zl_gpio_t;

#define ZL_GPIO ((zl_gpio_t *)0x40006000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t INPUTSEL;
  volatile uint32_t STATUS;
  volatile uint32_t IEN;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
} zl_vcmp_t;

#define ZL_VCMP ((zl_vcmp_t *)0x40000000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t STATUS;
  volatile uint32_t SINGLECTRL;
  volatile uint32_t SCANCTRL;
  volatile uint32_t IEN;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t SINGLEDATA;
  volatile uint32_t SCANDATA;
  volatile uint32_t SINGLEDATAP;
  volatile uint32_t SCANDATAP;
  volatile uint32_t CAL;
  volatile uint32_t RESERVED_38;
  volatile uint32_t BIASPROG;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x40002000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t STATUS;
  volatile uint32_t CLKDIV;
  volatile uint32_t STARTFRAME;
  volatile uint32_t SIGFRAME;
  volatile uint32_t RXDATAX;
  volatile uint32_t RXDATA;
  volatile uint32_t RXDATAXP;
  volatile uint32_t TXDATAX;
  volatile uint32_t TXDATA;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t PULSECTRL;
  volatile uint32_t FREEZE;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t RESERVED_48[3];
  volatile uint32_t ROUTE;
  volatile uint32_t RESERVED_58[21];
  volatile uint32_t INPUT;
} zl_leuart0_t;

#define ZL_LEUART0 ((zl_leuart0_t *)0x40084000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t STATUS;
  volatile uint32_t CNT;
  volatile uint32_t TOP;
  volatile uint32_t TOPB;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t ROUTE;
  volatile uint32_t FREEZE;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t RESERVED_34;
  volatile uint32_t AUXCNT;
  volatile uint32_t INPUT;
} zl_pcnt0_t;

#define ZL_PCNT0 ((zl_pcnt0_t *)0x40086000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t STATE;
  volatile uint32_t STATUS;
  volatile uint32_t CLKDIV;
  volatile uint32_t SADDR;
  volatile uint32_t SADDRMASK;
  volatile uint32_t RXDATA;
  volatile uint32_t RXDATAP;
  volatile uint32_t TXDATA;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t ROUTE;
} zl_i2c0_t;

#define ZL_I2C0 ((zl_i2c0_t *)0x4000A000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CNT;
  volatile uint32_t COMP0;
  volatile uint32_t COMP1;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t FREEZE;
  volatile uint32_t SYNCBUSY;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40080000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t SYNCBUSY;
} zl_wdog_t;

#define ZL_WDOG ((zl_wdog_t *)0x40088000u)
typedef struct {
  volatile uint32_t POSITION;
  volatile uint32_t MASTER;
  volatile uint32_t FLOW;
  volatile uint32_t BASE;
} zl_mtb_t;

#define ZL_MTB ((zl_mtb_t *)0xF0040000u)

#endif /* ZL_CHIP_REGISTERS_H */
