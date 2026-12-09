/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：ATSAMV71Q21B（CPU CM7，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t RESERVED_8[7];
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t RESERVED_34[24];
  volatile uint32_t ACR;
  volatile uint32_t RESERVED_98[19];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_acc_t;

#define ZL_ACC ((zl_acc_t *)0x40044000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t KEYWR_0_;
  volatile uint32_t KEYWR_1_;
  volatile uint32_t KEYWR_2_;
  volatile uint32_t KEYWR_3_;
  volatile uint32_t KEYWR_4_;
  volatile uint32_t KEYWR_5_;
  volatile uint32_t KEYWR_6_;
  volatile uint32_t KEYWR_7_;
  volatile uint32_t IDATAR_0_;
  volatile uint32_t IDATAR_1_;
  volatile uint32_t IDATAR_2_;
  volatile uint32_t IDATAR_3_;
  volatile uint32_t ODATAR_0_;
  volatile uint32_t ODATAR_1_;
  volatile uint32_t ODATAR_2_;
  volatile uint32_t ODATAR_3_;
  volatile uint32_t IVR_0_;
  volatile uint32_t IVR_1_;
  volatile uint32_t IVR_2_;
  volatile uint32_t IVR_3_;
  volatile uint32_t AADLENR;
  volatile uint32_t CLENR;
  volatile uint32_t GHASHR_0_;
  volatile uint32_t GHASHR_1_;
  volatile uint32_t GHASHR_2_;
  volatile uint32_t GHASHR_3_;
  volatile uint32_t TAGR_0_;
  volatile uint32_t TAGR_1_;
  volatile uint32_t TAGR_2_;
  volatile uint32_t TAGR_3_;
  volatile uint32_t CTRR;
  volatile uint32_t GCMHR_0_;
  volatile uint32_t GCMHR_1_;
  volatile uint32_t GCMHR_2_;
  volatile uint32_t GCMHR_3_;
} zl_aes_t;

#define ZL_AES ((zl_aes_t *)0x4006C000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t EMR;
  volatile uint32_t SEQ1R;
  volatile uint32_t SEQ2R;
  volatile uint32_t CHER;
  volatile uint32_t CHDR;
  volatile uint32_t CHSR;
  volatile uint32_t LCDR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t RESERVED_34[6];
  volatile uint32_t OVER;
  volatile uint32_t CWR;
  volatile uint32_t CGR;
  volatile uint32_t RESERVED_58[2];
  volatile uint32_t DIFFR;
  volatile uint32_t CSELR;
  volatile uint32_t CDR;
  volatile uint32_t COCR;
  volatile uint32_t TEMPMR;
  volatile uint32_t TEMPCWR;
  volatile uint32_t RESERVED_78[7];
  volatile uint32_t ACR;
  volatile uint32_t RESERVED_98[2];
  volatile uint32_t SHMR;
  volatile uint32_t RESERVED_A4[11];
  volatile uint32_t COSR;
  volatile uint32_t CVR;
  volatile uint32_t CECR;
  volatile uint32_t RESERVED_DC[2];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_afec0_t;

#define ZL_AFEC0 ((zl_afec0_t *)0x4003C000u)
#define ZL_AFEC1 ((zl_afec0_t *)0x40064000u)
typedef struct {
  volatile uint32_t CIDR;
  volatile uint32_t EXID;
} zl_chipid_t;

#define ZL_CHIPID ((zl_chipid_t *)0x400E0940u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t TRIGR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t CHER;
  volatile uint32_t CHDR;
  volatile uint32_t CHSR;
  volatile uint32_t CDR_0_;
  volatile uint32_t CDR_1_;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t RESERVED_34[24];
  volatile uint32_t ACR;
  volatile uint32_t RESERVED_98[19];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_dacc_t;

#define ZL_DACC ((zl_dacc_t *)0x40040000u)
typedef struct {
  volatile uint32_t EEFC_FMR;
  volatile uint32_t EEFC_FCR;
  volatile uint32_t EEFC_FSR;
  volatile uint32_t EEFC_FRR;
  volatile uint32_t RESERVED_10[53];
  volatile uint32_t EEFC_WPMR;
} zl_efc_t;

#define ZL_EFC ((zl_efc_t *)0x400E0C00u)
typedef struct {
  volatile uint32_t NCR;
  volatile uint32_t NCFGR;
  volatile uint32_t NSR;
  volatile uint32_t UR;
  volatile uint32_t DCFGR;
  volatile uint32_t TSR;
  volatile uint32_t RBQB;
  volatile uint32_t TBQB;
  volatile uint32_t RSR;
  volatile uint32_t ISR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t MAN;
  volatile uint32_t RPQ;
  volatile uint32_t TPQ;
  volatile uint32_t TPSF;
  volatile uint32_t RPSF;
  volatile uint32_t RJFML;
  volatile uint32_t RESERVED_4C[13];
  volatile uint32_t HRB;
  volatile uint32_t HRT;
  volatile uint32_t GMAC_SA1_SAB;
  volatile uint32_t GMAC_SA1_SAT;
  volatile uint32_t GMAC_SA2_SAB;
  volatile uint32_t GMAC_SA2_SAT;
  volatile uint32_t GMAC_SA3_SAB;
  volatile uint32_t GMAC_SA3_SAT;
  volatile uint32_t GMAC_SA4_SAB;
  volatile uint32_t GMAC_SA4_SAT;
  volatile uint32_t TIDM1;
  volatile uint32_t TIDM2;
  volatile uint32_t TIDM3;
  volatile uint32_t TIDM4;
  volatile uint32_t WOL;
  volatile uint32_t IPGS;
  volatile uint32_t SVLAN;
  volatile uint32_t TPFCP;
  volatile uint32_t SAMB1;
  volatile uint32_t SAMT1;
  volatile uint32_t RESERVED_D0[3];
  volatile uint32_t NSC;
  volatile uint32_t SCL;
  volatile uint32_t SCH;
  volatile uint32_t EFTSH;
  volatile uint32_t EFRSH;
  volatile uint32_t PEFTSH;
  volatile uint32_t PEFRSH;
  volatile uint32_t RESERVED_F8[2];
  volatile uint32_t OTLO;
  volatile uint32_t OTHI;
  volatile uint32_t FT;
  volatile uint32_t BCFT;
  volatile uint32_t MFT;
  volatile uint32_t PFT;
  volatile uint32_t BFT64;
  volatile uint32_t TBFT127;
  volatile uint32_t TBFT255;
  volatile uint32_t TBFT511;
  volatile uint32_t TBFT1023;
  volatile uint32_t TBFT1518;
  volatile uint32_t GTBFT1518;
  volatile uint32_t TUR;
  volatile uint32_t SCF;
  volatile uint32_t MCF;
  volatile uint32_t EC;
  volatile uint32_t LC;
  volatile uint32_t DTF;
  volatile uint32_t CSE;
  volatile uint32_t ORLO;
  volatile uint32_t ORHI;
  volatile uint32_t FR;
  volatile uint32_t BCFR;
  volatile uint32_t MFR;
  volatile uint32_t PFR;
  volatile uint32_t BFR64;
  volatile uint32_t TBFR127;
  volatile uint32_t TBFR255;
  volatile uint32_t TBFR511;
  volatile uint32_t TBFR1023;
  volatile uint32_t TBFR1518;
  volatile uint32_t TMXBFR;
  volatile uint32_t UFR;
  volatile uint32_t OFR;
  volatile uint32_t JR;
  volatile uint32_t FCSE;
  volatile uint32_t LFFE;
  volatile uint32_t RSE;
  volatile uint32_t AE;
  volatile uint32_t RRE;
  volatile uint32_t ROE;
  volatile uint32_t IHCE;
  volatile uint32_t TCE;
  volatile uint32_t UCE;
  volatile uint32_t RESERVED_1B4[2];
  volatile uint32_t TISUBN;
  volatile uint32_t TSH;
  volatile uint32_t RESERVED_1C4[3];
  volatile uint32_t TSL;
  volatile uint32_t TN;
  volatile uint32_t TA;
  volatile uint32_t TI;
  volatile uint32_t EFTSL;
  volatile uint32_t EFTN;
  volatile uint32_t EFRSL;
  volatile uint32_t EFRN;
  volatile uint32_t PEFTSL;
  volatile uint32_t PEFTN;
  volatile uint32_t PEFRSL;
  volatile uint32_t PEFRN;
  volatile uint32_t RESERVED_200[28];
  volatile uint32_t RXLPI;
  volatile uint32_t RXLPITIME;
  volatile uint32_t TXLPI;
  volatile uint32_t TXLPITIME;
  volatile uint32_t RESERVED_280[96];
  volatile uint32_t ISRPQ_0_;
  volatile uint32_t ISRPQ_1_;
  volatile uint32_t ISRPQ_2_;
  volatile uint32_t ISRPQ_3_;
  volatile uint32_t ISRPQ_4_;
  volatile uint32_t RESERVED_414[11];
  volatile uint32_t TBQBAPQ_0_;
  volatile uint32_t TBQBAPQ_1_;
  volatile uint32_t TBQBAPQ_2_;
  volatile uint32_t TBQBAPQ_3_;
  volatile uint32_t TBQBAPQ_4_;
  volatile uint32_t RESERVED_454[11];
  volatile uint32_t RBQBAPQ_0_;
  volatile uint32_t RBQBAPQ_1_;
  volatile uint32_t RBQBAPQ_2_;
  volatile uint32_t RBQBAPQ_3_;
  volatile uint32_t RBQBAPQ_4_;
  volatile uint32_t RESERVED_494[3];
  volatile uint32_t RBSRPQ_0_;
  volatile uint32_t RBSRPQ_1_;
  volatile uint32_t RBSRPQ_2_;
  volatile uint32_t RBSRPQ_3_;
  volatile uint32_t RBSRPQ_4_;
  volatile uint32_t RESERVED_4B4[2];
  volatile uint32_t CBSCR;
  volatile uint32_t CBSISQA;
  volatile uint32_t CBSISQB;
  volatile uint32_t RESERVED_4C8[14];
  volatile uint32_t ST1RPQ_0_;
  volatile uint32_t ST1RPQ_1_;
  volatile uint32_t ST1RPQ_2_;
  volatile uint32_t ST1RPQ_3_;
  volatile uint32_t RESERVED_510[12];
  volatile uint32_t ST2RPQ_0_;
  volatile uint32_t ST2RPQ_1_;
  volatile uint32_t ST2RPQ_2_;
  volatile uint32_t ST2RPQ_3_;
  volatile uint32_t ST2RPQ_4_;
  volatile uint32_t ST2RPQ_5_;
  volatile uint32_t ST2RPQ_6_;
  volatile uint32_t ST2RPQ_7_;
  volatile uint32_t RESERVED_560[40];
  volatile uint32_t IERPQ_0_;
  volatile uint32_t IERPQ_1_;
  volatile uint32_t IERPQ_2_;
  volatile uint32_t IERPQ_3_;
  volatile uint32_t IERPQ_4_;
  volatile uint32_t RESERVED_614[3];
  volatile uint32_t IDRPQ_0_;
  volatile uint32_t IDRPQ_1_;
  volatile uint32_t IDRPQ_2_;
  volatile uint32_t IDRPQ_3_;
  volatile uint32_t IDRPQ_4_;
  volatile uint32_t RESERVED_634[3];
  volatile uint32_t IMRPQ_0_;
  volatile uint32_t IMRPQ_1_;
  volatile uint32_t IMRPQ_2_;
  volatile uint32_t IMRPQ_3_;
  volatile uint32_t IMRPQ_4_;
  volatile uint32_t RESERVED_654[35];
  volatile uint32_t ST2ER_0_;
  volatile uint32_t ST2ER_1_;
  volatile uint32_t ST2ER_2_;
  volatile uint32_t ST2ER_3_;
  volatile uint32_t RESERVED_6F0[4];
  volatile uint32_t GMAC_ST2CW_0_ST2CW0;
  volatile uint32_t GMAC_ST2CW_0_ST2CW1;
  volatile uint32_t GMAC_ST2CW_1_ST2CW0;
  volatile uint32_t GMAC_ST2CW_1_ST2CW1;
  volatile uint32_t GMAC_ST2CW_2_ST2CW0;
  volatile uint32_t GMAC_ST2CW_2_ST2CW1;
  volatile uint32_t GMAC_ST2CW_3_ST2CW0;
  volatile uint32_t GMAC_ST2CW_3_ST2CW1;
  volatile uint32_t GMAC_ST2CW_4_ST2CW0;
  volatile uint32_t GMAC_ST2CW_4_ST2CW1;
  volatile uint32_t GMAC_ST2CW_5_ST2CW0;
  volatile uint32_t GMAC_ST2CW_5_ST2CW1;
  volatile uint32_t GMAC_ST2CW_6_ST2CW0;
  volatile uint32_t GMAC_ST2CW_6_ST2CW1;
  volatile uint32_t GMAC_ST2CW_7_ST2CW0;
  volatile uint32_t GMAC_ST2CW_7_ST2CW1;
  volatile uint32_t GMAC_ST2CW_8_ST2CW0;
  volatile uint32_t GMAC_ST2CW_8_ST2CW1;
  volatile uint32_t GMAC_ST2CW_9_ST2CW0;
  volatile uint32_t GMAC_ST2CW_9_ST2CW1;
  volatile uint32_t GMAC_ST2CW_10_ST2CW0;
  volatile uint32_t GMAC_ST2CW_10_ST2CW1;
  volatile uint32_t GMAC_ST2CW_11_ST2CW0;
  volatile uint32_t GMAC_ST2CW_11_ST2CW1;
  volatile uint32_t GMAC_ST2CW_12_ST2CW0;
  volatile uint32_t GMAC_ST2CW_12_ST2CW1;
  volatile uint32_t GMAC_ST2CW_13_ST2CW0;
  volatile uint32_t GMAC_ST2CW_13_ST2CW1;
  volatile uint32_t GMAC_ST2CW_14_ST2CW0;
  volatile uint32_t GMAC_ST2CW_14_ST2CW1;
  volatile uint32_t GMAC_ST2CW_15_ST2CW0;
  volatile uint32_t GMAC_ST2CW_15_ST2CW1;
  volatile uint32_t GMAC_ST2CW_16_ST2CW0;
  volatile uint32_t GMAC_ST2CW_16_ST2CW1;
  volatile uint32_t GMAC_ST2CW_17_ST2CW0;
  volatile uint32_t GMAC_ST2CW_17_ST2CW1;
  volatile uint32_t GMAC_ST2CW_18_ST2CW0;
  volatile uint32_t GMAC_ST2CW_18_ST2CW1;
  volatile uint32_t GMAC_ST2CW_19_ST2CW0;
  volatile uint32_t GMAC_ST2CW_19_ST2CW1;
  volatile uint32_t GMAC_ST2CW_20_ST2CW0;
  volatile uint32_t GMAC_ST2CW_20_ST2CW1;
  volatile uint32_t GMAC_ST2CW_21_ST2CW0;
  volatile uint32_t GMAC_ST2CW_21_ST2CW1;
  volatile uint32_t GMAC_ST2CW_22_ST2CW0;
  volatile uint32_t GMAC_ST2CW_22_ST2CW1;
  volatile uint32_t GMAC_ST2CW_23_ST2CW0;
  volatile uint32_t GMAC_ST2CW_23_ST2CW1;
} zl_gmac_t;

