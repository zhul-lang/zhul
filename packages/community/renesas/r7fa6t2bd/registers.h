/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：R7FA6T2BD（CPU CM33，优先级位宽 4） */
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
   PARIOAD@0x0(8 位)、SRAMPRCR@0x4(8 位)、ECCMODE@0xC0(8 位)、ECC2STS@0xC1(8 位)、ECC1STSEN@0xC2(8 位)、ECC1STS@0xC3(8 位)、ECCPRCR@0xC4(8 位)、ECCPRCR2@0xD0(8 位)、ECCETST@0xD4(8 位)、ECCOAD@0xD8(8 位)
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
   BUSSCNTFHBIU@0x1100(16 位)、BUSSCNTFLBIU@0x1104(16 位)、BUSSCNTS0BIU@0x1110(16 位)、BUSSCNTPSBIU@0x1120(16 位)、BUSSCNTPLBIU@0x1130(16 位)、BUSSCNTPHBIU@0x1134(16 位)、BUS1ERRRW@0x1804(8 位)、BUS2ERRRW@0x1814(8 位)、BUS3ERRRW@0x1824(8 位)、BTZF1ERRRW@0x1904(8 位)、BTZF2ERRRW@0x1914(8 位)、BTZF3ERRRW@0x1924(8 位)、BUS1ERRSTAT@0x1A00(8 位)、BUS1ERRCLR@0x1A08(8 位)、BUS2ERRSTAT@0x1A10(8 位)、BUS2ERRCLR@0x1A18(8 位)、BUS3ERRSTAT@0x1A20(8 位)、DMACDTCERRSTAT@0x1A24(8 位)、BUS3ERRCLR@0x1A28(8 位)、DMACDTCERRCLR@0x1A2C(8 位)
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
  volatile uint32_t RESERVED_1A4[55];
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
  volatile uint32_t ICUSARE;
  volatile uint32_t RESERVED_54[7];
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
   SBYCR@0xC(16 位)、SCKSCR@0x26(8 位)、PLLCCR@0x28(16 位)、PLLCR@0x2A(8 位)、MOSCCR@0x32(8 位)、HOCOCR@0x36(8 位)、MOCOCR@0x38(8 位)、OSCSF@0x3C(8 位)、CKOCR@0x3E(8 位)、TRCKCR@0x3F(8 位)、OSTDCR@0x40(8 位)、OSTDSR@0x41(8 位)、PLL2CCR@0x48(16 位)、PLL2CR@0x4A(8 位)、MOCOUTCR@0x61(8 位)、HOCOUTCR@0x62(8 位)、SCISPICKDIVCR@0x6D(8 位)、CANFDCKDIVCR@0x6E(8 位)、GPTCKDIVCR@0x6F(8 位)、IICCKDIVCR@0x70(8 位)、SCISPICKCR@0x75(8 位)、CANFDCKCR@0x76(8 位)、GPTCKCR@0x77(8 位)、IICCKCR@0x78(8 位)、SNZCR@0x92(8 位)、SNZEDCR0@0x94(8 位)、OPCCR@0xA0(8 位)、MOSCWTCR@0xA2(8 位)、RSTSR1@0xC0(16 位)、LVD1CR1@0xE0(8 位)、LVD1SR@0xE1(8 位)、LVD2CR1@0xE2(8 位)、LVD2SR@0xE3(8 位)、PRCR@0x3FE(16 位)、DPSBYCR@0x400(8 位)、DPSWCR@0x401(8 位)、DPSIER0@0x402(8 位)、DPSIER1@0x403(8 位)、DPSIER2@0x404(8 位)、DPSIFR0@0x406(8 位)、DPSIFR1@0x407(8 位)、DPSIFR2@0x408(8 位)、DPSIEGR0@0x40A(8 位)、DPSIEGR1@0x40B(8 位)、DPSIEGR2@0x40C(8 位)、SYOCDCR@0x40E(8 位)、RSTSR0@0x410(8 位)、RSTSR2@0x411(8 位)、MOMCR@0x413(8 位)、FWEPROR@0x416(8 位)、LVD1CMPCR@0x417(8 位)、LVD2CMPCR@0x418(8 位)、LVD1CR0@0x41A(8 位)、LVD2CR0@0x41B(8 位)、LOCOCR@0x490(8 位)、LOCOUTCR@0x492(8 位)
 */
#define ZL_SYSC ((zl_sysc_t *)0x4001E000u)
typedef struct {
  volatile uint32_t PCNTR1;
  volatile uint32_t PCNTR2;
  volatile uint32_t PCNTR3;
} zl_port0_t;

/* PORT0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PDR@0x0(16 位)、PODR@0x2(16 位)、PIDR@0x4(16 位)、POSR@0x8(16 位)、PORR@0xA(16 位)
 */
#define ZL_PORT0 ((zl_port0_t *)0x4001F000u)
#define ZL_PORT2 ((zl_port0_t *)0x4001F040u)
#define ZL_PORTA ((zl_port0_t *)0x4001F140u)
typedef struct {
  volatile uint32_t PCNTR1;
  volatile uint32_t PCNTR2;
  volatile uint32_t PCNTR3;
  volatile uint32_t PCNTR4;
} zl_portb_t;

/* PORTB：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PDR@0x0(16 位)、PODR@0x2(16 位)、PIDR@0x4(16 位)、EIDR@0x6(16 位)、POSR@0x8(16 位)、PORR@0xA(16 位)、EOSR@0xC(16 位)、EORR@0xE(16 位)
 */
#define ZL_PORTB ((zl_portb_t *)0x4001F160u)
#define ZL_PORTC ((zl_portb_t *)0x4001F180u)
#define ZL_PORTD ((zl_portb_t *)0x4001F1A0u)
#define ZL_PORTE ((zl_portb_t *)0x4001F1C0u)
typedef struct {
  volatile uint32_t P000PFS;
  volatile uint32_t P001PFS;
  volatile uint32_t P002PFS;
  volatile uint32_t RESERVED_C[30];
  volatile uint32_t P201PFS;
  volatile uint32_t RESERVED_88[126];
  volatile uint32_t PA00PFS;
  volatile uint32_t PA01PFS;
  volatile uint32_t PA02PFS;
  volatile uint32_t PA03PFS;
  volatile uint32_t PA04PFS;
  volatile uint32_t PA05PFS;
  volatile uint32_t PA06PFS;
  volatile uint32_t PA07PFS;
  volatile uint32_t PA08PFS;
  volatile uint32_t PA09PFS;
  volatile uint32_t PA10PFS;
  volatile uint32_t PA11PFS;
  volatile uint32_t PA12PFS;
  volatile uint32_t PA13PFS;
  volatile uint32_t PA14PFS;
  volatile uint32_t PA15PFS;
  volatile uint32_t PB00PFS;
  volatile uint32_t PB01PFS;
  volatile uint32_t PB02PFS;
  volatile uint32_t PB03PFS;
  volatile uint32_t PB04PFS;
  volatile uint32_t PB05PFS;
  volatile uint32_t PB06PFS;
  volatile uint32_t PB07PFS;
  volatile uint32_t PB08PFS;
  volatile uint32_t PB09PFS;
  volatile uint32_t PB10PFS;
  volatile uint32_t RESERVED_2EC;
  volatile uint32_t PB12PFS;
  volatile uint32_t PB13PFS;
  volatile uint32_t PB14PFS;
  volatile uint32_t PB15PFS;
  volatile uint32_t PC00PFS;
  volatile uint32_t PC01PFS;
  volatile uint32_t PC02PFS;
  volatile uint32_t PC03PFS;
  volatile uint32_t PC04PFS;
  volatile uint32_t PC05PFS;
  volatile uint32_t PC06PFS;
  volatile uint32_t PC07PFS;
  volatile uint32_t PC08PFS;
  volatile uint32_t PC09PFS;
  volatile uint32_t PC10PFS;
  volatile uint32_t PC11PFS;
  volatile uint32_t PC12PFS;
  volatile uint32_t PC13PFS;
  volatile uint32_t PC14PFS;
  volatile uint32_t PC15PFS;
  volatile uint32_t PD00PFS;
  volatile uint32_t PD01PFS;
  volatile uint32_t PD02PFS;
  volatile uint32_t PD03PFS;
  volatile uint32_t PD04PFS;
  volatile uint32_t PD05PFS;
  volatile uint32_t PD06PFS;
  volatile uint32_t PD07PFS;
  volatile uint32_t PD08PFS;
  volatile uint32_t PD09PFS;
  volatile uint32_t PD10PFS;
  volatile uint32_t PD11PFS;
  volatile uint32_t PD12PFS;
  volatile uint32_t PD13PFS;
  volatile uint32_t PD14PFS;
  volatile uint32_t PD15PFS;
  volatile uint32_t PE00PFS;
  volatile uint32_t PE01PFS;
  volatile uint32_t PE02PFS;
  volatile uint32_t PE03PFS;
  volatile uint32_t PE04PFS;
  volatile uint32_t PE05PFS;
  volatile uint32_t PE06PFS;
  volatile uint32_t RESERVED_39C;
  volatile uint32_t PE08PFS;
  volatile uint32_t PE09PFS;
  volatile uint32_t PE10PFS;
  volatile uint32_t PE11PFS;
  volatile uint32_t PE12PFS;
  volatile uint32_t PE13PFS;
  volatile uint32_t PE14PFS;
  volatile uint32_t PE15PFS;
} zl_pfs_b_t;

