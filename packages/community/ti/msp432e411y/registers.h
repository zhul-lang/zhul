/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MSP432E411Y（CPU CM4，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t LOAD;
  volatile uint32_t VALUE;
  volatile uint32_t CTL;
  volatile uint32_t ICR;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t RESERVED_18[256];
  volatile uint32_t TEST;
  volatile uint32_t RESERVED_41C[505];
  volatile uint32_t LOCK;
} zl_watchdog0_t;

#define ZL_WATCHDOG0 ((zl_watchdog0_t *)0x40000000u)
#define ZL_WATCHDOG1 ((zl_watchdog0_t *)0x40001000u)
typedef struct {
  volatile uint32_t CR0;
  volatile uint32_t CR1;
  volatile uint32_t DR;
  volatile uint32_t SR;
  volatile uint32_t CPSR;
  volatile uint32_t IM;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
  volatile uint32_t DMACTL;
  volatile uint32_t RESERVED_28[998];
  volatile uint32_t PP;
  volatile uint32_t RESERVED_FC4;
  volatile uint32_t CC;
} zl_ssi0_t;

#define ZL_SSI0 ((zl_ssi0_t *)0x40008000u)
#define ZL_SSI1 ((zl_ssi0_t *)0x40009000u)
#define ZL_SSI2 ((zl_ssi0_t *)0x4000A000u)
#define ZL_SSI3 ((zl_ssi0_t *)0x4000B000u)
typedef struct {
  volatile uint32_t DR;
  union {
    volatile uint32_t RSR;
    volatile uint32_t ECR;
  };
  volatile uint32_t RESERVED_8[4];
  volatile uint32_t FR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t ILPR;
  volatile uint32_t IBRD;
  volatile uint32_t FBRD;
  volatile uint32_t LCRH;
  volatile uint32_t CTL;
  volatile uint32_t IFLS;
  volatile uint32_t IM;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
  volatile uint32_t DMACTL;
  volatile uint32_t RESERVED_4C[22];
  volatile uint32_t _9BITADDR;
  volatile uint32_t _9BITAMASK;
  volatile uint32_t RESERVED_AC[965];
  volatile uint32_t PP;
  volatile uint32_t RESERVED_FC4;
  volatile uint32_t CC;
} zl_uart0_t;

#define ZL_UART0 ((zl_uart0_t *)0x4000C000u)
#define ZL_UART1 ((zl_uart0_t *)0x4000D000u)
#define ZL_UART2 ((zl_uart0_t *)0x4000E000u)
#define ZL_UART3 ((zl_uart0_t *)0x4000F000u)
#define ZL_UART4 ((zl_uart0_t *)0x40010000u)
#define ZL_UART5 ((zl_uart0_t *)0x40011000u)
#define ZL_UART6 ((zl_uart0_t *)0x40012000u)
#define ZL_UART7 ((zl_uart0_t *)0x40013000u)
typedef struct {
  volatile uint32_t MSA;
  volatile uint32_t MCS;
  volatile uint32_t MDR;
  volatile uint32_t MTPR;
  volatile uint32_t MIMR;
  volatile uint32_t MRIS;
  volatile uint32_t MMIS;
  volatile uint32_t MICR;
  volatile uint32_t MCR;
  volatile uint32_t MCLKOCNT;
  volatile uint32_t RESERVED_28;
  volatile uint32_t MBMON;
  volatile uint32_t MBLEN;
  volatile uint32_t MBCNT;
  volatile uint32_t RESERVED_38[498];
  volatile uint32_t SOAR;
  volatile uint32_t SCSR;
  volatile uint32_t SDR;
  volatile uint32_t SIMR;
  volatile uint32_t SRIS;
  volatile uint32_t SMIS;
  volatile uint32_t SICR;
  volatile uint32_t SOAR2;
  volatile uint32_t SACKCTL;
  volatile uint32_t RESERVED_824[439];
  volatile uint32_t FIFODATA;
  volatile uint32_t FIFOCTL;
  volatile uint32_t FIFOSTATUS;
  volatile uint32_t RESERVED_F0C[45];
  volatile uint32_t PP;
  volatile uint32_t PC;
} zl_i2c0_t;

#define ZL_I2C0 ((zl_i2c0_t *)0x40020000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40021000u)
#define ZL_I2C2 ((zl_i2c0_t *)0x40022000u)
#define ZL_I2C3 ((zl_i2c0_t *)0x40023000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t SYNC;
  volatile uint32_t ENABLE;
  volatile uint32_t INVERT;
  volatile uint32_t FAULT;
  volatile uint32_t INTEN;
  volatile uint32_t RIS;
  volatile uint32_t ISC;
  volatile uint32_t STATUS;
  volatile uint32_t FAULTVAL;
  volatile uint32_t ENUPD;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t _0_CTL;
  volatile uint32_t _0_INTEN;
  volatile uint32_t _0_RIS;
  volatile uint32_t _0_ISC;
  volatile uint32_t _0_LOAD;
  volatile uint32_t _0_COUNT;
  volatile uint32_t _0_CMPA;
  volatile uint32_t _0_CMPB;
  volatile uint32_t _0_GENA;
  volatile uint32_t _0_GENB;
  volatile uint32_t _0_DBCTL;
  volatile uint32_t _0_DBRISE;
  volatile uint32_t _0_DBFALL;
  volatile uint32_t _0_FLTSRC0;
  volatile uint32_t _0_FLTSRC1;
  volatile uint32_t _0_MINFLTPER;
  volatile uint32_t _1_CTL;
  volatile uint32_t _1_INTEN;
  volatile uint32_t _1_RIS;
  volatile uint32_t _1_ISC;
  volatile uint32_t _1_LOAD;
  volatile uint32_t _1_COUNT;
  volatile uint32_t _1_CMPA;
  volatile uint32_t _1_CMPB;
  volatile uint32_t _1_GENA;
  volatile uint32_t _1_GENB;
  volatile uint32_t _1_DBCTL;
  volatile uint32_t _1_DBRISE;
  volatile uint32_t _1_DBFALL;
  volatile uint32_t _1_FLTSRC0;
  volatile uint32_t _1_FLTSRC1;
  volatile uint32_t _1_MINFLTPER;
  volatile uint32_t _2_CTL;
  volatile uint32_t _2_INTEN;
  volatile uint32_t _2_RIS;
  volatile uint32_t _2_ISC;
  volatile uint32_t _2_LOAD;
  volatile uint32_t _2_COUNT;
  volatile uint32_t _2_CMPA;
  volatile uint32_t _2_CMPB;
  volatile uint32_t _2_GENA;
  volatile uint32_t _2_GENB;
  volatile uint32_t _2_DBCTL;
  volatile uint32_t _2_DBRISE;
  volatile uint32_t _2_DBFALL;
  volatile uint32_t _2_FLTSRC0;
  volatile uint32_t _2_FLTSRC1;
  volatile uint32_t _2_MINFLTPER;
  volatile uint32_t _3_CTL;
  volatile uint32_t _3_INTEN;
  volatile uint32_t _3_RIS;
  volatile uint32_t _3_ISC;
  volatile uint32_t _3_LOAD;
  volatile uint32_t _3_COUNT;
  volatile uint32_t _3_CMPA;
  volatile uint32_t _3_CMPB;
  volatile uint32_t _3_GENA;
  volatile uint32_t _3_GENB;
  volatile uint32_t _3_DBCTL;
  volatile uint32_t _3_DBRISE;
  volatile uint32_t _3_DBFALL;
  volatile uint32_t _3_FLTSRC0;
  volatile uint32_t _3_FLTSRC1;
  volatile uint32_t _3_MINFLTPER;
  volatile uint32_t RESERVED_140[432];
  volatile uint32_t _0_FLTSEN;
  volatile uint32_t _0_FLTSTAT0;
  volatile uint32_t _0_FLTSTAT1;
  volatile uint32_t RESERVED_80C[29];
  volatile uint32_t _1_FLTSEN;
  volatile uint32_t _1_FLTSTAT0;
  volatile uint32_t _1_FLTSTAT1;
  volatile uint32_t RESERVED_88C[29];
  volatile uint32_t _2_FLTSEN;
  volatile uint32_t _2_FLTSTAT0;
  volatile uint32_t _2_FLTSTAT1;
  volatile uint32_t RESERVED_90C[29];
  volatile uint32_t _3_FLTSEN;
  volatile uint32_t _3_FLTSTAT0;
  volatile uint32_t _3_FLTSTAT1;
  volatile uint32_t RESERVED_98C[397];
  volatile uint32_t PP;
  volatile uint32_t RESERVED_FC4;
  volatile uint32_t CC;
} zl_pwm0_t;

