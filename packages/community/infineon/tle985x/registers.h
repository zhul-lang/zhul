/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：TLE985x（CPU CM0，优先级位宽 2） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CTRL_STS;
  volatile uint32_t SQ_FB;
  volatile uint32_t CHx_EIM;
  volatile uint32_t CHx_ESM;
  volatile uint32_t MAX_TIME;
  volatile uint32_t CTRL2;
  volatile uint32_t CTRL3;
  volatile uint32_t CTRL5;
  volatile uint32_t SQ0_1;
  volatile uint32_t SQ2_3;
  volatile uint32_t SQ4_5;
  volatile uint32_t SQ6_7;
  volatile uint32_t SQ8_9;
  volatile uint32_t SQ10_11;
  volatile uint32_t SQ_CH_MAP;
  volatile uint32_t OFFSETCALIB;
  volatile uint32_t TH0_3_LOWER;
  volatile uint32_t TH4_7_LOWER;
  volatile uint32_t CAL_CH0_1;
  volatile uint32_t CAL_CH2_3;
  volatile uint32_t CAL_CH4_5;
  volatile uint32_t CAL_CH6_7;
  volatile uint32_t CAL_CH8_9;
  volatile uint32_t CAL_CH10_11;
  volatile uint32_t FILTCOEFF0_13;
  volatile uint32_t IRQS_1;
  volatile uint32_t IRQEN_1;
  volatile uint32_t IRQCLR_1;
  volatile uint32_t FILT_OUT0;
  volatile uint32_t FILT_OUT1;
  volatile uint32_t FILT_OUT2;
  volatile uint32_t FILT_OUT3;
  volatile uint32_t FILT_OUT4;
  volatile uint32_t FILT_OUT5;
  volatile uint32_t FILT_OUT6;
  volatile uint32_t FILT_OUT7;
  volatile uint32_t FILT_OUT8;
  volatile uint32_t FILT_OUT9;
  volatile uint32_t FILT_OUT10;
  volatile uint32_t FILT_OUT11;
  volatile uint32_t DIFFCH_OUT1;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t FILT_UPLO_CTRL;
  volatile uint32_t RESERVED_B4[2];
  volatile uint32_t STATUS;
  volatile uint32_t RESERVED_C0;
  volatile uint32_t DCHTH1_4_LOWER;
  volatile uint32_t TH0_3_UPPER;
  volatile uint32_t TH4_7_UPPER;
  volatile uint32_t RESERVED_D0;
  volatile uint32_t DCHTH1_4_UPPER;
  volatile uint32_t CNT0_3_LOWER;
  volatile uint32_t CNT4_7_LOWER;
  volatile uint32_t RESERVED_E0;
  volatile uint32_t DCHCNT1_4_LOWER;
  volatile uint32_t CNT0_3_UPPER;
  volatile uint32_t CNT4_7_UPPER;
  volatile uint32_t RESERVED_F0;
  volatile uint32_t DCHCNT1_4_UPPER;
  volatile uint32_t MMODE0_7;
  volatile uint32_t DUIN_SEL;
  volatile uint32_t IRQS_2;
  volatile uint32_t STS_2;
  volatile uint32_t IRQCLR_2;
  volatile uint32_t IRQEN_2;
  volatile uint32_t FILT_OUT12;
  volatile uint32_t RESERVED_114;
  volatile uint32_t PP_MAP0_3;
  volatile uint32_t PP_MAP4_7;
  volatile uint32_t FILT_OUTEIM;
  volatile uint32_t STS_1;
  volatile uint32_t STSCLR_1;
  volatile uint32_t RESERVED_12C;
  volatile uint32_t SQ12_13;
  volatile uint32_t RESERVED_134;
  volatile uint32_t CAL_CH12_13;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t FILT_OUT13;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x40004000u)
