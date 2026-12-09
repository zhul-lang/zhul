/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：R7FA6M4AF（CPU CM33，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0[129];
  volatile uint32_t MMPUSDMAC0;
  volatile uint32_t MMPUEDMAC0;
  volatile uint32_t RESERVED_20C[2];
  volatile uint32_t MMPUSDMAC1;
  volatile uint32_t MMPUEDMAC1;
  volatile uint32_t RESERVED_21C[2];
  volatile uint32_t MMPUSDMAC2;
  volatile uint32_t MMPUEDMAC2;
  volatile uint32_t RESERVED_22C[2];
  volatile uint32_t MMPUSDMAC3;
  volatile uint32_t MMPUEDMAC3;
  volatile uint32_t RESERVED_23C[2];
  volatile uint32_t MMPUSDMAC4;
  volatile uint32_t MMPUEDMAC4;
  volatile uint32_t RESERVED_24C[2];
  volatile uint32_t MMPUSDMAC5;
  volatile uint32_t MMPUEDMAC5;
  volatile uint32_t RESERVED_25C[2];
  volatile uint32_t MMPUSDMAC6;
  volatile uint32_t MMPUEDMAC6;
  volatile uint32_t RESERVED_26C[2];
  volatile uint32_t MMPUSDMAC7;
  volatile uint32_t MMPUEDMAC7;
  volatile uint32_t RESERVED_27C[226];
  volatile uint32_t MMPUSEDMAC0;
  volatile uint32_t MMPUEEDMAC0;
  volatile uint32_t RESERVED_60C[2];
  volatile uint32_t MMPUSEDMAC1;
  volatile uint32_t MMPUEEDMAC1;
  volatile uint32_t RESERVED_61C[2];
  volatile uint32_t MMPUSEDMAC2;
  volatile uint32_t MMPUEEDMAC2;
  volatile uint32_t RESERVED_62C[2];
  volatile uint32_t MMPUSEDMAC3;
  volatile uint32_t MMPUEEDMAC3;
} zl_rmpu_t;

/* RMPU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MMPUOAD@0x0(16 位)、MMPUOADPT@0x4(16 位)、MMPUENDMAC@0x100(16 位)、MMPUENPTDMAC@0x104(16 位)、MMPURPTDMAC@0x108(16 位)、MMPURPTDMAC_SEC@0x10C(16 位)、MMPUACDMAC0@0x200(16 位)、MMPUACDMAC1@0x210(16 位)、MMPUACDMAC2@0x220(16 位)、MMPUACDMAC3@0x230(16 位)、MMPUACDMAC4@0x240(16 位)、MMPUACDMAC5@0x250(16 位)、MMPUACDMAC6@0x260(16 位)、MMPUACDMAC7@0x270(16 位)、MMPUENEDMAC@0x500(16 位)、MMPUENPTEDMAC@0x504(16 位)、MMPURPTEDMAC@0x508(16 位)、MMPUACEDMAC0@0x600(16 位)、MMPUACEDMAC1@0x610(16 位)、MMPUACEDMAC2@0x620(16 位)、MMPUACEDMAC3@0x630(16 位)
 */
#define ZL_RMPU ((zl_rmpu_t *)0x40000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_tzf_t;

/* TZF：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TZFOAD@0x0(16 位)、TZFPT@0x4(16 位)
 */
#define ZL_TZF ((zl_tzf_t *)0x40000E00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sram_t;

/* SRAM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PARIOAD@0x0(8 位)、SRAMPRCR@0x4(8 位)、SRAMWTSC@0x8(8 位)、SRAMPRCR2@0xC(8 位)、ECCMODE@0xC0(8 位)、ECC2STS@0xC1(8 位)、ECC1STSEN@0xC2(8 位)、ECC1STS@0xC3(8 位)、ECCPRCR@0xC4(8 位)、ECCPRCR2@0xD0(8 位)、ECCETST@0xD4(8 位)、ECCOAD@0xD8(8 位)
 */
#define ZL_SRAM ((zl_sram_t *)0x40002000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CS0WCR1;
  volatile uint32_t CS0WCR2;
  volatile uint32_t RESERVED_C[2];
  volatile uint32_t CS1WCR1;
  volatile uint32_t CS1WCR2;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t CS2WCR1;
  volatile uint32_t CS2WCR2;
  volatile uint32_t RESERVED_2C[2];
  volatile uint32_t CS3WCR1;
  volatile uint32_t CS3WCR2;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t CS4WCR1;
  volatile uint32_t CS4WCR2;
  volatile uint32_t RESERVED_4C[2];
  volatile uint32_t CS5WCR1;
  volatile uint32_t CS5WCR2;
  volatile uint32_t RESERVED_5C[2];
  volatile uint32_t CS6WCR1;
  volatile uint32_t CS6WCR2;
  volatile uint32_t RESERVED_6C[2];
  volatile uint32_t CS7WCR1;
  volatile uint32_t CS7WCR2;
  volatile uint32_t RESERVED_7C[1505];
  volatile uint32_t BUS1ERRADD;
  volatile uint32_t RESERVED_1804[3];
  volatile uint32_t BUS2ERRADD;
  volatile uint32_t RESERVED_1814[3];
  volatile uint32_t BUS3ERRADD;
  volatile uint32_t RESERVED_1824[3];
  volatile uint32_t BUS4ERRADD;
  volatile uint32_t RESERVED_1834[51];
  volatile uint32_t BTZF1ERRADD;
  volatile uint32_t RESERVED_1904[3];
  volatile uint32_t BTZF2ERRADD;
  volatile uint32_t RESERVED_1914[3];
  volatile uint32_t BTZF3ERRADD;
  volatile uint32_t RESERVED_1924[3];
  volatile uint32_t BTZF4ERRADD;
} zl_bus_t;

/* BUS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CS0MOD@0x2(16 位)、CS1MOD@0x12(16 位)、CS2MOD@0x22(16 位)、CS3MOD@0x32(16 位)、CS4MOD@0x42(16 位)、CS5MOD@0x52(16 位)、CS6MOD@0x62(16 位)、CS7MOD@0x72(16 位)、CS0CR@0x802(16 位)、CS0REC@0x80A(16 位)、CS1CR@0x812(16 位)、CS1REC@0x81A(16 位)、CS2CR@0x822(16 位)、CS2REC@0x82A(16 位)、CS3CR@0x832(16 位)、CS3REC@0x83A(16 位)、CS4CR@0x842(16 位)、CS4REC@0x84A(16 位)、CS5CR@0x852(16 位)、CS5REC@0x85A(16 位)、CS6CR@0x862(16 位)、CS6REC@0x86A(16 位)、CS7CR@0x872(16 位)、CS7REC@0x87A(16 位)、CSRECEN@0x880(16 位)、BUSSCNTFHBIU@0x1100(16 位)、BUSSCNTFLBIU@0x1104(16 位)、BUSSCNTS0BIU@0x1110(16 位)、BUSSCNTPSBIU@0x1120(16 位)、BUSSCNTPLBIU@0x1130(16 位)、BUSSCNTPHBIU@0x1134(16 位)、BUSSCNTEQBIU@0x1140(16 位)、BUSSCNTEOBIU@0x1144(16 位)、BUSSCNTECBIU@0x1148(16 位)、BUS1ERRRW@0x1804(8 位)、BUS2ERRRW@0x1814(8 位)、BUS3ERRRW@0x1824(8 位)、BUS4ERRRW@0x1834(8 位)、BTZF1ERRRW@0x1904(8 位)、BTZF2ERRRW@0x1914(8 位)、BTZF3ERRRW@0x1924(8 位)、BTZF4ERRRW@0x1934(8 位)、BUS1ERRSTAT@0x1A00(8 位)、BUS1ERRCLR@0x1A08(8 位)、BUS2ERRSTAT@0x1A10(8 位)、BUS2ERRCLR@0x1A18(8 位)、BUS3ERRSTAT@0x1A20(8 位)、DMACDTCERRSTAT@0x1A24(8 位)、BUS3ERRCLR@0x1A28(8 位)、DMACDTCERRCLR@0x1A2C(8 位)、BUS4ERRSTAT@0x1A30(8 位)、BUS4ERRCLR@0x1A38(8 位)
 */
#define ZL_BUS ((zl_bus_t *)0x40003000u)
typedef struct {
  volatile uint32_t DMSAR;
  volatile uint32_t DMDAR;
  volatile uint32_t DMCRA;
  volatile uint32_t DMCRB;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t DMOFR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t DMSRR;
  volatile uint32_t DMDRR;
  volatile uint32_t DMSBS;
  volatile uint32_t DMDBS;
} zl_dmac0_t;

/* DMAC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DMTMD@0x10(16 位)、DMINT@0x13(8 位)、DMAMD@0x14(16 位)、DMCNT@0x1C(8 位)、DMREQ@0x1D(8 位)、DMSTS@0x1E(8 位)、DMBWR@0x30(8 位)
 */
#define ZL_DMAC0 ((zl_dmac0_t *)0x40005000u)
#define ZL_DMAC1 ((zl_dmac0_t *)0x40005040u)
#define ZL_DMAC2 ((zl_dmac0_t *)0x40005080u)
#define ZL_DMAC3 ((zl_dmac0_t *)0x400050C0u)
#define ZL_DMAC4 ((zl_dmac0_t *)0x40005100u)
#define ZL_DMAC5 ((zl_dmac0_t *)0x40005140u)
#define ZL_DMAC6 ((zl_dmac0_t *)0x40005180u)
#define ZL_DMAC7 ((zl_dmac0_t *)0x400051C0u)
typedef struct {
  volatile uint32_t RESERVED_0[16];
  volatile uint32_t DMECHR;
} zl_dma_t;

/* DMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DMAST@0x0(8 位)
 */
#define ZL_DMA ((zl_dma_t *)0x40005200u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t DTCVBR;
  volatile uint32_t RESERVED_8[3];
  volatile uint32_t DTCVBR_SEC;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t DTEVR;
} zl_dtc_t;

/* DTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DTCCR@0x0(8 位)、DTCST@0xC(8 位)、DTCSTS@0xE(16 位)、DTCCR_SEC@0x10(8 位)
 */
