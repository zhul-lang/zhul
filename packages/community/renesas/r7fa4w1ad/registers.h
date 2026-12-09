/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：R7FA4W1AD（CPU CM4，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t POEGGA;
  volatile uint32_t RESERVED_4[63];
  volatile uint32_t POEGGB;
} zl_poeg_t;

#define ZL_POEG ((zl_poeg_t *)0x40042000u)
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
#define ZL_GPT321 ((zl_gpt320_t *)0x40078100u)
#define ZL_GPT322 ((zl_gpt320_t *)0x40078200u)
#define ZL_GPT323 ((zl_gpt320_t *)0x40078300u)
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
} zl_agt0_t;

/* AGT0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   AGT@0x0(16 位)、AGTCMA@0x2(16 位)、AGTCMB@0x4(16 位)、AGTCR@0x8(8 位)、AGTMR1@0x9(8 位)、AGTMR2@0xA(8 位)、AGTIOC@0xC(8 位)、AGTISR@0xD(8 位)、AGTCMSR@0xE(8 位)、AGTIOSEL@0xF(8 位)
 */
#define ZL_AGT0 ((zl_agt0_t *)0x40084000u)
#define ZL_AGT1 ((zl_agt0_t *)0x40084100u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_rtc_t;

/* RTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   R64CNT@0x0(8 位)、RSECCNT@0x2(8 位)、BCNT0@0x2(8 位)、RMINCNT@0x4(8 位)、BCNT1@0x4(8 位)、RHRCNT@0x6(8 位)、BCNT2@0x6(8 位)、RWKCNT@0x8(8 位)、BCNT3@0x8(8 位)、RDAYCNT@0xA(8 位)、RMONCNT@0xC(8 位)、RYRCNT@0xE(16 位)、RSECAR@0x10(8 位)、BCNT0AR@0x10(8 位)、RMINAR@0x12(8 位)、BCNT1AR@0x12(8 位)、RHRAR@0x14(8 位)、BCNT2AR@0x14(8 位)、RWKAR@0x16(8 位)、BCNT3AR@0x16(8 位)、RDAYAR@0x18(8 位)、BCNT0AER@0x18(8 位)、RMONAR@0x1A(8 位)、BCNT1AER@0x1A(8 位)、RYRAR@0x1C(16 位)、BCNT2AER@0x1C(16 位)、RYRAREN@0x1E(8 位)、BCNT3AER@0x1E(8 位)、RCR1@0x22(8 位)、RCR2@0x24(8 位)、RCR4@0x28(8 位)、RFRH@0x2A(16 位)、RFRL@0x2C(16 位)、RADJ@0x2E(8 位)、RTCCR0@0x40(8 位)、RTCCR1@0x42(8 位)、RTCCR2@0x44(8 位)、RSECCP0@0x52(8 位)、BCNT0CP0@0x52(8 位)、RMINCP0@0x54(8 位)、BCNT1CP0@0x54(8 位)、RHRCP0@0x56(8 位)、BCNT2CP0@0x56(8 位)、RDAYCP0@0x5A(8 位)、BCNT3CP0@0x5A(8 位)、RMONCP0@0x5C(8 位)、RSECCP1@0x62(8 位)、BCNT0CP1@0x62(8 位)、RMINCP1@0x64(8 位)、BCNT1CP1@0x64(8 位)、RHRCP1@0x66(8 位)、BCNT2CP1@0x66(8 位)、RDAYCP1@0x6A(8 位)、BCNT3CP1@0x6A(8 位)、RMONCP1@0x6C(8 位)、RSECCP2@0x72(8 位)、BCNT0CP2@0x72(8 位)、RMINCP2@0x74(8 位)、BCNT1CP2@0x74(8 位)、RHRCP2@0x76(8 位)、BCNT2CP2@0x76(8 位)、RDAYCP2@0x7A(8 位)、BCNT3CP2@0x7A(8 位)、RMONCP2@0x7C(8 位)
 */
#define ZL_RTC ((zl_rtc_t *)0x40044000u)
typedef struct {
  volatile uint32_t RESERVED_0[7];
  volatile uint32_t MSTPCRA;
  volatile uint32_t SCKDIVCR;
  volatile uint32_t RESERVED_24[29];
  volatile uint32_t SNZREQCR;
} zl_system_t;