typedef struct {
  volatile uint32_t CTRL_STS;
  volatile uint32_t SQ_FB;
  volatile uint32_t CHx_EIM;
  volatile uint32_t RESERVED_C;
  volatile uint32_t MAX_TIME;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t CTRL4;
  volatile uint32_t SQ0_1;
  volatile uint32_t SQ4_5;
  volatile uint32_t SQ2_3;
  volatile uint32_t SQ6_7;
  volatile uint32_t SQ8_9;
  volatile uint32_t CAL_CH0_1;
  volatile uint32_t CAL_CH2_3;
  volatile uint32_t CAL_CH4_5;
  volatile uint32_t CAL_CH6_7;
  volatile uint32_t CAL_CH8_9;
  volatile uint32_t FILTCOEFF0_8;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t FILT_OUT0;
  volatile uint32_t FILT_OUT1;
  volatile uint32_t FILT_OUT2;
  volatile uint32_t FILT_OUT3;
  volatile uint32_t FILT_OUT4;
  volatile uint32_t FILT_OUT5;
  volatile uint32_t FILT_OUT6;
  volatile uint32_t FILT_OUT7;
  volatile uint32_t FILT_OUT8;
  volatile uint32_t RESERVED_74;
  volatile uint32_t FILT_UPLO_CTRL;
  volatile uint32_t RESERVED_7C;
  volatile uint32_t TH0_3_LOWER;
  volatile uint32_t TH4_7_LOWER;
  volatile uint32_t TH8_11_LOWER;
  volatile uint32_t TH0_3_UPPER;
  volatile uint32_t TH4_7_UPPER;
  volatile uint32_t TH8_11_UPPER;
  volatile uint32_t CNT0_3_LOWER;
  volatile uint32_t CNT4_7_LOWER;
  volatile uint32_t CNT8_11_LOWER;
  volatile uint32_t CNT0_3_UPPER;
  volatile uint32_t CNT4_7_UPPER;
  volatile uint32_t CNT8_11_UPPER;
  volatile uint32_t MMODE0_8;
  volatile uint32_t RESERVED_B4[2];
  volatile uint32_t STATUS;
} zl_adc2_t;

#define ZL_ADC2 ((zl_adc2_t *)0x4801C000u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t CTRL3;
  volatile uint32_t PWMSRCSEL;
  volatile uint32_t SEQMAP;
  volatile uint32_t RESERVED_14;
  volatile uint32_t TRIM_DRVx;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CP_CTRL;
  volatile uint32_t CP_CLK_CTRL;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t IGATECLMPONC;
  volatile uint32_t IGATECLMPOFFC;
  volatile uint32_t RESERVED_38[2];
  volatile uint32_t CP_IRQS;
  volatile uint32_t CP_IRQCLR;
  volatile uint32_t CP_IRQEN;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t OFFSEQHB1TC;
  volatile uint32_t OFFSEQHB1IC;
  volatile uint32_t ONSEQHB1TC;
  volatile uint32_t ONSEQHB1IC;
  volatile uint32_t RESERVED_60;
  volatile uint32_t SEQAFHB1IC;
  volatile uint32_t SEQAFHB1CD;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t OFFSEQHB2TC;
  volatile uint32_t OFFSEQHB2IC;
  volatile uint32_t ONSEQHB2TC;
  volatile uint32_t ONSEQHB2IC;
  volatile uint32_t RESERVED_80;
  volatile uint32_t SEQAFHB2IC;
  volatile uint32_t SEQAFHB2CD;
  volatile uint32_t RESERVED_8C;
  volatile uint32_t ASEQC;
  volatile uint32_t ASEQSTS;
  volatile uint32_t ONASEQTMIN;
  volatile uint32_t OFFASEQTMIN;
  volatile uint32_t ASEQIONMIN;
  volatile uint32_t ASEQIOFFMIN;
  volatile uint32_t ONASEQTMAX;
  volatile uint32_t OFFASEQTMAX;
  volatile uint32_t ASEQIONMAX;
  volatile uint32_t ASEQIOFFMAX;
  volatile uint32_t HB1ASEQONVAL;
  volatile uint32_t HB1ASEQOFFVAL;
  volatile uint32_t RESERVED_C0[4];
  volatile uint32_t HB2ASEQONVAL;
  volatile uint32_t HB2ASEQOFFVAL;
  volatile uint32_t ASEQERRCNT;
  volatile uint32_t RESERVED_DC;
  volatile uint32_t DCTRIM_DRVx;
  volatile uint32_t RESERVED_E4[3];
  volatile uint32_t IRQS;
  volatile uint32_t IRQCLR;
  volatile uint32_t IRQEN;
} zl_bdrv_t;

