/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：GD32VF103（CPU CM3，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t STAT;
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t SAMPT0;
  volatile uint32_t SAMPT1;
  volatile uint32_t IOFF0;
  volatile uint32_t IOFF1;
  volatile uint32_t IOFF2;
  volatile uint32_t IOFF3;
  volatile uint32_t WDHT;
  volatile uint32_t WDLT;
  volatile uint32_t RSQ0;
  volatile uint32_t RSQ1;
  volatile uint32_t RSQ2;
  volatile uint32_t ISQ;
  volatile uint32_t IDATA0;
  volatile uint32_t IDATA1;
  volatile uint32_t IDATA2;
  volatile uint32_t IDATA3;
  volatile uint32_t RDATA;
  volatile uint32_t RESERVED_50[12];
  volatile uint32_t OVSAMPCTL;
} zl_adc0_t;

#define ZL_ADC0 ((zl_adc0_t *)0x40012400u)
typedef struct {
  volatile uint32_t STAT;
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t SAMPT0;
  volatile uint32_t SAMPT1;
  volatile uint32_t IOFF0;
  volatile uint32_t IOFF1;
  volatile uint32_t IOFF2;
  volatile uint32_t IOFF3;
  volatile uint32_t WDHT;
  volatile uint32_t WDLT;
  volatile uint32_t RSQ0;
  volatile uint32_t RSQ1;
  volatile uint32_t RSQ2;
  volatile uint32_t ISQ;
  volatile uint32_t IDATA0;
  volatile uint32_t IDATA1;
  volatile uint32_t IDATA2;
  volatile uint32_t IDATA3;
  volatile uint32_t RDATA;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x40012800u)
typedef struct {
  volatile uint32_t EC;
  volatile uint32_t PCF0;
  volatile uint32_t EXTISS0;
  volatile uint32_t EXTISS1;
  volatile uint32_t EXTISS2;
  volatile uint32_t EXTISS3;
  volatile uint32_t RESERVED_18;
  volatile uint32_t PCF1;
} zl_afio_t;

#define ZL_AFIO ((zl_afio_t *)0x40010000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_bkp_t;

/* BKP：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DATA0@0x4(16 位)、DATA1@0x8(16 位)、DATA2@0xC(16 位)、DATA3@0x10(16 位)、DATA4@0x14(16 位)、DATA5@0x18(16 位)、DATA6@0x1C(16 位)、DATA7@0x20(16 位)、DATA8@0x24(16 位)、DATA9@0x28(16 位)、OCTL@0x2C(16 位)、TPCTL@0x30(16 位)、TPCS@0x34(16 位)、DATA10@0x40(16 位)、DATA11@0x44(16 位)、DATA12@0x48(16 位)、DATA13@0x4C(16 位)、DATA14@0x50(16 位)、DATA15@0x54(16 位)、DATA16@0x58(16 位)、DATA17@0x5C(16 位)、DATA18@0x60(16 位)、DATA19@0x64(16 位)、DATA20@0x68(16 位)、DATA21@0x6C(16 位)、DATA22@0x70(16 位)、DATA23@0x74(16 位)、DATA24@0x78(16 位)、DATA25@0x7C(16 位)、DATA26@0x80(16 位)、DATA27@0x84(16 位)、DATA28@0x88(16 位)、DATA29@0x8C(16 位)、DATA30@0x90(16 位)、DATA31@0x94(16 位)、DATA32@0x98(16 位)、DATA33@0x9C(16 位)、DATA34@0xA0(16 位)、DATA35@0xA4(16 位)、DATA36@0xA8(16 位)、DATA37@0xAC(16 位)、DATA38@0xB0(16 位)、DATA39@0xB4(16 位)、DATA40@0xB8(16 位)、DATA41@0xBC(16 位)
 */
#define ZL_BKP ((zl_bkp_t *)0x40006C00u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t STAT;
  volatile uint32_t TSTAT;
  volatile uint32_t RFIFO0;
  volatile uint32_t RFIFO1;
  volatile uint32_t INTEN;
  volatile uint32_t ERR;
  volatile uint32_t BT;
  volatile uint32_t RESERVED_20[88];
  volatile uint32_t TMI0;
  volatile uint32_t TMP0;
  volatile uint32_t TMDATA00;
  volatile uint32_t TMDATA10;
  volatile uint32_t TMI1;
  volatile uint32_t TMP1;
  volatile uint32_t TMDATA01;
  volatile uint32_t TMDATA11;
  volatile uint32_t TMI2;
  volatile uint32_t TMP2;
  volatile uint32_t TMDATA02;
  volatile uint32_t TMDATA12;
  volatile uint32_t RFIFOMI0;
  volatile uint32_t RFIFOMP0;
  volatile uint32_t RFIFOMDATA00;
  volatile uint32_t RFIFOMDATA10;
  volatile uint32_t RFIFOMI1;
  volatile uint32_t RFIFOMP1;
  volatile uint32_t RFIFOMDATA01;
  volatile uint32_t RFIFOMDATA11;
  volatile uint32_t RESERVED_1D0[12];
  volatile uint32_t FCTL;
  volatile uint32_t FMCFG;
  volatile uint32_t RESERVED_208;
  volatile uint32_t FSCFG;
  volatile uint32_t RESERVED_210;
  volatile uint32_t FAFIFO;
  volatile uint32_t RESERVED_218;
  volatile uint32_t FW;
  volatile uint32_t RESERVED_220[8];
  volatile uint32_t F0DATA0;
  volatile uint32_t F0DATA1;
  volatile uint32_t F1DATA0;
  volatile uint32_t F1DATA1;
  volatile uint32_t F2DATA0;
  volatile uint32_t F2DATA1;
  volatile uint32_t F3DATA0;
  volatile uint32_t F3DATA1;
  volatile uint32_t F4DATA0;
  volatile uint32_t F4DATA1;
  volatile uint32_t F5DATA0;
  volatile uint32_t F5DATA1;
  volatile uint32_t F6DATA0;
  volatile uint32_t F6DATA1;
  volatile uint32_t F7DATA0;
  volatile uint32_t F7DATA1;
  volatile uint32_t F8DATA0;
  volatile uint32_t F8DATA1;
  volatile uint32_t F9DATA0;
  volatile uint32_t F9DATA1;
  volatile uint32_t F10DATA0;
  volatile uint32_t F10DATA1;
  volatile uint32_t F11DATA0;
  volatile uint32_t F11DATA1;
  volatile uint32_t F12DATA0;
  volatile uint32_t F12DATA1;
  volatile uint32_t F13DATA0;
  volatile uint32_t F13DATA1;
  volatile uint32_t F14DATA0;
  volatile uint32_t F14DATA1;
  volatile uint32_t F15DATA0;
  volatile uint32_t F15DATA1;
  volatile uint32_t F16DATA0;
  volatile uint32_t F16DATA1;
  volatile uint32_t F17DATA0;
  volatile uint32_t F17DATA1;
  volatile uint32_t F18DATA0;
  volatile uint32_t F18DATA1;
  volatile uint32_t F19DATA0;
  volatile uint32_t F19DATA1;
  volatile uint32_t F20DATA0;
  volatile uint32_t F20DATA1;
  volatile uint32_t F21DATA0;
  volatile uint32_t F21DATA1;
  volatile uint32_t F22DATA0;
  volatile uint32_t F22DATA1;
  volatile uint32_t F23DATA0;
  volatile uint32_t F23DATA1;
  volatile uint32_t F24DATA0;
  volatile uint32_t F24DATA1;
  volatile uint32_t F25DATA0;
  volatile uint32_t F25DATA1;
  volatile uint32_t F26DATA0;
  volatile uint32_t F26DATA1;
  volatile uint32_t F27DATA0;
  volatile uint32_t F27DATA1;
} zl_can0_t;

