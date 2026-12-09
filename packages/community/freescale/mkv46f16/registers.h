/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MKV46F16（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfl_flashconfig_t;

/* FTFL_FlashConfig：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BACKKEY3@0x0(8 位)、BACKKEY2@0x1(8 位)、BACKKEY1@0x2(8 位)、BACKKEY0@0x3(8 位)、BACKKEY7@0x4(8 位)、BACKKEY6@0x5(8 位)、BACKKEY5@0x6(8 位)、BACKKEY4@0x7(8 位)、FPROT3@0x8(8 位)、FPROT2@0x9(8 位)、FPROT1@0xA(8 位)、FPROT0@0xB(8 位)、FSEC@0xC(8 位)、FOPT@0xD(8 位)、FEPROT@0xE(8 位)、FDPROT@0xF(8 位)
 */
#define ZL_FTFL_FlashConfig ((zl_ftfl_flashconfig_t *)0x00000400u)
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
} zl_aips_t;

#define ZL_AIPS ((zl_aips_t *)0x40000000u)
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
  volatile uint32_t PFAPR;
  volatile uint32_t PFB0CR;
  volatile uint32_t RESERVED_8[62];
  volatile uint32_t TAGVDW0S0;
  volatile uint32_t TAGVDW0S1;
  volatile uint32_t TAGVDW1S0;
  volatile uint32_t TAGVDW1S1;
  volatile uint32_t TAGVDW2S0;
  volatile uint32_t TAGVDW2S1;
  volatile uint32_t TAGVDW3S0;
  volatile uint32_t TAGVDW3S1;
  volatile uint32_t RESERVED_120[56];
  volatile uint32_t DATAW0S0UM;
  volatile uint32_t DATAW0S0MU;
  volatile uint32_t DATAW0S0ML;
  volatile uint32_t DATAW0S0LM;
  volatile uint32_t DATAW0S1UM;
  volatile uint32_t DATAW0S1MU;
  volatile uint32_t DATAW0S1ML;
  volatile uint32_t DATAW0S1LM;
  volatile uint32_t DATAW1S0UM;
  volatile uint32_t DATAW1S0MU;
  volatile uint32_t DATAW1S0ML;
  volatile uint32_t DATAW1S0LM;
  volatile uint32_t DATAW1S1UM;
  volatile uint32_t DATAW1S1MU;
  volatile uint32_t DATAW1S1ML;
  volatile uint32_t DATAW1S1LM;
  volatile uint32_t DATAW2S0UM;
  volatile uint32_t DATAW2S0MU;
  volatile uint32_t DATAW2S0ML;
  volatile uint32_t DATAW2S0LM;
  volatile uint32_t DATAW2S1UM;
  volatile uint32_t DATAW2S1MU;
  volatile uint32_t DATAW2S1ML;
  volatile uint32_t DATAW2S1LM;
  volatile uint32_t DATAW3S0UM;
  volatile uint32_t DATAW3S0MU;
  volatile uint32_t DATAW3S0ML;
  volatile uint32_t DATAW3S0LM;
  volatile uint32_t DATAW3S1UM;
  volatile uint32_t DATAW3S1MU;
  volatile uint32_t DATAW3S1ML;
  volatile uint32_t DATAW3S1LM;
} zl_fmc_t;

#define ZL_FMC ((zl_fmc_t *)0x4001F000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfa_t;