#define ZL_BDRV ((zl_bdrv_t *)0x40034000u)
typedef struct {
  volatile uint32_t CC63R;
  volatile uint32_t TCTR4;
  volatile uint32_t MCMOUTS;
  volatile uint32_t ISR;
  volatile uint32_t CMPMODIF;
  volatile uint32_t CC60SR;
  volatile uint32_t CC61SR;
  volatile uint32_t CC62SR;
  volatile uint32_t CC63SR;
  volatile uint32_t T12PR;
  volatile uint32_t T13PR;
  volatile uint32_t T12DTC;
  volatile uint32_t TCTR0;
  volatile uint32_t CC60R;
  volatile uint32_t CC61R;
  volatile uint32_t CC62R;
  volatile uint32_t T12MSEL;
  volatile uint32_t IEN;
  volatile uint32_t INP;
  volatile uint32_t ISS;
  volatile uint32_t PSLR;
  volatile uint32_t MCMCTR;
  volatile uint32_t TCTR2;
  volatile uint32_t MODCTR;
  volatile uint32_t TRPCTR;
  volatile uint32_t MCMOUT;
  volatile uint32_t IS;
  volatile uint32_t PISEL0;
  volatile uint32_t RESERVED_70;
  volatile uint32_t PISEL2;
  volatile uint32_t T12;
  volatile uint32_t T13;
  volatile uint32_t CMPSTAT;
} zl_ccu6_t;

#define ZL_CCU6 ((zl_ccu6_t *)0x4000C000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t SYSTICK_CSR;
  volatile uint32_t SYSTICK_RVR;
  volatile uint32_t SYSTICK_CVR;
  volatile uint32_t SYSTICK_CALIB;
  volatile uint32_t RESERVED_20[56];
  volatile uint32_t NVIC_ISER;
  volatile uint32_t RESERVED_104[31];
  volatile uint32_t NVIC_ICER;
  volatile uint32_t RESERVED_184[31];
  volatile uint32_t NVIC_ISPR;
  volatile uint32_t RESERVED_204[31];
  volatile uint32_t NVIC_ICPR;
  volatile uint32_t RESERVED_284[95];
  volatile uint32_t NVIC_IPR0;
  volatile uint32_t NVIC_IPR1;
  volatile uint32_t NVIC_IPR2;
  volatile uint32_t NVIC_IPR3;
  volatile uint32_t NVIC_IPR4;
  volatile uint32_t NVIC_IPR5;
  volatile uint32_t RESERVED_418[570];
  volatile uint32_t CPUID;
  volatile uint32_t ICSR;
  volatile uint32_t RESERVED_D08;
  volatile uint32_t AIRCR;
  volatile uint32_t SCR;
  volatile uint32_t CCR;
  volatile uint32_t RESERVED_D18;
  volatile uint32_t SHPR2;
  volatile uint32_t SHPR3;
  volatile uint32_t SHCSR;
} zl_cpu_t;

#define ZL_CPU ((zl_cpu_t *)0xE000E000u)
typedef struct {
  volatile uint32_t ID;
  volatile uint32_t PISEL;
  volatile uint32_t T2CON;
  volatile uint32_t T3CON;
  volatile uint32_t T4CON;
  volatile uint32_t T5CON;
  volatile uint32_t T6CON;
  volatile uint32_t CAPREL;
  volatile uint32_t T2;
  volatile uint32_t T3;
  volatile uint32_t T4;
  volatile uint32_t T5;
  volatile uint32_t T6;
} zl_gpt12e_t;

#define ZL_GPT12E ((zl_gpt12e_t *)0x40010000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CTRL;
  volatile uint32_t IRQS;
  volatile uint32_t IRQCLR;
  volatile uint32_t IRQEN;
  volatile uint32_t RESERVED_14[2];
  volatile uint32_t TRIM;
  volatile uint32_t RESERVED_20;
  volatile uint32_t PWMSRCSEL;
} zl_hs_t;

#define ZL_HS ((zl_hs_t *)0x40024000u)
typedef struct {
  volatile uint32_t CTRL;
  volatile uint32_t IRQS;
  volatile uint32_t IRQCLR;
  volatile uint32_t IRQEN;
} zl_lin_t;

#define ZL_LIN ((zl_lin_t *)0x4801E000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t GLBCON;
  volatile uint32_t MATH_ID;
  volatile uint32_t EVIER;
  volatile uint32_t EVFR;
  volatile uint32_t EVSFR;
  volatile uint32_t EVFCR;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t DVD;
  volatile uint32_t DVS;
  volatile uint32_t QUOT;
  volatile uint32_t RMD;
  volatile uint32_t DIVST;
  volatile uint32_t DIVCON;
} zl_math_t;

#define ZL_MATH ((zl_math_t *)0x48013000u)
typedef struct {
  volatile uint32_t CSA_CTRL;
  volatile uint32_t RESERVED_4[4];
  volatile uint32_t REF1_STS;
} zl_mf_t;

