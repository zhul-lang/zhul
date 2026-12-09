/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：R7FA2A1AB（CPU CM23，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0;
} zl_acmphs0_t;

/* ACMPHS0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CMPCTL@0x0(8 位)、CMPSEL0@0x4(8 位)、CMPSEL1@0x8(8 位)、CMPMON@0xC(8 位)、CPIOC@0x10(8 位)
 */
#define ZL_ACMPHS0 ((zl_acmphs0_t *)0x40085000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_acmplp_t;

/* ACMPLP：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   COMPMDR@0x0(8 位)、COMPFIR@0x1(8 位)、COMPOCR@0x2(8 位)、COMPSEL0@0x4(8 位)、COMPSEL1@0x5(8 位)
 */
#define ZL_ACMPLP ((zl_acmplp_t *)0x40085E00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_adc160_t;

/* ADC160：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ADCSR@0x0(16 位)、ADANSA0@0x4(16 位)、ADANSA1@0x6(16 位)、ADADS0@0x8(16 位)、ADADS1@0xA(16 位)、ADADC@0xC(8 位)、ADCER@0xE(16 位)、ADSTRGR@0x10(16 位)、ADEXICR@0x12(16 位)、ADANSB0@0x14(16 位)、ADANSB1@0x16(16 位)、ADDBLDR@0x18(16 位)、ADTSDR@0x1A(16 位)、ADOCDR@0x1C(16 位)、ADDR0@0x20(16 位)、ADDR1@0x22(16 位)、ADDR2@0x24(16 位)、ADDR3@0x26(16 位)、ADDR4@0x28(16 位)、ADDR5@0x2A(16 位)、ADDR6@0x2C(16 位)、ADDR7@0x2E(16 位)、ADDR8@0x30(16 位)、ADDR16@0x40(16 位)、ADDR17@0x42(16 位)、ADDR18@0x44(16 位)、ADDR19@0x46(16 位)、ADDR20@0x48(16 位)、ADDR21@0x4A(16 位)、ADDR22@0x4C(16 位)、ADDR23@0x4E(16 位)、ADDR24@0x50(16 位)、ADDISCR@0x7A(8 位)、ADICR@0x7D(8 位)、ADGSPCR@0x80(16 位)、ADDBLDRA@0x84(16 位)、ADDBLDRB@0x86(16 位)、ADWINMON@0x8C(8 位)、ADCMPCR@0x90(16 位)、ADCMPANSER@0x92(8 位)、ADCMPLER@0x93(8 位)、ADCMPANSR0@0x94(16 位)、ADCMPANSR1@0x96(16 位)、ADCMPLR0@0x98(16 位)、ADCMPLR1@0x9A(16 位)、ADCMPDR0@0x9C(16 位)、ADCMPDR1@0x9E(16 位)、ADCMPSR0@0xA0(16 位)、ADCMPSR1@0xA2(16 位)、ADCMPSER@0xA4(8 位)、ADCMPBNSR@0xA6(8 位)、ADWINLLB@0xA8(16 位)、ADWINULB@0xAA(16 位)、ADCMPBSR@0xAC(8 位)、ADSSTRL@0xDD(8 位)、ADSSTRT@0xDE(8 位)、ADSSTRO@0xDF(8 位)、ADSSTR00@0xE0(8 位)、ADSSTR01@0xE1(8 位)、ADSSTR02@0xE2(8 位)、ADSSTR03@0xE3(8 位)、ADSSTR04@0xE4(8 位)、ADSSTR05@0xE5(8 位)、ADSSTR06@0xE6(8 位)、ADSSTR07@0xE7(8 位)、ADSSTR08@0xE8(8 位)、ADANIM@0xF0(16 位)、ADCALEXE@0xF2(8 位)、VREFAMPCNT@0xF4(8 位)、ADRD@0xF8(16 位)、ADRST@0xFA(8 位)
 */
#define ZL_ADC160 ((zl_adc160_t *)0x4005C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ctsu_t;

/* CTSU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTSUCR0@0x0(8 位)、CTSUCR1@0x1(8 位)、CTSUSDPRS@0x2(8 位)、CTSUSST@0x3(8 位)、CTSUMCH0@0x4(8 位)、CTSUMCH1@0x5(8 位)、CTSUCHAC0@0x6(8 位)、CTSUCHAC1@0x7(8 位)、CTSUCHAC2@0x8(8 位)、CTSUCHAC3@0x9(8 位)、CTSUCHTRC0@0xB(8 位)、CTSUCHTRC1@0xC(8 位)、CTSUCHTRC2@0xD(8 位)、CTSUCHTRC3@0xE(8 位)、CTSUDCLKC@0x10(8 位)、CTSUST@0x11(8 位)、CTSUSSC@0x12(16 位)、CTSUSO0@0x14(16 位)、CTSUSO1@0x16(16 位)、CTSUSC@0x18(16 位)、CTSURC@0x1A(16 位)、CTSUERRS@0x1C(16 位)
 */
#define ZL_CTSU ((zl_ctsu_t *)0x40081000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_opamp_t;

/* OPAMP：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   AMPMC@0x0(8 位)、AMPTRM@0x1(8 位)、AMPTRS@0x2(8 位)、AMPC@0x3(8 位)、AMPMON@0x4(8 位)、AMP0OS@0x6(8 位)、AMP0MS@0x7(8 位)、AMP0PS@0x8(8 位)、AMP1MS@0xA(8 位)、AMP1PS@0xB(8 位)、AMP2MS@0xD(8 位)、AMP2PS@0xE(8 位)、AMPCPC@0x12(8 位)、AMPUOTE@0x17(8 位)、AMP0OTP@0x18(8 位)、AMP0OTN@0x19(8 位)、AMP1OTP@0x1A(8 位)、AMP1OTN@0x1B(8 位)、AMP2OTP@0x1C(8 位)、AMP2OTN@0x1D(8 位)
 */
#define ZL_OPAMP ((zl_opamp_t *)0x40086800u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t PGAC0;
  volatile uint32_t PGAC1;
  volatile uint32_t PGAC2;
  volatile uint32_t PGAC3;
  volatile uint32_t PGAC4;
  volatile uint32_t ADC1;
  volatile uint32_t RESERVED_20;
  volatile uint32_t ADCR;
  volatile uint32_t ADAR;
} zl_sdadc24_t;

/* SDADC24：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   STC1@0x0(16 位)、STC2@0x4(8 位)、ADC2@0x20(8 位)、CLBC@0x30(8 位)、CLBSTR@0x34(8 位)、CLBSSR@0x3C(8 位)
 */
#define ZL_SDADC24 ((zl_sdadc24_t *)0x4009C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_tsn_t;

/* TSN：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TSCDRL@0x228(8 位)、TSCDRH@0x229(8 位)
 */
#define ZL_TSN ((zl_tsn_t *)0x407EC000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac12_t;

/* DAC12：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DADR0@0x0(16 位)、DACR@0x4(8 位)、DADPR@0x5(8 位)、DAADSCR@0x6(8 位)、DAVREFCR@0x7(8 位)、DAPC@0x9(8 位)
 */
#define ZL_DAC12 ((zl_dac12_t *)0x4005E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac8_t;