/* FTFA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FSTAT@0x0(8 位)、FCNFG@0x1(8 位)、FSEC@0x2(8 位)、FOPT@0x3(8 位)、FCCOB3@0x4(8 位)、FCCOB2@0x5(8 位)、FCCOB1@0x6(8 位)、FCCOB0@0x7(8 位)、FCCOB7@0x8(8 位)、FCCOB6@0x9(8 位)、FCCOB5@0xA(8 位)、FCCOB4@0xB(8 位)、FCCOBB@0xC(8 位)、FCCOBA@0xD(8 位)、FCCOB9@0xE(8 位)、FCCOB8@0xF(8 位)、FPROT3@0x10(8 位)、FPROT2@0x11(8 位)、FPROT1@0x12(8 位)、FPROT0@0x13(8 位)、XACCH3@0x18(8 位)、XACCH2@0x19(8 位)、XACCH1@0x1A(8 位)、XACCH0@0x1B(8 位)、XACCL3@0x1C(8 位)、XACCL2@0x1D(8 位)、XACCL1@0x1E(8 位)、XACCL0@0x1F(8 位)、SACCH3@0x20(8 位)、SACCH2@0x21(8 位)、SACCH1@0x22(8 位)、SACCH0@0x23(8 位)、SACCL3@0x24(8 位)、SACCL2@0x25(8 位)、SACCL1@0x26(8 位)、SACCL0@0x27(8 位)、FACSS@0x28(8 位)、FACSN@0x2B(8 位)
 */
#define ZL_FTFA ((zl_ftfa_t *)0x40020000u)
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
#define ZL_FTM3 ((zl_ftm0_t *)0x40026000u)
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
typedef struct {
  volatile uint32_t SC;
  volatile uint32_t MOD;
  volatile uint32_t CNT;
  volatile uint32_t IDLY;
  volatile uint32_t CHC1;
  volatile uint32_t CHS;
  volatile uint32_t CHDLY0;
  volatile uint32_t CHDLY1;
  volatile uint32_t CHDLY2;
  volatile uint32_t CHDLY3;
  volatile uint32_t RESERVED_28[74];
  volatile uint32_t DACINTC;
  volatile uint32_t DACINT;
  volatile uint32_t RESERVED_158[14];
  volatile uint32_t POEN;
  volatile uint32_t PO0DLY;
  volatile uint32_t PO1DLY;
  volatile uint32_t PO2DLY;
  volatile uint32_t PO3DLY;
} zl_pdb0_t;

#define ZL_PDB0 ((zl_pdb0_t *)0x40036000u)
#define ZL_PDB1 ((zl_pdb0_t *)0x40031000u)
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
  volatile uint32_t RESERVED_0;
} zl_pwma_t;

/* PWMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SM0CNT@0x0(16 位)、SM0INIT@0x2(16 位)、SM0CTRL2@0x4(16 位)、SM0CTRL@0x6(16 位)、SM0VAL0@0xA(16 位)、SM0FRACVAL1@0xC(16 位)、SM0VAL1@0xE(16 位)、SM0FRACVAL2@0x10(16 位)、SM0VAL2@0x12(16 位)、SM0FRACVAL3@0x14(16 位)、SM0VAL3@0x16(16 位)、SM0FRACVAL4@0x18(16 位)、SM0VAL4@0x1A(16 位)、SM0FRACVAL5@0x1C(16 位)、SM0VAL5@0x1E(16 位)、SM0FRCTRL@0x20(16 位)、SM0OCTRL@0x22(16 位)、SM0STS@0x24(16 位)、SM0INTEN@0x26(16 位)、SM0DMAEN@0x28(16 位)、SM0TCTRL@0x2A(16 位)、SM0DISMAP0@0x2C(16 位)、SM0DISMAP1@0x2E(16 位)、SM0DTCNT0@0x30(16 位)、SM0DTCNT1@0x32(16 位)、SM0CAPTCTRLA@0x34(16 位)、SM0CAPTCOMPA@0x36(16 位)、SM0CAPTCTRLB@0x38(16 位)、SM0CAPTCOMPB@0x3A(16 位)、SM0CAPTCTRLX@0x3C(16 位)、SM0CAPTCOMPX@0x3E(16 位)、SM0CVAL0@0x40(16 位)、SM0CVAL0CYC@0x42(16 位)、SM0CVAL1@0x44(16 位)、SM0CVAL1CYC@0x46(16 位)、SM0CVAL2@0x48(16 位)、SM0CVAL2CYC@0x4A(16 位)、SM0CVAL3@0x4C(16 位)、SM0CVAL3CYC@0x4E(16 位)、SM0CVAL4@0x50(16 位)、SM0CVAL4CYC@0x52(16 位)、SM0CVAL5@0x54(16 位)、SM0CVAL5CYC@0x56(16 位)、SM1CNT@0x60(16 位)、SM1INIT@0x62(16 位)、SM1CTRL2@0x64(16 位)、SM1CTRL@0x66(16 位)、SM1VAL0@0x6A(16 位)、SM1FRACVAL1@0x6C(16 位)、SM1VAL1@0x6E(16 位)、SM1FRACVAL2@0x70(16 位)、SM1VAL2@0x72(16 位)、SM1FRACVAL3@0x74(16 位)、SM1VAL3@0x76(16 位)、SM1FRACVAL4@0x78(16 位)、SM1VAL4@0x7A(16 位)、SM1FRACVAL5@0x7C(16 位)、SM1VAL5@0x7E(16 位)、SM1FRCTRL@0x80(16 位)、SM1OCTRL@0x82(16 位)、SM1STS@0x84(16 位)、SM1INTEN@0x86(16 位)、SM1DMAEN@0x88(16 位)、SM1TCTRL@0x8A(16 位)、SM1DISMAP0@0x8C(16 位)、SM1DISMAP1@0x8E(16 位)、SM1DTCNT0@0x90(16 位)、SM1DTCNT1@0x92(16 位)、SM1CAPTCTRLA@0x94(16 位)、SM1CAPTCOMPA@0x96(16 位)、SM1CAPTCTRLB@0x98(16 位)、SM1CAPTCOMPB@0x9A(16 位)、SM1CAPTCTRLX@0x9C(16 位)、SM1CAPTCOMPX@0x9E(16 位)、SM1CVAL0@0xA0(16 位)、SM1CVAL0CYC@0xA2(16 位)、SM1CVAL1@0xA4(16 位)、SM1CVAL1CYC@0xA6(16 位)、SM1CVAL2@0xA8(16 位)、SM1CVAL2CYC@0xAA(16 位)、SM1CVAL3@0xAC(16 位)、SM1CVAL3CYC@0xAE(16 位)、SM1CVAL4@0xB0(16 位)、SM1CVAL4CYC@0xB2(16 位)、SM1CVAL5@0xB4(16 位)、SM1CVAL5CYC@0xB6(16 位)、SM2CNT@0xC0(16 位)、SM2INIT@0xC2(16 位)、SM2CTRL2@0xC4(16 位)、SM2CTRL@0xC6(16 位)、SM2VAL0@0xCA(16 位)、SM2FRACVAL1@0xCC(16 位)、SM2VAL1@0xCE(16 位)、SM2FRACVAL2@0xD0(16 位)、SM2VAL2@0xD2(16 位)、SM2FRACVAL3@0xD4(16 位)、SM2VAL3@0xD6(16 位)、SM2FRACVAL4@0xD8(16 位)、SM2VAL4@0xDA(16 位)、SM2FRACVAL5@0xDC(16 位)、SM2VAL5@0xDE(16 位)、SM2FRCTRL@0xE0(16 位)、SM2OCTRL@0xE2(16 位)、SM2STS@0xE4(16 位)、SM2INTEN@0xE6(16 位)、SM2DMAEN@0xE8(16 位)、SM2TCTRL@0xEA(16 位)、SM2DISMAP0@0xEC(16 位)、SM2DISMAP1@0xEE(16 位)、SM2DTCNT0@0xF0(16 位)、SM2DTCNT1@0xF2(16 位)、SM2CAPTCTRLA@0xF4(16 位)、SM2CAPTCOMPA@0xF6(16 位)、SM2CAPTCTRLB@0xF8(16 位)、SM2CAPTCOMPB@0xFA(16 位)、SM2CAPTCTRLX@0xFC(16 位)、SM2CAPTCOMPX@0xFE(16 位)、SM2CVAL0@0x100(16 位)、SM2CVAL0CYC@0x102(16 位)、SM2CVAL1@0x104(16 位)、SM2CVAL1CYC@0x106(16 位)、SM2CVAL2@0x108(16 位)、SM2CVAL2CYC@0x10A(16 位)、SM2CVAL3@0x10C(16 位)、SM2CVAL3CYC@0x10E(16 位)、SM2CVAL4@0x110(16 位)、SM2CVAL4CYC@0x112(16 位)、SM2CVAL5@0x114(16 位)、SM2CVAL5CYC@0x116(16 位)、SM3CNT@0x120(16 位)、SM3INIT@0x122(16 位)、SM3CTRL2@0x124(16 位)、SM3CTRL@0x126(16 位)、SM3VAL0@0x12A(16 位)、SM3FRACVAL1@0x12C(16 位)、SM3VAL1@0x12E(16 位)、SM3FRACVAL2@0x130(16 位)、SM3VAL2@0x132(16 位)、SM3FRACVAL3@0x134(16 位)、SM3VAL3@0x136(16 位)、SM3FRACVAL4@0x138(16 位)、SM3VAL4@0x13A(16 位)、SM3FRACVAL5@0x13C(16 位)、SM3VAL5@0x13E(16 位)、SM3FRCTRL@0x140(16 位)、SM3OCTRL@0x142(16 位)、SM3STS@0x144(16 位)、SM3INTEN@0x146(16 位)、SM3DMAEN@0x148(16 位)、SM3TCTRL@0x14A(16 位)、SM3DISMAP0@0x14C(16 位)、SM3DISMAP1@0x14E(16 位)、SM3DTCNT0@0x150(16 位)、SM3DTCNT1@0x152(16 位)、SM3CAPTCTRLA@0x154(16 位)、SM3CAPTCOMPA@0x156(16 位)、SM3CAPTCTRLB@0x158(16 位)、SM3CAPTCOMPB@0x15A(16 位)、SM3CAPTCTRLX@0x15C(16 位)、SM3CAPTCOMPX@0x15E(16 位)、SM3CVAL0@0x160(16 位)、SM3CVAL0CYC@0x162(16 位)、SM3CVAL1@0x164(16 位)、SM3CVAL1CYC@0x166(16 位)、SM3CVAL2@0x168(16 位)、SM3CVAL2CYC@0x16A(16 位)、SM3CVAL3@0x16C(16 位)、SM3CVAL3CYC@0x16E(16 位)、SM3CVAL4@0x170(16 位)、SM3CVAL4CYC@0x172(16 位)、SM3CVAL5@0x174(16 位)、SM3CVAL5CYC@0x176(16 位)、OUTEN@0x180(16 位)、MASK@0x182(16 位)、SWCOUT@0x184(16 位)、DTSRCSEL@0x186(16 位)、MCTRL@0x188(16 位)、MCTRL2@0x18A(16 位)、FCTRL@0x18C(16 位)、FSTS@0x18E(16 位)、FFILT@0x190(16 位)、FTST@0x192(16 位)、FCTRL2@0x194(16 位)
 */
