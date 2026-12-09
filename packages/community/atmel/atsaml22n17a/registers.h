/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：ATSAML22N17A（CPU CM0+，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t COMPCTRL0;
  volatile uint32_t COMPCTRL1;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t SYNCBUSY;
} zl_ac_t;

/* AC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、EVCTRL@0x2(16 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STATUSA@0x7(8 位)、STATUSB@0x8(8 位)、DBGCTRL@0x9(8 位)、WINCTRL@0xA(8 位)、SCALER0@0xC(8 位)、SCALER1@0xD(8 位)
 */
#define ZL_AC ((zl_ac_t *)0x42003400u)
typedef struct {
  volatile uint32_t RESERVED_0[10];
  volatile uint32_t SEQCTRL;
} zl_adc_t;

/* ADC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、REFCTRL@0x2(8 位)、EVCTRL@0x3(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、SEQSTATUS@0x7(8 位)、INPUTCTRL@0x8(16 位)、CTRLC@0xA(16 位)、AVGCTRL@0xC(8 位)、SAMPCTRL@0xD(8 位)、WINLT@0xE(16 位)、WINUT@0x10(16 位)、GAINCORR@0x12(16 位)、OFFSETCORR@0x14(16 位)、SWTRIG@0x18(8 位)、DBGCTRL@0x1C(8 位)、SYNCBUSY@0x20(16 位)、RESULT@0x24(16 位)、CALIB@0x2C(16 位)
 */
#define ZL_ADC ((zl_adc_t *)0x42003000u)
typedef struct {
  volatile uint32_t CTRLA;
  volatile uint32_t RESERVED_4[2];
  volatile uint32_t KEYWORD0;
  volatile uint32_t KEYWORD1;
  volatile uint32_t KEYWORD2;
  volatile uint32_t KEYWORD3;
  volatile uint32_t KEYWORD4;
  volatile uint32_t KEYWORD5;
  volatile uint32_t KEYWORD6;
  volatile uint32_t KEYWORD7;
  volatile uint32_t RESERVED_2C[3];
  volatile uint32_t INDATA;
  volatile uint32_t INTVECTV0;
  volatile uint32_t INTVECTV1;
  volatile uint32_t INTVECTV2;
  volatile uint32_t INTVECTV3;
  volatile uint32_t RESERVED_4C[4];
  volatile uint32_t HASHKEY0;
  volatile uint32_t HASHKEY1;
  volatile uint32_t HASHKEY2;
  volatile uint32_t HASHKEY3;
  volatile uint32_t GHASH0;
  volatile uint32_t GHASH1;
  volatile uint32_t GHASH2;
  volatile uint32_t GHASH3;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t CIPLEN;
  volatile uint32_t RANDSEED;
} zl_aes_t;

/* AES：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLB@0x4(8 位)、INTENCLR@0x5(8 位)、INTENSET@0x6(8 位)、INTFLAG@0x7(8 位)、DATABUFPTR@0x8(8 位)、DBGCTRL@0x9(8 位)
 */
#define ZL_AES ((zl_aes_t *)0x42004000u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t LUTCTRL0;
  volatile uint32_t LUTCTRL1;
  volatile uint32_t LUTCTRL2;
  volatile uint32_t LUTCTRL3;
} zl_ccl_t;

/* CCL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SEQCTRL0@0x4(8 位)、SEQCTRL1@0x5(8 位)
 */
#define ZL_CCL ((zl_ccl_t *)0x42004800u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CRCDATAIN;
  volatile uint32_t CRCCHKSUM;
  volatile uint32_t RESERVED_C;
  volatile uint32_t SWTRIGCTRL;
  volatile uint32_t PRICTRL0;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t INTSTATUS;
  volatile uint32_t BUSYCH;
  volatile uint32_t PENDCH;
  volatile uint32_t ACTIVE;
  volatile uint32_t BASEADDR;
  volatile uint32_t WRBADDR;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t CHCTRLB;
} zl_dmac_t;

/* DMAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(16 位)、CRCCTRL@0x2(16 位)、CRCSTATUS@0xC(8 位)、DBGCTRL@0xD(8 位)、QOSCTRL@0xE(8 位)、INTPEND@0x20(16 位)、CHID@0x3F(8 位)、CHCTRLA@0x40(8 位)、CHINTENCLR@0x4C(8 位)、CHINTENSET@0x4D(8 位)、CHINTFLAG@0x4E(8 位)、CHSTATUS@0x4F(8 位)
 */
#define ZL_DMAC ((zl_dmac_t *)0x41008000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t ADDR;
  volatile uint32_t LENGTH;
  volatile uint32_t DATA;
  volatile uint32_t DCC0;
  volatile uint32_t DCC1;
  volatile uint32_t DID;
  volatile uint32_t RESERVED_1C[53];
  volatile uint32_t DCFG0;
  volatile uint32_t DCFG1;
  volatile uint32_t RESERVED_F8[962];
  volatile uint32_t ENTRY0;
  volatile uint32_t ENTRY1;
  volatile uint32_t END;
  volatile uint32_t RESERVED_100C[1008];
  volatile uint32_t MEMTYPE;
  volatile uint32_t PID4;
  volatile uint32_t PID5;
  volatile uint32_t PID6;
  volatile uint32_t PID7;
  volatile uint32_t PID0;
  volatile uint32_t PID1;
  volatile uint32_t PID2;
  volatile uint32_t PID3;
  volatile uint32_t CID0;
  volatile uint32_t CID1;
  volatile uint32_t CID2;
  volatile uint32_t CID3;
} zl_dsu_t;

/* DSU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、STATUSA@0x1(8 位)、STATUSB@0x2(8 位)
 */