/* PFS_B：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   P000PFS_HA@0x0(16 位)、P000PFS_BY@0x0(8 位)、P001PFS_HA@0x4(16 位)、P001PFS_BY@0x4(8 位)、P002PFS_HA@0x8(16 位)、P002PFS_BY@0x8(8 位)、P201PFS_HA@0x84(16 位)、P201PFS_BY@0x84(8 位)、PA00PFS_HA@0x280(16 位)、PA00PFS_BY@0x280(8 位)、PA01PFS_HA@0x284(16 位)、PA01PFS_BY@0x284(8 位)、PA02PFS_HA@0x288(16 位)、PA02PFS_BY@0x288(8 位)、PA03PFS_HA@0x28C(16 位)、PA03PFS_BY@0x28C(8 位)、PA04PFS_HA@0x290(16 位)、PA04PFS_BY@0x290(8 位)、PA05PFS_HA@0x294(16 位)、PA05PFS_BY@0x294(8 位)、PA06PFS_HA@0x298(16 位)、PA06PFS_BY@0x298(8 位)、PA07PFS_HA@0x29C(16 位)、PA07PFS_BY@0x29C(8 位)、PA08PFS_HA@0x2A0(16 位)、PA08PFS_BY@0x2A0(8 位)、PA09PFS_HA@0x2A4(16 位)、PA09PFS_BY@0x2A4(8 位)、PA10PFS_HA@0x2A8(16 位)、PA10PFS_BY@0x2A8(8 位)、PA11PFS_HA@0x2AC(16 位)、PA11PFS_BY@0x2AC(8 位)、PA12PFS_HA@0x2B0(16 位)、PA12PFS_BY@0x2B0(8 位)、PA13PFS_HA@0x2B4(16 位)、PA13PFS_BY@0x2B4(8 位)、PA14PFS_HA@0x2B8(16 位)、PA14PFS_BY@0x2B8(8 位)、PA15PFS_HA@0x2BC(16 位)、PA15PFS_BY@0x2BC(8 位)、PB00PFS_HA@0x2C0(16 位)、PB00PFS_BY@0x2C0(8 位)、PB01PFS_HA@0x2C4(16 位)、PB01PFS_BY@0x2C4(8 位)、PB02PFS_HA@0x2C8(16 位)、PB02PFS_BY@0x2C8(8 位)、PB03PFS_HA@0x2CC(16 位)、PB03PFS_BY@0x2CC(8 位)、PB04PFS_HA@0x2D0(16 位)、PB04PFS_BY@0x2D0(8 位)、PB05PFS_HA@0x2D4(16 位)、PB05PFS_BY@0x2D4(8 位)、PB06PFS_HA@0x2D8(16 位)、PB06PFS_BY@0x2D8(8 位)、PB07PFS_HA@0x2DC(16 位)、PB07PFS_BY@0x2DC(8 位)、PB08PFS_HA@0x2E0(16 位)、PB08PFS_BY@0x2E0(8 位)、PB09PFS_HA@0x2E4(16 位)、PB09PFS_BY@0x2E4(8 位)、PB10PFS_HA@0x2E8(16 位)、PB10PFS_BY@0x2E8(8 位)、PB12PFS_HA@0x2F0(16 位)、PB12PFS_BY@0x2F0(8 位)、PB13PFS_HA@0x2F4(16 位)、PB13PFS_BY@0x2F4(8 位)、PB14PFS_HA@0x2F8(16 位)、PB14PFS_BY@0x2F8(8 位)、PB15PFS_HA@0x2FC(16 位)、PB15PFS_BY@0x2FC(8 位)、PC00PFS_HA@0x300(16 位)、PC00PFS_BY@0x300(8 位)、PC01PFS_HA@0x304(16 位)、PC01PFS_BY@0x304(8 位)、PC02PFS_HA@0x308(16 位)、PC02PFS_BY@0x308(8 位)、PC03PFS_HA@0x30C(16 位)、PC03PFS_BY@0x30C(8 位)、PC04PFS_HA@0x310(16 位)、PC04PFS_BY@0x310(8 位)、PC05PFS_HA@0x314(16 位)、PC05PFS_BY@0x314(8 位)、PC06PFS_HA@0x318(16 位)、PC06PFS_BY@0x318(8 位)、PC07PFS_HA@0x31C(16 位)、PC07PFS_BY@0x31C(8 位)、PC08PFS_HA@0x320(16 位)、PC08PFS_BY@0x320(8 位)、PC09PFS_HA@0x324(16 位)、PC09PFS_BY@0x324(8 位)、PC10PFS_HA@0x328(16 位)、PC10PFS_BY@0x328(8 位)、PC11PFS_HA@0x32C(16 位)、PC11PFS_BY@0x32C(8 位)、PC12PFS_HA@0x330(16 位)、PC12PFS_BY@0x330(8 位)、PC13PFS_HA@0x334(16 位)、PC13PFS_BY@0x334(8 位)、PC14PFS_HA@0x338(16 位)、PC14PFS_BY@0x338(8 位)、PC15PFS_HA@0x33C(16 位)、PC15PFS_BY@0x33C(8 位)、PD00PFS_HA@0x340(16 位)、PD00PFS_BY@0x340(8 位)、PD01PFS_HA@0x344(16 位)、PD01PFS_BY@0x344(8 位)、PD02PFS_HA@0x348(16 位)、PD02PFS_BY@0x348(8 位)、PD03PFS_HA@0x34C(16 位)、PD03PFS_BY@0x34C(8 位)、PD04PFS_HA@0x350(16 位)、PD04PFS_BY@0x350(8 位)、PD05PFS_HA@0x354(16 位)、PD05PFS_BY@0x354(8 位)、PD06PFS_HA@0x358(16 位)、PD06PFS_BY@0x358(8 位)、PD07PFS_HA@0x35C(16 位)、PD07PFS_BY@0x35C(8 位)、PD08PFS_HA@0x360(16 位)、PD08PFS_BY@0x360(8 位)、PD09PFS_HA@0x364(16 位)、PD09PFS_BY@0x364(8 位)、PD10PFS_HA@0x368(16 位)、PD10PFS_BY@0x368(8 位)、PD11PFS_HA@0x36C(16 位)、PD11PFS_BY@0x36C(8 位)、PD12PFS_HA@0x370(16 位)、PD12PFS_BY@0x370(8 位)、PD13PFS_HA@0x374(16 位)、PD13PFS_BY@0x374(8 位)、PD14PFS_HA@0x378(16 位)、PD14PFS_BY@0x378(8 位)、PD15PFS_HA@0x37C(16 位)、PD15PFS_BY@0x37C(8 位)、PE00PFS_HA@0x380(16 位)、PE00PFS_BY@0x380(8 位)、PE01PFS_HA@0x384(16 位)、PE01PFS_BY@0x384(8 位)、PE02PFS_HA@0x388(16 位)、PE02PFS_BY@0x388(8 位)、PE03PFS_HA@0x38C(16 位)、PE03PFS_BY@0x38C(8 位)、PE04PFS_HA@0x390(16 位)、PE04PFS_BY@0x390(8 位)、PE05PFS_HA@0x394(16 位)、PE05PFS_BY@0x394(8 位)、PE06PFS_HA@0x398(16 位)、PE06PFS_BY@0x398(8 位)、PE08PFS_HA@0x3A0(16 位)、PE08PFS_BY@0x3A0(8 位)、PE09PFS_HA@0x3A4(16 位)、PE09PFS_BY@0x3A4(8 位)、PE10PFS_HA@0x3A8(16 位)、PE10PFS_BY@0x3A8(8 位)、PE11PFS_HA@0x3AC(16 位)、PE11PFS_BY@0x3AC(8 位)、PE12PFS_HA@0x3B0(16 位)、PE12PFS_BY@0x3B0(8 位)、PE13PFS_HA@0x3B4(16 位)、PE13PFS_BY@0x3B4(8 位)、PE14PFS_HA@0x3B8(16 位)、PE14PFS_BY@0x3B8(8 位)、PE15PFS_HA@0x3BC(16 位)、PE15PFS_BY@0x3BC(8 位)、PWPR@0x50C(8 位)、PWPRS@0x514(8 位)、P0SAR@0x530(16 位)、P2SAR@0x538(16 位)、PASAR@0x558(16 位)、PBSAR@0x55C(16 位)、PCSAR@0x560(16 位)、PDSAR@0x564(16 位)、PESAR@0x568(16 位)
 */