/* SYSTEM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SBYCR@0xC(16 位)、SCKSCR@0x26(8 位)、PLLCR@0x2A(8 位)、PLLCCR2@0x2B(8 位)、BCKCR@0x30(8 位)、MEMWAIT@0x31(8 位)、MOSCCR@0x32(8 位)、HOCOCR@0x36(8 位)、MOCOCR@0x38(8 位)、OSCSF@0x3C(8 位)、CKOCR@0x3E(8 位)、TRCKCR@0x3F(8 位)、OSTDCR@0x40(8 位)、OSTDSR@0x41(8 位)、SLCDSCKCR@0x50(8 位)、EBCKOCR@0x52(8 位)、MOCOUTCR@0x61(8 位)、HOCOUTCR@0x62(8 位)、SNZCR@0x92(8 位)、SNZEDCR@0x94(8 位)、FLSTOP@0x9E(8 位)、PSMCR@0x9F(8 位)、OPCCR@0xA0(8 位)、MOSCWTCR@0xA2(8 位)、HOCOWTCR@0xA5(8 位)、SOPCCR@0xAA(8 位)、RSTSR1@0xC0(16 位)、BKRACR@0xC6(8 位)、USBCKCR@0xD0(8 位)、LVD1CR1@0xE0(8 位)、LVD1SR@0xE1(8 位)、LVD2CR1@0xE2(8 位)、LVD2SR@0xE3(8 位)、PRCR@0x3FE(16 位)、SYOCDCR@0x40E(8 位)、RSTSR0@0x410(8 位)、RSTSR2@0x411(8 位)、MOMCR@0x413(8 位)、LVCMPCR@0x417(8 位)、LVDLVLR@0x418(8 位)、LVD1CR0@0x41A(8 位)、LVD2CR0@0x41B(8 位)、VBTCR1@0x41F(8 位)、SOSCCR@0x480(8 位)、SOMCR@0x481(8 位)、LOCOCR@0x490(8 位)、LOCOUTCR@0x492(8 位)、VBTCR2@0x4B0(8 位)、VBTSR@0x4B1(8 位)、VBTCMPCR@0x4B2(8 位)、VBTLVDICR@0x4B4(8 位)、VBTWCTLR@0x4B6(8 位)、VBTWCH0OTSR@0x4B8(8 位)、VBTWCH1OTSR@0x4B9(8 位)、VBTWCH2OTSR@0x4BA(8 位)、VBTICTLR@0x4BB(8 位)、VBTOCTLR@0x4BC(8 位)、VBTWTER@0x4BD(8 位)、VBTWEGR@0x4BE(8 位)、VBTWFR@0x4BF(8 位)、VBTBKR_0_@0x500(8 位)、VBTBKR_1_@0x501(8 位)、VBTBKR_2_@0x502(8 位)、VBTBKR_3_@0x503(8 位)、VBTBKR_4_@0x504(8 位)、VBTBKR_5_@0x505(8 位)、VBTBKR_6_@0x506(8 位)、VBTBKR_7_@0x507(8 位)、VBTBKR_8_@0x508(8 位)、VBTBKR_9_@0x509(8 位)、VBTBKR_10_@0x50A(8 位)、VBTBKR_11_@0x50B(8 位)、VBTBKR_12_@0x50C(8 位)、VBTBKR_13_@0x50D(8 位)、VBTBKR_14_@0x50E(8 位)、VBTBKR_15_@0x50F(8 位)、VBTBKR_16_@0x510(8 位)、VBTBKR_17_@0x511(8 位)、VBTBKR_18_@0x512(8 位)、VBTBKR_19_@0x513(8 位)、VBTBKR_20_@0x514(8 位)、VBTBKR_21_@0x515(8 位)、VBTBKR_22_@0x516(8 位)、VBTBKR_23_@0x517(8 位)、VBTBKR_24_@0x518(8 位)、VBTBKR_25_@0x519(8 位)、VBTBKR_26_@0x51A(8 位)、VBTBKR_27_@0x51B(8 位)、VBTBKR_28_@0x51C(8 位)、VBTBKR_29_@0x51D(8 位)、VBTBKR_30_@0x51E(8 位)、VBTBKR_31_@0x51F(8 位)、VBTBKR_32_@0x520(8 位)、VBTBKR_33_@0x521(8 位)、VBTBKR_34_@0x522(8 位)、VBTBKR_35_@0x523(8 位)、VBTBKR_36_@0x524(8 位)、VBTBKR_37_@0x525(8 位)、VBTBKR_38_@0x526(8 位)、VBTBKR_39_@0x527(8 位)、VBTBKR_40_@0x528(8 位)、VBTBKR_41_@0x529(8 位)、VBTBKR_42_@0x52A(8 位)、VBTBKR_43_@0x52B(8 位)、VBTBKR_44_@0x52C(8 位)、VBTBKR_45_@0x52D(8 位)、VBTBKR_46_@0x52E(8 位)、VBTBKR_47_@0x52F(8 位)、VBTBKR_48_@0x530(8 位)、VBTBKR_49_@0x531(8 位)、VBTBKR_50_@0x532(8 位)、VBTBKR_51_@0x533(8 位)、VBTBKR_52_@0x534(8 位)、VBTBKR_53_@0x535(8 位)、VBTBKR_54_@0x536(8 位)、VBTBKR_55_@0x537(8 位)、VBTBKR_56_@0x538(8 位)、VBTBKR_57_@0x539(8 位)、VBTBKR_58_@0x53A(8 位)、VBTBKR_59_@0x53B(8 位)、VBTBKR_60_@0x53C(8 位)、VBTBKR_61_@0x53D(8 位)、VBTBKR_62_@0x53E(8 位)、VBTBKR_63_@0x53F(8 位)、VBTBKR_64_@0x540(8 位)、VBTBKR_65_@0x541(8 位)、VBTBKR_66_@0x542(8 位)、VBTBKR_67_@0x543(8 位)、VBTBKR_68_@0x544(8 位)、VBTBKR_69_@0x545(8 位)、VBTBKR_70_@0x546(8 位)、VBTBKR_71_@0x547(8 位)、VBTBKR_72_@0x548(8 位)、VBTBKR_73_@0x549(8 位)、VBTBKR_74_@0x54A(8 位)、VBTBKR_75_@0x54B(8 位)、VBTBKR_76_@0x54C(8 位)、VBTBKR_77_@0x54D(8 位)、VBTBKR_78_@0x54E(8 位)、VBTBKR_79_@0x54F(8 位)、VBTBKR_80_@0x550(8 位)、VBTBKR_81_@0x551(8 位)、VBTBKR_82_@0x552(8 位)、VBTBKR_83_@0x553(8 位)、VBTBKR_84_@0x554(8 位)、VBTBKR_85_@0x555(8 位)、VBTBKR_86_@0x556(8 位)、VBTBKR_87_@0x557(8 位)、VBTBKR_88_@0x558(8 位)、VBTBKR_89_@0x559(8 位)、VBTBKR_90_@0x55A(8 位)、VBTBKR_91_@0x55B(8 位)、VBTBKR_92_@0x55C(8 位)、VBTBKR_93_@0x55D(8 位)、VBTBKR_94_@0x55E(8 位)、VBTBKR_95_@0x55F(8 位)、VBTBKR_96_@0x560(8 位)、VBTBKR_97_@0x561(8 位)、VBTBKR_98_@0x562(8 位)、VBTBKR_99_@0x563(8 位)、VBTBKR_100_@0x564(8 位)、VBTBKR_101_@0x565(8 位)、VBTBKR_102_@0x566(8 位)、VBTBKR_103_@0x567(8 位)、VBTBKR_104_@0x568(8 位)、VBTBKR_105_@0x569(8 位)、VBTBKR_106_@0x56A(8 位)、VBTBKR_107_@0x56B(8 位)、VBTBKR_108_@0x56C(8 位)、VBTBKR_109_@0x56D(8 位)、VBTBKR_110_@0x56E(8 位)、VBTBKR_111_@0x56F(8 位)、VBTBKR_112_@0x570(8 位)、VBTBKR_113_@0x571(8 位)、VBTBKR_114_@0x572(8 位)、VBTBKR_115_@0x573(8 位)、VBTBKR_116_@0x574(8 位)、VBTBKR_117_@0x575(8 位)、VBTBKR_118_@0x576(8 位)、VBTBKR_119_@0x577(8 位)、VBTBKR_120_@0x578(8 位)、VBTBKR_121_@0x579(8 位)、VBTBKR_122_@0x57A(8 位)、VBTBKR_123_@0x57B(8 位)、VBTBKR_124_@0x57C(8 位)、VBTBKR_125_@0x57D(8 位)、VBTBKR_126_@0x57E(8 位)、VBTBKR_127_@0x57F(8 位)、VBTBKR_128_@0x580(8 位)、VBTBKR_129_@0x581(8 位)、VBTBKR_130_@0x582(8 位)、VBTBKR_131_@0x583(8 位)、VBTBKR_132_@0x584(8 位)、VBTBKR_133_@0x585(8 位)、VBTBKR_134_@0x586(8 位)、VBTBKR_135_@0x587(8 位)、VBTBKR_136_@0x588(8 位)、VBTBKR_137_@0x589(8 位)、VBTBKR_138_@0x58A(8 位)、VBTBKR_139_@0x58B(8 位)、VBTBKR_140_@0x58C(8 位)、VBTBKR_141_@0x58D(8 位)、VBTBKR_142_@0x58E(8 位)、VBTBKR_143_@0x58F(8 位)、VBTBKR_144_@0x590(8 位)、VBTBKR_145_@0x591(8 位)、VBTBKR_146_@0x592(8 位)、VBTBKR_147_@0x593(8 位)、VBTBKR_148_@0x594(8 位)、VBTBKR_149_@0x595(8 位)、VBTBKR_150_@0x596(8 位)、VBTBKR_151_@0x597(8 位)、VBTBKR_152_@0x598(8 位)、VBTBKR_153_@0x599(8 位)、VBTBKR_154_@0x59A(8 位)、VBTBKR_155_@0x59B(8 位)、VBTBKR_156_@0x59C(8 位)、VBTBKR_157_@0x59D(8 位)、VBTBKR_158_@0x59E(8 位)、VBTBKR_159_@0x59F(8 位)、VBTBKR_160_@0x5A0(8 位)、VBTBKR_161_@0x5A1(8 位)、VBTBKR_162_@0x5A2(8 位)、VBTBKR_163_@0x5A3(8 位)、VBTBKR_164_@0x5A4(8 位)、VBTBKR_165_@0x5A5(8 位)、VBTBKR_166_@0x5A6(8 位)、VBTBKR_167_@0x5A7(8 位)、VBTBKR_168_@0x5A8(8 位)、VBTBKR_169_@0x5A9(8 位)、VBTBKR_170_@0x5AA(8 位)、VBTBKR_171_@0x5AB(8 位)、VBTBKR_172_@0x5AC(8 位)、VBTBKR_173_@0x5AD(8 位)、VBTBKR_174_@0x5AE(8 位)、VBTBKR_175_@0x5AF(8 位)、VBTBKR_176_@0x5B0(8 位)、VBTBKR_177_@0x5B1(8 位)、VBTBKR_178_@0x5B2(8 位)、VBTBKR_179_@0x5B3(8 位)、VBTBKR_180_@0x5B4(8 位)、VBTBKR_181_@0x5B5(8 位)、VBTBKR_182_@0x5B6(8 位)、VBTBKR_183_@0x5B7(8 位)、VBTBKR_184_@0x5B8(8 位)、VBTBKR_185_@0x5B9(8 位)、VBTBKR_186_@0x5BA(8 位)、VBTBKR_187_@0x5BB(8 位)、VBTBKR_188_@0x5BC(8 位)、VBTBKR_189_@0x5BD(8 位)、VBTBKR_190_@0x5BE(8 位)、VBTBKR_191_@0x5BF(8 位)、VBTBKR_192_@0x5C0(8 位)、VBTBKR_193_@0x5C1(8 位)、VBTBKR_194_@0x5C2(8 位)、VBTBKR_195_@0x5C3(8 位)、VBTBKR_196_@0x5C4(8 位)、VBTBKR_197_@0x5C5(8 位)、VBTBKR_198_@0x5C6(8 位)、VBTBKR_199_@0x5C7(8 位)、VBTBKR_200_@0x5C8(8 位)、VBTBKR_201_@0x5C9(8 位)、VBTBKR_202_@0x5CA(8 位)、VBTBKR_203_@0x5CB(8 位)、VBTBKR_204_@0x5CC(8 位)、VBTBKR_205_@0x5CD(8 位)、VBTBKR_206_@0x5CE(8 位)、VBTBKR_207_@0x5CF(8 位)、VBTBKR_208_@0x5D0(8 位)、VBTBKR_209_@0x5D1(8 位)、VBTBKR_210_@0x5D2(8 位)、VBTBKR_211_@0x5D3(8 位)、VBTBKR_212_@0x5D4(8 位)、VBTBKR_213_@0x5D5(8 位)、VBTBKR_214_@0x5D6(8 位)、VBTBKR_215_@0x5D7(8 位)、VBTBKR_216_@0x5D8(8 位)、VBTBKR_217_@0x5D9(8 位)、VBTBKR_218_@0x5DA(8 位)、VBTBKR_219_@0x5DB(8 位)、VBTBKR_220_@0x5DC(8 位)、VBTBKR_221_@0x5DD(8 位)、VBTBKR_222_@0x5DE(8 位)、VBTBKR_223_@0x5DF(8 位)、VBTBKR_224_@0x5E0(8 位)、VBTBKR_225_@0x5E1(8 位)、VBTBKR_226_@0x5E2(8 位)、VBTBKR_227_@0x5E3(8 位)、VBTBKR_228_@0x5E4(8 位)、VBTBKR_229_@0x5E5(8 位)、VBTBKR_230_@0x5E6(8 位)、VBTBKR_231_@0x5E7(8 位)、VBTBKR_232_@0x5E8(8 位)、VBTBKR_233_@0x5E9(8 位)、VBTBKR_234_@0x5EA(8 位)、VBTBKR_235_@0x5EB(8 位)、VBTBKR_236_@0x5EC(8 位)、VBTBKR_237_@0x5ED(8 位)、VBTBKR_238_@0x5EE(8 位)、VBTBKR_239_@0x5EF(8 位)、VBTBKR_240_@0x5F0(8 位)、VBTBKR_241_@0x5F1(8 位)、VBTBKR_242_@0x5F2(8 位)、VBTBKR_243_@0x5F3(8 位)、VBTBKR_244_@0x5F4(8 位)、VBTBKR_245_@0x5F5(8 位)、VBTBKR_246_@0x5F6(8 位)、VBTBKR_247_@0x5F7(8 位)、VBTBKR_248_@0x5F8(8 位)、VBTBKR_249_@0x5F9(8 位)、VBTBKR_250_@0x5FA(8 位)、VBTBKR_251_@0x5FB(8 位)、VBTBKR_252_@0x5FC(8 位)、VBTBKR_253_@0x5FD(8 位)、VBTBKR_254_@0x5FE(8 位)、VBTBKR_255_@0x5FF(8 位)、VBTBKR_256_@0x600(8 位)、VBTBKR_257_@0x601(8 位)、VBTBKR_258_@0x602(8 位)、VBTBKR_259_@0x603(8 位)、VBTBKR_260_@0x604(8 位)、VBTBKR_261_@0x605(8 位)、VBTBKR_262_@0x606(8 位)、VBTBKR_263_@0x607(8 位)、VBTBKR_264_@0x608(8 位)、VBTBKR_265_@0x609(8 位)、VBTBKR_266_@0x60A(8 位)、VBTBKR_267_@0x60B(8 位)、VBTBKR_268_@0x60C(8 位)、VBTBKR_269_@0x60D(8 位)、VBTBKR_270_@0x60E(8 位)、VBTBKR_271_@0x60F(8 位)、VBTBKR_272_@0x610(8 位)、VBTBKR_273_@0x611(8 位)、VBTBKR_274_@0x612(8 位)、VBTBKR_275_@0x613(8 位)、VBTBKR_276_@0x614(8 位)、VBTBKR_277_@0x615(8 位)、VBTBKR_278_@0x616(8 位)、VBTBKR_279_@0x617(8 位)、VBTBKR_280_@0x618(8 位)、VBTBKR_281_@0x619(8 位)、VBTBKR_282_@0x61A(8 位)、VBTBKR_283_@0x61B(8 位)、VBTBKR_284_@0x61C(8 位)、VBTBKR_285_@0x61D(8 位)、VBTBKR_286_@0x61E(8 位)、VBTBKR_287_@0x61F(8 位)、VBTBKR_288_@0x620(8 位)、VBTBKR_289_@0x621(8 位)、VBTBKR_290_@0x622(8 位)、VBTBKR_291_@0x623(8 位)、VBTBKR_292_@0x624(8 位)、VBTBKR_293_@0x625(8 位)、VBTBKR_294_@0x626(8 位)、VBTBKR_295_@0x627(8 位)、VBTBKR_296_@0x628(8 位)、VBTBKR_297_@0x629(8 位)、VBTBKR_298_@0x62A(8 位)、VBTBKR_299_@0x62B(8 位)、VBTBKR_300_@0x62C(8 位)、VBTBKR_301_@0x62D(8 位)、VBTBKR_302_@0x62E(8 位)、VBTBKR_303_@0x62F(8 位)、VBTBKR_304_@0x630(8 位)、VBTBKR_305_@0x631(8 位)、VBTBKR_306_@0x632(8 位)、VBTBKR_307_@0x633(8 位)、VBTBKR_308_@0x634(8 位)、VBTBKR_309_@0x635(8 位)、VBTBKR_310_@0x636(8 位)、VBTBKR_311_@0x637(8 位)、VBTBKR_312_@0x638(8 位)、VBTBKR_313_@0x639(8 位)、VBTBKR_314_@0x63A(8 位)、VBTBKR_315_@0x63B(8 位)、VBTBKR_316_@0x63C(8 位)、VBTBKR_317_@0x63D(8 位)、VBTBKR_318_@0x63E(8 位)、VBTBKR_319_@0x63F(8 位)、VBTBKR_320_@0x640(8 位)、VBTBKR_321_@0x641(8 位)、VBTBKR_322_@0x642(8 位)、VBTBKR_323_@0x643(8 位)、VBTBKR_324_@0x644(8 位)、VBTBKR_325_@0x645(8 位)、VBTBKR_326_@0x646(8 位)、VBTBKR_327_@0x647(8 位)、VBTBKR_328_@0x648(8 位)、VBTBKR_329_@0x649(8 位)、VBTBKR_330_@0x64A(8 位)、VBTBKR_331_@0x64B(8 位)、VBTBKR_332_@0x64C(8 位)、VBTBKR_333_@0x64D(8 位)、VBTBKR_334_@0x64E(8 位)、VBTBKR_335_@0x64F(8 位)、VBTBKR_336_@0x650(8 位)、VBTBKR_337_@0x651(8 位)、VBTBKR_338_@0x652(8 位)、VBTBKR_339_@0x653(8 位)、VBTBKR_340_@0x654(8 位)、VBTBKR_341_@0x655(8 位)、VBTBKR_342_@0x656(8 位)、VBTBKR_343_@0x657(8 位)、VBTBKR_344_@0x658(8 位)、VBTBKR_345_@0x659(8 位)、VBTBKR_346_@0x65A(8 位)、VBTBKR_347_@0x65B(8 位)、VBTBKR_348_@0x65C(8 位)、VBTBKR_349_@0x65D(8 位)、VBTBKR_350_@0x65E(8 位)、VBTBKR_351_@0x65F(8 位)、VBTBKR_352_@0x660(8 位)、VBTBKR_353_@0x661(8 位)、VBTBKR_354_@0x662(8 位)、VBTBKR_355_@0x663(8 位)、VBTBKR_356_@0x664(8 位)、VBTBKR_357_@0x665(8 位)、VBTBKR_358_@0x666(8 位)、VBTBKR_359_@0x667(8 位)、VBTBKR_360_@0x668(8 位)、VBTBKR_361_@0x669(8 位)、VBTBKR_362_@0x66A(8 位)、VBTBKR_363_@0x66B(8 位)、VBTBKR_364_@0x66C(8 位)、VBTBKR_365_@0x66D(8 位)、VBTBKR_366_@0x66E(8 位)、VBTBKR_367_@0x66F(8 位)、VBTBKR_368_@0x670(8 位)、VBTBKR_369_@0x671(8 位)、VBTBKR_370_@0x672(8 位)、VBTBKR_371_@0x673(8 位)、VBTBKR_372_@0x674(8 位)、VBTBKR_373_@0x675(8 位)、VBTBKR_374_@0x676(8 位)、VBTBKR_375_@0x677(8 位)、VBTBKR_376_@0x678(8 位)、VBTBKR_377_@0x679(8 位)、VBTBKR_378_@0x67A(8 位)、VBTBKR_379_@0x67B(8 位)、VBTBKR_380_@0x67C(8 位)、VBTBKR_381_@0x67D(8 位)、VBTBKR_382_@0x67E(8 位)、VBTBKR_383_@0x67F(8 位)、VBTBKR_384_@0x680(8 位)、VBTBKR_385_@0x681(8 位)、VBTBKR_386_@0x682(8 位)、VBTBKR_387_@0x683(8 位)、VBTBKR_388_@0x684(8 位)、VBTBKR_389_@0x685(8 位)、VBTBKR_390_@0x686(8 位)、VBTBKR_391_@0x687(8 位)、VBTBKR_392_@0x688(8 位)、VBTBKR_393_@0x689(8 位)、VBTBKR_394_@0x68A(8 位)、VBTBKR_395_@0x68B(8 位)、VBTBKR_396_@0x68C(8 位)、VBTBKR_397_@0x68D(8 位)、VBTBKR_398_@0x68E(8 位)、VBTBKR_399_@0x68F(8 位)、VBTBKR_400_@0x690(8 位)、VBTBKR_401_@0x691(8 位)、VBTBKR_402_@0x692(8 位)、VBTBKR_403_@0x693(8 位)、VBTBKR_404_@0x694(8 位)、VBTBKR_405_@0x695(8 位)、VBTBKR_406_@0x696(8 位)、VBTBKR_407_@0x697(8 位)、VBTBKR_408_@0x698(8 位)、VBTBKR_409_@0x699(8 位)、VBTBKR_410_@0x69A(8 位)、VBTBKR_411_@0x69B(8 位)、VBTBKR_412_@0x69C(8 位)、VBTBKR_413_@0x69D(8 位)、VBTBKR_414_@0x69E(8 位)、VBTBKR_415_@0x69F(8 位)、VBTBKR_416_@0x6A0(8 位)、VBTBKR_417_@0x6A1(8 位)、VBTBKR_418_@0x6A2(8 位)、VBTBKR_419_@0x6A3(8 位)、VBTBKR_420_@0x6A4(8 位)、VBTBKR_421_@0x6A5(8 位)、VBTBKR_422_@0x6A6(8 位)、VBTBKR_423_@0x6A7(8 位)、VBTBKR_424_@0x6A8(8 位)、VBTBKR_425_@0x6A9(8 位)、VBTBKR_426_@0x6AA(8 位)、VBTBKR_427_@0x6AB(8 位)、VBTBKR_428_@0x6AC(8 位)、VBTBKR_429_@0x6AD(8 位)、VBTBKR_430_@0x6AE(8 位)、VBTBKR_431_@0x6AF(8 位)、VBTBKR_432_@0x6B0(8 位)、VBTBKR_433_@0x6B1(8 位)、VBTBKR_434_@0x6B2(8 位)、VBTBKR_435_@0x6B3(8 位)、VBTBKR_436_@0x6B4(8 位)、VBTBKR_437_@0x6B5(8 位)、VBTBKR_438_@0x6B6(8 位)、VBTBKR_439_@0x6B7(8 位)、VBTBKR_440_@0x6B8(8 位)、VBTBKR_441_@0x6B9(8 位)、VBTBKR_442_@0x6BA(8 位)、VBTBKR_443_@0x6BB(8 位)、VBTBKR_444_@0x6BC(8 位)、VBTBKR_445_@0x6BD(8 位)、VBTBKR_446_@0x6BE(8 位)、VBTBKR_447_@0x6BF(8 位)、VBTBKR_448_@0x6C0(8 位)、VBTBKR_449_@0x6C1(8 位)、VBTBKR_450_@0x6C2(8 位)、VBTBKR_451_@0x6C3(8 位)、VBTBKR_452_@0x6C4(8 位)、VBTBKR_453_@0x6C5(8 位)、VBTBKR_454_@0x6C6(8 位)、VBTBKR_455_@0x6C7(8 位)、VBTBKR_456_@0x6C8(8 位)、VBTBKR_457_@0x6C9(8 位)、VBTBKR_458_@0x6CA(8 位)、VBTBKR_459_@0x6CB(8 位)、VBTBKR_460_@0x6CC(8 位)、VBTBKR_461_@0x6CD(8 位)、VBTBKR_462_@0x6CE(8 位)、VBTBKR_463_@0x6CF(8 位)、VBTBKR_464_@0x6D0(8 位)、VBTBKR_465_@0x6D1(8 位)、VBTBKR_466_@0x6D2(8 位)、VBTBKR_467_@0x6D3(8 位)、VBTBKR_468_@0x6D4(8 位)、VBTBKR_469_@0x6D5(8 位)、VBTBKR_470_@0x6D6(8 位)、VBTBKR_471_@0x6D7(8 位)、VBTBKR_472_@0x6D8(8 位)、VBTBKR_473_@0x6D9(8 位)、VBTBKR_474_@0x6DA(8 位)、VBTBKR_475_@0x6DB(8 位)、VBTBKR_476_@0x6DC(8 位)、VBTBKR_477_@0x6DD(8 位)、VBTBKR_478_@0x6DE(8 位)、VBTBKR_479_@0x6DF(8 位)、VBTBKR_480_@0x6E0(8 位)、VBTBKR_481_@0x6E1(8 位)、VBTBKR_482_@0x6E2(8 位)、VBTBKR_483_@0x6E3(8 位)、VBTBKR_484_@0x6E4(8 位)、VBTBKR_485_@0x6E5(8 位)、VBTBKR_486_@0x6E6(8 位)、VBTBKR_487_@0x6E7(8 位)、VBTBKR_488_@0x6E8(8 位)、VBTBKR_489_@0x6E9(8 位)、VBTBKR_490_@0x6EA(8 位)、VBTBKR_491_@0x6EB(8 位)、VBTBKR_492_@0x6EC(8 位)、VBTBKR_493_@0x6ED(8 位)、VBTBKR_494_@0x6EE(8 位)、VBTBKR_495_@0x6EF(8 位)、VBTBKR_496_@0x6F0(8 位)、VBTBKR_497_@0x6F1(8 位)、VBTBKR_498_@0x6F2(8 位)、VBTBKR_499_@0x6F3(8 位)、VBTBKR_500_@0x6F4(8 位)、VBTBKR_501_@0x6F5(8 位)、VBTBKR_502_@0x6F6(8 位)、VBTBKR_503_@0x6F7(8 位)、VBTBKR_504_@0x6F8(8 位)、VBTBKR_505_@0x6F9(8 位)、VBTBKR_506_@0x6FA(8 位)、VBTBKR_507_@0x6FB(8 位)、VBTBKR_508_@0x6FC(8 位)、VBTBKR_509_@0x6FD(8 位)、VBTBKR_510_@0x6FE(8 位)、VBTBKR_511_@0x6FF(8 位)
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
} zl_fcache_t;

/* FCACHE：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   FCACHEE@0x100(16 位)、FCACHEIV@0x104(16 位)、FLWT@0x11C(8 位)
 */