#define ZL_CAN0 ((zl_can0_t *)0x40006400u)
#define ZL_CAN1 ((zl_can0_t *)0x40006800u)
typedef struct {
  volatile uint32_t DATA;
  volatile uint32_t FDATA;
  volatile uint32_t CTL;
} zl_crc_t;

#define ZL_CRC ((zl_crc_t *)0x40023000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t SWT;
  volatile uint32_t DAC0_R12DH;
  volatile uint32_t DAC0_L12DH;
  volatile uint32_t DAC0_R8DH;
  volatile uint32_t DAC1_R12DH;
  volatile uint32_t DAC1_L12DH;
  volatile uint32_t DAC1_R8DH;
  volatile uint32_t DACC_R12DH;
  volatile uint32_t DACC_L12DH;
  volatile uint32_t DACC_R8DH;
  volatile uint32_t DAC0_DO;
  volatile uint32_t DAC1_DO;
} zl_dac_t;

#define ZL_DAC ((zl_dac_t *)0x40007400u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t CTL;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0xE0042000u)
typedef struct {
  volatile uint32_t INTF;
  volatile uint32_t INTC;
  volatile uint32_t CH0CTL;
  volatile uint32_t CH0CNT;
  volatile uint32_t CH0PADDR;
  volatile uint32_t CH0MADDR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t CH1CTL;
  volatile uint32_t CH1CNT;
  volatile uint32_t CH1PADDR;
  volatile uint32_t CH1MADDR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t CH2CTL;
  volatile uint32_t CH2CNT;
  volatile uint32_t CH2PADDR;
  volatile uint32_t CH2MADDR;
  volatile uint32_t RESERVED_40;
  volatile uint32_t CH3CTL;
  volatile uint32_t CH3CNT;
  volatile uint32_t CH3PADDR;
  volatile uint32_t CH3MADDR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t CH4CTL;
  volatile uint32_t CH4CNT;
  volatile uint32_t CH4PADDR;
  volatile uint32_t CH4MADDR;
  volatile uint32_t RESERVED_68;
  volatile uint32_t CH5CTL;
  volatile uint32_t CH5CNT;
  volatile uint32_t CH5PADDR;
  volatile uint32_t CH5MADDR;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t CH6CTL;
  volatile uint32_t CH6CNT;
  volatile uint32_t CH6PADDR;
  volatile uint32_t CH6MADDR;
} zl_dma0_t;

#define ZL_DMA0 ((zl_dma0_t *)0x40020000u)
typedef struct {
  volatile uint32_t INTF;
  volatile uint32_t INTC;
  volatile uint32_t CH0CTL;
  volatile uint32_t CH0CNT;
  volatile uint32_t CH0PADDR;
  volatile uint32_t CH0MADDR;
  volatile uint32_t RESERVED_18;
  volatile uint32_t CH1CTL;
  volatile uint32_t CH1CNT;
  volatile uint32_t CH1PADDR;
  volatile uint32_t CH1MADDR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t CH2CTL;
  volatile uint32_t CH2CNT;
  volatile uint32_t CH2PADDR;
  volatile uint32_t CH2MADDR;
  volatile uint32_t RESERVED_40;
  volatile uint32_t CH3CTL;
  volatile uint32_t CH3CNT;
  volatile uint32_t CH3PADDR;
  volatile uint32_t CH3MADDR;
  volatile uint32_t RESERVED_54;
  volatile uint32_t CH4CTL;
  volatile uint32_t CH4CNT;
  volatile uint32_t CH4PADDR;
  volatile uint32_t CH4MADDR;
} zl_dma1_t;

#define ZL_DMA1 ((zl_dma1_t *)0x40020000u)
typedef struct {
  volatile uint32_t SNCTL0;
  volatile uint32_t SNTCFG0;
  volatile uint32_t SNCTL1;
} zl_exmc_t;

#define ZL_EXMC ((zl_exmc_t *)0xA0000000u)
typedef struct {
  volatile uint32_t INTEN;
  volatile uint32_t EVEN;
  volatile uint32_t RTEN;
  volatile uint32_t FTEN;
  volatile uint32_t SWIEV;
  volatile uint32_t PD;
} zl_exti_t;