#define ZL_DTC ((zl_dtc_t *)0x40005400u)
typedef struct {
  volatile uint32_t RESERVED_0[104];
  volatile uint32_t WUPEN0;
  volatile uint32_t WUPEN1;
  volatile uint32_t RESERVED_1A8[54];
  volatile uint32_t DELSR0;
  volatile uint32_t DELSR1;
  volatile uint32_t DELSR2;
  volatile uint32_t DELSR3;
  volatile uint32_t DELSR4;
  volatile uint32_t DELSR5;
  volatile uint32_t DELSR6;
  volatile uint32_t DELSR7;
  volatile uint32_t RESERVED_2A0[24];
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
  volatile uint32_t IELSR32;
  volatile uint32_t IELSR33;
  volatile uint32_t IELSR34;
  volatile uint32_t IELSR35;
  volatile uint32_t IELSR36;
  volatile uint32_t IELSR37;
  volatile uint32_t IELSR38;
  volatile uint32_t IELSR39;
  volatile uint32_t IELSR40;
  volatile uint32_t IELSR41;
  volatile uint32_t IELSR42;
  volatile uint32_t IELSR43;
  volatile uint32_t IELSR44;
  volatile uint32_t IELSR45;
  volatile uint32_t IELSR46;
  volatile uint32_t IELSR47;
  volatile uint32_t IELSR48;
  volatile uint32_t IELSR49;
  volatile uint32_t IELSR50;
  volatile uint32_t IELSR51;
  volatile uint32_t IELSR52;
  volatile uint32_t IELSR53;
  volatile uint32_t IELSR54;
  volatile uint32_t IELSR55;
  volatile uint32_t IELSR56;
  volatile uint32_t IELSR57;
  volatile uint32_t IELSR58;
  volatile uint32_t IELSR59;
  volatile uint32_t IELSR60;
  volatile uint32_t IELSR61;
  volatile uint32_t IELSR62;
  volatile uint32_t IELSR63;
  volatile uint32_t IELSR64;
  volatile uint32_t IELSR65;
  volatile uint32_t IELSR66;
  volatile uint32_t IELSR67;
  volatile uint32_t IELSR68;
  volatile uint32_t IELSR69;
  volatile uint32_t IELSR70;
  volatile uint32_t IELSR71;
  volatile uint32_t IELSR72;
  volatile uint32_t IELSR73;
  volatile uint32_t IELSR74;
  volatile uint32_t IELSR75;
  volatile uint32_t IELSR76;
  volatile uint32_t IELSR77;
  volatile uint32_t IELSR78;
  volatile uint32_t IELSR79;
  volatile uint32_t IELSR80;
  volatile uint32_t IELSR81;
  volatile uint32_t IELSR82;
  volatile uint32_t IELSR83;
  volatile uint32_t IELSR84;
  volatile uint32_t IELSR85;
  volatile uint32_t IELSR86;
  volatile uint32_t IELSR87;
  volatile uint32_t IELSR88;
  volatile uint32_t IELSR89;
  volatile uint32_t IELSR90;
  volatile uint32_t IELSR91;
  volatile uint32_t IELSR92;
  volatile uint32_t IELSR93;
  volatile uint32_t IELSR94;
  volatile uint32_t IELSR95;
} zl_icu_t;

/* ICU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IRQCR0@0x0(8 位)、IRQCR1@0x1(8 位)、IRQCR2@0x2(8 位)、IRQCR3@0x3(8 位)、IRQCR4@0x4(8 位)、IRQCR5@0x5(8 位)、IRQCR6@0x6(8 位)、IRQCR7@0x7(8 位)、IRQCR8@0x8(8 位)、IRQCR9@0x9(8 位)、IRQCR10@0xA(8 位)、IRQCR11@0xB(8 位)、IRQCR12@0xC(8 位)、IRQCR13@0xD(8 位)、IRQCR14@0xE(8 位)、IRQCR15@0xF(8 位)、NMICR@0x100(8 位)、NMIER@0x120(16 位)、NMICLR@0x130(16 位)、NMISR@0x140(16 位)、SELSR0@0x200(16 位)
 */
#define ZL_ICU ((zl_icu_t *)0x40006000u)
typedef struct {
  volatile uint32_t CCACTL;
  volatile uint32_t CCAFCT;
  volatile uint32_t CCALCF;
  volatile uint32_t RESERVED_C[13];
  volatile uint32_t SCACTL;
  volatile uint32_t SCAFCT;
  volatile uint32_t SCALCF;
  volatile uint32_t RESERVED_4C[109];
  volatile uint32_t CAPOAD;
  volatile uint32_t CAPRCR;
} zl_cache_t;

#define ZL_CACHE ((zl_cache_t *)0x40007000u)
typedef struct {
  volatile uint32_t CSAR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t SRAMSAR;
  volatile uint32_t STBRAMSAR;
  volatile uint32_t RESERVED_18[6];
  volatile uint32_t DTCSAR;
  volatile uint32_t DMACSAR;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t ICUSARA;
  volatile uint32_t ICUSARB;
  volatile uint32_t ICUSARC;
  volatile uint32_t ICUSARD;
  volatile uint32_t RESERVED_50;
  volatile uint32_t ICUSARF;
  volatile uint32_t RESERVED_58[6];
  volatile uint32_t ICUSARG;
  volatile uint32_t ICUSARH;
  volatile uint32_t ICUSARI;
  volatile uint32_t RESERVED_7C[33];
  volatile uint32_t BUSSARA;
  volatile uint32_t BUSSARB;
  volatile uint32_t RESERVED_108[10];
  volatile uint32_t MMPUSARA;
  volatile uint32_t MMPUSARB;
  volatile uint32_t RESERVED_138[18];
  volatile uint32_t TZFSAR;
  volatile uint32_t RESERVED_184[11];
  volatile uint32_t CPUDSAR;
} zl_cpscu_t;

