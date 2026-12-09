/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：tle984x（CPU CM0，优先级位宽 2） */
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
  volatile uint32_t CTRL4;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t TH0_3_LOWER;
  volatile uint32_t TH4_7_LOWER;
  volatile uint32_t CAL_CH0_1;
  volatile uint32_t CAL_CH2_3;
  volatile uint32_t CAL_CH4_5;
  volatile uint32_t CAL_CH6_7;
  volatile uint32_t CAL_CH8_9;
  volatile uint32_t CAL_CH10_11;
  volatile uint32_t FILTCOEFF0_11;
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
  volatile uint32_t DIFFCH_OUT2;
  volatile uint32_t DIFFCH_OUT3;
  volatile uint32_t DIFFCH_OUT4;
  volatile uint32_t FILT_UP_CTRL;
  volatile uint32_t FILT_LO_CTRL;
  volatile uint32_t RESERVED_B8[2];
  volatile uint32_t TH8_11_LOWER;
  volatile uint32_t DCHTH1_4_LOWER;
  volatile uint32_t TH0_3_UPPER;
  volatile uint32_t TH4_7_UPPER;
  volatile uint32_t TH8_11_UPPER;
  volatile uint32_t DCHTH1_4_UPPER;
  volatile uint32_t CNT0_3_LOWER;
  volatile uint32_t CNT4_7_LOWER;
  volatile uint32_t CNT8_11_LOWER;
  volatile uint32_t DCHCNT1_4_LOWER;
  volatile uint32_t CNT0_3_UPPER;
  volatile uint32_t CNT4_7_UPPER;
  volatile uint32_t CNT8_11_UPPER;
  volatile uint32_t DCHCNT1_4_UPPER;
  volatile uint32_t MMODE0_11;
  volatile uint32_t DUIN_SEL;
  volatile uint32_t IRQS_2;
  volatile uint32_t STS_2;
  volatile uint32_t IRQCLR_2;
  volatile uint32_t IRQEN_2;
  volatile uint32_t FILT_OUT12;
  volatile uint32_t RESERVED_114[3];
  volatile uint32_t FILT_OUTEIM;
  volatile uint32_t STS_1;
  volatile uint32_t STSCLR_1;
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
  volatile uint32_t SQ1_4;
  volatile uint32_t SQ5_8;
  volatile uint32_t RESERVED_28[3];
  volatile uint32_t CAL_CH0_1;
  volatile uint32_t CAL_CH2_3;
  volatile uint32_t CAL_CH4_5;
  volatile uint32_t CAL_CH6_7;
  volatile uint32_t RESERVED_44;
  volatile uint32_t FILTCOEFF0_7;
  volatile uint32_t RESERVED_4C;
  volatile uint32_t FILT_OUT0;
  volatile uint32_t FILT_OUT1;
  volatile uint32_t FILT_OUT2;
  volatile uint32_t FILT_OUT3;
  volatile uint32_t FILT_OUT4;
  volatile uint32_t FILT_OUT5;
  volatile uint32_t FILT_OUT6;
  volatile uint32_t RESERVED_6C[3];
  volatile uint32_t FILT_UP_CTRL;
  volatile uint32_t FILT_LO_CTRL;
  volatile uint32_t TH0_3_LOWER;
  volatile uint32_t TH4_7_LOWER;
  volatile uint32_t RESERVED_88;
  volatile uint32_t TH0_3_UPPER;
  volatile uint32_t TH4_7_UPPER;
  volatile uint32_t RESERVED_94;
  volatile uint32_t CNT0_3_LOWER;
  volatile uint32_t CNT4_7_LOWER;
  volatile uint32_t RESERVED_A0;
  volatile uint32_t CNT0_3_UPPER;
  volatile uint32_t CNT4_7_UPPER;
  volatile uint32_t RESERVED_AC;
  volatile uint32_t MMODE0_7;
  volatile uint32_t RESERVED_B4[2];
  volatile uint32_t STATUS;
} zl_adc2_t;

#define ZL_ADC2 ((zl_adc2_t *)0x4801C000u)
typedef struct {
  volatile uint32_t RESERVED_0;
} zl_ccu6_t;

