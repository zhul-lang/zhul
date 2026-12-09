/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：ATSAME54P20A（CPU CM4，优先级位宽 3） */
/* 生成器警告（非致命；这些内容在生成物里是**缺**的，不许当成没发生）：
   - 簇 <无 name> 缺少 <addressOffset>，已跳过（不猜偏移）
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
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、EVCTRL@0x2(16 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STATUSA@0x7(8 位)、STATUSB@0x8(8 位)、DBGCTRL@0x9(8 位)、WINCTRL@0xA(8 位)、SCALER_0_@0xC(8 位)、SCALER_1_@0xD(8 位)、CALIB@0x24(16 位)
 */
#define ZL_AC ((zl_ac_t *)0x42002000u)
typedef struct {
  volatile uint32_t RESERVED_0[12];
  volatile uint32_t SYNCBUSY;
  volatile uint32_t DSEQDATA;
  volatile uint32_t DSEQCTRL;
  volatile uint32_t DSEQSTAT;
} zl_adc0_t;

/* ADC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(16 位)、EVCTRL@0x2(8 位)、DBGCTRL@0x3(8 位)、INPUTCTRL@0x4(16 位)、CTRLB@0x6(16 位)、REFCTRL@0x8(8 位)、AVGCTRL@0xA(8 位)、SAMPCTRL@0xB(8 位)、WINLT@0xC(16 位)、WINUT@0xE(16 位)、GAINCORR@0x10(16 位)、OFFSETCORR@0x12(16 位)、SWTRIG@0x14(8 位)、INTENCLR@0x2C(8 位)、INTENSET@0x2D(8 位)、INTFLAG@0x2E(8 位)、STATUS@0x2F(8 位)、RESULT@0x40(16 位)、RESS@0x44(16 位)、CALIB@0x48(16 位)
 */
#define ZL_ADC0 ((zl_adc0_t *)0x43001C00u)
#define ZL_ADC1 ((zl_adc0_t *)0x43002000u)
typedef struct {
  volatile uint32_t CTRLA;
  volatile uint32_t RESERVED_4[2];
  volatile uint32_t KEYWORD_0_;
  volatile uint32_t KEYWORD_1_;
  volatile uint32_t KEYWORD_2_;
  volatile uint32_t KEYWORD_3_;
  volatile uint32_t KEYWORD_4_;
  volatile uint32_t KEYWORD_5_;
  volatile uint32_t KEYWORD_6_;
  volatile uint32_t KEYWORD_7_;
  volatile uint32_t RESERVED_2C[3];
  volatile uint32_t INDATA;
  volatile uint32_t INTVECTV_0_;
  volatile uint32_t INTVECTV_1_;
  volatile uint32_t INTVECTV_2_;
  volatile uint32_t INTVECTV_3_;
  volatile uint32_t RESERVED_4C[4];
  volatile uint32_t HASHKEY_0_;
  volatile uint32_t HASHKEY_1_;
  volatile uint32_t HASHKEY_2_;
  volatile uint32_t HASHKEY_3_;
  volatile uint32_t GHASH_0_;
  volatile uint32_t GHASH_1_;
  volatile uint32_t GHASH_2_;
  volatile uint32_t GHASH_3_;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t CIPLEN;
  volatile uint32_t RANDSEED;
} zl_aes_t;

/* AES：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLB@0x4(8 位)、INTENCLR@0x5(8 位)、INTENSET@0x6(8 位)、INTFLAG@0x7(8 位)、DATABUFPTR@0x8(8 位)、DBGCTRL@0x9(8 位)
 */
#define ZL_AES ((zl_aes_t *)0x42002400u)
typedef struct {
  volatile uint32_t CREL;
  volatile uint32_t ENDN;
  volatile uint32_t MRCFG;
  volatile uint32_t DBTP;
  volatile uint32_t TEST;
  volatile uint32_t RWD;
  volatile uint32_t CCCR;
  volatile uint32_t NBTP;
  volatile uint32_t TSCC;
  volatile uint32_t TSCV;
  volatile uint32_t TOCC;
  volatile uint32_t TOCV;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t ECR;
  volatile uint32_t PSR;
  volatile uint32_t TDCR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t IR;
  volatile uint32_t IE;
  volatile uint32_t ILS;
  volatile uint32_t ILE;
  volatile uint32_t RESERVED_60[8];
  volatile uint32_t GFC;
  volatile uint32_t SIDFC;
  volatile uint32_t XIDFC;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t XIDAM;
  volatile uint32_t HPMS;
  volatile uint32_t NDAT1;
  volatile uint32_t NDAT2;
  volatile uint32_t RXF0C;
  volatile uint32_t RXF0S;
  volatile uint32_t RXF0A;
  volatile uint32_t RXBC;
  volatile uint32_t RXF1C;
  volatile uint32_t RXF1S;
  volatile uint32_t RXF1A;
  volatile uint32_t RXESC;
  volatile uint32_t TXBC;
  volatile uint32_t TXFQS;
  volatile uint32_t TXESC;
  volatile uint32_t TXBRP;
  volatile uint32_t TXBAR;
  volatile uint32_t TXBCR;
  volatile uint32_t TXBTO;
  volatile uint32_t TXBCF;
  volatile uint32_t TXBTIE;
  volatile uint32_t TXBCIE;
  volatile uint32_t RESERVED_E8[2];
  volatile uint32_t TXEFC;
  volatile uint32_t TXEFS;
  volatile uint32_t TXEFA;
} zl_can0_t;

#define ZL_CAN0 ((zl_can0_t *)0x42000000u)
#define ZL_CAN1 ((zl_can0_t *)0x42000400u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t LUTCTRL_0_;
  volatile uint32_t LUTCTRL_1_;
  volatile uint32_t LUTCTRL_2_;
  volatile uint32_t LUTCTRL_3_;
} zl_ccl_t;

/* CCL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SEQCTRL_0_@0x4(8 位)、SEQCTRL_1_@0x5(8 位)
 */
#define ZL_CCL ((zl_ccl_t *)0x42003800u)
typedef struct {
  volatile uint32_t TYPE;
  volatile uint32_t CFG;
  volatile uint32_t CTRL;
  volatile uint32_t SR;
  volatile uint32_t LCKWAY;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t MAINT0;
  volatile uint32_t MAINT1;
  volatile uint32_t MCFG;
  volatile uint32_t MEN;
  volatile uint32_t MCTRL;
  volatile uint32_t MSR;
} zl_cmcc_t;

#define ZL_CMCC ((zl_cmcc_t *)0x41006000u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t SYNCBUSY;
} zl_dac_t;

/* DAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、CTRLB@0x1(8 位)、EVCTRL@0x2(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STATUS@0x7(8 位)、DACCTRL_0_@0xC(16 位)、DACCTRL_1_@0xE(16 位)、DATA_0_@0x10(16 位)、DATA_1_@0x12(16 位)、DATABUF_0_@0x14(16 位)、DATABUF_1_@0x16(16 位)、DBGCTRL@0x18(8 位)、RESULT_0_@0x1C(16 位)、RESULT_1_@0x1E(16 位)
 */
#define ZL_DAC ((zl_dac_t *)0x43002400u)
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
  volatile uint32_t RESERVED_3C;
  volatile uint32_t CHANNEL_0_CHCTRLA;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t CHANNEL_1_CHCTRLA;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t CHANNEL_2_CHCTRLA;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t CHANNEL_3_CHCTRLA;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t CHANNEL_4_CHCTRLA;
  volatile uint32_t RESERVED_84[3];
  volatile uint32_t CHANNEL_5_CHCTRLA;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t CHANNEL_6_CHCTRLA;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t CHANNEL_7_CHCTRLA;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t CHANNEL_8_CHCTRLA;
  volatile uint32_t RESERVED_C4[3];
  volatile uint32_t CHANNEL_9_CHCTRLA;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t CHANNEL_10_CHCTRLA;
  volatile uint32_t RESERVED_E4[3];
  volatile uint32_t CHANNEL_11_CHCTRLA;
  volatile uint32_t RESERVED_F4[3];
  volatile uint32_t CHANNEL_12_CHCTRLA;
  volatile uint32_t RESERVED_104[3];
  volatile uint32_t CHANNEL_13_CHCTRLA;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t CHANNEL_14_CHCTRLA;
  volatile uint32_t RESERVED_124[3];
  volatile uint32_t CHANNEL_15_CHCTRLA;
  volatile uint32_t RESERVED_134[3];
  volatile uint32_t CHANNEL_16_CHCTRLA;
  volatile uint32_t RESERVED_144[3];
  volatile uint32_t CHANNEL_17_CHCTRLA;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t CHANNEL_18_CHCTRLA;
  volatile uint32_t RESERVED_164[3];
  volatile uint32_t CHANNEL_19_CHCTRLA;
  volatile uint32_t RESERVED_174[3];
  volatile uint32_t CHANNEL_20_CHCTRLA;
  volatile uint32_t RESERVED_184[3];
  volatile uint32_t CHANNEL_21_CHCTRLA;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t CHANNEL_22_CHCTRLA;
  volatile uint32_t RESERVED_1A4[3];
  volatile uint32_t CHANNEL_23_CHCTRLA;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t CHANNEL_24_CHCTRLA;
  volatile uint32_t RESERVED_1C4[3];
  volatile uint32_t CHANNEL_25_CHCTRLA;
  volatile uint32_t RESERVED_1D4[3];
  volatile uint32_t CHANNEL_26_CHCTRLA;
  volatile uint32_t RESERVED_1E4[3];
  volatile uint32_t CHANNEL_27_CHCTRLA;
  volatile uint32_t RESERVED_1F4[3];
  volatile uint32_t CHANNEL_28_CHCTRLA;
  volatile uint32_t RESERVED_204[3];
  volatile uint32_t CHANNEL_29_CHCTRLA;
  volatile uint32_t RESERVED_214[3];
  volatile uint32_t CHANNEL_30_CHCTRLA;
  volatile uint32_t RESERVED_224[3];
  volatile uint32_t CHANNEL_31_CHCTRLA;
} zl_dmac_t;

/* DMAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(16 位)、CRCCTRL@0x2(16 位)、CRCSTATUS@0xC(8 位)、DBGCTRL@0xD(8 位)、INTPEND@0x20(16 位)、CHANNEL_0_CHCTRLB@0x44(8 位)、CHANNEL_0_CHPRILVL@0x45(8 位)、CHANNEL_0_CHEVCTRL@0x46(8 位)、CHANNEL_0_CHINTENCLR@0x4C(8 位)、CHANNEL_0_CHINTENSET@0x4D(8 位)、CHANNEL_0_CHINTFLAG@0x4E(8 位)、CHANNEL_0_CHSTATUS@0x4F(8 位)、CHANNEL_1_CHCTRLB@0x54(8 位)、CHANNEL_1_CHPRILVL@0x55(8 位)、CHANNEL_1_CHEVCTRL@0x56(8 位)、CHANNEL_1_CHINTENCLR@0x5C(8 位)、CHANNEL_1_CHINTENSET@0x5D(8 位)、CHANNEL_1_CHINTFLAG@0x5E(8 位)、CHANNEL_1_CHSTATUS@0x5F(8 位)、CHANNEL_2_CHCTRLB@0x64(8 位)、CHANNEL_2_CHPRILVL@0x65(8 位)、CHANNEL_2_CHEVCTRL@0x66(8 位)、CHANNEL_2_CHINTENCLR@0x6C(8 位)、CHANNEL_2_CHINTENSET@0x6D(8 位)、CHANNEL_2_CHINTFLAG@0x6E(8 位)、CHANNEL_2_CHSTATUS@0x6F(8 位)、CHANNEL_3_CHCTRLB@0x74(8 位)、CHANNEL_3_CHPRILVL@0x75(8 位)、CHANNEL_3_CHEVCTRL@0x76(8 位)、CHANNEL_3_CHINTENCLR@0x7C(8 位)、CHANNEL_3_CHINTENSET@0x7D(8 位)、CHANNEL_3_CHINTFLAG@0x7E(8 位)、CHANNEL_3_CHSTATUS@0x7F(8 位)、CHANNEL_4_CHCTRLB@0x84(8 位)、CHANNEL_4_CHPRILVL@0x85(8 位)、CHANNEL_4_CHEVCTRL@0x86(8 位)、CHANNEL_4_CHINTENCLR@0x8C(8 位)、CHANNEL_4_CHINTENSET@0x8D(8 位)、CHANNEL_4_CHINTFLAG@0x8E(8 位)、CHANNEL_4_CHSTATUS@0x8F(8 位)、CHANNEL_5_CHCTRLB@0x94(8 位)、CHANNEL_5_CHPRILVL@0x95(8 位)、CHANNEL_5_CHEVCTRL@0x96(8 位)、CHANNEL_5_CHINTENCLR@0x9C(8 位)、CHANNEL_5_CHINTENSET@0x9D(8 位)、CHANNEL_5_CHINTFLAG@0x9E(8 位)、CHANNEL_5_CHSTATUS@0x9F(8 位)、CHANNEL_6_CHCTRLB@0xA4(8 位)、CHANNEL_6_CHPRILVL@0xA5(8 位)、CHANNEL_6_CHEVCTRL@0xA6(8 位)、CHANNEL_6_CHINTENCLR@0xAC(8 位)、CHANNEL_6_CHINTENSET@0xAD(8 位)、CHANNEL_6_CHINTFLAG@0xAE(8 位)、CHANNEL_6_CHSTATUS@0xAF(8 位)、CHANNEL_7_CHCTRLB@0xB4(8 位)、CHANNEL_7_CHPRILVL@0xB5(8 位)、CHANNEL_7_CHEVCTRL@0xB6(8 位)、CHANNEL_7_CHINTENCLR@0xBC(8 位)、CHANNEL_7_CHINTENSET@0xBD(8 位)、CHANNEL_7_CHINTFLAG@0xBE(8 位)、CHANNEL_7_CHSTATUS@0xBF(8 位)、CHANNEL_8_CHCTRLB@0xC4(8 位)、CHANNEL_8_CHPRILVL@0xC5(8 位)、CHANNEL_8_CHEVCTRL@0xC6(8 位)、CHANNEL_8_CHINTENCLR@0xCC(8 位)、CHANNEL_8_CHINTENSET@0xCD(8 位)、CHANNEL_8_CHINTFLAG@0xCE(8 位)、CHANNEL_8_CHSTATUS@0xCF(8 位)、CHANNEL_9_CHCTRLB@0xD4(8 位)、CHANNEL_9_CHPRILVL@0xD5(8 位)、CHANNEL_9_CHEVCTRL@0xD6(8 位)、CHANNEL_9_CHINTENCLR@0xDC(8 位)、CHANNEL_9_CHINTENSET@0xDD(8 位)、CHANNEL_9_CHINTFLAG@0xDE(8 位)、CHANNEL_9_CHSTATUS@0xDF(8 位)、CHANNEL_10_CHCTRLB@0xE4(8 位)、CHANNEL_10_CHPRILVL@0xE5(8 位)、CHANNEL_10_CHEVCTRL@0xE6(8 位)、CHANNEL_10_CHINTENCLR@0xEC(8 位)、CHANNEL_10_CHINTENSET@0xED(8 位)、CHANNEL_10_CHINTFLAG@0xEE(8 位)、CHANNEL_10_CHSTATUS@0xEF(8 位)、CHANNEL_11_CHCTRLB@0xF4(8 位)、CHANNEL_11_CHPRILVL@0xF5(8 位)、CHANNEL_11_CHEVCTRL@0xF6(8 位)、CHANNEL_11_CHINTENCLR@0xFC(8 位)、CHANNEL_11_CHINTENSET@0xFD(8 位)、CHANNEL_11_CHINTFLAG@0xFE(8 位)、CHANNEL_11_CHSTATUS@0xFF(8 位)、CHANNEL_12_CHCTRLB@0x104(8 位)、CHANNEL_12_CHPRILVL@0x105(8 位)、CHANNEL_12_CHEVCTRL@0x106(8 位)、CHANNEL_12_CHINTENCLR@0x10C(8 位)、CHANNEL_12_CHINTENSET@0x10D(8 位)、CHANNEL_12_CHINTFLAG@0x10E(8 位)、CHANNEL_12_CHSTATUS@0x10F(8 位)、CHANNEL_13_CHCTRLB@0x114(8 位)、CHANNEL_13_CHPRILVL@0x115(8 位)、CHANNEL_13_CHEVCTRL@0x116(8 位)、CHANNEL_13_CHINTENCLR@0x11C(8 位)、CHANNEL_13_CHINTENSET@0x11D(8 位)、CHANNEL_13_CHINTFLAG@0x11E(8 位)、CHANNEL_13_CHSTATUS@0x11F(8 位)、CHANNEL_14_CHCTRLB@0x124(8 位)、CHANNEL_14_CHPRILVL@0x125(8 位)、CHANNEL_14_CHEVCTRL@0x126(8 位)、CHANNEL_14_CHINTENCLR@0x12C(8 位)、CHANNEL_14_CHINTENSET@0x12D(8 位)、CHANNEL_14_CHINTFLAG@0x12E(8 位)、CHANNEL_14_CHSTATUS@0x12F(8 位)、CHANNEL_15_CHCTRLB@0x134(8 位)、CHANNEL_15_CHPRILVL@0x135(8 位)、CHANNEL_15_CHEVCTRL@0x136(8 位)、CHANNEL_15_CHINTENCLR@0x13C(8 位)、CHANNEL_15_CHINTENSET@0x13D(8 位)、CHANNEL_15_CHINTFLAG@0x13E(8 位)、CHANNEL_15_CHSTATUS@0x13F(8 位)、CHANNEL_16_CHCTRLB@0x144(8 位)、CHANNEL_16_CHPRILVL@0x145(8 位)、CHANNEL_16_CHEVCTRL@0x146(8 位)、CHANNEL_16_CHINTENCLR@0x14C(8 位)、CHANNEL_16_CHINTENSET@0x14D(8 位)、CHANNEL_16_CHINTFLAG@0x14E(8 位)、CHANNEL_16_CHSTATUS@0x14F(8 位)、CHANNEL_17_CHCTRLB@0x154(8 位)、CHANNEL_17_CHPRILVL@0x155(8 位)、CHANNEL_17_CHEVCTRL@0x156(8 位)、CHANNEL_17_CHINTENCLR@0x15C(8 位)、CHANNEL_17_CHINTENSET@0x15D(8 位)、CHANNEL_17_CHINTFLAG@0x15E(8 位)、CHANNEL_17_CHSTATUS@0x15F(8 位)、CHANNEL_18_CHCTRLB@0x164(8 位)、CHANNEL_18_CHPRILVL@0x165(8 位)、CHANNEL_18_CHEVCTRL@0x166(8 位)、CHANNEL_18_CHINTENCLR@0x16C(8 位)、CHANNEL_18_CHINTENSET@0x16D(8 位)、CHANNEL_18_CHINTFLAG@0x16E(8 位)、CHANNEL_18_CHSTATUS@0x16F(8 位)、CHANNEL_19_CHCTRLB@0x174(8 位)、CHANNEL_19_CHPRILVL@0x175(8 位)、CHANNEL_19_CHEVCTRL@0x176(8 位)、CHANNEL_19_CHINTENCLR@0x17C(8 位)、CHANNEL_19_CHINTENSET@0x17D(8 位)、CHANNEL_19_CHINTFLAG@0x17E(8 位)、CHANNEL_19_CHSTATUS@0x17F(8 位)、CHANNEL_20_CHCTRLB@0x184(8 位)、CHANNEL_20_CHPRILVL@0x185(8 位)、CHANNEL_20_CHEVCTRL@0x186(8 位)、CHANNEL_20_CHINTENCLR@0x18C(8 位)、CHANNEL_20_CHINTENSET@0x18D(8 位)、CHANNEL_20_CHINTFLAG@0x18E(8 位)、CHANNEL_20_CHSTATUS@0x18F(8 位)、CHANNEL_21_CHCTRLB@0x194(8 位)、CHANNEL_21_CHPRILVL@0x195(8 位)、CHANNEL_21_CHEVCTRL@0x196(8 位)、CHANNEL_21_CHINTENCLR@0x19C(8 位)、CHANNEL_21_CHINTENSET@0x19D(8 位)、CHANNEL_21_CHINTFLAG@0x19E(8 位)、CHANNEL_21_CHSTATUS@0x19F(8 位)、CHANNEL_22_CHCTRLB@0x1A4(8 位)、CHANNEL_22_CHPRILVL@0x1A5(8 位)、CHANNEL_22_CHEVCTRL@0x1A6(8 位)、CHANNEL_22_CHINTENCLR@0x1AC(8 位)、CHANNEL_22_CHINTENSET@0x1AD(8 位)、CHANNEL_22_CHINTFLAG@0x1AE(8 位)、CHANNEL_22_CHSTATUS@0x1AF(8 位)、CHANNEL_23_CHCTRLB@0x1B4(8 位)、CHANNEL_23_CHPRILVL@0x1B5(8 位)、CHANNEL_23_CHEVCTRL@0x1B6(8 位)、CHANNEL_23_CHINTENCLR@0x1BC(8 位)、CHANNEL_23_CHINTENSET@0x1BD(8 位)、CHANNEL_23_CHINTFLAG@0x1BE(8 位)、CHANNEL_23_CHSTATUS@0x1BF(8 位)、CHANNEL_24_CHCTRLB@0x1C4(8 位)、CHANNEL_24_CHPRILVL@0x1C5(8 位)、CHANNEL_24_CHEVCTRL@0x1C6(8 位)、CHANNEL_24_CHINTENCLR@0x1CC(8 位)、CHANNEL_24_CHINTENSET@0x1CD(8 位)、CHANNEL_24_CHINTFLAG@0x1CE(8 位)、CHANNEL_24_CHSTATUS@0x1CF(8 位)、CHANNEL_25_CHCTRLB@0x1D4(8 位)、CHANNEL_25_CHPRILVL@0x1D5(8 位)、CHANNEL_25_CHEVCTRL@0x1D6(8 位)、CHANNEL_25_CHINTENCLR@0x1DC(8 位)、CHANNEL_25_CHINTENSET@0x1DD(8 位)、CHANNEL_25_CHINTFLAG@0x1DE(8 位)、CHANNEL_25_CHSTATUS@0x1DF(8 位)、CHANNEL_26_CHCTRLB@0x1E4(8 位)、CHANNEL_26_CHPRILVL@0x1E5(8 位)、CHANNEL_26_CHEVCTRL@0x1E6(8 位)、CHANNEL_26_CHINTENCLR@0x1EC(8 位)、CHANNEL_26_CHINTENSET@0x1ED(8 位)、CHANNEL_26_CHINTFLAG@0x1EE(8 位)、CHANNEL_26_CHSTATUS@0x1EF(8 位)、CHANNEL_27_CHCTRLB@0x1F4(8 位)、CHANNEL_27_CHPRILVL@0x1F5(8 位)、CHANNEL_27_CHEVCTRL@0x1F6(8 位)、CHANNEL_27_CHINTENCLR@0x1FC(8 位)、CHANNEL_27_CHINTENSET@0x1FD(8 位)、CHANNEL_27_CHINTFLAG@0x1FE(8 位)、CHANNEL_27_CHSTATUS@0x1FF(8 位)、CHANNEL_28_CHCTRLB@0x204(8 位)、CHANNEL_28_CHPRILVL@0x205(8 位)、CHANNEL_28_CHEVCTRL@0x206(8 位)、CHANNEL_28_CHINTENCLR@0x20C(8 位)、CHANNEL_28_CHINTENSET@0x20D(8 位)、CHANNEL_28_CHINTFLAG@0x20E(8 位)、CHANNEL_28_CHSTATUS@0x20F(8 位)、CHANNEL_29_CHCTRLB@0x214(8 位)、CHANNEL_29_CHPRILVL@0x215(8 位)、CHANNEL_29_CHEVCTRL@0x216(8 位)、CHANNEL_29_CHINTENCLR@0x21C(8 位)、CHANNEL_29_CHINTENSET@0x21D(8 位)、CHANNEL_29_CHINTFLAG@0x21E(8 位)、CHANNEL_29_CHSTATUS@0x21F(8 位)、CHANNEL_30_CHCTRLB@0x224(8 位)、CHANNEL_30_CHPRILVL@0x225(8 位)、CHANNEL_30_CHEVCTRL@0x226(8 位)、CHANNEL_30_CHINTENCLR@0x22C(8 位)、CHANNEL_30_CHINTENSET@0x22D(8 位)、CHANNEL_30_CHINTFLAG@0x22E(8 位)、CHANNEL_30_CHSTATUS@0x22F(8 位)、CHANNEL_31_CHCTRLB@0x234(8 位)、CHANNEL_31_CHPRILVL@0x235(8 位)、CHANNEL_31_CHEVCTRL@0x236(8 位)、CHANNEL_31_CHINTENCLR@0x23C(8 位)、CHANNEL_31_CHINTENSET@0x23D(8 位)、CHANNEL_31_CHINTFLAG@0x23E(8 位)、CHANNEL_31_CHSTATUS@0x23F(8 位)
 */
#define ZL_DMAC ((zl_dmac_t *)0x4100A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t ADDR;
  volatile uint32_t LENGTH;
  volatile uint32_t DATA;
  volatile uint32_t DCC_0_;
  volatile uint32_t DCC_1_;
  volatile uint32_t DID;
  volatile uint32_t CFG;
  volatile uint32_t RESERVED_20[52];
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
  volatile uint32_t CONFIG_0_;
  volatile uint32_t CONFIG_1_;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t DEBOUNCEN;
  volatile uint32_t DPRESCALER;
  volatile uint32_t PINSTATE;
} zl_eic_t;

/* EIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、NMICTRL@0x1(8 位)、NMIFLAG@0x2(16 位)
 */
#define ZL_EIC ((zl_eic_t *)0x40002800u)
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
  volatile uint32_t RESERVED_5C;
  volatile uint32_t CHANNEL_8_CHANNEL;
  volatile uint32_t RESERVED_64;
  volatile uint32_t CHANNEL_9_CHANNEL;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t CHANNEL_10_CHANNEL;
  volatile uint32_t RESERVED_74;
  volatile uint32_t CHANNEL_11_CHANNEL;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t CHANNEL_12_CHANNEL;
  volatile uint32_t RESERVED_84;
  volatile uint32_t CHANNEL_13_CHANNEL;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t CHANNEL_14_CHANNEL;
  volatile uint32_t RESERVED_94;
  volatile uint32_t CHANNEL_15_CHANNEL;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t CHANNEL_16_CHANNEL;
  volatile uint32_t RESERVED_A4;
  volatile uint32_t CHANNEL_17_CHANNEL;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t CHANNEL_18_CHANNEL;
  volatile uint32_t RESERVED_B4;
  volatile uint32_t CHANNEL_19_CHANNEL;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t CHANNEL_20_CHANNEL;
  volatile uint32_t RESERVED_C4;
  volatile uint32_t CHANNEL_21_CHANNEL;
  volatile uint32_t RESERVED_CC;
  volatile uint32_t CHANNEL_22_CHANNEL;
  volatile uint32_t RESERVED_D4;
  volatile uint32_t CHANNEL_23_CHANNEL;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t CHANNEL_24_CHANNEL;
  volatile uint32_t RESERVED_E4;
  volatile uint32_t CHANNEL_25_CHANNEL;
  volatile uint32_t RESERVED_EC;
  volatile uint32_t CHANNEL_26_CHANNEL;
  volatile uint32_t RESERVED_F4;
  volatile uint32_t CHANNEL_27_CHANNEL;
  volatile uint32_t RESERVED_FC;
  volatile uint32_t CHANNEL_28_CHANNEL;
  volatile uint32_t RESERVED_104;
  volatile uint32_t CHANNEL_29_CHANNEL;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t CHANNEL_30_CHANNEL;
  volatile uint32_t RESERVED_114;
  volatile uint32_t CHANNEL_31_CHANNEL;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t USER_0_;
  volatile uint32_t USER_1_;
  volatile uint32_t USER_2_;
  volatile uint32_t USER_3_;
  volatile uint32_t USER_4_;
  volatile uint32_t USER_5_;
  volatile uint32_t USER_6_;
  volatile uint32_t USER_7_;
  volatile uint32_t USER_8_;
  volatile uint32_t USER_9_;
  volatile uint32_t USER_10_;
  volatile uint32_t USER_11_;
  volatile uint32_t USER_12_;
  volatile uint32_t USER_13_;
  volatile uint32_t USER_14_;
  volatile uint32_t USER_15_;
  volatile uint32_t USER_16_;
  volatile uint32_t USER_17_;
  volatile uint32_t USER_18_;
  volatile uint32_t USER_19_;
  volatile uint32_t USER_20_;
  volatile uint32_t USER_21_;
  volatile uint32_t USER_22_;
  volatile uint32_t USER_23_;
  volatile uint32_t USER_24_;
  volatile uint32_t USER_25_;
  volatile uint32_t USER_26_;
  volatile uint32_t USER_27_;
  volatile uint32_t USER_28_;
  volatile uint32_t USER_29_;
  volatile uint32_t USER_30_;
  volatile uint32_t USER_31_;
  volatile uint32_t USER_32_;
  volatile uint32_t USER_33_;
  volatile uint32_t USER_34_;
  volatile uint32_t USER_35_;
  volatile uint32_t USER_36_;
  volatile uint32_t USER_37_;
  volatile uint32_t USER_38_;
  volatile uint32_t USER_39_;
  volatile uint32_t USER_40_;
  volatile uint32_t USER_41_;
  volatile uint32_t USER_42_;
  volatile uint32_t USER_43_;
  volatile uint32_t USER_44_;
  volatile uint32_t USER_45_;
  volatile uint32_t USER_46_;
  volatile uint32_t USER_47_;
  volatile uint32_t USER_48_;
  volatile uint32_t USER_49_;
  volatile uint32_t USER_50_;
  volatile uint32_t USER_51_;
  volatile uint32_t USER_52_;
  volatile uint32_t USER_53_;
  volatile uint32_t USER_54_;
  volatile uint32_t USER_55_;
  volatile uint32_t USER_56_;
  volatile uint32_t USER_57_;
  volatile uint32_t USER_58_;
  volatile uint32_t USER_59_;
  volatile uint32_t USER_60_;
  volatile uint32_t USER_61_;
  volatile uint32_t USER_62_;
  volatile uint32_t USER_63_;
  volatile uint32_t USER_64_;
  volatile uint32_t USER_65_;
  volatile uint32_t USER_66_;
} zl_evsys_t;

/* EVSYS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、PRICTRL@0x8(8 位)、INTPEND@0x10(16 位)、CHANNEL_0_CHINTENCLR@0x24(8 位)、CHANNEL_0_CHINTENSET@0x25(8 位)、CHANNEL_0_CHINTFLAG@0x26(8 位)、CHANNEL_0_CHSTATUS@0x27(8 位)、CHANNEL_1_CHINTENCLR@0x2C(8 位)、CHANNEL_1_CHINTENSET@0x2D(8 位)、CHANNEL_1_CHINTFLAG@0x2E(8 位)、CHANNEL_1_CHSTATUS@0x2F(8 位)、CHANNEL_2_CHINTENCLR@0x34(8 位)、CHANNEL_2_CHINTENSET@0x35(8 位)、CHANNEL_2_CHINTFLAG@0x36(8 位)、CHANNEL_2_CHSTATUS@0x37(8 位)、CHANNEL_3_CHINTENCLR@0x3C(8 位)、CHANNEL_3_CHINTENSET@0x3D(8 位)、CHANNEL_3_CHINTFLAG@0x3E(8 位)、CHANNEL_3_CHSTATUS@0x3F(8 位)、CHANNEL_4_CHINTENCLR@0x44(8 位)、CHANNEL_4_CHINTENSET@0x45(8 位)、CHANNEL_4_CHINTFLAG@0x46(8 位)、CHANNEL_4_CHSTATUS@0x47(8 位)、CHANNEL_5_CHINTENCLR@0x4C(8 位)、CHANNEL_5_CHINTENSET@0x4D(8 位)、CHANNEL_5_CHINTFLAG@0x4E(8 位)、CHANNEL_5_CHSTATUS@0x4F(8 位)、CHANNEL_6_CHINTENCLR@0x54(8 位)、CHANNEL_6_CHINTENSET@0x55(8 位)、CHANNEL_6_CHINTFLAG@0x56(8 位)、CHANNEL_6_CHSTATUS@0x57(8 位)、CHANNEL_7_CHINTENCLR@0x5C(8 位)、CHANNEL_7_CHINTENSET@0x5D(8 位)、CHANNEL_7_CHINTFLAG@0x5E(8 位)、CHANNEL_7_CHSTATUS@0x5F(8 位)、CHANNEL_8_CHINTENCLR@0x64(8 位)、CHANNEL_8_CHINTENSET@0x65(8 位)、CHANNEL_8_CHINTFLAG@0x66(8 位)、CHANNEL_8_CHSTATUS@0x67(8 位)、CHANNEL_9_CHINTENCLR@0x6C(8 位)、CHANNEL_9_CHINTENSET@0x6D(8 位)、CHANNEL_9_CHINTFLAG@0x6E(8 位)、CHANNEL_9_CHSTATUS@0x6F(8 位)、CHANNEL_10_CHINTENCLR@0x74(8 位)、CHANNEL_10_CHINTENSET@0x75(8 位)、CHANNEL_10_CHINTFLAG@0x76(8 位)、CHANNEL_10_CHSTATUS@0x77(8 位)、CHANNEL_11_CHINTENCLR@0x7C(8 位)、CHANNEL_11_CHINTENSET@0x7D(8 位)、CHANNEL_11_CHINTFLAG@0x7E(8 位)、CHANNEL_11_CHSTATUS@0x7F(8 位)、CHANNEL_12_CHINTENCLR@0x84(8 位)、CHANNEL_12_CHINTENSET@0x85(8 位)、CHANNEL_12_CHINTFLAG@0x86(8 位)、CHANNEL_12_CHSTATUS@0x87(8 位)、CHANNEL_13_CHINTENCLR@0x8C(8 位)、CHANNEL_13_CHINTENSET@0x8D(8 位)、CHANNEL_13_CHINTFLAG@0x8E(8 位)、CHANNEL_13_CHSTATUS@0x8F(8 位)、CHANNEL_14_CHINTENCLR@0x94(8 位)、CHANNEL_14_CHINTENSET@0x95(8 位)、CHANNEL_14_CHINTFLAG@0x96(8 位)、CHANNEL_14_CHSTATUS@0x97(8 位)、CHANNEL_15_CHINTENCLR@0x9C(8 位)、CHANNEL_15_CHINTENSET@0x9D(8 位)、CHANNEL_15_CHINTFLAG@0x9E(8 位)、CHANNEL_15_CHSTATUS@0x9F(8 位)、CHANNEL_16_CHINTENCLR@0xA4(8 位)、CHANNEL_16_CHINTENSET@0xA5(8 位)、CHANNEL_16_CHINTFLAG@0xA6(8 位)、CHANNEL_16_CHSTATUS@0xA7(8 位)、CHANNEL_17_CHINTENCLR@0xAC(8 位)、CHANNEL_17_CHINTENSET@0xAD(8 位)、CHANNEL_17_CHINTFLAG@0xAE(8 位)、CHANNEL_17_CHSTATUS@0xAF(8 位)、CHANNEL_18_CHINTENCLR@0xB4(8 位)、CHANNEL_18_CHINTENSET@0xB5(8 位)、CHANNEL_18_CHINTFLAG@0xB6(8 位)、CHANNEL_18_CHSTATUS@0xB7(8 位)、CHANNEL_19_CHINTENCLR@0xBC(8 位)、CHANNEL_19_CHINTENSET@0xBD(8 位)、CHANNEL_19_CHINTFLAG@0xBE(8 位)、CHANNEL_19_CHSTATUS@0xBF(8 位)、CHANNEL_20_CHINTENCLR@0xC4(8 位)、CHANNEL_20_CHINTENSET@0xC5(8 位)、CHANNEL_20_CHINTFLAG@0xC6(8 位)、CHANNEL_20_CHSTATUS@0xC7(8 位)、CHANNEL_21_CHINTENCLR@0xCC(8 位)、CHANNEL_21_CHINTENSET@0xCD(8 位)、CHANNEL_21_CHINTFLAG@0xCE(8 位)、CHANNEL_21_CHSTATUS@0xCF(8 位)、CHANNEL_22_CHINTENCLR@0xD4(8 位)、CHANNEL_22_CHINTENSET@0xD5(8 位)、CHANNEL_22_CHINTFLAG@0xD6(8 位)、CHANNEL_22_CHSTATUS@0xD7(8 位)、CHANNEL_23_CHINTENCLR@0xDC(8 位)、CHANNEL_23_CHINTENSET@0xDD(8 位)、CHANNEL_23_CHINTFLAG@0xDE(8 位)、CHANNEL_23_CHSTATUS@0xDF(8 位)、CHANNEL_24_CHINTENCLR@0xE4(8 位)、CHANNEL_24_CHINTENSET@0xE5(8 位)、CHANNEL_24_CHINTFLAG@0xE6(8 位)、CHANNEL_24_CHSTATUS@0xE7(8 位)、CHANNEL_25_CHINTENCLR@0xEC(8 位)、CHANNEL_25_CHINTENSET@0xED(8 位)、CHANNEL_25_CHINTFLAG@0xEE(8 位)、CHANNEL_25_CHSTATUS@0xEF(8 位)、CHANNEL_26_CHINTENCLR@0xF4(8 位)、CHANNEL_26_CHINTENSET@0xF5(8 位)、CHANNEL_26_CHINTFLAG@0xF6(8 位)、CHANNEL_26_CHSTATUS@0xF7(8 位)、CHANNEL_27_CHINTENCLR@0xFC(8 位)、CHANNEL_27_CHINTENSET@0xFD(8 位)、CHANNEL_27_CHINTFLAG@0xFE(8 位)、CHANNEL_27_CHSTATUS@0xFF(8 位)、CHANNEL_28_CHINTENCLR@0x104(8 位)、CHANNEL_28_CHINTENSET@0x105(8 位)、CHANNEL_28_CHINTFLAG@0x106(8 位)、CHANNEL_28_CHSTATUS@0x107(8 位)、CHANNEL_29_CHINTENCLR@0x10C(8 位)、CHANNEL_29_CHINTENSET@0x10D(8 位)、CHANNEL_29_CHINTFLAG@0x10E(8 位)、CHANNEL_29_CHSTATUS@0x10F(8 位)、CHANNEL_30_CHINTENCLR@0x114(8 位)、CHANNEL_30_CHINTENSET@0x115(8 位)、CHANNEL_30_CHINTFLAG@0x116(8 位)、CHANNEL_30_CHSTATUS@0x117(8 位)、CHANNEL_31_CHINTENCLR@0x11C(8 位)、CHANNEL_31_CHINTENSET@0x11D(8 位)、CHANNEL_31_CHINTFLAG@0x11E(8 位)、CHANNEL_31_CHSTATUS@0x11F(8 位)
 */
