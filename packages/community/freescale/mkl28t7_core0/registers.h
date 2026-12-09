/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：MKL28T7_CORE0（CPU CM0PLUS，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfa_flashconfig_t;

/* FTFA_FlashConfig：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   BACKKEY3@0x0(8 位)、BACKKEY2@0x1(8 位)、BACKKEY1@0x2(8 位)、BACKKEY0@0x3(8 位)、BACKKEY7@0x4(8 位)、BACKKEY6@0x5(8 位)、BACKKEY5@0x6(8 位)、BACKKEY4@0x7(8 位)、FPROT3@0x8(8 位)、FPROT2@0x9(8 位)、FPROT1@0xA(8 位)、FPROT0@0xB(8 位)、FSEC@0xC(8 位)、FOPT@0xD(8 位)
 */
#define ZL_FTFA_FlashConfig ((zl_ftfa_flashconfig_t *)0x00000400u)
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
  volatile uint32_t CP1TYPE;
  volatile uint32_t CP1NUM;
  volatile uint32_t CP1MASTER;
  volatile uint32_t CP1COUNT;
  volatile uint32_t CP1CFG0;
  volatile uint32_t CP1CFG1;
  volatile uint32_t CP1CFG2;
  volatile uint32_t CP1CFG3;
  volatile uint32_t RESERVED_60[232];
  volatile uint32_t OCMDR0;
  volatile uint32_t OCMDR1;
  volatile uint32_t OCMDR2;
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
} zl_dma0_t;

/* DMA0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CEEI@0x18(8 位)、SEEI@0x19(8 位)、CERQ@0x1A(8 位)、SERQ@0x1B(8 位)、CDNE@0x1C(8 位)、SSRT@0x1D(8 位)、CERR@0x1E(8 位)、CINT@0x1F(8 位)、DCHPRI3@0x100(8 位)、DCHPRI2@0x101(8 位)、DCHPRI1@0x102(8 位)、DCHPRI0@0x103(8 位)、DCHPRI7@0x104(8 位)、DCHPRI6@0x105(8 位)、DCHPRI5@0x106(8 位)、DCHPRI4@0x107(8 位)、TCD0_SOFF@0x1004(16 位)、TCD0_ATTR@0x1006(16 位)、TCD0_DOFF@0x1014(16 位)、TCD0_CITER_ELINKNO@0x1016(16 位)、TCD0_CITER_ELINKYES@0x1016(16 位)、TCD0_CSR@0x101C(16 位)、TCD0_BITER_ELINKNO@0x101E(16 位)、TCD0_BITER_ELINKYES@0x101E(16 位)、TCD1_SOFF@0x1024(16 位)、TCD1_ATTR@0x1026(16 位)、TCD1_DOFF@0x1034(16 位)、TCD1_CITER_ELINKNO@0x1036(16 位)、TCD1_CITER_ELINKYES@0x1036(16 位)、TCD1_CSR@0x103C(16 位)、TCD1_BITER_ELINKNO@0x103E(16 位)、TCD1_BITER_ELINKYES@0x103E(16 位)、TCD2_SOFF@0x1044(16 位)、TCD2_ATTR@0x1046(16 位)、TCD2_DOFF@0x1054(16 位)、TCD2_CITER_ELINKNO@0x1056(16 位)、TCD2_CITER_ELINKYES@0x1056(16 位)、TCD2_CSR@0x105C(16 位)、TCD2_BITER_ELINKNO@0x105E(16 位)、TCD2_BITER_ELINKYES@0x105E(16 位)、TCD3_SOFF@0x1064(16 位)、TCD3_ATTR@0x1066(16 位)、TCD3_DOFF@0x1074(16 位)、TCD3_CITER_ELINKNO@0x1076(16 位)、TCD3_CITER_ELINKYES@0x1076(16 位)、TCD3_CSR@0x107C(16 位)、TCD3_BITER_ELINKNO@0x107E(16 位)、TCD3_BITER_ELINKYES@0x107E(16 位)、TCD4_SOFF@0x1084(16 位)、TCD4_ATTR@0x1086(16 位)、TCD4_DOFF@0x1094(16 位)、TCD4_CITER_ELINKNO@0x1096(16 位)、TCD4_CITER_ELINKYES@0x1096(16 位)、TCD4_CSR@0x109C(16 位)、TCD4_BITER_ELINKNO@0x109E(16 位)、TCD4_BITER_ELINKYES@0x109E(16 位)、TCD5_SOFF@0x10A4(16 位)、TCD5_ATTR@0x10A6(16 位)、TCD5_DOFF@0x10B4(16 位)、TCD5_CITER_ELINKNO@0x10B6(16 位)、TCD5_CITER_ELINKYES@0x10B6(16 位)、TCD5_CSR@0x10BC(16 位)、TCD5_BITER_ELINKNO@0x10BE(16 位)、TCD5_BITER_ELINKYES@0x10BE(16 位)、TCD6_SOFF@0x10C4(16 位)、TCD6_ATTR@0x10C6(16 位)、TCD6_DOFF@0x10D4(16 位)、TCD6_CITER_ELINKNO@0x10D6(16 位)、TCD6_CITER_ELINKYES@0x10D6(16 位)、TCD6_CSR@0x10DC(16 位)、TCD6_BITER_ELINKNO@0x10DE(16 位)、TCD6_BITER_ELINKYES@0x10DE(16 位)、TCD7_SOFF@0x10E4(16 位)、TCD7_ATTR@0x10E6(16 位)、TCD7_DOFF@0x10F4(16 位)、TCD7_CITER_ELINKNO@0x10F6(16 位)、TCD7_CITER_ELINKYES@0x10F6(16 位)、TCD7_CSR@0x10FC(16 位)、TCD7_BITER_ELINKNO@0x10FE(16 位)、TCD7_BITER_ELINKYES@0x10FE(16 位)
 */
#define ZL_DMA0 ((zl_dma0_t *)0x40008000u)
#define ZL_DMA1 ((zl_dma0_t *)0x40088000u)
typedef struct {
  volatile uint32_t PDOR;
  volatile uint32_t PSOR;
  volatile uint32_t PCOR;
  volatile uint32_t PTOR;
  volatile uint32_t PDIR;
  volatile uint32_t PDDR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x4000F000u)
