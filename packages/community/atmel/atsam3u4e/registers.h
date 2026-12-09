/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：ATSAM3U4E（CPU CM3，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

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
} zl_spi_t;

#define ZL_SPI ((zl_spi_t *)0x40008000u)
typedef struct {
  volatile uint32_t CCR0;
  union {
    volatile uint32_t CMR0;
    volatile uint32_t CMR0_WAVEFORM_MODE;
  };
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t CV0;
  volatile uint32_t RA0;
  volatile uint32_t RB0;
  volatile uint32_t RC0;
  volatile uint32_t SR0;
  volatile uint32_t IER0;
  volatile uint32_t IDR0;
  volatile uint32_t IMR0;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t CCR1;
  union {
    volatile uint32_t CMR1;
    volatile uint32_t CMR1_WAVEFORM_MODE;
  };
  volatile uint32_t RESERVED_48[2];
  volatile uint32_t CV1;
  volatile uint32_t RA1;
  volatile uint32_t RB1;
  volatile uint32_t RC1;
  volatile uint32_t SR1;
  volatile uint32_t IER1;
  volatile uint32_t IDR1;
  volatile uint32_t IMR1;
  volatile uint32_t RESERVED_70[4];
  volatile uint32_t CCR2;
  union {
    volatile uint32_t CMR2;
    volatile uint32_t CMR2_WAVEFORM_MODE;
  };
  volatile uint32_t RESERVED_88[2];
  volatile uint32_t CV2;
  volatile uint32_t RA2;
  volatile uint32_t RB2;
  volatile uint32_t RC2;
  volatile uint32_t SR2;
  volatile uint32_t IER2;
  volatile uint32_t IDR2;
  volatile uint32_t IMR2;
  volatile uint32_t RESERVED_B0[4];
  volatile uint32_t BCR;
  volatile uint32_t BMR;
  volatile uint32_t QIER;
  volatile uint32_t QIDR;
  volatile uint32_t QIMR;
  volatile uint32_t QISR;
} zl_tc0_t;

#define ZL_TC0 ((zl_tc0_t *)0x40080000u)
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
  volatile uint32_t RESERVED_38[50];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_twi0_t;

#define ZL_TWI0 ((zl_twi0_t *)0x40084000u)
#define ZL_TWI1 ((zl_twi0_t *)0x40088000u)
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
  volatile uint32_t RESERVED_24;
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
  volatile uint32_t FPV;
  volatile uint32_t FPE;
  volatile uint32_t RESERVED_70[3];
  volatile uint32_t ELMR_0_;
  volatile uint32_t ELMR_1_;
  volatile uint32_t RESERVED_84[11];
  volatile uint32_t SMMR;
  volatile uint32_t RESERVED_B4[12];
  volatile uint32_t WPCR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[7];
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RESERVED_110[2];
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
  volatile uint32_t RESERVED_128[2];
  volatile uint32_t CMPV0;
  volatile uint32_t CMPVUPD0;
  volatile uint32_t CMPM0;
  volatile uint32_t CMPMUPD0;
  volatile uint32_t CMPV1;
  volatile uint32_t CMPVUPD1;
  volatile uint32_t CMPM1;
  volatile uint32_t CMPMUPD1;
  volatile uint32_t CMPV2;
  volatile uint32_t CMPVUPD2;
  volatile uint32_t CMPM2;
  volatile uint32_t CMPMUPD2;
  volatile uint32_t CMPV3;
  volatile uint32_t CMPVUPD3;
  volatile uint32_t CMPM3;
  volatile uint32_t CMPMUPD3;
  volatile uint32_t CMPV4;
  volatile uint32_t CMPVUPD4;
  volatile uint32_t CMPM4;
  volatile uint32_t CMPMUPD4;
  volatile uint32_t CMPV5;
  volatile uint32_t CMPVUPD5;
  volatile uint32_t CMPM5;
  volatile uint32_t CMPMUPD5;
  volatile uint32_t CMPV6;
  volatile uint32_t CMPVUPD6;
  volatile uint32_t CMPM6;
  volatile uint32_t CMPMUPD6;
  volatile uint32_t CMPV7;
  volatile uint32_t CMPVUPD7;
  volatile uint32_t CMPM7;
  volatile uint32_t CMPMUPD7;
  volatile uint32_t RESERVED_1B0[20];
  volatile uint32_t CMR0;
  volatile uint32_t CDTY0;
  volatile uint32_t CDTYUPD0;
  volatile uint32_t CPRD0;
  volatile uint32_t CPRDUPD0;
  volatile uint32_t CCNT0;
  volatile uint32_t DT0;
  volatile uint32_t DTUPD0;
  volatile uint32_t CMR1;
  volatile uint32_t CDTY1;
  volatile uint32_t CDTYUPD1;
  volatile uint32_t CPRD1;
  volatile uint32_t CPRDUPD1;
  volatile uint32_t CCNT1;
  volatile uint32_t DT1;
  volatile uint32_t DTUPD1;
  volatile uint32_t CMR2;
  volatile uint32_t CDTY2;
  volatile uint32_t CDTYUPD2;
  volatile uint32_t CPRD2;
  volatile uint32_t CPRDUPD2;
  volatile uint32_t CCNT2;
  volatile uint32_t DT2;
  volatile uint32_t DTUPD2;
  volatile uint32_t CMR3;
  volatile uint32_t CDTY3;
  volatile uint32_t CDTYUPD3;
  volatile uint32_t CPRD3;
  volatile uint32_t CPRDUPD3;
  volatile uint32_t CCNT3;
  volatile uint32_t DT3;
  volatile uint32_t DTUPD3;
} zl_pwm_t;

