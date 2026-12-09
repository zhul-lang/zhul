/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：ATSAML11E16A（CPU CM23，优先级位宽 2） */
/* 生成器警告（非致命；这些内容在生成物里是**缺**的，不许当成没发生）：
   - 簇 <无 name> 缺少 <addressOffset>，已跳过（不猜偏移）
*/
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t COMPCTRL_0_;
  volatile uint32_t COMPCTRL_1_;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t SYNCBUSY;
} zl_ac_t;

/* AC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、EVCTRL@0x2(16 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STATUSA@0x7(8 位)、STATUSB@0x8(8 位)、DBGCTRL@0x9(8 位)、WINCTRL@0xA(8 位)、SCALER_0_@0xC(8 位)、SCALER_1_@0xD(8 位)
 */
#define ZL_AC ((zl_ac_t *)0x40003400u)
typedef struct {
  volatile uint32_t RESERVED_0[10];
  volatile uint32_t SEQCTRL;
} zl_adc_t;

/* ADC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、REFCTRL@0x2(8 位)、EVCTRL@0x3(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、SEQSTATUS@0x7(8 位)、INPUTCTRL@0x8(16 位)、CTRLC@0xA(16 位)、AVGCTRL@0xC(8 位)、SAMPCTRL@0xD(8 位)、WINLT@0xE(16 位)、WINUT@0x10(16 位)、GAINCORR@0x12(16 位)、OFFSETCORR@0x14(16 位)、SWTRIG@0x18(8 位)、DBGCTRL@0x1C(8 位)、SYNCBUSY@0x20(16 位)、RESULT@0x24(16 位)、CALIB@0x2C(16 位)
 */
#define ZL_ADC ((zl_adc_t *)0x42001C00u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t LUTCTRL_0_;
  volatile uint32_t LUTCTRL_1_;
} zl_ccl_t;

/* CCL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SEQCTRL_0_@0x4(8 位)
 */
#define ZL_CCL ((zl_ccl_t *)0x42002C00u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t SYNCBUSY;
} zl_dac_t;

/* DAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、EVCTRL@0x2(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STATUS@0x7(8 位)、DATA@0x8(16 位)、DATABUF@0xC(16 位)、DBGCTRL@0x14(8 位)
 */
#define ZL_DAC ((zl_dac_t *)0x42002000u)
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
#define ZL_DMAC ((zl_dmac_t *)0x41006000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t ADDR;
  volatile uint32_t LENGTH;
  volatile uint32_t DATA;
  volatile uint32_t DCC_0_;
  volatile uint32_t DCC_1_;
  volatile uint32_t DID;
  volatile uint32_t CFG;
  volatile uint32_t BCC_0_;
  volatile uint32_t BCC_1_;
  volatile uint32_t RESERVED_28[50];
  volatile uint32_t DCFG_0_;
  volatile uint32_t DCFG_1_;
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
   CTRL@0x0(8 位)、STATUSA@0x1(8 位)、STATUSB@0x2(8 位)、STATUSC@0x3(8 位)
 */
#define ZL_DSU ((zl_dsu_t *)0x41002000u)
#define ZL_DSU_EXT ((zl_dsu_t *)0x41002100u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SYNCBUSY;
  volatile uint32_t EVCTRL;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t ASYNCH;
  volatile uint32_t CONFIG_0_;
  volatile uint32_t RESERVED_20[4];
  volatile uint32_t DEBOUNCEN;
  volatile uint32_t DPRESCALER;
  volatile uint32_t PINSTATE;
  volatile uint32_t NSCHK;
  volatile uint32_t NONSEC;
} zl_eic_t;

/* EIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、NMICTRL@0x1(8 位)、NMIFLAG@0x2(8 位)
 */
#define ZL_EIC ((zl_eic_t *)0x40002800u)
#define ZL_EIC_SEC ((zl_eic_t *)0x40002A00u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SWEVT;
  volatile uint32_t RESERVED_8[3];
  volatile uint32_t INTSTATUS;
  volatile uint32_t BUSYCH;
  volatile uint32_t READYUSR;
  volatile uint32_t CHANNEL_0_CHANNEL;
  volatile uint32_t RESERVED_24;
  volatile uint32_t CHANNEL_1_CHANNEL;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t CHANNEL_2_CHANNEL;
  volatile uint32_t RESERVED_34;
  volatile uint32_t CHANNEL_3_CHANNEL;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t CHANNEL_4_CHANNEL;
  volatile uint32_t RESERVED_44;
  volatile uint32_t CHANNEL_5_CHANNEL;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t CHANNEL_6_CHANNEL;
  volatile uint32_t RESERVED_54;
  volatile uint32_t CHANNEL_7_CHANNEL;
  volatile uint32_t RESERVED_5C[95];
  volatile uint32_t NONSECCHAN;
  volatile uint32_t NSCHKCHAN;
  volatile uint32_t NONSECUSER_0_;
  volatile uint32_t RESERVED_1E4[3];
  volatile uint32_t NSCHKUSER_0_;
} zl_evsys_t;