/* CCU6：以下寄存器不是 32 位，**未进结构体**（只出 32 位成员；要用请按字节/半字访问）：
   CC63R@0x0(16 位)、TCTR4@0x4(16 位)、MCMOUTS@0x8(16 位)、ISR@0xC(16 位)、CMPMODIF@0x10(16 位)、CC60SR@0x14(16 位)、CC61SR@0x18(16 位)、CC62SR@0x1C(16 位)、CC63SR@0x20(16 位)、T12PR@0x24(16 位)、T13PR@0x28(16 位)、T12DTC@0x2C(16 位)、TCTR0@0x30(16 位)、CC60R@0x34(16 位)、CC61R@0x38(16 位)、CC62R@0x3C(16 位)、T12MSEL@0x40(16 位)、IEN@0x44(16 位)、INP@0x48(16 位)、ISS@0x4C(16 位)、PSLR@0x50(16 位)、MCMCTR@0x54(16 位)、TCTR2@0x58(16 位)、MODCTR@0x5C(16 位)、TRPCTR@0x60(16 位)、MCMOUT@0x64(16 位)、IS@0x68(16 位)、PISEL0@0x6C(16 位)、PISEL2@0x74(16 位)、T12@0x78(16 位)、T13@0x7C(16 位)、CMPSTAT@0x80(16 位)
 */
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
  volatile uint32_t HS1_TRIM;
  volatile uint32_t HS2_TRIM;
  volatile uint32_t PWMSRCSEL;
} zl_hs_t;

#define ZL_HS ((zl_hs_t *)0x40024000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t CTRL;
  volatile uint32_t IRQS;
  volatile uint32_t IRQCLR;
  volatile uint32_t IRQEN;
  volatile uint32_t RESERVED_14;
  volatile uint32_t LS1_TRIM;
  volatile uint32_t PWMSRCSEL;
  volatile uint32_t LS2_TRIM;
} zl_ls_t;

#define ZL_LS ((zl_ls_t *)0x4001C000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t TEMPSENSE_CTRL;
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
  volatile uint32_t RESERVED_24[4];
  volatile uint32_t MON_CNF1;
  volatile uint32_t MON_CNF2;
  volatile uint32_t RESERVED_3C[5];
  volatile uint32_t LIN_WAKE_EN;
  volatile uint32_t RESERVED_54[2];
  volatile uint32_t HIGHSIDE_CTRL;
  volatile uint32_t RESERVED_60[3];
  volatile uint32_t CNF_RST_TFB;
  volatile uint32_t WFS;
  volatile uint32_t RESERVED_74[14];
  volatile uint32_t CNF_WAKE_FILTER;
  volatile uint32_t RESERVED_B0[4];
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
  volatile uint32_t RESERVED_50;
  volatile uint32_t APCLK_CTRL;
  volatile uint32_t APCLK;
  volatile uint32_t APCLK_STS;
  volatile uint32_t PMCON;
  volatile uint32_t APCLK_SCLR;
  volatile uint32_t RSTCON;
  volatile uint32_t ADC1_CLK;
  volatile uint32_t SYSCON0;
  volatile uint32_t SYS_STRTUP_STS;
  volatile uint32_t WAKECON;
  volatile uint32_t IRCON5;
  volatile uint32_t RESERVED_80[2];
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
  volatile uint32_t EMOP;
  volatile uint32_t GPT12PISEL;
  volatile uint32_t EDCCON;
  volatile uint32_t EDCSTAT;
  volatile uint32_t MEMSTAT;
  volatile uint32_t NVM_PROT_STS;
  volatile uint32_t MEM_ACC_STS;
  volatile uint32_t P0_POCON0;
  volatile uint32_t RESERVED_EC[2];
  volatile uint32_t TCCR;
  volatile uint32_t P1_POCON0;
  volatile uint32_t MODPISEL4;
  volatile uint32_t RESERVED_100[3];
  volatile uint32_t EDCSCLR;
  volatile uint32_t RESERVED_110[19];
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
  volatile uint32_t CTRL;
  volatile uint32_t IRQS;
  volatile uint32_t IRQCLR;
  volatile uint32_t IRQEN;
} zl_trx_t;

#define ZL_TRX ((zl_trx_t *)0x4801E000u)
typedef struct {
  volatile uint32_t SCON;
  volatile uint32_t SBUF;
  volatile uint32_t SCONCLR;
} zl_uart1_t;

#define ZL_UART1 ((zl_uart1_t *)0x48020000u)
#define ZL_UART2 ((zl_uart1_t *)0x48022000u)

#endif /* ZL_CHIP_REGISTERS_H */