#define ZL_PWMA ((zl_pwma_t *)0x40033000u)
typedef struct {
  volatile uint32_t MCR;
  volatile uint32_t RESERVED_4[63];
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
  volatile uint32_t RESERVED_0;
} zl_dac0_t;

/* DAC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DAT0L@0x0(8 位)、DAT0H@0x1(8 位)、DAT1L@0x2(8 位)、DAT1H@0x3(8 位)、DAT2L@0x4(8 位)、DAT2H@0x5(8 位)、DAT3L@0x6(8 位)、DAT3H@0x7(8 位)、DAT4L@0x8(8 位)、DAT4H@0x9(8 位)、DAT5L@0xA(8 位)、DAT5H@0xB(8 位)、DAT6L@0xC(8 位)、DAT6H@0xD(8 位)、DAT7L@0xE(8 位)、DAT7H@0xF(8 位)、DAT8L@0x10(8 位)、DAT8H@0x11(8 位)、DAT9L@0x12(8 位)、DAT9H@0x13(8 位)、DAT10L@0x14(8 位)、DAT10H@0x15(8 位)、DAT11L@0x16(8 位)、DAT11H@0x17(8 位)、DAT12L@0x18(8 位)、DAT12H@0x19(8 位)、DAT13L@0x1A(8 位)、DAT13H@0x1B(8 位)、DAT14L@0x1C(8 位)、DAT14H@0x1D(8 位)、DAT15L@0x1E(8 位)、DAT15H@0x1F(8 位)、SR@0x20(8 位)、C0@0x21(8 位)、C1@0x22(8 位)、C2@0x23(8 位)
 */
