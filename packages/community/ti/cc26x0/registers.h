/* 由 `zl svd` 生成 —— 请勿手工编辑（改寄存器请改 SVD 后重新生成） */
/* 来源：CC26x0（CPU CM3，优先级位宽 3） */
#ifndef ZL_CHIP_REGISTERS_H
#define ZL_CHIP_REGISTERS_H

#include <stdint.h>

typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t MEASCFG;
  volatile uint32_t RESERVED_8;
  volatile uint32_t TEMPP0;
  volatile uint32_t TEMPP1;
  volatile uint32_t TEMPP2;
  volatile uint32_t BATMONP0;
  volatile uint32_t BATMONP1;
  volatile uint32_t IOSTRP0;
  volatile uint32_t FLASHPUMPP0;
  volatile uint32_t BAT;
  volatile uint32_t BATUPD;
  volatile uint32_t TEMP;
  volatile uint32_t TEMPUPD;
} zl_aon_batmon_t;

#define ZL_AON_BATMON ((zl_aon_batmon_t *)0x40095000u)
typedef struct {
  volatile uint32_t MCUWUSEL;
  volatile uint32_t AUXWUSEL;
  volatile uint32_t EVTOMCUSEL;
  volatile uint32_t RTCSEL;
} zl_aon_event_t;

#define ZL_AON_EVENT ((zl_aon_event_t *)0x40093000u)
typedef struct {
  volatile uint32_t IOSTRMIN;
  volatile uint32_t IOSTRMED;
  volatile uint32_t IOSTRMAX;
  volatile uint32_t IOCLATCH;
  volatile uint32_t CLK32KCTL;
} zl_aon_ioc_t;

#define ZL_AON_IOC ((zl_aon_ioc_t *)0x40094000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t EVFLAGS;
  volatile uint32_t SEC;
  volatile uint32_t SUBSEC;
  volatile uint32_t SUBSECINC;
  volatile uint32_t CHCTL;
  volatile uint32_t CH0CMP;
  volatile uint32_t CH1CMP;
  volatile uint32_t CH2CMP;
  volatile uint32_t CH2CMPINC;
  volatile uint32_t CH1CAPT;
  volatile uint32_t SYNC;
} zl_aon_rtc_t;

#define ZL_AON_RTC ((zl_aon_rtc_t *)0x40092000u)
typedef struct {
  volatile uint32_t PWRCTL;
  volatile uint32_t RESETCTL;
  volatile uint32_t SLEEPCTL;
} zl_aon_sysctl_t;

#define ZL_AON_SYSCTL ((zl_aon_sysctl_t *)0x40090000u)
typedef struct {
  volatile uint32_t MCUCLK;
  volatile uint32_t AUXCLK;
  volatile uint32_t MCUCFG;
  volatile uint32_t AUXCFG;
  volatile uint32_t AUXCTL;
  volatile uint32_t PWRSTAT;
  volatile uint32_t SHUTDOWN;
  volatile uint32_t RESERVED_1C;
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t RESERVED_28[2];
  volatile uint32_t RECHARGECFG;
  volatile uint32_t RECHARGESTAT;
  volatile uint32_t OSCCFG;
  volatile uint32_t RESERVED_3C;
  volatile uint32_t JTAGCFG;
  volatile uint32_t JTAGUSERCODE;
} zl_aon_wuc_t;

#define ZL_AON_WUC ((zl_aon_wuc_t *)0x40091000u)
typedef struct {
  volatile uint32_t MUX0;
  volatile uint32_t MUX1;
  volatile uint32_t MUX2;
  volatile uint32_t MUX3;
  volatile uint32_t ISRC;
  volatile uint32_t COMP;
  volatile uint32_t MUX4;
  volatile uint32_t ADC0;
  volatile uint32_t ADC1;
  volatile uint32_t ADCREF0;
  volatile uint32_t ADCREF1;
} zl_aux_adi4_t;

#define ZL_AUX_ADI4 ((zl_aux_adi4_t *)0x400CB000u)
typedef struct {
  volatile uint32_t GPIODOUT;
  volatile uint32_t IOMODE;
  volatile uint32_t GPIODIN;
  volatile uint32_t GPIODOUTSET;
  volatile uint32_t GPIODOUTCLR;
  volatile uint32_t GPIODOUTTGL;
  volatile uint32_t GPIODIE;
} zl_aux_aiodio0_t;

#define ZL_AUX_AIODIO0 ((zl_aux_aiodio0_t *)0x400C1000u)
#define ZL_AUX_AIODIO1 ((zl_aux_aiodio0_t *)0x400C2000u)
typedef struct {
  volatile uint32_t RESERVED_0[4];
  volatile uint32_t ADCCTL;
  volatile uint32_t ADCFIFOSTAT;
  volatile uint32_t ADCFIFO;
  volatile uint32_t ADCTRIG;
  volatile uint32_t ISRCCTL;
} zl_aux_anaif_t;

#define ZL_AUX_ANAIF ((zl_aux_anaif_t *)0x400C9000u)
typedef struct {
  volatile uint32_t CTL0;
  volatile uint32_t CTL1;
  volatile uint32_t RADCEXTCFG;
  volatile uint32_t AMPCOMPCTL;
  volatile uint32_t AMPCOMPTH1;
  volatile uint32_t AMPCOMPTH2;
  volatile uint32_t ANABYPASSVAL1;
  volatile uint32_t ANABYPASSVAL2;
  volatile uint32_t ATESTCTL;
  volatile uint32_t ADCDOUBLERNANOAMPCTL;
  volatile uint32_t XOSCHFCTL;
  volatile uint32_t LFOSCCTL;
  volatile uint32_t RCOSCHFCTL;
  volatile uint32_t STAT0;
  volatile uint32_t STAT1;
  volatile uint32_t STAT2;
} zl_aux_ddi0_osc_t;

#define ZL_AUX_DDI0_OSC ((zl_aux_ddi0_osc_t *)0x400CA000u)
typedef struct {
  volatile uint32_t VECCFG0;
  volatile uint32_t VECCFG1;
  volatile uint32_t SCEWEVSEL;
  volatile uint32_t EVTOAONFLAGS;
  volatile uint32_t EVTOAONPOL;
  volatile uint32_t DMACTL;
  volatile uint32_t SWEVSET;
  volatile uint32_t EVSTAT0;
  volatile uint32_t EVSTAT1;
  volatile uint32_t EVTOMCUPOL;
  volatile uint32_t EVTOMCUFLAGS;
  volatile uint32_t COMBEVTOMCUMASK;
  volatile uint32_t RESERVED_30;
  volatile uint32_t VECFLAGS;
  volatile uint32_t EVTOMCUFLAGSCLR;
  volatile uint32_t EVTOAONFLAGSCLR;
  volatile uint32_t VECFLAGSCLR;
} zl_aux_evctl_t;