#define ZL_DSU ((zl_dsu_t *)0x41002000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t EVCTRL;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t ASYNCH;
  volatile uint32_t CONFIG0;
  volatile uint32_t CONFIG1;
} zl_eic_t;

/* EIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、NMICTRL@0x1(8 位)、NMIFLAG@0x2(16 位)
 */
#define ZL_EIC ((zl_eic_t *)0x40002800u)
typedef struct {
  volatile uint32_t RESERVED_0[3];
  volatile uint32_t CHSTATUS;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t SWEVT;
  volatile uint32_t CHANNEL0;
  volatile uint32_t CHANNEL1;
  volatile uint32_t CHANNEL2;
  volatile uint32_t CHANNEL3;
  volatile uint32_t CHANNEL4;
  volatile uint32_t CHANNEL5;
  volatile uint32_t CHANNEL6;
  volatile uint32_t CHANNEL7;
  volatile uint32_t RESERVED_40[16];
  volatile uint32_t USER0;
  volatile uint32_t USER1;
  volatile uint32_t USER2;
  volatile uint32_t USER3;
  volatile uint32_t USER4;
  volatile uint32_t USER5;
  volatile uint32_t USER6;
  volatile uint32_t USER7;
  volatile uint32_t USER8;
  volatile uint32_t USER9;
  volatile uint32_t USER10;
  volatile uint32_t USER11;
  volatile uint32_t USER12;
  volatile uint32_t USER13;
  volatile uint32_t USER14;
  volatile uint32_t USER15;
  volatile uint32_t USER16;
  volatile uint32_t USER17;
  volatile uint32_t USER18;
  volatile uint32_t USER19;
  volatile uint32_t USER20;
  volatile uint32_t USER21;
  volatile uint32_t USER22;
  volatile uint32_t USER23;
  volatile uint32_t USER24;
  volatile uint32_t USER25;
  volatile uint32_t USER26;
  volatile uint32_t USER27;
  volatile uint32_t USER28;
  volatile uint32_t USER29;
  volatile uint32_t USER30;
} zl_evsys_t;

/* EVSYS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)
 */
#define ZL_EVSYS ((zl_evsys_t *)0x42000000u)
typedef struct {
  volatile uint32_t RESERVED_0[3];
  volatile uint32_t SYNCBUSY;
  volatile uint32_t VALUE;
} zl_freqm_t;

/* FREQM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、CFGA@0x2(16 位)、INTENCLR@0x8(8 位)、INTENSET@0x9(8 位)、INTFLAG@0xA(8 位)、STATUS@0xB(8 位)
 */
#define ZL_FREQM ((zl_freqm_t *)0x40002C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t RESERVED_8[6];
  volatile uint32_t GENCTRL0;
  volatile uint32_t GENCTRL1;
  volatile uint32_t GENCTRL2;
  volatile uint32_t GENCTRL3;
  volatile uint32_t GENCTRL4;
  volatile uint32_t RESERVED_34[19];
  volatile uint32_t PCHCTRL0;
  volatile uint32_t PCHCTRL1;
  volatile uint32_t PCHCTRL2;
  volatile uint32_t PCHCTRL3;
  volatile uint32_t PCHCTRL4;
  volatile uint32_t PCHCTRL5;
  volatile uint32_t PCHCTRL6;
  volatile uint32_t PCHCTRL7;
  volatile uint32_t PCHCTRL8;
  volatile uint32_t PCHCTRL9;
  volatile uint32_t PCHCTRL10;
  volatile uint32_t PCHCTRL11;
  volatile uint32_t PCHCTRL12;
  volatile uint32_t PCHCTRL13;
  volatile uint32_t PCHCTRL14;
  volatile uint32_t PCHCTRL15;
  volatile uint32_t PCHCTRL16;
  volatile uint32_t PCHCTRL17;
  volatile uint32_t PCHCTRL18;
  volatile uint32_t PCHCTRL19;
  volatile uint32_t PCHCTRL20;
  volatile uint32_t PCHCTRL21;
  volatile uint32_t PCHCTRL22;
  volatile uint32_t PCHCTRL23;
  volatile uint32_t PCHCTRL24;
  volatile uint32_t PCHCTRL25;
  volatile uint32_t PCHCTRL26;
  volatile uint32_t PCHCTRL27;
  volatile uint32_t PCHCTRL28;
  volatile uint32_t PCHCTRL29;
} zl_gclk_t;

/* GCLK：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)
 */
#define ZL_GCLK ((zl_gclk_t *)0x40001C00u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t AHBMASK;
  volatile uint32_t APBAMASK;
  volatile uint32_t APBBMASK;
  volatile uint32_t APBCMASK;
} zl_mclk_t;

/* MCLK：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   INTENCLR@0x1(8 位)、INTENSET@0x2(8 位)、INTFLAG@0x3(8 位)、CPUDIV@0x4(8 位)、BUPDIV@0x6(8 位)
 */
#define ZL_MCLK ((zl_mclk_t *)0x40000800u)
typedef struct {
  volatile uint32_t POSITION;
  volatile uint32_t MASTER;
  volatile uint32_t FLOW;
  volatile uint32_t BASE;
  volatile uint32_t RESERVED_10[956];
  volatile uint32_t ITCTRL;
  volatile uint32_t RESERVED_F04[39];
  volatile uint32_t CLAIMSET;
  volatile uint32_t CLAIMCLR;
  volatile uint32_t RESERVED_FA8[2];
  volatile uint32_t LOCKACCESS;
  volatile uint32_t LOCKSTATUS;
  volatile uint32_t AUTHSTATUS;
  volatile uint32_t DEVARCH;
  volatile uint32_t RESERVED_FC0[2];
  volatile uint32_t DEVID;
  volatile uint32_t DEVTYPE;
  volatile uint32_t PID4;
  volatile uint32_t PID5;
  volatile uint32_t PID6;
  volatile uint32_t PID7;
  volatile uint32_t PID0;
  volatile uint32_t PID1;
  volatile uint32_t PID2;
  volatile uint32_t PID3;
  volatile uint32_t CID0;
  volatile uint32_t CID1;
  volatile uint32_t CID2;
  volatile uint32_t CID3;
} zl_mtb_t;