#define ZL_GMAC ((zl_gmac_t *)0x40050000u)
typedef struct {
  volatile uint32_t SYS_GPBR_0_;
  volatile uint32_t SYS_GPBR_1_;
  volatile uint32_t SYS_GPBR_2_;
  volatile uint32_t SYS_GPBR_3_;
  volatile uint32_t SYS_GPBR_4_;
  volatile uint32_t SYS_GPBR_5_;
  volatile uint32_t SYS_GPBR_6_;
  volatile uint32_t SYS_GPBR_7_;
} zl_gpbr_t;

#define ZL_GPBR ((zl_gpbr_t *)0x400E1890u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t DTOR;
  volatile uint32_t SDCR;
  volatile uint32_t ARGR;
  volatile uint32_t CMDR;
  volatile uint32_t BLKR;
  volatile uint32_t CSTOR;
  volatile uint32_t RSPR_0_;
  volatile uint32_t RSPR_1_;
  volatile uint32_t RSPR_2_;
  volatile uint32_t RSPR_3_;
  volatile uint32_t RDR;
  volatile uint32_t TDR;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t DMA;
  volatile uint32_t CFG;
  volatile uint32_t RESERVED_58[35];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[69];
  volatile uint32_t FIFO_0_;
  volatile uint32_t FIFO_1_;
  volatile uint32_t FIFO_2_;
  volatile uint32_t FIFO_3_;
  volatile uint32_t FIFO_4_;
  volatile uint32_t FIFO_5_;
  volatile uint32_t FIFO_6_;
  volatile uint32_t FIFO_7_;
  volatile uint32_t FIFO_8_;
  volatile uint32_t FIFO_9_;
  volatile uint32_t FIFO_10_;
  volatile uint32_t FIFO_11_;
  volatile uint32_t FIFO_12_;
  volatile uint32_t FIFO_13_;
  volatile uint32_t FIFO_14_;
  volatile uint32_t FIFO_15_;
  volatile uint32_t FIFO_16_;
  volatile uint32_t FIFO_17_;
  volatile uint32_t FIFO_18_;
  volatile uint32_t FIFO_19_;
  volatile uint32_t FIFO_20_;
  volatile uint32_t FIFO_21_;
  volatile uint32_t FIFO_22_;
  volatile uint32_t FIFO_23_;
  volatile uint32_t FIFO_24_;
  volatile uint32_t FIFO_25_;
  volatile uint32_t FIFO_26_;
  volatile uint32_t FIFO_27_;
  volatile uint32_t FIFO_28_;
  volatile uint32_t FIFO_29_;
  volatile uint32_t FIFO_30_;
  volatile uint32_t FIFO_31_;
  volatile uint32_t FIFO_32_;
  volatile uint32_t FIFO_33_;
  volatile uint32_t FIFO_34_;
  volatile uint32_t FIFO_35_;
  volatile uint32_t FIFO_36_;
  volatile uint32_t FIFO_37_;
  volatile uint32_t FIFO_38_;
  volatile uint32_t FIFO_39_;
  volatile uint32_t FIFO_40_;
  volatile uint32_t FIFO_41_;
  volatile uint32_t FIFO_42_;
  volatile uint32_t FIFO_43_;
  volatile uint32_t FIFO_44_;
  volatile uint32_t FIFO_45_;
  volatile uint32_t FIFO_46_;
  volatile uint32_t FIFO_47_;
  volatile uint32_t FIFO_48_;
  volatile uint32_t FIFO_49_;
  volatile uint32_t FIFO_50_;
  volatile uint32_t FIFO_51_;
  volatile uint32_t FIFO_52_;
  volatile uint32_t FIFO_53_;
  volatile uint32_t FIFO_54_;
  volatile uint32_t FIFO_55_;
  volatile uint32_t FIFO_56_;
  volatile uint32_t FIFO_57_;
  volatile uint32_t FIFO_58_;
  volatile uint32_t FIFO_59_;
  volatile uint32_t FIFO_60_;
  volatile uint32_t FIFO_61_;
  volatile uint32_t FIFO_62_;
  volatile uint32_t FIFO_63_;
  volatile uint32_t FIFO_64_;
  volatile uint32_t FIFO_65_;
  volatile uint32_t FIFO_66_;
  volatile uint32_t FIFO_67_;
  volatile uint32_t FIFO_68_;
  volatile uint32_t FIFO_69_;
  volatile uint32_t FIFO_70_;
  volatile uint32_t FIFO_71_;
  volatile uint32_t FIFO_72_;
  volatile uint32_t FIFO_73_;
  volatile uint32_t FIFO_74_;
  volatile uint32_t FIFO_75_;
  volatile uint32_t FIFO_76_;
  volatile uint32_t FIFO_77_;
  volatile uint32_t FIFO_78_;
  volatile uint32_t FIFO_79_;
  volatile uint32_t FIFO_80_;
  volatile uint32_t FIFO_81_;
  volatile uint32_t FIFO_82_;
  volatile uint32_t FIFO_83_;
  volatile uint32_t FIFO_84_;
  volatile uint32_t FIFO_85_;
  volatile uint32_t FIFO_86_;
  volatile uint32_t FIFO_87_;
  volatile uint32_t FIFO_88_;
  volatile uint32_t FIFO_89_;
  volatile uint32_t FIFO_90_;
  volatile uint32_t FIFO_91_;
  volatile uint32_t FIFO_92_;
  volatile uint32_t FIFO_93_;
  volatile uint32_t FIFO_94_;
  volatile uint32_t FIFO_95_;
  volatile uint32_t FIFO_96_;
  volatile uint32_t FIFO_97_;
  volatile uint32_t FIFO_98_;
  volatile uint32_t FIFO_99_;
  volatile uint32_t FIFO_100_;
  volatile uint32_t FIFO_101_;
  volatile uint32_t FIFO_102_;
  volatile uint32_t FIFO_103_;
  volatile uint32_t FIFO_104_;
  volatile uint32_t FIFO_105_;
  volatile uint32_t FIFO_106_;
  volatile uint32_t FIFO_107_;
  volatile uint32_t FIFO_108_;
  volatile uint32_t FIFO_109_;
  volatile uint32_t FIFO_110_;
  volatile uint32_t FIFO_111_;
  volatile uint32_t FIFO_112_;
  volatile uint32_t FIFO_113_;
  volatile uint32_t FIFO_114_;
  volatile uint32_t FIFO_115_;
  volatile uint32_t FIFO_116_;
  volatile uint32_t FIFO_117_;
  volatile uint32_t FIFO_118_;
  volatile uint32_t FIFO_119_;
  volatile uint32_t FIFO_120_;
  volatile uint32_t FIFO_121_;
  volatile uint32_t FIFO_122_;
  volatile uint32_t FIFO_123_;
  volatile uint32_t FIFO_124_;
  volatile uint32_t FIFO_125_;
  volatile uint32_t FIFO_126_;
  volatile uint32_t FIFO_127_;
  volatile uint32_t FIFO_128_;
  volatile uint32_t FIFO_129_;
  volatile uint32_t FIFO_130_;
  volatile uint32_t FIFO_131_;
  volatile uint32_t FIFO_132_;
  volatile uint32_t FIFO_133_;
  volatile uint32_t FIFO_134_;
  volatile uint32_t FIFO_135_;
  volatile uint32_t FIFO_136_;
  volatile uint32_t FIFO_137_;
  volatile uint32_t FIFO_138_;
  volatile uint32_t FIFO_139_;
  volatile uint32_t FIFO_140_;
  volatile uint32_t FIFO_141_;
  volatile uint32_t FIFO_142_;
  volatile uint32_t FIFO_143_;
  volatile uint32_t FIFO_144_;
  volatile uint32_t FIFO_145_;
  volatile uint32_t FIFO_146_;
  volatile uint32_t FIFO_147_;
  volatile uint32_t FIFO_148_;
  volatile uint32_t FIFO_149_;
  volatile uint32_t FIFO_150_;
  volatile uint32_t FIFO_151_;
  volatile uint32_t FIFO_152_;
  volatile uint32_t FIFO_153_;
  volatile uint32_t FIFO_154_;
  volatile uint32_t FIFO_155_;
  volatile uint32_t FIFO_156_;
  volatile uint32_t FIFO_157_;
  volatile uint32_t FIFO_158_;
  volatile uint32_t FIFO_159_;
  volatile uint32_t FIFO_160_;
  volatile uint32_t FIFO_161_;
  volatile uint32_t FIFO_162_;
  volatile uint32_t FIFO_163_;
  volatile uint32_t FIFO_164_;
  volatile uint32_t FIFO_165_;
  volatile uint32_t FIFO_166_;
  volatile uint32_t FIFO_167_;
  volatile uint32_t FIFO_168_;
  volatile uint32_t FIFO_169_;
  volatile uint32_t FIFO_170_;
  volatile uint32_t FIFO_171_;
  volatile uint32_t FIFO_172_;
  volatile uint32_t FIFO_173_;
  volatile uint32_t FIFO_174_;
  volatile uint32_t FIFO_175_;
  volatile uint32_t FIFO_176_;
  volatile uint32_t FIFO_177_;
  volatile uint32_t FIFO_178_;
  volatile uint32_t FIFO_179_;
  volatile uint32_t FIFO_180_;
  volatile uint32_t FIFO_181_;
  volatile uint32_t FIFO_182_;
  volatile uint32_t FIFO_183_;
  volatile uint32_t FIFO_184_;
  volatile uint32_t FIFO_185_;
  volatile uint32_t FIFO_186_;
  volatile uint32_t FIFO_187_;
  volatile uint32_t FIFO_188_;
  volatile uint32_t FIFO_189_;
  volatile uint32_t FIFO_190_;
  volatile uint32_t FIFO_191_;
  volatile uint32_t FIFO_192_;
  volatile uint32_t FIFO_193_;
  volatile uint32_t FIFO_194_;
  volatile uint32_t FIFO_195_;
  volatile uint32_t FIFO_196_;
  volatile uint32_t FIFO_197_;
  volatile uint32_t FIFO_198_;
  volatile uint32_t FIFO_199_;
  volatile uint32_t FIFO_200_;
  volatile uint32_t FIFO_201_;
  volatile uint32_t FIFO_202_;
  volatile uint32_t FIFO_203_;
  volatile uint32_t FIFO_204_;
  volatile uint32_t FIFO_205_;
  volatile uint32_t FIFO_206_;
  volatile uint32_t FIFO_207_;
  volatile uint32_t FIFO_208_;
  volatile uint32_t FIFO_209_;
  volatile uint32_t FIFO_210_;
  volatile uint32_t FIFO_211_;
  volatile uint32_t FIFO_212_;
  volatile uint32_t FIFO_213_;
  volatile uint32_t FIFO_214_;
  volatile uint32_t FIFO_215_;
  volatile uint32_t FIFO_216_;
  volatile uint32_t FIFO_217_;
  volatile uint32_t FIFO_218_;
  volatile uint32_t FIFO_219_;
  volatile uint32_t FIFO_220_;
  volatile uint32_t FIFO_221_;
  volatile uint32_t FIFO_222_;
  volatile uint32_t FIFO_223_;
  volatile uint32_t FIFO_224_;
  volatile uint32_t FIFO_225_;
  volatile uint32_t FIFO_226_;
  volatile uint32_t FIFO_227_;
  volatile uint32_t FIFO_228_;
  volatile uint32_t FIFO_229_;
  volatile uint32_t FIFO_230_;
  volatile uint32_t FIFO_231_;
  volatile uint32_t FIFO_232_;
  volatile uint32_t FIFO_233_;
  volatile uint32_t FIFO_234_;
  volatile uint32_t FIFO_235_;
  volatile uint32_t FIFO_236_;
  volatile uint32_t FIFO_237_;
  volatile uint32_t FIFO_238_;
  volatile uint32_t FIFO_239_;
  volatile uint32_t FIFO_240_;
  volatile uint32_t FIFO_241_;
  volatile uint32_t FIFO_242_;
  volatile uint32_t FIFO_243_;
  volatile uint32_t FIFO_244_;
  volatile uint32_t FIFO_245_;
  volatile uint32_t FIFO_246_;
  volatile uint32_t FIFO_247_;
  volatile uint32_t FIFO_248_;
  volatile uint32_t FIFO_249_;
  volatile uint32_t FIFO_250_;
  volatile uint32_t FIFO_251_;
  volatile uint32_t FIFO_252_;
  volatile uint32_t FIFO_253_;
  volatile uint32_t FIFO_254_;
  volatile uint32_t FIFO_255_;
} zl_hsmci_t;

#define ZL_HSMCI ((zl_hsmci_t *)0x40000000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t SR;
  volatile uint32_t SCR;
  volatile uint32_t SSR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t RHR;
  volatile uint32_t THR;
} zl_i2sc0_t;

#define ZL_I2SC0 ((zl_i2sc0_t *)0x4008C000u)
#define ZL_I2SC1 ((zl_i2sc0_t *)0x40090000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t CTRL;
  volatile uint32_t SR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t UASR;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t DSCR;
  volatile uint32_t HASH;
  volatile uint32_t UIHVAL_0_;
  volatile uint32_t UIHVAL_1_;
  volatile uint32_t UIHVAL_2_;
  volatile uint32_t UIHVAL_3_;
  volatile uint32_t UIHVAL_4_;
  volatile uint32_t UIHVAL_5_;
  volatile uint32_t UIHVAL_6_;
  volatile uint32_t UIHVAL_7_;
} zl_icm_t;