#define ZL_PFS_B ((zl_pfs_b_t *)0x4001F800u)
typedef struct {
  volatile uint32_t IIRCPRCS;
  volatile uint32_t IIRCPRCFF;
  volatile uint32_t IIRORDYF;
  volatile uint32_t IIRCERRF;
  volatile uint32_t IIROPCNT;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t IIRECCCNT;
  volatile uint32_t RESERVED_24;
  volatile uint32_t IIRECCINT;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t IIRECCEF;
  volatile uint32_t IIRECCEFCLR;
  volatile uint32_t IIRESEADR;
  volatile uint32_t IIREDEADR;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t IIRCH0INP;
  volatile uint32_t IIRCH0OUT;
  volatile uint32_t IIRCH0CNT;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t IIRCH1INP;
  volatile uint32_t IIRCH1OUT;
  volatile uint32_t IIRCH1CNT;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t IIRCH2INP;
  volatile uint32_t IIRCH2OUT;
  volatile uint32_t IIRCH2CNT;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t IIRCH3INP;
  volatile uint32_t IIRCH3OUT;
  volatile uint32_t IIRCH3CNT;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t IIRCH4INP;
  volatile uint32_t IIRCH4OUT;
  volatile uint32_t IIRCH4CNT;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t IIRCH5INP;
  volatile uint32_t IIRCH5OUT;
  volatile uint32_t IIRCH5CNT;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t IIRCH6INP;
  volatile uint32_t IIRCH6OUT;
  volatile uint32_t IIRCH6CNT;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t IIRCH7INP;
  volatile uint32_t IIRCH7OUT;
  volatile uint32_t IIRCH7CNT;
  volatile uint32_t RESERVED_17C;
  volatile uint32_t IIRCH8INP;
  volatile uint32_t IIRCH8OUT;
  volatile uint32_t IIRCH8CNT;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t IIRCH9INP;
  volatile uint32_t IIRCH9OUT;
  volatile uint32_t IIRCH9CNT;
  volatile uint32_t RESERVED_19C;
  volatile uint32_t IIRCH10INP;
  volatile uint32_t IIRCH10OUT;
  volatile uint32_t IIRCH10CNT;
  volatile uint32_t RESERVED_1AC;
  volatile uint32_t IIRCH11INP;
  volatile uint32_t IIRCH11OUT;
  volatile uint32_t IIRCH11CNT;
  volatile uint32_t RESERVED_1BC;
  volatile uint32_t IIRCH12INP;
  volatile uint32_t IIRCH12OUT;
  volatile uint32_t IIRCH12CNT;
  volatile uint32_t RESERVED_1CC;
  volatile uint32_t IIRCH13INP;
  volatile uint32_t IIRCH13OUT;
  volatile uint32_t IIRCH13CNT;
  volatile uint32_t RESERVED_1DC;
  volatile uint32_t IIRCH14INP;
  volatile uint32_t IIRCH14OUT;
  volatile uint32_t IIRCH14CNT;
  volatile uint32_t RESERVED_1EC;
  volatile uint32_t IIRCH15INP;
  volatile uint32_t IIRCH15OUT;
  volatile uint32_t IIRCH15CNT;
  volatile uint32_t RESERVED_1FC[129];
  volatile uint32_t IIRSTG0B0;
  volatile uint32_t IIRSTG0B1;
  volatile uint32_t IIRSTG0B2;
  volatile uint32_t IIRSTG0A1;
  volatile uint32_t IIRSTG0A2;
  volatile uint32_t IIRSTG0D0;
  volatile uint32_t IIRSTG0D1;
  volatile uint32_t RESERVED_41C;
  volatile uint32_t IIRSTG1B0;
  volatile uint32_t IIRSTG1B1;
  volatile uint32_t IIRSTG1B2;
  volatile uint32_t IIRSTG1A1;
  volatile uint32_t IIRSTG1A2;
  volatile uint32_t IIRSTG1D0;
  volatile uint32_t IIRSTG1D1;
  volatile uint32_t RESERVED_43C;
  volatile uint32_t IIRSTG2B0;
  volatile uint32_t IIRSTG2B1;
  volatile uint32_t IIRSTG2B2;
  volatile uint32_t IIRSTG2A1;
  volatile uint32_t IIRSTG2A2;
  volatile uint32_t IIRSTG2D0;
  volatile uint32_t IIRSTG2D1;
  volatile uint32_t RESERVED_45C;
  volatile uint32_t IIRSTG3B0;
  volatile uint32_t IIRSTG3B1;
  volatile uint32_t IIRSTG3B2;
  volatile uint32_t IIRSTG3A1;
  volatile uint32_t IIRSTG3A2;
  volatile uint32_t IIRSTG3D0;
  volatile uint32_t IIRSTG3D1;
  volatile uint32_t RESERVED_47C;
  volatile uint32_t IIRSTG4B0;
  volatile uint32_t IIRSTG4B1;
  volatile uint32_t IIRSTG4B2;
  volatile uint32_t IIRSTG4A1;
  volatile uint32_t IIRSTG4A2;
  volatile uint32_t IIRSTG4D0;
  volatile uint32_t IIRSTG4D1;
  volatile uint32_t RESERVED_49C;
  volatile uint32_t IIRSTG5B0;
  volatile uint32_t IIRSTG5B1;
  volatile uint32_t IIRSTG5B2;
  volatile uint32_t IIRSTG5A1;
  volatile uint32_t IIRSTG5A2;
  volatile uint32_t IIRSTG5D0;
  volatile uint32_t IIRSTG5D1;
  volatile uint32_t RESERVED_4BC;
  volatile uint32_t IIRSTG6B0;
  volatile uint32_t IIRSTG6B1;
  volatile uint32_t IIRSTG6B2;
  volatile uint32_t IIRSTG6A1;
  volatile uint32_t IIRSTG6A2;
  volatile uint32_t IIRSTG6D0;
  volatile uint32_t IIRSTG6D1;
  volatile uint32_t RESERVED_4DC;
  volatile uint32_t IIRSTG7B0;
  volatile uint32_t IIRSTG7B1;
  volatile uint32_t IIRSTG7B2;
  volatile uint32_t IIRSTG7A1;
  volatile uint32_t IIRSTG7A2;
  volatile uint32_t IIRSTG7D0;
  volatile uint32_t IIRSTG7D1;
  volatile uint32_t RESERVED_4FC;
  volatile uint32_t IIRSTG8B0;
  volatile uint32_t IIRSTG8B1;
  volatile uint32_t IIRSTG8B2;
  volatile uint32_t IIRSTG8A1;
  volatile uint32_t IIRSTG8A2;
  volatile uint32_t IIRSTG8D0;
  volatile uint32_t IIRSTG8D1;
  volatile uint32_t RESERVED_51C;
  volatile uint32_t IIRSTG9B0;
  volatile uint32_t IIRSTG9B1;
  volatile uint32_t IIRSTG9B2;
  volatile uint32_t IIRSTG9A1;
  volatile uint32_t IIRSTG9A2;
  volatile uint32_t IIRSTG9D0;
  volatile uint32_t IIRSTG9D1;
  volatile uint32_t RESERVED_53C;
  volatile uint32_t IIRSTG10B0;
  volatile uint32_t IIRSTG10B1;
  volatile uint32_t IIRSTG10B2;
  volatile uint32_t IIRSTG10A1;
  volatile uint32_t IIRSTG10A2;
  volatile uint32_t IIRSTG10D0;
  volatile uint32_t IIRSTG10D1;
  volatile uint32_t RESERVED_55C;
  volatile uint32_t IIRSTG11B0;
  volatile uint32_t IIRSTG11B1;
  volatile uint32_t IIRSTG11B2;
  volatile uint32_t IIRSTG11A1;
  volatile uint32_t IIRSTG11A2;
  volatile uint32_t IIRSTG11D0;
  volatile uint32_t IIRSTG11D1;
  volatile uint32_t RESERVED_57C;
  volatile uint32_t IIRSTG12B0;
  volatile uint32_t IIRSTG12B1;
  volatile uint32_t IIRSTG12B2;
  volatile uint32_t IIRSTG12A1;
  volatile uint32_t IIRSTG12A2;
  volatile uint32_t IIRSTG12D0;
  volatile uint32_t IIRSTG12D1;
  volatile uint32_t RESERVED_59C;
  volatile uint32_t IIRSTG13B0;
  volatile uint32_t IIRSTG13B1;
  volatile uint32_t IIRSTG13B2;
  volatile uint32_t IIRSTG13A1;
  volatile uint32_t IIRSTG13A2;
  volatile uint32_t IIRSTG13D0;
  volatile uint32_t IIRSTG13D1;
  volatile uint32_t RESERVED_5BC;
  volatile uint32_t IIRSTG14B0;
  volatile uint32_t IIRSTG14B1;
  volatile uint32_t IIRSTG14B2;
  volatile uint32_t IIRSTG14A1;
  volatile uint32_t IIRSTG14A2;
  volatile uint32_t IIRSTG14D0;
  volatile uint32_t IIRSTG14D1;
  volatile uint32_t RESERVED_5DC;
  volatile uint32_t IIRSTG15B0;
  volatile uint32_t IIRSTG15B1;
  volatile uint32_t IIRSTG15B2;
  volatile uint32_t IIRSTG15A1;
  volatile uint32_t IIRSTG15A2;
  volatile uint32_t IIRSTG15D0;
  volatile uint32_t IIRSTG15D1;
  volatile uint32_t RESERVED_5FC;
  volatile uint32_t IIRSTG16B0;
  volatile uint32_t IIRSTG16B1;
  volatile uint32_t IIRSTG16B2;
  volatile uint32_t IIRSTG16A1;
  volatile uint32_t IIRSTG16A2;
  volatile uint32_t IIRSTG16D0;
  volatile uint32_t IIRSTG16D1;
  volatile uint32_t RESERVED_61C;
  volatile uint32_t IIRSTG17B0;
  volatile uint32_t IIRSTG17B1;
  volatile uint32_t IIRSTG17B2;
  volatile uint32_t IIRSTG17A1;
  volatile uint32_t IIRSTG17A2;
  volatile uint32_t IIRSTG17D0;
  volatile uint32_t IIRSTG17D1;
  volatile uint32_t RESERVED_63C;
  volatile uint32_t IIRSTG18B0;
  volatile uint32_t IIRSTG18B1;
  volatile uint32_t IIRSTG18B2;
  volatile uint32_t IIRSTG18A1;
  volatile uint32_t IIRSTG18A2;
  volatile uint32_t IIRSTG18D0;
  volatile uint32_t IIRSTG18D1;
  volatile uint32_t RESERVED_65C;
  volatile uint32_t IIRSTG19B0;
  volatile uint32_t IIRSTG19B1;
  volatile uint32_t IIRSTG19B2;
  volatile uint32_t IIRSTG19A1;
  volatile uint32_t IIRSTG19A2;
  volatile uint32_t IIRSTG19D0;
  volatile uint32_t IIRSTG19D1;
  volatile uint32_t RESERVED_67C;
  volatile uint32_t IIRSTG20B0;
  volatile uint32_t IIRSTG20B1;
  volatile uint32_t IIRSTG20B2;
  volatile uint32_t IIRSTG20A1;
  volatile uint32_t IIRSTG20A2;
  volatile uint32_t IIRSTG20D0;
  volatile uint32_t IIRSTG20D1;
  volatile uint32_t RESERVED_69C;
  volatile uint32_t IIRSTG21B0;
  volatile uint32_t IIRSTG21B1;
  volatile uint32_t IIRSTG21B2;
  volatile uint32_t IIRSTG21A1;
  volatile uint32_t IIRSTG21A2;
  volatile uint32_t IIRSTG21D0;
  volatile uint32_t IIRSTG21D1;
  volatile uint32_t RESERVED_6BC;
  volatile uint32_t IIRSTG22B0;
  volatile uint32_t IIRSTG22B1;
  volatile uint32_t IIRSTG22B2;
  volatile uint32_t IIRSTG22A1;
  volatile uint32_t IIRSTG22A2;
  volatile uint32_t IIRSTG22D0;
  volatile uint32_t IIRSTG22D1;
  volatile uint32_t RESERVED_6DC;
  volatile uint32_t IIRSTG23B0;
  volatile uint32_t IIRSTG23B1;
  volatile uint32_t IIRSTG23B2;
  volatile uint32_t IIRSTG23A1;
  volatile uint32_t IIRSTG23A2;
  volatile uint32_t IIRSTG23D0;
  volatile uint32_t IIRSTG23D1;
  volatile uint32_t RESERVED_6FC;
  volatile uint32_t IIRSTG24B0;
  volatile uint32_t IIRSTG24B1;
  volatile uint32_t IIRSTG24B2;
  volatile uint32_t IIRSTG24A1;
  volatile uint32_t IIRSTG24A2;
  volatile uint32_t IIRSTG24D0;
  volatile uint32_t IIRSTG24D1;
  volatile uint32_t RESERVED_71C;
  volatile uint32_t IIRSTG25B0;
  volatile uint32_t IIRSTG25B1;
  volatile uint32_t IIRSTG25B2;
  volatile uint32_t IIRSTG25A1;
  volatile uint32_t IIRSTG25A2;
  volatile uint32_t IIRSTG25D0;
  volatile uint32_t IIRSTG25D1;
  volatile uint32_t RESERVED_73C;
  volatile uint32_t IIRSTG26B0;
  volatile uint32_t IIRSTG26B1;
  volatile uint32_t IIRSTG26B2;
  volatile uint32_t IIRSTG26A1;
  volatile uint32_t IIRSTG26A2;
  volatile uint32_t IIRSTG26D0;
  volatile uint32_t IIRSTG26D1;
  volatile uint32_t RESERVED_75C;
  volatile uint32_t IIRSTG27B0;
  volatile uint32_t IIRSTG27B1;
  volatile uint32_t IIRSTG27B2;
  volatile uint32_t IIRSTG27A1;
  volatile uint32_t IIRSTG27A2;
  volatile uint32_t IIRSTG27D0;
  volatile uint32_t IIRSTG27D1;
  volatile uint32_t RESERVED_77C;
  volatile uint32_t IIRSTG28B0;
  volatile uint32_t IIRSTG28B1;
  volatile uint32_t IIRSTG28B2;
  volatile uint32_t IIRSTG28A1;
  volatile uint32_t IIRSTG28A2;
  volatile uint32_t IIRSTG28D0;
  volatile uint32_t IIRSTG28D1;
  volatile uint32_t RESERVED_79C;
  volatile uint32_t IIRSTG29B0;
  volatile uint32_t IIRSTG29B1;
  volatile uint32_t IIRSTG29B2;
  volatile uint32_t IIRSTG29A1;
  volatile uint32_t IIRSTG29A2;
  volatile uint32_t IIRSTG29D0;
  volatile uint32_t IIRSTG29D1;
  volatile uint32_t RESERVED_7BC;
  volatile uint32_t IIRSTG30B0;
  volatile uint32_t IIRSTG30B1;
  volatile uint32_t IIRSTG30B2;
  volatile uint32_t IIRSTG30A1;
  volatile uint32_t IIRSTG30A2;
  volatile uint32_t IIRSTG30D0;
  volatile uint32_t IIRSTG30D1;
  volatile uint32_t RESERVED_7DC;
  volatile uint32_t IIRSTG31B0;
  volatile uint32_t IIRSTG31B1;
  volatile uint32_t IIRSTG31B2;
  volatile uint32_t IIRSTG31A1;
  volatile uint32_t IIRSTG31A2;
  volatile uint32_t IIRSTG31D0;
  volatile uint32_t IIRSTG31D1;
} zl_iirfa_t;

