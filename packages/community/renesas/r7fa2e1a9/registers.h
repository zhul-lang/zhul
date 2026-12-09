/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：R7FA2E1A9（CPU CM23，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
  volatile uint32_t RESERVED_23C[691];
  volatile uint32_t MSPMPUSA;
  volatile uint32_t MSPMPUEA;
  volatile uint32_t RESERVED_D10[2];
  volatile uint32_t PSPMPUSA;
  volatile uint32_t PSPMPUEA;
} zl_rmpu_t;

/* RMPU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MMPUCTLA@0x0(16 位)、MMPUPTA@0x102(16 位)、MMPUACA0@0x200(16 位)、MMPUACA1@0x210(16 位)、MMPUACA2@0x220(16 位)、MMPUACA3@0x230(16 位)、SMPUCTL@0xC00(16 位)、SMPUMBIU@0xC10(16 位)、SMPUFBIU@0xC14(16 位)、SMPUSRAM0@0xC18(16 位)、SMPUP0BIU@0xC20(16 位)、SMPUP2BIU@0xC24(16 位)、SMPUP6BIU@0xC28(16 位)、MSPMPUOAD@0xD00(16 位)、MSPMPUCTL@0xD04(16 位)、MSPMPUPT@0xD06(16 位)、PSPMPUOAD@0xD10(16 位)、PSPMPUCTL@0xD14(16 位)、PSPMPUPT@0xD16(16 位)
 */
#define ZL_RMPU ((zl_rmpu_t *)0x40000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sram_t;

/* SRAM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PARIOAD@0x0(8 位)、SRAMPRCR@0x4(8 位)
 */
#define ZL_SRAM ((zl_sram_t *)0x40002000u)
typedef struct {
  volatile uint32_t RESERVED_0[1544];
  volatile uint32_t BUS3ERRADD;
  volatile uint32_t RESERVED_1824[3];
  volatile uint32_t BUS4ERRADD;
} zl_bus_t;

/* BUS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BUSMCNTSYS@0x1008(16 位)、BUSMCNTDMA@0x100C(16 位)、BUS3ERRSTAT@0x1824(8 位)、BUS4ERRSTAT@0x1834(8 位)
 */
#define ZL_BUS ((zl_bus_t *)0x40003000u)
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
   IRQCR0@0x0(8 位)、IRQCR1@0x1(8 位)、IRQCR2@0x2(8 位)、IRQCR3@0x3(8 位)、IRQCR4@0x4(8 位)、IRQCR5@0x5(8 位)、IRQCR6@0x6(8 位)、IRQCR7@0x7(8 位)、NMICR@0x100(8 位)、NMIER@0x120(16 位)、NMICLR@0x130(16 位)、NMISR@0x140(16 位)、IELEN@0x1C0(8 位)、SELSR0@0x200(16 位)
 */
#define ZL_ICU ((zl_icu_t *)0x40006000u)
typedef struct {
  volatile uint32_t DBGSTR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t DBGSTOPCR;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0x4001B000u)
typedef struct {
  volatile uint32_t RESERVED_0[7];
  volatile uint32_t MSTPCRA;
  volatile uint32_t SCKDIVCR;
  volatile uint32_t RESERVED_24[29];
  volatile uint32_t SNZREQCR0;
} zl_sysc_t;