#define ZL_PWM0 ((zl_pwm0_t *)0x40028000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t STAT;
  volatile uint32_t POS;
  volatile uint32_t MAXPOS;
  volatile uint32_t LOAD;
  volatile uint32_t TIME;
  volatile uint32_t COUNT;
  volatile uint32_t SPEED;
  volatile uint32_t INTEN;
  volatile uint32_t RIS;
  volatile uint32_t ISC;
} zl_qei0_t;

#define ZL_QEI0 ((zl_qei0_t *)0x4002C000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t TAMR;
  volatile uint32_t TBMR;
  volatile uint32_t CTL;
  volatile uint32_t SYNC;
  volatile uint32_t RESERVED_14;
  volatile uint32_t IMR;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
  volatile uint32_t TAILR;
  volatile uint32_t TBILR;
  volatile uint32_t TAMATCHR;
  volatile uint32_t TBMATCHR;
  volatile uint32_t TAPR;
  volatile uint32_t TBPR;
  volatile uint32_t TAPMR;
  volatile uint32_t TBPMR;
  volatile uint32_t TAR;
  volatile uint32_t TBR;
  volatile uint32_t TAV;
  volatile uint32_t TBV;
  volatile uint32_t RTCPD;
  volatile uint32_t TAPS;
  volatile uint32_t TBPS;
  volatile uint32_t TAPV;
  volatile uint32_t TBPV;
  volatile uint32_t DMAEV;
  volatile uint32_t ADCEV;
  volatile uint32_t RESERVED_74[979];
  volatile uint32_t PP;
} zl_timer0_t;

#define ZL_TIMER0 ((zl_timer0_t *)0x40030000u)
#define ZL_TIMER1 ((zl_timer0_t *)0x40031000u)
#define ZL_TIMER2 ((zl_timer0_t *)0x40032000u)
#define ZL_TIMER3 ((zl_timer0_t *)0x40033000u)
#define ZL_TIMER4 ((zl_timer0_t *)0x40034000u)
#define ZL_TIMER5 ((zl_timer0_t *)0x40035000u)
typedef struct {
  volatile uint32_t ACTSS;
  volatile uint32_t RIS;
  volatile uint32_t IM;
  volatile uint32_t ISC;
  volatile uint32_t OSTAT;
  volatile uint32_t EMUX;
  volatile uint32_t USTAT;
  volatile uint32_t TSSEL;
  volatile uint32_t SSPRI;
  volatile uint32_t SPC;
  volatile uint32_t PSSI;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SAC;
  volatile uint32_t DCISC;
  volatile uint32_t CTL;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t SSMUX0;
  volatile uint32_t SSCTL0;
  volatile uint32_t SSFIFO0;
  volatile uint32_t SSFSTAT0;
  volatile uint32_t SSOP0;
  volatile uint32_t SSDC0;
  volatile uint32_t SSEMUX0;
  volatile uint32_t SSTSH0;
  volatile uint32_t SSMUX1;
  volatile uint32_t SSCTL1;
  volatile uint32_t SSFIFO1;
  volatile uint32_t SSFSTAT1;
  volatile uint32_t SSOP1;
  volatile uint32_t SSDC1;
  volatile uint32_t SSEMUX1;
  volatile uint32_t SSTSH1;
  volatile uint32_t SSMUX2;
  volatile uint32_t SSCTL2;
  volatile uint32_t SSFIFO2;
  volatile uint32_t SSFSTAT2;
  volatile uint32_t SSOP2;
  volatile uint32_t SSDC2;
  volatile uint32_t SSEMUX2;
  volatile uint32_t SSTSH2;
  volatile uint32_t SSMUX3;
  volatile uint32_t SSCTL3;
  volatile uint32_t SSFIFO3;
  volatile uint32_t SSFSTAT3;
  volatile uint32_t SSOP3;
  volatile uint32_t SSDC3;
  volatile uint32_t SSEMUX3;
  volatile uint32_t SSTSH3;
  volatile uint32_t RESERVED_C0[784];
  volatile uint32_t DCRIC;
  volatile uint32_t RESERVED_D04[63];
  volatile uint32_t DCCTL0;
  volatile uint32_t DCCTL1;
  volatile uint32_t DCCTL2;
  volatile uint32_t DCCTL3;
  volatile uint32_t DCCTL4;
  volatile uint32_t DCCTL5;
  volatile uint32_t DCCTL6;
  volatile uint32_t DCCTL7;
  volatile uint32_t RESERVED_E20[8];
  volatile uint32_t DCCMP0;
  volatile uint32_t DCCMP1;
  volatile uint32_t DCCMP2;
  volatile uint32_t DCCMP3;
  volatile uint32_t DCCMP4;
  volatile uint32_t DCCMP5;
  volatile uint32_t DCCMP6;
  volatile uint32_t DCCMP7;
  volatile uint32_t RESERVED_E60[88];
  volatile uint32_t PP;
  volatile uint32_t PC;
  volatile uint32_t CC;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x40038000u)
#define ZL_ADC1 ((zl_adc0_t *)0x40039000u)
typedef struct {
  volatile uint32_t ACMIS;
  volatile uint32_t ACRIS;
  volatile uint32_t ACINTEN;
  volatile uint32_t RESERVED_C;
  volatile uint32_t ACREFCTL;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t ACSTAT0;
  volatile uint32_t ACCTL0;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t ACSTAT1;
  volatile uint32_t ACCTL1;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t ACSTAT2;
  volatile uint32_t ACCTL2;
  volatile uint32_t RESERVED_68[982];
  volatile uint32_t PP;
} zl_comp_t;

#define ZL_COMP ((zl_comp_t *)0x4003C000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t STS;
  volatile uint32_t ERR;
  volatile uint32_t BIT;
  volatile uint32_t INT;
  volatile uint32_t TST;
  volatile uint32_t BRPE;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t IF1CRQ;
  volatile uint32_t IF1CMSK;
  volatile uint32_t IF1MSK1;
  volatile uint32_t IF1MSK2;
  volatile uint32_t IF1ARB1;
  volatile uint32_t IF1ARB2;
  volatile uint32_t IF1MCTL;
  volatile uint32_t IF1DA1;
  volatile uint32_t IF1DA2;
  volatile uint32_t IF1DB1;
  volatile uint32_t IF1DB2;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t IF2CRQ;
  volatile uint32_t IF2CMSK;
  volatile uint32_t IF2MSK1;
  volatile uint32_t IF2MSK2;
  volatile uint32_t IF2ARB1;
  volatile uint32_t IF2ARB2;
  volatile uint32_t IF2MCTL;
  volatile uint32_t IF2DA1;
  volatile uint32_t IF2DA2;
  volatile uint32_t IF2DB1;
  volatile uint32_t IF2DB2;
  volatile uint32_t RESERVED_AC[21];
  volatile uint32_t TXRQ1;
  volatile uint32_t TXRQ2;
  volatile uint32_t RESERVED_108[6];
  volatile uint32_t NWDA1;
  volatile uint32_t NWDA2;
  volatile uint32_t RESERVED_128[6];
  volatile uint32_t MSG1INT;
  volatile uint32_t MSG2INT;
  volatile uint32_t RESERVED_148[6];
  volatile uint32_t MSG1VAL;
  volatile uint32_t MSG2VAL;
} zl_can0_t;

