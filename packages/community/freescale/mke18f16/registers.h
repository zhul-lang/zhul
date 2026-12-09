/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MKE18F16（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfe_flashconfig_t;

/* FTFE_FlashConfig：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BACKKEY3@0x0(8 位)、BACKKEY2@0x1(8 位)、BACKKEY1@0x2(8 位)、BACKKEY0@0x3(8 位)、BACKKEY7@0x4(8 位)、BACKKEY6@0x5(8 位)、BACKKEY5@0x6(8 位)、BACKKEY4@0x7(8 位)、FPROT3@0x8(8 位)、FPROT2@0x9(8 位)、FPROT1@0xA(8 位)、FPROT0@0xB(8 位)、FSEC@0xC(8 位)、FOPT@0xD(8 位)、FEPROT@0xE(8 位)、FDPROT@0xF(8 位)
 */
#define ZL_FTFE_FlashConfig ((zl_ftfe_flashconfig_t *)0x00000400u)
typedef struct {
  volatile uint32_t MPRA;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t PACRA;
  volatile uint32_t PACRB;
  volatile uint32_t PACRC;
  volatile uint32_t PACRD;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t OPACRA;
  volatile uint32_t OPACRB;
  volatile uint32_t OPACRC;
  volatile uint32_t OPACRD;
  volatile uint32_t OPACRE;
  volatile uint32_t OPACRF;
  volatile uint32_t OPACRG;
  volatile uint32_t OPACRH;
  volatile uint32_t OPACRI;
  volatile uint32_t OPACRJ;
  volatile uint32_t OPACRK;
  volatile uint32_t OPACRL;
  volatile uint32_t OPACRM;
  volatile uint32_t OPACRN;
  volatile uint32_t OPACRO;
  volatile uint32_t OPACRP;
  volatile uint32_t PACRU;
} zl_aips_t;

#define ZL_AIPS ((zl_aips_t *)0x40000000u)
typedef struct {
  volatile uint32_t CPxTYPE;
  volatile uint32_t CPxNUM;
  volatile uint32_t CPxMASTER;
  volatile uint32_t CPxCOUNT;
  volatile uint32_t CPxCFG0;
  volatile uint32_t CPxCFG1;
  volatile uint32_t CPxCFG2;
  volatile uint32_t CPxCFG3;
  volatile uint32_t CP0TYPE;
  volatile uint32_t CP0NUM;
  volatile uint32_t CP0MASTER;
  volatile uint32_t CP0COUNT;
  volatile uint32_t CP0CFG0;
  volatile uint32_t CP0CFG1;
  volatile uint32_t CP0CFG2;
  volatile uint32_t CP0CFG3;
  volatile uint32_t RESERVED_40[240];
  volatile uint32_t OCMDR0;
  volatile uint32_t OCMDR1;
  volatile uint32_t OCMDR2;
  volatile uint32_t OCMDR3;
} zl_mscm_t;