#define ZL_CPSCU ((zl_cpscu_t *)0x40008000u)
typedef struct {
  volatile uint32_t DBGSTR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t DBGSTOPCR;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0x4001B000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_fcache_t;

/* FCACHE：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FCACHEE@0x0(16 位)、FCACHEIV@0x4(16 位)、FLWT@0x1C(8 位)、FSAR@0x40(16 位)
 */
#define ZL_FCACHE ((zl_fcache_t *)0x4001C100u)
typedef struct {
  volatile uint32_t RESERVED_0[8];
  volatile uint32_t SCKDIVCR;
  volatile uint32_t RESERVED_24[25];
  volatile uint32_t SNZREQCR1;
  volatile uint32_t RESERVED_8C[3];
  volatile uint32_t SNZREQCR0;
  volatile uint32_t RESERVED_9C[201];
  volatile uint32_t CGFSAR;
  volatile uint32_t RSTSAR;
  volatile uint32_t LPMSAR;
  volatile uint32_t LVDSAR;
  volatile uint32_t BBFSAR;
  volatile uint32_t RESERVED_3D4[3];
  volatile uint32_t DPFSAR;
} zl_sysc_t;

/* SYSC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SBYCR@0xC(16 位)、SCKSCR@0x26(8 位)、PLLCCR@0x28(16 位)、PLLCR@0x2A(8 位)、BCKCR@0x30(8 位)、MOSCCR@0x32(8 位)、HOCOCR@0x36(8 位)、MOCOCR@0x38(8 位)、FLLCR1@0x39(8 位)、FLLCR2@0x3A(16 位)、OSCSF@0x3C(8 位)、CKOCR@0x3E(8 位)、TRCKCR@0x3F(8 位)、OSTDCR@0x40(8 位)、OSTDSR@0x41(8 位)、PLL2CCR@0x48(16 位)、PLL2CR@0x4A(8 位)、EBCKOCR@0x52(8 位)、MOCOUTCR@0x61(8 位)、HOCOUTCR@0x62(8 位)、USBCKDIVCR@0x6C(8 位)、OCTACKDIVCR@0x6D(8 位)、USBCKCR@0x74(8 位)、OCTACKCR@0x75(8 位)、SNZCR@0x92(8 位)、SNZEDCR0@0x94(8 位)、SNZEDCR1@0x95(8 位)、OPCCR@0xA0(8 位)、MOSCWTCR@0xA2(8 位)、SOPCCR@0xAA(8 位)、RSTSR1@0xC0(16 位)、LVD1CR1@0xE0(8 位)、LVD1SR@0xE1(8 位)、LVD2CR1@0xE2(8 位)、LVD2SR@0xE3(8 位)、PRCR@0x3FE(16 位)、DPSBYCR@0x400(8 位)、DPSWCR@0x401(8 位)、DPSIER0@0x402(8 位)、DPSIER1@0x403(8 位)、DPSIER2@0x404(8 位)、DPSIER3@0x405(8 位)、DPSIFR0@0x406(8 位)、DPSIFR1@0x407(8 位)、DPSIFR2@0x408(8 位)、DPSIFR3@0x409(8 位)、DPSIEGR0@0x40A(8 位)、DPSIEGR1@0x40B(8 位)、DPSIEGR2@0x40C(8 位)、SYOCDCR@0x40E(8 位)、RSTSR0@0x410(8 位)、RSTSR2@0x411(8 位)、MOMCR@0x413(8 位)、FWEPROR@0x416(8 位)、LVD1CMPCR@0x417(8 位)、LVD2CMPCR@0x418(8 位)、LVD1CR0@0x41A(8 位)、LVD2CR0@0x41B(8 位)、VBATTMNSELR@0x41D(8 位)、VBATTMONR@0x41E(8 位)、SOSCCR@0x480(8 位)、SOMCR@0x481(8 位)、LOCOCR@0x490(8 位)、LOCOUTCR@0x492(8 位)、VBTICTLR@0x4BB(8 位)、VBTBER@0x4C0(8 位)、VBTBKR_0_@0x500(8 位)、VBTBKR_1_@0x501(8 位)、VBTBKR_2_@0x502(8 位)、VBTBKR_3_@0x503(8 位)、VBTBKR_4_@0x504(8 位)、VBTBKR_5_@0x505(8 位)、VBTBKR_6_@0x506(8 位)、VBTBKR_7_@0x507(8 位)、VBTBKR_8_@0x508(8 位)、VBTBKR_9_@0x509(8 位)、VBTBKR_10_@0x50A(8 位)、VBTBKR_11_@0x50B(8 位)、VBTBKR_12_@0x50C(8 位)、VBTBKR_13_@0x50D(8 位)、VBTBKR_14_@0x50E(8 位)、VBTBKR_15_@0x50F(8 位)、VBTBKR_16_@0x510(8 位)、VBTBKR_17_@0x511(8 位)、VBTBKR_18_@0x512(8 位)、VBTBKR_19_@0x513(8 位)、VBTBKR_20_@0x514(8 位)、VBTBKR_21_@0x515(8 位)、VBTBKR_22_@0x516(8 位)、VBTBKR_23_@0x517(8 位)、VBTBKR_24_@0x518(8 位)、VBTBKR_25_@0x519(8 位)、VBTBKR_26_@0x51A(8 位)、VBTBKR_27_@0x51B(8 位)、VBTBKR_28_@0x51C(8 位)、VBTBKR_29_@0x51D(8 位)、VBTBKR_30_@0x51E(8 位)、VBTBKR_31_@0x51F(8 位)、VBTBKR_32_@0x520(8 位)、VBTBKR_33_@0x521(8 位)、VBTBKR_34_@0x522(8 位)、VBTBKR_35_@0x523(8 位)、VBTBKR_36_@0x524(8 位)、VBTBKR_37_@0x525(8 位)、VBTBKR_38_@0x526(8 位)、VBTBKR_39_@0x527(8 位)、VBTBKR_40_@0x528(8 位)、VBTBKR_41_@0x529(8 位)、VBTBKR_42_@0x52A(8 位)、VBTBKR_43_@0x52B(8 位)、VBTBKR_44_@0x52C(8 位)、VBTBKR_45_@0x52D(8 位)、VBTBKR_46_@0x52E(8 位)、VBTBKR_47_@0x52F(8 位)、VBTBKR_48_@0x530(8 位)、VBTBKR_49_@0x531(8 位)、VBTBKR_50_@0x532(8 位)、VBTBKR_51_@0x533(8 位)、VBTBKR_52_@0x534(8 位)、VBTBKR_53_@0x535(8 位)、VBTBKR_54_@0x536(8 位)、VBTBKR_55_@0x537(8 位)、VBTBKR_56_@0x538(8 位)、VBTBKR_57_@0x539(8 位)、VBTBKR_58_@0x53A(8 位)、VBTBKR_59_@0x53B(8 位)、VBTBKR_60_@0x53C(8 位)、VBTBKR_61_@0x53D(8 位)、VBTBKR_62_@0x53E(8 位)、VBTBKR_63_@0x53F(8 位)、VBTBKR_64_@0x540(8 位)、VBTBKR_65_@0x541(8 位)、VBTBKR_66_@0x542(8 位)、VBTBKR_67_@0x543(8 位)、VBTBKR_68_@0x544(8 位)、VBTBKR_69_@0x545(8 位)、VBTBKR_70_@0x546(8 位)、VBTBKR_71_@0x547(8 位)、VBTBKR_72_@0x548(8 位)、VBTBKR_73_@0x549(8 位)、VBTBKR_74_@0x54A(8 位)、VBTBKR_75_@0x54B(8 位)、VBTBKR_76_@0x54C(8 位)、VBTBKR_77_@0x54D(8 位)、VBTBKR_78_@0x54E(8 位)、VBTBKR_79_@0x54F(8 位)、VBTBKR_80_@0x550(8 位)、VBTBKR_81_@0x551(8 位)、VBTBKR_82_@0x552(8 位)、VBTBKR_83_@0x553(8 位)、VBTBKR_84_@0x554(8 位)、VBTBKR_85_@0x555(8 位)、VBTBKR_86_@0x556(8 位)、VBTBKR_87_@0x557(8 位)、VBTBKR_88_@0x558(8 位)、VBTBKR_89_@0x559(8 位)、VBTBKR_90_@0x55A(8 位)、VBTBKR_91_@0x55B(8 位)、VBTBKR_92_@0x55C(8 位)、VBTBKR_93_@0x55D(8 位)、VBTBKR_94_@0x55E(8 位)、VBTBKR_95_@0x55F(8 位)、VBTBKR_96_@0x560(8 位)、VBTBKR_97_@0x561(8 位)、VBTBKR_98_@0x562(8 位)、VBTBKR_99_@0x563(8 位)、VBTBKR_100_@0x564(8 位)、VBTBKR_101_@0x565(8 位)、VBTBKR_102_@0x566(8 位)、VBTBKR_103_@0x567(8 位)、VBTBKR_104_@0x568(8 位)、VBTBKR_105_@0x569(8 位)、VBTBKR_106_@0x56A(8 位)、VBTBKR_107_@0x56B(8 位)、VBTBKR_108_@0x56C(8 位)、VBTBKR_109_@0x56D(8 位)、VBTBKR_110_@0x56E(8 位)、VBTBKR_111_@0x56F(8 位)、VBTBKR_112_@0x570(8 位)、VBTBKR_113_@0x571(8 位)、VBTBKR_114_@0x572(8 位)、VBTBKR_115_@0x573(8 位)、VBTBKR_116_@0x574(8 位)、VBTBKR_117_@0x575(8 位)、VBTBKR_118_@0x576(8 位)、VBTBKR_119_@0x577(8 位)、VBTBKR_120_@0x578(8 位)、VBTBKR_121_@0x579(8 位)、VBTBKR_122_@0x57A(8 位)、VBTBKR_123_@0x57B(8 位)、VBTBKR_124_@0x57C(8 位)、VBTBKR_125_@0x57D(8 位)、VBTBKR_126_@0x57E(8 位)、VBTBKR_127_@0x57F(8 位)
 */
#define ZL_SYSC ((zl_sysc_t *)0x4001E000u)
typedef struct {
  volatile uint32_t PCNTR1;
  volatile uint32_t PCNTR2;
  volatile uint32_t PCNTR3;
} zl_port0_t;

/* PORT0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PODR@0x0(16 位)、PDR@0x2(16 位)、PIDR@0x6(16 位)、PORR@0x8(16 位)、POSR@0xA(16 位)
 */
#define ZL_PORT0 ((zl_port0_t *)0x40080000u)
typedef struct {
  volatile uint32_t PCNTR1;
  volatile uint32_t PCNTR2;
  volatile uint32_t PCNTR3;
  volatile uint32_t PCNTR4;
} zl_port1_t;

/* PORT1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PODR@0x0(16 位)、PDR@0x2(16 位)、EIDR@0x4(16 位)、PIDR@0x6(16 位)、PORR@0x8(16 位)、POSR@0xA(16 位)、EORR@0xC(16 位)、EOSR@0xE(16 位)
 */
#define ZL_PORT1 ((zl_port1_t *)0x40080020u)
#define ZL_PORT2 ((zl_port1_t *)0x40080040u)
#define ZL_PORT3 ((zl_port1_t *)0x40080060u)
#define ZL_PORT4 ((zl_port1_t *)0x40080080u)
#define ZL_PORT5 ((zl_port0_t *)0x400800A0u)
#define ZL_PORT6 ((zl_port0_t *)0x400800C0u)
#define ZL_PORT7 ((zl_port0_t *)0x400800E0u)
#define ZL_PORT8 ((zl_port0_t *)0x40080100u)
typedef struct {
  volatile uint32_t P000PFS;
  volatile uint32_t P001PFS;
  volatile uint32_t P002PFS;
  volatile uint32_t P003PFS;
  volatile uint32_t P004PFS;
  volatile uint32_t P005PFS;
  volatile uint32_t P006PFS;
  volatile uint32_t P007PFS;
  volatile uint32_t P008PFS;
  volatile uint32_t P009PFS;
  volatile uint32_t RESERVED_28[4];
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
  volatile uint32_t P113PFS;
  volatile uint32_t P114PFS;
  volatile uint32_t P115PFS;
  volatile uint32_t P200PFS;
  volatile uint32_t P201PFS;
  volatile uint32_t P202PFS;
  volatile uint32_t P203PFS;
  volatile uint32_t P204PFS;
  volatile uint32_t P205PFS;
  volatile uint32_t P206PFS;
  volatile uint32_t P207PFS;
  volatile uint32_t P208PFS;
  volatile uint32_t P209PFS;
  volatile uint32_t P210PFS;
  volatile uint32_t P211PFS;
  volatile uint32_t P212PFS;
  volatile uint32_t P213PFS;
  volatile uint32_t P214PFS;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t P300PFS;
  volatile uint32_t P301PFS;
  volatile uint32_t P302PFS;
  volatile uint32_t P303PFS;
  volatile uint32_t P304PFS;
  volatile uint32_t P305PFS;
  volatile uint32_t P306PFS;
  volatile uint32_t P307PFS;
  volatile uint32_t P308PFS;
  volatile uint32_t P309PFS;
  volatile uint32_t P310PFS;
  volatile uint32_t P311PFS;
  volatile uint32_t P312PFS;
  volatile uint32_t P313PFS;
  volatile uint32_t RESERVED_F8[2];
  volatile uint32_t P400PFS;
  volatile uint32_t P401PFS;
  volatile uint32_t P402PFS;
  volatile uint32_t P403PFS;
  volatile uint32_t P404PFS;
  volatile uint32_t P405PFS;
  volatile uint32_t P406PFS;
  volatile uint32_t P407PFS;
  volatile uint32_t P408PFS;
  volatile uint32_t P409PFS;
  volatile uint32_t P410PFS;
  volatile uint32_t P411PFS;
  volatile uint32_t P412PFS;
  volatile uint32_t P413PFS;
  volatile uint32_t P414PFS;
  volatile uint32_t P415PFS;
  volatile uint32_t P500PFS;
  volatile uint32_t P501PFS;
  volatile uint32_t P502PFS;
  volatile uint32_t P503PFS;
  volatile uint32_t P504PFS;
  volatile uint32_t P505PFS;
  volatile uint32_t P506PFS;
  volatile uint32_t P507PFS;
  volatile uint32_t RESERVED_160[3];
  volatile uint32_t P511PFS;
  volatile uint32_t P512PFS;
  volatile uint32_t RESERVED_174[3];
  volatile uint32_t P600PFS;
  volatile uint32_t P601PFS;
  volatile uint32_t P602PFS;
  volatile uint32_t P603PFS;
  volatile uint32_t P604PFS;
  volatile uint32_t P605PFS;
  volatile uint32_t RESERVED_198[2];
  volatile uint32_t P608PFS;
  volatile uint32_t P609PFS;
  volatile uint32_t P610PFS;
  volatile uint32_t P611PFS;
  volatile uint32_t P612PFS;
  volatile uint32_t P613PFS;
  volatile uint32_t P614PFS;
  volatile uint32_t RESERVED_1BC;
  volatile uint32_t P700PFS;
  volatile uint32_t P701PFS;
  volatile uint32_t P702PFS;
  volatile uint32_t P703PFS;
  volatile uint32_t P704PFS;
  volatile uint32_t P705PFS;
  volatile uint32_t RESERVED_1D8[2];
  volatile uint32_t P708PFS;
  volatile uint32_t P709PFS;
  volatile uint32_t P710PFS;
  volatile uint32_t P711PFS;
  volatile uint32_t P712PFS;
  volatile uint32_t P713PFS;
  volatile uint32_t RESERVED_1F8[2];
  volatile uint32_t P800PFS;
  volatile uint32_t P801PFS;
} zl_pfs_t;

/* PFS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   P000PFS_HA@0x2(16 位)、P000PFS_BY@0x3(8 位)、P001PFS_HA@0x6(16 位)、P001PFS_BY@0x7(8 位)、P002PFS_HA@0xA(16 位)、P002PFS_BY@0xB(8 位)、P003PFS_HA@0xE(16 位)、P003PFS_BY@0xF(8 位)、P004PFS_HA@0x12(16 位)、P004PFS_BY@0x13(8 位)、P005PFS_HA@0x16(16 位)、P005PFS_BY@0x17(8 位)、P006PFS_HA@0x1A(16 位)、P006PFS_BY@0x1B(8 位)、P007PFS_HA@0x1E(16 位)、P007PFS_BY@0x1F(8 位)、P008PFS_HA@0x22(16 位)、P008PFS_BY@0x23(8 位)、P009PFS_HA@0x26(16 位)、P009PFS_BY@0x27(8 位)、P014PFS_HA@0x3A(16 位)、P014PFS_BY@0x3B(8 位)、P015PFS_HA@0x3E(16 位)、P015PFS_BY@0x3F(8 位)、P100PFS_HA@0x42(16 位)、P100PFS_BY@0x43(8 位)、P101PFS_HA@0x46(16 位)、P101PFS_BY@0x47(8 位)、P102PFS_HA@0x4A(16 位)、P102PFS_BY@0x4B(8 位)、P103PFS_HA@0x4E(16 位)、P103PFS_BY@0x4F(8 位)、P104PFS_HA@0x52(16 位)、P104PFS_BY@0x53(8 位)、P105PFS_HA@0x56(16 位)、P105PFS_BY@0x57(8 位)、P106PFS_HA@0x5A(16 位)、P106PFS_BY@0x5B(8 位)、P107PFS_HA@0x5E(16 位)、P107PFS_BY@0x5F(8 位)、P108PFS_HA@0x62(16 位)、P108PFS_BY@0x63(8 位)、P109PFS_HA@0x66(16 位)、P109PFS_BY@0x67(8 位)、P110PFS_HA@0x6A(16 位)、P110PFS_BY@0x6B(8 位)、P111PFS_HA@0x6E(16 位)、P111PFS_BY@0x6F(8 位)、P112PFS_HA@0x72(16 位)、P112PFS_BY@0x73(8 位)、P113PFS_HA@0x76(16 位)、P113PFS_BY@0x77(8 位)、P114PFS_HA@0x7A(16 位)、P114PFS_BY@0x7B(8 位)、P115PFS_HA@0x7E(16 位)、P115PFS_BY@0x7F(8 位)、P200PFS_HA@0x82(16 位)、P200PFS_BY@0x83(8 位)、P201PFS_HA@0x86(16 位)、P201PFS_BY@0x87(8 位)、P202PFS_HA@0x8A(16 位)、P202PFS_BY@0x8B(8 位)、P203PFS_HA@0x8E(16 位)、P203PFS_BY@0x8F(8 位)、P204PFS_HA@0x92(16 位)、P204PFS_BY@0x93(8 位)、P205PFS_HA@0x96(16 位)、P205PFS_BY@0x97(8 位)、P206PFS_HA@0x9A(16 位)、P206PFS_BY@0x9B(8 位)、P207PFS_HA@0x9E(16 位)、P207PFS_BY@0x9F(8 位)、P208PFS_HA@0xA2(16 位)、P208PFS_BY@0xA3(8 位)、P209PFS_HA@0xA6(16 位)、P209PFS_BY@0xA7(8 位)、P210PFS_HA@0xAA(16 位)、P210PFS_BY@0xAB(8 位)、P211PFS_HA@0xAE(16 位)、P211PFS_BY@0xAF(8 位)、P212PFS_HA@0xB2(16 位)、P212PFS_BY@0xB3(8 位)、P213PFS_HA@0xB6(16 位)、P213PFS_BY@0xB7(8 位)、P214PFS_HA@0xBA(16 位)、P214PFS_BY@0xBB(8 位)、P300PFS_HA@0xC2(16 位)、P300PFS_BY@0xC3(8 位)、P301PFS_HA@0xC6(16 位)、P301PFS_BY@0xC7(8 位)、P302PFS_HA@0xCA(16 位)、P302PFS_BY@0xCB(8 位)、P303PFS_HA@0xCE(16 位)、P303PFS_BY@0xCF(8 位)、P304PFS_HA@0xD2(16 位)、P304PFS_BY@0xD3(8 位)、P305PFS_HA@0xD6(16 位)、P305PFS_BY@0xD7(8 位)、P306PFS_HA@0xDA(16 位)、P306PFS_BY@0xDB(8 位)、P307PFS_HA@0xDE(16 位)、P307PFS_BY@0xDF(8 位)、P308PFS_HA@0xE2(16 位)、P308PFS_BY@0xE3(8 位)、P309PFS_HA@0xE6(16 位)、P309PFS_BY@0xE7(8 位)、P310PFS_HA@0xEA(16 位)、P310PFS_BY@0xEB(8 位)、P311PFS_HA@0xEE(16 位)、P311PFS_BY@0xEF(8 位)、P312PFS_HA@0xF2(16 位)、P312PFS_BY@0xF3(8 位)、P313PFS_HA@0xF6(16 位)、P313PFS_BY@0xF7(8 位)、P400PFS_HA@0x102(16 位)、P400PFS_BY@0x103(8 位)、P401PFS_HA@0x106(16 位)、P401PFS_BY@0x107(8 位)、P402PFS_HA@0x10A(16 位)、P402PFS_BY@0x10B(8 位)、P403PFS_HA@0x10E(16 位)、P403PFS_BY@0x10F(8 位)、P404PFS_HA@0x112(16 位)、P404PFS_BY@0x113(8 位)、P405PFS_HA@0x116(16 位)、P405PFS_BY@0x117(8 位)、P406PFS_HA@0x11A(16 位)、P406PFS_BY@0x11B(8 位)、P407PFS_HA@0x11E(16 位)、P407PFS_BY@0x11F(8 位)、P408PFS_HA@0x122(16 位)、P408PFS_BY@0x123(8 位)、P409PFS_HA@0x126(16 位)、P409PFS_BY@0x127(8 位)、P410PFS_HA@0x12A(16 位)、P410PFS_BY@0x12B(8 位)、P411PFS_HA@0x12E(16 位)、P411PFS_BY@0x12F(8 位)、P412PFS_HA@0x132(16 位)、P412PFS_BY@0x133(8 位)、P413PFS_HA@0x136(16 位)、P413PFS_BY@0x137(8 位)、P414PFS_HA@0x13A(16 位)、P414PFS_BY@0x13B(8 位)、P415PFS_HA@0x13E(16 位)、P415PFS_BY@0x13F(8 位)、P500PFS_HA@0x142(16 位)、P500PFS_BY@0x143(8 位)、P501PFS_HA@0x146(16 位)、P501PFS_BY@0x147(8 位)、P502PFS_HA@0x14A(16 位)、P502PFS_BY@0x14B(8 位)、P503PFS_HA@0x14E(16 位)、P503PFS_BY@0x14F(8 位)、P504PFS_HA@0x152(16 位)、P504PFS_BY@0x153(8 位)、P505PFS_HA@0x156(16 位)、P505PFS_BY@0x157(8 位)、P506PFS_HA@0x15A(16 位)、P506PFS_BY@0x15B(8 位)、P507PFS_HA@0x15E(16 位)、P507PFS_BY@0x15F(8 位)、P511PFS_HA@0x16E(16 位)、P511PFS_BY@0x16F(8 位)、P512PFS_HA@0x172(16 位)、P512PFS_BY@0x173(8 位)、P600PFS_HA@0x182(16 位)、P600PFS_BY@0x183(8 位)、P601PFS_HA@0x186(16 位)、P601PFS_BY@0x187(8 位)、P602PFS_HA@0x18A(16 位)、P602PFS_BY@0x18B(8 位)、P603PFS_HA@0x18E(16 位)、P603PFS_BY@0x18F(8 位)、P604PFS_HA@0x192(16 位)、P604PFS_BY@0x193(8 位)、P605PFS_HA@0x196(16 位)、P605PFS_BY@0x197(8 位)、P608PFS_HA@0x1A2(16 位)、P608PFS_BY@0x1A3(8 位)、P609PFS_HA@0x1A6(16 位)、P609PFS_BY@0x1A7(8 位)、P610PFS_HA@0x1AA(16 位)、P610PFS_BY@0x1AB(8 位)、P611PFS_HA@0x1AE(16 位)、P611PFS_BY@0x1AF(8 位)、P612PFS_HA@0x1B2(16 位)、P612PFS_BY@0x1B3(8 位)、P613PFS_HA@0x1B6(16 位)、P613PFS_BY@0x1B7(8 位)、P614PFS_HA@0x1BA(16 位)、P614PFS_BY@0x1BB(8 位)、P700PFS_HA@0x1C2(16 位)、P700PFS_BY@0x1C3(8 位)、P701PFS_HA@0x1C6(16 位)、P701PFS_BY@0x1C7(8 位)、P702PFS_HA@0x1CA(16 位)、P702PFS_BY@0x1CB(8 位)、P703PFS_HA@0x1CE(16 位)、P703PFS_BY@0x1CF(8 位)、P704PFS_HA@0x1D2(16 位)、P704PFS_BY@0x1D3(8 位)、P705PFS_HA@0x1D6(16 位)、P705PFS_BY@0x1D7(8 位)、P708PFS_HA@0x1E2(16 位)、P708PFS_BY@0x1E3(8 位)、P709PFS_HA@0x1E6(16 位)、P709PFS_BY@0x1E7(8 位)、P710PFS_HA@0x1EA(16 位)、P710PFS_BY@0x1EB(8 位)、P711PFS_HA@0x1EE(16 位)、P711PFS_BY@0x1EF(8 位)、P712PFS_HA@0x1F2(16 位)、P712PFS_BY@0x1F3(8 位)、P713PFS_HA@0x1F6(16 位)、P713PFS_BY@0x1F7(8 位)、P800PFS_HA@0x202(16 位)、P800PFS_BY@0x203(8 位)、P801PFS_HA@0x206(16 位)、P801PFS_BY@0x207(8 位)、PFENET@0x500(8 位)、PWPR@0x503(8 位)、PWPRS@0x505(8 位)、P0SAR@0x510(16 位)、P1SAR@0x512(16 位)、P2SAR@0x514(16 位)、P3SAR@0x516(16 位)、P4SAR@0x518(16 位)、P5SAR@0x51A(16 位)、P6SAR@0x51C(16 位)、P7SAR@0x51E(16 位)、P8SAR@0x520(16 位)
 */
#define ZL_PFS ((zl_pfs_t *)0x40080800u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_elc_t;

/* ELC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ELCR@0x0(8 位)、ELSEGR0@0x2(8 位)、ELSEGR1@0x4(8 位)、ELSR0@0x10(16 位)、ELSR1@0x14(16 位)、ELSR2@0x18(16 位)、ELSR3@0x1C(16 位)、ELSR4@0x20(16 位)、ELSR5@0x24(16 位)、ELSR6@0x28(16 位)、ELSR7@0x2C(16 位)、ELSR8@0x30(16 位)、ELSR9@0x34(16 位)、ELSR10@0x38(16 位)、ELSR11@0x3C(16 位)、ELSR12@0x40(16 位)、ELSR13@0x44(16 位)、ELSR14@0x48(16 位)、ELSR15@0x4C(16 位)、ELSR16@0x50(16 位)、ELSR17@0x54(16 位)、ELSR18@0x58(16 位)、ELCSARA@0x74(16 位)、ELCSARB@0x78(16 位)、ELCSARC@0x7C(16 位)
 */
#define ZL_ELC ((zl_elc_t *)0x40082000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R64CNT@0x0(8 位)、BCNT0@0x2(8 位)、RSECCNT@0x2(8 位)、BCNT1@0x4(8 位)、RMINCNT@0x4(8 位)、BCNT2@0x6(8 位)、RHRCNT@0x6(8 位)、BCNT3@0x8(8 位)、RWKCNT@0x8(8 位)、RDAYCNT@0xA(8 位)、RMONCNT@0xC(8 位)、RYRCNT@0xE(16 位)、BCNT0AR@0x10(8 位)、RSECAR@0x10(8 位)、BCNT1AR@0x12(8 位)、RMINAR@0x12(8 位)、BCNT2AR@0x14(8 位)、RHRAR@0x14(8 位)、BCNT3AR@0x16(8 位)、RWKAR@0x16(8 位)、BCNT0AER@0x18(8 位)、RDAYAR@0x18(8 位)、BCNT1AER@0x1A(8 位)、RMONAR@0x1A(8 位)、BCNT2AER@0x1C(16 位)、RYRAR@0x1C(16 位)、BCNT3AER@0x1E(8 位)、RYRAREN@0x1E(8 位)、RCR1@0x22(8 位)、RCR2@0x24(8 位)、RCR2_BCNT@0x24(8 位)、RCR4@0x28(8 位)、RFRH@0x2A(16 位)、RFRL@0x2C(16 位)、RADJ@0x2E(8 位)、RTCCR0@0x40(8 位)、RTCCR1@0x42(8 位)、RTCCR2@0x44(8 位)、BCNT0CP0@0x52(8 位)、RSECCP0@0x52(8 位)、BCNT1CP0@0x54(8 位)、RMINCP0@0x54(8 位)、BCNT2CP0@0x56(8 位)、RHRCP0@0x56(8 位)、BCNT3CP0@0x5A(8 位)、RDAYCP0@0x5A(8 位)、RMONCP0@0x5C(8 位)、BCNT0CP1@0x62(8 位)、RSECCP1@0x62(8 位)、BCNT1CP1@0x64(8 位)、RMINCP1@0x64(8 位)、BCNT2CP1@0x66(8 位)、RHRCP1@0x66(8 位)、BCNT3CP1@0x6A(8 位)、RDAYCP1@0x6A(8 位)、RMONCP1@0x6C(8 位)、BCNT0CP2@0x72(8 位)、RSECCP2@0x72(8 位)、BCNT1CP2@0x74(8 位)、RMINCP2@0x74(8 位)、BCNT2CP2@0x76(8 位)、RHRCP2@0x76(8 位)、BCNT3CP2@0x7A(8 位)、RDAYCP2@0x7A(8 位)、RMONCP2@0x7C(8 位)
 */
#define ZL_RTC ((zl_rtc_t *)0x40083000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iwdt_t;

/* IWDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IWDTRR@0x0(8 位)、IWDTSR@0x4(16 位)
 */
#define ZL_IWDT ((zl_iwdt_t *)0x40083200u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wdt_t;

/* WDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   WDTRR@0x0(8 位)、WDTCR@0x2(16 位)、WDTSR@0x4(16 位)、WDTRCR@0x6(8 位)、WDTCSTPR@0x8(8 位)
 */
#define ZL_WDT ((zl_wdt_t *)0x40083400u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cac_t;

/* CAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CACR0@0x0(8 位)、CACR1@0x1(8 位)、CACR2@0x2(8 位)、CAICR@0x3(8 位)、CASTR@0x4(8 位)、CAULVR@0x6(16 位)、CALLVR@0x8(16 位)、CACNTBR@0xA(16 位)
 */
#define ZL_CAC ((zl_cac_t *)0x40083600u)
typedef struct {
  volatile uint32_t MSTPCRA;
  volatile uint32_t MSTPCRB;
  volatile uint32_t MSTPCRC;
  volatile uint32_t MSTPCRD;
  volatile uint32_t MSTPCRE;
} zl_mstp_t;

#define ZL_MSTP ((zl_mstp_t *)0x40084000u)
typedef struct {
  volatile uint32_t POEGGA;
  volatile uint32_t RESERVED_4[63];
  volatile uint32_t POEGGB;
  volatile uint32_t RESERVED_104[63];
  volatile uint32_t POEGGC;
  volatile uint32_t RESERVED_204[63];
  volatile uint32_t POEGGD;
} zl_poeg_t;

#define ZL_POEG ((zl_poeg_t *)0x4008A000u)
typedef struct {
  volatile uint32_t RESERVED_0[44];
  volatile uint32_t BCCTRL1;
  volatile uint32_t BCCTRL2;
  volatile uint32_t RESERVED_B8[15];
  volatile uint32_t PHYSECTRL;
  volatile uint32_t RESERVED_F8[194];
  volatile uint32_t DPUSR0R;
  volatile uint32_t DPUSR1R;
} zl_usbfs_t;

/* USBFS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SYSCFG@0x0(16 位)、SYSSTS0@0x4(16 位)、DVSTCTR0@0x8(16 位)、CFIFO@0x14(16 位)、CFIFOL@0x14(8 位)、D0FIFO@0x18(16 位)、D0FIFOL@0x18(8 位)、D1FIFO@0x1C(16 位)、D1FIFOL@0x1C(8 位)、CFIFOSEL@0x20(16 位)、CFIFOCTR@0x22(16 位)、D0FIFOSEL@0x28(16 位)、D0FIFOCTR@0x2A(16 位)、D1FIFOSEL@0x2C(16 位)、D1FIFOCTR@0x2E(16 位)、INTENB0@0x30(16 位)、INTENB1@0x32(16 位)、BRDYENB@0x36(16 位)、NRDYENB@0x38(16 位)、BEMPENB@0x3A(16 位)、SOFCFG@0x3C(16 位)、INTSTS0@0x40(16 位)、INTSTS1@0x42(16 位)、BRDYSTS@0x46(16 位)、NRDYSTS@0x48(16 位)、BEMPSTS@0x4A(16 位)、FRMNUM@0x4C(16 位)、DVCHGR@0x4E(16 位)、USBADDR@0x50(16 位)、USBREQ@0x54(16 位)、USBVAL@0x56(16 位)、USBINDX@0x58(16 位)、USBLENG@0x5A(16 位)、DCPCFG@0x5C(16 位)、DCPMAXP@0x5E(16 位)、DCPCTR@0x60(16 位)、PIPESEL@0x64(16 位)、PIPECFG@0x68(16 位)、PIPEMAXP@0x6C(16 位)、PIPEPERI@0x6E(16 位)、PIPE1CTR@0x70(16 位)、PIPE2CTR@0x72(16 位)、PIPE3CTR@0x74(16 位)、PIPE4CTR@0x76(16 位)、PIPE5CTR@0x78(16 位)、PIPE6CTR@0x7A(16 位)、PIPE7CTR@0x7C(16 位)、PIPE8CTR@0x7E(16 位)、PIPE9CTR@0x80(16 位)、PIPE1TRE@0x90(16 位)、PIPE1TRN@0x92(16 位)、PIPE2TRE@0x94(16 位)、PIPE2TRN@0x96(16 位)、PIPE3TRE@0x98(16 位)、PIPE3TRN@0x9A(16 位)、PIPE4TRE@0x9C(16 位)、PIPE4TRN@0x9E(16 位)、PIPE5TRE@0xA0(16 位)、PIPE5TRN@0xA2(16 位)、DEVADD0@0xD0(16 位)、DEVADD1@0xD2(16 位)、DEVADD2@0xD4(16 位)、DEVADD3@0xD6(16 位)、DEVADD4@0xD8(16 位)、DEVADD5@0xDA(16 位)
 */
#define ZL_USBFS ((zl_usbfs_t *)0x40090000u)
typedef struct {
  volatile uint32_t SD_CMD;
  volatile uint32_t RESERVED_4;
  volatile uint32_t SD_ARG;
  volatile uint32_t SD_ARG1;
  volatile uint32_t SD_STOP;
  volatile uint32_t SD_SECCNT;
  volatile uint32_t SD_RSP10;
  volatile uint32_t SD_RSP1;
  volatile uint32_t SD_RSP32;
  volatile uint32_t SD_RSP3;
  volatile uint32_t SD_RSP54;
  volatile uint32_t SD_RSP5;
  volatile uint32_t SD_RSP76;
  volatile uint32_t SD_RSP7;
  volatile uint32_t SD_INFO1;
  volatile uint32_t SD_INFO2;
  volatile uint32_t SD_INFO1_MASK;
  volatile uint32_t SD_INFO2_MASK;
  volatile uint32_t SD_CLK_CTRL;
  volatile uint32_t SD_SIZE;
  volatile uint32_t SD_OPTION;
  volatile uint32_t RESERVED_54;
  volatile uint32_t SD_ERR_STS1;
  volatile uint32_t SD_ERR_STS2;
  volatile uint32_t SD_BUF0;
  volatile uint32_t RESERVED_64;
  volatile uint32_t SDIO_MODE;
  volatile uint32_t SDIO_INFO1;
  volatile uint32_t SDIO_INFO1_MASK;
  volatile uint32_t RESERVED_74[79];
  volatile uint32_t SD_DMAEN;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t SOFT_RST;
  volatile uint32_t RESERVED_1C4[2];
  volatile uint32_t SDIF_MODE;
  volatile uint32_t RESERVED_1D0[4];
  volatile uint32_t EXT_SWAP;
} zl_sdhi0_t;

#define ZL_SDHI0 ((zl_sdhi0_t *)0x40092000u)
typedef struct {
  volatile uint32_t SSICR;
  volatile uint32_t SSISR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t SSIFCR;
  volatile uint32_t SSIFSR;
  volatile uint32_t SSIFTDR;
  volatile uint32_t SSIFRDR;
  volatile uint32_t SSIOFR;
  volatile uint32_t SSISCR;
} zl_ssie0_t;

#define ZL_SSIE0 ((zl_ssie0_t *)0x4009D000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iic0_t;

/* IIC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ICCR1@0x0(8 位)、ICCR2@0x1(8 位)、ICMR1@0x2(8 位)、ICMR2@0x3(8 位)、ICMR3@0x4(8 位)、ICFER@0x5(8 位)、ICSER@0x6(8 位)、ICIER@0x7(8 位)、ICSR1@0x8(8 位)、ICSR2@0x9(8 位)、SARL0@0xA(8 位)、SARU0@0xB(8 位)、SARL1@0xC(8 位)、SARU1@0xD(8 位)、SARL2@0xE(8 位)、SARU2@0xF(8 位)、ICBRL@0x10(8 位)、ICBRH@0x11(8 位)、ICDRT@0x12(8 位)、ICDRR@0x13(8 位)
 */
#define ZL_IIC0 ((zl_iic0_t *)0x4009F000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iic0wu_t;

/* IIC0WU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ICWUR@0x2(8 位)、ICWUR2@0x3(8 位)
 */
#define ZL_IIC0WU ((zl_iic0wu_t *)0x4009F014u)
#define ZL_IIC1 ((zl_iic0_t *)0x4009F100u)
typedef struct {
  volatile uint32_t DCR;
  volatile uint32_t DAR;
  volatile uint32_t DCSR;
  volatile uint32_t DSR0;
  volatile uint32_t DSR1;
  volatile uint32_t MDTR;
  volatile uint32_t ACTR;
  volatile uint32_t ACAR0;
  volatile uint32_t ACAR1;
  volatile uint32_t RESERVED_24[4];
  volatile uint32_t DRCSTR;
  volatile uint32_t DWCSTR;
  volatile uint32_t DCSTR;
  volatile uint32_t CDSR;
  volatile uint32_t MDLR;
  volatile uint32_t MRWCR0;
  volatile uint32_t MRWCR1;
  volatile uint32_t MRWCSR;
  volatile uint32_t ESR;
  volatile uint32_t CWNDR;
  volatile uint32_t CWDR;
  volatile uint32_t CRR;
  volatile uint32_t ACSR;
  volatile uint32_t RESERVED_68[5];
  volatile uint32_t DCSMXR;
  volatile uint32_t DWSCTSR;
} zl_ospi_t;

#define ZL_OSPI ((zl_ospi_t *)0x400A6000u)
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
   MB0_DL@0x204(16 位)、MB0_D0@0x206(8 位)、MB0_D1@0x207(8 位)、MB0_D2@0x208(8 位)、MB0_D3@0x209(8 位)、MB0_D4@0x20A(8 位)、MB0_D5@0x20B(8 位)、MB0_D6@0x20C(8 位)、MB0_D7@0x20D(8 位)、MB0_TS@0x20E(16 位)、MB1_DL@0x214(16 位)、MB1_D0@0x216(8 位)、MB1_D1@0x217(8 位)、MB1_D2@0x218(8 位)、MB1_D3@0x219(8 位)、MB1_D4@0x21A(8 位)、MB1_D5@0x21B(8 位)、MB1_D6@0x21C(8 位)、MB1_D7@0x21D(8 位)、MB1_TS@0x21E(16 位)、MB2_DL@0x224(16 位)、MB2_D0@0x226(8 位)、MB2_D1@0x227(8 位)、MB2_D2@0x228(8 位)、MB2_D3@0x229(8 位)、MB2_D4@0x22A(8 位)、MB2_D5@0x22B(8 位)、MB2_D6@0x22C(8 位)、MB2_D7@0x22D(8 位)、MB2_TS@0x22E(16 位)、MB3_DL@0x234(16 位)、MB3_D0@0x236(8 位)、MB3_D1@0x237(8 位)、MB3_D2@0x238(8 位)、MB3_D3@0x239(8 位)、MB3_D4@0x23A(8 位)、MB3_D5@0x23B(8 位)、MB3_D6@0x23C(8 位)、MB3_D7@0x23D(8 位)、MB3_TS@0x23E(16 位)、MB4_DL@0x244(16 位)、MB4_D0@0x246(8 位)、MB4_D1@0x247(8 位)、MB4_D2@0x248(8 位)、MB4_D3@0x249(8 位)、MB4_D4@0x24A(8 位)、MB4_D5@0x24B(8 位)、MB4_D6@0x24C(8 位)、MB4_D7@0x24D(8 位)、MB4_TS@0x24E(16 位)、MB5_DL@0x254(16 位)、MB5_D0@0x256(8 位)、MB5_D1@0x257(8 位)、MB5_D2@0x258(8 位)、MB5_D3@0x259(8 位)、MB5_D4@0x25A(8 位)、MB5_D5@0x25B(8 位)、MB5_D6@0x25C(8 位)、MB5_D7@0x25D(8 位)、MB5_TS@0x25E(16 位)、MB6_DL@0x264(16 位)、MB6_D0@0x266(8 位)、MB6_D1@0x267(8 位)、MB6_D2@0x268(8 位)、MB6_D3@0x269(8 位)、MB6_D4@0x26A(8 位)、MB6_D5@0x26B(8 位)、MB6_D6@0x26C(8 位)、MB6_D7@0x26D(8 位)、MB6_TS@0x26E(16 位)、MB7_DL@0x274(16 位)、MB7_D0@0x276(8 位)、MB7_D1@0x277(8 位)、MB7_D2@0x278(8 位)、MB7_D3@0x279(8 位)、MB7_D4@0x27A(8 位)、MB7_D5@0x27B(8 位)、MB7_D6@0x27C(8 位)、MB7_D7@0x27D(8 位)、MB7_TS@0x27E(16 位)、MB8_DL@0x284(16 位)、MB8_D0@0x286(8 位)、MB8_D1@0x287(8 位)、MB8_D2@0x288(8 位)、MB8_D3@0x289(8 位)、MB8_D4@0x28A(8 位)、MB8_D5@0x28B(8 位)、MB8_D6@0x28C(8 位)、MB8_D7@0x28D(8 位)、MB8_TS@0x28E(16 位)、MB9_DL@0x294(16 位)、MB9_D0@0x296(8 位)、MB9_D1@0x297(8 位)、MB9_D2@0x298(8 位)、MB9_D3@0x299(8 位)、MB9_D4@0x29A(8 位)、MB9_D5@0x29B(8 位)、MB9_D6@0x29C(8 位)、MB9_D7@0x29D(8 位)、MB9_TS@0x29E(16 位)、MB10_DL@0x2A4(16 位)、MB10_D0@0x2A6(8 位)、MB10_D1@0x2A7(8 位)、MB10_D2@0x2A8(8 位)、MB10_D3@0x2A9(8 位)、MB10_D4@0x2AA(8 位)、MB10_D5@0x2AB(8 位)、MB10_D6@0x2AC(8 位)、MB10_D7@0x2AD(8 位)、MB10_TS@0x2AE(16 位)、MB11_DL@0x2B4(16 位)、MB11_D0@0x2B6(8 位)、MB11_D1@0x2B7(8 位)、MB11_D2@0x2B8(8 位)、MB11_D3@0x2B9(8 位)、MB11_D4@0x2BA(8 位)、MB11_D5@0x2BB(8 位)、MB11_D6@0x2BC(8 位)、MB11_D7@0x2BD(8 位)、MB11_TS@0x2BE(16 位)、MB12_DL@0x2C4(16 位)、MB12_D0@0x2C6(8 位)、MB12_D1@0x2C7(8 位)、MB12_D2@0x2C8(8 位)、MB12_D3@0x2C9(8 位)、MB12_D4@0x2CA(8 位)、MB12_D5@0x2CB(8 位)、MB12_D6@0x2CC(8 位)、MB12_D7@0x2CD(8 位)、MB12_TS@0x2CE(16 位)、MB13_DL@0x2D4(16 位)、MB13_D0@0x2D6(8 位)、MB13_D1@0x2D7(8 位)、MB13_D2@0x2D8(8 位)、MB13_D3@0x2D9(8 位)、MB13_D4@0x2DA(8 位)、MB13_D5@0x2DB(8 位)、MB13_D6@0x2DC(8 位)、MB13_D7@0x2DD(8 位)、MB13_TS@0x2DE(16 位)、MB14_DL@0x2E4(16 位)、MB14_D0@0x2E6(8 位)、MB14_D1@0x2E7(8 位)、MB14_D2@0x2E8(8 位)、MB14_D3@0x2E9(8 位)、MB14_D4@0x2EA(8 位)、MB14_D5@0x2EB(8 位)、MB14_D6@0x2EC(8 位)、MB14_D7@0x2ED(8 位)、MB14_TS@0x2EE(16 位)、MB15_DL@0x2F4(16 位)、MB15_D0@0x2F6(8 位)、MB15_D1@0x2F7(8 位)、MB15_D2@0x2F8(8 位)、MB15_D3@0x2F9(8 位)、MB15_D4@0x2FA(8 位)、MB15_D5@0x2FB(8 位)、MB15_D6@0x2FC(8 位)、MB15_D7@0x2FD(8 位)、MB15_TS@0x2FE(16 位)、MB16_DL@0x304(16 位)、MB16_D0@0x306(8 位)、MB16_D1@0x307(8 位)、MB16_D2@0x308(8 位)、MB16_D3@0x309(8 位)、MB16_D4@0x30A(8 位)、MB16_D5@0x30B(8 位)、MB16_D6@0x30C(8 位)、MB16_D7@0x30D(8 位)、MB16_TS@0x30E(16 位)、MB17_DL@0x314(16 位)、MB17_D0@0x316(8 位)、MB17_D1@0x317(8 位)、MB17_D2@0x318(8 位)、MB17_D3@0x319(8 位)、MB17_D4@0x31A(8 位)、MB17_D5@0x31B(8 位)、MB17_D6@0x31C(8 位)、MB17_D7@0x31D(8 位)、MB17_TS@0x31E(16 位)、MB18_DL@0x324(16 位)、MB18_D0@0x326(8 位)、MB18_D1@0x327(8 位)、MB18_D2@0x328(8 位)、MB18_D3@0x329(8 位)、MB18_D4@0x32A(8 位)、MB18_D5@0x32B(8 位)、MB18_D6@0x32C(8 位)、MB18_D7@0x32D(8 位)、MB18_TS@0x32E(16 位)、MB19_DL@0x334(16 位)、MB19_D0@0x336(8 位)、MB19_D1@0x337(8 位)、MB19_D2@0x338(8 位)、MB19_D3@0x339(8 位)、MB19_D4@0x33A(8 位)、MB19_D5@0x33B(8 位)、MB19_D6@0x33C(8 位)、MB19_D7@0x33D(8 位)、MB19_TS@0x33E(16 位)、MB20_DL@0x344(16 位)、MB20_D0@0x346(8 位)、MB20_D1@0x347(8 位)、MB20_D2@0x348(8 位)、MB20_D3@0x349(8 位)、MB20_D4@0x34A(8 位)、MB20_D5@0x34B(8 位)、MB20_D6@0x34C(8 位)、MB20_D7@0x34D(8 位)、MB20_TS@0x34E(16 位)、MB21_DL@0x354(16 位)、MB21_D0@0x356(8 位)、MB21_D1@0x357(8 位)、MB21_D2@0x358(8 位)、MB21_D3@0x359(8 位)、MB21_D4@0x35A(8 位)、MB21_D5@0x35B(8 位)、MB21_D6@0x35C(8 位)、MB21_D7@0x35D(8 位)、MB21_TS@0x35E(16 位)、MB22_DL@0x364(16 位)、MB22_D0@0x366(8 位)、MB22_D1@0x367(8 位)、MB22_D2@0x368(8 位)、MB22_D3@0x369(8 位)、MB22_D4@0x36A(8 位)、MB22_D5@0x36B(8 位)、MB22_D6@0x36C(8 位)、MB22_D7@0x36D(8 位)、MB22_TS@0x36E(16 位)、MB23_DL@0x374(16 位)、MB23_D0@0x376(8 位)、MB23_D1@0x377(8 位)、MB23_D2@0x378(8 位)、MB23_D3@0x379(8 位)、MB23_D4@0x37A(8 位)、MB23_D5@0x37B(8 位)、MB23_D6@0x37C(8 位)、MB23_D7@0x37D(8 位)、MB23_TS@0x37E(16 位)、MB24_DL@0x384(16 位)、MB24_D0@0x386(8 位)、MB24_D1@0x387(8 位)、MB24_D2@0x388(8 位)、MB24_D3@0x389(8 位)、MB24_D4@0x38A(8 位)、MB24_D5@0x38B(8 位)、MB24_D6@0x38C(8 位)、MB24_D7@0x38D(8 位)、MB24_TS@0x38E(16 位)、MB25_DL@0x394(16 位)、MB25_D0@0x396(8 位)、MB25_D1@0x397(8 位)、MB25_D2@0x398(8 位)、MB25_D3@0x399(8 位)、MB25_D4@0x39A(8 位)、MB25_D5@0x39B(8 位)、MB25_D6@0x39C(8 位)、MB25_D7@0x39D(8 位)、MB25_TS@0x39E(16 位)、MB26_DL@0x3A4(16 位)、MB26_D0@0x3A6(8 位)、MB26_D1@0x3A7(8 位)、MB26_D2@0x3A8(8 位)、MB26_D3@0x3A9(8 位)、MB26_D4@0x3AA(8 位)、MB26_D5@0x3AB(8 位)、MB26_D6@0x3AC(8 位)、MB26_D7@0x3AD(8 位)、MB26_TS@0x3AE(16 位)、MB27_DL@0x3B4(16 位)、MB27_D0@0x3B6(8 位)、MB27_D1@0x3B7(8 位)、MB27_D2@0x3B8(8 位)、MB27_D3@0x3B9(8 位)、MB27_D4@0x3BA(8 位)、MB27_D5@0x3BB(8 位)、MB27_D6@0x3BC(8 位)、MB27_D7@0x3BD(8 位)、MB27_TS@0x3BE(16 位)、MB28_DL@0x3C4(16 位)、MB28_D0@0x3C6(8 位)、MB28_D1@0x3C7(8 位)、MB28_D2@0x3C8(8 位)、MB28_D3@0x3C9(8 位)、MB28_D4@0x3CA(8 位)、MB28_D5@0x3CB(8 位)、MB28_D6@0x3CC(8 位)、MB28_D7@0x3CD(8 位)、MB28_TS@0x3CE(16 位)、MB29_DL@0x3D4(16 位)、MB29_D0@0x3D6(8 位)、MB29_D1@0x3D7(8 位)、MB29_D2@0x3D8(8 位)、MB29_D3@0x3D9(8 位)、MB29_D4@0x3DA(8 位)、MB29_D5@0x3DB(8 位)、MB29_D6@0x3DC(8 位)、MB29_D7@0x3DD(8 位)、MB29_TS@0x3DE(16 位)、MB30_DL@0x3E4(16 位)、MB30_D0@0x3E6(8 位)、MB30_D1@0x3E7(8 位)、MB30_D2@0x3E8(8 位)、MB30_D3@0x3E9(8 位)、MB30_D4@0x3EA(8 位)、MB30_D5@0x3EB(8 位)、MB30_D6@0x3EC(8 位)、MB30_D7@0x3ED(8 位)、MB30_TS@0x3EE(16 位)、MB31_DL@0x3F4(16 位)、MB31_D0@0x3F6(8 位)、MB31_D1@0x3F7(8 位)、MB31_D2@0x3F8(8 位)、MB31_D3@0x3F9(8 位)、MB31_D4@0x3FA(8 位)、MB31_D5@0x3FB(8 位)、MB31_D6@0x3FC(8 位)、MB31_D7@0x3FD(8 位)、MB31_TS@0x3FE(16 位)、MCTL_RX_0_@0x820(8 位)、MCTL_TX_0_@0x820(8 位)、MCTL_RX_1_@0x821(8 位)、MCTL_TX_1_@0x821(8 位)、MCTL_RX_2_@0x822(8 位)、MCTL_TX_2_@0x822(8 位)、MCTL_RX_3_@0x823(8 位)、MCTL_TX_3_@0x823(8 位)、MCTL_RX_4_@0x824(8 位)、MCTL_TX_4_@0x824(8 位)、MCTL_RX_5_@0x825(8 位)、MCTL_TX_5_@0x825(8 位)、MCTL_RX_6_@0x826(8 位)、MCTL_TX_6_@0x826(8 位)、MCTL_RX_7_@0x827(8 位)、MCTL_TX_7_@0x827(8 位)、MCTL_RX_8_@0x828(8 位)、MCTL_TX_8_@0x828(8 位)、MCTL_RX_9_@0x829(8 位)、MCTL_TX_9_@0x829(8 位)、MCTL_RX_10_@0x82A(8 位)、MCTL_TX_10_@0x82A(8 位)、MCTL_RX_11_@0x82B(8 位)、MCTL_TX_11_@0x82B(8 位)、MCTL_RX_12_@0x82C(8 位)、MCTL_TX_12_@0x82C(8 位)、MCTL_RX_13_@0x82D(8 位)、MCTL_TX_13_@0x82D(8 位)、MCTL_RX_14_@0x82E(8 位)、MCTL_TX_14_@0x82E(8 位)、MCTL_RX_15_@0x82F(8 位)、MCTL_TX_15_@0x82F(8 位)、MCTL_RX_16_@0x830(8 位)、MCTL_TX_16_@0x830(8 位)、MCTL_RX_17_@0x831(8 位)、MCTL_TX_17_@0x831(8 位)、MCTL_RX_18_@0x832(8 位)、MCTL_TX_18_@0x832(8 位)、MCTL_RX_19_@0x833(8 位)、MCTL_TX_19_@0x833(8 位)、MCTL_RX_20_@0x834(8 位)、MCTL_TX_20_@0x834(8 位)、MCTL_RX_21_@0x835(8 位)、MCTL_TX_21_@0x835(8 位)、MCTL_RX_22_@0x836(8 位)、MCTL_TX_22_@0x836(8 位)、MCTL_RX_23_@0x837(8 位)、MCTL_TX_23_@0x837(8 位)、MCTL_RX_24_@0x838(8 位)、MCTL_TX_24_@0x838(8 位)、MCTL_RX_25_@0x839(8 位)、MCTL_TX_25_@0x839(8 位)、MCTL_RX_26_@0x83A(8 位)、MCTL_TX_26_@0x83A(8 位)、MCTL_RX_27_@0x83B(8 位)、MCTL_TX_27_@0x83B(8 位)、MCTL_RX_28_@0x83C(8 位)、MCTL_TX_28_@0x83C(8 位)、MCTL_RX_29_@0x83D(8 位)、MCTL_TX_29_@0x83D(8 位)、MCTL_RX_30_@0x83E(8 位)、MCTL_TX_30_@0x83E(8 位)、MCTL_RX_31_@0x83F(8 位)、MCTL_TX_31_@0x83F(8 位)、CTLR@0x840(16 位)、STR@0x842(16 位)、RFCR@0x848(8 位)、RFPCR@0x849(8 位)、TFCR@0x84A(8 位)、TFPCR@0x84B(8 位)、EIER@0x84C(8 位)、EIFR@0x84D(8 位)、RECR@0x84E(8 位)、TECR@0x84F(8 位)、ECSR@0x850(8 位)、CSSR@0x851(8 位)、MSSR@0x852(8 位)、MSMR@0x853(8 位)、TSR@0x854(16 位)、AFSR@0x856(16 位)、TCR@0x858(8 位)
 */
#define ZL_CAN0 ((zl_can0_t *)0x400A8000u)
#define ZL_CAN1 ((zl_can0_t *)0x400A9000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ctsu_t;

/* CTSU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTSUCR0@0x0(8 位)、CTSUCR1@0x1(8 位)、CTSUSDPRS@0x2(8 位)、CTSUSST@0x3(8 位)、CTSUMCH0@0x4(8 位)、CTSUMCH1@0x5(8 位)、CTSUCHAC0@0x6(8 位)、CTSUCHAC1@0x7(8 位)、CTSUCHAC2@0x8(8 位)、CTSUCHTRC0@0xB(8 位)、CTSUCHTRC1@0xC(8 位)、CTSUCHTRC2@0xD(8 位)、CTSUDCLKC@0x10(8 位)、CTSUST@0x11(8 位)、CTSUSSC@0x12(16 位)、CTSUSO0@0x14(16 位)、CTSUSO1@0x16(16 位)、CTSUSC@0x18(16 位)、CTSURC@0x1A(16 位)、CTSUERRS@0x1C(16 位)、CTSUTRMR@0x20(8 位)
 */
#define ZL_CTSU ((zl_ctsu_t *)0x400D0000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t PSARB;
  volatile uint32_t PSARC;
  volatile uint32_t PSARD;
  volatile uint32_t PSARE;
  volatile uint32_t MSSAR;
  volatile uint32_t CFSAMONA;
  volatile uint32_t CFSAMONB;
  volatile uint32_t DFSAMON;
  volatile uint32_t SSAMONA;
  volatile uint32_t SSAMONB;
  volatile uint32_t DLMMON;
} zl_pscu_t;

