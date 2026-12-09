/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：LPC15xx（CPU CM3，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[1024];
  volatile uint32_t W_0_;
  volatile uint32_t W_1_;
  volatile uint32_t W_2_;
  volatile uint32_t W_3_;
  volatile uint32_t W_4_;
  volatile uint32_t W_5_;
  volatile uint32_t W_6_;
  volatile uint32_t W_7_;
  volatile uint32_t W_8_;
  volatile uint32_t W_9_;
  volatile uint32_t W_10_;
  volatile uint32_t W_11_;
  volatile uint32_t W_12_;
  volatile uint32_t W_13_;
  volatile uint32_t W_14_;
  volatile uint32_t W_15_;
  volatile uint32_t W_16_;
  volatile uint32_t W_17_;
  volatile uint32_t W_18_;
  volatile uint32_t W_19_;
  volatile uint32_t W_20_;
  volatile uint32_t W_21_;
  volatile uint32_t W_22_;
  volatile uint32_t W_23_;
  volatile uint32_t W_24_;
  volatile uint32_t W_25_;
  volatile uint32_t W_26_;
  volatile uint32_t W_27_;
  volatile uint32_t W_28_;
  volatile uint32_t W_29_;
  volatile uint32_t W_30_;
  volatile uint32_t W_31_;
  volatile uint32_t W_32_;
  volatile uint32_t W_33_;
  volatile uint32_t W_34_;
  volatile uint32_t W_35_;
  volatile uint32_t W_36_;
  volatile uint32_t W_37_;
  volatile uint32_t W_38_;
  volatile uint32_t W_39_;
  volatile uint32_t W_40_;
  volatile uint32_t W_41_;
  volatile uint32_t W_42_;
  volatile uint32_t W_43_;
  volatile uint32_t W_44_;
  volatile uint32_t W_45_;
  volatile uint32_t W_46_;
  volatile uint32_t W_47_;
  volatile uint32_t W_48_;
  volatile uint32_t W_49_;
  volatile uint32_t W_50_;
  volatile uint32_t W_51_;
  volatile uint32_t W_52_;
  volatile uint32_t W_53_;
  volatile uint32_t W_54_;
  volatile uint32_t W_55_;
  volatile uint32_t W_56_;
  volatile uint32_t W_57_;
  volatile uint32_t W_58_;
  volatile uint32_t W_59_;
  volatile uint32_t W_60_;
  volatile uint32_t W_61_;
  volatile uint32_t W_62_;
  volatile uint32_t W_63_;
  volatile uint32_t W_64_;
  volatile uint32_t W_65_;
  volatile uint32_t W_66_;
  volatile uint32_t W_67_;
  volatile uint32_t W_68_;
  volatile uint32_t W_69_;
  volatile uint32_t W_70_;
  volatile uint32_t W_71_;
  volatile uint32_t W_72_;
  volatile uint32_t W_73_;
  volatile uint32_t W_74_;
  volatile uint32_t W_75_;
  volatile uint32_t RESERVED_1130[948];
  volatile uint32_t DIR_0_;
  volatile uint32_t DIR_1_;
  volatile uint32_t DIR_2_;
  volatile uint32_t RESERVED_200C[29];
  volatile uint32_t MASK_0_;
  volatile uint32_t MASK_1_;
  volatile uint32_t MASK_2_;
  volatile uint32_t RESERVED_208C[29];
  volatile uint32_t PIN_0_;
  volatile uint32_t PIN_1_;
  volatile uint32_t PIN_2_;
  volatile uint32_t RESERVED_210C[29];
  volatile uint32_t MPIN_0_;
  volatile uint32_t MPIN_1_;
  volatile uint32_t MPIN_2_;
  volatile uint32_t RESERVED_218C[29];
  volatile uint32_t SET_0_;
  volatile uint32_t SET_1_;
  volatile uint32_t SET_2_;
  volatile uint32_t RESERVED_220C[29];
  volatile uint32_t CLR_0_;
  volatile uint32_t CLR_1_;
  volatile uint32_t CLR_2_;
  volatile uint32_t RESERVED_228C[29];
  volatile uint32_t NOT_0_;
  volatile uint32_t NOT_1_;
  volatile uint32_t NOT_2_;
} zl_gpio_port_t;