#define ZL_EVSYS ((zl_evsys_t *)0x4100E000u)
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
  volatile uint32_t GENCTRL_5_;
  volatile uint32_t GENCTRL_6_;
  volatile uint32_t GENCTRL_7_;
  volatile uint32_t GENCTRL_8_;
  volatile uint32_t GENCTRL_9_;
  volatile uint32_t GENCTRL_10_;
  volatile uint32_t GENCTRL_11_;
  volatile uint32_t RESERVED_50[12];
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
  volatile uint32_t PCHCTRL_21_;
  volatile uint32_t PCHCTRL_22_;
  volatile uint32_t PCHCTRL_23_;
  volatile uint32_t PCHCTRL_24_;
  volatile uint32_t PCHCTRL_25_;
  volatile uint32_t PCHCTRL_26_;
  volatile uint32_t PCHCTRL_27_;
  volatile uint32_t PCHCTRL_28_;
  volatile uint32_t PCHCTRL_29_;
  volatile uint32_t PCHCTRL_30_;
  volatile uint32_t PCHCTRL_31_;
  volatile uint32_t PCHCTRL_32_;
  volatile uint32_t PCHCTRL_33_;
  volatile uint32_t PCHCTRL_34_;
  volatile uint32_t PCHCTRL_35_;
  volatile uint32_t PCHCTRL_36_;
  volatile uint32_t PCHCTRL_37_;
  volatile uint32_t PCHCTRL_38_;
  volatile uint32_t PCHCTRL_39_;
  volatile uint32_t PCHCTRL_40_;
  volatile uint32_t PCHCTRL_41_;
  volatile uint32_t PCHCTRL_42_;
  volatile uint32_t PCHCTRL_43_;
  volatile uint32_t PCHCTRL_44_;
  volatile uint32_t PCHCTRL_45_;
  volatile uint32_t PCHCTRL_46_;
  volatile uint32_t PCHCTRL_47_;
} zl_gclk_t;

/* GCLK：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)
 */
#define ZL_GCLK ((zl_gclk_t *)0x40001C00u)
typedef struct {
  volatile uint32_t NCR;
  volatile uint32_t NCFGR;
  volatile uint32_t NSR;
  volatile uint32_t UR;
  volatile uint32_t DCFGR;
  volatile uint32_t TSR;
  volatile uint32_t RBQB;
  volatile uint32_t TBQB;
  volatile uint32_t RSR;
  volatile uint32_t ISR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t MAN;
  volatile uint32_t RPQ;
  volatile uint32_t TPQ;
  volatile uint32_t TPSF;
  volatile uint32_t RPSF;
  volatile uint32_t RJFML;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t HRB;
  volatile uint32_t HRT;
  volatile uint32_t SA_0_SAB;
  volatile uint32_t SA_0_SAT;
  volatile uint32_t SA_1_SAB;
  volatile uint32_t SA_1_SAT;
  volatile uint32_t SA_2_SAB;
  volatile uint32_t SA_2_SAT;
  volatile uint32_t SA_3_SAB;
  volatile uint32_t SA_3_SAT;
  volatile uint32_t TIDM_0_;
  volatile uint32_t TIDM_1_;
  volatile uint32_t TIDM_2_;
  volatile uint32_t TIDM_3_;
  volatile uint32_t WOL;
  volatile uint32_t IPGS;
  volatile uint32_t SVLAN;
  volatile uint32_t TPFCP;
  volatile uint32_t SAMB1;
  volatile uint32_t SAMT1;
  volatile uint32_t RESERVED_D0[3];
  volatile uint32_t NSC;
  volatile uint32_t SCL;
  volatile uint32_t SCH;
  volatile uint32_t EFTSH;
  volatile uint32_t EFRSH;
  volatile uint32_t PEFTSH;
  volatile uint32_t PEFRSH;
  volatile uint32_t RESERVED_F8[2];
  volatile uint32_t OTLO;
  volatile uint32_t OTHI;
  volatile uint32_t FT;
  volatile uint32_t BCFT;
  volatile uint32_t MFT;
  volatile uint32_t PFT;
  volatile uint32_t BFT64;
  volatile uint32_t TBFT127;
  volatile uint32_t TBFT255;
  volatile uint32_t TBFT511;
  volatile uint32_t TBFT1023;
  volatile uint32_t TBFT1518;
  volatile uint32_t GTBFT1518;
  volatile uint32_t TUR;
  volatile uint32_t SCF;
  volatile uint32_t MCF;
  volatile uint32_t EC;
  volatile uint32_t LC;
  volatile uint32_t DTF;
  volatile uint32_t CSE;
  volatile uint32_t ORLO;
  volatile uint32_t ORHI;
  volatile uint32_t FR;
  volatile uint32_t BCFR;
  volatile uint32_t MFR;
  volatile uint32_t PFR;
  volatile uint32_t BFR64;
  volatile uint32_t TBFR127;
  volatile uint32_t TBFR255;
  volatile uint32_t TBFR511;
  volatile uint32_t TBFR1023;
  volatile uint32_t TBFR1518;
  volatile uint32_t TMXBFR;
  volatile uint32_t UFR;
  volatile uint32_t OFR;
  volatile uint32_t JR;
  volatile uint32_t FCSE;
  volatile uint32_t LFFE;
  volatile uint32_t RSE;
  volatile uint32_t AE;
  volatile uint32_t RRE;
  volatile uint32_t ROE;
  volatile uint32_t IHCE;
  volatile uint32_t TCE;
  volatile uint32_t UCE;
  volatile uint32_t RESERVED_1B4[2];
  volatile uint32_t TISUBN;
  volatile uint32_t TSH;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t TSSSL;
  volatile uint32_t TSSN;
  volatile uint32_t TSL;
  volatile uint32_t TN;
  volatile uint32_t TA;
  volatile uint32_t TI;
  volatile uint32_t EFTSL;
  volatile uint32_t EFTN;
  volatile uint32_t EFRSL;
  volatile uint32_t EFRN;
  volatile uint32_t PEFTSL;
  volatile uint32_t PEFTN;
  volatile uint32_t PEFRSL;
  volatile uint32_t PEFRN;
  volatile uint32_t RESERVED_200[28];
  volatile uint32_t RLPITR;
  volatile uint32_t RLPITI;
  volatile uint32_t TLPITR;
  volatile uint32_t TLPITI;
} zl_gmac_t;

#define ZL_GMAC ((zl_gmac_t *)0x42000800u)
typedef struct {
  volatile uint32_t RESERVED_0[32];
  volatile uint32_t PRS_0_PRAS;
  volatile uint32_t PRS_0_PRBS;
  volatile uint32_t PRS_1_PRAS;
  volatile uint32_t PRS_1_PRBS;
  volatile uint32_t PRS_2_PRAS;
  volatile uint32_t PRS_2_PRBS;
  volatile uint32_t PRS_3_PRAS;
  volatile uint32_t PRS_3_PRBS;
  volatile uint32_t PRS_4_PRAS;
  volatile uint32_t PRS_4_PRBS;
  volatile uint32_t PRS_5_PRAS;
  volatile uint32_t PRS_5_PRBS;
  volatile uint32_t PRS_6_PRAS;
  volatile uint32_t PRS_6_PRBS;
  volatile uint32_t PRS_7_PRAS;
  volatile uint32_t PRS_7_PRBS;
  volatile uint32_t PRS_8_PRAS;
  volatile uint32_t PRS_8_PRBS;
  volatile uint32_t PRS_9_PRAS;
  volatile uint32_t PRS_9_PRBS;
  volatile uint32_t PRS_10_PRAS;
  volatile uint32_t PRS_10_PRBS;
  volatile uint32_t PRS_11_PRAS;
  volatile uint32_t PRS_11_PRBS;
  volatile uint32_t PRS_12_PRAS;
  volatile uint32_t PRS_12_PRBS;
  volatile uint32_t PRS_13_PRAS;
  volatile uint32_t PRS_13_PRBS;
  volatile uint32_t PRS_14_PRAS;
  volatile uint32_t PRS_14_PRBS;
  volatile uint32_t PRS_15_PRAS;
  volatile uint32_t PRS_15_PRBS;
} zl_hmatrix_t;

#define ZL_HMATRIX ((zl_hmatrix_t *)0x4100C000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t CTRL;
  volatile uint32_t SR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t UASR;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t DSCR;
  volatile uint32_t HASH;
  volatile uint32_t UIHVAL_0_;
  volatile uint32_t UIHVAL_1_;
  volatile uint32_t UIHVAL_2_;
  volatile uint32_t UIHVAL_3_;
  volatile uint32_t UIHVAL_4_;
  volatile uint32_t UIHVAL_5_;
  volatile uint32_t UIHVAL_6_;
  volatile uint32_t UIHVAL_7_;
} zl_icm_t;

#define ZL_ICM ((zl_icm_t *)0x42002C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CLKCTRL_0_;
  volatile uint32_t CLKCTRL_1_;
  volatile uint32_t RESERVED_C[5];
  volatile uint32_t TXCTRL;
  volatile uint32_t RXCTRL;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t TXDATA;
  volatile uint32_t RXDATA;
} zl_i2s_t;

/* I2S：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、INTENCLR@0xC(16 位)、INTENSET@0x10(16 位)、INTFLAG@0x14(16 位)、SYNCBUSY@0x18(16 位)
 */
#define ZL_I2S ((zl_i2s_t *)0x43002800u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t AHBMASK;
  volatile uint32_t APBAMASK;
  volatile uint32_t APBBMASK;
  volatile uint32_t APBCMASK;
  volatile uint32_t APBDMASK;
} zl_mclk_t;

/* MCLK：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   INTENCLR@0x1(8 位)、INTENSET@0x2(8 位)、INTFLAG@0x3(8 位)、HSDIV@0x4(8 位)、CPUDIV@0x5(8 位)
 */
#define ZL_MCLK ((zl_mclk_t *)0x40000800u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t PARAM;
  volatile uint32_t RESERVED_C[2];
  volatile uint32_t ADDR;
  volatile uint32_t RUNLOCK;
  volatile uint32_t PBLDATA_0_;
  volatile uint32_t PBLDATA_1_;
  volatile uint32_t ECCERR;
  volatile uint32_t RESERVED_28;
  volatile uint32_t SEESTAT;
} zl_nvmctrl_t;

/* NVMCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(16 位)、CTRLB@0x4(16 位)、INTENCLR@0xC(16 位)、INTENSET@0xE(16 位)、INTFLAG@0x10(16 位)、STATUS@0x12(16 位)、DBGCTRL@0x28(8 位)、SEECFG@0x2A(8 位)
 */
#define ZL_NVMCTRL ((zl_nvmctrl_t *)0x41004000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  volatile uint32_t XOSCCTRL_0_;
  volatile uint32_t XOSCCTRL_1_;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t DFLLVAL;
  volatile uint32_t DFLLMUL;
  volatile uint32_t RESERVED_2C[2];
  volatile uint32_t DPLL_0_DPLLRATIO;
  volatile uint32_t DPLL_0_DPLLCTRLB;
  volatile uint32_t DPLL_0_DPLLSYNCBUSY;
  volatile uint32_t DPLL_0_DPLLSTATUS;
  volatile uint32_t RESERVED_44;
  volatile uint32_t DPLL_1_DPLLRATIO;
  volatile uint32_t DPLL_1_DPLLCTRLB;
  volatile uint32_t DPLL_1_DPLLSYNCBUSY;
  volatile uint32_t DPLL_1_DPLLSTATUS;
} zl_oscctrl_t;

/* OSCCTRL：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   EVCTRL@0x0(8 位)、DFLLCTRLA@0x1C(8 位)、DFLLCTRLB@0x20(8 位)、DFLLSYNC@0x2C(8 位)、DPLL_0_DPLLCTRLA@0x30(8 位)、DPLL_1_DPLLCTRLA@0x44(8 位)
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
  volatile uint32_t INTFLAGD;
  volatile uint32_t RESERVED_24[4];
  volatile uint32_t STATUSA;
  volatile uint32_t STATUSB;
  volatile uint32_t STATUSC;
  volatile uint32_t STATUSD;
} zl_pac_t;

/* PAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   EVCTRL@0x4(8 位)、INTENCLR@0x8(8 位)、INTENSET@0x9(8 位)
 */
