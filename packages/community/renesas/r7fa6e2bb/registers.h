/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：R7FA6E2BB（CPU CM33，优先级位宽 4） */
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
} zl_rmpu_t;

/* RMPU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MMPUOAD@0x0(16 位)、MMPUOADPT@0x4(16 位)、MMPUENDMAC@0x100(16 位)、MMPUENPTDMAC@0x104(16 位)、MMPURPTDMAC@0x108(16 位)、MMPURPTDMAC_SEC@0x10C(16 位)、MMPUACDMAC0@0x200(16 位)、MMPUACDMAC1@0x210(16 位)、MMPUACDMAC2@0x220(16 位)、MMPUACDMAC3@0x230(16 位)、MMPUACDMAC4@0x240(16 位)、MMPUACDMAC5@0x250(16 位)、MMPUACDMAC6@0x260(16 位)、MMPUACDMAC7@0x270(16 位)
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
  volatile uint32_t RESERVED_0[1536];
  volatile uint32_t BUS1ERRADD;
  volatile uint32_t RESERVED_1804[3];
  volatile uint32_t BUS2ERRADD;
  volatile uint32_t RESERVED_1814[3];
  volatile uint32_t BUS3ERRADD;
  volatile uint32_t RESERVED_1824[55];
  volatile uint32_t BTZF1ERRADD;
  volatile uint32_t RESERVED_1904[3];
  volatile uint32_t BTZF2ERRADD;
  volatile uint32_t RESERVED_1914[3];
  volatile uint32_t BTZF3ERRADD;
} zl_bus_t;

/* BUS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BUSSCNTFHBIU@0x1100(16 位)、BUSSCNTFLBIU@0x1104(16 位)、BUSSCNTS0BIU@0x1110(16 位)、BUSSCNTPSBIU@0x1120(16 位)、BUSSCNTPLBIU@0x1130(16 位)、BUSSCNTPHBIU@0x1134(16 位)、BUSSCNTEQBIU@0x1140(16 位)、BUS1ERRRW@0x1804(8 位)、BUS2ERRRW@0x1814(8 位)、BUS3ERRRW@0x1824(8 位)、BTZF1ERRRW@0x1904(8 位)、BTZF2ERRRW@0x1914(8 位)、BTZF3ERRRW@0x1924(8 位)、BUS1ERRSTAT@0x1A00(8 位)、BUS1ERRCLR@0x1A08(8 位)、BUS2ERRSTAT@0x1A10(8 位)、BUS2ERRCLR@0x1A18(8 位)、BUS3ERRSTAT@0x1A20(8 位)、DMACDTCERRSTAT@0x1A24(8 位)、BUS3ERRCLR@0x1A28(8 位)、DMACDTCERRCLR@0x1A2C(8 位)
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
   DMTMD@0x10(16 位)、DMINT@0x13(8 位)、DMAMD@0x14(16 位)、DMCNT@0x1C(8 位)、DMREQ@0x1D(8 位)、DMSTS@0x1E(8 位)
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
   IRQCR0@0x0(8 位)、IRQCR1@0x1(8 位)、IRQCR2@0x2(8 位)、IRQCR3@0x3(8 位)、IRQCR4@0x4(8 位)、IRQCR5@0x5(8 位)、IRQCR6@0x6(8 位)、IRQCR7@0x7(8 位)、IRQCR8@0x8(8 位)、IRQCR9@0x9(8 位)、IRQCR10@0xA(8 位)、IRQCR11@0xB(8 位)、IRQCR12@0xC(8 位)、IRQCR13@0xD(8 位)、IRQCR14@0xE(8 位)、NMICR@0x100(8 位)、NMIER@0x120(16 位)、NMICLR@0x130(16 位)、NMISR@0x140(16 位)、SELSR0@0x200(16 位)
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
  volatile uint32_t RESERVED_24[29];
  volatile uint32_t SNZREQCR0;
  volatile uint32_t RESERVED_9C[201];
  volatile uint32_t CGFSAR;
  volatile uint32_t RSTSAR;
  volatile uint32_t LPMSAR;
  volatile uint32_t LVDSAR;
  volatile uint32_t RESERVED_3D0[4];
  volatile uint32_t DPFSAR;
} zl_sysc_t;

/* SYSC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SBYCR@0xC(16 位)、SCKSCR@0x26(8 位)、PLLCCR@0x28(16 位)、PLLCR@0x2A(8 位)、MOSCCR@0x32(8 位)、HOCOCR@0x36(8 位)、MOCOCR@0x38(8 位)、FLLCR1@0x39(8 位)、FLLCR2@0x3A(16 位)、OSCSF@0x3C(8 位)、CKOCR@0x3E(8 位)、OSTDCR@0x40(8 位)、OSTDSR@0x41(8 位)、MOCOUTCR@0x61(8 位)、HOCOUTCR@0x62(8 位)、USBCKDIVCR@0x6C(8 位)、CANFDCKDIVCR@0x6E(8 位)、CECCKDIVCR@0x70(8 位)、I3CCKDIVCR@0x71(8 位)、USBCKCR@0x74(8 位)、CANFDCKCR@0x76(8 位)、CECCKCR@0x78(8 位)、I3CCKCR@0x79(8 位)、SNZCR@0x92(8 位)、SNZEDCR0@0x94(8 位)、OPCCR@0xA0(8 位)、MOSCWTCR@0xA2(8 位)、SOPCCR@0xAA(8 位)、RSTSR1@0xC0(16 位)、LVD1CR1@0xE0(8 位)、LVD1SR@0xE1(8 位)、LVD2CR1@0xE2(8 位)、LVD2SR@0xE3(8 位)、PRCR@0x3FE(16 位)、DPSBYCR@0x400(8 位)、DPSWCR@0x401(8 位)、DPSIER0@0x402(8 位)、DPSIER1@0x403(8 位)、DPSIER2@0x404(8 位)、DPSIER3@0x405(8 位)、DPSIFR0@0x406(8 位)、DPSIFR1@0x407(8 位)、DPSIFR2@0x408(8 位)、DPSIFR3@0x409(8 位)、DPSIEGR0@0x40A(8 位)、DPSIEGR1@0x40B(8 位)、DPSIEGR2@0x40C(8 位)、SYOCDCR@0x40E(8 位)、RSTSR0@0x410(8 位)、RSTSR2@0x411(8 位)、MOMCR@0x413(8 位)、FWEPROR@0x416(8 位)、LVD1CMPCR@0x417(8 位)、LVD2CMPCR@0x418(8 位)、LVD1CR0@0x41A(8 位)、LVD2CR0@0x41B(8 位)、SOSCCR@0x480(8 位)、SOMCR@0x481(8 位)、LOCOCR@0x490(8 位)、LOCOUTCR@0x492(8 位)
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
#define ZL_PORT8 ((zl_port0_t *)0x40080100u)
typedef struct {
  volatile uint32_t P000PFS;
  volatile uint32_t P001PFS;
  volatile uint32_t P002PFS;
  volatile uint32_t P003PFS;
  volatile uint32_t P004PFS;
  volatile uint32_t P005PFS;
  volatile uint32_t P006PFS;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t P008PFS;
  volatile uint32_t RESERVED_24[4];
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
  volatile uint32_t P113PFS;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t P200PFS;
  volatile uint32_t P201PFS;
  volatile uint32_t RESERVED_88[3];
  volatile uint32_t P205PFS;
  volatile uint32_t P206PFS;
  volatile uint32_t P207PFS;
  volatile uint32_t P208PFS;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t P212PFS;
  volatile uint32_t P213PFS;
  volatile uint32_t RESERVED_B8[2];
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
  volatile uint32_t RESERVED_144[47];
  volatile uint32_t P8014PFS;
  volatile uint32_t P8015PFS;
} zl_pfs_t;

/* PFS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   P000PFS_HA@0x2(16 位)、P000PFS_BY@0x3(8 位)、P001PFS_HA@0x6(16 位)、P001PFS_BY@0x7(8 位)、P002PFS_HA@0xA(16 位)、P002PFS_BY@0xB(8 位)、P003PFS_HA@0xE(16 位)、P003PFS_BY@0xF(8 位)、P004PFS_HA@0x12(16 位)、P004PFS_BY@0x13(8 位)、P005PFS_HA@0x16(16 位)、P005PFS_BY@0x17(8 位)、P006PFS_HA@0x1A(16 位)、P006PFS_BY@0x1B(8 位)、P008PFS_HA@0x22(16 位)、P008PFS_BY@0x23(8 位)、P013PFS_HA@0x36(16 位)、P013PFS_BY@0x37(8 位)、P014PFS_HA@0x3A(16 位)、P014PFS_BY@0x3B(8 位)、P015PFS_HA@0x3E(16 位)、P015PFS_BY@0x3F(8 位)、P100PFS_HA@0x42(16 位)、P100PFS_BY@0x43(8 位)、P101PFS_HA@0x46(16 位)、P101PFS_BY@0x47(8 位)、P102PFS_HA@0x4A(16 位)、P102PFS_BY@0x4B(8 位)、P103PFS_HA@0x4E(16 位)、P103PFS_BY@0x4F(8 位)、P104PFS_HA@0x52(16 位)、P104PFS_BY@0x53(8 位)、P105PFS_HA@0x56(16 位)、P105PFS_BY@0x57(8 位)、P106PFS_HA@0x5A(16 位)、P106PFS_BY@0x5B(8 位)、P107PFS_HA@0x5E(16 位)、P107PFS_BY@0x5F(8 位)、P108PFS_HA@0x62(16 位)、P108PFS_BY@0x63(8 位)、P109PFS_HA@0x66(16 位)、P109PFS_BY@0x67(8 位)、P110PFS_HA@0x6A(16 位)、P110PFS_BY@0x6B(8 位)、P111PFS_HA@0x6E(16 位)、P111PFS_BY@0x6F(8 位)、P112PFS_HA@0x72(16 位)、P112PFS_BY@0x73(8 位)、P113PFS_HA@0x76(16 位)、P113PFS_BY@0x77(8 位)、P200PFS_HA@0x82(16 位)、P200PFS_BY@0x83(8 位)、P201PFS_HA@0x86(16 位)、P201PFS_BY@0x87(8 位)、P205PFS_HA@0x96(16 位)、P205PFS_BY@0x97(8 位)、P206PFS_HA@0x9A(16 位)、P206PFS_BY@0x9B(8 位)、P207PFS_HA@0x9E(16 位)、P207PFS_BY@0x9F(8 位)、P208PFS_HA@0xA2(16 位)、P208PFS_BY@0xA3(8 位)、P212PFS_HA@0xB2(16 位)、P212PFS_BY@0xB3(8 位)、P213PFS_HA@0xB6(16 位)、P213PFS_BY@0xB7(8 位)、P300PFS_HA@0xC2(16 位)、P300PFS_BY@0xC3(8 位)、P301PFS_HA@0xC6(16 位)、P301PFS_BY@0xC7(8 位)、P302PFS_HA@0xCA(16 位)、P302PFS_BY@0xCB(8 位)、P303PFS_HA@0xCE(16 位)、P303PFS_BY@0xCF(8 位)、P304PFS_HA@0xD2(16 位)、P304PFS_BY@0xD3(8 位)、P400PFS_HA@0x102(16 位)、P400PFS_BY@0x103(8 位)、P401PFS_HA@0x106(16 位)、P401PFS_BY@0x107(8 位)、P402PFS_HA@0x10A(16 位)、P402PFS_BY@0x10B(8 位)、P403PFS_HA@0x10E(16 位)、P403PFS_BY@0x10F(8 位)、P407PFS_HA@0x11E(16 位)、P407PFS_BY@0x11F(8 位)、P408PFS_HA@0x122(16 位)、P408PFS_BY@0x123(8 位)、P409PFS_HA@0x126(16 位)、P409PFS_BY@0x127(8 位)、P410PFS_HA@0x12A(16 位)、P410PFS_BY@0x12B(8 位)、P411PFS_HA@0x12E(16 位)、P411PFS_BY@0x12F(8 位)、P500PFS_HA@0x142(16 位)、P500PFS_BY@0x143(8 位)、P8014PFS_HA@0x202(16 位)、P8014PFS_BY@0x203(8 位)、P8015PFS_HA@0x206(16 位)、P8015PFS_BY@0x207(8 位)、PWPR@0x503(8 位)、PWPRS@0x505(8 位)、PFI3C@0x50C(8 位)、P0SAR@0x510(16 位)、P1SAR@0x512(16 位)、P2SAR@0x514(16 位)、P3SAR@0x516(16 位)、P4SAR@0x518(16 位)、P5SAR@0x51A(16 位)、P8SAR@0x520(16 位)
 */