#define ZL_ICM ((zl_icm_t *)0x40048000u)
typedef struct {
  volatile uint32_t CFG1;
  volatile uint32_t CFG2;
  volatile uint32_t PSIZE;
  volatile uint32_t PDECF;
  volatile uint32_t Y2R_SET0;
  volatile uint32_t Y2R_SET1;
  volatile uint32_t R2Y_SET0;
  volatile uint32_t R2Y_SET1;
  volatile uint32_t R2Y_SET2;
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t DMA_CHER;
  volatile uint32_t DMA_CHDR;
  volatile uint32_t DMA_CHSR;
  volatile uint32_t DMA_P_ADDR;
  volatile uint32_t DMA_P_CTRL;
  volatile uint32_t DMA_P_DSCR;
  volatile uint32_t DMA_C_ADDR;
  volatile uint32_t DMA_C_CTRL;
  volatile uint32_t DMA_C_DSCR;
  volatile uint32_t RESERVED_5C[34];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_isi_t;

#define ZL_ISI ((zl_isi_t *)0x4004C000u)
typedef struct {
  volatile uint32_t MCFG_0_;
  volatile uint32_t MCFG_1_;
  volatile uint32_t MCFG_2_;
  volatile uint32_t MCFG_3_;
  volatile uint32_t MCFG_4_;
  volatile uint32_t MCFG_5_;
  volatile uint32_t MCFG_6_;
  volatile uint32_t MCFG_7_;
  volatile uint32_t MCFG_8_;
  volatile uint32_t MCFG_9_;
  volatile uint32_t MCFG_10_;
  volatile uint32_t MCFG_11_;
  volatile uint32_t MCFG_12_;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t SCFG_0_;
  volatile uint32_t SCFG_1_;
  volatile uint32_t SCFG_2_;
  volatile uint32_t SCFG_3_;
  volatile uint32_t SCFG_4_;
  volatile uint32_t SCFG_5_;
  volatile uint32_t SCFG_6_;
  volatile uint32_t SCFG_7_;
  volatile uint32_t SCFG_8_;
  volatile uint32_t RESERVED_64[7];
  volatile uint32_t MATRIX_PR_0_PRAS;
  volatile uint32_t MATRIX_PR_0_PRBS;
  volatile uint32_t MATRIX_PR_1_PRAS;
  volatile uint32_t MATRIX_PR_1_PRBS;
  volatile uint32_t MATRIX_PR_2_PRAS;
  volatile uint32_t MATRIX_PR_2_PRBS;
  volatile uint32_t MATRIX_PR_3_PRAS;
  volatile uint32_t MATRIX_PR_3_PRBS;
  volatile uint32_t MATRIX_PR_4_PRAS;
  volatile uint32_t MATRIX_PR_4_PRBS;
  volatile uint32_t MATRIX_PR_5_PRAS;
  volatile uint32_t MATRIX_PR_5_PRBS;
  volatile uint32_t MATRIX_PR_6_PRAS;
  volatile uint32_t MATRIX_PR_6_PRBS;
  volatile uint32_t MATRIX_PR_7_PRAS;
  volatile uint32_t MATRIX_PR_7_PRBS;
  volatile uint32_t MATRIX_PR_8_PRAS;
  volatile uint32_t MATRIX_PR_8_PRBS;
  volatile uint32_t RESERVED_C8[14];
  volatile uint32_t MRCR;
  volatile uint32_t RESERVED_104[3];
  volatile uint32_t CCFG_CAN0;
  volatile uint32_t CCFG_SYSIO;
  volatile uint32_t CCFG_PCCR;
  volatile uint32_t CCFG_DYNCKG;
  volatile uint32_t RESERVED_120;
  volatile uint32_t CCFG_SMCNFCS;
  volatile uint32_t RESERVED_128[47];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_matrix_t;

#define ZL_MATRIX ((zl_matrix_t *)0x40088000u)
typedef struct {
  volatile uint32_t CREL;
  volatile uint32_t ENDN;
  volatile uint32_t CUST;
  volatile uint32_t DBTP;
  volatile uint32_t TEST;
  volatile uint32_t RWD;
  volatile uint32_t CCCR;
  volatile uint32_t NBTP;
  volatile uint32_t TSCC;
  volatile uint32_t TSCV;
  volatile uint32_t TOCC;
  volatile uint32_t TOCV;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t ECR;
  volatile uint32_t PSR;
  volatile uint32_t TDCR;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t IR;
  volatile uint32_t IE;
  volatile uint32_t ILS;
  volatile uint32_t ILE;
  volatile uint32_t RESERVED_60[8];
  volatile uint32_t GFC;
  volatile uint32_t SIDFC;
  volatile uint32_t XIDFC;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t XIDAM;
  volatile uint32_t HPMS;
  volatile uint32_t NDAT1;
  volatile uint32_t NDAT2;
  volatile uint32_t RXF0C;
  volatile uint32_t RXF0S;
  volatile uint32_t RXF0A;
  volatile uint32_t RXBC;
  volatile uint32_t RXF1C;
  volatile uint32_t RXF1S;
  volatile uint32_t RXF1A;
  volatile uint32_t RXESC;
  volatile uint32_t TXBC;
  volatile uint32_t TXFQS;
  volatile uint32_t TXESC;
  volatile uint32_t TXBRP;
  volatile uint32_t TXBAR;
  volatile uint32_t TXBCR;
  volatile uint32_t TXBTO;
  volatile uint32_t TXBCF;
  volatile uint32_t TXBTIE;
  volatile uint32_t TXBCIE;
  volatile uint32_t RESERVED_E8[2];
  volatile uint32_t TXEFC;
  volatile uint32_t TXEFS;
  volatile uint32_t TXEFA;
} zl_mcan0_t;

#define ZL_MCAN0 ((zl_mcan0_t *)0x40030000u)
#define ZL_MCAN1 ((zl_mcan0_t *)0x40034000u)
typedef struct {
  volatile uint32_t MLBC0;
  volatile uint32_t RESERVED_4[2];
  volatile uint32_t MS0;
  volatile uint32_t RESERVED_10;
  volatile uint32_t MS1;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t MSS;
  volatile uint32_t MSD;
  volatile uint32_t RESERVED_28;
  volatile uint32_t MIEN;
  volatile uint32_t RESERVED_30[3];
  volatile uint32_t MLBC1;
  volatile uint32_t RESERVED_40[16];
  volatile uint32_t HCTL;
  volatile uint32_t RESERVED_84;
  volatile uint32_t HCMR_0_;
  volatile uint32_t HCMR_1_;
  volatile uint32_t HCER_0_;
  volatile uint32_t HCER_1_;
  volatile uint32_t HCBR_0_;
  volatile uint32_t HCBR_1_;
  volatile uint32_t RESERVED_A0[8];
  volatile uint32_t MDAT_0_;
  volatile uint32_t MDAT_1_;
  volatile uint32_t MDAT_2_;
  volatile uint32_t MDAT_3_;
  volatile uint32_t MDWE_0_;
  volatile uint32_t MDWE_1_;
  volatile uint32_t MDWE_2_;
  volatile uint32_t MDWE_3_;
  volatile uint32_t MCTL;
  volatile uint32_t MADR;
  volatile uint32_t RESERVED_E8[182];
  volatile uint32_t ACTL;
  volatile uint32_t RESERVED_3C4[3];
  volatile uint32_t ACSR_0_;
  volatile uint32_t ACSR_1_;
  volatile uint32_t ACMR_0_;
  volatile uint32_t ACMR_1_;
} zl_mlb_t;

#define ZL_MLB ((zl_mlb_t *)0x40068000u)
typedef struct {
  volatile uint32_t PER;
  volatile uint32_t PDR;
  volatile uint32_t PSR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OER;
  volatile uint32_t ODR;
  volatile uint32_t OSR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t IFER;
  volatile uint32_t IFDR;
  volatile uint32_t IFSR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t SODR;
  volatile uint32_t CODR;
  volatile uint32_t ODSR;
  volatile uint32_t PDSR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t MDER;
  volatile uint32_t MDDR;
  volatile uint32_t MDSR;
  volatile uint32_t RESERVED_5C;
  volatile uint32_t PUDR;
  volatile uint32_t PUER;
  volatile uint32_t PUSR;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t ABCDSR_0_;
  volatile uint32_t ABCDSR_1_;
  volatile uint32_t RESERVED_78[2];
  volatile uint32_t IFSCDR;
  volatile uint32_t IFSCER;
  volatile uint32_t IFSCSR;
  volatile uint32_t SCDR;
  volatile uint32_t PPDDR;
  volatile uint32_t PPDER;
  volatile uint32_t PPDSR;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t OWER;
  volatile uint32_t OWDR;
  volatile uint32_t OWSR;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t AIMER;
  volatile uint32_t AIMDR;
  volatile uint32_t AIMMR;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t ESR;
  volatile uint32_t LSR;
  volatile uint32_t ELSR;
  volatile uint32_t RESERVED_CC;
  volatile uint32_t FELLSR;
  volatile uint32_t REHLSR;
  volatile uint32_t FRLHSR;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t LOCKSR;
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t SCHMITT;
  volatile uint32_t RESERVED_104[5];
  volatile uint32_t DRIVER;
  volatile uint32_t RESERVED_11C[13];
  volatile uint32_t PCMR;
  volatile uint32_t PCIER;
  volatile uint32_t PCIDR;
  volatile uint32_t PCIMR;
  volatile uint32_t PCISR;
  volatile uint32_t PCRHR;
} zl_pioa_t;

#define ZL_PIOA ((zl_pioa_t *)0x400E0E00u)
#define ZL_PIOB ((zl_pioa_t *)0x400E1000u)
#define ZL_PIOC ((zl_pioa_t *)0x400E1200u)
#define ZL_PIOD ((zl_pioa_t *)0x400E1400u)
#define ZL_PIOE ((zl_pioa_t *)0x400E1600u)
typedef struct {
  volatile uint32_t SCER;
  volatile uint32_t SCDR;
  volatile uint32_t SCSR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t PCER0;
  volatile uint32_t PCDR0;
  volatile uint32_t PCSR0;
  volatile uint32_t CKGR_UCKR;
  volatile uint32_t CKGR_MOR;
  volatile uint32_t CKGR_MCFR;
  volatile uint32_t CKGR_PLLAR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t MCKR;
  volatile uint32_t RESERVED_34;
  volatile uint32_t USB;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t PCK_0_;
  volatile uint32_t PCK_1_;
  volatile uint32_t PCK_2_;
  volatile uint32_t PCK_3_;
  volatile uint32_t PCK_4_;
  volatile uint32_t PCK_5_;
  volatile uint32_t PCK_6_;
  volatile uint32_t PCK_7_;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t SR;
  volatile uint32_t IMR;
  volatile uint32_t FSMR;
  volatile uint32_t FSPR;
  volatile uint32_t FOCR;
  volatile uint32_t RESERVED_7C[26];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t PCER1;
  volatile uint32_t PCDR1;
  volatile uint32_t PCSR1;
  volatile uint32_t PCR;
  volatile uint32_t OCR;
  volatile uint32_t SLPWK_ER0;
  volatile uint32_t SLPWK_DR0;
  volatile uint32_t SLPWK_SR0;
  volatile uint32_t SLPWK_ASR0;
  volatile uint32_t RESERVED_124[3];
  volatile uint32_t PMMR;
  volatile uint32_t SLPWK_ER1;
  volatile uint32_t SLPWK_DR1;
  volatile uint32_t SLPWK_SR1;
  volatile uint32_t SLPWK_ASR1;
  volatile uint32_t SLPWK_AIPR;
} zl_pmc_t;

#define ZL_PMC ((zl_pmc_t *)0x400E0600u)
typedef struct {
  volatile uint32_t CLK;
  volatile uint32_t ENA;
  volatile uint32_t DIS;
  volatile uint32_t SR;
  volatile uint32_t IER1;
  volatile uint32_t IDR1;
  volatile uint32_t IMR1;
  volatile uint32_t ISR1;
  volatile uint32_t SCM;
  volatile uint32_t DMAR;
  volatile uint32_t SCUC;
  volatile uint32_t SCUP;
  volatile uint32_t SCUPUPD;
  volatile uint32_t IER2;
  volatile uint32_t IDR2;
  volatile uint32_t IMR2;
  volatile uint32_t ISR2;
  volatile uint32_t OOV;
  volatile uint32_t OS;
  volatile uint32_t OSS;
  volatile uint32_t OSC;
  volatile uint32_t OSSUPD;
  volatile uint32_t OSCUPD;
  volatile uint32_t FMR;
  volatile uint32_t FSR;
  volatile uint32_t FCR;
  volatile uint32_t FPV1;
  volatile uint32_t FPE;
  volatile uint32_t RESERVED_70[3];
  volatile uint32_t ELMR_0_;
  volatile uint32_t ELMR_1_;
  volatile uint32_t RESERVED_84[7];
  volatile uint32_t SSPR;
  volatile uint32_t SSPUP;
  volatile uint32_t RESERVED_A8[2];
  volatile uint32_t SMMR;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t FPV2;
  volatile uint32_t RESERVED_C4[8];
  volatile uint32_t WPCR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[17];
  volatile uint32_t PWM_CMP_0_CMPV;
  volatile uint32_t PWM_CMP_0_CMPVUPD;
  volatile uint32_t PWM_CMP_0_CMPM;
  volatile uint32_t PWM_CMP_0_CMPMUPD;
  volatile uint32_t PWM_CMP_1_CMPV;
  volatile uint32_t PWM_CMP_1_CMPVUPD;
  volatile uint32_t PWM_CMP_1_CMPM;
  volatile uint32_t PWM_CMP_1_CMPMUPD;
  volatile uint32_t PWM_CMP_2_CMPV;
  volatile uint32_t PWM_CMP_2_CMPVUPD;
  volatile uint32_t PWM_CMP_2_CMPM;
  volatile uint32_t PWM_CMP_2_CMPMUPD;
  volatile uint32_t PWM_CMP_3_CMPV;
  volatile uint32_t PWM_CMP_3_CMPVUPD;
  volatile uint32_t PWM_CMP_3_CMPM;
  volatile uint32_t PWM_CMP_3_CMPMUPD;
  volatile uint32_t PWM_CMP_4_CMPV;
  volatile uint32_t PWM_CMP_4_CMPVUPD;
  volatile uint32_t PWM_CMP_4_CMPM;
  volatile uint32_t PWM_CMP_4_CMPMUPD;
  volatile uint32_t PWM_CMP_5_CMPV;
  volatile uint32_t PWM_CMP_5_CMPVUPD;
  volatile uint32_t PWM_CMP_5_CMPM;
  volatile uint32_t PWM_CMP_5_CMPMUPD;
  volatile uint32_t PWM_CMP_6_CMPV;
  volatile uint32_t PWM_CMP_6_CMPVUPD;
  volatile uint32_t PWM_CMP_6_CMPM;
  volatile uint32_t PWM_CMP_6_CMPMUPD;
  volatile uint32_t PWM_CMP_7_CMPV;
  volatile uint32_t PWM_CMP_7_CMPVUPD;
  volatile uint32_t PWM_CMP_7_CMPM;
  volatile uint32_t PWM_CMP_7_CMPMUPD;
  volatile uint32_t RESERVED_1B0[20];
  volatile uint32_t PWM_CH_NUM_0_CMR;
  volatile uint32_t PWM_CH_NUM_0_CDTY;
  volatile uint32_t PWM_CH_NUM_0_CDTYUPD;
  volatile uint32_t PWM_CH_NUM_0_CPRD;
  volatile uint32_t PWM_CH_NUM_0_CPRDUPD;
  volatile uint32_t PWM_CH_NUM_0_CCNT;
  volatile uint32_t PWM_CH_NUM_0_DT;
  volatile uint32_t PWM_CH_NUM_0_DTUPD;
  volatile uint32_t PWM_CH_NUM_1_CMR;
  volatile uint32_t PWM_CH_NUM_1_CDTY;
  volatile uint32_t PWM_CH_NUM_1_CDTYUPD;
  volatile uint32_t PWM_CH_NUM_1_CPRD;
  volatile uint32_t PWM_CH_NUM_1_CPRDUPD;
  volatile uint32_t PWM_CH_NUM_1_CCNT;
  volatile uint32_t PWM_CH_NUM_1_DT;
  volatile uint32_t PWM_CH_NUM_1_DTUPD;
  volatile uint32_t PWM_CH_NUM_2_CMR;
  volatile uint32_t PWM_CH_NUM_2_CDTY;
  volatile uint32_t PWM_CH_NUM_2_CDTYUPD;
  volatile uint32_t PWM_CH_NUM_2_CPRD;
  volatile uint32_t PWM_CH_NUM_2_CPRDUPD;
  volatile uint32_t PWM_CH_NUM_2_CCNT;
  volatile uint32_t PWM_CH_NUM_2_DT;
  volatile uint32_t PWM_CH_NUM_2_DTUPD;
  volatile uint32_t PWM_CH_NUM_3_CMR;
  volatile uint32_t PWM_CH_NUM_3_CDTY;
  volatile uint32_t PWM_CH_NUM_3_CDTYUPD;
  volatile uint32_t PWM_CH_NUM_3_CPRD;
  volatile uint32_t PWM_CH_NUM_3_CPRDUPD;
  volatile uint32_t PWM_CH_NUM_3_CCNT;
  volatile uint32_t PWM_CH_NUM_3_DT;
  volatile uint32_t PWM_CH_NUM_3_DTUPD;
  volatile uint32_t RESERVED_280[96];
  volatile uint32_t CMUPD0;
  volatile uint32_t RESERVED_404[7];
  volatile uint32_t CMUPD1;
  volatile uint32_t RESERVED_424[2];
  volatile uint32_t ETRG1;
  volatile uint32_t LEBR1;
  volatile uint32_t RESERVED_434[3];
  volatile uint32_t CMUPD2;
  volatile uint32_t RESERVED_444[2];
  volatile uint32_t ETRG2;
  volatile uint32_t LEBR2;
  volatile uint32_t RESERVED_454[3];
  volatile uint32_t CMUPD3;
} zl_pwm0_t;

#define ZL_PWM0 ((zl_pwm0_t *)0x40020000u)
#define ZL_PWM1 ((zl_pwm0_t *)0x4005C000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t RDR;
  volatile uint32_t TDR;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t SCR;
  volatile uint32_t RESERVED_24[3];
  volatile uint32_t IAR;
  volatile uint32_t ICR;
  volatile uint32_t IFR;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t SMR;
  volatile uint32_t SKR;
  volatile uint32_t RESERVED_48[39];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_qspi_t;

#define ZL_QSPI ((zl_qspi_t *)0x4007C000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t MR;
} zl_rstc_t;

#define ZL_RSTC ((zl_rstc_t *)0x400E1800u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t SR;
} zl_rswdt_t;

