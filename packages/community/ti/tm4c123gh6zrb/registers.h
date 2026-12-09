/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：TM4C123GH6ZRB（CPU CM4，优先级位宽 3） */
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
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40004000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x40005000u)
#define ZL_GPIOC ((zl_gpioa_t *)0x40006000u)
#define ZL_GPIOD ((zl_gpioa_t *)0x40007000u)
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
  volatile uint32_t RESERVED_28[1000];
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
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t MCR2;
  volatile uint32_t RESERVED_3C[497];
  volatile uint32_t SOAR;
  volatile uint32_t SCSR;
  volatile uint32_t SDR;
  volatile uint32_t SIMR;
  volatile uint32_t SRIS;
  volatile uint32_t SMIS;
  volatile uint32_t SICR;
  volatile uint32_t SOAR2;
  volatile uint32_t SACKCTL;
  volatile uint32_t RESERVED_824[487];
  volatile uint32_t PP;
  volatile uint32_t PC;
} zl_i2c0_t;

#define ZL_I2C0 ((zl_i2c0_t *)0x40020000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40021000u)
#define ZL_I2C2 ((zl_i2c0_t *)0x40022000u)
#define ZL_I2C3 ((zl_i2c0_t *)0x40023000u)
#define ZL_GPIOE ((zl_gpioa_t *)0x40024000u)
#define ZL_GPIOF ((zl_gpioa_t *)0x40025000u)
#define ZL_GPIOG ((zl_gpioa_t *)0x40026000u)
#define ZL_GPIOH ((zl_gpioa_t *)0x40027000u)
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
} zl_pwm0_t;

#define ZL_PWM0 ((zl_pwm0_t *)0x40028000u)
#define ZL_PWM1 ((zl_pwm0_t *)0x40029000u)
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
#define ZL_QEI1 ((zl_qei0_t *)0x4002D000u)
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
  volatile uint32_t RESERVED_6C[981];
  volatile uint32_t PP;
} zl_timer0_t;

#define ZL_TIMER0 ((zl_timer0_t *)0x40030000u)
#define ZL_TIMER1 ((zl_timer0_t *)0x40031000u)
#define ZL_TIMER2 ((zl_timer0_t *)0x40032000u)
#define ZL_TIMER3 ((zl_timer0_t *)0x40033000u)
#define ZL_TIMER4 ((zl_timer0_t *)0x40034000u)
#define ZL_TIMER5 ((zl_timer0_t *)0x40035000u)
#define ZL_WTIMER0 ((zl_timer0_t *)0x40036000u)
#define ZL_WTIMER1 ((zl_timer0_t *)0x40037000u)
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
  volatile uint32_t RESERVED_5C;
  volatile uint32_t SSMUX1;
  volatile uint32_t SSCTL1;
  volatile uint32_t SSFIFO1;
  volatile uint32_t SSFSTAT1;
  volatile uint32_t SSOP1;
  volatile uint32_t SSDC1;
  volatile uint32_t SSEMUX1;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t SSMUX2;
  volatile uint32_t SSCTL2;
  volatile uint32_t SSFIFO2;
  volatile uint32_t SSFSTAT2;
  volatile uint32_t SSOP2;
  volatile uint32_t SSDC2;
  volatile uint32_t SSEMUX2;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t SSMUX3;
  volatile uint32_t SSCTL3;
  volatile uint32_t SSFIFO3;
  volatile uint32_t SSFSTAT3;
  volatile uint32_t SSOP3;
  volatile uint32_t SSDC3;
  volatile uint32_t SSEMUX3;
  volatile uint32_t RESERVED_BC[785];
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
#define ZL_GPIOJ ((zl_gpioa_t *)0x4003D000u)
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
#define ZL_WTIMER2 ((zl_timer0_t *)0x4004C000u)
#define ZL_WTIMER3 ((zl_timer0_t *)0x4004D000u)
#define ZL_WTIMER4 ((zl_timer0_t *)0x4004E000u)
#define ZL_WTIMER5 ((zl_timer0_t *)0x4004F000u)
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
  volatile uint32_t RESERVED_40[240];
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
  volatile uint32_t RESERVED_440;
  volatile uint32_t IDVRIS;
  volatile uint32_t IDVIM;
  volatile uint32_t IDVISC;
  volatile uint32_t DMASEL;
  volatile uint32_t RESERVED_454[731];
  volatile uint32_t PP;
} zl_usb0_t;