#define ZL_GPIOB ((zl_gpioa_t *)0x4000F040u)
#define ZL_GPIOC ((zl_gpioa_t *)0x4000F080u)
#define ZL_GPIOD ((zl_gpioa_t *)0x4000F0C0u)
#define ZL_GPIOE ((zl_gpioa_t *)0x4000F100u)
#define ZL_GPIOM ((zl_gpioa_t *)0x4008F000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t RESERVED_4[59];
  volatile uint32_t HWCFG0;
  volatile uint32_t HWCFG1;
  volatile uint32_t HWCFG2;
  volatile uint32_t HWCFG3;
  volatile uint32_t RESERVED_100[64];
  volatile uint32_t DERRLOC0;
  volatile uint32_t DERRLOC1;
  volatile uint32_t DERRLOC2;
  volatile uint32_t RESERVED_20C[125];
  volatile uint32_t DERR_W0_0;
  volatile uint32_t DERR_W1_0;
  volatile uint32_t DERR_W2_0;
  volatile uint32_t DERR_W3_0;
  volatile uint32_t DERR_W0_1;
  volatile uint32_t DERR_W1_1;
  volatile uint32_t DERR_W2_1;
  volatile uint32_t DERR_W3_1;
  volatile uint32_t DERR_W0_2;
  volatile uint32_t DERR_W1_2;
  volatile uint32_t DERR_W2_2;
  volatile uint32_t DERR_W3_2;
  volatile uint32_t DERR_W0_3;
  volatile uint32_t DERR_W1_3;
  volatile uint32_t DERR_W2_3;
  volatile uint32_t DERR_W3_3;
  volatile uint32_t DERR_W0_4;
  volatile uint32_t DERR_W1_4;
  volatile uint32_t DERR_W2_4;
  volatile uint32_t DERR_W3_4;
  volatile uint32_t DERR_W0_5;
  volatile uint32_t DERR_W1_5;
  volatile uint32_t DERR_W2_5;
  volatile uint32_t DERR_W3_5;
  volatile uint32_t DERR_W0_6;
  volatile uint32_t DERR_W1_6;
  volatile uint32_t DERR_W2_6;
  volatile uint32_t DERR_W3_6;
  volatile uint32_t DERR_W0_7;
  volatile uint32_t DERR_W1_7;
  volatile uint32_t DERR_W2_7;
  volatile uint32_t DERR_W3_7;
  volatile uint32_t DERR_W0_8;
  volatile uint32_t DERR_W1_8;
  volatile uint32_t DERR_W2_8;
  volatile uint32_t DERR_W3_8;
  volatile uint32_t DERR_W0_9;
  volatile uint32_t DERR_W1_9;
  volatile uint32_t DERR_W2_9;
  volatile uint32_t DERR_W3_9;
  volatile uint32_t DERR_W0_10;
  volatile uint32_t DERR_W1_10;
  volatile uint32_t DERR_W2_10;
  volatile uint32_t DERR_W3_10;
  volatile uint32_t DERR_W0_11;
  volatile uint32_t DERR_W1_11;
  volatile uint32_t DERR_W2_11;
  volatile uint32_t DERR_W3_11;
  volatile uint32_t DERR_W0_12;
  volatile uint32_t DERR_W1_12;
  volatile uint32_t DERR_W2_12;
  volatile uint32_t DERR_W3_12;
  volatile uint32_t DERR_W0_13;
  volatile uint32_t DERR_W1_13;
  volatile uint32_t DERR_W2_13;
  volatile uint32_t DERR_W3_13;
  volatile uint32_t DERR_W0_14;
  volatile uint32_t DERR_W1_14;
  volatile uint32_t DERR_W2_14;
  volatile uint32_t DERR_W3_14;
  volatile uint32_t DERR_W0_15;
  volatile uint32_t DERR_W1_15;
  volatile uint32_t DERR_W2_15;
  volatile uint32_t DERR_W3_15;
  volatile uint32_t DERR_W0_16;
  volatile uint32_t DERR_W1_16;
  volatile uint32_t DERR_W2_16;
  volatile uint32_t DERR_W3_16;
  volatile uint32_t DERR_W0_17;
  volatile uint32_t DERR_W1_17;
  volatile uint32_t DERR_W2_17;
  volatile uint32_t DERR_W3_17;
  volatile uint32_t DERR_W0_18;
  volatile uint32_t DERR_W1_18;
  volatile uint32_t DERR_W2_18;
  volatile uint32_t DERR_W3_18;
  volatile uint32_t RESERVED_530[116];
  volatile uint32_t PID0;
  volatile uint32_t PID1;
  volatile uint32_t PID2;
  volatile uint32_t PID3;
  volatile uint32_t PID4;
  volatile uint32_t PID5;
  volatile uint32_t PID6;
  volatile uint32_t PID7;
  volatile uint32_t PID8;
  volatile uint32_t PID9;
  volatile uint32_t PID10;
  volatile uint32_t PID11;
  volatile uint32_t PID12;
  volatile uint32_t PID13;
  volatile uint32_t PID14;
  volatile uint32_t PID15;
  volatile uint32_t PID16;
  volatile uint32_t PID17;
  volatile uint32_t PID18;
  volatile uint32_t PID19;
  volatile uint32_t PID20;
  volatile uint32_t PID21;
  volatile uint32_t PID22;
  volatile uint32_t PID23;
  volatile uint32_t PID24;
  volatile uint32_t PID25;
  volatile uint32_t PID26;
  volatile uint32_t PID27;
  volatile uint32_t PID28;
  volatile uint32_t PID29;
  volatile uint32_t PID30;
  volatile uint32_t PID31;
  volatile uint32_t PID32;
  volatile uint32_t PID33;
  volatile uint32_t PID34;
  volatile uint32_t PID35;
  volatile uint32_t PID36;
  volatile uint32_t RESERVED_794[27];
  volatile uint32_t MDA_W0_0;
  volatile uint32_t MDA_W1_0;
  volatile uint32_t RESERVED_808[6];
  volatile uint32_t MDA_W0_1;
  volatile uint32_t MDA_W1_1;
  volatile uint32_t RESERVED_828[6];
  volatile uint32_t MDA_W0_2;
  volatile uint32_t MDA_W1_2;
  volatile uint32_t RESERVED_848[6];
  volatile uint32_t MDA_W0_3;
  volatile uint32_t MDA_W1_3;
  volatile uint32_t RESERVED_868[6];
  volatile uint32_t MDA_W0_4;
  volatile uint32_t MDA_W1_4;
  volatile uint32_t RESERVED_888[6];
  volatile uint32_t MDA_W0_5;
  volatile uint32_t MDA_W1_5;
  volatile uint32_t RESERVED_8A8[6];
  volatile uint32_t MDA_W0_6;
  volatile uint32_t MDA_W1_6;
  volatile uint32_t RESERVED_8C8[6];
  volatile uint32_t MDA_W0_7;
  volatile uint32_t MDA_W1_7;
  volatile uint32_t RESERVED_8E8[6];
  volatile uint32_t MDA_W0_8;
  volatile uint32_t MDA_W1_8;
  volatile uint32_t RESERVED_908[6];
  volatile uint32_t MDA_W0_9;
  volatile uint32_t MDA_W1_9;
  volatile uint32_t RESERVED_928[6];
  volatile uint32_t MDA_W0_10;
  volatile uint32_t MDA_W1_10;
  volatile uint32_t RESERVED_948[6];
  volatile uint32_t MDA_W0_11;
  volatile uint32_t MDA_W1_11;
  volatile uint32_t RESERVED_968[6];
  volatile uint32_t MDA_W0_12;
  volatile uint32_t MDA_W1_12;
  volatile uint32_t RESERVED_988[6];
  volatile uint32_t MDA_W0_13;
  volatile uint32_t MDA_W1_13;
  volatile uint32_t RESERVED_9A8[6];
  volatile uint32_t MDA_W0_14;
  volatile uint32_t MDA_W1_14;
  volatile uint32_t RESERVED_9C8[6];
  volatile uint32_t MDA_W0_15;
  volatile uint32_t MDA_W1_15;
  volatile uint32_t RESERVED_9E8[6];
  volatile uint32_t MDA_W0_16;
  volatile uint32_t MDA_W1_16;
  volatile uint32_t RESERVED_A08[6];
  volatile uint32_t MDA_W0_17;
  volatile uint32_t MDA_W1_17;
  volatile uint32_t RESERVED_A28[6];
  volatile uint32_t MDA_W0_18;
  volatile uint32_t MDA_W1_18;
  volatile uint32_t RESERVED_A48[6];
  volatile uint32_t MDA_W0_19;
  volatile uint32_t MDA_W1_19;
  volatile uint32_t RESERVED_A68[6];
  volatile uint32_t MDA_W0_20;
  volatile uint32_t MDA_W1_20;
  volatile uint32_t RESERVED_A88[6];
  volatile uint32_t MDA_W0_21;
  volatile uint32_t MDA_W1_21;
  volatile uint32_t RESERVED_AA8[6];
  volatile uint32_t MDA_W0_22;
  volatile uint32_t MDA_W1_22;
  volatile uint32_t RESERVED_AC8[6];
  volatile uint32_t MDA_W0_23;
  volatile uint32_t MDA_W1_23;
  volatile uint32_t RESERVED_AE8[6];
  volatile uint32_t MDA_W0_24;
  volatile uint32_t MDA_W1_24;
  volatile uint32_t RESERVED_B08[6];
  volatile uint32_t MDA_W0_25;
  volatile uint32_t MDA_W1_25;
  volatile uint32_t RESERVED_B28[6];
  volatile uint32_t MDA_W0_26;
  volatile uint32_t MDA_W1_26;
  volatile uint32_t RESERVED_B48[6];
  volatile uint32_t MDA_W0_27;
  volatile uint32_t MDA_W1_27;
  volatile uint32_t RESERVED_B68[6];
  volatile uint32_t MDA_W0_28;
  volatile uint32_t MDA_W1_28;
  volatile uint32_t RESERVED_B88[6];
  volatile uint32_t MDA_W0_29;
  volatile uint32_t MDA_W1_29;
  volatile uint32_t RESERVED_BA8[6];
  volatile uint32_t MDA_W0_30;
  volatile uint32_t MDA_W1_30;
  volatile uint32_t RESERVED_BC8[6];
  volatile uint32_t MDA_W0_31;
  volatile uint32_t MDA_W1_31;
  volatile uint32_t RESERVED_BE8[6];
  volatile uint32_t MDA_W0_32;
  volatile uint32_t MDA_W1_32;
  volatile uint32_t RESERVED_C08[6];
  volatile uint32_t MDA_W0_33;
  volatile uint32_t MDA_W1_33;
  volatile uint32_t RESERVED_C28[6];
  volatile uint32_t MDA_W0_34;
  volatile uint32_t MDA_W1_34;
  volatile uint32_t RESERVED_C48[6];
  volatile uint32_t MDA_W0_35;
  volatile uint32_t MDA_W1_35;
  volatile uint32_t RESERVED_C68[6];
  volatile uint32_t MDA_W0_36;
  volatile uint32_t MDA_W1_36;
  volatile uint32_t RESERVED_C88[6];
  volatile uint32_t MDA_W0_37;
  volatile uint32_t MDA_W1_37;
  volatile uint32_t RESERVED_CA8[214];
  volatile uint32_t PDAC_W0_0;
  volatile uint32_t PDAC_W1_0;
  volatile uint32_t PDAC_W0_1;
  volatile uint32_t PDAC_W1_1;
  volatile uint32_t PDAC_W0_2;
  volatile uint32_t PDAC_W1_2;
  volatile uint32_t PDAC_W0_3;
  volatile uint32_t PDAC_W1_3;
  volatile uint32_t PDAC_W0_4;
  volatile uint32_t PDAC_W1_4;
  volatile uint32_t PDAC_W0_5;
  volatile uint32_t PDAC_W1_5;
  volatile uint32_t PDAC_W0_6;
  volatile uint32_t PDAC_W1_6;
  volatile uint32_t PDAC_W0_7;
  volatile uint32_t PDAC_W1_7;
  volatile uint32_t PDAC_W0_8;
  volatile uint32_t PDAC_W1_8;
  volatile uint32_t PDAC_W0_9;
  volatile uint32_t PDAC_W1_9;
  volatile uint32_t PDAC_W0_10;
  volatile uint32_t PDAC_W1_10;
  volatile uint32_t PDAC_W0_11;
  volatile uint32_t PDAC_W1_11;
  volatile uint32_t PDAC_W0_12;
  volatile uint32_t PDAC_W1_12;
  volatile uint32_t PDAC_W0_13;
  volatile uint32_t PDAC_W1_13;
  volatile uint32_t PDAC_W0_14;
  volatile uint32_t PDAC_W1_14;
  volatile uint32_t PDAC_W0_15;
  volatile uint32_t PDAC_W1_15;
  volatile uint32_t PDAC_W0_16;
  volatile uint32_t PDAC_W1_16;
  volatile uint32_t PDAC_W0_17;
  volatile uint32_t PDAC_W1_17;
  volatile uint32_t PDAC_W0_18;
  volatile uint32_t PDAC_W1_18;
  volatile uint32_t PDAC_W0_19;
  volatile uint32_t PDAC_W1_19;
  volatile uint32_t PDAC_W0_20;
  volatile uint32_t PDAC_W1_20;
  volatile uint32_t PDAC_W0_21;
  volatile uint32_t PDAC_W1_21;
  volatile uint32_t PDAC_W0_22;
  volatile uint32_t PDAC_W1_22;
  volatile uint32_t PDAC_W0_23;
  volatile uint32_t PDAC_W1_23;
  volatile uint32_t PDAC_W0_24;
  volatile uint32_t PDAC_W1_24;
  volatile uint32_t PDAC_W0_25;
  volatile uint32_t PDAC_W1_25;
  volatile uint32_t PDAC_W0_26;
  volatile uint32_t PDAC_W1_26;
  volatile uint32_t PDAC_W0_27;
  volatile uint32_t PDAC_W1_27;
  volatile uint32_t PDAC_W0_28;
  volatile uint32_t PDAC_W1_28;
  volatile uint32_t PDAC_W0_29;
  volatile uint32_t PDAC_W1_29;
  volatile uint32_t PDAC_W0_30;
  volatile uint32_t PDAC_W1_30;
  volatile uint32_t PDAC_W0_31;
  volatile uint32_t PDAC_W1_31;
  volatile uint32_t PDAC_W0_32;
  volatile uint32_t PDAC_W1_32;
  volatile uint32_t PDAC_W0_33;
  volatile uint32_t PDAC_W1_33;
  volatile uint32_t PDAC_W0_34;
  volatile uint32_t PDAC_W1_34;
  volatile uint32_t PDAC_W0_35;
  volatile uint32_t PDAC_W1_35;
  volatile uint32_t PDAC_W0_36;
  volatile uint32_t PDAC_W1_36;
  volatile uint32_t PDAC_W0_37;
  volatile uint32_t PDAC_W1_37;
  volatile uint32_t PDAC_W0_38;
  volatile uint32_t PDAC_W1_38;
  volatile uint32_t PDAC_W0_39;
  volatile uint32_t PDAC_W1_39;
  volatile uint32_t PDAC_W0_40;
  volatile uint32_t PDAC_W1_40;
  volatile uint32_t PDAC_W0_41;
  volatile uint32_t PDAC_W1_41;
  volatile uint32_t PDAC_W0_42;
  volatile uint32_t PDAC_W1_42;
  volatile uint32_t PDAC_W0_43;
  volatile uint32_t PDAC_W1_43;
  volatile uint32_t PDAC_W0_44;
  volatile uint32_t PDAC_W1_44;
  volatile uint32_t PDAC_W0_45;
  volatile uint32_t PDAC_W1_45;
  volatile uint32_t PDAC_W0_46;
  volatile uint32_t PDAC_W1_46;
  volatile uint32_t PDAC_W0_47;
  volatile uint32_t PDAC_W1_47;
  volatile uint32_t PDAC_W0_48;
  volatile uint32_t PDAC_W1_48;
  volatile uint32_t PDAC_W0_49;
  volatile uint32_t PDAC_W1_49;
  volatile uint32_t PDAC_W0_50;
  volatile uint32_t PDAC_W1_50;
  volatile uint32_t PDAC_W0_51;
  volatile uint32_t PDAC_W1_51;
  volatile uint32_t PDAC_W0_52;
  volatile uint32_t PDAC_W1_52;
  volatile uint32_t PDAC_W0_53;
  volatile uint32_t PDAC_W1_53;
  volatile uint32_t PDAC_W0_54;
  volatile uint32_t PDAC_W1_54;
  volatile uint32_t PDAC_W0_55;
  volatile uint32_t PDAC_W1_55;
  volatile uint32_t PDAC_W0_56;
  volatile uint32_t PDAC_W1_56;
  volatile uint32_t PDAC_W0_57;
  volatile uint32_t PDAC_W1_57;
  volatile uint32_t PDAC_W0_58;
  volatile uint32_t PDAC_W1_58;
  volatile uint32_t PDAC_W0_59;
  volatile uint32_t PDAC_W1_59;
  volatile uint32_t PDAC_W0_60;
  volatile uint32_t PDAC_W1_60;
  volatile uint32_t PDAC_W0_61;
  volatile uint32_t PDAC_W1_61;
  volatile uint32_t PDAC_W0_62;
  volatile uint32_t PDAC_W1_62;
  volatile uint32_t PDAC_W0_63;
  volatile uint32_t PDAC_W1_63;
  volatile uint32_t PDAC_W0_64;
  volatile uint32_t PDAC_W1_64;
  volatile uint32_t PDAC_W0_65;
  volatile uint32_t PDAC_W1_65;
  volatile uint32_t PDAC_W0_66;
  volatile uint32_t PDAC_W1_66;
  volatile uint32_t PDAC_W0_67;
  volatile uint32_t PDAC_W1_67;
  volatile uint32_t PDAC_W0_68;
  volatile uint32_t PDAC_W1_68;
  volatile uint32_t PDAC_W0_69;
  volatile uint32_t PDAC_W1_69;
  volatile uint32_t PDAC_W0_70;
  volatile uint32_t PDAC_W1_70;
  volatile uint32_t PDAC_W0_71;
  volatile uint32_t PDAC_W1_71;
  volatile uint32_t PDAC_W0_72;
  volatile uint32_t PDAC_W1_72;
  volatile uint32_t PDAC_W0_73;
  volatile uint32_t PDAC_W1_73;
  volatile uint32_t PDAC_W0_74;
  volatile uint32_t PDAC_W1_74;
  volatile uint32_t PDAC_W0_75;
  volatile uint32_t PDAC_W1_75;
  volatile uint32_t PDAC_W0_76;
  volatile uint32_t PDAC_W1_76;
  volatile uint32_t PDAC_W0_77;
  volatile uint32_t PDAC_W1_77;
  volatile uint32_t PDAC_W0_78;
  volatile uint32_t PDAC_W1_78;
  volatile uint32_t PDAC_W0_79;
  volatile uint32_t PDAC_W1_79;
  volatile uint32_t PDAC_W0_80;
  volatile uint32_t PDAC_W1_80;
  volatile uint32_t PDAC_W0_81;
  volatile uint32_t PDAC_W1_81;
  volatile uint32_t PDAC_W0_82;
  volatile uint32_t PDAC_W1_82;
  volatile uint32_t PDAC_W0_83;
  volatile uint32_t PDAC_W1_83;
  volatile uint32_t PDAC_W0_84;
  volatile uint32_t PDAC_W1_84;
  volatile uint32_t PDAC_W0_85;
  volatile uint32_t PDAC_W1_85;
  volatile uint32_t PDAC_W0_86;
  volatile uint32_t PDAC_W1_86;
  volatile uint32_t PDAC_W0_87;
  volatile uint32_t PDAC_W1_87;
  volatile uint32_t PDAC_W0_88;
  volatile uint32_t PDAC_W1_88;
  volatile uint32_t PDAC_W0_89;
  volatile uint32_t PDAC_W1_89;
  volatile uint32_t PDAC_W0_90;
  volatile uint32_t PDAC_W1_90;
  volatile uint32_t PDAC_W0_91;
  volatile uint32_t PDAC_W1_91;
  volatile uint32_t PDAC_W0_92;
  volatile uint32_t PDAC_W1_92;
  volatile uint32_t PDAC_W0_93;
  volatile uint32_t PDAC_W1_93;
  volatile uint32_t PDAC_W0_94;
  volatile uint32_t PDAC_W1_94;
  volatile uint32_t PDAC_W0_95;
  volatile uint32_t PDAC_W1_95;
  volatile uint32_t PDAC_W0_96;
  volatile uint32_t PDAC_W1_96;
  volatile uint32_t PDAC_W0_97;
  volatile uint32_t PDAC_W1_97;
  volatile uint32_t PDAC_W0_98;
  volatile uint32_t PDAC_W1_98;
  volatile uint32_t PDAC_W0_99;
  volatile uint32_t PDAC_W1_99;
  volatile uint32_t PDAC_W0_100;
  volatile uint32_t PDAC_W1_100;
  volatile uint32_t PDAC_W0_101;
  volatile uint32_t PDAC_W1_101;
  volatile uint32_t PDAC_W0_102;
  volatile uint32_t PDAC_W1_102;
  volatile uint32_t PDAC_W0_103;
  volatile uint32_t PDAC_W1_103;
  volatile uint32_t PDAC_W0_104;
  volatile uint32_t PDAC_W1_104;
  volatile uint32_t PDAC_W0_105;
  volatile uint32_t PDAC_W1_105;
  volatile uint32_t PDAC_W0_106;
  volatile uint32_t PDAC_W1_106;
  volatile uint32_t PDAC_W0_107;
  volatile uint32_t PDAC_W1_107;
  volatile uint32_t PDAC_W0_108;
  volatile uint32_t PDAC_W1_108;
  volatile uint32_t PDAC_W0_109;
  volatile uint32_t PDAC_W1_109;
  volatile uint32_t PDAC_W0_110;
  volatile uint32_t PDAC_W1_110;
  volatile uint32_t PDAC_W0_111;
  volatile uint32_t PDAC_W1_111;
  volatile uint32_t PDAC_W0_112;
  volatile uint32_t PDAC_W1_112;
  volatile uint32_t PDAC_W0_113;
  volatile uint32_t PDAC_W1_113;
  volatile uint32_t PDAC_W0_114;
  volatile uint32_t PDAC_W1_114;
  volatile uint32_t PDAC_W0_115;
  volatile uint32_t PDAC_W1_115;
  volatile uint32_t PDAC_W0_116;
  volatile uint32_t PDAC_W1_116;
  volatile uint32_t PDAC_W0_117;
  volatile uint32_t PDAC_W1_117;
  volatile uint32_t PDAC_W0_118;
  volatile uint32_t PDAC_W1_118;
  volatile uint32_t PDAC_W0_119;
  volatile uint32_t PDAC_W1_119;
  volatile uint32_t PDAC_W0_120;
  volatile uint32_t PDAC_W1_120;
  volatile uint32_t PDAC_W0_121;
  volatile uint32_t PDAC_W1_121;
  volatile uint32_t PDAC_W0_122;
  volatile uint32_t PDAC_W1_122;
  volatile uint32_t PDAC_W0_123;
  volatile uint32_t PDAC_W1_123;
  volatile uint32_t PDAC_W0_124;
  volatile uint32_t PDAC_W1_124;
  volatile uint32_t PDAC_W0_125;
  volatile uint32_t PDAC_W1_125;
  volatile uint32_t PDAC_W0_126;
  volatile uint32_t PDAC_W1_126;
  volatile uint32_t PDAC_W0_127;
  volatile uint32_t PDAC_W1_127;
  volatile uint32_t PDAC_W0_128;
  volatile uint32_t PDAC_W1_128;
  volatile uint32_t PDAC_W0_129;
  volatile uint32_t PDAC_W1_129;
  volatile uint32_t PDAC_W0_130;
  volatile uint32_t PDAC_W1_130;
  volatile uint32_t PDAC_W0_131;
  volatile uint32_t PDAC_W1_131;
  volatile uint32_t PDAC_W0_132;
  volatile uint32_t PDAC_W1_132;
  volatile uint32_t PDAC_W0_133;
  volatile uint32_t PDAC_W1_133;
  volatile uint32_t PDAC_W0_134;
  volatile uint32_t PDAC_W1_134;
  volatile uint32_t PDAC_W0_135;
  volatile uint32_t PDAC_W1_135;
  volatile uint32_t PDAC_W0_136;
  volatile uint32_t PDAC_W1_136;
  volatile uint32_t PDAC_W0_137;
  volatile uint32_t PDAC_W1_137;
  volatile uint32_t PDAC_W0_138;
  volatile uint32_t PDAC_W1_138;
  volatile uint32_t PDAC_W0_139;
  volatile uint32_t PDAC_W1_139;
  volatile uint32_t PDAC_W0_140;
  volatile uint32_t PDAC_W1_140;
  volatile uint32_t PDAC_W0_141;
  volatile uint32_t PDAC_W1_141;
  volatile uint32_t PDAC_W0_142;
  volatile uint32_t PDAC_W1_142;
  volatile uint32_t PDAC_W0_143;
  volatile uint32_t PDAC_W1_143;
  volatile uint32_t PDAC_W0_144;
  volatile uint32_t PDAC_W1_144;
  volatile uint32_t PDAC_W0_145;
  volatile uint32_t PDAC_W1_145;
  volatile uint32_t PDAC_W0_146;
  volatile uint32_t PDAC_W1_146;
  volatile uint32_t PDAC_W0_147;
  volatile uint32_t PDAC_W1_147;
  volatile uint32_t PDAC_W0_148;
  volatile uint32_t PDAC_W1_148;
  volatile uint32_t PDAC_W0_149;
  volatile uint32_t PDAC_W1_149;
  volatile uint32_t PDAC_W0_150;
  volatile uint32_t PDAC_W1_150;
  volatile uint32_t PDAC_W0_151;
  volatile uint32_t PDAC_W1_151;
  volatile uint32_t PDAC_W0_152;
  volatile uint32_t PDAC_W1_152;
  volatile uint32_t PDAC_W0_153;
  volatile uint32_t PDAC_W1_153;
  volatile uint32_t PDAC_W0_154;
  volatile uint32_t PDAC_W1_154;
  volatile uint32_t PDAC_W0_155;
  volatile uint32_t PDAC_W1_155;
  volatile uint32_t PDAC_W0_156;
  volatile uint32_t PDAC_W1_156;
  volatile uint32_t PDAC_W0_157;
  volatile uint32_t PDAC_W1_157;
  volatile uint32_t PDAC_W0_158;
  volatile uint32_t PDAC_W1_158;
  volatile uint32_t PDAC_W0_159;
  volatile uint32_t PDAC_W1_159;
  volatile uint32_t PDAC_W0_160;
  volatile uint32_t PDAC_W1_160;
  volatile uint32_t PDAC_W0_161;
  volatile uint32_t PDAC_W1_161;
  volatile uint32_t PDAC_W0_162;
  volatile uint32_t PDAC_W1_162;
  volatile uint32_t PDAC_W0_163;
  volatile uint32_t PDAC_W1_163;
  volatile uint32_t PDAC_W0_164;
  volatile uint32_t PDAC_W1_164;
  volatile uint32_t PDAC_W0_165;
  volatile uint32_t PDAC_W1_165;
  volatile uint32_t PDAC_W0_166;
  volatile uint32_t PDAC_W1_166;
  volatile uint32_t PDAC_W0_167;
  volatile uint32_t PDAC_W1_167;
  volatile uint32_t PDAC_W0_168;
  volatile uint32_t PDAC_W1_168;
  volatile uint32_t PDAC_W0_169;
  volatile uint32_t PDAC_W1_169;
  volatile uint32_t PDAC_W0_170;
  volatile uint32_t PDAC_W1_170;
  volatile uint32_t PDAC_W0_171;
  volatile uint32_t PDAC_W1_171;
  volatile uint32_t PDAC_W0_172;
  volatile uint32_t PDAC_W1_172;
  volatile uint32_t PDAC_W0_173;
  volatile uint32_t PDAC_W1_173;
  volatile uint32_t PDAC_W0_174;
  volatile uint32_t PDAC_W1_174;
  volatile uint32_t PDAC_W0_175;
  volatile uint32_t PDAC_W1_175;
  volatile uint32_t PDAC_W0_176;
  volatile uint32_t PDAC_W1_176;
  volatile uint32_t PDAC_W0_177;
  volatile uint32_t PDAC_W1_177;
  volatile uint32_t PDAC_W0_178;
  volatile uint32_t PDAC_W1_178;
  volatile uint32_t PDAC_W0_179;
  volatile uint32_t PDAC_W1_179;
  volatile uint32_t PDAC_W0_180;
  volatile uint32_t PDAC_W1_180;
  volatile uint32_t PDAC_W0_181;
  volatile uint32_t PDAC_W1_181;
  volatile uint32_t PDAC_W0_182;
  volatile uint32_t PDAC_W1_182;
  volatile uint32_t PDAC_W0_183;
  volatile uint32_t PDAC_W1_183;
  volatile uint32_t PDAC_W0_184;
  volatile uint32_t PDAC_W1_184;
  volatile uint32_t PDAC_W0_185;
  volatile uint32_t PDAC_W1_185;
  volatile uint32_t PDAC_W0_186;
  volatile uint32_t PDAC_W1_186;
  volatile uint32_t PDAC_W0_187;
  volatile uint32_t PDAC_W1_187;
  volatile uint32_t PDAC_W0_188;
  volatile uint32_t PDAC_W1_188;
  volatile uint32_t PDAC_W0_189;
  volatile uint32_t PDAC_W1_189;
  volatile uint32_t PDAC_W0_190;
  volatile uint32_t PDAC_W1_190;
  volatile uint32_t PDAC_W0_191;
  volatile uint32_t PDAC_W1_191;
  volatile uint32_t PDAC_W0_192;
  volatile uint32_t PDAC_W1_192;
  volatile uint32_t PDAC_W0_193;
  volatile uint32_t PDAC_W1_193;
  volatile uint32_t PDAC_W0_194;
  volatile uint32_t PDAC_W1_194;
  volatile uint32_t PDAC_W0_195;
  volatile uint32_t PDAC_W1_195;
  volatile uint32_t PDAC_W0_196;
  volatile uint32_t PDAC_W1_196;
  volatile uint32_t PDAC_W0_197;
  volatile uint32_t PDAC_W1_197;
  volatile uint32_t PDAC_W0_198;
  volatile uint32_t PDAC_W1_198;
  volatile uint32_t PDAC_W0_199;
  volatile uint32_t PDAC_W1_199;
  volatile uint32_t PDAC_W0_200;
  volatile uint32_t PDAC_W1_200;
  volatile uint32_t PDAC_W0_201;
  volatile uint32_t PDAC_W1_201;
  volatile uint32_t PDAC_W0_202;
  volatile uint32_t PDAC_W1_202;
  volatile uint32_t PDAC_W0_203;
  volatile uint32_t PDAC_W1_203;
  volatile uint32_t PDAC_W0_204;
  volatile uint32_t PDAC_W1_204;
  volatile uint32_t PDAC_W0_205;
  volatile uint32_t PDAC_W1_205;
  volatile uint32_t PDAC_W0_206;
  volatile uint32_t PDAC_W1_206;
  volatile uint32_t PDAC_W0_207;
  volatile uint32_t PDAC_W1_207;
  volatile uint32_t PDAC_W0_208;
  volatile uint32_t PDAC_W1_208;
  volatile uint32_t PDAC_W0_209;
  volatile uint32_t PDAC_W1_209;
  volatile uint32_t PDAC_W0_210;
  volatile uint32_t PDAC_W1_210;
  volatile uint32_t PDAC_W0_211;
  volatile uint32_t PDAC_W1_211;
  volatile uint32_t PDAC_W0_212;
  volatile uint32_t PDAC_W1_212;
  volatile uint32_t PDAC_W0_213;
  volatile uint32_t PDAC_W1_213;
  volatile uint32_t PDAC_W0_214;
  volatile uint32_t PDAC_W1_214;
  volatile uint32_t PDAC_W0_215;
  volatile uint32_t PDAC_W1_215;
  volatile uint32_t PDAC_W0_216;
  volatile uint32_t PDAC_W1_216;
  volatile uint32_t PDAC_W0_217;
  volatile uint32_t PDAC_W1_217;
  volatile uint32_t PDAC_W0_218;
  volatile uint32_t PDAC_W1_218;
  volatile uint32_t PDAC_W0_219;
  volatile uint32_t PDAC_W1_219;
  volatile uint32_t PDAC_W0_220;
  volatile uint32_t PDAC_W1_220;
  volatile uint32_t PDAC_W0_221;
  volatile uint32_t PDAC_W1_221;
  volatile uint32_t PDAC_W0_222;
  volatile uint32_t PDAC_W1_222;
  volatile uint32_t PDAC_W0_223;
  volatile uint32_t PDAC_W1_223;
  volatile uint32_t PDAC_W0_224;
  volatile uint32_t PDAC_W1_224;
  volatile uint32_t PDAC_W0_225;
  volatile uint32_t PDAC_W1_225;
  volatile uint32_t PDAC_W0_226;
  volatile uint32_t PDAC_W1_226;
  volatile uint32_t PDAC_W0_227;
  volatile uint32_t PDAC_W1_227;
  volatile uint32_t PDAC_W0_228;
  volatile uint32_t PDAC_W1_228;
  volatile uint32_t PDAC_W0_229;
  volatile uint32_t PDAC_W1_229;
  volatile uint32_t PDAC_W0_230;
  volatile uint32_t PDAC_W1_230;
  volatile uint32_t PDAC_W0_231;
  volatile uint32_t PDAC_W1_231;
  volatile uint32_t PDAC_W0_232;
  volatile uint32_t PDAC_W1_232;
  volatile uint32_t PDAC_W0_233;
  volatile uint32_t PDAC_W1_233;
  volatile uint32_t PDAC_W0_234;
  volatile uint32_t PDAC_W1_234;
  volatile uint32_t PDAC_W0_235;
  volatile uint32_t PDAC_W1_235;
  volatile uint32_t PDAC_W0_236;
  volatile uint32_t PDAC_W1_236;
  volatile uint32_t PDAC_W0_237;
  volatile uint32_t PDAC_W1_237;
  volatile uint32_t PDAC_W0_238;
  volatile uint32_t PDAC_W1_238;
  volatile uint32_t PDAC_W0_239;
  volatile uint32_t PDAC_W1_239;
  volatile uint32_t PDAC_W0_240;
  volatile uint32_t PDAC_W1_240;
  volatile uint32_t PDAC_W0_241;
  volatile uint32_t PDAC_W1_241;
  volatile uint32_t PDAC_W0_242;
  volatile uint32_t PDAC_W1_242;
  volatile uint32_t PDAC_W0_243;
  volatile uint32_t PDAC_W1_243;
  volatile uint32_t PDAC_W0_244;
  volatile uint32_t PDAC_W1_244;
  volatile uint32_t PDAC_W0_245;
  volatile uint32_t PDAC_W1_245;
  volatile uint32_t PDAC_W0_246;
  volatile uint32_t PDAC_W1_246;
  volatile uint32_t PDAC_W0_247;
  volatile uint32_t PDAC_W1_247;
  volatile uint32_t PDAC_W0_248;
  volatile uint32_t PDAC_W1_248;
  volatile uint32_t PDAC_W0_249;
  volatile uint32_t PDAC_W1_249;
  volatile uint32_t PDAC_W0_250;
  volatile uint32_t PDAC_W1_250;
  volatile uint32_t PDAC_W0_251;
  volatile uint32_t PDAC_W1_251;
  volatile uint32_t PDAC_W0_252;
  volatile uint32_t PDAC_W1_252;
  volatile uint32_t PDAC_W0_253;
  volatile uint32_t PDAC_W1_253;
  volatile uint32_t PDAC_W0_254;
  volatile uint32_t PDAC_W1_254;
  volatile uint32_t PDAC_W0_255;
  volatile uint32_t PDAC_W1_255;
  volatile uint32_t PDAC_W0_256;
  volatile uint32_t PDAC_W1_256;
  volatile uint32_t RESERVED_1808[510];
  volatile uint32_t MRGD_W0_0;
  volatile uint32_t MRGD_W1_0;
  volatile uint32_t MRGD_W2_0;
  volatile uint32_t MRGD_W3_0;
  volatile uint32_t MRGD_W4_0;
  volatile uint32_t MRGD_W5_0;
  volatile uint32_t MRGD_W6_0;
  volatile uint32_t MRGD_W7_0;
  volatile uint32_t MRGD_W0_1;
  volatile uint32_t MRGD_W1_1;
  volatile uint32_t MRGD_W2_1;
  volatile uint32_t MRGD_W3_1;
  volatile uint32_t MRGD_W4_1;
  volatile uint32_t MRGD_W5_1;
  volatile uint32_t MRGD_W6_1;
  volatile uint32_t MRGD_W7_1;
  volatile uint32_t MRGD_W0_2;
  volatile uint32_t MRGD_W1_2;
  volatile uint32_t MRGD_W2_2;
  volatile uint32_t MRGD_W3_2;
  volatile uint32_t MRGD_W4_2;
  volatile uint32_t MRGD_W5_2;
  volatile uint32_t MRGD_W6_2;
  volatile uint32_t MRGD_W7_2;
  volatile uint32_t MRGD_W0_3;
  volatile uint32_t MRGD_W1_3;
  volatile uint32_t MRGD_W2_3;
  volatile uint32_t MRGD_W3_3;
  volatile uint32_t MRGD_W4_3;
  volatile uint32_t MRGD_W5_3;
  volatile uint32_t MRGD_W6_3;
  volatile uint32_t MRGD_W7_3;
  volatile uint32_t MRGD_W0_4;
  volatile uint32_t MRGD_W1_4;
  volatile uint32_t MRGD_W2_4;
  volatile uint32_t MRGD_W3_4;
  volatile uint32_t MRGD_W4_4;
  volatile uint32_t MRGD_W5_4;
  volatile uint32_t MRGD_W6_4;
  volatile uint32_t MRGD_W7_4;
  volatile uint32_t MRGD_W0_5;
  volatile uint32_t MRGD_W1_5;
  volatile uint32_t MRGD_W2_5;
  volatile uint32_t MRGD_W3_5;
  volatile uint32_t MRGD_W4_5;
  volatile uint32_t MRGD_W5_5;
  volatile uint32_t MRGD_W6_5;
  volatile uint32_t MRGD_W7_5;
  volatile uint32_t MRGD_W0_6;
  volatile uint32_t MRGD_W1_6;
  volatile uint32_t MRGD_W2_6;
  volatile uint32_t MRGD_W3_6;
  volatile uint32_t MRGD_W4_6;
  volatile uint32_t MRGD_W5_6;
  volatile uint32_t MRGD_W6_6;
  volatile uint32_t MRGD_W7_6;
  volatile uint32_t MRGD_W0_7;
  volatile uint32_t MRGD_W1_7;
  volatile uint32_t MRGD_W2_7;
  volatile uint32_t MRGD_W3_7;
  volatile uint32_t MRGD_W4_7;
  volatile uint32_t MRGD_W5_7;
  volatile uint32_t MRGD_W6_7;
  volatile uint32_t MRGD_W7_7;
  volatile uint32_t MRGD_W0_8;
  volatile uint32_t MRGD_W1_8;
  volatile uint32_t MRGD_W2_8;
  volatile uint32_t MRGD_W3_8;
  volatile uint32_t MRGD_W4_8;
  volatile uint32_t MRGD_W5_8;
  volatile uint32_t MRGD_W6_8;
  volatile uint32_t MRGD_W7_8;
  volatile uint32_t MRGD_W0_9;
  volatile uint32_t MRGD_W1_9;
  volatile uint32_t MRGD_W2_9;
  volatile uint32_t MRGD_W3_9;
  volatile uint32_t MRGD_W4_9;
  volatile uint32_t MRGD_W5_9;
  volatile uint32_t MRGD_W6_9;
  volatile uint32_t MRGD_W7_9;
  volatile uint32_t MRGD_W0_10;
  volatile uint32_t MRGD_W1_10;
  volatile uint32_t MRGD_W2_10;
  volatile uint32_t MRGD_W3_10;
  volatile uint32_t MRGD_W4_10;
  volatile uint32_t MRGD_W5_10;
  volatile uint32_t MRGD_W6_10;
  volatile uint32_t MRGD_W7_10;
  volatile uint32_t MRGD_W0_11;
  volatile uint32_t MRGD_W1_11;
  volatile uint32_t MRGD_W2_11;
  volatile uint32_t MRGD_W3_11;
  volatile uint32_t MRGD_W4_11;
  volatile uint32_t MRGD_W5_11;
  volatile uint32_t MRGD_W6_11;
  volatile uint32_t MRGD_W7_11;
  volatile uint32_t MRGD_W0_12;
  volatile uint32_t MRGD_W1_12;
  volatile uint32_t MRGD_W2_12;
  volatile uint32_t MRGD_W3_12;
  volatile uint32_t MRGD_W4_12;
  volatile uint32_t MRGD_W5_12;
  volatile uint32_t MRGD_W6_12;
  volatile uint32_t MRGD_W7_12;
  volatile uint32_t MRGD_W0_13;
  volatile uint32_t MRGD_W1_13;
  volatile uint32_t MRGD_W2_13;
  volatile uint32_t MRGD_W3_13;
  volatile uint32_t MRGD_W4_13;
  volatile uint32_t MRGD_W5_13;
  volatile uint32_t MRGD_W6_13;
  volatile uint32_t MRGD_W7_13;
  volatile uint32_t MRGD_W0_14;
  volatile uint32_t MRGD_W1_14;
  volatile uint32_t MRGD_W2_14;
  volatile uint32_t MRGD_W3_14;
  volatile uint32_t MRGD_W4_14;
  volatile uint32_t MRGD_W5_14;
  volatile uint32_t MRGD_W6_14;
  volatile uint32_t MRGD_W7_14;
  volatile uint32_t MRGD_W0_15;
  volatile uint32_t MRGD_W1_15;
  volatile uint32_t MRGD_W2_15;
  volatile uint32_t MRGD_W3_15;
  volatile uint32_t MRGD_W4_15;
  volatile uint32_t MRGD_W5_15;
  volatile uint32_t MRGD_W6_15;
  volatile uint32_t MRGD_W7_15;
  volatile uint32_t MRGD_W0_16;
  volatile uint32_t MRGD_W1_16;
  volatile uint32_t MRGD_W2_16;
  volatile uint32_t MRGD_W3_16;
  volatile uint32_t MRGD_W4_16;
  volatile uint32_t MRGD_W5_16;
  volatile uint32_t MRGD_W6_16;
  volatile uint32_t MRGD_W7_16;
  volatile uint32_t MRGD_W0_17;
  volatile uint32_t MRGD_W1_17;
  volatile uint32_t MRGD_W2_17;
  volatile uint32_t MRGD_W3_17;
  volatile uint32_t MRGD_W4_17;
  volatile uint32_t MRGD_W5_17;
  volatile uint32_t MRGD_W6_17;
  volatile uint32_t MRGD_W7_17;
  volatile uint32_t MRGD_W0_18;
  volatile uint32_t MRGD_W1_18;
  volatile uint32_t MRGD_W2_18;
  volatile uint32_t MRGD_W3_18;
  volatile uint32_t MRGD_W4_18;
  volatile uint32_t MRGD_W5_18;
  volatile uint32_t MRGD_W6_18;
  volatile uint32_t MRGD_W7_18;
  volatile uint32_t MRGD_W0_19;
  volatile uint32_t MRGD_W1_19;
  volatile uint32_t MRGD_W2_19;
  volatile uint32_t MRGD_W3_19;
  volatile uint32_t MRGD_W4_19;
  volatile uint32_t MRGD_W5_19;
  volatile uint32_t MRGD_W6_19;
  volatile uint32_t MRGD_W7_19;
  volatile uint32_t MRGD_W0_20;
  volatile uint32_t MRGD_W1_20;
  volatile uint32_t MRGD_W2_20;
  volatile uint32_t MRGD_W3_20;
  volatile uint32_t MRGD_W4_20;
  volatile uint32_t MRGD_W5_20;
  volatile uint32_t MRGD_W6_20;
  volatile uint32_t MRGD_W7_20;
  volatile uint32_t MRGD_W0_21;
  volatile uint32_t MRGD_W1_21;
  volatile uint32_t MRGD_W2_21;
  volatile uint32_t MRGD_W3_21;
  volatile uint32_t MRGD_W4_21;
  volatile uint32_t MRGD_W5_21;
  volatile uint32_t MRGD_W6_21;
  volatile uint32_t MRGD_W7_21;
  volatile uint32_t MRGD_W0_22;
  volatile uint32_t MRGD_W1_22;
  volatile uint32_t MRGD_W2_22;
  volatile uint32_t MRGD_W3_22;
  volatile uint32_t MRGD_W4_22;
  volatile uint32_t MRGD_W5_22;
  volatile uint32_t MRGD_W6_22;
  volatile uint32_t MRGD_W7_22;
  volatile uint32_t MRGD_W0_23;
  volatile uint32_t MRGD_W1_23;
  volatile uint32_t MRGD_W2_23;
  volatile uint32_t MRGD_W3_23;
  volatile uint32_t MRGD_W4_23;
  volatile uint32_t MRGD_W5_23;
  volatile uint32_t MRGD_W6_23;
  volatile uint32_t MRGD_W7_23;
} zl_xrdc_t;