/* SYSC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SBYCR@0xC(16 位)、SCKSCR@0x26(8 位)、MEMWAIT@0x31(8 位)、MOSCCR@0x32(8 位)、HOCOCR@0x36(8 位)、MOCOCR@0x38(8 位)、OSCSF@0x3C(8 位)、CKOCR@0x3E(8 位)、OSTDCR@0x40(8 位)、OSTDSR@0x41(8 位)、LPOPT@0x4C(8 位)、MOCOUTCR@0x61(8 位)、HOCOUTCR@0x62(8 位)、SNZCR@0x92(8 位)、SNZEDCR0@0x94(8 位)、PSMCR@0x9F(8 位)、OPCCR@0xA0(8 位)、MOSCWTCR@0xA2(8 位)、HOCOWTCR@0xA5(8 位)、SOPCCR@0xAA(8 位)、RSTSR1@0xC0(16 位)、LVD1CR1@0xE0(8 位)、LVD1SR@0xE1(8 位)、LVD2CR1@0xE2(8 位)、LVD2SR@0xE3(8 位)、PRCR@0x3FE(16 位)、SYOCDCR@0x40E(8 位)、RSTSR0@0x410(8 位)、RSTSR2@0x411(8 位)、MOMCR@0x413(8 位)、LVCMPCR@0x417(8 位)、LVDLVLR@0x418(8 位)、LVD1CR0@0x41A(8 位)、LVD2CR0@0x41B(8 位)、SOSCCR@0x480(8 位)、SOMCR@0x481(8 位)、SOMRG@0x482(8 位)、LOCOCR@0x490(8 位)、LOCOUTCR@0x492(8 位)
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
  volatile uint32_t P004PFS;
  volatile uint32_t P005PFS;
  volatile uint32_t P006PFS;
  volatile uint32_t P007PFS;
  volatile uint32_t P008PFS;
  volatile uint32_t RESERVED_24;
  volatile uint32_t P010PFS;
  volatile uint32_t P011PFS;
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
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t P212PFS;
  volatile uint32_t P213PFS;
  volatile uint32_t P214PFS;
  volatile uint32_t P215PFS;
  volatile uint32_t P300PFS;
  volatile uint32_t P301PFS;
  volatile uint32_t P302PFS;
  volatile uint32_t P303PFS;
  volatile uint32_t P304PFS;
  volatile uint32_t P305PFS;
  volatile uint32_t P306PFS;
  volatile uint32_t P307PFS;
  volatile uint32_t RESERVED_E0[8];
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
  volatile uint32_t RESERVED_130[4];
  volatile uint32_t P500PFS;
  volatile uint32_t P501PFS;
  volatile uint32_t P502PFS;
  volatile uint32_t P503PFS;
  volatile uint32_t P504PFS;
  volatile uint32_t P505PFS;
  volatile uint32_t RESERVED_158[71];
  volatile uint32_t P913PFS;
  volatile uint32_t P914PFS;
  volatile uint32_t P915PFS;
} zl_pfs_t;

/* PFS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   P000PFS_HA@0x2(16 位)、P000PFS_BY@0x3(8 位)、P001PFS_HA@0x6(16 位)、P001PFS_BY@0x7(8 位)、P002PFS_HA@0xA(16 位)、P002PFS_BY@0xB(8 位)、P003PFS_HA@0xE(16 位)、P003PFS_BY@0xF(8 位)、P004PFS_HA@0x12(16 位)、P004PFS_BY@0x13(8 位)、P005PFS_HA@0x16(16 位)、P005PFS_BY@0x17(8 位)、P006PFS_HA@0x1A(16 位)、P006PFS_BY@0x1B(8 位)、P007PFS_HA@0x1E(16 位)、P007PFS_BY@0x1F(8 位)、P008PFS_HA@0x22(16 位)、P008PFS_BY@0x23(8 位)、P010PFS_HA@0x2A(16 位)、P010PFS_BY@0x2B(8 位)、P011PFS_HA@0x2E(16 位)、P011PFS_BY@0x2F(8 位)、P012PFS_HA@0x32(16 位)、P012PFS_BY@0x33(8 位)、P013PFS_HA@0x36(16 位)、P013PFS_BY@0x37(8 位)、P014PFS_HA@0x3A(16 位)、P014PFS_BY@0x3B(8 位)、P015PFS_HA@0x3E(16 位)、P015PFS_BY@0x3F(8 位)、P100PFS_HA@0x42(16 位)、P100PFS_BY@0x43(8 位)、P101PFS_HA@0x46(16 位)、P101PFS_BY@0x47(8 位)、P102PFS_HA@0x4A(16 位)、P102PFS_BY@0x4B(8 位)、P103PFS_HA@0x4E(16 位)、P103PFS_BY@0x4F(8 位)、P104PFS_HA@0x52(16 位)、P104PFS_BY@0x53(8 位)、P105PFS_HA@0x56(16 位)、P105PFS_BY@0x57(8 位)、P106PFS_HA@0x5A(16 位)、P106PFS_BY@0x5B(8 位)、P107PFS_HA@0x5E(16 位)、P107PFS_BY@0x5F(8 位)、P108PFS_HA@0x62(16 位)、P108PFS_BY@0x63(8 位)、P109PFS_HA@0x66(16 位)、P109PFS_BY@0x67(8 位)、P110PFS_HA@0x6A(16 位)、P110PFS_BY@0x6B(8 位)、P111PFS_HA@0x6E(16 位)、P111PFS_BY@0x6F(8 位)、P112PFS_HA@0x72(16 位)、P112PFS_BY@0x73(8 位)、P113PFS_HA@0x76(16 位)、P113PFS_BY@0x77(8 位)、P114PFS_HA@0x7A(16 位)、P114PFS_BY@0x7B(8 位)、P115PFS_HA@0x7E(16 位)、P115PFS_BY@0x7F(8 位)、P200PFS_HA@0x82(16 位)、P200PFS_BY@0x83(8 位)、P201PFS_HA@0x86(16 位)、P201PFS_BY@0x87(8 位)、P202PFS_HA@0x8A(16 位)、P202PFS_BY@0x8B(8 位)、P203PFS_HA@0x8E(16 位)、P203PFS_BY@0x8F(8 位)、P204PFS_HA@0x92(16 位)、P204PFS_BY@0x93(8 位)、P205PFS_HA@0x96(16 位)、P205PFS_BY@0x97(8 位)、P206PFS_HA@0x9A(16 位)、P206PFS_BY@0x9B(8 位)、P207PFS_HA@0x9E(16 位)、P207PFS_BY@0x9F(8 位)、P208PFS_HA@0xA2(16 位)、P208PFS_BY@0xA3(8 位)、P212PFS_HA@0xB2(16 位)、P212PFS_BY@0xB3(8 位)、P213PFS_HA@0xB6(16 位)、P213PFS_BY@0xB7(8 位)、P214PFS_HA@0xBA(16 位)、P214PFS_BY@0xBB(8 位)、P215PFS_HA@0xBE(16 位)、P215PFS_BY@0xBF(8 位)、P300PFS_HA@0xC2(16 位)、P300PFS_BY@0xC3(8 位)、P301PFS_HA@0xC6(16 位)、P301PFS_BY@0xC7(8 位)、P302PFS_HA@0xCA(16 位)、P302PFS_BY@0xCB(8 位)、P303PFS_HA@0xCE(16 位)、P303PFS_BY@0xCF(8 位)、P304PFS_HA@0xD2(16 位)、P304PFS_BY@0xD3(8 位)、P305PFS_HA@0xD6(16 位)、P305PFS_BY@0xD7(8 位)、P306PFS_HA@0xDA(16 位)、P306PFS_BY@0xDB(8 位)、P307PFS_HA@0xDE(16 位)、P307PFS_BY@0xDF(8 位)、P400PFS_HA@0x102(16 位)、P400PFS_BY@0x103(8 位)、P401PFS_HA@0x106(16 位)、P401PFS_BY@0x107(8 位)、P402PFS_HA@0x10A(16 位)、P402PFS_BY@0x10B(8 位)、P403PFS_HA@0x10E(16 位)、P403PFS_BY@0x10F(8 位)、P404PFS_HA@0x112(16 位)、P404PFS_BY@0x113(8 位)、P405PFS_HA@0x116(16 位)、P405PFS_BY@0x117(8 位)、P406PFS_HA@0x11A(16 位)、P406PFS_BY@0x11B(8 位)、P407PFS_HA@0x11E(16 位)、P407PFS_BY@0x11F(8 位)、P408PFS_HA@0x122(16 位)、P408PFS_BY@0x123(8 位)、P409PFS_HA@0x126(16 位)、P409PFS_BY@0x127(8 位)、P410PFS_HA@0x12A(16 位)、P410PFS_BY@0x12B(8 位)、P411PFS_HA@0x12E(16 位)、P411PFS_BY@0x12F(8 位)、P500PFS_HA@0x142(16 位)、P500PFS_BY@0x143(8 位)、P501PFS_HA@0x146(16 位)、P501PFS_BY@0x147(8 位)、P502PFS_HA@0x14A(16 位)、P502PFS_BY@0x14B(8 位)、P503PFS_HA@0x14E(16 位)、P503PFS_BY@0x14F(8 位)、P504PFS_HA@0x152(16 位)、P504PFS_BY@0x153(8 位)、P505PFS_HA@0x156(16 位)、P505PFS_BY@0x157(8 位)、P913PFS_HA@0x276(16 位)、P913PFS_BY@0x277(8 位)、P914PFS_HA@0x27A(16 位)、P914PFS_BY@0x27B(8 位)、P915PFS_HA@0x27E(16 位)、P915PFS_BY@0x27F(8 位)、PWPR@0x503(8 位)、PRWCNTR@0x50F(8 位)
 */
