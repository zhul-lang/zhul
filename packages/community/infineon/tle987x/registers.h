/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：TLE987x（CPU CM3，优先级位宽 4） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CTRL_STS;
  volatile uint32_t GLOBCTR;
  volatile uint32_t CHx_EIM;
  volatile uint32_t CHx_ESM;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t SQ1_4;
  volatile uint32_t SQ5_8;
  volatile uint32_t RESERVED_20;
  volatile uint32_t DWSEL;
  volatile uint32_t STC_0_3;
  volatile uint32_t STC_4_7;
  volatile uint32_t RESERVED_30[4];
  volatile uint32_t RES_OUT_EIM;
  volatile uint32_t RESERVED_44[3];
  volatile uint32_t SQ_FB;
  volatile uint32_t RES_OUT7;
  volatile uint32_t RES_OUT6;
  volatile uint32_t RES_OUT5;
  volatile uint32_t RES_OUT4;
  volatile uint32_t RES_OUT3;
  volatile uint32_t RES_OUT2;
  volatile uint32_t RES_OUT1;
  volatile uint32_t RES_OUT0;
  volatile uint32_t GLOBSTR;
  volatile uint32_t IS;
  volatile uint32_t IE;
  volatile uint32_t ICLR;
} zl_adc1_t;

#define ZL_ADC1 ((zl_adc1_t *)0x40004000u)
typedef struct {
  volatile uint32_t CTRL_STS;
  volatile uint32_t SQ_FB;
  volatile uint32_t CHx_EIM;
  volatile uint32_t CHx_ESM;
  volatile uint32_t RESERVED_10;
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t CTRL4;
  volatile uint32_t SQ1_4;
  volatile uint32_t SQ5_8;
  volatile uint32_t SQ9_10;
  volatile uint32_t SQ1_8_int;
  volatile uint32_t SQ9_10_int;
  volatile uint32_t CAL_CH0_1;
  volatile uint32_t CAL_CH2_3;
  volatile uint32_t CAL_CH4_5;
  volatile uint32_t CAL_CH6_7;
  volatile uint32_t CAL_CH8_9;
  volatile uint32_t FILTCOEFF0_5;
  volatile uint32_t FILTCOEFF6_9;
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
  volatile uint32_t FILT_UP_CTRL;
  volatile uint32_t FILT_LO_CTRL;
  volatile uint32_t TH0_3_LOWER;
  volatile uint32_t TH4_5_LOWER;
  volatile uint32_t TH6_9_LOWER;
  volatile uint32_t TH0_3_UPPER;
  volatile uint32_t TH4_5_UPPER;
  volatile uint32_t TH6_9_UPPER;
  volatile uint32_t CNT0_3_LOWER;
  volatile uint32_t CNT4_5_LOWER;
  volatile uint32_t CNT6_9_LOWER;
  volatile uint32_t CNT0_3_UPPER;
  volatile uint32_t CNT4_5_UPPER;
  volatile uint32_t CNT6_9_UPPER;
  volatile uint32_t MMODE0_5;
  volatile uint32_t RESERVED_B4[2];
  volatile uint32_t HV_STS;
} zl_adc2_t;

#define ZL_ADC2 ((zl_adc2_t *)0x4801C000u)
typedef struct {
  volatile uint32_t CTRL_STS;
  volatile uint32_t RESU;
} zl_adc34_t;

