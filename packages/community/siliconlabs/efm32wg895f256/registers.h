/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：EFM32WG895F256（CPU CM4，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
  volatile uint32_t CTRL;
  volatile uint32_t RDS;
  volatile uint32_t RESERVED_1018[2];
  volatile uint32_t LOOP0;
  volatile uint32_t LOOP1;
  volatile uint32_t RESERVED_1028[14];
  volatile uint32_t RECT0;
  volatile uint32_t RESERVED_1064[39];
  volatile uint32_t CH0_CTRL;
  volatile uint32_t CH1_CTRL;
  volatile uint32_t CH2_CTRL;
  volatile uint32_t CH3_CTRL;
  volatile uint32_t CH4_CTRL;
  volatile uint32_t CH5_CTRL;
  volatile uint32_t CH6_CTRL;
  volatile uint32_t CH7_CTRL;
  volatile uint32_t CH8_CTRL;
  volatile uint32_t CH9_CTRL;
  volatile uint32_t CH10_CTRL;
  volatile uint32_t CH11_CTRL;
} zl_dma_t;

#define ZL_DMA ((zl_dma_t *)0x400C2000u)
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
  volatile uint32_t KEYHA;
  volatile uint32_t KEYHB;
  volatile uint32_t KEYHC;
  volatile uint32_t KEYHD;
} zl_aes_t;

#define ZL_AES ((zl_aes_t *)0x400E0000u)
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
} zl_msc_t;

#define ZL_MSC ((zl_msc_t *)0x400C0000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4;
  volatile uint32_t LOCK;
  volatile uint32_t RESERVED_C[6];
  volatile uint32_t AUXCTRL;
  volatile uint32_t RESERVED_28;
  volatile uint32_t EM4CONF;
  volatile uint32_t BUCTRL;
  volatile uint32_t PWRCONF;
  volatile uint32_t BUINACT;
  volatile uint32_t BUACT;
  volatile uint32_t STATUS;
  volatile uint32_t ROUTE;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t BUBODBUVINCAL;
  volatile uint32_t BUBODUNREGCAL;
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
  volatile uint32_t RESERVED_64;
  volatile uint32_t LFAPRESC0;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t LFBPRESC0;
  volatile uint32_t RESERVED_74;
  volatile uint32_t PCNTCTRL;
  volatile uint32_t LCDCTRL;
  volatile uint32_t ROUTE;
  volatile uint32_t LOCK;
} zl_cmu_t;