/* XRDC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MDACFG0@0x100(8 位)、MDACFG1@0x101(8 位)、MDACFG2@0x102(8 位)、MDACFG3@0x103(8 位)、MDACFG4@0x104(8 位)、MDACFG5@0x105(8 位)、MDACFG6@0x106(8 位)、MDACFG7@0x107(8 位)、MDACFG8@0x108(8 位)、MDACFG9@0x109(8 位)、MDACFG10@0x10A(8 位)、MDACFG11@0x10B(8 位)、MDACFG12@0x10C(8 位)、MDACFG13@0x10D(8 位)、MDACFG14@0x10E(8 位)、MDACFG15@0x10F(8 位)、MDACFG16@0x110(8 位)、MDACFG17@0x111(8 位)、MDACFG18@0x112(8 位)、MDACFG19@0x113(8 位)、MDACFG20@0x114(8 位)、MDACFG21@0x115(8 位)、MDACFG22@0x116(8 位)、MDACFG23@0x117(8 位)、MDACFG24@0x118(8 位)、MDACFG25@0x119(8 位)、MDACFG26@0x11A(8 位)、MDACFG27@0x11B(8 位)、MDACFG28@0x11C(8 位)、MDACFG29@0x11D(8 位)、MDACFG30@0x11E(8 位)、MDACFG31@0x11F(8 位)、MDACFG32@0x120(8 位)、MDACFG33@0x121(8 位)、MDACFG34@0x122(8 位)、MDACFG35@0x123(8 位)、MDACFG36@0x124(8 位)、MDACFG37@0x125(8 位)、MRCFG0@0x140(8 位)、MRCFG1@0x141(8 位)
 */