/* GPIO_PORT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   B_0_@0x0(8 位)、B_1_@0x1(8 位)、B_2_@0x2(8 位)、B_3_@0x3(8 位)、B_4_@0x4(8 位)、B_5_@0x5(8 位)、B_6_@0x6(8 位)、B_7_@0x7(8 位)、B_8_@0x8(8 位)、B_9_@0x9(8 位)、B_10_@0xA(8 位)、B_11_@0xB(8 位)、B_12_@0xC(8 位)、B_13_@0xD(8 位)、B_14_@0xE(8 位)、B_15_@0xF(8 位)、B_16_@0x10(8 位)、B_17_@0x11(8 位)、B_18_@0x12(8 位)、B_19_@0x13(8 位)、B_20_@0x14(8 位)、B_21_@0x15(8 位)、B_22_@0x16(8 位)、B_23_@0x17(8 位)、B_24_@0x18(8 位)、B_25_@0x19(8 位)、B_26_@0x1A(8 位)、B_27_@0x1B(8 位)、B_28_@0x1C(8 位)、B_29_@0x1D(8 位)、B_30_@0x1E(8 位)、B_31_@0x1F(8 位)、B_32_@0x20(8 位)、B_33_@0x21(8 位)、B_34_@0x22(8 位)、B_35_@0x23(8 位)、B_36_@0x24(8 位)、B_37_@0x25(8 位)、B_38_@0x26(8 位)、B_39_@0x27(8 位)、B_40_@0x28(8 位)、B_41_@0x29(8 位)、B_42_@0x2A(8 位)、B_43_@0x2B(8 位)、B_44_@0x2C(8 位)、B_45_@0x2D(8 位)、B_46_@0x2E(8 位)、B_47_@0x2F(8 位)、B_48_@0x30(8 位)、B_49_@0x31(8 位)、B_50_@0x32(8 位)、B_51_@0x33(8 位)、B_52_@0x34(8 位)、B_53_@0x35(8 位)、B_54_@0x36(8 位)、B_55_@0x37(8 位)、B_56_@0x38(8 位)、B_57_@0x39(8 位)、B_58_@0x3A(8 位)、B_59_@0x3B(8 位)、B_60_@0x3C(8 位)、B_61_@0x3D(8 位)、B_62_@0x3E(8 位)、B_63_@0x3F(8 位)、B_64_@0x40(8 位)、B_65_@0x41(8 位)、B_66_@0x42(8 位)、B_67_@0x43(8 位)、B_68_@0x44(8 位)、B_69_@0x45(8 位)、B_70_@0x46(8 位)、B_71_@0x47(8 位)、B_72_@0x48(8 位)、B_73_@0x49(8 位)、B_74_@0x4A(8 位)、B_75_@0x4B(8 位)
 */
#define ZL_GPIO_PORT ((zl_gpio_port_t *)0x1C000000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t INTSTAT;
  volatile uint32_t SRAMBASE;
  volatile uint32_t RESERVED_C[5];
  volatile uint32_t ENABLESET0;
  volatile uint32_t RESERVED_24;
  volatile uint32_t ENABLECLR0;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t ACTIVE0;
  volatile uint32_t RESERVED_34;
  volatile uint32_t BUSY0;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t ERRINT0;
  volatile uint32_t RESERVED_44;
  volatile uint32_t INTENSET0;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t INTENCLR0;
  volatile uint32_t RESERVED_54;
  volatile uint32_t INTA0;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t INTB0;
  volatile uint32_t RESERVED_64;
  volatile uint32_t SETVALID0;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t SETTRIG0;
  volatile uint32_t RESERVED_74;
  volatile uint32_t ABORT0;
  volatile uint32_t RESERVED_7C[225];
  volatile uint32_t CFG0;
  volatile uint32_t CTLSTAT0;
  volatile uint32_t XFERCFG0;
  volatile uint32_t RESERVED_40C;
  volatile uint32_t CFG1;
  volatile uint32_t CTLSTAT1;
  volatile uint32_t XFERCFG1;
  volatile uint32_t RESERVED_41C;
  volatile uint32_t CFG2;
  volatile uint32_t CTLSTAT2;
  volatile uint32_t XFERCFG2;
  volatile uint32_t RESERVED_42C;
  volatile uint32_t CFG3;
  volatile uint32_t CTLSTAT3;
  volatile uint32_t XFERCFG3;
  volatile uint32_t RESERVED_43C;
  volatile uint32_t CFG4;
  volatile uint32_t CTLSTAT4;
  volatile uint32_t XFERCFG4;
  volatile uint32_t RESERVED_44C;
  volatile uint32_t CFG5;
  volatile uint32_t CTLSTAT5;
  volatile uint32_t XFERCFG5;
  volatile uint32_t RESERVED_45C;
  volatile uint32_t CFG6;
  volatile uint32_t CTLSTAT6;
  volatile uint32_t XFERCFG6;
  volatile uint32_t RESERVED_46C;
  volatile uint32_t CFG7;
  volatile uint32_t CTLSTAT7;
  volatile uint32_t XFERCFG7;
  volatile uint32_t RESERVED_47C;
  volatile uint32_t CFG8;
  volatile uint32_t CTLSTAT8;
  volatile uint32_t XFERCFG8;
  volatile uint32_t RESERVED_48C;
  volatile uint32_t CFG9;
  volatile uint32_t CTLSTAT9;
  volatile uint32_t XFERCFG9;
  volatile uint32_t RESERVED_49C;
  volatile uint32_t CFG10;
  volatile uint32_t CTLSTAT10;
  volatile uint32_t XFERCFG10;
  volatile uint32_t RESERVED_4AC;
  volatile uint32_t CFG11;
  volatile uint32_t CTLSTAT11;
  volatile uint32_t XFERCFG11;
  volatile uint32_t RESERVED_4BC;
  volatile uint32_t CFG12;
  volatile uint32_t CTLSTAT12;
  volatile uint32_t XFERCFG12;
  volatile uint32_t RESERVED_4CC;
  volatile uint32_t CFG13;
  volatile uint32_t CTLSTAT13;
  volatile uint32_t XFERCFG13;
  volatile uint32_t RESERVED_4DC;
  volatile uint32_t CFG14;
  volatile uint32_t CTLSTAT14;
  volatile uint32_t XFERCFG14;
  volatile uint32_t RESERVED_4EC;
  volatile uint32_t CFG15;
  volatile uint32_t CTLSTAT15;
  volatile uint32_t XFERCFG15;
  volatile uint32_t RESERVED_4FC;
  volatile uint32_t CFG16;
  volatile uint32_t CTLSTAT16;
  volatile uint32_t XFERCFG16;
  volatile uint32_t RESERVED_50C;
  volatile uint32_t CFG17;
  volatile uint32_t CTLSTAT17;
  volatile uint32_t XFERCFG17;
} zl_dma_t;