#define ZL_DAC0 ((zl_dac0_t *)0x4003F000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t PSR;
  volatile uint32_t CMR;
  volatile uint32_t CNR;
} zl_lptmr0_t;

#define ZL_LPTMR0 ((zl_lptmr0_t *)0x40040000u)
typedef struct {
  volatile uint32_t SOPT1;
  volatile uint32_t RESERVED_4[1024];
  volatile uint32_t SOPT2;
  volatile uint32_t RESERVED_1008;
  volatile uint32_t SOPT4;
  volatile uint32_t SOPT5;
  volatile uint32_t RESERVED_1014;
  volatile uint32_t SOPT7;
  volatile uint32_t SOPT8;
  volatile uint32_t SOPT9;
  volatile uint32_t SDID;
  volatile uint32_t RESERVED_1028[3];
  volatile uint32_t SCGC4;
  volatile uint32_t SCGC5;
  volatile uint32_t SCGC6;
  volatile uint32_t SCGC7;
  volatile uint32_t CLKDIV1;
  volatile uint32_t RESERVED_1048;
  volatile uint32_t FCFG1;
  volatile uint32_t FCFG2;
  volatile uint32_t UIDH;
  volatile uint32_t UIDMH;
  volatile uint32_t UIDML;
  volatile uint32_t UIDL;
  volatile uint32_t RESERVED_1064;
  volatile uint32_t CLKDIV4;
  volatile uint32_t MISCTRL0;
  volatile uint32_t MISCTRL1;
  volatile uint32_t RESERVED_1074[35];
  volatile uint32_t WDOGC;
  volatile uint32_t PWRC;
  volatile uint32_t ADCOPT;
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
} zl_enc0_t;

/* ENC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(16 位)、FILT@0x2(16 位)、WTR@0x4(16 位)、POSD@0x6(16 位)、POSDH@0x8(16 位)、REV@0xA(16 位)、REVH@0xC(16 位)、UPOS@0xE(16 位)、LPOS@0x10(16 位)、UPOSH@0x12(16 位)、LPOSH@0x14(16 位)、UINIT@0x16(16 位)、LINIT@0x18(16 位)、IMR@0x1A(16 位)、TST@0x1C(16 位)、CTRL2@0x1E(16 位)、UMOD@0x20(16 位)、LMOD@0x22(16 位)、UCOMP@0x24(16 位)、LCOMP@0x26(16 位)
 */
#define ZL_ENC0 ((zl_enc0_t *)0x40055000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_xbara_t;