/* IIRFA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IIRCH0INT@0x10C(8 位)、IIRCH0STS@0x10D(8 位)、IIRCH0FCLR@0x10E(8 位)、IIRCH1INT@0x11C(8 位)、IIRCH1STS@0x11D(8 位)、IIRCH1FCLR@0x11E(8 位)、IIRCH2INT@0x12C(8 位)、IIRCH2STS@0x12D(8 位)、IIRCH2FCLR@0x12E(8 位)、IIRCH3INT@0x13C(8 位)、IIRCH3STS@0x13D(8 位)、IIRCH3FCLR@0x13E(8 位)、IIRCH4INT@0x14C(8 位)、IIRCH4STS@0x14D(8 位)、IIRCH4FCLR@0x14E(8 位)、IIRCH5INT@0x15C(8 位)、IIRCH5STS@0x15D(8 位)、IIRCH5FCLR@0x15E(8 位)、IIRCH6INT@0x16C(8 位)、IIRCH6STS@0x16D(8 位)、IIRCH6FCLR@0x16E(8 位)、IIRCH7INT@0x17C(8 位)、IIRCH7STS@0x17D(8 位)、IIRCH7FCLR@0x17E(8 位)、IIRCH8INT@0x18C(8 位)、IIRCH8STS@0x18D(8 位)、IIRCH8FCLR@0x18E(8 位)、IIRCH9INT@0x19C(8 位)、IIRCH9STS@0x19D(8 位)、IIRCH9FCLR@0x19E(8 位)、IIRCH10INT@0x1AC(8 位)、IIRCH10STS@0x1AD(8 位)、IIRCH10FCLR@0x1AE(8 位)、IIRCH11INT@0x1BC(8 位)、IIRCH11STS@0x1BD(8 位)、IIRCH11FCLR@0x1BE(8 位)、IIRCH12INT@0x1CC(8 位)、IIRCH12STS@0x1CD(8 位)、IIRCH12FCLR@0x1CE(8 位)、IIRCH13INT@0x1DC(8 位)、IIRCH13STS@0x1DD(8 位)、IIRCH13FCLR@0x1DE(8 位)、IIRCH14INT@0x1EC(8 位)、IIRCH14STS@0x1ED(8 位)、IIRCH14FCLR@0x1EE(8 位)、IIRCH15INT@0x1FC(8 位)、IIRCH15STS@0x1FD(8 位)、IIRCH15FCLR@0x1FE(8 位)
 */