#define ZL_MTB ((zl_mtb_t *)0x4100A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CTRLB;
  volatile uint32_t PARAM;
  volatile uint32_t RESERVED_C[4];
  volatile uint32_t ADDR;
} zl_nvmctrl_t;

/* NVMCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(16 位)、INTENCLR@0xC(8 位)、INTENSET@0x10(8 位)、INTFLAG@0x14(8 位)、STATUS@0x18(16 位)、LOCK@0x20(16 位)
 */
#define ZL_NVMCTRL ((zl_nvmctrl_t *)0x41004000u)
typedef struct {
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_10[3];
  volatile uint32_t DFLLVAL;
  volatile uint32_t DFLLMUL;
  volatile uint32_t RESERVED_24[2];
  volatile uint32_t DPLLRATIO;
  volatile uint32_t DPLLCTRLB;
} zl_oscctrl_t;

/* OSCCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   XOSCCTRL@0x10(16 位)、CFDPRESC@0x12(8 位)、EVCTRL@0x13(8 位)、OSC16MCTRL@0x14(8 位)、DFLLCTRL@0x18(16 位)、DFLLSYNC@0x24(8 位)、DPLLCTRLA@0x28(8 位)、DPLLPRESC@0x34(8 位)、DPLLSYNCBUSY@0x38(8 位)、DPLLSTATUS@0x3C(8 位)
 */
#define ZL_OSCCTRL ((zl_oscctrl_t *)0x40001000u)
typedef struct {
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_10[3];
  volatile uint32_t OSCULP32K;
} zl_osc32kctrl_t;

/* OSC32KCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   RTCCTRL@0x10(8 位)、SLCDCTRL@0x11(8 位)、XOSC32K@0x14(16 位)、CFDCTRL@0x16(8 位)、EVCTRL@0x17(8 位)
 */
#define ZL_OSC32KCTRL ((zl_osc32kctrl_t *)0x40001400u)
typedef struct {
  volatile uint32_t WRCTRL;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t INTFLAGAHB;
  volatile uint32_t INTFLAGA;
  volatile uint32_t INTFLAGB;
  volatile uint32_t INTFLAGC;
  volatile uint32_t RESERVED_20[5];
  volatile uint32_t STATUSA;
  volatile uint32_t STATUSB;
  volatile uint32_t STATUSC;
} zl_pac_t;

/* PAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   EVCTRL@0x4(8 位)、INTENCLR@0x8(8 位)、INTENSET@0x9(8 位)
 */
#define ZL_PAC ((zl_pac_t *)0x40000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pm_t;

/* PM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、SLEEPCFG@0x1(8 位)、PLCFG@0x2(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STDBYCFG@0x8(16 位)
 */