/* EVSYS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、PRICTRL@0x8(8 位)、INTPEND@0x10(16 位)、CHANNEL_0_CHINTENCLR@0x24(8 位)、CHANNEL_0_CHINTENSET@0x25(8 位)、CHANNEL_0_CHINTFLAG@0x26(8 位)、CHANNEL_0_CHSTATUS@0x27(8 位)、CHANNEL_1_CHINTENCLR@0x2C(8 位)、CHANNEL_1_CHINTENSET@0x2D(8 位)、CHANNEL_1_CHINTFLAG@0x2E(8 位)、CHANNEL_1_CHSTATUS@0x2F(8 位)、CHANNEL_2_CHINTENCLR@0x34(8 位)、CHANNEL_2_CHINTENSET@0x35(8 位)、CHANNEL_2_CHINTFLAG@0x36(8 位)、CHANNEL_2_CHSTATUS@0x37(8 位)、CHANNEL_3_CHINTENCLR@0x3C(8 位)、CHANNEL_3_CHINTENSET@0x3D(8 位)、CHANNEL_3_CHINTFLAG@0x3E(8 位)、CHANNEL_3_CHSTATUS@0x3F(8 位)、CHANNEL_4_CHINTENCLR@0x44(8 位)、CHANNEL_4_CHINTENSET@0x45(8 位)、CHANNEL_4_CHINTFLAG@0x46(8 位)、CHANNEL_4_CHSTATUS@0x47(8 位)、CHANNEL_5_CHINTENCLR@0x4C(8 位)、CHANNEL_5_CHINTENSET@0x4D(8 位)、CHANNEL_5_CHINTFLAG@0x4E(8 位)、CHANNEL_5_CHSTATUS@0x4F(8 位)、CHANNEL_6_CHINTENCLR@0x54(8 位)、CHANNEL_6_CHINTENSET@0x55(8 位)、CHANNEL_6_CHINTFLAG@0x56(8 位)、CHANNEL_6_CHSTATUS@0x57(8 位)、CHANNEL_7_CHINTENCLR@0x5C(8 位)、CHANNEL_7_CHINTENSET@0x5D(8 位)、CHANNEL_7_CHINTFLAG@0x5E(8 位)、CHANNEL_7_CHSTATUS@0x5F(8 位)、USER_0_@0x120(8 位)、USER_1_@0x121(8 位)、USER_2_@0x122(8 位)、USER_3_@0x123(8 位)、USER_4_@0x124(8 位)、USER_5_@0x125(8 位)、USER_6_@0x126(8 位)、USER_7_@0x127(8 位)、USER_8_@0x128(8 位)、USER_9_@0x129(8 位)、USER_10_@0x12A(8 位)、USER_11_@0x12B(8 位)、USER_12_@0x12C(8 位)、USER_13_@0x12D(8 位)、USER_14_@0x12E(8 位)、USER_15_@0x12F(8 位)、USER_16_@0x130(8 位)、USER_17_@0x131(8 位)、USER_18_@0x132(8 位)、USER_19_@0x133(8 位)、USER_20_@0x134(8 位)、USER_21_@0x135(8 位)、USER_22_@0x136(8 位)、INTENCLR@0x1D4(8 位)、INTENSET@0x1D5(8 位)、INTFLAG@0x1D6(8 位)
 */
#define ZL_EVSYS ((zl_evsys_t *)0x42000000u)
#define ZL_EVSYS_SEC ((zl_evsys_t *)0x42000200u)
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
  volatile uint32_t GENCTRL_0_;
  volatile uint32_t GENCTRL_1_;
  volatile uint32_t GENCTRL_2_;
  volatile uint32_t GENCTRL_3_;
  volatile uint32_t GENCTRL_4_;
  volatile uint32_t RESERVED_34[19];
  volatile uint32_t PCHCTRL_0_;
  volatile uint32_t PCHCTRL_1_;
  volatile uint32_t PCHCTRL_2_;
  volatile uint32_t PCHCTRL_3_;
  volatile uint32_t PCHCTRL_4_;
  volatile uint32_t PCHCTRL_5_;
  volatile uint32_t PCHCTRL_6_;
  volatile uint32_t PCHCTRL_7_;
  volatile uint32_t PCHCTRL_8_;
  volatile uint32_t PCHCTRL_9_;
  volatile uint32_t PCHCTRL_10_;
  volatile uint32_t PCHCTRL_11_;
  volatile uint32_t PCHCTRL_12_;
  volatile uint32_t PCHCTRL_13_;
  volatile uint32_t PCHCTRL_14_;
  volatile uint32_t PCHCTRL_15_;
  volatile uint32_t PCHCTRL_16_;
  volatile uint32_t PCHCTRL_17_;
  volatile uint32_t PCHCTRL_18_;
  volatile uint32_t PCHCTRL_19_;
  volatile uint32_t PCHCTRL_20_;
} zl_gclk_t;

