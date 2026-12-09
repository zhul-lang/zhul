/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MK65F18（CPU CM4，优先级位宽 4） */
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
  volatile uint32_t PACRE;
  volatile uint32_t PACRF;
  volatile uint32_t PACRG;
  volatile uint32_t PACRH;
  volatile uint32_t PACRI;
  volatile uint32_t PACRJ;
  volatile uint32_t PACRK;
  volatile uint32_t PACRL;
  volatile uint32_t PACRM;
  volatile uint32_t PACRN;
  volatile uint32_t PACRO;
  volatile uint32_t PACRP;
} zl_aips0_t;

#define ZL_AIPS0 ((zl_aips0_t *)0x40000000u)
#define ZL_AIPS1 ((zl_aips0_t *)0x40080000u)
typedef struct {
  volatile uint32_t PRS0;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t CRS0;
  volatile uint32_t RESERVED_14[59];
  volatile uint32_t PRS1;
  volatile uint32_t RESERVED_104[3];
  volatile uint32_t CRS1;
  volatile uint32_t RESERVED_114[59];
  volatile uint32_t PRS2;
  volatile uint32_t RESERVED_204[3];
  volatile uint32_t CRS2;
  volatile uint32_t RESERVED_214[59];
  volatile uint32_t PRS3;
  volatile uint32_t RESERVED_304[3];
  volatile uint32_t CRS3;
  volatile uint32_t RESERVED_314[59];
  volatile uint32_t PRS4;
  volatile uint32_t RESERVED_404[3];
  volatile uint32_t CRS4;
  volatile uint32_t RESERVED_414[251];
  volatile uint32_t MGPCR0;
  volatile uint32_t RESERVED_804[63];
  volatile uint32_t MGPCR1;
  volatile uint32_t RESERVED_904[63];
  volatile uint32_t MGPCR2;
  volatile uint32_t RESERVED_A04[63];
  volatile uint32_t MGPCR3;
  volatile uint32_t RESERVED_B04[63];
  volatile uint32_t MGPCR4;
  volatile uint32_t RESERVED_C04[63];
  volatile uint32_t MGPCR5;
  volatile uint32_t RESERVED_D04[63];
  volatile uint32_t MGPCR6;
} zl_axbs_t;