#define ZL_PM ((zl_pm_t *)0x40000400u)
typedef struct {
  volatile uint32_t DIR0;
  volatile uint32_t DIRCLR0;
  volatile uint32_t DIRSET0;
  volatile uint32_t DIRTGL0;
  volatile uint32_t OUT0;
  volatile uint32_t OUTCLR0;
  volatile uint32_t OUTSET0;
  volatile uint32_t OUTTGL0;
  volatile uint32_t IN0;
  volatile uint32_t CTRL0;
  volatile uint32_t WRCONFIG0;
  volatile uint32_t EVCTRL0;
  volatile uint32_t RESERVED_30[20];
  volatile uint32_t DIR1;
  volatile uint32_t DIRCLR1;
  volatile uint32_t DIRSET1;
  volatile uint32_t DIRTGL1;
  volatile uint32_t OUT1;
  volatile uint32_t OUTCLR1;
  volatile uint32_t OUTSET1;
  volatile uint32_t OUTTGL1;
  volatile uint32_t IN1;
  volatile uint32_t CTRL1;
  volatile uint32_t WRCONFIG1;
  volatile uint32_t EVCTRL1;
  volatile uint32_t PMUX1_0;
  volatile uint32_t PMUX1_1;
  volatile uint32_t PMUX1_2;
  volatile uint32_t PMUX1_3;
  volatile uint32_t PMUX1_4;
  volatile uint32_t PMUX1_5;
  volatile uint32_t PMUX1_6;
  volatile uint32_t PMUX1_7;
  volatile uint32_t PMUX1_8;
  volatile uint32_t PMUX1_9;
  volatile uint32_t PMUX1_10;
  volatile uint32_t PMUX1_11;
  volatile uint32_t PMUX1_12;
  volatile uint32_t PMUX1_13;
  volatile uint32_t PMUX1_14;
  volatile uint32_t PMUX1_15;
  volatile uint32_t PINCFG1_0;
  volatile uint32_t PINCFG1_1;
  volatile uint32_t PINCFG1_2;
  volatile uint32_t PINCFG1_3;
  volatile uint32_t PINCFG1_4;
  volatile uint32_t PINCFG1_5;
  volatile uint32_t PINCFG1_6;
  volatile uint32_t PINCFG1_7;
  volatile uint32_t PINCFG1_8;
  volatile uint32_t PINCFG1_9;
  volatile uint32_t PINCFG1_10;
  volatile uint32_t PINCFG1_11;
  volatile uint32_t PINCFG1_12;
  volatile uint32_t PINCFG1_13;
  volatile uint32_t PINCFG1_14;
  volatile uint32_t PINCFG1_15;
  volatile uint32_t PINCFG1_16;
  volatile uint32_t PINCFG1_17;
  volatile uint32_t PINCFG1_18;
  volatile uint32_t PINCFG1_19;
  volatile uint32_t PINCFG1_20;
  volatile uint32_t PINCFG1_21;
  volatile uint32_t PINCFG1_22;
  volatile uint32_t PINCFG1_23;
  volatile uint32_t PINCFG1_24;
  volatile uint32_t PINCFG1_25;
  volatile uint32_t PINCFG1_26;
  volatile uint32_t PINCFG1_27;
  volatile uint32_t PINCFG1_28;
  volatile uint32_t PINCFG1_29;
  volatile uint32_t PINCFG1_30;
  volatile uint32_t PINCFG1_31;
  volatile uint32_t DIR2;
  volatile uint32_t DIRCLR2;
  volatile uint32_t DIRSET2;
  volatile uint32_t DIRTGL2;
  volatile uint32_t OUT2;
  volatile uint32_t OUTCLR2;
  volatile uint32_t OUTSET2;
  volatile uint32_t OUTTGL2;
  volatile uint32_t IN2;
  volatile uint32_t CTRL2;
  volatile uint32_t WRCONFIG2;
  volatile uint32_t EVCTRL2;
  volatile uint32_t PMUX2_0;
  volatile uint32_t PMUX2_1;
  volatile uint32_t PMUX2_2;
  volatile uint32_t PMUX2_3;
  volatile uint32_t PMUX2_4;
  volatile uint32_t PMUX2_5;
  volatile uint32_t PMUX2_6;
  volatile uint32_t PMUX2_7;
  volatile uint32_t PMUX2_8;
  volatile uint32_t PMUX2_9;
  volatile uint32_t PMUX2_10;
  volatile uint32_t PMUX2_11;
  volatile uint32_t PMUX2_12;
  volatile uint32_t PMUX2_13;
  volatile uint32_t PMUX2_14;
  volatile uint32_t PMUX2_15;
  volatile uint32_t PINCFG2_0;
  volatile uint32_t PINCFG2_1;
  volatile uint32_t PINCFG2_2;
  volatile uint32_t PINCFG2_3;
  volatile uint32_t PINCFG2_4;
  volatile uint32_t PINCFG2_5;
  volatile uint32_t PINCFG2_6;
  volatile uint32_t PINCFG2_7;
  volatile uint32_t PINCFG2_8;
  volatile uint32_t PINCFG2_9;
  volatile uint32_t PINCFG2_10;
  volatile uint32_t PINCFG2_11;
  volatile uint32_t PINCFG2_12;
  volatile uint32_t PINCFG2_13;
  volatile uint32_t PINCFG2_14;
  volatile uint32_t PINCFG2_15;
  volatile uint32_t PINCFG2_16;
  volatile uint32_t PINCFG2_17;
  volatile uint32_t PINCFG2_18;
  volatile uint32_t PINCFG2_19;
  volatile uint32_t PINCFG2_20;
  volatile uint32_t PINCFG2_21;
  volatile uint32_t PINCFG2_22;
  volatile uint32_t PINCFG2_23;
  volatile uint32_t PINCFG2_24;
  volatile uint32_t PINCFG2_25;
  volatile uint32_t PINCFG2_26;
  volatile uint32_t PINCFG2_27;
  volatile uint32_t PINCFG2_28;
  volatile uint32_t PINCFG2_29;
  volatile uint32_t PINCFG2_30;
  volatile uint32_t PINCFG2_31;
} zl_port_t;

/* PORT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PMUX0_0@0x30(8 位)、PMUX0_1@0x31(8 位)、PMUX0_2@0x32(8 位)、PMUX0_3@0x33(8 位)、PMUX0_4@0x34(8 位)、PMUX0_5@0x35(8 位)、PMUX0_6@0x36(8 位)、PMUX0_7@0x37(8 位)、PMUX0_8@0x38(8 位)、PMUX0_9@0x39(8 位)、PMUX0_10@0x3A(8 位)、PMUX0_11@0x3B(8 位)、PMUX0_12@0x3C(8 位)、PMUX0_13@0x3D(8 位)、PMUX0_14@0x3E(8 位)、PMUX0_15@0x3F(8 位)、PINCFG0_0@0x40(8 位)、PINCFG0_1@0x41(8 位)、PINCFG0_2@0x42(8 位)、PINCFG0_3@0x43(8 位)、PINCFG0_4@0x44(8 位)、PINCFG0_5@0x45(8 位)、PINCFG0_6@0x46(8 位)、PINCFG0_7@0x47(8 位)、PINCFG0_8@0x48(8 位)、PINCFG0_9@0x49(8 位)、PINCFG0_10@0x4A(8 位)、PINCFG0_11@0x4B(8 位)、PINCFG0_12@0x4C(8 位)、PINCFG0_13@0x4D(8 位)、PINCFG0_14@0x4E(8 位)、PINCFG0_15@0x4F(8 位)、PINCFG0_16@0x50(8 位)、PINCFG0_17@0x51(8 位)、PINCFG0_18@0x52(8 位)、PINCFG0_19@0x53(8 位)、PINCFG0_20@0x54(8 位)、PINCFG0_21@0x55(8 位)、PINCFG0_22@0x56(8 位)、PINCFG0_23@0x57(8 位)、PINCFG0_24@0x58(8 位)、PINCFG0_25@0x59(8 位)、PINCFG0_26@0x5A(8 位)、PINCFG0_27@0x5B(8 位)、PINCFG0_28@0x5C(8 位)、PINCFG0_29@0x5D(8 位)、PINCFG0_30@0x5E(8 位)、PINCFG0_31@0x5F(8 位)
 */