#define ZL_DMA ((zl_dma_t *)0x1C004000u)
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

#define ZL_USB ((zl_usb_t *)0x1C00C000u)
typedef struct {
  volatile uint32_t MODE;
  volatile uint32_t SEED;
  union {
    volatile uint32_t SUM;
    volatile uint32_t WR_DATA;
  };
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x1C010000u)
typedef struct {
  volatile uint32_t CONFIG;
  volatile uint32_t CTRL;
  volatile uint32_t LIMIT;
  volatile uint32_t HALT;
  volatile uint32_t STOP;
  volatile uint32_t START;
  volatile uint32_t DITHER;
  volatile uint32_t RESERVED_1C[9];
  volatile uint32_t COUNT;
  volatile uint32_t STATE;
  volatile uint32_t INPUT;
  volatile uint32_t REGMODE;
  volatile uint32_t OUTPUT;
  volatile uint32_t OUTPUTDIRCTRL;
  volatile uint32_t RES;
  volatile uint32_t DMAREQ0;
  volatile uint32_t DMAREQ1;
  volatile uint32_t RESERVED_64[35];
  volatile uint32_t EVEN;
  volatile uint32_t EVFLAG;
  volatile uint32_t CONEN;
  volatile uint32_t CONFLAG;
  union {
    volatile uint32_t MATCH0;
    volatile uint32_t CAP0;
  };
  union {
    volatile uint32_t MATCH1;
    volatile uint32_t CAP1;
  };
  union {
    volatile uint32_t MATCH2;
    volatile uint32_t CAP2;
  };
  union {
    volatile uint32_t MATCH3;
    volatile uint32_t CAP3;
  };
  union {
    volatile uint32_t MATCH4;
    volatile uint32_t CAP4;
  };
  union {
    volatile uint32_t MATCH5;
    volatile uint32_t CAP5;
  };
  union {
    volatile uint32_t MATCH6;
    volatile uint32_t CAP6;
  };
  union {
    volatile uint32_t MATCH7;
    volatile uint32_t CAP7;
  };
  union {
    volatile uint32_t MATCH8;
    volatile uint32_t CAP8;
  };
  union {
    volatile uint32_t MATCH9;
    volatile uint32_t CAP9;
  };
  union {
    volatile uint32_t MATCH10;
    volatile uint32_t CAP10;
  };
  union {
    volatile uint32_t MATCH11;
    volatile uint32_t CAP11;
  };
  union {
    volatile uint32_t MATCH12;
    volatile uint32_t CAP12;
  };
  union {
    volatile uint32_t MATCH13;
    volatile uint32_t CAP13;
  };
  union {
    volatile uint32_t MATCH14;
    volatile uint32_t CAP14;
  };
  union {
    volatile uint32_t MATCH15;
    volatile uint32_t CAP15;
  };
  volatile uint32_t FRACMAT0;
  volatile uint32_t FRACMAT1;
  volatile uint32_t FRACMAT2;
  volatile uint32_t FRACMAT3;
  volatile uint32_t FRACMAT4;
  volatile uint32_t FRACMAT5;
  volatile uint32_t RESERVED_158[42];
  union {
    volatile uint32_t MATCHREL0;
    volatile uint32_t CAPCTRL0;
  };
  union {
    volatile uint32_t MATCHREL1;
    volatile uint32_t CAPCTRL1;
  };
  union {
    volatile uint32_t MATCHREL2;
    volatile uint32_t CAPCTRL2;
  };
  union {
    volatile uint32_t MATCHREL3;
    volatile uint32_t CAPCTRL3;
  };
  union {
    volatile uint32_t MATCHREL4;
    volatile uint32_t CAPCTRL4;
  };
  union {
    volatile uint32_t MATCHREL5;
    volatile uint32_t CAPCTRL5;
  };
  union {
    volatile uint32_t MATCHREL6;
    volatile uint32_t CAPCTRL6;
  };
  union {
    volatile uint32_t MATCHREL7;
    volatile uint32_t CAPCTRL7;
  };
  union {
    volatile uint32_t MATCHREL8;
    volatile uint32_t CAPCTRL8;
  };
  union {
    volatile uint32_t MATCHREL9;
    volatile uint32_t CAPCTRL9;
  };
  union {
    volatile uint32_t MATCHREL10;
    volatile uint32_t CAPCTRL10;
  };
  union {
    volatile uint32_t MATCHREL11;
    volatile uint32_t CAPCTRL11;
  };
  union {
    volatile uint32_t MATCHREL12;
    volatile uint32_t CAPCTRL12;
  };
  union {
    volatile uint32_t MATCHREL13;
    volatile uint32_t CAPCTRL13;
  };
  union {
    volatile uint32_t MATCHREL14;
    volatile uint32_t CAPCTRL14;
  };
  union {
    volatile uint32_t MATCHREL15;
    volatile uint32_t CAPCTRL15;
  };
  volatile uint32_t FRACMATREL0;
  volatile uint32_t FRACMATREL1;
  volatile uint32_t FRACMATREL2;
  volatile uint32_t FRACMATREL3;
  volatile uint32_t FRACMATREL4;
  volatile uint32_t FRACMATREL5;
  volatile uint32_t RESERVED_258[42];
  volatile uint32_t EV0_STATE;
  volatile uint32_t EV0_CTRL;
  volatile uint32_t EV1_STATE;
  volatile uint32_t EV1_CTRL;
  volatile uint32_t EV2_STATE;
  volatile uint32_t EV2_CTRL;
  volatile uint32_t EV3_STATE;
  volatile uint32_t EV3_CTRL;
  volatile uint32_t EV4_STATE;
  volatile uint32_t EV4_CTRL;
  volatile uint32_t EV5_STATE;
  volatile uint32_t EV5_CTRL;
  volatile uint32_t EV6_STATE;
  volatile uint32_t EV6_CTRL;
  volatile uint32_t EV7_STATE;
  volatile uint32_t EV7_CTRL;
  volatile uint32_t EV8_STATE;
  volatile uint32_t EV8_CTRL;
  volatile uint32_t EV9_STATE;
  volatile uint32_t EV9_CTRL;
  volatile uint32_t EV10_STATE;
  volatile uint32_t EV10_CTRL;
  volatile uint32_t EV11_STATE;
  volatile uint32_t EV11_CTRL;
  volatile uint32_t EV12_STATE;
  volatile uint32_t EV12_CTRL;
  volatile uint32_t EV13_STATE;
  volatile uint32_t EV13_CTRL;
  volatile uint32_t EV14_STATE;
  volatile uint32_t EV14_CTRL;
  volatile uint32_t EV15_STATE;
  volatile uint32_t EV15_CTRL;
  volatile uint32_t RESERVED_380[96];
  volatile uint32_t OUT0_SET;
  volatile uint32_t OUT0_CLR;
  volatile uint32_t OUT1_SET;
  volatile uint32_t OUT1_CLR;
  volatile uint32_t OUT2_SET;
  volatile uint32_t OUT2_CLR;
  volatile uint32_t OUT3_SET;
  volatile uint32_t OUT3_CLR;
  volatile uint32_t OUT4_SET;
  volatile uint32_t OUT4_CLR;
  volatile uint32_t OUT5_SET;
  volatile uint32_t OUT5_CLR;
  volatile uint32_t OUT6_SET;
  volatile uint32_t OUT6_CLR;
  volatile uint32_t OUT7_SET;
  volatile uint32_t OUT7_CLR;
  volatile uint32_t OUT8_SET;
  volatile uint32_t OUT8_CLR;
  volatile uint32_t OUT9_SET;
  volatile uint32_t OUT9_CLR;
} zl_sct0_t;