#define ZL_RSWDT ((zl_rswdt_t *)0x400E1900u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t TIMR;
  volatile uint32_t CALR;
  volatile uint32_t TIMALR;
  volatile uint32_t CALALR;
  volatile uint32_t SR;
  volatile uint32_t SCCR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t VER;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x400E1860u)
typedef struct {
  volatile uint32_t MR;
  volatile uint32_t AR;
  volatile uint32_t VR;
  volatile uint32_t SR;
} zl_rtt_t;

#define ZL_RTT ((zl_rtt_t *)0x400E1830u)
typedef struct {
  volatile uint32_t MR;
  volatile uint32_t TR;
  volatile uint32_t CR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t LPR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t MDR;
  volatile uint32_t CFR1;
  volatile uint32_t OCMS;
  volatile uint32_t OCMS_KEY1;
  volatile uint32_t OCMS_KEY2;
} zl_sdramc_t;

#define ZL_SDRAMC ((zl_sdramc_t *)0x40084000u)
typedef struct {
  volatile uint32_t SMC_CS_NUMBER_0_SETUP;
  volatile uint32_t SMC_CS_NUMBER_0_PULSE;
  volatile uint32_t SMC_CS_NUMBER_0_CYCLE;
  volatile uint32_t SMC_CS_NUMBER_0_MODE;
  volatile uint32_t SMC_CS_NUMBER_1_SETUP;
  volatile uint32_t SMC_CS_NUMBER_1_PULSE;
  volatile uint32_t SMC_CS_NUMBER_1_CYCLE;
  volatile uint32_t SMC_CS_NUMBER_1_MODE;
  volatile uint32_t SMC_CS_NUMBER_2_SETUP;
  volatile uint32_t SMC_CS_NUMBER_2_PULSE;
  volatile uint32_t SMC_CS_NUMBER_2_CYCLE;
  volatile uint32_t SMC_CS_NUMBER_2_MODE;
  volatile uint32_t SMC_CS_NUMBER_3_SETUP;
  volatile uint32_t SMC_CS_NUMBER_3_PULSE;
  volatile uint32_t SMC_CS_NUMBER_3_CYCLE;
  volatile uint32_t SMC_CS_NUMBER_3_MODE;
  volatile uint32_t RESERVED_40[16];
  volatile uint32_t OCMS;
  volatile uint32_t KEY1;
  volatile uint32_t KEY2;
  volatile uint32_t RESERVED_8C[22];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_smc_t;

#define ZL_SMC ((zl_smc_t *)0x40080000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t RDR;
  volatile uint32_t TDR;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t RESERVED_20[4];
  volatile uint32_t CSR_0_;
  volatile uint32_t CSR_1_;
  volatile uint32_t CSR_2_;
  volatile uint32_t CSR_3_;
  volatile uint32_t RESERVED_40[41];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_spi0_t;

#define ZL_SPI0 ((zl_spi0_t *)0x40008000u)
#define ZL_SPI1 ((zl_spi0_t *)0x40058000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t CMR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t RCMR;
  volatile uint32_t RFMR;
  volatile uint32_t TCMR;
  volatile uint32_t TFMR;
  volatile uint32_t RHR;
  volatile uint32_t THR;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t RSHR;
  volatile uint32_t TSHR;
  volatile uint32_t RC0R;
  volatile uint32_t RC1R;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t RESERVED_50[37];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_ssc_t;

#define ZL_SSC ((zl_ssc_t *)0x40004000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SMMR;
  volatile uint32_t MR;
  volatile uint32_t WUMR;
  volatile uint32_t WUIR;
  volatile uint32_t SR;
  volatile uint32_t RESERVED_18[47];
  volatile uint32_t SYSC_WPMR;
} zl_supc_t;

#define ZL_SUPC ((zl_supc_t *)0x400E1810u)
typedef struct {
  volatile uint32_t TC_CHANNEL_0_CCR;
  union {
    volatile uint32_t TC_CHANNEL_0_CMR_CAPTURE_MODE;
    volatile uint32_t TC_CHANNEL_0_CMR_WAVEFORM_MODE;
  };
  volatile uint32_t TC_CHANNEL_0_SMMR;
  volatile uint32_t TC_CHANNEL_0_RAB;
  volatile uint32_t TC_CHANNEL_0_CV;
  volatile uint32_t TC_CHANNEL_0_RA;
  volatile uint32_t TC_CHANNEL_0_RB;
  volatile uint32_t TC_CHANNEL_0_RC;
  volatile uint32_t TC_CHANNEL_0_SR;
  volatile uint32_t TC_CHANNEL_0_IER;
  volatile uint32_t TC_CHANNEL_0_IDR;
  volatile uint32_t TC_CHANNEL_0_IMR;
  volatile uint32_t TC_CHANNEL_0_EMR;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t TC_CHANNEL_1_CCR;
  union {
    volatile uint32_t TC_CHANNEL_1_CMR_CAPTURE_MODE;
    volatile uint32_t TC_CHANNEL_1_CMR_WAVEFORM_MODE;
  };
  volatile uint32_t TC_CHANNEL_1_SMMR;
  volatile uint32_t TC_CHANNEL_1_RAB;
  volatile uint32_t TC_CHANNEL_1_CV;
  volatile uint32_t TC_CHANNEL_1_RA;
  volatile uint32_t TC_CHANNEL_1_RB;
  volatile uint32_t TC_CHANNEL_1_RC;
  volatile uint32_t TC_CHANNEL_1_SR;
  volatile uint32_t TC_CHANNEL_1_IER;
  volatile uint32_t TC_CHANNEL_1_IDR;
  volatile uint32_t TC_CHANNEL_1_IMR;
  volatile uint32_t TC_CHANNEL_1_EMR;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t TC_CHANNEL_2_CCR;
  union {
    volatile uint32_t TC_CHANNEL_2_CMR_CAPTURE_MODE;
    volatile uint32_t TC_CHANNEL_2_CMR_WAVEFORM_MODE;
  };
  volatile uint32_t TC_CHANNEL_2_SMMR;
  volatile uint32_t TC_CHANNEL_2_RAB;
  volatile uint32_t TC_CHANNEL_2_CV;
  volatile uint32_t TC_CHANNEL_2_RA;
  volatile uint32_t TC_CHANNEL_2_RB;
  volatile uint32_t TC_CHANNEL_2_RC;
  volatile uint32_t TC_CHANNEL_2_SR;
  volatile uint32_t TC_CHANNEL_2_IER;
  volatile uint32_t TC_CHANNEL_2_IDR;
  volatile uint32_t TC_CHANNEL_2_IMR;
  volatile uint32_t TC_CHANNEL_2_EMR;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t BCR;
  volatile uint32_t BMR;
  volatile uint32_t QIER;
  volatile uint32_t QIDR;
  volatile uint32_t QIMR;
  volatile uint32_t QISR;
  volatile uint32_t FMR;
  volatile uint32_t RESERVED_DC[2];
  volatile uint32_t WPMR;
} zl_tc0_t;

#define ZL_TC0 ((zl_tc0_t *)0x4000C000u)
#define ZL_TC1 ((zl_tc0_t *)0x40010000u)
#define ZL_TC2 ((zl_tc0_t *)0x40014000u)
#define ZL_TC3 ((zl_tc0_t *)0x40054000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t RESERVED_4[3];
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ISR;
  volatile uint32_t RESERVED_20[12];
  volatile uint32_t ODATA;
} zl_trng_t;

#define ZL_TRNG ((zl_trng_t *)0x40070000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MMR;
  volatile uint32_t SMR;
  volatile uint32_t IADR;
  volatile uint32_t CWGR;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t RHR;
  volatile uint32_t THR;
  volatile uint32_t SMBTR;
  volatile uint32_t RESERVED_3C[2];
  volatile uint32_t FILTR;
  volatile uint32_t RESERVED_48;
  volatile uint32_t SWMR;
  volatile uint32_t RESERVED_50[37];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_twihs0_t;

#define ZL_TWIHS0 ((zl_twihs0_t *)0x40018000u)
#define ZL_TWIHS1 ((zl_twihs0_t *)0x4001C000u)
#define ZL_TWIHS2 ((zl_twihs0_t *)0x40060000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t SR;
  volatile uint32_t RHR;
  volatile uint32_t THR;
  volatile uint32_t BRGR;
  volatile uint32_t CMPR;
  volatile uint32_t RESERVED_28[47];
  volatile uint32_t WPMR;
} zl_uart0_t;

#define ZL_UART0 ((zl_uart0_t *)0x400E0800u)
#define ZL_UART1 ((zl_uart0_t *)0x400E0A00u)
#define ZL_UART2 ((zl_uart0_t *)0x400E1A00u)
#define ZL_UART3 ((zl_uart0_t *)0x400E1C00u)
#define ZL_UART4 ((zl_uart0_t *)0x400E1E00u)
typedef struct {
  union {
    volatile uint32_t US_CR_USART_MODE;
    volatile uint32_t US_CR_SPI_MODE;
    volatile uint32_t US_CR_LIN_MODE;
  };
  union {
    volatile uint32_t US_MR_USART_MODE;
    volatile uint32_t US_MR_SPI_MODE;
  };
  union {
    volatile uint32_t US_IER_USART_MODE;
    volatile uint32_t US_IER_SPI_MODE;
    volatile uint32_t US_IER_LIN_MODE;
    volatile uint32_t US_IER_LON_MODE;
  };
  union {
    volatile uint32_t US_IDR_USART_MODE;
    volatile uint32_t US_IDR_SPI_MODE;
    volatile uint32_t US_IDR_LIN_MODE;
    volatile uint32_t US_IDR_LON_MODE;
  };
  union {
    volatile uint32_t US_IMR_USART_MODE;
    volatile uint32_t US_IMR_SPI_MODE;
    volatile uint32_t US_IMR_LIN_MODE;
    volatile uint32_t US_IMR_LON_MODE;
  };
  union {
    volatile uint32_t US_CSR_USART_MODE;
    volatile uint32_t US_CSR_SPI_MODE;
    volatile uint32_t US_CSR_LIN_MODE;
    volatile uint32_t US_CSR_LON_MODE;
  };
  volatile uint32_t US_RHR;
  volatile uint32_t US_THR;
  volatile uint32_t US_BRGR;
  volatile uint32_t US_RTOR;
  union {
    volatile uint32_t US_TTGR_USART_MODE;
    volatile uint32_t US_TTGR_LON_MODE;
  };
  volatile uint32_t RESERVED_2C[5];
  union {
    volatile uint32_t US_FIDI_USART_MODE;
    volatile uint32_t US_FIDI_LON_MODE;
  };
  volatile uint32_t US_NER;
  volatile uint32_t RESERVED_48;
  volatile uint32_t US_IF;
  volatile uint32_t US_MAN;
  volatile uint32_t US_LINMR;
  volatile uint32_t US_LINIR;
  volatile uint32_t US_LINBRR;
  volatile uint32_t US_LONMR;
  volatile uint32_t US_LONPR;
  volatile uint32_t US_LONDL;
  volatile uint32_t US_LONL2HDR;
  volatile uint32_t US_LONBL;
  volatile uint32_t US_LONB1TX;
  volatile uint32_t US_LONB1RX;
  volatile uint32_t US_LONPRIO;
  volatile uint32_t US_IDTTX;
  volatile uint32_t US_IDTRX;
  volatile uint32_t US_ICDIFF;
  volatile uint32_t RESERVED_8C[22];
  volatile uint32_t US_WPMR;
  volatile uint32_t US_WPSR;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40024000u)