#define ZL_IIRFA ((zl_iirfa_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t SCDT0;
  volatile uint32_t SCDT1;
  volatile uint32_t ATDT0;
  volatile uint32_t ATDT1;
} zl_tfu_t;

/* TFU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TRGSTS@0x8(8 位)
 */
#define ZL_TFU ((zl_tfu_t *)0x40021000u)
typedef struct {
  volatile uint32_t RESERVED_0[56];
  volatile uint32_t ELCSARA;
  volatile uint32_t ELCSARB;
} zl_elc_b_t;

/* ELC_B：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ELCR@0x0(8 位)、ELSEGR0@0x4(8 位)、ELSEGR1@0x8(8 位)、ELSR0@0x20(16 位)、ELSR1@0x24(16 位)、ELSR2@0x28(16 位)、ELSR3@0x2C(16 位)、ELSR4@0x30(16 位)、ELSR5@0x34(16 位)、ELSR6@0x38(16 位)、ELSR7@0x3C(16 位)、ELSR12@0x50(16 位)、ELSR13@0x54(16 位)、ELSR14@0x58(16 位)、ELSR15@0x5C(16 位)、ELSR16@0x60(16 位)、ELSR17@0x64(16 位)、ELSR19@0x6C(16 位)、ELSR20@0x70(16 位)、ELSR21@0x74(16 位)、ELSR22@0x78(16 位)、ELSR23@0x7C(16 位)、ELSR24@0x80(16 位)、ELSR28@0x90(16 位)、ELSR29@0x94(16 位)
 */
#define ZL_ELC_B ((zl_elc_b_t *)0x40082000u)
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
  volatile uint32_t RESERVED_0;
} zl_kint_t;

/* KINT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   KRCTL@0x0(8 位)、KRF@0x4(8 位)、KRM@0x8(8 位)
 */
#define ZL_KINT ((zl_kint_t *)0x40085000u)
typedef struct {
  volatile uint32_t POEGGA;
  volatile uint32_t RESERVED_4[63];
  volatile uint32_t POEGGB;
  volatile uint32_t RESERVED_104[63];
  volatile uint32_t POEGGC;
  volatile uint32_t RESERVED_204[63];
  volatile uint32_t POEGGD;
} zl_poeg_t;

/* POEG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   GTONCWPA@0x40(16 位)、GTONCCRA@0x44(16 位)、GTONCWPB@0x140(16 位)、GTONCCRB@0x144(16 位)、GTONCWPC@0x240(16 位)、GTONCCRC@0x244(16 位)、GTONCWPD@0x340(16 位)、GTONCCRD@0x344(16 位)
 */
#define ZL_POEG ((zl_poeg_t *)0x4008A000u)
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
  volatile uint32_t DLMMON;
} zl_pscu_t;

#define ZL_PSCU ((zl_pscu_t *)0x400E0000u)
typedef struct {
  volatile uint32_t AGT;
  volatile uint32_t AGTCMA;
  volatile uint32_t AGTCMB;
} zl_agtw_b0_t;

/* AGTW_B0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   AGTCR@0xC(8 位)、AGTMR1@0xD(8 位)、AGTMR2@0xE(8 位)、AGTIOC@0x10(8 位)、AGTISR@0x11(8 位)、AGTCMSR@0x12(8 位)、AGTIOSEL@0x13(8 位)
 */
#define ZL_AGTW_B0 ((zl_agtw_b0_t *)0x400E8000u)
#define ZL_AGTW_B1 ((zl_agtw_b0_t *)0x400E8100u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_tsn_t;

/* TSN：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TSCR@0x0(8 位)
 */
#define ZL_TSN ((zl_tsn_t *)0x400F3000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_acmphs0_t;

/* ACMPHS0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CMPCTL@0x0(8 位)、CMPSEL0@0x4(8 位)、CMPSEL1@0x8(8 位)、CMPMON@0xC(8 位)、CPIOC@0x10(8 位)
 */
#define ZL_ACMPHS0 ((zl_acmphs0_t *)0x400F4000u)
#define ZL_ACMPHS1 ((zl_acmphs0_t *)0x400F4100u)
#define ZL_ACMPHS2 ((zl_acmphs0_t *)0x400F4200u)
#define ZL_ACMPHS3 ((zl_acmphs0_t *)0x400F4300u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CRCDIR;
  volatile uint32_t CRCDOR;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CRCCR0@0x0(8 位)、CRCCR1@0x1(8 位)、CRCDIR_BY@0x4(8 位)、CRCDOR_HA@0x8(16 位)、CRCDOR_BY@0x8(8 位)、CRCSAR@0xC(16 位)
 */
#define ZL_CRC ((zl_crc_t *)0x40108000u)
typedef struct {
  volatile uint32_t RESERVED_0[3];
  volatile uint32_t DODIR;
  volatile uint32_t DODSR0;
  volatile uint32_t DODSR1;
} zl_doc_b_t;

/* DOC_B：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DOCR@0x0(8 位)、DOSR@0x4(8 位)、DOSCR@0x8(8 位)
 */
#define ZL_DOC_B ((zl_doc_b_t *)0x40109000u)
typedef struct {
  volatile uint32_t RDR;
  volatile uint32_t TDR;
  volatile uint32_t CCR0;
  volatile uint32_t CCR1;
  volatile uint32_t CCR2;
  volatile uint32_t CCR3;
  volatile uint32_t CCR4;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t ICR;
  volatile uint32_t FCR;
  volatile uint32_t RESERVED_28;
  volatile uint32_t MCR;
  volatile uint32_t DCR;
  volatile uint32_t XCR0;
  volatile uint32_t XCR1;
  volatile uint32_t XCR2;
  volatile uint32_t RESERVED_40[2];
  volatile uint32_t CSR;
  volatile uint32_t ISR;
  volatile uint32_t FRSR;
  volatile uint32_t FTSR;
  volatile uint32_t MSR;
  volatile uint32_t XSR0;
  volatile uint32_t XSR1;
  volatile uint32_t RESERVED_64;
  volatile uint32_t CFCLR;
  volatile uint32_t ICFCLR;
  volatile uint32_t FFCLR;
  volatile uint32_t MFCLR;
  volatile uint32_t XFCLR;
} zl_sci_b0_t;

/* SCI_B0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CESR@0x1C(8 位)
 */
#define ZL_SCI_B0 ((zl_sci_b0_t *)0x40118000u)
#define ZL_SCI_B1 ((zl_sci_b0_t *)0x40118100u)
#define ZL_SCI_B2 ((zl_sci_b0_t *)0x40118200u)
#define ZL_SCI_B3 ((zl_sci_b0_t *)0x40118300u)
#define ZL_SCI_B4 ((zl_sci_b0_t *)0x40118400u)
#define ZL_SCI_B9 ((zl_sci_b0_t *)0x40118900u)
typedef struct {
  volatile uint32_t SPDR;
  volatile uint32_t SPDECR;
  volatile uint32_t SPCR;
  volatile uint32_t SPCR2;
  volatile uint32_t SPCR3;
  volatile uint32_t SPCMD0;
  volatile uint32_t SPCMD1;
  volatile uint32_t SPCMD2;
  volatile uint32_t SPCMD3;
  volatile uint32_t SPCMD4;
  volatile uint32_t SPCMD5;
  volatile uint32_t SPCMD6;
  volatile uint32_t SPCMD7;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t SPDCR;
  volatile uint32_t SPDCR2;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t SPSR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t SPTFSR;
  volatile uint32_t SPRFSR;
  volatile uint32_t SPPSR;
  volatile uint32_t RESERVED_64;
  volatile uint32_t SPSRC;
  volatile uint32_t SPFCR;
} zl_spi_b0_t;