#define ZL_CMU ((zl_cmu_t *)0x400C8000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t TIMCTRL;
  volatile uint32_t PERCTRL;
  volatile uint32_t DECCTRL;
  volatile uint32_t BIASCTRL;
  volatile uint32_t CMD;
  volatile uint32_t CHEN;
  volatile uint32_t SCANRES;
  volatile uint32_t STATUS;
  volatile uint32_t PTR;
  volatile uint32_t BUFDATA;
  volatile uint32_t CURCH;
  volatile uint32_t DECSTATE;
  volatile uint32_t SENSORSTATE;
  volatile uint32_t IDLECONF;
  volatile uint32_t ALTEXCONF;
  volatile uint32_t IF;
  volatile uint32_t IFC;
  volatile uint32_t IFS;
  volatile uint32_t IEN;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t ROUTE;
  volatile uint32_t POWERDOWN;
  volatile uint32_t RESERVED_5C[105];
  volatile uint32_t ST0_TCONFA;
  volatile uint32_t ST0_TCONFB;
  volatile uint32_t ST1_TCONFA;
  volatile uint32_t ST1_TCONFB;
  volatile uint32_t ST2_TCONFA;
  volatile uint32_t ST2_TCONFB;
  volatile uint32_t ST3_TCONFA;
  volatile uint32_t ST3_TCONFB;
  volatile uint32_t ST4_TCONFA;
  volatile uint32_t ST4_TCONFB;
  volatile uint32_t ST5_TCONFA;
  volatile uint32_t ST5_TCONFB;
  volatile uint32_t ST6_TCONFA;
  volatile uint32_t ST6_TCONFB;
  volatile uint32_t ST7_TCONFA;
  volatile uint32_t ST7_TCONFB;
  volatile uint32_t ST8_TCONFA;
  volatile uint32_t ST8_TCONFB;
  volatile uint32_t ST9_TCONFA;
  volatile uint32_t ST9_TCONFB;
  volatile uint32_t ST10_TCONFA;
  volatile uint32_t ST10_TCONFB;
  volatile uint32_t ST11_TCONFA;
  volatile uint32_t ST11_TCONFB;
  volatile uint32_t ST12_TCONFA;
  volatile uint32_t ST12_TCONFB;
  volatile uint32_t ST13_TCONFA;
  volatile uint32_t ST13_TCONFB;
  volatile uint32_t ST14_TCONFA;
  volatile uint32_t ST14_TCONFB;
  volatile uint32_t ST15_TCONFA;
  volatile uint32_t ST15_TCONFB;
  volatile uint32_t BUF0_DATA;
  volatile uint32_t BUF1_DATA;
  volatile uint32_t BUF2_DATA;
  volatile uint32_t BUF3_DATA;
  volatile uint32_t BUF4_DATA;
  volatile uint32_t BUF5_DATA;
  volatile uint32_t BUF6_DATA;
  volatile uint32_t BUF7_DATA;
  volatile uint32_t BUF8_DATA;
  volatile uint32_t BUF9_DATA;
  volatile uint32_t BUF10_DATA;
  volatile uint32_t BUF11_DATA;
  volatile uint32_t BUF12_DATA;
  volatile uint32_t BUF13_DATA;
  volatile uint32_t BUF14_DATA;
  volatile uint32_t BUF15_DATA;
  volatile uint32_t CH0_TIMING;
  volatile uint32_t CH0_INTERACT;
  volatile uint32_t CH0_EVAL;
  volatile uint32_t RESERVED_2CC;
  volatile uint32_t CH1_TIMING;
  volatile uint32_t CH1_INTERACT;
  volatile uint32_t CH1_EVAL;
  volatile uint32_t RESERVED_2DC;
  volatile uint32_t CH2_TIMING;
  volatile uint32_t CH2_INTERACT;
  volatile uint32_t CH2_EVAL;
  volatile uint32_t RESERVED_2EC;
  volatile uint32_t CH3_TIMING;
  volatile uint32_t CH3_INTERACT;
  volatile uint32_t CH3_EVAL;
  volatile uint32_t RESERVED_2FC;
  volatile uint32_t CH4_TIMING;
  volatile uint32_t CH4_INTERACT;
  volatile uint32_t CH4_EVAL;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t CH5_TIMING;
  volatile uint32_t CH5_INTERACT;
  volatile uint32_t CH5_EVAL;
  volatile uint32_t RESERVED_31C;
  volatile uint32_t CH6_TIMING;
  volatile uint32_t CH6_INTERACT;
  volatile uint32_t CH6_EVAL;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t CH7_TIMING;
  volatile uint32_t CH7_INTERACT;
  volatile uint32_t CH7_EVAL;
  volatile uint32_t RESERVED_33C;
  volatile uint32_t CH8_TIMING;
  volatile uint32_t CH8_INTERACT;
  volatile uint32_t CH8_EVAL;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t CH9_TIMING;
  volatile uint32_t CH9_INTERACT;
  volatile uint32_t CH9_EVAL;
  volatile uint32_t RESERVED_35C;
  volatile uint32_t CH10_TIMING;
  volatile uint32_t CH10_INTERACT;
  volatile uint32_t CH10_EVAL;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t CH11_TIMING;
  volatile uint32_t CH11_INTERACT;
  volatile uint32_t CH11_EVAL;
  volatile uint32_t RESERVED_37C;
  volatile uint32_t CH12_TIMING;
  volatile uint32_t CH12_INTERACT;
  volatile uint32_t CH12_EVAL;
  volatile uint32_t RESERVED_38C;
  volatile uint32_t CH13_TIMING;
  volatile uint32_t CH13_INTERACT;
  volatile uint32_t CH13_EVAL;
  volatile uint32_t RESERVED_39C;
  volatile uint32_t CH14_TIMING;
  volatile uint32_t CH14_INTERACT;
  volatile uint32_t CH14_EVAL;
  volatile uint32_t RESERVED_3AC;
  volatile uint32_t CH15_TIMING;
  volatile uint32_t CH15_INTERACT;
  volatile uint32_t CH15_EVAL;
} zl_lesense_t;