/* DAC8：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DACS0@0x0(8 位)、DACS1@0x1(8 位)、DAM@0x3(8 位)、DACADSCR@0x6(8 位)、DACPC@0x7(8 位)
 */
#define ZL_DAC8 ((zl_dac8_t *)0x4009E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_elc_t;

/* ELC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ELCR@0x0(8 位)、ELSEGR0@0x2(8 位)、ELSEGR1@0x4(8 位)、ELSR0@0x10(16 位)、ELSR1@0x14(16 位)、ELSR2@0x18(16 位)、ELSR3@0x1C(16 位)、ELSR8@0x30(16 位)、ELSR9@0x34(16 位)、ELSR12@0x40(16 位)、ELSR14@0x48(16 位)、ELSR15@0x4C(16 位)、ELSR18@0x58(16 位)、ELSR19@0x5C(16 位)、ELSR20@0x60(16 位)、ELSR22@0x68(16 位)
 */
#define ZL_ELC ((zl_elc_t *)0x40041000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iwdt_t;

/* IWDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IWDTRR@0x0(8 位)、IWDTSR@0x4(16 位)
 */
#define ZL_IWDT ((zl_iwdt_t *)0x40044400u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_kint_t;

/* KINT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   KRCTL@0x0(8 位)、KRF@0x4(8 位)、KRM@0x8(8 位)
 */
#define ZL_KINT ((zl_kint_t *)0x40080000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_usbfs_t;

/* USBFS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SYSCFG@0x0(16 位)、SYSSTS0@0x4(16 位)、DVSTCTR0@0x8(16 位)、CFIFO@0x14(16 位)、CFIFOL@0x14(8 位)、CFIFOSEL@0x20(16 位)、CFIFOCTR@0x22(16 位)、INTENB0@0x30(16 位)、BRDYENB@0x36(16 位)、NRDYENB@0x38(16 位)、BEMPENB@0x3A(16 位)、SOFCFG@0x3C(16 位)、INTSTS0@0x40(16 位)、BRDYSTS@0x46(16 位)、NRDYSTS@0x48(16 位)、BEMPSTS@0x4A(16 位)、FRMNUM@0x4C(16 位)、USBREQ@0x54(16 位)、USBVAL@0x56(16 位)、USBINDX@0x58(16 位)、USBLENG@0x5A(16 位)、DCPCFG@0x5C(16 位)、DCPMAXP@0x5E(16 位)、DCPCTR@0x60(16 位)、PIPESEL@0x64(16 位)、PIPECFG@0x68(16 位)、PIPEMAXP@0x6C(16 位)、PIPE4CTR@0x76(16 位)、PIPE5CTR@0x78(16 位)、PIPE6CTR@0x7A(16 位)、PIPE7CTR@0x7C(16 位)、PIPE4TRE@0x9C(16 位)、PIPE4TRN@0x9E(16 位)、PIPE5TRE@0xA0(16 位)、PIPE5TRN@0xA2(16 位)、USBBCCTRL0@0xB0(16 位)、UCKSEL@0xC4(16 位)、USBMC@0xCC(16 位)
 */
#define ZL_USBFS ((zl_usbfs_t *)0x40090000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wdt_t;

/* WDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   WDTRR@0x0(8 位)、WDTCR@0x2(16 位)、WDTSR@0x4(16 位)、WDTRCR@0x6(8 位)、WDTCSTPR@0x8(8 位)
 */
#define ZL_WDT ((zl_wdt_t *)0x40044200u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cac_t;

/* CAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CACR0@0x0(8 位)、CACR1@0x1(8 位)、CACR2@0x2(8 位)、CAICR@0x3(8 位)、CASTR@0x4(8 位)、CAULVR@0x6(16 位)、CALLVR@0x8(16 位)、CACNTBR@0xA(16 位)
 */
#define ZL_CAC ((zl_cac_t *)0x40044600u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CRCDIR;
  volatile uint32_t CRCDOR;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CRCCR0@0x0(8 位)、CRCCR1@0x1(8 位)、CRCDIR_BY@0x4(8 位)、CRCDOR_HA@0x8(16 位)、CRCDOR_BY@0x8(8 位)、CRCSAR@0xC(16 位)
 */
#define ZL_CRC ((zl_crc_t *)0x40074000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_doc_t;

/* DOC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DOCR@0x0(8 位)、DODIR@0x2(16 位)、DODSR@0x4(16 位)
 */
#define ZL_DOC ((zl_doc_t *)0x40054100u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sci0_t;

/* SCI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_FIFO@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、TDRHL@0xE(16 位)、FTDRHL@0xE(16 位)、FTDRH@0xE(8 位)、FTDRL@0xF(8 位)、RDRHL@0x10(16 位)、FRDRHL@0x10(16 位)、FRDRH@0x10(8 位)、FRDRL@0x11(8 位)、MDDR@0x12(8 位)、DCCR@0x13(8 位)、FCR@0x14(16 位)、FDR@0x16(16 位)、LSR@0x18(16 位)、CDR@0x1A(16 位)、SPTR@0x1C(8 位)
 */
#define ZL_SCI0 ((zl_sci0_t *)0x40070000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sci1_t;

/* SCI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、TDRHL@0xE(16 位)、RDRHL@0x10(16 位)、MDDR@0x12(8 位)、DCCR@0x13(8 位)、CDR@0x1A(16 位)、SPTR@0x1C(8 位)
 */