/* USB0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FADDR@0x0(8 位)、POWER@0x1(8 位)、TXIS@0x2(16 位)、RXIS@0x4(16 位)、TXIE@0x6(16 位)、RXIE@0x8(16 位)、IS@0xA(8 位)、IS@0xA(8 位)、IE@0xB(8 位)、IE@0xB(8 位)、FRAME@0xC(16 位)、EPIDX@0xE(8 位)、TEST@0xF(8 位)、DEVCTL@0x60(8 位)、TXFIFOSZ@0x62(8 位)、RXFIFOSZ@0x63(8 位)、TXFIFOADD@0x64(16 位)、RXFIFOADD@0x66(16 位)、CONTIM@0x7A(8 位)、VPLEN@0x7B(8 位)、FSEOF@0x7D(8 位)、LSEOF@0x7E(8 位)、TXFUNCADDR0@0x80(8 位)、TXHUBADDR0@0x82(8 位)、TXHUBPORT0@0x83(8 位)、TXFUNCADDR1@0x88(8 位)、TXHUBADDR1@0x8A(8 位)、TXHUBPORT1@0x8B(8 位)、RXFUNCADDR1@0x8C(8 位)、RXHUBADDR1@0x8E(8 位)、RXHUBPORT1@0x8F(8 位)、TXFUNCADDR2@0x90(8 位)、TXHUBADDR2@0x92(8 位)、TXHUBPORT2@0x93(8 位)、RXFUNCADDR2@0x94(8 位)、RXHUBADDR2@0x96(8 位)、RXHUBPORT2@0x97(8 位)、TXFUNCADDR3@0x98(8 位)、TXHUBADDR3@0x9A(8 位)、TXHUBPORT3@0x9B(8 位)、RXFUNCADDR3@0x9C(8 位)、RXHUBADDR3@0x9E(8 位)、RXHUBPORT3@0x9F(8 位)、TXFUNCADDR4@0xA0(8 位)、TXHUBADDR4@0xA2(8 位)、TXHUBPORT4@0xA3(8 位)、RXFUNCADDR4@0xA4(8 位)、RXHUBADDR4@0xA6(8 位)、RXHUBPORT4@0xA7(8 位)、TXFUNCADDR5@0xA8(8 位)、TXHUBADDR5@0xAA(8 位)、TXHUBPORT5@0xAB(8 位)、RXFUNCADDR5@0xAC(8 位)、RXHUBADDR5@0xAE(8 位)、RXHUBPORT5@0xAF(8 位)、TXFUNCADDR6@0xB0(8 位)、TXHUBADDR6@0xB2(8 位)、TXHUBPORT6@0xB3(8 位)、RXFUNCADDR6@0xB4(8 位)、RXHUBADDR6@0xB6(8 位)、RXHUBPORT6@0xB7(8 位)、TXFUNCADDR7@0xB8(8 位)、TXHUBADDR7@0xBA(8 位)、TXHUBPORT7@0xBB(8 位)、RXFUNCADDR7@0xBC(8 位)、RXHUBADDR7@0xBE(8 位)、RXHUBPORT7@0xBF(8 位)、CSRL0@0x102(8 位)、CSRL0@0x102(8 位)、CSRH0@0x103(8 位)、COUNT0@0x108(8 位)、TYPE0@0x10A(8 位)、NAKLMT@0x10B(8 位)、TXMAXP1@0x110(16 位)、TXCSRL1@0x112(8 位)、TXCSRL1@0x112(8 位)、TXCSRH1@0x113(8 位)、RXMAXP1@0x114(16 位)、RXCSRL1@0x116(8 位)、RXCSRL1@0x116(8 位)、RXCSRH1@0x117(8 位)、RXCSRH1@0x117(8 位)、RXCOUNT1@0x118(16 位)、TXTYPE1@0x11A(8 位)、TXINTERVAL1@0x11B(8 位)、TXINTERVAL1@0x11B(8 位)、RXTYPE1@0x11C(8 位)、RXINTERVAL1@0x11D(8 位)、RXINTERVAL1@0x11D(8 位)、TXMAXP2@0x120(16 位)、TXCSRL2@0x122(8 位)、TXCSRL2@0x122(8 位)、TXCSRH2@0x123(8 位)、RXMAXP2@0x124(16 位)、RXCSRL2@0x126(8 位)、RXCSRL2@0x126(8 位)、RXCSRH2@0x127(8 位)、RXCSRH2@0x127(8 位)、RXCOUNT2@0x128(16 位)、TXTYPE2@0x12A(8 位)、TXINTERVAL2@0x12B(8 位)、TXINTERVAL2@0x12B(8 位)、RXTYPE2@0x12C(8 位)、RXINTERVAL2@0x12D(8 位)、RXINTERVAL2@0x12D(8 位)、TXMAXP3@0x130(16 位)、TXCSRL3@0x132(8 位)、TXCSRL3@0x132(8 位)、TXCSRH3@0x133(8 位)、RXMAXP3@0x134(16 位)、RXCSRL3@0x136(8 位)、RXCSRL3@0x136(8 位)、RXCSRH3@0x137(8 位)、RXCSRH3@0x137(8 位)、RXCOUNT3@0x138(16 位)、TXTYPE3@0x13A(8 位)、TXINTERVAL3@0x13B(8 位)、TXINTERVAL3@0x13B(8 位)、RXTYPE3@0x13C(8 位)、RXINTERVAL3@0x13D(8 位)、RXINTERVAL3@0x13D(8 位)、TXMAXP4@0x140(16 位)、TXCSRL4@0x142(8 位)、TXCSRL4@0x142(8 位)、TXCSRH4@0x143(8 位)、RXMAXP4@0x144(16 位)、RXCSRL4@0x146(8 位)、RXCSRL4@0x146(8 位)、RXCSRH4@0x147(8 位)、RXCSRH4@0x147(8 位)、RXCOUNT4@0x148(16 位)、TXTYPE4@0x14A(8 位)、TXINTERVAL4@0x14B(8 位)、TXINTERVAL4@0x14B(8 位)、RXTYPE4@0x14C(8 位)、RXINTERVAL4@0x14D(8 位)、RXINTERVAL4@0x14D(8 位)、TXMAXP5@0x150(16 位)、TXCSRL5@0x152(8 位)、TXCSRL5@0x152(8 位)、TXCSRH5@0x153(8 位)、RXMAXP5@0x154(16 位)、RXCSRL5@0x156(8 位)、RXCSRL5@0x156(8 位)、RXCSRH5@0x157(8 位)、RXCSRH5@0x157(8 位)、RXCOUNT5@0x158(16 位)、TXTYPE5@0x15A(8 位)、TXINTERVAL5@0x15B(8 位)、TXINTERVAL5@0x15B(8 位)、RXTYPE5@0x15C(8 位)、RXINTERVAL5@0x15D(8 位)、RXINTERVAL5@0x15D(8 位)、TXMAXP6@0x160(16 位)、TXCSRL6@0x162(8 位)、TXCSRL6@0x162(8 位)、TXCSRH6@0x163(8 位)、RXMAXP6@0x164(16 位)、RXCSRL6@0x166(8 位)、RXCSRL6@0x166(8 位)、RXCSRH6@0x167(8 位)、RXCSRH6@0x167(8 位)、RXCOUNT6@0x168(16 位)、TXTYPE6@0x16A(8 位)、TXINTERVAL6@0x16B(8 位)、TXINTERVAL6@0x16B(8 位)、RXTYPE6@0x16C(8 位)、RXINTERVAL6@0x16D(8 位)、RXINTERVAL6@0x16D(8 位)、TXMAXP7@0x170(16 位)、TXCSRL7@0x172(8 位)、TXCSRL7@0x172(8 位)、TXCSRH7@0x173(8 位)、RXMAXP7@0x174(16 位)、RXCSRL7@0x176(8 位)、RXCSRL7@0x176(8 位)、RXCSRH7@0x177(8 位)、RXCSRH7@0x177(8 位)、RXCOUNT7@0x178(16 位)、TXTYPE7@0x17A(8 位)、TXINTERVAL7@0x17B(8 位)、TXINTERVAL7@0x17B(8 位)、RXTYPE7@0x17C(8 位)、RXINTERVAL7@0x17D(8 位)、RXINTERVAL7@0x17D(8 位)、RQPKTCOUNT1@0x304(16 位)、RQPKTCOUNT2@0x308(16 位)、RQPKTCOUNT3@0x30C(16 位)、RQPKTCOUNT4@0x310(16 位)、RQPKTCOUNT5@0x314(16 位)、RQPKTCOUNT6@0x318(16 位)、RQPKTCOUNT7@0x31C(16 位)、RXDPKTBUFDIS@0x340(16 位)、TXDPKTBUFDIS@0x342(16 位)
 */