#define ZL_PWM ((zl_pwm_t *)0x4008C000u)
typedef struct {
  union {
    volatile uint32_t CR;
    volatile uint32_t CR_SPI_MODE;
  };
  union {
    volatile uint32_t MR;
    volatile uint32_t MR_SPI_MODE;
  };
  union {
    volatile uint32_t IER;
    volatile uint32_t IER_SPI_MODE;
  };
  union {
    volatile uint32_t IDR;
    volatile uint32_t IDR_SPI_MODE;
  };
  union {
    volatile uint32_t IMR;
    volatile uint32_t IMR_SPI_MODE;
  };
  union {
    volatile uint32_t CSR;
    volatile uint32_t CSR_SPI_MODE;
  };
  volatile uint32_t RHR;
  volatile uint32_t THR;
  volatile uint32_t BRGR;
  volatile uint32_t RTOR;
  volatile uint32_t TTGR;
  volatile uint32_t RESERVED_2C[5];
  volatile uint32_t FIDI;
  volatile uint32_t NER;
  volatile uint32_t RESERVED_48;
  volatile uint32_t IF;
  volatile uint32_t MAN;
  volatile uint32_t RESERVED_54[36];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
  volatile uint32_t RESERVED_EC[5];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_usart0_t;

#define ZL_USART0 ((zl_usart0_t *)0x40090000u)
#define ZL_USART1 ((zl_usart0_t *)0x40094000u)
#define ZL_USART2 ((zl_usart0_t *)0x40098000u)
#define ZL_USART3 ((zl_usart0_t *)0x4009C000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t FNUM;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t IEN;
  volatile uint32_t INTSTA;
  volatile uint32_t CLRINT;
  volatile uint32_t EPTRST;
  volatile uint32_t RESERVED_20[48];
  volatile uint32_t TST;
  volatile uint32_t RESERVED_E4[7];
  volatile uint32_t EPTCFG0;
  union {
    volatile uint32_t EPTCTLENB0;
    volatile uint32_t EPTCTLENB0_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTLDIS0;
    volatile uint32_t EPTCTLDIS0_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTL0;
    volatile uint32_t EPTCTL0_ISOENDPT;
  };
  volatile uint32_t RESERVED_110;
  union {
    volatile uint32_t EPTSETSTA0;
    volatile uint32_t EPTSETSTA0_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCLRSTA0;
    volatile uint32_t EPTCLRSTA0_ISOENDPT;
  };
  union {
    volatile uint32_t EPTSTA0;
    volatile uint32_t EPTSTA0_ISOENDPT;
  };
  volatile uint32_t EPTCFG1;
  union {
    volatile uint32_t EPTCTLENB1;
    volatile uint32_t EPTCTLENB1_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTLDIS1;
    volatile uint32_t EPTCTLDIS1_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTL1;
    volatile uint32_t EPTCTL1_ISOENDPT;
  };
  volatile uint32_t RESERVED_130;
  union {
    volatile uint32_t EPTSETSTA1;
    volatile uint32_t EPTSETSTA1_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCLRSTA1;
    volatile uint32_t EPTCLRSTA1_ISOENDPT;
  };
  union {
    volatile uint32_t EPTSTA1;
    volatile uint32_t EPTSTA1_ISOENDPT;
  };
  volatile uint32_t EPTCFG2;
  union {
    volatile uint32_t EPTCTLENB2;
    volatile uint32_t EPTCTLENB2_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTLDIS2;
    volatile uint32_t EPTCTLDIS2_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTL2;
    volatile uint32_t EPTCTL2_ISOENDPT;
  };
  volatile uint32_t RESERVED_150;
  union {
    volatile uint32_t EPTSETSTA2;
    volatile uint32_t EPTSETSTA2_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCLRSTA2;
    volatile uint32_t EPTCLRSTA2_ISOENDPT;
  };
  union {
    volatile uint32_t EPTSTA2;
    volatile uint32_t EPTSTA2_ISOENDPT;
  };
  volatile uint32_t EPTCFG3;
  union {
    volatile uint32_t EPTCTLENB3;
    volatile uint32_t EPTCTLENB3_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTLDIS3;
    volatile uint32_t EPTCTLDIS3_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTL3;
    volatile uint32_t EPTCTL3_ISOENDPT;
  };
  volatile uint32_t RESERVED_170;
  union {
    volatile uint32_t EPTSETSTA3;
    volatile uint32_t EPTSETSTA3_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCLRSTA3;
    volatile uint32_t EPTCLRSTA3_ISOENDPT;
  };
  union {
    volatile uint32_t EPTSTA3;
    volatile uint32_t EPTSTA3_ISOENDPT;
  };
  volatile uint32_t EPTCFG4;
  union {
    volatile uint32_t EPTCTLENB4;
    volatile uint32_t EPTCTLENB4_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTLDIS4;
    volatile uint32_t EPTCTLDIS4_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTL4;
    volatile uint32_t EPTCTL4_ISOENDPT;
  };
  volatile uint32_t RESERVED_190;
  union {
    volatile uint32_t EPTSETSTA4;
    volatile uint32_t EPTSETSTA4_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCLRSTA4;
    volatile uint32_t EPTCLRSTA4_ISOENDPT;
  };
  union {
    volatile uint32_t EPTSTA4;
    volatile uint32_t EPTSTA4_ISOENDPT;
  };
  volatile uint32_t EPTCFG5;
  union {
    volatile uint32_t EPTCTLENB5;
    volatile uint32_t EPTCTLENB5_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTLDIS5;
    volatile uint32_t EPTCTLDIS5_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTL5;
    volatile uint32_t EPTCTL5_ISOENDPT;
  };
  volatile uint32_t RESERVED_1B0;
  union {
    volatile uint32_t EPTSETSTA5;
    volatile uint32_t EPTSETSTA5_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCLRSTA5;
    volatile uint32_t EPTCLRSTA5_ISOENDPT;
  };
  union {
    volatile uint32_t EPTSTA5;
    volatile uint32_t EPTSTA5_ISOENDPT;
  };
  volatile uint32_t EPTCFG6;
  union {
    volatile uint32_t EPTCTLENB6;
    volatile uint32_t EPTCTLENB6_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTLDIS6;
    volatile uint32_t EPTCTLDIS6_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCTL6;
    volatile uint32_t EPTCTL6_ISOENDPT;
  };
  volatile uint32_t RESERVED_1D0;
  union {
    volatile uint32_t EPTSETSTA6;
    volatile uint32_t EPTSETSTA6_ISOENDPT;
  };
  union {
    volatile uint32_t EPTCLRSTA6;
    volatile uint32_t EPTCLRSTA6_ISOENDPT;
  };
  union {
    volatile uint32_t EPTSTA6;
    volatile uint32_t EPTSTA6_ISOENDPT;
  };
  volatile uint32_t RESERVED_1E0[72];
  volatile uint32_t DMANXTDSC0;
  volatile uint32_t DMAADDRESS0;
  volatile uint32_t DMACONTROL0;
  volatile uint32_t DMASTATUS0;
  volatile uint32_t DMANXTDSC1;
  volatile uint32_t DMAADDRESS1;
  volatile uint32_t DMACONTROL1;
  volatile uint32_t DMASTATUS1;
  volatile uint32_t DMANXTDSC2;
  volatile uint32_t DMAADDRESS2;
  volatile uint32_t DMACONTROL2;
  volatile uint32_t DMASTATUS2;
  volatile uint32_t DMANXTDSC3;
  volatile uint32_t DMAADDRESS3;
  volatile uint32_t DMACONTROL3;
  volatile uint32_t DMASTATUS3;
  volatile uint32_t DMANXTDSC4;
  volatile uint32_t DMAADDRESS4;
  volatile uint32_t DMACONTROL4;
  volatile uint32_t DMASTATUS4;
  volatile uint32_t DMANXTDSC5;
  volatile uint32_t DMAADDRESS5;
  volatile uint32_t DMACONTROL5;
  volatile uint32_t DMASTATUS5;
} zl_udphs_t;