#define ZL_PFS ((zl_pfs_t *)0x40040800u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_elc_t;

/* ELC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ELCR@0x0(8 位)、ELSEGR0@0x2(8 位)、ELSEGR1@0x4(8 位)、ELSR0@0x10(16 位)、ELSR1@0x14(16 位)、ELSR2@0x18(16 位)、ELSR3@0x1C(16 位)、ELSR8@0x30(16 位)、ELSR9@0x34(16 位)、ELSR12@0x40(16 位)、ELSR14@0x48(16 位)、ELSR15@0x4C(16 位)、ELSR18@0x58(16 位)
 */
#define ZL_ELC ((zl_elc_t *)0x40041000u)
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
   R64CNT@0x0(8 位)、BCNT0@0x2(8 位)、RSECCNT@0x2(8 位)、BCNT1@0x4(8 位)、RMINCNT@0x4(8 位)、BCNT2@0x6(8 位)、RHRCNT@0x6(8 位)、BCNT3@0x8(8 位)、RWKCNT@0x8(8 位)、RDAYCNT@0xA(8 位)、RMONCNT@0xC(8 位)、RYRCNT@0xE(16 位)、BCNT0AR@0x10(8 位)、RSECAR@0x10(8 位)、BCNT1AR@0x12(8 位)、RMINAR@0x12(8 位)、BCNT2AR@0x14(8 位)、RHRAR@0x14(8 位)、BCNT3AR@0x16(8 位)、RWKAR@0x16(8 位)、BCNT0AER@0x18(8 位)、RDAYAR@0x18(8 位)、BCNT1AER@0x1A(8 位)、RMONAR@0x1A(8 位)、BCNT2AER@0x1C(16 位)、RYRAR@0x1C(16 位)、BCNT3AER@0x1E(8 位)、RYRAREN@0x1E(8 位)、RCR1@0x22(8 位)、RCR2@0x24(8 位)、RCR2_BCNT@0x24(8 位)、RCR4@0x28(8 位)、RFRH@0x2A(16 位)、RFRL@0x2C(16 位)、RADJ@0x2E(8 位)
 */