#define ZL_MSCM ((zl_mscm_t *)0x40001000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t ES;
  volatile uint32_t RESERVED_8;
  volatile uint32_t ERQ;
  volatile uint32_t RESERVED_10;
  volatile uint32_t EEI;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t INT;
  volatile uint32_t RESERVED_28;
  volatile uint32_t ERR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t HRS;
  volatile uint32_t RESERVED_38[3];
  volatile uint32_t EARS;
  volatile uint32_t RESERVED_48[1006];
  volatile uint32_t TCD0_SADDR;
  volatile uint32_t RESERVED_1004;
  union {
    volatile uint32_t TCD0_NBYTES_MLNO;
    volatile uint32_t TCD0_NBYTES_MLOFFNO;
    volatile uint32_t TCD0_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD0_SLAST;
  volatile uint32_t TCD0_DADDR;
  volatile uint32_t RESERVED_1014;
  volatile uint32_t TCD0_DLASTSGA;
  volatile uint32_t RESERVED_101C;
  volatile uint32_t TCD1_SADDR;
  volatile uint32_t RESERVED_1024;
  union {
    volatile uint32_t TCD1_NBYTES_MLNO;
    volatile uint32_t TCD1_NBYTES_MLOFFNO;
    volatile uint32_t TCD1_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD1_SLAST;
  volatile uint32_t TCD1_DADDR;
  volatile uint32_t RESERVED_1034;
  volatile uint32_t TCD1_DLASTSGA;
  volatile uint32_t RESERVED_103C;
  volatile uint32_t TCD2_SADDR;
  volatile uint32_t RESERVED_1044;
  union {
    volatile uint32_t TCD2_NBYTES_MLNO;
    volatile uint32_t TCD2_NBYTES_MLOFFNO;
    volatile uint32_t TCD2_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD2_SLAST;
  volatile uint32_t TCD2_DADDR;
  volatile uint32_t RESERVED_1054;
  volatile uint32_t TCD2_DLASTSGA;
  volatile uint32_t RESERVED_105C;
  volatile uint32_t TCD3_SADDR;
  volatile uint32_t RESERVED_1064;
  union {
    volatile uint32_t TCD3_NBYTES_MLNO;
    volatile uint32_t TCD3_NBYTES_MLOFFNO;
    volatile uint32_t TCD3_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD3_SLAST;
  volatile uint32_t TCD3_DADDR;
  volatile uint32_t RESERVED_1074;
  volatile uint32_t TCD3_DLASTSGA;
  volatile uint32_t RESERVED_107C;
  volatile uint32_t TCD4_SADDR;
  volatile uint32_t RESERVED_1084;
  union {
    volatile uint32_t TCD4_NBYTES_MLNO;
    volatile uint32_t TCD4_NBYTES_MLOFFNO;
    volatile uint32_t TCD4_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD4_SLAST;
  volatile uint32_t TCD4_DADDR;
  volatile uint32_t RESERVED_1094;
  volatile uint32_t TCD4_DLASTSGA;
  volatile uint32_t RESERVED_109C;
  volatile uint32_t TCD5_SADDR;
  volatile uint32_t RESERVED_10A4;
  union {
    volatile uint32_t TCD5_NBYTES_MLNO;
    volatile uint32_t TCD5_NBYTES_MLOFFNO;
    volatile uint32_t TCD5_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD5_SLAST;
  volatile uint32_t TCD5_DADDR;
  volatile uint32_t RESERVED_10B4;
  volatile uint32_t TCD5_DLASTSGA;
  volatile uint32_t RESERVED_10BC;
  volatile uint32_t TCD6_SADDR;
  volatile uint32_t RESERVED_10C4;
  union {
    volatile uint32_t TCD6_NBYTES_MLNO;
    volatile uint32_t TCD6_NBYTES_MLOFFNO;
    volatile uint32_t TCD6_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD6_SLAST;
  volatile uint32_t TCD6_DADDR;
  volatile uint32_t RESERVED_10D4;
  volatile uint32_t TCD6_DLASTSGA;
  volatile uint32_t RESERVED_10DC;
  volatile uint32_t TCD7_SADDR;
  volatile uint32_t RESERVED_10E4;
  union {
    volatile uint32_t TCD7_NBYTES_MLNO;
    volatile uint32_t TCD7_NBYTES_MLOFFNO;
    volatile uint32_t TCD7_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD7_SLAST;
  volatile uint32_t TCD7_DADDR;
  volatile uint32_t RESERVED_10F4;
  volatile uint32_t TCD7_DLASTSGA;
  volatile uint32_t RESERVED_10FC;
  volatile uint32_t TCD8_SADDR;
  volatile uint32_t RESERVED_1104;
  union {
    volatile uint32_t TCD8_NBYTES_MLNO;
    volatile uint32_t TCD8_NBYTES_MLOFFNO;
    volatile uint32_t TCD8_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD8_SLAST;
  volatile uint32_t TCD8_DADDR;
  volatile uint32_t RESERVED_1114;
  volatile uint32_t TCD8_DLASTSGA;
  volatile uint32_t RESERVED_111C;
  volatile uint32_t TCD9_SADDR;
  volatile uint32_t RESERVED_1124;
  union {
    volatile uint32_t TCD9_NBYTES_MLNO;
    volatile uint32_t TCD9_NBYTES_MLOFFNO;
    volatile uint32_t TCD9_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD9_SLAST;
  volatile uint32_t TCD9_DADDR;
  volatile uint32_t RESERVED_1134;
  volatile uint32_t TCD9_DLASTSGA;
  volatile uint32_t RESERVED_113C;
  volatile uint32_t TCD10_SADDR;
  volatile uint32_t RESERVED_1144;
  union {
    volatile uint32_t TCD10_NBYTES_MLNO;
    volatile uint32_t TCD10_NBYTES_MLOFFNO;
    volatile uint32_t TCD10_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD10_SLAST;
  volatile uint32_t TCD10_DADDR;
  volatile uint32_t RESERVED_1154;
  volatile uint32_t TCD10_DLASTSGA;
  volatile uint32_t RESERVED_115C;
  volatile uint32_t TCD11_SADDR;
  volatile uint32_t RESERVED_1164;
  union {
    volatile uint32_t TCD11_NBYTES_MLNO;
    volatile uint32_t TCD11_NBYTES_MLOFFNO;
    volatile uint32_t TCD11_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD11_SLAST;
  volatile uint32_t TCD11_DADDR;
  volatile uint32_t RESERVED_1174;
  volatile uint32_t TCD11_DLASTSGA;
  volatile uint32_t RESERVED_117C;
  volatile uint32_t TCD12_SADDR;
  volatile uint32_t RESERVED_1184;
  union {
    volatile uint32_t TCD12_NBYTES_MLNO;
    volatile uint32_t TCD12_NBYTES_MLOFFNO;
    volatile uint32_t TCD12_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD12_SLAST;
  volatile uint32_t TCD12_DADDR;
  volatile uint32_t RESERVED_1194;
  volatile uint32_t TCD12_DLASTSGA;
  volatile uint32_t RESERVED_119C;
  volatile uint32_t TCD13_SADDR;
  volatile uint32_t RESERVED_11A4;
  union {
    volatile uint32_t TCD13_NBYTES_MLNO;
    volatile uint32_t TCD13_NBYTES_MLOFFNO;
    volatile uint32_t TCD13_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD13_SLAST;
  volatile uint32_t TCD13_DADDR;
  volatile uint32_t RESERVED_11B4;
  volatile uint32_t TCD13_DLASTSGA;
  volatile uint32_t RESERVED_11BC;
  volatile uint32_t TCD14_SADDR;
  volatile uint32_t RESERVED_11C4;
  union {
    volatile uint32_t TCD14_NBYTES_MLNO;
    volatile uint32_t TCD14_NBYTES_MLOFFNO;
    volatile uint32_t TCD14_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD14_SLAST;
  volatile uint32_t TCD14_DADDR;
  volatile uint32_t RESERVED_11D4;
  volatile uint32_t TCD14_DLASTSGA;
  volatile uint32_t RESERVED_11DC;
  volatile uint32_t TCD15_SADDR;
  volatile uint32_t RESERVED_11E4;
  union {
    volatile uint32_t TCD15_NBYTES_MLNO;
    volatile uint32_t TCD15_NBYTES_MLOFFNO;
    volatile uint32_t TCD15_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD15_SLAST;
  volatile uint32_t TCD15_DADDR;
  volatile uint32_t RESERVED_11F4;
  volatile uint32_t TCD15_DLASTSGA;
} zl_dma_t;

/* DMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CEEI@0x18(8 位)、SEEI@0x19(8 位)、CERQ@0x1A(8 位)、SERQ@0x1B(8 位)、CDNE@0x1C(8 位)、SSRT@0x1D(8 位)、CERR@0x1E(8 位)、CINT@0x1F(8 位)、DCHPRI3@0x100(8 位)、DCHPRI2@0x101(8 位)、DCHPRI1@0x102(8 位)、DCHPRI0@0x103(8 位)、DCHPRI7@0x104(8 位)、DCHPRI6@0x105(8 位)、DCHPRI5@0x106(8 位)、DCHPRI4@0x107(8 位)、DCHPRI11@0x108(8 位)、DCHPRI10@0x109(8 位)、DCHPRI9@0x10A(8 位)、DCHPRI8@0x10B(8 位)、DCHPRI15@0x10C(8 位)、DCHPRI14@0x10D(8 位)、DCHPRI13@0x10E(8 位)、DCHPRI12@0x10F(8 位)、TCD0_SOFF@0x1004(16 位)、TCD0_ATTR@0x1006(16 位)、TCD0_DOFF@0x1014(16 位)、TCD0_CITER_ELINKNO@0x1016(16 位)、TCD0_CITER_ELINKYES@0x1016(16 位)、TCD0_CSR@0x101C(16 位)、TCD0_BITER_ELINKNO@0x101E(16 位)、TCD0_BITER_ELINKYES@0x101E(16 位)、TCD1_SOFF@0x1024(16 位)、TCD1_ATTR@0x1026(16 位)、TCD1_DOFF@0x1034(16 位)、TCD1_CITER_ELINKNO@0x1036(16 位)、TCD1_CITER_ELINKYES@0x1036(16 位)、TCD1_CSR@0x103C(16 位)、TCD1_BITER_ELINKNO@0x103E(16 位)、TCD1_BITER_ELINKYES@0x103E(16 位)、TCD2_SOFF@0x1044(16 位)、TCD2_ATTR@0x1046(16 位)、TCD2_DOFF@0x1054(16 位)、TCD2_CITER_ELINKNO@0x1056(16 位)、TCD2_CITER_ELINKYES@0x1056(16 位)、TCD2_CSR@0x105C(16 位)、TCD2_BITER_ELINKNO@0x105E(16 位)、TCD2_BITER_ELINKYES@0x105E(16 位)、TCD3_SOFF@0x1064(16 位)、TCD3_ATTR@0x1066(16 位)、TCD3_DOFF@0x1074(16 位)、TCD3_CITER_ELINKNO@0x1076(16 位)、TCD3_CITER_ELINKYES@0x1076(16 位)、TCD3_CSR@0x107C(16 位)、TCD3_BITER_ELINKNO@0x107E(16 位)、TCD3_BITER_ELINKYES@0x107E(16 位)、TCD4_SOFF@0x1084(16 位)、TCD4_ATTR@0x1086(16 位)、TCD4_DOFF@0x1094(16 位)、TCD4_CITER_ELINKNO@0x1096(16 位)、TCD4_CITER_ELINKYES@0x1096(16 位)、TCD4_CSR@0x109C(16 位)、TCD4_BITER_ELINKNO@0x109E(16 位)、TCD4_BITER_ELINKYES@0x109E(16 位)、TCD5_SOFF@0x10A4(16 位)、TCD5_ATTR@0x10A6(16 位)、TCD5_DOFF@0x10B4(16 位)、TCD5_CITER_ELINKNO@0x10B6(16 位)、TCD5_CITER_ELINKYES@0x10B6(16 位)、TCD5_CSR@0x10BC(16 位)、TCD5_BITER_ELINKNO@0x10BE(16 位)、TCD5_BITER_ELINKYES@0x10BE(16 位)、TCD6_SOFF@0x10C4(16 位)、TCD6_ATTR@0x10C6(16 位)、TCD6_DOFF@0x10D4(16 位)、TCD6_CITER_ELINKNO@0x10D6(16 位)、TCD6_CITER_ELINKYES@0x10D6(16 位)、TCD6_CSR@0x10DC(16 位)、TCD6_BITER_ELINKNO@0x10DE(16 位)、TCD6_BITER_ELINKYES@0x10DE(16 位)、TCD7_SOFF@0x10E4(16 位)、TCD7_ATTR@0x10E6(16 位)、TCD7_DOFF@0x10F4(16 位)、TCD7_CITER_ELINKNO@0x10F6(16 位)、TCD7_CITER_ELINKYES@0x10F6(16 位)、TCD7_CSR@0x10FC(16 位)、TCD7_BITER_ELINKNO@0x10FE(16 位)、TCD7_BITER_ELINKYES@0x10FE(16 位)、TCD8_SOFF@0x1104(16 位)、TCD8_ATTR@0x1106(16 位)、TCD8_DOFF@0x1114(16 位)、TCD8_CITER_ELINKNO@0x1116(16 位)、TCD8_CITER_ELINKYES@0x1116(16 位)、TCD8_CSR@0x111C(16 位)、TCD8_BITER_ELINKNO@0x111E(16 位)、TCD8_BITER_ELINKYES@0x111E(16 位)、TCD9_SOFF@0x1124(16 位)、TCD9_ATTR@0x1126(16 位)、TCD9_DOFF@0x1134(16 位)、TCD9_CITER_ELINKNO@0x1136(16 位)、TCD9_CITER_ELINKYES@0x1136(16 位)、TCD9_CSR@0x113C(16 位)、TCD9_BITER_ELINKNO@0x113E(16 位)、TCD9_BITER_ELINKYES@0x113E(16 位)、TCD10_SOFF@0x1144(16 位)、TCD10_ATTR@0x1146(16 位)、TCD10_DOFF@0x1154(16 位)、TCD10_CITER_ELINKNO@0x1156(16 位)、TCD10_CITER_ELINKYES@0x1156(16 位)、TCD10_CSR@0x115C(16 位)、TCD10_BITER_ELINKNO@0x115E(16 位)、TCD10_BITER_ELINKYES@0x115E(16 位)、TCD11_SOFF@0x1164(16 位)、TCD11_ATTR@0x1166(16 位)、TCD11_DOFF@0x1174(16 位)、TCD11_CITER_ELINKNO@0x1176(16 位)、TCD11_CITER_ELINKYES@0x1176(16 位)、TCD11_CSR@0x117C(16 位)、TCD11_BITER_ELINKNO@0x117E(16 位)、TCD11_BITER_ELINKYES@0x117E(16 位)、TCD12_SOFF@0x1184(16 位)、TCD12_ATTR@0x1186(16 位)、TCD12_DOFF@0x1194(16 位)、TCD12_CITER_ELINKNO@0x1196(16 位)、TCD12_CITER_ELINKYES@0x1196(16 位)、TCD12_CSR@0x119C(16 位)、TCD12_BITER_ELINKNO@0x119E(16 位)、TCD12_BITER_ELINKYES@0x119E(16 位)、TCD13_SOFF@0x11A4(16 位)、TCD13_ATTR@0x11A6(16 位)、TCD13_DOFF@0x11B4(16 位)、TCD13_CITER_ELINKNO@0x11B6(16 位)、TCD13_CITER_ELINKYES@0x11B6(16 位)、TCD13_CSR@0x11BC(16 位)、TCD13_BITER_ELINKNO@0x11BE(16 位)、TCD13_BITER_ELINKYES@0x11BE(16 位)、TCD14_SOFF@0x11C4(16 位)、TCD14_ATTR@0x11C6(16 位)、TCD14_DOFF@0x11D4(16 位)、TCD14_CITER_ELINKNO@0x11D6(16 位)、TCD14_CITER_ELINKYES@0x11D6(16 位)、TCD14_CSR@0x11DC(16 位)、TCD14_BITER_ELINKNO@0x11DE(16 位)、TCD14_BITER_ELINKYES@0x11DE(16 位)、TCD15_SOFF@0x11E4(16 位)、TCD15_ATTR@0x11E6(16 位)、TCD15_DOFF@0x11F4(16 位)、TCD15_CITER_ELINKNO@0x11F6(16 位)、TCD15_CITER_ELINKYES@0x11F6(16 位)、TCD15_CSR@0x11FC(16 位)、TCD15_BITER_ELINKNO@0x11FE(16 位)、TCD15_BITER_ELINKYES@0x11FE(16 位)
 */
#define ZL_DMA ((zl_dma_t *)0x40008000u)
typedef struct {
  volatile uint32_t CESR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t EAR0;
  volatile uint32_t EDR0;
  volatile uint32_t EAR1;
  volatile uint32_t EDR1;
  volatile uint32_t EAR2;
  volatile uint32_t EDR2;
  volatile uint32_t EAR3;
  volatile uint32_t EDR3;
  volatile uint32_t EAR4;
  volatile uint32_t EDR4;
  volatile uint32_t EAR5;
  volatile uint32_t EDR5;
  volatile uint32_t EAR6;
  volatile uint32_t EDR6;
  volatile uint32_t EAR7;
  volatile uint32_t EDR7;
  volatile uint32_t RESERVED_50[236];
  volatile uint32_t RGD0_WORD0;
  volatile uint32_t RGD0_WORD1;
  volatile uint32_t RGD0_WORD2;
  volatile uint32_t RGD0_WORD3;
  volatile uint32_t RGD1_WORD0;
  volatile uint32_t RGD1_WORD1;
  volatile uint32_t RGD1_WORD2;
  volatile uint32_t RGD1_WORD3;
  volatile uint32_t RGD2_WORD0;
  volatile uint32_t RGD2_WORD1;
  volatile uint32_t RGD2_WORD2;
  volatile uint32_t RGD2_WORD3;
  volatile uint32_t RGD3_WORD0;
  volatile uint32_t RGD3_WORD1;
  volatile uint32_t RGD3_WORD2;
  volatile uint32_t RGD3_WORD3;
  volatile uint32_t RGD4_WORD0;
  volatile uint32_t RGD4_WORD1;
  volatile uint32_t RGD4_WORD2;
  volatile uint32_t RGD4_WORD3;
  volatile uint32_t RGD5_WORD0;
  volatile uint32_t RGD5_WORD1;
  volatile uint32_t RGD5_WORD2;
  volatile uint32_t RGD5_WORD3;
  volatile uint32_t RGD6_WORD0;
  volatile uint32_t RGD6_WORD1;
  volatile uint32_t RGD6_WORD2;
  volatile uint32_t RGD6_WORD3;
  volatile uint32_t RGD7_WORD0;
  volatile uint32_t RGD7_WORD1;
  volatile uint32_t RGD7_WORD2;
  volatile uint32_t RGD7_WORD3;
  volatile uint32_t RESERVED_480[224];
  volatile uint32_t RGDAAC0;
  volatile uint32_t RGDAAC1;
  volatile uint32_t RGDAAC2;
  volatile uint32_t RGDAAC3;
  volatile uint32_t RGDAAC4;
  volatile uint32_t RGDAAC5;
  volatile uint32_t RGDAAC6;
  volatile uint32_t RGDAAC7;
} zl_mpu_t;

#define ZL_MPU ((zl_mpu_t *)0x4000D000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfe_t;

/* FTFE：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FSTAT@0x0(8 位)、FCNFG@0x1(8 位)、FSEC@0x2(8 位)、FOPT@0x3(8 位)、FCCOB3@0x4(8 位)、FCCOB2@0x5(8 位)、FCCOB1@0x6(8 位)、FCCOB0@0x7(8 位)、FCCOB7@0x8(8 位)、FCCOB6@0x9(8 位)、FCCOB5@0xA(8 位)、FCCOB4@0xB(8 位)、FCCOBB@0xC(8 位)、FCCOBA@0xD(8 位)、FCCOB9@0xE(8 位)、FCCOB8@0xF(8 位)、FPROT3@0x10(8 位)、FPROT2@0x11(8 位)、FPROT1@0x12(8 位)、FPROT0@0x13(8 位)、FEPROT@0x16(8 位)、FDPROT@0x17(8 位)、XACCH3@0x18(8 位)、XACCH2@0x19(8 位)、XACCH1@0x1A(8 位)、XACCH0@0x1B(8 位)、XACCL3@0x1C(8 位)、XACCL2@0x1D(8 位)、XACCL1@0x1E(8 位)、XACCL0@0x1F(8 位)、SACCH3@0x20(8 位)、SACCH2@0x21(8 位)、SACCH1@0x22(8 位)、SACCH0@0x23(8 位)、SACCL3@0x24(8 位)、SACCL2@0x25(8 位)、SACCL1@0x26(8 位)、SACCL0@0x27(8 位)、FACSS@0x28(8 位)、FACSN@0x2B(8 位)、FERSTAT@0x2E(8 位)、FERCNFG@0x2F(8 位)
 */
#define ZL_FTFE ((zl_ftfe_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dmamux_t;

/* DMAMUX：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CHCFG0@0x0(8 位)、CHCFG1@0x1(8 位)、CHCFG2@0x2(8 位)、CHCFG3@0x3(8 位)、CHCFG4@0x4(8 位)、CHCFG5@0x5(8 位)、CHCFG6@0x6(8 位)、CHCFG7@0x7(8 位)、CHCFG8@0x8(8 位)、CHCFG9@0x9(8 位)、CHCFG10@0xA(8 位)、CHCFG11@0xB(8 位)、CHCFG12@0xC(8 位)、CHCFG13@0xD(8 位)、CHCFG14@0xE(8 位)、CHCFG15@0xF(8 位)
 */
#define ZL_DMAMUX ((zl_dmamux_t *)0x40021000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t CTRL1;
  volatile uint32_t TIMER;
  volatile uint32_t RESERVED_C;
  volatile uint32_t RXMGMASK;
  volatile uint32_t RX14MASK;
  volatile uint32_t RX15MASK;
  volatile uint32_t ECR;
  volatile uint32_t ESR1;
  volatile uint32_t RESERVED_24;
  volatile uint32_t IMASK1;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t IFLAG1;
  volatile uint32_t CTRL2;
  volatile uint32_t ESR2;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t CRCR;
  volatile uint32_t RXFGMASK;
  volatile uint32_t RXFIR;
  volatile uint32_t CBT;
  volatile uint32_t RESERVED_54[11];
  volatile uint32_t CS0;
  volatile uint32_t ID0;
  volatile uint32_t WORD00;
  volatile uint32_t WORD10;
  volatile uint32_t CS1;
  volatile uint32_t ID1;
  volatile uint32_t WORD01;
  volatile uint32_t WORD11;
  volatile uint32_t CS2;
  volatile uint32_t ID2;
  volatile uint32_t WORD02;
  volatile uint32_t WORD12;
  volatile uint32_t CS3;
  volatile uint32_t ID3;
  volatile uint32_t WORD03;
  volatile uint32_t WORD13;
  volatile uint32_t CS4;
  volatile uint32_t ID4;
  volatile uint32_t WORD04;
  volatile uint32_t WORD14;
  volatile uint32_t CS5;
  volatile uint32_t ID5;
  volatile uint32_t WORD05;
  volatile uint32_t WORD15;
  volatile uint32_t CS6;
  volatile uint32_t ID6;
  volatile uint32_t WORD06;
  volatile uint32_t WORD16;
  volatile uint32_t CS7;
  volatile uint32_t ID7;
  volatile uint32_t WORD07;
  volatile uint32_t WORD17;
  volatile uint32_t CS8;
  volatile uint32_t ID8;
  volatile uint32_t WORD08;
  volatile uint32_t WORD18;
  volatile uint32_t CS9;
  volatile uint32_t ID9;
  volatile uint32_t WORD09;
  volatile uint32_t WORD19;
  volatile uint32_t CS10;
  volatile uint32_t ID10;
  volatile uint32_t WORD010;
  volatile uint32_t WORD110;
  volatile uint32_t CS11;
  volatile uint32_t ID11;
  volatile uint32_t WORD011;
  volatile uint32_t WORD111;
  volatile uint32_t CS12;
  volatile uint32_t ID12;
  volatile uint32_t WORD012;
  volatile uint32_t WORD112;
  volatile uint32_t CS13;
  volatile uint32_t ID13;
  volatile uint32_t WORD013;
  volatile uint32_t WORD113;
  volatile uint32_t CS14;
  volatile uint32_t ID14;
  volatile uint32_t WORD014;
  volatile uint32_t WORD114;
  volatile uint32_t CS15;
  volatile uint32_t ID15;
  volatile uint32_t WORD015;
  volatile uint32_t WORD115;
  volatile uint32_t CS16;
  volatile uint32_t ID16;
  volatile uint32_t WORD016;
  volatile uint32_t WORD116;
  volatile uint32_t CS17;
  volatile uint32_t ID17;
  volatile uint32_t WORD017;
  volatile uint32_t WORD117;
  volatile uint32_t CS18;
  volatile uint32_t ID18;
  volatile uint32_t WORD018;
  volatile uint32_t WORD118;
  volatile uint32_t CS19;
  volatile uint32_t ID19;
  volatile uint32_t WORD019;
  volatile uint32_t WORD119;
  volatile uint32_t CS20;
  volatile uint32_t ID20;
  volatile uint32_t WORD020;
  volatile uint32_t WORD120;
  volatile uint32_t CS21;
  volatile uint32_t ID21;
  volatile uint32_t WORD021;
  volatile uint32_t WORD121;
  volatile uint32_t CS22;
  volatile uint32_t ID22;
  volatile uint32_t WORD022;
  volatile uint32_t WORD122;
  volatile uint32_t CS23;
  volatile uint32_t ID23;
  volatile uint32_t WORD023;
  volatile uint32_t WORD123;
  volatile uint32_t CS24;
  volatile uint32_t ID24;
  volatile uint32_t WORD024;
  volatile uint32_t WORD124;
  volatile uint32_t CS25;
  volatile uint32_t ID25;
  volatile uint32_t WORD025;
  volatile uint32_t WORD125;
  volatile uint32_t CS26;
  volatile uint32_t ID26;
  volatile uint32_t WORD026;
  volatile uint32_t WORD126;
  volatile uint32_t CS27;
  volatile uint32_t ID27;
  volatile uint32_t WORD027;
  volatile uint32_t WORD127;
  volatile uint32_t CS28;
  volatile uint32_t ID28;
  volatile uint32_t WORD028;
  volatile uint32_t WORD128;
  volatile uint32_t CS29;
  volatile uint32_t ID29;
  volatile uint32_t WORD029;
  volatile uint32_t WORD129;
  volatile uint32_t CS30;
  volatile uint32_t ID30;
  volatile uint32_t WORD030;
  volatile uint32_t WORD130;
  volatile uint32_t CS31;
  volatile uint32_t ID31;
  volatile uint32_t WORD031;
  volatile uint32_t WORD131;
  volatile uint32_t CS32;
  volatile uint32_t ID32;
  volatile uint32_t WORD032;
  volatile uint32_t WORD132;
  volatile uint32_t CS33;
  volatile uint32_t ID33;
  volatile uint32_t WORD033;
  volatile uint32_t WORD133;
  volatile uint32_t CS34;
  volatile uint32_t ID34;
  volatile uint32_t WORD034;
  volatile uint32_t WORD134;
  volatile uint32_t CS35;
  volatile uint32_t ID35;
  volatile uint32_t WORD035;
  volatile uint32_t WORD135;
  volatile uint32_t CS36;
  volatile uint32_t ID36;
  volatile uint32_t WORD036;
  volatile uint32_t WORD136;
  volatile uint32_t CS37;
  volatile uint32_t ID37;
  volatile uint32_t WORD037;
  volatile uint32_t WORD137;
  volatile uint32_t CS38;
  volatile uint32_t ID38;
  volatile uint32_t WORD038;
  volatile uint32_t WORD138;
  volatile uint32_t CS39;
  volatile uint32_t ID39;
  volatile uint32_t WORD039;
  volatile uint32_t WORD139;
  volatile uint32_t CS40;
  volatile uint32_t ID40;
  volatile uint32_t WORD040;
  volatile uint32_t WORD140;
  volatile uint32_t CS41;
  volatile uint32_t ID41;
  volatile uint32_t WORD041;
  volatile uint32_t WORD141;
  volatile uint32_t CS42;
  volatile uint32_t ID42;
  volatile uint32_t WORD042;
  volatile uint32_t WORD142;
  volatile uint32_t CS43;
  volatile uint32_t ID43;
  volatile uint32_t WORD043;
  volatile uint32_t WORD143;
  volatile uint32_t CS44;
  volatile uint32_t ID44;
  volatile uint32_t WORD044;
  volatile uint32_t WORD144;
  volatile uint32_t CS45;
  volatile uint32_t ID45;
  volatile uint32_t WORD045;
  volatile uint32_t WORD145;
  volatile uint32_t CS46;
  volatile uint32_t ID46;
  volatile uint32_t WORD046;
  volatile uint32_t WORD146;
  volatile uint32_t CS47;
  volatile uint32_t ID47;
  volatile uint32_t WORD047;
  volatile uint32_t WORD147;
  volatile uint32_t CS48;
  volatile uint32_t ID48;
  volatile uint32_t WORD048;
  volatile uint32_t WORD148;
  volatile uint32_t CS49;
  volatile uint32_t ID49;
  volatile uint32_t WORD049;
  volatile uint32_t WORD149;
  volatile uint32_t CS50;
  volatile uint32_t ID50;
  volatile uint32_t WORD050;
  volatile uint32_t WORD150;
  volatile uint32_t CS51;
  volatile uint32_t ID51;
  volatile uint32_t WORD051;
  volatile uint32_t WORD151;
  volatile uint32_t CS52;
  volatile uint32_t ID52;
  volatile uint32_t WORD052;
  volatile uint32_t WORD152;
  volatile uint32_t CS53;
  volatile uint32_t ID53;
  volatile uint32_t WORD053;
  volatile uint32_t WORD153;
  volatile uint32_t CS54;
  volatile uint32_t ID54;
  volatile uint32_t WORD054;
  volatile uint32_t WORD154;
  volatile uint32_t CS55;
  volatile uint32_t ID55;
  volatile uint32_t WORD055;
  volatile uint32_t WORD155;
  volatile uint32_t CS56;
  volatile uint32_t ID56;
  volatile uint32_t WORD056;
  volatile uint32_t WORD156;
  volatile uint32_t CS57;
  volatile uint32_t ID57;
  volatile uint32_t WORD057;
  volatile uint32_t WORD157;
  volatile uint32_t CS58;
  volatile uint32_t ID58;
  volatile uint32_t WORD058;
  volatile uint32_t WORD158;
  volatile uint32_t CS59;
  volatile uint32_t ID59;
  volatile uint32_t WORD059;
  volatile uint32_t WORD159;
  volatile uint32_t CS60;
  volatile uint32_t ID60;
  volatile uint32_t WORD060;
  volatile uint32_t WORD160;
  volatile uint32_t CS61;
  volatile uint32_t ID61;
  volatile uint32_t WORD061;
  volatile uint32_t WORD161;
  volatile uint32_t CS62;
  volatile uint32_t ID62;
  volatile uint32_t WORD062;
  volatile uint32_t WORD162;
  volatile uint32_t CS63;
  volatile uint32_t ID63;
  volatile uint32_t WORD063;
  volatile uint32_t WORD163;
  volatile uint32_t RESERVED_480[256];
  volatile uint32_t RXIMR0;
  volatile uint32_t RXIMR1;
  volatile uint32_t RXIMR2;
  volatile uint32_t RXIMR3;
  volatile uint32_t RXIMR4;
  volatile uint32_t RXIMR5;
  volatile uint32_t RXIMR6;
  volatile uint32_t RXIMR7;
  volatile uint32_t RXIMR8;
  volatile uint32_t RXIMR9;
  volatile uint32_t RXIMR10;
  volatile uint32_t RXIMR11;
  volatile uint32_t RXIMR12;
  volatile uint32_t RXIMR13;
  volatile uint32_t RXIMR14;
  volatile uint32_t RXIMR15;
  volatile uint32_t RESERVED_8C0[144];
  volatile uint32_t CTRL1_PN;
  volatile uint32_t CTRL2_PN;
  volatile uint32_t WU_MTC;
  volatile uint32_t FLT_ID1;
  volatile uint32_t FLT_DLC;
  volatile uint32_t PL1_LO;
  volatile uint32_t PL1_HI;
  volatile uint32_t FLT_ID2_IDMASK;
  volatile uint32_t PL2_PLMASK_LO;
  volatile uint32_t PL2_PLMASK_HI;
  volatile uint32_t RESERVED_B28[6];
  volatile uint32_t WMB0_CS;
  volatile uint32_t WMB0_ID;
  volatile uint32_t WMB0_D03;
  volatile uint32_t WMB0_D47;
  volatile uint32_t WMB1_CS;
  volatile uint32_t WMB1_ID;
  volatile uint32_t WMB1_D03;
  volatile uint32_t WMB1_D47;
  volatile uint32_t WMB2_CS;
  volatile uint32_t WMB2_ID;
  volatile uint32_t WMB2_D03;
  volatile uint32_t WMB2_D47;
  volatile uint32_t WMB3_CS;
  volatile uint32_t WMB3_ID;
  volatile uint32_t WMB3_D03;
  volatile uint32_t WMB3_D47;
} zl_can0_t;

#define ZL_CAN0 ((zl_can0_t *)0x40024000u)
#define ZL_CAN1 ((zl_can0_t *)0x40025000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t C2SC;
  volatile uint32_t C2V;
  volatile uint32_t C3SC;
  volatile uint32_t C3V;
  volatile uint32_t C4SC;
  volatile uint32_t C4V;
  volatile uint32_t C5SC;
  volatile uint32_t C5V;
  volatile uint32_t C6SC;
  volatile uint32_t C6V;
  volatile uint32_t C7SC;
  volatile uint32_t C7V;
  volatile uint32_t CNTIN;
  volatile uint32_t STATUS;
  volatile uint32_t MODE;
  volatile uint32_t SYNC;
  volatile uint32_t OUTINIT;
  volatile uint32_t OUTMASK;
  volatile uint32_t COMBINE;
  volatile uint32_t DEADTIME;
  volatile uint32_t EXTTRIG;
  volatile uint32_t POL;
  volatile uint32_t FMS;
  volatile uint32_t FILTER;
  volatile uint32_t FLTCTRL;
  volatile uint32_t QDCTRL;
  volatile uint32_t CONF;
  volatile uint32_t FLTPOL;
  volatile uint32_t SYNCONF;
  volatile uint32_t INVCTRL;
  volatile uint32_t SWOCTRL;
  volatile uint32_t PWMLOAD;
  volatile uint32_t HCR;
} zl_ftm0_t;

#define ZL_FTM0 ((zl_ftm0_t *)0x40038000u)
#define ZL_FTM1 ((zl_ftm0_t *)0x40039000u)
#define ZL_FTM2 ((zl_ftm0_t *)0x4003A000u)
#define ZL_FTM3 ((zl_ftm0_t *)0x40026000u)
typedef struct {
  volatile uint32_t SC1A;
  volatile uint32_t SC1B;
  volatile uint32_t SC1C;
  volatile uint32_t SC1D;
  volatile uint32_t SC1E;
  volatile uint32_t SC1F;
  volatile uint32_t SC1G;
  volatile uint32_t SC1H;
  volatile uint32_t SC1I;
  volatile uint32_t SC1J;
  volatile uint32_t SC1K;
  volatile uint32_t SC1L;
  volatile uint32_t SC1M;
  volatile uint32_t SC1N;
  volatile uint32_t SC1O;
  volatile uint32_t SC1P;
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t RA;
  volatile uint32_t RB;
  volatile uint32_t RC;
  volatile uint32_t RD;
  volatile uint32_t RE;
  volatile uint32_t RF;
  volatile uint32_t RG;
  volatile uint32_t RH;
  volatile uint32_t RI;
  volatile uint32_t RJ;
  volatile uint32_t RK;
  volatile uint32_t RL;
  volatile uint32_t RM;
  volatile uint32_t RN;
  volatile uint32_t RO;
  volatile uint32_t RP;
  volatile uint32_t CV1;
  volatile uint32_t CV2;
  volatile uint32_t SC2;
  volatile uint32_t SC3;
  volatile uint32_t BASE_OFS;
  volatile uint32_t OFS;
  volatile uint32_t USR_OFS;
  volatile uint32_t XOFS;
  volatile uint32_t YOFS;
  volatile uint32_t G;
  volatile uint32_t UG;
  volatile uint32_t CLPS;
  volatile uint32_t CLP3;
  volatile uint32_t CLP2;
  volatile uint32_t CLP1;
  volatile uint32_t CLP0;
  volatile uint32_t CLPX;
  volatile uint32_t CLP9;
  volatile uint32_t CLPS_OFS;
  volatile uint32_t CLP3_OFS;
  volatile uint32_t CLP2_OFS;
  volatile uint32_t CLP1_OFS;
  volatile uint32_t CLP0_OFS;
  volatile uint32_t CLPX_OFS;
  volatile uint32_t CLP9_OFS;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x4003B000u)
#define ZL_ADC1 ((zl_adc0_t *)0x40027000u)
#define ZL_ADC2 ((zl_adc0_t *)0x4003C000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t DER;
  volatile uint32_t CFGR0;
  volatile uint32_t CFGR1;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t DMR0;
  volatile uint32_t DMR1;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t CCR;
  volatile uint32_t RESERVED_44[5];
  volatile uint32_t FCR;
  volatile uint32_t FSR;
  volatile uint32_t TCR;
  volatile uint32_t TDR;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t RSR;
  volatile uint32_t RDR;
} zl_lpspi0_t;

#define ZL_LPSPI0 ((zl_lpspi0_t *)0x4002C000u)
#define ZL_LPSPI1 ((zl_lpspi0_t *)0x4002D000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t MOD;
  volatile uint32_t CNT;
  volatile uint32_t IDLY;
  volatile uint32_t CH0C1;
  volatile uint32_t CH0S;
  volatile uint32_t CH0DLY0;
  volatile uint32_t CH0DLY1;
  volatile uint32_t CH0DLY2;
  volatile uint32_t CH0DLY3;
  volatile uint32_t CH0DLY4;
  volatile uint32_t CH0DLY5;
  volatile uint32_t CH0DLY6;
  volatile uint32_t CH0DLY7;
  volatile uint32_t CH1C1;
  volatile uint32_t CH1S;
  volatile uint32_t CH1DLY0;
  volatile uint32_t CH1DLY1;
  volatile uint32_t CH1DLY2;
  volatile uint32_t CH1DLY3;
  volatile uint32_t CH1DLY4;
  volatile uint32_t CH1DLY5;
  volatile uint32_t CH1DLY6;
  volatile uint32_t CH1DLY7;
  volatile uint32_t RESERVED_60[60];
  volatile uint32_t DACINTC;
  volatile uint32_t DACINT;
  volatile uint32_t RESERVED_158[14];
  volatile uint32_t POEN;
  volatile uint32_t PODLY;
} zl_pdb0_t;

#define ZL_PDB0 ((zl_pdb0_t *)0x40036000u)
#define ZL_PDB1 ((zl_pdb0_t *)0x40031000u)
#define ZL_PDB2 ((zl_pdb0_t *)0x40033000u)
typedef struct {
  volatile uint32_t DATA;
  volatile uint32_t GPOLY;
  volatile uint32_t CTRL;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DATAL@0x0(16 位)、DATALL@0x0(8 位)、DATALU@0x1(8 位)、DATAH@0x2(16 位)、DATAHL@0x2(8 位)、DATAHU@0x3(8 位)、GPOLYL@0x4(16 位)、GPOLYLL@0x4(8 位)、GPOLYLU@0x5(8 位)、GPOLYH@0x6(16 位)、GPOLYHL@0x6(8 位)、GPOLYHU@0x7(8 位)、CTRLHU@0xB(8 位)
 */
#define ZL_CRC ((zl_crc_t *)0x40032000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t MCR;
  volatile uint32_t MSR;
  volatile uint32_t MIER;
  volatile uint32_t SETTEN;
  volatile uint32_t CLRTEN;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t TVAL0;
  volatile uint32_t CVAL0;
  volatile uint32_t TCTRL0;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t TVAL1;
  volatile uint32_t CVAL1;
  volatile uint32_t TCTRL1;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t TVAL2;
  volatile uint32_t CVAL2;
  volatile uint32_t TCTRL2;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t TVAL3;
  volatile uint32_t CVAL3;
  volatile uint32_t TCTRL3;
} zl_lpit0_t;

#define ZL_LPIT0 ((zl_lpit0_t *)0x40037000u)
typedef struct {
  volatile uint32_t TSR;
  volatile uint32_t TPR;
  volatile uint32_t TAR;
  volatile uint32_t TCR;
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t LR;
  volatile uint32_t IER;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x4003D000u)
typedef struct {
  volatile uint32_t DAT0;
  volatile uint32_t DAT1;
  volatile uint32_t DAT2;
  volatile uint32_t DAT3;
  volatile uint32_t DAT4;
  volatile uint32_t DAT5;
  volatile uint32_t DAT6;
  volatile uint32_t DAT7;
  volatile uint32_t STATCTRL;
} zl_dac0_t;

#define ZL_DAC0 ((zl_dac0_t *)0x4003F000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t PSR;
  volatile uint32_t CMR;
  volatile uint32_t CNR;
} zl_lptmr0_t;

#define ZL_LPTMR0 ((zl_lptmr0_t *)0x40040000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CHIPCTL;
  volatile uint32_t RESERVED_8;
  volatile uint32_t FTMOPT0;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t ADCOPT;
  volatile uint32_t FTMOPT1;
  volatile uint32_t RESERVED_20;
  volatile uint32_t SDID;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t PLATCGC;
  volatile uint32_t RESERVED_44[2];
  volatile uint32_t FCFG1;
  volatile uint32_t FCFG2;
  volatile uint32_t UIDH;
  volatile uint32_t UIDMH;
  volatile uint32_t UIDML;
  volatile uint32_t UIDL;
  volatile uint32_t RESERVED_64;
  volatile uint32_t CLKDIV4;
  volatile uint32_t MISCTRL;
} zl_sim_t;

#define ZL_SIM ((zl_sim_t *)0x40048000u)
typedef struct {
  volatile uint32_t PCR0;
  volatile uint32_t PCR1;
  volatile uint32_t PCR2;
  volatile uint32_t PCR3;
  volatile uint32_t PCR4;
  volatile uint32_t PCR5;
  volatile uint32_t PCR6;
  volatile uint32_t PCR7;
  volatile uint32_t PCR8;
  volatile uint32_t PCR9;
  volatile uint32_t PCR10;
  volatile uint32_t PCR11;
  volatile uint32_t PCR12;
  volatile uint32_t PCR13;
  volatile uint32_t PCR14;
  volatile uint32_t PCR15;
  volatile uint32_t PCR16;
  volatile uint32_t PCR17;
  volatile uint32_t PCR18;
  volatile uint32_t PCR19;
  volatile uint32_t PCR20;
  volatile uint32_t PCR21;
  volatile uint32_t PCR22;
  volatile uint32_t PCR23;
  volatile uint32_t PCR24;
  volatile uint32_t PCR25;
  volatile uint32_t PCR26;
  volatile uint32_t PCR27;
  volatile uint32_t PCR28;
  volatile uint32_t PCR29;
  volatile uint32_t PCR30;
  volatile uint32_t PCR31;
  volatile uint32_t GPCLR;
  volatile uint32_t GPCHR;
  volatile uint32_t RESERVED_88[6];
  volatile uint32_t ISFR;
  volatile uint32_t RESERVED_A4[7];
  volatile uint32_t DFER;
  volatile uint32_t DFCR;
  volatile uint32_t DFWR;
} zl_porta_t;

#define ZL_PORTA ((zl_porta_t *)0x40049000u)
#define ZL_PORTB ((zl_porta_t *)0x4004A000u)
#define ZL_PORTC ((zl_porta_t *)0x4004B000u)
#define ZL_PORTD ((zl_porta_t *)0x4004C000u)
#define ZL_PORTE ((zl_porta_t *)0x4004D000u)
typedef struct {
  volatile uint32_t CS;
  volatile uint32_t CNT;
  volatile uint32_t TOVAL;
  volatile uint32_t WIN;
} zl_wdog_t;

#define ZL_WDOG ((zl_wdog_t *)0x40052000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pwt_t;

/* PWT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CS@0x0(8 位)、CR@0x1(8 位)、PPH@0x2(8 位)、PPL@0x3(8 位)、NPH@0x4(8 位)、NPL@0x5(8 位)、CNTH@0x6(8 位)、CNTL@0x7(8 位)
 */
#define ZL_PWT ((zl_pwt_t *)0x40056000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t CTRL;
  volatile uint32_t PIN;
  volatile uint32_t SHIFTSTAT;
  volatile uint32_t SHIFTERR;
  volatile uint32_t TIMSTAT;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t SHIFTSIEN;
  volatile uint32_t SHIFTEIEN;
  volatile uint32_t TIMIEN;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SHIFTSDEN;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t SHIFTSTATE;
  volatile uint32_t RESERVED_44[15];
  volatile uint32_t SHIFTCTL0;
  volatile uint32_t SHIFTCTL1;
  volatile uint32_t SHIFTCTL2;
  volatile uint32_t SHIFTCTL3;
  volatile uint32_t RESERVED_90[28];
  volatile uint32_t SHIFTCFG0;
  volatile uint32_t SHIFTCFG1;
  volatile uint32_t SHIFTCFG2;
  volatile uint32_t SHIFTCFG3;
  volatile uint32_t RESERVED_110[60];
  volatile uint32_t SHIFTBUF0;
  volatile uint32_t SHIFTBUF1;
  volatile uint32_t SHIFTBUF2;
  volatile uint32_t SHIFTBUF3;
  volatile uint32_t RESERVED_210[28];
  volatile uint32_t SHIFTBUFBIS0;
  volatile uint32_t SHIFTBUFBIS1;
  volatile uint32_t SHIFTBUFBIS2;
  volatile uint32_t SHIFTBUFBIS3;
  volatile uint32_t RESERVED_290[28];
  volatile uint32_t SHIFTBUFBYS0;
  volatile uint32_t SHIFTBUFBYS1;
  volatile uint32_t SHIFTBUFBYS2;
  volatile uint32_t SHIFTBUFBYS3;
  volatile uint32_t RESERVED_310[28];
  volatile uint32_t SHIFTBUFBBS0;
  volatile uint32_t SHIFTBUFBBS1;
  volatile uint32_t SHIFTBUFBBS2;
  volatile uint32_t SHIFTBUFBBS3;
  volatile uint32_t RESERVED_390[28];
  volatile uint32_t TIMCTL0;
  volatile uint32_t TIMCTL1;
  volatile uint32_t TIMCTL2;
  volatile uint32_t TIMCTL3;
  volatile uint32_t RESERVED_410[28];
  volatile uint32_t TIMCFG0;
  volatile uint32_t TIMCFG1;
  volatile uint32_t TIMCFG2;
  volatile uint32_t TIMCFG3;
  volatile uint32_t RESERVED_490[28];
  volatile uint32_t TIMCMP0;
  volatile uint32_t TIMCMP1;
  volatile uint32_t TIMCMP2;
  volatile uint32_t TIMCMP3;
} zl_flexio_t;

#define ZL_FLEXIO ((zl_flexio_t *)0x4005A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_osc32_t;

/* OSC32：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR@0x0(8 位)
 */
#define ZL_OSC32 ((zl_osc32_t *)0x40060000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ewm_t;

/* EWM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SERV@0x1(8 位)、CMPL@0x2(8 位)、CMPH@0x3(8 位)、CLKPRESCALER@0x5(8 位)
 */
#define ZL_EWM ((zl_ewm_t *)0x40061000u)
typedef struct {
  volatile uint32_t TRGMUX_DMAMUX0;
  volatile uint32_t TRGMUX_EXTOUT0;
  volatile uint32_t TRGMUX_EXTOUT1;
  volatile uint32_t TRGMUX_ADC0;
  volatile uint32_t TRGMUX_ADC1;
  volatile uint32_t TRGMUX_ADC2;
  volatile uint32_t TRGMUX_DAC0;
  volatile uint32_t TRGMUX_CMP0;
  volatile uint32_t TRGMUX_CMP1;
  volatile uint32_t TRGMUX_CMP2;
  volatile uint32_t TRGMUX_FTM0;
  volatile uint32_t TRGMUX_FTM1;
  volatile uint32_t TRGMUX_FTM2;
  volatile uint32_t TRGMUX_FTM3;
  volatile uint32_t TRGMUX_PDB0;
  volatile uint32_t TRGMUX_PDB1;
  volatile uint32_t TRGMUX_PDB2;
  volatile uint32_t TRGMUX_FLEXIO;
  volatile uint32_t TRGMUX_LPIT0;
  volatile uint32_t TRGMUX_LPUART0;
  volatile uint32_t TRGMUX_LPUART1;
  volatile uint32_t TRGMUX_LPI2C0;
  volatile uint32_t TRGMUX_LPI2C1;
  volatile uint32_t TRGMUX_LPSPI0;
  volatile uint32_t TRGMUX_LPSPI1;
  volatile uint32_t TRGMUX_LPTMR0;
  volatile uint32_t RESERVED_68;
  volatile uint32_t TRGMUX_PWT;
} zl_trgmux0_t;

#define ZL_TRGMUX0 ((zl_trgmux0_t *)0x40062000u)
typedef struct {
  volatile uint32_t TRGMUX_CTRL0;
  volatile uint32_t TRGMUX_CTRL1;
} zl_trgmux1_t;

#define ZL_TRGMUX1 ((zl_trgmux1_t *)0x40063000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t CSR;
  volatile uint32_t RCCR;
  volatile uint32_t VCCR;
  volatile uint32_t HCCR;
  volatile uint32_t CLKOUTCNFG;
  volatile uint32_t RESERVED_24[55];
  volatile uint32_t SOSCCSR;
  volatile uint32_t SOSCDIV;
  volatile uint32_t SOSCCFG;
  volatile uint32_t RESERVED_10C[61];
  volatile uint32_t SIRCCSR;
  volatile uint32_t SIRCDIV;
  volatile uint32_t SIRCCFG;
  volatile uint32_t RESERVED_20C[61];
  volatile uint32_t FIRCCSR;
  volatile uint32_t FIRCDIV;
  volatile uint32_t FIRCCFG;
  volatile uint32_t FIRCTCFG;
  volatile uint32_t RESERVED_310[2];
  volatile uint32_t FIRCSTAT;
  volatile uint32_t RESERVED_31C[185];
  volatile uint32_t SPLLCSR;
  volatile uint32_t SPLLDIV;
  volatile uint32_t SPLLCFG;
} zl_scg_t;

#define ZL_SCG ((zl_scg_t *)0x40064000u)
typedef struct {
  volatile uint32_t RESERVED_0[8];
  volatile uint32_t PCC_PCC_DMA0;
  volatile uint32_t RESERVED_24[4];
  volatile uint32_t PCC_PCC_MPU;
  volatile uint32_t RESERVED_38[18];
  volatile uint32_t PCC_PCC_FLASH;
  volatile uint32_t PCC_PCC_DMAMUX0;
  volatile uint32_t RESERVED_88[2];
  volatile uint32_t PCC_PCC_CAN0;
  volatile uint32_t PCC_PCC_CAN1;
  volatile uint32_t PCC_PCC_FLEXTMR3;
  volatile uint32_t PCC_PCC_ADC1;
  volatile uint32_t RESERVED_A0[4];
  volatile uint32_t PCC_PCC_LPSPI0;
  volatile uint32_t PCC_PCC_LPSPI1;
  volatile uint32_t RESERVED_B8[3];
  volatile uint32_t PCC_PCC_PDB1;
  volatile uint32_t PCC_PCC_CRC;
  volatile uint32_t PCC_PCC_PDB2;
  volatile uint32_t RESERVED_D0[2];
  volatile uint32_t PCC_PCC_PDB0;
  volatile uint32_t PCC_PCC_LPIT0;
  volatile uint32_t PCC_PCC_FLEXTMR0;
  volatile uint32_t PCC_PCC_FLEXTMR1;
  volatile uint32_t PCC_PCC_FLEXTMR2;
  volatile uint32_t PCC_PCC_ADC0;
  volatile uint32_t PCC_PCC_ADC2;
  volatile uint32_t PCC_PCC_RTC;
  volatile uint32_t RESERVED_F8;
  volatile uint32_t PCC_PCC_DAC0;
  volatile uint32_t PCC_PCC_LPTMR0;
  volatile uint32_t RESERVED_104[8];
  volatile uint32_t PCC_PCC_PORTA;
  volatile uint32_t PCC_PCC_PORTB;
  volatile uint32_t PCC_PCC_PORTC;
  volatile uint32_t PCC_PCC_PORTD;
  volatile uint32_t PCC_PCC_PORTE;
  volatile uint32_t RESERVED_138[8];
  volatile uint32_t PCC_PCC_PWT;
  volatile uint32_t RESERVED_15C[3];
  volatile uint32_t PCC_PCC_FLEXIO;
  volatile uint32_t RESERVED_16C[5];
  volatile uint32_t PCC_PCC_OSC32;
  volatile uint32_t PCC_PCC_EWM;
  volatile uint32_t RESERVED_188[4];
  volatile uint32_t PCC_PCC_LPI2C0;
  volatile uint32_t PCC_PCC_LPI2C1;
  volatile uint32_t RESERVED_1A0[2];
  volatile uint32_t PCC_PCC_LPUART0;
  volatile uint32_t PCC_PCC_LPUART1;
  volatile uint32_t PCC_PCC_LPUART2;
  volatile uint32_t RESERVED_1B4[6];
  volatile uint32_t PCC_PCC_CMP0;
  volatile uint32_t PCC_PCC_CMP1;
  volatile uint32_t PCC_PCC_CMP2;
} zl_pcc_t;

#define ZL_PCC ((zl_pcc_t *)0x40065000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t MCR;
  volatile uint32_t MSR;
  volatile uint32_t MIER;
  volatile uint32_t MDER;
  volatile uint32_t MCFGR0;
  volatile uint32_t MCFGR1;
  volatile uint32_t MCFGR2;
  volatile uint32_t MCFGR3;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t MDMR;
  volatile uint32_t RESERVED_44;
  volatile uint32_t MCCR0;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t MCCR1;
  volatile uint32_t RESERVED_54;
  volatile uint32_t MFCR;
  volatile uint32_t MFSR;
  volatile uint32_t MTDR;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t MRDR;
  volatile uint32_t RESERVED_74[39];
  volatile uint32_t SCR;
  volatile uint32_t SSR;
  volatile uint32_t SIER;
  volatile uint32_t SDER;
  volatile uint32_t RESERVED_120;
  volatile uint32_t SCFGR1;
  volatile uint32_t SCFGR2;
  volatile uint32_t RESERVED_12C[5];
  volatile uint32_t SAMR;
  volatile uint32_t RESERVED_144[3];
  volatile uint32_t SASR;
  volatile uint32_t STAR;
  volatile uint32_t RESERVED_158[2];
  volatile uint32_t STDR;
  volatile uint32_t RESERVED_164[3];
  volatile uint32_t SRDR;
} zl_lpi2c0_t;

#define ZL_LPI2C0 ((zl_lpi2c0_t *)0x40066000u)
#define ZL_LPI2C1 ((zl_lpi2c0_t *)0x40067000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t GLOBAL;
  volatile uint32_t PINCFG;
  volatile uint32_t BAUD;
  volatile uint32_t STAT;
  volatile uint32_t CTRL;
  volatile uint32_t DATA;
  volatile uint32_t MATCH;
  volatile uint32_t MODIR;
} zl_lpuart0_t;

#define ZL_LPUART0 ((zl_lpuart0_t *)0x4006A000u)
#define ZL_LPUART1 ((zl_lpuart0_t *)0x4006B000u)
#define ZL_LPUART2 ((zl_lpuart0_t *)0x4006C000u)
typedef struct {
  volatile uint32_t C0;
  volatile uint32_t C1;
  volatile uint32_t C2;
} zl_cmp0_t;

#define ZL_CMP0 ((zl_cmp0_t *)0x40073000u)
#define ZL_CMP1 ((zl_cmp0_t *)0x40074000u)
#define ZL_CMP2 ((zl_cmp0_t *)0x40075000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pmc_t;

/* PMC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   LVDSC1@0x0(8 位)、LVDSC2@0x1(8 位)、REGSC@0x2(8 位)、LPOTRIM@0x4(8 位)
 */
#define ZL_PMC ((zl_pmc_t *)0x4007D000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t PMPROT;
  volatile uint32_t PMCTRL;
  volatile uint32_t STOPCTRL;
  volatile uint32_t PMSTAT;
} zl_smc_t;

#define ZL_SMC ((zl_smc_t *)0x4007E000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t SRS;
  volatile uint32_t RPC;
  volatile uint32_t MR;
  volatile uint32_t FM;
  volatile uint32_t SSRS;
} zl_rcm_t;

#define ZL_RCM ((zl_rcm_t *)0x4007F000u)
typedef struct {
  volatile uint32_t PDOR;
  volatile uint32_t PSOR;
  volatile uint32_t PCOR;
  volatile uint32_t PTOR;
  volatile uint32_t PDIR;
  volatile uint32_t PDDR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x400FF000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x400FF040u)
#define ZL_GPIOC ((zl_gpioa_t *)0x400FF080u)
#define ZL_GPIOD ((zl_gpioa_t *)0x400FF0C0u)
#define ZL_GPIOE ((zl_gpioa_t *)0x400FF100u)
typedef struct {
  volatile uint32_t RESERVED_0[3];
  volatile uint32_t CPCR;
  volatile uint32_t ISCR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t FADR;
  volatile uint32_t FATR;
  volatile uint32_t FDR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t PID;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CPO;
  volatile uint32_t RESERVED_44[239];
  volatile uint32_t LMDR0;
  volatile uint32_t LMDR1;
  volatile uint32_t LMDR2;
  volatile uint32_t RESERVED_40C[29];
  volatile uint32_t LMPECR;
  volatile uint32_t RESERVED_484;
  volatile uint32_t LMPEIR;
  volatile uint32_t RESERVED_48C;
  volatile uint32_t LMFAR;
  volatile uint32_t LMFATR;
  volatile uint32_t RESERVED_498[2];
  volatile uint32_t LMFDHR;
  volatile uint32_t LMFDLR;
} zl_mcm_t;

/* MCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PLASC@0x8(16 位)、PLAMC@0xA(16 位)
 */
#define ZL_MCM ((zl_mcm_t *)0xE0080000u)
typedef struct {
  volatile uint32_t PCCCR;
  volatile uint32_t PCCLCR;
  volatile uint32_t PCCSAR;
  volatile uint32_t PCCCVR;
  volatile uint32_t RESERVED_10[4];
  volatile uint32_t PCCRMR;
} zl_lmem_t;

#define ZL_LMEM ((zl_lmem_t *)0xE0082000u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