#define ZL_FCACHE ((zl_fcache_t *)0x4001C000u)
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
   IRQCR0@0x0(8 位)、IRQCR1@0x1(8 位)、IRQCR2@0x2(8 位)、IRQCR3@0x3(8 位)、IRQCR4@0x4(8 位)、IRQCR5@0x5(8 位)、IRQCR6@0x6(8 位)、IRQCR7@0x7(8 位)、IRQCR8@0x8(8 位)、IRQCR9@0x9(8 位)、IRQCR10@0xA(8 位)、IRQCR11@0xB(8 位)、IRQCR12@0xC(8 位)、IRQCR13@0xD(8 位)、IRQCR14@0xE(8 位)、IRQCR15@0xF(8 位)、NMICR@0x100(8 位)、NMIER@0x120(16 位)、NMICLR@0x130(16 位)、NMISR@0x140(16 位)、SELSR0@0x200(16 位)、DELSR0@0x280(16 位)、DELSR1@0x284(16 位)、DELSR2@0x288(16 位)、DELSR3@0x28C(16 位)
 */
#define ZL_ICU ((zl_icu_t *)0x40006000u)
typedef struct {
  volatile uint32_t DMSAR;
  volatile uint32_t DMDAR;
  volatile uint32_t DMCRA;
  volatile uint32_t RESERVED_C[3];
  volatile uint32_t DMOFR;
} zl_dmac0_t;