#define ZL_PSCU ((zl_pscu_t *)0x400E0000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_agt0_t;

/* AGT0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   AGT@0x0(16 位)、AGTCMA@0x2(16 位)、AGTCMB@0x4(16 位)、AGTCR@0x8(8 位)、AGTMR1@0x9(8 位)、AGTMR2@0xA(8 位)、AGTIOC@0xC(8 位)、AGTISR@0xD(8 位)、AGTCMSR@0xE(8 位)、AGTIOSEL@0xF(8 位)
 */
#define ZL_AGT0 ((zl_agt0_t *)0x400E8000u)
#define ZL_AGT1 ((zl_agt0_t *)0x400E8100u)
#define ZL_AGT2 ((zl_agt0_t *)0x400E8200u)
#define ZL_AGT3 ((zl_agt0_t *)0x400E8300u)
#define ZL_AGT4 ((zl_agt0_t *)0x400E8400u)
#define ZL_AGT5 ((zl_agt0_t *)0x400E8500u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_tsn_t;

/* TSN：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TSCR@0x0(8 位)
 */
#define ZL_TSN ((zl_tsn_t *)0x400F3000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CRCDIR;
  volatile uint32_t CRCDOR;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CRCCR0@0x0(8 位)、CRCDIR_BY@0x4(8 位)、CRCDOR_HA@0x8(16 位)、CRCDOR_BY@0x8(8 位)
 */