#define ZL_PORT ((zl_port_t *)0x41006000u)
#define ZL_PORT_IOBUS ((zl_port_t *)0x60000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rstc_t;

/* RSTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   RCAUSE@0x0(8 位)、BKUPEXIT@0x2(8 位)
 */
#define ZL_RSTC ((zl_rstc_t *)0x40000C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
  union {
    volatile uint32_t MODE0_EVCTRL;
    volatile uint32_t MODE1_EVCTRL;
    volatile uint32_t MODE2_EVCTRL;
  };
  volatile uint32_t RESERVED_8[2];
  union {
    volatile uint32_t MODE0_SYNCBUSY;
    volatile uint32_t MODE1_SYNCBUSY;
    volatile uint32_t MODE2_SYNCBUSY;
  };
  volatile uint32_t RESERVED_14;
  union {
    volatile uint32_t MODE0_COUNT;
    volatile uint32_t MODE2_CLOCK;
  };
  volatile uint32_t RESERVED_1C;
  union {
    volatile uint32_t MODE0_COMP0;
    volatile uint32_t MODE2_ALARM0;
  };
  volatile uint32_t RESERVED_24[7];
  union {
    volatile uint32_t MODE0_GP0;
    volatile uint32_t MODE1_GP0;
    volatile uint32_t MODE2_GP0;
  };
  union {
    volatile uint32_t MODE0_GP1;
    volatile uint32_t MODE1_GP1;
    volatile uint32_t MODE2_GP1;
  };
  volatile uint32_t RESERVED_48[6];
  union {
    volatile uint32_t MODE0_TAMPCTRL;
    volatile uint32_t MODE1_TAMPCTRL;
    volatile uint32_t MODE2_TAMPCTRL;
  };
  union {
    volatile uint32_t MODE0_TIMESTAMP;
    volatile uint32_t MODE1_TIMESTAMP;
    volatile uint32_t MODE2_TIMESTAMP;
  };
  union {
    volatile uint32_t MODE0_TAMPID;
    volatile uint32_t MODE1_TAMPID;
    volatile uint32_t MODE2_TAMPID;
  };
  volatile uint32_t RESERVED_6C[5];
  union {
    volatile uint32_t MODE0_BKUP0;
    volatile uint32_t MODE1_BKUP0;
    volatile uint32_t MODE2_BKUP0;
  };
  union {
    volatile uint32_t MODE0_BKUP1;
    volatile uint32_t MODE1_BKUP1;
    volatile uint32_t MODE2_BKUP1;
  };
  union {
    volatile uint32_t MODE0_BKUP2;
    volatile uint32_t MODE1_BKUP2;
    volatile uint32_t MODE2_BKUP2;
  };
  union {
    volatile uint32_t MODE0_BKUP3;
    volatile uint32_t MODE1_BKUP3;
    volatile uint32_t MODE2_BKUP3;
  };
  union {
    volatile uint32_t MODE0_BKUP4;
    volatile uint32_t MODE1_BKUP4;
    volatile uint32_t MODE2_BKUP4;
  };
  union {
    volatile uint32_t MODE0_BKUP5;
    volatile uint32_t MODE1_BKUP5;
    volatile uint32_t MODE2_BKUP5;
  };
  union {
    volatile uint32_t MODE0_BKUP6;
    volatile uint32_t MODE1_BKUP6;
    volatile uint32_t MODE2_BKUP6;
  };
  union {
    volatile uint32_t MODE0_BKUP7;
    volatile uint32_t MODE1_BKUP7;
    volatile uint32_t MODE2_BKUP7;
  };
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MODE0_CTRLA@0x0(16 位)、MODE1_CTRLA@0x0(16 位)、MODE2_CTRLA@0x0(16 位)、MODE0_CTRLB@0x2(16 位)、MODE1_CTRLB@0x2(16 位)、MODE2_CTRLB@0x2(16 位)、MODE0_INTENCLR@0x8(16 位)、MODE1_INTENCLR@0x8(16 位)、MODE2_INTENCLR@0x8(16 位)、MODE0_INTENSET@0xA(16 位)、MODE1_INTENSET@0xA(16 位)、MODE2_INTENSET@0xA(16 位)、MODE0_INTFLAG@0xC(16 位)、MODE1_INTFLAG@0xC(16 位)、MODE2_INTFLAG@0xC(16 位)、MODE0_DBGCTRL@0xE(8 位)、MODE1_DBGCTRL@0xE(8 位)、MODE2_DBGCTRL@0xE(8 位)、MODE0_FREQCORR@0x14(8 位)、MODE1_FREQCORR@0x14(8 位)、MODE2_FREQCORR@0x14(8 位)、MODE1_COUNT@0x18(16 位)、MODE1_PER@0x1C(16 位)、MODE1_COMP0@0x20(16 位)、MODE1_COMP1@0x22(16 位)、MODE2_MASK0@0x24(8 位)
 */