#define ZL_MF ((zl_mf_t *)0x48018000u)
typedef struct {
  volatile uint32_t WAKE_STATUS;
  volatile uint32_t GPIO_WAKE_STATUS;
  volatile uint32_t SUPPLY_STS;
  volatile uint32_t VDDEXT_CTRL;
  volatile uint32_t RESET_STS;
  volatile uint32_t RESERVED_14[3];
  volatile uint32_t SLEEP;
  volatile uint32_t DRV_CTRL;
  volatile uint32_t RESERVED_28[3];
  volatile uint32_t MON_CNF1;
  volatile uint32_t MON_CNF2;
  volatile uint32_t RESERVED_3C[5];
  volatile uint32_t LIN_WAKE_EN;
  volatile uint32_t OT_CTRL;
  volatile uint32_t RESERVED_58;
  volatile uint32_t HIGHSIDE_CTRL;
  volatile uint32_t RESERVED_60[3];
  volatile uint32_t CNF_RST_TFB;
  volatile uint32_t WFS;
  volatile uint32_t RESERVED_74[14];
  volatile uint32_t CNF_WAKE_FILTER;
  volatile uint32_t RESERVED_B0;
  volatile uint32_t PORCFG;
  volatile uint32_t RESERVED_B8;
  volatile uint32_t WAKE_CNF_GPIO0;
  volatile uint32_t GPUDATA0to3;
  volatile uint32_t GPUDATA4to7;
  volatile uint32_t GPUDATA8to11;
  volatile uint32_t WAKE_CNF_GPIO1;
} zl_pmu_t;

#define ZL_PMU ((zl_pmu_t *)0x50004000u)
typedef struct {
  volatile uint32_t P0_DATA;
  volatile uint32_t P0_DIR;
  volatile uint32_t P0_OD;
  volatile uint32_t P0_PUDSEL;
  volatile uint32_t P0_PUDEN;
  volatile uint32_t P0_ALTSEL0;
  volatile uint32_t P0_ALTSEL1;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t P1_DATA;
  volatile uint32_t P1_DIR;
  volatile uint32_t P1_OD;
  volatile uint32_t P1_PUDSEL;
  volatile uint32_t P1_PUDEN;
  volatile uint32_t P1_ALTSEL0;
  volatile uint32_t P1_ALTSEL1;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t P2_DATA;
  volatile uint32_t P2_DIR;
  volatile uint32_t RESERVED_48;
  volatile uint32_t P2_PUDSEL;
  volatile uint32_t P2_PUDEN;
} zl_port_t;