#define ZL_USART1 ((zl_usart0_t *)0x40028000u)
#define ZL_USART2 ((zl_usart0_t *)0x4002C000u)
typedef struct {
  volatile uint32_t DEVCTRL;
  volatile uint32_t DEVISR;
  volatile uint32_t DEVICR;
  volatile uint32_t DEVIFR;
  volatile uint32_t DEVIMR;
  volatile uint32_t DEVIDR;
  volatile uint32_t DEVIER;
  volatile uint32_t DEVEPT;
  volatile uint32_t DEVFNUM;
  volatile uint32_t RESERVED_24[55];
  volatile uint32_t DEVEPTCFG_0_;
  volatile uint32_t DEVEPTCFG_1_;
  volatile uint32_t DEVEPTCFG_2_;
  volatile uint32_t DEVEPTCFG_3_;
  volatile uint32_t DEVEPTCFG_4_;
  volatile uint32_t DEVEPTCFG_5_;
  volatile uint32_t DEVEPTCFG_6_;
  volatile uint32_t DEVEPTCFG_7_;
  volatile uint32_t DEVEPTCFG_8_;
  volatile uint32_t DEVEPTCFG_9_;
  volatile uint32_t RESERVED_128[2];
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_0_;
    volatile uint32_t DEVEPTISR_ISO_MODE_0_;
    volatile uint32_t DEVEPTISR_BLK_MODE_0_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_1_;
    volatile uint32_t DEVEPTISR_ISO_MODE_1_;
    volatile uint32_t DEVEPTISR_BLK_MODE_1_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_2_;
    volatile uint32_t DEVEPTISR_ISO_MODE_2_;
    volatile uint32_t DEVEPTISR_BLK_MODE_2_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_3_;
    volatile uint32_t DEVEPTISR_ISO_MODE_3_;
    volatile uint32_t DEVEPTISR_BLK_MODE_3_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_4_;
    volatile uint32_t DEVEPTISR_ISO_MODE_4_;
    volatile uint32_t DEVEPTISR_BLK_MODE_4_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_5_;
    volatile uint32_t DEVEPTISR_ISO_MODE_5_;
    volatile uint32_t DEVEPTISR_BLK_MODE_5_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_6_;
    volatile uint32_t DEVEPTISR_ISO_MODE_6_;
    volatile uint32_t DEVEPTISR_BLK_MODE_6_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_7_;
    volatile uint32_t DEVEPTISR_ISO_MODE_7_;
    volatile uint32_t DEVEPTISR_BLK_MODE_7_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_8_;
    volatile uint32_t DEVEPTISR_ISO_MODE_8_;
    volatile uint32_t DEVEPTISR_BLK_MODE_8_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t DEVEPTISR_CTRL_MODE_9_;
    volatile uint32_t DEVEPTISR_ISO_MODE_9_;
    volatile uint32_t DEVEPTISR_BLK_MODE_9_;
    volatile uint32_t DEVEPTISR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_158[2];
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_0_;
    volatile uint32_t DEVEPTICR_ISO_MODE_0_;
    volatile uint32_t DEVEPTICR_BLK_MODE_0_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_1_;
    volatile uint32_t DEVEPTICR_ISO_MODE_1_;
    volatile uint32_t DEVEPTICR_BLK_MODE_1_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_2_;
    volatile uint32_t DEVEPTICR_ISO_MODE_2_;
    volatile uint32_t DEVEPTICR_BLK_MODE_2_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_3_;
    volatile uint32_t DEVEPTICR_ISO_MODE_3_;
    volatile uint32_t DEVEPTICR_BLK_MODE_3_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_4_;
    volatile uint32_t DEVEPTICR_ISO_MODE_4_;
    volatile uint32_t DEVEPTICR_BLK_MODE_4_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_5_;
    volatile uint32_t DEVEPTICR_ISO_MODE_5_;
    volatile uint32_t DEVEPTICR_BLK_MODE_5_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_6_;
    volatile uint32_t DEVEPTICR_ISO_MODE_6_;
    volatile uint32_t DEVEPTICR_BLK_MODE_6_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_7_;
    volatile uint32_t DEVEPTICR_ISO_MODE_7_;
    volatile uint32_t DEVEPTICR_BLK_MODE_7_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_8_;
    volatile uint32_t DEVEPTICR_ISO_MODE_8_;
    volatile uint32_t DEVEPTICR_BLK_MODE_8_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t DEVEPTICR_CTRL_MODE_9_;
    volatile uint32_t DEVEPTICR_ISO_MODE_9_;
    volatile uint32_t DEVEPTICR_BLK_MODE_9_;
    volatile uint32_t DEVEPTICR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_188[2];
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_0_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_0_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_0_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_1_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_1_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_1_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_2_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_2_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_2_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_3_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_3_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_3_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_4_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_4_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_4_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_5_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_5_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_5_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_6_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_6_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_6_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_7_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_7_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_7_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_8_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_8_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_8_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t DEVEPTIFR_CTRL_MODE_9_;
    volatile uint32_t DEVEPTIFR_ISO_MODE_9_;
    volatile uint32_t DEVEPTIFR_BLK_MODE_9_;
    volatile uint32_t DEVEPTIFR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_1B8[2];
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_0_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_0_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_0_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_1_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_1_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_1_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_2_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_2_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_2_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_3_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_3_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_3_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_4_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_4_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_4_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_5_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_5_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_5_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_6_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_6_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_6_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_7_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_7_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_7_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_8_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_8_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_8_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t DEVEPTIMR_CTRL_MODE_9_;
    volatile uint32_t DEVEPTIMR_ISO_MODE_9_;
    volatile uint32_t DEVEPTIMR_BLK_MODE_9_;
    volatile uint32_t DEVEPTIMR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_1E8[2];
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_0_;
    volatile uint32_t DEVEPTIER_ISO_MODE_0_;
    volatile uint32_t DEVEPTIER_BLK_MODE_0_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_1_;
    volatile uint32_t DEVEPTIER_ISO_MODE_1_;
    volatile uint32_t DEVEPTIER_BLK_MODE_1_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_2_;
    volatile uint32_t DEVEPTIER_ISO_MODE_2_;
    volatile uint32_t DEVEPTIER_BLK_MODE_2_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_3_;
    volatile uint32_t DEVEPTIER_ISO_MODE_3_;
    volatile uint32_t DEVEPTIER_BLK_MODE_3_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_4_;
    volatile uint32_t DEVEPTIER_ISO_MODE_4_;
    volatile uint32_t DEVEPTIER_BLK_MODE_4_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_5_;
    volatile uint32_t DEVEPTIER_ISO_MODE_5_;
    volatile uint32_t DEVEPTIER_BLK_MODE_5_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_6_;
    volatile uint32_t DEVEPTIER_ISO_MODE_6_;
    volatile uint32_t DEVEPTIER_BLK_MODE_6_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_7_;
    volatile uint32_t DEVEPTIER_ISO_MODE_7_;
    volatile uint32_t DEVEPTIER_BLK_MODE_7_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_8_;
    volatile uint32_t DEVEPTIER_ISO_MODE_8_;
    volatile uint32_t DEVEPTIER_BLK_MODE_8_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t DEVEPTIER_CTRL_MODE_9_;
    volatile uint32_t DEVEPTIER_ISO_MODE_9_;
    volatile uint32_t DEVEPTIER_BLK_MODE_9_;
    volatile uint32_t DEVEPTIER_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_218[2];
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_0_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_0_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_0_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_1_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_1_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_1_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_2_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_2_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_2_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_3_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_3_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_3_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_4_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_4_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_4_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_5_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_5_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_5_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_6_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_6_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_6_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_7_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_7_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_7_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_8_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_8_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_8_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t DEVEPTIDR_CTRL_MODE_9_;
    volatile uint32_t DEVEPTIDR_ISO_MODE_9_;
    volatile uint32_t DEVEPTIDR_BLK_MODE_9_;
    volatile uint32_t DEVEPTIDR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_248[50];
  volatile uint32_t USBHS_DEVDMA_0_DEVDMANXTDSC;
  volatile uint32_t USBHS_DEVDMA_0_DEVDMAADDRESS;
  volatile uint32_t USBHS_DEVDMA_0_DEVDMACONTROL;
  volatile uint32_t USBHS_DEVDMA_0_DEVDMASTATUS;
  volatile uint32_t USBHS_DEVDMA_1_DEVDMANXTDSC;
  volatile uint32_t USBHS_DEVDMA_1_DEVDMAADDRESS;
  volatile uint32_t USBHS_DEVDMA_1_DEVDMACONTROL;
  volatile uint32_t USBHS_DEVDMA_1_DEVDMASTATUS;
  volatile uint32_t USBHS_DEVDMA_2_DEVDMANXTDSC;
  volatile uint32_t USBHS_DEVDMA_2_DEVDMAADDRESS;
  volatile uint32_t USBHS_DEVDMA_2_DEVDMACONTROL;
  volatile uint32_t USBHS_DEVDMA_2_DEVDMASTATUS;
  volatile uint32_t USBHS_DEVDMA_3_DEVDMANXTDSC;
  volatile uint32_t USBHS_DEVDMA_3_DEVDMAADDRESS;
  volatile uint32_t USBHS_DEVDMA_3_DEVDMACONTROL;
  volatile uint32_t USBHS_DEVDMA_3_DEVDMASTATUS;
  volatile uint32_t USBHS_DEVDMA_4_DEVDMANXTDSC;
  volatile uint32_t USBHS_DEVDMA_4_DEVDMAADDRESS;
  volatile uint32_t USBHS_DEVDMA_4_DEVDMACONTROL;
  volatile uint32_t USBHS_DEVDMA_4_DEVDMASTATUS;
  volatile uint32_t USBHS_DEVDMA_5_DEVDMANXTDSC;
  volatile uint32_t USBHS_DEVDMA_5_DEVDMAADDRESS;
  volatile uint32_t USBHS_DEVDMA_5_DEVDMACONTROL;
  volatile uint32_t USBHS_DEVDMA_5_DEVDMASTATUS;
  volatile uint32_t USBHS_DEVDMA_6_DEVDMANXTDSC;
  volatile uint32_t USBHS_DEVDMA_6_DEVDMAADDRESS;
  volatile uint32_t USBHS_DEVDMA_6_DEVDMACONTROL;
  volatile uint32_t USBHS_DEVDMA_6_DEVDMASTATUS;
  volatile uint32_t RESERVED_380[32];
  volatile uint32_t HSTCTRL;
  volatile uint32_t HSTISR;
  volatile uint32_t HSTICR;
  volatile uint32_t HSTIFR;
  volatile uint32_t HSTIMR;
  volatile uint32_t HSTIDR;
  volatile uint32_t HSTIER;
  volatile uint32_t HSTPIP;
  volatile uint32_t HSTFNUM;
  volatile uint32_t HSTADDR1;
  volatile uint32_t HSTADDR2;
  volatile uint32_t HSTADDR3;
  volatile uint32_t RESERVED_430[52];
  union {
    volatile uint32_t HSTPIPCFG_0_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_0_;
  };
  union {
    volatile uint32_t HSTPIPCFG_1_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_1_;
  };
  union {
    volatile uint32_t HSTPIPCFG_2_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_2_;
  };
  union {
    volatile uint32_t HSTPIPCFG_3_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_3_;
  };
  union {
    volatile uint32_t HSTPIPCFG_4_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_4_;
  };
  union {
    volatile uint32_t HSTPIPCFG_5_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_5_;
  };
  union {
    volatile uint32_t HSTPIPCFG_6_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_6_;
  };
  union {
    volatile uint32_t HSTPIPCFG_7_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_7_;
  };
  union {
    volatile uint32_t HSTPIPCFG_8_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_8_;
  };
  union {
    volatile uint32_t HSTPIPCFG_9_;
    volatile uint32_t HSTPIPCFG_CTRL_BULK_MODE_9_;
  };
  volatile uint32_t RESERVED_528[2];
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_0_;
    volatile uint32_t HSTPIPISR_ISO_MODE_0_;
    volatile uint32_t HSTPIPISR_BLK_MODE_0_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_1_;
    volatile uint32_t HSTPIPISR_ISO_MODE_1_;
    volatile uint32_t HSTPIPISR_BLK_MODE_1_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_2_;
    volatile uint32_t HSTPIPISR_ISO_MODE_2_;
    volatile uint32_t HSTPIPISR_BLK_MODE_2_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_3_;
    volatile uint32_t HSTPIPISR_ISO_MODE_3_;
    volatile uint32_t HSTPIPISR_BLK_MODE_3_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_4_;
    volatile uint32_t HSTPIPISR_ISO_MODE_4_;
    volatile uint32_t HSTPIPISR_BLK_MODE_4_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_5_;
    volatile uint32_t HSTPIPISR_ISO_MODE_5_;
    volatile uint32_t HSTPIPISR_BLK_MODE_5_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_6_;
    volatile uint32_t HSTPIPISR_ISO_MODE_6_;
    volatile uint32_t HSTPIPISR_BLK_MODE_6_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_7_;
    volatile uint32_t HSTPIPISR_ISO_MODE_7_;
    volatile uint32_t HSTPIPISR_BLK_MODE_7_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_8_;
    volatile uint32_t HSTPIPISR_ISO_MODE_8_;
    volatile uint32_t HSTPIPISR_BLK_MODE_8_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t HSTPIPISR_CTRL_MODE_9_;
    volatile uint32_t HSTPIPISR_ISO_MODE_9_;
    volatile uint32_t HSTPIPISR_BLK_MODE_9_;
    volatile uint32_t HSTPIPISR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_558[2];
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_0_;
    volatile uint32_t HSTPIPICR_ISO_MODE_0_;
    volatile uint32_t HSTPIPICR_BLK_MODE_0_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_1_;
    volatile uint32_t HSTPIPICR_ISO_MODE_1_;
    volatile uint32_t HSTPIPICR_BLK_MODE_1_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_2_;
    volatile uint32_t HSTPIPICR_ISO_MODE_2_;
    volatile uint32_t HSTPIPICR_BLK_MODE_2_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_3_;
    volatile uint32_t HSTPIPICR_ISO_MODE_3_;
    volatile uint32_t HSTPIPICR_BLK_MODE_3_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_4_;
    volatile uint32_t HSTPIPICR_ISO_MODE_4_;
    volatile uint32_t HSTPIPICR_BLK_MODE_4_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_5_;
    volatile uint32_t HSTPIPICR_ISO_MODE_5_;
    volatile uint32_t HSTPIPICR_BLK_MODE_5_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_6_;
    volatile uint32_t HSTPIPICR_ISO_MODE_6_;
    volatile uint32_t HSTPIPICR_BLK_MODE_6_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_7_;
    volatile uint32_t HSTPIPICR_ISO_MODE_7_;
    volatile uint32_t HSTPIPICR_BLK_MODE_7_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_8_;
    volatile uint32_t HSTPIPICR_ISO_MODE_8_;
    volatile uint32_t HSTPIPICR_BLK_MODE_8_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t HSTPIPICR_CTRL_MODE_9_;
    volatile uint32_t HSTPIPICR_ISO_MODE_9_;
    volatile uint32_t HSTPIPICR_BLK_MODE_9_;
    volatile uint32_t HSTPIPICR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_588[2];
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_0_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_0_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_0_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_1_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_1_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_1_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_2_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_2_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_2_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_3_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_3_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_3_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_4_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_4_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_4_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_5_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_5_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_5_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_6_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_6_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_6_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_7_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_7_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_7_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_8_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_8_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_8_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t HSTPIPIFR_CTRL_MODE_9_;
    volatile uint32_t HSTPIPIFR_ISO_MODE_9_;
    volatile uint32_t HSTPIPIFR_BLK_MODE_9_;
    volatile uint32_t HSTPIPIFR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_5B8[2];
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_0_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_0_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_0_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_1_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_1_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_1_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_2_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_2_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_2_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_3_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_3_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_3_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_4_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_4_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_4_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_5_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_5_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_5_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_6_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_6_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_6_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_7_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_7_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_7_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_8_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_8_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_8_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t HSTPIPIMR_CTRL_MODE_9_;
    volatile uint32_t HSTPIPIMR_ISO_MODE_9_;
    volatile uint32_t HSTPIPIMR_BLK_MODE_9_;
    volatile uint32_t HSTPIPIMR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_5E8[2];
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_0_;
    volatile uint32_t HSTPIPIER_ISO_MODE_0_;
    volatile uint32_t HSTPIPIER_BLK_MODE_0_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_1_;
    volatile uint32_t HSTPIPIER_ISO_MODE_1_;
    volatile uint32_t HSTPIPIER_BLK_MODE_1_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_2_;
    volatile uint32_t HSTPIPIER_ISO_MODE_2_;
    volatile uint32_t HSTPIPIER_BLK_MODE_2_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_3_;
    volatile uint32_t HSTPIPIER_ISO_MODE_3_;
    volatile uint32_t HSTPIPIER_BLK_MODE_3_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_4_;
    volatile uint32_t HSTPIPIER_ISO_MODE_4_;
    volatile uint32_t HSTPIPIER_BLK_MODE_4_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_5_;
    volatile uint32_t HSTPIPIER_ISO_MODE_5_;
    volatile uint32_t HSTPIPIER_BLK_MODE_5_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_6_;
    volatile uint32_t HSTPIPIER_ISO_MODE_6_;
    volatile uint32_t HSTPIPIER_BLK_MODE_6_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_7_;
    volatile uint32_t HSTPIPIER_ISO_MODE_7_;
    volatile uint32_t HSTPIPIER_BLK_MODE_7_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_8_;
    volatile uint32_t HSTPIPIER_ISO_MODE_8_;
    volatile uint32_t HSTPIPIER_BLK_MODE_8_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t HSTPIPIER_CTRL_MODE_9_;
    volatile uint32_t HSTPIPIER_ISO_MODE_9_;
    volatile uint32_t HSTPIPIER_BLK_MODE_9_;
    volatile uint32_t HSTPIPIER_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_618[2];
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_0_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_0_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_0_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_0_;
  };
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_1_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_1_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_1_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_1_;
  };
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_2_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_2_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_2_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_2_;
  };
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_3_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_3_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_3_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_3_;
  };
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_4_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_4_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_4_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_4_;
  };
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_5_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_5_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_5_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_5_;
  };
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_6_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_6_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_6_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_6_;
  };
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_7_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_7_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_7_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_7_;
  };
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_8_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_8_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_8_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_8_;
  };
  union {
    volatile uint32_t HSTPIPIDR_CTRL_MODE_9_;
    volatile uint32_t HSTPIPIDR_ISO_MODE_9_;
    volatile uint32_t HSTPIPIDR_BLK_MODE_9_;
    volatile uint32_t HSTPIPIDR_INTRPT_MODE_9_;
  };
  volatile uint32_t RESERVED_648[2];
  volatile uint32_t HSTPIPINRQ_0_;
  volatile uint32_t HSTPIPINRQ_1_;
  volatile uint32_t HSTPIPINRQ_2_;
  volatile uint32_t HSTPIPINRQ_3_;
  volatile uint32_t HSTPIPINRQ_4_;
  volatile uint32_t HSTPIPINRQ_5_;
  volatile uint32_t HSTPIPINRQ_6_;
  volatile uint32_t HSTPIPINRQ_7_;
  volatile uint32_t HSTPIPINRQ_8_;
  volatile uint32_t HSTPIPINRQ_9_;
  volatile uint32_t RESERVED_678[2];
  volatile uint32_t HSTPIPERR_0_;
  volatile uint32_t HSTPIPERR_1_;
  volatile uint32_t HSTPIPERR_2_;
  volatile uint32_t HSTPIPERR_3_;
  volatile uint32_t HSTPIPERR_4_;
  volatile uint32_t HSTPIPERR_5_;
  volatile uint32_t HSTPIPERR_6_;
  volatile uint32_t HSTPIPERR_7_;
  volatile uint32_t HSTPIPERR_8_;
  volatile uint32_t HSTPIPERR_9_;
  volatile uint32_t RESERVED_6A8[26];
  volatile uint32_t USBHS_HSTDMA_0_HSTDMANXTDSC;
  volatile uint32_t USBHS_HSTDMA_0_HSTDMAADDRESS;
  volatile uint32_t USBHS_HSTDMA_0_HSTDMACONTROL;
  volatile uint32_t USBHS_HSTDMA_0_HSTDMASTATUS;
  volatile uint32_t USBHS_HSTDMA_1_HSTDMANXTDSC;
  volatile uint32_t USBHS_HSTDMA_1_HSTDMAADDRESS;
  volatile uint32_t USBHS_HSTDMA_1_HSTDMACONTROL;
  volatile uint32_t USBHS_HSTDMA_1_HSTDMASTATUS;
  volatile uint32_t USBHS_HSTDMA_2_HSTDMANXTDSC;
  volatile uint32_t USBHS_HSTDMA_2_HSTDMAADDRESS;
  volatile uint32_t USBHS_HSTDMA_2_HSTDMACONTROL;
  volatile uint32_t USBHS_HSTDMA_2_HSTDMASTATUS;
  volatile uint32_t USBHS_HSTDMA_3_HSTDMANXTDSC;
  volatile uint32_t USBHS_HSTDMA_3_HSTDMAADDRESS;
  volatile uint32_t USBHS_HSTDMA_3_HSTDMACONTROL;
  volatile uint32_t USBHS_HSTDMA_3_HSTDMASTATUS;
  volatile uint32_t USBHS_HSTDMA_4_HSTDMANXTDSC;
  volatile uint32_t USBHS_HSTDMA_4_HSTDMAADDRESS;
  volatile uint32_t USBHS_HSTDMA_4_HSTDMACONTROL;
  volatile uint32_t USBHS_HSTDMA_4_HSTDMASTATUS;
  volatile uint32_t USBHS_HSTDMA_5_HSTDMANXTDSC;
  volatile uint32_t USBHS_HSTDMA_5_HSTDMAADDRESS;
  volatile uint32_t USBHS_HSTDMA_5_HSTDMACONTROL;
  volatile uint32_t USBHS_HSTDMA_5_HSTDMASTATUS;
  volatile uint32_t USBHS_HSTDMA_6_HSTDMANXTDSC;
  volatile uint32_t USBHS_HSTDMA_6_HSTDMAADDRESS;
  volatile uint32_t USBHS_HSTDMA_6_HSTDMACONTROL;
  volatile uint32_t USBHS_HSTDMA_6_HSTDMASTATUS;
  volatile uint32_t RESERVED_780[32];
  volatile uint32_t CTRL;
  volatile uint32_t SR;
  volatile uint32_t SCR;
  volatile uint32_t SFR;
} zl_usbhs_t;