#define ZL_SPI_B0 ((zl_spi_b0_t *)0x4011A000u)
#define ZL_SPI_B1 ((zl_spi_b0_t *)0x4011A100u)
typedef struct {
  volatile uint32_t RESERVED_0[5];
  volatile uint32_t BCTL;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t RSTCTL;
  volatile uint32_t PRSST;
  volatile uint32_t RESERVED_28[14];
  volatile uint32_t BFCTL;
  volatile uint32_t SVCTL;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t REFCKCTL;
  volatile uint32_t STDBR;
  volatile uint32_t EXTBR;
  volatile uint32_t BFRECDT;
  volatile uint32_t RESERVED_80[2];
  volatile uint32_t OUTCTL;
  volatile uint32_t INCTL;
  volatile uint32_t TMOCTL;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t ACKCTL;
  volatile uint32_t SCSTRCTL;
  volatile uint32_t RESERVED_A8[38];
  volatile uint32_t CNDCTL;
  volatile uint32_t RESERVED_144[5];
  volatile uint32_t NTDTBP0;
  volatile uint32_t RESERVED_15C[29];
  volatile uint32_t BST;
  volatile uint32_t BSTE;
  volatile uint32_t BIE;
  volatile uint32_t BSTFC;
  volatile uint32_t NTST;
  volatile uint32_t NTSTE;
  volatile uint32_t NTIE;
  volatile uint32_t NTSTFC;
  volatile uint32_t RESERVED_1F0[8];
  volatile uint32_t BCST;
  volatile uint32_t SVST;
  volatile uint32_t RESERVED_218[38];
  volatile uint32_t SDATBAS0;
  volatile uint32_t SDATBAS1;
  volatile uint32_t SDATBAS2;
  volatile uint32_t RESERVED_2BC[29];
  volatile uint32_t SVDVAD0;
  volatile uint32_t SVDVAD1;
  volatile uint32_t SVDVAD2;
  volatile uint32_t RESERVED_33C[17];
  volatile uint32_t BITCNT;
  volatile uint32_t RESERVED_384[18];
  volatile uint32_t PRSTDBG;
} zl_iic_b0_t;

/* IIC_B0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   NTDTBP0_BY@0x158(8 位)
 */
#define ZL_IIC_B0 ((zl_iic_b0_t *)0x4011F000u)
typedef struct {
  volatile uint32_t WUCTL;
  volatile uint32_t RESERVED_4[95];
  volatile uint32_t WUST;
} zl_iic0wu_b_t;

#define ZL_IIC0WU_B ((zl_iic0wu_b_t *)0x4011F098u)
#define ZL_IIC_B1 ((zl_iic_b0_t *)0x4011F400u)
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
  volatile uint32_t GTEITC;
  volatile uint32_t GTEITLI1;
  volatile uint32_t GTEITLI2;
  volatile uint32_t GTEITLB;
  volatile uint32_t GTICLF;
  volatile uint32_t GTPC;
  volatile uint32_t RESERVED_C0[4];
  volatile uint32_t GTSECSR;
  volatile uint32_t GTSECR;
  volatile uint32_t RESERVED_D8[2];
  volatile uint32_t GTBER2;
  volatile uint32_t GTOLBR;
  volatile uint32_t RESERVED_E8;
  volatile uint32_t GTICCR;
} zl_gpt320_t;

#define ZL_GPT320 ((zl_gpt320_t *)0x40169000u)
#define ZL_GPT321 ((zl_gpt320_t *)0x40169100u)
#define ZL_GPT322 ((zl_gpt320_t *)0x40169200u)
#define ZL_GPT323 ((zl_gpt320_t *)0x40169300u)
typedef struct {
  volatile uint32_t GTWP;
  volatile uint32_t GTSTR;
  volatile uint32_t GTSTP;
  volatile uint32_t GTCLR;
  volatile uint32_t GTSSR;
  volatile uint32_t GTPSR;
  volatile uint32_t GTCSR;
  volatile uint32_t RESERVED_1C[2];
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
  volatile uint32_t GTEITC;
  volatile uint32_t GTEITLI1;
  volatile uint32_t GTEITLI2;
  volatile uint32_t GTEITLB;
  volatile uint32_t GTICLF;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t GTADCMSC;
  volatile uint32_t GTADCMSS;
  volatile uint32_t RESERVED_C8[2];
  volatile uint32_t GTSECSR;
  volatile uint32_t GTSECR;
  volatile uint32_t RESERVED_D8[2];
  volatile uint32_t GTBER2;
  volatile uint32_t GTOLBR;
  volatile uint32_t RESERVED_E8;
  volatile uint32_t GTICCR;
} zl_gpt324_t;

#define ZL_GPT324 ((zl_gpt324_t *)0x40169400u)
#define ZL_GPT325 ((zl_gpt324_t *)0x40169500u)
#define ZL_GPT326 ((zl_gpt324_t *)0x40169600u)
#define ZL_GPT327 ((zl_gpt324_t *)0x40169700u)
#define ZL_GPT328 ((zl_gpt324_t *)0x40169800u)
#define ZL_GPT329 ((zl_gpt324_t *)0x40169900u)
typedef struct {
  volatile uint32_t OPSCR;
} zl_gpt_ops_t;

#define ZL_GPT_OPS ((zl_gpt_ops_t *)0x40169A00u)
typedef struct {
  volatile uint32_t GTCLKCR;
} zl_gpt_gtclk_t;

#define ZL_GPT_GTCLK ((zl_gpt_gtclk_t *)0x40169B00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pdg_t;

/* PDG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   GTDLYCR@0x0(16 位)、GTDLYCR2@0x2(16 位)、GTDLYR0A@0x18(16 位)、GTDLYR0B@0x1A(16 位)、GTDLYR1A@0x1C(16 位)、GTDLYR1B@0x1E(16 位)、GTDLYR2A@0x20(16 位)、GTDLYR2B@0x22(16 位)、GTDLYR3A@0x24(16 位)、GTDLYR3B@0x26(16 位)、GTDLYF0A@0x28(16 位)、GTDLYF0B@0x2A(16 位)、GTDLYF1A@0x2C(16 位)、GTDLYF1B@0x2E(16 位)、GTDLYF2A@0x30(16 位)、GTDLYF2B@0x32(16 位)、GTDLYF3A@0x34(16 位)、GTDLYF3B@0x36(16 位)
 */