#define ZL_AXBS ((zl_axbs_t *)0x40004000u)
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
  volatile uint32_t RESERVED_11FC;
  volatile uint32_t TCD16_SADDR;
  volatile uint32_t RESERVED_1204;
  union {
    volatile uint32_t TCD16_NBYTES_MLNO;
    volatile uint32_t TCD16_NBYTES_MLOFFNO;
    volatile uint32_t TCD16_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD16_SLAST;
  volatile uint32_t TCD16_DADDR;
  volatile uint32_t RESERVED_1214;
  volatile uint32_t TCD16_DLASTSGA;
  volatile uint32_t RESERVED_121C;
  volatile uint32_t TCD17_SADDR;
  volatile uint32_t RESERVED_1224;
  union {
    volatile uint32_t TCD17_NBYTES_MLNO;
    volatile uint32_t TCD17_NBYTES_MLOFFNO;
    volatile uint32_t TCD17_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD17_SLAST;
  volatile uint32_t TCD17_DADDR;
  volatile uint32_t RESERVED_1234;
  volatile uint32_t TCD17_DLASTSGA;
  volatile uint32_t RESERVED_123C;
  volatile uint32_t TCD18_SADDR;
  volatile uint32_t RESERVED_1244;
  union {
    volatile uint32_t TCD18_NBYTES_MLNO;
    volatile uint32_t TCD18_NBYTES_MLOFFNO;
    volatile uint32_t TCD18_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD18_SLAST;
  volatile uint32_t TCD18_DADDR;
  volatile uint32_t RESERVED_1254;
  volatile uint32_t TCD18_DLASTSGA;
  volatile uint32_t RESERVED_125C;
  volatile uint32_t TCD19_SADDR;
  volatile uint32_t RESERVED_1264;
  union {
    volatile uint32_t TCD19_NBYTES_MLNO;
    volatile uint32_t TCD19_NBYTES_MLOFFNO;
    volatile uint32_t TCD19_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD19_SLAST;
  volatile uint32_t TCD19_DADDR;
  volatile uint32_t RESERVED_1274;
  volatile uint32_t TCD19_DLASTSGA;
  volatile uint32_t RESERVED_127C;
  volatile uint32_t TCD20_SADDR;
  volatile uint32_t RESERVED_1284;
  union {
    volatile uint32_t TCD20_NBYTES_MLNO;
    volatile uint32_t TCD20_NBYTES_MLOFFNO;
    volatile uint32_t TCD20_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD20_SLAST;
  volatile uint32_t TCD20_DADDR;
  volatile uint32_t RESERVED_1294;
  volatile uint32_t TCD20_DLASTSGA;
  volatile uint32_t RESERVED_129C;
  volatile uint32_t TCD21_SADDR;
  volatile uint32_t RESERVED_12A4;
  union {
    volatile uint32_t TCD21_NBYTES_MLNO;
    volatile uint32_t TCD21_NBYTES_MLOFFNO;
    volatile uint32_t TCD21_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD21_SLAST;
  volatile uint32_t TCD21_DADDR;
  volatile uint32_t RESERVED_12B4;
  volatile uint32_t TCD21_DLASTSGA;
  volatile uint32_t RESERVED_12BC;
  volatile uint32_t TCD22_SADDR;
  volatile uint32_t RESERVED_12C4;
  union {
    volatile uint32_t TCD22_NBYTES_MLNO;
    volatile uint32_t TCD22_NBYTES_MLOFFNO;
    volatile uint32_t TCD22_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD22_SLAST;
  volatile uint32_t TCD22_DADDR;
  volatile uint32_t RESERVED_12D4;
  volatile uint32_t TCD22_DLASTSGA;
  volatile uint32_t RESERVED_12DC;
  volatile uint32_t TCD23_SADDR;
  volatile uint32_t RESERVED_12E4;
  union {
    volatile uint32_t TCD23_NBYTES_MLNO;
    volatile uint32_t TCD23_NBYTES_MLOFFNO;
    volatile uint32_t TCD23_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD23_SLAST;
  volatile uint32_t TCD23_DADDR;
  volatile uint32_t RESERVED_12F4;
  volatile uint32_t TCD23_DLASTSGA;
  volatile uint32_t RESERVED_12FC;
  volatile uint32_t TCD24_SADDR;
  volatile uint32_t RESERVED_1304;
  union {
    volatile uint32_t TCD24_NBYTES_MLNO;
    volatile uint32_t TCD24_NBYTES_MLOFFNO;
    volatile uint32_t TCD24_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD24_SLAST;
  volatile uint32_t TCD24_DADDR;
  volatile uint32_t RESERVED_1314;
  volatile uint32_t TCD24_DLASTSGA;
  volatile uint32_t RESERVED_131C;
  volatile uint32_t TCD25_SADDR;
  volatile uint32_t RESERVED_1324;
  union {
    volatile uint32_t TCD25_NBYTES_MLNO;
    volatile uint32_t TCD25_NBYTES_MLOFFNO;
    volatile uint32_t TCD25_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD25_SLAST;
  volatile uint32_t TCD25_DADDR;
  volatile uint32_t RESERVED_1334;
  volatile uint32_t TCD25_DLASTSGA;
  volatile uint32_t RESERVED_133C;
  volatile uint32_t TCD26_SADDR;
  volatile uint32_t RESERVED_1344;
  union {
    volatile uint32_t TCD26_NBYTES_MLNO;
    volatile uint32_t TCD26_NBYTES_MLOFFNO;
    volatile uint32_t TCD26_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD26_SLAST;
  volatile uint32_t TCD26_DADDR;
  volatile uint32_t RESERVED_1354;
  volatile uint32_t TCD26_DLASTSGA;
  volatile uint32_t RESERVED_135C;
  volatile uint32_t TCD27_SADDR;
  volatile uint32_t RESERVED_1364;
  union {
    volatile uint32_t TCD27_NBYTES_MLNO;
    volatile uint32_t TCD27_NBYTES_MLOFFNO;
    volatile uint32_t TCD27_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD27_SLAST;
  volatile uint32_t TCD27_DADDR;
  volatile uint32_t RESERVED_1374;
  volatile uint32_t TCD27_DLASTSGA;
  volatile uint32_t RESERVED_137C;
  volatile uint32_t TCD28_SADDR;
  volatile uint32_t RESERVED_1384;
  union {
    volatile uint32_t TCD28_NBYTES_MLNO;
    volatile uint32_t TCD28_NBYTES_MLOFFNO;
    volatile uint32_t TCD28_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD28_SLAST;
  volatile uint32_t TCD28_DADDR;
  volatile uint32_t RESERVED_1394;
  volatile uint32_t TCD28_DLASTSGA;
  volatile uint32_t RESERVED_139C;
  volatile uint32_t TCD29_SADDR;
  volatile uint32_t RESERVED_13A4;
  union {
    volatile uint32_t TCD29_NBYTES_MLNO;
    volatile uint32_t TCD29_NBYTES_MLOFFNO;
    volatile uint32_t TCD29_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD29_SLAST;
  volatile uint32_t TCD29_DADDR;
  volatile uint32_t RESERVED_13B4;
  volatile uint32_t TCD29_DLASTSGA;
  volatile uint32_t RESERVED_13BC;
  volatile uint32_t TCD30_SADDR;
  volatile uint32_t RESERVED_13C4;
  union {
    volatile uint32_t TCD30_NBYTES_MLNO;
    volatile uint32_t TCD30_NBYTES_MLOFFNO;
    volatile uint32_t TCD30_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD30_SLAST;
  volatile uint32_t TCD30_DADDR;
  volatile uint32_t RESERVED_13D4;
  volatile uint32_t TCD30_DLASTSGA;
  volatile uint32_t RESERVED_13DC;
  volatile uint32_t TCD31_SADDR;
  volatile uint32_t RESERVED_13E4;
  union {
    volatile uint32_t TCD31_NBYTES_MLNO;
    volatile uint32_t TCD31_NBYTES_MLOFFNO;
    volatile uint32_t TCD31_NBYTES_MLOFFYES;
  };
  volatile uint32_t TCD31_SLAST;
  volatile uint32_t TCD31_DADDR;
  volatile uint32_t RESERVED_13F4;
  volatile uint32_t TCD31_DLASTSGA;
} zl_dma_t;

/* DMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CEEI@0x18(8 位)、SEEI@0x19(8 位)、CERQ@0x1A(8 位)、SERQ@0x1B(8 位)、CDNE@0x1C(8 位)、SSRT@0x1D(8 位)、CERR@0x1E(8 位)、CINT@0x1F(8 位)、DCHPRI3@0x100(8 位)、DCHPRI2@0x101(8 位)、DCHPRI1@0x102(8 位)、DCHPRI0@0x103(8 位)、DCHPRI7@0x104(8 位)、DCHPRI6@0x105(8 位)、DCHPRI5@0x106(8 位)、DCHPRI4@0x107(8 位)、DCHPRI11@0x108(8 位)、DCHPRI10@0x109(8 位)、DCHPRI9@0x10A(8 位)、DCHPRI8@0x10B(8 位)、DCHPRI15@0x10C(8 位)、DCHPRI14@0x10D(8 位)、DCHPRI13@0x10E(8 位)、DCHPRI12@0x10F(8 位)、DCHPRI19@0x110(8 位)、DCHPRI18@0x111(8 位)、DCHPRI17@0x112(8 位)、DCHPRI16@0x113(8 位)、DCHPRI23@0x114(8 位)、DCHPRI22@0x115(8 位)、DCHPRI21@0x116(8 位)、DCHPRI20@0x117(8 位)、DCHPRI27@0x118(8 位)、DCHPRI26@0x119(8 位)、DCHPRI25@0x11A(8 位)、DCHPRI24@0x11B(8 位)、DCHPRI31@0x11C(8 位)、DCHPRI30@0x11D(8 位)、DCHPRI29@0x11E(8 位)、DCHPRI28@0x11F(8 位)、TCD0_SOFF@0x1004(16 位)、TCD0_ATTR@0x1006(16 位)、TCD0_DOFF@0x1014(16 位)、TCD0_CITER_ELINKNO@0x1016(16 位)、TCD0_CITER_ELINKYES@0x1016(16 位)、TCD0_CSR@0x101C(16 位)、TCD0_BITER_ELINKNO@0x101E(16 位)、TCD0_BITER_ELINKYES@0x101E(16 位)、TCD1_SOFF@0x1024(16 位)、TCD1_ATTR@0x1026(16 位)、TCD1_DOFF@0x1034(16 位)、TCD1_CITER_ELINKNO@0x1036(16 位)、TCD1_CITER_ELINKYES@0x1036(16 位)、TCD1_CSR@0x103C(16 位)、TCD1_BITER_ELINKNO@0x103E(16 位)、TCD1_BITER_ELINKYES@0x103E(16 位)、TCD2_SOFF@0x1044(16 位)、TCD2_ATTR@0x1046(16 位)、TCD2_DOFF@0x1054(16 位)、TCD2_CITER_ELINKNO@0x1056(16 位)、TCD2_CITER_ELINKYES@0x1056(16 位)、TCD2_CSR@0x105C(16 位)、TCD2_BITER_ELINKNO@0x105E(16 位)、TCD2_BITER_ELINKYES@0x105E(16 位)、TCD3_SOFF@0x1064(16 位)、TCD3_ATTR@0x1066(16 位)、TCD3_DOFF@0x1074(16 位)、TCD3_CITER_ELINKNO@0x1076(16 位)、TCD3_CITER_ELINKYES@0x1076(16 位)、TCD3_CSR@0x107C(16 位)、TCD3_BITER_ELINKNO@0x107E(16 位)、TCD3_BITER_ELINKYES@0x107E(16 位)、TCD4_SOFF@0x1084(16 位)、TCD4_ATTR@0x1086(16 位)、TCD4_DOFF@0x1094(16 位)、TCD4_CITER_ELINKNO@0x1096(16 位)、TCD4_CITER_ELINKYES@0x1096(16 位)、TCD4_CSR@0x109C(16 位)、TCD4_BITER_ELINKNO@0x109E(16 位)、TCD4_BITER_ELINKYES@0x109E(16 位)、TCD5_SOFF@0x10A4(16 位)、TCD5_ATTR@0x10A6(16 位)、TCD5_DOFF@0x10B4(16 位)、TCD5_CITER_ELINKNO@0x10B6(16 位)、TCD5_CITER_ELINKYES@0x10B6(16 位)、TCD5_CSR@0x10BC(16 位)、TCD5_BITER_ELINKNO@0x10BE(16 位)、TCD5_BITER_ELINKYES@0x10BE(16 位)、TCD6_SOFF@0x10C4(16 位)、TCD6_ATTR@0x10C6(16 位)、TCD6_DOFF@0x10D4(16 位)、TCD6_CITER_ELINKNO@0x10D6(16 位)、TCD6_CITER_ELINKYES@0x10D6(16 位)、TCD6_CSR@0x10DC(16 位)、TCD6_BITER_ELINKNO@0x10DE(16 位)、TCD6_BITER_ELINKYES@0x10DE(16 位)、TCD7_SOFF@0x10E4(16 位)、TCD7_ATTR@0x10E6(16 位)、TCD7_DOFF@0x10F4(16 位)、TCD7_CITER_ELINKNO@0x10F6(16 位)、TCD7_CITER_ELINKYES@0x10F6(16 位)、TCD7_CSR@0x10FC(16 位)、TCD7_BITER_ELINKNO@0x10FE(16 位)、TCD7_BITER_ELINKYES@0x10FE(16 位)、TCD8_SOFF@0x1104(16 位)、TCD8_ATTR@0x1106(16 位)、TCD8_DOFF@0x1114(16 位)、TCD8_CITER_ELINKNO@0x1116(16 位)、TCD8_CITER_ELINKYES@0x1116(16 位)、TCD8_CSR@0x111C(16 位)、TCD8_BITER_ELINKNO@0x111E(16 位)、TCD8_BITER_ELINKYES@0x111E(16 位)、TCD9_SOFF@0x1124(16 位)、TCD9_ATTR@0x1126(16 位)、TCD9_DOFF@0x1134(16 位)、TCD9_CITER_ELINKNO@0x1136(16 位)、TCD9_CITER_ELINKYES@0x1136(16 位)、TCD9_CSR@0x113C(16 位)、TCD9_BITER_ELINKNO@0x113E(16 位)、TCD9_BITER_ELINKYES@0x113E(16 位)、TCD10_SOFF@0x1144(16 位)、TCD10_ATTR@0x1146(16 位)、TCD10_DOFF@0x1154(16 位)、TCD10_CITER_ELINKNO@0x1156(16 位)、TCD10_CITER_ELINKYES@0x1156(16 位)、TCD10_CSR@0x115C(16 位)、TCD10_BITER_ELINKNO@0x115E(16 位)、TCD10_BITER_ELINKYES@0x115E(16 位)、TCD11_SOFF@0x1164(16 位)、TCD11_ATTR@0x1166(16 位)、TCD11_DOFF@0x1174(16 位)、TCD11_CITER_ELINKNO@0x1176(16 位)、TCD11_CITER_ELINKYES@0x1176(16 位)、TCD11_CSR@0x117C(16 位)、TCD11_BITER_ELINKNO@0x117E(16 位)、TCD11_BITER_ELINKYES@0x117E(16 位)、TCD12_SOFF@0x1184(16 位)、TCD12_ATTR@0x1186(16 位)、TCD12_DOFF@0x1194(16 位)、TCD12_CITER_ELINKNO@0x1196(16 位)、TCD12_CITER_ELINKYES@0x1196(16 位)、TCD12_CSR@0x119C(16 位)、TCD12_BITER_ELINKNO@0x119E(16 位)、TCD12_BITER_ELINKYES@0x119E(16 位)、TCD13_SOFF@0x11A4(16 位)、TCD13_ATTR@0x11A6(16 位)、TCD13_DOFF@0x11B4(16 位)、TCD13_CITER_ELINKNO@0x11B6(16 位)、TCD13_CITER_ELINKYES@0x11B6(16 位)、TCD13_CSR@0x11BC(16 位)、TCD13_BITER_ELINKNO@0x11BE(16 位)、TCD13_BITER_ELINKYES@0x11BE(16 位)、TCD14_SOFF@0x11C4(16 位)、TCD14_ATTR@0x11C6(16 位)、TCD14_DOFF@0x11D4(16 位)、TCD14_CITER_ELINKNO@0x11D6(16 位)、TCD14_CITER_ELINKYES@0x11D6(16 位)、TCD14_CSR@0x11DC(16 位)、TCD14_BITER_ELINKNO@0x11DE(16 位)、TCD14_BITER_ELINKYES@0x11DE(16 位)、TCD15_SOFF@0x11E4(16 位)、TCD15_ATTR@0x11E6(16 位)、TCD15_DOFF@0x11F4(16 位)、TCD15_CITER_ELINKNO@0x11F6(16 位)、TCD15_CITER_ELINKYES@0x11F6(16 位)、TCD15_CSR@0x11FC(16 位)、TCD15_BITER_ELINKNO@0x11FE(16 位)、TCD15_BITER_ELINKYES@0x11FE(16 位)、TCD16_SOFF@0x1204(16 位)、TCD16_ATTR@0x1206(16 位)、TCD16_DOFF@0x1214(16 位)、TCD16_CITER_ELINKNO@0x1216(16 位)、TCD16_CITER_ELINKYES@0x1216(16 位)、TCD16_CSR@0x121C(16 位)、TCD16_BITER_ELINKNO@0x121E(16 位)、TCD16_BITER_ELINKYES@0x121E(16 位)、TCD17_SOFF@0x1224(16 位)、TCD17_ATTR@0x1226(16 位)、TCD17_DOFF@0x1234(16 位)、TCD17_CITER_ELINKNO@0x1236(16 位)、TCD17_CITER_ELINKYES@0x1236(16 位)、TCD17_CSR@0x123C(16 位)、TCD17_BITER_ELINKNO@0x123E(16 位)、TCD17_BITER_ELINKYES@0x123E(16 位)、TCD18_SOFF@0x1244(16 位)、TCD18_ATTR@0x1246(16 位)、TCD18_DOFF@0x1254(16 位)、TCD18_CITER_ELINKNO@0x1256(16 位)、TCD18_CITER_ELINKYES@0x1256(16 位)、TCD18_CSR@0x125C(16 位)、TCD18_BITER_ELINKNO@0x125E(16 位)、TCD18_BITER_ELINKYES@0x125E(16 位)、TCD19_SOFF@0x1264(16 位)、TCD19_ATTR@0x1266(16 位)、TCD19_DOFF@0x1274(16 位)、TCD19_CITER_ELINKNO@0x1276(16 位)、TCD19_CITER_ELINKYES@0x1276(16 位)、TCD19_CSR@0x127C(16 位)、TCD19_BITER_ELINKNO@0x127E(16 位)、TCD19_BITER_ELINKYES@0x127E(16 位)、TCD20_SOFF@0x1284(16 位)、TCD20_ATTR@0x1286(16 位)、TCD20_DOFF@0x1294(16 位)、TCD20_CITER_ELINKNO@0x1296(16 位)、TCD20_CITER_ELINKYES@0x1296(16 位)、TCD20_CSR@0x129C(16 位)、TCD20_BITER_ELINKNO@0x129E(16 位)、TCD20_BITER_ELINKYES@0x129E(16 位)、TCD21_SOFF@0x12A4(16 位)、TCD21_ATTR@0x12A6(16 位)、TCD21_DOFF@0x12B4(16 位)、TCD21_CITER_ELINKNO@0x12B6(16 位)、TCD21_CITER_ELINKYES@0x12B6(16 位)、TCD21_CSR@0x12BC(16 位)、TCD21_BITER_ELINKNO@0x12BE(16 位)、TCD21_BITER_ELINKYES@0x12BE(16 位)、TCD22_SOFF@0x12C4(16 位)、TCD22_ATTR@0x12C6(16 位)、TCD22_DOFF@0x12D4(16 位)、TCD22_CITER_ELINKNO@0x12D6(16 位)、TCD22_CITER_ELINKYES@0x12D6(16 位)、TCD22_CSR@0x12DC(16 位)、TCD22_BITER_ELINKNO@0x12DE(16 位)、TCD22_BITER_ELINKYES@0x12DE(16 位)、TCD23_SOFF@0x12E4(16 位)、TCD23_ATTR@0x12E6(16 位)、TCD23_DOFF@0x12F4(16 位)、TCD23_CITER_ELINKNO@0x12F6(16 位)、TCD23_CITER_ELINKYES@0x12F6(16 位)、TCD23_CSR@0x12FC(16 位)、TCD23_BITER_ELINKNO@0x12FE(16 位)、TCD23_BITER_ELINKYES@0x12FE(16 位)、TCD24_SOFF@0x1304(16 位)、TCD24_ATTR@0x1306(16 位)、TCD24_DOFF@0x1314(16 位)、TCD24_CITER_ELINKNO@0x1316(16 位)、TCD24_CITER_ELINKYES@0x1316(16 位)、TCD24_CSR@0x131C(16 位)、TCD24_BITER_ELINKNO@0x131E(16 位)、TCD24_BITER_ELINKYES@0x131E(16 位)、TCD25_SOFF@0x1324(16 位)、TCD25_ATTR@0x1326(16 位)、TCD25_DOFF@0x1334(16 位)、TCD25_CITER_ELINKNO@0x1336(16 位)、TCD25_CITER_ELINKYES@0x1336(16 位)、TCD25_CSR@0x133C(16 位)、TCD25_BITER_ELINKNO@0x133E(16 位)、TCD25_BITER_ELINKYES@0x133E(16 位)、TCD26_SOFF@0x1344(16 位)、TCD26_ATTR@0x1346(16 位)、TCD26_DOFF@0x1354(16 位)、TCD26_CITER_ELINKNO@0x1356(16 位)、TCD26_CITER_ELINKYES@0x1356(16 位)、TCD26_CSR@0x135C(16 位)、TCD26_BITER_ELINKNO@0x135E(16 位)、TCD26_BITER_ELINKYES@0x135E(16 位)、TCD27_SOFF@0x1364(16 位)、TCD27_ATTR@0x1366(16 位)、TCD27_DOFF@0x1374(16 位)、TCD27_CITER_ELINKNO@0x1376(16 位)、TCD27_CITER_ELINKYES@0x1376(16 位)、TCD27_CSR@0x137C(16 位)、TCD27_BITER_ELINKNO@0x137E(16 位)、TCD27_BITER_ELINKYES@0x137E(16 位)、TCD28_SOFF@0x1384(16 位)、TCD28_ATTR@0x1386(16 位)、TCD28_DOFF@0x1394(16 位)、TCD28_CITER_ELINKNO@0x1396(16 位)、TCD28_CITER_ELINKYES@0x1396(16 位)、TCD28_CSR@0x139C(16 位)、TCD28_BITER_ELINKNO@0x139E(16 位)、TCD28_BITER_ELINKYES@0x139E(16 位)、TCD29_SOFF@0x13A4(16 位)、TCD29_ATTR@0x13A6(16 位)、TCD29_DOFF@0x13B4(16 位)、TCD29_CITER_ELINKNO@0x13B6(16 位)、TCD29_CITER_ELINKYES@0x13B6(16 位)、TCD29_CSR@0x13BC(16 位)、TCD29_BITER_ELINKNO@0x13BE(16 位)、TCD29_BITER_ELINKYES@0x13BE(16 位)、TCD30_SOFF@0x13C4(16 位)、TCD30_ATTR@0x13C6(16 位)、TCD30_DOFF@0x13D4(16 位)、TCD30_CITER_ELINKNO@0x13D6(16 位)、TCD30_CITER_ELINKYES@0x13D6(16 位)、TCD30_CSR@0x13DC(16 位)、TCD30_BITER_ELINKNO@0x13DE(16 位)、TCD30_BITER_ELINKYES@0x13DE(16 位)、TCD31_SOFF@0x13E4(16 位)、TCD31_ATTR@0x13E6(16 位)、TCD31_DOFF@0x13F4(16 位)、TCD31_CITER_ELINKNO@0x13F6(16 位)、TCD31_CITER_ELINKYES@0x13F6(16 位)、TCD31_CSR@0x13FC(16 位)、TCD31_BITER_ELINKNO@0x13FE(16 位)、TCD31_BITER_ELINKYES@0x13FE(16 位)
 */
#define ZL_DMA ((zl_dma_t *)0x40008000u)
typedef struct {
  volatile uint32_t CSAR0;
  volatile uint32_t CSMR0;
  volatile uint32_t CSCR0;
  volatile uint32_t CSAR1;
  volatile uint32_t CSMR1;
  volatile uint32_t CSCR1;
  volatile uint32_t CSAR2;
  volatile uint32_t CSMR2;
  volatile uint32_t CSCR2;
  volatile uint32_t CSAR3;
  volatile uint32_t CSMR3;
  volatile uint32_t CSCR3;
  volatile uint32_t CSAR4;
  volatile uint32_t CSMR4;
  volatile uint32_t CSCR4;
  volatile uint32_t CSAR5;
  volatile uint32_t CSMR5;
  volatile uint32_t CSCR5;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t CSPMCR;
} zl_fb_t;

#define ZL_FB ((zl_fb_t *)0x4000C000u)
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
  volatile uint32_t RESERVED_38[242];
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
  volatile uint32_t RGD8_WORD0;
  volatile uint32_t RGD8_WORD1;
  volatile uint32_t RGD8_WORD2;
  volatile uint32_t RGD8_WORD3;
  volatile uint32_t RGD9_WORD0;
  volatile uint32_t RGD9_WORD1;
  volatile uint32_t RGD9_WORD2;
  volatile uint32_t RGD9_WORD3;
  volatile uint32_t RGD10_WORD0;
  volatile uint32_t RGD10_WORD1;
  volatile uint32_t RGD10_WORD2;
  volatile uint32_t RGD10_WORD3;
  volatile uint32_t RGD11_WORD0;
  volatile uint32_t RGD11_WORD1;
  volatile uint32_t RGD11_WORD2;
  volatile uint32_t RGD11_WORD3;
  volatile uint32_t RESERVED_4C0[208];
  volatile uint32_t RGDAAC0;
  volatile uint32_t RGDAAC1;
  volatile uint32_t RGDAAC2;
  volatile uint32_t RGDAAC3;
  volatile uint32_t RGDAAC4;
  volatile uint32_t RGDAAC5;
  volatile uint32_t RGDAAC6;
  volatile uint32_t RGDAAC7;
  volatile uint32_t RGDAAC8;
  volatile uint32_t RGDAAC9;
  volatile uint32_t RGDAAC10;
  volatile uint32_t RGDAAC11;
} zl_sysmpu_t;

#define ZL_SYSMPU ((zl_sysmpu_t *)0x4000D000u)
typedef struct {
  volatile uint32_t RESERVED_0[18];
  volatile uint32_t AC0;
  volatile uint32_t CM0;
  volatile uint32_t AC1;
  volatile uint32_t CM1;
} zl_sdram_t;

/* SDRAM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x42(16 位)
 */
#define ZL_SDRAM ((zl_sdram_t *)0x4000F000u)
typedef struct {
  volatile uint32_t PFAPR;
  volatile uint32_t PFB01CR;
  volatile uint32_t PFB23CR;
  volatile uint32_t RESERVED_C[61];
  volatile uint32_t TAGVDW0S0;
  volatile uint32_t TAGVDW0S1;
  volatile uint32_t TAGVDW0S2;
  volatile uint32_t TAGVDW0S3;
  volatile uint32_t TAGVDW1S0;
  volatile uint32_t TAGVDW1S1;
  volatile uint32_t TAGVDW1S2;
  volatile uint32_t TAGVDW1S3;
  volatile uint32_t TAGVDW2S0;
  volatile uint32_t TAGVDW2S1;
  volatile uint32_t TAGVDW2S2;
  volatile uint32_t TAGVDW2S3;
  volatile uint32_t TAGVDW3S0;
  volatile uint32_t TAGVDW3S1;
  volatile uint32_t TAGVDW3S2;
  volatile uint32_t TAGVDW3S3;
  volatile uint32_t RESERVED_140[48];
  volatile uint32_t DATAW0S0UM;
  volatile uint32_t DATAW0S0MU;
  volatile uint32_t DATAW0S0ML;
  volatile uint32_t DATAW0S0LM;
  volatile uint32_t DATAW0S1UM;
  volatile uint32_t DATAW0S1MU;
  volatile uint32_t DATAW0S1ML;
  volatile uint32_t DATAW0S1LM;
  volatile uint32_t DATAW0S2UM;
  volatile uint32_t DATAW0S2MU;
  volatile uint32_t DATAW0S2ML;
  volatile uint32_t DATAW0S2LM;
  volatile uint32_t DATAW0S3UM;
  volatile uint32_t DATAW0S3MU;
  volatile uint32_t DATAW0S3ML;
  volatile uint32_t DATAW0S3LM;
  volatile uint32_t DATAW1S0UM;
  volatile uint32_t DATAW1S0MU;
  volatile uint32_t DATAW1S0ML;
  volatile uint32_t DATAW1S0LM;
  volatile uint32_t DATAW1S1UM;
  volatile uint32_t DATAW1S1MU;
  volatile uint32_t DATAW1S1ML;
  volatile uint32_t DATAW1S1LM;
  volatile uint32_t DATAW1S2UM;
  volatile uint32_t DATAW1S2MU;
  volatile uint32_t DATAW1S2ML;
  volatile uint32_t DATAW1S2LM;
  volatile uint32_t DATAW1S3UM;
  volatile uint32_t DATAW1S3MU;
  volatile uint32_t DATAW1S3ML;
  volatile uint32_t DATAW1S3LM;
  volatile uint32_t DATAW2S0UM;
  volatile uint32_t DATAW2S0MU;
  volatile uint32_t DATAW2S0ML;
  volatile uint32_t DATAW2S0LM;
  volatile uint32_t DATAW2S1UM;
  volatile uint32_t DATAW2S1MU;
  volatile uint32_t DATAW2S1ML;
  volatile uint32_t DATAW2S1LM;
  volatile uint32_t DATAW2S2UM;
  volatile uint32_t DATAW2S2MU;
  volatile uint32_t DATAW2S2ML;
  volatile uint32_t DATAW2S2LM;
  volatile uint32_t DATAW2S3UM;
  volatile uint32_t DATAW2S3MU;
  volatile uint32_t DATAW2S3ML;
  volatile uint32_t DATAW2S3LM;
  volatile uint32_t DATAW3S0UM;
  volatile uint32_t DATAW3S0MU;
  volatile uint32_t DATAW3S0ML;
  volatile uint32_t DATAW3S0LM;
  volatile uint32_t DATAW3S1UM;
  volatile uint32_t DATAW3S1MU;
  volatile uint32_t DATAW3S1ML;
  volatile uint32_t DATAW3S1LM;
  volatile uint32_t DATAW3S2UM;
  volatile uint32_t DATAW3S2MU;
  volatile uint32_t DATAW3S2ML;
  volatile uint32_t DATAW3S2LM;
  volatile uint32_t DATAW3S3UM;
  volatile uint32_t DATAW3S3MU;
  volatile uint32_t DATAW3S3ML;
  volatile uint32_t DATAW3S3LM;
} zl_fmc_t;

#define ZL_FMC ((zl_fmc_t *)0x4001F000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfe_t;

/* FTFE：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FSTAT@0x0(8 位)、FCNFG@0x1(8 位)、FSEC@0x2(8 位)、FOPT@0x3(8 位)、FCCOB3@0x4(8 位)、FCCOB2@0x5(8 位)、FCCOB1@0x6(8 位)、FCCOB0@0x7(8 位)、FCCOB7@0x8(8 位)、FCCOB6@0x9(8 位)、FCCOB5@0xA(8 位)、FCCOB4@0xB(8 位)、FCCOBB@0xC(8 位)、FCCOBA@0xD(8 位)、FCCOB9@0xE(8 位)、FCCOB8@0xF(8 位)、FPROT3@0x10(8 位)、FPROT2@0x11(8 位)、FPROT1@0x12(8 位)、FPROT0@0x13(8 位)、FEPROT@0x16(8 位)、FDPROT@0x17(8 位)、XACCH3@0x18(8 位)、XACCH2@0x19(8 位)、XACCH1@0x1A(8 位)、XACCH0@0x1B(8 位)、XACCL3@0x1C(8 位)、XACCL2@0x1D(8 位)、XACCL1@0x1E(8 位)、XACCL0@0x1F(8 位)、SACCH3@0x20(8 位)、SACCH2@0x21(8 位)、SACCH1@0x22(8 位)、SACCH0@0x23(8 位)、SACCL3@0x24(8 位)、SACCL2@0x25(8 位)、SACCL1@0x26(8 位)、SACCL0@0x27(8 位)、FACSS@0x28(8 位)、FACSN@0x2B(8 位)
 */
#define ZL_FTFE ((zl_ftfe_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dmamux_t;

/* DMAMUX：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CHCFG0@0x0(8 位)、CHCFG1@0x1(8 位)、CHCFG2@0x2(8 位)、CHCFG3@0x3(8 位)、CHCFG4@0x4(8 位)、CHCFG5@0x5(8 位)、CHCFG6@0x6(8 位)、CHCFG7@0x7(8 位)、CHCFG8@0x8(8 位)、CHCFG9@0x9(8 位)、CHCFG10@0xA(8 位)、CHCFG11@0xB(8 位)、CHCFG12@0xC(8 位)、CHCFG13@0xD(8 位)、CHCFG14@0xE(8 位)、CHCFG15@0xF(8 位)、CHCFG16@0x10(8 位)、CHCFG17@0x11(8 位)、CHCFG18@0x12(8 位)、CHCFG19@0x13(8 位)、CHCFG20@0x14(8 位)、CHCFG21@0x15(8 位)、CHCFG22@0x16(8 位)、CHCFG23@0x17(8 位)、CHCFG24@0x18(8 位)、CHCFG25@0x19(8 位)、CHCFG26@0x1A(8 位)、CHCFG27@0x1B(8 位)、CHCFG28@0x1C(8 位)、CHCFG29@0x1D(8 位)、CHCFG30@0x1E(8 位)、CHCFG31@0x1F(8 位)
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
  volatile uint32_t RESERVED_50[12];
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
  volatile uint32_t RESERVED_180[448];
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
} zl_can0_t;

#define ZL_CAN0 ((zl_can0_t *)0x40024000u)
#define ZL_CAN1 ((zl_can0_t *)0x400A4000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t RESERVED_4;
  volatile uint32_t TCR;
  union {
    volatile uint32_t CTAR0;
    volatile uint32_t CTAR_SLAVE;
  };
  volatile uint32_t CTAR1;
  volatile uint32_t RESERVED_14[6];
  volatile uint32_t SR;
  volatile uint32_t RSER;
  union {
    volatile uint32_t PUSHR;
    volatile uint32_t PUSHR_SLAVE;
  };
  volatile uint32_t POPR;
  volatile uint32_t TXFR0;
  volatile uint32_t TXFR1;
  volatile uint32_t TXFR2;
  volatile uint32_t TXFR3;
  volatile uint32_t RESERVED_4C[12];
  volatile uint32_t RXFR0;
  volatile uint32_t RXFR1;
  volatile uint32_t RXFR2;
  volatile uint32_t RXFR3;
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x4002C000u)
#define ZL_SPI1 ((zl_spi0_t *)0x4002D000u)
#define ZL_SPI2 ((zl_spi0_t *)0x400AC000u)
typedef struct {
  volatile uint32_t TCSR;
  volatile uint32_t TCR1;
  volatile uint32_t TCR2;
  volatile uint32_t TCR3;
  volatile uint32_t TCR4;
  volatile uint32_t TCR5;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t TDR0;
  volatile uint32_t TDR1;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t TFR0;
  volatile uint32_t TFR1;
  volatile uint32_t RESERVED_48[6];
  volatile uint32_t TMR;
  volatile uint32_t RESERVED_64[7];
  volatile uint32_t RCSR;
  volatile uint32_t RCR1;
  volatile uint32_t RCR2;
  volatile uint32_t RCR3;
  volatile uint32_t RCR4;
  volatile uint32_t RCR5;
  volatile uint32_t RESERVED_98[2];
  volatile uint32_t RDR0;
  volatile uint32_t RDR1;
  volatile uint32_t RESERVED_A8[6];
  volatile uint32_t RFR0;
  volatile uint32_t RFR1;
  volatile uint32_t RESERVED_C8[6];
  volatile uint32_t RMR;
  volatile uint32_t RESERVED_E4[7];
  volatile uint32_t MCR;
  volatile uint32_t MDR;
} zl_i2s0_t;

#define ZL_I2S0 ((zl_i2s0_t *)0x4002F000u)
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
  volatile uint32_t CONTROL;
  volatile uint32_t CLOCK;
  volatile uint32_t STATUS;
  volatile uint32_t SIGNAL_OVERRIDE;
  volatile uint32_t TIMER0;
  volatile uint32_t TIMER1;
  union {
    volatile uint32_t TIMER2_BC11;
    volatile uint32_t TIMER2_BC12;
  };
} zl_usbdcd_t;

#define ZL_USBDCD ((zl_usbdcd_t *)0x40035000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t MOD;
  volatile uint32_t CNT;
  volatile uint32_t IDLY;
  volatile uint32_t CH0C1;
  volatile uint32_t CH0S;
  volatile uint32_t CH0DLY0;
  volatile uint32_t CH0DLY1;
  volatile uint32_t RESERVED_20[6];
  volatile uint32_t CH1C1;
  volatile uint32_t CH1S;
  volatile uint32_t CH1DLY0;
  volatile uint32_t CH1DLY1;
  volatile uint32_t RESERVED_48[66];
  volatile uint32_t DACINTC0;
  volatile uint32_t DACINT0;
  volatile uint32_t DACINTC1;
  volatile uint32_t DACINT1;
  volatile uint32_t RESERVED_160[12];
  volatile uint32_t POEN;
  volatile uint32_t PO0DLY;
  volatile uint32_t PO1DLY;
  volatile uint32_t PO2DLY;
  volatile uint32_t PO3DLY;
} zl_pdb0_t;

#define ZL_PDB0 ((zl_pdb0_t *)0x40036000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t RESERVED_4[55];
  volatile uint32_t LTMR64H;
  volatile uint32_t LTMR64L;
  volatile uint32_t RESERVED_E8[6];
  volatile uint32_t LDVAL0;
  volatile uint32_t CVAL0;
  volatile uint32_t TCTRL0;
  volatile uint32_t TFLG0;
  volatile uint32_t LDVAL1;
  volatile uint32_t CVAL1;
  volatile uint32_t TCTRL1;
  volatile uint32_t TFLG1;
  volatile uint32_t LDVAL2;
  volatile uint32_t CVAL2;
  volatile uint32_t TCTRL2;
  volatile uint32_t TFLG2;
  volatile uint32_t LDVAL3;
  volatile uint32_t CVAL3;
  volatile uint32_t TCTRL3;
  volatile uint32_t TFLG3;
} zl_pit_t;

#define ZL_PIT ((zl_pit_t *)0x40037000u)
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
} zl_ftm0_t;

#define ZL_FTM0 ((zl_ftm0_t *)0x40038000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t RESERVED_1C[12];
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
} zl_ftm1_t;

#define ZL_FTM1 ((zl_ftm1_t *)0x40039000u)
#define ZL_FTM2 ((zl_ftm1_t *)0x4003A000u)
#define ZL_FTM3 ((zl_ftm0_t *)0x400B9000u)
typedef struct {
  volatile uint32_t SC1A;
  volatile uint32_t SC1B;
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t RA;
  volatile uint32_t RB;
  volatile uint32_t CV1;
  volatile uint32_t CV2;
  volatile uint32_t SC2;
  volatile uint32_t SC3;
  volatile uint32_t OFS;
  volatile uint32_t PG;
  volatile uint32_t MG;
  volatile uint32_t CLPD;
  volatile uint32_t CLPS;
  volatile uint32_t CLP4;
  volatile uint32_t CLP3;
  volatile uint32_t CLP2;
  volatile uint32_t CLP1;
  volatile uint32_t CLP0;
  volatile uint32_t RESERVED_50;
  volatile uint32_t CLMD;
  volatile uint32_t CLMS;
  volatile uint32_t CLM4;
  volatile uint32_t CLM3;
  volatile uint32_t CLM2;
  volatile uint32_t CLM1;
  volatile uint32_t CLM0;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x4003B000u)
#define ZL_ADC1 ((zl_adc0_t *)0x400BB000u)
typedef struct {
  volatile uint32_t TSR;
  volatile uint32_t TPR;
  volatile uint32_t TAR;
  volatile uint32_t TCR;
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t LR;
  volatile uint32_t IER;
  volatile uint32_t TTSR;
  volatile uint32_t MER;
  volatile uint32_t MCLR;
  volatile uint32_t MCHR;
  volatile uint32_t RESERVED_30[500];
  volatile uint32_t WAR;
  volatile uint32_t RAR;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x4003D000u)
typedef struct {
  volatile uint32_t REG0;
  volatile uint32_t REG1;
  volatile uint32_t REG2;
  volatile uint32_t REG3;
  volatile uint32_t REG4;
  volatile uint32_t REG5;
  volatile uint32_t REG6;
  volatile uint32_t REG7;
} zl_rfvbat_t;

#define ZL_RFVBAT ((zl_rfvbat_t *)0x4003E000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t PSR;
  volatile uint32_t CMR;
  volatile uint32_t CNR;
} zl_lptmr0_t;

#define ZL_LPTMR0 ((zl_lptmr0_t *)0x40040000u)
#define ZL_RFSYS ((zl_rfvbat_t *)0x40041000u)
typedef struct {
  volatile uint32_t GENCS;
  volatile uint32_t DATA;
  volatile uint32_t TSHD;
} zl_tsi0_t;

#define ZL_TSI0 ((zl_tsi0_t *)0x40045000u)
typedef struct {
  volatile uint32_t SOPT1;
  volatile uint32_t SOPT1CFG;
  volatile uint32_t USBPHYCTL;
  volatile uint32_t RESERVED_C[1022];
  volatile uint32_t SOPT2;
  volatile uint32_t RESERVED_1008;
  volatile uint32_t SOPT4;
  volatile uint32_t SOPT5;
  volatile uint32_t RESERVED_1014;
  volatile uint32_t SOPT7;
  volatile uint32_t SOPT8;
  volatile uint32_t SOPT9;
  volatile uint32_t SDID;
  volatile uint32_t SCGC1;
  volatile uint32_t SCGC2;
  volatile uint32_t SCGC3;
  volatile uint32_t SCGC4;
  volatile uint32_t SCGC5;
  volatile uint32_t SCGC6;
  volatile uint32_t SCGC7;
  volatile uint32_t CLKDIV1;
  volatile uint32_t CLKDIV2;
  volatile uint32_t FCFG1;
  volatile uint32_t FCFG2;
  volatile uint32_t UIDH;
  volatile uint32_t UIDMH;
  volatile uint32_t UIDML;
  volatile uint32_t UIDL;
  volatile uint32_t CLKDIV3;
  volatile uint32_t CLKDIV4;
} zl_sim_t;

#define ZL_SIM ((zl_sim_t *)0x40047000u)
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
} zl_porta_t;

#define ZL_PORTA ((zl_porta_t *)0x40049000u)
#define ZL_PORTB ((zl_porta_t *)0x4004A000u)
#define ZL_PORTC ((zl_porta_t *)0x4004B000u)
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
} zl_portd_t;

#define ZL_PORTD ((zl_portd_t *)0x4004C000u)
#define ZL_PORTE ((zl_porta_t *)0x4004D000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_wdog_t;

/* WDOG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   STCTRLH@0x0(16 位)、STCTRLL@0x2(16 位)、TOVALH@0x4(16 位)、TOVALL@0x6(16 位)、WINH@0x8(16 位)、WINL@0xA(16 位)、REFRESH@0xC(16 位)、UNLOCK@0xE(16 位)、TMROUTH@0x10(16 位)、TMROUTL@0x12(16 位)、RSTCNT@0x14(16 位)、PRESC@0x16(16 位)
 */
#define ZL_WDOG ((zl_wdog_t *)0x40052000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ewm_t;

/* EWM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SERV@0x1(8 位)、CMPL@0x2(8 位)、CMPH@0x3(8 位)
 */
#define ZL_EWM ((zl_ewm_t *)0x40061000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cmt_t;

/* CMT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CGH1@0x0(8 位)、CGL1@0x1(8 位)、CGH2@0x2(8 位)、CGL2@0x3(8 位)、OC@0x4(8 位)、MSC@0x5(8 位)、CMD1@0x6(8 位)、CMD2@0x7(8 位)、CMD3@0x8(8 位)、CMD4@0x9(8 位)、PPS@0xA(8 位)、DMA@0xB(8 位)
 */
#define ZL_CMT ((zl_cmt_t *)0x40062000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_mcg_t;

/* MCG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   C1@0x0(8 位)、C2@0x1(8 位)、C3@0x2(8 位)、C4@0x3(8 位)、C5@0x4(8 位)、C6@0x5(8 位)、S@0x6(8 位)、SC@0x8(8 位)、ATCVH@0xA(8 位)、ATCVL@0xB(8 位)、C7@0xC(8 位)、C8@0xD(8 位)、C9@0xE(8 位)、C11@0x10(8 位)、S2@0x12(8 位)
 */
#define ZL_MCG ((zl_mcg_t *)0x40064000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_osc_t;

/* OSC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR@0x0(8 位)、DIV@0x2(8 位)
 */
#define ZL_OSC ((zl_osc_t *)0x40065000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_i2c0_t;

/* I2C0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   A1@0x0(8 位)、F@0x1(8 位)、C1@0x2(8 位)、S@0x3(8 位)、D@0x4(8 位)、C2@0x5(8 位)、FLT@0x6(8 位)、RA@0x7(8 位)、SMB@0x8(8 位)、A2@0x9(8 位)、SLTH@0xA(8 位)、SLTL@0xB(8 位)
 */
#define ZL_I2C0 ((zl_i2c0_t *)0x40066000u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40067000u)
#define ZL_I2C2 ((zl_i2c0_t *)0x400E6000u)
#define ZL_I2C3 ((zl_i2c0_t *)0x400E7000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart0_t;

/* UART0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)、MA1@0x8(8 位)、MA2@0x9(8 位)、C4@0xA(8 位)、C5@0xB(8 位)、ED@0xC(8 位)、MODEM@0xD(8 位)、IR@0xE(8 位)、PFIFO@0x10(8 位)、CFIFO@0x11(8 位)、SFIFO@0x12(8 位)、TWFIFO@0x13(8 位)、TCFIFO@0x14(8 位)、RWFIFO@0x15(8 位)、RCFIFO@0x16(8 位)、C7816@0x18(8 位)、IE7816@0x19(8 位)、IS7816@0x1A(8 位)、WP7816@0x1B(8 位)、WN7816@0x1C(8 位)、WF7816@0x1D(8 位)、ET7816@0x1E(8 位)、TL7816@0x1F(8 位)、AP7816A_T0@0x3A(8 位)、AP7816B_T0@0x3B(8 位)、WP7816A_T0@0x3C(8 位)、WP7816A_T1@0x3C(8 位)、WP7816B_T0@0x3D(8 位)、WP7816B_T1@0x3D(8 位)、WGP7816_T1@0x3E(8 位)、WP7816C_T1@0x3F(8 位)
 */
#define ZL_UART0 ((zl_uart0_t *)0x4006A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart1_t;

/* UART1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)、MA1@0x8(8 位)、MA2@0x9(8 位)、C4@0xA(8 位)、C5@0xB(8 位)、ED@0xC(8 位)、MODEM@0xD(8 位)、IR@0xE(8 位)、PFIFO@0x10(8 位)、CFIFO@0x11(8 位)、SFIFO@0x12(8 位)、TWFIFO@0x13(8 位)、TCFIFO@0x14(8 位)、RWFIFO@0x15(8 位)、RCFIFO@0x16(8 位)
 */
#define ZL_UART1 ((zl_uart1_t *)0x4006B000u)
#define ZL_UART2 ((zl_uart1_t *)0x4006C000u)
#define ZL_UART3 ((zl_uart1_t *)0x4006D000u)
#define ZL_UART4 ((zl_uart1_t *)0x400EA000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_usb0_t;

/* USB0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PERID@0x0(8 位)、IDCOMP@0x4(8 位)、REV@0x8(8 位)、ADDINFO@0xC(8 位)、OTGISTAT@0x10(8 位)、OTGICR@0x14(8 位)、OTGSTAT@0x18(8 位)、OTGCTL@0x1C(8 位)、ISTAT@0x80(8 位)、INTEN@0x84(8 位)、ERRSTAT@0x88(8 位)、ERREN@0x8C(8 位)、STAT@0x90(8 位)、CTL@0x94(8 位)、ADDR@0x98(8 位)、BDTPAGE1@0x9C(8 位)、FRMNUML@0xA0(8 位)、FRMNUMH@0xA4(8 位)、TOKEN@0xA8(8 位)、SOFTHLD@0xAC(8 位)、BDTPAGE2@0xB0(8 位)、BDTPAGE3@0xB4(8 位)、ENDPT0@0xC0(8 位)、ENDPT1@0xC4(8 位)、ENDPT2@0xC8(8 位)、ENDPT3@0xCC(8 位)、ENDPT4@0xD0(8 位)、ENDPT5@0xD4(8 位)、ENDPT6@0xD8(8 位)、ENDPT7@0xDC(8 位)、ENDPT8@0xE0(8 位)、ENDPT9@0xE4(8 位)、ENDPT10@0xE8(8 位)、ENDPT11@0xEC(8 位)、ENDPT12@0xF0(8 位)、ENDPT13@0xF4(8 位)、ENDPT14@0xF8(8 位)、ENDPT15@0xFC(8 位)、USBCTRL@0x100(8 位)、OBSERVE@0x104(8 位)、CONTROL@0x108(8 位)、USBTRC0@0x10C(8 位)、USBFRMADJUST@0x114(8 位)、CLK_RECOVER_CTRL@0x140(8 位)、CLK_RECOVER_IRC_EN@0x144(8 位)、CLK_RECOVER_INT_EN@0x154(8 位)、CLK_RECOVER_INT_STATUS@0x15C(8 位)
 */
#define ZL_USB0 ((zl_usb0_t *)0x40072000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cmp0_t;

/* CMP0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR0@0x0(8 位)、CR1@0x1(8 位)、FPR@0x2(8 位)、SCR@0x3(8 位)、DACCR@0x4(8 位)、MUXCR@0x5(8 位)
 */
#define ZL_CMP0 ((zl_cmp0_t *)0x40073000u)
#define ZL_CMP1 ((zl_cmp0_t *)0x40073008u)
#define ZL_CMP2 ((zl_cmp0_t *)0x40073010u)
#define ZL_CMP3 ((zl_cmp0_t *)0x40073018u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_vref_t;

/* VREF：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TRM@0x0(8 位)、SC@0x1(8 位)
 */
#define ZL_VREF ((zl_vref_t *)0x40074000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_llwu_t;

/* LLWU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PE1@0x0(8 位)、PE2@0x1(8 位)、PE3@0x2(8 位)、PE4@0x3(8 位)、PE5@0x4(8 位)、PE6@0x5(8 位)、PE7@0x6(8 位)、PE8@0x7(8 位)、ME@0x8(8 位)、PF1@0x9(8 位)、PF2@0xA(8 位)、PF3@0xB(8 位)、PF4@0xC(8 位)、MF5@0xD(8 位)、FILT1@0xE(8 位)、FILT2@0xF(8 位)、FILT3@0x10(8 位)、FILT4@0x11(8 位)
 */
#define ZL_LLWU ((zl_llwu_t *)0x4007C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pmc_t;

/* PMC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   LVDSC1@0x0(8 位)、LVDSC2@0x1(8 位)、REGSC@0x2(8 位)
 */
#define ZL_PMC ((zl_pmc_t *)0x4007D000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_smc_t;

/* SMC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PMPROT@0x0(8 位)、PMCTRL@0x1(8 位)、STOPCTRL@0x2(8 位)、PMSTAT@0x3(8 位)
 */
#define ZL_SMC ((zl_smc_t *)0x4007E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rcm_t;

/* RCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SRS0@0x0(8 位)、SRS1@0x1(8 位)、RPFC@0x4(8 位)、RPFW@0x5(8 位)、MR@0x7(8 位)、SSRS0@0x8(8 位)、SSRS1@0x9(8 位)
 */
#define ZL_RCM ((zl_rcm_t *)0x4007F000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t ER;
  volatile uint32_t OR;
} zl_rng_t;

#define ZL_RNG ((zl_rng_t *)0x400A0000u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t HWGENERAL;
  volatile uint32_t HWHOST;
  volatile uint32_t HWDEVICE;
  volatile uint32_t HWTXBUF;
  volatile uint32_t HWRXBUF;
  volatile uint32_t RESERVED_18[26];
  volatile uint32_t GPTIMER0LD;
  volatile uint32_t GPTIMER0CTL;
  volatile uint32_t GPTIMER1LD;
  volatile uint32_t GPTIMER1CTL;
  volatile uint32_t USB_SBUSCFG;
  volatile uint32_t RESERVED_94[27];
  volatile uint32_t HCIVERSION;
  volatile uint32_t HCSPARAMS;
  volatile uint32_t HCCPARAMS;
  volatile uint32_t RESERVED_10C[6];
  volatile uint32_t DCCPARAMS;
  volatile uint32_t RESERVED_128[6];
  volatile uint32_t USBCMD;
  volatile uint32_t USBSTS;
  volatile uint32_t USBINTR;
  volatile uint32_t FRINDEX;
  volatile uint32_t RESERVED_150;
  union {
    volatile uint32_t DEVICEADDR;
    volatile uint32_t PERIODICLISTBASE;
  };
  union {
    volatile uint32_t ASYNCLISTADDR;
    volatile uint32_t EPLISTADDR;
  };
  volatile uint32_t TTCTRL;
  volatile uint32_t BURSTSIZE;
  volatile uint32_t TXFILLTUNING;
  volatile uint32_t RESERVED_168[4];
  volatile uint32_t ENDPTNAK;
  volatile uint32_t ENDPTNAKEN;
  volatile uint32_t CONFIGFLAG;
  volatile uint32_t PORTSC1;
  volatile uint32_t RESERVED_188[7];
  volatile uint32_t OTGSC;
  volatile uint32_t USBMODE;
  volatile uint32_t EPSETUPSR;
  volatile uint32_t EPPRIME;
  volatile uint32_t EPFLUSH;
  volatile uint32_t EPSR;
  volatile uint32_t EPCOMPLETE;
  volatile uint32_t EPCR0;
  volatile uint32_t EPCR1;
  volatile uint32_t EPCR2;
  volatile uint32_t EPCR3;
  volatile uint32_t EPCR4;
  volatile uint32_t EPCR5;
  volatile uint32_t EPCR6;
  volatile uint32_t EPCR7;
  volatile uint32_t RESERVED_1E0[8];
  volatile uint32_t USBGENCTRL;
} zl_usbhs_t;

/* USBHS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DCIVERSION@0x122(16 位)
 */
#define ZL_USBHS ((zl_usbhs_t *)0x400A1000u)
typedef struct {
  volatile uint32_t PWD;
  volatile uint32_t PWD_SET;
  volatile uint32_t PWD_CLR;
  volatile uint32_t PWD_TOG;
  volatile uint32_t TX;
  volatile uint32_t TX_SET;
  volatile uint32_t TX_CLR;
  volatile uint32_t TX_TOG;
  volatile uint32_t RX;
  volatile uint32_t RX_SET;
  volatile uint32_t RX_CLR;
  volatile uint32_t RX_TOG;
  volatile uint32_t CTRL;
  volatile uint32_t CTRL_SET;
  volatile uint32_t CTRL_CLR;
  volatile uint32_t CTRL_TOG;
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t DEBUG;
  volatile uint32_t DEBUG_SET;
  volatile uint32_t DEBUG_CLR;
  volatile uint32_t DEBUG_TOG;
  volatile uint32_t DEBUG0_STATUS;
  volatile uint32_t RESERVED_64[3];
  volatile uint32_t DEBUG1;
  volatile uint32_t DEBUG1_SET;
  volatile uint32_t DEBUG1_CLR;
  volatile uint32_t DEBUG1_TOG;
  volatile uint32_t VERSION;
  volatile uint32_t RESERVED_84[7];
  volatile uint32_t PLL_SIC;
  volatile uint32_t PLL_SIC_SET;
  volatile uint32_t PLL_SIC_CLR;
  volatile uint32_t PLL_SIC_TOG;
  volatile uint32_t RESERVED_B0[4];
  volatile uint32_t USB1_VBUS_DETECT;
  volatile uint32_t USB1_VBUS_DETECT_SET;
  volatile uint32_t USB1_VBUS_DETECT_CLR;
  volatile uint32_t USB1_VBUS_DETECT_TOG;
  volatile uint32_t USB1_VBUS_DET_STAT;
  volatile uint32_t RESERVED_D4[7];
  volatile uint32_t USB1_CHRG_DET_STAT;
  volatile uint32_t RESERVED_F4[3];
  volatile uint32_t ANACTRL;
  volatile uint32_t ANACTRL_SET;
  volatile uint32_t ANACTRL_CLR;
  volatile uint32_t ANACTRL_TOG;
  volatile uint32_t USB1_LOOPBACK;
  volatile uint32_t USB1_LOOPBACK_SET;
  volatile uint32_t USB1_LOOPBACK_CLR;
  volatile uint32_t USB1_LOOPBACK_TOG;
  volatile uint32_t USB1_LOOPBACK_HSFSCNT;
  volatile uint32_t USB1_LOOPBACK_HSFSCNT_SET;
  volatile uint32_t USB1_LOOPBACK_HSFSCNT_CLR;
  volatile uint32_t USB1_LOOPBACK_HSFSCNT_TOG;
  volatile uint32_t TRIM_OVERRIDE_EN;
  volatile uint32_t TRIM_OVERRIDE_EN_SET;
  volatile uint32_t TRIM_OVERRIDE_EN_CLR;
  volatile uint32_t TRIM_OVERRIDE_EN_TOG;
} zl_usbphy_t;

#define ZL_USBPHY ((zl_usbphy_t *)0x400A2000u)
#define ZL_USBHSDCD ((zl_usbdcd_t *)0x400A3000u)
typedef struct {
  volatile uint32_t DSADDR;
  volatile uint32_t BLKATTR;
  volatile uint32_t CMDARG;
  volatile uint32_t XFERTYP;
  volatile uint32_t CMDRSP0;
  volatile uint32_t CMDRSP1;
  volatile uint32_t CMDRSP2;
  volatile uint32_t CMDRSP3;
  volatile uint32_t DATPORT;
  volatile uint32_t PRSSTAT;
  volatile uint32_t PROCTL;
  volatile uint32_t SYSCTL;
  volatile uint32_t IRQSTAT;
  volatile uint32_t IRQSTATEN;
  volatile uint32_t IRQSIGEN;
  volatile uint32_t AC12ERR;
  volatile uint32_t HTCAPBLT;
  volatile uint32_t WML;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t FEVT;
  volatile uint32_t ADMAES;
  volatile uint32_t ADSADDR;
  volatile uint32_t RESERVED_5C[25];
  volatile uint32_t VENDOR;
  volatile uint32_t MMCBOOT;
  volatile uint32_t RESERVED_C8[13];
  volatile uint32_t HOSTVER;
} zl_sdhc_t;

#define ZL_SDHC ((zl_sdhc_t *)0x400B1000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t EIR;
  volatile uint32_t EIMR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t RDAR;
  volatile uint32_t TDAR;
  volatile uint32_t RESERVED_18[3];
  volatile uint32_t ECR;
  volatile uint32_t RESERVED_28[6];
  volatile uint32_t MMFR;
  volatile uint32_t MSCR;
  volatile uint32_t RESERVED_48[7];
  volatile uint32_t MIBC;
  volatile uint32_t RESERVED_68[7];
  volatile uint32_t RCR;
  volatile uint32_t RESERVED_88[15];
  volatile uint32_t TCR;
  volatile uint32_t RESERVED_C8[7];
  volatile uint32_t PALR;
  volatile uint32_t PAUR;
  volatile uint32_t OPD;
  volatile uint32_t RESERVED_F0[10];
  volatile uint32_t IAUR;
  volatile uint32_t IALR;
  volatile uint32_t GAUR;
  volatile uint32_t GALR;
  volatile uint32_t RESERVED_128[7];
  volatile uint32_t TFWR;
  volatile uint32_t RESERVED_148[14];
  volatile uint32_t RDSR;
  volatile uint32_t TDSR;
  volatile uint32_t MRBR;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t RSFL;
  volatile uint32_t RSEM;
  volatile uint32_t RAEM;
  volatile uint32_t RAFL;
  volatile uint32_t TSEM;
  volatile uint32_t TAEM;
  volatile uint32_t TAFL;
  volatile uint32_t TIPG;
  volatile uint32_t FTRL;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t TACC;
  volatile uint32_t RACC;
  volatile uint32_t RESERVED_1C8[14];
  volatile uint32_t RMON_T_DROP;
  volatile uint32_t RMON_T_PACKETS;
  volatile uint32_t RMON_T_BC_PKT;
  volatile uint32_t RMON_T_MC_PKT;
  volatile uint32_t RMON_T_CRC_ALIGN;
  volatile uint32_t RMON_T_UNDERSIZE;
  volatile uint32_t RMON_T_OVERSIZE;
  volatile uint32_t RMON_T_FRAG;
  volatile uint32_t RMON_T_JAB;
  volatile uint32_t RMON_T_COL;
  volatile uint32_t RMON_T_P64;
  volatile uint32_t RMON_T_P65TO127;
  volatile uint32_t RMON_T_P128TO255;
  volatile uint32_t RMON_T_P256TO511;
  volatile uint32_t RMON_T_P512TO1023;
  volatile uint32_t RMON_T_P1024TO2047;
  volatile uint32_t RMON_T_P_GTE2048;
  volatile uint32_t RMON_T_OCTETS;
  volatile uint32_t IEEE_T_DROP;
  volatile uint32_t IEEE_T_FRAME_OK;
  volatile uint32_t IEEE_T_1COL;
  volatile uint32_t IEEE_T_MCOL;
  volatile uint32_t IEEE_T_DEF;
  volatile uint32_t IEEE_T_LCOL;
  volatile uint32_t IEEE_T_EXCOL;
  volatile uint32_t IEEE_T_MACERR;
  volatile uint32_t IEEE_T_CSERR;
  volatile uint32_t IEEE_T_SQE;
  volatile uint32_t IEEE_T_FDXFC;
  volatile uint32_t IEEE_T_OCTETS_OK;
  volatile uint32_t RESERVED_278[3];
  volatile uint32_t RMON_R_PACKETS;
  volatile uint32_t RMON_R_BC_PKT;
  volatile uint32_t RMON_R_MC_PKT;
  volatile uint32_t RMON_R_CRC_ALIGN;
  volatile uint32_t RMON_R_UNDERSIZE;
  volatile uint32_t RMON_R_OVERSIZE;
  volatile uint32_t RMON_R_FRAG;
  volatile uint32_t RMON_R_JAB;
  volatile uint32_t RMON_R_RESVD_0;
  volatile uint32_t RMON_R_P64;
  volatile uint32_t RMON_R_P65TO127;
  volatile uint32_t RMON_R_P128TO255;
  volatile uint32_t RMON_R_P256TO511;
  volatile uint32_t RMON_R_P512TO1023;
  volatile uint32_t RMON_R_P1024TO2047;
  volatile uint32_t RMON_R_P_GTE2048;
  volatile uint32_t RMON_R_OCTETS;
  volatile uint32_t IEEE_R_DROP;
  volatile uint32_t IEEE_R_FRAME_OK;
  volatile uint32_t IEEE_R_CRC;
  volatile uint32_t IEEE_R_ALIGN;
  volatile uint32_t IEEE_R_MACERR;
  volatile uint32_t IEEE_R_FDXFC;
  volatile uint32_t IEEE_R_OCTETS_OK;
  volatile uint32_t RESERVED_2E4[71];
  volatile uint32_t ATCR;
  volatile uint32_t ATVR;
  volatile uint32_t ATOFF;
  volatile uint32_t ATPER;
  volatile uint32_t ATCOR;
  volatile uint32_t ATINC;
  volatile uint32_t ATSTMP;
  volatile uint32_t RESERVED_41C[122];
  volatile uint32_t TGSR;
  volatile uint32_t TCSR0;
  volatile uint32_t TCCR0;
  volatile uint32_t TCSR1;
  volatile uint32_t TCCR1;
  volatile uint32_t TCSR2;
  volatile uint32_t TCCR2;
  volatile uint32_t TCSR3;
  volatile uint32_t TCCR3;
} zl_enet_t;

#define ZL_ENET ((zl_enet_t *)0x400C0000u)
typedef struct {
  volatile uint32_t BAUD;
  volatile uint32_t STAT;
  volatile uint32_t CTRL;
  volatile uint32_t DATA;
  volatile uint32_t MATCH;
  volatile uint32_t MODIR;
} zl_lpuart0_t;

#define ZL_LPUART0 ((zl_lpuart0_t *)0x400C4000u)
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t RESERVED_1C[13];
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_54[4];
  volatile uint32_t COMBINE;
  volatile uint32_t RESERVED_68[2];
  volatile uint32_t POL;
  volatile uint32_t RESERVED_74;
  volatile uint32_t FILTER;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t QDCTRL;
  volatile uint32_t CONF;
} zl_tpm1_t;

#define ZL_TPM1 ((zl_tpm1_t *)0x400C9000u)
#define ZL_TPM2 ((zl_tpm1_t *)0x400CA000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac0_t;

/* DAC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DAT0L@0x0(8 位)、DAT0H@0x1(8 位)、DAT1L@0x2(8 位)、DAT1H@0x3(8 位)、DAT2L@0x4(8 位)、DAT2H@0x5(8 位)、DAT3L@0x6(8 位)、DAT3H@0x7(8 位)、DAT4L@0x8(8 位)、DAT4H@0x9(8 位)、DAT5L@0xA(8 位)、DAT5H@0xB(8 位)、DAT6L@0xC(8 位)、DAT6H@0xD(8 位)、DAT7L@0xE(8 位)、DAT7H@0xF(8 位)、DAT8L@0x10(8 位)、DAT8H@0x11(8 位)、DAT9L@0x12(8 位)、DAT9H@0x13(8 位)、DAT10L@0x14(8 位)、DAT10H@0x15(8 位)、DAT11L@0x16(8 位)、DAT11H@0x17(8 位)、DAT12L@0x18(8 位)、DAT12H@0x19(8 位)、DAT13L@0x1A(8 位)、DAT13H@0x1B(8 位)、DAT14L@0x1C(8 位)、DAT14H@0x1D(8 位)、DAT15L@0x1E(8 位)、DAT15H@0x1F(8 位)、SR@0x20(8 位)、C0@0x21(8 位)、C1@0x22(8 位)、C2@0x23(8 位)
 */
#define ZL_DAC0 ((zl_dac0_t *)0x400CC000u)
#define ZL_DAC1 ((zl_dac0_t *)0x400CD000u)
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
  volatile uint32_t RESERVED_0[2];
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
  volatile uint32_t RESERVED_D40[18];
  volatile uint32_t CPACR;
  volatile uint32_t RESERVED_D8C[106];
  volatile uint32_t FPCCR;
  volatile uint32_t FPCAR;
  volatile uint32_t FPDSCR;
} zl_systemcontrol_t;

#define ZL_SystemControl ((zl_systemcontrol_t *)0xE000E000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RVR;
  volatile uint32_t CVR;
  volatile uint32_t CALIB;
} zl_systick_t;

#define ZL_SysTick ((zl_systick_t *)0xE000E010u)
typedef struct {
  volatile uint32_t NVICISER0;
  volatile uint32_t NVICISER1;
  volatile uint32_t NVICISER2;
  volatile uint32_t NVICISER3;
  volatile uint32_t RESERVED_10[28];
  volatile uint32_t NVICICER0;
  volatile uint32_t NVICICER1;
  volatile uint32_t NVICICER2;
  volatile uint32_t NVICICER3;
  volatile uint32_t RESERVED_90[28];
  volatile uint32_t NVICISPR0;
  volatile uint32_t NVICISPR1;
  volatile uint32_t NVICISPR2;
  volatile uint32_t NVICISPR3;
  volatile uint32_t RESERVED_110[28];
  volatile uint32_t NVICICPR0;
  volatile uint32_t NVICICPR1;
  volatile uint32_t NVICICPR2;
  volatile uint32_t NVICICPR3;
  volatile uint32_t RESERVED_190[28];
  volatile uint32_t NVICIABR0;
  volatile uint32_t NVICIABR1;
  volatile uint32_t NVICIABR2;
  volatile uint32_t NVICIABR3;
  volatile uint32_t RESERVED_210[764];
  volatile uint32_t NVICSTIR;
} zl_nvic_t;

/* NVIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   NVICIP0@0x300(8 位)、NVICIP1@0x301(8 位)、NVICIP2@0x302(8 位)、NVICIP3@0x303(8 位)、NVICIP4@0x304(8 位)、NVICIP5@0x305(8 位)、NVICIP6@0x306(8 位)、NVICIP7@0x307(8 位)、NVICIP8@0x308(8 位)、NVICIP9@0x309(8 位)、NVICIP10@0x30A(8 位)、NVICIP11@0x30B(8 位)、NVICIP12@0x30C(8 位)、NVICIP13@0x30D(8 位)、NVICIP14@0x30E(8 位)、NVICIP15@0x30F(8 位)、NVICIP16@0x310(8 位)、NVICIP17@0x311(8 位)、NVICIP18@0x312(8 位)、NVICIP19@0x313(8 位)、NVICIP20@0x314(8 位)、NVICIP21@0x315(8 位)、NVICIP22@0x316(8 位)、NVICIP23@0x317(8 位)、NVICIP24@0x318(8 位)、NVICIP25@0x319(8 位)、NVICIP26@0x31A(8 位)、NVICIP27@0x31B(8 位)、NVICIP28@0x31C(8 位)、NVICIP29@0x31D(8 位)、NVICIP30@0x31E(8 位)、NVICIP31@0x31F(8 位)、NVICIP32@0x320(8 位)、NVICIP33@0x321(8 位)、NVICIP34@0x322(8 位)、NVICIP35@0x323(8 位)、NVICIP36@0x324(8 位)、NVICIP37@0x325(8 位)、NVICIP38@0x326(8 位)、NVICIP39@0x327(8 位)、NVICIP40@0x328(8 位)、NVICIP41@0x329(8 位)、NVICIP42@0x32A(8 位)、NVICIP43@0x32B(8 位)、NVICIP44@0x32C(8 位)、NVICIP45@0x32D(8 位)、NVICIP46@0x32E(8 位)、NVICIP47@0x32F(8 位)、NVICIP48@0x330(8 位)、NVICIP49@0x331(8 位)、NVICIP50@0x332(8 位)、NVICIP51@0x333(8 位)、NVICIP52@0x334(8 位)、NVICIP53@0x335(8 位)、NVICIP54@0x336(8 位)、NVICIP55@0x337(8 位)、NVICIP56@0x338(8 位)、NVICIP57@0x339(8 位)、NVICIP58@0x33A(8 位)、NVICIP59@0x33B(8 位)、NVICIP60@0x33C(8 位)、NVICIP61@0x33D(8 位)、NVICIP62@0x33E(8 位)、NVICIP63@0x33F(8 位)、NVICIP64@0x340(8 位)、NVICIP65@0x341(8 位)、NVICIP66@0x342(8 位)、NVICIP67@0x343(8 位)、NVICIP68@0x344(8 位)、NVICIP69@0x345(8 位)、NVICIP70@0x346(8 位)、NVICIP71@0x347(8 位)、NVICIP72@0x348(8 位)、NVICIP73@0x349(8 位)、NVICIP74@0x34A(8 位)、NVICIP75@0x34B(8 位)、NVICIP76@0x34C(8 位)、NVICIP77@0x34D(8 位)、NVICIP78@0x34E(8 位)、NVICIP79@0x34F(8 位)、NVICIP80@0x350(8 位)、NVICIP81@0x351(8 位)、NVICIP82@0x352(8 位)、NVICIP83@0x353(8 位)、NVICIP84@0x354(8 位)、NVICIP85@0x355(8 位)、NVICIP86@0x356(8 位)、NVICIP87@0x357(8 位)、NVICIP88@0x358(8 位)、NVICIP89@0x359(8 位)、NVICIP90@0x35A(8 位)、NVICIP91@0x35B(8 位)、NVICIP92@0x35C(8 位)、NVICIP93@0x35D(8 位)、NVICIP94@0x35E(8 位)、NVICIP95@0x35F(8 位)、NVICIP96@0x360(8 位)、NVICIP97@0x361(8 位)、NVICIP98@0x362(8 位)、NVICIP99@0x363(8 位)、NVICIP100@0x364(8 位)、NVICIP101@0x365(8 位)、NVICIP102@0x366(8 位)、NVICIP103@0x367(8 位)、NVICIP104@0x368(8 位)、NVICIP105@0x369(8 位)
 */
#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
typedef struct {
  volatile uint32_t RESERVED_0[3];
  volatile uint32_t CR;
  volatile uint32_t ISCR;
  volatile uint32_t ETBCC;
  volatile uint32_t ETBRL;
  volatile uint32_t ETBCNT;
  volatile uint32_t FADR;
  volatile uint32_t FATR;
  volatile uint32_t FDR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t PID;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t CPO;
} zl_mcm_t;

/* MCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PLASC@0x8(16 位)、PLAMC@0xA(16 位)
 */
#define ZL_MCM ((zl_mcm_t *)0xE0080000u)
typedef struct {
  volatile uint32_t CAU_DIRECT0;
  volatile uint32_t CAU_DIRECT1;
  volatile uint32_t CAU_DIRECT2;
  volatile uint32_t CAU_DIRECT3;
  volatile uint32_t CAU_DIRECT4;
  volatile uint32_t CAU_DIRECT5;
  volatile uint32_t CAU_DIRECT6;
  volatile uint32_t CAU_DIRECT7;
  volatile uint32_t CAU_DIRECT8;
  volatile uint32_t CAU_DIRECT9;
  volatile uint32_t CAU_DIRECT10;
  volatile uint32_t CAU_DIRECT11;
  volatile uint32_t CAU_DIRECT12;
  volatile uint32_t CAU_DIRECT13;
  volatile uint32_t CAU_DIRECT14;
  volatile uint32_t CAU_DIRECT15;
  volatile uint32_t RESERVED_40[512];
  volatile uint32_t CAU_LDR_CASR;
  volatile uint32_t CAU_LDR_CAA;
  volatile uint32_t CAU_LDR_CA0;
  volatile uint32_t CAU_LDR_CA1;
  volatile uint32_t CAU_LDR_CA2;
  volatile uint32_t CAU_LDR_CA3;
  volatile uint32_t CAU_LDR_CA4;
  volatile uint32_t CAU_LDR_CA5;
  volatile uint32_t CAU_LDR_CA6;
  volatile uint32_t CAU_LDR_CA7;
  volatile uint32_t CAU_LDR_CA8;
  volatile uint32_t RESERVED_86C[5];
  volatile uint32_t CAU_STR_CASR;
  volatile uint32_t CAU_STR_CAA;
  volatile uint32_t CAU_STR_CA0;
  volatile uint32_t CAU_STR_CA1;
  volatile uint32_t CAU_STR_CA2;
  volatile uint32_t CAU_STR_CA3;
  volatile uint32_t CAU_STR_CA4;
  volatile uint32_t CAU_STR_CA5;
  volatile uint32_t CAU_STR_CA6;
  volatile uint32_t CAU_STR_CA7;
  volatile uint32_t CAU_STR_CA8;
  volatile uint32_t RESERVED_8AC[5];
  volatile uint32_t CAU_ADR_CASR;
  volatile uint32_t CAU_ADR_CAA;
  volatile uint32_t CAU_ADR_CA0;
  volatile uint32_t CAU_ADR_CA1;
  volatile uint32_t CAU_ADR_CA2;
  volatile uint32_t CAU_ADR_CA3;
  volatile uint32_t CAU_ADR_CA4;
  volatile uint32_t CAU_ADR_CA5;
  volatile uint32_t CAU_ADR_CA6;
  volatile uint32_t CAU_ADR_CA7;
  volatile uint32_t CAU_ADR_CA8;
  volatile uint32_t RESERVED_8EC[5];
  volatile uint32_t CAU_RADR_CASR;
  volatile uint32_t CAU_RADR_CAA;
  volatile uint32_t CAU_RADR_CA0;
  volatile uint32_t CAU_RADR_CA1;
  volatile uint32_t CAU_RADR_CA2;
  volatile uint32_t CAU_RADR_CA3;
  volatile uint32_t CAU_RADR_CA4;
  volatile uint32_t CAU_RADR_CA5;
  volatile uint32_t CAU_RADR_CA6;
  volatile uint32_t CAU_RADR_CA7;
  volatile uint32_t CAU_RADR_CA8;
  volatile uint32_t RESERVED_92C[21];
  volatile uint32_t CAU_XOR_CASR;
  volatile uint32_t CAU_XOR_CAA;
  volatile uint32_t CAU_XOR_CA0;
  volatile uint32_t CAU_XOR_CA1;
  volatile uint32_t CAU_XOR_CA2;
  volatile uint32_t CAU_XOR_CA3;
  volatile uint32_t CAU_XOR_CA4;
  volatile uint32_t CAU_XOR_CA5;
  volatile uint32_t CAU_XOR_CA6;
  volatile uint32_t CAU_XOR_CA7;
  volatile uint32_t CAU_XOR_CA8;
  volatile uint32_t RESERVED_9AC[5];
  volatile uint32_t CAU_ROTL_CASR;
  volatile uint32_t CAU_ROTL_CAA;
  volatile uint32_t CAU_ROTL_CA0;
  volatile uint32_t CAU_ROTL_CA1;
  volatile uint32_t CAU_ROTL_CA2;
  volatile uint32_t CAU_ROTL_CA3;
  volatile uint32_t CAU_ROTL_CA4;
  volatile uint32_t CAU_ROTL_CA5;
  volatile uint32_t CAU_ROTL_CA6;
  volatile uint32_t CAU_ROTL_CA7;
  volatile uint32_t CAU_ROTL_CA8;
  volatile uint32_t RESERVED_9EC[69];
  volatile uint32_t CAU_AESC_CASR;
  volatile uint32_t CAU_AESC_CAA;
  volatile uint32_t CAU_AESC_CA0;
  volatile uint32_t CAU_AESC_CA1;
  volatile uint32_t CAU_AESC_CA2;
  volatile uint32_t CAU_AESC_CA3;
  volatile uint32_t CAU_AESC_CA4;
  volatile uint32_t CAU_AESC_CA5;
  volatile uint32_t CAU_AESC_CA6;
  volatile uint32_t CAU_AESC_CA7;
  volatile uint32_t CAU_AESC_CA8;
  volatile uint32_t RESERVED_B2C[5];
  volatile uint32_t CAU_AESIC_CASR;
  volatile uint32_t CAU_AESIC_CAA;
  volatile uint32_t CAU_AESIC_CA0;
  volatile uint32_t CAU_AESIC_CA1;
  volatile uint32_t CAU_AESIC_CA2;
  volatile uint32_t CAU_AESIC_CA3;
  volatile uint32_t CAU_AESIC_CA4;
  volatile uint32_t CAU_AESIC_CA5;
  volatile uint32_t CAU_AESIC_CA6;
  volatile uint32_t CAU_AESIC_CA7;
  volatile uint32_t CAU_AESIC_CA8;
} zl_cau_t;

#define ZL_CAU ((zl_cau_t *)0xE0081000u)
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