#define ZL_SCI1 ((zl_sci1_t *)0x40070020u)
#define ZL_SCI9 ((zl_sci1_t *)0x40070120u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SPDR;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPCR@0x0(8 位)、SSLP@0x1(8 位)、SPPCR@0x2(8 位)、SPSR@0x3(8 位)、SPDR_HA@0x4(16 位)、SPBR@0xA(8 位)、SPDCR@0xB(8 位)、SPCKD@0xC(8 位)、SSLND@0xD(8 位)、SPND@0xE(8 位)、SPCR2@0xF(8 位)、SPCMD0@0x10(16 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x40072000u)
#define ZL_SPI1 ((zl_spi0_t *)0x40072100u)
typedef struct {
  volatile uint32_t RESERVED_0[128];
  volatile uint32_t MB0_ID;
  volatile uint32_t RESERVED_204[3];
  volatile uint32_t MB1_ID;
  volatile uint32_t RESERVED_214[3];
  volatile uint32_t MB2_ID;
  volatile uint32_t RESERVED_224[3];
  volatile uint32_t MB3_ID;
  volatile uint32_t RESERVED_234[3];
  volatile uint32_t MB4_ID;
  volatile uint32_t RESERVED_244[3];
  volatile uint32_t MB5_ID;
  volatile uint32_t RESERVED_254[3];
  volatile uint32_t MB6_ID;
  volatile uint32_t RESERVED_264[3];
  volatile uint32_t MB7_ID;
  volatile uint32_t RESERVED_274[3];
  volatile uint32_t MB8_ID;
  volatile uint32_t RESERVED_284[3];
  volatile uint32_t MB9_ID;
  volatile uint32_t RESERVED_294[3];
  volatile uint32_t MB10_ID;
  volatile uint32_t RESERVED_2A4[3];
  volatile uint32_t MB11_ID;
  volatile uint32_t RESERVED_2B4[3];
  volatile uint32_t MB12_ID;
  volatile uint32_t RESERVED_2C4[3];
  volatile uint32_t MB13_ID;
  volatile uint32_t RESERVED_2D4[3];
  volatile uint32_t MB14_ID;
  volatile uint32_t RESERVED_2E4[3];
  volatile uint32_t MB15_ID;
  volatile uint32_t RESERVED_2F4[3];
  volatile uint32_t MB16_ID;
  volatile uint32_t RESERVED_304[3];
  volatile uint32_t MB17_ID;
  volatile uint32_t RESERVED_314[3];
  volatile uint32_t MB18_ID;
  volatile uint32_t RESERVED_324[3];
  volatile uint32_t MB19_ID;
  volatile uint32_t RESERVED_334[3];
  volatile uint32_t MB20_ID;
  volatile uint32_t RESERVED_344[3];
  volatile uint32_t MB21_ID;
  volatile uint32_t RESERVED_354[3];
  volatile uint32_t MB22_ID;
  volatile uint32_t RESERVED_364[3];
  volatile uint32_t MB23_ID;
  volatile uint32_t RESERVED_374[3];
  volatile uint32_t MB24_ID;
  volatile uint32_t RESERVED_384[3];
  volatile uint32_t MB25_ID;
  volatile uint32_t RESERVED_394[3];
  volatile uint32_t MB26_ID;
  volatile uint32_t RESERVED_3A4[3];
  volatile uint32_t MB27_ID;
  volatile uint32_t RESERVED_3B4[3];
  volatile uint32_t MB28_ID;
  volatile uint32_t RESERVED_3C4[3];
  volatile uint32_t MB29_ID;
  volatile uint32_t RESERVED_3D4[3];
  volatile uint32_t MB30_ID;
  volatile uint32_t RESERVED_3E4[3];
  volatile uint32_t MB31_ID;
  volatile uint32_t RESERVED_3F4[3];
  volatile uint32_t MKR_0_;
  volatile uint32_t MKR_1_;
  volatile uint32_t MKR_2_;
  volatile uint32_t MKR_3_;
  volatile uint32_t MKR_4_;
  volatile uint32_t MKR_5_;
  volatile uint32_t MKR_6_;
  volatile uint32_t MKR_7_;
  volatile uint32_t FIDCR0;
  volatile uint32_t FIDCR1;
  volatile uint32_t MKIVLR;
  union {
    volatile uint32_t MIER;
    volatile uint32_t MIER_FIFO;
  };
  volatile uint32_t RESERVED_430[261];
  volatile uint32_t BCR;
} zl_can0_t;