#define ZL_PFS ((zl_pfs_t *)0x40080800u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_elc_t;

/* ELC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ELCR@0x0(8 位)、ELSEGR0@0x2(8 位)、ELSEGR1@0x4(8 位)、ELSR0@0x10(16 位)、ELSR1@0x14(16 位)、ELSR2@0x18(16 位)、ELSR3@0x1C(16 位)、ELSR4@0x20(16 位)、ELSR5@0x24(16 位)、ELSR6@0x28(16 位)、ELSR7@0x2C(16 位)、ELSR8@0x30(16 位)、ELSR9@0x34(16 位)、ELSR12@0x40(16 位)、ELSR13@0x44(16 位)、ELSR14@0x48(16 位)、ELSR15@0x4C(16 位)、ELSR16@0x50(16 位)、ELSR17@0x54(16 位)、ELSR23@0x6C(16 位)、ELCSARA@0x74(16 位)、ELCSARB@0x78(16 位)、ELCSARC@0x7C(16 位)
 */
#define ZL_ELC ((zl_elc_t *)0x40082000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R64CNT@0x0(8 位)、BCNT0@0x2(8 位)、RSECCNT@0x2(8 位)、BCNT1@0x4(8 位)、RMINCNT@0x4(8 位)、BCNT2@0x6(8 位)、RHRCNT@0x6(8 位)、BCNT3@0x8(8 位)、RWKCNT@0x8(8 位)、RDAYCNT@0xA(8 位)、RMONCNT@0xC(8 位)、RYRCNT@0xE(16 位)、BCNT0AR@0x10(8 位)、RSECAR@0x10(8 位)、BCNT1AR@0x12(8 位)、RMINAR@0x12(8 位)、BCNT2AR@0x14(8 位)、RHRAR@0x14(8 位)、BCNT3AR@0x16(8 位)、RWKAR@0x16(8 位)、BCNT0AER@0x18(8 位)、RDAYAR@0x18(8 位)、BCNT1AER@0x1A(8 位)、RMONAR@0x1A(8 位)、BCNT2AER@0x1C(16 位)、RYRAR@0x1C(16 位)、BCNT3AER@0x1E(8 位)、RYRAREN@0x1E(8 位)、RCR1@0x22(8 位)、RCR2@0x24(8 位)、RCR2_BCNT@0x24(8 位)、RCR4@0x28(8 位)、RFRH@0x2A(16 位)、RFRL@0x2C(16 位)、RADJ@0x2E(8 位)、RTCCR0@0x40(8 位)、RTCCR1@0x42(8 位)、BCNT0CP0@0x52(8 位)、RSECCP0@0x52(8 位)、BCNT1CP0@0x54(8 位)、RMINCP0@0x54(8 位)、BCNT2CP0@0x56(8 位)、RHRCP0@0x56(8 位)、BCNT3CP0@0x5A(8 位)、RDAYCP0@0x5A(8 位)、RMONCP0@0x5C(8 位)、BCNT0CP1@0x62(8 位)、RSECCP1@0x62(8 位)、BCNT1CP1@0x64(8 位)、RMINCP1@0x64(8 位)、BCNT2CP1@0x66(8 位)、RHRCP1@0x66(8 位)、BCNT3CP1@0x6A(8 位)、RDAYCP1@0x6A(8 位)、RMONCP1@0x6C(8 位)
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
  volatile uint32_t RESERVED_0[61];
  volatile uint32_t PHYSECTRL;
  volatile uint32_t RESERVED_F8[194];
  volatile uint32_t DPUSR0R;
  volatile uint32_t DPUSR1R;
} zl_usbfs_t;

/* USBFS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SYSCFG@0x0(16 位)、SYSSTS0@0x4(16 位)、DVSTCTR0@0x8(16 位)、CFIFO@0x14(16 位)、CFIFOL@0x14(8 位)、CFIFOSEL@0x20(16 位)、CFIFOCTR@0x22(16 位)、INTENB0@0x30(16 位)、BRDYENB@0x36(16 位)、NRDYENB@0x38(16 位)、BEMPENB@0x3A(16 位)、SOFCFG@0x3C(16 位)、INTSTS0@0x40(16 位)、BRDYSTS@0x46(16 位)、NRDYSTS@0x48(16 位)、BEMPSTS@0x4A(16 位)、FRMNUM@0x4C(16 位)、DVCHGR@0x4E(16 位)、USBADDR@0x50(16 位)、USBREQ@0x54(16 位)、USBVAL@0x56(16 位)、USBINDX@0x58(16 位)、USBLENG@0x5A(16 位)、DCPCFG@0x5C(16 位)、DCPMAXP@0x5E(16 位)、DCPCTR@0x60(16 位)、PIPESEL@0x64(16 位)、PIPECFG@0x68(16 位)、PIPEMAXP@0x6C(16 位)、PIPE4CTR@0x76(16 位)、PIPE5CTR@0x78(16 位)、PIPE6CTR@0x7A(16 位)、PIPE7CTR@0x7C(16 位)、PIPE4TRE@0x9C(16 位)、PIPE4TRN@0x9E(16 位)、PIPE5TRE@0xA0(16 位)、PIPE5TRN@0xA2(16 位)
 */
#define ZL_USBFS ((zl_usbfs_t *)0x40090000u)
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
} zl_cec_t;

/* CEC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CADR@0x0(16 位)、CECCTL1@0x2(8 位)、STATB@0x4(16 位)、STATL@0x6(16 位)、LGC0L@0x8(16 位)、LGC1L@0xA(16 位)、DATB@0xC(16 位)、NOMT@0xE(16 位)、STATLL@0x10(16 位)、STATLH@0x12(16 位)、STATBL@0x14(16 位)、STATBH@0x16(16 位)、LGC0LL@0x18(16 位)、LGC0LH@0x1A(16 位)、LGC1LL@0x1C(16 位)、LGC1LH@0x1E(16 位)、DATBL@0x20(16 位)、DATBH@0x22(16 位)、NOMP@0x24(16 位)、CECEXMD@0x28(8 位)、CECEXMON@0x2A(8 位)、CTXD@0x40(8 位)、CRXD@0x41(8 位)、CECES@0x42(8 位)、CECS@0x43(8 位)、CECFC@0x44(8 位)、CECCTL0@0x45(8 位)
 */