#define ZL_AUX_EVCTL ((zl_aux_evctl_t *)0x400C5000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t FETCHSTAT;
  volatile uint32_t CPUSTAT;
  volatile uint32_t WUSTAT;
  volatile uint32_t REG1_0;
  volatile uint32_t REG3_2;
  volatile uint32_t REG5_4;
  volatile uint32_t REG7_6;
  volatile uint32_t LOOPADDR;
  volatile uint32_t LOOPCNT;
} zl_aux_sce_t;

#define ZL_AUX_SCE ((zl_aux_sce_t *)0x400E1000u)
typedef struct {
  volatile uint32_t SMPH0;
  volatile uint32_t SMPH1;
  volatile uint32_t SMPH2;
  volatile uint32_t SMPH3;
  volatile uint32_t SMPH4;
  volatile uint32_t SMPH5;
  volatile uint32_t SMPH6;
  volatile uint32_t SMPH7;
  volatile uint32_t AUTOTAKE;
} zl_aux_smph_t;

#define ZL_AUX_SMPH ((zl_aux_smph_t *)0x400C8000u)
typedef struct {
  volatile uint32_t CTL;
  volatile uint32_t STAT;
  volatile uint32_t RESULT;
  volatile uint32_t SATCFG;
  volatile uint32_t TRIGSRC;
  volatile uint32_t TRIGCNT;
  volatile uint32_t TRIGCNTLOAD;
  volatile uint32_t TRIGCNTCFG;
  volatile uint32_t PRECTL;
  volatile uint32_t PRECNT;
} zl_aux_tdcif_t;

#define ZL_AUX_TDCIF ((zl_aux_tdcif_t *)0x400C4000u)
typedef struct {
  volatile uint32_t T0CFG;
  volatile uint32_t T1CFG;
  volatile uint32_t T0CTL;
  volatile uint32_t T0TARGET;
  volatile uint32_t T1TARGET;
  volatile uint32_t T1CTL;
} zl_aux_timer_t;

#define ZL_AUX_TIMER ((zl_aux_timer_t *)0x400C7000u)
typedef struct {
  volatile uint32_t MODCLKEN0;
  volatile uint32_t PWROFFREQ;
  volatile uint32_t PWRDWNREQ;
  volatile uint32_t PWRDWNACK;
  volatile uint32_t CLKLFREQ;
  volatile uint32_t CLKLFACK;
  volatile uint32_t RESERVED_18[4];
  volatile uint32_t WUEVFLAGS;
  volatile uint32_t WUEVCLR;
  volatile uint32_t ADCCLKCTL;
  volatile uint32_t TDCCLKCTL;
  volatile uint32_t REFCLKCTL;
  volatile uint32_t RTCSUBSECINC0;
  volatile uint32_t RTCSUBSECINC1;
  volatile uint32_t RTCSUBSECINCCTL;
  volatile uint32_t MCUBUSCTL;
  volatile uint32_t MCUBUSSTAT;
  volatile uint32_t AONCTLSTAT;
  volatile uint32_t AUXIOLATCH;
  volatile uint32_t RESERVED_58;
  volatile uint32_t MODCLKEN1;
} zl_aux_wuc_t;

#define ZL_AUX_WUC ((zl_aux_wuc_t *)0x400C6000u)
typedef struct {
  volatile uint32_t RESERVED_0[1002];
  volatile uint32_t EXT_LF_CLK;
  volatile uint32_t MODE_CONF_1;
  volatile uint32_t SIZE_AND_DIS_FLAGS;
  volatile uint32_t MODE_CONF;
  volatile uint32_t VOLT_LOAD_0;
  volatile uint32_t VOLT_LOAD_1;
  volatile uint32_t RTC_OFFSET;
  volatile uint32_t FREQ_OFFSET;
  volatile uint32_t IEEE_MAC_0;
  volatile uint32_t IEEE_MAC_1;
  volatile uint32_t IEEE_BLE_0;
  volatile uint32_t IEEE_BLE_1;
  volatile uint32_t BL_CONFIG;
  volatile uint32_t ERASE_CONF;
  volatile uint32_t CCFG_TI_OPTIONS;
  volatile uint32_t CCFG_TAP_DAP_0;
  volatile uint32_t CCFG_TAP_DAP_1;
  volatile uint32_t IMAGE_VALID_CONF;
  volatile uint32_t CCFG_PROT_31_0;
  volatile uint32_t CCFG_PROT_63_32;
  volatile uint32_t CCFG_PROT_95_64;
  volatile uint32_t CCFG_PROT_127_96;
} zl_ccfg_t;

#define ZL_CCFG ((zl_ccfg_t *)0x50003000u)
typedef struct {
  volatile uint32_t RESERVED_0[1022];
  volatile uint32_t TRACECLKMUX;
  volatile uint32_t DYN_CG;
} zl_cpu_tiprop_t;