/* DMAC0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DMCRB@0xC(16 位)、DMTMD@0x10(16 位)、DMINT@0x13(8 位)、DMAMD@0x14(16 位)、DMCNT@0x1C(8 位)、DMREQ@0x1D(8 位)、DMSTS@0x1E(8 位)
 */
#define ZL_DMAC0 ((zl_dmac0_t *)0x40005000u)
#define ZL_DMAC1 ((zl_dmac0_t *)0x40005040u)
#define ZL_DMAC2 ((zl_dmac0_t *)0x40005080u)
#define ZL_DMAC3 ((zl_dmac0_t *)0x400050C0u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dma_t;

/* DMA：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DMAST@0x0(8 位)
 */
#define ZL_DMA ((zl_dma_t *)0x40005200u)
typedef struct {
  volatile uint32_t DBGSTR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t DBGSTOPCR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t TRACECTR;
} zl_dbg_t;

#define ZL_DBG ((zl_dbg_t *)0x4001B000u)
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
  volatile uint32_t RESERVED_3C[1521];
  volatile uint32_t BUS1ERRADD;
  volatile uint32_t RESERVED_1804[3];
  volatile uint32_t BUS2ERRADD;
  volatile uint32_t RESERVED_1814[3];
  volatile uint32_t BUS3ERRADD;
  volatile uint32_t RESERVED_1824[3];
  volatile uint32_t BUS4ERRADD;
} zl_bus_t;