/* CAN0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MB0_DL@0x204(16 位)、MB0_D0@0x206(8 位)、MB0_D1@0x207(8 位)、MB0_D2@0x208(8 位)、MB0_D3@0x209(8 位)、MB0_D4@0x20A(8 位)、MB0_D5@0x20B(8 位)、MB0_D6@0x20C(8 位)、MB0_D7@0x20D(8 位)、MB0_TS@0x20E(16 位)、MB1_DL@0x214(16 位)、MB1_D0@0x216(8 位)、MB1_D1@0x217(8 位)、MB1_D2@0x218(8 位)、MB1_D3@0x219(8 位)、MB1_D4@0x21A(8 位)、MB1_D5@0x21B(8 位)、MB1_D6@0x21C(8 位)、MB1_D7@0x21D(8 位)、MB1_TS@0x21E(16 位)、MB2_DL@0x224(16 位)、MB2_D0@0x226(8 位)、MB2_D1@0x227(8 位)、MB2_D2@0x228(8 位)、MB2_D3@0x229(8 位)、MB2_D4@0x22A(8 位)、MB2_D5@0x22B(8 位)、MB2_D6@0x22C(8 位)、MB2_D7@0x22D(8 位)、MB2_TS@0x22E(16 位)、MB3_DL@0x234(16 位)、MB3_D0@0x236(8 位)、MB3_D1@0x237(8 位)、MB3_D2@0x238(8 位)、MB3_D3@0x239(8 位)、MB3_D4@0x23A(8 位)、MB3_D5@0x23B(8 位)、MB3_D6@0x23C(8 位)、MB3_D7@0x23D(8 位)、MB3_TS@0x23E(16 位)、MB4_DL@0x244(16 位)、MB4_D0@0x246(8 位)、MB4_D1@0x247(8 位)、MB4_D2@0x248(8 位)、MB4_D3@0x249(8 位)、MB4_D4@0x24A(8 位)、MB4_D5@0x24B(8 位)、MB4_D6@0x24C(8 位)、MB4_D7@0x24D(8 位)、MB4_TS@0x24E(16 位)、MB5_DL@0x254(16 位)、MB5_D0@0x256(8 位)、MB5_D1@0x257(8 位)、MB5_D2@0x258(8 位)、MB5_D3@0x259(8 位)、MB5_D4@0x25A(8 位)、MB5_D5@0x25B(8 位)、MB5_D6@0x25C(8 位)、MB5_D7@0x25D(8 位)、MB5_TS@0x25E(16 位)、MB6_DL@0x264(16 位)、MB6_D0@0x266(8 位)、MB6_D1@0x267(8 位)、MB6_D2@0x268(8 位)、MB6_D3@0x269(8 位)、MB6_D4@0x26A(8 位)、MB6_D5@0x26B(8 位)、MB6_D6@0x26C(8 位)、MB6_D7@0x26D(8 位)、MB6_TS@0x26E(16 位)、MB7_DL@0x274(16 位)、MB7_D0@0x276(8 位)、MB7_D1@0x277(8 位)、MB7_D2@0x278(8 位)、MB7_D3@0x279(8 位)、MB7_D4@0x27A(8 位)、MB7_D5@0x27B(8 位)、MB7_D6@0x27C(8 位)、MB7_D7@0x27D(8 位)、MB7_TS@0x27E(16 位)、MB8_DL@0x284(16 位)、MB8_D0@0x286(8 位)、MB8_D1@0x287(8 位)、MB8_D2@0x288(8 位)、MB8_D3@0x289(8 位)、MB8_D4@0x28A(8 位)、MB8_D5@0x28B(8 位)、MB8_D6@0x28C(8 位)、MB8_D7@0x28D(8 位)、MB8_TS@0x28E(16 位)、MB9_DL@0x294(16 位)、MB9_D0@0x296(8 位)、MB9_D1@0x297(8 位)、MB9_D2@0x298(8 位)、MB9_D3@0x299(8 位)、MB9_D4@0x29A(8 位)、MB9_D5@0x29B(8 位)、MB9_D6@0x29C(8 位)、MB9_D7@0x29D(8 位)、MB9_TS@0x29E(16 位)、MB10_DL@0x2A4(16 位)、MB10_D0@0x2A6(8 位)、MB10_D1@0x2A7(8 位)、MB10_D2@0x2A8(8 位)、MB10_D3@0x2A9(8 位)、MB10_D4@0x2AA(8 位)、MB10_D5@0x2AB(8 位)、MB10_D6@0x2AC(8 位)、MB10_D7@0x2AD(8 位)、MB10_TS@0x2AE(16 位)、MB11_DL@0x2B4(16 位)、MB11_D0@0x2B6(8 位)、MB11_D1@0x2B7(8 位)、MB11_D2@0x2B8(8 位)、MB11_D3@0x2B9(8 位)、MB11_D4@0x2BA(8 位)、MB11_D5@0x2BB(8 位)、MB11_D6@0x2BC(8 位)、MB11_D7@0x2BD(8 位)、MB11_TS@0x2BE(16 位)、MB12_DL@0x2C4(16 位)、MB12_D0@0x2C6(8 位)、MB12_D1@0x2C7(8 位)、MB12_D2@0x2C8(8 位)、MB12_D3@0x2C9(8 位)、MB12_D4@0x2CA(8 位)、MB12_D5@0x2CB(8 位)、MB12_D6@0x2CC(8 位)、MB12_D7@0x2CD(8 位)、MB12_TS@0x2CE(16 位)、MB13_DL@0x2D4(16 位)、MB13_D0@0x2D6(8 位)、MB13_D1@0x2D7(8 位)、MB13_D2@0x2D8(8 位)、MB13_D3@0x2D9(8 位)、MB13_D4@0x2DA(8 位)、MB13_D5@0x2DB(8 位)、MB13_D6@0x2DC(8 位)、MB13_D7@0x2DD(8 位)、MB13_TS@0x2DE(16 位)、MB14_DL@0x2E4(16 位)、MB14_D0@0x2E6(8 位)、MB14_D1@0x2E7(8 位)、MB14_D2@0x2E8(8 位)、MB14_D3@0x2E9(8 位)、MB14_D4@0x2EA(8 位)、MB14_D5@0x2EB(8 位)、MB14_D6@0x2EC(8 位)、MB14_D7@0x2ED(8 位)、MB14_TS@0x2EE(16 位)、MB15_DL@0x2F4(16 位)、MB15_D0@0x2F6(8 位)、MB15_D1@0x2F7(8 位)、MB15_D2@0x2F8(8 位)、MB15_D3@0x2F9(8 位)、MB15_D4@0x2FA(8 位)、MB15_D5@0x2FB(8 位)、MB15_D6@0x2FC(8 位)、MB15_D7@0x2FD(8 位)、MB15_TS@0x2FE(16 位)、MB16_DL@0x304(16 位)、MB16_D0@0x306(8 位)、MB16_D1@0x307(8 位)、MB16_D2@0x308(8 位)、MB16_D3@0x309(8 位)、MB16_D4@0x30A(8 位)、MB16_D5@0x30B(8 位)、MB16_D6@0x30C(8 位)、MB16_D7@0x30D(8 位)、MB16_TS@0x30E(16 位)、MB17_DL@0x314(16 位)、MB17_D0@0x316(8 位)、MB17_D1@0x317(8 位)、MB17_D2@0x318(8 位)、MB17_D3@0x319(8 位)、MB17_D4@0x31A(8 位)、MB17_D5@0x31B(8 位)、MB17_D6@0x31C(8 位)、MB17_D7@0x31D(8 位)、MB17_TS@0x31E(16 位)、MB18_DL@0x324(16 位)、MB18_D0@0x326(8 位)、MB18_D1@0x327(8 位)、MB18_D2@0x328(8 位)、MB18_D3@0x329(8 位)、MB18_D4@0x32A(8 位)、MB18_D5@0x32B(8 位)、MB18_D6@0x32C(8 位)、MB18_D7@0x32D(8 位)、MB18_TS@0x32E(16 位)、MB19_DL@0x334(16 位)、MB19_D0@0x336(8 位)、MB19_D1@0x337(8 位)、MB19_D2@0x338(8 位)、MB19_D3@0x339(8 位)、MB19_D4@0x33A(8 位)、MB19_D5@0x33B(8 位)、MB19_D6@0x33C(8 位)、MB19_D7@0x33D(8 位)、MB19_TS@0x33E(16 位)、MB20_DL@0x344(16 位)、MB20_D0@0x346(8 位)、MB20_D1@0x347(8 位)、MB20_D2@0x348(8 位)、MB20_D3@0x349(8 位)、MB20_D4@0x34A(8 位)、MB20_D5@0x34B(8 位)、MB20_D6@0x34C(8 位)、MB20_D7@0x34D(8 位)、MB20_TS@0x34E(16 位)、MB21_DL@0x354(16 位)、MB21_D0@0x356(8 位)、MB21_D1@0x357(8 位)、MB21_D2@0x358(8 位)、MB21_D3@0x359(8 位)、MB21_D4@0x35A(8 位)、MB21_D5@0x35B(8 位)、MB21_D6@0x35C(8 位)、MB21_D7@0x35D(8 位)、MB21_TS@0x35E(16 位)、MB22_DL@0x364(16 位)、MB22_D0@0x366(8 位)、MB22_D1@0x367(8 位)、MB22_D2@0x368(8 位)、MB22_D3@0x369(8 位)、MB22_D4@0x36A(8 位)、MB22_D5@0x36B(8 位)、MB22_D6@0x36C(8 位)、MB22_D7@0x36D(8 位)、MB22_TS@0x36E(16 位)、MB23_DL@0x374(16 位)、MB23_D0@0x376(8 位)、MB23_D1@0x377(8 位)、MB23_D2@0x378(8 位)、MB23_D3@0x379(8 位)、MB23_D4@0x37A(8 位)、MB23_D5@0x37B(8 位)、MB23_D6@0x37C(8 位)、MB23_D7@0x37D(8 位)、MB23_TS@0x37E(16 位)、MB24_DL@0x384(16 位)、MB24_D0@0x386(8 位)、MB24_D1@0x387(8 位)、MB24_D2@0x388(8 位)、MB24_D3@0x389(8 位)、MB24_D4@0x38A(8 位)、MB24_D5@0x38B(8 位)、MB24_D6@0x38C(8 位)、MB24_D7@0x38D(8 位)、MB24_TS@0x38E(16 位)、MB25_DL@0x394(16 位)、MB25_D0@0x396(8 位)、MB25_D1@0x397(8 位)、MB25_D2@0x398(8 位)、MB25_D3@0x399(8 位)、MB25_D4@0x39A(8 位)、MB25_D5@0x39B(8 位)、MB25_D6@0x39C(8 位)、MB25_D7@0x39D(8 位)、MB25_TS@0x39E(16 位)、MB26_DL@0x3A4(16 位)、MB26_D0@0x3A6(8 位)、MB26_D1@0x3A7(8 位)、MB26_D2@0x3A8(8 位)、MB26_D3@0x3A9(8 位)、MB26_D4@0x3AA(8 位)、MB26_D5@0x3AB(8 位)、MB26_D6@0x3AC(8 位)、MB26_D7@0x3AD(8 位)、MB26_TS@0x3AE(16 位)、MB27_DL@0x3B4(16 位)、MB27_D0@0x3B6(8 位)、MB27_D1@0x3B7(8 位)、MB27_D2@0x3B8(8 位)、MB27_D3@0x3B9(8 位)、MB27_D4@0x3BA(8 位)、MB27_D5@0x3BB(8 位)、MB27_D6@0x3BC(8 位)、MB27_D7@0x3BD(8 位)、MB27_TS@0x3BE(16 位)、MB28_DL@0x3C4(16 位)、MB28_D0@0x3C6(8 位)、MB28_D1@0x3C7(8 位)、MB28_D2@0x3C8(8 位)、MB28_D3@0x3C9(8 位)、MB28_D4@0x3CA(8 位)、MB28_D5@0x3CB(8 位)、MB28_D6@0x3CC(8 位)、MB28_D7@0x3CD(8 位)、MB28_TS@0x3CE(16 位)、MB29_DL@0x3D4(16 位)、MB29_D0@0x3D6(8 位)、MB29_D1@0x3D7(8 位)、MB29_D2@0x3D8(8 位)、MB29_D3@0x3D9(8 位)、MB29_D4@0x3DA(8 位)、MB29_D5@0x3DB(8 位)、MB29_D6@0x3DC(8 位)、MB29_D7@0x3DD(8 位)、MB29_TS@0x3DE(16 位)、MB30_DL@0x3E4(16 位)、MB30_D0@0x3E6(8 位)、MB30_D1@0x3E7(8 位)、MB30_D2@0x3E8(8 位)、MB30_D3@0x3E9(8 位)、MB30_D4@0x3EA(8 位)、MB30_D5@0x3EB(8 位)、MB30_D6@0x3EC(8 位)、MB30_D7@0x3ED(8 位)、MB30_TS@0x3EE(16 位)、MB31_DL@0x3F4(16 位)、MB31_D0@0x3F6(8 位)、MB31_D1@0x3F7(8 位)、MB31_D2@0x3F8(8 位)、MB31_D3@0x3F9(8 位)、MB31_D4@0x3FA(8 位)、MB31_D5@0x3FB(8 位)、MB31_D6@0x3FC(8 位)、MB31_D7@0x3FD(8 位)、MB31_TS@0x3FE(16 位)、MCTL_TX_0_@0x820(8 位)、MCTL_RX_0_@0x820(8 位)、MCTL_TX_1_@0x821(8 位)、MCTL_RX_1_@0x821(8 位)、MCTL_TX_2_@0x822(8 位)、MCTL_RX_2_@0x822(8 位)、MCTL_TX_3_@0x823(8 位)、MCTL_RX_3_@0x823(8 位)、MCTL_TX_4_@0x824(8 位)、MCTL_RX_4_@0x824(8 位)、MCTL_TX_5_@0x825(8 位)、MCTL_RX_5_@0x825(8 位)、MCTL_TX_6_@0x826(8 位)、MCTL_RX_6_@0x826(8 位)、MCTL_TX_7_@0x827(8 位)、MCTL_RX_7_@0x827(8 位)、MCTL_TX_8_@0x828(8 位)、MCTL_RX_8_@0x828(8 位)、MCTL_TX_9_@0x829(8 位)、MCTL_RX_9_@0x829(8 位)、MCTL_TX_10_@0x82A(8 位)、MCTL_RX_10_@0x82A(8 位)、MCTL_TX_11_@0x82B(8 位)、MCTL_RX_11_@0x82B(8 位)、MCTL_TX_12_@0x82C(8 位)、MCTL_RX_12_@0x82C(8 位)、MCTL_TX_13_@0x82D(8 位)、MCTL_RX_13_@0x82D(8 位)、MCTL_TX_14_@0x82E(8 位)、MCTL_RX_14_@0x82E(8 位)、MCTL_TX_15_@0x82F(8 位)、MCTL_RX_15_@0x82F(8 位)、MCTL_TX_16_@0x830(8 位)、MCTL_RX_16_@0x830(8 位)、MCTL_TX_17_@0x831(8 位)、MCTL_RX_17_@0x831(8 位)、MCTL_TX_18_@0x832(8 位)、MCTL_RX_18_@0x832(8 位)、MCTL_TX_19_@0x833(8 位)、MCTL_RX_19_@0x833(8 位)、MCTL_TX_20_@0x834(8 位)、MCTL_RX_20_@0x834(8 位)、MCTL_TX_21_@0x835(8 位)、MCTL_RX_21_@0x835(8 位)、MCTL_TX_22_@0x836(8 位)、MCTL_RX_22_@0x836(8 位)、MCTL_TX_23_@0x837(8 位)、MCTL_RX_23_@0x837(8 位)、MCTL_TX_24_@0x838(8 位)、MCTL_RX_24_@0x838(8 位)、MCTL_TX_25_@0x839(8 位)、MCTL_RX_25_@0x839(8 位)、MCTL_TX_26_@0x83A(8 位)、MCTL_RX_26_@0x83A(8 位)、MCTL_TX_27_@0x83B(8 位)、MCTL_RX_27_@0x83B(8 位)、MCTL_TX_28_@0x83C(8 位)、MCTL_RX_28_@0x83C(8 位)、MCTL_TX_29_@0x83D(8 位)、MCTL_RX_29_@0x83D(8 位)、MCTL_TX_30_@0x83E(8 位)、MCTL_RX_30_@0x83E(8 位)、MCTL_TX_31_@0x83F(8 位)、MCTL_RX_31_@0x83F(8 位)、CTLR@0x840(16 位)、STR@0x842(16 位)、RFCR@0x848(8 位)、RFPCR@0x849(8 位)、TFCR@0x84A(8 位)、TFPCR@0x84B(8 位)、EIER@0x84C(8 位)、EIFR@0x84D(8 位)、RECR@0x84E(8 位)、TECR@0x84F(8 位)、ECSR@0x850(8 位)、CSSR@0x851(8 位)、MSSR@0x852(8 位)、MSMR@0x853(8 位)、TSR@0x854(16 位)、AFSR@0x856(16 位)、TCR@0x858(8 位)
 */