#define ZL_CPU_TIPROP ((zl_cpu_tiprop_t *)0xE00FE000u)
typedef struct {
  volatile uint32_t DMACH0CTL;
  volatile uint32_t DMACH0EXTADDR;
  volatile uint32_t RESERVED_8;
  volatile uint32_t DMACH0LEN;
  volatile uint32_t RESERVED_10[2];
  volatile uint32_t DMASTAT;
  volatile uint32_t DMASWRESET;
  volatile uint32_t DMACH1CTL;
  volatile uint32_t DMACH1EXTADDR;
  volatile uint32_t RESERVED_28;
  volatile uint32_t DMACH1LEN;
  volatile uint32_t RESERVED_30[18];
  volatile uint32_t DMABUSCFG;
  volatile uint32_t DMAPORTERR;
  volatile uint32_t RESERVED_80[31];
  volatile uint32_t DMAHWVER;
  volatile uint32_t RESERVED_100[192];
  volatile uint32_t KEYWRITEAREA;
  volatile uint32_t KEYWRITTENAREA;
  volatile uint32_t KEYSIZE;
  volatile uint32_t KEYREADAREA;
  volatile uint32_t RESERVED_410[60];
  volatile uint32_t AESKEY20;
  volatile uint32_t AESKEY21;
  volatile uint32_t AESKEY22;
  volatile uint32_t AESKEY23;
  volatile uint32_t AESKEY30;
  volatile uint32_t AESKEY31;
  volatile uint32_t AESKEY32;
  volatile uint32_t AESKEY33;
  volatile uint32_t RESERVED_520[8];
  volatile uint32_t AESIV0;
  volatile uint32_t AESIV1;
  volatile uint32_t AESIV2;
  volatile uint32_t AESIV3;
  volatile uint32_t AESCTL;
  volatile uint32_t AESDATALEN0;
  volatile uint32_t AESDATALEN1;
  volatile uint32_t AESAUTHLEN;
  union {
    volatile uint32_t AESDATAOUT0;
    volatile uint32_t AESDATAIN0;
  };
  union {
    volatile uint32_t AESDATAOUT1;
    volatile uint32_t AESDATAIN1;
  };
  union {
    volatile uint32_t AESDATAOUT2;
    volatile uint32_t AESDATAIN2;
  };
  union {
    volatile uint32_t AESDATAOUT3;
    volatile uint32_t AESDATAIN3;
  };
  volatile uint32_t AESTAGOUT0;
  volatile uint32_t AESTAGOUT1;
  volatile uint32_t AESTAGOUT2;
  volatile uint32_t AESTAGOUT3;
  volatile uint32_t RESERVED_580[96];
  volatile uint32_t ALGSEL;
  volatile uint32_t DMAPROTCTL;
  volatile uint32_t RESERVED_708[14];
  volatile uint32_t SWRESET;
  volatile uint32_t RESERVED_744[15];
  volatile uint32_t IRQTYPE;
  volatile uint32_t IRQEN;
  volatile uint32_t IRQCLR;
  volatile uint32_t IRQSET;
  volatile uint32_t IRQSTAT;
  volatile uint32_t RESERVED_794[26];
  volatile uint32_t HWVER;
} zl_crypto_t;

#define ZL_CRYPTO ((zl_crypto_t *)0x40024000u)
typedef struct {
  volatile uint32_t CPUIRQSEL0;
  volatile uint32_t CPUIRQSEL1;
  volatile uint32_t CPUIRQSEL2;
  volatile uint32_t CPUIRQSEL3;
  volatile uint32_t CPUIRQSEL4;
  volatile uint32_t CPUIRQSEL5;
  volatile uint32_t CPUIRQSEL6;
  volatile uint32_t CPUIRQSEL7;
  volatile uint32_t CPUIRQSEL8;
  volatile uint32_t CPUIRQSEL9;
  volatile uint32_t CPUIRQSEL10;
  volatile uint32_t CPUIRQSEL11;
  volatile uint32_t CPUIRQSEL12;
  volatile uint32_t CPUIRQSEL13;
  volatile uint32_t CPUIRQSEL14;
  volatile uint32_t CPUIRQSEL15;
  volatile uint32_t CPUIRQSEL16;
  volatile uint32_t CPUIRQSEL17;
  volatile uint32_t CPUIRQSEL18;
  volatile uint32_t CPUIRQSEL19;
  volatile uint32_t CPUIRQSEL20;
  volatile uint32_t CPUIRQSEL21;
  volatile uint32_t CPUIRQSEL22;
  volatile uint32_t CPUIRQSEL23;
  volatile uint32_t CPUIRQSEL24;
  volatile uint32_t CPUIRQSEL25;
  volatile uint32_t CPUIRQSEL26;
  volatile uint32_t CPUIRQSEL27;
  volatile uint32_t CPUIRQSEL28;
  volatile uint32_t CPUIRQSEL29;
  volatile uint32_t CPUIRQSEL30;
  volatile uint32_t CPUIRQSEL31;
  volatile uint32_t CPUIRQSEL32;
  volatile uint32_t CPUIRQSEL33;
  volatile uint32_t RESERVED_88[30];
  volatile uint32_t RFCSEL0;
  volatile uint32_t RFCSEL1;
  volatile uint32_t RFCSEL2;
  volatile uint32_t RFCSEL3;
  volatile uint32_t RFCSEL4;
  volatile uint32_t RFCSEL5;
  volatile uint32_t RFCSEL6;
  volatile uint32_t RFCSEL7;
  volatile uint32_t RFCSEL8;
  volatile uint32_t RFCSEL9;
  volatile uint32_t RESERVED_128[54];
  volatile uint32_t GPT0ACAPTSEL;
  volatile uint32_t GPT0BCAPTSEL;
  volatile uint32_t RESERVED_208[62];
  volatile uint32_t GPT1ACAPTSEL;
  volatile uint32_t GPT1BCAPTSEL;
  volatile uint32_t RESERVED_308[62];
  volatile uint32_t GPT2ACAPTSEL;
  volatile uint32_t GPT2BCAPTSEL;
  volatile uint32_t RESERVED_408[64];
  volatile uint32_t UDMACH1SSEL;
  volatile uint32_t UDMACH1BSEL;
  volatile uint32_t UDMACH2SSEL;
  volatile uint32_t UDMACH2BSEL;
  volatile uint32_t UDMACH3SSEL;
  volatile uint32_t UDMACH3BSEL;
  volatile uint32_t UDMACH4SSEL;
  volatile uint32_t UDMACH4BSEL;
  volatile uint32_t UDMACH5SSEL;
  volatile uint32_t UDMACH5BSEL;
  volatile uint32_t UDMACH6SSEL;
  volatile uint32_t UDMACH6BSEL;
  volatile uint32_t UDMACH7SSEL;
  volatile uint32_t UDMACH7BSEL;
  volatile uint32_t UDMACH8SSEL;
  volatile uint32_t UDMACH8BSEL;
  volatile uint32_t UDMACH9SSEL;
  volatile uint32_t UDMACH9BSEL;
  volatile uint32_t UDMACH10SSEL;
  volatile uint32_t UDMACH10BSEL;
  volatile uint32_t UDMACH11SSEL;
  volatile uint32_t UDMACH11BSEL;
  volatile uint32_t UDMACH12SSEL;
  volatile uint32_t UDMACH12BSEL;
  volatile uint32_t RESERVED_568;
  volatile uint32_t UDMACH13BSEL;
  volatile uint32_t RESERVED_570;
  volatile uint32_t UDMACH14BSEL;
  volatile uint32_t RESERVED_578;
  volatile uint32_t UDMACH15BSEL;
  volatile uint32_t UDMACH16SSEL;
  volatile uint32_t UDMACH16BSEL;
  volatile uint32_t UDMACH17SSEL;
  volatile uint32_t UDMACH17BSEL;
  volatile uint32_t RESERVED_590[6];
  volatile uint32_t UDMACH21SSEL;
  volatile uint32_t UDMACH21BSEL;
  volatile uint32_t UDMACH22SSEL;
  volatile uint32_t UDMACH22BSEL;
  volatile uint32_t UDMACH23SSEL;
  volatile uint32_t UDMACH23BSEL;
  volatile uint32_t UDMACH24SSEL;
  volatile uint32_t UDMACH24BSEL;
  volatile uint32_t RESERVED_5C8[14];
  volatile uint32_t GPT3ACAPTSEL;
  volatile uint32_t GPT3BCAPTSEL;
  volatile uint32_t RESERVED_608[62];
  volatile uint32_t AUXSEL0;
  volatile uint32_t RESERVED_704[63];
  volatile uint32_t CM3NMISEL0;
  volatile uint32_t RESERVED_804[63];
  volatile uint32_t I2SSTMPSEL0;
  volatile uint32_t RESERVED_904[63];
  volatile uint32_t FRZSEL0;
  volatile uint32_t RESERVED_A04[319];
  volatile uint32_t SWEV;
} zl_event_t;