#define ZL_RTC ((zl_rtc_t *)0x40044000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wdt_t;

/* WDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   WDTRR@0x0(8 位)、WDTCR@0x2(16 位)、WDTSR@0x4(16 位)、WDTRCR@0x6(8 位)、WDTCSTPR@0x8(8 位)
 */
#define ZL_WDT ((zl_wdt_t *)0x40044200u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iwdt_t;

/* IWDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IWDTRR@0x0(8 位)、IWDTSR@0x4(16 位)
 */
#define ZL_IWDT ((zl_iwdt_t *)0x40044400u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cac_t;

/* CAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CACR0@0x0(8 位)、CACR1@0x1(8 位)、CACR2@0x2(8 位)、CAICR@0x3(8 位)、CASTR@0x4(8 位)、CAULVR@0x6(16 位)、CALLVR@0x8(16 位)、CACNTBR@0xA(16 位)
 */
#define ZL_CAC ((zl_cac_t *)0x40044600u)
typedef struct {
  volatile uint32_t MSTPCRB;
  volatile uint32_t MSTPCRC;
  volatile uint32_t MSTPCRD;
} zl_mstp_t;

/* MSTP：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   LSMRWDIS@0xC(16 位)
 */
#define ZL_MSTP ((zl_mstp_t *)0x40047000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iic0_t;