#define ZL_CAN0 ((zl_can0_t *)0x40050000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iic0_t;

/* IIC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ICCR1@0x0(8 位)、ICCR2@0x1(8 位)、ICMR1@0x2(8 位)、ICMR2@0x3(8 位)、ICMR3@0x4(8 位)、ICFER@0x5(8 位)、ICSER@0x6(8 位)、ICIER@0x7(8 位)、ICSR1@0x8(8 位)、ICSR2@0x9(8 位)、SARL0@0xA(8 位)、SARU0@0xB(8 位)、SARL1@0xC(8 位)、SARU1@0xD(8 位)、SARL2@0xE(8 位)、SARU2@0xF(8 位)、ICBRL@0x10(8 位)、ICBRH@0x11(8 位)、ICDRT@0x12(8 位)、ICDRR@0x13(8 位)、ICWUR@0x16(8 位)、ICWUR2@0x17(8 位)
 */
#define ZL_IIC0 ((zl_iic0_t *)0x40053000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iic1_t;

/* IIC1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ICCR1@0x0(8 位)、ICCR2@0x1(8 位)、ICMR1@0x2(8 位)、ICMR2@0x3(8 位)、ICMR3@0x4(8 位)、ICFER@0x5(8 位)、ICSER@0x6(8 位)、ICIER@0x7(8 位)、ICSR1@0x8(8 位)、ICSR2@0x9(8 位)、SARL0@0xA(8 位)、SARU0@0xB(8 位)、SARL1@0xC(8 位)、SARU1@0xD(8 位)、SARL2@0xE(8 位)、SARU2@0xF(8 位)、ICBRL@0x10(8 位)、ICBRH@0x11(8 位)、ICDRT@0x12(8 位)、ICDRR@0x13(8 位)
 */