#define ZL_LESENSE ((zl_lesense_t *)0x4008C000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t ADDRTIMING;
  volatile uint32_t RDTIMING;
  volatile uint32_t WRTIMING;
  volatile uint32_t POLARITY;
  volatile uint32_t ROUTE;
  volatile uint32_t ADDRTIMING1;
  volatile uint32_t RDTIMING1;
  volatile uint32_t WRTIMING1;
  volatile uint32_t POLARITY1;
  volatile uint32_t ADDRTIMING2;
  volatile uint32_t RDTIMING2;
  volatile uint32_t WRTIMING2;
  volatile uint32_t POLARITY2;
  volatile uint32_t ADDRTIMING3;
  volatile uint32_t RDTIMING3;
  volatile uint32_t WRTIMING3;
  volatile uint32_t POLARITY3;
  volatile uint32_t PAGECTRL;
  volatile uint32_t NANDCTRL;
  volatile uint32_t CMD;
  volatile uint32_t STATUS;
  volatile uint32_t ECCPARITY;
  volatile uint32_t TFTCTRL;
  volatile uint32_t TFTSTATUS;
  volatile uint32_t TFTFRAMEBASE;
  volatile uint32_t TFTSTRIDE;
  volatile uint32_t TFTSIZE;
  volatile uint32_t TFTHPORCH;
  volatile uint32_t TFTVPORCH;
  volatile uint32_t TFTTIMING;
  volatile uint32_t TFTPOLARITY;
  volatile uint32_t TFTDD;
  volatile uint32_t TFTALPHA;
  volatile uint32_t TFTPIXEL0;
  volatile uint32_t TFTPIXEL1;
  volatile uint32_t TFTPIXEL;
  volatile uint32_t TFTMASK;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
} zl_ebi_t;

#define ZL_EBI ((zl_ebi_t *)0x40008000u)
typedef struct {
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
} zl_fpueh_t;

#define ZL_FPUEH ((zl_fpueh_t *)0x400C1C00u)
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
#define ZL_USART2 ((zl_usart0_t *)0x4000C800u)
#define ZL_UART0 ((zl_usart0_t *)0x4000E000u)
#define ZL_UART1 ((zl_usart0_t *)0x4000E400u)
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
#define ZL_TIMER3 ((zl_timer0_t *)0x40010C00u)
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
#define ZL_ACMP1 ((zl_acmp0_t *)0x40001400u)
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
#define ZL_LEUART1 ((zl_leuart0_t *)0x40084400u)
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
  volatile uint32_t STATUS;
  volatile uint32_t CNT;
  volatile uint32_t COMP0;
  volatile uint32_t COMP1;
  volatile uint32_t REP0;
  volatile uint32_t REP1;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t FREEZE;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t ROUTE;
} zl_letimer0_t;

#define ZL_LETIMER0 ((zl_letimer0_t *)0x40082000u)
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
#define ZL_PCNT1 ((zl_pcnt0_t *)0x40086400u)
#define ZL_PCNT2 ((zl_pcnt0_t *)0x40086800u)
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
#define ZL_I2C1 ((zl_i2c0_t *)0x4000A400u)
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
  volatile uint32_t CH6_CTRL;
  volatile uint32_t CH7_CTRL;
  volatile uint32_t CH8_CTRL;
  volatile uint32_t CH9_CTRL;
  volatile uint32_t CH10_CTRL;
  volatile uint32_t CH11_CTRL;
} zl_prs_t;

#define ZL_PRS ((zl_prs_t *)0x400CC000u)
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
  volatile uint32_t STATUS;
  volatile uint32_t CH0CTRL;
  volatile uint32_t CH1CTRL;
  volatile uint32_t IEN;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t CH0DATA;
  volatile uint32_t CH1DATA;
  volatile uint32_t COMBDATA;
  volatile uint32_t CAL;
  volatile uint32_t BIASPROG;
  volatile uint32_t RESERVED_34[8];
  volatile uint32_t OPACTRL;
  volatile uint32_t OPAOFFSET;
  volatile uint32_t OPA0MUX;
  volatile uint32_t OPA1MUX;
  volatile uint32_t OPA2MUX;
} zl_dac0_t;

#define ZL_DAC0 ((zl_dac0_t *)0x40004000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t DISPCTRL;
  volatile uint32_t SEGEN;
  volatile uint32_t BACTRL;
  volatile uint32_t STATUS;
  volatile uint32_t AREGA;
  volatile uint32_t AREGB;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t SEGD0L;
  volatile uint32_t SEGD1L;
  volatile uint32_t SEGD2L;
  volatile uint32_t SEGD3L;
  volatile uint32_t SEGD0H;
  volatile uint32_t SEGD1H;
  volatile uint32_t SEGD2H;
  volatile uint32_t SEGD3H;
  volatile uint32_t FREEZE;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t RESERVED_68[19];
  volatile uint32_t SEGD4H;
  volatile uint32_t SEGD5H;
  volatile uint32_t SEGD6H;
  volatile uint32_t SEGD7H;
  volatile uint32_t RESERVED_C4[2];
  volatile uint32_t SEGD4L;
  volatile uint32_t SEGD5L;
  volatile uint32_t SEGD6L;
  volatile uint32_t SEGD7L;
} zl_lcd_t;