#define ZL_USBHS ((zl_usbhs_t *)0x40038000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t OHCIICR;
  volatile uint32_t RESERVED_14[7];
  volatile uint32_t CKTRIM;
} zl_utmi_t;

#define ZL_UTMI ((zl_utmi_t *)0x400E0400u)
#define ZL_WDT ((zl_rswdt_t *)0x400E1850u)
typedef struct {
  volatile uint32_t GTYPE;
  volatile uint32_t GCFG;
  volatile uint32_t GWAC;
  volatile uint32_t GIE;
  volatile uint32_t GID;
  volatile uint32_t GIM;
  volatile uint32_t GIS;
  volatile uint32_t GE;
  volatile uint32_t GD;
  volatile uint32_t GS;
  volatile uint32_t GRS;
  volatile uint32_t GWS;
  volatile uint32_t GRWS;
  volatile uint32_t GRWR;
  volatile uint32_t GSWR;
  volatile uint32_t GSWS;
  volatile uint32_t GSWF;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t XDMAC_CHID_0_CIE;
  volatile uint32_t XDMAC_CHID_0_CID;
  volatile uint32_t XDMAC_CHID_0_CIM;
  volatile uint32_t XDMAC_CHID_0_CIS;
  volatile uint32_t XDMAC_CHID_0_CSA;
  volatile uint32_t XDMAC_CHID_0_CDA;
  volatile uint32_t XDMAC_CHID_0_CNDA;
  volatile uint32_t XDMAC_CHID_0_CNDC;
  volatile uint32_t XDMAC_CHID_0_CUBC;
  volatile uint32_t XDMAC_CHID_0_CBC;
  volatile uint32_t XDMAC_CHID_0_CC;
  volatile uint32_t XDMAC_CHID_0_CDS_MSP;
  volatile uint32_t XDMAC_CHID_0_CSUS;
  volatile uint32_t XDMAC_CHID_0_CDUS;
  volatile uint32_t RESERVED_88[2];
  volatile uint32_t XDMAC_CHID_1_CIE;
  volatile uint32_t XDMAC_CHID_1_CID;
  volatile uint32_t XDMAC_CHID_1_CIM;
  volatile uint32_t XDMAC_CHID_1_CIS;
  volatile uint32_t XDMAC_CHID_1_CSA;
  volatile uint32_t XDMAC_CHID_1_CDA;
  volatile uint32_t XDMAC_CHID_1_CNDA;
  volatile uint32_t XDMAC_CHID_1_CNDC;
  volatile uint32_t XDMAC_CHID_1_CUBC;
  volatile uint32_t XDMAC_CHID_1_CBC;
  volatile uint32_t XDMAC_CHID_1_CC;
  volatile uint32_t XDMAC_CHID_1_CDS_MSP;
  volatile uint32_t XDMAC_CHID_1_CSUS;
  volatile uint32_t XDMAC_CHID_1_CDUS;
  volatile uint32_t RESERVED_C8[2];
  volatile uint32_t XDMAC_CHID_2_CIE;
  volatile uint32_t XDMAC_CHID_2_CID;
  volatile uint32_t XDMAC_CHID_2_CIM;
  volatile uint32_t XDMAC_CHID_2_CIS;
  volatile uint32_t XDMAC_CHID_2_CSA;
  volatile uint32_t XDMAC_CHID_2_CDA;
  volatile uint32_t XDMAC_CHID_2_CNDA;
  volatile uint32_t XDMAC_CHID_2_CNDC;
  volatile uint32_t XDMAC_CHID_2_CUBC;
  volatile uint32_t XDMAC_CHID_2_CBC;
  volatile uint32_t XDMAC_CHID_2_CC;
  volatile uint32_t XDMAC_CHID_2_CDS_MSP;
  volatile uint32_t XDMAC_CHID_2_CSUS;
  volatile uint32_t XDMAC_CHID_2_CDUS;
  volatile uint32_t RESERVED_108[2];
  volatile uint32_t XDMAC_CHID_3_CIE;
  volatile uint32_t XDMAC_CHID_3_CID;
  volatile uint32_t XDMAC_CHID_3_CIM;
  volatile uint32_t XDMAC_CHID_3_CIS;
  volatile uint32_t XDMAC_CHID_3_CSA;
  volatile uint32_t XDMAC_CHID_3_CDA;
  volatile uint32_t XDMAC_CHID_3_CNDA;
  volatile uint32_t XDMAC_CHID_3_CNDC;
  volatile uint32_t XDMAC_CHID_3_CUBC;
  volatile uint32_t XDMAC_CHID_3_CBC;
  volatile uint32_t XDMAC_CHID_3_CC;
  volatile uint32_t XDMAC_CHID_3_CDS_MSP;
  volatile uint32_t XDMAC_CHID_3_CSUS;
  volatile uint32_t XDMAC_CHID_3_CDUS;
  volatile uint32_t RESERVED_148[2];
  volatile uint32_t XDMAC_CHID_4_CIE;
  volatile uint32_t XDMAC_CHID_4_CID;
  volatile uint32_t XDMAC_CHID_4_CIM;
  volatile uint32_t XDMAC_CHID_4_CIS;
  volatile uint32_t XDMAC_CHID_4_CSA;
  volatile uint32_t XDMAC_CHID_4_CDA;
  volatile uint32_t XDMAC_CHID_4_CNDA;
  volatile uint32_t XDMAC_CHID_4_CNDC;
  volatile uint32_t XDMAC_CHID_4_CUBC;
  volatile uint32_t XDMAC_CHID_4_CBC;
  volatile uint32_t XDMAC_CHID_4_CC;
  volatile uint32_t XDMAC_CHID_4_CDS_MSP;
  volatile uint32_t XDMAC_CHID_4_CSUS;
  volatile uint32_t XDMAC_CHID_4_CDUS;
  volatile uint32_t RESERVED_188[2];
  volatile uint32_t XDMAC_CHID_5_CIE;
  volatile uint32_t XDMAC_CHID_5_CID;
  volatile uint32_t XDMAC_CHID_5_CIM;
  volatile uint32_t XDMAC_CHID_5_CIS;
  volatile uint32_t XDMAC_CHID_5_CSA;
  volatile uint32_t XDMAC_CHID_5_CDA;
  volatile uint32_t XDMAC_CHID_5_CNDA;
  volatile uint32_t XDMAC_CHID_5_CNDC;
  volatile uint32_t XDMAC_CHID_5_CUBC;
  volatile uint32_t XDMAC_CHID_5_CBC;
  volatile uint32_t XDMAC_CHID_5_CC;
  volatile uint32_t XDMAC_CHID_5_CDS_MSP;
  volatile uint32_t XDMAC_CHID_5_CSUS;
  volatile uint32_t XDMAC_CHID_5_CDUS;
  volatile uint32_t RESERVED_1C8[2];
  volatile uint32_t XDMAC_CHID_6_CIE;
  volatile uint32_t XDMAC_CHID_6_CID;
  volatile uint32_t XDMAC_CHID_6_CIM;
  volatile uint32_t XDMAC_CHID_6_CIS;
  volatile uint32_t XDMAC_CHID_6_CSA;
  volatile uint32_t XDMAC_CHID_6_CDA;
  volatile uint32_t XDMAC_CHID_6_CNDA;
  volatile uint32_t XDMAC_CHID_6_CNDC;
  volatile uint32_t XDMAC_CHID_6_CUBC;
  volatile uint32_t XDMAC_CHID_6_CBC;
  volatile uint32_t XDMAC_CHID_6_CC;
  volatile uint32_t XDMAC_CHID_6_CDS_MSP;
  volatile uint32_t XDMAC_CHID_6_CSUS;
  volatile uint32_t XDMAC_CHID_6_CDUS;
  volatile uint32_t RESERVED_208[2];
  volatile uint32_t XDMAC_CHID_7_CIE;
  volatile uint32_t XDMAC_CHID_7_CID;
  volatile uint32_t XDMAC_CHID_7_CIM;
  volatile uint32_t XDMAC_CHID_7_CIS;
  volatile uint32_t XDMAC_CHID_7_CSA;
  volatile uint32_t XDMAC_CHID_7_CDA;
  volatile uint32_t XDMAC_CHID_7_CNDA;
  volatile uint32_t XDMAC_CHID_7_CNDC;
  volatile uint32_t XDMAC_CHID_7_CUBC;
  volatile uint32_t XDMAC_CHID_7_CBC;
  volatile uint32_t XDMAC_CHID_7_CC;
  volatile uint32_t XDMAC_CHID_7_CDS_MSP;
  volatile uint32_t XDMAC_CHID_7_CSUS;
  volatile uint32_t XDMAC_CHID_7_CDUS;
  volatile uint32_t RESERVED_248[2];
  volatile uint32_t XDMAC_CHID_8_CIE;
  volatile uint32_t XDMAC_CHID_8_CID;
  volatile uint32_t XDMAC_CHID_8_CIM;
  volatile uint32_t XDMAC_CHID_8_CIS;
  volatile uint32_t XDMAC_CHID_8_CSA;
  volatile uint32_t XDMAC_CHID_8_CDA;
  volatile uint32_t XDMAC_CHID_8_CNDA;
  volatile uint32_t XDMAC_CHID_8_CNDC;
  volatile uint32_t XDMAC_CHID_8_CUBC;
  volatile uint32_t XDMAC_CHID_8_CBC;
  volatile uint32_t XDMAC_CHID_8_CC;
  volatile uint32_t XDMAC_CHID_8_CDS_MSP;
  volatile uint32_t XDMAC_CHID_8_CSUS;
  volatile uint32_t XDMAC_CHID_8_CDUS;
  volatile uint32_t RESERVED_288[2];
  volatile uint32_t XDMAC_CHID_9_CIE;
  volatile uint32_t XDMAC_CHID_9_CID;
  volatile uint32_t XDMAC_CHID_9_CIM;
  volatile uint32_t XDMAC_CHID_9_CIS;
  volatile uint32_t XDMAC_CHID_9_CSA;
  volatile uint32_t XDMAC_CHID_9_CDA;
  volatile uint32_t XDMAC_CHID_9_CNDA;
  volatile uint32_t XDMAC_CHID_9_CNDC;
  volatile uint32_t XDMAC_CHID_9_CUBC;
  volatile uint32_t XDMAC_CHID_9_CBC;
  volatile uint32_t XDMAC_CHID_9_CC;
  volatile uint32_t XDMAC_CHID_9_CDS_MSP;
  volatile uint32_t XDMAC_CHID_9_CSUS;
  volatile uint32_t XDMAC_CHID_9_CDUS;
  volatile uint32_t RESERVED_2C8[2];
  volatile uint32_t XDMAC_CHID_10_CIE;
  volatile uint32_t XDMAC_CHID_10_CID;
  volatile uint32_t XDMAC_CHID_10_CIM;
  volatile uint32_t XDMAC_CHID_10_CIS;
  volatile uint32_t XDMAC_CHID_10_CSA;
  volatile uint32_t XDMAC_CHID_10_CDA;
  volatile uint32_t XDMAC_CHID_10_CNDA;
  volatile uint32_t XDMAC_CHID_10_CNDC;
  volatile uint32_t XDMAC_CHID_10_CUBC;
  volatile uint32_t XDMAC_CHID_10_CBC;
  volatile uint32_t XDMAC_CHID_10_CC;
  volatile uint32_t XDMAC_CHID_10_CDS_MSP;
  volatile uint32_t XDMAC_CHID_10_CSUS;
  volatile uint32_t XDMAC_CHID_10_CDUS;
  volatile uint32_t RESERVED_308[2];
  volatile uint32_t XDMAC_CHID_11_CIE;
  volatile uint32_t XDMAC_CHID_11_CID;
  volatile uint32_t XDMAC_CHID_11_CIM;
  volatile uint32_t XDMAC_CHID_11_CIS;
  volatile uint32_t XDMAC_CHID_11_CSA;
  volatile uint32_t XDMAC_CHID_11_CDA;
  volatile uint32_t XDMAC_CHID_11_CNDA;
  volatile uint32_t XDMAC_CHID_11_CNDC;
  volatile uint32_t XDMAC_CHID_11_CUBC;
  volatile uint32_t XDMAC_CHID_11_CBC;
  volatile uint32_t XDMAC_CHID_11_CC;
  volatile uint32_t XDMAC_CHID_11_CDS_MSP;
  volatile uint32_t XDMAC_CHID_11_CSUS;
  volatile uint32_t XDMAC_CHID_11_CDUS;
  volatile uint32_t RESERVED_348[2];
  volatile uint32_t XDMAC_CHID_12_CIE;
  volatile uint32_t XDMAC_CHID_12_CID;
  volatile uint32_t XDMAC_CHID_12_CIM;
  volatile uint32_t XDMAC_CHID_12_CIS;
  volatile uint32_t XDMAC_CHID_12_CSA;
  volatile uint32_t XDMAC_CHID_12_CDA;
  volatile uint32_t XDMAC_CHID_12_CNDA;
  volatile uint32_t XDMAC_CHID_12_CNDC;
  volatile uint32_t XDMAC_CHID_12_CUBC;
  volatile uint32_t XDMAC_CHID_12_CBC;
  volatile uint32_t XDMAC_CHID_12_CC;
  volatile uint32_t XDMAC_CHID_12_CDS_MSP;
  volatile uint32_t XDMAC_CHID_12_CSUS;
  volatile uint32_t XDMAC_CHID_12_CDUS;
  volatile uint32_t RESERVED_388[2];
  volatile uint32_t XDMAC_CHID_13_CIE;
  volatile uint32_t XDMAC_CHID_13_CID;
  volatile uint32_t XDMAC_CHID_13_CIM;
  volatile uint32_t XDMAC_CHID_13_CIS;
  volatile uint32_t XDMAC_CHID_13_CSA;
  volatile uint32_t XDMAC_CHID_13_CDA;
  volatile uint32_t XDMAC_CHID_13_CNDA;
  volatile uint32_t XDMAC_CHID_13_CNDC;
  volatile uint32_t XDMAC_CHID_13_CUBC;
  volatile uint32_t XDMAC_CHID_13_CBC;
  volatile uint32_t XDMAC_CHID_13_CC;
  volatile uint32_t XDMAC_CHID_13_CDS_MSP;
  volatile uint32_t XDMAC_CHID_13_CSUS;
  volatile uint32_t XDMAC_CHID_13_CDUS;
  volatile uint32_t RESERVED_3C8[2];
  volatile uint32_t XDMAC_CHID_14_CIE;
  volatile uint32_t XDMAC_CHID_14_CID;
  volatile uint32_t XDMAC_CHID_14_CIM;
  volatile uint32_t XDMAC_CHID_14_CIS;
  volatile uint32_t XDMAC_CHID_14_CSA;
  volatile uint32_t XDMAC_CHID_14_CDA;
  volatile uint32_t XDMAC_CHID_14_CNDA;
  volatile uint32_t XDMAC_CHID_14_CNDC;
  volatile uint32_t XDMAC_CHID_14_CUBC;
  volatile uint32_t XDMAC_CHID_14_CBC;
  volatile uint32_t XDMAC_CHID_14_CC;
  volatile uint32_t XDMAC_CHID_14_CDS_MSP;
  volatile uint32_t XDMAC_CHID_14_CSUS;
  volatile uint32_t XDMAC_CHID_14_CDUS;
  volatile uint32_t RESERVED_408[2];
  volatile uint32_t XDMAC_CHID_15_CIE;
  volatile uint32_t XDMAC_CHID_15_CID;
  volatile uint32_t XDMAC_CHID_15_CIM;
  volatile uint32_t XDMAC_CHID_15_CIS;
  volatile uint32_t XDMAC_CHID_15_CSA;
  volatile uint32_t XDMAC_CHID_15_CDA;
  volatile uint32_t XDMAC_CHID_15_CNDA;
  volatile uint32_t XDMAC_CHID_15_CNDC;
  volatile uint32_t XDMAC_CHID_15_CUBC;
  volatile uint32_t XDMAC_CHID_15_CBC;
  volatile uint32_t XDMAC_CHID_15_CC;
  volatile uint32_t XDMAC_CHID_15_CDS_MSP;
  volatile uint32_t XDMAC_CHID_15_CSUS;
  volatile uint32_t XDMAC_CHID_15_CDUS;
  volatile uint32_t RESERVED_448[2];
  volatile uint32_t XDMAC_CHID_16_CIE;
  volatile uint32_t XDMAC_CHID_16_CID;
  volatile uint32_t XDMAC_CHID_16_CIM;
  volatile uint32_t XDMAC_CHID_16_CIS;
  volatile uint32_t XDMAC_CHID_16_CSA;
  volatile uint32_t XDMAC_CHID_16_CDA;
  volatile uint32_t XDMAC_CHID_16_CNDA;
  volatile uint32_t XDMAC_CHID_16_CNDC;
  volatile uint32_t XDMAC_CHID_16_CUBC;
  volatile uint32_t XDMAC_CHID_16_CBC;
  volatile uint32_t XDMAC_CHID_16_CC;
  volatile uint32_t XDMAC_CHID_16_CDS_MSP;
  volatile uint32_t XDMAC_CHID_16_CSUS;
  volatile uint32_t XDMAC_CHID_16_CDUS;
  volatile uint32_t RESERVED_488[2];
  volatile uint32_t XDMAC_CHID_17_CIE;
  volatile uint32_t XDMAC_CHID_17_CID;
  volatile uint32_t XDMAC_CHID_17_CIM;
  volatile uint32_t XDMAC_CHID_17_CIS;
  volatile uint32_t XDMAC_CHID_17_CSA;
  volatile uint32_t XDMAC_CHID_17_CDA;
  volatile uint32_t XDMAC_CHID_17_CNDA;
  volatile uint32_t XDMAC_CHID_17_CNDC;
  volatile uint32_t XDMAC_CHID_17_CUBC;
  volatile uint32_t XDMAC_CHID_17_CBC;
  volatile uint32_t XDMAC_CHID_17_CC;
  volatile uint32_t XDMAC_CHID_17_CDS_MSP;
  volatile uint32_t XDMAC_CHID_17_CSUS;
  volatile uint32_t XDMAC_CHID_17_CDUS;
  volatile uint32_t RESERVED_4C8[2];
  volatile uint32_t XDMAC_CHID_18_CIE;
  volatile uint32_t XDMAC_CHID_18_CID;
  volatile uint32_t XDMAC_CHID_18_CIM;
  volatile uint32_t XDMAC_CHID_18_CIS;
  volatile uint32_t XDMAC_CHID_18_CSA;
  volatile uint32_t XDMAC_CHID_18_CDA;
  volatile uint32_t XDMAC_CHID_18_CNDA;
  volatile uint32_t XDMAC_CHID_18_CNDC;
  volatile uint32_t XDMAC_CHID_18_CUBC;
  volatile uint32_t XDMAC_CHID_18_CBC;
  volatile uint32_t XDMAC_CHID_18_CC;
  volatile uint32_t XDMAC_CHID_18_CDS_MSP;
  volatile uint32_t XDMAC_CHID_18_CSUS;
  volatile uint32_t XDMAC_CHID_18_CDUS;
  volatile uint32_t RESERVED_508[2];
  volatile uint32_t XDMAC_CHID_19_CIE;
  volatile uint32_t XDMAC_CHID_19_CID;
  volatile uint32_t XDMAC_CHID_19_CIM;
  volatile uint32_t XDMAC_CHID_19_CIS;
  volatile uint32_t XDMAC_CHID_19_CSA;
  volatile uint32_t XDMAC_CHID_19_CDA;
  volatile uint32_t XDMAC_CHID_19_CNDA;
  volatile uint32_t XDMAC_CHID_19_CNDC;
  volatile uint32_t XDMAC_CHID_19_CUBC;
  volatile uint32_t XDMAC_CHID_19_CBC;
  volatile uint32_t XDMAC_CHID_19_CC;
  volatile uint32_t XDMAC_CHID_19_CDS_MSP;
  volatile uint32_t XDMAC_CHID_19_CSUS;
  volatile uint32_t XDMAC_CHID_19_CDUS;
  volatile uint32_t RESERVED_548[2];
  volatile uint32_t XDMAC_CHID_20_CIE;
  volatile uint32_t XDMAC_CHID_20_CID;
  volatile uint32_t XDMAC_CHID_20_CIM;
  volatile uint32_t XDMAC_CHID_20_CIS;
  volatile uint32_t XDMAC_CHID_20_CSA;
  volatile uint32_t XDMAC_CHID_20_CDA;
  volatile uint32_t XDMAC_CHID_20_CNDA;
  volatile uint32_t XDMAC_CHID_20_CNDC;
  volatile uint32_t XDMAC_CHID_20_CUBC;
  volatile uint32_t XDMAC_CHID_20_CBC;
  volatile uint32_t XDMAC_CHID_20_CC;
  volatile uint32_t XDMAC_CHID_20_CDS_MSP;
  volatile uint32_t XDMAC_CHID_20_CSUS;
  volatile uint32_t XDMAC_CHID_20_CDUS;
  volatile uint32_t RESERVED_588[2];
  volatile uint32_t XDMAC_CHID_21_CIE;
  volatile uint32_t XDMAC_CHID_21_CID;
  volatile uint32_t XDMAC_CHID_21_CIM;
  volatile uint32_t XDMAC_CHID_21_CIS;
  volatile uint32_t XDMAC_CHID_21_CSA;
  volatile uint32_t XDMAC_CHID_21_CDA;
  volatile uint32_t XDMAC_CHID_21_CNDA;
  volatile uint32_t XDMAC_CHID_21_CNDC;
  volatile uint32_t XDMAC_CHID_21_CUBC;
  volatile uint32_t XDMAC_CHID_21_CBC;
  volatile uint32_t XDMAC_CHID_21_CC;
  volatile uint32_t XDMAC_CHID_21_CDS_MSP;
  volatile uint32_t XDMAC_CHID_21_CSUS;
  volatile uint32_t XDMAC_CHID_21_CDUS;
  volatile uint32_t RESERVED_5C8[2];
  volatile uint32_t XDMAC_CHID_22_CIE;
  volatile uint32_t XDMAC_CHID_22_CID;
  volatile uint32_t XDMAC_CHID_22_CIM;
  volatile uint32_t XDMAC_CHID_22_CIS;
  volatile uint32_t XDMAC_CHID_22_CSA;
  volatile uint32_t XDMAC_CHID_22_CDA;
  volatile uint32_t XDMAC_CHID_22_CNDA;
  volatile uint32_t XDMAC_CHID_22_CNDC;
  volatile uint32_t XDMAC_CHID_22_CUBC;
  volatile uint32_t XDMAC_CHID_22_CBC;
  volatile uint32_t XDMAC_CHID_22_CC;
  volatile uint32_t XDMAC_CHID_22_CDS_MSP;
  volatile uint32_t XDMAC_CHID_22_CSUS;
  volatile uint32_t XDMAC_CHID_22_CDUS;
  volatile uint32_t RESERVED_608[2];
  volatile uint32_t XDMAC_CHID_23_CIE;
  volatile uint32_t XDMAC_CHID_23_CID;
  volatile uint32_t XDMAC_CHID_23_CIM;
  volatile uint32_t XDMAC_CHID_23_CIS;
  volatile uint32_t XDMAC_CHID_23_CSA;
  volatile uint32_t XDMAC_CHID_23_CDA;
  volatile uint32_t XDMAC_CHID_23_CNDA;
  volatile uint32_t XDMAC_CHID_23_CNDC;
  volatile uint32_t XDMAC_CHID_23_CUBC;
  volatile uint32_t XDMAC_CHID_23_CBC;
  volatile uint32_t XDMAC_CHID_23_CC;
  volatile uint32_t XDMAC_CHID_23_CDS_MSP;
  volatile uint32_t XDMAC_CHID_23_CSUS;
  volatile uint32_t XDMAC_CHID_23_CDUS;
} zl_xdmac_t;