#define ZL_ADC34 ((zl_adc34_t *)0x40008000u)
typedef struct {
  volatile uint32_t CTRL1;
  volatile uint32_t CTRL2;
  volatile uint32_t CTRL3;
  volatile uint32_t RESERVED_C;
  volatile uint32_t OFF_SEQ_CTRL;
  volatile uint32_t ON_SEQ_CTRL;
  volatile uint32_t TRIM_DRVx;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CP_CTRL_STS;
  volatile uint32_t CP_CLK_CTRL;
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
  volatile uint32_t RESERVED_0;
  volatile uint32_t ICT;
  volatile uint32_t RESERVED_8[2];
  volatile uint32_t SYSTICK_CS;
  volatile uint32_t SYSTICK_RL;
  volatile uint32_t SYSTICK_CUR;
  volatile uint32_t SYSTICK_CAL;
  volatile uint32_t RESERVED_20[56];
  volatile uint32_t NVIC_ISER0;
  volatile uint32_t RESERVED_104[31];
  volatile uint32_t NVIC_ICER0;
  volatile uint32_t RESERVED_184[31];
  volatile uint32_t NVIC_ISPR0;
  volatile uint32_t RESERVED_204[31];
  volatile uint32_t NVIC_ICPR0;
  volatile uint32_t RESERVED_284[31];
  volatile uint32_t NVIC_IABR0;
  volatile uint32_t RESERVED_304[63];
  volatile uint32_t NVIC_IPR0;
  volatile uint32_t NVIC_IPR1;
  volatile uint32_t NVIC_IPR2;
  volatile uint32_t NVIC_IPR3;
  volatile uint32_t RESERVED_410[572];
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
} zl_cpu_t;

#define ZL_CPU ((zl_cpu_t *)0xE000E000u)
typedef struct {
  volatile uint32_t STATUS;
  volatile uint32_t CFG;
  volatile uint32_t CTRL_BASE_PTR;
  volatile uint32_t ALT_CTRL_BASE_PTR;
  volatile uint32_t WAITONREQ_STATUS;
  volatile uint32_t CHNL_SW_REQUEST;
  volatile uint32_t CHNL_USEBURST_SET;
  volatile uint32_t CHNL_USEBURST_CLR;
  volatile uint32_t CHNL_REQ_MASK_SET;
  volatile uint32_t CHNL_REQ_MASK_CLR;
  volatile uint32_t CHNL_ENABLE_SET;
  volatile uint32_t CHNL_ENABLE_CLR;
  volatile uint32_t CHNL_PRI_ALT_SET;
  volatile uint32_t CHNL_PRI_ALT_CLR;
  volatile uint32_t CHNL_PRIORITY_SET;
  volatile uint32_t CHNL_PRIORITY_CLR;
  volatile uint32_t RESERVED_40[3];
  volatile uint32_t ERR_CLR;
} zl_dma_t;

#define ZL_DMA ((zl_dma_t *)0x50014000u)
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
  volatile uint32_t CTRL_STS;
} zl_lin_t;

#define ZL_LIN ((zl_lin_t *)0x4801E000u)
typedef struct {
  volatile uint32_t P2_ADCSEL_CTRL;
  volatile uint32_t VMON_SEN_CTRL;
  volatile uint32_t BEMFC_CTRL_STS;
  volatile uint32_t CSA_CTRL;
  volatile uint32_t TEMPSENSE_CTRL;
  volatile uint32_t REF1_STS;
  volatile uint32_t REF2_CTRL;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t TRIM_BEMFx;
} zl_mf_t;