#define ZL_RTC ((zl_rtc_t *)0x40002400u)
typedef struct {
  union {
    volatile uint32_t I2CM_CTRLA;
    volatile uint32_t I2CS_CTRLA;
    volatile uint32_t SPI_CTRLA;
    volatile uint32_t USART_CTRLA;
  };
  union {
    volatile uint32_t I2CM_CTRLB;
    volatile uint32_t I2CS_CTRLB;
    volatile uint32_t SPI_CTRLB;
    volatile uint32_t USART_CTRLB;
  };
  volatile uint32_t USART_CTRLC;
  volatile uint32_t I2CM_BAUD;
  volatile uint32_t RESERVED_10[3];
  union {
    volatile uint32_t I2CM_SYNCBUSY;
    volatile uint32_t I2CS_SYNCBUSY;
    volatile uint32_t SPI_SYNCBUSY;
    volatile uint32_t USART_SYNCBUSY;
  };
  volatile uint32_t RESERVED_20;
  union {
    volatile uint32_t I2CM_ADDR;
    volatile uint32_t I2CS_ADDR;
    volatile uint32_t SPI_ADDR;
  };
  volatile uint32_t SPI_DATA;
} zl_sercom0_t;

/* SERCOM0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPI_BAUD@0xC(8 位)、USART_BAUD@0xC(16 位)、USART_BAUD_FRAC_MODE@0xC(16 位)、USART_BAUD_FRACFP_MODE@0xC(16 位)、USART_BAUD_USARTFP_MODE@0xC(16 位)、USART_RXPL@0xE(8 位)、I2CM_INTENCLR@0x14(8 位)、I2CS_INTENCLR@0x14(8 位)、SPI_INTENCLR@0x14(8 位)、USART_INTENCLR@0x14(8 位)、I2CM_INTENSET@0x16(8 位)、I2CS_INTENSET@0x16(8 位)、SPI_INTENSET@0x16(8 位)、USART_INTENSET@0x16(8 位)、I2CM_INTFLAG@0x18(8 位)、I2CS_INTFLAG@0x18(8 位)、SPI_INTFLAG@0x18(8 位)、USART_INTFLAG@0x18(8 位)、I2CM_STATUS@0x1A(16 位)、I2CS_STATUS@0x1A(16 位)、SPI_STATUS@0x1A(16 位)、USART_STATUS@0x1A(16 位)、USART_RXERRCNT@0x20(8 位)、I2CM_DATA@0x28(8 位)、I2CS_DATA@0x28(8 位)、USART_DATA@0x28(16 位)、I2CM_DBGCTRL@0x30(8 位)、SPI_DBGCTRL@0x30(8 位)、USART_DBGCTRL@0x30(8 位)
 */
#define ZL_SERCOM0 ((zl_sercom0_t *)0x42000400u)
#define ZL_SERCOM1 ((zl_sercom0_t *)0x42000800u)
#define ZL_SERCOM2 ((zl_sercom0_t *)0x42000C00u)
#define ZL_SERCOM3 ((zl_sercom0_t *)0x42001000u)
#define ZL_SERCOM4 ((zl_sercom0_t *)0x42001400u)
#define ZL_SERCOM5 ((zl_sercom0_t *)0x42001800u)
typedef struct {
  volatile uint32_t CTRLA;
  volatile uint32_t RESERVED_4[4];
  volatile uint32_t SYNCBUSY;
  volatile uint32_t RESERVED_18;
  volatile uint32_t LPENL;
  volatile uint32_t LPENH;
  volatile uint32_t SDATAL0;
  volatile uint32_t SDATAH0;
  volatile uint32_t SDATAL1;
  volatile uint32_t SDATAH1;
  volatile uint32_t SDATAL2;
  volatile uint32_t SDATAH2;
  volatile uint32_t SDATAL3;
  volatile uint32_t SDATAH3;
  volatile uint32_t SDATAL4;
  volatile uint32_t SDATAH4;
  volatile uint32_t SDATAL5;
  volatile uint32_t SDATAH5;
  volatile uint32_t SDATAL6;
  volatile uint32_t SDATAH6;
  volatile uint32_t SDATAL7;
  volatile uint32_t SDATAH7;
  volatile uint32_t ISDATA;
  volatile uint32_t BCFG;
  volatile uint32_t CSRCFG;
  volatile uint32_t RESERVED_70;
  volatile uint32_t ACMCFG;
  volatile uint32_t RESERVED_78;
  volatile uint32_t CMDATA;
  volatile uint32_t CMDMASK;
} zl_slcd_t;

/* SLCD：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLB@0x4(16 位)、CTRLC@0x6(16 位)、CTRLD@0x8(8 位)、EVCTRL@0xC(8 位)、INTENCLR@0xD(8 位)、INTENSET@0xE(8 位)、INTFLAG@0xF(8 位)、STATUS@0x10(8 位)、FC0@0x18(8 位)、FC1@0x19(8 位)、FC2@0x1A(8 位)、CMCFG@0x70(8 位)、ABMCFG@0x78(8 位)、CMINDEX@0x84(16 位)
 */
#define ZL_SLCD ((zl_slcd_t *)0x42003C00u)
typedef struct {
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  volatile uint32_t BOD33;
  volatile uint32_t BOD12;
  volatile uint32_t VREG;
  volatile uint32_t VREF;
  volatile uint32_t BBPS;
  volatile uint32_t BKOUT;
  volatile uint32_t BKIN;
} zl_supc_t;

#define ZL_SUPC ((zl_supc_t *)0x40001800u)
typedef struct {
  union {
    volatile uint32_t COUNT8_CTRLA;
    volatile uint32_t COUNT16_CTRLA;
    volatile uint32_t COUNT32_CTRLA;
  };
  volatile uint32_t RESERVED_4[3];
  union {
    volatile uint32_t COUNT8_SYNCBUSY;
    volatile uint32_t COUNT16_SYNCBUSY;
    volatile uint32_t COUNT32_SYNCBUSY;
  };
  volatile uint32_t COUNT32_COUNT;
  volatile uint32_t RESERVED_18;
  volatile uint32_t COUNT32_CC0;
  volatile uint32_t COUNT32_CC1;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t COUNT32_CCBUF0;
  volatile uint32_t COUNT32_CCBUF1;
} zl_tc0_t;