#define ZL_EVENT ((zl_event_t *)0x40083000u)
typedef struct {
  volatile uint32_t RESERVED_0[40];
  volatile uint32_t MISC_CONF_1;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t BAW_MEAS_5;
  volatile uint32_t BAW_MEAS_4;
  volatile uint32_t BAW_MEAS_3;
  volatile uint32_t BAW_MEAS_2;
  volatile uint32_t BAW_MEAS_1;
  volatile uint32_t CONFIG_RF_FRONTEND_DIV5;
  volatile uint32_t CONFIG_RF_FRONTEND_DIV6;
  volatile uint32_t CONFIG_RF_FRONTEND_DIV10;
  volatile uint32_t CONFIG_RF_FRONTEND_DIV12;
  volatile uint32_t CONFIG_RF_FRONTEND_DIV15;
  volatile uint32_t CONFIG_RF_FRONTEND_DIV30;
  volatile uint32_t CONFIG_SYNTH_DIV5;
  volatile uint32_t CONFIG_SYNTH_DIV6;
  volatile uint32_t CONFIG_SYNTH_DIV10;
  volatile uint32_t CONFIG_SYNTH_DIV12;
  volatile uint32_t CONFIG_SYNTH_DIV15;
  volatile uint32_t CONFIG_SYNTH_DIV30;
  volatile uint32_t CONFIG_MISC_ADC_DIV5;
  volatile uint32_t CONFIG_MISC_ADC_DIV6;
  volatile uint32_t CONFIG_MISC_ADC_DIV10;
  volatile uint32_t CONFIG_MISC_ADC_DIV12;
  volatile uint32_t CONFIG_MISC_ADC_DIV15;
  volatile uint32_t CONFIG_MISC_ADC_DIV30;
  volatile uint32_t RESERVED_10C[3];
  volatile uint32_t SHDW_DIE_ID_0;
  volatile uint32_t SHDW_DIE_ID_1;
  volatile uint32_t SHDW_DIE_ID_2;
  volatile uint32_t SHDW_DIE_ID_3;
  volatile uint32_t RESERVED_128[4];
  volatile uint32_t SHDW_OSC_BIAS_LDO_TRIM;
  volatile uint32_t SHDW_ANA_TRIM;
  volatile uint32_t RESERVED_140[9];
  volatile uint32_t FLASH_NUMBER;
  volatile uint32_t RESERVED_168;
  volatile uint32_t FLASH_COORDINATE;
  volatile uint32_t FLASH_E_P;
  volatile uint32_t FLASH_C_E_P_R;
  volatile uint32_t FLASH_P_R_PV;
  volatile uint32_t FLASH_EH_SEQ;
  volatile uint32_t FLASH_VHV_E;
  volatile uint32_t FLASH_PP;
  volatile uint32_t FLASH_PROG_EP;
  volatile uint32_t FLASH_ERA_PW;
  volatile uint32_t FLASH_VHV;
  volatile uint32_t FLASH_VHV_PV;
  volatile uint32_t FLASH_V;
  volatile uint32_t RESERVED_19C[62];
  volatile uint32_t USER_ID;
  volatile uint32_t RESERVED_298[6];
  volatile uint32_t FLASH_OTP_DATA3;
  volatile uint32_t ANA2_TRIM;
  volatile uint32_t LDO_TRIM;
  volatile uint32_t RESERVED_2BC[11];
  volatile uint32_t MAC_BLE_0;
  volatile uint32_t MAC_BLE_1;
  volatile uint32_t MAC_15_4_0;
  volatile uint32_t MAC_15_4_1;
  volatile uint32_t RESERVED_2F8[4];
  volatile uint32_t FLASH_OTP_DATA4;
  volatile uint32_t MISC_TRIM;
  volatile uint32_t RCOSC_HF_TEMPCOMP;
  volatile uint32_t RESERVED_314;
  volatile uint32_t ICEPICK_DEVICE_ID;
  volatile uint32_t FCFG1_REVISION;
  volatile uint32_t MISC_OTP_DATA;
  volatile uint32_t RESERVED_324[8];
  volatile uint32_t IOCONF;
  volatile uint32_t RESERVED_348;
  volatile uint32_t CONFIG_IF_ADC;
  volatile uint32_t CONFIG_OSC_TOP;
  volatile uint32_t CONFIG_RF_FRONTEND;
  volatile uint32_t CONFIG_SYNTH;
  volatile uint32_t SOC_ADC_ABS_GAIN;
  volatile uint32_t SOC_ADC_REL_GAIN;
  volatile uint32_t RESERVED_364;
  volatile uint32_t SOC_ADC_OFFSET_INT;
  volatile uint32_t SOC_ADC_REF_TRIM_AND_OFFSET_EXT;
  volatile uint32_t AMPCOMP_TH1;
  volatile uint32_t AMPCOMP_TH2;
  volatile uint32_t AMPCOMP_CTRL1;
  volatile uint32_t ANABYPASS_VALUE2;
  volatile uint32_t CONFIG_MISC_ADC;
  volatile uint32_t RESERVED_384;
  volatile uint32_t VOLT_TRIM;
  volatile uint32_t OSC_CONF;
  volatile uint32_t RESERVED_390;
  volatile uint32_t CAP_TRIM;
  volatile uint32_t MISC_OTP_DATA_1;
  volatile uint32_t PWD_CURR_20C;
  volatile uint32_t PWD_CURR_35C;
  volatile uint32_t PWD_CURR_50C;
  volatile uint32_t PWD_CURR_65C;
  volatile uint32_t PWD_CURR_80C;
  volatile uint32_t PWD_CURR_95C;
  volatile uint32_t PWD_CURR_110C;
  volatile uint32_t PWD_CURR_125C;
} zl_fcfg1_t;