#define ZL_IIC1 ((zl_iic1_t *)0x40053100u)
typedef struct {
  volatile uint32_t MMSFR;
  volatile uint32_t MMEN;
} zl_mmf_t;

#define ZL_MMF ((zl_mmf_t *)0x40001000u)
typedef struct {
  volatile uint32_t RESERVED_0[129];
  volatile uint32_t MMPUSA0;
  volatile uint32_t MMPUEA0;
  volatile uint32_t RESERVED_20C[2];
  volatile uint32_t MMPUSA1;
  volatile uint32_t MMPUEA1;
  volatile uint32_t RESERVED_21C[2];
  volatile uint32_t MMPUSA2;
  volatile uint32_t MMPUEA2;
  volatile uint32_t RESERVED_22C[2];
  volatile uint32_t MMPUSA3;
  volatile uint32_t MMPUEA3;
} zl_mmpu_t;

/* MMPU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MMPUCTLA@0x0(16 位)、MMPUPTA@0x102(16 位)、MMPUACA0@0x200(16 位)、MMPUACA1@0x210(16 位)、MMPUACA2@0x220(16 位)、MMPUACA3@0x230(16 位)
 */
#define ZL_MMPU ((zl_mmpu_t *)0x40000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_smpu_t;

/* SMPU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMPUCTL@0x0(16 位)、SMPUMBIU@0x10(16 位)、SMPUFBIU@0x14(16 位)、SMPUSRAM0@0x18(16 位)、SMPUP0BIU@0x20(16 位)、SMPUP2BIU@0x24(16 位)、SMPUP6BIU@0x28(16 位)
 */
#define ZL_SMPU ((zl_smpu_t *)0x40000C00u)
typedef struct {
  volatile uint32_t RESERVED_0[2];
  volatile uint32_t MSPMPUSA;
  volatile uint32_t MSPMPUEA;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t PSPMPUSA;
  volatile uint32_t PSPMPUEA;
} zl_spmon_t;

/* SPMON：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MSPMPUOAD@0x0(16 位)、MSPMPUCTL@0x4(16 位)、MSPMPUPT@0x6(16 位)、PSPMPUOAD@0x10(16 位)、PSPMPUCTL@0x14(16 位)、PSPMPUPT@0x16(16 位)
 */
#define ZL_SPMON ((zl_spmon_t *)0x40000D00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sram_t;

/* SRAM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PARIOAD@0x0(8 位)、SRAMPRCR@0x4(8 位)、ECCMODE@0xC0(8 位)、ECC2STS@0xC1(8 位)、ECC1STSEN@0xC2(8 位)、ECC1STS@0xC3(8 位)、ECCPRCR@0xC4(8 位)、ECCPRCR2@0xD0(8 位)、ECCETST@0xD4(8 位)、ECCOAD@0xD8(8 位)
 */
#define ZL_SRAM ((zl_sram_t *)0x40002000u)
typedef struct {
  volatile uint32_t RESERVED_0[1544];
  volatile uint32_t BUS3ERRADD;
  volatile uint32_t RESERVED_1824[3];
  volatile uint32_t BUS4ERRADD;
} zl_bus_t;

/* BUS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BUSMCNTSYS@0x1008(16 位)、BUSMCNTDMA@0x100C(16 位)、BUSSCNTFLI@0x1100(16 位)、BUSSCNTRAM0@0x110C(16 位)、BUSSCNTP0B@0x1114(16 位)、BUSSCNTP2B@0x1118(16 位)、BUSSCNTP4B@0x1120(16 位)、BUSSCNTP6B@0x1128(16 位)、BUSSCNTFBU@0x1130(16 位)、BUS3ERRSTAT@0x1824(8 位)、BUS4ERRSTAT@0x1834(8 位)
 */
#define ZL_BUS ((zl_bus_t *)0x40003000u)
typedef struct {
  volatile uint32_t DBGSTR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t DBGSTOPCR;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0x4001B000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t DTCVBR;
} zl_dtc_t;

/* DTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DTCCR@0x0(8 位)、DTCST@0xC(8 位)、DTCSTS@0xE(16 位)
 */
#define ZL_DTC ((zl_dtc_t *)0x40005400u)
typedef struct {
  volatile uint32_t RESERVED_0[104];
  volatile uint32_t WUPEN;
  volatile uint32_t RESERVED_1A4[87];
  volatile uint32_t IELSR0;
  volatile uint32_t IELSR1;
  volatile uint32_t IELSR2;
  volatile uint32_t IELSR3;
  volatile uint32_t IELSR4;
  volatile uint32_t IELSR5;
  volatile uint32_t IELSR6;
  volatile uint32_t IELSR7;
  volatile uint32_t IELSR8;
  volatile uint32_t IELSR9;
  volatile uint32_t IELSR10;
  volatile uint32_t IELSR11;
  volatile uint32_t IELSR12;
  volatile uint32_t IELSR13;
  volatile uint32_t IELSR14;
  volatile uint32_t IELSR15;
  volatile uint32_t IELSR16;
  volatile uint32_t IELSR17;
  volatile uint32_t IELSR18;
  volatile uint32_t IELSR19;
  volatile uint32_t IELSR20;
  volatile uint32_t IELSR21;
  volatile uint32_t IELSR22;
  volatile uint32_t IELSR23;
  volatile uint32_t IELSR24;
  volatile uint32_t IELSR25;
  volatile uint32_t IELSR26;
  volatile uint32_t IELSR27;
  volatile uint32_t IELSR28;
  volatile uint32_t IELSR29;
  volatile uint32_t IELSR30;
  volatile uint32_t IELSR31;
} zl_icu_t;

/* ICU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IRQCR0@0x0(8 位)、IRQCR1@0x1(8 位)、IRQCR2@0x2(8 位)、IRQCR3@0x3(8 位)、IRQCR4@0x4(8 位)、IRQCR5@0x5(8 位)、IRQCR6@0x6(8 位)、IRQCR7@0x7(8 位)、NMICR@0x100(8 位)、NMIER@0x120(16 位)、NMICLR@0x130(16 位)、NMISR@0x140(16 位)、SELSR0@0x200(16 位)
 */
#define ZL_ICU ((zl_icu_t *)0x40006000u)
typedef struct {
  volatile uint32_t RESERVED_0[7];
  volatile uint32_t MSTPCRA;
  volatile uint32_t SCKDIVCR;
  volatile uint32_t RESERVED_24[29];
  volatile uint32_t SNZREQCR;
} zl_system_t;