#define ZL_PAC ((zl_pac_t *)0x40000000u)
typedef struct {
  volatile uint32_t MR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t RHR;
  volatile uint32_t RESERVED_18[50];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_pcc_t;

#define ZL_PCC ((zl_pcc_t *)0x43002C00u)
typedef struct {
  volatile uint32_t CTRLA;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t SYNCBUSY;
  volatile uint32_t RESERVED_14[2];
  volatile uint32_t COUNT;
  volatile uint32_t CC_0_;
  volatile uint32_t CC_1_;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t CCBUF_0_;
  volatile uint32_t CCBUF_1_;
} zl_pdec_t;

/* PDEC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLBCLR@0x4(8 位)、CTRLBSET@0x5(8 位)、EVCTRL@0x6(16 位)、INTENCLR@0x8(8 位)、INTENSET@0x9(8 位)、INTFLAG@0xA(8 位)、STATUS@0xC(16 位)、DBGCTRL@0xF(8 位)、PRESC@0x14(8 位)、FILTER@0x15(8 位)、PRESCBUF@0x18(8 位)、FILTERBUF@0x19(8 位)
 */
#define ZL_PDEC ((zl_pdec_t *)0x42001C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pm_t;

/* PM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLA@0x0(8 位)、SLEEPCFG@0x1(8 位)、INTENCLR@0x4(8 位)、INTENSET@0x5(8 位)、INTFLAG@0x6(8 位)、STDBYCFG@0x8(8 位)、HIBCFG@0x9(8 位)、BKUPCFG@0xA(8 位)、PWSAKDLY@0x12(8 位)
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
  volatile uint32_t RESERVED_30[20];
  volatile uint32_t GROUP_1_DIR;
  volatile uint32_t GROUP_1_DIRCLR;
  volatile uint32_t GROUP_1_DIRSET;
  volatile uint32_t GROUP_1_DIRTGL;
  volatile uint32_t GROUP_1_OUT;
  volatile uint32_t GROUP_1_OUTCLR;
  volatile uint32_t GROUP_1_OUTSET;
  volatile uint32_t GROUP_1_OUTTGL;
  volatile uint32_t GROUP_1_IN;
  volatile uint32_t GROUP_1_CTRL;
  volatile uint32_t GROUP_1_WRCONFIG;
  volatile uint32_t GROUP_1_EVCTRL;
  volatile uint32_t RESERVED_B0[20];
  volatile uint32_t GROUP_2_DIR;
  volatile uint32_t GROUP_2_DIRCLR;
  volatile uint32_t GROUP_2_DIRSET;
  volatile uint32_t GROUP_2_DIRTGL;
  volatile uint32_t GROUP_2_OUT;
  volatile uint32_t GROUP_2_OUTCLR;
  volatile uint32_t GROUP_2_OUTSET;
  volatile uint32_t GROUP_2_OUTTGL;
  volatile uint32_t GROUP_2_IN;
  volatile uint32_t GROUP_2_CTRL;
  volatile uint32_t GROUP_2_WRCONFIG;
  volatile uint32_t GROUP_2_EVCTRL;
  volatile uint32_t RESERVED_130[20];
  volatile uint32_t GROUP_3_DIR;
  volatile uint32_t GROUP_3_DIRCLR;
  volatile uint32_t GROUP_3_DIRSET;
  volatile uint32_t GROUP_3_DIRTGL;
  volatile uint32_t GROUP_3_OUT;
  volatile uint32_t GROUP_3_OUTCLR;
  volatile uint32_t GROUP_3_OUTSET;
  volatile uint32_t GROUP_3_OUTTGL;
  volatile uint32_t GROUP_3_IN;
  volatile uint32_t GROUP_3_CTRL;
  volatile uint32_t GROUP_3_WRCONFIG;
  volatile uint32_t GROUP_3_EVCTRL;
} zl_port_t;

/* PORT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   GROUP_0_PMUX_0_@0x30(8 位)、GROUP_0_PMUX_1_@0x31(8 位)、GROUP_0_PMUX_2_@0x32(8 位)、GROUP_0_PMUX_3_@0x33(8 位)、GROUP_0_PMUX_4_@0x34(8 位)、GROUP_0_PMUX_5_@0x35(8 位)、GROUP_0_PMUX_6_@0x36(8 位)、GROUP_0_PMUX_7_@0x37(8 位)、GROUP_0_PMUX_8_@0x38(8 位)、GROUP_0_PMUX_9_@0x39(8 位)、GROUP_0_PMUX_10_@0x3A(8 位)、GROUP_0_PMUX_11_@0x3B(8 位)、GROUP_0_PMUX_12_@0x3C(8 位)、GROUP_0_PMUX_13_@0x3D(8 位)、GROUP_0_PMUX_14_@0x3E(8 位)、GROUP_0_PMUX_15_@0x3F(8 位)、GROUP_0_PINCFG_0_@0x40(8 位)、GROUP_0_PINCFG_1_@0x41(8 位)、GROUP_0_PINCFG_2_@0x42(8 位)、GROUP_0_PINCFG_3_@0x43(8 位)、GROUP_0_PINCFG_4_@0x44(8 位)、GROUP_0_PINCFG_5_@0x45(8 位)、GROUP_0_PINCFG_6_@0x46(8 位)、GROUP_0_PINCFG_7_@0x47(8 位)、GROUP_0_PINCFG_8_@0x48(8 位)、GROUP_0_PINCFG_9_@0x49(8 位)、GROUP_0_PINCFG_10_@0x4A(8 位)、GROUP_0_PINCFG_11_@0x4B(8 位)、GROUP_0_PINCFG_12_@0x4C(8 位)、GROUP_0_PINCFG_13_@0x4D(8 位)、GROUP_0_PINCFG_14_@0x4E(8 位)、GROUP_0_PINCFG_15_@0x4F(8 位)、GROUP_0_PINCFG_16_@0x50(8 位)、GROUP_0_PINCFG_17_@0x51(8 位)、GROUP_0_PINCFG_18_@0x52(8 位)、GROUP_0_PINCFG_19_@0x53(8 位)、GROUP_0_PINCFG_20_@0x54(8 位)、GROUP_0_PINCFG_21_@0x55(8 位)、GROUP_0_PINCFG_22_@0x56(8 位)、GROUP_0_PINCFG_23_@0x57(8 位)、GROUP_0_PINCFG_24_@0x58(8 位)、GROUP_0_PINCFG_25_@0x59(8 位)、GROUP_0_PINCFG_26_@0x5A(8 位)、GROUP_0_PINCFG_27_@0x5B(8 位)、GROUP_0_PINCFG_28_@0x5C(8 位)、GROUP_0_PINCFG_29_@0x5D(8 位)、GROUP_0_PINCFG_30_@0x5E(8 位)、GROUP_0_PINCFG_31_@0x5F(8 位)、GROUP_1_PMUX_0_@0xB0(8 位)、GROUP_1_PMUX_1_@0xB1(8 位)、GROUP_1_PMUX_2_@0xB2(8 位)、GROUP_1_PMUX_3_@0xB3(8 位)、GROUP_1_PMUX_4_@0xB4(8 位)、GROUP_1_PMUX_5_@0xB5(8 位)、GROUP_1_PMUX_6_@0xB6(8 位)、GROUP_1_PMUX_7_@0xB7(8 位)、GROUP_1_PMUX_8_@0xB8(8 位)、GROUP_1_PMUX_9_@0xB9(8 位)、GROUP_1_PMUX_10_@0xBA(8 位)、GROUP_1_PMUX_11_@0xBB(8 位)、GROUP_1_PMUX_12_@0xBC(8 位)、GROUP_1_PMUX_13_@0xBD(8 位)、GROUP_1_PMUX_14_@0xBE(8 位)、GROUP_1_PMUX_15_@0xBF(8 位)、GROUP_1_PINCFG_0_@0xC0(8 位)、GROUP_1_PINCFG_1_@0xC1(8 位)、GROUP_1_PINCFG_2_@0xC2(8 位)、GROUP_1_PINCFG_3_@0xC3(8 位)、GROUP_1_PINCFG_4_@0xC4(8 位)、GROUP_1_PINCFG_5_@0xC5(8 位)、GROUP_1_PINCFG_6_@0xC6(8 位)、GROUP_1_PINCFG_7_@0xC7(8 位)、GROUP_1_PINCFG_8_@0xC8(8 位)、GROUP_1_PINCFG_9_@0xC9(8 位)、GROUP_1_PINCFG_10_@0xCA(8 位)、GROUP_1_PINCFG_11_@0xCB(8 位)、GROUP_1_PINCFG_12_@0xCC(8 位)、GROUP_1_PINCFG_13_@0xCD(8 位)、GROUP_1_PINCFG_14_@0xCE(8 位)、GROUP_1_PINCFG_15_@0xCF(8 位)、GROUP_1_PINCFG_16_@0xD0(8 位)、GROUP_1_PINCFG_17_@0xD1(8 位)、GROUP_1_PINCFG_18_@0xD2(8 位)、GROUP_1_PINCFG_19_@0xD3(8 位)、GROUP_1_PINCFG_20_@0xD4(8 位)、GROUP_1_PINCFG_21_@0xD5(8 位)、GROUP_1_PINCFG_22_@0xD6(8 位)、GROUP_1_PINCFG_23_@0xD7(8 位)、GROUP_1_PINCFG_24_@0xD8(8 位)、GROUP_1_PINCFG_25_@0xD9(8 位)、GROUP_1_PINCFG_26_@0xDA(8 位)、GROUP_1_PINCFG_27_@0xDB(8 位)、GROUP_1_PINCFG_28_@0xDC(8 位)、GROUP_1_PINCFG_29_@0xDD(8 位)、GROUP_1_PINCFG_30_@0xDE(8 位)、GROUP_1_PINCFG_31_@0xDF(8 位)、GROUP_2_PMUX_0_@0x130(8 位)、GROUP_2_PMUX_1_@0x131(8 位)、GROUP_2_PMUX_2_@0x132(8 位)、GROUP_2_PMUX_3_@0x133(8 位)、GROUP_2_PMUX_4_@0x134(8 位)、GROUP_2_PMUX_5_@0x135(8 位)、GROUP_2_PMUX_6_@0x136(8 位)、GROUP_2_PMUX_7_@0x137(8 位)、GROUP_2_PMUX_8_@0x138(8 位)、GROUP_2_PMUX_9_@0x139(8 位)、GROUP_2_PMUX_10_@0x13A(8 位)、GROUP_2_PMUX_11_@0x13B(8 位)、GROUP_2_PMUX_12_@0x13C(8 位)、GROUP_2_PMUX_13_@0x13D(8 位)、GROUP_2_PMUX_14_@0x13E(8 位)、GROUP_2_PMUX_15_@0x13F(8 位)、GROUP_2_PINCFG_0_@0x140(8 位)、GROUP_2_PINCFG_1_@0x141(8 位)、GROUP_2_PINCFG_2_@0x142(8 位)、GROUP_2_PINCFG_3_@0x143(8 位)、GROUP_2_PINCFG_4_@0x144(8 位)、GROUP_2_PINCFG_5_@0x145(8 位)、GROUP_2_PINCFG_6_@0x146(8 位)、GROUP_2_PINCFG_7_@0x147(8 位)、GROUP_2_PINCFG_8_@0x148(8 位)、GROUP_2_PINCFG_9_@0x149(8 位)、GROUP_2_PINCFG_10_@0x14A(8 位)、GROUP_2_PINCFG_11_@0x14B(8 位)、GROUP_2_PINCFG_12_@0x14C(8 位)、GROUP_2_PINCFG_13_@0x14D(8 位)、GROUP_2_PINCFG_14_@0x14E(8 位)、GROUP_2_PINCFG_15_@0x14F(8 位)、GROUP_2_PINCFG_16_@0x150(8 位)、GROUP_2_PINCFG_17_@0x151(8 位)、GROUP_2_PINCFG_18_@0x152(8 位)、GROUP_2_PINCFG_19_@0x153(8 位)、GROUP_2_PINCFG_20_@0x154(8 位)、GROUP_2_PINCFG_21_@0x155(8 位)、GROUP_2_PINCFG_22_@0x156(8 位)、GROUP_2_PINCFG_23_@0x157(8 位)、GROUP_2_PINCFG_24_@0x158(8 位)、GROUP_2_PINCFG_25_@0x159(8 位)、GROUP_2_PINCFG_26_@0x15A(8 位)、GROUP_2_PINCFG_27_@0x15B(8 位)、GROUP_2_PINCFG_28_@0x15C(8 位)、GROUP_2_PINCFG_29_@0x15D(8 位)、GROUP_2_PINCFG_30_@0x15E(8 位)、GROUP_2_PINCFG_31_@0x15F(8 位)、GROUP_3_PMUX_0_@0x1B0(8 位)、GROUP_3_PMUX_1_@0x1B1(8 位)、GROUP_3_PMUX_2_@0x1B2(8 位)、GROUP_3_PMUX_3_@0x1B3(8 位)、GROUP_3_PMUX_4_@0x1B4(8 位)、GROUP_3_PMUX_5_@0x1B5(8 位)、GROUP_3_PMUX_6_@0x1B6(8 位)、GROUP_3_PMUX_7_@0x1B7(8 位)、GROUP_3_PMUX_8_@0x1B8(8 位)、GROUP_3_PMUX_9_@0x1B9(8 位)、GROUP_3_PMUX_10_@0x1BA(8 位)、GROUP_3_PMUX_11_@0x1BB(8 位)、GROUP_3_PMUX_12_@0x1BC(8 位)、GROUP_3_PMUX_13_@0x1BD(8 位)、GROUP_3_PMUX_14_@0x1BE(8 位)、GROUP_3_PMUX_15_@0x1BF(8 位)、GROUP_3_PINCFG_0_@0x1C0(8 位)、GROUP_3_PINCFG_1_@0x1C1(8 位)、GROUP_3_PINCFG_2_@0x1C2(8 位)、GROUP_3_PINCFG_3_@0x1C3(8 位)、GROUP_3_PINCFG_4_@0x1C4(8 位)、GROUP_3_PINCFG_5_@0x1C5(8 位)、GROUP_3_PINCFG_6_@0x1C6(8 位)、GROUP_3_PINCFG_7_@0x1C7(8 位)、GROUP_3_PINCFG_8_@0x1C8(8 位)、GROUP_3_PINCFG_9_@0x1C9(8 位)、GROUP_3_PINCFG_10_@0x1CA(8 位)、GROUP_3_PINCFG_11_@0x1CB(8 位)、GROUP_3_PINCFG_12_@0x1CC(8 位)、GROUP_3_PINCFG_13_@0x1CD(8 位)、GROUP_3_PINCFG_14_@0x1CE(8 位)、GROUP_3_PINCFG_15_@0x1CF(8 位)、GROUP_3_PINCFG_16_@0x1D0(8 位)、GROUP_3_PINCFG_17_@0x1D1(8 位)、GROUP_3_PINCFG_18_@0x1D2(8 位)、GROUP_3_PINCFG_19_@0x1D3(8 位)、GROUP_3_PINCFG_20_@0x1D4(8 位)、GROUP_3_PINCFG_21_@0x1D5(8 位)、GROUP_3_PINCFG_22_@0x1D6(8 位)、GROUP_3_PINCFG_23_@0x1D7(8 位)、GROUP_3_PINCFG_24_@0x1D8(8 位)、GROUP_3_PINCFG_25_@0x1D9(8 位)、GROUP_3_PINCFG_26_@0x1DA(8 位)、GROUP_3_PINCFG_27_@0x1DB(8 位)、GROUP_3_PINCFG_28_@0x1DC(8 位)、GROUP_3_PINCFG_29_@0x1DD(8 位)、GROUP_3_PINCFG_30_@0x1DE(8 位)、GROUP_3_PINCFG_31_@0x1DF(8 位)
 */
#define ZL_PORT ((zl_port_t *)0x41008000u)
typedef struct {
  volatile uint32_t CTRLA;
  volatile uint32_t CTRLB;
  volatile uint32_t BAUD;
  volatile uint32_t RXDATA;
  volatile uint32_t TXDATA;
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t INSTRADDR;
  volatile uint32_t INSTRCTRL;
  volatile uint32_t INSTRFRAME;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t SCRAMBCTRL;
  volatile uint32_t SCRAMBKEY;
} zl_qspi_t;

#define ZL_QSPI ((zl_qspi_t *)0x42003400u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t ERRADDR;
} zl_ramecc_t;