#define ZL_SCT0 ((zl_sct0_t *)0x1C018000u)
#define ZL_SCT1 ((zl_sct0_t *)0x1C01C000u)
typedef struct {
  volatile uint32_t CONFIG;
  volatile uint32_t CTRL;
  volatile uint32_t LIMIT;
  volatile uint32_t HALT;
  volatile uint32_t STOP;
  volatile uint32_t START;
  volatile uint32_t RESERVED_18[10];
  volatile uint32_t COUNT;
  volatile uint32_t STATE;
  volatile uint32_t INPUT;
  volatile uint32_t REGMODE;
  volatile uint32_t OUTPUT;
  volatile uint32_t OUTPUTDIRCTRL;
  volatile uint32_t RES;
  volatile uint32_t DMAREQ0;
  volatile uint32_t DMAREQ1;
  volatile uint32_t RESERVED_64[35];
  volatile uint32_t EVEN;
  volatile uint32_t EVFLAG;
  volatile uint32_t CONEN;
  volatile uint32_t CONFLAG;
  union {
    volatile uint32_t MATCH0;
    volatile uint32_t CAP0;
  };
  union {
    volatile uint32_t MATCH1;
    volatile uint32_t CAP1;
  };
  union {
    volatile uint32_t MATCH2;
    volatile uint32_t CAP2;
  };
  union {
    volatile uint32_t MATCH3;
    volatile uint32_t CAP3;
  };
  union {
    volatile uint32_t MATCH4;
    volatile uint32_t CAP4;
  };
  union {
    volatile uint32_t MATCH5;
    volatile uint32_t CAP5;
  };
  union {
    volatile uint32_t MATCH6;
    volatile uint32_t CAP6;
  };
  union {
    volatile uint32_t MATCH7;
    volatile uint32_t CAP7;
  };
  volatile uint32_t RESERVED_120[56];
  union {
    volatile uint32_t MATCHREL0;
    volatile uint32_t CAPCTRL0;
  };
  union {
    volatile uint32_t MATCHREL1;
    volatile uint32_t CAPCTRL1;
  };
  union {
    volatile uint32_t MATCHREL2;
    volatile uint32_t CAPCTRL2;
  };
  union {
    volatile uint32_t MATCHREL3;
    volatile uint32_t CAPCTRL3;
  };
  union {
    volatile uint32_t MATCHREL4;
    volatile uint32_t CAPCTRL4;
  };
  union {
    volatile uint32_t MATCHREL5;
    volatile uint32_t CAPCTRL5;
  };
  union {
    volatile uint32_t MATCHREL6;
    volatile uint32_t CAPCTRL6;
  };
  union {
    volatile uint32_t MATCHREL7;
    volatile uint32_t CAPCTRL7;
  };
  volatile uint32_t RESERVED_220[56];
  volatile uint32_t EV0_STATE;
  volatile uint32_t EV0_CTRL;
  volatile uint32_t EV1_STATE;
  volatile uint32_t EV1_CTRL;
  volatile uint32_t EV2_STATE;
  volatile uint32_t EV2_CTRL;
  volatile uint32_t EV3_STATE;
  volatile uint32_t EV3_CTRL;
  volatile uint32_t EV4_STATE;
  volatile uint32_t EV4_CTRL;
  volatile uint32_t EV5_STATE;
  volatile uint32_t EV5_CTRL;
  volatile uint32_t EV6_STATE;
  volatile uint32_t EV6_CTRL;
  volatile uint32_t EV7_STATE;
  volatile uint32_t EV7_CTRL;
  volatile uint32_t EV8_STATE;
  volatile uint32_t EV8_CTRL;
  volatile uint32_t EV9_STATE;
  volatile uint32_t EV9_CTRL;
  volatile uint32_t RESERVED_350[108];
  volatile uint32_t OUT0_SET;
  volatile uint32_t OUT0_CLR;
  volatile uint32_t OUT1_SET;
  volatile uint32_t OUT1_CLR;
  volatile uint32_t OUT2_SET;
  volatile uint32_t OUT2_CLR;
  volatile uint32_t OUT3_SET;
  volatile uint32_t OUT3_CLR;
  volatile uint32_t OUT4_SET;
  volatile uint32_t OUT4_CLR;
  volatile uint32_t OUT5_SET;
  volatile uint32_t OUT5_CLR;
} zl_sct2_t;