/* GCLK：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)
 */
#define ZL_GCLK ((zl_gclk_t *)0x40001C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SCFGB;
  volatile uint32_t SCFGA;
} zl_idau_t;

/* IDAU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SECCTRL@0x1(8 位)、SCFGR@0xC(8 位)
 */
#define ZL_IDAU ((zl_idau_t *)0x41000000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t AHBMASK;
  volatile uint32_t APBAMASK;
  volatile uint32_t APBBMASK;
  volatile uint32_t APBCMASK;
} zl_mclk_t;

/* MCLK：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、INTENCLR@0x1(8 位)、INTENSET@0x2(8 位)、INTFLAG@0x3(8 位)、CPUDIV@0x4(8 位)
 */
#define ZL_MCLK ((zl_mclk_t *)0x40000800u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CTRLB;
  volatile uint32_t RESERVED_8[5];
  volatile uint32_t ADDR;
  volatile uint32_t RESERVED_20;
  volatile uint32_t PARAM;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t DSCC;
  volatile uint32_t SECCTRL;
  volatile uint32_t SCFGB;
  volatile uint32_t SCFGAD;
  volatile uint32_t NONSEC;
  volatile uint32_t NSCHK;
} zl_nvmctrl_t;

/* NVMCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(16 位)、CTRLC@0x8(8 位)、EVCTRL@0xA(8 位)、INTENCLR@0xC(8 位)、INTENSET@0x10(8 位)、INTFLAG@0x14(8 位)、STATUS@0x18(16 位)、SULCK@0x20(16 位)、NSULCK@0x22(16 位)
 */
#define ZL_NVMCTRL ((zl_nvmctrl_t *)0x41004000u)
#define ZL_NVMCTRL_SEC ((zl_nvmctrl_t *)0x41005000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t OPAMPCTRL_0_;
  volatile uint32_t OPAMPCTRL_1_;
  volatile uint32_t OPAMPCTRL_2_;
} zl_opamp_t;

/* OPAMP：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、STATUS@0x2(8 位)、RESCTRL@0x10(8 位)
 */
#define ZL_OPAMP ((zl_opamp_t *)0x42003000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t DFLLULPDLY;
  volatile uint32_t DFLLULPRATIO;
  volatile uint32_t DFLLULPSYNCBUSY;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t DPLLRATIO;
  volatile uint32_t DPLLCTRLB;
} zl_oscctrl_t;

/* OSCCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   EVCTRL@0x0(8 位)、XOSCCTRL@0x14(16 位)、CFDPRESC@0x16(8 位)、OSC16MCTRL@0x18(8 位)、DFLLULPCTRL@0x1C(16 位)、DFLLULPDITHER@0x1E(8 位)、DFLLULPRREQ@0x1F(8 位)、DPLLCTRLA@0x2C(8 位)、DPLLPRESC@0x38(8 位)、DPLLSYNCBUSY@0x3C(8 位)、DPLLSTATUS@0x40(8 位)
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
   RTCCTRL@0x10(8 位)、XOSC32K@0x14(16 位)、CFDCTRL@0x16(8 位)、EVCTRL@0x17(8 位)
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
  volatile uint32_t RESERVED_40[5];
  volatile uint32_t NONSECA;
  volatile uint32_t NONSECB;
  volatile uint32_t NONSECC;
  volatile uint32_t RESERVED_60[5];
  volatile uint32_t SECLOCKA;
  volatile uint32_t SECLOCKB;
  volatile uint32_t SECLOCKC;
} zl_pac_t;

/* PAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   EVCTRL@0x4(8 位)、INTENCLR@0x8(8 位)、INTENSET@0x9(8 位)
 */
#define ZL_PAC ((zl_pac_t *)0x40000000u)
#define ZL_PAC_SEC ((zl_pac_t *)0x40000200u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pm_t;