/* RAMECC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   INTENCLR@0x0(8 位)、INTENSET@0x1(8 位)、INTFLAG@0x2(8 位)、STATUS@0x3(8 位)、DBGCTRL@0xF(8 位)
 */
#define ZL_RAMECC ((zl_ramecc_t *)0x41020000u)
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
    volatile uint32_t MODE0_COMP_0_;
    volatile uint32_t MODE2_ALARM0;
  };
  volatile uint32_t MODE0_COMP_1_;
  volatile uint32_t MODE2_ALARM1;
  volatile uint32_t RESERVED_2C[5];
  union {
    volatile uint32_t MODE0_GP_0_;
    volatile uint32_t MODE1_GP_0_;
    volatile uint32_t MODE2_GP_0_;
  };
  union {
    volatile uint32_t MODE0_GP_1_;
    volatile uint32_t MODE1_GP_1_;
    volatile uint32_t MODE2_GP_1_;
  };
  union {
    volatile uint32_t MODE0_GP_2_;
    volatile uint32_t MODE1_GP_2_;
    volatile uint32_t MODE2_GP_2_;
  };
  union {
    volatile uint32_t MODE0_GP_3_;
    volatile uint32_t MODE1_GP_3_;
    volatile uint32_t MODE2_GP_3_;
  };
  volatile uint32_t RESERVED_50[4];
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
    volatile uint32_t MODE0_BKUP_0_;
    volatile uint32_t MODE1_BKUP_0_;
    volatile uint32_t MODE2_BKUP_0_;
  };
  union {
    volatile uint32_t MODE0_BKUP_1_;
    volatile uint32_t MODE1_BKUP_1_;
    volatile uint32_t MODE2_BKUP_1_;
  };
  union {
    volatile uint32_t MODE0_BKUP_2_;
    volatile uint32_t MODE1_BKUP_2_;
    volatile uint32_t MODE2_BKUP_2_;
  };
  union {
    volatile uint32_t MODE0_BKUP_3_;
    volatile uint32_t MODE1_BKUP_3_;
    volatile uint32_t MODE2_BKUP_3_;
  };
  union {
    volatile uint32_t MODE0_BKUP_4_;
    volatile uint32_t MODE1_BKUP_4_;
    volatile uint32_t MODE2_BKUP_4_;
  };
  union {
    volatile uint32_t MODE0_BKUP_5_;
    volatile uint32_t MODE1_BKUP_5_;
    volatile uint32_t MODE2_BKUP_5_;
  };
  union {
    volatile uint32_t MODE0_BKUP_6_;
    volatile uint32_t MODE1_BKUP_6_;
    volatile uint32_t MODE2_BKUP_6_;
  };
  union {
    volatile uint32_t MODE0_BKUP_7_;
    volatile uint32_t MODE1_BKUP_7_;
    volatile uint32_t MODE2_BKUP_7_;
  };
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MODE0_CTRLA@0x0(16 位)、MODE1_CTRLA@0x0(16 位)、MODE2_CTRLA@0x0(16 位)、MODE0_CTRLB@0x2(16 位)、MODE1_CTRLB@0x2(16 位)、MODE2_CTRLB@0x2(16 位)、MODE0_INTENCLR@0x8(16 位)、MODE1_INTENCLR@0x8(16 位)、MODE2_INTENCLR@0x8(16 位)、MODE0_INTENSET@0xA(16 位)、MODE1_INTENSET@0xA(16 位)、MODE2_INTENSET@0xA(16 位)、MODE0_INTFLAG@0xC(16 位)、MODE1_INTFLAG@0xC(16 位)、MODE2_INTFLAG@0xC(16 位)、MODE0_DBGCTRL@0xE(8 位)、MODE1_DBGCTRL@0xE(8 位)、MODE2_DBGCTRL@0xE(8 位)、MODE0_FREQCORR@0x14(8 位)、MODE1_FREQCORR@0x14(8 位)、MODE2_FREQCORR@0x14(8 位)、MODE1_COUNT@0x18(16 位)、MODE1_PER@0x1C(16 位)、MODE1_COMP_0_@0x20(16 位)、MODE1_COMP_1_@0x22(16 位)、MODE1_COMP_2_@0x24(16 位)、MODE2_MASK0@0x24(8 位)、MODE1_COMP_3_@0x26(16 位)、MODE2_MASK1@0x2C(8 位)
 */
#define ZL_RTC ((zl_rtc_t *)0x40002400u)
typedef struct {
  union {
    volatile uint32_t SSAR;
    volatile uint32_t SSAR_CMD23_MODE;
  };
  volatile uint32_t RESERVED_4;
  volatile uint32_t ARG1R;
  volatile uint32_t RESERVED_C;
  volatile uint32_t RR_0_;
  volatile uint32_t RR_1_;
  volatile uint32_t RR_2_;
  volatile uint32_t RR_3_;
  volatile uint32_t BDPR;
  volatile uint32_t PSR;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t CA0R;
  volatile uint32_t CA1R;
  volatile uint32_t MCCAR;
  volatile uint32_t RESERVED_4C[3];
  volatile uint32_t ASAR_0_;
  volatile uint32_t RESERVED_5C[107];
  volatile uint32_t ACR;
  volatile uint32_t CC2R;
  volatile uint32_t RESERVED_210[8];
  volatile uint32_t CACR;
} zl_sdhc0_t;

/* SDHC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BSR@0x4(16 位)、BCR@0x6(16 位)、TMR@0xC(16 位)、CR@0xE(16 位)、HC1R@0x28(8 位)、HC1R_EMMC_MODE@0x28(8 位)、PCR@0x29(8 位)、BGCR@0x2A(8 位)、BGCR_EMMC_MODE@0x2A(8 位)、WCR@0x2B(8 位)、CCR@0x2C(16 位)、TCR@0x2E(8 位)、SRR@0x2F(8 位)、NISTR@0x30(16 位)、NISTR_EMMC_MODE@0x30(16 位)、EISTR@0x32(16 位)、EISTR_EMMC_MODE@0x32(16 位)、NISTER@0x34(16 位)、NISTER_EMMC_MODE@0x34(16 位)、EISTER@0x36(16 位)、EISTER_EMMC_MODE@0x36(16 位)、NISIER@0x38(16 位)、NISIER_EMMC_MODE@0x38(16 位)、EISIER@0x3A(16 位)、EISIER_EMMC_MODE@0x3A(16 位)、ACESR@0x3C(16 位)、HC2R@0x3E(16 位)、HC2R_EMMC_MODE@0x3E(16 位)、FERACES@0x50(16 位)、FEREIS@0x52(16 位)、AESR@0x54(8 位)、PVR_0_@0x60(16 位)、PVR_1_@0x62(16 位)、PVR_2_@0x64(16 位)、PVR_3_@0x66(16 位)、PVR_4_@0x68(16 位)、PVR_5_@0x6A(16 位)、PVR_6_@0x6C(16 位)、PVR_7_@0x6E(16 位)、SISR@0xFC(16 位)、HCVR@0xFE(16 位)、MC1R@0x204(8 位)、MC2R@0x205(8 位)、DBGR@0x234(8 位)
 */
#define ZL_SDHC0 ((zl_sdhc0_t *)0x45000000u)
#define ZL_SDHC1 ((zl_sdhc0_t *)0x46000000u)
typedef struct {
  union {
    volatile uint32_t I2CM_CTRLA;
    volatile uint32_t I2CS_CTRLA;
    volatile uint32_t SPIS_CTRLA;
    volatile uint32_t SPIM_CTRLA;
    volatile uint32_t USART_EXT_CTRLA;
    volatile uint32_t USART_INT_CTRLA;
  };
  union {
    volatile uint32_t I2CM_CTRLB;
    volatile uint32_t I2CS_CTRLB;
    volatile uint32_t SPIS_CTRLB;
    volatile uint32_t SPIM_CTRLB;
    volatile uint32_t USART_EXT_CTRLB;
    volatile uint32_t USART_INT_CTRLB;
  };
  union {
    volatile uint32_t I2CM_CTRLC;
    volatile uint32_t I2CS_CTRLC;
    volatile uint32_t SPIS_CTRLC;
    volatile uint32_t SPIM_CTRLC;
    volatile uint32_t USART_EXT_CTRLC;
    volatile uint32_t USART_INT_CTRLC;
  };
  volatile uint32_t I2CM_BAUD;
  volatile uint32_t RESERVED_10[3];
  union {
    volatile uint32_t I2CM_SYNCBUSY;
    volatile uint32_t I2CS_SYNCBUSY;
    volatile uint32_t SPIS_SYNCBUSY;
    volatile uint32_t SPIM_SYNCBUSY;
    volatile uint32_t USART_EXT_SYNCBUSY;
    volatile uint32_t USART_INT_SYNCBUSY;
  };
  volatile uint32_t RESERVED_20;
  union {
    volatile uint32_t I2CM_ADDR;
    volatile uint32_t I2CS_ADDR;
    volatile uint32_t SPIS_ADDR;
    volatile uint32_t SPIM_ADDR;
  };
  union {
    volatile uint32_t I2CS_DATA;
    volatile uint32_t SPIS_DATA;
    volatile uint32_t SPIM_DATA;
    volatile uint32_t USART_EXT_DATA;
    volatile uint32_t USART_INT_DATA;
  };
} zl_sercom0_t;