#define ZL_CEC ((zl_cec_t *)0x400AC000u)
typedef struct {
  volatile uint32_t CFDC0NCFG;
  volatile uint32_t CFDC0CTR;
  volatile uint32_t CFDC0STS;
  volatile uint32_t CFDC0ERFL;
  volatile uint32_t RESERVED_10;
  volatile uint32_t CFDGCFG;
  volatile uint32_t CFDGCTR;
  volatile uint32_t CFDGSTS;
  volatile uint32_t CFDGERFL;
  volatile uint32_t CFDGTSC;
  volatile uint32_t CFDGAFLECTR;
  volatile uint32_t CFDGAFLCFG;
  volatile uint32_t CFDRMNB;
  volatile uint32_t CFDRMND;
  volatile uint32_t CFDRMIEC;
  volatile uint32_t CFDRFCC0;
  volatile uint32_t CFDRFCC1;
  volatile uint32_t CFDRFSTS0;
  volatile uint32_t CFDRFSTS1;
  volatile uint32_t CFDRFPCTR0;
  volatile uint32_t CFDRFPCTR1;
  volatile uint32_t CFDCFCC;
  volatile uint32_t CFDCFSTS;
  volatile uint32_t CFDCFPCTR;
  volatile uint32_t CFDFESTS;
  volatile uint32_t CFDFFSTS;
  volatile uint32_t CFDFMSTS;
  volatile uint32_t CFDRFISTS;
  volatile uint32_t RESERVED_70[2];
  volatile uint32_t CFDTMTRSTS;
  volatile uint32_t CFDTMTARSTS;
  volatile uint32_t CFDTMTCSTS;
  volatile uint32_t CFDTMTASTS;
  volatile uint32_t CFDTMIEC;
  volatile uint32_t CFDTXQCC;
  volatile uint32_t CFDTXQSTS;
  volatile uint32_t CFDTXQPCTR;
  volatile uint32_t CFDTHLCC;
  volatile uint32_t CFDTHLSTS;
  volatile uint32_t CFDTHLPCTR;
  volatile uint32_t CFDGTINTSTS;
  volatile uint32_t CFDGTSTCFG;
  volatile uint32_t CFDGTSTCTR;
  volatile uint32_t CFDGFDCFG;
  volatile uint32_t RESERVED_B4;
  volatile uint32_t CFDGLOCKK;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t CFDGAFLIGNENT;
  volatile uint32_t CFDGAFLIGNCTR;
  volatile uint32_t CFDCDTCT;
  volatile uint32_t CFDCDTSTS;
  volatile uint32_t RESERVED_D0[2];
  volatile uint32_t CFDGRSTC;
  volatile uint32_t RESERVED_DC[9];
  volatile uint32_t CFDC0DCFG;
  volatile uint32_t CFDC0FDCFG;
  volatile uint32_t CFDC0FDCTR;
  volatile uint32_t CFDC0FDSTS;
  volatile uint32_t CFDC0FDCRC;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t CFDGAFLID1;
  volatile uint32_t CFDGAFLM1;
  volatile uint32_t CFDGAFLP01;
  volatile uint32_t CFDGAFLP11;
  volatile uint32_t CFDGAFLID2;
  volatile uint32_t CFDGAFLM2;
  volatile uint32_t CFDGAFLP02;
  volatile uint32_t CFDGAFLP12;
  volatile uint32_t CFDGAFLID3;
  volatile uint32_t CFDGAFLM3;
  volatile uint32_t CFDGAFLP03;
  volatile uint32_t CFDGAFLP13;
  volatile uint32_t CFDGAFLID4;
  volatile uint32_t CFDGAFLM4;
  volatile uint32_t CFDGAFLP04;
  volatile uint32_t CFDGAFLP14;
  volatile uint32_t CFDGAFLID5;
  volatile uint32_t CFDGAFLM5;
  volatile uint32_t CFDGAFLP05;
  volatile uint32_t CFDGAFLP15;
  volatile uint32_t CFDGAFLID6;
  volatile uint32_t CFDGAFLM6;
  volatile uint32_t CFDGAFLP06;
  volatile uint32_t CFDGAFLP16;
  volatile uint32_t CFDGAFLID7;
  volatile uint32_t CFDGAFLM7;
  volatile uint32_t CFDGAFLP07;
  volatile uint32_t CFDGAFLP17;
  volatile uint32_t CFDGAFLID8;
  volatile uint32_t CFDGAFLM8;
  volatile uint32_t CFDGAFLP08;
  volatile uint32_t CFDGAFLP18;
  volatile uint32_t CFDGAFLID9;
  volatile uint32_t CFDGAFLM9;
  volatile uint32_t CFDGAFLP09;
  volatile uint32_t CFDGAFLP19;
  volatile uint32_t CFDGAFLID10;
  volatile uint32_t CFDGAFLM10;
  volatile uint32_t CFDGAFLP010;
  volatile uint32_t CFDGAFLP110;
  volatile uint32_t CFDGAFLID11;
  volatile uint32_t CFDGAFLM11;
  volatile uint32_t CFDGAFLP011;
  volatile uint32_t CFDGAFLP111;
  volatile uint32_t CFDGAFLID12;
  volatile uint32_t CFDGAFLM12;
  volatile uint32_t CFDGAFLP012;
  volatile uint32_t CFDGAFLP112;
  volatile uint32_t CFDGAFLID13;
  volatile uint32_t CFDGAFLM13;
  volatile uint32_t CFDGAFLP013;
  volatile uint32_t CFDGAFLP113;
  volatile uint32_t CFDGAFLID14;
  volatile uint32_t CFDGAFLM14;
  volatile uint32_t CFDGAFLP014;
  volatile uint32_t CFDGAFLP114;
  volatile uint32_t CFDGAFLID15;
  volatile uint32_t CFDGAFLM15;
  volatile uint32_t CFDGAFLP015;
  volatile uint32_t CFDGAFLP115;
  volatile uint32_t CFDGAFLID16;
  volatile uint32_t CFDGAFLM16;
  volatile uint32_t CFDGAFLP016;
  volatile uint32_t CFDGAFLP116;
  volatile uint32_t RESERVED_220[24];
  volatile uint32_t CFDRPGACC0;
  volatile uint32_t CFDRPGACC1;
  volatile uint32_t CFDRPGACC2;
  volatile uint32_t CFDRPGACC3;
  volatile uint32_t CFDRPGACC4;
  volatile uint32_t CFDRPGACC5;
  volatile uint32_t CFDRPGACC6;
  volatile uint32_t CFDRPGACC7;
  volatile uint32_t CFDRPGACC8;
  volatile uint32_t CFDRPGACC9;
  volatile uint32_t CFDRPGACC10;
  volatile uint32_t CFDRPGACC11;
  volatile uint32_t CFDRPGACC12;
  volatile uint32_t CFDRPGACC13;
  volatile uint32_t CFDRPGACC14;
  volatile uint32_t CFDRPGACC15;
  volatile uint32_t CFDRPGACC16;
  volatile uint32_t CFDRPGACC17;
  volatile uint32_t CFDRPGACC18;
  volatile uint32_t CFDRPGACC19;
  volatile uint32_t CFDRPGACC20;
  volatile uint32_t CFDRPGACC21;
  volatile uint32_t CFDRPGACC22;
  volatile uint32_t CFDRPGACC23;
  volatile uint32_t CFDRPGACC24;
  volatile uint32_t CFDRPGACC25;
  volatile uint32_t CFDRPGACC26;
  volatile uint32_t CFDRPGACC27;
  volatile uint32_t CFDRPGACC28;
  volatile uint32_t CFDRPGACC29;
  volatile uint32_t CFDRPGACC30;
  volatile uint32_t CFDRPGACC31;
  volatile uint32_t CFDRPGACC32;
  volatile uint32_t CFDRPGACC33;
  volatile uint32_t CFDRPGACC34;
  volatile uint32_t CFDRPGACC35;
  volatile uint32_t CFDRPGACC36;
  volatile uint32_t CFDRPGACC37;
  volatile uint32_t CFDRPGACC38;
  volatile uint32_t CFDRPGACC39;
  volatile uint32_t CFDRPGACC40;
  volatile uint32_t CFDRPGACC41;
  volatile uint32_t CFDRPGACC42;
  volatile uint32_t CFDRPGACC43;
  volatile uint32_t CFDRPGACC44;
  volatile uint32_t CFDRPGACC45;
  volatile uint32_t CFDRPGACC46;
  volatile uint32_t CFDRPGACC47;
  volatile uint32_t CFDRPGACC48;
  volatile uint32_t CFDRPGACC49;
  volatile uint32_t CFDRPGACC50;
  volatile uint32_t CFDRPGACC51;
  volatile uint32_t CFDRPGACC52;
  volatile uint32_t CFDRPGACC53;
  volatile uint32_t CFDRPGACC54;
  volatile uint32_t CFDRPGACC55;
  volatile uint32_t CFDRPGACC56;
  volatile uint32_t CFDRPGACC57;
  volatile uint32_t CFDRPGACC58;
  volatile uint32_t CFDRPGACC59;
  volatile uint32_t CFDRPGACC60;
  volatile uint32_t CFDRPGACC61;
  volatile uint32_t CFDRPGACC62;
  volatile uint32_t CFDRPGACC63;
  volatile uint32_t RESERVED_380[104];
  volatile uint32_t CFDRFID0;
  volatile uint32_t CFDRFPTR0;
  volatile uint32_t CFDRFFDSTS0;
  volatile uint32_t CFDRFDF0_0;
  volatile uint32_t CFDRFDF0_1;
  volatile uint32_t CFDRFDF0_2;
  volatile uint32_t CFDRFDF0_3;
  volatile uint32_t CFDRFDF0_4;
  volatile uint32_t CFDRFDF0_5;
  volatile uint32_t CFDRFDF0_6;
  volatile uint32_t CFDRFDF0_7;
  volatile uint32_t CFDRFDF0_8;
  volatile uint32_t CFDRFDF0_9;
  volatile uint32_t CFDRFDF0_10;
  volatile uint32_t CFDRFDF0_11;
  volatile uint32_t CFDRFDF0_12;
  volatile uint32_t CFDRFDF0_13;
  volatile uint32_t CFDRFDF0_14;
  volatile uint32_t CFDRFDF0_15;
  volatile uint32_t CFDRFID1;
  volatile uint32_t CFDRFPTR1;
  volatile uint32_t CFDRFFDSTS1;
  volatile uint32_t CFDRFDF1_0;
  volatile uint32_t CFDRFDF1_1;
  volatile uint32_t CFDRFDF1_2;
  volatile uint32_t CFDRFDF1_3;
  volatile uint32_t CFDRFDF1_4;
  volatile uint32_t CFDRFDF1_5;
  volatile uint32_t CFDRFDF1_6;
  volatile uint32_t CFDRFDF1_7;
  volatile uint32_t CFDRFDF1_8;
  volatile uint32_t CFDRFDF1_9;
  volatile uint32_t CFDRFDF1_10;
  volatile uint32_t CFDRFDF1_11;
  volatile uint32_t CFDRFDF1_12;
  volatile uint32_t CFDRFDF1_13;
  volatile uint32_t CFDRFDF1_14;
  volatile uint32_t CFDRFDF1_15;
  volatile uint32_t CFDCFID;
  volatile uint32_t CFDCFPTR;
  volatile uint32_t CFDCFFDCSTS;
  volatile uint32_t CFDCFDF0;
  volatile uint32_t CFDCFDF1;
  volatile uint32_t CFDCFDF2;
  volatile uint32_t CFDCFDF3;
  volatile uint32_t CFDCFDF4;
  volatile uint32_t CFDCFDF5;
  volatile uint32_t CFDCFDF6;
  volatile uint32_t CFDCFDF7;
  volatile uint32_t CFDCFDF8;
  volatile uint32_t CFDCFDF9;
  volatile uint32_t CFDCFDF10;
  volatile uint32_t CFDCFDF11;
  volatile uint32_t CFDCFDF12;
  volatile uint32_t CFDCFDF13;
  volatile uint32_t CFDCFDF14;
  volatile uint32_t CFDCFDF15;
  volatile uint32_t CFDTMID0;
  volatile uint32_t CFDTMPTR0;
  volatile uint32_t CFDTMFDCTR0;
  volatile uint32_t CFDTMDF0_0;
  volatile uint32_t CFDTMDF0_1;
  volatile uint32_t CFDTMDF0_2;
  volatile uint32_t CFDTMDF0_3;
  volatile uint32_t CFDTMDF0_4;
  volatile uint32_t CFDTMDF0_5;
  volatile uint32_t CFDTMDF0_6;
  volatile uint32_t CFDTMDF0_7;
  volatile uint32_t CFDTMDF0_8;
  volatile uint32_t CFDTMDF0_9;
  volatile uint32_t CFDTMDF0_10;
  volatile uint32_t CFDTMDF0_11;
  volatile uint32_t CFDTMDF0_12;
  volatile uint32_t CFDTMDF0_13;
  volatile uint32_t CFDTMDF0_14;
  volatile uint32_t CFDTMDF0_15;
  volatile uint32_t CFDTMID1;
  volatile uint32_t CFDTMPTR1;
  volatile uint32_t CFDTMFDCTR1;
  volatile uint32_t CFDTMDF1_0;
  volatile uint32_t CFDTMDF1_1;
  volatile uint32_t CFDTMDF1_2;
  volatile uint32_t CFDTMDF1_3;
  volatile uint32_t CFDTMDF1_4;
  volatile uint32_t CFDTMDF1_5;
  volatile uint32_t CFDTMDF1_6;
  volatile uint32_t CFDTMDF1_7;
  volatile uint32_t CFDTMDF1_8;
  volatile uint32_t CFDTMDF1_9;
  volatile uint32_t CFDTMDF1_10;
  volatile uint32_t CFDTMDF1_11;
  volatile uint32_t CFDTMDF1_12;
  volatile uint32_t CFDTMDF1_13;
  volatile uint32_t CFDTMDF1_14;
  volatile uint32_t CFDTMDF1_15;
  volatile uint32_t CFDTMID2;
  volatile uint32_t CFDTMPTR2;
  volatile uint32_t CFDTMFDCTR2;
  volatile uint32_t CFDTMDF2_0;
  volatile uint32_t CFDTMDF2_1;
  volatile uint32_t CFDTMDF2_2;
  volatile uint32_t CFDTMDF2_3;
  volatile uint32_t CFDTMDF2_4;
  volatile uint32_t CFDTMDF2_5;
  volatile uint32_t CFDTMDF2_6;
  volatile uint32_t CFDTMDF2_7;
  volatile uint32_t CFDTMDF2_8;
  volatile uint32_t CFDTMDF2_9;
  volatile uint32_t CFDTMDF2_10;
  volatile uint32_t CFDTMDF2_11;
  volatile uint32_t CFDTMDF2_12;
  volatile uint32_t CFDTMDF2_13;
  volatile uint32_t CFDTMDF2_14;
  volatile uint32_t CFDTMDF2_15;
  volatile uint32_t CFDTMID3;
  volatile uint32_t CFDTMPTR3;
  volatile uint32_t CFDTMFDCTR3;
  volatile uint32_t CFDTMDF3_0;
  volatile uint32_t CFDTMDF3_1;
  volatile uint32_t CFDTMDF3_2;
  volatile uint32_t CFDTMDF3_3;
  volatile uint32_t CFDTMDF3_4;
  volatile uint32_t CFDTMDF3_5;
  volatile uint32_t CFDTMDF3_6;
  volatile uint32_t CFDTMDF3_7;
  volatile uint32_t CFDTMDF3_8;
  volatile uint32_t CFDTMDF3_9;
  volatile uint32_t CFDTMDF3_10;
  volatile uint32_t CFDTMDF3_11;
  volatile uint32_t CFDTMDF3_12;
  volatile uint32_t CFDTMDF3_13;
  volatile uint32_t CFDTMDF3_14;
  volatile uint32_t CFDTMDF3_15;
  volatile uint32_t RESERVED_734[3];
  volatile uint32_t CFDTHLACC0;
  volatile uint32_t CFDTHLACC1;
  volatile uint32_t RESERVED_748[118];
  volatile uint32_t CFDRMID0;
  volatile uint32_t CFDRMPTR0;
  volatile uint32_t CFDRMFDSTS0;
  volatile uint32_t CFDRMDF0_0;
  volatile uint32_t CFDRMDF0_1;
  volatile uint32_t CFDRMDF0_2;
  volatile uint32_t CFDRMDF0_3;
  volatile uint32_t CFDRMDF0_4;
  volatile uint32_t CFDRMDF0_5;
  volatile uint32_t CFDRMDF0_6;
  volatile uint32_t CFDRMDF0_7;
  volatile uint32_t CFDRMDF0_8;
  volatile uint32_t CFDRMDF0_9;
  volatile uint32_t CFDRMDF0_10;
  volatile uint32_t CFDRMDF0_11;
  volatile uint32_t CFDRMDF0_12;
  volatile uint32_t CFDRMDF0_13;
  volatile uint32_t CFDRMDF0_14;
  volatile uint32_t CFDRMDF0_15;
  volatile uint32_t CFDRMID1;
  volatile uint32_t CFDRMPTR1;
  volatile uint32_t CFDRMFDSTS1;
  volatile uint32_t CFDRMDF1_0;
  volatile uint32_t CFDRMDF1_1;
  volatile uint32_t CFDRMDF1_2;
  volatile uint32_t CFDRMDF1_3;
  volatile uint32_t CFDRMDF1_4;
  volatile uint32_t CFDRMDF1_5;
  volatile uint32_t CFDRMDF1_6;
  volatile uint32_t CFDRMDF1_7;
  volatile uint32_t CFDRMDF1_8;
  volatile uint32_t CFDRMDF1_9;
  volatile uint32_t CFDRMDF1_10;
  volatile uint32_t CFDRMDF1_11;
  volatile uint32_t CFDRMDF1_12;
  volatile uint32_t CFDRMDF1_13;
  volatile uint32_t CFDRMDF1_14;
  volatile uint32_t CFDRMDF1_15;
  volatile uint32_t CFDRMID2;
  volatile uint32_t CFDRMPTR2;
  volatile uint32_t CFDRMFDSTS2;
  volatile uint32_t CFDRMDF2_0;
  volatile uint32_t CFDRMDF2_1;
  volatile uint32_t CFDRMDF2_2;
  volatile uint32_t CFDRMDF2_3;
  volatile uint32_t CFDRMDF2_4;
  volatile uint32_t CFDRMDF2_5;
  volatile uint32_t CFDRMDF2_6;
  volatile uint32_t CFDRMDF2_7;
  volatile uint32_t CFDRMDF2_8;
  volatile uint32_t CFDRMDF2_9;
  volatile uint32_t CFDRMDF2_10;
  volatile uint32_t CFDRMDF2_11;
  volatile uint32_t CFDRMDF2_12;
  volatile uint32_t CFDRMDF2_13;
  volatile uint32_t CFDRMDF2_14;
  volatile uint32_t CFDRMDF2_15;
  volatile uint32_t CFDRMID3;
  volatile uint32_t CFDRMPTR3;
  volatile uint32_t CFDRMFDSTS3;
  volatile uint32_t CFDRMDF3_0;
  volatile uint32_t CFDRMDF3_1;
  volatile uint32_t CFDRMDF3_2;
  volatile uint32_t CFDRMDF3_3;
  volatile uint32_t CFDRMDF3_4;
  volatile uint32_t CFDRMDF3_5;
  volatile uint32_t CFDRMDF3_6;
  volatile uint32_t CFDRMDF3_7;
  volatile uint32_t CFDRMDF3_8;
  volatile uint32_t CFDRMDF3_9;
  volatile uint32_t CFDRMDF3_10;
  volatile uint32_t CFDRMDF3_11;
  volatile uint32_t CFDRMDF3_12;
  volatile uint32_t CFDRMDF3_13;
  volatile uint32_t CFDRMDF3_14;
  volatile uint32_t CFDRMDF3_15;
  volatile uint32_t CFDRMID4;
  volatile uint32_t CFDRMPTR4;
  volatile uint32_t CFDRMFDSTS4;
  volatile uint32_t CFDRMDF4_0;
  volatile uint32_t CFDRMDF4_1;
  volatile uint32_t CFDRMDF4_2;
  volatile uint32_t CFDRMDF4_3;
  volatile uint32_t CFDRMDF4_4;
  volatile uint32_t CFDRMDF4_5;
  volatile uint32_t CFDRMDF4_6;
  volatile uint32_t CFDRMDF4_7;
  volatile uint32_t CFDRMDF4_8;
  volatile uint32_t CFDRMDF4_9;
  volatile uint32_t CFDRMDF4_10;
  volatile uint32_t CFDRMDF4_11;
  volatile uint32_t CFDRMDF4_12;
  volatile uint32_t CFDRMDF4_13;
  volatile uint32_t CFDRMDF4_14;
  volatile uint32_t CFDRMDF4_15;
  volatile uint32_t CFDRMID5;
  volatile uint32_t CFDRMPTR5;
  volatile uint32_t CFDRMFDSTS5;
  volatile uint32_t CFDRMDF5_0;
  volatile uint32_t CFDRMDF5_1;
  volatile uint32_t CFDRMDF5_2;
  volatile uint32_t CFDRMDF5_3;
  volatile uint32_t CFDRMDF5_4;
  volatile uint32_t CFDRMDF5_5;
  volatile uint32_t CFDRMDF5_6;
  volatile uint32_t CFDRMDF5_7;
  volatile uint32_t CFDRMDF5_8;
  volatile uint32_t CFDRMDF5_9;
  volatile uint32_t CFDRMDF5_10;
  volatile uint32_t CFDRMDF5_11;
  volatile uint32_t CFDRMDF5_12;
  volatile uint32_t CFDRMDF5_13;
  volatile uint32_t CFDRMDF5_14;
  volatile uint32_t CFDRMDF5_15;
  volatile uint32_t CFDRMID6;
  volatile uint32_t CFDRMPTR6;
  volatile uint32_t CFDRMFDSTS6;
  volatile uint32_t CFDRMDF6_0;
  volatile uint32_t CFDRMDF6_1;
  volatile uint32_t CFDRMDF6_2;
  volatile uint32_t CFDRMDF6_3;
  volatile uint32_t CFDRMDF6_4;
  volatile uint32_t CFDRMDF6_5;
  volatile uint32_t CFDRMDF6_6;
  volatile uint32_t CFDRMDF6_7;
  volatile uint32_t CFDRMDF6_8;
  volatile uint32_t CFDRMDF6_9;
  volatile uint32_t CFDRMDF6_10;
  volatile uint32_t CFDRMDF6_11;
  volatile uint32_t CFDRMDF6_12;
  volatile uint32_t CFDRMDF6_13;
  volatile uint32_t CFDRMDF6_14;
  volatile uint32_t CFDRMDF6_15;
  volatile uint32_t CFDRMID7;
  volatile uint32_t CFDRMPTR7;
  volatile uint32_t CFDRMFDSTS7;
  volatile uint32_t CFDRMDF7_0;
  volatile uint32_t CFDRMDF7_1;
  volatile uint32_t CFDRMDF7_2;
  volatile uint32_t CFDRMDF7_3;
  volatile uint32_t CFDRMDF7_4;
  volatile uint32_t CFDRMDF7_5;
  volatile uint32_t CFDRMDF7_6;
  volatile uint32_t CFDRMDF7_7;
  volatile uint32_t CFDRMDF7_8;
  volatile uint32_t CFDRMDF7_9;
  volatile uint32_t CFDRMDF7_10;
  volatile uint32_t CFDRMDF7_11;
  volatile uint32_t CFDRMDF7_12;
  volatile uint32_t CFDRMDF7_13;
  volatile uint32_t CFDRMDF7_14;
  volatile uint32_t CFDRMDF7_15;
  volatile uint32_t RESERVED_B80[104];
  volatile uint32_t CFDRMID8;
  volatile uint32_t CFDRMPTR8;
  volatile uint32_t CFDRMFDSTS8;
  volatile uint32_t CFDRMDF8_0;
  volatile uint32_t CFDRMDF8_1;
  volatile uint32_t CFDRMDF8_2;
  volatile uint32_t CFDRMDF8_3;
  volatile uint32_t CFDRMDF8_4;
  volatile uint32_t CFDRMDF8_5;
  volatile uint32_t CFDRMDF8_6;
  volatile uint32_t CFDRMDF8_7;
  volatile uint32_t CFDRMDF8_8;
  volatile uint32_t CFDRMDF8_9;
  volatile uint32_t CFDRMDF8_10;
  volatile uint32_t CFDRMDF8_11;
  volatile uint32_t CFDRMDF8_12;
  volatile uint32_t CFDRMDF8_13;
  volatile uint32_t CFDRMDF8_14;
  volatile uint32_t CFDRMDF8_15;
  volatile uint32_t CFDRMID9;
  volatile uint32_t CFDRMPTR9;
  volatile uint32_t CFDRMFDSTS9;
  volatile uint32_t CFDRMDF9_0;
  volatile uint32_t CFDRMDF9_1;
  volatile uint32_t CFDRMDF9_2;
  volatile uint32_t CFDRMDF9_3;
  volatile uint32_t CFDRMDF9_4;
  volatile uint32_t CFDRMDF9_5;
  volatile uint32_t CFDRMDF9_6;
  volatile uint32_t CFDRMDF9_7;
  volatile uint32_t CFDRMDF9_8;
  volatile uint32_t CFDRMDF9_9;
  volatile uint32_t CFDRMDF9_10;
  volatile uint32_t CFDRMDF9_11;
  volatile uint32_t CFDRMDF9_12;
  volatile uint32_t CFDRMDF9_13;
  volatile uint32_t CFDRMDF9_14;
  volatile uint32_t CFDRMDF9_15;
  volatile uint32_t CFDRMID10;
  volatile uint32_t CFDRMPTR10;
  volatile uint32_t CFDRMFDSTS10;
  volatile uint32_t CFDRMDF10_0;
  volatile uint32_t CFDRMDF10_1;
  volatile uint32_t CFDRMDF10_2;
  volatile uint32_t CFDRMDF10_3;
  volatile uint32_t CFDRMDF10_4;
  volatile uint32_t CFDRMDF10_5;
  volatile uint32_t CFDRMDF10_6;
  volatile uint32_t CFDRMDF10_7;
  volatile uint32_t CFDRMDF10_8;
  volatile uint32_t CFDRMDF10_9;
  volatile uint32_t CFDRMDF10_10;
  volatile uint32_t CFDRMDF10_11;
  volatile uint32_t CFDRMDF10_12;
  volatile uint32_t CFDRMDF10_13;
  volatile uint32_t CFDRMDF10_14;
  volatile uint32_t CFDRMDF10_15;
  volatile uint32_t CFDRMID11;
  volatile uint32_t CFDRMPTR11;
  volatile uint32_t CFDRMFDSTS11;
  volatile uint32_t CFDRMDF11_0;
  volatile uint32_t CFDRMDF11_1;
  volatile uint32_t CFDRMDF11_2;
  volatile uint32_t CFDRMDF11_3;
  volatile uint32_t CFDRMDF11_4;
  volatile uint32_t CFDRMDF11_5;
  volatile uint32_t CFDRMDF11_6;
  volatile uint32_t CFDRMDF11_7;
  volatile uint32_t CFDRMDF11_8;
  volatile uint32_t CFDRMDF11_9;
  volatile uint32_t CFDRMDF11_10;
  volatile uint32_t CFDRMDF11_11;
  volatile uint32_t CFDRMDF11_12;
  volatile uint32_t CFDRMDF11_13;
  volatile uint32_t CFDRMDF11_14;
  volatile uint32_t CFDRMDF11_15;
  volatile uint32_t CFDRMID12;
  volatile uint32_t CFDRMPTR12;
  volatile uint32_t CFDRMFDSTS12;
  volatile uint32_t CFDRMDF12_0;
  volatile uint32_t CFDRMDF12_1;
  volatile uint32_t CFDRMDF12_2;
  volatile uint32_t CFDRMDF12_3;
  volatile uint32_t CFDRMDF12_4;
  volatile uint32_t CFDRMDF12_5;
  volatile uint32_t CFDRMDF12_6;
  volatile uint32_t CFDRMDF12_7;
  volatile uint32_t CFDRMDF12_8;
  volatile uint32_t CFDRMDF12_9;
  volatile uint32_t CFDRMDF12_10;
  volatile uint32_t CFDRMDF12_11;
  volatile uint32_t CFDRMDF12_12;
  volatile uint32_t CFDRMDF12_13;
  volatile uint32_t CFDRMDF12_14;
  volatile uint32_t CFDRMDF12_15;
  volatile uint32_t CFDRMID13;
  volatile uint32_t CFDRMPTR13;
  volatile uint32_t CFDRMFDSTS13;
  volatile uint32_t CFDRMDF13_0;
  volatile uint32_t CFDRMDF13_1;
  volatile uint32_t CFDRMDF13_2;
  volatile uint32_t CFDRMDF13_3;
  volatile uint32_t CFDRMDF13_4;
  volatile uint32_t CFDRMDF13_5;
  volatile uint32_t CFDRMDF13_6;
  volatile uint32_t CFDRMDF13_7;
  volatile uint32_t CFDRMDF13_8;
  volatile uint32_t CFDRMDF13_9;
  volatile uint32_t CFDRMDF13_10;
  volatile uint32_t CFDRMDF13_11;
  volatile uint32_t CFDRMDF13_12;
  volatile uint32_t CFDRMDF13_13;
  volatile uint32_t CFDRMDF13_14;
  volatile uint32_t CFDRMDF13_15;
  volatile uint32_t CFDRMID14;
  volatile uint32_t CFDRMPTR14;
  volatile uint32_t CFDRMFDSTS14;
  volatile uint32_t CFDRMDF14_0;
  volatile uint32_t CFDRMDF14_1;
  volatile uint32_t CFDRMDF14_2;
  volatile uint32_t CFDRMDF14_3;
  volatile uint32_t CFDRMDF14_4;
  volatile uint32_t CFDRMDF14_5;
  volatile uint32_t CFDRMDF14_6;
  volatile uint32_t CFDRMDF14_7;
  volatile uint32_t CFDRMDF14_8;
  volatile uint32_t CFDRMDF14_9;
  volatile uint32_t CFDRMDF14_10;
  volatile uint32_t CFDRMDF14_11;
  volatile uint32_t CFDRMDF14_12;
  volatile uint32_t CFDRMDF14_13;
  volatile uint32_t CFDRMDF14_14;
  volatile uint32_t CFDRMDF14_15;
  volatile uint32_t CFDRMID15;
  volatile uint32_t CFDRMPTR15;
  volatile uint32_t CFDRMFDSTS15;
  volatile uint32_t CFDRMDF15_0;
  volatile uint32_t CFDRMDF15_1;
  volatile uint32_t CFDRMDF15_2;
  volatile uint32_t CFDRMDF15_3;
  volatile uint32_t CFDRMDF15_4;
  volatile uint32_t CFDRMDF15_5;
  volatile uint32_t CFDRMDF15_6;
  volatile uint32_t CFDRMDF15_7;
  volatile uint32_t CFDRMDF15_8;
  volatile uint32_t CFDRMDF15_9;
  volatile uint32_t CFDRMDF15_10;
  volatile uint32_t CFDRMDF15_11;
  volatile uint32_t CFDRMDF15_12;
  volatile uint32_t CFDRMDF15_13;
  volatile uint32_t CFDRMDF15_14;
  volatile uint32_t CFDRMDF15_15;
  volatile uint32_t RESERVED_F80[104];
  volatile uint32_t CFDRMID16;
  volatile uint32_t CFDRMPTR16;
  volatile uint32_t CFDRMFDSTS16;
  volatile uint32_t CFDRMDF16_0;
  volatile uint32_t CFDRMDF16_1;
  volatile uint32_t CFDRMDF16_2;
  volatile uint32_t CFDRMDF16_3;
  volatile uint32_t CFDRMDF16_4;
  volatile uint32_t CFDRMDF16_5;
  volatile uint32_t CFDRMDF16_6;
  volatile uint32_t CFDRMDF16_7;
  volatile uint32_t CFDRMDF16_8;
  volatile uint32_t CFDRMDF16_9;
  volatile uint32_t CFDRMDF16_10;
  volatile uint32_t CFDRMDF16_11;
  volatile uint32_t CFDRMDF16_12;
  volatile uint32_t CFDRMDF16_13;
  volatile uint32_t CFDRMDF16_14;
  volatile uint32_t CFDRMDF16_15;
  volatile uint32_t CFDRMID17;
  volatile uint32_t CFDRMPTR17;
  volatile uint32_t CFDRMFDSTS17;
  volatile uint32_t CFDRMDF17_0;
  volatile uint32_t CFDRMDF17_1;
  volatile uint32_t CFDRMDF17_2;
  volatile uint32_t CFDRMDF17_3;
  volatile uint32_t CFDRMDF17_4;
  volatile uint32_t CFDRMDF17_5;
  volatile uint32_t CFDRMDF17_6;
  volatile uint32_t CFDRMDF17_7;
  volatile uint32_t CFDRMDF17_8;
  volatile uint32_t CFDRMDF17_9;
  volatile uint32_t CFDRMDF17_10;
  volatile uint32_t CFDRMDF17_11;
  volatile uint32_t CFDRMDF17_12;
  volatile uint32_t CFDRMDF17_13;
  volatile uint32_t CFDRMDF17_14;
  volatile uint32_t CFDRMDF17_15;
  volatile uint32_t CFDRMID18;
  volatile uint32_t CFDRMPTR18;
  volatile uint32_t CFDRMFDSTS18;
  volatile uint32_t CFDRMDF18_0;
  volatile uint32_t CFDRMDF18_1;
  volatile uint32_t CFDRMDF18_2;
  volatile uint32_t CFDRMDF18_3;
  volatile uint32_t CFDRMDF18_4;
  volatile uint32_t CFDRMDF18_5;
  volatile uint32_t CFDRMDF18_6;
  volatile uint32_t CFDRMDF18_7;
  volatile uint32_t CFDRMDF18_8;
  volatile uint32_t CFDRMDF18_9;
  volatile uint32_t CFDRMDF18_10;
  volatile uint32_t CFDRMDF18_11;
  volatile uint32_t CFDRMDF18_12;
  volatile uint32_t CFDRMDF18_13;
  volatile uint32_t CFDRMDF18_14;
  volatile uint32_t CFDRMDF18_15;
  volatile uint32_t CFDRMID19;
  volatile uint32_t CFDRMPTR19;
  volatile uint32_t CFDRMFDSTS19;
  volatile uint32_t CFDRMDF19_0;
  volatile uint32_t CFDRMDF19_1;
  volatile uint32_t CFDRMDF19_2;
  volatile uint32_t CFDRMDF19_3;
  volatile uint32_t CFDRMDF19_4;
  volatile uint32_t CFDRMDF19_5;
  volatile uint32_t CFDRMDF19_6;
  volatile uint32_t CFDRMDF19_7;
  volatile uint32_t CFDRMDF19_8;
  volatile uint32_t CFDRMDF19_9;
  volatile uint32_t CFDRMDF19_10;
  volatile uint32_t CFDRMDF19_11;
  volatile uint32_t CFDRMDF19_12;
  volatile uint32_t CFDRMDF19_13;
  volatile uint32_t CFDRMDF19_14;
  volatile uint32_t CFDRMDF19_15;
  volatile uint32_t CFDRMID20;
  volatile uint32_t CFDRMPTR20;
  volatile uint32_t CFDRMFDSTS20;
  volatile uint32_t CFDRMDF20_0;
  volatile uint32_t CFDRMDF20_1;
  volatile uint32_t CFDRMDF20_2;
  volatile uint32_t CFDRMDF20_3;
  volatile uint32_t CFDRMDF20_4;
  volatile uint32_t CFDRMDF20_5;
  volatile uint32_t CFDRMDF20_6;
  volatile uint32_t CFDRMDF20_7;
  volatile uint32_t CFDRMDF20_8;
  volatile uint32_t CFDRMDF20_9;
  volatile uint32_t CFDRMDF20_10;
  volatile uint32_t CFDRMDF20_11;
  volatile uint32_t CFDRMDF20_12;
  volatile uint32_t CFDRMDF20_13;
  volatile uint32_t CFDRMDF20_14;
  volatile uint32_t CFDRMDF20_15;
  volatile uint32_t CFDRMID21;
  volatile uint32_t CFDRMPTR21;
  volatile uint32_t CFDRMFDSTS21;
  volatile uint32_t CFDRMDF21_0;
  volatile uint32_t CFDRMDF21_1;
  volatile uint32_t CFDRMDF21_2;
  volatile uint32_t CFDRMDF21_3;
  volatile uint32_t CFDRMDF21_4;
  volatile uint32_t CFDRMDF21_5;
  volatile uint32_t CFDRMDF21_6;
  volatile uint32_t CFDRMDF21_7;
  volatile uint32_t CFDRMDF21_8;
  volatile uint32_t CFDRMDF21_9;
  volatile uint32_t CFDRMDF21_10;
  volatile uint32_t CFDRMDF21_11;
  volatile uint32_t CFDRMDF21_12;
  volatile uint32_t CFDRMDF21_13;
  volatile uint32_t CFDRMDF21_14;
  volatile uint32_t CFDRMDF21_15;
  volatile uint32_t CFDRMID22;
  volatile uint32_t CFDRMPTR22;
  volatile uint32_t CFDRMFDSTS22;
  volatile uint32_t CFDRMDF22_0;
  volatile uint32_t CFDRMDF22_1;
  volatile uint32_t CFDRMDF22_2;
  volatile uint32_t CFDRMDF22_3;
  volatile uint32_t CFDRMDF22_4;
  volatile uint32_t CFDRMDF22_5;
  volatile uint32_t CFDRMDF22_6;
  volatile uint32_t CFDRMDF22_7;
  volatile uint32_t CFDRMDF22_8;
  volatile uint32_t CFDRMDF22_9;
  volatile uint32_t CFDRMDF22_10;
  volatile uint32_t CFDRMDF22_11;
  volatile uint32_t CFDRMDF22_12;
  volatile uint32_t CFDRMDF22_13;
  volatile uint32_t CFDRMDF22_14;
  volatile uint32_t CFDRMDF22_15;
  volatile uint32_t CFDRMID23;
  volatile uint32_t CFDRMPTR23;
  volatile uint32_t CFDRMFDSTS23;
  volatile uint32_t CFDRMDF23_0;
  volatile uint32_t CFDRMDF23_1;
  volatile uint32_t CFDRMDF23_2;
  volatile uint32_t CFDRMDF23_3;
  volatile uint32_t CFDRMDF23_4;
  volatile uint32_t CFDRMDF23_5;
  volatile uint32_t CFDRMDF23_6;
  volatile uint32_t CFDRMDF23_7;
  volatile uint32_t CFDRMDF23_8;
  volatile uint32_t CFDRMDF23_9;
  volatile uint32_t CFDRMDF23_10;
  volatile uint32_t CFDRMDF23_11;
  volatile uint32_t CFDRMDF23_12;
  volatile uint32_t CFDRMDF23_13;
  volatile uint32_t CFDRMDF23_14;
  volatile uint32_t CFDRMDF23_15;
  volatile uint32_t RESERVED_1380[104];
  volatile uint32_t CFDRMID24;
  volatile uint32_t CFDRMPTR24;
  volatile uint32_t CFDRMFDSTS24;
  volatile uint32_t CFDRMDF24_0;
  volatile uint32_t CFDRMDF24_1;
  volatile uint32_t CFDRMDF24_2;
  volatile uint32_t CFDRMDF24_3;
  volatile uint32_t CFDRMDF24_4;
  volatile uint32_t CFDRMDF24_5;
  volatile uint32_t CFDRMDF24_6;
  volatile uint32_t CFDRMDF24_7;
  volatile uint32_t CFDRMDF24_8;
  volatile uint32_t CFDRMDF24_9;
  volatile uint32_t CFDRMDF24_10;
  volatile uint32_t CFDRMDF24_11;
  volatile uint32_t CFDRMDF24_12;
  volatile uint32_t CFDRMDF24_13;
  volatile uint32_t CFDRMDF24_14;
  volatile uint32_t CFDRMDF24_15;
  volatile uint32_t CFDRMID25;
  volatile uint32_t CFDRMPTR25;
  volatile uint32_t CFDRMFDSTS25;
  volatile uint32_t CFDRMDF25_0;
  volatile uint32_t CFDRMDF25_1;
  volatile uint32_t CFDRMDF25_2;
  volatile uint32_t CFDRMDF25_3;
  volatile uint32_t CFDRMDF25_4;
  volatile uint32_t CFDRMDF25_5;
  volatile uint32_t CFDRMDF25_6;
  volatile uint32_t CFDRMDF25_7;
  volatile uint32_t CFDRMDF25_8;
  volatile uint32_t CFDRMDF25_9;
  volatile uint32_t CFDRMDF25_10;
  volatile uint32_t CFDRMDF25_11;
  volatile uint32_t CFDRMDF25_12;
  volatile uint32_t CFDRMDF25_13;
  volatile uint32_t CFDRMDF25_14;
  volatile uint32_t CFDRMDF25_15;
  volatile uint32_t CFDRMID26;
  volatile uint32_t CFDRMPTR26;
  volatile uint32_t CFDRMFDSTS26;
  volatile uint32_t CFDRMDF26_0;
  volatile uint32_t CFDRMDF26_1;
  volatile uint32_t CFDRMDF26_2;
  volatile uint32_t CFDRMDF26_3;
  volatile uint32_t CFDRMDF26_4;
  volatile uint32_t CFDRMDF26_5;
  volatile uint32_t CFDRMDF26_6;
  volatile uint32_t CFDRMDF26_7;
  volatile uint32_t CFDRMDF26_8;
  volatile uint32_t CFDRMDF26_9;
  volatile uint32_t CFDRMDF26_10;
  volatile uint32_t CFDRMDF26_11;
  volatile uint32_t CFDRMDF26_12;
  volatile uint32_t CFDRMDF26_13;
  volatile uint32_t CFDRMDF26_14;
  volatile uint32_t CFDRMDF26_15;
  volatile uint32_t CFDRMID27;
  volatile uint32_t CFDRMPTR27;
  volatile uint32_t CFDRMFDSTS27;
  volatile uint32_t CFDRMDF27_0;
  volatile uint32_t CFDRMDF27_1;
  volatile uint32_t CFDRMDF27_2;
  volatile uint32_t CFDRMDF27_3;
  volatile uint32_t CFDRMDF27_4;
  volatile uint32_t CFDRMDF27_5;
  volatile uint32_t CFDRMDF27_6;
  volatile uint32_t CFDRMDF27_7;
  volatile uint32_t CFDRMDF27_8;
  volatile uint32_t CFDRMDF27_9;
  volatile uint32_t CFDRMDF27_10;
  volatile uint32_t CFDRMDF27_11;
  volatile uint32_t CFDRMDF27_12;
  volatile uint32_t CFDRMDF27_13;
  volatile uint32_t CFDRMDF27_14;
  volatile uint32_t CFDRMDF27_15;
  volatile uint32_t CFDRMID28;
  volatile uint32_t CFDRMPTR28;
  volatile uint32_t CFDRMFDSTS28;
  volatile uint32_t CFDRMDF28_0;
  volatile uint32_t CFDRMDF28_1;
  volatile uint32_t CFDRMDF28_2;
  volatile uint32_t CFDRMDF28_3;
  volatile uint32_t CFDRMDF28_4;
  volatile uint32_t CFDRMDF28_5;
  volatile uint32_t CFDRMDF28_6;
  volatile uint32_t CFDRMDF28_7;
  volatile uint32_t CFDRMDF28_8;
  volatile uint32_t CFDRMDF28_9;
  volatile uint32_t CFDRMDF28_10;
  volatile uint32_t CFDRMDF28_11;
  volatile uint32_t CFDRMDF28_12;
  volatile uint32_t CFDRMDF28_13;
  volatile uint32_t CFDRMDF28_14;
  volatile uint32_t CFDRMDF28_15;
  volatile uint32_t CFDRMID29;
  volatile uint32_t CFDRMPTR29;
  volatile uint32_t CFDRMFDSTS29;
  volatile uint32_t CFDRMDF29_0;
  volatile uint32_t CFDRMDF29_1;
  volatile uint32_t CFDRMDF29_2;
  volatile uint32_t CFDRMDF29_3;
  volatile uint32_t CFDRMDF29_4;
  volatile uint32_t CFDRMDF29_5;
  volatile uint32_t CFDRMDF29_6;
  volatile uint32_t CFDRMDF29_7;
  volatile uint32_t CFDRMDF29_8;
  volatile uint32_t CFDRMDF29_9;
  volatile uint32_t CFDRMDF29_10;
  volatile uint32_t CFDRMDF29_11;
  volatile uint32_t CFDRMDF29_12;
  volatile uint32_t CFDRMDF29_13;
  volatile uint32_t CFDRMDF29_14;
  volatile uint32_t CFDRMDF29_15;
  volatile uint32_t CFDRMID30;
  volatile uint32_t CFDRMPTR30;
  volatile uint32_t CFDRMFDSTS30;
  volatile uint32_t CFDRMDF30_0;
  volatile uint32_t CFDRMDF30_1;
  volatile uint32_t CFDRMDF30_2;
  volatile uint32_t CFDRMDF30_3;
  volatile uint32_t CFDRMDF30_4;
  volatile uint32_t CFDRMDF30_5;
  volatile uint32_t CFDRMDF30_6;
  volatile uint32_t CFDRMDF30_7;
  volatile uint32_t CFDRMDF30_8;
  volatile uint32_t CFDRMDF30_9;
  volatile uint32_t CFDRMDF30_10;
  volatile uint32_t CFDRMDF30_11;
  volatile uint32_t CFDRMDF30_12;
  volatile uint32_t CFDRMDF30_13;
  volatile uint32_t CFDRMDF30_14;
  volatile uint32_t CFDRMDF30_15;
  volatile uint32_t CFDRMID31;
  volatile uint32_t CFDRMPTR31;
  volatile uint32_t CFDRMFDSTS31;
  volatile uint32_t CFDRMDF31_0;
  volatile uint32_t CFDRMDF31_1;
  volatile uint32_t CFDRMDF31_2;
  volatile uint32_t CFDRMDF31_3;
  volatile uint32_t CFDRMDF31_4;
  volatile uint32_t CFDRMDF31_5;
  volatile uint32_t CFDRMDF31_6;
  volatile uint32_t CFDRMDF31_7;
  volatile uint32_t CFDRMDF31_8;
  volatile uint32_t CFDRMDF31_9;
  volatile uint32_t CFDRMDF31_10;
  volatile uint32_t CFDRMDF31_11;
  volatile uint32_t CFDRMDF31_12;
  volatile uint32_t CFDRMDF31_13;
  volatile uint32_t CFDRMDF31_14;
  volatile uint32_t CFDRMDF31_15;
} zl_canfd_b_t;