/* PM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SLEEPCFG@0x1(8 位)、PLCFG@0x2(8 位)、PWCFG@0x3(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STDBYCFG@0x8(16 位)
 */
#define ZL_PM ((zl_pm_t *)0x40000400u)
typedef struct {
  volatile uint32_t GROUP_0_DIR;
  volatile uint32_t GROUP_0_DIRCLR;
  volatile uint32_t GROUP_0_DIRSET;
  volatile uint32_t GROUP_0_DIRTGL;
  volatile uint32_t GROUP_0_OUT;
  volatile uint32_t GROUP_0_OUTCLR;
  volatile uint32_t GROUP_0_OUTSET;
  volatile uint32_t GROUP_0_OUTTGL;
  volatile uint32_t GROUP_0_IN;
  volatile uint32_t GROUP_0_CTRL;
  volatile uint32_t GROUP_0_WRCONFIG;
  volatile uint32_t GROUP_0_EVCTRL;
  volatile uint32_t RESERVED_30[12];
  volatile uint32_t GROUP_0_INTENCLR;
  volatile uint32_t GROUP_0_INTENSET;
  volatile uint32_t GROUP_0_INTFLAG;
  volatile uint32_t GROUP_0_NONSEC;
  volatile uint32_t GROUP_0_NSCHK;
} zl_port_t;

/* PORT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   GROUP_0_PMUX_0_@0x30(8 位)、GROUP_0_PMUX_1_@0x31(8 位)、GROUP_0_PMUX_2_@0x32(8 位)、GROUP_0_PMUX_3_@0x33(8 位)、GROUP_0_PMUX_4_@0x34(8 位)、GROUP_0_PMUX_5_@0x35(8 位)、GROUP_0_PMUX_6_@0x36(8 位)、GROUP_0_PMUX_7_@0x37(8 位)、GROUP_0_PMUX_8_@0x38(8 位)、GROUP_0_PMUX_9_@0x39(8 位)、GROUP_0_PMUX_10_@0x3A(8 位)、GROUP_0_PMUX_11_@0x3B(8 位)、GROUP_0_PMUX_12_@0x3C(8 位)、GROUP_0_PMUX_13_@0x3D(8 位)、GROUP_0_PMUX_14_@0x3E(8 位)、GROUP_0_PMUX_15_@0x3F(8 位)、GROUP_0_PINCFG_0_@0x40(8 位)、GROUP_0_PINCFG_1_@0x41(8 位)、GROUP_0_PINCFG_2_@0x42(8 位)、GROUP_0_PINCFG_3_@0x43(8 位)、GROUP_0_PINCFG_4_@0x44(8 位)、GROUP_0_PINCFG_5_@0x45(8 位)、GROUP_0_PINCFG_6_@0x46(8 位)、GROUP_0_PINCFG_7_@0x47(8 位)、GROUP_0_PINCFG_8_@0x48(8 位)、GROUP_0_PINCFG_9_@0x49(8 位)、GROUP_0_PINCFG_10_@0x4A(8 位)、GROUP_0_PINCFG_11_@0x4B(8 位)、GROUP_0_PINCFG_12_@0x4C(8 位)、GROUP_0_PINCFG_13_@0x4D(8 位)、GROUP_0_PINCFG_14_@0x4E(8 位)、GROUP_0_PINCFG_15_@0x4F(8 位)、GROUP_0_PINCFG_16_@0x50(8 位)、GROUP_0_PINCFG_17_@0x51(8 位)、GROUP_0_PINCFG_18_@0x52(8 位)、GROUP_0_PINCFG_19_@0x53(8 位)、GROUP_0_PINCFG_20_@0x54(8 位)、GROUP_0_PINCFG_21_@0x55(8 位)、GROUP_0_PINCFG_22_@0x56(8 位)、GROUP_0_PINCFG_23_@0x57(8 位)、GROUP_0_PINCFG_24_@0x58(8 位)、GROUP_0_PINCFG_25_@0x59(8 位)、GROUP_0_PINCFG_26_@0x5A(8 位)、GROUP_0_PINCFG_27_@0x5B(8 位)、GROUP_0_PINCFG_28_@0x5C(8 位)、GROUP_0_PINCFG_29_@0x5D(8 位)、GROUP_0_PINCFG_30_@0x5E(8 位)、GROUP_0_PINCFG_31_@0x5F(8 位)
 */
#define ZL_PORT ((zl_port_t *)0x40003000u)
#define ZL_PORT_SEC ((zl_port_t *)0x40003200u)
#define ZL_PORT_IOBUS ((zl_port_t *)0x60000000u)
#define ZL_PORT_IOBUS_SEC ((zl_port_t *)0x60000200u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rstc_t;

/* RSTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   RCAUSE@0x0(8 位)
 */
#define ZL_RSTC ((zl_rstc_t *)0x40000C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
  union {
    volatile uint32_t MODE0_EVCTRL;
    volatile uint32_t MODE1_EVCTRL;
  };
  volatile uint32_t RESERVED_8[2];
  union {
    volatile uint32_t MODE0_SYNCBUSY;
    volatile uint32_t MODE1_SYNCBUSY;
  };
  volatile uint32_t RESERVED_14;
  volatile uint32_t MODE0_COUNT;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t MODE0_COMP_0_;
  volatile uint32_t RESERVED_24[7];
  union {
    volatile uint32_t MODE0_GP_0_;
    volatile uint32_t MODE1_GP_0_;
  };
  union {
    volatile uint32_t MODE0_GP_1_;
    volatile uint32_t MODE1_GP_1_;
  };
  volatile uint32_t RESERVED_48[6];
  union {
    volatile uint32_t MODE0_TAMPCTRL;
    volatile uint32_t MODE1_TAMPCTRL;
  };
  union {
    volatile uint32_t MODE0_TIMESTAMP;
    volatile uint32_t MODE1_TIMESTAMP;
  };
  union {
    volatile uint32_t MODE0_TAMPID;
    volatile uint32_t MODE1_TAMPID;
  };
  union {
    volatile uint32_t MODE0_TAMPCTRLB;
    volatile uint32_t MODE1_TAMPCTRLB;
  };
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MODE0_CTRLA@0x0(16 位)、MODE1_CTRLA@0x0(16 位)、MODE0_CTRLB@0x2(16 位)、MODE1_CTRLB@0x2(16 位)、MODE0_INTENCLR@0x8(16 位)、MODE1_INTENCLR@0x8(16 位)、MODE0_INTENSET@0xA(16 位)、MODE1_INTENSET@0xA(16 位)、MODE0_INTFLAG@0xC(16 位)、MODE1_INTFLAG@0xC(16 位)、MODE0_DBGCTRL@0xE(8 位)、MODE1_DBGCTRL@0xE(8 位)、MODE0_FREQCORR@0x14(8 位)、MODE1_FREQCORR@0x14(8 位)、MODE1_COUNT@0x18(16 位)、MODE1_PER@0x1C(16 位)、MODE1_COMP_0_@0x20(16 位)、MODE1_COMP_1_@0x22(16 位)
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
typedef struct {
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  volatile uint32_t BOD33;
  volatile uint32_t BOD12;
  volatile uint32_t VREG;
  volatile uint32_t VREF;
  volatile uint32_t RESERVED_20[3];
  volatile uint32_t EVCTRL;
  volatile uint32_t VREGSUSP;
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
  volatile uint32_t COUNT32_PER;
  volatile uint32_t COUNT32_CC_0_;
  volatile uint32_t COUNT32_CC_1_;
  volatile uint32_t RESERVED_24[2];
  volatile uint32_t COUNT32_PERBUF;
  volatile uint32_t COUNT32_CCBUF_0_;
  volatile uint32_t COUNT32_CCBUF_1_;
} zl_tc0_t;

/* TC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   COUNT8_CTRLBCLR@0x4(8 位)、COUNT16_CTRLBCLR@0x4(8 位)、COUNT32_CTRLBCLR@0x4(8 位)、COUNT8_CTRLBSET@0x5(8 位)、COUNT16_CTRLBSET@0x5(8 位)、COUNT32_CTRLBSET@0x5(8 位)、COUNT8_EVCTRL@0x6(16 位)、COUNT16_EVCTRL@0x6(16 位)、COUNT32_EVCTRL@0x6(16 位)、COUNT8_INTENCLR@0x8(8 位)、COUNT16_INTENCLR@0x8(8 位)、COUNT32_INTENCLR@0x8(8 位)、COUNT8_INTENSET@0x9(8 位)、COUNT16_INTENSET@0x9(8 位)、COUNT32_INTENSET@0x9(8 位)、COUNT8_INTFLAG@0xA(8 位)、COUNT16_INTFLAG@0xA(8 位)、COUNT32_INTFLAG@0xA(8 位)、COUNT8_STATUS@0xB(8 位)、COUNT16_STATUS@0xB(8 位)、COUNT32_STATUS@0xB(8 位)、COUNT8_WAVE@0xC(8 位)、COUNT16_WAVE@0xC(8 位)、COUNT32_WAVE@0xC(8 位)、COUNT8_DRVCTRL@0xD(8 位)、COUNT16_DRVCTRL@0xD(8 位)、COUNT32_DRVCTRL@0xD(8 位)、COUNT8_DBGCTRL@0xF(8 位)、COUNT16_DBGCTRL@0xF(8 位)、COUNT32_DBGCTRL@0xF(8 位)、COUNT8_COUNT@0x14(8 位)、COUNT16_COUNT@0x14(16 位)、COUNT16_PER@0x1A(16 位)、COUNT8_PER@0x1B(8 位)、COUNT8_CC_0_@0x1C(8 位)、COUNT16_CC_0_@0x1C(16 位)、COUNT8_CC_1_@0x1D(8 位)、COUNT16_CC_1_@0x1E(16 位)、COUNT16_PERBUF@0x2E(16 位)、COUNT8_PERBUF@0x2F(8 位)、COUNT8_CCBUF_0_@0x30(8 位)、COUNT16_CCBUF_0_@0x30(16 位)、COUNT8_CCBUF_1_@0x31(8 位)、COUNT16_CCBUF_1_@0x32(16 位)
 */