#define ZL_CRC ((zl_crc_t *)0x40108000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_doc_t;

/* DOC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DOCR@0x0(8 位)、DODIR@0x2(16 位)、DODSR@0x4(16 位)
 */
#define ZL_DOC ((zl_doc_t *)0x40109000u)
typedef struct {
  volatile uint32_t EDMR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t EDTRR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t EDRRR;
  volatile uint32_t RESERVED_14;
  volatile uint32_t TDLAR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t RDLAR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t EESR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t EESIPR;
  volatile uint32_t RESERVED_34;
  volatile uint32_t TRSCER;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t RMFCR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t TFTR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t FDR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t RMCR;
  volatile uint32_t RESERVED_5C[2];
  volatile uint32_t TFUCR;
  volatile uint32_t RFOCR;
  volatile uint32_t IOSR;
  volatile uint32_t FCFTR;
  volatile uint32_t RESERVED_74;
  volatile uint32_t RPADIR;
  volatile uint32_t TRIMD;
  volatile uint32_t RESERVED_80[18];
  volatile uint32_t RBWAR;
  volatile uint32_t RDFAR;
  volatile uint32_t RESERVED_D0;
  volatile uint32_t TBRAR;
  volatile uint32_t TDFAR;
} zl_edmac0_t;

#define ZL_EDMAC0 ((zl_edmac0_t *)0x40114000u)
typedef struct {
  volatile uint32_t ECMR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t RFLR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t ECSR;
  volatile uint32_t RESERVED_14;
  volatile uint32_t ECSIPR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t PIR;
  volatile uint32_t RESERVED_24;
  volatile uint32_t PSR;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t RDMLR;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t IPGR;
  volatile uint32_t APR;
  volatile uint32_t MPR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t RFCF;
  volatile uint32_t TPAUSER;
  volatile uint32_t TPAUSECR;
  volatile uint32_t BCFRR;
  volatile uint32_t RESERVED_70[20];
  volatile uint32_t MAHR;
  volatile uint32_t RESERVED_C4;
  volatile uint32_t MALR;
  volatile uint32_t RESERVED_CC;
  volatile uint32_t TROCR;
  volatile uint32_t CDCR;
  volatile uint32_t LCCR;
  volatile uint32_t CNDCR;
  volatile uint32_t RESERVED_E0;
  volatile uint32_t CEFCR;
  volatile uint32_t FRECR;
  volatile uint32_t TSFRCR;
  volatile uint32_t TLFRCR;
  volatile uint32_t RFCR;
  volatile uint32_t MAFCR;
} zl_etherc0_t;