/* CANFD_B：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CFDTMC0@0x70(8 位)、CFDTMC1@0x71(8 位)、CFDTMC2@0x72(8 位)、CFDTMC3@0x73(8 位)、CFDTMSTS0@0x74(8 位)、CFDTMSTS1@0x75(8 位)、CFDTMSTS2@0x76(8 位)、CFDTMSTS3@0x77(8 位)
 */
#define ZL_CANFD_B ((zl_canfd_b_t *)0x400B0000u)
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
} zl_pscu_t;

#define ZL_PSCU ((zl_pscu_t *)0x400E0000u)
typedef struct {
  volatile uint32_t AGT;
  volatile uint32_t AGTCMA;
  volatile uint32_t AGTCMB;
} zl_agtw0_t;

/* AGTW0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   AGTCR@0xC(8 位)、AGTMR1@0xD(8 位)、AGTMR2@0xE(8 位)、AGTIOC@0x10(8 位)、AGTISR@0x11(8 位)、AGTCMSR@0x12(8 位)、AGTIOSEL@0x13(8 位)
 */
#define ZL_AGTW0 ((zl_agtw0_t *)0x400E8000u)
#define ZL_AGTW1 ((zl_agtw0_t *)0x400E8100u)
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
  volatile uint32_t RESERVED_0;
} zl_sci0_t;