#define ZL_SCT2 ((zl_sct2_t *)0x1C020000u)
#define ZL_SCT3 ((zl_sct2_t *)0x1C024000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t INSEL;
  volatile uint32_t SEQA_CTRL;
  volatile uint32_t SEQB_CTRL;
  volatile uint32_t SEQA_GDAT;
  volatile uint32_t SEQB_GDAT;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t DAT_0_;
  volatile uint32_t DAT_1_;
  volatile uint32_t DAT_2_;
  volatile uint32_t DAT_3_;
  volatile uint32_t DAT_4_;
  volatile uint32_t DAT_5_;
  volatile uint32_t DAT_6_;
  volatile uint32_t DAT_7_;
  volatile uint32_t DAT_8_;
  volatile uint32_t DAT_9_;
  volatile uint32_t DAT_10_;
  volatile uint32_t DAT_11_;
  volatile uint32_t THR0_LOW;
  volatile uint32_t THR1_LOW;
  volatile uint32_t THR0_HIGH;
  volatile uint32_t THR1_HIGH;
  volatile uint32_t CHAN_THRSEL;
  volatile uint32_t INTEN;
  volatile uint32_t FLAGS;
  volatile uint32_t TRM;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x40000000u)
typedef struct {
  volatile uint32_t VAL;
  volatile uint32_t CTRL;
  volatile uint32_t CNTVAL;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40004000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CMP0;
  volatile uint32_t CMPFILTR0;
  volatile uint32_t CMP1;
  volatile uint32_t CMPFILTR1;
  volatile uint32_t CMP2;
  volatile uint32_t CMPFILTR2;
  volatile uint32_t CMP3;
  volatile uint32_t CMPFILTR3;
} zl_acmp_t;

#define ZL_ACMP ((zl_acmp_t *)0x40008000u)
typedef struct {
  volatile uint32_t SCT0_INMUX_0_;
  volatile uint32_t SCT0_INMUX_1_;
  volatile uint32_t SCT0_INMUX_2_;
  volatile uint32_t SCT0_INMUX_3_;
  volatile uint32_t SCT0_INMUX_4_;
  volatile uint32_t SCT0_INMUX_5_;
  volatile uint32_t SCT0_INMUX_6_;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t SCT1_INMUX_0_;
  volatile uint32_t SCT1_INMUX_1_;
  volatile uint32_t SCT1_INMUX_2_;
  volatile uint32_t SCT1_INMUX_3_;
  volatile uint32_t SCT1_INMUX_4_;
  volatile uint32_t SCT1_INMUX_5_;
  volatile uint32_t SCT1_INMUX_6_;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t SCT2_INMUX_0_;
  volatile uint32_t SCT2_INMUX_1_;
  volatile uint32_t SCT2_INMUX_2_;
  volatile uint32_t RESERVED_4C[5];
  volatile uint32_t SCT3_INMUX_0_;
  volatile uint32_t SCT3_INMUX_1_;
  volatile uint32_t SCT3_INMUX_2_;
  volatile uint32_t RESERVED_6C[21];
  volatile uint32_t PINTSEL_0_;
  volatile uint32_t PINTSEL_1_;
  volatile uint32_t PINTSEL_2_;
  volatile uint32_t PINTSEL_3_;
  volatile uint32_t PINTSEL_4_;
  volatile uint32_t PINTSEL_5_;
  volatile uint32_t PINTSEL_6_;
  volatile uint32_t PINTSEL_7_;
  volatile uint32_t DMA_ITRIG_INMUX_0_;
  volatile uint32_t DMA_ITRIG_INMUX_1_;
  volatile uint32_t DMA_ITRIG_INMUX_2_;
  volatile uint32_t DMA_ITRIG_INMUX_3_;
  volatile uint32_t DMA_ITRIG_INMUX_4_;
  volatile uint32_t DMA_ITRIG_INMUX_5_;
  volatile uint32_t DMA_ITRIG_INMUX_6_;
  volatile uint32_t DMA_ITRIG_INMUX_7_;
  volatile uint32_t DMA_ITRIG_INMUX_8_;
  volatile uint32_t DMA_ITRIG_INMUX_9_;
  volatile uint32_t DMA_ITRIG_INMUX_10_;
  volatile uint32_t DMA_ITRIG_INMUX_11_;
  volatile uint32_t DMA_ITRIG_INMUX_12_;
  volatile uint32_t DMA_ITRIG_INMUX_13_;
  volatile uint32_t DMA_ITRIG_INMUX_14_;
  volatile uint32_t DMA_ITRIG_INMUX_15_;
  volatile uint32_t DMA_ITRIG_INMUX_16_;
  volatile uint32_t DMA_ITRIG_INMUX_17_;
  volatile uint32_t RESERVED_128[6];
  volatile uint32_t DMA_INMUX_INMUX_0_;
  volatile uint32_t DMA_INMUX_INMUX_1_;
  volatile uint32_t DMA_INMUX_INMUX_2_;
  volatile uint32_t DMA_INMUX_INMUX_3_;
  volatile uint32_t RESERVED_150[4];
  volatile uint32_t FREQMEAS_REF;
  volatile uint32_t FREQMEAS_TARGET;
} zl_inmux_t;