#define ZL_XRDC ((zl_xrdc_t *)0x40014000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sema420_t;

/* SEMA420：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   GATE3@0x0(8 位)、GATE2@0x1(8 位)、GATE1@0x2(8 位)、GATE0@0x3(8 位)、GATE7@0x4(8 位)、GATE6@0x5(8 位)、GATE5@0x6(8 位)、GATE4@0x7(8 位)、GATE11@0x8(8 位)、GATE10@0x9(8 位)、GATE9@0xA(8 位)、GATE8@0xB(8 位)、GATE15@0xC(8 位)、GATE14@0xD(8 位)、GATE13@0xE(8 位)、GATE12@0xF(8 位)、RSTGT_R@0x42(16 位)、RSTGT_W@0x42(16 位)
 */
#define ZL_SEMA420 ((zl_sema420_t *)0x4001B000u)
#define ZL_SEMA421 ((zl_sema420_t *)0x4009B000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ftfa_t;

/* FTFA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FSTAT@0x0(8 位)、FCNFG@0x1(8 位)、FSEC@0x2(8 位)、FOPT@0x3(8 位)、FCCOB3@0x4(8 位)、FCCOB2@0x5(8 位)、FCCOB1@0x6(8 位)、FCCOB0@0x7(8 位)、FCCOB7@0x8(8 位)、FCCOB6@0x9(8 位)、FCCOB5@0xA(8 位)、FCCOB4@0xB(8 位)、FCCOBB@0xC(8 位)、FCCOBA@0xD(8 位)、FCCOB9@0xE(8 位)、FCCOB8@0xF(8 位)、FPROT3@0x10(8 位)、FPROT2@0x11(8 位)、FPROT1@0x12(8 位)、FPROT0@0x13(8 位)、XACCH3@0x18(8 位)、XACCH2@0x19(8 位)、XACCH1@0x1A(8 位)、XACCH0@0x1B(8 位)、XACCL3@0x1C(8 位)、XACCL2@0x1D(8 位)、XACCL1@0x1E(8 位)、XACCL0@0x1F(8 位)、SACCH3@0x20(8 位)、SACCH2@0x21(8 位)、SACCH1@0x22(8 位)、SACCH0@0x23(8 位)、SACCL3@0x24(8 位)、SACCL2@0x25(8 位)、SACCL1@0x26(8 位)、SACCL0@0x27(8 位)、FACSS@0x28(8 位)、FACSN@0x2B(8 位)
 */