/* SERCOM0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPIS_BAUD@0xC(8 位)、SPIM_BAUD@0xC(8 位)、USART_EXT_BAUD@0xC(16 位)、USART_EXT_BAUD_FRAC_MODE@0xC(16 位)、USART_EXT_BAUD_FRACFP_MODE@0xC(16 位)、USART_EXT_BAUD_USARTFP_MODE@0xC(16 位)、USART_INT_BAUD@0xC(16 位)、USART_INT_BAUD_FRAC_MODE@0xC(16 位)、USART_INT_BAUD_FRACFP_MODE@0xC(16 位)、USART_INT_BAUD_USARTFP_MODE@0xC(16 位)、USART_EXT_RXPL@0xE(8 位)、USART_INT_RXPL@0xE(8 位)、I2CM_INTENCLR@0x14(8 位)、I2CS_INTENCLR@0x14(8 位)、SPIS_INTENCLR@0x14(8 位)、SPIM_INTENCLR@0x14(8 位)、USART_EXT_INTENCLR@0x14(8 位)、USART_INT_INTENCLR@0x14(8 位)、I2CM_INTENSET@0x16(8 位)、I2CS_INTENSET@0x16(8 位)、SPIS_INTENSET@0x16(8 位)、SPIM_INTENSET@0x16(8 位)、USART_EXT_INTENSET@0x16(8 位)、USART_INT_INTENSET@0x16(8 位)、I2CM_INTFLAG@0x18(8 位)、I2CS_INTFLAG@0x18(8 位)、SPIS_INTFLAG@0x18(8 位)、SPIM_INTFLAG@0x18(8 位)、USART_EXT_INTFLAG@0x18(8 位)、USART_INT_INTFLAG@0x18(8 位)、I2CM_STATUS@0x1A(16 位)、I2CS_STATUS@0x1A(16 位)、SPIS_STATUS@0x1A(16 位)、SPIM_STATUS@0x1A(16 位)、USART_EXT_STATUS@0x1A(16 位)、USART_INT_STATUS@0x1A(16 位)、USART_EXT_RXERRCNT@0x20(8 位)、USART_INT_RXERRCNT@0x20(8 位)、I2CS_LENGTH@0x22(16 位)、SPIS_LENGTH@0x22(16 位)、SPIM_LENGTH@0x22(16 位)、USART_EXT_LENGTH@0x22(16 位)、USART_INT_LENGTH@0x22(16 位)、I2CM_DATA@0x28(8 位)、I2CM_DBGCTRL@0x30(8 位)、SPIS_DBGCTRL@0x30(8 位)、SPIM_DBGCTRL@0x30(8 位)、USART_EXT_DBGCTRL@0x30(8 位)、USART_INT_DBGCTRL@0x30(8 位)
 */
#define ZL_SERCOM0 ((zl_sercom0_t *)0x40003000u)
#define ZL_SERCOM1 ((zl_sercom0_t *)0x40003400u)
#define ZL_SERCOM2 ((zl_sercom0_t *)0x41012000u)
#define ZL_SERCOM3 ((zl_sercom0_t *)0x41014000u)
#define ZL_SERCOM4 ((zl_sercom0_t *)0x43000000u)
#define ZL_SERCOM5 ((zl_sercom0_t *)0x43000400u)
#define ZL_SERCOM6 ((zl_sercom0_t *)0x43000800u)
#define ZL_SERCOM7 ((zl_sercom0_t *)0x43000C00u)
typedef struct {
  volatile uint32_t INTENCLR;
  volatile uint32_t INTENSET;
  volatile uint32_t INTFLAG;
  volatile uint32_t STATUS;
  volatile uint32_t BOD33;
  volatile uint32_t RESERVED_14;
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
  volatile uint32_t COUNT32_CC_0_;
  volatile uint32_t COUNT32_CC_1_;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t COUNT32_CCBUF_0_;
  volatile uint32_t COUNT32_CCBUF_1_;
} zl_tc0_t;

/* TC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   COUNT8_CTRLBCLR@0x4(8 位)、COUNT16_CTRLBCLR@0x4(8 位)、COUNT32_CTRLBCLR@0x4(8 位)、COUNT8_CTRLBSET@0x5(8 位)、COUNT16_CTRLBSET@0x5(8 位)、COUNT32_CTRLBSET@0x5(8 位)、COUNT8_EVCTRL@0x6(16 位)、COUNT16_EVCTRL@0x6(16 位)、COUNT32_EVCTRL@0x6(16 位)、COUNT8_INTENCLR@0x8(8 位)、COUNT16_INTENCLR@0x8(8 位)、COUNT32_INTENCLR@0x8(8 位)、COUNT8_INTENSET@0x9(8 位)、COUNT16_INTENSET@0x9(8 位)、COUNT32_INTENSET@0x9(8 位)、COUNT8_INTFLAG@0xA(8 位)、COUNT16_INTFLAG@0xA(8 位)、COUNT32_INTFLAG@0xA(8 位)、COUNT8_STATUS@0xB(8 位)、COUNT16_STATUS@0xB(8 位)、COUNT32_STATUS@0xB(8 位)、COUNT8_WAVE@0xC(8 位)、COUNT16_WAVE@0xC(8 位)、COUNT32_WAVE@0xC(8 位)、COUNT8_DRVCTRL@0xD(8 位)、COUNT16_DRVCTRL@0xD(8 位)、COUNT32_DRVCTRL@0xD(8 位)、COUNT8_DBGCTRL@0xF(8 位)、COUNT16_DBGCTRL@0xF(8 位)、COUNT32_DBGCTRL@0xF(8 位)、COUNT8_COUNT@0x14(8 位)、COUNT16_COUNT@0x14(16 位)、COUNT8_PER@0x1B(8 位)、COUNT8_CC_0_@0x1C(8 位)、COUNT16_CC_0_@0x1C(16 位)、COUNT8_CC_1_@0x1D(8 位)、COUNT16_CC_1_@0x1E(16 位)、COUNT8_PERBUF@0x2F(8 位)、COUNT8_CCBUF_0_@0x30(8 位)、COUNT16_CCBUF_0_@0x30(16 位)、COUNT8_CCBUF_1_@0x31(8 位)、COUNT16_CCBUF_1_@0x32(16 位)
 */
#define ZL_TC0 ((zl_tc0_t *)0x40003800u)
#define ZL_TC1 ((zl_tc0_t *)0x40003C00u)
#define ZL_TC2 ((zl_tc0_t *)0x4101A000u)
#define ZL_TC3 ((zl_tc0_t *)0x4101C000u)
#define ZL_TC4 ((zl_tc0_t *)0x42001400u)
#define ZL_TC5 ((zl_tc0_t *)0x42001800u)
#define ZL_TC6 ((zl_tc0_t *)0x43001400u)
#define ZL_TC7 ((zl_tc0_t *)0x43001800u)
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
    volatile uint32_t COUNT_DITH4_MODE;
    volatile uint32_t COUNT_DITH5_MODE;
    volatile uint32_t COUNT_DITH6_MODE;
  };
  volatile uint32_t RESERVED_38;
  volatile uint32_t WAVE;
  union {
    volatile uint32_t PER;
    volatile uint32_t PER_DITH4_MODE;
    volatile uint32_t PER_DITH5_MODE;
    volatile uint32_t PER_DITH6_MODE;
  };
  union {
    volatile uint32_t CC_0_;
    volatile uint32_t CC_DITH4_MODE_0_;
    volatile uint32_t CC_DITH5_MODE_0_;
    volatile uint32_t CC_DITH6_MODE_0_;
  };
  union {
    volatile uint32_t CC_1_;
    volatile uint32_t CC_DITH4_MODE_1_;
    volatile uint32_t CC_DITH5_MODE_1_;
    volatile uint32_t CC_DITH6_MODE_1_;
  };
  union {
    volatile uint32_t CC_2_;
    volatile uint32_t CC_DITH4_MODE_2_;
    volatile uint32_t CC_DITH5_MODE_2_;
    volatile uint32_t CC_DITH6_MODE_2_;
  };
  union {
    volatile uint32_t CC_3_;
    volatile uint32_t CC_DITH4_MODE_3_;
    volatile uint32_t CC_DITH5_MODE_3_;
    volatile uint32_t CC_DITH6_MODE_3_;
  };
  union {
    volatile uint32_t CC_4_;
    volatile uint32_t CC_DITH4_MODE_4_;
    volatile uint32_t CC_DITH5_MODE_4_;
    volatile uint32_t CC_DITH6_MODE_4_;
  };
  union {
    volatile uint32_t CC_5_;
    volatile uint32_t CC_DITH4_MODE_5_;
    volatile uint32_t CC_DITH5_MODE_5_;
    volatile uint32_t CC_DITH6_MODE_5_;
  };
  volatile uint32_t RESERVED_5C[4];
  union {
    volatile uint32_t PERBUF;
    volatile uint32_t PERBUF_DITH4_MODE;
    volatile uint32_t PERBUF_DITH5_MODE;
    volatile uint32_t PERBUF_DITH6_MODE;
  };
  union {
    volatile uint32_t CCBUF_0_;
    volatile uint32_t CCBUF_DITH4_MODE_0_;
    volatile uint32_t CCBUF_DITH5_MODE_0_;
    volatile uint32_t CCBUF_DITH6_MODE_0_;
  };
  union {
    volatile uint32_t CCBUF_1_;
    volatile uint32_t CCBUF_DITH4_MODE_1_;
    volatile uint32_t CCBUF_DITH5_MODE_1_;
    volatile uint32_t CCBUF_DITH6_MODE_1_;
  };
  union {
    volatile uint32_t CCBUF_2_;
    volatile uint32_t CCBUF_DITH4_MODE_2_;
    volatile uint32_t CCBUF_DITH5_MODE_2_;
    volatile uint32_t CCBUF_DITH6_MODE_2_;
  };
  union {
    volatile uint32_t CCBUF_3_;
    volatile uint32_t CCBUF_DITH4_MODE_3_;
    volatile uint32_t CCBUF_DITH5_MODE_3_;
    volatile uint32_t CCBUF_DITH6_MODE_3_;
  };
  union {
    volatile uint32_t CCBUF_4_;
    volatile uint32_t CCBUF_DITH4_MODE_4_;
    volatile uint32_t CCBUF_DITH5_MODE_4_;
    volatile uint32_t CCBUF_DITH6_MODE_4_;
  };
  union {
    volatile uint32_t CCBUF_5_;
    volatile uint32_t CCBUF_DITH4_MODE_5_;
    volatile uint32_t CCBUF_DITH5_MODE_5_;
    volatile uint32_t CCBUF_DITH6_MODE_5_;
  };
} zl_tcc0_t;

/* TCC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRLBCLR@0x4(8 位)、CTRLBSET@0x5(8 位)、DBGCTRL@0x1E(8 位)、PATT@0x38(16 位)、PATTBUF@0x64(16 位)
 */
#define ZL_TCC0 ((zl_tcc0_t *)0x41016000u)
#define ZL_TCC1 ((zl_tcc0_t *)0x41018000u)
#define ZL_TCC2 ((zl_tcc0_t *)0x42000C00u)
#define ZL_TCC3 ((zl_tcc0_t *)0x42001000u)
#define ZL_TCC4 ((zl_tcc0_t *)0x43001000u)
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
  volatile uint32_t DCRDR;
  volatile uint32_t DEMCR;
} zl_coredebug_t;

#define ZL_CoreDebug ((zl_coredebug_t *)0xE000EDF0u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t CYCCNT;
  volatile uint32_t CPICNT;
  volatile uint32_t EXCCNT;
  volatile uint32_t SLEEPCNT;
  volatile uint32_t LSUCNT;
  volatile uint32_t FOLDCNT;
  volatile uint32_t PCSR;
  volatile uint32_t COMP0;
  volatile uint32_t MASK0;
  volatile uint32_t FUNCTION0;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t COMP1;
  volatile uint32_t MASK1;
  volatile uint32_t FUNCTION1;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t COMP2;
  volatile uint32_t MASK2;
  volatile uint32_t FUNCTION2;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t COMP3;
  volatile uint32_t MASK3;
  volatile uint32_t FUNCTION3;
} zl_dwt_t;