#define ZL_TC0 ((zl_tc0_t *)0x42001000u)
#define ZL_TC1 ((zl_tc0_t *)0x42001400u)
#define ZL_TC2 ((zl_tc0_t *)0x42001800u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t SYNCBUSY;
  volatile uint32_t DSCC;
  volatile uint32_t RESERVED_10[60];
  volatile uint32_t RAM_0_;
  volatile uint32_t RAM_1_;
  volatile uint32_t RAM_2_;
  volatile uint32_t RAM_3_;
  volatile uint32_t RAM_4_;
  volatile uint32_t RAM_5_;
  volatile uint32_t RAM_6_;
  volatile uint32_t RAM_7_;
  volatile uint32_t RAM_8_;
  volatile uint32_t RAM_9_;
  volatile uint32_t RAM_10_;
  volatile uint32_t RAM_11_;
  volatile uint32_t RAM_12_;
  volatile uint32_t RAM_13_;
  volatile uint32_t RAM_14_;
  volatile uint32_t RAM_15_;
  volatile uint32_t RAM_16_;
  volatile uint32_t RAM_17_;
  volatile uint32_t RAM_18_;
  volatile uint32_t RAM_19_;
  volatile uint32_t RAM_20_;
  volatile uint32_t RAM_21_;
  volatile uint32_t RAM_22_;
  volatile uint32_t RAM_23_;
  volatile uint32_t RAM_24_;
  volatile uint32_t RAM_25_;
  volatile uint32_t RAM_26_;
  volatile uint32_t RAM_27_;
  volatile uint32_t RAM_28_;
  volatile uint32_t RAM_29_;
  volatile uint32_t RAM_30_;
  volatile uint32_t RAM_31_;
  volatile uint32_t RAM_32_;
  volatile uint32_t RAM_33_;
  volatile uint32_t RAM_34_;
  volatile uint32_t RAM_35_;
  volatile uint32_t RAM_36_;
  volatile uint32_t RAM_37_;
  volatile uint32_t RAM_38_;
  volatile uint32_t RAM_39_;
  volatile uint32_t RAM_40_;
  volatile uint32_t RAM_41_;
  volatile uint32_t RAM_42_;
  volatile uint32_t RAM_43_;
  volatile uint32_t RAM_44_;
  volatile uint32_t RAM_45_;
  volatile uint32_t RAM_46_;
  volatile uint32_t RAM_47_;
  volatile uint32_t RAM_48_;
  volatile uint32_t RAM_49_;
  volatile uint32_t RAM_50_;
  volatile uint32_t RAM_51_;
  volatile uint32_t RAM_52_;
  volatile uint32_t RAM_53_;
  volatile uint32_t RAM_54_;
  volatile uint32_t RAM_55_;
  volatile uint32_t RAM_56_;
  volatile uint32_t RAM_57_;
  volatile uint32_t RAM_58_;
  volatile uint32_t RAM_59_;
  volatile uint32_t RAM_60_;
  volatile uint32_t RAM_61_;
  volatile uint32_t RAM_62_;
  volatile uint32_t RAM_63_;
} zl_tram_t;

/* TRAM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STATUS@0x7(8 位)、PERMW@0x10(8 位)、PERMR@0x11(8 位)
 */
#define ZL_TRAM ((zl_tram_t *)0x42003400u)
typedef struct {
  volatile uint32_t RESERVED_0[8];
  volatile uint32_t DATA;
} zl_trng_t;