/* SYSTEM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SBYCR@0xC(16 位)、SCKSCR@0x26(8 位)、MEMWAIT@0x31(8 位)、MOSCCR@0x32(8 位)、HOCOCR@0x36(8 位)、MOCOCR@0x38(8 位)、OSCSF@0x3C(8 位)、CKOCR@0x3E(8 位)、OSTDCR@0x40(8 位)、OSTDSR@0x41(8 位)、MOCOUTCR@0x61(8 位)、HOCOUTCR@0x62(8 位)、SNZCR@0x92(8 位)、SNZEDCR@0x94(8 位)、FLSTOP@0x9E(8 位)、OPCCR@0xA0(8 位)、MOSCWTCR@0xA2(8 位)、HOCOWTCR@0xA5(8 位)、SOPCCR@0xAA(8 位)、RSTSR1@0xC0(16 位)、SDADCCKCR@0xD1(8 位)、LVD1CR1@0xE0(8 位)、LVD1SR@0xE1(8 位)、LVD2CR1@0xE2(8 位)、LVD2SR@0xE3(8 位)、PRCR@0x3FE(16 位)、SYOCDCR@0x40E(8 位)、RSTSR0@0x410(8 位)、RSTSR2@0x411(8 位)、MOMCR@0x413(8 位)、LVCMPCR@0x417(8 位)、LVDLVLR@0x418(8 位)、LVD1CR0@0x41A(8 位)、LVD2CR0@0x41B(8 位)、SOSCCR@0x480(8 位)、SOMCR@0x481(8 位)、LOCOCR@0x490(8 位)、LOCOUTCR@0x492(8 位)
 */
#define ZL_SYSTEM ((zl_system_t *)0x4001E000u)
typedef struct {
  volatile uint32_t MSTPCRB;
  volatile uint32_t MSTPCRC;
  volatile uint32_t MSTPCRD;
} zl_mstp_t;

#define ZL_MSTP ((zl_mstp_t *)0x40047000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_agt0_t;

/* AGT0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   AGT@0x0(16 位)、AGTCMA@0x2(16 位)、AGTCMB@0x4(16 位)、AGTCR@0x8(8 位)、AGTMR1@0x9(8 位)、AGTMR2@0xA(8 位)、AGTIOC@0xC(8 位)、AGTISR@0xD(8 位)、AGTCMSR@0xE(8 位)、AGTIOSEL@0xF(8 位)
 */
#define ZL_AGT0 ((zl_agt0_t *)0x40084000u)
#define ZL_AGT1 ((zl_agt0_t *)0x40084100u)
typedef struct {
  volatile uint32_t GTWP;
  volatile uint32_t GTSTR;
  volatile uint32_t GTSTP;
  volatile uint32_t GTCLR;
  volatile uint32_t GTSSR;
  volatile uint32_t GTPSR;
  volatile uint32_t GTCSR;
  volatile uint32_t GTUPSR;
  volatile uint32_t GTDNSR;
  volatile uint32_t GTICASR;
  volatile uint32_t GTICBSR;
  volatile uint32_t GTCR;
  volatile uint32_t GTUDDTYC;
  volatile uint32_t GTIOR;
  volatile uint32_t GTINTAD;
  volatile uint32_t GTST;
  volatile uint32_t GTBER;
  volatile uint32_t RESERVED_44;
  volatile uint32_t GTCNT;
  volatile uint32_t GTCCRA;
  volatile uint32_t GTCCRB;
  volatile uint32_t GTCCRC;
  volatile uint32_t GTCCRE;
  volatile uint32_t GTCCRD;
  volatile uint32_t GTCCRF;
  volatile uint32_t GTPR;
  volatile uint32_t GTPBR;
  volatile uint32_t RESERVED_6C[7];
  volatile uint32_t GTDTCR;
  volatile uint32_t GTDVU;
} zl_gpt320_t;

#define ZL_GPT320 ((zl_gpt320_t *)0x40078000u)
typedef struct {
  volatile uint32_t OPSCR;
} zl_gpt_ops_t;

#define ZL_GPT_OPS ((zl_gpt_ops_t *)0x40078FF0u)
#define ZL_GPT161 ((zl_gpt320_t *)0x40078100u)
#define ZL_GPT162 ((zl_gpt320_t *)0x40078200u)
#define ZL_GPT163 ((zl_gpt320_t *)0x40078300u)
#define ZL_GPT164 ((zl_gpt320_t *)0x40078400u)
#define ZL_GPT165 ((zl_gpt320_t *)0x40078500u)
#define ZL_GPT166 ((zl_gpt320_t *)0x40078600u)
typedef struct {
  volatile uint32_t POEGGA;
  volatile uint32_t RESERVED_4[63];
  volatile uint32_t POEGGB;
} zl_poeg_t;

#define ZL_POEG ((zl_poeg_t *)0x40042000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R64CNT@0x0(8 位)、RSECCNT@0x2(8 位)、BCNT0@0x2(8 位)、RMINCNT@0x4(8 位)、BCNT1@0x4(8 位)、RHRCNT@0x6(8 位)、BCNT2@0x6(8 位)、RWKCNT@0x8(8 位)、BCNT3@0x8(8 位)、RDAYCNT@0xA(8 位)、RMONCNT@0xC(8 位)、RYRCNT@0xE(16 位)、RSECAR@0x10(8 位)、BCNT0AR@0x10(8 位)、RMINAR@0x12(8 位)、BCNT1AR@0x12(8 位)、RHRAR@0x14(8 位)、BCNT2AR@0x14(8 位)、RWKAR@0x16(8 位)、BCNT3AR@0x16(8 位)、RDAYAR@0x18(8 位)、BCNT0AER@0x18(8 位)、RMONAR@0x1A(8 位)、BCNT1AER@0x1A(8 位)、RYRAR@0x1C(16 位)、BCNT2AER@0x1C(16 位)、RYRAREN@0x1E(8 位)、BCNT3AER@0x1E(8 位)、RCR1@0x22(8 位)、RCR2@0x24(8 位)、RCR4@0x28(8 位)、RFRH@0x2A(16 位)、RFRL@0x2C(16 位)、RADJ@0x2E(8 位)
 */
#define ZL_RTC ((zl_rtc_t *)0x40044000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_fcache_t;

/* FCACHE：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FCACHEE@0x100(16 位)、FCACHEIV@0x104(16 位)
 */
#define ZL_FCACHE ((zl_fcache_t *)0x4001C000u)
typedef struct {
  volatile uint32_t PCNTR1;
  volatile uint32_t PCNTR2;
  volatile uint32_t PCNTR3;
} zl_port0_t;

/* PORT0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PODR@0x0(16 位)、PDR@0x2(16 位)、PIDR@0x6(16 位)、PORR@0x8(16 位)、POSR@0xA(16 位)
 */
#define ZL_PORT0 ((zl_port0_t *)0x40040000u)
typedef struct {
  volatile uint32_t PCNTR1;
  volatile uint32_t PCNTR2;
  volatile uint32_t PCNTR3;
  volatile uint32_t PCNTR4;
} zl_port1_t;

/* PORT1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PODR@0x0(16 位)、PDR@0x2(16 位)、EIDR@0x4(16 位)、PIDR@0x6(16 位)、PORR@0x8(16 位)、POSR@0xA(16 位)、EORR@0xC(16 位)、EOSR@0xE(16 位)
 */