#define ZL_INMUX ((zl_inmux_t *)0x40014000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t MATCH;
  volatile uint32_t COUNT;
  volatile uint32_t WAKE;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40028000u)
typedef struct {
  volatile uint32_t MOD;
  volatile uint32_t TC;
  volatile uint32_t FEED;
  volatile uint32_t TV;
  volatile uint32_t RESERVED_10;
  volatile uint32_t WARNINT;
  volatile uint32_t WINDOW;
} zl_wwdt_t;

#define ZL_WWDT ((zl_wwdt_t *)0x4002C000u)
typedef struct {
  volatile uint32_t PINASSIGN0;
  volatile uint32_t PINASSIGN1;
  volatile uint32_t PINASSIGN2;
  volatile uint32_t PINASSIGN3;
  volatile uint32_t PINASSIGN4;
  volatile uint32_t PINASSIGN5;
  volatile uint32_t PINASSIGN6;
  volatile uint32_t PINASSIGN7;
  volatile uint32_t PINASSIGN8;
  volatile uint32_t PINASSIGN9;
  volatile uint32_t PINASSIGN10;
  volatile uint32_t PINASSIGN11;
  volatile uint32_t PINASSIGN12;
  volatile uint32_t PINASSIGN13;
  volatile uint32_t PINASSIGN14;
  volatile uint32_t PINASSIGN15;
  volatile uint32_t RESERVED_40[96];
  volatile uint32_t PINENABLE0;
  volatile uint32_t PINENABLE1;
} zl_swm_t;

#define ZL_SWM ((zl_swm_t *)0x40038000u)
typedef struct {
  volatile uint32_t PCON;
  volatile uint32_t GPREG0;
  volatile uint32_t GPREG1;
  volatile uint32_t GPREG2;
  volatile uint32_t GPREG3;
  volatile uint32_t DPDCTRL;
} zl_pmu_t;

#define ZL_PMU ((zl_pmu_t *)0x4003C000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t CTL;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RXDAT;
  volatile uint32_t RXDATSTAT;
  volatile uint32_t TXDAT;
  volatile uint32_t BRG;
  volatile uint32_t INTSTAT;
  volatile uint32_t OSR;
  volatile uint32_t ADDR;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40040000u)
#define ZL_USART1 ((zl_usart0_t *)0x40044000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t DLY;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t RXDAT;
  volatile uint32_t TXDATCTL;
  volatile uint32_t TXDAT;
  volatile uint32_t TXCTL;
  volatile uint32_t DIV;
  volatile uint32_t INTSTAT;
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x40048000u)
#define ZL_SPI1 ((zl_spi0_t *)0x4004C000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t STAT;
  volatile uint32_t INTENSET;
  volatile uint32_t INTENCLR;
  volatile uint32_t TIMEOUT;
  volatile uint32_t CLKDIV;
  volatile uint32_t INTSTAT;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t MSTCTL;
  volatile uint32_t MSTTIME;
  volatile uint32_t MSTDAT;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t SLVCTL;
  volatile uint32_t SLVDAT;
  volatile uint32_t SLVADR0;
  volatile uint32_t SLVADR1;
  volatile uint32_t SLVADR2;
  volatile uint32_t SLVADR3;
  volatile uint32_t SLVQUAL0;
  volatile uint32_t RESERVED_5C[9];
  volatile uint32_t MONRXDAT;
} zl_i2c0_t;

#define ZL_I2C0 ((zl_i2c0_t *)0x40050000u)
typedef struct {
  volatile uint32_t CON;
  volatile uint32_t STAT;
  volatile uint32_t CONF;
  volatile uint32_t POS;
  volatile uint32_t MAXPOS;
  volatile uint32_t CMPOS0;
  volatile uint32_t CMPOS1;
  volatile uint32_t CMPOS2;
  volatile uint32_t INXCNT;
  volatile uint32_t INXCMP0;
  volatile uint32_t LOAD;
  volatile uint32_t TIME;
  volatile uint32_t VEL;
  volatile uint32_t CAP;
  volatile uint32_t VELCOMP;
  volatile uint32_t FILTERPHA;
  volatile uint32_t FILTERPHB;
  volatile uint32_t FILTERINX;
  volatile uint32_t WINDOW;
  volatile uint32_t INXCMP1;
  volatile uint32_t INXCMP2;
  volatile uint32_t RESERVED_54[993];
  volatile uint32_t IEC;
  volatile uint32_t IES;
  volatile uint32_t INTSTAT;
  volatile uint32_t IE;
  volatile uint32_t CLR;
  volatile uint32_t SET;
} zl_qei_t;