#define ZL_CAN0 ((zl_can0_t *)0x40040000u)
#define ZL_CAN1 ((zl_can0_t *)0x40041000u)
typedef struct {
  volatile uint32_t RESERVED_0[8];
  volatile uint32_t FIFO0;
  volatile uint32_t FIFO1;
  volatile uint32_t FIFO2;
  volatile uint32_t FIFO3;
  volatile uint32_t FIFO4;
  volatile uint32_t FIFO5;
  volatile uint32_t FIFO6;
  volatile uint32_t FIFO7;
  volatile uint32_t RESERVED_40[114];
  volatile uint32_t DMAADDR0;
  volatile uint32_t DMACOUNT0;
  volatile uint32_t RESERVED_210[2];
  volatile uint32_t DMAADDR1;
  volatile uint32_t DMACOUNT1;
  volatile uint32_t RESERVED_220[2];
  volatile uint32_t DMAADDR2;
  volatile uint32_t DMACOUNT2;
  volatile uint32_t RESERVED_230[2];
  volatile uint32_t DMAADDR3;
  volatile uint32_t DMACOUNT3;
  volatile uint32_t RESERVED_240[2];
  volatile uint32_t DMAADDR4;
  volatile uint32_t DMACOUNT4;
  volatile uint32_t RESERVED_250[2];
  volatile uint32_t DMAADDR5;
  volatile uint32_t DMACOUNT5;
  volatile uint32_t RESERVED_260[2];
  volatile uint32_t DMAADDR6;
  volatile uint32_t DMACOUNT6;
  volatile uint32_t RESERVED_270[2];
  volatile uint32_t DMAADDR7;
  volatile uint32_t DMACOUNT7;
  volatile uint32_t RESERVED_280[96];
  volatile uint32_t EPC;
  volatile uint32_t EPCRIS;
  volatile uint32_t EPCIM;
  volatile uint32_t EPCISC;
  volatile uint32_t DRRIS;
  volatile uint32_t DRIM;
  volatile uint32_t DRISC;
  volatile uint32_t GPCS;
  volatile uint32_t RESERVED_420[4];
  volatile uint32_t VDC;
  volatile uint32_t VDCRIS;
  volatile uint32_t VDCIM;
  volatile uint32_t VDCISC;
  volatile uint32_t RESERVED_440[736];
  volatile uint32_t PP;
  volatile uint32_t PC;
  volatile uint32_t CC;
} zl_usb0_t;

/* USB0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FADDR@0x0(8 位)、POWER@0x1(8 位)、TXIS@0x2(16 位)、RXIS@0x4(16 位)、TXIE@0x6(16 位)、RXIE@0x8(16 位)、IS@0xA(8 位)、IS@0xA(8 位)、IE@0xB(8 位)、IE@0xB(8 位)、FRAME@0xC(16 位)、EPIDX@0xE(8 位)、TEST@0xF(8 位)、DEVCTL@0x60(8 位)、CCONF@0x61(8 位)、TXFIFOSZ@0x62(8 位)、RXFIFOSZ@0x63(8 位)、TXFIFOADD@0x64(16 位)、RXFIFOADD@0x66(16 位)、ULPIVBUSCTL@0x70(8 位)、ULPIREGDATA@0x74(8 位)、ULPIREGADDR@0x75(8 位)、ULPIREGCTL@0x76(8 位)、EPINFO@0x78(8 位)、RAMINFO@0x79(8 位)、CONTIM@0x7A(8 位)、VPLEN@0x7B(8 位)、HSEOF@0x7C(8 位)、FSEOF@0x7D(8 位)、LSEOF@0x7E(8 位)、TXFUNCADDR0@0x80(8 位)、TXHUBADDR0@0x82(8 位)、TXHUBPORT0@0x83(8 位)、TXFUNCADDR1@0x88(8 位)、TXHUBADDR1@0x8A(8 位)、TXHUBPORT1@0x8B(8 位)、RXFUNCADDR1@0x8C(8 位)、RXHUBADDR1@0x8E(8 位)、RXHUBPORT1@0x8F(8 位)、TXFUNCADDR2@0x90(8 位)、TXHUBADDR2@0x92(8 位)、TXHUBPORT2@0x93(8 位)、RXFUNCADDR2@0x94(8 位)、RXHUBADDR2@0x96(8 位)、RXHUBPORT2@0x97(8 位)、TXFUNCADDR3@0x98(8 位)、TXHUBADDR3@0x9A(8 位)、TXHUBPORT3@0x9B(8 位)、RXFUNCADDR3@0x9C(8 位)、RXHUBADDR3@0x9E(8 位)、RXHUBPORT3@0x9F(8 位)、TXFUNCADDR4@0xA0(8 位)、TXHUBADDR4@0xA2(8 位)、TXHUBPORT4@0xA3(8 位)、RXFUNCADDR4@0xA4(8 位)、RXHUBADDR4@0xA6(8 位)、RXHUBPORT4@0xA7(8 位)、TXFUNCADDR5@0xA8(8 位)、TXHUBADDR5@0xAA(8 位)、TXHUBPORT5@0xAB(8 位)、RXFUNCADDR5@0xAC(8 位)、RXHUBADDR5@0xAE(8 位)、RXHUBPORT5@0xAF(8 位)、TXFUNCADDR6@0xB0(8 位)、TXHUBADDR6@0xB2(8 位)、TXHUBPORT6@0xB3(8 位)、RXFUNCADDR6@0xB4(8 位)、RXHUBADDR6@0xB6(8 位)、RXHUBPORT6@0xB7(8 位)、TXFUNCADDR7@0xB8(8 位)、TXHUBADDR7@0xBA(8 位)、TXHUBPORT7@0xBB(8 位)、RXFUNCADDR7@0xBC(8 位)、RXHUBADDR7@0xBE(8 位)、RXHUBPORT7@0xBF(8 位)、CSRL0@0x102(8 位)、CSRL0@0x102(8 位)、CSRH0@0x103(8 位)、COUNT0@0x108(8 位)、TYPE0@0x10A(8 位)、NAKLMT@0x10B(8 位)、TXMAXP1@0x110(16 位)、TXCSRL1@0x112(8 位)、TXCSRL1@0x112(8 位)、TXCSRH1@0x113(8 位)、RXMAXP1@0x114(16 位)、RXCSRL1@0x116(8 位)、RXCSRL1@0x116(8 位)、RXCSRH1@0x117(8 位)、RXCSRH1@0x117(8 位)、RXCOUNT1@0x118(16 位)、TXTYPE1@0x11A(8 位)、TXINTERVAL1@0x11B(8 位)、TXINTERVAL1@0x11B(8 位)、RXTYPE1@0x11C(8 位)、RXINTERVAL1@0x11D(8 位)、RXINTERVAL1@0x11D(8 位)、TXMAXP2@0x120(16 位)、TXCSRL2@0x122(8 位)、TXCSRL2@0x122(8 位)、TXCSRH2@0x123(8 位)、RXMAXP2@0x124(16 位)、RXCSRL2@0x126(8 位)、RXCSRL2@0x126(8 位)、RXCSRH2@0x127(8 位)、RXCSRH2@0x127(8 位)、RXCOUNT2@0x128(16 位)、TXTYPE2@0x12A(8 位)、TXINTERVAL2@0x12B(8 位)、TXINTERVAL2@0x12B(8 位)、RXTYPE2@0x12C(8 位)、RXINTERVAL2@0x12D(8 位)、RXINTERVAL2@0x12D(8 位)、TXMAXP3@0x130(16 位)、TXCSRL3@0x132(8 位)、TXCSRL3@0x132(8 位)、TXCSRH3@0x133(8 位)、RXMAXP3@0x134(16 位)、RXCSRL3@0x136(8 位)、RXCSRL3@0x136(8 位)、RXCSRH3@0x137(8 位)、RXCSRH3@0x137(8 位)、RXCOUNT3@0x138(16 位)、TXTYPE3@0x13A(8 位)、TXINTERVAL3@0x13B(8 位)、TXINTERVAL3@0x13B(8 位)、RXTYPE3@0x13C(8 位)、RXINTERVAL3@0x13D(8 位)、RXINTERVAL3@0x13D(8 位)、TXMAXP4@0x140(16 位)、TXCSRL4@0x142(8 位)、TXCSRL4@0x142(8 位)、TXCSRH4@0x143(8 位)、RXMAXP4@0x144(16 位)、RXCSRL4@0x146(8 位)、RXCSRL4@0x146(8 位)、RXCSRH4@0x147(8 位)、RXCSRH4@0x147(8 位)、RXCOUNT4@0x148(16 位)、TXTYPE4@0x14A(8 位)、TXINTERVAL4@0x14B(8 位)、TXINTERVAL4@0x14B(8 位)、RXTYPE4@0x14C(8 位)、RXINTERVAL4@0x14D(8 位)、RXINTERVAL4@0x14D(8 位)、TXMAXP5@0x150(16 位)、TXCSRL5@0x152(8 位)、TXCSRL5@0x152(8 位)、TXCSRH5@0x153(8 位)、RXMAXP5@0x154(16 位)、RXCSRL5@0x156(8 位)、RXCSRL5@0x156(8 位)、RXCSRH5@0x157(8 位)、RXCSRH5@0x157(8 位)、RXCOUNT5@0x158(16 位)、TXTYPE5@0x15A(8 位)、TXINTERVAL5@0x15B(8 位)、TXINTERVAL5@0x15B(8 位)、RXTYPE5@0x15C(8 位)、RXINTERVAL5@0x15D(8 位)、RXINTERVAL5@0x15D(8 位)、TXMAXP6@0x160(16 位)、TXCSRL6@0x162(8 位)、TXCSRL6@0x162(8 位)、TXCSRH6@0x163(8 位)、RXMAXP6@0x164(16 位)、RXCSRL6@0x166(8 位)、RXCSRL6@0x166(8 位)、RXCSRH6@0x167(8 位)、RXCSRH6@0x167(8 位)、RXCOUNT6@0x168(16 位)、TXTYPE6@0x16A(8 位)、TXINTERVAL6@0x16B(8 位)、TXINTERVAL6@0x16B(8 位)、RXTYPE6@0x16C(8 位)、RXINTERVAL6@0x16D(8 位)、RXINTERVAL6@0x16D(8 位)、TXMAXP7@0x170(16 位)、TXCSRL7@0x172(8 位)、TXCSRL7@0x172(8 位)、TXCSRH7@0x173(8 位)、RXMAXP7@0x174(16 位)、RXCSRL7@0x176(8 位)、RXCSRL7@0x176(8 位)、RXCSRH7@0x177(8 位)、RXCSRH7@0x177(8 位)、RXCOUNT7@0x178(16 位)、TXTYPE7@0x17A(8 位)、TXINTERVAL7@0x17B(8 位)、TXINTERVAL7@0x17B(8 位)、RXTYPE7@0x17C(8 位)、RXINTERVAL7@0x17D(8 位)、RXINTERVAL7@0x17D(8 位)、DMAINTR@0x200(8 位)、DMACTL0@0x204(16 位)、DMACTL1@0x214(16 位)、DMACTL2@0x224(16 位)、DMACTL3@0x234(16 位)、DMACTL4@0x244(16 位)、DMACTL5@0x254(16 位)、DMACTL6@0x264(16 位)、DMACTL7@0x274(16 位)、RQPKTCOUNT1@0x304(16 位)、RQPKTCOUNT2@0x308(16 位)、RQPKTCOUNT3@0x30C(16 位)、RQPKTCOUNT4@0x310(16 位)、RQPKTCOUNT5@0x314(16 位)、RQPKTCOUNT6@0x318(16 位)、RQPKTCOUNT7@0x31C(16 位)、RXDPKTBUFDIS@0x340(16 位)、TXDPKTBUFDIS@0x342(16 位)、CTO@0x344(16 位)、HHSRTN@0x346(16 位)、HSBT@0x348(16 位)、LPMATTR@0x360(16 位)、LPMCNTRL@0x362(8 位)、LPMIM@0x363(8 位)、LPMRIS@0x364(8 位)、LPMFADDR@0x365(8 位)
 */