/* IIC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ICCR1@0x0(8 位)、ICCR2@0x1(8 位)、ICMR1@0x2(8 位)、ICMR2@0x3(8 位)、ICMR3@0x4(8 位)、ICFER@0x5(8 位)、ICSER@0x6(8 位)、ICIER@0x7(8 位)、ICSR1@0x8(8 位)、ICSR2@0x9(8 位)、SARL0@0xA(8 位)、SARU0@0xB(8 位)、SARL1@0xC(8 位)、SARU1@0xD(8 位)、SARL2@0xE(8 位)、SARU2@0xF(8 位)、ICBRL@0x10(8 位)、ICBRH@0x11(8 位)、ICDRT@0x12(8 位)、ICDRR@0x13(8 位)
 */
#define ZL_IIC0 ((zl_iic0_t *)0x40053000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iic0wu_t;

/* IIC0WU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ICWUR@0x2(8 位)、ICWUR2@0x3(8 位)
 */
#define ZL_IIC0WU ((zl_iic0wu_t *)0x40053014u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_doc_t;

/* DOC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DOCR@0x0(8 位)、DODIR@0x2(16 位)、DODSR@0x4(16 位)
 */
#define ZL_DOC ((zl_doc_t *)0x40054100u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_adc120_t;

/* ADC120：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ADCSR@0x0(16 位)、ADANSA0@0x4(16 位)、ADANSA1@0x6(16 位)、ADADS0@0x8(16 位)、ADADS1@0xA(16 位)、ADADC@0xC(8 位)、ADCER@0xE(16 位)、ADSTRGR@0x10(16 位)、ADEXICR@0x12(16 位)、ADANSB0@0x14(16 位)、ADANSB1@0x16(16 位)、ADDBLDR@0x18(16 位)、ADTSDR@0x1A(16 位)、ADOCDR@0x1C(16 位)、ADRD@0x1E(16 位)、ADDR0@0x20(16 位)、ADDR1@0x22(16 位)、ADDR2@0x24(16 位)、ADDR3@0x26(16 位)、ADDR4@0x28(16 位)、ADDR5@0x2A(16 位)、ADDR6@0x2C(16 位)、ADDR7@0x2E(16 位)、ADDR8@0x30(16 位)、ADDR9@0x32(16 位)、ADDR10@0x34(16 位)、ADCTDR@0x40(16 位)、ADDR17@0x42(16 位)、ADDR18@0x44(16 位)、ADDR19@0x46(16 位)、ADDR20@0x48(16 位)、ADDR21@0x4A(16 位)、ADDR22@0x4C(16 位)、ADDISCR@0x7A(8 位)、ADACSR@0x7E(8 位)、ADGSPCR@0x80(16 位)、ADDBLDRA@0x84(16 位)、ADDBLDRB@0x86(16 位)、ADHVREFCNT@0x8A(8 位)、ADWINMON@0x8C(8 位)、ADCMPCR@0x90(16 位)、ADCMPANSER@0x92(8 位)、ADCMPLER@0x93(8 位)、ADCMPANSR0@0x94(16 位)、ADCMPANSR1@0x96(16 位)、ADCMPLR0@0x98(16 位)、ADCMPLR1@0x9A(16 位)、ADCMPDR0@0x9C(16 位)、ADCMPDR1@0x9E(16 位)、ADCMPSR0@0xA0(16 位)、ADCMPSR1@0xA2(16 位)、ADCMPSER@0xA4(8 位)、ADCMPBNSR@0xA6(8 位)、ADWINLLB@0xA8(16 位)、ADWINULB@0xAA(16 位)、ADCMPBSR@0xAC(8 位)、ADSSTRL@0xDD(8 位)、ADSSTRT@0xDE(8 位)、ADSSTRO@0xDF(8 位)、ADSSTR0@0xE0(8 位)、ADSSTR1@0xE1(8 位)、ADSSTR2@0xE2(8 位)、ADSSTR3@0xE3(8 位)、ADSSTR4@0xE4(8 位)、ADSSTR5@0xE5(8 位)、ADSSTR6@0xE6(8 位)、ADSSTR7@0xE7(8 位)、ADSSTR8@0xE8(8 位)、ADSSTR9@0xE9(8 位)、ADSSTR10@0xEA(8 位)
 */