#define ZL_EXTI ((zl_exti_t *)0x40010400u)
typedef struct {
  volatile uint32_t WS;
  volatile uint32_t KEY0;
  volatile uint32_t OBKEY;
  volatile uint32_t STAT0;
  volatile uint32_t CTL0;
  volatile uint32_t ADDR0;
  volatile uint32_t RESERVED_18;
  volatile uint32_t OBSTAT;
  volatile uint32_t WP;
  volatile uint32_t RESERVED_24[55];
  volatile uint32_t PID;
} zl_fmc_t;

#define ZL_FMC ((zl_fmc_t *)0x40022000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t PSC;
  volatile uint32_t RLD;
  volatile uint32_t STAT;
} zl_fwdgt_t;

#define ZL_FWDGT ((zl_fwdgt_t *)0x40003000u)
typedef struct {
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t ISTAT;
  volatile uint32_t OCTL;
  volatile uint32_t BOP;
  volatile uint32_t BC;
  volatile uint32_t LOCK;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40010800u)
#define ZL_GPIOB ((zl_gpioa_t *)0x40010C00u)
#define ZL_GPIOC ((zl_gpioa_t *)0x40011000u)
#define ZL_GPIOD ((zl_gpioa_t *)0x40011400u)
#define ZL_GPIOE ((zl_gpioa_t *)0x40011800u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_i2c0_t;

/* I2C0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTL0@0x0(16 位)、CTL1@0x4(16 位)、SADDR0@0x8(16 位)、SADDR1@0xC(16 位)、DATA@0x10(16 位)、STAT0@0x14(16 位)、STAT1@0x18(16 位)、CKCFG@0x1C(16 位)、RT@0x20(16 位)
 */
#define ZL_I2C0 ((zl_i2c0_t *)0x40005400u)
#define ZL_I2C1 ((zl_i2c0_t *)0x40005800u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CLICINFO;
} zl_eclic_t;

/* ECLIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CLICCFG@0x0(8 位)、MTH@0xB(8 位)、CLICINTIP_0@0x1000(8 位)、CLICINTIE_0@0x1001(8 位)、CLICINTATTR_0@0x1002(8 位)、CLICINTCTL_0@0x1003(8 位)、CLICINTIP_1@0x1004(8 位)、CLICINTIE_1@0x1005(8 位)、CLICINTATTR_1@0x1006(8 位)、CLICINTCTL_1@0x1007(8 位)、CLICINTIP_2@0x1008(8 位)、CLICINTIE_2@0x1009(8 位)、CLICINTATTR_2@0x100A(8 位)、CLICINTCTL_2@0x100B(8 位)、CLICINTIP_3@0x100C(8 位)、CLICINTIE_3@0x100D(8 位)、CLICINTATTR_3@0x100E(8 位)、CLICINTCTL_3@0x100F(8 位)、CLICINTIP_4@0x1010(8 位)、CLICINTIE_4@0x1011(8 位)、CLICINTATTR_4@0x1012(8 位)、CLICINTCTL_4@0x1013(8 位)、CLICINTIP_5@0x1014(8 位)、CLICINTIE_5@0x1015(8 位)、CLICINTATTR_5@0x1016(8 位)、CLICINTCTL_5@0x1017(8 位)、CLICINTIP_6@0x1018(8 位)、CLICINTIE_6@0x1019(8 位)、CLICINTATTR_6@0x101A(8 位)、CLICINTCTL_6@0x101B(8 位)、CLICINTIP_7@0x101C(8 位)、CLICINTIE_7@0x101D(8 位)、CLICINTATTR_7@0x101E(8 位)、CLICINTCTL_7@0x101F(8 位)、CLICINTIP_8@0x1020(8 位)、CLICINTIE_8@0x1021(8 位)、CLICINTATTR_8@0x1022(8 位)、CLICINTCTL_8@0x1023(8 位)、CLICINTIP_9@0x1024(8 位)、CLICINTIE_9@0x1025(8 位)、CLICINTATTR_9@0x1026(8 位)、CLICINTCTL_9@0x1027(8 位)、CLICINTIP_10@0x1028(8 位)、CLICINTIE_10@0x1029(8 位)、CLICINTATTR_10@0x102A(8 位)、CLICINTCTL_10@0x102B(8 位)、CLICINTIP_11@0x102C(8 位)、CLICINTIE_11@0x102D(8 位)、CLICINTATTR_11@0x102E(8 位)、CLICINTCTL_11@0x102F(8 位)、CLICINTIP_12@0x1030(8 位)、CLICINTIE_12@0x1031(8 位)、CLICINTATTR_12@0x1032(8 位)、CLICINTCTL_12@0x1033(8 位)、CLICINTIP_13@0x1034(8 位)、CLICINTIE_13@0x1035(8 位)、CLICINTATTR_13@0x1036(8 位)、CLICINTCTL_13@0x1037(8 位)、CLICINTIP_14@0x1038(8 位)、CLICINTIE_14@0x1039(8 位)、CLICINTATTR_14@0x103A(8 位)、CLICINTCTL_14@0x103B(8 位)、CLICINTIP_15@0x103C(8 位)、CLICINTIE_15@0x103D(8 位)、CLICINTATTR_15@0x103E(8 位)、CLICINTCTL_15@0x103F(8 位)、CLICINTIP_16@0x1040(8 位)、CLICINTIE_16@0x1041(8 位)、CLICINTATTR_16@0x1042(8 位)、CLICINTCTL_16@0x1043(8 位)、CLICINTIP_17@0x1044(8 位)、CLICINTIE_17@0x1045(8 位)、CLICINTATTR_17@0x1046(8 位)、CLICINTCTL_17@0x1047(8 位)、CLICINTIP_18@0x1048(8 位)、CLICINTIE_18@0x1049(8 位)、CLICINTATTR_18@0x104A(8 位)、CLICINTCTL_18@0x104B(8 位)、CLICINTIP_19@0x104C(8 位)、CLICINTIE_19@0x104D(8 位)、CLICINTATTR_19@0x104E(8 位)、CLICINTCTL_19@0x104F(8 位)、CLICINTIP_20@0x1050(8 位)、CLICINTIE_20@0x1051(8 位)、CLICINTATTR_20@0x1052(8 位)、CLICINTCTL_20@0x1053(8 位)、CLICINTIP_21@0x1054(8 位)、CLICINTIE_21@0x1055(8 位)、CLICINTATTR_21@0x1056(8 位)、CLICINTCTL_21@0x1057(8 位)、CLICINTIP_22@0x1058(8 位)、CLICINTIE_22@0x1059(8 位)、CLICINTATTR_22@0x105A(8 位)、CLICINTCTL_22@0x105B(8 位)、CLICINTIP_23@0x105C(8 位)、CLICINTIE_23@0x105D(8 位)、CLICINTATTR_23@0x105E(8 位)、CLICINTCTL_23@0x105F(8 位)、CLICINTIP_24@0x1060(8 位)、CLICINTIE_24@0x1061(8 位)、CLICINTATTR_24@0x1062(8 位)、CLICINTCTL_24@0x1063(8 位)、CLICINTIP_25@0x1064(8 位)、CLICINTIE_25@0x1065(8 位)、CLICINTATTR_25@0x1066(8 位)、CLICINTCTL_25@0x1067(8 位)、CLICINTIP_26@0x1068(8 位)、CLICINTIE_26@0x1069(8 位)、CLICINTATTR_26@0x106A(8 位)、CLICINTCTL_26@0x106B(8 位)、CLICINTIP_27@0x106C(8 位)、CLICINTIE_27@0x106D(8 位)、CLICINTATTR_27@0x106E(8 位)、CLICINTCTL_27@0x106F(8 位)、CLICINTIP_28@0x1070(8 位)、CLICINTIE_28@0x1071(8 位)、CLICINTATTR_28@0x1072(8 位)、CLICINTCTL_28@0x1073(8 位)、CLICINTIP_29@0x1074(8 位)、CLICINTIE_29@0x1075(8 位)、CLICINTATTR_29@0x1076(8 位)、CLICINTCTL_29@0x1077(8 位)、CLICINTIP_30@0x1078(8 位)、CLICINTIE_30@0x1079(8 位)、CLICINTATTR_30@0x107A(8 位)、CLICINTCTL_30@0x107B(8 位)、CLICINTIP_31@0x107C(8 位)、CLICINTIE_31@0x107D(8 位)、CLICINTATTR_31@0x107E(8 位)、CLICINTCTL_31@0x107F(8 位)、CLICINTIP_32@0x1080(8 位)、CLICINTIE_32@0x1081(8 位)、CLICINTATTR_32@0x1082(8 位)、CLICINTCTL_32@0x1083(8 位)、CLICINTIP_33@0x1084(8 位)、CLICINTIE_33@0x1085(8 位)、CLICINTATTR_33@0x1086(8 位)、CLICINTCTL_33@0x1087(8 位)、CLICINTIP_34@0x1088(8 位)、CLICINTIE_34@0x1089(8 位)、CLICINTATTR_34@0x108A(8 位)、CLICINTCTL_34@0x108B(8 位)、CLICINTIP_35@0x108C(8 位)、CLICINTIE_35@0x108D(8 位)、CLICINTATTR_35@0x108E(8 位)、CLICINTCTL_35@0x108F(8 位)、CLICINTIP_36@0x1090(8 位)、CLICINTIE_36@0x1091(8 位)、CLICINTATTR_36@0x1092(8 位)、CLICINTCTL_36@0x1093(8 位)、CLICINTIP_37@0x1094(8 位)、CLICINTIE_37@0x1095(8 位)、CLICINTATTR_37@0x1096(8 位)、CLICINTCTL_37@0x1097(8 位)、CLICINTIP_38@0x1098(8 位)、CLICINTIE_38@0x1099(8 位)、CLICINTATTR_38@0x109A(8 位)、CLICINTCTL_38@0x109B(8 位)、CLICINTIP_39@0x109C(8 位)、CLICINTIE_39@0x109D(8 位)、CLICINTATTR_39@0x109E(8 位)、CLICINTCTL_39@0x109F(8 位)、CLICINTIP_40@0x10A0(8 位)、CLICINTIE_40@0x10A1(8 位)、CLICINTATTR_40@0x10A2(8 位)、CLICINTCTL_40@0x10A3(8 位)、CLICINTIP_41@0x10A4(8 位)、CLICINTIE_41@0x10A5(8 位)、CLICINTATTR_41@0x10A6(8 位)、CLICINTCTL_41@0x10A7(8 位)、CLICINTIP_42@0x10A8(8 位)、CLICINTIE_42@0x10A9(8 位)、CLICINTATTR_42@0x10AA(8 位)、CLICINTCTL_42@0x10AB(8 位)、CLICINTIP_43@0x10AC(8 位)、CLICINTIE_43@0x10AD(8 位)、CLICINTATTR_43@0x10AE(8 位)、CLICINTCTL_43@0x10AF(8 位)、CLICINTIP_44@0x10B0(8 位)、CLICINTIE_44@0x10B1(8 位)、CLICINTATTR_44@0x10B2(8 位)、CLICINTCTL_44@0x10B3(8 位)、CLICINTIP_45@0x10B4(8 位)、CLICINTIE_45@0x10B5(8 位)、CLICINTATTR_45@0x10B6(8 位)、CLICINTCTL_45@0x10B7(8 位)、CLICINTIP_46@0x10B8(8 位)、CLICINTIE_46@0x10B9(8 位)、CLICINTATTR_46@0x10BA(8 位)、CLICINTCTL_46@0x10BB(8 位)、CLICINTIP_47@0x10BC(8 位)、CLICINTIE_47@0x10BD(8 位)、CLICINTATTR_47@0x10BE(8 位)、CLICINTCTL_47@0x10BF(8 位)、CLICINTIP_48@0x10C0(8 位)、CLICINTIE_48@0x10C1(8 位)、CLICINTATTR_48@0x10C2(8 位)、CLICINTCTL_48@0x10C3(8 位)、CLICINTIP_49@0x10C4(8 位)、CLICINTIE_49@0x10C5(8 位)、CLICINTATTR_49@0x10C6(8 位)、CLICINTCTL_49@0x10C7(8 位)、CLICINTIP_50@0x10C8(8 位)、CLICINTIE_50@0x10C9(8 位)、CLICINTATTR_50@0x10CA(8 位)、CLICINTCTL_50@0x10CB(8 位)、CLICINTIP_51@0x10CC(8 位)、CLICINTIE_51@0x10CD(8 位)、CLICINTATTR_51@0x10CE(8 位)、CLICINTCTL_51@0x10CF(8 位)、CLICINTIP_52@0x10D0(8 位)、CLICINTIE_52@0x10D1(8 位)、CLICINTATTR_52@0x10D2(8 位)、CLICINTCTL_52@0x10D3(8 位)、CLICINTIP_53@0x10D4(8 位)、CLICINTIE_53@0x10D5(8 位)、CLICINTATTR_53@0x10D6(8 位)、CLICINTCTL_53@0x10D7(8 位)、CLICINTIP_54@0x10D8(8 位)、CLICINTIE_54@0x10D9(8 位)、CLICINTATTR_54@0x10DA(8 位)、CLICINTCTL_54@0x10DB(8 位)、CLICINTIP_55@0x10DC(8 位)、CLICINTIE_55@0x10DD(8 位)、CLICINTATTR_55@0x10DE(8 位)、CLICINTCTL_55@0x10DF(8 位)、CLICINTIP_56@0x10E0(8 位)、CLICINTIE_56@0x10E1(8 位)、CLICINTATTR_56@0x10E2(8 位)、CLICINTCTL_56@0x10E3(8 位)、CLICINTIP_57@0x10E4(8 位)、CLICINTIE_57@0x10E5(8 位)、CLICINTATTR_57@0x10E6(8 位)、CLICINTCTL_57@0x10E7(8 位)、CLICINTIP_58@0x10E8(8 位)、CLICINTIE_58@0x10E9(8 位)、CLICINTATTR_58@0x10EA(8 位)、CLICINTCTL_58@0x10EB(8 位)、CLICINTIP_59@0x10EC(8 位)、CLICINTIE_59@0x10ED(8 位)、CLICINTATTR_59@0x10EE(8 位)、CLICINTCTL_59@0x10EF(8 位)、CLICINTIP_60@0x10F0(8 位)、CLICINTIE_60@0x10F1(8 位)、CLICINTATTR_60@0x10F2(8 位)、CLICINTCTL_60@0x10F3(8 位)、CLICINTIP_61@0x10F4(8 位)、CLICINTIE_61@0x10F5(8 位)、CLICINTATTR_61@0x10F6(8 位)、CLICINTCTL_61@0x10F7(8 位)、CLICINTIP_62@0x10F8(8 位)、CLICINTIE_62@0x10F9(8 位)、CLICINTATTR_62@0x10FA(8 位)、CLICINTCTL_62@0x10FB(8 位)、CLICINTIP_63@0x10FC(8 位)、CLICINTIE_63@0x10FD(8 位)、CLICINTATTR_63@0x10FE(8 位)、CLICINTCTL_63@0x10FF(8 位)、CLICINTIP_64@0x1100(8 位)、CLICINTIE_64@0x1101(8 位)、CLICINTATTR_64@0x1102(8 位)、CLICINTCTL_64@0x1103(8 位)、CLICINTIP_65@0x1104(8 位)、CLICINTIE_65@0x1105(8 位)、CLICINTATTR_65@0x1106(8 位)、CLICINTCTL_65@0x1107(8 位)、CLICINTIP_66@0x1108(8 位)、CLICINTIE_66@0x1109(8 位)、CLICINTATTR_66@0x110A(8 位)、CLICINTCTL_66@0x110B(8 位)、CLICINTIP_67@0x110C(8 位)、CLICINTIE_67@0x110D(8 位)、CLICINTATTR_67@0x110E(8 位)、CLICINTCTL_67@0x110F(8 位)、CLICINTIP_68@0x1110(8 位)、CLICINTIE_68@0x1111(8 位)、CLICINTATTR_68@0x1112(8 位)、CLICINTCTL_68@0x1113(8 位)、CLICINTIP_69@0x1114(8 位)、CLICINTIE_69@0x1115(8 位)、CLICINTATTR_69@0x1116(8 位)、CLICINTCTL_69@0x1117(8 位)、CLICINTIP_70@0x1118(8 位)、CLICINTIE_70@0x1119(8 位)、CLICINTATTR_70@0x111A(8 位)、CLICINTCTL_70@0x111B(8 位)、CLICINTIP_71@0x111C(8 位)、CLICINTIE_71@0x111D(8 位)、CLICINTATTR_71@0x111E(8 位)、CLICINTCTL_71@0x111F(8 位)、CLICINTIP_72@0x1120(8 位)、CLICINTIE_72@0x1121(8 位)、CLICINTATTR_72@0x1122(8 位)、CLICINTCTL_72@0x1123(8 位)、CLICINTIP_73@0x1124(8 位)、CLICINTIE_73@0x1125(8 位)、CLICINTATTR_73@0x1126(8 位)、CLICINTCTL_73@0x1127(8 位)、CLICINTIP_74@0x1128(8 位)、CLICINTIE_74@0x1129(8 位)、CLICINTATTR_74@0x112A(8 位)、CLICINTCTL_74@0x112B(8 位)、CLICINTIP_75@0x112C(8 位)、CLICINTIE_75@0x112D(8 位)、CLICINTATTR_75@0x112E(8 位)、CLICINTCTL_75@0x112F(8 位)、CLICINTIP_76@0x1130(8 位)、CLICINTIE_76@0x1131(8 位)、CLICINTATTR_76@0x1132(8 位)、CLICINTCTL_76@0x1133(8 位)、CLICINTIP_77@0x1134(8 位)、CLICINTIE_77@0x1135(8 位)、CLICINTATTR_77@0x1136(8 位)、CLICINTCTL_77@0x1137(8 位)、CLICINTIP_78@0x1138(8 位)、CLICINTIE_78@0x1139(8 位)、CLICINTATTR_78@0x113A(8 位)、CLICINTCTL_78@0x113B(8 位)、CLICINTIP_79@0x113C(8 位)、CLICINTIE_79@0x113D(8 位)、CLICINTATTR_79@0x113E(8 位)、CLICINTCTL_79@0x113F(8 位)、CLICINTIP_80@0x1140(8 位)、CLICINTIE_80@0x1141(8 位)、CLICINTATTR_80@0x1142(8 位)、CLICINTCTL_80@0x1143(8 位)、CLICINTIP_81@0x1144(8 位)、CLICINTIE_81@0x1145(8 位)、CLICINTATTR_81@0x1146(8 位)、CLICINTCTL_81@0x1147(8 位)、CLICINTIP_82@0x1148(8 位)、CLICINTIE_82@0x1149(8 位)、CLICINTATTR_82@0x114A(8 位)、CLICINTCTL_82@0x114B(8 位)、CLICINTIP_83@0x114C(8 位)、CLICINTIE_83@0x114D(8 位)、CLICINTATTR_83@0x114E(8 位)、CLICINTCTL_83@0x114F(8 位)、CLICINTIP_84@0x1150(8 位)、CLICINTIE_84@0x1151(8 位)、CLICINTATTR_84@0x1152(8 位)、CLICINTCTL_84@0x1153(8 位)、CLICINTIE_85@0x1155(8 位)、CLICINTATTR_85@0x1156(8 位)、CLICINTCTL_85@0x1157(8 位)、CLICINTIP_85@0x1158(8 位)、CLICINTIE_86@0x1159(8 位)、CLICINTATTR_86@0x115A(8 位)、CLICINTCTL_86@0x115B(8 位)、CLICINTIP_86@0x115C(8 位)
 */