#define ZL_USB0 ((zl_usb0_t *)0x40050000u)
typedef struct {
  volatile uint32_t RESERVED_0[255];
  volatile uint32_t DATA;
  volatile uint32_t DIR;
  volatile uint32_t IS;
  volatile uint32_t IBE;
  volatile uint32_t IEV;
  volatile uint32_t IM;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
  volatile uint32_t AFSEL;
  volatile uint32_t RESERVED_424[55];
  volatile uint32_t DR2R;
  volatile uint32_t DR4R;
  volatile uint32_t DR8R;
  volatile uint32_t ODR;
  volatile uint32_t PUR;
  volatile uint32_t PDR;
  volatile uint32_t SLR;
  volatile uint32_t DEN;
  volatile uint32_t LOCK;
  volatile uint32_t CR;
  volatile uint32_t AMSEL;
  volatile uint32_t PCTL;
  volatile uint32_t ADCCTL;
  volatile uint32_t DMACTL;
  volatile uint32_t SI;
  volatile uint32_t DR12R;
  volatile uint32_t WAKEPEN;
  volatile uint32_t WAKELVL;
  volatile uint32_t WAKESTAT;
  volatile uint32_t RESERVED_54C[669];
  volatile uint32_t PP;
  volatile uint32_t PC;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40058000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x40059000u)
#define ZL_GPIOC ((zl_gpioa_t *)0x4005A000u)
#define ZL_GPIOD ((zl_gpioa_t *)0x4005B000u)
#define ZL_GPIOE ((zl_gpioa_t *)0x4005C000u)
#define ZL_GPIOF ((zl_gpioa_t *)0x4005D000u)
#define ZL_GPIOG ((zl_gpioa_t *)0x4005E000u)
#define ZL_GPIOH ((zl_gpioa_t *)0x4005F000u)
#define ZL_GPIOJ ((zl_gpioa_t *)0x40060000u)
#define ZL_GPIOK ((zl_gpioa_t *)0x40061000u)
#define ZL_GPIOL ((zl_gpioa_t *)0x40062000u)
#define ZL_GPIOM ((zl_gpioa_t *)0x40063000u)
#define ZL_GPION ((zl_gpioa_t *)0x40064000u)
#define ZL_GPIOP ((zl_gpioa_t *)0x40065000u)
#define ZL_GPIOQ ((zl_gpioa_t *)0x40066000u)
#define ZL_GPIOR ((zl_gpioa_t *)0x40067000u)
#define ZL_GPIOS ((zl_gpioa_t *)0x40068000u)
#define ZL_GPIOT ((zl_gpioa_t *)0x40069000u)
typedef struct {
  volatile uint32_t EESIZE;
  volatile uint32_t EEBLOCK;
  volatile uint32_t EEOFFSET;
  volatile uint32_t RESERVED_C;
  volatile uint32_t EERDWR;
  volatile uint32_t EERDWRINC;
  volatile uint32_t EEDONE;
  volatile uint32_t EESUPP;
  volatile uint32_t EEUNLOCK;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t EEPROT;
  volatile uint32_t EEPASS0;
  volatile uint32_t EEPASS1;
  volatile uint32_t EEPASS2;
  volatile uint32_t EEINT;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t EEHIDE0;
  volatile uint32_t EEHIDE1;
  volatile uint32_t EEHIDE2;
  volatile uint32_t RESERVED_5C[9];
  volatile uint32_t EEDBGME;
  volatile uint32_t RESERVED_84[975];
  volatile uint32_t PP;
} zl_eeprom_t;

#define ZL_EEPROM ((zl_eeprom_t *)0x400AF000u)
typedef struct {
  volatile uint32_t CS;
  volatile uint32_t TIM;
  volatile uint32_t DATW;
  volatile uint32_t DATR;
  volatile uint32_t RESERVED_10[60];
  volatile uint32_t IM;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
  volatile uint32_t RESERVED_110[4];
  volatile uint32_t DMA;
  volatile uint32_t RESERVED_124[935];
  volatile uint32_t PP;
} zl_onewire0_t;