/* XBARA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SEL0@0x0(16 位)、SEL1@0x2(16 位)、SEL2@0x4(16 位)、SEL3@0x6(16 位)、SEL4@0x8(16 位)、SEL5@0xA(16 位)、SEL6@0xC(16 位)、SEL7@0xE(16 位)、SEL8@0x10(16 位)、SEL9@0x12(16 位)、SEL10@0x14(16 位)、SEL11@0x16(16 位)、SEL12@0x18(16 位)、SEL13@0x1A(16 位)、SEL14@0x1C(16 位)、SEL15@0x1E(16 位)、SEL16@0x20(16 位)、SEL17@0x22(16 位)、SEL18@0x24(16 位)、SEL19@0x26(16 位)、SEL20@0x28(16 位)、SEL21@0x2A(16 位)、SEL22@0x2C(16 位)、SEL23@0x2E(16 位)、SEL24@0x30(16 位)、SEL25@0x32(16 位)、SEL26@0x34(16 位)、SEL27@0x36(16 位)、SEL28@0x38(16 位)、SEL29@0x3A(16 位)、CTRL0@0x3C(16 位)、CTRL1@0x3E(16 位)
 */
#define ZL_XBARA ((zl_xbara_t *)0x40059000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_xbarb_t;

/* XBARB：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SEL0@0x0(16 位)、SEL1@0x2(16 位)、SEL2@0x4(16 位)、SEL3@0x6(16 位)、SEL4@0x8(16 位)、SEL5@0xA(16 位)、SEL6@0xC(16 位)、SEL7@0xE(16 位)
 */
#define ZL_XBARB ((zl_xbarb_t *)0x4005A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_aoi_t;

/* AOI：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BFCRT010@0x0(16 位)、BFCRT230@0x2(16 位)、BFCRT011@0x4(16 位)、BFCRT231@0x6(16 位)、BFCRT012@0x8(16 位)、BFCRT232@0xA(16 位)、BFCRT013@0xC(16 位)、BFCRT233@0xE(16 位)
 */
#define ZL_AOI ((zl_aoi_t *)0x4005B000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_adc_t;

/* ADC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL1@0x0(16 位)、CTRL2@0x2(16 位)、ZXCTRL1@0x4(16 位)、ZXCTRL2@0x6(16 位)、CLIST1@0x8(16 位)、CLIST2@0xA(16 位)、CLIST3@0xC(16 位)、CLIST4@0xE(16 位)、SDIS@0x10(16 位)、STAT@0x12(16 位)、RDY@0x14(16 位)、LOLIMSTAT@0x16(16 位)、HILIMSTAT@0x18(16 位)、ZXSTAT@0x1A(16 位)、RSLT0@0x1C(16 位)、RSLT1@0x1E(16 位)、RSLT2@0x20(16 位)、RSLT3@0x22(16 位)、RSLT4@0x24(16 位)、RSLT5@0x26(16 位)、RSLT6@0x28(16 位)、RSLT7@0x2A(16 位)、RSLT8@0x2C(16 位)、RSLT9@0x2E(16 位)、RSLT10@0x30(16 位)、RSLT11@0x32(16 位)、RSLT12@0x34(16 位)、RSLT13@0x36(16 位)、RSLT14@0x38(16 位)、RSLT15@0x3A(16 位)、LOLIM0@0x3C(16 位)、LOLIM1@0x3E(16 位)、LOLIM2@0x40(16 位)、LOLIM3@0x42(16 位)、LOLIM4@0x44(16 位)、LOLIM5@0x46(16 位)、LOLIM6@0x48(16 位)、LOLIM7@0x4A(16 位)、LOLIM8@0x4C(16 位)、LOLIM9@0x4E(16 位)、LOLIM10@0x50(16 位)、LOLIM11@0x52(16 位)、LOLIM12@0x54(16 位)、LOLIM13@0x56(16 位)、LOLIM14@0x58(16 位)、LOLIM15@0x5A(16 位)、HILIM0@0x5C(16 位)、HILIM1@0x5E(16 位)、HILIM2@0x60(16 位)、HILIM3@0x62(16 位)、HILIM4@0x64(16 位)、HILIM5@0x66(16 位)、HILIM6@0x68(16 位)、HILIM7@0x6A(16 位)、HILIM8@0x6C(16 位)、HILIM9@0x6E(16 位)、HILIM10@0x70(16 位)、HILIM11@0x72(16 位)、HILIM12@0x74(16 位)、HILIM13@0x76(16 位)、HILIM14@0x78(16 位)、HILIM15@0x7A(16 位)、OFFST0@0x7C(16 位)、OFFST1@0x7E(16 位)、OFFST2@0x80(16 位)、OFFST3@0x82(16 位)、OFFST4@0x84(16 位)、OFFST5@0x86(16 位)、OFFST6@0x88(16 位)、OFFST7@0x8A(16 位)、OFFST8@0x8C(16 位)、OFFST9@0x8E(16 位)、OFFST10@0x90(16 位)、OFFST11@0x92(16 位)、OFFST12@0x94(16 位)、OFFST13@0x96(16 位)、OFFST14@0x98(16 位)、OFFST15@0x9A(16 位)、PWR@0x9C(16 位)、CAL@0x9E(16 位)、GC1@0xA0(16 位)、GC2@0xA2(16 位)、SCTRL@0xA4(16 位)、PWR2@0xA6(16 位)、CTRL3@0xA8(16 位)、SCHLTEN@0xAA(16 位)
 */