/* SCI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_FIFO@0x4(8 位)、SSR_MANC@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、FTDRHL@0xE(16 位)、TDRHL@0xE(16 位)、TDRHL_MAN@0xE(16 位)、FTDRH@0xE(8 位)、FTDRL@0xF(8 位)、FRDRHL@0x10(16 位)、RDRHL@0x10(16 位)、RDRHL_MAN@0x10(16 位)、FRDRH@0x10(8 位)、FRDRL@0x11(8 位)、MDDR@0x12(8 位)、DCCR@0x13(8 位)、FCR@0x14(16 位)、FDR@0x16(16 位)、LSR@0x18(16 位)、CDR@0x1A(16 位)、SPTR@0x1C(8 位)、ACTR@0x1D(8 位)、MMR@0x20(8 位)、TMPR@0x22(8 位)、RMPR@0x23(8 位)、MESR@0x24(8 位)、MECR@0x25(8 位)
 */
#define ZL_SCI0 ((zl_sci0_t *)0x40118000u)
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
  volatile uint32_t PRTS;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t CECTL;
  volatile uint32_t BCTL;
  volatile uint32_t MSDVAD;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t RSTCTL;
  volatile uint32_t PRSST;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t INST;
  volatile uint32_t INSTE;
  volatile uint32_t INIE;
  volatile uint32_t INSTFC;
  volatile uint32_t RESERVED_40;
  volatile uint32_t DVCT;
  volatile uint32_t RESERVED_48[4];
  volatile uint32_t IBINCTL;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t BFCTL;
  volatile uint32_t SVCTL;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t REFCKCTL;
  volatile uint32_t STDBR;
  volatile uint32_t EXTBR;
  volatile uint32_t BFRECDT;
  volatile uint32_t BAVLCDT;
  volatile uint32_t BIDLCDT;
  volatile uint32_t OUTCTL;
  volatile uint32_t INCTL;
  volatile uint32_t TMOCTL;
  volatile uint32_t RESERVED_94;
  volatile uint32_t WUCTL;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t ACKCTL;
  volatile uint32_t SCSTRCTL;
  volatile uint32_t RESERVED_A8[2];
  volatile uint32_t SCSTLCTL;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t SVTDLG0;
  volatile uint32_t RESERVED_C4[23];
  volatile uint32_t STCTL;
  volatile uint32_t ATCTL;
  volatile uint32_t ATTRG;
  volatile uint32_t ATCCNTE;
  volatile uint32_t RESERVED_130[4];
  volatile uint32_t CNDCTL;
  volatile uint32_t RESERVED_144[3];
  volatile uint32_t NCMDQP;
  volatile uint32_t NRSPQP;
  volatile uint32_t NTDTBP0;
  volatile uint32_t RESERVED_15C[8];
  volatile uint32_t NIBIQP;
  volatile uint32_t NRSQP;
  volatile uint32_t HCMDQP;
  volatile uint32_t HRSPQP;
  volatile uint32_t HTDTBP;
  volatile uint32_t NQTHCTL;
  volatile uint32_t NTBTHCTL0;
  volatile uint32_t RESERVED_198[10];
  volatile uint32_t NRQTHCTL;
  volatile uint32_t HQTHCTL;
  volatile uint32_t HTBTHCTL;
  volatile uint32_t RESERVED_1CC;
  volatile uint32_t BST;
  volatile uint32_t BSTE;
  volatile uint32_t BIE;
  volatile uint32_t BSTFC;
  volatile uint32_t NTST;
  volatile uint32_t NTSTE;
  volatile uint32_t NTIE;
  volatile uint32_t NTSTFC;
  volatile uint32_t RESERVED_1F0[4];
  volatile uint32_t HTST;
  volatile uint32_t HTSTE;
  volatile uint32_t HTIE;
  volatile uint32_t HTSTFC;
  volatile uint32_t BCST;
  volatile uint32_t SVST;
  volatile uint32_t WUST;
  volatile uint32_t MRCCPT;
  volatile uint32_t RESERVED_220;
  volatile uint32_t DATBAS0;
  volatile uint32_t RESERVED_228;
  volatile uint32_t DATBAS1;
  volatile uint32_t RESERVED_230;
  volatile uint32_t DATBAS2;
  volatile uint32_t RESERVED_238;
  volatile uint32_t DATBAS3;
  volatile uint32_t RESERVED_240;
  volatile uint32_t DATBAS4;
  volatile uint32_t RESERVED_248;
  volatile uint32_t DATBAS5;
  volatile uint32_t RESERVED_250;
  volatile uint32_t DATBAS6;
  volatile uint32_t RESERVED_258;
  volatile uint32_t DATBAS7;
  volatile uint32_t RESERVED_260[16];
  volatile uint32_t EXDATBAS;
  volatile uint32_t RESERVED_2A4[3];
  union {
    volatile uint32_t SDATBAS0;
    volatile uint32_t SDATBAS1;
    volatile uint32_t SDATBAS2;
  };
  volatile uint32_t RESERVED_2B4[7];
  volatile uint32_t MSDCT0;
  volatile uint32_t MSDCT1;
  volatile uint32_t MSDCT2;
  volatile uint32_t MSDCT3;
  volatile uint32_t MSDCT4;
  volatile uint32_t MSDCT5;
  volatile uint32_t MSDCT6;
  volatile uint32_t MSDCT7;
  volatile uint32_t RESERVED_2F0[12];
  volatile uint32_t SVDCT;
  volatile uint32_t SDCTPIDL;
  volatile uint32_t SDCTPIDH;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t SVDVAD0;
  volatile uint32_t SVDVAD1;
  volatile uint32_t SVDVAD2;
  volatile uint32_t RESERVED_33C[5];
  volatile uint32_t CSECMD;
  volatile uint32_t CEACTST;
  volatile uint32_t CMWLG;
  volatile uint32_t CMRLG;
  volatile uint32_t CETSTMD;
  volatile uint32_t CGDVST;
  volatile uint32_t CMDSPW;
  volatile uint32_t CMDSPR;
  volatile uint32_t CMDSPT;
  volatile uint32_t CETSM;
  volatile uint32_t CETSS;
  volatile uint32_t RESERVED_37C;
  volatile uint32_t BITCNT;
  volatile uint32_t RESERVED_384[4];
  volatile uint32_t NQSTLV;
  volatile uint32_t NDBSTLV0;
  volatile uint32_t RESERVED_39C[9];
  volatile uint32_t NRSQSTLV;
  volatile uint32_t HQSTLV;
  volatile uint32_t HDBSTLV;
  volatile uint32_t PRSTDBG;
  volatile uint32_t MSERRCNT;
  volatile uint32_t RESERVED_3D4[3];
  volatile uint32_t SC1CPT;
  volatile uint32_t SC2CPT;
} zl_i3c_t;