#define ZL_ONEWIRE0 ((zl_onewire0_t *)0x400B6000u)
#define ZL_I2C8 ((zl_i2c0_t *)0x400B8000u)
#define ZL_I2C9 ((zl_i2c0_t *)0x400B9000u)
#define ZL_I2C4 ((zl_i2c0_t *)0x400C0000u)
#define ZL_I2C5 ((zl_i2c0_t *)0x400C1000u)
#define ZL_I2C6 ((zl_i2c0_t *)0x400C2000u)
#define ZL_I2C7 ((zl_i2c0_t *)0x400C3000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t BAUD;
  volatile uint32_t BAUD2;
  volatile uint32_t RESERVED_C;
  union {
    volatile uint32_t HB16CFG;
    volatile uint32_t GPCFG;
    volatile uint32_t SDRAMCFG;
    volatile uint32_t HB8CFG;
  };
  union {
    volatile uint32_t HB8CFG2;
    volatile uint32_t HB16CFG2;
  };
  volatile uint32_t RESERVED_18;
  volatile uint32_t ADDRMAP;
  volatile uint32_t RSIZE0;
  volatile uint32_t RADDR0;
  volatile uint32_t RPSTD0;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t RSIZE1;
  volatile uint32_t RADDR1;
  volatile uint32_t RPSTD1;
  volatile uint32_t RESERVED_3C[9];
  volatile uint32_t STAT;
  volatile uint32_t RESERVED_64[2];
  volatile uint32_t RFIFOCNT;
  volatile uint32_t READFIFO0;
  volatile uint32_t READFIFO1;
  volatile uint32_t READFIFO2;
  volatile uint32_t READFIFO3;
  volatile uint32_t READFIFO4;
  volatile uint32_t READFIFO5;
  volatile uint32_t READFIFO6;
  volatile uint32_t READFIFO7;
  volatile uint32_t RESERVED_90[92];
  volatile uint32_t FIFOLVL;
  volatile uint32_t WFIFOCNT;
  volatile uint32_t DMATXCNT;
  volatile uint32_t RESERVED_20C;
  volatile uint32_t IM;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t EISC;
  volatile uint32_t RESERVED_220[58];
  union {
    volatile uint32_t HB8CFG3;
    volatile uint32_t HB16CFG3;
  };
  union {
    volatile uint32_t HB16CFG4;
    volatile uint32_t HB8CFG4;
  };
  union {
    volatile uint32_t HB8TIME;
    volatile uint32_t HB16TIME;
  };
  union {
    volatile uint32_t HB8TIME2;
    volatile uint32_t HB16TIME2;
  };
  union {
    volatile uint32_t HB16TIME3;
    volatile uint32_t HB8TIME3;
  };
  union {
    volatile uint32_t HB8TIME4;
    volatile uint32_t HB16TIME4;
  };
  volatile uint32_t RESERVED_320[16];
  volatile uint32_t HBPSRAM;
} zl_epi0_t;

#define ZL_EPI0 ((zl_epi0_t *)0x400D0000u)
#define ZL_TIMER6 ((zl_timer0_t *)0x400E0000u)
#define ZL_TIMER7 ((zl_timer0_t *)0x400E1000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t FRAMEFLTR;
  volatile uint32_t HASHTBLH;
  volatile uint32_t HASHTBLL;
  volatile uint32_t MIIADDR;
  volatile uint32_t MIIDATA;
  volatile uint32_t FLOWCTL;
  volatile uint32_t VLANTG;
  volatile uint32_t RESERVED_20;
  volatile uint32_t STATUS;
  volatile uint32_t RWUFF;
  volatile uint32_t PMTCTLSTAT;
  volatile uint32_t LPICTLSTAT;
  volatile uint32_t LPITIMERCTL;
  volatile uint32_t RIS;
  volatile uint32_t IM;
  volatile uint32_t ADDR0H;
  volatile uint32_t ADDR0L;
  volatile uint32_t ADDR1H;
  volatile uint32_t ADDR1L;
  volatile uint32_t ADDR2H;
  volatile uint32_t ADDR2L;
  volatile uint32_t ADDR3H;
  volatile uint32_t ADDR3L;
  volatile uint32_t RESERVED_60[31];
  volatile uint32_t WDOGTO;
  volatile uint32_t RESERVED_E0[8];
  volatile uint32_t MMCCTRL;
  volatile uint32_t MMCRXRIS;
  volatile uint32_t MMCTXRIS;
  volatile uint32_t MMCRXIM;
  volatile uint32_t MMCTXIM;
  volatile uint32_t RESERVED_114;
  volatile uint32_t TXCNTGB;
  volatile uint32_t RESERVED_11C[12];
  volatile uint32_t TXCNTSCOL;
  volatile uint32_t TXCNTMCOL;
  volatile uint32_t RESERVED_154[4];
  volatile uint32_t TXOCTCNTG;
  volatile uint32_t RESERVED_168[6];
  volatile uint32_t RXCNTGB;
  volatile uint32_t RESERVED_184[4];
  volatile uint32_t RXCNTCRCERR;
  volatile uint32_t RXCNTALGNERR;
  volatile uint32_t RESERVED_19C[10];
  volatile uint32_t RXCNTGUNI;
  volatile uint32_t RESERVED_1C8[239];
  volatile uint32_t VLNINCREP;
  volatile uint32_t VLANHASH;
  volatile uint32_t RESERVED_58C[93];
  volatile uint32_t TIMSTCTRL;
  volatile uint32_t SUBSECINC;
  volatile uint32_t TIMSEC;
  volatile uint32_t TIMNANO;
  volatile uint32_t TIMSECU;
  volatile uint32_t TIMNANOU;
  volatile uint32_t TIMADD;
  volatile uint32_t TARGSEC;
  volatile uint32_t TARGNANO;
  volatile uint32_t HWORDSEC;
  volatile uint32_t TIMSTAT;
  volatile uint32_t PPSCTRL;
  volatile uint32_t RESERVED_730[12];
  volatile uint32_t PPS0INTVL;
  volatile uint32_t PPS0WIDTH;
  volatile uint32_t RESERVED_768[294];
  volatile uint32_t DMABUSMOD;
  volatile uint32_t TXPOLLD;
  volatile uint32_t RXPOLLD;
  volatile uint32_t RXDLADDR;
  volatile uint32_t TXDLADDR;
  volatile uint32_t DMARIS;
  volatile uint32_t DMAOPMODE;
  volatile uint32_t DMAIM;
  volatile uint32_t MFBOC;
  volatile uint32_t RXINTWDT;
  volatile uint32_t RESERVED_C28[8];
  volatile uint32_t HOSTXDESC;
  volatile uint32_t HOSRXDESC;
  volatile uint32_t HOSTXBA;
  volatile uint32_t HOSRXBA;
  volatile uint32_t RESERVED_C58[218];
  volatile uint32_t PP;
  volatile uint32_t PC;
  volatile uint32_t CC;
  volatile uint32_t EPHYRIS;
  volatile uint32_t EPHYIM;
  volatile uint32_t EPHYMISC;
} zl_emac0_t;

#define ZL_EMAC0 ((zl_emac0_t *)0x400EC000u)
typedef struct {
  volatile uint32_t RIS;
  volatile uint32_t IM;
  volatile uint32_t MIS;
  volatile uint32_t IC;
} zl_sysexc_t;

#define ZL_SYSEXC ((zl_sysexc_t *)0x400F9000u)
typedef struct {
  volatile uint32_t RTCC;
  volatile uint32_t RTCM0;
  volatile uint32_t RESERVED_8;
  volatile uint32_t RTCLD;
  volatile uint32_t CTL;
  volatile uint32_t IM;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t IC;
  volatile uint32_t RTCT;
  volatile uint32_t RTCSS;
  volatile uint32_t IO;
  volatile uint32_t DATA;
  volatile uint32_t RESERVED_34[179];
  volatile uint32_t CALCTL;
  volatile uint32_t RESERVED_304[3];
  volatile uint32_t CAL0;
  volatile uint32_t CAL1;
  volatile uint32_t RESERVED_318[2];
  volatile uint32_t CALLD0;
  volatile uint32_t CALLD1;
  volatile uint32_t RESERVED_328[2];
  volatile uint32_t CALM0;
  volatile uint32_t CALM1;
  volatile uint32_t RESERVED_338[10];
  volatile uint32_t LOCK;
  volatile uint32_t RESERVED_364[39];
  volatile uint32_t TPCTL;
  volatile uint32_t TPSTAT;
  volatile uint32_t RESERVED_408[2];
  volatile uint32_t TPIO;
  volatile uint32_t RESERVED_414[51];
  volatile uint32_t TPLOG0;
  volatile uint32_t TPLOG1;
  volatile uint32_t TPLOG2;
  volatile uint32_t TPLOG3;
  volatile uint32_t TPLOG4;
  volatile uint32_t TPLOG5;
  volatile uint32_t TPLOG6;
  volatile uint32_t TPLOG7;
  volatile uint32_t RESERVED_500[688];
  volatile uint32_t PP;
  volatile uint32_t RESERVED_FC4;
  volatile uint32_t CC;
} zl_hib_t;