#define ZL_LCD ((zl_lcd_t *)0x4008A000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t LPMODE;
  volatile uint32_t CNT;
  volatile uint32_t COMP0;
  volatile uint32_t TIMESTAMP;
  volatile uint32_t LFXOFDET;
  volatile uint32_t STATUS;
  volatile uint32_t CMD;
  volatile uint32_t POWERDOWN;
  volatile uint32_t LOCK;
  volatile uint32_t IF;
  volatile uint32_t IFS;
  volatile uint32_t IFC;
  volatile uint32_t IEN;
  volatile uint32_t FREEZE;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t RET0_REG;
  volatile uint32_t RET1_REG;
  volatile uint32_t RET2_REG;
  volatile uint32_t RET3_REG;
  volatile uint32_t RET4_REG;
  volatile uint32_t RET5_REG;
  volatile uint32_t RET6_REG;
  volatile uint32_t RET7_REG;
  volatile uint32_t RET8_REG;
  volatile uint32_t RET9_REG;
  volatile uint32_t RET10_REG;
  volatile uint32_t RET11_REG;
  volatile uint32_t RET12_REG;
  volatile uint32_t RET13_REG;
  volatile uint32_t RET14_REG;
  volatile uint32_t RET15_REG;
  volatile uint32_t RET16_REG;
  volatile uint32_t RET17_REG;
  volatile uint32_t RET18_REG;
  volatile uint32_t RET19_REG;
  volatile uint32_t RET20_REG;
  volatile uint32_t RET21_REG;
  volatile uint32_t RET22_REG;
  volatile uint32_t RET23_REG;
  volatile uint32_t RET24_REG;
  volatile uint32_t RET25_REG;
  volatile uint32_t RET26_REG;
  volatile uint32_t RET27_REG;
  volatile uint32_t RET28_REG;
  volatile uint32_t RET29_REG;
  volatile uint32_t RET30_REG;
  volatile uint32_t RET31_REG;
  volatile uint32_t RET32_REG;
  volatile uint32_t RET33_REG;
  volatile uint32_t RET34_REG;
  volatile uint32_t RET35_REG;
  volatile uint32_t RET36_REG;
  volatile uint32_t RET37_REG;
  volatile uint32_t RET38_REG;
  volatile uint32_t RET39_REG;
  volatile uint32_t RET40_REG;
  volatile uint32_t RET41_REG;
  volatile uint32_t RET42_REG;
  volatile uint32_t RET43_REG;
  volatile uint32_t RET44_REG;
  volatile uint32_t RET45_REG;
  volatile uint32_t RET46_REG;
  volatile uint32_t RET47_REG;
  volatile uint32_t RET48_REG;
  volatile uint32_t RET49_REG;
  volatile uint32_t RET50_REG;
  volatile uint32_t RET51_REG;
  volatile uint32_t RET52_REG;
  volatile uint32_t RET53_REG;
  volatile uint32_t RET54_REG;
  volatile uint32_t RET55_REG;
  volatile uint32_t RET56_REG;
  volatile uint32_t RET57_REG;
  volatile uint32_t RET58_REG;
  volatile uint32_t RET59_REG;
  volatile uint32_t RET60_REG;
  volatile uint32_t RET61_REG;
  volatile uint32_t RET62_REG;
  volatile uint32_t RET63_REG;
  volatile uint32_t RET64_REG;
  volatile uint32_t RET65_REG;
  volatile uint32_t RET66_REG;
  volatile uint32_t RET67_REG;
  volatile uint32_t RET68_REG;
  volatile uint32_t RET69_REG;
  volatile uint32_t RET70_REG;
  volatile uint32_t RET71_REG;
  volatile uint32_t RET72_REG;
  volatile uint32_t RET73_REG;
  volatile uint32_t RET74_REG;
  volatile uint32_t RET75_REG;
  volatile uint32_t RET76_REG;
  volatile uint32_t RET77_REG;
  volatile uint32_t RET78_REG;
  volatile uint32_t RET79_REG;
  volatile uint32_t RET80_REG;
  volatile uint32_t RET81_REG;
  volatile uint32_t RET82_REG;
  volatile uint32_t RET83_REG;
  volatile uint32_t RET84_REG;
  volatile uint32_t RET85_REG;
  volatile uint32_t RET86_REG;
  volatile uint32_t RET87_REG;
  volatile uint32_t RET88_REG;
  volatile uint32_t RET89_REG;
  volatile uint32_t RET90_REG;
  volatile uint32_t RET91_REG;
  volatile uint32_t RET92_REG;
  volatile uint32_t RET93_REG;
  volatile uint32_t RET94_REG;
  volatile uint32_t RET95_REG;
  volatile uint32_t RET96_REG;
  volatile uint32_t RET97_REG;
  volatile uint32_t RET98_REG;
  volatile uint32_t RET99_REG;
  volatile uint32_t RET100_REG;
  volatile uint32_t RET101_REG;
  volatile uint32_t RET102_REG;
  volatile uint32_t RET103_REG;
  volatile uint32_t RET104_REG;
  volatile uint32_t RET105_REG;
  volatile uint32_t RET106_REG;
  volatile uint32_t RET107_REG;
  volatile uint32_t RET108_REG;
  volatile uint32_t RET109_REG;
  volatile uint32_t RET110_REG;
  volatile uint32_t RET111_REG;
  volatile uint32_t RET112_REG;
  volatile uint32_t RET113_REG;
  volatile uint32_t RET114_REG;
  volatile uint32_t RET115_REG;
  volatile uint32_t RET116_REG;
  volatile uint32_t RET117_REG;
  volatile uint32_t RET118_REG;
  volatile uint32_t RET119_REG;
  volatile uint32_t RET120_REG;
  volatile uint32_t RET121_REG;
  volatile uint32_t RET122_REG;
  volatile uint32_t RET123_REG;
  volatile uint32_t RET124_REG;
  volatile uint32_t RET125_REG;
  volatile uint32_t RET126_REG;
  volatile uint32_t RET127_REG;
} zl_burtc_t;