#define ZL_MF ((zl_mf_t *)0x48018000u)
typedef struct {
  volatile uint32_t WAKE_STATUS;
  volatile uint32_t PMU_SUPPLY_STS;
  volatile uint32_t VDDEXT_CTRL;
  volatile uint32_t RESERVED_C;
  volatile uint32_t PMU_RESET_STS1;
  volatile uint32_t PMU_RESET_STS2;
  volatile uint32_t RESERVED_18[2];
  volatile uint32_t CNF_PMU_SETTINGS;
  volatile uint32_t RESERVED_24;
  volatile uint32_t CNF_CYC_SENSE;
  volatile uint32_t CNF_CYC_WAKE;
  volatile uint32_t CNF_CYC_SAMPLE_DEL;
  volatile uint32_t MON_CNF;
  volatile uint32_t RESERVED_38[6];
  volatile uint32_t LIN_WAKE_EN;
  volatile uint32_t RESERVED_54[6];
  volatile uint32_t CNF_RST_TFB;
  volatile uint32_t SYS_FAIL_STS;
  volatile uint32_t RESERVED_74[3];
  volatile uint32_t WAKE_STS_FAIL;
  volatile uint32_t WAKE_STS_MON;
  volatile uint32_t WAKE_STS_GPIO0;
  volatile uint32_t WAKE_STS_GPIO1;
  volatile uint32_t RESERVED_90[7];
  volatile uint32_t CNF_WAKE_FILTER;
  volatile uint32_t RESERVED_B0[4];
  volatile uint32_t GPUDATA00;
  volatile uint32_t GPUDATA01;
  volatile uint32_t GPUDATA02;
  volatile uint32_t GPUDATA03;
  volatile uint32_t GPUDATA04;
  volatile uint32_t GPUDATA05;
  volatile uint32_t WAKE_CONF_GPIO0_RISE;
  volatile uint32_t WAKE_CONF_GPIO0_FALL;
  volatile uint32_t WAKE_CONF_GPIO0_CYC;
  volatile uint32_t WAKE_CONF_GPIO1_RISE;
  volatile uint32_t WAKE_CONF_GPIO1_FALL;
  volatile uint32_t WAKE_CONF_GPIO1_CYC;
  volatile uint32_t RESERVED_F0[121];
  volatile uint32_t SystemStartConfig;
} zl_pmu_t;

#define ZL_PMU ((zl_pmu_t *)0x50004000u)
typedef struct {
  volatile uint32_t P0_DATA;
  volatile uint32_t P0_DIR;
  volatile uint32_t P1_DATA;
  volatile uint32_t P1_DIR;
  volatile uint32_t P2_DATA;
  volatile uint32_t P2_DIR;
  volatile uint32_t P0_PUDSEL;
  volatile uint32_t P0_PUDEN;
  volatile uint32_t P1_PUDSEL;
  volatile uint32_t P1_PUDEN;
  volatile uint32_t P2_PUDSEL;
  volatile uint32_t P2_PUDEN;
  volatile uint32_t P0_ALTSEL0;
  volatile uint32_t P0_ALTSEL1;
  volatile uint32_t P1_ALTSEL0;
  volatile uint32_t P1_ALTSEL1;
  volatile uint32_t P0_OD;
  volatile uint32_t P1_OD;
} zl_port_t;