/* BUS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CS0MOD@0x2(16 位)、CS1MOD@0x12(16 位)、CS2MOD@0x22(16 位)、CS3MOD@0x32(16 位)、CS0CR@0x802(16 位)、CS0REC@0x80A(16 位)、CS1CR@0x812(16 位)、CS1REC@0x81A(16 位)、CS2CR@0x822(16 位)、CS2REC@0x82A(16 位)、CS3CR@0x832(16 位)、CS3REC@0x83A(16 位)、CSRECEN@0x880(16 位)、BUSMCNTM4I@0x1000(16 位)、BUSMCNTM4D@0x1004(16 位)、BUSMCNTSYS@0x1008(16 位)、BUSMCNTDMA@0x100C(16 位)、BUSSCNTFLI@0x1100(16 位)、BUSSCNTMBIU@0x1108(16 位)、BUSSCNTRAM0@0x110C(16 位)、BUSSCNTP0B@0x1114(16 位)、BUSSCNTP2B@0x1118(16 位)、BUSSCNTP3B@0x111C(16 位)、BUSSCNTP4B@0x1120(16 位)、BUSSCNTP6B@0x1128(16 位)、BUSSCNTFBU@0x1130(16 位)、BUSSCNTEXT@0x1134(16 位)、BUSSCNTEXT2@0x1138(16 位)、BUS1ERRSTAT@0x1804(8 位)、BUS2ERRSTAT@0x1814(8 位)、BUS3ERRSTAT@0x1824(8 位)、BUS4ERRSTAT@0x1834(8 位)
 */
#define ZL_BUS ((zl_bus_t *)0x40003000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sram_t;

/* SRAM：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PARIOAD@0x0(8 位)、SRAMPRCR@0x4(8 位)、ECCMODE@0xC0(8 位)、ECC2STS@0xC1(8 位)、ECC1STSEN@0xC2(8 位)、ECC1STS@0xC3(8 位)、ECCPRCR@0xC4(8 位)、ECCPRCR2@0xD0(8 位)、ECCETST@0xD4(8 位)、ECCOAD@0xD8(8 位)
 */
#define ZL_SRAM ((zl_sram_t *)0x40002000u)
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
  volatile uint32_t RESERVED_23C[2];
  volatile uint32_t MMPUSA4;
  volatile uint32_t MMPUEA4;
  volatile uint32_t RESERVED_24C[2];
  volatile uint32_t MMPUSA5;
  volatile uint32_t MMPUEA5;
  volatile uint32_t RESERVED_25C[2];
  volatile uint32_t MMPUSA6;
  volatile uint32_t MMPUEA6;
  volatile uint32_t RESERVED_26C[2];
  volatile uint32_t MMPUSA7;
  volatile uint32_t MMPUEA7;
  volatile uint32_t RESERVED_27C[2];
  volatile uint32_t MMPUSA8;
  volatile uint32_t MMPUEA8;
  volatile uint32_t RESERVED_28C[2];
  volatile uint32_t MMPUSA9;
  volatile uint32_t MMPUEA9;
  volatile uint32_t RESERVED_29C[2];
  volatile uint32_t MMPUSA10;
  volatile uint32_t MMPUEA10;
  volatile uint32_t RESERVED_2AC[2];
  volatile uint32_t MMPUSA11;
  volatile uint32_t MMPUEA11;
  volatile uint32_t RESERVED_2BC[2];
  volatile uint32_t MMPUSA12;
  volatile uint32_t MMPUEA12;
  volatile uint32_t RESERVED_2CC[2];
  volatile uint32_t MMPUSA13;
  volatile uint32_t MMPUEA13;
  volatile uint32_t RESERVED_2DC[2];
  volatile uint32_t MMPUSA14;
  volatile uint32_t MMPUEA14;
  volatile uint32_t RESERVED_2EC[2];
  volatile uint32_t MMPUSA15;
  volatile uint32_t MMPUEA15;
} zl_mmpu_t;

/* MMPU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   MMPUCTLA@0x0(16 位)、MMPUPTA@0x102(16 位)、MMPUACA0@0x200(16 位)、MMPUACA1@0x210(16 位)、MMPUACA2@0x220(16 位)、MMPUACA3@0x230(16 位)、MMPUACA4@0x240(16 位)、MMPUACA5@0x250(16 位)、MMPUACA6@0x260(16 位)、MMPUACA7@0x270(16 位)、MMPUACA8@0x280(16 位)、MMPUACA9@0x290(16 位)、MMPUACA10@0x2A0(16 位)、MMPUACA11@0x2B0(16 位)、MMPUACA12@0x2C0(16 位)、MMPUACA13@0x2D0(16 位)、MMPUACA14@0x2E0(16 位)、MMPUACA15@0x2F0(16 位)
 */
#define ZL_MMPU ((zl_mmpu_t *)0x40000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_smpu_t;

/* SMPU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMPUCTL@0x0(16 位)、SMPUMBIU@0x10(16 位)、SMPUFBIU@0x14(16 位)、SMPUSRAM0@0x18(16 位)、SMPUP0BIU@0x20(16 位)、SMPUP2BIU@0x24(16 位)、SMPUP6BIU@0x28(16 位)、SMPUEXBIU@0x30(16 位)、SMPUEXBIU2@0x34(16 位)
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
  volatile uint32_t MMSFR;
  volatile uint32_t MMEN;
} zl_mmf_t;

#define ZL_MMF ((zl_mmf_t *)0x40001000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SPDR;
} zl_spi0_t;

/* SPI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPCR@0x0(8 位)、SSLP@0x1(8 位)、SPPCR@0x2(8 位)、SPSR@0x3(8 位)、SPDR_HA@0x4(16 位)、SPSCR@0x8(8 位)、SPSSR@0x9(8 位)、SPBR@0xA(8 位)、SPDCR@0xB(8 位)、SPCKD@0xC(8 位)、SSLND@0xD(8 位)、SPND@0xE(8 位)、SPCR2@0xF(8 位)、SPCMD0@0x10(16 位)、SPCMD1@0x12(16 位)、SPCMD2@0x14(16 位)、SPCMD3@0x16(16 位)、SPCMD4@0x18(16 位)、SPCMD5@0x1A(16 位)、SPCMD6@0x1C(16 位)、SPCMD7@0x1E(16 位)
 */
#define ZL_SPI0 ((zl_spi0_t *)0x40072000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t SPDR;
} zl_spi1_t;

/* SPI1：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SPCR@0x0(8 位)、SSLP@0x1(8 位)、SPPCR@0x2(8 位)、SPSR@0x3(8 位)、SPDR_HA@0x4(16 位)、SPBR@0xA(8 位)、SPDCR@0xB(8 位)、SPCKD@0xC(8 位)、SSLND@0xD(8 位)、SPND@0xE(8 位)、SPCR2@0xF(8 位)、SPCMD0@0x10(16 位)
 */
#define ZL_SPI1 ((zl_spi1_t *)0x40072100u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sci0_t;

/* SCI0：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_FIFO@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、TDRHL@0xE(16 位)、FTDRHL@0xE(16 位)、FTDRH@0xE(8 位)、FTDRL@0xF(8 位)、RDRHL@0x10(16 位)、FRDRHL@0x10(16 位)、FRDRH@0x10(8 位)、FRDRL@0x11(8 位)、MDDR@0x12(8 位)、DCCR@0x13(8 位)、FCR@0x14(16 位)、FDR@0x16(16 位)、LSR@0x18(16 位)、CDR@0x1A(16 位)、SPTR@0x1C(8 位)
 */
#define ZL_SCI0 ((zl_sci0_t *)0x40070000u)
#define ZL_SCI1 ((zl_sci0_t *)0x40070020u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_sci2_t;

/* SCI2：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SMR@0x0(8 位)、SMR_SMCI@0x0(8 位)、BRR@0x1(8 位)、SCR@0x2(8 位)、SCR_SMCI@0x2(8 位)、TDR@0x3(8 位)、SSR@0x4(8 位)、SSR_SMCI@0x4(8 位)、RDR@0x5(8 位)、SCMR@0x6(8 位)、SEMR@0x7(8 位)、SNFR@0x8(8 位)、SIMR1@0x9(8 位)、SIMR2@0xA(8 位)、SIMR3@0xB(8 位)、SISR@0xC(8 位)、SPMR@0xD(8 位)、TDRHL@0xE(16 位)、RDRHL@0x10(16 位)、MDDR@0x12(8 位)、DCCR@0x13(8 位)、CDR@0x1A(16 位)、SPTR@0x1C(8 位)
 */
#define ZL_SCI2 ((zl_sci2_t *)0x40070040u)
#define ZL_SCI3 ((zl_sci2_t *)0x40070060u)
#define ZL_SCI4 ((zl_sci2_t *)0x40070080u)
#define ZL_SCI9 ((zl_sci2_t *)0x40070120u)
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
#define ZL_IIC2 ((zl_iic1_t *)0x40053200u)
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
} zl_wdt_t;

/* WDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   WDTRR@0x0(8 位)、WDTCR@0x2(16 位)、WDTSR@0x4(16 位)、WDTRCR@0x6(8 位)、WDTCSTPR@0x8(8 位)
 */
#define ZL_WDT ((zl_wdt_t *)0x40044200u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_usbfs_t;