/* I3C：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   NTDTBP0_BY@0x158(8 位)
 */
#define ZL_I3C ((zl_i3c_t *)0x4011F000u)
typedef struct {
  volatile uint32_t EC710CTL;
  volatile uint32_t RESERVED_4[2];
  volatile uint32_t EC710TED;
  volatile uint32_t EC710EAD0;
} zl_eccmb_t;

/* ECCMB：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   EC710TMC@0x4(16 位)
 */
#define ZL_ECCMB ((zl_eccmb_t *)0x4012F200u)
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
  volatile uint32_t GTITC;
  volatile uint32_t GTCNT;
  volatile uint32_t GTCCRA;
  volatile uint32_t GTCCRB;
  volatile uint32_t GTCCRC;
  volatile uint32_t GTCCRE;
  volatile uint32_t GTCCRD;
  volatile uint32_t GTCCRF;
  volatile uint32_t GTPR;
  volatile uint32_t GTPBR;
  volatile uint32_t GTPDBR;
  volatile uint32_t GTADTRA;
  volatile uint32_t GTADTBRA;
  volatile uint32_t GTADTDBRA;
  volatile uint32_t GTADTRB;
  volatile uint32_t GTADTBRB;
  volatile uint32_t GTADTDBRB;
  volatile uint32_t GTDTCR;
  volatile uint32_t GTDVU;
  volatile uint32_t GTDVD;
  volatile uint32_t GTDBU;
  volatile uint32_t GTDBD;
  volatile uint32_t GTSOS;
  volatile uint32_t GTSOTR;
  volatile uint32_t GTADSMR;
  volatile uint32_t RESERVED_A8[4];
  volatile uint32_t GTICLF;
  volatile uint32_t GTPC;
  volatile uint32_t RESERVED_C0[4];
  volatile uint32_t GTSECSR;
  volatile uint32_t GTSECR;
} zl_gpt16e0_t;