#define ZL_PORT ((zl_port_t *)0x48028000u)
typedef struct {
  volatile uint32_t NMICLR;
  volatile uint32_t IRCON0;
  volatile uint32_t IRCON1;
  volatile uint32_t IRCON2;
  volatile uint32_t IRCON3;
  volatile uint32_t IRCON4;
  volatile uint32_t NMISR;
  volatile uint32_t IEN0;
  volatile uint32_t RESERVED_20;
  volatile uint32_t NMICON;
  volatile uint32_t EXICON0;
  volatile uint32_t IRCON0CLR;
  volatile uint32_t MODIEN1;
  volatile uint32_t MODIEN2;
  volatile uint32_t MODIEN3;
  volatile uint32_t MODIEN4;
  volatile uint32_t PMCON0;
  volatile uint32_t PLL_CON;
  volatile uint32_t CMCON1;
  volatile uint32_t CMCON2;
  volatile uint32_t WDTCON;
  volatile uint32_t APCLK_CTRL1;
  volatile uint32_t APCLK1;
  volatile uint32_t APCLK2;
  volatile uint32_t PMCON1;
  volatile uint32_t PMCON2;
  volatile uint32_t RSTCON;
  volatile uint32_t APCLK_CTRL2;
  volatile uint32_t SYSCON0;
  volatile uint32_t SYS_STRTUP_STS;
  volatile uint32_t WDTREL;
  volatile uint32_t WDTWINB;
  volatile uint32_t WDTL;
  volatile uint32_t WDTH;
  volatile uint32_t BCON1;
  volatile uint32_t BGL1;
  volatile uint32_t BGH1;
  volatile uint32_t LINST;
  volatile uint32_t BCON2;
  volatile uint32_t BGL2;
  volatile uint32_t BGH2;
  volatile uint32_t LINSCLR;
  volatile uint32_t ID;
  volatile uint32_t PASSWD;
  volatile uint32_t OSC_CON;
  volatile uint32_t COCON;
  volatile uint32_t MODPISEL;
  volatile uint32_t MODPISEL1;
  volatile uint32_t MODPISEL2;
  volatile uint32_t MODPISEL3;
  volatile uint32_t MODSUSP1;
  volatile uint32_t MODSUSP2;
  volatile uint32_t GPT12PISEL;
  volatile uint32_t EDCCON;
  volatile uint32_t EDCSTAT;
  volatile uint32_t MEMSTAT;
  volatile uint32_t NVM_PROT_STS;
  volatile uint32_t MEM_ACC_STS;
  volatile uint32_t P0_POCON0;
  volatile uint32_t P0_POCON1;
  volatile uint32_t P0_POCON2;
  volatile uint32_t TCCR;
  volatile uint32_t P1_POCON0;
  volatile uint32_t P1_POCON1;
  volatile uint32_t P1_POCON2;
  volatile uint32_t RESERVED_104[2];
  volatile uint32_t EDCSCLR;
  volatile uint32_t RESERVED_110[13];
  volatile uint32_t DMAIEN1;
  volatile uint32_t DMAIEN2;
  volatile uint32_t DMASRCSEL;
  volatile uint32_t RESERVED_150;
  volatile uint32_t DMAIRC1;
  volatile uint32_t DMAIRC2;
  volatile uint32_t GPT12IEN;
  volatile uint32_t GPT12IRC;
  volatile uint32_t GPT12ICLR;
  volatile uint32_t RESERVED_168[4];
  volatile uint32_t IRCON1CLR;
  volatile uint32_t IRCON2CLR;
  volatile uint32_t DMASRCSEL2;
  volatile uint32_t DMAIRC1CLR;
  volatile uint32_t DMAIRC2CLR;
  volatile uint32_t RESERVED_18C;
  volatile uint32_t IRCON3CLR;
  volatile uint32_t IRCON4CLR;
  volatile uint32_t DMASRCCLR;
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
  volatile uint32_t RESERVED_38[7];
  volatile uint32_t BDRV_ISCLR;
  volatile uint32_t BDRV_IS;
  volatile uint32_t BDRV_IRQ_CTRL;
  volatile uint32_t RESERVED_60[3];
  volatile uint32_t STCALIB;
  volatile uint32_t RESERVED_70[4];
  volatile uint32_t BFSTS;
  volatile uint32_t DBFA;
  volatile uint32_t SBFA;
  volatile uint32_t BFSTS_CLR;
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
  volatile uint32_t T2CON;
  volatile uint32_t T2MOD;
  volatile uint32_t RC2L;
  volatile uint32_t RC2H;
  volatile uint32_t T2L;
  volatile uint32_t T2H;
  volatile uint32_t T2CON1;
  volatile uint32_t T2ICLR;
} zl_timer2_t;

#define ZL_TIMER2 ((zl_timer2_t *)0x48004000u)
#define ZL_TIMER21 ((zl_timer2_t *)0x48005000u)
typedef struct {
  volatile uint32_t T3_TRIGG_CTRL;
  volatile uint32_t CMP;
  volatile uint32_t CNT;
  volatile uint32_t CTRL;
  volatile uint32_t MODE_CONF;
  volatile uint32_t ISRCLR;
} zl_timer3_t;

#define ZL_TIMER3 ((zl_timer3_t *)0x48006000u)
typedef struct {
  volatile uint32_t SCON;
  volatile uint32_t SBUF;
  volatile uint32_t SCONCLR;
} zl_uart1_t;

#define ZL_UART1 ((zl_uart1_t *)0x48020000u)
#define ZL_UART2 ((zl_uart1_t *)0x48022000u)

#endif /* ZL_CHIP_REGISTERS_H */