/* USBFS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   SYSCFG@0x0(16 位)、SYSSTS0@0x4(16 位)、DVSTCTR0@0x8(16 位)、CFIFO@0x14(16 位)、CFIFOL@0x14(8 位)、D0FIFO@0x18(16 位)、D0FIFOL@0x18(8 位)、D1FIFO@0x1C(16 位)、D1FIFOL@0x1C(8 位)、CFIFOSEL@0x20(16 位)、CFIFOCTR@0x22(16 位)、D0FIFOSEL@0x28(16 位)、D0FIFOCTR@0x2A(16 位)、D1FIFOSEL@0x2C(16 位)、D1FIFOCTR@0x2E(16 位)、INTENB0@0x30(16 位)、INTENB1@0x32(16 位)、BRDYENB@0x36(16 位)、NRDYENB@0x38(16 位)、BEMPENB@0x3A(16 位)、SOFCFG@0x3C(16 位)、INTSTS0@0x40(16 位)、INTSTS1@0x42(16 位)、BRDYSTS@0x46(16 位)、NRDYSTS@0x48(16 位)、BEMPSTS@0x4A(16 位)、FRMNUM@0x4C(16 位)、USBREQ@0x54(16 位)、USBVAL@0x56(16 位)、USBINDX@0x58(16 位)、USBLENG@0x5A(16 位)、DCPCFG@0x5C(16 位)、DCPMAXP@0x5E(16 位)、DCPCTR@0x60(16 位)、PIPESEL@0x64(16 位)、PIPECFG@0x68(16 位)、PIPEMAXP@0x6C(16 位)、PIPEPERI@0x6E(16 位)、PIPE1CTR@0x70(16 位)、PIPE2CTR@0x72(16 位)、PIPE3CTR@0x74(16 位)、PIPE4CTR@0x76(16 位)、PIPE5CTR@0x78(16 位)、PIPE6CTR@0x7A(16 位)、PIPE7CTR@0x7C(16 位)、PIPE8CTR@0x7E(16 位)、PIPE9CTR@0x80(16 位)、PIPE1TRE@0x90(16 位)、PIPE1TRN@0x92(16 位)、PIPE2TRE@0x94(16 位)、PIPE2TRN@0x96(16 位)、PIPE3TRE@0x98(16 位)、PIPE3TRN@0x9A(16 位)、PIPE4TRE@0x9C(16 位)、PIPE4TRN@0x9E(16 位)、PIPE5TRE@0xA0(16 位)、PIPE5TRN@0xA2(16 位)、USBBCCTRL0@0xB0(16 位)、USBMC@0xCC(16 位)、DEVADD0@0xD0(16 位)、DEVADD1@0xD2(16 位)、DEVADD2@0xD4(16 位)、DEVADD3@0xD6(16 位)、DEVADD4@0xD8(16 位)、DEVADD5@0xDA(16 位)
 */
#define ZL_USBFS ((zl_usbfs_t *)0x40090000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_iwdt_t;

/* IWDT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IWDTRR@0x0(8 位)、IWDTSR@0x4(16 位)
 */
#define ZL_IWDT ((zl_iwdt_t *)0x40044400u)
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
#define ZL_PORT3 ((zl_port1_t *)0x40040060u)
#define ZL_PORT4 ((zl_port1_t *)0x40040080u)
#define ZL_PORT5 ((zl_port0_t *)0x400400A0u)
#define ZL_PORT6 ((zl_port0_t *)0x400400C0u)
#define ZL_PORT7 ((zl_port0_t *)0x400400E0u)
#define ZL_PORT8 ((zl_port0_t *)0x40040100u)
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
  volatile uint32_t P009PFS;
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
  volatile uint32_t P305PFS;
  volatile uint32_t P306PFS;
  volatile uint32_t P307PFS;
  volatile uint32_t P308PFS;
  volatile uint32_t P309PFS;
  volatile uint32_t P310PFS;
  volatile uint32_t P311PFS;
  volatile uint32_t P312PFS;
  volatile uint32_t P313PFS;
  volatile uint32_t P314PFS;
  volatile uint32_t P315PFS;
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
  volatile uint32_t P606PFS;
  volatile uint32_t RESERVED_19C;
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
  volatile uint32_t P802PFS;
  volatile uint32_t P803PFS;
  volatile uint32_t P804PFS;
  volatile uint32_t P805PFS;
  volatile uint32_t P806PFS;
  volatile uint32_t P807PFS;
  volatile uint32_t P808PFS;
  volatile uint32_t P809PFS;
  volatile uint32_t RESERVED_228[6];
  volatile uint32_t P900PFS;
  volatile uint32_t P901PFS;
  volatile uint32_t P902PFS;
  volatile uint32_t RESERVED_24C[11];
  volatile uint32_t P914PFS;
  volatile uint32_t P915PFS;
} zl_pfs_t;