#define ZL_HIB ((zl_hib_t *)0x400FC000u)
typedef struct {
  volatile uint32_t FMA;
  volatile uint32_t FMD;
  volatile uint32_t FMC;
  volatile uint32_t FCRIS;
  volatile uint32_t FCIM;
  volatile uint32_t FCMISC;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t FMC2;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t FWBVAL;
  volatile uint32_t RESERVED_34[2];
  volatile uint32_t FLPEKEY;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t FWBN_0_;
  volatile uint32_t FWBN_1_;
  volatile uint32_t FWBN_2_;
  volatile uint32_t FWBN_3_;
  volatile uint32_t FWBN_4_;
  volatile uint32_t FWBN_5_;
  volatile uint32_t FWBN_6_;
  volatile uint32_t FWBN_7_;
  volatile uint32_t FWBN_8_;
  volatile uint32_t FWBN_9_;
  volatile uint32_t FWBN_10_;
  volatile uint32_t FWBN_11_;
  volatile uint32_t FWBN_12_;
  volatile uint32_t FWBN_13_;
  volatile uint32_t FWBN_14_;
  volatile uint32_t FWBN_15_;
  volatile uint32_t FWBN_16_;
  volatile uint32_t FWBN_17_;
  volatile uint32_t FWBN_18_;
  volatile uint32_t FWBN_19_;
  volatile uint32_t FWBN_20_;
  volatile uint32_t FWBN_21_;
  volatile uint32_t FWBN_22_;
  volatile uint32_t FWBN_23_;
  volatile uint32_t FWBN_24_;
  volatile uint32_t FWBN_25_;
  volatile uint32_t FWBN_26_;
  volatile uint32_t FWBN_27_;
  volatile uint32_t FWBN_28_;
  volatile uint32_t FWBN_29_;
  volatile uint32_t FWBN_30_;
  volatile uint32_t FWBN_31_;
  volatile uint32_t RESERVED_180[912];
  volatile uint32_t PP;
  volatile uint32_t SSIZE;
  volatile uint32_t CONF;
  volatile uint32_t ROMSWMAP;
  volatile uint32_t DMASZ;
  volatile uint32_t DMAST;
  volatile uint32_t RESERVED_FD8[63];
  volatile uint32_t RVP;
  volatile uint32_t RESERVED_10D8[62];
  volatile uint32_t BOOTCFG;
  volatile uint32_t RESERVED_11D4[3];
  volatile uint32_t USERREG0;
  volatile uint32_t USERREG1;
  volatile uint32_t USERREG2;
  volatile uint32_t USERREG3;
  volatile uint32_t RESERVED_11F0[4];
  volatile uint32_t FMPRE0;
  volatile uint32_t FMPRE1;
  volatile uint32_t FMPRE2;
  volatile uint32_t FMPRE3;
  volatile uint32_t FMPRE4;
  volatile uint32_t FMPRE5;
  volatile uint32_t FMPRE6;
  volatile uint32_t FMPRE7;
  volatile uint32_t FMPRE8;
  volatile uint32_t FMPRE9;
  volatile uint32_t FMPRE10;
  volatile uint32_t FMPRE11;
  volatile uint32_t FMPRE12;
  volatile uint32_t FMPRE13;
  volatile uint32_t FMPRE14;
  volatile uint32_t FMPRE15;
  volatile uint32_t RESERVED_1240[112];
  volatile uint32_t FMPPE0;
  volatile uint32_t FMPPE1;
  volatile uint32_t FMPPE2;
  volatile uint32_t FMPPE3;
  volatile uint32_t FMPPE4;
  volatile uint32_t FMPPE5;
  volatile uint32_t FMPPE6;
  volatile uint32_t FMPPE7;
  volatile uint32_t FMPPE8;
  volatile uint32_t FMPPE9;
  volatile uint32_t FMPPE10;
  volatile uint32_t FMPPE11;
  volatile uint32_t FMPPE12;
  volatile uint32_t FMPPE13;
  volatile uint32_t FMPPE14;
  volatile uint32_t FMPPE15;
} zl_flash_ctrl_t;