#define ZL_XDMAC ((zl_xdmac_t *)0x40078000u)
typedef struct {
  volatile uint32_t WORD0;
  volatile uint32_t WORD1;
  volatile uint32_t WORD2;
  volatile uint32_t WORD3;
} zl_lockbit_t;

#define ZL_LOCKBIT ((zl_lockbit_t *)0x00000000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t ICTR;
  volatile uint32_t ACTLR;
} zl_scnscb_t;

#define ZL_SCnSCB ((zl_scnscb_t *)0xE000E000u)
typedef struct {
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
  volatile uint32_t RESERVED_40[14];
  volatile uint32_t CLIDR;
  volatile uint32_t CTR;
  volatile uint32_t CCSIDR;
  volatile uint32_t CSSELR;
  volatile uint32_t CPACR;
  volatile uint32_t RESERVED_8C[49];
  volatile uint32_t ICIALLU;
  volatile uint32_t RESERVED_154;
  volatile uint32_t ICIMVAU;
  volatile uint32_t DCIMVAC;
  volatile uint32_t DCISW;
  volatile uint32_t DCCMVAU;
  volatile uint32_t DCCMVAC;
  volatile uint32_t DCCSW;
  volatile uint32_t DCCIMVAC;
  volatile uint32_t DCCISW;
  volatile uint32_t BPIALL;
  volatile uint32_t RESERVED_17C[33];
  volatile uint32_t STIR;
  volatile uint32_t RESERVED_204[15];
  volatile uint32_t MVFR0;
  volatile uint32_t MVFR1;
  volatile uint32_t MVFR2;
} zl_scb_t;