/* PFS：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   P000PFS_HA@0x2(16 位)、P000PFS_BY@0x3(8 位)、P001PFS_HA@0x6(16 位)、P001PFS_BY@0x7(8 位)、P002PFS_HA@0xA(16 位)、P002PFS_BY@0xB(8 位)、P003PFS_HA@0xE(16 位)、P003PFS_BY@0xF(8 位)、P004PFS_HA@0x12(16 位)、P004PFS_BY@0x13(8 位)、P005PFS_HA@0x16(16 位)、P005PFS_BY@0x17(8 位)、P006PFS_HA@0x1A(16 位)、P006PFS_BY@0x1B(8 位)、P007PFS_HA@0x1E(16 位)、P007PFS_BY@0x1F(8 位)、P008PFS_HA@0x22(16 位)、P008PFS_BY@0x23(8 位)、P009PFS_HA@0x26(16 位)、P009PFS_BY@0x27(8 位)、P010PFS_HA@0x2A(16 位)、P010PFS_BY@0x2B(8 位)、P011PFS_HA@0x2E(16 位)、P011PFS_BY@0x2F(8 位)、P012PFS_HA@0x32(16 位)、P012PFS_BY@0x33(8 位)、P013PFS_HA@0x36(16 位)、P013PFS_BY@0x37(8 位)、P014PFS_HA@0x3A(16 位)、P014PFS_BY@0x3B(8 位)、P015PFS_HA@0x3E(16 位)、P015PFS_BY@0x3F(8 位)、P100PFS_HA@0x42(16 位)、P100PFS_BY@0x43(8 位)、P101PFS_HA@0x46(16 位)、P101PFS_BY@0x47(8 位)、P102PFS_HA@0x4A(16 位)、P102PFS_BY@0x4B(8 位)、P103PFS_HA@0x4E(16 位)、P103PFS_BY@0x4F(8 位)、P104PFS_HA@0x52(16 位)、P104PFS_BY@0x53(8 位)、P105PFS_HA@0x56(16 位)、P105PFS_BY@0x57(8 位)、P106PFS_HA@0x5A(16 位)、P106PFS_BY@0x5B(8 位)、P107PFS_HA@0x5E(16 位)、P107PFS_BY@0x5F(8 位)、P108PFS_HA@0x62(16 位)、P108PFS_BY@0x63(8 位)、P109PFS_HA@0x66(16 位)、P109PFS_BY@0x67(8 位)、P110PFS_HA@0x6A(16 位)、P110PFS_BY@0x6B(8 位)、P111PFS_HA@0x6E(16 位)、P111PFS_BY@0x6F(8 位)、P112PFS_HA@0x72(16 位)、P112PFS_BY@0x73(8 位)、P113PFS_HA@0x76(16 位)、P113PFS_BY@0x77(8 位)、P114PFS_HA@0x7A(16 位)、P114PFS_BY@0x7B(8 位)、P115PFS_HA@0x7E(16 位)、P115PFS_BY@0x7F(8 位)、P200PFS_HA@0x82(16 位)、P200PFS_BY@0x83(8 位)、P201PFS_HA@0x86(16 位)、P201PFS_BY@0x87(8 位)、P202PFS_HA@0x8A(16 位)、P202PFS_BY@0x8B(8 位)、P203PFS_HA@0x8E(16 位)、P203PFS_BY@0x8F(8 位)、P204PFS_HA@0x92(16 位)、P204PFS_BY@0x93(8 位)、P205PFS_HA@0x96(16 位)、P205PFS_BY@0x97(8 位)、P206PFS_HA@0x9A(16 位)、P206PFS_BY@0x9B(8 位)、P212PFS_HA@0xB2(16 位)、P212PFS_BY@0xB3(8 位)、P213PFS_HA@0xB6(16 位)、P213PFS_BY@0xB7(8 位)、P214PFS_HA@0xBA(16 位)、P214PFS_BY@0xBB(8 位)、P215PFS_HA@0xBE(16 位)、P215PFS_BY@0xBF(8 位)、P300PFS_HA@0xC2(16 位)、P300PFS_BY@0xC3(8 位)、P301PFS_HA@0xC6(16 位)、P301PFS_BY@0xC7(8 位)、P302PFS_HA@0xCA(16 位)、P302PFS_BY@0xCB(8 位)、P303PFS_HA@0xCE(16 位)、P303PFS_BY@0xCF(8 位)、P304PFS_HA@0xD2(16 位)、P304PFS_BY@0xD3(8 位)、P305PFS_HA@0xD6(16 位)、P305PFS_BY@0xD7(8 位)、P306PFS_HA@0xDA(16 位)、P306PFS_BY@0xDB(8 位)、P307PFS_HA@0xDE(16 位)、P307PFS_BY@0xDF(8 位)、P308PFS_HA@0xE2(16 位)、P308PFS_BY@0xE3(8 位)、P309PFS_HA@0xE6(16 位)、P309PFS_BY@0xE7(8 位)、P310PFS_HA@0xEA(16 位)、P310PFS_BY@0xEB(8 位)、P311PFS_HA@0xEE(16 位)、P311PFS_BY@0xEF(8 位)、P312PFS_HA@0xF2(16 位)、P312PFS_BY@0xF3(8 位)、P313PFS_HA@0xF6(16 位)、P313PFS_BY@0xF7(8 位)、P314PFS_HA@0xFA(16 位)、P314PFS_BY@0xFB(8 位)、P315PFS_HA@0xFE(16 位)、P315PFS_BY@0xFF(8 位)、P400PFS_HA@0x102(16 位)、P400PFS_BY@0x103(8 位)、P401PFS_HA@0x106(16 位)、P401PFS_BY@0x107(8 位)、P402PFS_HA@0x10A(16 位)、P402PFS_BY@0x10B(8 位)、P403PFS_HA@0x10E(16 位)、P403PFS_BY@0x10F(8 位)、P404PFS_HA@0x112(16 位)、P404PFS_BY@0x113(8 位)、P405PFS_HA@0x116(16 位)、P405PFS_BY@0x117(8 位)、P406PFS_HA@0x11A(16 位)、P406PFS_BY@0x11B(8 位)、P407PFS_HA@0x11E(16 位)、P407PFS_BY@0x11F(8 位)、P408PFS_HA@0x122(16 位)、P408PFS_BY@0x123(8 位)、P409PFS_HA@0x126(16 位)、P409PFS_BY@0x127(8 位)、P410PFS_HA@0x12A(16 位)、P410PFS_BY@0x12B(8 位)、P411PFS_HA@0x12E(16 位)、P411PFS_BY@0x12F(8 位)、P412PFS_HA@0x132(16 位)、P412PFS_BY@0x133(8 位)、P413PFS_HA@0x136(16 位)、P413PFS_BY@0x137(8 位)、P414PFS_HA@0x13A(16 位)、P414PFS_BY@0x13B(8 位)、P415PFS_HA@0x13E(16 位)、P415PFS_BY@0x13F(8 位)、P500PFS_HA@0x142(16 位)、P500PFS_BY@0x143(8 位)、P501PFS_HA@0x146(16 位)、P501PFS_BY@0x147(8 位)、P502PFS_HA@0x14A(16 位)、P502PFS_BY@0x14B(8 位)、P503PFS_HA@0x14E(16 位)、P503PFS_BY@0x14F(8 位)、P504PFS_HA@0x152(16 位)、P504PFS_BY@0x153(8 位)、P505PFS_HA@0x156(16 位)、P505PFS_BY@0x157(8 位)、P506PFS_HA@0x15A(16 位)、P506PFS_BY@0x15B(8 位)、P507PFS_HA@0x15E(16 位)、P507PFS_BY@0x15F(8 位)、P511PFS_HA@0x16E(16 位)、P511PFS_BY@0x16F(8 位)、P512PFS_HA@0x172(16 位)、P512PFS_BY@0x173(8 位)、P600PFS_HA@0x182(16 位)、P600PFS_BY@0x183(8 位)、P601PFS_HA@0x186(16 位)、P601PFS_BY@0x187(8 位)、P602PFS_HA@0x18A(16 位)、P602PFS_BY@0x18B(8 位)、P603PFS_HA@0x18E(16 位)、P603PFS_BY@0x18F(8 位)、P604PFS_HA@0x192(16 位)、P604PFS_BY@0x193(8 位)、P605PFS_HA@0x196(16 位)、P605PFS_BY@0x197(8 位)、P606PFS_HA@0x19A(16 位)、P606PFS_BY@0x19B(8 位)、P608PFS_HA@0x1A2(16 位)、P608PFS_BY@0x1A3(8 位)、P609PFS_HA@0x1A6(16 位)、P609PFS_BY@0x1A7(8 位)、P610PFS_HA@0x1AA(16 位)、P610PFS_BY@0x1AB(8 位)、P611PFS_HA@0x1AE(16 位)、P611PFS_BY@0x1AF(8 位)、P612PFS_HA@0x1B2(16 位)、P612PFS_BY@0x1B3(8 位)、P613PFS_HA@0x1B6(16 位)、P613PFS_BY@0x1B7(8 位)、P614PFS_HA@0x1BA(16 位)、P614PFS_BY@0x1BB(8 位)、P700PFS_HA@0x1C2(16 位)、P700PFS_BY@0x1C3(8 位)、P701PFS_HA@0x1C6(16 位)、P701PFS_BY@0x1C7(8 位)、P702PFS_HA@0x1CA(16 位)、P702PFS_BY@0x1CB(8 位)、P703PFS_HA@0x1CE(16 位)、P703PFS_BY@0x1CF(8 位)、P704PFS_HA@0x1D2(16 位)、P704PFS_BY@0x1D3(8 位)、P705PFS_HA@0x1D6(16 位)、P705PFS_BY@0x1D7(8 位)、P708PFS_HA@0x1E2(16 位)、P708PFS_BY@0x1E3(8 位)、P709PFS_HA@0x1E6(16 位)、P709PFS_BY@0x1E7(8 位)、P710PFS_HA@0x1EA(16 位)、P710PFS_BY@0x1EB(8 位)、P711PFS_HA@0x1EE(16 位)、P711PFS_BY@0x1EF(8 位)、P712PFS_HA@0x1F2(16 位)、P712PFS_BY@0x1F3(8 位)、P713PFS_HA@0x1F6(16 位)、P713PFS_BY@0x1F7(8 位)、P800PFS_HA@0x202(16 位)、P800PFS_BY@0x203(8 位)、P801PFS_HA@0x206(16 位)、P801PFS_BY@0x207(8 位)、P802PFS_HA@0x20A(16 位)、P802PFS_BY@0x20B(8 位)、P803PFS_HA@0x20E(16 位)、P803PFS_BY@0x20F(8 位)、P804PFS_HA@0x212(16 位)、P804PFS_BY@0x213(8 位)、P805PFS_HA@0x216(16 位)、P805PFS_BY@0x217(8 位)、P806PFS_HA@0x21A(16 位)、P806PFS_BY@0x21B(8 位)、P807PFS_HA@0x21E(16 位)、P807PFS_BY@0x21F(8 位)、P808PFS_HA@0x222(16 位)、P808PFS_BY@0x223(8 位)、P809PFS_HA@0x226(16 位)、P809PFS_BY@0x227(8 位)、P900PFS_HA@0x242(16 位)、P900PFS_BY@0x243(8 位)、P901PFS_HA@0x246(16 位)、P901PFS_BY@0x247(8 位)、P902PFS_HA@0x24A(16 位)、P902PFS_BY@0x24B(8 位)、P914PFS_HA@0x27A(16 位)、P914PFS_BY@0x27B(8 位)、P915PFS_HA@0x27E(16 位)、P915PFS_BY@0x27F(8 位)
 */
#define ZL_PFS ((zl_pfs_t *)0x40040800u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_pmisc_t;

/* PMISC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   PWPR@0x3(8 位)
 */
#define ZL_PMISC ((zl_pmisc_t *)0x40040D00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_elc_t;

/* ELC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ELCR@0x0(8 位)、ELSEGR0@0x2(8 位)、ELSEGR1@0x4(8 位)、ELSR0@0x10(16 位)、ELSR1@0x14(16 位)、ELSR2@0x18(16 位)、ELSR3@0x1C(16 位)、ELSR4@0x20(16 位)、ELSR5@0x24(16 位)、ELSR6@0x28(16 位)、ELSR7@0x2C(16 位)、ELSR8@0x30(16 位)、ELSR9@0x34(16 位)、ELSR12@0x40(16 位)、ELSR14@0x48(16 位)、ELSR15@0x4C(16 位)、ELSR16@0x50(16 位)、ELSR17@0x54(16 位)、ELSR18@0x58(16 位)
 */
#define ZL_ELC ((zl_elc_t *)0x40041000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_doc_t;

/* DOC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DOCR@0x0(8 位)、DODIR@0x2(16 位)、DODSR@0x4(16 位)
 */
#define ZL_DOC ((zl_doc_t *)0x40054100u)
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
} zl_cac_t;

/* CAC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CACR0@0x0(8 位)、CACR1@0x1(8 位)、CACR2@0x2(8 位)、CAICR@0x3(8 位)、CASTR@0x4(8 位)、CAULVR@0x6(16 位)、CALLVR@0x8(16 位)、CACNTBR@0xA(16 位)
 */