#define ZL_ADC120 ((zl_adc120_t *)0x4005C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sci0_t;

/* SCI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_FIFO@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、FTDRHL@0xE(16 位)、TDRHL@0xE(16 位)、FTDRH@0xE(8 位)、FTDRL@0xF(8 位)、FRDRHL@0x10(16 位)、RDRHL@0x10(16 位)、FRDRH@0x10(8 位)、FRDRL@0x11(8 位)、MDDR@0x12(8 位)、DCCR@0x13(8 位)、FCR@0x14(16 位)、FDR@0x16(16 位)、LSR@0x18(16 位)、CDR@0x1A(16 位)、SPTR@0x1C(8 位)
 */
#define ZL_SCI0 ((zl_sci0_t *)0x40070000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sci1_t;

/* SCI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、TDRHL@0xE(16 位)、RDRHL@0x10(16 位)、MDDR@0x12(8 位)
 */
#define ZL_SCI1 ((zl_sci1_t *)0x40070020u)
#define ZL_SCI2 ((zl_sci1_t *)0x40070040u)
#define ZL_SCI9 ((zl_sci1_t *)0x40070120u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SPDR;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPCR@0x0(8 位)、SSLP@0x1(8 位)、SPPCR@0x2(8 位)、SPSR@0x3(8 位)、SPDR_HA@0x4(16 位)、SPDR_BY@0x4(8 位)、SPBR@0xA(8 位)、SPDCR@0xB(8 位)、SPCKD@0xC(8 位)、SSLND@0xD(8 位)、SPND@0xE(8 位)、SPCR2@0xF(8 位)、SPCMD0@0x10(16 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x40072000u)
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
#define ZL_GPT164 ((zl_gpt320_t *)0x40078400u)
#define ZL_GPT165 ((zl_gpt320_t *)0x40078500u)
#define ZL_GPT166 ((zl_gpt320_t *)0x40078600u)
#define ZL_GPT167 ((zl_gpt320_t *)0x40078700u)
#define ZL_GPT168 ((zl_gpt320_t *)0x40078800u)
#define ZL_GPT169 ((zl_gpt320_t *)0x40078900u)
typedef struct {
  volatile uint32_t OPSCR;
} zl_gpt_ops_t;

#define ZL_GPT_OPS ((zl_gpt_ops_t *)0x40078FF0u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_kint_t;

/* KINT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   KRCTL@0x0(8 位)、KRF@0x4(8 位)、KRM@0x8(8 位)
 */
#define ZL_KINT ((zl_kint_t *)0x40080000u)
typedef struct {
  volatile uint32_t CTSUCRA;
  volatile uint32_t CTSUCRB;
  volatile uint32_t CTSUMCH;
  volatile uint32_t CTSUCHACA;
  volatile uint32_t CTSUCHACB;
  volatile uint32_t CTSUCHTRCA;
  volatile uint32_t CTSUCHTRCB;
  volatile uint32_t CTSUSR;
  volatile uint32_t CTSUSO;
  volatile uint32_t CTSUSCNT;
  volatile uint32_t CTSUCALIB;
  volatile uint32_t CTSUSUCLKA;
  volatile uint32_t CTSUSUCLKB;
  volatile uint32_t CTSUCFCCNT;
} zl_ctsu_t;