#define ZL_FTFA ((zl_ftfa_t *)0x40020000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dmamux0_t;

/* DMAMUX0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CHCFG0@0x0(8 位)、CHCFG1@0x1(8 位)、CHCFG2@0x2(8 位)、CHCFG3@0x3(8 位)、CHCFG4@0x4(8 位)、CHCFG5@0x5(8 位)、CHCFG6@0x6(8 位)、CHCFG7@0x7(8 位)
 */
#define ZL_DMAMUX0 ((zl_dmamux0_t *)0x40021000u)
#define ZL_DMAMUX1 ((zl_dmamux0_t *)0x400A1000u)
typedef struct {
  volatile uint32_t VER;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t TR0;
  volatile uint32_t TR1;
  volatile uint32_t TR2;
  volatile uint32_t TR3;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t RR0;
  volatile uint32_t RR1;
  volatile uint32_t RR2;
  volatile uint32_t RR3;
  volatile uint32_t RESERVED_50[4];
  volatile uint32_t SR;
  volatile uint32_t CR;
} zl_mu0_a_t;

#define ZL_MU0_A ((zl_mu0_a_t *)0x40023000u)
#define ZL_MU0_B ((zl_mu0_a_t *)0x400A3000u)
typedef struct {
  volatile uint32_t CH0_CSR;
  volatile uint32_t CH0_VEC;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t CH0_IER_31_0;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t CH0_IPR_31_0;
  volatile uint32_t RESERVED_24[7];
  volatile uint32_t CH1_CSR;
  volatile uint32_t CH1_VEC;
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t CH1_IER_31_0;
  volatile uint32_t RESERVED_54[3];
  volatile uint32_t CH1_IPR_31_0;
  volatile uint32_t RESERVED_64[7];
  volatile uint32_t CH2_CSR;
  volatile uint32_t CH2_VEC;
  volatile uint32_t RESERVED_88[2];
  volatile uint32_t CH2_IER_31_0;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t CH2_IPR_31_0;
  volatile uint32_t RESERVED_A4[7];
  volatile uint32_t CH3_CSR;
  volatile uint32_t CH3_VEC;
  volatile uint32_t RESERVED_C8[2];
  volatile uint32_t CH3_IER_31_0;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t CH3_IPR_31_0;
} zl_intmux0_t;