#define ZL_BURTC ((zl_burtc_t *)0x40081000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMD;
  volatile uint32_t SYNCBUSY;
} zl_wdog_t;

#define ZL_WDOG ((zl_wdog_t *)0x40088000u)
typedef struct {
  volatile uint32_t ETMCR;
  volatile uint32_t ETMCCR;
  volatile uint32_t ETMTRIGGER;
  volatile uint32_t RESERVED_C;
  volatile uint32_t ETMSR;
  volatile uint32_t ETMSCR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t ETMTEEVR;
  volatile uint32_t ETMTECR1;
  volatile uint32_t RESERVED_28;
  volatile uint32_t ETMFFLR;
  volatile uint32_t RESERVED_30[68];
  volatile uint32_t ETMCNTRLDVR1;
  volatile uint32_t RESERVED_144[39];
  volatile uint32_t ETMSYNCFR;
  volatile uint32_t ETMIDR;
  volatile uint32_t ETMCCER;
  volatile uint32_t RESERVED_1EC;
  volatile uint32_t ETMTESSEICR;
  volatile uint32_t RESERVED_1F4;
  volatile uint32_t ETMTSEVR;
  volatile uint32_t RESERVED_1FC;
  volatile uint32_t ETMTRACEIDR;
  volatile uint32_t RESERVED_204;
  volatile uint32_t ETMIDR2;
  volatile uint32_t RESERVED_20C[66];
  volatile uint32_t ETMPDSR;
  volatile uint32_t RESERVED_318[754];
  volatile uint32_t ETMISCIN;
  volatile uint32_t RESERVED_EE4;
  volatile uint32_t ITTRIGOUT;
  volatile uint32_t RESERVED_EEC;
  volatile uint32_t ETMITATBCTR2;
  volatile uint32_t RESERVED_EF4;
  volatile uint32_t ETMITATBCTR0;
  volatile uint32_t RESERVED_EFC;
  volatile uint32_t ETMITCTRL;
  volatile uint32_t RESERVED_F04[39];
  volatile uint32_t ETMCLAIMSET;
  volatile uint32_t ETMCLAIMCLR;
  volatile uint32_t RESERVED_FA8[2];
  volatile uint32_t ETMLAR;
  volatile uint32_t ETMLSR;
  volatile uint32_t ETMAUTHSTATUS;
  volatile uint32_t RESERVED_FBC[4];
  volatile uint32_t ETMDEVTYPE;
  volatile uint32_t ETMPIDR4;
  volatile uint32_t ETMPIDR5;
  volatile uint32_t ETMPIDR6;
  volatile uint32_t ETMPIDR7;
  volatile uint32_t ETMPIDR0;
  volatile uint32_t ETMPIDR1;
  volatile uint32_t ETMPIDR2;
  volatile uint32_t ETMPIDR3;
  volatile uint32_t ETMCIDR0;
  volatile uint32_t ETMCIDR1;
  volatile uint32_t ETMCIDR2;
  volatile uint32_t ETMCIDR3;
} zl_etm_t;

#define ZL_ETM ((zl_etm_t *)0xE0041000u)

#endif /* ZL_CHIP_REGISTERS_H */