#define ZL_FCFG1 ((zl_fcfg1_t *)0x50001000u)
typedef struct {
  volatile uint32_t RESERVED_0[7];
  volatile uint32_t STAT;
  volatile uint32_t RESERVED_20;
  volatile uint32_t CFG;
  volatile uint32_t SYSCODE_START;
  volatile uint32_t FLASH_SIZE;
  volatile uint32_t RESERVED_30[3];
  volatile uint32_t FWLOCK;
  volatile uint32_t FWFLAG;
  volatile uint32_t RESERVED_44[1007];
  volatile uint32_t EFUSE;
  volatile uint32_t EFUSEADDR;
  volatile uint32_t DATAUPPER;
  volatile uint32_t DATALOWER;
  volatile uint32_t EFUSECFG;
  volatile uint32_t EFUSESTAT;
  volatile uint32_t ACC;
  volatile uint32_t BOUNDARY;
  volatile uint32_t EFUSEFLAG;
  volatile uint32_t EFUSEKEY;
  volatile uint32_t EFUSERELEASE;
  volatile uint32_t EFUSEPINS;
  volatile uint32_t EFUSECRA;
  volatile uint32_t EFUSEREAD;
  volatile uint32_t EFUSEPROGRAM;
  volatile uint32_t EFUSEERROR;
  volatile uint32_t SINGLEBIT;
  volatile uint32_t TWOBIT;
  volatile uint32_t SELFTESTCYC;
  volatile uint32_t SELFTESTSIGN;
  volatile uint32_t RESERVED_1050[1004];
  volatile uint32_t FRDCTL;
  volatile uint32_t FSPRD;
  volatile uint32_t FEDACCTL1;
  volatile uint32_t RESERVED_200C[4];
  volatile uint32_t FEDACSTAT;
  volatile uint32_t RESERVED_2020[4];
  volatile uint32_t FBPROT;
  volatile uint32_t FBSE;
  volatile uint32_t FBBUSY;
  volatile uint32_t FBAC;
  volatile uint32_t FBFALLBACK;
  volatile uint32_t FBPRDY;
  volatile uint32_t FPAC1;
  volatile uint32_t FPAC2;
  volatile uint32_t FMAC;
  volatile uint32_t FMSTAT;
  volatile uint32_t RESERVED_2058[3];
  volatile uint32_t FLOCK;
  volatile uint32_t RESERVED_2068[6];
  volatile uint32_t FVREADCT;
  volatile uint32_t FVHVCT1;
  volatile uint32_t FVHVCT2;
  volatile uint32_t FVHVCT3;
  volatile uint32_t FVNVCT;
  volatile uint32_t FVSLP;
  volatile uint32_t FVWLCT;
  volatile uint32_t FEFUSECTL;
  volatile uint32_t FEFUSESTAT;
  volatile uint32_t FEFUSEDATA;
  volatile uint32_t FSEQPMP;
  volatile uint32_t RESERVED_20AC[21];
  volatile uint32_t FBSTROBES;
  volatile uint32_t FPSTROBES;
  volatile uint32_t FBMODE;
  volatile uint32_t FTCR;
  volatile uint32_t FADDR;
  volatile uint32_t RESERVED_2114[2];
  volatile uint32_t FTCTL;
  volatile uint32_t FWPWRITE0;
  volatile uint32_t FWPWRITE1;
  volatile uint32_t FWPWRITE2;
  volatile uint32_t FWPWRITE3;
  volatile uint32_t FWPWRITE4;
  volatile uint32_t FWPWRITE5;
  volatile uint32_t FWPWRITE6;
  volatile uint32_t FWPWRITE7;
  volatile uint32_t FWPWRITE_ECC;
  volatile uint32_t FSWSTAT;
  volatile uint32_t RESERVED_2148[46];
  volatile uint32_t FSM_GLBCTL;
  volatile uint32_t FSM_STATE;
  volatile uint32_t FSM_STAT;
  volatile uint32_t FSM_CMD;
  volatile uint32_t FSM_PE_OSU;
  volatile uint32_t FSM_VSTAT;
  volatile uint32_t FSM_PE_VSU;
  volatile uint32_t FSM_CMP_VSU;
  volatile uint32_t FSM_EX_VAL;
  volatile uint32_t FSM_RD_H;
  volatile uint32_t FSM_P_OH;
  volatile uint32_t FSM_ERA_OH;
  volatile uint32_t FSM_SAV_PPUL;
  volatile uint32_t FSM_PE_VH;
  volatile uint32_t RESERVED_2238[2];
  volatile uint32_t FSM_PRG_PW;
  volatile uint32_t FSM_ERA_PW;
  volatile uint32_t RESERVED_2248[3];
  volatile uint32_t FSM_SAV_ERA_PUL;
  volatile uint32_t FSM_TIMER;
  volatile uint32_t FSM_MODE;
  volatile uint32_t FSM_PGM;
  volatile uint32_t FSM_ERA;
  volatile uint32_t FSM_PRG_PUL;
  volatile uint32_t FSM_ERA_PUL;
  volatile uint32_t FSM_STEP_SIZE;
  volatile uint32_t FSM_PUL_CNTR;
  volatile uint32_t FSM_EC_STEP_HEIGHT;
  volatile uint32_t FSM_ST_MACHINE;
  volatile uint32_t FSM_FLES;
  volatile uint32_t RESERVED_2284;
  volatile uint32_t FSM_WR_ENA;
  volatile uint32_t FSM_ACC_PP;
  volatile uint32_t FSM_ACC_EP;
  volatile uint32_t RESERVED_2294[3];
  volatile uint32_t FSM_ADDR;
  volatile uint32_t FSM_SECTOR;
  volatile uint32_t FMC_REV_ID;
  volatile uint32_t FSM_ERR_ADDR;
  volatile uint32_t FSM_PGM_MAXPUL;
  volatile uint32_t FSM_EXECUTE;
  volatile uint32_t RESERVED_22B8[2];
  volatile uint32_t FSM_SECTOR1;
  volatile uint32_t FSM_SECTOR2;
  volatile uint32_t RESERVED_22C8[6];
  volatile uint32_t FSM_BSLE0;
  volatile uint32_t FSM_BSLE1;
  volatile uint32_t RESERVED_22E8[2];
  volatile uint32_t FSM_BSLP0;
  volatile uint32_t FSM_BSLP1;
  volatile uint32_t RESERVED_22F8[66];
  volatile uint32_t FCFG_BANK;
  volatile uint32_t FCFG_WRAPPER;
  volatile uint32_t FCFG_BNK_TYPE;
  volatile uint32_t RESERVED_240C;
  volatile uint32_t FCFG_B0_START;
  volatile uint32_t FCFG_B1_START;
  volatile uint32_t FCFG_B2_START;
  volatile uint32_t FCFG_B3_START;
  volatile uint32_t FCFG_B4_START;
  volatile uint32_t FCFG_B5_START;
  volatile uint32_t FCFG_B6_START;
  volatile uint32_t FCFG_B7_START;
  volatile uint32_t FCFG_B0_SSIZE0;
} zl_flash_t;