#define ZL_FLASH_CTRL ((zl_flash_ctrl_t *)0x400FD000u)
typedef struct {
  volatile uint32_t DID0;
  volatile uint32_t DID1;
  volatile uint32_t RESERVED_8[12];
  volatile uint32_t PTBOCTL;
  volatile uint32_t RESERVED_3C[5];
  volatile uint32_t RIS;
  volatile uint32_t IMC;
  volatile uint32_t MISC;
  volatile uint32_t RESC;
  volatile uint32_t PWRTC;
  volatile uint32_t NMIC;
  volatile uint32_t RESERVED_68[5];
  volatile uint32_t MOSCCTL;
  volatile uint32_t RESERVED_80[12];
  volatile uint32_t RSCLKCFG;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t MEMTIM0;
  volatile uint32_t RESERVED_C4[29];
  volatile uint32_t ALTCLKCFG;
  volatile uint32_t RESERVED_13C[2];
  volatile uint32_t DSCLKCFG;
  volatile uint32_t DIVSCLK;
  volatile uint32_t SYSPROP;
  volatile uint32_t PIOSCCAL;
  volatile uint32_t PIOSCSTAT;
  volatile uint32_t RESERVED_158[2];
  volatile uint32_t PLLFREQ0;
  volatile uint32_t PLLFREQ1;
  volatile uint32_t PLLSTAT;
  volatile uint32_t RESERVED_16C[7];
  volatile uint32_t SLPPWRCFG;
  volatile uint32_t DSLPPWRCFG;
  volatile uint32_t RESERVED_190[4];
  volatile uint32_t NVMSTAT;
  volatile uint32_t RESERVED_1A4[4];
  volatile uint32_t LDOSPCTL;
  volatile uint32_t RESERVED_1B8;
  volatile uint32_t LDODPCTL;
  volatile uint32_t RESERVED_1C0[6];
  volatile uint32_t RESBEHAVCTL;
  volatile uint32_t RESERVED_1DC[6];
  volatile uint32_t HSSR;
  volatile uint32_t RESERVED_1F8[34];
  volatile uint32_t USBPDS;
  volatile uint32_t USBMPC;
  volatile uint32_t EMACPDS;
  volatile uint32_t EMACMPC;
  volatile uint32_t RESERVED_290;
  volatile uint32_t LCDMPC;
  volatile uint32_t RESERVED_298[26];
  volatile uint32_t PPWD;
  volatile uint32_t PPTIMER;
  volatile uint32_t PPGPIO;
  volatile uint32_t PPDMA;
  volatile uint32_t PPEPI;
  volatile uint32_t PPHIB;
  volatile uint32_t PPUART;
  volatile uint32_t PPSSI;
  volatile uint32_t PPI2C;
  volatile uint32_t RESERVED_324;
  volatile uint32_t PPUSB;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t PPEPHY;
  volatile uint32_t PPCAN;
  volatile uint32_t PPADC;
  volatile uint32_t PPACMP;
  volatile uint32_t PPPWM;
  volatile uint32_t PPQEI;
  volatile uint32_t RESERVED_348[4];
  volatile uint32_t PPEEPROM;
  volatile uint32_t RESERVED_35C[6];
  volatile uint32_t PPCCM;
  volatile uint32_t RESERVED_378[6];
  volatile uint32_t PPLCD;
  volatile uint32_t RESERVED_394;
  volatile uint32_t PPOWIRE;
  volatile uint32_t PPEMAC;
  volatile uint32_t RESERVED_3A0[88];
  volatile uint32_t SRWD;
  volatile uint32_t SRTIMER;
  volatile uint32_t SRGPIO;
  volatile uint32_t SRDMA;
  volatile uint32_t SREPI;
  volatile uint32_t SRHIB;
  volatile uint32_t SRUART;
  volatile uint32_t SRSSI;
  volatile uint32_t SRI2C;
  volatile uint32_t RESERVED_524;
  volatile uint32_t SRUSB;
  volatile uint32_t RESERVED_52C;
  volatile uint32_t SREPHY;
  volatile uint32_t SRCAN;
  volatile uint32_t SRADC;
  volatile uint32_t SRACMP;
  volatile uint32_t SRPWM;
  volatile uint32_t SRQEI;
  volatile uint32_t RESERVED_548[4];
  volatile uint32_t SREEPROM;
  volatile uint32_t RESERVED_55C[6];
  volatile uint32_t SRCCM;
  volatile uint32_t RESERVED_578[6];
  volatile uint32_t SRLCD;
  volatile uint32_t RESERVED_594;
  volatile uint32_t SROWIRE;
  volatile uint32_t SREMAC;
  volatile uint32_t RESERVED_5A0[24];
  volatile uint32_t RCGCWD;
  volatile uint32_t RCGCTIMER;
  volatile uint32_t RCGCGPIO;
  volatile uint32_t RCGCDMA;
  volatile uint32_t RCGCEPI;
  volatile uint32_t RCGCHIB;
  volatile uint32_t RCGCUART;
  volatile uint32_t RCGCSSI;
  volatile uint32_t RCGCI2C;
  volatile uint32_t RESERVED_624;
  volatile uint32_t RCGCUSB;
  volatile uint32_t RESERVED_62C;
  volatile uint32_t RCGCEPHY;
  volatile uint32_t RCGCCAN;
  volatile uint32_t RCGCADC;
  volatile uint32_t RCGCACMP;
  volatile uint32_t RCGCPWM;
  volatile uint32_t RCGCQEI;
  volatile uint32_t RESERVED_648[4];
  volatile uint32_t RCGCEEPROM;
  volatile uint32_t RESERVED_65C[6];
  volatile uint32_t RCGCCCM;
  volatile uint32_t RESERVED_678[6];
  volatile uint32_t RCGCLCD;
  volatile uint32_t RESERVED_694;
  volatile uint32_t RCGCOWIRE;
  volatile uint32_t RCGCEMAC;
  volatile uint32_t RESERVED_6A0[24];
  volatile uint32_t SCGCWD;
  volatile uint32_t SCGCTIMER;
  volatile uint32_t SCGCGPIO;
  volatile uint32_t SCGCDMA;
  volatile uint32_t SCGCEPI;
  volatile uint32_t SCGCHIB;
  volatile uint32_t SCGCUART;
  volatile uint32_t SCGCSSI;
  volatile uint32_t SCGCI2C;
  volatile uint32_t RESERVED_724;
  volatile uint32_t SCGCUSB;
  volatile uint32_t RESERVED_72C;
  volatile uint32_t SCGCEPHY;
  volatile uint32_t SCGCCAN;
  volatile uint32_t SCGCADC;
  volatile uint32_t SCGCACMP;
  volatile uint32_t SCGCPWM;
  volatile uint32_t SCGCQEI;
  volatile uint32_t RESERVED_748[4];
  volatile uint32_t SCGCEEPROM;
  volatile uint32_t RESERVED_75C[6];
  volatile uint32_t SCGCCCM;
  volatile uint32_t RESERVED_778[6];
  volatile uint32_t SCGCLCD;
  volatile uint32_t RESERVED_794;
  volatile uint32_t SCGCOWIRE;
  volatile uint32_t SCGCEMAC;
  volatile uint32_t RESERVED_7A0[24];
  volatile uint32_t DCGCWD;
  volatile uint32_t DCGCTIMER;
  volatile uint32_t DCGCGPIO;
  volatile uint32_t DCGCDMA;
  volatile uint32_t DCGCEPI;
  volatile uint32_t DCGCHIB;
  volatile uint32_t DCGCUART;
  volatile uint32_t DCGCSSI;
  volatile uint32_t DCGCI2C;
  volatile uint32_t RESERVED_824;
  volatile uint32_t DCGCUSB;
  volatile uint32_t RESERVED_82C;
  volatile uint32_t DCGCEPHY;
  volatile uint32_t DCGCCAN;
  volatile uint32_t DCGCADC;
  volatile uint32_t DCGCACMP;
  volatile uint32_t DCGCPWM;
  volatile uint32_t DCGCQEI;
  volatile uint32_t RESERVED_848[4];
  volatile uint32_t DCGCEEPROM;
  volatile uint32_t RESERVED_85C[6];
  volatile uint32_t DCGCCCM;
  volatile uint32_t RESERVED_878[6];
  volatile uint32_t DCGCLCD;
  volatile uint32_t RESERVED_894;
  volatile uint32_t DCGCOWIRE;
  volatile uint32_t DCGCEMAC;
  volatile uint32_t RESERVED_8A0[24];
  volatile uint32_t PCWD;
  volatile uint32_t PCTIMER;
  volatile uint32_t PCGPIO;
  volatile uint32_t PCDMA;
  volatile uint32_t PCEPI;
  volatile uint32_t PCHIB;
  volatile uint32_t PCUART;
  volatile uint32_t PCSSI;
  volatile uint32_t PCI2C;
  volatile uint32_t RESERVED_924;
  volatile uint32_t PCUSB;
  volatile uint32_t RESERVED_92C;
  volatile uint32_t PCEPHY;
  volatile uint32_t PCCAN;
  volatile uint32_t PCADC;
  volatile uint32_t PCACMP;
  volatile uint32_t PCPWM;
  volatile uint32_t PCQEI;
  volatile uint32_t RESERVED_948[4];
  volatile uint32_t PCEEPROM;
  volatile uint32_t RESERVED_95C[6];
  volatile uint32_t PCCCM;
  volatile uint32_t RESERVED_978[6];
  volatile uint32_t PCLCD;
  volatile uint32_t RESERVED_994;
  volatile uint32_t PCOWIRE;
  volatile uint32_t PCEMAC;
  volatile uint32_t RESERVED_9A0[24];
  volatile uint32_t PRWD;
  volatile uint32_t PRTIMER;
  volatile uint32_t PRGPIO;
  volatile uint32_t PRDMA;
  volatile uint32_t PREPI;
  volatile uint32_t PRHIB;
  volatile uint32_t PRUART;
  volatile uint32_t PRSSI;
  volatile uint32_t PRI2C;
  volatile uint32_t RESERVED_A24;
  volatile uint32_t PRUSB;
  volatile uint32_t RESERVED_A2C;
  volatile uint32_t PREPHY;
  volatile uint32_t PRCAN;
  volatile uint32_t PRADC;
  volatile uint32_t PRACMP;
  volatile uint32_t PRPWM;
  volatile uint32_t PRQEI;
  volatile uint32_t RESERVED_A48[4];
  volatile uint32_t PREEPROM;
  volatile uint32_t RESERVED_A5C[6];
  volatile uint32_t PRCCM;
  volatile uint32_t RESERVED_A78[6];
  volatile uint32_t PRLCD;
  volatile uint32_t RESERVED_A94;
  volatile uint32_t PROWIRE;
  volatile uint32_t PREMAC;
  volatile uint32_t RESERVED_AA0[288];
  volatile uint32_t UNIQUEID0;
  volatile uint32_t UNIQUEID1;
  volatile uint32_t UNIQUEID2;
  volatile uint32_t UNIQUEID3;
} zl_sysctl_t;

#define ZL_SYSCTL ((zl_sysctl_t *)0x400FE000u)
typedef struct {
  volatile uint32_t STAT;
  volatile uint32_t CFG;
  volatile uint32_t CTLBASE;
  volatile uint32_t ALTBASE;
  volatile uint32_t WAITSTAT;
  volatile uint32_t SWREQ;
  volatile uint32_t USEBURSTSET;
  volatile uint32_t USEBURSTCLR;
  volatile uint32_t REQMASKSET;
  volatile uint32_t REQMASKCLR;
  volatile uint32_t ENASET;
  volatile uint32_t ENACLR;
  volatile uint32_t ALTSET;
  volatile uint32_t ALTCLR;
  volatile uint32_t PRIOSET;
  volatile uint32_t PRIOCLR;
  volatile uint32_t RESERVED_40[3];
  volatile uint32_t ERRCLR;
  volatile uint32_t RESERVED_50[304];
  volatile uint32_t CHMAP0;
  volatile uint32_t CHMAP1;
  volatile uint32_t CHMAP2;
  volatile uint32_t CHMAP3;
} zl_udma_t;

#define ZL_UDMA ((zl_udma_t *)0x400FF000u)
typedef struct {
  volatile uint32_t CCMCGREQ;
} zl_ccm0_t;

#define ZL_CCM0 ((zl_ccm0_t *)0x44030204u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t CRCSEED;
  volatile uint32_t CRCDIN;
  volatile uint32_t CRCRSLTPP;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x44030400u)