#define ZL_PORT1 ((zl_port1_t *)0x40040020u)
#define ZL_PORT2 ((zl_port1_t *)0x40040040u)
#define ZL_PORT3 ((zl_port0_t *)0x40040060u)
#define ZL_PORT4 ((zl_port0_t *)0x40040080u)
#define ZL_PORT5 ((zl_port0_t *)0x400400A0u)
#define ZL_PORT9 ((zl_port0_t *)0x40040120u)
typedef struct {
  volatile uint32_t P000PFS;
  volatile uint32_t P001PFS;
  volatile uint32_t P002PFS;
  volatile uint32_t P003PFS;
  volatile uint32_t RESERVED_10[8];
  volatile uint32_t P012PFS;
  volatile uint32_t P013PFS;
  volatile uint32_t P014PFS;
  volatile uint32_t P015PFS;
  volatile uint32_t P100PFS;
  volatile uint32_t P101PFS;
  volatile uint32_t P102PFS;
  volatile uint32_t P103PFS;
  volatile uint32_t P104PFS;
  volatile uint32_t P105PFS;
  volatile uint32_t P106PFS;
  volatile uint32_t P107PFS;
  volatile uint32_t P108PFS;
  volatile uint32_t P109PFS;
  volatile uint32_t P110PFS;
  volatile uint32_t P111PFS;
  volatile uint32_t P112PFS;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t P200PFS;
  volatile uint32_t P201PFS;
  volatile uint32_t RESERVED_88[2];
  volatile uint32_t P204PFS;
  volatile uint32_t P205PFS;
  volatile uint32_t P206PFS;
  volatile uint32_t RESERVED_9C[5];
  volatile uint32_t P212PFS;
  volatile uint32_t P213PFS;
  volatile uint32_t P214PFS;
  volatile uint32_t P215PFS;
  volatile uint32_t P300PFS;
  volatile uint32_t P301PFS;
  volatile uint32_t P302PFS;
  volatile uint32_t P303PFS;
  volatile uint32_t P304PFS;
  volatile uint32_t RESERVED_D4[11];
  volatile uint32_t P400PFS;
  volatile uint32_t P401PFS;
  volatile uint32_t P402PFS;
  volatile uint32_t P403PFS;
  volatile uint32_t RESERVED_110[3];
  volatile uint32_t P407PFS;
  volatile uint32_t P408PFS;
  volatile uint32_t P409PFS;
  volatile uint32_t P410PFS;
  volatile uint32_t P411PFS;
  volatile uint32_t RESERVED_130[4];
  volatile uint32_t P500PFS;
  volatile uint32_t P501PFS;
  volatile uint32_t P502PFS;
  volatile uint32_t RESERVED_14C[75];
  volatile uint32_t P914PFS;
  volatile uint32_t P915PFS;
} zl_pfs_t;

/* PFS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   P000PFS_HA@0x2(16 位)、P000PFS_BY@0x3(8 位)、P001PFS_HA@0x6(16 位)、P001PFS_BY@0x7(8 位)、P002PFS_HA@0xA(16 位)、P002PFS_BY@0xB(8 位)、P003PFS_HA@0xE(16 位)、P003PFS_BY@0xF(8 位)、P012PFS_HA@0x32(16 位)、P012PFS_BY@0x33(8 位)、P013PFS_HA@0x36(16 位)、P013PFS_BY@0x37(8 位)、P014PFS_HA@0x3A(16 位)、P014PFS_BY@0x3B(8 位)、P015PFS_HA@0x3E(16 位)、P015PFS_BY@0x3F(8 位)、P100PFS_HA@0x42(16 位)、P100PFS_BY@0x43(8 位)、P101PFS_HA@0x46(16 位)、P101PFS_BY@0x47(8 位)、P102PFS_HA@0x4A(16 位)、P102PFS_BY@0x4B(8 位)、P103PFS_HA@0x4E(16 位)、P103PFS_BY@0x4F(8 位)、P104PFS_HA@0x52(16 位)、P104PFS_BY@0x53(8 位)、P105PFS_HA@0x56(16 位)、P105PFS_BY@0x57(8 位)、P106PFS_HA@0x5A(16 位)、P106PFS_BY@0x5B(8 位)、P107PFS_HA@0x5E(16 位)、P107PFS_BY@0x5F(8 位)、P108PFS_HA@0x62(16 位)、P108PFS_BY@0x63(8 位)、P109PFS_HA@0x66(16 位)、P109PFS_BY@0x67(8 位)、P110PFS_HA@0x6A(16 位)、P110PFS_BY@0x6B(8 位)、P111PFS_HA@0x6E(16 位)、P111PFS_BY@0x6F(8 位)、P112PFS_HA@0x72(16 位)、P112PFS_BY@0x73(8 位)、P200PFS_HA@0x82(16 位)、P200PFS_BY@0x83(8 位)、P201PFS_HA@0x86(16 位)、P201PFS_BY@0x87(8 位)、P204PFS_HA@0x92(16 位)、P204PFS_BY@0x93(8 位)、P205PFS_HA@0x96(16 位)、P205PFS_BY@0x97(8 位)、P206PFS_HA@0x9A(16 位)、P206PFS_BY@0x9B(8 位)、P212PFS_HA@0xB2(16 位)、P212PFS_BY@0xB3(8 位)、P213PFS_HA@0xB6(16 位)、P213PFS_BY@0xB7(8 位)、P214PFS_HA@0xBA(16 位)、P214PFS_BY@0xBB(8 位)、P215PFS_HA@0xBE(16 位)、P215PFS_BY@0xBF(8 位)、P300PFS_HA@0xC2(16 位)、P300PFS_BY@0xC3(8 位)、P301PFS_HA@0xC6(16 位)、P301PFS_BY@0xC7(8 位)、P302PFS_HA@0xCA(16 位)、P302PFS_BY@0xCB(8 位)、P303PFS_HA@0xCE(16 位)、P303PFS_BY@0xCF(8 位)、P304PFS_HA@0xD2(16 位)、P304PFS_BY@0xD3(8 位)、P400PFS_HA@0x102(16 位)、P400PFS_BY@0x103(8 位)、P401PFS_HA@0x106(16 位)、P401PFS_BY@0x107(8 位)、P402PFS_HA@0x10A(16 位)、P402PFS_BY@0x10B(8 位)、P403PFS_HA@0x10E(16 位)、P403PFS_BY@0x10F(8 位)、P407PFS_HA@0x11E(16 位)、P407PFS_BY@0x11F(8 位)、P408PFS_HA@0x122(16 位)、P408PFS_BY@0x123(8 位)、P409PFS_HA@0x126(16 位)、P409PFS_BY@0x127(8 位)、P410PFS_HA@0x12A(16 位)、P410PFS_BY@0x12B(8 位)、P411PFS_HA@0x12E(16 位)、P411PFS_BY@0x12F(8 位)、P500PFS_HA@0x142(16 位)、P500PFS_BY@0x143(8 位)、P501PFS_HA@0x146(16 位)、P501PFS_BY@0x147(8 位)、P502PFS_HA@0x14A(16 位)、P502PFS_BY@0x14B(8 位)、P914PFS_HA@0x27A(16 位)、P914PFS_BY@0x27B(8 位)、P915PFS_HA@0x27E(16 位)、P915PFS_BY@0x27F(8 位)
 */
#define ZL_PFS ((zl_pfs_t *)0x40040800u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pmisc_t;

/* PMISC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PWPR@0x3(8 位)
 */
#define ZL_PMISC ((zl_pmisc_t *)0x40040D00u)

#endif /* ZL_CHIP_REGISTERS_H */