#define ZL_UDPHS ((zl_udphs_t *)0x400A4000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t CHER;
  volatile uint32_t CHDR;
  volatile uint32_t CHSR;
  volatile uint32_t SR;
  volatile uint32_t LCDR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t CDR_0_;
  volatile uint32_t CDR_1_;
  volatile uint32_t CDR_2_;
  volatile uint32_t CDR_3_;
  volatile uint32_t CDR_4_;
  volatile uint32_t CDR_5_;
  volatile uint32_t CDR_6_;
  volatile uint32_t CDR_7_;
  volatile uint32_t RESERVED_50[5];
  volatile uint32_t ACR;
  volatile uint32_t EMR;
  volatile uint32_t RESERVED_6C[37];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t RESERVED_108[2];
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t RESERVED_118[2];
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_adc12b_t;

#define ZL_ADC12B ((zl_adc12b_t *)0x400A8000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t CHER;
  volatile uint32_t CHDR;
  volatile uint32_t CHSR;
  volatile uint32_t SR;
  volatile uint32_t LCDR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t CDR_0_;
  volatile uint32_t CDR_1_;
  volatile uint32_t CDR_2_;
  volatile uint32_t CDR_3_;
  volatile uint32_t CDR_4_;
  volatile uint32_t CDR_5_;
  volatile uint32_t CDR_6_;
  volatile uint32_t CDR_7_;
  volatile uint32_t RESERVED_50[44];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t RESERVED_108[2];
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t RESERVED_118[2];
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_adc_t;