/* CTSU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTSUCRAL@0x0(16 位)、CTSUCR0@0x0(8 位)、CTSUCR1@0x1(8 位)、CTSUCR2@0x2(8 位)、CTSUCR3@0x3(8 位)、CTSUCRBL@0x4(16 位)、CTSUSDPRS@0x4(8 位)、CTSUSST@0x5(8 位)、CTSUCRBH@0x6(16 位)、CTSUDCLKC@0x7(8 位)、CTSUMCHL@0x8(16 位)、CTSUMCH0@0x8(8 位)、CTSUMCH1@0x9(8 位)、CTSUMCHH@0xA(16 位)、CTSUMFAF@0xA(8 位)、CTSUCHACAL@0xC(16 位)、CTSUCHAC0@0xC(8 位)、CTSUCHAC1@0xD(8 位)、CTSUCHACAH@0xE(16 位)、CTSUCHAC2@0xE(8 位)、CTSUCHAC3@0xF(8 位)、CTSUCHACBL@0x10(16 位)、CTSUCHAC4@0x10(8 位)、CTSUCHTRCAL@0x14(16 位)、CTSUCHTRC0@0x14(8 位)、CTSUCHTRC1@0x15(8 位)、CTSUCHTRCAH@0x16(16 位)、CTSUCHTRC2@0x16(8 位)、CTSUCHTRC3@0x17(8 位)、CTSUCHTRCBL@0x18(16 位)、CTSUCHTRC4@0x18(8 位)、CTSUSRL@0x1C(16 位)、CTSUSR0@0x1C(8 位)、CTSUST@0x1D(8 位)、CTSUSRH@0x1E(16 位)、CTSUSR2@0x1E(8 位)、CTSUSO0@0x20(16 位)、CTSUSO1@0x22(16 位)、CTSUSC@0x24(16 位)、CTSUDBGR0@0x28(16 位)、CTSUDBGR1@0x2A(16 位)、CTSUSUCLK0@0x2C(16 位)、CTSUSUCLK1@0x2E(16 位)、CTSUSUCLK2@0x30(16 位)、CTSUSUCLK3@0x32(16 位)、CTSUCFCCNTL@0x34(16 位)
 */
#define ZL_CTSU ((zl_ctsu_t *)0x40082000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_agt0_t;

/* AGT0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   AGT@0x0(16 位)、AGTCMA@0x2(16 位)、AGTCMB@0x4(16 位)、AGTCR@0x8(8 位)、AGTMR1@0x9(8 位)、AGTMR2@0xA(8 位)、AGTIOC@0xC(8 位)、AGTISR@0xD(8 位)、AGTCMSR@0xE(8 位)、AGTIOSEL@0xF(8 位)
 */
#define ZL_AGT0 ((zl_agt0_t *)0x40084000u)
#define ZL_AGT1 ((zl_agt0_t *)0x40084100u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_acmplp_t;

/* ACMPLP：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   COMPMDR@0x0(8 位)、COMPFIR@0x1(8 位)、COMPOCR@0x2(8 位)
 */
#define ZL_ACMPLP ((zl_acmplp_t *)0x40085E00u)
typedef struct {
  volatile uint32_t RESERVED_0[138];
  volatile uint32_t TSCDR;
  volatile uint32_t RESERVED_22C[94];
  volatile uint32_t CTSUTRIMA;
  volatile uint32_t CTSUTRIMB;
} zl_flcn_t;

/* FLCN：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DFLCTL@0x90(8 位)、FPMCR@0x100(8 位)、FASR@0x104(8 位)、FSARL@0x108(16 位)、FSARH@0x110(16 位)、FCR@0x114(8 位)、FEARL@0x118(16 位)、FEARH@0x120(16 位)、FRESETR@0x124(8 位)、FSTATR1@0x12C(8 位)、FWBL0@0x130(16 位)、FWBH0@0x138(16 位)、FPR@0x180(8 位)、FPSR@0x184(8 位)、FRBL0@0x188(16 位)、FRBH0@0x190(16 位)、FSCMR@0x1C0(16 位)、FAWSMR@0x1C8(16 位)、FAWEMR@0x1D0(16 位)、FISR@0x1D8(8 位)、FEXCR@0x1DC(8 位)、FEAML@0x1E0(16 位)、FEAMH@0x1E8(16 位)、FSTATR2@0x1F0(16 位)、FENTRYR@0x3FB0(16 位)、FLDWAITR@0x3FC4(8 位)、PFBER@0x3FC8(8 位)
 */
#define ZL_FLCN ((zl_flcn_t *)0x407EC000u)

#endif /* ZL_CHIP_REGISTERS_H */