#define ZL_CAC ((zl_cac_t *)0x40044600u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac8_t;

/* DAC8：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DACS0@0x0(8 位)、DACS1@0x1(8 位)、DAM@0x3(8 位)
 */
#define ZL_DAC8 ((zl_dac8_t *)0x4009E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_dac12_t;

/* DAC12：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DADR0@0x0(16 位)、DACR@0x4(8 位)、DADPR@0x5(8 位)、DAADSCR@0x6(8 位)、DAVREFCR@0x7(8 位)
 */
#define ZL_DAC12 ((zl_dac12_t *)0x4005E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ctsu_t;

/* CTSU：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CTSUCR0@0x0(8 位)、CTSUCR1@0x1(8 位)、CTSUSDPRS@0x2(8 位)、CTSUSST@0x3(8 位)、CTSUMCH0@0x4(8 位)、CTSUMCH1@0x5(8 位)、CTSUCHAC0@0x6(8 位)、CTSUCHAC1@0x7(8 位)、CTSUCHAC2@0x8(8 位)、CTSUCHAC3@0x9(8 位)、CTSUCHAC4@0xA(8 位)、CTSUCHTRC0@0xB(8 位)、CTSUCHTRC1@0xC(8 位)、CTSUCHTRC2@0xD(8 位)、CTSUCHTRC3@0xE(8 位)、CTSUCHTRC4@0xF(8 位)、CTSUDCLKC@0x10(8 位)、CTSUST@0x11(8 位)、CTSUSSC@0x12(16 位)、CTSUSO0@0x14(16 位)、CTSUSO1@0x16(16 位)、CTSUSC@0x18(16 位)、CTSURC@0x1A(16 位)、CTSUERRS@0x1C(16 位)
 */
#define ZL_CTSU ((zl_ctsu_t *)0x40081000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_adc140_t;

/* ADC140：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   ADCSR@0x0(16 位)、ADANSA0@0x4(16 位)、ADANSA1@0x6(16 位)、ADADS0@0x8(16 位)、ADADS1@0xA(16 位)、ADADC@0xC(8 位)、ADCER@0xE(16 位)、ADSTRGR@0x10(16 位)、ADEXICR@0x12(16 位)、ADANSB0@0x14(16 位)、ADANSB1@0x16(16 位)、ADDBLDR@0x18(16 位)、ADTSDR@0x1A(16 位)、ADOCDR@0x1C(16 位)、ADRD@0x1E(16 位)、ADDR0@0x20(16 位)、ADDR1@0x22(16 位)、ADDR2@0x24(16 位)、ADDR3@0x26(16 位)、ADDR4@0x28(16 位)、ADDR5@0x2A(16 位)、ADDR6@0x2C(16 位)、ADDR7@0x2E(16 位)、ADDR8@0x30(16 位)、ADDR9@0x32(16 位)、ADDR10@0x34(16 位)、ADDR11@0x36(16 位)、ADDR12@0x38(16 位)、ADDR13@0x3A(16 位)、ADDR14@0x3C(16 位)、ADDR15@0x3E(16 位)、ADDR16@0x40(16 位)、ADDR17@0x42(16 位)、ADDR18@0x44(16 位)、ADDR19@0x46(16 位)、ADDR20@0x48(16 位)、ADDR21@0x4A(16 位)、ADDR22@0x4C(16 位)、ADDR23@0x4E(16 位)、ADDR24@0x50(16 位)、ADDR25@0x52(16 位)、ADDR26@0x54(16 位)、ADDR27@0x56(16 位)、ADDISCR@0x7A(8 位)、ADGSPCR@0x80(16 位)、ADDBLDRA@0x84(16 位)、ADDBLDRB@0x86(16 位)、ADHVREFCNT@0x8A(8 位)、ADWINMON@0x8C(8 位)、ADCMPCR@0x90(16 位)、ADCMPANSER@0x92(8 位)、ADCMPLER@0x93(8 位)、ADCMPANSR0@0x94(16 位)、ADCMPANSR1@0x96(16 位)、ADCMPLR0@0x98(16 位)、ADCMPLR1@0x9A(16 位)、ADCMPDR0@0x9C(16 位)、ADCMPDR1@0x9E(16 位)、ADCMPSR0@0xA0(16 位)、ADCMPSR1@0xA2(16 位)、ADCMPSER@0xA4(8 位)、ADCMPBNSR@0xA6(8 位)、ADWINLLB@0xA8(16 位)、ADWINULB@0xAA(16 位)、ADCMPBSR@0xAC(8 位)、ADSSTRL@0xDD(8 位)、ADSSTRT@0xDE(8 位)、ADSSTRO@0xDF(8 位)、ADSSTR0@0xE0(8 位)、ADSSTR1@0xE1(8 位)、ADSSTR2@0xE2(8 位)、ADSSTR3@0xE3(8 位)、ADSSTR4@0xE4(8 位)、ADSSTR5@0xE5(8 位)、ADSSTR6@0xE6(8 位)、ADSSTR7@0xE7(8 位)、ADSSTR8@0xE8(8 位)、ADSSTR9@0xE9(8 位)、ADSSTR10@0xEA(8 位)、ADSSTR11@0xEB(8 位)、ADSSTR12@0xEC(8 位)、ADSSTR13@0xED(8 位)、ADSSTR14@0xEE(8 位)、ADSSTR15@0xEF(8 位)
 */
#define ZL_ADC140 ((zl_adc140_t *)0x4005C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_acmplp_t;

/* ACMPLP：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   COMPMDR@0x0(8 位)、COMPFIR@0x1(8 位)、COMPOCR@0x2(8 位)、COMPSEL0@0x4(8 位)、COMPSEL1@0x5(8 位)
 */
#define ZL_ACMPLP ((zl_acmplp_t *)0x40085E00u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_tsn_t;

/* TSN：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   TSCDRH@0x228(8 位)、TSCDRL@0x229(8 位)
 */
#define ZL_TSN ((zl_tsn_t *)0x407EC000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_slcdc_t;

/* SLCDC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   LCDM0@0x0(8 位)、LCDM1@0x1(8 位)、LCDC0@0x2(8 位)、VLCD@0x3(8 位)、SEG0@0x100(8 位)、SEG1@0x101(8 位)、SEG2@0x102(8 位)、SEG3@0x103(8 位)、SEG4@0x104(8 位)、SEG5@0x105(8 位)、SEG6@0x106(8 位)、SEG7@0x107(8 位)、SEG8@0x108(8 位)、SEG9@0x109(8 位)、SEG10@0x10A(8 位)、SEG11@0x10B(8 位)、SEG12@0x10C(8 位)、SEG13@0x10D(8 位)、SEG14@0x10E(8 位)、SEG15@0x10F(8 位)、SEG16@0x110(8 位)、SEG17@0x111(8 位)、SEG18@0x112(8 位)、SEG19@0x113(8 位)、SEG20@0x114(8 位)、SEG21@0x115(8 位)、SEG22@0x116(8 位)、SEG23@0x117(8 位)、SEG24@0x118(8 位)、SEG25@0x119(8 位)、SEG26@0x11A(8 位)、SEG27@0x11B(8 位)、SEG28@0x11C(8 位)、SEG29@0x11D(8 位)、SEG30@0x11E(8 位)、SEG31@0x11F(8 位)、SEG32@0x120(8 位)、SEG33@0x121(8 位)、SEG34@0x122(8 位)、SEG35@0x123(8 位)、SEG36@0x124(8 位)、SEG37@0x125(8 位)、SEG38@0x126(8 位)、SEG39@0x127(8 位)、SEG40@0x128(8 位)、SEG41@0x129(8 位)、SEG42@0x12A(8 位)、SEG43@0x12B(8 位)、SEG44@0x12C(8 位)、SEG45@0x12D(8 位)、SEG46@0x12E(8 位)、SEG47@0x12F(8 位)、SEG48@0x130(8 位)、SEG49@0x131(8 位)、SEG50@0x132(8 位)、SEG51@0x133(8 位)、SEG52@0x134(8 位)、SEG53@0x135(8 位)
 */
#define ZL_SLCDC ((zl_slcdc_t *)0x40082000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_opamp_t;

/* OPAMP：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   AMPMC@0x8(8 位)、AMPTRM@0x9(8 位)、AMPTRS@0xA(8 位)、AMPC@0xB(8 位)、AMPMON@0xC(8 位)
 */
#define ZL_OPAMP ((zl_opamp_t *)0x40086000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t DTCVBR;
} zl_dtc_t;

/* DTC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   DTCCR@0x0(8 位)、DTCST@0xC(8 位)、DTCSTS@0xE(16 位)
 */
#define ZL_DTC ((zl_dtc_t *)0x40005400u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_kint_t;

/* KINT：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   KRCTL@0x0(8 位)、KRF@0x4(8 位)、KRM@0x8(8 位)
 */
#define ZL_KINT ((zl_kint_t *)0x40080000u)

#endif /* ZL_CHIP_REGISTERS_H */