#define ZL_SCB ((zl_scb_t *)0xE000ED00u)
typedef struct {
  volatile uint32_t CSR;
  volatile uint32_t RVR;
  volatile uint32_t CVR;
  volatile uint32_t CALIB;
} zl_systick_t;

#define ZL_SysTick ((zl_systick_t *)0xE000E010u)
typedef struct {
  volatile uint32_t ISER_0_;
  volatile uint32_t ISER_1_;
  volatile uint32_t ISER_2_;
  volatile uint32_t ISER_3_;
  volatile uint32_t ISER_4_;
  volatile uint32_t ISER_5_;
  volatile uint32_t ISER_6_;
  volatile uint32_t ISER_7_;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t ICER_0_;
  volatile uint32_t ICER_1_;
  volatile uint32_t ICER_2_;
  volatile uint32_t ICER_3_;
  volatile uint32_t ICER_4_;
  volatile uint32_t ICER_5_;
  volatile uint32_t ICER_6_;
  volatile uint32_t ICER_7_;
  volatile uint32_t RESERVED_A0[24];
  volatile uint32_t ISPR_0_;
  volatile uint32_t ISPR_1_;
  volatile uint32_t ISPR_2_;
  volatile uint32_t ISPR_3_;
  volatile uint32_t ISPR_4_;
  volatile uint32_t ISPR_5_;
  volatile uint32_t ISPR_6_;
  volatile uint32_t ISPR_7_;
  volatile uint32_t RESERVED_120[24];
  volatile uint32_t ICPR_0_;
  volatile uint32_t ICPR_1_;
  volatile uint32_t ICPR_2_;
  volatile uint32_t ICPR_3_;
  volatile uint32_t ICPR_4_;
  volatile uint32_t ICPR_5_;
  volatile uint32_t ICPR_6_;
  volatile uint32_t ICPR_7_;
  volatile uint32_t RESERVED_1A0[24];
  volatile uint32_t IABR_0_;
  volatile uint32_t IABR_1_;
  volatile uint32_t IABR_2_;
  volatile uint32_t IABR_3_;
  volatile uint32_t IABR_4_;
  volatile uint32_t IABR_5_;
  volatile uint32_t IABR_6_;
  volatile uint32_t IABR_7_;
  volatile uint32_t RESERVED_220[760];
  volatile uint32_t STIR;
} zl_nvic_t;

/* NVIC：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   IP_0_@0x300(8 位)、IP_1_@0x301(8 位)、IP_2_@0x302(8 位)、IP_3_@0x303(8 位)、IP_4_@0x304(8 位)、IP_5_@0x305(8 位)、IP_6_@0x306(8 位)、IP_7_@0x307(8 位)、IP_8_@0x308(8 位)、IP_9_@0x309(8 位)、IP_10_@0x30A(8 位)、IP_11_@0x30B(8 位)、IP_12_@0x30C(8 位)、IP_13_@0x30D(8 位)、IP_14_@0x30E(8 位)、IP_15_@0x30F(8 位)、IP_16_@0x310(8 位)、IP_17_@0x311(8 位)、IP_18_@0x312(8 位)、IP_19_@0x313(8 位)、IP_20_@0x314(8 位)、IP_21_@0x315(8 位)、IP_22_@0x316(8 位)、IP_23_@0x317(8 位)、IP_24_@0x318(8 位)、IP_25_@0x319(8 位)、IP_26_@0x31A(8 位)、IP_27_@0x31B(8 位)、IP_28_@0x31C(8 位)、IP_29_@0x31D(8 位)、IP_30_@0x31E(8 位)、IP_31_@0x31F(8 位)、IP_32_@0x320(8 位)、IP_33_@0x321(8 位)、IP_34_@0x322(8 位)、IP_35_@0x323(8 位)、IP_36_@0x324(8 位)、IP_37_@0x325(8 位)、IP_38_@0x326(8 位)、IP_39_@0x327(8 位)、IP_40_@0x328(8 位)、IP_41_@0x329(8 位)、IP_42_@0x32A(8 位)、IP_43_@0x32B(8 位)、IP_44_@0x32C(8 位)、IP_45_@0x32D(8 位)、IP_46_@0x32E(8 位)、IP_47_@0x32F(8 位)、IP_48_@0x330(8 位)、IP_49_@0x331(8 位)、IP_50_@0x332(8 位)、IP_51_@0x333(8 位)、IP_52_@0x334(8 位)、IP_53_@0x335(8 位)、IP_54_@0x336(8 位)、IP_55_@0x337(8 位)、IP_56_@0x338(8 位)、IP_57_@0x339(8 位)、IP_58_@0x33A(8 位)、IP_59_@0x33B(8 位)、IP_60_@0x33C(8 位)、IP_61_@0x33D(8 位)、IP_62_@0x33E(8 位)、IP_63_@0x33F(8 位)、IP_64_@0x340(8 位)、IP_65_@0x341(8 位)、IP_66_@0x342(8 位)、IP_67_@0x343(8 位)、IP_68_@0x344(8 位)、IP_69_@0x345(8 位)、IP_70_@0x346(8 位)、IP_71_@0x347(8 位)、IP_72_@0x348(8 位)、IP_73_@0x349(8 位)、IP_74_@0x34A(8 位)、IP_75_@0x34B(8 位)、IP_76_@0x34C(8 位)、IP_77_@0x34D(8 位)、IP_78_@0x34E(8 位)、IP_79_@0x34F(8 位)、IP_80_@0x350(8 位)、IP_81_@0x351(8 位)、IP_82_@0x352(8 位)、IP_83_@0x353(8 位)、IP_84_@0x354(8 位)、IP_85_@0x355(8 位)、IP_86_@0x356(8 位)、IP_87_@0x357(8 位)、IP_88_@0x358(8 位)、IP_89_@0x359(8 位)、IP_90_@0x35A(8 位)、IP_91_@0x35B(8 位)、IP_92_@0x35C(8 位)、IP_93_@0x35D(8 位)、IP_94_@0x35E(8 位)、IP_95_@0x35F(8 位)、IP_96_@0x360(8 位)、IP_97_@0x361(8 位)、IP_98_@0x362(8 位)、IP_99_@0x363(8 位)、IP_100_@0x364(8 位)、IP_101_@0x365(8 位)、IP_102_@0x366(8 位)、IP_103_@0x367(8 位)、IP_104_@0x368(8 位)、IP_105_@0x369(8 位)、IP_106_@0x36A(8 位)、IP_107_@0x36B(8 位)、IP_108_@0x36C(8 位)、IP_109_@0x36D(8 位)、IP_110_@0x36E(8 位)、IP_111_@0x36F(8 位)、IP_112_@0x370(8 位)、IP_113_@0x371(8 位)、IP_114_@0x372(8 位)、IP_115_@0x373(8 位)、IP_116_@0x374(8 位)、IP_117_@0x375(8 位)、IP_118_@0x376(8 位)、IP_119_@0x377(8 位)、IP_120_@0x378(8 位)、IP_121_@0x379(8 位)、IP_122_@0x37A(8 位)、IP_123_@0x37B(8 位)、IP_124_@0x37C(8 位)、IP_125_@0x37D(8 位)、IP_126_@0x37E(8 位)、IP_127_@0x37F(8 位)、IP_128_@0x380(8 位)、IP_129_@0x381(8 位)、IP_130_@0x382(8 位)、IP_131_@0x383(8 位)、IP_132_@0x384(8 位)、IP_133_@0x385(8 位)、IP_134_@0x386(8 位)、IP_135_@0x387(8 位)、IP_136_@0x388(8 位)、IP_137_@0x389(8 位)、IP_138_@0x38A(8 位)、IP_139_@0x38B(8 位)、IP_140_@0x38C(8 位)、IP_141_@0x38D(8 位)、IP_142_@0x38E(8 位)、IP_143_@0x38F(8 位)、IP_144_@0x390(8 位)、IP_145_@0x391(8 位)、IP_146_@0x392(8 位)、IP_147_@0x393(8 位)、IP_148_@0x394(8 位)、IP_149_@0x395(8 位)、IP_150_@0x396(8 位)、IP_151_@0x397(8 位)、IP_152_@0x398(8 位)、IP_153_@0x399(8 位)、IP_154_@0x39A(8 位)、IP_155_@0x39B(8 位)、IP_156_@0x39C(8 位)、IP_157_@0x39D(8 位)、IP_158_@0x39E(8 位)、IP_159_@0x39F(8 位)、IP_160_@0x3A0(8 位)、IP_161_@0x3A1(8 位)、IP_162_@0x3A2(8 位)、IP_163_@0x3A3(8 位)、IP_164_@0x3A4(8 位)、IP_165_@0x3A5(8 位)、IP_166_@0x3A6(8 位)、IP_167_@0x3A7(8 位)、IP_168_@0x3A8(8 位)、IP_169_@0x3A9(8 位)、IP_170_@0x3AA(8 位)、IP_171_@0x3AB(8 位)、IP_172_@0x3AC(8 位)、IP_173_@0x3AD(8 位)、IP_174_@0x3AE(8 位)、IP_175_@0x3AF(8 位)、IP_176_@0x3B0(8 位)、IP_177_@0x3B1(8 位)、IP_178_@0x3B2(8 位)、IP_179_@0x3B3(8 位)、IP_180_@0x3B4(8 位)、IP_181_@0x3B5(8 位)、IP_182_@0x3B6(8 位)、IP_183_@0x3B7(8 位)、IP_184_@0x3B8(8 位)、IP_185_@0x3B9(8 位)、IP_186_@0x3BA(8 位)、IP_187_@0x3BB(8 位)、IP_188_@0x3BC(8 位)、IP_189_@0x3BD(8 位)、IP_190_@0x3BE(8 位)、IP_191_@0x3BF(8 位)、IP_192_@0x3C0(8 位)、IP_193_@0x3C1(8 位)、IP_194_@0x3C2(8 位)、IP_195_@0x3C3(8 位)、IP_196_@0x3C4(8 位)、IP_197_@0x3C5(8 位)、IP_198_@0x3C6(8 位)、IP_199_@0x3C7(8 位)、IP_200_@0x3C8(8 位)、IP_201_@0x3C9(8 位)、IP_202_@0x3CA(8 位)、IP_203_@0x3CB(8 位)、IP_204_@0x3CC(8 位)、IP_205_@0x3CD(8 位)、IP_206_@0x3CE(8 位)、IP_207_@0x3CF(8 位)、IP_208_@0x3D0(8 位)、IP_209_@0x3D1(8 位)、IP_210_@0x3D2(8 位)、IP_211_@0x3D3(8 位)、IP_212_@0x3D4(8 位)、IP_213_@0x3D5(8 位)、IP_214_@0x3D6(8 位)、IP_215_@0x3D7(8 位)、IP_216_@0x3D8(8 位)、IP_217_@0x3D9(8 位)、IP_218_@0x3DA(8 位)、IP_219_@0x3DB(8 位)、IP_220_@0x3DC(8 位)、IP_221_@0x3DD(8 位)、IP_222_@0x3DE(8 位)、IP_223_@0x3DF(8 位)、IP_224_@0x3E0(8 位)、IP_225_@0x3E1(8 位)、IP_226_@0x3E2(8 位)、IP_227_@0x3E3(8 位)、IP_228_@0x3E4(8 位)、IP_229_@0x3E5(8 位)、IP_230_@0x3E6(8 位)、IP_231_@0x3E7(8 位)、IP_232_@0x3E8(8 位)、IP_233_@0x3E9(8 位)、IP_234_@0x3EA(8 位)、IP_235_@0x3EB(8 位)、IP_236_@0x3EC(8 位)、IP_237_@0x3ED(8 位)、IP_238_@0x3EE(8 位)、IP_239_@0x3EF(8 位)
 */
#define ZL_NVIC ((zl_nvic_t *)0xE000E100u)
typedef struct {
  volatile uint32_t TYPE;
  volatile uint32_t CTRL;
  volatile uint32_t RNR;
  volatile uint32_t RBAR;
  volatile uint32_t RASR;
  volatile uint32_t RBAR_A1;
  volatile uint32_t RASR_A1;
  volatile uint32_t RBAR_A2;
  volatile uint32_t RASR_A2;
  volatile uint32_t RBAR_A3;
  volatile uint32_t RASR_A3;
} zl_mpu_t;

#define ZL_MPU ((zl_mpu_t *)0xE000ED90u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t FPCCR;
  volatile uint32_t FPCAR;
  volatile uint32_t FPDSCR;
  volatile uint32_t MVFR0;
  volatile uint32_t MVFR1;
  volatile uint32_t MVFR2;
} zl_fpu_t;

#define ZL_FPU ((zl_fpu_t *)0xE000EF30u)

#endif /* ZL_CHIP_REGISTERS_H */