#define ZL_PDG ((zl_pdg_t *)0x4016A000u)
typedef struct {
  volatile uint32_t ADCLKENR;
  volatile uint32_t ADCLKSR;
  volatile uint32_t ADCLKCR;
  volatile uint32_t ADSYCR;
  volatile uint32_t RESERVED_10[4];
  volatile uint32_t ADERINTCR;
  volatile uint32_t ADOVFINTCR;
  volatile uint32_t ADCALINTCR;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t ADMDR;
  volatile uint32_t ADGSPCR;
  volatile uint32_t ADSGER;
  volatile uint32_t ADSGCR0;
  volatile uint32_t ADSGCR1;
  volatile uint32_t ADSGCR2;
  volatile uint32_t RESERVED_58;
  volatile uint32_t ADINTCR;
  volatile uint32_t RESERVED_60[24];
  volatile uint32_t ADTRGEXT0;
  volatile uint32_t ADTRGELC0;
  volatile uint32_t ADTRGGPT0;
  volatile uint32_t RESERVED_CC;
  volatile uint32_t ADTRGEXT1;
  volatile uint32_t ADTRGELC1;
  volatile uint32_t ADTRGGPT1;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t ADTRGEXT2;
  volatile uint32_t ADTRGELC2;
  volatile uint32_t ADTRGGPT2;
  volatile uint32_t RESERVED_EC;
  volatile uint32_t ADTRGEXT3;
  volatile uint32_t ADTRGELC3;
  volatile uint32_t ADTRGGPT3;
  volatile uint32_t RESERVED_FC;
  volatile uint32_t ADTRGEXT4;
  volatile uint32_t ADTRGELC4;
  volatile uint32_t ADTRGGPT4;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t ADTRGEXT5;
  volatile uint32_t ADTRGELC5;
  volatile uint32_t ADTRGGPT5;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t ADTRGEXT6;
  volatile uint32_t ADTRGELC6;
  volatile uint32_t ADTRGGPT6;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t ADTRGEXT7;
  volatile uint32_t ADTRGELC7;
  volatile uint32_t ADTRGGPT7;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t ADTRGEXT8;
  volatile uint32_t ADTRGELC8;
  volatile uint32_t ADTRGGPT8;
  volatile uint32_t RESERVED_14C[29];
  volatile uint32_t ADTRGDLR0;
  volatile uint32_t ADTRGDLR1;
  volatile uint32_t ADTRGDLR2;
  volatile uint32_t ADTRGDLR3;
  volatile uint32_t ADTRGDLR4;
  volatile uint32_t RESERVED_1D4[11];
  volatile uint32_t ADSGDCR0;
  volatile uint32_t ADSGDCR1;
  volatile uint32_t ADSGDCR2;
  volatile uint32_t ADSGDCR3;
  volatile uint32_t ADSGDCR4;
  volatile uint32_t ADSGDCR5;
  volatile uint32_t ADSGDCR6;
  volatile uint32_t ADSGDCR7;
  volatile uint32_t ADSGDCR8;
  volatile uint32_t RESERVED_224[7];
  volatile uint32_t ADSSTR0;
  volatile uint32_t ADSSTR1;
  volatile uint32_t ADSSTR2;
  volatile uint32_t ADSSTR3;
  volatile uint32_t ADSSTR4;
  volatile uint32_t ADSSTR5;
  volatile uint32_t ADSSTR6;
  volatile uint32_t ADSSTR7;
  volatile uint32_t ADCNVSTR;
  volatile uint32_t ADCALSTCR;
  volatile uint32_t RESERVED_268[6];
  volatile uint32_t ADSHCR0;
  volatile uint32_t RESERVED_284;
  volatile uint32_t ADSHSTR0;
  volatile uint32_t ADSHCR1;
  volatile uint32_t RESERVED_290;
  volatile uint32_t ADSHSTR1;
  volatile uint32_t RESERVED_298[6];
  volatile uint32_t ADCALSHCR;
  volatile uint32_t RESERVED_2B4[3];
  volatile uint32_t ADPGACR0;
  volatile uint32_t ADPGACR1;
  volatile uint32_t ADPGACR2;
  volatile uint32_t ADPGACR3;
  volatile uint32_t RESERVED_2D0[12];
  volatile uint32_t ADPGAMONCR;
  volatile uint32_t RESERVED_304[7];
  volatile uint32_t ADREFCR;
  volatile uint32_t RESERVED_324[7];
  volatile uint32_t ADDFSR0;
  volatile uint32_t ADDFSR1;
  volatile uint32_t RESERVED_348[6];
  volatile uint32_t ADUOFTR0;
  volatile uint32_t ADUOFTR1;
  volatile uint32_t ADUOFTR2;
  volatile uint32_t ADUOFTR3;
  volatile uint32_t ADUOFTR4;
  volatile uint32_t ADUOFTR5;
  volatile uint32_t ADUOFTR6;
  volatile uint32_t ADUOFTR7;
  volatile uint32_t ADUGTR0;
  volatile uint32_t ADUGTR1;
  volatile uint32_t ADUGTR2;
  volatile uint32_t ADUGTR3;
  volatile uint32_t ADUGTR4;
  volatile uint32_t ADUGTR5;
  volatile uint32_t ADUGTR6;
  volatile uint32_t ADUGTR7;
  volatile uint32_t ADLIMINTCR;
  volatile uint32_t ADLIMTR0;
  volatile uint32_t ADLIMTR1;
  volatile uint32_t ADLIMTR2;
  volatile uint32_t ADLIMTR3;
  volatile uint32_t ADLIMTR4;
  volatile uint32_t ADLIMTR5;
  volatile uint32_t ADLIMTR6;
  volatile uint32_t ADLIMTR7;
  volatile uint32_t RESERVED_3C4[15];
  volatile uint32_t ADCMPENR;
  volatile uint32_t ADCMPINTCR;
  volatile uint32_t ADCCMPCR0;
  volatile uint32_t ADCCMPCR1;
  volatile uint32_t RESERVED_410[14];
  volatile uint32_t ADCMPMDR0;
  volatile uint32_t ADCMPMDR1;
  volatile uint32_t RESERVED_450[2];
  volatile uint32_t ADCMPTBR0;
  volatile uint32_t ADCMPTBR1;
  volatile uint32_t ADCMPTBR2;
  volatile uint32_t ADCMPTBR3;
  volatile uint32_t ADCMPTBR4;
  volatile uint32_t ADCMPTBR5;
  volatile uint32_t ADCMPTBR6;
  volatile uint32_t ADCMPTBR7;
  volatile uint32_t RESERVED_478[18];
  volatile uint32_t ADFIFOCR;
  volatile uint32_t ADFIFOINTCR;
  volatile uint32_t ADFIFOINTLR0;
  volatile uint32_t ADFIFOINTLR1;
  volatile uint32_t ADFIFOINTLR2;
  volatile uint32_t ADFIFOINTLR3;
  volatile uint32_t ADFIFOINTLR4;
  volatile uint32_t RESERVED_4DC[73];
  volatile uint32_t ADCHCR0;
  volatile uint32_t ADDOPCRA0;
  volatile uint32_t ADDOPCRB0;
  volatile uint32_t ADDOPCRC0;
  volatile uint32_t ADCHCR1;
  volatile uint32_t ADDOPCRA1;
  volatile uint32_t ADDOPCRB1;
  volatile uint32_t ADDOPCRC1;
  volatile uint32_t ADCHCR2;
  volatile uint32_t ADDOPCRA2;
  volatile uint32_t ADDOPCRB2;
  volatile uint32_t ADDOPCRC2;
  volatile uint32_t ADCHCR3;
  volatile uint32_t ADDOPCRA3;
  volatile uint32_t ADDOPCRB3;
  volatile uint32_t ADDOPCRC3;
  volatile uint32_t ADCHCR4;
  volatile uint32_t ADDOPCRA4;
  volatile uint32_t ADDOPCRB4;
  volatile uint32_t ADDOPCRC4;
  volatile uint32_t ADCHCR5;
  volatile uint32_t ADDOPCRA5;
  volatile uint32_t ADDOPCRB5;
  volatile uint32_t ADDOPCRC5;
  volatile uint32_t ADCHCR6;
  volatile uint32_t ADDOPCRA6;
  volatile uint32_t ADDOPCRB6;
  volatile uint32_t ADDOPCRC6;
  volatile uint32_t ADCHCR7;
  volatile uint32_t ADDOPCRA7;
  volatile uint32_t ADDOPCRB7;
  volatile uint32_t ADDOPCRC7;
  volatile uint32_t ADCHCR8;
  volatile uint32_t ADDOPCRA8;
  volatile uint32_t ADDOPCRB8;
  volatile uint32_t ADDOPCRC8;
  volatile uint32_t ADCHCR9;
  volatile uint32_t ADDOPCRA9;
  volatile uint32_t ADDOPCRB9;
  volatile uint32_t ADDOPCRC9;
  volatile uint32_t ADCHCR10;
  volatile uint32_t ADDOPCRA10;
  volatile uint32_t ADDOPCRB10;
  volatile uint32_t ADDOPCRC10;
  volatile uint32_t ADCHCR11;
  volatile uint32_t ADDOPCRA11;
  volatile uint32_t ADDOPCRB11;
  volatile uint32_t ADDOPCRC11;
  volatile uint32_t ADCHCR12;
  volatile uint32_t ADDOPCRA12;
  volatile uint32_t ADDOPCRB12;
  volatile uint32_t ADDOPCRC12;
  volatile uint32_t ADCHCR13;
  volatile uint32_t ADDOPCRA13;
  volatile uint32_t ADDOPCRB13;
  volatile uint32_t ADDOPCRC13;
  volatile uint32_t ADCHCR14;
  volatile uint32_t ADDOPCRA14;
  volatile uint32_t ADDOPCRB14;
  volatile uint32_t ADDOPCRC14;
  volatile uint32_t ADCHCR15;
  volatile uint32_t ADDOPCRA15;
  volatile uint32_t ADDOPCRB15;
  volatile uint32_t ADDOPCRC15;
  volatile uint32_t ADCHCR16;
  volatile uint32_t ADDOPCRA16;
  volatile uint32_t ADDOPCRB16;
  volatile uint32_t ADDOPCRC16;
  volatile uint32_t ADCHCR17;
  volatile uint32_t ADDOPCRA17;
  volatile uint32_t ADDOPCRB17;
  volatile uint32_t ADDOPCRC17;
  volatile uint32_t ADCHCR18;
  volatile uint32_t ADDOPCRA18;
  volatile uint32_t ADDOPCRB18;
  volatile uint32_t ADDOPCRC18;
  volatile uint32_t ADCHCR19;
  volatile uint32_t ADDOPCRA19;
  volatile uint32_t ADDOPCRB19;
  volatile uint32_t ADDOPCRC19;
  volatile uint32_t ADCHCR20;
  volatile uint32_t ADDOPCRA20;
  volatile uint32_t ADDOPCRB20;
  volatile uint32_t ADDOPCRC20;
  volatile uint32_t ADCHCR21;
  volatile uint32_t ADDOPCRA21;
  volatile uint32_t ADDOPCRB21;
  volatile uint32_t ADDOPCRC21;
  volatile uint32_t ADCHCR22;
  volatile uint32_t ADDOPCRA22;
  volatile uint32_t ADDOPCRB22;
  volatile uint32_t ADDOPCRC22;
  volatile uint32_t ADCHCR23;
  volatile uint32_t ADDOPCRA23;
  volatile uint32_t ADDOPCRB23;
  volatile uint32_t ADDOPCRC23;
  volatile uint32_t ADCHCR24;
  volatile uint32_t ADDOPCRA24;
  volatile uint32_t ADDOPCRB24;
  volatile uint32_t ADDOPCRC24;
  volatile uint32_t ADCHCR25;
  volatile uint32_t ADDOPCRA25;
  volatile uint32_t ADDOPCRB25;
  volatile uint32_t ADDOPCRC25;
  volatile uint32_t ADCHCR26;
  volatile uint32_t ADDOPCRA26;
  volatile uint32_t ADDOPCRB26;
  volatile uint32_t ADDOPCRC26;
  volatile uint32_t ADCHCR27;
  volatile uint32_t ADDOPCRA27;
  volatile uint32_t ADDOPCRB27;
  volatile uint32_t ADDOPCRC27;
  volatile uint32_t ADCHCR28;
  volatile uint32_t ADDOPCRA28;
  volatile uint32_t ADDOPCRB28;
  volatile uint32_t ADDOPCRC28;
  volatile uint32_t ADCHCR29;
  volatile uint32_t ADDOPCRA29;
  volatile uint32_t ADDOPCRB29;
  volatile uint32_t ADDOPCRC29;
  volatile uint32_t ADCHCR30;
  volatile uint32_t ADDOPCRA30;
  volatile uint32_t ADDOPCRB30;
  volatile uint32_t ADDOPCRC30;
  volatile uint32_t ADCHCR31;
  volatile uint32_t ADDOPCRA31;
  volatile uint32_t ADDOPCRB31;
  volatile uint32_t ADDOPCRC31;
  volatile uint32_t ADCHCR32;
  volatile uint32_t ADDOPCRA32;
  volatile uint32_t ADDOPCRB32;
  volatile uint32_t ADDOPCRC32;
  volatile uint32_t ADCHCR33;
  volatile uint32_t ADDOPCRA33;
  volatile uint32_t ADDOPCRB33;
  volatile uint32_t ADDOPCRC33;
  volatile uint32_t ADCHCR34;
  volatile uint32_t ADDOPCRA34;
  volatile uint32_t ADDOPCRB34;
  volatile uint32_t ADDOPCRC34;
  volatile uint32_t ADCHCR35;
  volatile uint32_t ADDOPCRA35;
  volatile uint32_t ADDOPCRB35;
  volatile uint32_t ADDOPCRC35;
  volatile uint32_t ADCHCR36;
  volatile uint32_t ADDOPCRA36;
  volatile uint32_t ADDOPCRB36;
  volatile uint32_t ADDOPCRC36;
  volatile uint32_t RESERVED_850[236];
  volatile uint32_t ADCALSTR;
  volatile uint32_t RESERVED_C04;
  volatile uint32_t ADTRGENR;
  volatile uint32_t RESERVED_C0C;
  volatile uint32_t ADSYSTR;
  volatile uint32_t RESERVED_C14[3];
  volatile uint32_t ADSTR0;
  volatile uint32_t ADSTR1;
  volatile uint32_t ADSTR2;
  volatile uint32_t ADSTR3;
  volatile uint32_t ADSTR4;
  volatile uint32_t ADSTR5;
  volatile uint32_t ADSTR6;
  volatile uint32_t ADSTR7;
  volatile uint32_t ADSTR8;
  volatile uint32_t RESERVED_C44[7];
  volatile uint32_t ADSTOPR;
  volatile uint32_t RESERVED_C64[7];
  volatile uint32_t ADSR;
  volatile uint32_t ADGRSR;
  volatile uint32_t ADERSR;
  volatile uint32_t ADERSCR;
  volatile uint32_t RESERVED_C90[2];
  volatile uint32_t ADCALENDSR;
  volatile uint32_t ADCALENDSCR;
  volatile uint32_t ADOVFERSR;
  volatile uint32_t ADOVFCHSR0;
  volatile uint32_t RESERVED_CA8[2];
  volatile uint32_t ADOVFEXSR;
  volatile uint32_t ADOVFERSCR;
  volatile uint32_t ADOVFCHSCR0;
  volatile uint32_t RESERVED_CBC[2];
  volatile uint32_t ADOVFEXSCR;
  volatile uint32_t RESERVED_CC8[2];
  volatile uint32_t ADFIFOSR0;
  volatile uint32_t ADFIFOSR1;
  volatile uint32_t ADFIFOSR2;
  volatile uint32_t ADFIFOSR3;
  volatile uint32_t ADFIFOSR4;
  volatile uint32_t RESERVED_CE4[3];
  volatile uint32_t ADFIFODCR;
  volatile uint32_t ADFIFOERSR;
  volatile uint32_t ADFIFOERSCR;
  volatile uint32_t RESERVED_CFC;
  volatile uint32_t ADCMPTBSR;
  volatile uint32_t ADCMPTBSCR;
  volatile uint32_t ADCMPCHSR0;
  volatile uint32_t RESERVED_D0C[2];
  volatile uint32_t ADCMPEXSR;
  volatile uint32_t ADCMPCHSCR0;
  volatile uint32_t RESERVED_D1C[2];
  volatile uint32_t ADCMPEXSCR;
  volatile uint32_t ADLIMGRSR;
  volatile uint32_t ADLIMCHSR0;
  volatile uint32_t RESERVED_D30[2];
  volatile uint32_t ADLIMEXSR;
  volatile uint32_t ADLIMGRSCR;
  volatile uint32_t ADLIMCHSCR0;
  volatile uint32_t RESERVED_D44[2];
  volatile uint32_t ADLIMEXSCR;
  volatile uint32_t ADSCANENDSR;
  volatile uint32_t ADSCANENDSCR;
  volatile uint32_t RESERVED_D58[170];
  volatile uint32_t ADDR0;
  volatile uint32_t ADDR1;
  volatile uint32_t ADDR2;
  volatile uint32_t ADDR3;
  volatile uint32_t ADDR4;
  volatile uint32_t ADDR5;
  volatile uint32_t ADDR6;
  volatile uint32_t ADDR7;
  volatile uint32_t ADDR8;
  volatile uint32_t ADDR9;
  volatile uint32_t ADDR10;
  volatile uint32_t ADDR11;
  volatile uint32_t ADDR12;
  volatile uint32_t ADDR13;
  volatile uint32_t ADDR14;
  volatile uint32_t ADDR15;
  volatile uint32_t ADDR16;
  volatile uint32_t ADDR17;
  volatile uint32_t ADDR18;
  volatile uint32_t ADDR19;
  volatile uint32_t ADDR20;
  volatile uint32_t ADDR21;
  volatile uint32_t ADDR22;
  volatile uint32_t ADDR23;
  volatile uint32_t ADDR24;
  volatile uint32_t ADDR25;
  volatile uint32_t ADDR26;
  volatile uint32_t ADDR27;
  volatile uint32_t ADDR28;
  volatile uint32_t RESERVED_1074[67];
  volatile uint32_t ADEXDR0;
  volatile uint32_t ADEXDR1;
  volatile uint32_t ADEXDR2;
  volatile uint32_t RESERVED_118C[2];
  volatile uint32_t ADEXDR5;
  volatile uint32_t ADEXDR6;
  volatile uint32_t ADEXDR7;
  volatile uint32_t ADEXDR8;
  volatile uint32_t RESERVED_11A4[23];
  volatile uint32_t ADFIFODR0;
  volatile uint32_t ADFIFODR1;
  volatile uint32_t ADFIFODR2;
  volatile uint32_t ADFIFODR3;
  volatile uint32_t ADFIFODR4;
  volatile uint32_t ADFIFODR5;
  volatile uint32_t ADFIFODR6;
  volatile uint32_t ADFIFODR7;
  volatile uint32_t ADFIFODR8;
} zl_adc_b_t;

#define ZL_ADC_B ((zl_adc_b_t *)0x40170000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac120_t;

/* DAC120：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DADR0@0x0(16 位)、DADR1@0x2(16 位)、DACR@0x4(8 位)、DADPR@0x5(8 位)、DAAMPCR@0x8(8 位)、DAASWCR@0x1C(8 位)
 */
#define ZL_DAC120 ((zl_dac120_t *)0x40172000u)
#define ZL_DAC121 ((zl_dac120_t *)0x40172100u)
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

#endif /* ZL_CHIP_REGISTERS_H */