#define ZL_ETHERC0 ((zl_etherc0_t *)0x40114100u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sci0_t;

/* SCI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_FIFO@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、FTDRHL@0xE(16 位)、TDRHL@0xE(16 位)、FTDRH@0xE(8 位)、FTDRL@0xF(8 位)、FRDRHL@0x10(16 位)、RDRHL@0x10(16 位)、FRDRH@0x10(8 位)、FRDRL@0x11(8 位)、MDDR@0x12(8 位)、DCCR@0x13(8 位)、FCR@0x14(16 位)、FDR@0x16(16 位)、LSR@0x18(16 位)、CDR@0x1A(16 位)、SPTR@0x1C(8 位)、ACTR@0x1D(8 位)
 */
#define ZL_SCI0 ((zl_sci0_t *)0x40118000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sci1_t;

/* SCI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、TDRHL@0xE(16 位)、RDRHL@0x10(16 位)、MDDR@0x12(8 位)、ESMER@0x20(8 位)、CR0@0x21(8 位)、CR1@0x22(8 位)、CR2@0x23(8 位)、CR3@0x24(8 位)、PCR@0x25(8 位)、ICR@0x26(8 位)、STR@0x27(8 位)、STCR@0x28(8 位)、CF0DR@0x29(8 位)、CF0CR@0x2A(8 位)、CF0RR@0x2B(8 位)、PCF1DR@0x2C(8 位)、SCF1DR@0x2D(8 位)、CF1CR@0x2E(8 位)、CF1RR@0x2F(8 位)、TCR@0x30(8 位)、TMR@0x31(8 位)、TPRE@0x32(8 位)、TCNT@0x33(8 位)
 */