#define ZL_FLASH ((zl_flash_t *)0x40030000u)
typedef struct {
  volatile uint32_t DOUT3_0;
  volatile uint32_t DOUT7_4;
  volatile uint32_t DOUT11_8;
  volatile uint32_t DOUT15_12;
  volatile uint32_t DOUT19_16;
  volatile uint32_t DOUT23_20;
  volatile uint32_t DOUT27_24;
  volatile uint32_t DOUT31_28;
  volatile uint32_t RESERVED_20[24];
  volatile uint32_t DOUT31_0;
  volatile uint32_t RESERVED_84[3];
  volatile uint32_t DOUTSET31_0;
  volatile uint32_t RESERVED_94[3];
  volatile uint32_t DOUTCLR31_0;
  volatile uint32_t RESERVED_A4[3];
  volatile uint32_t DOUTTGL31_0;
  volatile uint32_t RESERVED_B4[3];
  volatile uint32_t DIN31_0;
  volatile uint32_t RESERVED_C4[3];
  volatile uint32_t DOE31_0;
  volatile uint32_t RESERVED_D4[3];
  volatile uint32_t EVFLAGS31_0;
} zl_gpio_t;

#define ZL_GPIO ((zl_gpio_t *)0x40022000u)
typedef struct {
  volatile uint32_t CFG;
  volatile uint32_t TAMR;
  volatile uint32_t TBMR;
  volatile uint32_t CTL;
  volatile uint32_t SYNC;
  volatile uint32_t RESERVED_14;
  volatile uint32_t IMR;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t ICLR;
  volatile uint32_t TAILR;
  volatile uint32_t TBILR;
  volatile uint32_t TAMATCHR;
  volatile uint32_t TBMATCHR;
  volatile uint32_t TAPR;
  volatile uint32_t TBPR;
  volatile uint32_t TAPMR;
  volatile uint32_t TBPMR;
  volatile uint32_t TAR;
  volatile uint32_t TBR;
  volatile uint32_t TAV;
  volatile uint32_t TBV;
  volatile uint32_t RTCPD;
  volatile uint32_t TAPS;
  volatile uint32_t TBPS;
  volatile uint32_t TAPV;
  volatile uint32_t TBPV;
  volatile uint32_t DMAEV;
  volatile uint32_t RESERVED_70[976];
  volatile uint32_t VERSION;
  volatile uint32_t ANDCCP;
} zl_gpt0_t;

#define ZL_GPT0 ((zl_gpt0_t *)0x40010000u)
#define ZL_GPT1 ((zl_gpt0_t *)0x40011000u)
#define ZL_GPT2 ((zl_gpt0_t *)0x40012000u)
#define ZL_GPT3 ((zl_gpt0_t *)0x40013000u)
typedef struct {
  volatile uint32_t SOAR;
  union {
    volatile uint32_t SSTAT;
    volatile uint32_t SCTL;
  };
  volatile uint32_t SDR;
  volatile uint32_t SIMR;
  volatile uint32_t SRIS;
  volatile uint32_t SMIS;
  volatile uint32_t SICR;
  volatile uint32_t RESERVED_1C[505];
  volatile uint32_t MSA;
  union {
    volatile uint32_t MSTAT;
    volatile uint32_t MCTRL;
  };
  volatile uint32_t MDR;
  volatile uint32_t MTPR;
  volatile uint32_t MIMR;
  volatile uint32_t MRIS;
  volatile uint32_t MMIS;
  volatile uint32_t MICR;
  volatile uint32_t MCR;
} zl_i2c0_t;

#define ZL_I2C0 ((zl_i2c0_t *)0x40002000u)
typedef struct {
  volatile uint32_t AIFWCLKSRC;
  volatile uint32_t AIFDMACFG;
  volatile uint32_t AIFDIRCFG;
  volatile uint32_t AIFFMTCFG;
  volatile uint32_t AIFWMASK0;
  volatile uint32_t AIFWMASK1;
  volatile uint32_t AIFWMASK2;
  volatile uint32_t AIFPWMVALUE;
  volatile uint32_t AIFINPTRNEXT;
  volatile uint32_t AIFINPTR;
  volatile uint32_t AIFOUTPTRNEXT;
  volatile uint32_t AIFOUTPTR;
  volatile uint32_t RESERVED_30;
  volatile uint32_t STMPCTL;
  volatile uint32_t STMPXCNTCAPT0;
  volatile uint32_t STMPXPER;
  volatile uint32_t STMPWCNTCAPT0;
  volatile uint32_t STMPWPER;
  volatile uint32_t STMPINTRIG;
  volatile uint32_t STMPOUTTRIG;
  volatile uint32_t STMPWSET;
  volatile uint32_t STMPWADD;
  volatile uint32_t STMPXPERMIN;
  volatile uint32_t STMPWCNT;
  volatile uint32_t STMPXCNT;
  volatile uint32_t STMPXCNTCAPT1;
  volatile uint32_t STMPWCNTCAPT1;
  volatile uint32_t RESERVED_6C;
  volatile uint32_t IRQMASK;
  volatile uint32_t IRQFLAGS;
  volatile uint32_t IRQSET;
  volatile uint32_t IRQCLR;
} zl_i2s0_t;