#define ZL_INTMUX0 ((zl_intmux0_t *)0x40024000u)
typedef struct {
  volatile uint32_t TRGMUX_DMAMUX0;
  volatile uint32_t TRGMUX_LPIT0;
  volatile uint32_t TRGMUX_TPM2;
  volatile uint32_t RESERVED_C;
  volatile uint32_t TRGMUX_ADC0;
  volatile uint32_t TRGMUX_LPUART2;
  volatile uint32_t RESERVED_18;
  volatile uint32_t TRGMUX_LPI2C2;
  volatile uint32_t RESERVED_20;
  volatile uint32_t TRGMUX_LPSPI2;
  volatile uint32_t RESERVED_28;
  volatile uint32_t TRGMUX_CMP0;
  volatile uint32_t TRGMUX_CMP1;
  volatile uint32_t TRGMUX_DAC0;
} zl_trgmux0_t;

#define ZL_TRGMUX0 ((zl_trgmux0_t *)0x40027000u)
typedef struct {
  volatile uint32_t TRGMUX_DMAMUX1;
  volatile uint32_t TRGMUX_LPIT1;
  volatile uint32_t TRGMUX_TPM0;
  volatile uint32_t TRGMUX_TPM1;
  volatile uint32_t TRGMUX_FLEXIO;
  volatile uint32_t TRGMUX_LPUART0;
  volatile uint32_t TRGMUX_LPUART1;
  volatile uint32_t TRGMUX_LPI2C0;
  volatile uint32_t TRGMUX_LPI2C1;
  volatile uint32_t TRGMUX_LPSPI0;
  volatile uint32_t TRGMUX_LPSPI1;
} zl_trgmux1_t;

#define ZL_TRGMUX1 ((zl_trgmux1_t *)0x400A7000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t GLOBAL;
  volatile uint32_t RESERVED_C;
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t STATUS;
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
  volatile uint32_t RESERVED_50[5];
  volatile uint32_t COMBINE;
  volatile uint32_t RESERVED_68;
  volatile uint32_t TRIG;
  volatile uint32_t POL;
  volatile uint32_t RESERVED_74;
  volatile uint32_t FILTER;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t QDCTRL;
  volatile uint32_t CONF;
} zl_tpm0_t;

#define ZL_TPM0 ((zl_tpm0_t *)0x400AC000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t GLOBAL;
  volatile uint32_t RESERVED_C;
  volatile uint32_t SC;
  volatile uint32_t CNT;
  volatile uint32_t MOD;
  volatile uint32_t STATUS;
  volatile uint32_t C0SC;
  volatile uint32_t C0V;
  volatile uint32_t C1SC;
  volatile uint32_t C1V;
  volatile uint32_t RESERVED_30[13];
  volatile uint32_t COMBINE;
  volatile uint32_t RESERVED_68;
  volatile uint32_t TRIG;
  volatile uint32_t POL;
  volatile uint32_t RESERVED_74;
  volatile uint32_t FILTER;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t QDCTRL;
  volatile uint32_t CONF;
} zl_tpm1_t;

#define ZL_TPM1 ((zl_tpm1_t *)0x400AD000u)
#define ZL_TPM2 ((zl_tpm1_t *)0x4002E000u)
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

#define ZL_LPIT0 ((zl_lpit0_t *)0x40030000u)
#define ZL_LPIT1 ((zl_lpit0_t *)0x400B1000u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t PSR;
  volatile uint32_t CMR;
  volatile uint32_t CNR;
} zl_lptmr0_t;

#define ZL_LPTMR0 ((zl_lptmr0_t *)0x40034000u)
#define ZL_LPTMR1 ((zl_lptmr0_t *)0x400B5000u)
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

#define ZL_RTC ((zl_rtc_t *)0x40038000u)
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

#define ZL_LPSPI0 ((zl_lpspi0_t *)0x400BC000u)
#define ZL_LPSPI1 ((zl_lpspi0_t *)0x400BD000u)
#define ZL_LPSPI2 ((zl_lpspi0_t *)0x4003E000u)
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

#define ZL_LPI2C0 ((zl_lpi2c0_t *)0x400C0000u)
#define ZL_LPI2C1 ((zl_lpi2c0_t *)0x400C1000u)
#define ZL_LPI2C2 ((zl_lpi2c0_t *)0x40042000u)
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
  volatile uint32_t FIFO;
  volatile uint32_t WATER;
} zl_lpuart0_t;

#define ZL_LPUART0 ((zl_lpuart0_t *)0x400C4000u)
#define ZL_LPUART1 ((zl_lpuart0_t *)0x400C5000u)
#define ZL_LPUART2 ((zl_lpuart0_t *)0x40046000u)
typedef struct {
  volatile uint32_t TCSR;
  volatile uint32_t TCR1;
  volatile uint32_t TCR2;
  volatile uint32_t TCR3;
  volatile uint32_t TCR4;
  volatile uint32_t TCR5;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t TDR;
  volatile uint32_t RESERVED_24[7];
  volatile uint32_t TFR;
  volatile uint32_t RESERVED_44[7];
  volatile uint32_t TMR;
  volatile uint32_t RESERVED_64[7];
  volatile uint32_t RCSR;
  volatile uint32_t RCR1;
  volatile uint32_t RCR2;
  volatile uint32_t RCR3;
  volatile uint32_t RCR4;
  volatile uint32_t RCR5;
  volatile uint32_t RESERVED_98[2];
  volatile uint32_t RDR;
  volatile uint32_t RESERVED_A4[7];
  volatile uint32_t RFR;
  volatile uint32_t RESERVED_C4[7];
  volatile uint32_t RMR;
} zl_i2s0_t;

#define ZL_I2S0 ((zl_i2s0_t *)0x4004C000u)
typedef struct {
  volatile uint32_t VER_ID;
  volatile uint32_t PARAM;
  volatile uint32_t CLKCFG;
  volatile uint32_t DIVISOR;
  volatile uint32_t CTRL;
  volatile uint32_t INT_MASK;
  volatile uint32_t RX_THD;
  volatile uint32_t TX_THD;
  volatile uint32_t RX_STATUS;
  volatile uint32_t TX_STATUS;
  volatile uint32_t PCSR;
  volatile uint32_t RX_BUF;
  volatile uint32_t TX_BUF;
  volatile uint32_t TX_GETU;
  volatile uint32_t CWT_VAL;
  volatile uint32_t BWT_VAL;
  volatile uint32_t BGT_VAL;
  volatile uint32_t GPCNT0_VAL;
  volatile uint32_t GPCNT1_VAL;
} zl_emvsim0_t;

#define ZL_EMVSIM0 ((zl_emvsim0_t *)0x4004E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_usb0_t;

/* USB0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PERID@0x0(8 位)、IDCOMP@0x4(8 位)、REV@0x8(8 位)、ADDINFO@0xC(8 位)、OTGISTAT@0x10(8 位)、OTGICR@0x14(8 位)、OTGSTAT@0x18(8 位)、OTGCTL@0x1C(8 位)、ISTAT@0x80(8 位)、INTEN@0x84(8 位)、ERRSTAT@0x88(8 位)、ERREN@0x8C(8 位)、STAT@0x90(8 位)、CTL@0x94(8 位)、ADDR@0x98(8 位)、BDTPAGE1@0x9C(8 位)、FRMNUML@0xA0(8 位)、FRMNUMH@0xA4(8 位)、TOKEN@0xA8(8 位)、SOFTHLD@0xAC(8 位)、BDTPAGE2@0xB0(8 位)、BDTPAGE3@0xB4(8 位)、ENDPT0@0xC0(8 位)、ENDPT1@0xC4(8 位)、ENDPT2@0xC8(8 位)、ENDPT3@0xCC(8 位)、ENDPT4@0xD0(8 位)、ENDPT5@0xD4(8 位)、ENDPT6@0xD8(8 位)、ENDPT7@0xDC(8 位)、ENDPT8@0xE0(8 位)、ENDPT9@0xE4(8 位)、ENDPT10@0xE8(8 位)、ENDPT11@0xEC(8 位)、ENDPT12@0xF0(8 位)、ENDPT13@0xF4(8 位)、ENDPT14@0xF8(8 位)、ENDPT15@0xFC(8 位)、USBCTRL@0x100(8 位)、OBSERVE@0x104(8 位)、CONTROL@0x108(8 位)、USBTRC0@0x10C(8 位)、USBFRMADJUST@0x114(8 位)、KEEP_ALIVE_CTRL@0x124(8 位)、KEEP_ALIVE_WKCTRL@0x128(8 位)、MISCCTRL@0x12C(8 位)、CLK_RECOVER_CTRL@0x140(8 位)、CLK_RECOVER_INT_EN@0x154(8 位)、CLK_RECOVER_INT_STATUS@0x15C(8 位)
 */
#define ZL_USB0 ((zl_usb0_t *)0x40055000u)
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
  volatile uint32_t GICLR;
  volatile uint32_t GICHR;
  volatile uint32_t RESERVED_90[4];
  volatile uint32_t ISFR;
  volatile uint32_t RESERVED_A4[7];
  volatile uint32_t DFER;
  volatile uint32_t DFCR;
  volatile uint32_t DFWR;
} zl_porta_t;

#define ZL_PORTA ((zl_porta_t *)0x4005A000u)
#define ZL_PORTB ((zl_porta_t *)0x4005B000u)
#define ZL_PORTC ((zl_porta_t *)0x4005C000u)
#define ZL_PORTD ((zl_porta_t *)0x4005D000u)
#define ZL_PORTE ((zl_porta_t *)0x4005E000u)
#define ZL_PORTM ((zl_porta_t *)0x400E0000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t PE1;
  volatile uint32_t PE2;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t ME;
  volatile uint32_t DE;
  volatile uint32_t PF;
  volatile uint32_t RESERVED_24;
  volatile uint32_t MF;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t FILT;
} zl_llwu0_t;

#define ZL_LLWU0 ((zl_llwu0_t *)0x40061000u)
#define ZL_LLWU1 ((zl_llwu0_t *)0x400E1000u)
typedef struct {
  volatile uint32_t GENCS;
  volatile uint32_t DATA;
  volatile uint32_t TSHD;
} zl_tsi0_t;

#define ZL_TSI0 ((zl_tsi0_t *)0x40062000u)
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

#define ZL_ADC0 ((zl_adc0_t *)0x40066000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac0_t;

/* DAC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DAT0L@0x0(8 位)、DAT0H@0x1(8 位)、DAT1L@0x2(8 位)、DAT1H@0x3(8 位)、DAT2L@0x4(8 位)、DAT2H@0x5(8 位)、DAT3L@0x6(8 位)、DAT3H@0x7(8 位)、DAT4L@0x8(8 位)、DAT4H@0x9(8 位)、DAT5L@0xA(8 位)、DAT5H@0xB(8 位)、DAT6L@0xC(8 位)、DAT6H@0xD(8 位)、DAT7L@0xE(8 位)、DAT7H@0xF(8 位)、DAT8L@0x10(8 位)、DAT8H@0x11(8 位)、DAT9L@0x12(8 位)、DAT9H@0x13(8 位)、DAT10L@0x14(8 位)、DAT10H@0x15(8 位)、DAT11L@0x16(8 位)、DAT11H@0x17(8 位)、DAT12L@0x18(8 位)、DAT12H@0x19(8 位)、DAT13L@0x1A(8 位)、DAT13H@0x1B(8 位)、DAT14L@0x1C(8 位)、DAT14H@0x1D(8 位)、DAT15L@0x1E(8 位)、DAT15H@0x1F(8 位)、SR@0x20(8 位)、C0@0x21(8 位)、C1@0x22(8 位)、C2@0x23(8 位)
 */
#define ZL_DAC0 ((zl_dac0_t *)0x4006A000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_cmp0_t;

/* CMP0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CR0@0x0(8 位)、CR1@0x1(8 位)、FPR@0x2(8 位)、SCR@0x3(8 位)、DACCR@0x4(8 位)、MUXCR@0x5(8 位)
 */