#define ZL_USB0 ((zl_usb0_t *)0x40050000u)
#define ZL_GPIOA_AHB ((zl_gpioa_t *)0x40058000u)
#define ZL_GPIOB_AHB ((zl_gpioa_t *)0x40059000u)
#define ZL_GPIOC_AHB ((zl_gpioa_t *)0x4005A000u)
#define ZL_GPIOD_AHB ((zl_gpioa_t *)0x4005B000u)
#define ZL_GPIOE_AHB ((zl_gpioa_t *)0x4005C000u)
#define ZL_GPIOF_AHB ((zl_gpioa_t *)0x4005D000u)
#define ZL_GPIOG_AHB ((zl_gpioa_t *)0x4005E000u)
#define ZL_GPIOH_AHB ((zl_gpioa_t *)0x4005F000u)
#define ZL_GPIOJ_AHB ((zl_gpioa_t *)0x40060000u)
#define ZL_GPIOK ((zl_gpioa_t *)0x40061000u)
#define ZL_GPIOL ((zl_gpioa_t *)0x40062000u)
#define ZL_GPIOM ((zl_gpioa_t *)0x40063000u)
#define ZL_GPION ((zl_gpioa_t *)0x40064000u)
#define ZL_GPIOP ((zl_gpioa_t *)0x40065000u)
#define ZL_GPIOQ ((zl_gpioa_t *)0x40066000u)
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
  volatile uint32_t EEHIDE;
  volatile uint32_t RESERVED_54[11];
  volatile uint32_t EEDBGME;
  volatile uint32_t RESERVED_84[975];
  volatile uint32_t PP;
} zl_eeprom_t;