#define ZL_I2S0 ((zl_i2s0_t *)0x40021000u)
typedef struct {
  volatile uint32_t IOCFG0;
  volatile uint32_t IOCFG1;
  volatile uint32_t IOCFG2;
  volatile uint32_t IOCFG3;
  volatile uint32_t IOCFG4;
  volatile uint32_t IOCFG5;
  volatile uint32_t IOCFG6;
  volatile uint32_t IOCFG7;
  volatile uint32_t IOCFG8;
  volatile uint32_t IOCFG9;
  volatile uint32_t IOCFG10;
  volatile uint32_t IOCFG11;
  volatile uint32_t IOCFG12;
  volatile uint32_t IOCFG13;
  volatile uint32_t IOCFG14;
  volatile uint32_t IOCFG15;
  volatile uint32_t IOCFG16;
  volatile uint32_t IOCFG17;
  volatile uint32_t IOCFG18;
  volatile uint32_t IOCFG19;
  volatile uint32_t IOCFG20;
  volatile uint32_t IOCFG21;
  volatile uint32_t IOCFG22;
  volatile uint32_t IOCFG23;
  volatile uint32_t IOCFG24;
  volatile uint32_t IOCFG25;
  volatile uint32_t IOCFG26;
  volatile uint32_t IOCFG27;
  volatile uint32_t IOCFG28;
  volatile uint32_t IOCFG29;
  volatile uint32_t IOCFG30;
  volatile uint32_t IOCFG31;
} zl_ioc_t;

#define ZL_IOC ((zl_ioc_t *)0x40081000u)
typedef struct {
  volatile uint32_t INFRCLKDIVR;
  volatile uint32_t INFRCLKDIVS;
  volatile uint32_t INFRCLKDIVDS;
  volatile uint32_t VDCTL;
  volatile uint32_t RESERVED_10[6];
  volatile uint32_t CLKLOADCTL;
  volatile uint32_t RFCCLKG;
  volatile uint32_t VIMSCLKG;
  volatile uint32_t RESERVED_34[2];
  volatile uint32_t SECDMACLKGR;
  volatile uint32_t SECDMACLKGS;
  volatile uint32_t SECDMACLKGDS;
  volatile uint32_t GPIOCLKGR;
  volatile uint32_t GPIOCLKGS;
  volatile uint32_t GPIOCLKGDS;
  volatile uint32_t GPTCLKGR;
  volatile uint32_t GPTCLKGS;
  volatile uint32_t GPTCLKGDS;
  volatile uint32_t I2CCLKGR;
  volatile uint32_t I2CCLKGS;
  volatile uint32_t I2CCLKGDS;
  volatile uint32_t UARTCLKGR;
  volatile uint32_t UARTCLKGS;
  volatile uint32_t UARTCLKGDS;
  volatile uint32_t SSICLKGR;
  volatile uint32_t SSICLKGS;
  volatile uint32_t SSICLKGDS;
  volatile uint32_t I2SCLKGR;
  volatile uint32_t I2SCLKGS;
  volatile uint32_t I2SCLKGDS;
  volatile uint32_t RESERVED_90[10];
  volatile uint32_t CPUCLKDIV;
  volatile uint32_t RESERVED_BC[3];
  volatile uint32_t I2SBCLKSEL;
  volatile uint32_t GPTCLKDIV;
  volatile uint32_t I2SCLKCTL;
  volatile uint32_t I2SMCLKDIV;
  volatile uint32_t I2SBCLKDIV;
  volatile uint32_t I2SWCLKDIV;
  volatile uint32_t RESERVED_E0[11];
  volatile uint32_t SWRESET;
  volatile uint32_t WARMRESET;
  volatile uint32_t RESERVED_114[6];
  volatile uint32_t PDCTL0;
  volatile uint32_t PDCTL0RFC;
  volatile uint32_t PDCTL0SERIAL;
  volatile uint32_t PDCTL0PERIPH;
  volatile uint32_t RESERVED_13C;
  volatile uint32_t PDSTAT0;
  volatile uint32_t PDSTAT0RFC;
  volatile uint32_t PDSTAT0SERIAL;
  volatile uint32_t PDSTAT0PERIPH;
  volatile uint32_t RESERVED_150[11];
  volatile uint32_t PDCTL1;
  volatile uint32_t RESERVED_180;
  volatile uint32_t PDCTL1CPU;
  volatile uint32_t PDCTL1RFC;
  volatile uint32_t PDCTL1VIMS;
  volatile uint32_t RESERVED_190;
  volatile uint32_t PDSTAT1;
  volatile uint32_t PDSTAT1BUS;
  volatile uint32_t PDSTAT1RFC;
  volatile uint32_t PDSTAT1CPU;
  volatile uint32_t PDSTAT1VIMS;
  volatile uint32_t RESERVED_1A8[10];
  volatile uint32_t RFCMODESEL;
  volatile uint32_t RESERVED_1D4[20];
  volatile uint32_t RAMRETEN;
} zl_prcm_t;

#define ZL_PRCM ((zl_prcm_t *)0x40082000u)
typedef struct {
  volatile uint32_t CMDR;
  volatile uint32_t CMDSTA;
  volatile uint32_t RFHWIFG;
  volatile uint32_t RFHWIEN;
  volatile uint32_t RFCPEIFG;
  volatile uint32_t RFCPEIEN;
  volatile uint32_t RFCPEISL;
  volatile uint32_t RFACKIFG;
  volatile uint32_t SYSGPOCTL;
} zl_rfc_dbell_t;

#define ZL_RFC_DBELL ((zl_rfc_dbell_t *)0x40041000u)
typedef struct {
  volatile uint32_t PWMCLKEN;
} zl_rfc_pwr_t;

#define ZL_RFC_PWR ((zl_rfc_pwr_t *)0x40040000u)
typedef struct {
  volatile uint32_t RESERVED_0;
  volatile uint32_t RATCNT;
  volatile uint32_t RESERVED_8[30];
  volatile uint32_t RATCH0VAL;
  volatile uint32_t RATCH1VAL;
  volatile uint32_t RATCH2VAL;
  volatile uint32_t RATCH3VAL;
  volatile uint32_t RATCH4VAL;
  volatile uint32_t RATCH5VAL;
  volatile uint32_t RATCH6VAL;
  volatile uint32_t RATCH7VAL;
} zl_rfc_rat_t;