#define ZL_CMP0 ((zl_cmp0_t *)0x4006E000u)
#define ZL_CMP1 ((zl_cmp0_t *)0x400EF000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_vref_t;

/* VREF：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TRM@0x0(8 位)、SC@0x1(8 位)、TRM4@0x5(8 位)
 */
#define ZL_VREF ((zl_vref_t *)0x40072000u)
typedef struct {
  volatile uint32_t SOPT1;
  volatile uint32_t SOPT1CFG;
  volatile uint32_t RESERVED_8[1031];
  volatile uint32_t SDID;
  volatile uint32_t RESERVED_1028[9];
  volatile uint32_t FCFG1;
  volatile uint32_t FCFG2;
  volatile uint32_t RESERVED_1054;
  volatile uint32_t UIDMH;
  volatile uint32_t UIDML;
  volatile uint32_t UIDL;
  volatile uint32_t RESERVED_1064[34];
  volatile uint32_t PCSR;
} zl_sim_t;

#define ZL_SIM ((zl_sim_t *)0x40074000u)
typedef struct {
  volatile uint32_t L;
  volatile uint32_t H;
} zl_tstmr0_t;

#define ZL_TSTMR0 ((zl_tstmr0_t *)0x400750F0u)
#define ZL_TSTMR1 ((zl_tstmr0_t *)0x400F50F0u)
typedef struct {
  volatile uint32_t CS;
  volatile uint32_t CNT;
  volatile uint32_t TOVAL;
  volatile uint32_t WIN;
} zl_wdog0_t;

#define ZL_WDOG0 ((zl_wdog0_t *)0x40076000u)
#define ZL_WDOG1 ((zl_wdog0_t *)0x400F6000u)
typedef struct {
  volatile uint32_t DATA;
  volatile uint32_t GPOLY;
  volatile uint32_t CTRL;
} zl_crc_t;

/* CRC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DATAL@0x0(16 位)、DATALL@0x0(8 位)、DATALU@0x1(8 位)、DATAH@0x2(16 位)、DATAHL@0x2(8 位)、DATAHU@0x3(8 位)、GPOLYL@0x4(16 位)、GPOLYLL@0x4(8 位)、GPOLYLU@0x5(8 位)、GPOLYH@0x6(16 位)、GPOLYHL@0x6(8 位)、GPOLYHU@0x7(8 位)、CTRLHU@0xB(8 位)
 */
#define ZL_CRC ((zl_crc_t *)0x40078000u)
typedef struct {
  volatile uint32_t RESERVED_0[8];
  volatile uint32_t PCC_DMA0;
  volatile uint32_t RESERVED_24[11];
  volatile uint32_t PCC_XRDC;
  volatile uint32_t RESERVED_54[6];
  volatile uint32_t PCC_SEMA42_0;
  volatile uint32_t RESERVED_70[4];
  volatile uint32_t PCC_FLASH;
  volatile uint32_t PCC_DMAMUX0;
  volatile uint32_t RESERVED_88;
  volatile uint32_t PCC_MU0_A;
  volatile uint32_t PCC_INTMUX0;
  volatile uint32_t RESERVED_94[9];
  volatile uint32_t PCC_TPM2;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t PCC_LPIT0;
  volatile uint32_t RESERVED_C4[3];
  volatile uint32_t PCC_LPTMR0;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t PCC_RTC;
  volatile uint32_t RESERVED_E4[5];
  volatile uint32_t PCC_LPSPI2;
  volatile uint32_t RESERVED_FC[3];
  volatile uint32_t PCC_LPI2C2;
  volatile uint32_t RESERVED_10C[3];
  volatile uint32_t PCC_LPUART2;
  volatile uint32_t RESERVED_11C[5];
  volatile uint32_t PCC_SAI0;
  volatile uint32_t RESERVED_134;
  volatile uint32_t PCC_EMVSIM0;
  volatile uint32_t RESERVED_13C[6];
  volatile uint32_t PCC_USB0FS;
  volatile uint32_t RESERVED_158[4];
  volatile uint32_t PCC_PORTA;
  volatile uint32_t PCC_PORTB;
  volatile uint32_t PCC_PORTC;
  volatile uint32_t PCC_PORTD;
  volatile uint32_t PCC_PORTE;
  volatile uint32_t RESERVED_17C[3];
  volatile uint32_t PCC_TSI0;
  volatile uint32_t RESERVED_18C[3];
  volatile uint32_t PCC_ADC0;
  volatile uint32_t RESERVED_19C[3];
  volatile uint32_t PCC_DAC0;
  volatile uint32_t RESERVED_1AC[3];
  volatile uint32_t PCC_CMP0;
  volatile uint32_t RESERVED_1BC[3];
  volatile uint32_t PCC_VREF;
  volatile uint32_t RESERVED_1CC[5];
  volatile uint32_t PCC_CRC;
} zl_pcc0_t;

#define ZL_PCC0 ((zl_pcc0_t *)0x4007A000u)
typedef struct {
  volatile uint32_t RESERVED_0[8];
  volatile uint32_t PCC_DMA1;
  volatile uint32_t RESERVED_24[18];
  volatile uint32_t PCC_SEMA42_1;
  volatile uint32_t RESERVED_70[5];
  volatile uint32_t PCC_DMAMUX1;
  volatile uint32_t RESERVED_88;
  volatile uint32_t PCC_MU0_B;
  volatile uint32_t PCC_INTMUX1;
  volatile uint32_t PCC_TRNG;
  volatile uint32_t RESERVED_98[6];
  volatile uint32_t PCC_TPM0;
  volatile uint32_t PCC_TPM1;
  volatile uint32_t RESERVED_B8[3];
  volatile uint32_t PCC_LPIT1;
  volatile uint32_t RESERVED_C8[3];
  volatile uint32_t PCC_LPTMR1;
  volatile uint32_t RESERVED_D8[6];
  volatile uint32_t PCC_LPSPI0;
  volatile uint32_t PCC_LPSPI1;
  volatile uint32_t RESERVED_F8[2];
  volatile uint32_t PCC_LPI2C0;
  volatile uint32_t PCC_LPI2C1;
  volatile uint32_t RESERVED_108[2];
  volatile uint32_t PCC_LPUART0;
  volatile uint32_t PCC_LPUART1;
  volatile uint32_t RESERVED_118[4];
  volatile uint32_t PCC_FLEXIO0;
  volatile uint32_t RESERVED_12C[21];
  volatile uint32_t PCC_PORTM;
  volatile uint32_t RESERVED_184[14];
  volatile uint32_t PCC_CMP1;
} zl_pcc1_t;

#define ZL_PCC1 ((zl_pcc1_t *)0x400FA000u)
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

#define ZL_SCG ((zl_scg_t *)0x4007B000u)
typedef struct {
  volatile uint32_t REG0;
  volatile uint32_t REG1;
  volatile uint32_t REG2;
  volatile uint32_t REG3;
  volatile uint32_t REG4;
  volatile uint32_t REG5;
  volatile uint32_t REG6;
  volatile uint32_t REG7;
} zl_rfsys_t;

#define ZL_RFSYS ((zl_rfsys_t *)0x4007C000u)
typedef struct {
  volatile uint32_t VERID;
  volatile uint32_t PARAM;
  volatile uint32_t LVDSC1;
  volatile uint32_t LVDSC2;
  volatile uint32_t REGSC;
  volatile uint32_t RESERVED_14[8];
  volatile uint32_t HVDSC1;
} zl_pmc_t;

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
  volatile uint32_t SRIE;
} zl_rcm_t;

#define ZL_RCM ((zl_rcm_t *)0x4007F000u)
typedef struct {
  volatile uint32_t MCTL;
  volatile uint32_t SCMISC;
  volatile uint32_t PKRRNG;
  union {
    volatile uint32_t PKRMAX;
    volatile uint32_t PKRSQ;
  };
  volatile uint32_t SDCTL;
  union {
    volatile uint32_t SBLIM;
    volatile uint32_t TOTSAM;
  };
  volatile uint32_t FRQMIN;
  union {
    volatile uint32_t FRQCNT;
    volatile uint32_t FRQMAX;
  };
  union {
    volatile uint32_t SCMC;
    volatile uint32_t SCML;
  };
  union {
    volatile uint32_t SCR1C;
    volatile uint32_t SCR1L;
  };
  union {
    volatile uint32_t SCR2C;
    volatile uint32_t SCR2L;
  };
  union {
    volatile uint32_t SCR3C;
    volatile uint32_t SCR3L;
  };
  union {
    volatile uint32_t SCR4C;
    volatile uint32_t SCR4L;
  };
  union {
    volatile uint32_t SCR5C;
    volatile uint32_t SCR5L;
  };
  union {
    volatile uint32_t SCR6PC;
    volatile uint32_t SCR6PL;
  };
  volatile uint32_t STATUS;
  volatile uint32_t ENT0;
  volatile uint32_t ENT1;
  volatile uint32_t ENT2;
  volatile uint32_t ENT3;
  volatile uint32_t ENT4;
  volatile uint32_t ENT5;
  volatile uint32_t ENT6;
  volatile uint32_t ENT7;
  volatile uint32_t ENT8;
  volatile uint32_t ENT9;
  volatile uint32_t ENT10;
  volatile uint32_t ENT11;
  volatile uint32_t ENT12;
  volatile uint32_t ENT13;
  volatile uint32_t ENT14;
  volatile uint32_t ENT15;
  volatile uint32_t PKRCNT10;
  volatile uint32_t PKRCNT32;
  volatile uint32_t PKRCNT54;
  volatile uint32_t PKRCNT76;
  volatile uint32_t PKRCNT98;
  volatile uint32_t PKRCNTBA;
  volatile uint32_t PKRCNTDC;
  volatile uint32_t PKRCNTFE;
  volatile uint32_t SEC_CFG;
  volatile uint32_t INT_CTRL;
  volatile uint32_t INT_MASK;
  volatile uint32_t INT_STATUS;
  volatile uint32_t RESERVED_B0[16];
  volatile uint32_t VID1;
  volatile uint32_t VID2;
} zl_trng_t;