typedef struct {
  volatile uint32_t ODIGEST_A;
  volatile uint32_t ODIGEST_B;
  volatile uint32_t ODIGEST_C;
  volatile uint32_t ODIGEST_D;
  volatile uint32_t ODIGEST_E;
  volatile uint32_t ODIGEST_F;
  volatile uint32_t ODIGEST_G;
  volatile uint32_t ODIGEST_H;
  volatile uint32_t IDIGEST_A;
  volatile uint32_t IDIGEST_B;
  volatile uint32_t IDIGEST_C;
  volatile uint32_t IDIGEST_D;
  volatile uint32_t IDIGEST_E;
  volatile uint32_t IDIGEST_F;
  volatile uint32_t IDIGEST_G;
  volatile uint32_t IDIGEST_H;
  volatile uint32_t DIGEST_COUNT;
  volatile uint32_t MODE;
  volatile uint32_t LENGTH;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t DATA_0_IN;
  volatile uint32_t DATA_1_IN;
  volatile uint32_t DATA_2_IN;
  volatile uint32_t DATA_3_IN;
  volatile uint32_t DATA_4_IN;
  volatile uint32_t DATA_5_IN;
  volatile uint32_t DATA_6_IN;
  volatile uint32_t DATA_7_IN;
  volatile uint32_t DATA_8_IN;
  volatile uint32_t DATA_9_IN;
  volatile uint32_t DATA_10_IN;
  volatile uint32_t DATA_11_IN;
  volatile uint32_t DATA_12_IN;
  volatile uint32_t DATA_13_IN;
  volatile uint32_t DATA_14_IN;
  volatile uint32_t DATA_15_IN;
  volatile uint32_t RESERVED_C0[16];
  volatile uint32_t REVISION;
  volatile uint32_t RESERVED_104[3];
  volatile uint32_t SYSCONFIG;
  volatile uint32_t SYSSTATUS;
  volatile uint32_t IRQSTATUS;
  volatile uint32_t IRQENABLE;
} zl_shamd5_t;

#define ZL_SHAMD5 ((zl_shamd5_t *)0x44034000u)
typedef struct {
  volatile uint32_t SHAMD5_DMAIM;
  volatile uint32_t SHAMD5_DMARIS;
  volatile uint32_t SHAMD5_DMAMIS;
  volatile uint32_t SHAMD5_DMAIC;
} zl_shamd5_dma_t;

#define ZL_SHAMD5_DMA ((zl_shamd5_dma_t *)0x44030010u)
typedef struct {
  volatile uint32_t KEY2_6;
  volatile uint32_t KEY2_7;
  volatile uint32_t KEY2_4;
  volatile uint32_t KEY2_5;
  volatile uint32_t KEY2_2;
  volatile uint32_t KEY2_3;
  volatile uint32_t KEY2_0;
  volatile uint32_t KEY2_1;
  volatile uint32_t KEY1_6;
  volatile uint32_t KEY1_7;
  volatile uint32_t KEY1_4;
  volatile uint32_t KEY1_5;
  volatile uint32_t KEY1_2;
  volatile uint32_t KEY1_3;
  volatile uint32_t KEY1_0;
  volatile uint32_t KEY1_1;
  volatile uint32_t IV_IN_0;
  volatile uint32_t IV_IN_1;
  volatile uint32_t IV_IN_2;
  volatile uint32_t IV_IN_3;
  volatile uint32_t CTRL;
  volatile uint32_t C_LENGTH_0;
  volatile uint32_t C_LENGTH_1;
  volatile uint32_t AUTH_LENGTH;
  volatile uint32_t DATA_IN_0;
  volatile uint32_t DATA_IN_1;
  volatile uint32_t DATA_IN_2;
  volatile uint32_t DATA_IN_3;
  volatile uint32_t TAG_OUT_0;
  volatile uint32_t TAG_OUT_1;
  volatile uint32_t TAG_OUT_2;
  volatile uint32_t TAG_OUT_3;
  volatile uint32_t REVISION;
  volatile uint32_t SYSCONFIG;
  volatile uint32_t SYSSTATUS;
  volatile uint32_t IRQSTATUS;
  volatile uint32_t IRQENABLE;
  volatile uint32_t DIRTYBITS;
} zl_aes_t;

#define ZL_AES ((zl_aes_t *)0x44036000u)
typedef struct {
  volatile uint32_t AES_DMAIM;
  volatile uint32_t AES_DMARIS;
  volatile uint32_t AES_DMAMIS;
  volatile uint32_t AES_DMAIC;
} zl_aes_dma_t;

#define ZL_AES_DMA ((zl_aes_dma_t *)0x44030020u)
typedef struct {
  volatile uint32_t KEY3_L;
  volatile uint32_t KEY3_H;
  volatile uint32_t KEY2_L;
  volatile uint32_t KEY2_H;
  volatile uint32_t KEY1_L;
  volatile uint32_t KEY1_H;
  volatile uint32_t IV_L;
  volatile uint32_t IV_H;
  volatile uint32_t CTRL;
  volatile uint32_t LENGTH;
  volatile uint32_t DATA_L;
  volatile uint32_t DATA_H;
  volatile uint32_t REVISION;
  volatile uint32_t SYSCONFIG;
  volatile uint32_t SYSSTATUS;
  volatile uint32_t IRQSTATUS;
  volatile uint32_t IRQENABLE;
  volatile uint32_t DIRTYBITS;
} zl_des_t;

#define ZL_DES ((zl_des_t *)0x44038000u)
typedef struct {
  volatile uint32_t DES_DMAIM;
  volatile uint32_t DES_DMARIS;
  volatile uint32_t DES_DMAMIS;
  volatile uint32_t DES_DMAIC;
} zl_des_dma_t;

#define ZL_DES_DMA ((zl_des_dma_t *)0x44030030u)
typedef struct {
  volatile uint32_t PID;
  volatile uint32_t CTL;
  volatile uint32_t RESERVED_8;
  volatile uint32_t LIDDCTL;
  volatile uint32_t LIDDCS0CFG;
  volatile uint32_t LIDDCS0ADDR;
  volatile uint32_t LIDDCS0DATA;
  volatile uint32_t LIDDCS1CFG;
  volatile uint32_t LIDDCS1ADDR;
  volatile uint32_t LIDDCS1DATA;
  volatile uint32_t RASTRCTL;
  volatile uint32_t RASTRTIM0;
  volatile uint32_t RASTRTIM1;
  volatile uint32_t RASTRTIM2;
  volatile uint32_t RASTRSUBP1;
  volatile uint32_t RASTRSUBP2;
  volatile uint32_t DMACTL;
  volatile uint32_t DMABAFB0;
  volatile uint32_t DMACAFB0;
  volatile uint32_t DMABAFB1;
  volatile uint32_t DMACAFB1;
  volatile uint32_t SYSCFG;
  volatile uint32_t RISSET;
  volatile uint32_t MISCLR;
  volatile uint32_t IM;
  volatile uint32_t IENC;
  volatile uint32_t RESERVED_68;
  volatile uint32_t CLKEN;
  volatile uint32_t CLKRESET;
} zl_lcd0_t;

#define ZL_LCD0 ((zl_lcd0_t *)0x44050000u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_F 5u /* 与编译器的字母序编号一致 */
#define ZL_PORT_G 6u /* 与编译器的字母序编号一致 */
#define ZL_PORT_H 7u /* 与编译器的字母序编号一致 */
#define ZL_PORT_J 9u /* 与编译器的字母序编号一致 */
#define ZL_PORT_K 10u /* 与编译器的字母序编号一致 */
#define ZL_PORT_L 11u /* 与编译器的字母序编号一致 */
#define ZL_PORT_M 12u /* 与编译器的字母序编号一致 */
#define ZL_PORT_N 13u /* 与编译器的字母序编号一致 */
#define ZL_PORT_P 15u /* 与编译器的字母序编号一致 */
#define ZL_PORT_Q 16u /* 与编译器的字母序编号一致 */
#define ZL_PORT_R 17u /* 与编译器的字母序编号一致 */
#define ZL_PORT_S 18u /* 与编译器的字母序编号一致 */
#define ZL_PORT_T 19u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