#define ZL_ECLIC ((zl_eclic_t *)0xD2000000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t CS;
} zl_pmu_t;

#define ZL_PMU ((zl_pmu_t *)0x40007000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t CFG0;
  volatile uint32_t INT;
  volatile uint32_t APB2RST;
  volatile uint32_t APB1RST;
  volatile uint32_t AHBEN;
  volatile uint32_t APB2EN;
  volatile uint32_t APB1EN;
  volatile uint32_t BDCTL;
  volatile uint32_t RSTSCK;
  volatile uint32_t AHBRST;
  volatile uint32_t CFG1;
  volatile uint32_t RESERVED_30;
  volatile uint32_t DSV;
} zl_rcu_t;

#define ZL_RCU ((zl_rcu_t *)0x40021000u)
typedef struct {
  volatile uint32_t INTEN;
  volatile uint32_t CTL;
  volatile uint32_t PSCH;
  volatile uint32_t PSCL;
  volatile uint32_t DIVH;
  volatile uint32_t DIVL;
  volatile uint32_t CNTH;
  volatile uint32_t CNTL;
  volatile uint32_t ALRMH;
  volatile uint32_t ALRML;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x40002800u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTL0@0x0(16 位)、CTL1@0x4(16 位)、STAT@0x8(16 位)、DATA@0xC(16 位)、CRCPOLY@0x10(16 位)、RCRC@0x14(16 位)、TCRC@0x18(16 位)、I2SCTL@0x1C(16 位)、I2SPSC@0x20(16 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x40013000u)
#define ZL_SPI1 ((zl_spi0_t *)0x40003800u)
#define ZL_SPI2 ((zl_spi0_t *)0x40003C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_timer0_t;

/* TIMER0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTL0@0x0(16 位)、CTL1@0x4(16 位)、SMCFG@0x8(16 位)、DMAINTEN@0xC(16 位)、INTF@0x10(16 位)、SWEVG@0x14(16 位)、CHCTL0_Output@0x18(16 位)、CHCTL0_Input@0x18(16 位)、CHCTL1_Output@0x1C(16 位)、CHCTL1_Input@0x1C(16 位)、CHCTL2@0x20(16 位)、CNT@0x24(16 位)、PSC@0x28(16 位)、CAR@0x2C(16 位)、CREP@0x30(16 位)、CH0CV@0x34(16 位)、CH1CV@0x38(16 位)、CH2CV@0x3C(16 位)、CH3CV@0x40(16 位)、CCHP@0x44(16 位)、DMACFG@0x48(16 位)、DMATB@0x4C(16 位)
 */
#define ZL_TIMER0 ((zl_timer0_t *)0x40012C00u)
typedef struct {
  volatile uint32_t RESERVED_0[13];
  volatile uint32_t CH0CV;
  volatile uint32_t CH1CV;
  volatile uint32_t CH2CV;
  volatile uint32_t CH3CV;
  volatile uint32_t RESERVED_44[2];
  volatile uint32_t DMATB;
} zl_timer1_t;

/* TIMER1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTL0@0x0(16 位)、CTL1@0x4(16 位)、SMCFG@0x8(16 位)、DMAINTEN@0xC(16 位)、INTF@0x10(16 位)、SWEVG@0x14(16 位)、CHCTL0_Output@0x18(16 位)、CHCTL0_Input@0x18(16 位)、CHCTL1_Output@0x1C(16 位)、CHCTL1_Input@0x1C(16 位)、CHCTL2@0x20(16 位)、CNT@0x24(16 位)、PSC@0x28(16 位)、CAR@0x2C(16 位)、DMACFG@0x48(16 位)
 */
#define ZL_TIMER1 ((zl_timer1_t *)0x40000000u)
#define ZL_TIMER2 ((zl_timer1_t *)0x40000400u)
#define ZL_TIMER3 ((zl_timer1_t *)0x40000800u)
#define ZL_TIMER4 ((zl_timer1_t *)0x40000C00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_timer5_t;

/* TIMER5：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTL0@0x0(16 位)、CTL1@0x4(16 位)、DMAINTEN@0xC(16 位)、INTF@0x10(16 位)、SWEVG@0x14(16 位)、CNT@0x24(16 位)、PSC@0x28(16 位)、CAR@0x2C(16 位)
 */
#define ZL_TIMER5 ((zl_timer5_t *)0x40001000u)
#define ZL_TIMER6 ((zl_timer5_t *)0x40001400u)
typedef struct {
  volatile uint32_t STAT;
  volatile uint32_t DATA;
  volatile uint32_t BAUD;
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t CTL2;
  volatile uint32_t GP;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40013800u)
#define ZL_USART1 ((zl_usart0_t *)0x40004400u)
#define ZL_USART2 ((zl_usart0_t *)0x40004800u)
#define ZL_UART3 ((zl_usart0_t *)0x40004C00u)
#define ZL_UART4 ((zl_usart0_t *)0x40005000u)
typedef struct {
  volatile uint32_t GOTGCS;
  volatile uint32_t GOTGINTF;
  volatile uint32_t GAHBCS;
  volatile uint32_t GUSBCS;
  volatile uint32_t GRSTCTL;
  volatile uint32_t GINTF;
  volatile uint32_t GINTEN;
  union {
    volatile uint32_t GRSTATR_Device;
    volatile uint32_t GRSTATR_Host;
  };
  union {
    volatile uint32_t GRSTATP_Device;
    volatile uint32_t GRSTATP_Host;
  };
  volatile uint32_t GRFLEN;
  union {
    volatile uint32_t HNPTFLEN;
    volatile uint32_t DIEP0TFLEN;
  };
  volatile uint32_t HNPTFQSTAT;
  volatile uint32_t RESERVED_30[2];
  volatile uint32_t GCCFG;
  volatile uint32_t CID;
  volatile uint32_t RESERVED_40[48];
  volatile uint32_t HPTFLEN;
  volatile uint32_t DIEP1TFLEN;
  volatile uint32_t DIEP2TFLEN;
  volatile uint32_t DIEP3TFLEN;
} zl_usbfs_global_t;

#define ZL_USBFS_GLOBAL ((zl_usbfs_global_t *)0x50000000u)
typedef struct {
  volatile uint32_t HCTL;
  volatile uint32_t HFT;
  volatile uint32_t HFINFR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t HPTFQSTAT;
  volatile uint32_t HACHINT;
  volatile uint32_t HACHINTEN;
  volatile uint32_t RESERVED_1C[9];
  volatile uint32_t HPCS;
  volatile uint32_t RESERVED_44[47];
  volatile uint32_t HCH0CTL;
  volatile uint32_t RESERVED_104;
  volatile uint32_t HCH0INTF;
  volatile uint32_t HCH0INTEN;
  volatile uint32_t HCH0LEN;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t HCH1CTL;
  volatile uint32_t RESERVED_124;
  volatile uint32_t HCH1INTF;
  volatile uint32_t HCH1INTEN;
  volatile uint32_t HCH1LEN;
  volatile uint32_t RESERVED_134[3];
  volatile uint32_t HCH2CTL;
  volatile uint32_t RESERVED_144;
  volatile uint32_t HCH2INTF;
  volatile uint32_t HCH2INTEN;
  volatile uint32_t HCH2LEN;
  volatile uint32_t RESERVED_154[3];
  volatile uint32_t HCH3CTL;
  volatile uint32_t RESERVED_164;
  volatile uint32_t HCH3INTF;
  volatile uint32_t HCH3INTEN;
  volatile uint32_t HCH3LEN;
  volatile uint32_t RESERVED_174[3];
  volatile uint32_t HCH4CTL;
  volatile uint32_t RESERVED_184;
  volatile uint32_t HCH4INTF;
  volatile uint32_t HCH4INTEN;
  volatile uint32_t HCH4LEN;
  volatile uint32_t RESERVED_194[3];
  volatile uint32_t HCH5CTL;
  volatile uint32_t RESERVED_1A4;
  volatile uint32_t HCH5INTF;
  volatile uint32_t HCH5INTEN;
  volatile uint32_t HCH5LEN;
  volatile uint32_t RESERVED_1B4[3];
  volatile uint32_t HCH6CTL;
  volatile uint32_t RESERVED_1C4;
  volatile uint32_t HCH6INTF;
  volatile uint32_t HCH6INTEN;
  volatile uint32_t HCH6LEN;
  volatile uint32_t RESERVED_1D4[3];
  volatile uint32_t HCH7CTL;
  volatile uint32_t RESERVED_1E4;
  volatile uint32_t HCH7INTF;
  volatile uint32_t HCH7INTEN;
  volatile uint32_t HCH7LEN;
} zl_usbfs_host_t;

#define ZL_USBFS_HOST ((zl_usbfs_host_t *)0x50000400u)
typedef struct {
  volatile uint32_t DCFG;
  volatile uint32_t DCTL;
  volatile uint32_t DSTAT;
  volatile uint32_t RESERVED_C;
  volatile uint32_t DIEPINTEN;
  volatile uint32_t DOEPINTEN;
  volatile uint32_t DAEPINT;
  volatile uint32_t DAEPINTEN;
  volatile uint32_t RESERVED_20[2];
  volatile uint32_t DVBUSDT;
  volatile uint32_t DVBUSPT;
  volatile uint32_t RESERVED_30;
  volatile uint32_t DIEPFEINTEN;
  volatile uint32_t RESERVED_38[50];
  volatile uint32_t DIEP0CTL;
  volatile uint32_t RESERVED_104;
  volatile uint32_t DIEP0INTF;
  volatile uint32_t RESERVED_10C;
  volatile uint32_t DIEP0LEN;
  volatile uint32_t RESERVED_114;
  volatile uint32_t DIEP0TFSTAT;
  volatile uint32_t RESERVED_11C;
  volatile uint32_t DIEP1CTL;
  volatile uint32_t RESERVED_124;
  volatile uint32_t DIEP1INTF;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t DIEP1LEN;
  volatile uint32_t RESERVED_134;
  volatile uint32_t DIEP1TFSTAT;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t DIEP2CTL;
  volatile uint32_t RESERVED_144;
  volatile uint32_t DIEP2INTF;
  volatile uint32_t RESERVED_14C;
  volatile uint32_t DIEP2LEN;
  volatile uint32_t RESERVED_154;
  volatile uint32_t DIEP2TFSTAT;
  volatile uint32_t RESERVED_15C;
  volatile uint32_t DIEP3CTL;
  volatile uint32_t RESERVED_164;
  volatile uint32_t DIEP3INTF;
  volatile uint32_t RESERVED_16C;
  volatile uint32_t DIEP3LEN;
  volatile uint32_t RESERVED_174;
  volatile uint32_t DIEP3TFSTAT;
  volatile uint32_t RESERVED_17C[97];
  volatile uint32_t DOEP0CTL;
  volatile uint32_t RESERVED_304;
  volatile uint32_t DOEP0INTF;
  volatile uint32_t RESERVED_30C;
  volatile uint32_t DOEP0LEN;
  volatile uint32_t RESERVED_314[3];
  volatile uint32_t DOEP1CTL;
  volatile uint32_t RESERVED_324;
  volatile uint32_t DOEP1INTF;
  volatile uint32_t RESERVED_32C;
  volatile uint32_t DOEP1LEN;
  volatile uint32_t RESERVED_334[3];
  volatile uint32_t DOEP2CTL;
  volatile uint32_t RESERVED_344;
  volatile uint32_t DOEP2INTF;
  volatile uint32_t RESERVED_34C;
  volatile uint32_t DOEP2LEN;
  volatile uint32_t RESERVED_354[3];
  volatile uint32_t DOEP3CTL;
  volatile uint32_t RESERVED_364;
  volatile uint32_t DOEP3INTF;
  volatile uint32_t RESERVED_36C;
  volatile uint32_t DOEP3LEN;
} zl_usbfs_device_t;

#define ZL_USBFS_DEVICE ((zl_usbfs_device_t *)0x50000800u)
typedef struct {
  volatile uint32_t PWRCLKCTL;
} zl_usbfs_pwrclk_t;

#define ZL_USBFS_PWRCLK ((zl_usbfs_pwrclk_t *)0x50000E00u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t CFG;
  volatile uint32_t STAT;
} zl_wwdgt_t;