#define ZL_SCI1 ((zl_sci1_t *)0x40118100u)
#define ZL_SCI2 ((zl_sci1_t *)0x40118200u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sci3_t;

/* SCI3：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_FIFO@0x4(8 位)、SSR_MANC@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、FTDRHL@0xE(16 位)、TDRHL@0xE(16 位)、TDRHL_MAN@0xE(16 位)、FTDRH@0xE(8 位)、FTDRL@0xF(8 位)、FRDRHL@0x10(16 位)、RDRHL@0x10(16 位)、RDRHL_MAN@0x10(16 位)、FRDRH@0x10(8 位)、FRDRL@0x11(8 位)、MDDR@0x12(8 位)、DCCR@0x13(8 位)、FCR@0x14(16 位)、FDR@0x16(16 位)、LSR@0x18(16 位)、CDR@0x1A(16 位)、SPTR@0x1C(8 位)、ACTR@0x1D(8 位)、MMR@0x20(8 位)、TMPR@0x22(8 位)、RMPR@0x23(8 位)、MESR@0x24(8 位)、MECR@0x25(8 位)
 */
#define ZL_SCI3 ((zl_sci3_t *)0x40118300u)
#define ZL_SCI4 ((zl_sci3_t *)0x40118400u)
#define ZL_SCI5 ((zl_sci0_t *)0x40118500u)
#define ZL_SCI6 ((zl_sci0_t *)0x40118600u)
#define ZL_SCI7 ((zl_sci0_t *)0x40118700u)
#define ZL_SCI8 ((zl_sci0_t *)0x40118800u)
#define ZL_SCI9 ((zl_sci0_t *)0x40118900u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SPDR;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPCR@0x0(8 位)、SSLP@0x1(8 位)、SPPCR@0x2(8 位)、SPSR@0x3(8 位)、SPDR_HA@0x4(16 位)、SPDR_BY@0x4(8 位)、SPSCR@0x8(8 位)、SPSSR@0x9(8 位)、SPBR@0xA(8 位)、SPDCR@0xB(8 位)、SPCKD@0xC(8 位)、SSLND@0xD(8 位)、SPND@0xE(8 位)、SPCR2@0xF(8 位)、SPCMD0@0x10(16 位)、SPCMD1@0x12(16 位)、SPCMD2@0x14(16 位)、SPCMD3@0x16(16 位)、SPCMD4@0x18(16 位)、SPCMD5@0x1A(16 位)、SPCMD6@0x1C(16 位)、SPCMD7@0x1E(16 位)、SPDCR2@0x20(8 位)、SPCR3@0x21(8 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x4011A000u)
#define ZL_SPI1 ((zl_spi0_t *)0x4011A100u)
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
  volatile uint32_t RESERVED_90[10];
  volatile uint32_t GTICLF;
  volatile uint32_t GTPC;
  volatile uint32_t RESERVED_C0[4];
  volatile uint32_t GTSECSR;
  volatile uint32_t GTSECR;
} zl_gpt320_t;