#define ZL_QEI ((zl_qei_t *)0x40058000u)
typedef struct {
  volatile uint32_t SYSMEMREMAP;
  volatile uint32_t RESERVED_4[4];
  volatile uint32_t SYSTCKCAL;
  volatile uint32_t RESERVED_18;
  volatile uint32_t NMISRC;
  volatile uint32_t RESERVED_20[8];
  volatile uint32_t SYSRSTSTAT;
  volatile uint32_t PRESETCTRL0;
  volatile uint32_t PRESETCTRL1;
  volatile uint32_t PIOPORCAP0;
  volatile uint32_t PIOPORCAP1;
  volatile uint32_t PIOPORCAP2;
  volatile uint32_t RESERVED_58[10];
  volatile uint32_t MAINCLKSELA;
  volatile uint32_t MAINCLKSELB;
  volatile uint32_t USBCLKSEL;
  volatile uint32_t ADCASYNCCLKSEL;
  volatile uint32_t RESERVED_90;
  volatile uint32_t CLKOUTSELA;
  volatile uint32_t CLKOUTSELB;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t SYSPLLCLKSEL;
  volatile uint32_t USBPLLCLKSEL;
  volatile uint32_t SCTPLLCLKSEL;
  volatile uint32_t RESERVED_AC[5];
  volatile uint32_t SYSAHBCLKDIV;
  volatile uint32_t SYSAHBCLKCTRL0;
  volatile uint32_t SYSAHBCLKCTRL1;
  volatile uint32_t SYSTICKCLKDIV;
  volatile uint32_t UARTCLKDIV;
  volatile uint32_t IOCONCLKDIV;
  volatile uint32_t TRACECLKDIV;
  volatile uint32_t RESERVED_DC[4];
  volatile uint32_t USBCLKDIV;
  volatile uint32_t ADCASYNCCLKDIV;
  volatile uint32_t RESERVED_F4;
  volatile uint32_t CLKOUTDIV;
  volatile uint32_t RESERVED_FC[11];
  volatile uint32_t FRGCTRL;
  volatile uint32_t USBCLKCTRL;
  volatile uint32_t USBCLKST;
  volatile uint32_t RESERVED_134[19];
  volatile uint32_t BODCTRL;
  volatile uint32_t RESERVED_184;
  volatile uint32_t SYSOSCCTRL;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t RTCOSCCTRL;
  volatile uint32_t RESERVED_194;
  volatile uint32_t SYSPLLCTRL;
  volatile uint32_t SYSPLLSTAT;
  volatile uint32_t USBPLLCTRL;
  volatile uint32_t USBPLLSTAT;
  volatile uint32_t SCTPLLCTRL;
  volatile uint32_t SCTPLLSTAT;
  volatile uint32_t RESERVED_1B0[21];
  volatile uint32_t PDAWAKECFG;
  volatile uint32_t PDRUNCFG;
  volatile uint32_t RESERVED_20C[3];
  volatile uint32_t STARTERP0;
  volatile uint32_t STARTERP1;
} zl_syscon_t;

#define ZL_SYSCON ((zl_syscon_t *)0x40074000u)
#define ZL_ADC1 ((zl_adc0_t *)0x40080000u)
typedef struct {
  volatile uint32_t INTVAL0;
  volatile uint32_t TIMER0;
  volatile uint32_t CTRL0;
  volatile uint32_t STAT0;
  volatile uint32_t INTVAL1;
  volatile uint32_t TIMER1;
  volatile uint32_t CTRL1;
  volatile uint32_t STAT1;
  volatile uint32_t INTVAL2;
  volatile uint32_t TIMER2;
  volatile uint32_t CTRL2;
  volatile uint32_t STAT2;
  volatile uint32_t INTVAL3;
  volatile uint32_t TIMER3;
  volatile uint32_t CTRL3;
  volatile uint32_t STAT3;
  volatile uint32_t RESERVED_40[45];
  volatile uint32_t IDLE_CH;
  volatile uint32_t IRQ_FLAG;
} zl_mrt_t;

#define ZL_MRT ((zl_mrt_t *)0x400A0000u)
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
  volatile uint32_t PMCTRL;
  volatile uint32_t PMSRC;
  volatile uint32_t PMCFG;
} zl_pint_t;

#define ZL_PINT ((zl_pint_t *)0x400A4000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t PORT_POL_0_;
  volatile uint32_t PORT_POL_1_;
  volatile uint32_t PORT_POL_2_;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t PORT_ENA_0_;
  volatile uint32_t PORT_ENA_1_;
  volatile uint32_t PORT_ENA_2_;
} zl_gint0_t;

#define ZL_GINT0 ((zl_gint0_t *)0x400A8000u)
#define ZL_GINT1 ((zl_gint0_t *)0x400AC000u)
typedef struct {
  volatile uint32_t COMPVAL;
  volatile uint32_t MASK;
  volatile uint32_t CTRL;
  volatile uint32_t COUNTER;
  volatile uint32_t COMPVAL_H;
  volatile uint32_t MASK_H;
  volatile uint32_t RESERVED_18;
  volatile uint32_t COUNTER_H;
} zl_rit_t;