#define ZL_WWDGT ((zl_wwdgt_t *)0x40002C00u)

#define ZL_RCU_AHBEN_DMA0 (1u << 0)
#define ZL_RCU_AHBEN_DMA1 (1u << 1)
#define ZL_RCU_AHBEN_SRAMSP (1u << 2)
#define ZL_RCU_AHBEN_FMCSP (1u << 4)
#define ZL_RCU_AHBEN_CRC (1u << 6)
#define ZL_RCU_AHBEN_EXMC (1u << 8)
#define ZL_RCU_AHBEN_USBFS (1u << 12)
#define ZL_RCU_APB2EN_AF (1u << 0)
#define ZL_RCU_APB2EN_PA (1u << 2)
#define ZL_RCU_APB2EN_PB (1u << 3)
#define ZL_RCU_APB2EN_PC (1u << 4)
#define ZL_RCU_APB2EN_PD (1u << 5)
#define ZL_RCU_APB2EN_PE (1u << 6)
#define ZL_RCU_APB2EN_ADC0 (1u << 9)
#define ZL_RCU_APB2EN_ADC1 (1u << 10)
#define ZL_RCU_APB2EN_TIMER0 (1u << 11)
#define ZL_RCU_APB2EN_SPI0 (1u << 12)
#define ZL_RCU_APB2EN_USART0 (1u << 14)
#define ZL_RCU_APB1EN_TIMER1 (1u << 0)
#define ZL_RCU_APB1EN_TIMER2 (1u << 1)
#define ZL_RCU_APB1EN_TIMER3 (1u << 2)
#define ZL_RCU_APB1EN_TIMER4 (1u << 3)
#define ZL_RCU_APB1EN_TIMER5 (1u << 4)
#define ZL_RCU_APB1EN_TIMER6 (1u << 5)
#define ZL_RCU_APB1EN_WWDGT (1u << 11)
#define ZL_RCU_APB1EN_SPI1 (1u << 14)
#define ZL_RCU_APB1EN_SPI2 (1u << 15)
#define ZL_RCU_APB1EN_USART1 (1u << 17)
#define ZL_RCU_APB1EN_USART2 (1u << 18)
#define ZL_RCU_APB1EN_UART3 (1u << 19)
#define ZL_RCU_APB1EN_UART4 (1u << 20)
#define ZL_RCU_APB1EN_I2C0 (1u << 21)
#define ZL_RCU_APB1EN_I2C1 (1u << 22)
#define ZL_RCU_APB1EN_CAN0 (1u << 25)
#define ZL_RCU_APB1EN_CAN1 (1u << 26)
#define ZL_RCU_APB1EN_BKPI (1u << 27)
#define ZL_RCU_APB1EN_PMU (1u << 28)
#define ZL_RCU_APB1EN_DAC (1u << 29)

#define ZL_PORT_A 0u /* 与编译器的字母序编号一致 */
#define ZL_PORT_B 1u /* 与编译器的字母序编号一致 */
#define ZL_PORT_C 2u /* 与编译器的字母序编号一致 */
#define ZL_PORT_D 3u /* 与编译器的字母序编号一致 */
#define ZL_PORT_E 4u /* 与编译器的字母序编号一致 */

#endif /* ZL_CHIP_REGISTERS_H */