#define ZL_TRNG ((zl_trng_t *)0x400A5000u)
typedef struct {
  volatile uint32_t FLEXIO0_VERID;
  volatile uint32_t FLEXIO0_PARAM;
  volatile uint32_t FLEXIO0_CTRL;
  volatile uint32_t FLEXIO0_PIN;
  volatile uint32_t FLEXIO0_SHIFTSTAT;
  volatile uint32_t FLEXIO0_SHIFTERR;
  volatile uint32_t FLEXIO0_TIMSTAT;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t FLEXIO0_SHIFTSIEN;
  volatile uint32_t FLEXIO0_SHIFTEIEN;
  volatile uint32_t FLEXIO0_TIMIEN;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t FLEXIO0_SHIFTSDEN;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t FLEXIO0_SHIFTSTATE;
  volatile uint32_t RESERVED_44[15];
  volatile uint32_t FLEXIO0_SHIFTCTL0;
  volatile uint32_t FLEXIO0_SHIFTCTL1;
  volatile uint32_t FLEXIO0_SHIFTCTL2;
  volatile uint32_t FLEXIO0_SHIFTCTL3;
  volatile uint32_t FLEXIO0_SHIFTCTL4;
  volatile uint32_t FLEXIO0_SHIFTCTL5;
  volatile uint32_t FLEXIO0_SHIFTCTL6;
  volatile uint32_t FLEXIO0_SHIFTCTL7;
  volatile uint32_t RESERVED_A0[24];
  volatile uint32_t FLEXIO0_SHIFTCFG0;
  volatile uint32_t FLEXIO0_SHIFTCFG1;
  volatile uint32_t FLEXIO0_SHIFTCFG2;
  volatile uint32_t FLEXIO0_SHIFTCFG3;
  volatile uint32_t FLEXIO0_SHIFTCFG4;
  volatile uint32_t FLEXIO0_SHIFTCFG5;
  volatile uint32_t FLEXIO0_SHIFTCFG6;
  volatile uint32_t FLEXIO0_SHIFTCFG7;
  volatile uint32_t RESERVED_120[56];
  volatile uint32_t FLEXIO0_SHIFTBUF0;
  volatile uint32_t FLEXIO0_SHIFTBUF1;
  volatile uint32_t FLEXIO0_SHIFTBUF2;
  volatile uint32_t FLEXIO0_SHIFTBUF3;
  volatile uint32_t FLEXIO0_SHIFTBUF4;
  volatile uint32_t FLEXIO0_SHIFTBUF5;
  volatile uint32_t FLEXIO0_SHIFTBUF6;
  volatile uint32_t FLEXIO0_SHIFTBUF7;
  volatile uint32_t RESERVED_220[24];
  volatile uint32_t FLEXIO0_SHIFTBUFBIS0;
  volatile uint32_t FLEXIO0_SHIFTBUFBIS1;
  volatile uint32_t FLEXIO0_SHIFTBUFBIS2;
  volatile uint32_t FLEXIO0_SHIFTBUFBIS3;
  volatile uint32_t FLEXIO0_SHIFTBUFBIS4;
  volatile uint32_t FLEXIO0_SHIFTBUFBIS5;
  volatile uint32_t FLEXIO0_SHIFTBUFBIS6;
  volatile uint32_t FLEXIO0_SHIFTBUFBIS7;
  volatile uint32_t RESERVED_2A0[24];
  volatile uint32_t FLEXIO0_SHIFTBUFBYS0;
  volatile uint32_t FLEXIO0_SHIFTBUFBYS1;
  volatile uint32_t FLEXIO0_SHIFTBUFBYS2;
  volatile uint32_t FLEXIO0_SHIFTBUFBYS3;
  volatile uint32_t FLEXIO0_SHIFTBUFBYS4;
  volatile uint32_t FLEXIO0_SHIFTBUFBYS5;
  volatile uint32_t FLEXIO0_SHIFTBUFBYS6;
  volatile uint32_t FLEXIO0_SHIFTBUFBYS7;
  volatile uint32_t RESERVED_320[24];
  volatile uint32_t FLEXIO0_SHIFTBUFBBS0;
  volatile uint32_t FLEXIO0_SHIFTBUFBBS1;
  volatile uint32_t FLEXIO0_SHIFTBUFBBS2;
  volatile uint32_t FLEXIO0_SHIFTBUFBBS3;
  volatile uint32_t FLEXIO0_SHIFTBUFBBS4;
  volatile uint32_t FLEXIO0_SHIFTBUFBBS5;
  volatile uint32_t FLEXIO0_SHIFTBUFBBS6;
  volatile uint32_t FLEXIO0_SHIFTBUFBBS7;
  volatile uint32_t RESERVED_3A0[24];
  volatile uint32_t FLEXIO0_TIMCTL0;
  volatile uint32_t FLEXIO0_TIMCTL1;
  volatile uint32_t FLEXIO0_TIMCTL2;
  volatile uint32_t FLEXIO0_TIMCTL3;
  volatile uint32_t FLEXIO0_TIMCTL4;
  volatile uint32_t FLEXIO0_TIMCTL5;
  volatile uint32_t FLEXIO0_TIMCTL6;
  volatile uint32_t FLEXIO0_TIMCTL7;
  volatile uint32_t RESERVED_420[24];
  volatile uint32_t FLEXIO0_TIMCFG0;
  volatile uint32_t FLEXIO0_TIMCFG1;
  volatile uint32_t FLEXIO0_TIMCFG2;
  volatile uint32_t FLEXIO0_TIMCFG3;
  volatile uint32_t FLEXIO0_TIMCFG4;
  volatile uint32_t FLEXIO0_TIMCFG5;
  volatile uint32_t FLEXIO0_TIMCFG6;
  volatile uint32_t FLEXIO0_TIMCFG7;
  volatile uint32_t RESERVED_4A0[24];
  volatile uint32_t FLEXIO0_TIMCMP0;
  volatile uint32_t FLEXIO0_TIMCMP1;
  volatile uint32_t FLEXIO0_TIMCMP2;
  volatile uint32_t FLEXIO0_TIMCMP3;
  volatile uint32_t FLEXIO0_TIMCMP4;
  volatile uint32_t FLEXIO0_TIMCMP5;
  volatile uint32_t FLEXIO0_TIMCMP6;
  volatile uint32_t FLEXIO0_TIMCMP7;
  volatile uint32_t RESERVED_520[88];
  volatile uint32_t FLEXIO0_SHIFTBUFNBS0;
  volatile uint32_t FLEXIO0_SHIFTBUFNBS1;
  volatile uint32_t FLEXIO0_SHIFTBUFNBS2;
  volatile uint32_t FLEXIO0_SHIFTBUFNBS3;
  volatile uint32_t FLEXIO0_SHIFTBUFNBS4;
  volatile uint32_t FLEXIO0_SHIFTBUFNBS5;
  volatile uint32_t FLEXIO0_SHIFTBUFNBS6;
  volatile uint32_t FLEXIO0_SHIFTBUFNBS7;
  volatile uint32_t RESERVED_6A0[24];
  volatile uint32_t FLEXIO0_SHIFTBUFHWS0;
  volatile uint32_t FLEXIO0_SHIFTBUFHWS1;
  volatile uint32_t FLEXIO0_SHIFTBUFHWS2;
  volatile uint32_t FLEXIO0_SHIFTBUFHWS3;
  volatile uint32_t FLEXIO0_SHIFTBUFHWS4;
  volatile uint32_t FLEXIO0_SHIFTBUFHWS5;
  volatile uint32_t FLEXIO0_SHIFTBUFHWS6;
  volatile uint32_t FLEXIO0_SHIFTBUFHWS7;
  volatile uint32_t RESERVED_720[24];
  volatile uint32_t FLEXIO0_SHIFTBUFNIS0;
  volatile uint32_t FLEXIO0_SHIFTBUFNIS1;
  volatile uint32_t FLEXIO0_SHIFTBUFNIS2;
  volatile uint32_t FLEXIO0_SHIFTBUFNIS3;
  volatile uint32_t FLEXIO0_SHIFTBUFNIS4;
  volatile uint32_t FLEXIO0_SHIFTBUFNIS5;
  volatile uint32_t FLEXIO0_SHIFTBUFNIS6;
  volatile uint32_t FLEXIO0_SHIFTBUFNIS7;
} zl_flexio0_t;

#define ZL_FLEXIO0 ((zl_flexio0_t *)0x400CA000u)
typedef struct {
  volatile uint32_t SRS;
  volatile uint32_t RESERVED_4;
  volatile uint32_t PMPROT;
  volatile uint32_t PMCTRL;
  volatile uint32_t STOPCTRL;
  volatile uint32_t PMSTAT;
} zl_asmc_t;

#define ZL_ASMC ((zl_asmc_t *)0x400F5000u)
typedef struct {
  volatile uint32_t POSITION;
  volatile uint32_t MASTER;
  volatile uint32_t FLOW;
  volatile uint32_t BASE;
  volatile uint32_t RESERVED_10[956];
  volatile uint32_t MODECTRL;
  volatile uint32_t RESERVED_F04[39];
  volatile uint32_t TAGSET;
  volatile uint32_t TAGCLEAR;
  volatile uint32_t RESERVED_FA8[2];
  volatile uint32_t LOCKACCESS;
  volatile uint32_t LOCKSTAT;
  volatile uint32_t AUTHSTAT;
  volatile uint32_t DEVICEARCH;
  volatile uint32_t RESERVED_FC0[2];
  volatile uint32_t DEVICECFG;
  volatile uint32_t DEVICETYPID;
  volatile uint32_t PERIPHID4;
  volatile uint32_t PERIPHID5;
  volatile uint32_t PERIPHID6;
  volatile uint32_t PERIPHID7;
  volatile uint32_t PERIPHID0;
  volatile uint32_t PERIPHID1;
  volatile uint32_t PERIPHID2;
  volatile uint32_t PERIPHID3;
  volatile uint32_t COMPID0;
  volatile uint32_t COMPID1;
  volatile uint32_t COMPID2;
  volatile uint32_t COMPID3;
} zl_mtb0_t;

#define ZL_MTB0 ((zl_mtb0_t *)0xF0000000u)
#define ZL_MTB1 ((zl_mtb0_t *)0xF1000000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t RESERVED_4[7];
  volatile uint32_t COMP0;
  volatile uint32_t MASK0;
  volatile uint32_t FCT0;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t COMP1;
  volatile uint32_t MASK1;
  volatile uint32_t FCT1;
  volatile uint32_t RESERVED_3C[113];
  volatile uint32_t TBCTRL;
  volatile uint32_t RESERVED_204[881];
  volatile uint32_t DEVICECFG;
  volatile uint32_t DEVICETYPID;
  volatile uint32_t PERIPHID4;
  volatile uint32_t PERIPHID5;
  volatile uint32_t PERIPHID6;
  volatile uint32_t PERIPHID7;
  volatile uint32_t PERIPHID0;
  volatile uint32_t PERIPHID1;
  volatile uint32_t PERIPHID2;
  volatile uint32_t PERIPHID3;
  volatile uint32_t COMPID0;
  volatile uint32_t COMPID1;
  volatile uint32_t COMPID2;
  volatile uint32_t COMPID3;
} zl_mtb0_dwt_t;

#define ZL_MTB0_DWT ((zl_mtb0_dwt_t *)0xF0001000u)
typedef struct {
  volatile uint32_t ENTRY0;
  volatile uint32_t ENTRY1;
  volatile uint32_t ENTRY2;
  volatile uint32_t ENTRY3;
  volatile uint32_t TABLEMARK;
  volatile uint32_t RESERVED_14[1006];
  volatile uint32_t SYSACCESS;
  volatile uint32_t PERIPHID4;
  volatile uint32_t PERIPHID5;
  volatile uint32_t PERIPHID6;
  volatile uint32_t PERIPHID7;
  volatile uint32_t PERIPHID0;
  volatile uint32_t PERIPHID1;
  volatile uint32_t PERIPHID2;
  volatile uint32_t PERIPHID3;
  volatile uint32_t COMPID0;
  volatile uint32_t COMPID1;
  volatile uint32_t COMPID2;
  volatile uint32_t COMPID3;
} zl_mtb0_rom_t;

#define ZL_MTB0_ROM ((zl_mtb0_rom_t *)0xF0002000u)
typedef struct {
  volatile uint32_t RESERVED_0[3];
  volatile uint32_t PLACR;
  volatile uint32_t RESERVED_10[12];
  volatile uint32_t CPO;
} zl_mcm0_t;

/* MCM0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PLASC@0x8(16 位)、PLAMC@0xA(16 位)
 */
#define ZL_MCM0 ((zl_mcm0_t *)0xF0003000u)
#define ZL_MCM1 ((zl_mcm0_t *)0xF1003000u)
typedef struct {
  volatile uint32_t DEND;
  volatile uint32_t DSOR;
  volatile uint32_t CSR;
  volatile uint32_t RES;
  volatile uint32_t RCND;
} zl_mmdvsq0_t;

#define ZL_MMDVSQ0 ((zl_mmdvsq0_t *)0xF0004000u)
#define ZL_MMDVSQ1 ((zl_mmdvsq0_t *)0xF1004000u)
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
} zl_cau0_t;

#define ZL_CAU0 ((zl_cau0_t *)0xF0005000u)
#define ZL_FGPIOA ((zl_gpioa_t *)0xF8000000u)
#define ZL_FGPIOM ((zl_gpioa_t *)0xF9000000u)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */
#define ZL_PORT_M 12u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