#define ZL_ADC ((zl_adc_t *)0x400AC000u)
typedef struct {
  volatile uint32_t GCFG;
  volatile uint32_t EN;
  volatile uint32_t SREQ;
  volatile uint32_t CREQ;
  volatile uint32_t LAST;
  volatile uint32_t RESERVED_14;
  volatile uint32_t EBCIER;
  volatile uint32_t EBCIDR;
  volatile uint32_t EBCIMR;
  volatile uint32_t EBCISR;
  volatile uint32_t CHER;
  volatile uint32_t CHDR;
  volatile uint32_t CHSR;
  volatile uint32_t RESERVED_34[2];
  volatile uint32_t SADDR0;
  volatile uint32_t DADDR0;
  volatile uint32_t DSCR0;
  volatile uint32_t CTRLA0;
  volatile uint32_t CTRLB0;
  volatile uint32_t CFG0;
  volatile uint32_t RESERVED_54[4];
  volatile uint32_t SADDR1;
  volatile uint32_t DADDR1;
  volatile uint32_t DSCR1;
  volatile uint32_t CTRLA1;
  volatile uint32_t CTRLB1;
  volatile uint32_t CFG1;
  volatile uint32_t RESERVED_7C[4];
  volatile uint32_t SADDR2;
  volatile uint32_t DADDR2;
  volatile uint32_t DSCR2;
  volatile uint32_t CTRLA2;
  volatile uint32_t CTRLB2;
  volatile uint32_t CFG2;
  volatile uint32_t RESERVED_A4[4];
  volatile uint32_t SADDR3;
  volatile uint32_t DADDR3;
  volatile uint32_t DSCR3;
  volatile uint32_t CTRLA3;
  volatile uint32_t CTRLB3;
  volatile uint32_t CFG3;
  volatile uint32_t RESERVED_CC[70];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_dmac_t;

#define ZL_DMAC ((zl_dmac_t *)0x400B0000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t CTRL;
  volatile uint32_t SR;
  volatile uint32_t IER;
  volatile uint32_t IDR;
  volatile uint32_t IMR;
  volatile uint32_t ADDR;
  volatile uint32_t BANK;
  volatile uint32_t ECC_CTRL;
  volatile uint32_t ECC_MD;
  volatile uint32_t ECC_SR1;
  union {
    volatile uint32_t ECC_PR0;
    volatile uint32_t ECC_PR0_W9BIT;
    volatile uint32_t ECC_PR0_W8BIT;
  };
  union {
    volatile uint32_t ECC_PR1;
    volatile uint32_t ECC_PR1_W9BIT;
    volatile uint32_t ECC_PR1_W8BIT;
  };
  volatile uint32_t ECC_SR2;
  union {
    volatile uint32_t ECC_PR2;
    volatile uint32_t ECC_PR2_W8BIT;
  };
  union {
    volatile uint32_t ECC_PR3;
    volatile uint32_t ECC_PR3_W8BIT;
  };
  union {
    volatile uint32_t ECC_PR4;
    volatile uint32_t ECC_PR4_W8BIT;
  };
  union {
    volatile uint32_t ECC_PR5;
    volatile uint32_t ECC_PR5_W8BIT;
  };
  union {
    volatile uint32_t ECC_PR6;
    volatile uint32_t ECC_PR6_W8BIT;
  };
  union {
    volatile uint32_t ECC_PR7;
    volatile uint32_t ECC_PR7_W8BIT;
  };
  volatile uint32_t ECC_PR8;
  volatile uint32_t ECC_PR9;
  volatile uint32_t ECC_PR10;
  volatile uint32_t ECC_PR11;
  volatile uint32_t ECC_PR12;
  volatile uint32_t ECC_PR13;
  volatile uint32_t ECC_PR14;
  volatile uint32_t ECC_PR15;
  volatile uint32_t SETUP0;
  volatile uint32_t PULSE0;
  volatile uint32_t CYCLE0;
  volatile uint32_t TIMINGS0;
  volatile uint32_t MODE0;
  volatile uint32_t SETUP1;
  volatile uint32_t PULSE1;
  volatile uint32_t CYCLE1;
  volatile uint32_t TIMINGS1;
  volatile uint32_t MODE1;
  volatile uint32_t SETUP2;
  volatile uint32_t PULSE2;
  volatile uint32_t CYCLE2;
  volatile uint32_t TIMINGS2;
  volatile uint32_t MODE2;
  volatile uint32_t SETUP3;
  volatile uint32_t PULSE3;
  volatile uint32_t CYCLE3;
  volatile uint32_t TIMINGS3;
  volatile uint32_t MODE3;
  volatile uint32_t RESERVED_C0[20];
  volatile uint32_t OCMS;
  volatile uint32_t KEY1;
  volatile uint32_t KEY2;
  volatile uint32_t RESERVED_11C[50];
  volatile uint32_t WPCR;
  volatile uint32_t WPSR;
} zl_smc_t;