#define ZL_PORT ((zl_port_t *)0x48028000u)
typedef struct {
  volatile uint32_t NMISRCLR;
  volatile uint32_t IRCON0;
  volatile uint32_t IRCON1;
  volatile uint32_t IRCON2;
  volatile uint32_t IRCON3;
  volatile uint32_t IRCON4;
  volatile uint32_t NMISR;
  volatile uint32_t IEN0;
  volatile uint32_t VTOR;
  volatile uint32_t NMICON;
  volatile uint32_t EXICON0;
  volatile uint32_t EXICON1;
  volatile uint32_t MODIEN1;
  volatile uint32_t MODIEN2;
  volatile uint32_t MODIEN3;
  volatile uint32_t MODIEN4;
  volatile uint32_t PMCON0;
  volatile uint32_t PLL_CON;
  volatile uint32_t CMCON1;
  volatile uint32_t CMCON2;
  volatile uint32_t WDTCON;
  volatile uint32_t APCLK_CTRL;
  volatile uint32_t APCLK;
  volatile uint32_t APCLK_STS;
  volatile uint32_t PMCON;
  volatile uint32_t APCLK_SCLR;
  volatile uint32_t RSTCON;
  volatile uint32_t ADC1_CLK;
  volatile uint32_t SYSCON0;
  volatile uint32_t SYS_STRTUP_STS;
  volatile uint32_t WDTREL;
  volatile uint32_t WDTWINB;
  volatile uint32_t WDT;
  volatile uint32_t RESERVED_84;
  volatile uint32_t BCON1;
  volatile uint32_t BGL1;
  volatile uint32_t BG1;
  volatile uint32_t LINST;
  volatile uint32_t BCON2;
  volatile uint32_t BGL2;
  volatile uint32_t BG2;
  volatile uint32_t LINSCLR;
  volatile uint32_t ID;
  volatile uint32_t PASSWD;
  volatile uint32_t OSC_CON;
  volatile uint32_t COCON;
  volatile uint32_t MODPISEL;
  volatile uint32_t MODPISEL1;
  volatile uint32_t MODPISEL2;
  volatile uint32_t MODPISEL3;
  volatile uint32_t MODSUSP;
  volatile uint32_t RESERVED_CC;
  volatile uint32_t GPT12PISEL;
  volatile uint32_t EDCCON;
  volatile uint32_t EDCSTAT;
  volatile uint32_t MEMSTAT;
  volatile uint32_t NVM_PROT_STS;
  volatile uint32_t MEM_ACC_STS;
  volatile uint32_t P0_POCON0;
  volatile uint32_t WAKECON;
  volatile uint32_t IRCON5;
  volatile uint32_t TCCR;
  volatile uint32_t P1_POCON0;
  volatile uint32_t MODPISEL4;
  volatile uint32_t XTAL_CTRL;
  volatile uint32_t RESERVED_104[2];
  volatile uint32_t EDCSCLR;
  volatile uint32_t RESERVED_110[7];
  volatile uint32_t STACK_OVFCLR;
  volatile uint32_t RESERVED_130[5];
  volatile uint32_t STACK_OVF_CTRL;
  volatile uint32_t STACK_OVF_ADDR;
  volatile uint32_t STACK_OVF_STS;
  volatile uint32_t BRDRV_CLK;
  volatile uint32_t RESERVED_154[2];
  volatile uint32_t GPT12IEN;
  volatile uint32_t GPT12IRC;
  volatile uint32_t RESERVED_164[5];
  volatile uint32_t IRCON0CLR;
  volatile uint32_t IRCON1CLR;
  volatile uint32_t GPT12ICLR;
  volatile uint32_t RESERVED_184[2];
  volatile uint32_t MONIEN;
  volatile uint32_t IRCON2CLR;
  volatile uint32_t IRCON3CLR;
  volatile uint32_t IRCON4CLR;
  volatile uint32_t IRCON5CLR;
} zl_scu_t;

#define ZL_SCU ((zl_scu_t *)0x50005000u)
typedef struct {
  volatile uint32_t AMCLK_FREQ_STS;
  volatile uint32_t AMCLK_CTRL;
  volatile uint32_t RESERVED_8;
  volatile uint32_t AMCLK_TH_HYS;
  volatile uint32_t RESERVED_10;
  volatile uint32_t SYS_ISCLR;
  volatile uint32_t SYS_IS;
  volatile uint32_t SYS_SUPPLY_IRQ_STS;
  volatile uint32_t SYS_SUPPLY_IRQ_CTRL;
  volatile uint32_t SYS_SUPPLY_IRQ_CLR;
  volatile uint32_t SYS_IRQ_CTRL;
  volatile uint32_t RESERVED_2C;
  volatile uint32_t PCU_CTRL_STS;
  volatile uint32_t WDT1_TRIG;
  volatile uint32_t RESERVED_38[13];
  volatile uint32_t STCALIB;
} zl_scupm_t;

#define ZL_SCUPM ((zl_scupm_t *)0x50006000u)
typedef struct {
  volatile uint32_t PISEL;
  volatile uint32_t CON;
  volatile uint32_t TB;
  volatile uint32_t RB;
  volatile uint32_t BR;
  volatile uint32_t ISRCLR;
} zl_ssc1_t;

#define ZL_SSC1 ((zl_ssc1_t *)0x48024000u)
#define ZL_SSC2 ((zl_ssc1_t *)0x48026000u)
typedef struct {
  volatile uint32_t CON;
  volatile uint32_t MOD;
  volatile uint32_t RC;
  volatile uint32_t RESERVED_C;
  volatile uint32_t CNT;
  volatile uint32_t RESERVED_14;
  volatile uint32_t ICLR;
  volatile uint32_t CON1;
} zl_timer2_t;

#define ZL_TIMER2 ((zl_timer2_t *)0x48004000u)
#define ZL_TIMER21 ((zl_timer2_t *)0x48005000u)
typedef struct {
  volatile uint32_t SCON;
  volatile uint32_t SBUF;
  volatile uint32_t SCONCLR;
} zl_uart1_t;

#define ZL_UART1 ((zl_uart1_t *)0x48020000u)
#define ZL_UART2 ((zl_uart1_t *)0x48022000u)

#endif /* ZL_CHIP_REGISTERS_H */