#define ZL_GPT320 ((zl_gpt320_t *)0x40169000u)
#define ZL_GPT321 ((zl_gpt320_t *)0x40169100u)
#define ZL_GPT322 ((zl_gpt320_t *)0x40169200u)
#define ZL_GPT323 ((zl_gpt320_t *)0x40169300u)
#define ZL_GPT164 ((zl_gpt320_t *)0x40169400u)
#define ZL_GPT165 ((zl_gpt320_t *)0x40169500u)
#define ZL_GPT166 ((zl_gpt320_t *)0x40169600u)
#define ZL_GPT167 ((zl_gpt320_t *)0x40169700u)
#define ZL_GPT168 ((zl_gpt320_t *)0x40169800u)
#define ZL_GPT169 ((zl_gpt320_t *)0x40169900u)
typedef struct {
  volatile uint32_t OPSCR;
} zl_gpt_ops_t;

#define ZL_GPT_OPS ((zl_gpt_ops_t *)0x40169A00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_adc120_t;

/* ADC120：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ADCSR@0x0(16 位)、ADANSA0@0x4(16 位)、ADANSA1@0x6(16 位)、ADADS0@0x8(16 位)、ADADS1@0xA(16 位)、ADADC@0xC(8 位)、ADCER@0xE(16 位)、ADSTRGR@0x10(16 位)、ADEXICR@0x12(16 位)、ADANSB0@0x14(16 位)、ADANSB1@0x16(16 位)、ADDBLDR@0x18(16 位)、ADTSDR@0x1A(16 位)、ADOCDR@0x1C(16 位)、ADRD@0x1E(16 位)、ADDR0@0x20(16 位)、ADDR1@0x22(16 位)、ADDR2@0x24(16 位)、ADDR3@0x26(16 位)、ADDR4@0x28(16 位)、ADDR5@0x2A(16 位)、ADDR6@0x2C(16 位)、ADDR7@0x2E(16 位)、ADDR8@0x30(16 位)、ADDR9@0x32(16 位)、ADDR12@0x38(16 位)、ADDR13@0x3A(16 位)、ADDISCR@0x7A(8 位)、ADGSPCR@0x80(16 位)、ADDBLDRA@0x84(16 位)、ADDBLDRB@0x86(16 位)、ADWINMON@0x8C(8 位)、ADCMPCR@0x90(16 位)、ADCMPANSER@0x92(8 位)、ADCMPLER@0x93(8 位)、ADCMPANSR0@0x94(16 位)、ADCMPANSR1@0x96(16 位)、ADCMPLR0@0x98(16 位)、ADCMPLR1@0x9A(16 位)、ADCMPDR0@0x9C(16 位)、ADCMPDR1@0x9E(16 位)、ADCMPSR0@0xA0(16 位)、ADCMPSR1@0xA2(16 位)、ADCMPSER@0xA4(8 位)、ADCMPBNSR@0xA6(8 位)、ADWINLLB@0xA8(16 位)、ADWINULB@0xAA(16 位)、ADCMPBSR@0xAC(8 位)、ADBUF0@0xB0(16 位)、ADBUF1@0xB2(16 位)、ADBUF2@0xB4(16 位)、ADBUF3@0xB6(16 位)、ADBUF4@0xB8(16 位)、ADBUF5@0xBA(16 位)、ADBUF6@0xBC(16 位)、ADBUF7@0xBE(16 位)、ADBUF8@0xC0(16 位)、ADBUF9@0xC2(16 位)、ADBUF10@0xC4(16 位)、ADBUF11@0xC6(16 位)、ADBUF12@0xC8(16 位)、ADBUF13@0xCA(16 位)、ADBUF14@0xCC(16 位)、ADBUF15@0xCE(16 位)、ADBUFEN@0xD0(8 位)、ADBUFPTR@0xD2(8 位)、ADSSTRL@0xDD(8 位)、ADSSTRT@0xDE(8 位)、ADSSTRO@0xDF(8 位)、ADSSTR0@0xE0(8 位)、ADSSTR1@0xE1(8 位)、ADSSTR2@0xE2(8 位)、ADSSTR3@0xE3(8 位)、ADSSTR4@0xE4(8 位)、ADSSTR5@0xE5(8 位)、ADSSTR6@0xE6(8 位)、ADSSTR7@0xE7(8 位)、ADSSTR8@0xE8(8 位)、ADSSTR9@0xE9(8 位)、ADSSTR12@0xEC(8 位)、ADSSTR13@0xED(8 位)
 */
#define ZL_ADC120 ((zl_adc120_t *)0x40170000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_adc121_t;

/* ADC121：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ADCSR@0x0(16 位)、ADANSA1@0x6(16 位)、ADADS0@0x8(16 位)、ADADS1@0xA(16 位)、ADADC@0xC(8 位)、ADCER@0xE(16 位)、ADSTRGR@0x10(16 位)、ADEXICR@0x12(16 位)、ADANSB0@0x14(16 位)、ADANSB1@0x16(16 位)、ADDBLDR@0x18(16 位)、ADTSDR@0x1A(16 位)、ADOCDR@0x1C(16 位)、ADRD@0x1E(16 位)、ADDR0@0x20(16 位)、ADDR1@0x22(16 位)、ADDR2@0x24(16 位)、ADDR16@0x40(16 位)、ADDR17@0x42(16 位)、ADDR18@0x44(16 位)、ADDR19@0x46(16 位)、ADDR20@0x48(16 位)、ADDR21@0x4A(16 位)、ADDR22@0x4C(16 位)、ADDISCR@0x7A(8 位)、ADGSPCR@0x80(16 位)、ADDBLDRA@0x84(16 位)、ADDBLDRB@0x86(16 位)、ADWINMON@0x8C(8 位)、ADCMPCR@0x90(16 位)、ADCMPANSER@0x92(8 位)、ADCMPLER@0x93(8 位)、ADCMPANSR0@0x94(16 位)、ADCMPANSR1@0x96(16 位)、ADCMPLR0@0x98(16 位)、ADCMPLR1@0x9A(16 位)、ADCMPDR0@0x9C(16 位)、ADCMPDR1@0x9E(16 位)、ADCMPSR0@0xA0(16 位)、ADCMPSR1@0xA2(16 位)、ADCMPSER@0xA4(8 位)、ADCMPBNSR@0xA6(8 位)、ADWINLLB@0xA8(16 位)、ADWINULB@0xAA(16 位)、ADCMPBSR@0xAC(8 位)、ADBUF0@0xB0(16 位)、ADBUF1@0xB2(16 位)、ADBUF2@0xB4(16 位)、ADBUF3@0xB6(16 位)、ADBUF4@0xB8(16 位)、ADBUF5@0xBA(16 位)、ADBUF6@0xBC(16 位)、ADBUF7@0xBE(16 位)、ADBUF8@0xC0(16 位)、ADBUF9@0xC2(16 位)、ADBUF10@0xC4(16 位)、ADBUF11@0xC6(16 位)、ADBUF12@0xC8(16 位)、ADBUF13@0xCA(16 位)、ADBUF14@0xCC(16 位)、ADBUF15@0xCE(16 位)、ADBUFEN@0xD0(8 位)、ADBUFPTR@0xD2(8 位)、ADSSTR0@0xE0(8 位)、ADSSTR1@0xE1(8 位)、ADSSTR2@0xE2(8 位)
 */
#define ZL_ADC121 ((zl_adc121_t *)0x40170200u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac12_t;

/* DAC12：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DADR0@0x0(16 位)、DADR1@0x2(16 位)、DACR@0x4(8 位)、DADPR@0x5(8 位)、DAADSCR@0x6(8 位)、DAAMPCR@0x8(8 位)、DAASWCR@0x1C(8 位)、DAADUSR@0x10C0(8 位)
 */
#define ZL_DAC12 ((zl_dac12_t *)0x40171000u)
typedef struct {
  volatile uint32_t RESERVED_0[95];
  volatile uint32_t TSCDR;
} zl_tsd_t;

#define ZL_TSD ((zl_tsd_t *)0x407FB000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_flad_t;

/* FLAD：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FCKMHZ@0x40(8 位)
 */
#define ZL_FLAD ((zl_flad_t *)0x407FC000u)
typedef struct {
  volatile uint32_t RESERVED_0[12];
  volatile uint32_t FSADDR;
  volatile uint32_t FEADDR;
  volatile uint32_t RESERVED_38[18];
  volatile uint32_t FSTATR;
  volatile uint32_t RESERVED_84[21];
  volatile uint32_t FPSADDR;
  volatile uint32_t FSUASMON;
} zl_faci_t;

/* FACI：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FASTAT@0x10(8 位)、FAEINT@0x14(8 位)、FRDYIE@0x18(8 位)、FMEPROT@0x44(16 位)、FBPROT0@0x78(16 位)、FBPROT1@0x7C(16 位)、FENTRYR@0x84(16 位)、FSUINITR@0x8C(16 位)、FCMDR@0xA0(16 位)、FBCCNT@0xD0(8 位)、FBCSTAT@0xD4(8 位)、FCPSR@0xE0(16 位)、FPCKAR@0xE4(16 位)、FSUACR@0xE8(16 位)
 */
#define ZL_FACI ((zl_faci_t *)0x407FE000u)
typedef struct {
  volatile uint32_t SFMSMD;
  volatile uint32_t SFMSSC;
  volatile uint32_t SFMSKC;
  volatile uint32_t SFMSST;
  volatile uint32_t SFMCOM;
  volatile uint32_t SFMCMD;
  volatile uint32_t SFMCST;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t SFMSIC;
  volatile uint32_t SFMSAC;
  volatile uint32_t SFMSDC;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SFMSPC;
  volatile uint32_t SFMPMD;
  volatile uint32_t RESERVED_38[499];
  volatile uint32_t SFMCNT1;
} zl_qspi_t;

#define ZL_QSPI ((zl_qspi_t *)0x64000000u)

#endif /* ZL_CHIP_REGISTERS_H */