#define ZL_DWT ((zl_dwt_t *)0xE0001000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CCR;
  volatile uint32_t TRIGGER;
  volatile uint32_t RESERVED_C;
  volatile uint32_t SR;
  volatile uint32_t SCR;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t TEEVR;
  volatile uint32_t TECR1;
  volatile uint32_t FFLR;
  volatile uint32_t RESERVED_2C[69];
  volatile uint32_t CNTRLDVR1;
  volatile uint32_t RESERVED_144[39];
  volatile uint32_t SYNCFR;
  volatile uint32_t IDR;
  volatile uint32_t CCER;
  volatile uint32_t RESERVED_1EC;
  volatile uint32_t TESSEICR;
  volatile uint32_t RESERVED_1F4;
  volatile uint32_t TSEVT;
  volatile uint32_t RESERVED_1FC;
  volatile uint32_t TRACEIDR;
  volatile uint32_t RESERVED_204;
  volatile uint32_t IDR2;
  volatile uint32_t RESERVED_20C[66];
  volatile uint32_t PDSR;
  volatile uint32_t RESERVED_318[754];
  volatile uint32_t ITMISCIN;
  volatile uint32_t RESERVED_EE4;
  volatile uint32_t ITTRIGOUT;
  volatile uint32_t RESERVED_EEC;
  volatile uint32_t ITATBCTR2;
  volatile uint32_t RESERVED_EF4;
  volatile uint32_t ITATBCTR0;
  volatile uint32_t RESERVED_EFC;
  volatile uint32_t ITCTRL;
  volatile uint32_t RESERVED_F04[39];
  volatile uint32_t CLAIMSET;
  volatile uint32_t CLAIMCLR;
  volatile uint32_t RESERVED_FA8[2];
  volatile uint32_t LAR;
  volatile uint32_t LSR;
  volatile uint32_t AUTHSTATUS;
  volatile uint32_t RESERVED_FBC[4];
  volatile uint32_t DEVTYPE;
  volatile uint32_t PIDR4;
  volatile uint32_t PIDR5;
  volatile uint32_t PIDR6;
  volatile uint32_t PIDR7;
  volatile uint32_t PIDR0;
  volatile uint32_t PIDR1;
  volatile uint32_t PIDR2;
  volatile uint32_t PIDR3;
  volatile uint32_t CIDR0;
  volatile uint32_t CIDR1;
  volatile uint32_t CIDR2;
  volatile uint32_t CIDR3;
} zl_etm_t;

#define ZL_ETM ((zl_etm_t *)0xE0041000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t FPCCR;
  volatile uint32_t FPCAR;
  volatile uint32_t FPDSCR;
  volatile uint32_t MVFR0;
  volatile uint32_t MVFR1;
} zl_fpu_t;

#define ZL_FPU ((zl_fpu_t *)0xE000EF30u)
typedef struct {
  union {
    volatile uint32_t PORT_WORD_MODE_0_;
    volatile uint32_t PORT_BYTE_MODE_0_;
    volatile uint32_t PORT_HWORD_MODE_0_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_1_;
    volatile uint32_t PORT_BYTE_MODE_1_;
    volatile uint32_t PORT_HWORD_MODE_1_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_2_;
    volatile uint32_t PORT_BYTE_MODE_2_;
    volatile uint32_t PORT_HWORD_MODE_2_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_3_;
    volatile uint32_t PORT_BYTE_MODE_3_;
    volatile uint32_t PORT_HWORD_MODE_3_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_4_;
    volatile uint32_t PORT_BYTE_MODE_4_;
    volatile uint32_t PORT_HWORD_MODE_4_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_5_;
    volatile uint32_t PORT_BYTE_MODE_5_;
    volatile uint32_t PORT_HWORD_MODE_5_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_6_;
    volatile uint32_t PORT_BYTE_MODE_6_;
    volatile uint32_t PORT_HWORD_MODE_6_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_7_;
    volatile uint32_t PORT_BYTE_MODE_7_;
    volatile uint32_t PORT_HWORD_MODE_7_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_8_;
    volatile uint32_t PORT_BYTE_MODE_8_;
    volatile uint32_t PORT_HWORD_MODE_8_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_9_;
    volatile uint32_t PORT_BYTE_MODE_9_;
    volatile uint32_t PORT_HWORD_MODE_9_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_10_;
    volatile uint32_t PORT_BYTE_MODE_10_;
    volatile uint32_t PORT_HWORD_MODE_10_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_11_;
    volatile uint32_t PORT_BYTE_MODE_11_;
    volatile uint32_t PORT_HWORD_MODE_11_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_12_;
    volatile uint32_t PORT_BYTE_MODE_12_;
    volatile uint32_t PORT_HWORD_MODE_12_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_13_;
    volatile uint32_t PORT_BYTE_MODE_13_;
    volatile uint32_t PORT_HWORD_MODE_13_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_14_;
    volatile uint32_t PORT_BYTE_MODE_14_;
    volatile uint32_t PORT_HWORD_MODE_14_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_15_;
    volatile uint32_t PORT_BYTE_MODE_15_;
    volatile uint32_t PORT_HWORD_MODE_15_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_16_;
    volatile uint32_t PORT_BYTE_MODE_16_;
    volatile uint32_t PORT_HWORD_MODE_16_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_17_;
    volatile uint32_t PORT_BYTE_MODE_17_;
    volatile uint32_t PORT_HWORD_MODE_17_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_18_;
    volatile uint32_t PORT_BYTE_MODE_18_;
    volatile uint32_t PORT_HWORD_MODE_18_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_19_;
    volatile uint32_t PORT_BYTE_MODE_19_;
    volatile uint32_t PORT_HWORD_MODE_19_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_20_;
    volatile uint32_t PORT_BYTE_MODE_20_;
    volatile uint32_t PORT_HWORD_MODE_20_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_21_;
    volatile uint32_t PORT_BYTE_MODE_21_;
    volatile uint32_t PORT_HWORD_MODE_21_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_22_;
    volatile uint32_t PORT_BYTE_MODE_22_;
    volatile uint32_t PORT_HWORD_MODE_22_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_23_;
    volatile uint32_t PORT_BYTE_MODE_23_;
    volatile uint32_t PORT_HWORD_MODE_23_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_24_;
    volatile uint32_t PORT_BYTE_MODE_24_;
    volatile uint32_t PORT_HWORD_MODE_24_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_25_;
    volatile uint32_t PORT_BYTE_MODE_25_;
    volatile uint32_t PORT_HWORD_MODE_25_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_26_;
    volatile uint32_t PORT_BYTE_MODE_26_;
    volatile uint32_t PORT_HWORD_MODE_26_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_27_;
    volatile uint32_t PORT_BYTE_MODE_27_;
    volatile uint32_t PORT_HWORD_MODE_27_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_28_;
    volatile uint32_t PORT_BYTE_MODE_28_;
    volatile uint32_t PORT_HWORD_MODE_28_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_29_;
    volatile uint32_t PORT_BYTE_MODE_29_;
    volatile uint32_t PORT_HWORD_MODE_29_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_30_;
    volatile uint32_t PORT_BYTE_MODE_30_;
    volatile uint32_t PORT_HWORD_MODE_30_;
  };
  union {
    volatile uint32_t PORT_WORD_MODE_31_;
    volatile uint32_t PORT_BYTE_MODE_31_;
    volatile uint32_t PORT_HWORD_MODE_31_;
  };
  volatile uint32_t RESERVED_80[864];
  volatile uint32_t TER;
  volatile uint32_t RESERVED_E04[15];
  volatile uint32_t TPR;
  volatile uint32_t RESERVED_E44[15];
  volatile uint32_t TCR;
  volatile uint32_t RESERVED_E84[29];
  volatile uint32_t IWR;
  volatile uint32_t IRR;
} zl_itm_t;

#define ZL_ITM ((zl_itm_t *)0xE0000000u)
typedef struct {
  volatile uint32_t TYPE;
  volatile uint32_t CTRL;
  volatile uint32_t RNR;
  volatile uint32_t RBAR;
  volatile uint32_t RASR;
  volatile uint32_t RBAR_A1;
  volatile uint32_t RASR_A1;
  volatile uint32_t RBAR_A2;
  volatile uint32_t RASR_A2;
  volatile uint32_t RBAR_A3;
  volatile uint32_t RASR_A3;
} zl_mpu_t;

#define ZL_MPU ((zl_mpu_t *)0xE000ED90u)
typedef struct {
  volatile uint32_t ISER_0_;
  volatile uint32_t ISER_1_;
  volatile uint32_t ISER_2_;
  volatile uint32_t ISER_3_;
  volatile uint32_t ISER_4_;
  volatile uint32_t RESERVED_14[27];
  volatile uint32_t ICER_0_;
  volatile uint32_t ICER_1_;
  volatile uint32_t ICER_2_;
  volatile uint32_t ICER_3_;
  volatile uint32_t ICER_4_;
  volatile uint32_t RESERVED_94[27];
  volatile uint32_t ISPR_0_;
  volatile uint32_t ISPR_1_;
  volatile uint32_t ISPR_2_;
  volatile uint32_t ISPR_3_;
  volatile uint32_t ISPR_4_;
  volatile uint32_t RESERVED_114[27];
  volatile uint32_t ICPR_0_;
  volatile uint32_t ICPR_1_;
  volatile uint32_t ICPR_2_;
  volatile uint32_t ICPR_3_;
  volatile uint32_t ICPR_4_;
  volatile uint32_t RESERVED_194[27];
  volatile uint32_t IABR_0_;
  volatile uint32_t IABR_1_;
  volatile uint32_t IABR_2_;
  volatile uint32_t IABR_3_;
  volatile uint32_t IABR_4_;
  volatile uint32_t RESERVED_214[763];
  volatile uint32_t STIR;
} zl_nvic_t;

/* NVIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IP_0_@0x300(8 位)、IP_1_@0x301(8 位)、IP_2_@0x302(8 位)、IP_3_@0x303(8 位)、IP_4_@0x304(8 位)、IP_5_@0x305(8 位)、IP_6_@0x306(8 位)、IP_7_@0x307(8 位)、IP_8_@0x308(8 位)、IP_9_@0x309(8 位)、IP_10_@0x30A(8 位)、IP_11_@0x30B(8 位)、IP_12_@0x30C(8 位)、IP_13_@0x30D(8 位)、IP_14_@0x30E(8 位)、IP_15_@0x30F(8 位)、IP_16_@0x310(8 位)、IP_17_@0x311(8 位)、IP_18_@0x312(8 位)、IP_19_@0x313(8 位)、IP_20_@0x314(8 位)、IP_21_@0x315(8 位)、IP_22_@0x316(8 位)、IP_23_@0x317(8 位)、IP_24_@0x318(8 位)、IP_25_@0x319(8 位)、IP_26_@0x31A(8 位)、IP_27_@0x31B(8 位)、IP_28_@0x31C(8 位)、IP_29_@0x31D(8 位)、IP_30_@0x31E(8 位)、IP_31_@0x31F(8 位)、IP_32_@0x320(8 位)、IP_33_@0x321(8 位)、IP_34_@0x322(8 位)
 */
#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RVR;
  volatile uint32_t CVR;
  volatile uint32_t CALIB;
} zl_systick_t;

#define ZL_SysTick ((zl_systick_t *)0xE000E010u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t ICTR;
  volatile uint32_t ACTLR;
  volatile uint32_t RESERVED_C[829];
  volatile uint32_t CPUID;
  volatile uint32_t ICSR;
  volatile uint32_t VTOR;
  volatile uint32_t AIRCR;
  volatile uint32_t SCR;
  volatile uint32_t CCR;
  volatile uint32_t SHPR1;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
  volatile uint32_t SHCSR;
  volatile uint32_t CFSR;
  volatile uint32_t HFSR;
  volatile uint32_t DFSR;
  volatile uint32_t MMFAR;
  volatile uint32_t BFAR;
  volatile uint32_t AFSR;
  volatile uint32_t PFR_0_;
  volatile uint32_t PFR_1_;
  volatile uint32_t DFR;
  volatile uint32_t ADR;
  volatile uint32_t MMFR_0_;
  volatile uint32_t MMFR_1_;
  volatile uint32_t MMFR_2_;
  volatile uint32_t MMFR_3_;
  volatile uint32_t ISAR_0_;
  volatile uint32_t ISAR_1_;
  volatile uint32_t ISAR_2_;
  volatile uint32_t ISAR_3_;
  volatile uint32_t ISAR_4_;
  volatile uint32_t RESERVED_D74[5];
  volatile uint32_t CPACR;
} zl_systemcontrol_t;

#define ZL_SystemControl ((zl_systemcontrol_t *)0xE000E000u)
typedef struct {
  volatile uint32_t SSPSR;
  volatile uint32_t CSPSR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t ACPR;
  volatile uint32_t RESERVED_14[55];
  volatile uint32_t SPPR;
  volatile uint32_t RESERVED_F4[131];
  volatile uint32_t FFSR;
  volatile uint32_t FFCR;
  volatile uint32_t FSCR;
  volatile uint32_t RESERVED_30C[759];
  volatile uint32_t TRIGGER;
  volatile uint32_t FIFO0;
  volatile uint32_t ITATBCTR2;
  volatile uint32_t RESERVED_EF4;
  volatile uint32_t ITATBCTR0;
  volatile uint32_t FIFO1;
  volatile uint32_t ITCTRL;
  volatile uint32_t RESERVED_F04[39];
  volatile uint32_t CLAIMSET;
  volatile uint32_t CLAIMCLR;
  volatile uint32_t RESERVED_FA8[8];
  volatile uint32_t DEVID;
  volatile uint32_t DEVTYPE;
} zl_tpi_t;

#define ZL_TPI ((zl_tpi_t *)0xE0040000u)

#endif /* ZL_CHIP_REGISTERS_H */