#define ZL_SMC ((zl_smc_t *)0x400E0000u)
typedef struct {
  volatile uint32_t MCFG_0_;
  volatile uint32_t MCFG_1_;
  volatile uint32_t MCFG_2_;
  volatile uint32_t MCFG_3_;
  volatile uint32_t MCFG_4_;
  volatile uint32_t RESERVED_14[11];
  volatile uint32_t SCFG_0_;
  volatile uint32_t SCFG_1_;
  volatile uint32_t SCFG_2_;
  volatile uint32_t SCFG_3_;
  volatile uint32_t SCFG_4_;
  volatile uint32_t SCFG_5_;
  volatile uint32_t SCFG_6_;
  volatile uint32_t SCFG_7_;
  volatile uint32_t SCFG_8_;
  volatile uint32_t SCFG_9_;
  volatile uint32_t RESERVED_68[6];
  volatile uint32_t PRAS0;
  volatile uint32_t RESERVED_84;
  volatile uint32_t PRAS1;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t PRAS2;
  volatile uint32_t RESERVED_94;
  volatile uint32_t PRAS3;
  volatile uint32_t RESERVED_9C;
  volatile uint32_t PRAS4;
  volatile uint32_t RESERVED_A4;
  volatile uint32_t PRAS5;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t PRAS6;
  volatile uint32_t RESERVED_B4;
  volatile uint32_t PRAS7;
  volatile uint32_t RESERVED_BC;
  volatile uint32_t PRAS8;
  volatile uint32_t RESERVED_C4;
  volatile uint32_t PRAS9;
  volatile uint32_t RESERVED_CC[13];
  volatile uint32_t MRCR;
  volatile uint32_t RESERVED_104[56];
  volatile uint32_t WPMR;
  volatile uint32_t WPSR;
} zl_matrix_t;