/* TRNG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、EVCTRL@0x4(8 位)、INTENCLR@0x8(8 位)、INTENSET@0x9(8 位)、INTFLAG@0xA(8 位)
 */
#define ZL_TRNG ((zl_trng_t *)0x42002800u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t SYNCBUSY;
} zl_wdt_t;

/* WDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CONFIG@0x1(8 位)、EWCTRL@0x2(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、CLEAR@0xC(8 位)
 */
#define ZL_WDT ((zl_wdt_t *)0x40002000u)
typedef struct {
  volatile uint32_t DHCSR;
  volatile uint32_t DCRSR;
  volatile uint32_t RESERVED_8;
  volatile uint32_t DEMCR;
  volatile uint32_t RESERVED_10;
  volatile uint32_t DAUTHCTRL;
  volatile uint32_t DSCSR;
} zl_coredebug_t;

#define ZL_CoreDebug ((zl_coredebug_t *)0xE000EDF0u)
#define ZL_CoreDebug_NS ((zl_coredebug_t *)0xE002EDF0u)
typedef struct {
  volatile uint32_t DLAR;
  volatile uint32_t DLSR;
  volatile uint32_t DAUTHSTATUS;
  volatile uint32_t DDEVARCH;
  volatile uint32_t RESERVED_10[3];
  volatile uint32_t DDEVTYPE;
  volatile uint32_t DPIDR4;
  volatile uint32_t DPIDR5;
  volatile uint32_t DPIDR6;
  volatile uint32_t DPIDR7;
  volatile uint32_t DPIDR0;
  volatile uint32_t DPIDR1;
  volatile uint32_t DPIDR2;
  volatile uint32_t DPIDR3;
  volatile uint32_t DCIDR0;
  volatile uint32_t DCIDR1;
  volatile uint32_t DCIDR2;
  volatile uint32_t DCIDR3;
} zl_dib_t;

#define ZL_DIB ((zl_dib_t *)0xE000EFB0u)
#define ZL_DIB_NS ((zl_dib_t *)0xE002EFB0u)
typedef struct {
  volatile uint32_t DWT_CTRL;
  volatile uint32_t RESERVED_4[6];
  volatile uint32_t DWT_PCSR;
  volatile uint32_t COMPARATOR_0_DWT_COMP;
  volatile uint32_t RESERVED_24;
  volatile uint32_t COMPARATOR_0_DWT_FUNCTION;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t COMPARATOR_1_DWT_COMP;
  volatile uint32_t RESERVED_34;
  volatile uint32_t COMPARATOR_1_DWT_FUNCTION;
  volatile uint32_t RESERVED_3C[989];
  volatile uint32_t DWT_LAR;
  volatile uint32_t DWT_LSR;
  volatile uint32_t RESERVED_FB8;
  volatile uint32_t DWT_DEVARCH;
  volatile uint32_t RESERVED_FC0[3];
  volatile uint32_t DWT_DEVTYPE;
  volatile uint32_t DWT_PIDR4;
  volatile uint32_t DWT_PIDR5;
  volatile uint32_t DWT_PIDR6;
  volatile uint32_t DWT_PIDR7;
  volatile uint32_t DWT_PIDR0;
  volatile uint32_t DWT_PIDR1;
  volatile uint32_t DWT_PIDR2;
  volatile uint32_t DWT_PIDR3;
  volatile uint32_t DWT_CIDR0;
  volatile uint32_t DWT_CIDR1;
  volatile uint32_t DWT_CIDR2;
  volatile uint32_t DWT_CIDR3;
} zl_dwt_t;

#define ZL_DWT ((zl_dwt_t *)0xE0001000u)
typedef struct {
  volatile uint32_t FP_CTRL;
  volatile uint32_t FP_REMAP;
  union {
    volatile uint32_t FP_COMP_0_;
    volatile uint32_t FP_COMP_BREAKPOINT_MODE_0_;
  };
  union {
    volatile uint32_t FP_COMP_1_;
    volatile uint32_t FP_COMP_BREAKPOINT_MODE_1_;
  };
  union {
    volatile uint32_t FP_COMP_2_;
    volatile uint32_t FP_COMP_BREAKPOINT_MODE_2_;
  };
  union {
    volatile uint32_t FP_COMP_3_;
    volatile uint32_t FP_COMP_BREAKPOINT_MODE_3_;
  };
  volatile uint32_t RESERVED_18[998];
  volatile uint32_t FP_LAR;
  volatile uint32_t FP_LSR;
  volatile uint32_t RESERVED_FB8;
  volatile uint32_t FP_DEVARCH;
  volatile uint32_t RESERVED_FC0[3];
  volatile uint32_t FP_DEVTYPE;
  volatile uint32_t FP_PIDR4;
  volatile uint32_t FP_PIDR5;
  volatile uint32_t FP_PIDR6;
  volatile uint32_t FP_PIDR7;
  volatile uint32_t FP_PIDR0;
  volatile uint32_t FP_PIDR1;
  volatile uint32_t FP_PIDR2;
  volatile uint32_t FP_PIDR3;
  volatile uint32_t FP_CIDR0;
  volatile uint32_t FP_CIDR1;
  volatile uint32_t FP_CIDR2;
  volatile uint32_t FP_CIDR3;
} zl_fpb_t;