#define ZL_GPT16E0 ((zl_gpt16e0_t *)0x40169000u)
#define ZL_GPT16E1 ((zl_gpt16e0_t *)0x40169100u)
#define ZL_GPT16E2 ((zl_gpt16e0_t *)0x40169200u)
#define ZL_GPT16E3 ((zl_gpt16e0_t *)0x40169300u)
#define ZL_GPT16E4 ((zl_gpt16e0_t *)0x40169400u)
#define ZL_GPT16E5 ((zl_gpt16e0_t *)0x40169500u)
typedef struct {
  volatile uint32_t OPSCR;
} zl_gpt_ops_t;

#define ZL_GPT_OPS ((zl_gpt_ops_t *)0x40169A00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_adc120_t;

/* ADC120：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ADCSR@0x0(16 位)、ADANSA0@0x4(16 位)、ADANSA1@0x6(16 位)、ADADS0@0x8(16 位)、ADADS1@0xA(16 位)、ADADC@0xC(8 位)、ADCER@0xE(16 位)、ADSTRGR@0x10(16 位)、ADEXICR@0x12(16 位)、ADANSB0@0x14(16 位)、ADANSB1@0x16(16 位)、ADDBLDR@0x18(16 位)、ADTSDR@0x1A(16 位)、ADOCDR@0x1C(16 位)、ADRD@0x1E(16 位)、ADDR0@0x20(16 位)、ADDR1@0x22(16 位)、ADDR2@0x24(16 位)、ADDR4@0x28(16 位)、ADDR5@0x2A(16 位)、ADDR6@0x2C(16 位)、ADDR7@0x2E(16 位)、ADDR8@0x30(16 位)、ADDR11@0x36(16 位)、ADDR12@0x38(16 位)、ADDR13@0x3A(16 位)、ADDR16@0x40(16 位)、ADDISCR@0x7A(8 位)、ADGSPCR@0x80(16 位)、ADDBLDRA@0x84(16 位)、ADDBLDRB@0x86(16 位)、ADWINMON@0x8C(8 位)、ADCMPCR@0x90(16 位)、ADCMPANSER@0x92(8 位)、ADCMPLER@0x93(8 位)、ADCMPANSR0@0x94(16 位)、ADCMPANSR1@0x96(16 位)、ADCMPLR0@0x98(16 位)、ADCMPLR1@0x9A(16 位)、ADCMPDR0@0x9C(16 位)、ADCMPDR1@0x9E(16 位)、ADCMPSR0@0xA0(16 位)、ADCMPSR1@0xA2(16 位)、ADCMPSER@0xA4(8 位)、ADCMPBNSR@0xA6(8 位)、ADWINLLB@0xA8(16 位)、ADWINULB@0xAA(16 位)、ADCMPBSR@0xAC(8 位)、ADBUF0@0xB0(16 位)、ADBUF1@0xB2(16 位)、ADBUF2@0xB4(16 位)、ADBUF3@0xB6(16 位)、ADBUF4@0xB8(16 位)、ADBUF5@0xBA(16 位)、ADBUF6@0xBC(16 位)、ADBUF7@0xBE(16 位)、ADBUF8@0xC0(16 位)、ADBUF9@0xC2(16 位)、ADBUF10@0xC4(16 位)、ADBUF11@0xC6(16 位)、ADBUF12@0xC8(16 位)、ADBUF13@0xCA(16 位)、ADBUF14@0xCC(16 位)、ADBUF15@0xCE(16 位)、ADBUFEN@0xD0(8 位)、ADBUFPTR@0xD2(8 位)、ADSSTRL@0xDD(8 位)、ADSSTRT@0xDE(8 位)、ADSSTRO@0xDF(8 位)、ADSSTR0@0xE0(8 位)、ADSSTR1@0xE1(8 位)、ADSSTR2@0xE2(8 位)、ADSSTR4@0xE4(8 位)、ADSSTR5@0xE5(8 位)、ADSSTR6@0xE6(8 位)、ADSSTR7@0xE7(8 位)、ADSSTR8@0xE8(8 位)、ADSSTR11@0xEB(8 位)、ADSSTR12@0xEC(8 位)、ADSSTR13@0xED(8 位)
 */
#define ZL_ADC120 ((zl_adc120_t *)0x40170000u)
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
   FASTAT@0x10(8 位)、FAEINT@0x14(8 位)、FRDYIE@0x18(8 位)、FMEPROT@0x44(16 位)、FBPROT1@0x7C(16 位)、FENTRYR@0x84(16 位)、FSUINITR@0x8C(16 位)、FCMDR@0xA0(16 位)、FBCCNT@0xD0(8 位)、FBCSTAT@0xD4(8 位)、FCPSR@0xE0(16 位)、FPCKAR@0xE4(16 位)、FSUACR@0xE8(16 位)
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