/* TC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   COUNT8_CTRLBCLR@0x4(8 位)、COUNT16_CTRLBCLR@0x4(8 位)、COUNT32_CTRLBCLR@0x4(8 位)、COUNT8_CTRLBSET@0x5(8 位)、COUNT16_CTRLBSET@0x5(8 位)、COUNT32_CTRLBSET@0x5(8 位)、COUNT8_EVCTRL@0x6(16 位)、COUNT16_EVCTRL@0x6(16 位)、COUNT32_EVCTRL@0x6(16 位)、COUNT8_INTENCLR@0x8(8 位)、COUNT16_INTENCLR@0x8(8 位)、COUNT32_INTENCLR@0x8(8 位)、COUNT8_INTENSET@0x9(8 位)、COUNT16_INTENSET@0x9(8 位)、COUNT32_INTENSET@0x9(8 位)、COUNT8_INTFLAG@0xA(8 位)、COUNT16_INTFLAG@0xA(8 位)、COUNT32_INTFLAG@0xA(8 位)、COUNT8_STATUS@0xB(8 位)、COUNT16_STATUS@0xB(8 位)、COUNT32_STATUS@0xB(8 位)、COUNT8_WAVE@0xC(8 位)、COUNT16_WAVE@0xC(8 位)、COUNT32_WAVE@0xC(8 位)、COUNT8_DRVCTRL@0xD(8 位)、COUNT16_DRVCTRL@0xD(8 位)、COUNT32_DRVCTRL@0xD(8 位)、COUNT8_DBGCTRL@0xF(8 位)、COUNT16_DBGCTRL@0xF(8 位)、COUNT32_DBGCTRL@0xF(8 位)、COUNT8_COUNT@0x14(8 位)、COUNT16_COUNT@0x14(16 位)、COUNT8_PER@0x1B(8 位)、COUNT8_CC0@0x1C(8 位)、COUNT16_CC0@0x1C(16 位)、COUNT8_CC1@0x1D(8 位)、COUNT16_CC1@0x1E(16 位)、COUNT8_PERBUF@0x2F(8 位)、COUNT8_CCBUF0@0x30(8 位)、COUNT16_CCBUF0@0x30(16 位)、COUNT8_CCBUF1@0x31(8 位)、COUNT16_CCBUF1@0x32(16 位)
 */
#define ZL_TC0 ((zl_tc0_t *)0x42002000u)
#define ZL_TC1 ((zl_tc0_t *)0x42002400u)
#define ZL_TC2 ((zl_tc0_t *)0x42002800u)
#define ZL_TC3 ((zl_tc0_t *)0x42002C00u)
typedef struct {
  volatile uint32_t CTRLA;
  volatile uint32_t RESERVED_4;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t FCTRLA;
  volatile uint32_t FCTRLB;
  volatile uint32_t WEXCTRL;
  volatile uint32_t DRVCTRL;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t EVCTRL;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  union {
    volatile uint32_t COUNT;
    volatile uint32_t COUNT_DITH4;
    volatile uint32_t COUNT_DITH5;
    volatile uint32_t COUNT_DITH6;
  };
  volatile uint32_t RESERVED_38;
  volatile uint32_t WAVE;
  union {
    volatile uint32_t PER;
    volatile uint32_t PER_DITH4;
    volatile uint32_t PER_DITH5;
    volatile uint32_t PER_DITH6;
  };
  union {
    volatile uint32_t CC0;
    volatile uint32_t CC0_DITH4;
    volatile uint32_t CC0_DITH5;
    volatile uint32_t CC0_DITH6;
  };
  union {
    volatile uint32_t CC1;
    volatile uint32_t CC1_DITH4;
    volatile uint32_t CC1_DITH5;
    volatile uint32_t CC1_DITH6;
  };
  union {
    volatile uint32_t CC2;
    volatile uint32_t CC2_DITH4;
    volatile uint32_t CC2_DITH5;
    volatile uint32_t CC2_DITH6;
  };
  union {
    volatile uint32_t CC3;
    volatile uint32_t CC3_DITH4;
    volatile uint32_t CC3_DITH5;
    volatile uint32_t CC3_DITH6;
  };
  volatile uint32_t RESERVED_54[6];
  union {
    volatile uint32_t PERBUF;
    volatile uint32_t PERBUF_DITH4;
    volatile uint32_t PERBUF_DITH5;
    volatile uint32_t PERBUF_DITH6;
  };
  union {
    volatile uint32_t CCBUF0;
    volatile uint32_t CCBUF0_DITH4;
    volatile uint32_t CCBUF0_DITH5;
    volatile uint32_t CCBUF0_DITH6;
  };
  union {
    volatile uint32_t CCBUF1;
    volatile uint32_t CCBUF1_DITH4;
    volatile uint32_t CCBUF1_DITH5;
    volatile uint32_t CCBUF1_DITH6;
  };
  union {
    volatile uint32_t CCBUF2;
    volatile uint32_t CCBUF2_DITH4;
    volatile uint32_t CCBUF2_DITH5;
    volatile uint32_t CCBUF2_DITH6;
  };
  union {
    volatile uint32_t CCBUF3;
    volatile uint32_t CCBUF3_DITH4;
    volatile uint32_t CCBUF3_DITH5;
    volatile uint32_t CCBUF3_DITH6;
  };
} zl_tcc0_t;