#define ZL_FPB ((zl_fpb_t *)0xE0002000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t ICTR;
  volatile uint32_t ACTLR;
} zl_icb_t;

#define ZL_ICB ((zl_icb_t *)0xE000E000u)
#define ZL_ICB_NS ((zl_icb_t *)0xE002E000u)
typedef struct {
  volatile uint32_t MPU_TYPE;
  volatile uint32_t MPU_CTRL;
  volatile uint32_t MPU_RNR;
  volatile uint32_t MPU_RBAR;
  volatile uint32_t MPU_RLAR;
  volatile uint32_t RESERVED_14[7];
  volatile uint32_t MPU_MAIR0;
  volatile uint32_t MPU_MAIR1;
} zl_mpu_t;

#define ZL_MPU ((zl_mpu_t *)0xE000ED90u)
#define ZL_MPU_NS ((zl_mpu_t *)0xE002ED90u)
typedef struct {
  volatile uint32_t NVIC_ISER_0_;
  volatile uint32_t NVIC_ISER_1_;
  volatile uint32_t RESERVED_8[30];
  volatile uint32_t NVIC_ICER_0_;
  volatile uint32_t NVIC_ICER_1_;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t NVIC_ISPR_0_;
  volatile uint32_t NVIC_ISPR_1_;
  volatile uint32_t RESERVED_108[30];
  volatile uint32_t NVIC_ICPR_0_;
  volatile uint32_t NVIC_ICPR_1_;
  volatile uint32_t RESERVED_188[30];
  volatile uint32_t NVIC_IABR_0_;
  volatile uint32_t NVIC_IABR_1_;
  volatile uint32_t RESERVED_208[30];
  volatile uint32_t NVIC_ITNS_0_;
  volatile uint32_t NVIC_ITNS_1_;
  volatile uint32_t RESERVED_288[30];
  volatile uint32_t NVIC_IPR_0_;
  volatile uint32_t NVIC_IPR_1_;
  volatile uint32_t NVIC_IPR_2_;
  volatile uint32_t NVIC_IPR_3_;
  volatile uint32_t NVIC_IPR_4_;
  volatile uint32_t NVIC_IPR_5_;
  volatile uint32_t NVIC_IPR_6_;
  volatile uint32_t NVIC_IPR_7_;
  volatile uint32_t NVIC_IPR_8_;
  volatile uint32_t NVIC_IPR_9_;
  volatile uint32_t NVIC_IPR_10_;
  volatile uint32_t NVIC_IPR_11_;
} zl_nvic_t;

#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
#define ZL_NVIC_NS ((zl_nvic_t *)0xE002E100u)
typedef struct {
  volatile uint32_t CPUID;
  volatile uint32_t ICSR;
  volatile uint32_t VTOR;
  volatile uint32_t AIRCR;
  volatile uint32_t SCR;
  volatile uint32_t CCR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
  volatile uint32_t SHCSR;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t DFSR;
  volatile uint32_t RESERVED_34[2];
  volatile uint32_t AFSR;
  volatile uint32_t RESERVED_40[14];
  volatile uint32_t CLIDR;
  volatile uint32_t CTR;
  volatile uint32_t CCSIDR;
  volatile uint32_t CSSELR;
} zl_scb_t;

#define ZL_SCB ((zl_scb_t *)0xE000ED00u)
#define ZL_SCB_NS ((zl_scb_t *)0xE002ED00u)
typedef struct {
  volatile uint32_t SYST_CSR;
  volatile uint32_t SYST_RVR;
  volatile uint32_t SYST_CVR;
  volatile uint32_t SYST_CALIB;
} zl_systick_t;

#define ZL_SysTick ((zl_systick_t *)0xE000E010u)
#define ZL_SysTick_NS ((zl_systick_t *)0xE002E010u)

#endif /* ZL_CHIP_REGISTERS_H */