#define ZL_MATRIX ((zl_matrix_t *)0x400E0200u)
typedef struct {
  volatile uint32_t PMC_SCER;
  volatile uint32_t PMC_SCDR;
  volatile uint32_t PMC_SCSR;
  volatile uint32_t RESERVED_C;
  volatile uint32_t PMC_PCER0;
  volatile uint32_t PMC_PCDR0;
  volatile uint32_t PMC_PCSR0;
  volatile uint32_t CKGR_UCKR;
  volatile uint32_t CKGR_MOR;
  volatile uint32_t CKGR_MCFR;
  volatile uint32_t CKGR_PLLAR;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t PMC_MCKR;
  volatile uint32_t RESERVED_34[3];
  volatile uint32_t PMC_PCK_0_;
  volatile uint32_t PMC_PCK_1_;
  volatile uint32_t PMC_PCK_2_;
  volatile uint32_t RESERVED_4C[5];
  volatile uint32_t PMC_IER;
  volatile uint32_t PMC_IDR;
  volatile uint32_t PMC_SR;
  volatile uint32_t PMC_IMR;
  volatile uint32_t PMC_FSMR;
  volatile uint32_t PMC_FSPR;
  volatile uint32_t PMC_FOCR;
  volatile uint32_t RESERVED_7C[26];
  volatile uint32_t PMC_WPMR;
  volatile uint32_t PMC_WPSR;
} zl_pmc_t;

#define ZL_PMC ((zl_pmc_t *)0x400E0400u)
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
  volatile uint32_t RESERVED_24[55];
  volatile uint32_t RPR;
  volatile uint32_t RCR;
  volatile uint32_t TPR;
  volatile uint32_t TCR;
  volatile uint32_t RNPR;
  volatile uint32_t RNCR;
  volatile uint32_t TNPR;
  volatile uint32_t TNCR;
  volatile uint32_t PTCR;
  volatile uint32_t PTSR;
} zl_uart_t;

#define ZL_UART ((zl_uart_t *)0x400E0600u)
typedef struct {
  volatile uint32_t CIDR;
  volatile uint32_t EXID;
} zl_chipid_t;

#define ZL_CHIPID ((zl_chipid_t *)0x400E0740u)
typedef struct {
  volatile uint32_t FMR;
  volatile uint32_t FCR;
  volatile uint32_t FSR;
  volatile uint32_t FRR;
} zl_efc0_t;

#define ZL_EFC0 ((zl_efc0_t *)0x400E0800u)
#define ZL_EFC1 ((zl_efc0_t *)0x400E0A00u)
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
  volatile uint32_t ABSR;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t SCIFSR;
  volatile uint32_t DIFSR;
  volatile uint32_t IFDGSR;
  volatile uint32_t SCDR;
  volatile uint32_t RESERVED_90[4];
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
} zl_pioa_t;

#define ZL_PIOA ((zl_pioa_t *)0x400E0C00u)
#define ZL_PIOB ((zl_pioa_t *)0x400E0E00u)
#define ZL_PIOC ((zl_pioa_t *)0x400E1000u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SR;
  volatile uint32_t MR;
} zl_rstc_t;

#define ZL_RSTC ((zl_rstc_t *)0x400E1200u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t SMMR;
  volatile uint32_t MR;
  volatile uint32_t WUMR;
  volatile uint32_t WUIR;
  volatile uint32_t SR;
} zl_supc_t;

#define ZL_SUPC ((zl_supc_t *)0x400E1210u)
typedef struct {
  volatile uint32_t MR;
  volatile uint32_t AR;
  volatile uint32_t VR;
  volatile uint32_t SR;
} zl_rtt_t;

#define ZL_RTT ((zl_rtt_t *)0x400E1230u)
typedef struct {
  volatile uint32_t CR;
  volatile uint32_t MR;
  volatile uint32_t SR;
} zl_wdt_t;

#define ZL_WDT ((zl_wdt_t *)0x400E1250u)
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
  volatile uint32_t RESERVED_30[45];
  volatile uint32_t WPMR;
} zl_rtc_t;

#define ZL_RTC ((zl_rtc_t *)0x400E1260u)
typedef struct {
  volatile uint32_t GPBR_0_;
  volatile uint32_t GPBR_1_;
  volatile uint32_t GPBR_2_;
  volatile uint32_t GPBR_3_;
  volatile uint32_t GPBR_4_;
  volatile uint32_t GPBR_5_;
  volatile uint32_t GPBR_6_;
  volatile uint32_t GPBR_7_;
} zl_gpbr_t;

#define ZL_GPBR ((zl_gpbr_t *)0x400E1290u)

#endif /* ZL_CHIP_REGISTERS_H */