/* TCC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLBCLR@0x4(8 位)、CTRLBSET@0x5(8 位)、DBGCTRL@0x1E(8 位)、PATT@0x38(16 位)、PATTBUF@0x64(16 位)
 */
#define ZL_TCC0 ((zl_tcc0_t *)0x42001C00u)
typedef struct {
  volatile uint32_t RESERVED_0[8];
  volatile uint32_t DATA;
} zl_trng_t;

/* TRNG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、EVCTRL@0x4(8 位)、INTENCLR@0x8(8 位)、INTENSET@0x9(8 位)、INTFLAG@0xA(8 位)
 */
#define ZL_TRNG ((zl_trng_t *)0x42004400u)
typedef struct {
  volatile uint32_t RESERVED_0[9];
  volatile uint32_t DEVICE_DESCADD;
} zl_usb_t;

/* USB：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DEVICE_CTRLA@0x0(8 位)、DEVICE_SYNCBUSY@0x2(8 位)、DEVICE_QOSCTRL@0x3(8 位)、DEVICE_CTRLB@0x8(16 位)、DEVICE_DADD@0xA(8 位)、DEVICE_STATUS@0xC(8 位)、DEVICE_FSMSTATUS@0xD(8 位)、DEVICE_FNUM@0x10(16 位)、DEVICE_INTENCLR@0x14(16 位)、DEVICE_INTENSET@0x18(16 位)、DEVICE_INTFLAG@0x1C(16 位)、DEVICE_EPINTSMRY@0x20(16 位)、DEVICE_PADCAL@0x28(16 位)、DEVICE_EPCFG0@0x100(8 位)、DEVICE_EPSTATUSCLR0@0x104(8 位)、DEVICE_EPSTATUSSET0@0x105(8 位)、DEVICE_EPSTATUS0@0x106(8 位)、DEVICE_EPINTFLAG0@0x107(8 位)、DEVICE_EPINTENCLR0@0x108(8 位)、DEVICE_EPINTENSET0@0x109(8 位)、DEVICE_EPCFG1@0x120(8 位)、DEVICE_EPSTATUSCLR1@0x124(8 位)、DEVICE_EPSTATUSSET1@0x125(8 位)、DEVICE_EPSTATUS1@0x126(8 位)、DEVICE_EPINTFLAG1@0x127(8 位)、DEVICE_EPINTENCLR1@0x128(8 位)、DEVICE_EPINTENSET1@0x129(8 位)、DEVICE_EPCFG2@0x140(8 位)、DEVICE_EPSTATUSCLR2@0x144(8 位)、DEVICE_EPSTATUSSET2@0x145(8 位)、DEVICE_EPSTATUS2@0x146(8 位)、DEVICE_EPINTFLAG2@0x147(8 位)、DEVICE_EPINTENCLR2@0x148(8 位)、DEVICE_EPINTENSET2@0x149(8 位)、DEVICE_EPCFG3@0x160(8 位)、DEVICE_EPSTATUSCLR3@0x164(8 位)、DEVICE_EPSTATUSSET3@0x165(8 位)、DEVICE_EPSTATUS3@0x166(8 位)、DEVICE_EPINTFLAG3@0x167(8 位)、DEVICE_EPINTENCLR3@0x168(8 位)、DEVICE_EPINTENSET3@0x169(8 位)、DEVICE_EPCFG4@0x180(8 位)、DEVICE_EPSTATUSCLR4@0x184(8 位)、DEVICE_EPSTATUSSET4@0x185(8 位)、DEVICE_EPSTATUS4@0x186(8 位)、DEVICE_EPINTFLAG4@0x187(8 位)、DEVICE_EPINTENCLR4@0x188(8 位)、DEVICE_EPINTENSET4@0x189(8 位)、DEVICE_EPCFG5@0x1A0(8 位)、DEVICE_EPSTATUSCLR5@0x1A4(8 位)、DEVICE_EPSTATUSSET5@0x1A5(8 位)、DEVICE_EPSTATUS5@0x1A6(8 位)、DEVICE_EPINTFLAG5@0x1A7(8 位)、DEVICE_EPINTENCLR5@0x1A8(8 位)、DEVICE_EPINTENSET5@0x1A9(8 位)、DEVICE_EPCFG6@0x1C0(8 位)、DEVICE_EPSTATUSCLR6@0x1C4(8 位)、DEVICE_EPSTATUSSET6@0x1C5(8 位)、DEVICE_EPSTATUS6@0x1C6(8 位)、DEVICE_EPINTFLAG6@0x1C7(8 位)、DEVICE_EPINTENCLR6@0x1C8(8 位)、DEVICE_EPINTENSET6@0x1C9(8 位)、DEVICE_EPCFG7@0x1E0(8 位)、DEVICE_EPSTATUSCLR7@0x1E4(8 位)、DEVICE_EPSTATUSSET7@0x1E5(8 位)、DEVICE_EPSTATUS7@0x1E6(8 位)、DEVICE_EPINTFLAG7@0x1E7(8 位)、DEVICE_EPINTENCLR7@0x1E8(8 位)、DEVICE_EPINTENSET7@0x1E9(8 位)
 */
#define ZL_USB ((zl_usb_t *)0x41000000u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t SYNCBUSY;
} zl_wdt_t;

/* WDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CONFIG@0x1(8 位)、EWCTRL@0x2(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、CLEAR@0xC(8 位)
 */
#define ZL_WDT ((zl_wdt_t *)0x40002000u)

#endif /* ZL_CHIP_REGISTERS_H */