#define ZL_ADC ((zl_adc_t *)0x4005C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ewm_t;

/* EWM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTRL@0x0(8 位)、SERV@0x1(8 位)、CMPL@0x2(8 位)、CMPH@0x3(8 位)
 */
#define ZL_EWM ((zl_ewm_t *)0x40061000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_mcg_t;

/* MCG：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   C1@0x0(8 位)、C2@0x1(8 位)、C3@0x2(8 位)、C4@0x3(8 位)、C5@0x4(8 位)、C6@0x5(8 位)、S@0x6(8 位)、SC@0x8(8 位)、ATCVH@0xA(8 位)、ATCVL@0xB(8 位)、C8@0xD(8 位)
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
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_uart0_t;

/* UART0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BDH@0x0(8 位)、BDL@0x1(8 位)、C1@0x2(8 位)、C2@0x3(8 位)、S1@0x4(8 位)、S2@0x5(8 位)、C3@0x6(8 位)、D@0x7(8 位)、MA1@0x8(8 位)、MA2@0x9(8 位)、C4@0xA(8 位)、C5@0xB(8 位)、ED@0xC(8 位)、MODEM@0xD(8 位)、PFIFO@0x10(8 位)、CFIFO@0x11(8 位)、SFIFO@0x12(8 位)、TWFIFO@0x13(8 位)、TCFIFO@0x14(8 位)、RWFIFO@0x15(8 位)、RCFIFO@0x16(8 位)
 */
#define ZL_UART0 ((zl_uart0_t *)0x4006A000u)
#define ZL_UART1 ((zl_uart0_t *)0x4006B000u)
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
} zl_llwu_t;

/* LLWU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PE1@0x0(8 位)、PE2@0x1(8 位)、PE3@0x2(8 位)、PE4@0x3(8 位)、PE5@0x4(8 位)、PE6@0x5(8 位)、PE7@0x6(8 位)、PE8@0x7(8 位)、ME@0x8(8 位)、PF1@0x9(8 位)、PF2@0xA(8 位)、PF3@0xB(8 位)、PF4@0xC(8 位)、MF5@0xD(8 位)、FILT1@0xE(8 位)、FILT2@0xF(8 位)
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
   SRS0@0x0(8 位)、SRS1@0x1(8 位)、RPFC@0x4(8 位)、RPFW@0x5(8 位)、SSRS0@0x8(8 位)、SSRS1@0x9(8 位)
 */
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
  volatile uint32_t CR;
  volatile uint32_t ISCR;
  volatile uint32_t RESERVED_14[11];
  volatile uint32_t CPO;
} zl_mcm_t;

/* MCM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PLASC@0x8(16 位)、PLAMC@0xA(16 位)
 */
#define ZL_MCM ((zl_mcm_t *)0xE0080000u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