#define ZL_RFC_RAT ((zl_rfc_rat_t *)0x40043000u)
typedef struct {
  volatile uint32_t SMPH0;
  volatile uint32_t SMPH1;
  volatile uint32_t SMPH2;
  volatile uint32_t SMPH3;
  volatile uint32_t SMPH4;
  volatile uint32_t SMPH5;
  volatile uint32_t SMPH6;
  volatile uint32_t SMPH7;
  volatile uint32_t SMPH8;
  volatile uint32_t SMPH9;
  volatile uint32_t SMPH10;
  volatile uint32_t SMPH11;
  volatile uint32_t SMPH12;
  volatile uint32_t SMPH13;
  volatile uint32_t SMPH14;
  volatile uint32_t SMPH15;
  volatile uint32_t SMPH16;
  volatile uint32_t SMPH17;
  volatile uint32_t SMPH18;
  volatile uint32_t SMPH19;
  volatile uint32_t SMPH20;
  volatile uint32_t SMPH21;
  volatile uint32_t SMPH22;
  volatile uint32_t SMPH23;
  volatile uint32_t SMPH24;
  volatile uint32_t SMPH25;
  volatile uint32_t SMPH26;
  volatile uint32_t SMPH27;
  volatile uint32_t SMPH28;
  volatile uint32_t SMPH29;
  volatile uint32_t SMPH30;
  volatile uint32_t SMPH31;
  volatile uint32_t RESERVED_80[480];
  volatile uint32_t PEEK0;
  volatile uint32_t PEEK1;
  volatile uint32_t PEEK2;
  volatile uint32_t PEEK3;
  volatile uint32_t PEEK4;
  volatile uint32_t PEEK5;
  volatile uint32_t PEEK6;
  volatile uint32_t PEEK7;
  volatile uint32_t PEEK8;
  volatile uint32_t PEEK9;
  volatile uint32_t PEEK10;
  volatile uint32_t PEEK11;
  volatile uint32_t PEEK12;
  volatile uint32_t PEEK13;
  volatile uint32_t PEEK14;
  volatile uint32_t PEEK15;
  volatile uint32_t PEEK16;
  volatile uint32_t PEEK17;
  volatile uint32_t PEEK18;
  volatile uint32_t PEEK19;
  volatile uint32_t PEEK20;
  volatile uint32_t PEEK21;
  volatile uint32_t PEEK22;
  volatile uint32_t PEEK23;
  volatile uint32_t PEEK24;
  volatile uint32_t PEEK25;
  volatile uint32_t PEEK26;
  volatile uint32_t PEEK27;
  volatile uint32_t PEEK28;
  volatile uint32_t PEEK29;
  volatile uint32_t PEEK30;
  volatile uint32_t PEEK31;
} zl_smph_t;

#define ZL_SMPH ((zl_smph_t *)0x40084000u)
typedef struct {
  volatile uint32_t CR0;
  volatile uint32_t CR1;
  volatile uint32_t DR;
  volatile uint32_t SR;
  volatile uint32_t CPSR;
  volatile uint32_t IMSC;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
  volatile uint32_t DMACR;
} zl_ssi0_t;

#define ZL_SSI0 ((zl_ssi0_t *)0x40000000u)
#define ZL_SSI1 ((zl_ssi0_t *)0x40008000u)
typedef struct {
  volatile uint32_t OUT0;
  volatile uint32_t OUT1;
  volatile uint32_t IRQFLAGSTAT;
  volatile uint32_t IRQFLAGMASK;
  volatile uint32_t IRQFLAGCLR;
  volatile uint32_t CTL;
  volatile uint32_t CFG0;
  volatile uint32_t ALARMCNT;
  volatile uint32_t FROEN;
  volatile uint32_t FRODETUNE;
  volatile uint32_t ALARMMASK;
  volatile uint32_t ALARMSTOP;
  volatile uint32_t LFSR0;
  volatile uint32_t LFSR1;
  volatile uint32_t LFSR2;
  volatile uint32_t RESERVED_3C[15];
  volatile uint32_t HWOPT;
  volatile uint32_t HWVER0;
  volatile uint32_t RESERVED_80[2006];
  volatile uint32_t IRQSTATMASK;
  volatile uint32_t RESERVED_1FDC;
  volatile uint32_t HWVER1;
  volatile uint32_t RESERVED_1FE4[2];
  volatile uint32_t IRQSET;
  volatile uint32_t SWRESET;
  volatile uint32_t RESERVED_1FF4;
  volatile uint32_t IRQSTAT;
} zl_trng_t;

#define ZL_TRNG ((zl_trng_t *)0x40028000u)
typedef struct {
  volatile uint32_t DR;
  union {
    volatile uint32_t RSR;
    volatile uint32_t ECR;
  };
  volatile uint32_t RESERVED_8[4];
  volatile uint32_t FR;
  volatile uint32_t RESERVED_1C[2];
  volatile uint32_t IBRD;
  volatile uint32_t FBRD;
  volatile uint32_t LCRH;
  volatile uint32_t CTL;
  volatile uint32_t IFLS;
  volatile uint32_t IMSC;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t ICR;
  volatile uint32_t DMACTL;
} zl_uart0_t;

#define ZL_UART0 ((zl_uart0_t *)0x40001000u)
typedef struct {
  volatile uint32_t STATUS;
  volatile uint32_t CFG;
  volatile uint32_t CTRL;
  volatile uint32_t ALTCTRL;
  volatile uint32_t WAITONREQ;
  volatile uint32_t SOFTREQ;
  volatile uint32_t SETBURST;
  volatile uint32_t CLEARBURST;
  volatile uint32_t SETREQMASK;
  volatile uint32_t CLEARREQMASK;
  volatile uint32_t SETCHANNELEN;
  volatile uint32_t CLEARCHANNELEN;
  volatile uint32_t SETCHNLPRIALT;
  volatile uint32_t CLEARCHNLPRIALT;
  volatile uint32_t SETCHNLPRIORITY;
  volatile uint32_t CLEARCHNLPRIORITY;
  volatile uint32_t RESERVED_40[3];
  volatile uint32_t ERROR;
  volatile uint32_t RESERVED_50[301];
  volatile uint32_t REQDONE;
  volatile uint32_t RESERVED_508[6];
  volatile uint32_t DONEMASK;
} zl_udma0_t;

#define ZL_UDMA0 ((zl_udma0_t *)0x40020000u)
typedef struct {
  volatile uint32_t STAT;
  volatile uint32_t CTL;
} zl_vims_t;

#define ZL_VIMS ((zl_vims_t *)0x40034000u)
typedef struct {
  volatile uint32_t LOAD;
  volatile uint32_t VALUE;
  volatile uint32_t CTL;
  volatile uint32_t ICR;
  volatile uint32_t RIS;
  volatile uint32_t MIS;
  volatile uint32_t RESERVED_18[256];
  volatile uint32_t TEST;
  volatile uint32_t INT_CAUS;
  volatile uint32_t RESERVED_420[504];
  volatile uint32_t LOCK;
} zl_wdt_t;

#define ZL_WDT ((zl_wdt_t *)0x40080000u)

#endif /* ZL_CHIP_REGISTERS_H */