#define ZL_RIT ((zl_rit_t *)0x400B4000u)
typedef struct {
  volatile uint32_t SAMPLE_CTRL;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t ABORT_ENABLE0;
  volatile uint32_t ABORT_SOURCE0;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t ABORT_ENABLE1;
  volatile uint32_t ABORT_SOURCE1;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t ABORT_ENABLE2;
  volatile uint32_t ABORT_SOURCE2;
  volatile uint32_t RESERVED_68[6];
  volatile uint32_t ABORT_ENABLE3;
  volatile uint32_t ABORT_SOURCE3;
} zl_sctipu_t;

#define ZL_SCTIPU ((zl_sctipu_t *)0x400B8000u)
typedef struct {
  volatile uint32_t RESERVED_0[8];
  volatile uint32_t FMSSTART;
  volatile uint32_t FMSSTOP;
  volatile uint32_t RESERVED_28;
  volatile uint32_t FMSW0;
} zl_flashctrl_t;

#define ZL_FLASHCTRL ((zl_flashctrl_t *)0x400BC000u)
#define ZL_USART2 ((zl_usart0_t *)0x400C0000u)
typedef struct {
  volatile uint32_t CNTL;
  volatile uint32_t STAT;
  volatile uint32_t EC;
  volatile uint32_t BT;
  volatile uint32_t INT;
  volatile uint32_t TEST;
  volatile uint32_t BRPE;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t IF1_CMDREQ;
  union {
    volatile uint32_t IF1_CMDMSK_W;
    volatile uint32_t IF1_CMDMSK_R;
  };
  volatile uint32_t IF1_MSK1;
  volatile uint32_t IF1_MSK2;
  volatile uint32_t IF1_ARB1;
  volatile uint32_t IF1_ARB2;
  volatile uint32_t IF1_MCTRL;
  volatile uint32_t IF1_DA1;
  volatile uint32_t IF1_DA2;
  volatile uint32_t IF1_DB1;
  volatile uint32_t IF1_DB2;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t IF2_CMDREQ;
  union {
    volatile uint32_t IF2_CMDMSK_W;
    volatile uint32_t IF2_CMDMSK_R;
  };
  volatile uint32_t IF2_MSK1;
  volatile uint32_t IF2_MSK2;
  volatile uint32_t IF2_ARB1;
  volatile uint32_t IF2_ARB2;
  volatile uint32_t IF2_MCTRL;
  volatile uint32_t IF2_DA1;
  volatile uint32_t IF2_DA2;
  volatile uint32_t IF2_DB1;
  volatile uint32_t IF2_DB2;
  volatile uint32_t RESERVED_AC[21];
  volatile uint32_t TXREQ1;
  volatile uint32_t TXREQ2;
  volatile uint32_t RESERVED_108[6];
  volatile uint32_t ND1;
  volatile uint32_t ND2;
  volatile uint32_t RESERVED_128[6];
  volatile uint32_t IR1;
  volatile uint32_t IR2;
  volatile uint32_t RESERVED_148[6];
  volatile uint32_t MSGV1;
  volatile uint32_t MSGV2;
  volatile uint32_t RESERVED_168[6];
  volatile uint32_t CLKDIV;
} zl_c_can0_t;

#define ZL_C_CAN0 ((zl_c_can0_t *)0x400F0000u)
typedef struct {
  volatile uint32_t PIO0_0;
  volatile uint32_t PIO0_1;
  volatile uint32_t PIO0_2;
  volatile uint32_t PIO0_3;
  volatile uint32_t PIO0_4;
  volatile uint32_t PIO0_5;
  volatile uint32_t PIO0_6;
  volatile uint32_t PIO0_7;
  volatile uint32_t PIO0_8;
  volatile uint32_t PIO0_9;
  volatile uint32_t PIO0_10;
  volatile uint32_t PIO0_11;
  volatile uint32_t PIO0_12;
  volatile uint32_t PIO0_13;
  volatile uint32_t PIO0_14;
  volatile uint32_t PIO0_15;
  volatile uint32_t PIO0_16;
  volatile uint32_t PIO0_17;
  volatile uint32_t PIO0_18;
  volatile uint32_t PIO0_19;
  volatile uint32_t PIO0_20;
  volatile uint32_t PIO0_21;
  volatile uint32_t PIO0_22;
  volatile uint32_t PIO0_23;
  volatile uint32_t PIO0_24;
  volatile uint32_t PIO0_25;
  volatile uint32_t PIO0_26;
  volatile uint32_t PIO0_27;
  volatile uint32_t PIO0_28;
  volatile uint32_t PIO0_29;
  volatile uint32_t PIO0_30;
  volatile uint32_t PIO0_31;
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
  volatile uint32_t PIO1_30;
  volatile uint32_t PIO1_31;
  volatile uint32_t PIO2_0;
  volatile uint32_t PIO2_1;
  volatile uint32_t PIO2_2;
  volatile uint32_t PIO2_3;
  volatile uint32_t PIO2_4;
  volatile uint32_t PIO2_5;
  volatile uint32_t PIO2_6;
  volatile uint32_t PIO2_7;
  volatile uint32_t PIO2_8;
  volatile uint32_t PIO2_9;
  volatile uint32_t PIO2_10;
  volatile uint32_t PIO2_11;
  volatile uint32_t PIO2_12;
  volatile uint32_t PIO2_13;
} zl_iocon_t;

#define ZL_IOCON ((zl_iocon_t *)0x400F8000u)

#endif /* ZL_CHIP_REGISTERS_H */