#define ZL_EEPROM ((zl_eeprom_t *)0x400AF000u)
#define ZL_I2C4 ((zl_i2c0_t *)0x400C0000u)
#define ZL_I2C5 ((zl_i2c0_t *)0x400C1000u)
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
  volatile uint32_t RESERVED_2C;
  volatile uint32_t DATA;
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
  volatile uint32_t RESERVED_34[51];
  volatile uint32_t FWBN;
  volatile uint32_t RESERVED_104[943];
  volatile uint32_t FSIZE;
  volatile uint32_t SSIZE;
  volatile uint32_t RESERVED_FC8;
  volatile uint32_t ROMSWMAP;
  volatile uint32_t RESERVED_FD0[72];
  volatile uint32_t RMCTL;
  volatile uint32_t RESERVED_10F4[55];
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
  volatile uint32_t RESERVED_1210[124];
  volatile uint32_t FMPPE0;
  volatile uint32_t FMPPE1;
  volatile uint32_t FMPPE2;
  volatile uint32_t FMPPE3;
} zl_flash_ctrl_t;

#define ZL_FLASH_CTRL ((zl_flash_ctrl_t *)0x400FD000u)
typedef struct {
  volatile uint32_t DID0;
  volatile uint32_t DID1;
  volatile uint32_t DC0;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DC1;
  volatile uint32_t DC2;
  volatile uint32_t DC3;
  volatile uint32_t DC4;
  volatile uint32_t DC5;
  volatile uint32_t DC6;
  volatile uint32_t DC7;
  volatile uint32_t DC8;
  volatile uint32_t PBORCTL;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t SRCR0;
  volatile uint32_t SRCR1;
  volatile uint32_t SRCR2;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t RIS;
  volatile uint32_t IMC;
  volatile uint32_t MISC;
  volatile uint32_t RESC;
  volatile uint32_t RCC;
  volatile uint32_t RESERVED_64[2];
  volatile uint32_t GPIOHBCTL;
  volatile uint32_t RCC2;
  volatile uint32_t RESERVED_74[2];
  volatile uint32_t MOSCCTL;
  volatile uint32_t RESERVED_80[32];
  volatile uint32_t RCGC0;
  volatile uint32_t RCGC1;
  volatile uint32_t RCGC2;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t SCGC0;
  volatile uint32_t SCGC1;
  volatile uint32_t SCGC2;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t DCGC0;
  volatile uint32_t DCGC1;
  volatile uint32_t DCGC2;
  volatile uint32_t RESERVED_12C[6];
  volatile uint32_t DSLPCLKCFG;
  volatile uint32_t RESERVED_148;
  volatile uint32_t SYSPROP;
  volatile uint32_t PIOSCCAL;
  volatile uint32_t PIOSCSTAT;
  volatile uint32_t RESERVED_158[2];
  volatile uint32_t PLLFREQ0;
  volatile uint32_t PLLFREQ1;
  volatile uint32_t PLLSTAT;
  volatile uint32_t RESERVED_16C[9];
  volatile uint32_t DC9;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t NVMSTAT;
  volatile uint32_t RESERVED_1A4[87];
  volatile uint32_t PPWD;
  volatile uint32_t PPTIMER;
  volatile uint32_t PPGPIO;
  volatile uint32_t PPDMA;
  volatile uint32_t RESERVED_310;
  volatile uint32_t PPHIB;
  volatile uint32_t PPUART;
  volatile uint32_t PPSSI;
  volatile uint32_t PPI2C;
  volatile uint32_t RESERVED_324;
  volatile uint32_t PPUSB;
  volatile uint32_t RESERVED_32C[2];
  volatile uint32_t PPCAN;
  volatile uint32_t PPADC;
  volatile uint32_t PPACMP;
  volatile uint32_t PPPWM;
  volatile uint32_t PPQEI;
  volatile uint32_t RESERVED_348[4];
  volatile uint32_t PPEEPROM;
  volatile uint32_t PPWTIMER;
  volatile uint32_t RESERVED_360[104];
  volatile uint32_t SRWD;
  volatile uint32_t SRTIMER;
  volatile uint32_t SRGPIO;
  volatile uint32_t SRDMA;
  volatile uint32_t RESERVED_510;
  volatile uint32_t SRHIB;
  volatile uint32_t SRUART;
  volatile uint32_t SRSSI;
  volatile uint32_t SRI2C;
  volatile uint32_t RESERVED_524;
  volatile uint32_t SRUSB;
  volatile uint32_t RESERVED_52C[2];
  volatile uint32_t SRCAN;
  volatile uint32_t SRADC;
  volatile uint32_t SRACMP;
  volatile uint32_t SRPWM;
  volatile uint32_t SRQEI;
  volatile uint32_t RESERVED_548[4];
  volatile uint32_t SREEPROM;
  volatile uint32_t SRWTIMER;
  volatile uint32_t RESERVED_560[40];
  volatile uint32_t RCGCWD;
  volatile uint32_t RCGCTIMER;
  volatile uint32_t RCGCGPIO;
  volatile uint32_t RCGCDMA;
  volatile uint32_t RESERVED_610;
  volatile uint32_t RCGCHIB;
  volatile uint32_t RCGCUART;
  volatile uint32_t RCGCSSI;
  volatile uint32_t RCGCI2C;
  volatile uint32_t RESERVED_624;
  volatile uint32_t RCGCUSB;
  volatile uint32_t RESERVED_62C[2];
  volatile uint32_t RCGCCAN;
  volatile uint32_t RCGCADC;
  volatile uint32_t RCGCACMP;
  volatile uint32_t RCGCPWM;
  volatile uint32_t RCGCQEI;
  volatile uint32_t RESERVED_648[4];
  volatile uint32_t RCGCEEPROM;
  volatile uint32_t RCGCWTIMER;
  volatile uint32_t RESERVED_660[40];
  volatile uint32_t SCGCWD;
  volatile uint32_t SCGCTIMER;
  volatile uint32_t SCGCGPIO;
  volatile uint32_t SCGCDMA;
  volatile uint32_t RESERVED_710;
  volatile uint32_t SCGCHIB;
  volatile uint32_t SCGCUART;
  volatile uint32_t SCGCSSI;
  volatile uint32_t SCGCI2C;
  volatile uint32_t RESERVED_724;
  volatile uint32_t SCGCUSB;
  volatile uint32_t RESERVED_72C[2];
  volatile uint32_t SCGCCAN;
  volatile uint32_t SCGCADC;
  volatile uint32_t SCGCACMP;
  volatile uint32_t SCGCPWM;
  volatile uint32_t SCGCQEI;
  volatile uint32_t RESERVED_748[4];
  volatile uint32_t SCGCEEPROM;
  volatile uint32_t SCGCWTIMER;
  volatile uint32_t RESERVED_760[40];
  volatile uint32_t DCGCWD;
  volatile uint32_t DCGCTIMER;
  volatile uint32_t DCGCGPIO;
  volatile uint32_t DCGCDMA;
  volatile uint32_t RESERVED_810;
  volatile uint32_t DCGCHIB;
  volatile uint32_t DCGCUART;
  volatile uint32_t DCGCSSI;
  volatile uint32_t DCGCI2C;
  volatile uint32_t RESERVED_824;
  volatile uint32_t DCGCUSB;
  volatile uint32_t RESERVED_82C[2];
  volatile uint32_t DCGCCAN;
  volatile uint32_t DCGCADC;
  volatile uint32_t DCGCACMP;
  volatile uint32_t DCGCPWM;
  volatile uint32_t DCGCQEI;
  volatile uint32_t RESERVED_848[4];
  volatile uint32_t DCGCEEPROM;
  volatile uint32_t DCGCWTIMER;
  volatile uint32_t RESERVED_860[104];
  volatile uint32_t PRWD;
  volatile uint32_t PRTIMER;
  volatile uint32_t PRGPIO;
  volatile uint32_t PRDMA;
  volatile uint32_t RESERVED_A10;
  volatile uint32_t PRHIB;
  volatile uint32_t PRUART;
  volatile uint32_t PRSSI;
  volatile uint32_t PRI2C;
  volatile uint32_t RESERVED_A24;
  volatile uint32_t PRUSB;
  volatile uint32_t RESERVED_A2C[2];
  volatile uint32_t PRCAN;
  volatile uint32_t PRADC;
  volatile uint32_t PRACMP;
  volatile uint32_t PRPWM;
  volatile uint32_t PRQEI;
  volatile uint32_t RESERVED_A48[4];
  volatile uint32_t PREEPROM;
  volatile uint32_t PRWTIMER;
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
  volatile uint32_t RESERVED_50[300];
  volatile uint32_t CHASGN;
  volatile uint32_t CHIS;
  volatile uint32_t RESERVED_508[2];
  volatile uint32_t CHMAP0;
  volatile uint32_t CHMAP1;
  volatile uint32_t CHMAP2;
  volatile uint32_t CHMAP3;
} zl_udma_t;

#define ZL_UDMA ((zl_udma_t *)0x400FF000u)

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

#endif /* ZL_CHIP_REGISTERS_H */
